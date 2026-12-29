//! Correctif #2167 (et #2165, #2168) — l'escompte et la perte d'une facture dont
//! l'écriture de vente a été **recodée** entrent au décompte de TVA de la période
//! du solde, sans recodage ; leur annulation les en retire. **Par HTTP**.
//!
//! La vente est créée et validée par la route des factures, puis recodée par la
//! route du geste « attributs de ligne » (`PATCH /journal-entries/{id}/
//! line-attributes`), comme le ferait l'utilisateur ; le formulaire et la
//! concordance se lisent par leurs routes. Montage `common::tva` et
//! `common::decompte_tva` : société assujettie en méthode effective
//! trimestrielle (2025), codes créés par genre, chiffre, catégorie et
//! juridiction — aucun nom du jeu suisse. Les attendus sont calculés **à la
//! main** (commentaire à chaque cas), jamais relus du code. Fixtures fictives.
//!
//! - T1 à T3 : escompte et perte codés (lignes, formulaire, concordance), puis
//!   l'annulation qui ramène le formulaire à son état d'avant le solde ;
//! - T4 : annulation refusée quand la période du solde a été déposée depuis ;
//! - T5 : frais bancaires et reste d'arrondi, jamais codés ;
//! - T6 à T9 : les replis (vente non recodée, recodage partiel, code
//!   désactivé, période déposée avant le solde, code d'achat) ;
//! - T10 : une seule part, codée au code **de son taux** ;
//! - U6 (#2168, AC-14, AC-16) : la contre-passation d'une diminution seule
//!   dans sa période, au formulaire (235 à zéro, excédent au 200) et au fichier
//!   XML ;
//! - B1 à B6 : une facture d'avant les documents codés, à **deux taux sur un seul
//!   compte de produit** (une ligne de produit, une ligne de TVA par taux), se
//!   déclare en codant ses seules lignes de TVA, chacune avec sa base déclarée ;
//!   de même son avoir et son escompte ; codée d'un seul code, ou dans une
//!   période déposée, voici ce que Kesh dit et comment en sortir.

mod common;

use kesh_core::accounting::vat_chiffres::version_a_la_date;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::repositories::journal_entries;
use kesh_db::test_fixtures::{designate_rounding_account, disable_rounding_to_5_centimes};
use reqwest::Method;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::decompte_tva::{INSTANT, deposer_initial};
use common::tva::*;
use common::xml_tva::{chemin_xml, lignes_de_taux, requete, uid_valide, valeur};

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

/// Le montage d'un test.
struct M {
    c: Ctx,
    /// Code de vente suisse au taux normal.
    normal: i64,
    /// Code de vente suisse au taux réduit.
    reduit: i64,
    /// Code de vente suisse non imposable, chiffre 220.
    exonere: i64,
    /// Code d'achat (impôt préalable), chiffre 400.
    achat: i64,
    /// Produit au taux réduit.
    produit_reduit: i64,
    /// Produit à 0 %.
    produit_exonere: i64,
    /// Client des factures.
    client: i64,
}

impl M {
    fn compte(&self, numero: &str) -> i64 {
        self.c.seeded.accounts[numero]
    }
}

/// Société assujettie dès 2020, 2025 en effective trimestrielle, identifiant
/// valide (dépôt), horloge au 15 mars 2026 (l'année 2025 se dépose) ; TVA due
/// désignée sur le compte de rôle `VatPayable` ; escompte, perte et frais
/// bancaires sur la charge `4000`, compte d'arrondi désigné, arrondi à 5
/// centimes désactivé.
async fn monter(pool: &MySqlPool) -> M {
    let c = setup_a(pool, Some(instant(INSTANT))).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let reduit = code(pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await;
    let exonere = code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await;
    let achat = code(
        pool,
        cid,
        ("ACH", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let produit_reduit = nouveau_compte(pool, cid, "3200").await;
    let produit_exonere = nouveau_compte(pool, cid, "3400").await;
    let charge = c.seeded.accounts["4000"];
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_discount_account_id = ?, default_bad_debt_account_id = ?, \
         default_bank_fees_account_id = ? WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(charge)
    .bind(charge)
    .bind(charge)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    designate_rounding_account(pool, cid).await.unwrap();
    disable_rounding_to_5_centimes(pool, cid).await.unwrap();
    let (s, contact) = envoyer(
        &c,
        Method::POST,
        "/api/v1/contacts",
        json!({ "contactType": "Entreprise", "name": "Client fictif SA", "isClient": true }),
    )
    .await;
    assert_eq!(s, 201, "contact : {contact}");
    M {
        normal,
        reduit,
        exonere,
        achat,
        produit_reduit,
        produit_exonere,
        client: contact["id"].as_i64().unwrap(),
        c,
    }
}

/// Un compte de produit, sans rôle.
async fn nouveau_compte(pool: &MySqlPool, company_id: i64, numero: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, ?, 'Produit fictif', 'Revenue') RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une ligne de facture : (prix unitaire, taux, compte de produit).
type LigneFacture<'a> = (&'a str, &'a str, i64);

/// Crée et valide une facture au jour `date` ; rend `(facture, écriture de vente)`.
async fn facture(m: &M, date: &str, lignes: &[LigneFacture<'_>]) -> (i64, i64) {
    let lignes: Vec<Value> = lignes
        .iter()
        .map(|(prix, taux, compte)| {
            json!({ "description": "Prestation fictive", "quantity": "1",
                "unitPrice": prix, "vatRate": taux, "revenueAccountId": compte })
        })
        .collect();
    let (s, f) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "paymentTerms": null, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "facture : {f}");
    let id = f["id"].as_i64().unwrap();
    // Reprise de la 0.28.0 dans la branche des documents codés : une facture non
    // codée (d'avant l'Epic 85) ne se valide plus dans une année servie
    // (`VAT_CODE_REQUIRED`) ; elle se valide sans codes, comme dans les autres
    // tests de recodage (Story 85-4a), puis l'écriture de vente est recodée.
    valider_sans_codes(
        &m.c.pool,
        m.c.seeded.company_id,
        id,
        m.c.seeded.admin_user_id,
    )
    .await;
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    (id, f["journalEntryId"].as_i64().unwrap())
}

/// Une écriture lue par sa route.
async fn ecriture_lue(c: &Ctx, id: i64) -> Value {
    let (s, e) = get(c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{e}");
    e
}

/// L'identifiant de la ligne de `e` sur `compte`, au crédit `credit`.
fn ligne_au_credit(e: &Value, compte: i64, credit: &str) -> i64 {
    let credit: Decimal = credit.parse().unwrap();
    e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["accountId"] == json!(compte) && dec_de(&l["credit"]) == credit.normalize())
        .unwrap_or_else(|| panic!("ligne {compte} au crédit {credit} absente : {e}"))["id"]
        .as_i64()
        .unwrap()
}

/// Recode l'écriture `id` par le geste « attributs de ligne » : chaque
/// `(compte, crédit, attributs)` désigne une ligne et ses attributs.
async fn recoder(c: &Ctx, id: i64, lignes: &[(i64, &str, Value)]) {
    let e = ecriture_lue(c, id).await;
    let corps: Vec<Value> = lignes
        .iter()
        .map(|(compte, credit, vat)| {
            json!({ "lineId": ligne_au_credit(&e, *compte, credit), "vat": vat })
        })
        .collect();
    let (s, b) = envoyer(
        c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        json!({ "version": e["version"], "lines": corps }),
    )
    .await;
    assert_eq!(s, 200, "recodage : {b}");
}

/// Règle `montant` de la facture par la caisse, au jour `date`.
async fn regler(m: &M, id: i64, montant: &str, date: &str) {
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.compte("1000"),
            "amount": montant, "settledOn": date, "version": f["version"] }),
    )
    .await;
    assert_eq!(s, 200, "règlement : {b}");
}

/// Solde le reste de la facture (`nature`, au jour `date`) ; rend `(statut, corps)`.
async fn solder(m: &M, id: i64, nature: &str, date: &str) -> (u16, Value) {
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/write-off"),
        json!({ "nature": nature, "settledOn": date, "version": f["version"] }),
    )
    .await
}

/// Solde le reste (`200` exigé) ; rend l'écriture du solde, lue par sa route.
async fn solder_ok(m: &M, id: i64, nature: &str, date: &str) -> Value {
    let (s, b) = solder(m, id, nature, date).await;
    assert_eq!(s, 200, "solde : {b}");
    ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await
}

/// Le dernier règlement de la facture (le solde).
async fn dernier_reglement(c: &Ctx, id: i64) -> i64 {
    let (s, l) = get(c, &format!("/api/v1/invoices/{id}/settlements")).await;
    assert_eq!(s, 200, "{l}");
    l.as_array().unwrap().last().unwrap()["id"]
        .as_i64()
        .unwrap()
}

/// Annule le règlement `sid` de la facture ; rend `(statut, corps)`.
async fn annuler(c: &Ctx, id: i64, sid: i64) -> (u16, Value) {
    envoyer(
        c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await
}

/// Les lignes d'une écriture : `(compte, débit, crédit, attributs TVA)`, les
/// attributs étant `(code, rôle, groupe, base déclarée)`.
type LigneLue = (
    i64,
    Decimal,
    Decimal,
    Option<(i64, String, i64, Option<Decimal>)>,
);

fn lignes_de(e: &Value) -> Vec<LigneLue> {
    e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let vat = l.get("vat").filter(|v| !v.is_null()).map(|v| {
                (
                    v["codeId"].as_i64().unwrap(),
                    v["role"].as_str().unwrap().to_string(),
                    v["group"].as_i64().unwrap(),
                    v.get("baseAmount").filter(|b| !b.is_null()).map(dec_de),
                )
            });
            (
                l["accountId"].as_i64().unwrap(),
                dec_de(&l["debit"]),
                dec_de(&l["credit"]),
                vat,
            )
        })
        .collect()
}

/// Une ligne attendue sans code.
fn sans_code(compte: i64, debit: Decimal, credit: Decimal) -> LigneLue {
    (compte, debit.normalize(), credit.normalize(), None)
}

/// Une ligne de TVA due attendue au débit, codée.
fn tva_codee(c: &Ctx, debit: Decimal, code: i64, groupe: i64, base: Decimal) -> LigneLue {
    (
        c.tva_due,
        debit.normalize(),
        Decimal::ZERO,
        Some((code, "tax".to_string(), groupe, Some(base.normalize()))),
    )
}

/// Le formulaire d'une période (`200` exigé).
async fn formulaire(c: &Ctx, period: u32) -> Value {
    let (s, f) = get(c, &format!("/api/v1/vat-periods/2025/{period}/form")).await;
    assert_eq!(s, 200, "{f}");
    f
}

/// Le montant d'un chiffre de `figures`.
fn chiffre(f: &Value, b: u16) -> Decimal {
    f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["box"] == json!(b))
        .map(|x| dec_de(&x["amount"]))
        .unwrap_or_else(|| panic!("chiffre {b} absent : {f}"))
}

/// Les lignes par taux **non nulles** : `(box, taux, base, impôt)`, triées.
fn ventes_par_taux(f: &Value) -> Vec<(u64, Decimal, Decimal, Decimal)> {
    let mut v: Vec<_> = f["suppliesPerRate"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["box"].as_u64().unwrap(),
                dec_de(&l["rate"]),
                dec_de(&l["base"]),
                dec_de(&l["tax"]),
            )
        })
        .filter(|l| !l.2.is_zero() || !l.3.is_zero())
        .collect();
    v.sort();
    v
}

/// Chiffres et totaux de T3, comparés par valeur (l'échelle des chaînes
/// décimales varie : `0` et `0.0000`).
type Comparables = (
    Vec<(u64, Decimal)>,
    Vec<(String, Decimal)>,
    Vec<(u64, Decimal, Decimal, Decimal)>,
);

/// Ce que T3 compare : `figures`, `totals` et les lignes par taux non nulles.
fn chiffres_comparables(f: &Value) -> Comparables {
    let figures = f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x["box"].as_u64().unwrap(), dec_de(&x["amount"])))
        .collect();
    let totals = f["totals"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), dec_de(v)))
        .collect();
    (figures, totals, ventes_par_taux(f))
}

/// Le chiffre de vente d'une catégorie en 2025.
fn chiffre_de_vente(cat: &str) -> u64 {
    u64::from(
        version_a_la_date(d(2025, 6, 1))
            .and_then(|v| v.chiffre_de_vente(cat))
            .expect("chiffre de vente daté"),
    )
}

/// La concordance d'une période (`200` exigé).
async fn concordance(c: &Ctx, period: u32) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-periods/2025/{period}/concordance")).await;
    assert_eq!(s, 200, "{b}");
    b
}

/// Les écarts `UNCODED_LINE_ON_VAT_ACCOUNT` de la concordance, par ligne.
fn lignes_sans_code(b: &Value) -> Vec<i64> {
    b["discrepancies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "UNCODED_LINE_ON_VAT_ACCOUNT")
        .map(|e| e["lineId"].as_i64().unwrap())
        .collect()
}

/// Les identifiants des lignes d'une écriture.
fn ids_des_lignes(e: &Value) -> Vec<i64> {
    e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_i64().unwrap())
        .collect()
}

/// La facture de T1 : 1000.00 à 8,1 % (TVA 81.00), 500.00 à 2,6 % (TVA
/// 13.00), 200.00 à 0 % — TTC 1794.00 —, du 10 février 2025, recodée ligne
/// par ligne (bases et TVA par taux, le 0 % au code 220).
async fn facture_recodee(m: &M) -> (i64, i64) {
    let (id, vente) = facture(
        m,
        "2025-02-10",
        &[
            ("1000.00", "8.10", m.compte("3000")),
            ("500.00", "2.60", m.produit_reduit),
            ("200.00", "0.00", m.produit_exonere),
        ],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 2)),
            (m.produit_exonere, "200.00", vat(m.exonere, "base", 3)),
        ],
    )
    .await;
    (id, vente)
}

/// T1 : réglée de 1614.60 en mars, escompte du reste, 179.40 (10 % du TTC), le
/// 12 mai. À la main : part à 8,1 % = 179.40 × 81 / 1794 = 8.10 de TVA, base
/// 179.40 × 1000 / 1794 = 100.00 ; part à 2,6 % = 1.30 de TVA, base 50.00 ;
/// nature = 179.40 − 9.40 = 170.00 (la part à 0 %, 20.00, y reste).
async fn escompte_t1(m: &M, id: i64) -> Value {
    regler(m, id, "1614.60", "2025-03-01").await;
    solder_ok(m, id, "discount", "2025-05-12").await
}

// ---------------------------------------------------------------------------
// T1, T3 — escompte codé, puis annulé
// ---------------------------------------------------------------------------

/// T1 (#2165-1 et 2 ; AC-2, AC-3, AC-8) — les lignes de l'écriture du solde
/// reprennent les codes des lignes `tax` de la vente, groupes 1 et 2, bases
/// déclarées = bases des parts ; le formulaire du T2 porte l'escompte au 235 et
/// en diminution de chaque taux ; aucune ligne sans code à la concordance ; rien
/// pour la ligne à 0 %.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t1_un_escompte_entre_au_decompte_de_sa_periode(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(e["entryDate"], "2025-05-12");
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(170.00), dec!(0)),
            tva_codee(&m.c, dec!(8.10), m.normal, 1, dec!(100.00)),
            tva_codee(&m.c, dec!(1.30), m.reduit, 2, dec!(50.00)),
            sans_code(m.compte("1100"), dec!(0), dec!(179.40)),
        ]
    );

    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 235), dec!(150));
    assert_eq!(chiffre(&f, 200), dec!(0));
    assert_eq!(
        chiffre(&f, 220),
        dec!(0),
        "AC-8 : la part à 0 % n'y est pas"
    );
    assert_eq!(chiffre(&f, 289), dec!(150));
    assert_eq!(chiffre(&f, 299), dec!(-150));
    let mut attendu = vec![
        (
            chiffre_de_vente("normal"),
            dec!(8.1),
            dec!(-100),
            dec!(-8.1),
        ),
        (
            chiffre_de_vente("reduced"),
            dec!(2.6),
            dec!(-50),
            dec!(-1.3),
        ),
    ];
    attendu.sort();
    assert_eq!(ventes_par_taux(&f), attendu);
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(-9.4));
    let b = concordance(&m.c, 2).await;
    assert!(lignes_sans_code(&b).is_empty(), "AC-3 : {b}");
    assert_eq!(dec_de(&b["difference"]["taxDue"]), dec!(0), "{b}");
}

/// T3 (#2165-3, #2168 ; AC-4, AC-12) — l'annulation contre-passe l'écriture du
/// solde à sa date, codes recopiés ; le formulaire du T2 a les mêmes chiffres
/// qu'avant le solde (une vente du T2, 400.00 à 8,1 %, le rend non vide).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t3_l_annulation_ramene_le_decompte_a_l_etat_d_avant_le_solde(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    saisir(&m.c, vente(&m.c, "2025-04-20", m.normal, "400.00", "32.40")).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let avant = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&avant, 200), dec!(400), "montage");
    let solde = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_ne!(
        chiffres_comparables(&formulaire(&m.c, 2).await),
        chiffres_comparables(&avant),
        "le solde change le décompte"
    );

    let (s, b) = annuler(&m.c, id, dernier_reglement(&m.c, id).await).await;
    assert_eq!(s, 200, "annulation : {b}");
    let contre = ecriture_lue(&m.c, b["reversalJournalEntryId"].as_i64().unwrap()).await;
    assert_eq!(contre["entryDate"], "2025-05-12", "datée du solde");
    let miroir: Vec<LigneLue> = lignes_de(&solde)
        .into_iter()
        .map(|(compte, debit, credit, vat)| (compte, credit, debit, vat))
        .collect();
    let mut lues = lignes_de(&contre);
    let mut attendues = miroir;
    lues.sort_by_key(|l| (l.0, l.1, l.2));
    attendues.sort_by_key(|l| (l.0, l.1, l.2));
    assert_eq!(lues, attendues, "codes, rôles, groupes, bases recopiés");

    let apres = formulaire(&m.c, 2).await;
    assert_eq!(chiffres_comparables(&apres), chiffres_comparables(&avant));
    assert_eq!(chiffre(&apres, 235), dec!(0));
}

// ---------------------------------------------------------------------------
// T2 — perte sur débiteur
// ---------------------------------------------------------------------------

/// T2 (AC-2, AC-3) — perte sur débiteur après un règlement partiel de la moitié.
/// Facture 1000.00 à 8,1 % et 500.00 à 2,6 %, TTC 1594.00, réglée de 797.00 ;
/// perte de 797.00 le 15 août. À la main : 8,1 % → TVA 40.50, base 500.00 ;
/// 2,6 % → TVA 6.50, base 250.00 ; nature 750.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t2_une_perte_apres_un_reglement_partiel(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture(
        &m,
        "2025-02-10",
        &[
            ("1000.00", "8.10", m.compte("3000")),
            ("500.00", "2.60", m.produit_reduit),
        ],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 2)),
        ],
    )
    .await;
    regler(&m, id, "797.00", "2025-04-01").await;
    let e = solder_ok(&m, id, "bad_debt", "2025-08-15").await;
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(750.00), dec!(0)),
            tva_codee(&m.c, dec!(40.50), m.normal, 1, dec!(500.00)),
            tva_codee(&m.c, dec!(6.50), m.reduit, 2, dec!(250.00)),
            sans_code(m.compte("1100"), dec!(0), dec!(797.00)),
        ]
    );
    let f = formulaire(&m.c, 3).await;
    assert_eq!(chiffre(&f, 235), dec!(750));
    assert_eq!(chiffre(&f, 200), dec!(0));
    let mut attendu = vec![
        (
            chiffre_de_vente("normal"),
            dec!(8.1),
            dec!(-500),
            dec!(-40.5),
        ),
        (
            chiffre_de_vente("reduced"),
            dec!(2.6),
            dec!(-250),
            dec!(-6.5),
        ),
    ];
    attendu.sort();
    assert_eq!(ventes_par_taux(&f), attendu);
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(-47));
    assert!(lignes_sans_code(&concordance(&m.c, 3).await).is_empty());
}

// ---------------------------------------------------------------------------
// T4 — annulation refusée après le dépôt de la période du solde
// ---------------------------------------------------------------------------

/// T4 (#2165-4, AC-4) — l'escompte codé du T2, puis le dépôt du T2 :
/// l'annulation est refusée `409 VAT_PERIOD_FILED`, rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t4_annulation_refusee_quand_la_periode_du_solde_est_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    escompte_t1(&m, id).await;
    deposer_initial(&m.c, 2).await;
    let compter = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let ecritures = compter("SELECT COUNT(*) FROM journal_entries").await;
    let reglements = compter("SELECT COUNT(*) FROM invoice_settlements").await;

    let (s, b) = annuler(&m.c, id, dernier_reglement(&m.c, id).await).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    assert_eq!(
        compter("SELECT COUNT(*) FROM journal_entries").await,
        ecritures
    );
    assert_eq!(
        compter("SELECT COUNT(*) FROM invoice_settlements").await,
        reglements
    );
}

// ---------------------------------------------------------------------------
// T5 — frais bancaires et reste d'arrondi
// ---------------------------------------------------------------------------

/// T5 (#2165-5, AC-7) — sur des ventes recodées, des frais bancaires (5.00) puis,
/// sur une autre facture, un reste d'arrondi (0.03) : aucune ligne codée ; le
/// formulaire et la concordance du T2 ne changent pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t5_frais_bancaires_et_reste_d_arrondi_jamais_codes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (x, _) = facture_recodee(&m).await;
    let (y, _) = facture_recodee(&m).await;
    regler(&m, x, "1789.00", "2025-03-01").await;
    regler(&m, y, "1793.97", "2025-03-01").await;
    let (f_avant, b_avant) = (formulaire(&m.c, 2).await, concordance(&m.c, 2).await);

    let frais = solder_ok(&m, x, "bank_fees", "2025-05-12").await;
    let arrondi = solder_ok(&m, y, "rounding", "2025-05-13").await;
    for e in [&frais, &arrondi] {
        assert!(lignes_de(e).iter().all(|l| l.3.is_none()), "{e}");
    }
    let (f_apres, b_apres) = (formulaire(&m.c, 2).await, concordance(&m.c, 2).await);
    assert_eq!(f_apres["figures"], f_avant["figures"]);
    assert_eq!(f_apres["totals"], f_avant["totals"]);
    assert_eq!(f_apres["lines"], f_avant["lines"]);
    assert_eq!(b_apres["discrepancies"], b_avant["discrepancies"]);
    assert_eq!(b_apres["difference"], b_avant["difference"]);
}

// ---------------------------------------------------------------------------
// T6 à T9 — les replis
// ---------------------------------------------------------------------------

/// L'écriture d'un escompte non codé de T1 (le repli) : celle de la 0.27.0.
fn repli_t1(m: &M) -> Vec<LigneLue> {
    vec![
        sans_code(m.compte("4000"), dec!(170.00), dec!(0)),
        sans_code(m.c.tva_due, dec!(8.10), dec!(0)),
        sans_code(m.c.tva_due, dec!(1.30), dec!(0)),
        sans_code(m.compte("1100"), dec!(0), dec!(179.40)),
    ]
}

/// T6 (AC-6) — vente non recodée : l'écriture du solde est le repli, et la
/// concordance signale ses deux lignes de TVA due sans code (comportement de la
/// 0.27.0) ; recodage partiel (une seule des deux lignes `tax`) : repli.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t6_vente_non_recodee_ou_recodee_en_partie_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let lignes = [
        ("1000.00", "8.10", m.compte("3000")),
        ("500.00", "2.60", m.produit_reduit),
        ("200.00", "0.00", m.produit_exonere),
    ];
    let (id, _) = facture(&m, "2025-02-10", &lignes).await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
    let ids = ids_des_lignes(&e);
    let sans = lignes_sans_code(&concordance(&m.c, 2).await);
    assert!(
        sans.contains(&ids[1]) && sans.contains(&ids[2]),
        "{sans:?} / {ids:?}"
    );

    // Recodage partiel : la seule ligne de TVA à 2,6 %, la première de la vente
    // (un appariement qui ne compterait pas les lignes la prendrait pour la
    // vente entière).
    let (id, vente) = facture(&m, "2025-02-10", &lignes).await;
    recoder(
        &m.c,
        vente,
        &[
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 1)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 1)),
        ],
    )
    .await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m), "recodage partiel");
}

/// T7 (AC-1 b, AC-6) — vente recodée, puis son code au taux normal désactivé
/// avant le solde (rang 2, `CodeInactive`) : le solde réussit, non codé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_code_desactive_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.normal)
        .execute(&pool)
        .await
        .unwrap();
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// T7 bis (revue P1, R1-4 ; AC-1 b, AC-6) — vente recodée, puis la société
/// **désinscrite** au 31 mars 2025 (le solde du 12 mai tombe hors inscription,
/// rang 3, `NotRegistered`) : le solde réussit, non codé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_bis_date_du_solde_non_assujettie_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2025-03-31' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// T7 ter (revue P1, R1-4 ; AC-1 b, AC-6) — vente de 2025 recodée, l'année 2026
/// réglée en **TDFN** (une ligne de TVA y est refusée, rang 5,
/// `TaxLineNotAllowed`) ; escompte du reste le 10 février 2026 : le solde
/// réussit, non codé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_ter_annee_du_solde_en_tdfn_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2026-02-10").await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// T7 quater (revue de l'Epic 85, garde « Servi » ; AC-1 b, AC-6) — document
/// **non codé** dont l'écriture de vente est recodée, l'année 2025 passée en
/// méthode effective à **contre-prestations reçues** avant le solde. Depuis
/// 87-1a (AC-8), cette année est **servie** : le solde reprend les codes de la
/// vente, au rôle `tax` (la facture, écrite en convenu, n'a aucun différé), sans
/// avertissement — la v0.29.0, où elle ne l'était pas, attendait le repli et
/// `origin_not_coded`. Le repli d'une année non servie reste tenu par
/// `t7_ter_annee_du_solde_en_tdfn_repli` — qui tient le **repli**, non la garde
/// `servi` : hors année servie, les contrôles de fond (rangs 3 et 5) replient
/// déjà (Story 87-6a1, AC-7). Ce test est le témoin positif de la garde : la
/// mutation `servi = false` le fait rougir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_quater_annee_en_contre_prestations_recues_servie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    sqlx::query(
        "UPDATE vat_years SET consideration = 'received', received_authorized_on = ?, \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2025",
    )
    .bind(d(2024, 12, 1))
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    regler(&m, id, "1614.60", "2025-03-01").await;
    let (s, b) = solder(&m, id, "discount", "2025-05-12").await;
    assert_eq!(s, 200, "solde : {b}");
    // #2186 : la part à 0 % est signalée, le compte de la nature étant une charge.
    assert_eq!(
        b["warnings"],
        part_non_reportee("untaxed_part", &[m.exonere]),
        "{b}"
    );
    let e = ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await;
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(170.00), dec!(0)),
            tva_codee(&m.c, dec!(8.10), m.normal, 1, dec!(100.00)),
            tva_codee(&m.c, dec!(1.30), m.reduit, 2, dec!(50.00)),
            sans_code(m.compte("1100"), dec!(0), dec!(179.40)),
        ]
    );
}

/// T7 sexies (jonction des Epics 86 et 87) — le témoin **non servi** : vente de
/// 2025 recodée, l'année 2026 réglée en **TDFN selon les contre-prestations
/// reçues**, la seule combinaison d'une année réglée en TDFN que Kesh ne sert
/// pas ; escompte du reste le 10 février 2026 : repli sans code. L'étape 1
/// (document non codé) conclut d'abord et n'avertit qu'en méthode effective.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_sexies_annee_du_solde_en_tdfn_recue_non_servie_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Received,
            received_authorized_on: Some(d(2025, 12, 1)),
            afc_reference: Some("Décision fictive".into()),
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let (s, b) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "solde : {b}");
    assert_eq!(b["warnings"], json!([]), "{b}");
    let e = ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// Une facture non codée de deux lignes de 0.0056, à 90 % et à 95 % ; rend
/// `(facture, écriture de vente)`.
async fn facture_de_deux_petites_parts(m: &M) -> (i64, i64) {
    for (categorie, taux) in [("fictif-a", "90.00"), ("fictif-b", "95.00")] {
        let (s, b) = envoyer(
            &m.c,
            Method::POST,
            "/api/v1/vat-rates",
            json!({ "category": categorie, "rate": taux, "validFrom": "2020-01-01" }),
        )
        .await;
        assert_eq!(s, 201, "taux : {b}");
    }
    let ventes = m.compte("3000");
    let (id, vente) = facture(
        m,
        "2025-02-10",
        &[
            ("0.0056", "90.00", ventes),
            ("0.0056", "95.00", m.produit_reduit),
        ],
    )
    .await;
    (id, vente)
}

/// La même, vente recodée en entier.
async fn facture_recodee_a_deux_petites_parts(m: &M) -> i64 {
    let (id, vente) = facture_de_deux_petites_parts(m).await;
    let ventes = m.compte("3000");
    // Les deux lignes de TVA ont le même crédit : elles se désignent par leur
    // rang, non par `recoder` (compte et montant).
    let e = ecriture_lue(&m.c, vente).await;
    let tva: Vec<Value> = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["accountId"] == json!(m.c.tva_due))
        .map(|l| l["id"].clone())
        .collect();
    assert_eq!(tva.len(), 2, "une ligne de TVA par taux : {e}");
    let (s, b) = envoyer(
        &m.c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{vente}/line-attributes"),
        json!({ "version": e["version"], "lines": [
            { "lineId": ligne_au_credit(&e, ventes, "0.0056"), "vat": vat(m.normal, "base", 1) },
            { "lineId": tva[0], "vat": vat(m.normal, "tax", 1) },
            { "lineId": ligne_au_credit(&e, m.produit_reduit, "0.0056"),
              "vat": vat(m.reduit, "base", 2) },
            { "lineId": tva[1], "vat": vat(m.reduit, "tax", 2) },
        ] }),
    )
    .await;
    assert_eq!(s, 200, "recodage : {b}");
    id
}

/// Reprise de la v0.29.0 (règle a du solde) — solde **sans ventilation** : aucune
/// base non nulle au prorata, mais une TVA non nulle, ce qu'admet un taux de la
/// société de plus de 50 % sur des bases de moins d'un centime. L'année du solde
/// n'est pas servie (TDFN selon les contre-prestations reçues, la méthode
/// effective en reçu l'étant depuis 87-1a) : le repli reste sans code, même si
/// l'écriture de vente est recodée. À la main : 0.0056 à 90 %
/// et 0.0056 à 95 % (TVA 0.01 à chaque taux), TTC 0.0312 ; réglé 0.01, reste
/// 0.0212 ; à chaque taux, base 0.0056 × 0.0212 / 0.0312 = 0.0038 → 0.00 et TVA
/// 0.01 × 0.0212 / 0.0312 = 0.0068 → 0.01 ; fraction de centime 0.0012.
/// Le recodage de #2167 ne se décide qu'avec une ventilation : recoder ce repli
/// rendait un `500` avant la jonction des Epics 86 et 87.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_sans_ventilation_jamais_recode_en_annee_non_servie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_recodee_a_deux_petites_parts(&m).await;
    sqlx::query(
        "UPDATE vat_years SET method = 'net_tax_rate', periodicity = 'half_yearly', \
         consideration = 'received', received_authorized_on = ?, \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2025",
    )
    .bind(d(2024, 12, 1))
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    regler(&m, id, "0.01", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    let tva: Vec<LigneLue> = lignes_de(&e)
        .into_iter()
        .filter(|l| l.0 == m.c.tva_due)
        .collect();
    assert_eq!(
        tva,
        vec![sans_code(m.c.tva_due, dec!(0.01), Decimal::ZERO); 2],
        "TVA corrigée sans code : {e}"
    );
}

/// Définit un taux propre à la société, sous la catégorie `fictif-b`.
async fn taux_propre(m: &M, taux: &str) {
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/vat-rates",
        json!({ "category": "fictif-b", "rate": taux, "validFrom": "2020-01-01" }),
    )
    .await;
    assert_eq!(s, 201, "taux : {b}");
}

/// Une facture non codée de 100.00 à 8,1 % et d'une ligne `(net, taux, TVA)`, dont
/// la vente est recodée en entier.
async fn facture_recodee_a_deux_parts(m: &M, (net, taux, tva): (&str, &str, &str)) -> i64 {
    let ventes = m.compte("3000");
    let (id, vente) = facture(
        m,
        "2025-02-10",
        &[("100.00", "8.10", ventes), (net, taux, m.produit_reduit)],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (ventes, "100.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "8.10", vat(m.normal, "tax", 1)),
            (m.produit_reduit, net, vat(m.reduit, "base", 2)),
            (m.c.tva_due, tva, vat(m.reduit, "tax", 2)),
        ],
    )
    .await;
    id
}

/// Ce qu'un refus ne doit pas toucher : écritures, lignes d'écriture, règlements,
/// audit, version de la facture.
async fn etat_des_livres(pool: &MySqlPool, id: i64) -> (i64, i64, i64, i64, i32) {
    sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM journal_entries), \
                (SELECT COUNT(*) FROM journal_entry_lines), \
                (SELECT COUNT(*) FROM invoice_settlements), \
                (SELECT COUNT(*) FROM audit_log), \
                (SELECT version FROM invoices WHERE id = ?)",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Le solde est refusé (`400 INVALID_INPUT`), le message nomme la facture et le
/// taux, et rien n'est écrit.
async fn refus_d_une_part_sans_base(m: &M, id: i64) {
    let avant = etat_des_livres(&m.c.pool, id).await;
    for nature in ["discount", "bad_debt"] {
        let (s, b) = solder(m, id, nature, "2025-05-12").await;
        assert_eq!(s, 400, "solde : {b}");
        assert_eq!(b["error"]["code"], "INVALID_INPUT", "{b}");
        let message = b["error"]["message"].as_str().unwrap();
        let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
        let numero = f["invoiceNumber"].as_str().unwrap();
        assert!(message.contains(numero), "{numero} : {message}");
        assert!(message.contains("95 %"), "{message}");
    }
    assert_eq!(etat_des_livres(&m.c.pool, id).await, avant, "rien d'écrit");
}

/// Encaisse au centime le reste de 75.6856 : la facture est payée.
async fn encaisser_le_reste(m: &M, id: i64) {
    regler(m, id, "75.69", "2025-05-12").await;
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert!(!f["paidAt"].is_null(), "facture payée : {f}");
}

/// L'avoir d'une facture réglée en partie : refusé, puis passé une fois le règlement
/// annulé.
async fn avoir_apres_annulation(m: &M, id: i64) {
    let avoir = json!({ "invoiceId": id, "date": "2025-05-12" });
    let (s, b) = envoyer(&m.c, Method::POST, "/api/v1/credit-notes", avoir.clone()).await;
    assert_eq!(s, 409, "avoir d'une facture réglée en partie : {b}");
    assert_eq!(b["error"]["code"], "CREDIT_NOTE_INVOICE_SETTLED", "{b}");
    let sid = dernier_reglement(&m.c, id).await;
    let (s, b) = annuler(&m.c, id, sid).await;
    assert_eq!(s, 200, "annulation du règlement : {b}");
    let (s, b) = envoyer(&m.c, Method::POST, "/api/v1/credit-notes", avoir).await;
    assert_eq!(s, 201, "avoir : {b}");
}

/// #2260 — vente recodée en entier, année **servie**, dont une part a une base
/// de moins d'un centime : au prorata du reste (75.6856 sur 108.1156), sa base
/// 0.0056 tombe à 0.00 et sa TVA reste à 0.01. Le solde est refusé sans rien
/// écrire, au lieu d'un `500`. Un avoir demande d'abord l'annulation du
/// règlement : c'est la règle de toute facture réglée, même en partie.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_d_une_part_sans_base_refuse_puis_avoir(pool: MySqlPool) {
    let m = monter(&pool).await;
    taux_propre(&m, "95.00").await;
    let id = facture_recodee_a_deux_parts(&m, ("0.0056", "95.00", "0.01")).await;
    regler(&m, id, "32.43", "2025-03-01").await;
    refus_d_une_part_sans_base(&m, id).await;
    avoir_apres_annulation(&m, id).await;
}

/// #2260 — la même facture se solde par l'encaissement du reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_d_une_part_sans_base_refuse_puis_encaissement(pool: MySqlPool) {
    let m = monter(&pool).await;
    taux_propre(&m, "95.00").await;
    let id = facture_recodee_a_deux_parts(&m, ("0.0056", "95.00", "0.01")).await;
    regler(&m, id, "32.43", "2025-03-01").await;
    refus_d_une_part_sans_base(&m, id).await;
    encaisser_le_reste(&m, id).await;
}

/// Une facture qui porte elle-même ses codes, validée : lignes `(prix, taux, code)`.
async fn facture_codee(m: &M, lignes: &[(&str, &str, i64)]) -> i64 {
    let lignes: Vec<Value> = lignes
        .iter()
        .map(|(prix, taux, code)| {
            json!({ "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
                "vatRate": taux, "revenueAccountId": m.compte("3000"), "vatCodeId": code })
        })
        .collect();
    let (s, f) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2025-02-10", "paymentTerms": null,
            "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "facture : {f}");
    let id = f["id"].as_i64().unwrap();
    let chemin = format!("/api/v1/invoices/{id}/validate");
    let (s, b) = envoyer(&m.c, Method::POST, &chemin, json!({})).await;
    assert_eq!(s, 200, "validation : {b}");
    id
}

/// Un code de vente suisse de la catégorie `categorie`.
async fn code_propre(m: &M, nom: &str, categorie: &str) -> i64 {
    code(
        &m.c.pool,
        m.c.seeded.company_id,
        (nom, "CH"),
        "sale",
        None,
        Some(categorie),
    )
    .await
}

/// #2260 — la facture qui porte elle-même ses codes : le même refus, non
/// `SALE_VAT_NOT_FOUND`, puis les deux mêmes issues.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_d_une_part_sans_base_refuse_sur_une_facture_codee(pool: MySqlPool) {
    let m = monter(&pool).await;
    taux_propre(&m, "95.00").await;
    let propre = code_propre(&m, "FB", "fictif-b").await;
    let lignes = [("100.00", "8.10", m.normal), ("0.0056", "95.00", propre)];
    let encaissee = facture_codee(&m, &lignes).await;
    regler(&m, encaissee, "32.43", "2025-03-01").await;
    refus_d_une_part_sans_base(&m, encaissee).await;
    encaisser_le_reste(&m, encaissee).await;

    let creditee = facture_codee(&m, &lignes).await;
    regler(&m, creditee, "32.43", "2025-03-01").await;
    refus_d_une_part_sans_base(&m, creditee).await;
    avoir_apres_annulation(&m, creditee).await;
}

/// #2260 — **toutes** les bases à zéro (deux lignes de 0.0056, à 90 % et à 95 %) :
/// aucune ventilation, et pourtant le même refus en année servie, sur une facture
/// codée comme sur une vente recodée. L'année non servie garde son solde sans code
/// (`solde_sans_ventilation_jamais_recode_en_annee_non_servie`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_sans_aucune_base_refuse_en_annee_servie(pool: MySqlPool) {
    let m = monter(&pool).await;
    // Pose les taux 90 et 95 %.
    let recodee = facture_recodee_a_deux_petites_parts(&m).await;
    regler(&m, recodee, "0.01", "2025-03-01").await;
    refus_d_une_part_sans_base(&m, recodee).await;

    let a = code_propre(&m, "FA", "fictif-a").await;
    let b = code_propre(&m, "FB", "fictif-b").await;
    let codee = facture_codee(&m, &[("0.0056", "90.00", a), ("0.0056", "95.00", b)]).await;
    regler(&m, codee, "0.01", "2025-03-01").await;
    refus_d_une_part_sans_base(&m, codee).await;
}

/// #2260 — le même arrondi sur une vente **non codée**, en année servie : le solde
/// s'écrit sans code, comme avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_sans_base_d_une_vente_non_codee_inchange(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_de_deux_petites_parts(&m).await;
    regler(&m, id, "0.01", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_eq!(
        tva_du_solde(&m, &e),
        vec![sans_code(m.c.tva_due, dec!(0.01), Decimal::ZERO); 2],
        "{e}"
    );
}

/// #2260 — la limite connue : règlement partiel dans un exercice **clos**, perte
/// l'année suivante. Le solde est refusé, et l'avoir aussi, parce que le règlement
/// ne s'annule plus. Restent l'encaissement, ou la réouverture de l'exercice puis
/// l'annulation du règlement et l'avoir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_d_une_part_sans_base_apres_un_exercice_clos(pool: MySqlPool) {
    let m = monter(&pool).await;
    taux_propre(&m, "95.00").await;
    let encaissee = facture_recodee_a_deux_parts(&m, ("0.0056", "95.00", "0.01")).await;
    regler(&m, encaissee, "32.43", "2025-03-01").await;
    let id = facture_recodee_a_deux_parts(&m, ("0.0056", "95.00", "0.01")).await;
    regler(&m, id, "32.43", "2025-03-01").await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::Effective,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::Quarterly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    // 2025 se clôt, 2026 s'ouvre (le montage n'a qu'un exercice, de 2020 à 2030).
    for sql in [
        "UPDATE fiscal_years SET end_date = '2025-12-31', status = 'Closed'",
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         SELECT company_id, 'Exercice fictif 2026', '2026-01-01', '2026-12-31', 'Open' \
         FROM fiscal_years",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }

    for facture in [encaissee, id] {
        let (s, b) = solder(&m, facture, "bad_debt", "2026-02-10").await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (400, Some("INVALID_INPUT")),
            "{b}"
        );
    }
    let sid = dernier_reglement(&m.c, id).await;
    let (s, b) = annuler(&m.c, id, sid).await;
    assert_eq!(b["error"]["code"], "FISCAL_YEAR_CLOSED", "{s} {b}");
    let avoir = json!({ "invoiceId": id, "date": "2026-02-10" });
    let (s, b) = envoyer(&m.c, Method::POST, "/api/v1/credit-notes", avoir.clone()).await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], "CREDIT_NOTE_INVOICE_SETTLED", "{b}");

    // Première issue : le reste s'encaisse en 2026, 2025 toujours clos.
    regler(&m, encaissee, "75.69", "2026-02-10").await;
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{encaissee}")).await;
    assert!(!f["paidAt"].is_null(), "facture payée : {f}");

    // Seconde issue : 2025 rouvert, le règlement s'annule et l'avoir passe.
    let clos: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE status = 'Closed'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/fiscal-years/{clos}/reopen"),
        json!({ "motif": "Annuler un règlement fictif" }),
    )
    .await;
    assert_eq!(s, 200, "réouverture : {b}");
    let (s, b) = annuler(&m.c, id, sid).await;
    assert_eq!(s, 200, "annulation du règlement : {b}");
    let (s, b) = envoyer(&m.c, Method::POST, "/api/v1/credit-notes", avoir).await;
    assert_eq!(s, 201, "avoir : {b}");
}

/// #2260 — les deux autres issues, hors du message : la vente dont on retire les
/// codes TVA (période ouverte, non déclarée) se solde sans code ; un reste de moins
/// de 5 centimes se solde en reste d'arrondi, sans toucher à la TVA.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_d_une_part_sans_base_les_deux_autres_issues(pool: MySqlPool) {
    let m = monter(&pool).await;
    // Pose les taux 90 et 95 %.
    let petite = facture_recodee_a_deux_petites_parts(&m).await;
    regler(&m, petite, "0.01", "2025-03-01").await;
    refus_d_une_part_sans_base(&m, petite).await;
    let e = solder_ok(&m, petite, "rounding", "2025-05-12").await;
    assert!(tva_du_solde(&m, &e).is_empty(), "TVA non corrigée : {e}");

    let propre = code_propre(&m, "FB", "fictif-b").await;
    let recodee = facture_recodee_a_deux_parts(&m, ("0.0056", "95.00", "0.01")).await;
    let lignes = [("100.00", "8.10", m.normal), ("0.0056", "95.00", propre)];
    let codee = facture_codee(&m, &lignes).await;
    for id in [recodee, codee] {
        regler(&m, id, "32.43", "2025-03-01").await;
        refus_d_une_part_sans_base(&m, id).await;
        let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
        let vente = f["journalEntryId"].as_i64().unwrap();
        let e = ecriture_lue(&m.c, vente).await;
        let sans: Vec<Value> = ids_des_lignes(&e)
            .into_iter()
            .map(|l| json!({ "lineId": l, "vat": null }))
            .collect();
        let (s, b) = envoyer(
            &m.c,
            Method::PATCH,
            &format!("/api/v1/journal-entries/{vente}/line-attributes"),
            json!({ "version": e["version"], "lines": sans }),
        )
        .await;
        assert_eq!(s, 200, "codes retirés : {b}");
        let e = solder_ok(&m, id, "bad_debt", "2025-05-12").await;
        let tva = tva_du_solde(&m, &e);
        assert_eq!(tva.len(), 2, "une correction par taux : {e}");
        assert!(tva.iter().all(|l| l.3.is_none()), "sans code : {e}");
    }
}

/// #2260 — le refus tient à une base **nulle**, non à une TVA supérieure à la
/// base. Ligne de 0.0199 à 80 % : TVA 0.0159 → 0.02. Total 108.1399, réglé
/// 26.84 : reste 81.2999, soit 75.18 %. Part : base 0.01496 → 0.01, TVA 0.01504 →
/// 0.02 ; à 8,1 %, base 75.18, TVA 6.0897 → 6.09. Le solde garde ses codes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_code_d_une_part_dont_la_tva_depasse_la_base(pool: MySqlPool) {
    let m = monter(&pool).await;
    taux_propre(&m, "80.00").await;
    let id = facture_recodee_a_deux_parts(&m, ("0.0199", "80.00", "0.02")).await;
    regler(&m, id, "26.84", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_eq!(
        tva_du_solde(&m, &e),
        vec![
            tva_codee(&m.c, dec!(0.02), m.reduit, 1, dec!(0.01)),
            tva_codee(&m.c, dec!(6.09), m.normal, 2, dec!(75.18)),
        ],
        "TVA corrigée : {e}"
    );
}

/// #2260 — une ligne ordinaire à 95 % se solde avec ses codes. Total 303.10,
/// réglé 90.93 : reste 212.17, soit 70 % ; bases 70.00, TVA 66.50 et 5.67.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_code_d_une_ligne_ordinaire_a_95_pour_cent(pool: MySqlPool) {
    let m = monter(&pool).await;
    taux_propre(&m, "95.00").await;
    let id = facture_recodee_a_deux_parts(&m, ("100.00", "95.00", "95.00")).await;
    regler(&m, id, "90.93", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_eq!(
        tva_du_solde(&m, &e),
        vec![
            tva_codee(&m.c, dec!(66.50), m.reduit, 1, dec!(70)),
            tva_codee(&m.c, dec!(5.67), m.normal, 2, dec!(70)),
        ],
        "TVA corrigée : {e}"
    );
}

/// Les lignes de TVA due d'une écriture de solde.
fn tva_du_solde(m: &M, e: &Value) -> Vec<LigneLue> {
    lignes_de(e)
        .into_iter()
        .filter(|l| l.0 == m.c.tva_due)
        .collect()
}

/// T7 quinquies (Story 86-9, R-9a : passe ciblée du correctif M1 de la reprise
/// de la 0.28.0, LOW-1) — vente de 2025 **à TVA séparée** sur une facture non
/// codée, recodée taux par taux, puis l'année 2026 réglée en **TDFN** ;
/// escompte du reste le 10 février 2026. L'année du solde est servie par la
/// TDFN (`ServiParTdfn`), non `Servi` : le repli de #2167 ne se code pas, et
/// l'étape 0 de la décision (86-4a, cas b) garde son avertissement
/// `sale_method_differs` (méthode de la date `net_tax_rate`, vente
/// `separate_vat`), que T7 ter ne lit pas. Attendus à la main : l'écriture du
/// repli de T1 (sans code), un seul avertissement. ⚠️ Ce test ne distingue pas
/// l'état d'avant M1 : en TDFN, le repli codé se replie déjà de lui-même (ligne
/// de TVA refusée, rang 5) ; il fixe le résultat, non la borne « année servie ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_quinquies_annee_du_solde_en_tdfn_garde_sale_method_differs(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let (s, b) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "solde : {b}");
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": {
            "reason": "sale_method_differs", "documentMethod": "net_tax_rate",
            "saleForm": "separate_vat", "invoiceId": id } }]),
        "{b}"
    );
}

/// T8 (AC-5, AC-1 c) — le T2 est déposé **avant** le solde, daté du T2 : `200`,
/// l'écriture est le repli, et le formulaire de la période déposée ne change
/// pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t8_periode_deposee_avant_le_solde_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    saisir(&m.c, vente(&m.c, "2025-04-20", m.normal, "400.00", "32.40")).await;
    deposer_initial(&m.c, 2).await;
    let avant = formulaire(&m.c, 2).await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
    let apres = formulaire(&m.c, 2).await;
    assert_eq!(apres["figures"], avant["figures"]);
    assert_eq!(apres["totals"], avant["totals"]);
}

/// T9 (AC-1 a) — une ligne `tax` de la vente porte un code d'**achat** (posé par
/// SQL : le geste le refuserait) : repli.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t9_code_d_achat_sur_la_vente_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture_recodee(&m).await;
    let e = ecriture_lue(&m.c, vente).await;
    sqlx::query("UPDATE journal_entry_lines SET vat_code_id = ? WHERE id = ?")
        .bind(m.achat)
        .bind(ligne_au_credit(&e, m.c.tva_due, "81.00"))
        .execute(&pool)
        .await
        .unwrap();
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

// ---------------------------------------------------------------------------
// T10 — une part s'arrondit à zéro
// ---------------------------------------------------------------------------

/// T10 — facture 1000.00 à 8,1 % (TVA 81.00) et 10.00 à 2,6 % (TVA 0.26), TTC
/// 1091.26, réglée de 1090.26 ; escompte de 1.00. À la main : 8,1 % → TVA
/// 1 × 81 / 1091.26 = 0.0742 → 0.07, base 1 × 1000 / 1091.26 = 0.9163 → 0.92 ;
/// 2,6 % → TVA 0.00024 → 0 : part omise. Une seule ligne codée, au code **du
/// taux normal** — non au premier taux de la vente (le réduit).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t10_une_seule_part_codee_au_code_de_son_taux(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture(
        &m,
        "2025-02-10",
        &[
            ("1000.00", "8.10", m.compte("3000")),
            ("10.00", "2.60", m.produit_reduit),
        ],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "10.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "0.26", vat(m.reduit, "tax", 2)),
        ],
    )
    .await;
    regler(&m, id, "1090.26", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(0.93), dec!(0)),
            tva_codee(&m.c, dec!(0.07), m.normal, 1, dec!(0.92)),
            sans_code(m.compte("1100"), dec!(0), dec!(1.00)),
        ]
    );
    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 235), dec!(0.92));
    assert_eq!(
        ventes_par_taux(&f),
        vec![(
            chiffre_de_vente("normal"),
            dec!(8.1),
            dec!(-0.92),
            dec!(-0.07)
        )]
    );
}

// ---------------------------------------------------------------------------
// U6 (#2168, AC-14) — la contre-passation d'une diminution seule dans sa période
// ---------------------------------------------------------------------------

/// U6, par HTTP (AC-14, AC-16) — une diminution codée de février (rabais de
/// 100.00 au taux normal, base et TVA au débit), contre-passée en mai : sa
/// ligne de base contribue −100 au 235 du T2, mais le 235 s'arrête à zéro et
/// l'excédent est porté au 200 (`235 = 0`, `200 = 100`, `299 = 100`) ; le
/// fichier XML du T2 se construit sans refus et n'écrit aucune diminution.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn u6_contre_passation_d_une_diminution_seule_au_formulaire_et_au_xml(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let rabais = saisir(
        &m.c,
        common::xml_tva::diminution(&m.c, "2025-02-10", m.normal, "100.00", "8.10"),
    )
    .await;
    journal_entries::reverse(
        &pool,
        cid,
        rabais,
        Acteur::utilisateur(m.c.seeded.admin_user_id),
        d(2025, 5, 10),
    )
    .await
    .expect("contre-passation");
    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 235), dec!(0));
    assert_eq!(chiffre(&f, 200), dec!(100));
    assert_eq!(chiffre(&f, 289), dec!(0));
    assert_eq!(chiffre(&f, 299), dec!(100));
    let au_235: Decimal = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["contributions"].as_array().unwrap().iter())
        .filter(|c| c["box"] == json!(235) && c["rate"].is_null())
        .map(|c| dec_de(&c["amount"]))
        .sum();
    assert_eq!(au_235, dec!(-100), "contribution par ligne inchangée");
    assert_eq!(
        ventes_par_taux(&f),
        vec![(chiffre_de_vente("normal"), dec!(8.1), dec!(100), dec!(8.1))]
    );
    let r = requete(&m.c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert_eq!(valeur(&r.corps, "reductionOfConsideration"), None);
}

// ---------------------------------------------------------------------------
// B1 à B6 — deux taux sur un seul compte de produit, écriture d'avant les codes
// ---------------------------------------------------------------------------

/// 1000.00 à 8,1 % et 500.00 à 2,6 %, tous deux au produit `3000`, du 10 février
/// 2025, validée par l'ancien générateur : une seule ligne de produit de
/// 1500.00, deux lignes de TVA (13.00 et 81.00), aucun code. TTC 1594.00.
async fn facture_ancienne_a_deux_taux(m: &M) -> (i64, i64) {
    let produit = m.compte("3000");
    let (id, vente) = facture(
        m,
        "2025-02-10",
        &[("1000.00", "8.10", produit), ("500.00", "2.60", produit)],
    )
    .await;
    let mut lues = lignes_de(&ecriture_lue(&m.c, vente).await);
    lues.sort();
    let mut attendues = vec![
        sans_code(m.compte("1100"), dec!(1594), dec!(0)),
        sans_code(produit, dec!(0), dec!(1500)),
        sans_code(m.c.tva_due, dec!(0), dec!(13)),
        sans_code(m.c.tva_due, dec!(0), dec!(81)),
    ];
    attendues.sort();
    assert_eq!(lues, attendues, "montage : l'écriture d'avant les codes");
    (id, vente)
}

/// Code les seules lignes de TVA de l'écriture `id`, au débit ou au crédit :
/// `(montant, code, base déclarée)`, un groupe par ligne. Les autres lignes
/// restent sans code.
async fn coder_les_tva(m: &M, id: i64, cote: &str, tva: &[(Decimal, i64, &str)]) {
    let e = ecriture_lue(&m.c, id).await;
    let lignes: Vec<Value> = tva
        .iter()
        .zip(1..)
        .map(|((montant, code, base), groupe)| {
            let ligne = e["lines"]
                .as_array()
                .unwrap()
                .iter()
                .find(|l| {
                    l["accountId"] == json!(m.c.tva_due) && dec_de(&l[cote]) == montant.normalize()
                })
                .unwrap_or_else(|| panic!("TVA de {montant} ({cote}) absente : {e}"));
            json!({ "lineId": ligne["id"], "vat": { "codeId": code, "role": "tax",
                "group": groupe, "baseAmount": base } })
        })
        .collect();
    let (s, b) = envoyer(
        &m.c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        json!({ "version": e["version"], "lines": lignes }),
    )
    .await;
    assert_eq!(s, 200, "codage des TVA : {b}");
}

/// Le geste sur la facture : 81.00 sur 1000.00 et 13.00 sur 500.00.
async fn declarer_la_facture(m: &M, vente: i64) {
    let tva = [
        (dec!(81), m.normal, "1000.00"),
        (dec!(13), m.reduit, "500.00"),
    ];
    coder_les_tva(m, vente, "credit", &tva).await;
}

/// Deux lignes par taux attendues : `(base, impôt)` au taux normal, puis réduit.
fn deux_taux(
    normal: (Decimal, Decimal),
    reduit: (Decimal, Decimal),
) -> Vec<(u64, Decimal, Decimal, Decimal)> {
    let mut v = vec![
        (chiffre_de_vente("normal"), dec!(8.1), normal.0, normal.1),
        (chiffre_de_vente("reduced"), dec!(2.6), reduit.0, reduit.1),
    ];
    v.sort();
    v
}

/// Le formulaire, la concordance et le fichier XML d'une période disent le même
/// impôt `impot`, sans aucun avertissement ni écart.
async fn les_trois_concordent(m: &M, period: u32, impot: &str) {
    let f = formulaire(&m.c, period).await;
    let attendu: Decimal = impot.parse().unwrap();
    assert_eq!(dec_de(&f["totals"]["taxDue"]), attendu.normalize(), "{f}");
    let b = concordance(&m.c, period).await;
    assert_eq!(b["discrepancies"], json!([]), "{b}");
    assert_eq!(dec_de(&b["difference"]["taxDue"]), dec!(0), "{b}");
    let r = requete(&m.c, &chemin_xml(2025, period, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    let cr = r.compte_rendu();
    assert_eq!(cr["warnings"], json!([]), "{cr}");
    assert_eq!(cr["ledgerPayable"], impot, "{cr}");
    assert_eq!(cr["payableTax"], impot, "{cr}");
}

/// B1 — la facture, **déjà réglée** : ses deux lignes de TVA codées, chacune avec
/// sa base déclarée, la ligne de produit laissée sans code. À la main :
/// 1000 × 8,1 % + 500 × 2,6 % = 81 + 13 = 94.00, chiffre 200 à 1500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn b1_deux_taux_un_produit_se_declarent_par_les_lignes_de_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture_ancienne_a_deux_taux(&m).await;
    regler(&m, id, "1594.00", "2025-03-01").await;
    declarer_la_facture(&m, vente).await;
    let f = formulaire(&m.c, 1).await;
    assert_eq!(chiffre(&f, 200), dec!(1500));
    assert_eq!(chiffre(&f, 299), dec!(1500));
    assert_eq!(
        ventes_par_taux(&f),
        deux_taux((dec!(1000), dec!(81)), (dec!(500), dec!(13)))
    );
    les_trois_concordent(&m, 1, "94.00").await;
    let r = requete(&m.c, &chemin_xml(2025, 1, "")).await;
    let mut taux: Vec<(Decimal, Decimal)> = lignes_de_taux(&r.corps, "suppliesPerTaxRate")
        .iter()
        .map(|(t, b)| (t.parse().unwrap(), b.parse().unwrap()))
        .collect();
    taux.sort();
    assert_eq!(taux, vec![(dec!(2.6), dec!(500)), (dec!(8.1), dec!(1000))]);
}

/// Des ventes codées du T2, pour que la période porte un impôt positif : 3000.00
/// à 8,1 % (243.00) et 1000.00 à 2,6 % (26.00), soit 269.00.
async fn ventes_du_t2(m: &M) {
    saisir(
        &m.c,
        vente(&m.c, "2025-05-03", m.normal, "3000.00", "243.00"),
    )
    .await;
    saisir(
        &m.c,
        vente(&m.c, "2025-05-04", m.reduit, "1000.00", "26.00"),
    )
    .await;
}

/// B2 — l'avoir écrit **avant** tout codage (miroir de la vente, sans code) se
/// déclare du même geste, au débit. T2 à la main : 200 = 4000, 235 = 1500 ;
/// bases 2000 et 500, impôt 162 + 13 = 175.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn b2_l_avoir_ancien_se_declare_par_ses_lignes_de_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture_ancienne_a_deux_taux(&m).await;
    let (s, avoir) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2025-05-12" }),
    )
    .await;
    assert_eq!(s, 201, "avoir : {avoir}");
    let ecriture_avoir = avoir["journalEntryId"].as_i64().unwrap();
    let mut lues = lignes_de(&ecriture_lue(&m.c, ecriture_avoir).await);
    lues.sort();
    let mut attendues = vec![
        sans_code(m.compte("1100"), dec!(0), dec!(1594)),
        sans_code(m.compte("3000"), dec!(1500), dec!(0)),
        sans_code(m.c.tva_due, dec!(13), dec!(0)),
        sans_code(m.c.tva_due, dec!(81), dec!(0)),
    ];
    attendues.sort();
    assert_eq!(lues, attendues, "montage : l'avoir sans code");
    ventes_du_t2(&m).await;

    declarer_la_facture(&m, vente).await;
    let tva = [
        (dec!(81), m.normal, "1000.00"),
        (dec!(13), m.reduit, "500.00"),
    ];
    coder_les_tva(&m, ecriture_avoir, "debit", &tva).await;
    les_trois_concordent(&m, 1, "94.00").await;
    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 200), dec!(4000));
    assert_eq!(chiffre(&f, 235), dec!(1500));
    assert_eq!(
        ventes_par_taux(&f),
        deux_taux((dec!(2000), dec!(162)), (dec!(500), dec!(13)))
    );
    les_trois_concordent(&m, 2, "175.00").await;
}

/// B3 — l'escompte écrit **avant** tout codage : 159.40, 10 % du TTC. À la main :
/// TVA 8.10 (base 100.00) et 1.30 (base 50.00), nature 150.00. T2 : 235 = 150,
/// bases 2900 et 950, impôt 234.90 + 24.70 = 259.60.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn b3_l_escompte_ancien_se_declare_par_ses_lignes_de_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture_ancienne_a_deux_taux(&m).await;
    regler(&m, id, "1434.60", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    let mut lues = lignes_de(&e);
    lues.sort();
    let mut attendues = vec![
        sans_code(m.compte("4000"), dec!(150), dec!(0)),
        sans_code(m.c.tva_due, dec!(8.10), dec!(0)),
        sans_code(m.c.tva_due, dec!(1.30), dec!(0)),
        sans_code(m.compte("1100"), dec!(0), dec!(159.40)),
    ];
    attendues.sort();
    assert_eq!(lues, attendues, "montage : l'escompte sans code");
    ventes_du_t2(&m).await;

    declarer_la_facture(&m, vente).await;
    let tva = [
        (dec!(8.10), m.normal, "100.00"),
        (dec!(1.30), m.reduit, "50.00"),
    ];
    coder_les_tva(&m, e["id"].as_i64().unwrap(), "debit", &tva).await;
    les_trois_concordent(&m, 1, "94.00").await;
    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 200), dec!(4000));
    assert_eq!(chiffre(&f, 235), dec!(150));
    assert_eq!(
        ventes_par_taux(&f),
        deux_taux((dec!(2900), dec!(234.90)), (dec!(950), dec!(24.70)))
    );
    les_trois_concordent(&m, 2, "259.60").await;
}

/// B4 — l'escompte passé **après** le geste sur la facture reprend de lui-même
/// le code et la base de chaque taux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn b4_l_escompte_passe_apres_le_geste_se_code_taux_par_taux(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture_ancienne_a_deux_taux(&m).await;
    declarer_la_facture(&m, vente).await;
    regler(&m, id, "1434.60", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(150), dec!(0)),
            tva_codee(&m.c, dec!(8.10), m.normal, 1, dec!(100)),
            tva_codee(&m.c, dec!(1.30), m.reduit, 2, dec!(50)),
            sans_code(m.compte("1100"), dec!(0), dec!(159.40)),
        ]
    );
    ventes_du_t2(&m).await;
    les_trois_concordent(&m, 2, "259.60").await;
}

/// B5 — la même facture codée **d'un seul code** : la ligne de produit et les
/// deux TVA à 8,1 %. Le grand livre porte 94.00, l'AFC recalculerait 1500 × 8,1 %
/// = 121.50, soit 27.50 de trop : la concordance et le compte rendu du fichier le
/// signalent. Le geste de B1, passé ensuite en un seul enregistrement, répare.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn b5_deux_taux_sous_un_seul_code_sont_signales_puis_repares(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (_, vente) = facture_ancienne_a_deux_taux(&m).await;
    let produit = m.compte("3000");
    recoder(
        &m.c,
        vente,
        &[
            (produit, "1500.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.c.tva_due, "13.00", vat(m.normal, "tax", 1)),
        ],
    )
    .await;
    let f = formulaire(&m.c, 1).await;
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(94));
    let b = concordance(&m.c, 1).await;
    let ecarts = b["discrepancies"].as_array().unwrap();
    assert_eq!(ecarts.len(), 1, "{b}");
    assert_eq!(ecarts[0]["kind"], "TAX_AMOUNT_DEVIATION", "{b}");
    assert_eq!(dec_de(&ecarts[0]["expected"]), dec!(121.5), "{b}");
    assert_eq!(dec_de(&ecarts[0]["found"]), dec!(94), "{b}");
    let r = requete(&m.c, &chemin_xml(2025, 1, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    let cr = r.compte_rendu();
    assert_eq!(cr["ledgerPayable"], "94.00", "{cr}");
    assert_eq!(cr["payableTax"], "121.50", "{cr}");
    assert_eq!(
        r.avertissements(),
        vec!["VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER"]
    );
    assert_eq!(cr["warnings"][0]["params"]["difference"], "27.50", "{cr}");

    // En un seul enregistrement : retirer d'abord le code du produit laisserait
    // des lignes de TVA sans base, ce que Kesh refuse.
    let declaree = |code: i64, groupe: i64, base: &str| json!({ "codeId": code, "role": "tax", "group": groupe, "baseAmount": base });
    recoder(
        &m.c,
        vente,
        &[
            (produit, "1500.00", Value::Null),
            (m.c.tva_due, "81.00", declaree(m.normal, 1, "1000.00")),
            (m.c.tva_due, "13.00", declaree(m.reduit, 2, "500.00")),
        ],
    )
    .await;
    les_trois_concordent(&m, 1, "94.00").await;
}

/// `POST /invoices/{id}/<geste>` ; rend `(statut, corps)`.
async fn geste(m: &M, id: i64, geste: &str, corps: Value) -> (u16, Value) {
    let chemin = format!("/api/v1/invoices/{id}/{geste}");
    envoyer(&m.c, Method::POST, &chemin, corps).await
}

/// B6 — la période est déposée quand on découvre la facture sans code. Le geste
/// de B1 est refusé ; le retour en brouillon passe (l'écriture n'a pas de code),
/// mais la validation est refusée à la date de la facture : elle reste en
/// brouillon, numéro gardé. La réouverture du décompte en sort : la facture se
/// valide au même numéro et au même jour, codée taux par taux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn b6_periode_deposee_la_reouverture_debloque_la_facture(pool: MySqlPool) {
    let m = monter(&pool).await;
    let produit = m.compte("3000");
    let (id, vente) = facture_ancienne_a_deux_taux(&m).await;
    let decompte = deposer_initial(&m.c, 1).await;

    let e = ecriture_lue(&m.c, vente).await;
    let (s, b) = envoyer(
        &m.c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{vente}/line-attributes"),
        json!({ "version": e["version"], "lines": [{
            "lineId": ligne_au_credit(&e, m.c.tva_due, "81.00"),
            "vat": { "codeId": m.normal, "role": "tax", "group": 1, "baseAmount": "1000.00" } }] }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");

    let (_, avant) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let version = json!({ "version": avant["version"] });
    let (s, f) = geste(&m, id, "unvalidate", version).await;
    assert_eq!(s, 200, "retour en brouillon : {f}");
    let (s, b) = geste(&m, id, "validate", json!({})).await;
    assert_eq!((s, code_erreur(&b)), (400, "VAT_CODE_REQUIRED"), "{b}");
    let ligne = |prix: &str, taux: &str, code: i64| {
        json!({ "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
            "vatRate": taux, "vatCodeId": code, "revenueAccountId": produit })
    };
    let (s, f) = envoyer(
        &m.c,
        Method::PUT,
        &format!("/api/v1/invoices/{id}"),
        json!({ "contactId": m.client, "date": "2025-02-10", "version": f["version"],
            "lines": [ligne("1000.00", "8.10", m.normal), ligne("500.00", "2.60", m.reduit)] }),
    )
    .await;
    assert_eq!(s, 200, "codes posés : {f}");
    let (s, b) = geste(&m, id, "validate", json!({})).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(f["status"], "draft");
    assert_eq!(f["invoiceNumber"], avant["invoiceNumber"], "numéro gardé");

    let version = common::decompte_tva::version(&m.c, decompte).await;
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/vat-returns/{decompte}/reopen"),
        json!({ "version": version, "motif": "Facture ancienne sans code" }),
    )
    .await;
    assert_eq!(s, 200, "réouverture : {b}");
    let (s, f) = geste(&m, id, "validate", json!({})).await;
    assert_eq!(s, 200, "validation après la réouverture : {f}");
    assert_eq!(f["invoiceNumber"], avant["invoiceNumber"]);
    assert_eq!(f["date"], avant["date"]);
    let e = ecriture_lue(&m.c, f["journalEntryId"].as_i64().unwrap()).await;
    let mut codees: Vec<(i64, Decimal, String)> = lignes_de(&e)
        .into_iter()
        .filter_map(|(_, _, credit, vat)| vat.map(|v| (v.0, credit, v.1)))
        .collect();
    codees.sort();
    let mut attendues = vec![
        (m.normal, dec!(1000), "base".to_string()),
        (m.normal, dec!(81), "tax".to_string()),
        (m.reduit, dec!(500), "base".to_string()),
        (m.reduit, dec!(13), "tax".to_string()),
    ];
    attendues.sort();
    assert_eq!(codees, attendues);
    les_trois_concordent(&m, 1, "94.00").await;
}

// ---------------------------------------------------------------------------
// #2186 — la part sans TVA du solde d'une vente recodée
// ---------------------------------------------------------------------------

/// Désigne un compte de diminution de produit pour l'escompte et la perte (le
/// montage désigne la charge `4000`) ; rend son identifiant.
async fn designer_diminution(m: &M) -> i64 {
    let compte = nouveau_compte(&m.c.pool, m.c.seeded.company_id, "3800").await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ?, \
         default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(compte)
    .bind(compte)
    .bind(m.c.seeded.company_id)
    .execute(&m.c.pool)
    .await
    .unwrap();
    compte
}

/// Une ligne de base attendue au débit, codée.
fn base_codee(compte: i64, debit: Decimal, code: i64, groupe: i64) -> LigneLue {
    (
        compte,
        debit.normalize(),
        Decimal::ZERO,
        Some((code, "base".to_string(), groupe, None)),
    )
}

/// L'avertissement `VAT_DOCUMENT_NOT_CODED` d'une raison qui nomme des codes.
fn part_non_reportee(raison: &str, codes: &[i64]) -> Value {
    json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
        "details": { "reason": raison, "codeIds": codes } }])
}

/// Solde le reste ; rend les avertissements et l'écriture.
async fn solder_lu(m: &M, id: i64, nature: &str, date: &str) -> (Value, Value) {
    let (s, b) = solder(m, id, nature, date).await;
    assert_eq!(s, 200, "solde : {b}");
    let e = ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await;
    (b["warnings"].clone(), e)
}

/// Le code et le débit des lignes de TVA d'un solde de T1 : la TVA corrigée, que
/// #2186 ne change dans aucun cas.
fn tva_de_t1(m: &M) -> Vec<LigneLue> {
    vec![
        tva_codee(&m.c, dec!(8.10), m.normal, 1, dec!(100.00)),
        tva_codee(&m.c, dec!(1.30), m.reduit, 2, dec!(50.00)),
    ]
}

/// #2186 — la part à 0 % de l'escompte s'écrit en ligne de base codée : le
/// décompte est celui d'une facture codée dès le départ, la TVA due ne change
/// pas, et l'annulation ramène le décompte d'avant. À la main (T1) : 200 sur 1794
/// à 0 %, escompte 179.40 → base 20.00 ; reste de la nature 150.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_la_part_a_zero_d_une_vente_recodee_comme_codee_des_le_depart(pool: MySqlPool) {
    let m = monter(&pool).await;
    let diminution = designer_diminution(&m).await;
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let avant = chiffres_comparables(&formulaire(&m.c, 2).await);
    let (w, e) = solder_lu(&m, id, "discount", "2025-05-12").await;
    assert_eq!(w, json!([]));
    let mut attendu = vec![
        base_codee(diminution, dec!(20.00), m.exonere, 3),
        sans_code(diminution, dec!(150.00), dec!(0)),
    ];
    attendu.extend(tva_de_t1(&m));
    attendu.push(sans_code(m.compte("1100"), dec!(0), dec!(179.40)));
    assert_eq!(lignes_de(&e), attendu);

    // La même facture, codée dès le départ, soldée au T3 : le même décompte.
    let codee = facture_codee(
        &m,
        &[
            ("1000.00", "8.10", m.normal),
            ("500.00", "2.60", m.reduit),
            ("200.00", "0.00", m.exonere),
        ],
    )
    .await;
    regler(&m, codee, "1614.60", "2025-03-01").await;
    let (w, _) = solder_lu(&m, codee, "discount", "2025-08-12").await;
    assert_eq!(w, json!([]));
    let (t2, t3) = (formulaire(&m.c, 2).await, formulaire(&m.c, 3).await);
    assert_eq!(chiffres_comparables(&t2), chiffres_comparables(&t3));
    assert_eq!(dec_de(&t2["totals"]["taxDue"]), dec!(-9.4), "TVA inchangée");

    let (s, b) = annuler(&m.c, id, dernier_reglement(&m.c, id).await).await;
    assert_eq!(s, 200, "annulation : {b}");
    assert_eq!(chiffres_comparables(&formulaire(&m.c, 2).await), avant);
}

/// #2186 — même exception que pour une facture codée dès le départ : sur un
/// compte de charge, un code de vente n'est pas admis ; l'écriture ne change pas,
/// `untaxed_part` le dit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_sur_un_compte_de_charge_la_part_a_zero_est_signalee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let (w, e) = solder_lu(&m, id, "discount", "2025-05-12").await;
    assert_eq!(w, part_non_reportee("untaxed_part", &[m.exonere]));
    let mut attendu = vec![sans_code(m.compte("4000"), dec!(170.00), dec!(0))];
    attendu.extend(tva_de_t1(&m));
    attendu.push(sans_code(m.compte("1100"), dec!(0), dec!(179.40)));
    assert_eq!(lignes_de(&e), attendu);
}

/// #2186 — la part à 0 % que Kesh ne devine pas : deux codes à 0 % sur la vente ;
/// une ligne à 0 % sans code ; un code désactivé depuis. Dans les trois cas la TVA
/// corrigée reste codée, la nature reste sans code et l'avis nomme les codes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_une_part_a_zero_indecise_n_est_pas_devinee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let diminution = designer_diminution(&m).await;
    let autre = nouveau_compte(&pool, cid, "3401").await;
    let etranger = code(&pool, cid, ("ET", "CH"), "sale", Some(221), None).await;
    for (cas, second) in [
        ("deux codes", Some(etranger)),
        ("une ligne sans code", None),
        ("code désactivé", Some(m.exonere)),
    ] {
        let (id, vente) = facture(
            &m,
            "2025-02-10",
            &[
                ("1000.00", "8.10", m.compte("3000")),
                ("500.00", "2.60", m.produit_reduit),
                ("120.00", "0.00", m.produit_exonere),
                ("80.00", "0.00", autre),
            ],
        )
        .await;
        let mut lignes = vec![
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 2)),
            (m.produit_exonere, "120.00", vat(m.exonere, "base", 3)),
        ];
        if let Some(c) = second {
            lignes.push((autre, "80.00", vat(c, "base", 4)));
        }
        recoder(&m.c, vente, &lignes).await;
        let mut codes = vec![m.exonere];
        if second == Some(etranger) {
            codes.push(etranger);
        }
        if second == Some(m.exonere) {
            sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
                .bind(m.exonere)
                .execute(&pool)
                .await
                .unwrap();
        }
        regler(&m, id, "1614.60", "2025-03-01").await;
        let (w, e) = solder_lu(&m, id, "discount", "2025-05-12").await;
        assert_eq!(
            w,
            part_non_reportee("untaxed_part_undecided", &codes),
            "{cas}"
        );
        let mut attendu = vec![sans_code(diminution, dec!(170.00), dec!(0))];
        attendu.extend(tva_de_t1(&m));
        attendu.push(sans_code(m.compte("1100"), dec!(0), dec!(179.40)));
        assert_eq!(lignes_de(&e), attendu, "{cas}");
    }
}

/// #2186 — vente recodée **entièrement à 0 %**, réglée en partie, puis perte du
/// reste : la perte réduit le 220 comme pour une facture codée dès le départ, au
/// lieu d'un solde sans code et de `origin_not_coded`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_une_vente_recodee_toute_a_zero(pool: MySqlPool) {
    let m = monter(&pool).await;
    let diminution = designer_diminution(&m).await;
    let (id, vente) = facture(&m, "2025-02-10", &[("200.00", "0.00", m.produit_exonere)]).await;
    recoder(
        &m.c,
        vente,
        &[(m.produit_exonere, "200.00", vat(m.exonere, "base", 1))],
    )
    .await;
    regler(&m, id, "150.00", "2025-03-01").await;
    let (w, e) = solder_lu(&m, id, "bad_debt", "2025-05-12").await;
    assert_eq!(w, json!([]));
    assert_eq!(
        lignes_de(&e),
        vec![
            base_codee(diminution, dec!(50.00), m.exonere, 1),
            sans_code(m.compte("1100"), dec!(0), dec!(50.00)),
        ]
    );
    let codee = facture_codee(&m, &[("200.00", "0.00", m.exonere)]).await;
    regler(&m, codee, "150.00", "2025-03-01").await;
    solder_lu(&m, codee, "bad_debt", "2025-08-12").await;
    assert_eq!(
        chiffres_comparables(&formulaire(&m.c, 2).await),
        chiffres_comparables(&formulaire(&m.c, 3).await)
    );
}

/// #2186 — la part **taxée** dont la TVA s'arrondit à zéro reste telle quelle,
/// sans avis (T10, sur un compte de diminution de produit) ; et un avoir de la
/// vente recodée reprend sa ligne à 0 %, comme avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_part_taxee_arrondie_a_zero_et_avoir_inchanges(pool: MySqlPool) {
    let m = monter(&pool).await;
    let diminution = designer_diminution(&m).await;
    let (id, vente) = facture(
        &m,
        "2025-02-10",
        &[
            ("1000.00", "8.10", m.compte("3000")),
            ("10.00", "2.60", m.produit_reduit),
        ],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "10.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "0.26", vat(m.reduit, "tax", 2)),
        ],
    )
    .await;
    regler(&m, id, "1090.26", "2025-03-01").await;
    let (w, e) = solder_lu(&m, id, "discount", "2025-05-12").await;
    assert_eq!(w, json!([]));
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(diminution, dec!(0.93), dec!(0)),
            tva_codee(&m.c, dec!(0.07), m.normal, 1, dec!(0.92)),
            sans_code(m.compte("1100"), dec!(0), dec!(1.00)),
        ]
    );

    let (id, _) = facture_recodee(&m).await;
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2025-08-12" }),
    )
    .await;
    assert_eq!(s, 201, "avoir : {b}");
    assert_eq!(b["warnings"], json!([]));
    let e = ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await;
    assert!(
        lignes_de(&e).contains(&base_codee(m.produit_exonere, dec!(200), m.exonere, 3)),
        "{e}"
    );
    let f = formulaire(&m.c, 3).await;
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(-94));
}

/// Revue P1 (L-1, L-5) — la part à 0 % aux bords : lignes à 0 % toutes sans code
/// (rien au chiffre 200, donc rien à diminuer : aucun avis) ; code à 0 % **par
/// catégorie** de taux nul ; période déposée (repli entier sans code).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_lignes_a_zero_sans_code_par_categorie_et_periode_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let diminution = designer_diminution(&m).await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from) \
         VALUES (?, 'nul', 'Taux nul fictif', 0.00, '2018-01-02')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let nul = code_propre(&m, "NUL", "nul").await;
    for (cas, zero) in [("sans code", None), ("par catégorie", Some(nul))] {
        let (id, vente) = facture(
            &m,
            "2025-02-10",
            &[
                ("1000.00", "8.10", m.compte("3000")),
                ("500.00", "2.60", m.produit_reduit),
                ("200.00", "0.00", m.produit_exonere),
            ],
        )
        .await;
        let mut lignes = vec![
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 2)),
        ];
        if let Some(c) = zero {
            lignes.push((m.produit_exonere, "200.00", vat(c, "base", 3)));
        }
        recoder(&m.c, vente, &lignes).await;
        regler(&m, id, "1614.60", "2025-03-01").await;
        let (w, e) = solder_lu(&m, id, "discount", "2025-05-12").await;
        assert_eq!(w, json!([]), "{cas}");
        let mut attendu = match zero {
            Some(c) => vec![
                base_codee(diminution, dec!(20.00), c, 3),
                sans_code(diminution, dec!(150.00), dec!(0)),
            ],
            None => vec![sans_code(diminution, dec!(170.00), dec!(0))],
        };
        attendu.extend(tva_de_t1(&m));
        attendu.push(sans_code(m.compte("1100"), dec!(0), dec!(179.40)));
        assert_eq!(lignes_de(&e), attendu, "{cas}");
    }

    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    saisir(&m.c, vente(&m.c, "2025-08-20", m.normal, "400.00", "32.40")).await;
    deposer_initial(&m.c, 3).await;
    let (w, e) = solder_lu(&m, id, "discount", "2025-08-12").await;
    assert_eq!(
        w,
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "origin_not_coded" } }])
    );
    assert!(lignes_de(&e).iter().all(|l| l.3.is_none()), "{e}");
}

/// Revue P1 (L-5) — vente toute à 0 % : deux codes, l'avis « ne devine pas » ;
/// compte de charge, `untaxed_part`. L'écriture reste sans code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_toute_a_zero_indecise_ou_sur_une_charge(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let autre = nouveau_compte(&pool, cid, "3401").await;
    let etranger = code(&pool, cid, ("ET", "CH"), "sale", Some(221), None).await;
    let mut nature = m.compte("4000");
    for (second, raison) in [
        (m.exonere, "untaxed_part"),
        (etranger, "untaxed_part_undecided"),
    ] {
        let (id, vente) = facture(
            &m,
            "2025-02-10",
            &[
                ("120.00", "0.00", m.produit_exonere),
                ("80.00", "0.00", autre),
            ],
        )
        .await;
        recoder(
            &m.c,
            vente,
            &[
                (m.produit_exonere, "120.00", vat(m.exonere, "base", 1)),
                (autre, "80.00", vat(second, "base", 2)),
            ],
        )
        .await;
        regler(&m, id, "150.00", "2025-03-01").await;
        let (w, e) = solder_lu(&m, id, "bad_debt", "2025-05-12").await;
        let codes = if second == m.exonere {
            vec![m.exonere]
        } else {
            vec![m.exonere, etranger]
        };
        assert_eq!(w, part_non_reportee(raison, &codes));
        assert_eq!(
            lignes_de(&e),
            vec![
                sans_code(nature, dec!(50.00), dec!(0)),
                sans_code(m.compte("1100"), dec!(0), dec!(50.00)),
            ]
        );
        if second == m.exonere {
            nature = designer_diminution(&m).await;
        }
    }
}

/// L'arrondi à 5 centimes de la société, actif (le réglage par défaut).
async fn arrondir_a_5_centimes(m: &M) {
    sqlx::query(
        "UPDATE company_invoice_settings SET round_to_5_centimes = TRUE WHERE company_id = ?",
    )
    .bind(m.c.seeded.company_id)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

/// Une vente fictive soldée en perte : `(prix, taux)` par ligne, celles à 0 % au
/// code 220, les autres au taux normal ; `tva`, la TVA de la ligne taxée ; `regle`,
/// la part payée avant.
struct Vente<'a> {
    lignes: &'a [(&'a str, &'a str)],
    tva: Option<&'a str>,
    regle: Option<&'a str>,
}

/// Valide la vente — codée dès le départ, ou recodée après coup —, puis solde le
/// reste ; rend l'écriture du solde, sans avertissement.
async fn perdre(m: &M, v: &Vente<'_>, codee: bool) -> Value {
    let zero = |t: &str| t == "0.00";
    let code = |t: &str| if zero(t) { m.exonere } else { m.normal };
    let compte = |t: &str| {
        if zero(t) {
            m.produit_exonere
        } else {
            m.compte("3000")
        }
    };
    let id = if codee {
        let l: Vec<_> = v.lignes.iter().map(|(p, t)| (*p, *t, code(t))).collect();
        facture_codee(m, &l).await
    } else {
        let l: Vec<_> = v.lignes.iter().map(|(p, t)| (*p, *t, compte(t))).collect();
        let (id, vente) = facture(m, "2025-02-10", &l).await;
        let mut attributs = Vec::new();
        for (groupe, (prix, taux)) in (1i64..).zip(v.lignes) {
            attributs.push((compte(taux), *prix, vat(code(taux), "base", groupe)));
            if let Some(tva) = v.tva.filter(|_| !zero(taux)) {
                attributs.push((m.c.tva_due, tva, vat(m.normal, "tax", groupe)));
            }
        }
        recoder(&m.c, vente, &attributs).await;
        id
    };
    if let Some(r) = v.regle {
        regler(m, id, r, "2025-03-01").await;
    }
    let (w, e) = solder_lu(m, id, "bad_debt", "2025-05-12").await;
    assert_eq!(w, json!([]), "{:?}", v.lignes);
    e
}

/// Revue P1 (H-1) — arrondi à 5 centimes **actif** : la base de la part à 0 % se
/// borne au débit du compte du solde. À la main : 100.02 arrondi à 100.00, tout
/// perdu → base 100.00 (non 100.02, qui dépassait le débit : erreur 500) ; reste de
/// 25.00 → 25 × 100.02 / 100 = 25.005 → 25.01, borné à 25.00. À 99.98, arrondi à
/// 100.00 : base 99.98, inchangée, et 0.02 sans code.
async fn arrondi_actif_une_part(pool: &MySqlPool, codee: bool) {
    let m = monter(pool).await;
    let diminution = designer_diminution(&m).await;
    arrondir_a_5_centimes(&m).await;
    for (prix, regle, solde, base) in [
        ("99.98", None, dec!(100.00), dec!(99.98)),
        ("100.02", None, dec!(100.00), dec!(100.00)),
        ("100.02", Some("75.00"), dec!(25.00), dec!(25.00)),
    ] {
        let mut attendu = vec![base_codee(diminution, base, m.exonere, 1)];
        if solde > base {
            attendu.push(sans_code(diminution, solde - base, dec!(0)));
        }
        attendu.push(sans_code(m.compte("1100"), dec!(0), solde));
        let v = Vente {
            lignes: &[(prix, "0.00")],
            tva: None,
            regle,
        };
        let e = perdre(&m, &v, codee).await;
        assert_eq!(lignes_de(&e), attendu, "{prix} {regle:?}");
    }
}

/// H-1, facture recodée après coup ([`arrondi_actif_une_part`]).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_arrondi_actif_facture_recodee(pool: MySqlPool) {
    arrondi_actif_une_part(&pool, false).await;
}

/// H-1, facture codée dès le départ ([`arrondi_actif_une_part`]).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_arrondi_actif_facture_codee_des_le_depart(pool: MySqlPool) {
    arrondi_actif_une_part(&pool, true).await;
}

/// H-1, facture codée à deux codes à 0 % : 50.01 + 50.01 = 100.02, arrondi à
/// 100.00 ; l'excédent de 0.02 se retire d'une seule base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_arrondi_actif_deux_codes_a_zero(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let diminution = designer_diminution(&m).await;
    let etranger = code(&pool, cid, ("ET", "CH"), "sale", Some(221), None).await;
    arrondir_a_5_centimes(&m).await;
    let id = facture_codee(
        &m,
        &[("50.01", "0.00", m.exonere), ("50.01", "0.00", etranger)],
    )
    .await;
    let (w, e) = solder_lu(&m, id, "bad_debt", "2025-05-12").await;
    assert_eq!(w, json!([]));
    assert_eq!(
        lignes_de(&e),
        vec![
            base_codee(diminution, dec!(49.99), m.exonere, 1),
            base_codee(diminution, dec!(50.01), etranger, 2),
            sans_code(m.compte("1100"), dec!(0), dec!(100.00)),
        ]
    );
}

/// H-1 — arrondi actif, une part taxée et une part à 0 %, les deux sortes : la
/// borne ne joue pas, rien ne change. À la main : 100.00 à 8,1 % (TVA 8.10) et 100.02
/// à 0 % = 208.12, arrondi à 208.10 ; tout perdu : TVA 8.10, base à 0 % 100.02, reste
/// de la nature 208.10 − 8.10 − 100.02 = 99.98.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2186_arrondi_actif_plusieurs_parts(pool: MySqlPool) {
    let m = monter(&pool).await;
    let diminution = designer_diminution(&m).await;
    arrondir_a_5_centimes(&m).await;
    let v = Vente {
        lignes: &[("100.00", "8.10"), ("100.02", "0.00")],
        tva: Some("8.10"),
        regle: None,
    };
    for codee in [false, true] {
        let e = perdre(&m, &v, codee).await;
        let mut lues: Vec<_> = lignes_de(&e).iter().map(|l| (l.0, l.1, l.2)).collect();
        let mut attendu: Vec<_> = [
            (diminution, dec!(100.02), dec!(0)),
            (diminution, dec!(99.98), dec!(0)),
            (m.c.tva_due, dec!(8.10), dec!(0)),
            (m.compte("1100"), dec!(0), dec!(208.10)),
        ]
        .iter()
        .map(|(c, d, k)| (*c, d.normalize(), k.normalize()))
        .collect();
        lues.sort();
        attendu.sort();
        assert_eq!(lues, attendu, "codée : {codee}");
    }
    let f = formulaire(&m.c, 2).await;
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(-16.2));
    assert_eq!(chiffre(&f, 220), dec!(-200.04));
}
