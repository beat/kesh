//! Story 85-6 — la facture et l'avoir imprimés, **par la base et le HTTP** : le pied, les
//! mentions de TVA appelées par le chiffre des codes des lignes (sans autoliquidation), les
//! numéros TVA (société, client) et le pays, la date lue (celle de la facture, celle de
//! l'avoir), la réserve prudente des mentions à la validation, et le PDF figé servi tel
//! quel. Codes créés par genre et chiffre (jamais par un nom du jeu suisse). Fixtures
//! fictives. Pré-requis : MariaDB démarré.

mod common;

use std::sync::Arc;

use common::tva::*;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::repositories::bank_accounts;
use serde_json::{Value, json};
use sqlx::MySqlPool;

/// Le montage : société seedée (sans IDE), TVA due désignée, banque principale à QR-IBAN,
/// arrondi aux 5 centimes désactivé, codes de vente — imposable normal, prestation à
/// l'étranger (221), exportation (220) —, un client allemand qui a un numéro TVA, adresse
/// structurée complète. **Aucune inscription** : chaque test pose la sienne.
struct M {
    c: Ctx,
    /// Le dossier des documents du serveur (le gel y écrit) ; retiré à la fin du test.
    _documents: tempfile::TempDir,
    normal: i64,
    etranger: i64,
    export: i64,
    /// Story 85-6b1 — services à un assujetti de l'UE : 221 **à l'attribut**
    /// d'autoliquidation.
    dedie: i64,
    client_de: i64,
}

async fn monter(pool: &MySqlPool) -> M {
    let mut c = setup(pool).await;
    let cid = c.seeded.company_id;
    // Le serveur du montage commun écrit ses PDF figés dans un dossier partagé : celui-ci
    // a le sien.
    let documents = tempfile::Builder::new()
        .prefix("kesh-pdf-85-6-")
        .tempdir()
        .expect("dossier des documents");
    let mut state = etat(pool, None);
    let mut config = (*state.config).clone();
    config.documents_dir = documents.path().to_string_lossy().to_string();
    state.config = Arc::new(config);
    c.base_url = servir(state).await;
    let resp = c
        .client
        .post(format!("{}/api/v1/auth/login", c.base_url))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    let corps: Value = resp.json().await.unwrap();
    c.admin = corps["accessToken"].as_str().expect("jeton").to_string();

    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id: cid,
            bank_name: "Banque fictive".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let client_de: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_street, address_building, address_postal_code, address_city, \
         address_country, vat_number) VALUES (?, 'Entreprise', 'Kunde Fiktiv GmbH', TRUE, \
         FALSE, 'Hauptstrasse', '1', '10115', 'Berlin', 'DE', 'DE123456789') RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    M {
        normal: code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await,
        etranger: code(pool, cid, ("ET", "CH"), "sale", Some(221), None).await,
        export: code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await,
        dedie: {
            let id = code(pool, cid, ("UE", "CH"), "sale", Some(221), None).await;
            sqlx::query("UPDATE vat_codes SET reverse_charge = TRUE WHERE id = ?")
                .bind(id)
                .execute(pool)
                .await
                .unwrap();
            id
        },
        client_de,
        c,
        _documents: documents,
    }
}

/// Inscrit la société du `du` au `au` (années 2025 à 2027 réglées, méthode effective), au
/// numéro `CHE-109.322.551` (une clé de contrôle juste : il s'imprime mis en forme).
async fn inscrire_du_au(m: &M, du: chrono::NaiveDate, au: Option<chrono::NaiveDate>) {
    let cid = m.c.seeded.company_id;
    inscrire(
        &m.c.pool,
        cid,
        du,
        &[
            effective_trimestrielle(2025),
            effective_trimestrielle(2026),
            effective_trimestrielle(2027),
        ],
    )
    .await;
    sqlx::query(
        "UPDATE vat_registrations SET vat_number = 'CHE109322551', registered_to = ? \
         WHERE company_id = ?",
    )
    .bind(au)
    .bind(cid)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

/// Une ligne codée : description, prix, taux envoyé, code.
fn ligne(desc: &str, prix: &str, taux: &str, code: i64) -> Value {
    json!({ "description": desc, "quantity": "1", "unitPrice": prix, "vatRate": taux,
        "vatCodeId": code })
}

/// Crée la facture au client allemand, sans conditions de paiement ; rend son identifiant.
async fn creer(m: &M, date: &str, lignes: Vec<Value>) -> i64 {
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": date, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

async fn valider(m: &M, id: i64) -> (u16, Value) {
    envoyer(
        &m.c,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{id}/validate"),
        json!({}),
    )
    .await
}

/// Les octets d'un PDF servi (200 exigé).
async fn pdf(m: &M, chemin: &str) -> Vec<u8> {
    let resp =
        m.c.client
            .get(format!("{}{chemin}", m.c.base_url))
            .bearer_auth(&m.c.admin)
            .send()
            .await
            .unwrap();
    let statut = resp.status();
    let octets = resp.bytes().await.unwrap().to_vec();
    assert_eq!(
        statut,
        200,
        "GET {chemin} : {}",
        String::from_utf8_lossy(&octets)
    );
    octets
}

/// Le texte d'un PDF, chaque texte dessiné séparé par « | » (les tests cherchent des
/// textes entiers).
fn texte(octets: &[u8]) -> String {
    kesh_qrbill::empreinte::textes(octets)
        .into_iter()
        .map(|(_, _, t)| t)
        .collect::<Vec<_>>()
        .join("|")
}

const MENTION_ETRANGER: &str = "Prestation fournie à l'étranger, non soumise à la TVA suisse";
const MENTION_AUTOLIQUIDATION: &str = "Autoliquidation";
const MENTION_EXPORT: &str = "Prestation exonérée de la TVA suisse (art. 23 ou 107 LTVA)";
const NUMERO_SOCIETE: &str = "N° TVA: CHE-109.322.551 TVA";

/// **AC-2, AC-7, AC-10, AC-11 ; revue P1, M-2** — une facture codée d'une société assujettie
/// à sa date, à un client allemand qui a un numéro TVA : le pied (net, TVA par taux avec sa
/// base, brut), la mention de la prestation à l'étranger — **sans** autoliquidation (son
/// déclenchement est retiré, Q-6-1) —, le N° TVA du client et son pays, le N° TVA de la
/// société dans le bloc de droite (elle n'a pas d'IDE). L'avoir (daté dans l'inscription)
/// reprend le pays et le numéro de sa facture, et ses mentions.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_et_avoir_codes_portent_pied_mentions_et_numeros(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer(
        &m,
        "2026-03-10",
        vec![
            ligne("Conseil", "1000.00", "8.1", m.normal),
            ligne("Conseil à l'étranger", "500.00", "0", m.etranger),
        ],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    for attendu in [
        "Net",
        "TVA 8,1 % sur CHF 1'000.00",
        "Brut",
        MENTION_ETRANGER,
        "N° TVA client: DE123456789",
        "Pays: DE",
        NUMERO_SOCIETE,
        "8,1 %",
        "0 %",
    ] {
        assert!(
            facture.split('|').any(|t| t == attendu),
            "facture : « {attendu} » absent de {facture}"
        );
    }
    assert!(!facture.contains(MENTION_EXPORT), "aucun code 220");
    assert!(
        !facture.contains(MENTION_AUTOLIQUIDATION),
        "autoliquidation non déclenchée"
    );

    let (s, cn) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2026-03-20" }),
    )
    .await;
    assert!(s == 200 || s == 201, "avoir : {cn}");
    let avoir_id = cn["id"].as_i64().unwrap();
    let avoir = texte(&pdf(&m, &format!("/api/v1/credit-notes/{avoir_id}/pdf")).await);
    for attendu in [
        MENTION_ETRANGER,
        "N° TVA client: DE123456789",
        "Pays: DE",
        NUMERO_SOCIETE,
    ] {
        assert!(
            avoir.split('|').any(|t| t == attendu),
            "avoir : « {attendu} » absent de {avoir}"
        );
    }
    assert!(!avoir.contains(MENTION_AUTOLIQUIDATION));
}

/// **AC-8, C-6-13** — la date lue est celle du document : une facture datée dans
/// l'inscription porte ses mentions et le N° TVA de la société ; son avoir, daté après la
/// fin de l'inscription, n'en porte aucun — mais garde le N° TVA et le pays du client
/// (identification, sans effet de TVA).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_avoir_lit_l_assujettissement_a_sa_propre_date(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), Some(d(2026, 3, 31))).await;
    let id = creer(
        &m,
        "2026-03-10",
        vec![ligne("Conseil à l'étranger", "500.00", "0", m.etranger)],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(facture.contains(MENTION_ETRANGER), "{facture}");
    assert!(facture.contains(NUMERO_SOCIETE), "{facture}");

    let (s, cn) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2026-04-10" }),
    )
    .await;
    assert!(s == 200 || s == 201, "avoir : {cn}");
    let avoir = texte(
        &pdf(
            &m,
            &format!("/api/v1/credit-notes/{}/pdf", cn["id"].as_i64().unwrap()),
        )
        .await,
    );
    assert!(!avoir.contains(MENTION_ETRANGER), "{avoir}");
    assert!(!avoir.contains(MENTION_AUTOLIQUIDATION), "{avoir}");
    assert!(!avoir.contains("N° TVA: "), "{avoir}");
    assert!(avoir.contains("N° TVA client: DE123456789"), "{avoir}");
    assert!(avoir.contains("Pays: DE"), "{avoir}");
}

/// **AC-4, C-6-11, M6** — une pièce codée d'exportation et de prestation à l'étranger, à une
/// date non assujettie : la validation réserve ses deux mentions comme si la date l'était.
/// Huit lignes (la place sans mention) sont refusées ; sept sont acceptées, et, une
/// inscription posée ensuite avec effet rétroactif, la facture se rend **sans refus**, ses
/// mentions imprimées.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_inscription_retroactive_ne_rend_aucune_facture_inimprimable(pool: MySqlPool) {
    let m = monter(&pool).await;
    let lignes = |n: usize| {
        (0..n)
            .map(|i| {
                let code = if i % 2 == 0 { m.export } else { m.etranger };
                ligne(&format!("Machine {i}"), "100.00", "0", code)
            })
            .collect::<Vec<_>>()
    };
    let huit = creer(&m, "2026-03-10", lignes(8)).await;
    let (s, v) = valider(&m, huit).await;
    assert_eq!(s, 400, "{v}");
    assert_eq!(code_erreur(&v), "INVOICE_LINES_DO_NOT_FIT_PDF", "{v}");

    let sept = creer(&m, "2026-03-10", lignes(7)).await;
    let (s, v) = valider(&m, sept).await;
    assert_eq!(s, 200, "{v}");
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{sept}/pdf")).await);
    assert!(facture.contains(MENTION_EXPORT), "{facture}");
    assert!(facture.contains(MENTION_ETRANGER), "{facture}");
}

/// **AC-3, AC-16** — un PDF figé est servi tel quel : après son gel, ce qui changerait son
/// rendu (l'inscription retirée : ni mention ni N° TVA de la société) ne le réécrit pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_pdf_fige_est_servi_tel_quel(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer(
        &m,
        "2026-03-10",
        vec![ligne("Machine", "900.00", "0", m.export)],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let chemin = format!("/api/v1/invoices/{id}/pdf");
    let premier = pdf(&m, &chemin).await;
    assert!(texte(&premier).contains(MENTION_EXPORT));
    sqlx::query("DELETE FROM vat_registrations WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let second = pdf(&m, &chemin).await;
    assert_eq!(
        kesh_qrbill::empreinte::empreinte(&premier),
        kesh_qrbill::empreinte::empreinte(&second),
        "le PDF figé ne se réécrit pas"
    );
}

// ---------------------------------------------------------------------------
// Story 85-6b1 — la mention d'autoliquidation suit la case
// ---------------------------------------------------------------------------

/// Un client allemand à numéro TVA, adresse complète, dans la langue `langue`
/// (`FR`, `DE`, `IT`, `EN`).
async fn client_de_en(m: &M, langue: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_street, address_building, address_postal_code, address_city, \
         address_country, vat_number, language) VALUES (?, 'Entreprise', 'Kunde Fiktiv GmbH', \
         TRUE, FALSE, 'Hauptstrasse', '1', '10115', 'Berlin', 'DE', 'DE123456789', ?) \
         RETURNING id",
    )
    .bind(m.c.seeded.company_id)
    .bind(langue)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}

/// Crée une facture au contact `contact`, la case à `case` (`None` : champ absent).
async fn creer_pour(
    m: &M,
    contact: i64,
    date: &str,
    lignes: Vec<Value>,
    case: Option<bool>,
) -> i64 {
    let mut corps = json!({ "contactId": contact, "date": date, "lines": lignes });
    if let Some(c) = case {
        corps["reverseCharge"] = json!(c);
    }
    let (s, b) = envoyer(&m.c, reqwest::Method::POST, "/api/v1/invoices", corps).await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

/// Crée l'avoir total de la facture `id` au jour `date` ; rend le texte de son PDF.
async fn avoir_de(m: &M, id: i64, date: &str) -> String {
    let (s, cn) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": date }),
    )
    .await;
    assert!(s == 200 || s == 201, "avoir : {cn}");
    texte(
        &pdf(
            m,
            &format!("/api/v1/credit-notes/{}/pdf", cn["id"].as_i64().unwrap()),
        )
        .await,
    )
}

/// **Story 85-6b1, AC-10, AC-11, AC-9 (mutation M6)** — la case figée cochée (proposée :
/// code à l'attribut, client allemand à numéro) imprime la mention dans la langue du
/// document, après celle du chiffre 221 : les quatre langues pour la facture ; l'avoir
/// et le rappel la reprennent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_case_cochee_imprime_l_autoliquidation_dans_la_langue_du_document(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    for (langue, attendu, etranger) in [
        ("FR", "Autoliquidation", MENTION_ETRANGER),
        (
            "DE",
            "Steuerschuldnerschaft des Leistungsempfängers",
            "Im Ausland erbrachte Leistung",
        ),
        ("IT", "inversione contabile", "Prestazione"),
        ("EN", "Reverse charge", "Supply"),
    ] {
        let contact = client_de_en(&m, langue).await;
        let id = creer_pour(
            &m,
            contact,
            "2026-03-10",
            vec![ligne("Licence", "500.00", "0", m.dedie)],
            None,
        )
        .await;
        let (s, v) = valider(&m, id).await;
        assert_eq!(s, 200, "{v}");
        assert_eq!(v["reverseCharge"], true, "{v}");
        let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
        let textes: Vec<&str> = facture.split('|').collect();
        let i = textes
            .iter()
            .position(|t| *t == attendu)
            .unwrap_or_else(|| panic!("{langue} : « {attendu} » absent de {facture}"));
        let j = textes
            .iter()
            .position(|t| t.starts_with(etranger))
            .unwrap_or_else(|| panic!("{langue} : mention 221 absente de {facture}"));
        assert!(j < i, "{langue} : l'autoliquidation après la mention 221");
        if langue == "FR" {
            let avoir = avoir_de(&m, id, "2026-03-20").await;
            assert!(
                avoir.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
                "avoir : {avoir}"
            );
        }
    }
}

/// **Story 85-6b1, AC-10** — le rappel d'une facture cochée porte la mention (même rendu
/// que la facture, `render_document`, la case de la facture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_rappel_d_une_facture_cochee_porte_la_mention(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Licence", "500.00", "0", m.dedie)],
        Some(true),
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let company = kesh_db::repositories::companies::find_by_id(&pool, m.c.seeded.company_id)
        .await
        .unwrap()
        .unwrap();
    // Revue de code P1 (L-5) : dans les quatre langues (la langue du rappel est un
    // paramètre du rendu).
    for (locale, attendu) in [
        (kesh_i18n::Locale::FrCh, MENTION_AUTOLIQUIDATION),
        (
            kesh_i18n::Locale::DeCh,
            "Steuerschuldnerschaft des Leistungsempfängers",
        ),
        (kesh_i18n::Locale::ItCh, "inversione contabile"),
        (kesh_i18n::Locale::EnCh, "Reverse charge"),
    ] {
        let rappel = kesh_api::routes::invoice_pdf_service::render_document(
            &pool,
            &bundle(),
            locale,
            &company,
            id,
            kesh_api::routes::invoice_pdf_service::PdfDocument::Reminder(
                kesh_api::routes::invoice_pdf_service::ReminderAmounts {
                    amount_settled: rust_decimal::Decimal::ZERO,
                    amount_due: rust_decimal::Decimal::new(50000, 2),
                    fees: rust_decimal::Decimal::ZERO,
                    level_number: 1,
                },
            ),
        )
        .await
        .expect("rappel rendu");
        let texte_du_rappel = texte(&rappel.bytes);
        assert!(
            texte_du_rappel.split('|').any(|t| t == attendu),
            "{locale:?} : {texte_du_rappel}"
        );
    }
}

/// **Story 85-6b1, AC-10, C-6b-2 (mutations M5, M10)** — la mention suit la case seule :
/// cochée sur une exportation (220, sans code dédié) à une date **non assujettie**, elle
/// s'imprime (et la mention 220, soumise à l'assujettissement, non) ; décochée malgré le
/// code dédié, elle ne s'imprime pas, ni sur l'avoir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_mention_suit_la_case_et_non_le_code_ni_l_assujettissement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Machine", "900.00", "0", m.export)],
        Some(true),
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(
        facture.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{facture}"
    );
    assert!(!facture.contains(MENTION_EXPORT), "{facture}");

    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Licence", "500.00", "0", m.dedie)],
        Some(false),
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(facture.contains(MENTION_ETRANGER), "{facture}");
    assert!(
        !facture.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{facture}"
    );
    let avoir = avoir_de(&m, id, "2026-03-20").await;
    assert!(
        !avoir.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{avoir}"
    );
}

/// **Story 85-6b1, AC-9** — une facture validée avant la story (case `NULL`) : son avoir
/// n'imprime aucune mention d'autoliquidation, même au code dédié.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_avoir_d_une_facture_sans_case_n_imprime_rien(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Licence", "500.00", "0", m.dedie)],
        None,
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    sqlx::query("UPDATE invoices SET reverse_charge = NULL WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let avoir = avoir_de(&m, id, "2026-03-20").await;
    assert!(avoir.contains(MENTION_ETRANGER), "{avoir}");
    assert!(
        !avoir.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{avoir}"
    );
}

/// **Story 85-6b1, AC-12, C-6b-11 (mutation M7)** — le contrôle de la validation réserve
/// la ligne de l'autoliquidation : pièce cochée de services dédiés (mentions 221 et
/// autoliquidation), une ligne de plus que la place refusée — la même pièce décochée, à
/// une mention, passe —, à la place acceptée et rendue ; pièce à suivre la proposition,
/// code dédié, client **suisse** (rien de proposé) : la ligne est réservée quand même
/// (prudence), et la pièce à la place se rend sans la mention.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_controle_de_capacite_reserve_l_autoliquidation(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let client_ch: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_street, address_building, address_postal_code, address_city, \
         address_country) VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, FALSE, \
         'Rue fictive', '1', '1000', 'Lausanne', 'CH') RETURNING id",
    )
    .bind(m.c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let lignes = |n: usize| {
        (0..n)
            .map(|i| ligne(&format!("Licence {i}"), "100.00", "0", m.dedie))
            .collect::<Vec<_>>()
    };
    const PLACE: usize = PLACE_AVEC_DEUX_MENTIONS;
    // Cochée : une ligne de plus que la place, refusée.
    let trop = creer_pour(&m, m.client_de, "2026-03-10", lignes(PLACE + 1), Some(true)).await;
    let (s, v) = valider(&m, trop).await;
    assert_eq!(s, 400, "{v}");
    assert_eq!(code_erreur(&v), "INVOICE_LINES_DO_NOT_FIT_PDF", "{v}");
    // Décochée, la même pièce passe : la ligne réservée est bien celle de la case.
    let decochee = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        lignes(PLACE + 1),
        Some(false),
    )
    .await;
    let (s, v) = valider(&m, decochee).await;
    assert_eq!(s, 200, "décochée, une mention de moins : {v}");
    // Cochée, à la place : acceptée et rendue.
    let juste = creer_pour(&m, m.client_de, "2026-03-10", lignes(PLACE), Some(true)).await;
    let (s, v) = valider(&m, juste).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{juste}/pdf")).await);
    assert!(facture.contains(MENTION_AUTOLIQUIDATION), "{facture}");
    // Prudence : à suivre la proposition, client suisse, code dédié — réservée.
    let prudence = creer_pour(&m, client_ch, "2026-03-10", lignes(PLACE + 1), None).await;
    let (s, v) = valider(&m, prudence).await;
    assert_eq!(s, 400, "la ligne est réservée par prudence : {v}");
    let prudence = creer_pour(&m, client_ch, "2026-03-10", lignes(PLACE), None).await;
    let (s, v) = valider(&m, prudence).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["reverseCharge"], false, "client suisse : rien de proposé");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{prudence}/pdf")).await);
    assert!(
        !facture.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{facture}"
    );
}

/// La place d'une pièce sans taux ni arrondi, à deux mentions (221 et autoliquidation) :
/// sept lignes (tableau des places du manuel, « deux mentions ») ; à une mention, huit.
const PLACE_AVEC_DEUX_MENTIONS: usize = 7;
