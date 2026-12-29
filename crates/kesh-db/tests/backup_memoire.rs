//! Story 123-8 (#911) — la mémoire que prend l'export d'une grosse table.
//!
//! Mesure, non garde : ignorée par défaut, elle se lance à la main, seule dans son
//! processus (`VmHWM` est le maximum du processus entier) :
//!
//! ```sh
//! cargo nextest run -p kesh-db --test backup_memoire --run-ignored only --no-capture
//! ```

use kesh_db::backup::export_table;
use kesh_db::snapshot::ReadSnapshot;
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

/// Une ligne de `/proc/self/status`, en Mio.
fn mio(cle: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .expect("/proc")
        .lines()
        .find(|l| l.starts_with(cle))
        .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        .expect("valeur")
        / 1024
}

#[sqlx::test(migrations = "./test-schema")]
#[ignore = "mesure de mémoire, à lancer à la main"]
async fn memoire_de_l_export_d_une_grosse_table(pool: MySqlPool) {
    sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id, details_json, \
         created_at, actor_label) \
         SELECT 1, 'journal_entry.created', 'journal_entry', seq, \
         CONCAT('{\"entryNumber\":', seq, ',\"description\":\"', REPEAT('x', 200), '\"}'), \
         '2026-01-01 08:00:00.123', 'essai' FROM seq_1_to_200000",
    )
    .execute(&pool)
    .await
    .expect("montage");
    let (repos, avant) = (mio("VmRSS:"), mio("VmHWM:"));
    let mut snap = ReadSnapshot::begin(&pool).await.unwrap();
    let export = export_table(&mut snap, "audit_log").await.unwrap();
    snap.finish().await.unwrap();
    assert_eq!(export.row_count, 200_000);
    println!(
        "MESURE lignes={} ndjson={} Mio repos={repos} Mio maximum_avant={avant} Mio \
         maximum_apres={} Mio sha256={:x}",
        export.row_count,
        export.ndjson.len() / 1024 / 1024,
        mio("VmHWM:"),
        Sha256::digest(&export.ndjson)
    );
}
