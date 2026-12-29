//! Démarrage face à MariaDB — Story 15-13a (#551).
//!
//! Lance le binaire réel : c'est le seul moyen d'établir (1) que
//! l'avertissement sur un mot de passe publié est bien émis par le chemin de
//! démarrage (`Config::from_env` appelé par `main`), et (2) que l'extraction
//! du numéro d'erreur MariaDB (`numero_erreur_mariadb`) fonctionne sur une
//! vraie `sqlx::Error` — `MySqlDatabaseError` n'a pas de constructeur public.

#[path = "common/binaire.rs"]
mod binaire;

use kesh_api::config::{AVERTISSEMENT_MOT_DE_PASSE_PUBLIE, INDICE_ACCES_REFUSE};

/// Secret JWT valide (≥ 32 octets, ni `change-me` ni gabarit) : sans lui,
/// `Config::from_env` refuse AVANT toute connexion.
const SECRET: &str = "0123456789abcdef0123456789abcdef-15-13a";

/// Test 8 de la fiche — AC 5 (câblage). Hôte `.invalid` : échec de résolution
/// immédiat (mesuré au T0 : 16 ms), non rejoué par `sqlx`.
#[test]
fn mot_de_passe_publie_avertit_au_demarrage() {
    let sortie = binaire::lancer_binaire(&[
        (
            "DATABASE_URL",
            "mysql://kesh:kesh_dev@kesh-15-13.invalid/kesh",
        ),
        ("KESH_JWT_SECRET", SECRET),
        ("KESH_HOST", "127.0.0.1"),
    ]);
    let texte = binaire::texte(&sortie);
    assert!(
        !sortie.status.success(),
        "échec de connexion attendu : {texte}"
    );
    // Assertion de montage : le binaire est allé jusqu'à la connexion.
    assert!(
        texte.contains("Base de données indisponible"),
        "la connexion doit avoir été tentée : {texte}"
    );
    assert!(
        texte.contains(AVERTISSEMENT_MOT_DE_PASSE_PUBLIE),
        "avertissement « mot de passe publié » attendu : {texte}"
    );
}

/// Test 10 de la fiche — AC 6 a-b. La `DATABASE_URL` des tests (obligatoire)
/// avec un mauvais mot de passe : MariaDB répond 1045, le message porte
/// l'erreur d'origine et l'indice, sans citer le mot de passe.
#[test]
fn mauvais_mot_de_passe_donne_l_indice() {
    let base = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL obligatoire pour ce test (MariaDB de test) — pas de saut silencieux");
    let mut url = url::Url::parse(&base).expect("DATABASE_URL des tests lisible");
    let mauvais = "mauvais-15-13";
    url.set_password(Some(mauvais))
        .expect("mot de passe posable");
    let sortie = binaire::lancer_binaire(&[
        ("DATABASE_URL", url.as_str()),
        ("KESH_JWT_SECRET", SECRET),
        ("KESH_HOST", "127.0.0.1"),
    ]);
    let texte = binaire::texte(&sortie);
    assert!(
        !sortie.status.success(),
        "échec de connexion attendu : {texte}"
    );
    // Assertion de montage : la configuration a été acceptée.
    assert!(
        !texte.contains("Erreur de configuration"),
        "le binaire doit avoir tenté la connexion : {texte}"
    );
    assert!(
        texte.contains("1045"),
        "erreur d'origine (1045) attendue : {texte}"
    );
    assert!(
        texte.contains(INDICE_ACCES_REFUSE),
        "indice du refus 1045 attendu : {texte}"
    );
    assert!(
        !texte.contains(mauvais),
        "la sortie ne doit pas citer le mot de passe : {texte}"
    );
}

/// #921 — le binaire réel refuse une base migrée dont la table de version manque : il s'arrête en
/// erreur, dit pourquoi, et n'a rien écrit.
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn base_migree_sans_table_de_version_refuse_de_demarrer(pool: sqlx::MySqlPool) {
    sqlx::query("DROP TABLE _kesh_version")
        .execute(&pool)
        .await
        .unwrap();
    let base: String = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&pool)
        .await
        .unwrap();
    let mut url = url::Url::parse(&std::env::var("DATABASE_URL").expect("DATABASE_URL"))
        .expect("DATABASE_URL des tests lisible");
    url.set_path(&base);
    let sortie = tokio::task::spawn_blocking(move || {
        binaire::lancer_binaire(&[
            ("DATABASE_URL", url.as_str()),
            ("KESH_JWT_SECRET", SECRET),
            // Adresse qui ne se lie pas : sans le refus, le binaire s'arrêterait là au
            // lieu de servir sans fin, et le motif manquerait.
            ("KESH_HOST", "192.0.2.1"),
        ])
    })
    .await
    .unwrap();
    let texte = binaire::texte(&sortie);
    assert!(!sortie.status.success(), "refus attendu : {texte}");
    assert!(
        texte.contains("La table _kesh_version manque"),
        "motif attendu : {texte}"
    );
    let recreee: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.TABLES \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = '_kesh_version'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(recreee, 0, "rien n'a été écrit");
}
