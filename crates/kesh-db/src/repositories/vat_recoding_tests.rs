//! Tests du dépôt du recodage (Story 82-3b) : classement des refus d'élément,
//! boucle de lot générique, faits de gel en lot, lecture d'une page (requêtes
//! en nombre borné, aucun verrou). Fixtures fictives ; aucun code du jeu
//! suisse n'est nommé (les codes sont créés par les tests).

use super::*;
use crate::entities::audit_log::Acteur;
use crate::entities::journal_entry::Journal;
use crate::entities::{NewJournalEntry, VatRegistrationFields};
use crate::errors::ClosedPeriodExposure;
use crate::repositories::journal_entries;
use crate::test_fixtures::{SeededCompany, chf_line, seed_accounting_company};
use kesh_core::accounting::freezes::FreezeLevel;
use kesh_core::accounting::vat_lines::CodeRefusTva;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

// --- refus_d_element --------------------------------------------------------

fn exposition() -> ClosedPeriodExposure {
    ClosedPeriodExposure {
        entry_count: 1,
        fiscal_years: Vec::new(),
        locked_through: None,
    }
}

/// Les refus d'élément, un par variante classée `true`.
fn refus_d_element_attendus() -> Vec<DbError> {
    vec![
        DbError::NotFound,
        DbError::OptimisticLockConflict,
        DbError::FiscalYearClosed,
        DbError::LaterFiscalYearClosed {
            fiscal_year_id: 1,
            fiscal_year_name: "Exercice".into(),
        },
        DbError::AccountFrozen {
            account_id: 1,
            account_number: "4000".into(),
            level: FreezeLevel::Full,
            frozen_through: d(2024, 12, 31),
            attempted: d(2024, 3, 1),
        },
        DbError::EntryIsFxRevaluation,
        DbError::LineAttributesClosedPeriod(exposition()),
        DbError::LineAttributesClosedPeriodAdminOnly(exposition()),
        DbError::LineAttributesUnknownLine { position: 1 },
        DbError::VatLineRefused(RefusTva {
            code: CodeRefusTva::CodeNotFound,
            ligne: 1,
            groupe: None,
            motif_non_assujetti: None,
        }),
        DbError::VatRecodingRefused(RefusRecodage::BeforeFirstYear { year: None }),
        DbError::VatRecodingRefused(RefusRecodage::LineAlreadyCoded { line_id: 1 }),
        DbError::VatRecodingRefused(RefusRecodage::ReceivedMode),
        DbError::VatRecodingRefused(RefusRecodage::NetRateVatLine {
            method: VatMethod::NetTaxRate,
        }),
    ]
}

/// L'ensemble clos des `errorCode` d'un élément refusé (AC-4, § 10).
const CODES_D_ELEMENT: &[&str] = &[
    "NOT_FOUND",
    "OPTIMISTIC_LOCK_CONFLICT",
    "FISCAL_YEAR_CLOSED",
    "LATER_FISCAL_YEAR_CLOSED",
    "ACCOUNT_FROZEN",
    "ENTRY_IS_FX_REVALUATION",
    "LINE_ATTRIBUTES_CLOSED_PERIOD",
    "LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY",
    "LINE_ATTRIBUTES_UNKNOWN_LINE",
    "VAT_RECODING_BEFORE_FIRST_YEAR",
    "VAT_RECODING_LINE_ALREADY_CODED",
    "VAT_RECODING_RECEIVED_MODE",
    "VAT_RECODING_NET_RATE_VAT_LINE",
];

#[test]
fn chaque_refus_d_element_est_classe_et_rend_un_code_de_l_ensemble() {
    for e in refus_d_element_attendus() {
        assert!(refus_d_element(&e), "{e:?} est un refus d'élément");
        let code = e.error_code();
        assert!(
            CODES_D_ELEMENT.contains(&code) || code.starts_with("VAT_"),
            "{e:?} rend {code}, hors de l'ensemble clos"
        );
    }
}

#[test]
fn les_erreurs_non_metier_sont_des_erreurs_du_lot() {
    for e in [
        DbError::Invariant("x".into()),
        DbError::Sqlx(sqlx::Error::RowNotFound),
        DbError::ConnectionUnavailable("x".into()),
        DbError::InvalidInput("x".into()),
        DbError::DataLengthOrRange("x".into()),
        DbError::UniqueConstraintViolation("x".into()),
        DbError::PeriodLocked {
            locked_through: d(2024, 1, 1),
            attempted: d(2024, 1, 1),
        },
        DbError::ProjectReassignmentClosedPeriod(exposition()),
        DbError::EntryIsReversed,
    ] {
        assert!(!refus_d_element(&e), "{e:?} n'est pas un refus d'élément");
    }
}

// --- appliquer_lot -----------------------------------------------------------

/// Un geste d'essai, **autre** que le recodage : écrit l'identifiant dans une
/// table temporaire, puis refuse `2` (refus d'élément) ou `99` (erreur du lot).
struct GesteEssai;

impl GesteDeLot<i64> for GesteEssai {
    type Accepte = i64;

    async fn appliquer<'a>(
        &'a self,
        tx: &'a mut Transaction<'static, MySql>,
        element: &'a i64,
    ) -> Result<i64, DbError> {
        sqlx::query("INSERT INTO essai_lot (id) VALUES (?)")
            .bind(element)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;
        match element {
            2 => Err(DbError::OptimisticLockConflict),
            99 => Err(DbError::Invariant("erreur du lot".into())),
            n => Ok(n * 10),
        }
    }
}

async fn lot_d_essai(
    pool: &MySqlPool,
    elements: &[i64],
) -> (Result<Vec<SortElement<i64>>, DbError>, Vec<i64>) {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("CREATE TEMPORARY TABLE essai_lot (id BIGINT PRIMARY KEY)")
        .execute(&mut *tx)
        .await
        .unwrap();
    let r = appliquer_lot(&mut tx, elements, |e| *e, &GesteEssai).await;
    let ecrits: Vec<i64> = sqlx::query_scalar("SELECT id FROM essai_lot ORDER BY id")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    (r, ecrits)
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_boucle_annule_le_seul_element_refuse(pool: MySqlPool) {
    let (r, ecrits) = lot_d_essai(&pool, &[1, 2, 3]).await;
    let sorts = r.unwrap();
    assert_eq!(sorts.len(), 3);
    assert!(matches!(sorts[0], (1, Ok(10))));
    assert!(matches!(
        sorts[1],
        (2, Err(DbError::OptimisticLockConflict))
    ));
    assert!(matches!(sorts[2], (3, Ok(30))));
    assert_eq!(ecrits, vec![1, 3], "rien d'écrit pour l'élément refusé");
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_erreur_du_lot_remonte_sans_element_suivant(pool: MySqlPool) {
    let (r, ecrits) = lot_d_essai(&pool, &[1, 99, 3]).await;
    assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
    assert_eq!(
        ecrits,
        vec![1, 99],
        "ni retour au point de sauvegarde, ni élément suivant"
    );
}

// --- faits de gel en lot -----------------------------------------------------

fn admin(s: &SeededCompany) -> Acteur {
    Acteur::utilisateur(s.admin_user_id)
}

async fn ecriture(
    pool: &MySqlPool,
    s: &SeededCompany,
    date: NaiveDate,
    lignes: &[(&str, Decimal, Decimal)],
) -> i64 {
    journal_entries::create(
        pool,
        s.fiscal_year_id,
        admin(s),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: date,
            journal: Journal::OD,
            description: "Écriture à recoder".into(),
            project_id: None,
            lines: lignes
                .iter()
                .map(|(c, dt, ct)| chf_line(s.accounts[c], *dt, *ct))
                .collect(),
        },
    )
    .await
    .expect("écriture de montage")
    .entry
    .id
}

async fn vente(pool: &MySqlPool, s: &SeededCompany, date: NaiveDate) -> i64 {
    ecriture(
        pool,
        s,
        date,
        &[
            ("1100", dec!(100), Decimal::ZERO),
            ("3000", Decimal::ZERO, dec!(100)),
        ],
    )
    .await
}

#[sqlx::test(migrations = "./test-schema")]
async fn les_faits_en_lot_egalent_les_faits_unitaires(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = vente(&pool, &s, d(2024, 3, 1)).await;
    let b = ecriture(
        &pool,
        &s,
        d(2024, 6, 1),
        &[
            ("4000", dec!(50), Decimal::ZERO),
            ("1000", Decimal::ZERO, dec!(50)),
        ],
    )
    .await;
    sqlx::query("UPDATE accounts SET frozen_amounts_through = ? WHERE id = ?")
        .bind(d(2024, 12, 31))
        .bind(s.accounts["4000"])
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(d(2024, 4, 30))
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let lot = journal_entries::screen_freeze_facts_many(&mut tx, s.company_id, &[b, a, 999_999])
        .await
        .unwrap();
    assert_eq!(lot.len(), 2, "une écriture absente manque au résultat");
    for id in [a, b] {
        let unitaire = journal_entries::modification_state(&mut tx, s.company_id, id)
            .await
            .unwrap();
        let (faits, date, comptes) = &lot[&id];
        let permission = freezes::edit_permission(&freezes::gels_from_facts(
            faits,
            EtatEcriture {
                date: *date,
                account_ids: comptes,
            },
        ));
        assert_eq!(permission, unitaire.permission, "écriture {id}");
    }
    tx.rollback().await.unwrap();
}

// --- lecture d'une page -------------------------------------------------------

/// Inscrit la société dès 2020 et règle 2024 (effective, convenu) ; crée un
/// code de vente imposable valide en effective, posé en défaut sur 3000.
async fn societe_assujettie(pool: &MySqlPool, s: &SeededCompany) -> i64 {
    sqlx::query(
        "UPDATE vat_rates SET category = 'normal' \
         WHERE company_id = ? AND label = 'product-vat-normal'",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        s.company_id,
        &VatRegistrationFields {
            registered_from: d(2020, 1, 1),
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    vat_settings::create_year_in_tx(
        &mut tx,
        s.company_id,
        &ReglageAnnee {
            year: 2024,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'ESSAI', 'Libellé', 'sale', 'normal', TRUE, FALSE, FALSE, 100) RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(s.accounts["3000"])
        .execute(pool)
        .await
        .unwrap();
    code
}

/// Le nombre d'instructions envoyées par la connexion (`Questions`).
async fn instructions(conn: &mut MySqlConnection) -> i64 {
    let (_, v): (String, String) = sqlx::query_as("SHOW SESSION STATUS LIKE 'Questions'")
        .fetch_one(conn)
        .await
        .unwrap();
    v.parse().unwrap()
}

/// Les instructions d'une page de toute la période.
async fn requetes_d_une_page(pool: &MySqlPool, s: &SeededCompany) -> (i64, usize) {
    let mut tx = pool.begin().await.unwrap();
    let comptes = comptes_selectionnes(&mut tx, s.company_id, None)
        .await
        .unwrap()
        .unwrap();
    let avant = instructions(&mut tx).await;
    let page = lire_page(
        &mut tx,
        s.company_id,
        &FiltrePage {
            from: d(2024, 1, 1),
            to: d(2024, 12, 31),
            comptes: &comptes,
            apres: None,
            limit: 200,
        },
    )
    .await
    .unwrap();
    let apres = instructions(&mut tx).await;
    tx.rollback().await.unwrap();
    (apres - avant - 1, page.entries.len())
}

/// AC-3 : le nombre de requêtes d'une page ne croît pas avec le nombre
/// d'écritures (faits de gel en lot, codes une fois, taux mémorisés).
#[sqlx::test(migrations = "./test-schema")]
async fn une_page_lit_en_un_nombre_borne_de_requetes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    societe_assujettie(&pool, &s).await;
    for j in 1..=3 {
        vente(&pool, &s, d(2024, 3, j)).await;
    }
    let (trois, n) = requetes_d_une_page(&pool, &s).await;
    assert_eq!(n, 3);
    for j in 4..=30 {
        vente(&pool, &s, d(2024, 3, j.min(28))).await;
    }
    let (trente, n) = requetes_d_une_page(&pool, &s).await;
    assert_eq!(n, 30);
    assert_eq!(
        trois, trente,
        "même nombre de requêtes pour 3 et 30 écritures"
    );
}

/// AC-3 : la lecture d'une page ne prend aucun verrou (ni écriture, ni
/// compte) : une transaction concurrente les prend sans attendre.
#[sqlx::test(migrations = "./test-schema")]
async fn la_lecture_d_une_page_ne_tient_aucun_verrou(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    societe_assujettie(&pool, &s).await;
    let id = vente(&pool, &s, d(2024, 3, 1)).await;
    let mut tx = pool.begin().await.unwrap();
    let comptes = comptes_selectionnes(&mut tx, s.company_id, None)
        .await
        .unwrap()
        .unwrap();
    let page = lire_page(
        &mut tx,
        s.company_id,
        &FiltrePage {
            from: d(2024, 1, 1),
            to: d(2024, 12, 31),
            comptes: &comptes,
            apres: None,
            limit: 50,
        },
    )
    .await
    .unwrap();
    assert_eq!(page.entries.len(), 1);
    for (sonde, cible) in [
        (
            "SELECT id FROM journal_entries WHERE id = ? FOR UPDATE NOWAIT",
            id,
        ),
        (
            "SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT",
            s.accounts["3000"],
        ),
        (
            "SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT",
            s.accounts["1100"],
        ),
    ] {
        assert!(
            crate::test_fixtures::sonde_verrou_nowait(&pool, sonde, cible).await,
            "{sonde} ({cible}) : libre"
        );
    }
    tx.rollback().await.unwrap();
}
