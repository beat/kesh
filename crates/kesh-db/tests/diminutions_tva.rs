//! Story 85-5 (AC-1, C-5-15) — la forme de la décision de codage d'une
//! diminution, point d'accroche de 86-4a et de 87-1a :
//!
//! - une issue anticipée d'une étape en tête (substitut de l'étape 0 de 86-4a)
//!   n'évalue aucune des étapes suivantes ni les contrôles de l'étape 4 ; elle
//!   ne fait construire la version codée que si elle demande le jugement du gel ;
//! - l'étape 4 juge la liste **rendue** par la construction (une liste modifiée,
//!   substitut de `appliquer_mode_recu_aux_lignes` de 87-1a, est celle que les
//!   contrôles voient) ;
//! - les étapes 1 à 3 lisent le statut reçu, sans le relire.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, StatutTva, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::NewJournalEntryLine;
use kesh_db::errors::DbError;
use kesh_db::repositories::diminutions_tva::{
    ContexteDecision, DecisionDiminution, ETAPES, Etape, Suite, decider_codage_diminution,
};
use kesh_db::repositories::invoice_settlements::SaleEntryLine;
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn servi() -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: None,
            du: d(2024, 1, 1),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2025,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

/// Une vente codée (une base, code 9).
fn vente() -> Vec<SaleEntryLine> {
    vec![SaleEntryLine {
        account_id: 1,
        debit: dec!(0),
        credit: dec!(100),
        vat: Some(LineVat {
            code_id: 9,
            role: VatLineRole::Base,
            group: 1,
            base_amount: None,
        }),
    }]
}

/// Une version codée dont le code n'existe pas : les contrôles, s'ils
/// couraient, rendraient un refus de rang 1 (défaut de construction, 500).
fn version_au_code_inconnu(compte: i64) -> Vec<NewJournalEntryLine> {
    vec![NewJournalEntryLine {
        account_id: compte,
        debit: dec!(100),
        credit: dec!(0),
        project_id: None,
        foreign: None,
        vat: Some(LineVat {
            code_id: 999_999,
            role: VatLineRole::Base,
            group: 1,
            base_amount: None,
        }),
    }]
}

static ETAPES_EVALUEES: AtomicUsize = AtomicUsize::new(0);

fn etape_comptee(_: &ContexteDecision<'_>) -> Suite {
    ETAPES_EVALUEES.fetch_add(1, Ordering::SeqCst);
    Suite::Continuer
}

fn etape_0_sans_gel(_: &ContexteDecision<'_>) -> Suite {
    Suite::Replier {
        avertissement: None,
        juger_le_gel: false,
    }
}

fn etape_0_avec_gel(_: &ContexteDecision<'_>) -> Suite {
    Suite::Replier {
        avertissement: Some(serde_json::json!({ "code": "SUBSTITUT" })),
        juger_le_gel: true,
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_issue_anticipee_court_circuite_les_etapes_et_les_controles(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let statut = servi();
    let lignes = vente();
    let ctx = ContexteDecision {
        lignes_vente: &lignes,
        document_code: true,
        statut: &statut,
    };
    let compte = seeded.accounts["3000"];
    let construites = AtomicUsize::new(0);

    // Sans gel : aucune étape suivante, aucune construction.
    let etapes: [Etape; 3] = [etape_0_sans_gel, etape_comptee, etape_comptee];
    let mut tx = pool.begin().await.unwrap();
    let dec = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &etapes,
        || {
            construites.fetch_add(1, Ordering::SeqCst);
            Ok(version_au_code_inconnu(compte))
        },
    )
    .await
    .unwrap();
    assert!(
        matches!(dec, DecisionDiminution::ReplierSansAvertissement),
        "{dec:?}"
    );
    assert_eq!(ETAPES_EVALUEES.load(Ordering::SeqCst), 0, "étapes 1 à 3");
    assert_eq!(construites.load(Ordering::SeqCst), 0);

    // Avec gel : la version est construite et jugée par le gel seul — les
    // contrôles (qui rendraient un 500 sur ce code inconnu) ne courent pas.
    let etapes: [Etape; 3] = [etape_0_avec_gel, etape_comptee, etape_comptee];
    let dec = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &etapes,
        || {
            construites.fetch_add(1, Ordering::SeqCst);
            Ok(version_au_code_inconnu(compte))
        },
    )
    .await
    .unwrap();
    assert!(
        matches!(&dec, DecisionDiminution::ReplierSignale(a) if a["code"] == "SUBSTITUT"),
        "{dec:?}"
    );
    assert_eq!(ETAPES_EVALUEES.load(Ordering::SeqCst), 0);
    assert_eq!(construites.load(Ordering::SeqCst), 1);
}

/// L'étape 4 juge la liste RENDUE par la construction (substitut de la
/// modification de 87-1a). Revue de code P1 (L6), rendu probant : la liste de
/// départ porte un code **existant** de la société — jugée seule, elle rend un
/// repli (`code_unusable`, la société n'étant pas inscrite à la date : rang 3),
/// jamais un 500 ; seule la modification y pose un code inconnu, que les
/// contrôles voient (défaut de construction → `Invariant`).
#[sqlx::test(migrations = "./test-schema")]
async fn l_etape_4_juge_la_liste_finale(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'CH', 'VN', 'Libellé fictif', 'sale', NULL, 'normal', TRUE, TRUE, TRUE) \
         RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let statut = servi();
    let lignes = vente();
    let ctx = ContexteDecision {
        lignes_vente: &lignes,
        document_code: true,
        statut: &statut,
    };
    let compte = seeded.accounts["3000"];
    let version_valide = || {
        let mut l = version_au_code_inconnu(compte);
        l[0].vat.as_mut().unwrap().code_id = code;
        l
    };
    let mut tx = pool.begin().await.unwrap();
    // Témoin : la liste de départ, jugée telle quelle, se replie.
    let temoin = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &ETAPES,
        || Ok(version_valide()),
    )
    .await
    .unwrap();
    assert!(
        matches!(&temoin, DecisionDiminution::ReplierSignale(a)
            if a["details"]["reason"] == "code_unusable"),
        "{temoin:?}"
    );
    // La liste modifiée : c'est elle que les contrôles jugent.
    let r = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &ETAPES,
        || {
            let mut l = version_valide();
            l[0].vat.as_mut().unwrap().code_id = 888_888;
            Ok(l)
        },
    )
    .await;
    assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
}

/// La production enchaîne l'étape 1 puis le prédicat : une vente non codée se
/// replie sans construire la version codée.
#[sqlx::test(migrations = "./test-schema")]
async fn une_vente_non_codee_ne_construit_rien(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let statut = servi();
    let mut lignes = vente();
    lignes[0].vat = None;
    let ctx = ContexteDecision {
        lignes_vente: &lignes,
        document_code: true,
        statut: &statut,
    };
    let mut tx = pool.begin().await.unwrap();
    let dec = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &ETAPES,
        || panic!("aucune construction pour une vente non codée"),
    )
    .await
    .unwrap();
    assert!(
        matches!(&dec, DecisionDiminution::ReplierSignale(a)
            if a["details"]["reason"] == "origin_not_coded"),
        "{dec:?}"
    );
}
