//! Le montage commun des tests par HTTP qui lisent l'écriture de décompte d'un
//! décompte de TVA (Story tva4b-2) : une société assujettie en méthode
//! effective trimestrielle (2025), un code de vente et un code d'achat, un
//! compte de décompte (`VatSettlement`) ; dépôt, comptabilisation et annulation
//! par l'API (`POST /vat-returns`, `…/file`, `POST|DELETE …/settlement`).
//!
//! Employé par `vat_return_settlement_e2e.rs` (la comptabilisation, #2145),
//! `vat_concordance_e2e.rs` (la concordance) et
//! `journal_entry_documents_e2e.rs` (les justificatifs). Les codes se créent
//! par genre, chiffre, catégorie et juridiction — aucun nom du jeu suisse.
//! Fixtures fictives.

use serde_json::{Value, json};
use sqlx::MySqlPool;

use super::tva::{Ctx, code, compte, d, effective_trimestrielle, envoyer, get, inscrire, saisir};
use super::xml_tva::achat;

/// L'année 2025 est terminée : ses périodes se déposent.
pub const INSTANT: &str = "2026-03-15T10:00:00Z";

/// Le montage d'un test.
pub struct Montage {
    pub c: Ctx,
    /// Code de vente au taux normal.
    pub normal: i64,
    /// Code d'achat (impôt préalable sur charges) au taux normal.
    pub achat: i64,
    /// Compte de décompte TVA (`VatSettlement`).
    pub decompte: i64,
}

/// Complète le contexte `c` : inscription et année 2025, identifiant valide et
/// codes ; rend le code de vente et le code d'achat. **Sans** compte de décompte.
pub async fn monter_sans_decompte(pool: &MySqlPool, c: &Ctx) -> (i64, i64) {
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    super::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let achat = code(
        pool,
        cid,
        ("ACH", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    (normal, achat)
}

/// [`monter_sans_decompte`], plus le compte de décompte (`2201`).
pub async fn monter_sur(pool: &MySqlPool, c: Ctx) -> Montage {
    let (normal, achat) = monter_sans_decompte(pool, &c).await;
    let decompte = compte(
        pool,
        c.seeded.company_id,
        "2201",
        "Liability",
        "VatSettlement",
    )
    .await;
    Montage {
        c,
        normal,
        achat,
        decompte,
    }
}

/// Une vente de 1000 + 81 et un achat de 200 + 16.20 aux dates données.
pub async fn vente_et_achat(m: &Montage, (vente, achat_le): (&str, &str)) {
    saisir(
        &m.c,
        super::tva::vente(&m.c, vente, m.normal, "1000.00", "81.00"),
    )
    .await;
    saisir(&m.c, achat(&m.c, achat_le, m.achat, "200.00", "16.20")).await;
}

/// Le décompte initial d'une période de 2025, créé puis déposé ; rend son
/// identifiant.
pub async fn deposer_initial(c: &Ctx, period: u32) -> i64 {
    creer_et_deposer(c, json!({ "year": 2025, "period": period }))
        .await
        .0
}

/// Crée un décompte initial du corps `corps`, puis le dépose ; rend
/// `(identifiant, version après le dépôt)`.
pub async fn creer_et_deposer(c: &Ctx, corps: Value) -> (i64, i64) {
    let (s, b) = envoyer(c, reqwest::Method::POST, "/api/v1/vat-returns", corps).await;
    assert_eq!(s, 201, "création : {b}");
    let id = b["id"].as_i64().unwrap();
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt : {b}");
    (id, b["vatReturn"]["version"].as_i64().unwrap())
}

/// La version courante d'un décompte.
pub async fn version(c: &Ctx, id: i64) -> i64 {
    let (s, b) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b["version"].as_i64().unwrap()
}

/// Demande la comptabilisation du décompte `id` ; rend `(statut, corps)`.
pub async fn essayer_comptabiliser(c: &Ctx, id: i64, corps: Value) -> (u16, Value) {
    let chemin = format!("/api/v1/vat-returns/{id}/settlement");
    envoyer(c, reqwest::Method::POST, &chemin, corps).await
}

/// Comptabilise le décompte `id` à la date `date` (`200` exigé) ; rend
/// l'identifiant de l'écriture de décompte.
pub async fn comptabiliser(c: &Ctx, id: i64, date: &str) -> i64 {
    let v = version(c, id).await;
    let (s, b) = essayer_comptabiliser(c, id, json!({ "version": v, "date": date })).await;
    assert_eq!(s, 200, "comptabilisation : {b}");
    b["entry"]["id"].as_i64().unwrap()
}

/// Demande l'annulation de la comptabilisation du décompte `id`, à la version
/// `version` ; rend `(statut, corps)`.
pub async fn essayer_annuler(c: &Ctx, id: i64, version: i64) -> (u16, Value) {
    let chemin = format!("/api/v1/vat-returns/{id}/settlement");
    envoyer(
        c,
        reqwest::Method::DELETE,
        &chemin,
        json!({ "version": version }),
    )
    .await
}

/// Annule la comptabilisation du décompte `id` (`200` exigé) ; rend
/// l'identifiant de la contre-passation.
pub async fn annuler(c: &Ctx, id: i64) -> i64 {
    let v = version(c, id).await;
    let (s, b) = essayer_annuler(c, id, v).await;
    assert_eq!(s, 200, "annulation : {b}");
    b["reversalEntry"]["id"].as_i64().unwrap()
}

/// Le décompte qu'une écriture de décompte porte, tel que la concordance le
/// rend (`settledVatReturn`), pour un initial trimestriel de 2025.
pub fn reference_initiale(id: i64, period: u32) -> Value {
    let (debut, fin) = match period {
        1 => ("2025-01-01", "2025-03-31"),
        2 => ("2025-04-01", "2025-06-30"),
        3 => ("2025-07-01", "2025-09-30"),
        _ => ("2025-10-01", "2025-12-31"),
    };
    json!({
        "vatReturnId": id, "year": 2025, "period": period, "periodicity": "quarterly",
        "kind": "initial", "revision": 1, "periodStart": debut, "periodEnd": fin
    })
}
