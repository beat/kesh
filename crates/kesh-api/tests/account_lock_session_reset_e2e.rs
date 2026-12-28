//! Story v0174-correctifs-2 (#842, AC-2.11) — une requête abandonnée (client
//! déconnecté : Axum abandonne la future du gestionnaire) pendant qu'elle tient
//! le verrou d'un compte bancaire (`with_account_lock`) ne laisse plus ce
//! verrou tenu par la connexion rendue au pool : le crochet du pool
//! (`kesh_db::pool::avec_remise_a_zero_de_session`) le rend au retour de la
//! connexion. Témoin sans crochet : le verrou reste tenu au-delà de 2 s.

use std::time::{Duration, Instant};

use kesh_reconciliation::errors::ReconciliationError;
use kesh_reconciliation::mutex::{
    with_account_lock, with_account_locks, with_account_locks_past_commit,
};
use sqlx::MySqlPool;
use sqlx::mysql::MySqlPoolOptions;

const COMPANY: i64 = 842;
const ACCOUNT: i64 = 7;

async fn pool_of_one(pool: &MySqlPool, with_reset: bool) -> MySqlPool {
    let options = MySqlPoolOptions::new().max_connections(1);
    let options = if with_reset {
        kesh_db::pool::avec_remise_a_zero_de_session(options)
    } else {
        options
    };
    options
        .connect_with((*pool.connect_options()).clone())
        .await
        .expect("pool d'une connexion")
}

/// Le nom du verrou que prend `with_account_lock` (`mutex.rs`).
async fn account_lock_name(pool: &MySqlPool) -> String {
    let db: String = sqlx::query_scalar("SELECT COALESCE(DATABASE(), '')")
        .fetch_one(pool)
        .await
        .unwrap();
    format!("reconcile:{db}:{COMPANY}:{ACCOUNT}")
}

/// Une requête qui prend le verrou du compte, puis attend indéfiniment, est
/// abandonnée au bout de 100 ms ; sa transaction est abandonnée avec elle.
///
/// Revue P1 (E-1) : avant l'abandon de la transaction, une connexion
/// indépendante constate que le verrou est **pris** — sans quoi « rendu après »
/// pourrait n'être qu'un verrou jamais acquis.
async fn abandoned_request(p: &MySqlPool, observer: &MySqlPool, name: &str) {
    let mut tx = p.begin().await.unwrap();
    let r = tokio::time::timeout(
        Duration::from_millis(100),
        with_account_lock(&mut tx, COMPANY, ACCOUNT, 0, async |_tx| {
            std::future::pending::<Result<(), ReconciliationError>>().await
        }),
    )
    .await;
    assert!(r.is_err(), "la requête doit être abandonnée");
    let free: Option<i64> = sqlx::query_scalar("SELECT IS_FREE_LOCK(?)")
        .bind(name)
        .fetch_one(observer)
        .await
        .unwrap();
    assert_eq!(
        free,
        Some(0),
        "le verrou du compte était pris avant l'abandon"
    );
    drop(tx);
}

/// `true` si une connexion indépendante prend le verrou au plus tard `within`
/// après l'appel (sondage à 50 ms), et le rend aussitôt.
async fn lock_taken_by_another(pool: &MySqlPool, name: &str, within: Duration) -> bool {
    let deadline = Instant::now() + within;
    loop {
        let mut conn = pool.acquire().await.unwrap();
        let got: Option<i32> = sqlx::query_scalar("SELECT GET_LOCK(?, 0)")
            .bind(name)
            .fetch_one(&mut *conn)
            .await
            .unwrap();
        if got == Some(1) {
            let _: Option<i32> = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
                .bind(name)
                .fetch_one(&mut *conn)
                .await
                .unwrap();
            return true;
        }
        drop(conn);
        if Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// AC-2.11 — avec le crochet, le verrou du compte est rendu après l'abandon.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn abandoned_request_does_not_keep_the_account_locked_842(pool: MySqlPool) {
    let name = account_lock_name(&pool).await;
    let p = pool_of_one(&pool, true).await;
    abandoned_request(&p, &pool, &name).await;
    assert!(
        lock_taken_by_another(&pool, &name, Duration::from_secs(2)).await,
        "le verrou du compte doit être rendu au retour de la connexion au pool"
    );
    p.close().await;
}

/// AC-2.11, témoin — sans le crochet, le verrou reste tenu par la connexion
/// du pool, au-delà de 2 s.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn without_the_hook_the_account_stays_locked_842(pool: MySqlPool) {
    let name = account_lock_name(&pool).await;
    let p = pool_of_one(&pool, false).await;
    abandoned_request(&p, &pool, &name).await;
    assert!(
        !lock_taken_by_another(&pool, &name, Duration::from_secs(2)).await,
        "témoin : sans crochet, le verrou survit à la requête"
    );
    p.close().await;
}

// ---------------------------------------------------------------------------
// #914 (AC-2.12) — `RELEASE_LOCK` en échec. La fermeture rend elle-même les
// verrous de la session : le `RELEASE_LOCK` qui suit ne rend plus 1.
// ---------------------------------------------------------------------------

async fn lose_the_locks(conn: &mut sqlx::MySqlConnection) {
    let lost: u32 = sqlx::query_scalar("SELECT RELEASE_ALL_LOCKS()")
        .fetch_one(conn)
        .await
        .unwrap();
    assert!(lost > 0, "témoin : la session tenait un verrou");
}

fn release_failed_on(r: Result<(), ReconciliationError>, account: i64) {
    match r {
        Err(ReconciliationError::LockReleaseFailed {
            bank_account_id, ..
        }) => assert_eq!(bank_account_id, account),
        other => panic!("LockReleaseFailed attendu, obtenu {other:?}"),
    }
}

/// Un geste réussi dont le verrou ne se rend pas : l'appelant reçoit l'erreur
/// et abandonne sa transaction. L'erreur du geste, elle, reste prioritaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_lost_lock_is_reported_but_never_hides_the_business_error_914(pool: MySqlPool) {
    let mut tx = pool.begin().await.unwrap();
    let r = with_account_lock(&mut tx, COMPANY, ACCOUNT, 0, async |tx| {
        lose_the_locks(tx).await;
        Ok(())
    })
    .await;
    release_failed_on(r, ACCOUNT);

    let r: Result<(), _> = with_account_lock(&mut tx, COMPANY, ACCOUNT, 0, async |tx| {
        lose_the_locks(tx).await;
        Err(ReconciliationError::Database(sqlx::Error::RowNotFound))
    })
    .await;
    assert!(
        matches!(
            r,
            Err(ReconciliationError::Database(sqlx::Error::RowNotFound))
        ),
        "{r:?}"
    );

    // Plusieurs comptes : rendus en ordre inverse, le premier échec est nommé.
    let r = with_account_locks(&mut tx, COMPANY, &[ACCOUNT, 9], 0, async |tx| {
        lose_the_locks(tx).await;
        Ok(())
    })
    .await;
    release_failed_on(r, 9);
}

/// Verrous rendus après le commit : l'échec ne change pas l'issue, l'écriture
/// est en base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_lost_lock_after_the_commit_does_not_change_the_outcome_914(pool: MySqlPool) {
    sqlx::query("CREATE TABLE temoin_914 (n INT NOT NULL)")
        .execute(&pool)
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let r = with_account_locks_past_commit(&mut conn, COMPANY, &[ACCOUNT], 0, async |tx| {
        sqlx::query("INSERT INTO temoin_914 VALUES (1)")
            .execute(&mut **tx)
            .await?;
        lose_the_locks(tx).await;
        Ok(Some(5))
    })
    .await;
    assert_eq!(r.unwrap(), Some(5));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM temoin_914")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

/// #914 (MB-842-b) — le pool du serveur porte le crochet : `main.rs` ne nomme
/// `MySqlPoolOptions::new()` que passé à `avec_remise_a_zero_de_session`.
#[test]
fn the_server_pool_carries_the_reset_hook_914() {
    let main: String = include_str!("../src/main.rs").split_whitespace().collect();
    let hooked = "avec_remise_a_zero_de_session(MySqlPoolOptions::new())";
    assert_eq!(main.matches(hooked).count(), 1);
    assert_eq!(main.matches("MySqlPoolOptions::new()").count(), 1);
    assert_eq!(main.matches("Pool::connect").count(), 0);
}
