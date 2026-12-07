//! Le formulaire de décompte de la TVA (méthode effective) et la liste des
//! périodes d'une année — Story 83-1b (TVA-3 de la conception, ligne 3.1).
//!
//! Des **lectures sans trace qui rendent directement** (règle R5, patron de
//! `rapports::synthese_accueil`) : la concordance (83-3a) et l'export XML
//! (83-5b) les appellent telles quelles ; la version tracée est
//! [`rapports::formulaire_tva_rapport`](crate::services::rapports::formulaire_tva_rapport).
//!
//! **Un seul calcul** : les périodes, les bornes assujetties, le caractère
//! provisoire, les motifs d'indisponibilité et le formulaire sont les fonctions
//! pures de `kesh_core::accounting::vat_form` (Story 83-1a) ; ce module lit et
//! assemble, il ne calcule aucun chiffre et ne réécrit aucun contrôle. Le seul
//! refus jugé ici est `year_not_set`, qui précède l'existence d'un réglage, et
//! la forme du numéro de période.
//!
//! **Un seul instantané pour le formulaire** (`periodes_de_l_annee_tva`, qui ne
//! lit que le réglage et les inscriptions, n'en ouvre pas) : le réglage, les inscriptions, les lignes, les codes
//! et les taux se lisent sur la connexion d'un instantané de lecture cohérent
//! ([`ReadSnapshot`]) pris une fois au pool de la `Lecture`, si bien qu'une
//! écriture concurrente ne glisse pas entre le réglage et les lignes
//! ([`formulaire_tva_et_entree_sur`] reçoit une connexion : 83-3a y passe celle
//! de son propre instantané). La date du jour est celle de l'horloge de la
//! `Lecture` (jour de Zurich), jamais l'heure système.

use chrono::NaiveDate;
use kesh_core::accounting::vat_form::{
    EntreeFormulaire, FormulaireTva, MotifFormulaireIndisponible, PeriodeCalendaire,
    bornes_assujetties, calculer_formulaire, est_provisoire, motif_d_indisponibilite, periode,
    periodes_de_l_annee,
};
use kesh_core::accounting::vat_settings::{Inscription, ReglageAnnee};
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{vat_form, vat_settings};
use kesh_db::snapshot::ReadSnapshot;
use serde::Serialize;
use sqlx::MySqlConnection;

use crate::errors::AppError;
use crate::services::acces::ContexteAcces;
use crate::services::poignees::Lecture;
use crate::services::rapports::EXIGENCES_FORMULAIRE_TVA;

/// Le réglage de l'année et les inscriptions suisses, lus sur la connexion ;
/// `409 year_not_set` si l'année n'a pas de ligne `vat_years`.
async fn reglage_et_inscriptions(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
    period: Option<&str>,
) -> Result<(ReglageAnnee, Vec<Inscription>), AppError> {
    let (registrations, years) = vat_settings::load_for_company_on(conn, company_id).await?;
    let annee = years
        .iter()
        .find(|y| i32::from(y.year) == year)
        .ok_or_else(|| AppError::VatFormUnavailable {
            reason: MotifFormulaireIndisponible::YearNotSet,
            year,
            period: period.map(str::to_string),
            method: None,
        })?;
    let reglage = annee.reglage().ok_or_else(|| {
        AppError::Database(DbError::Invariant(format!(
            "vat_years {} : énumération inconnue",
            annee.id
        )))
    })?;
    let inscriptions = registrations.iter().map(|r| r.inscription()).collect();
    Ok((reglage, inscriptions))
}

/// Le refus `409` d'un motif rendu par `motif_d_indisponibilite` (83-1a) ;
/// `details.method` pour `method_not_served`.
fn refus_du_motif(
    motif: MotifFormulaireIndisponible,
    reglage: &ReglageAnnee,
    period: Option<&str>,
) -> AppError {
    AppError::VatFormUnavailable {
        reason: motif,
        year: reglage.year,
        period: period.map(str::to_string),
        method: (motif == MotifFormulaireIndisponible::MethodNotServed)
            .then(|| reglage.method.as_str()),
    }
}

/// Le numéro d'une période tel qu'écrit dans le chemin : des chiffres ASCII
/// seulement (ni signe ni blanc ; `01` vaut 1), dans `1..=n` pour la
/// périodicité de l'année ; sinon `404 VAT_PERIOD_NOT_FOUND`.
fn periode_du_chemin(reglage: &ReglageAnnee, brut: &str) -> Result<PeriodeCalendaire, AppError> {
    let trouvee = (!brut.is_empty() && brut.bytes().all(|b| b.is_ascii_digit()))
        .then(|| brut.parse::<u32>().ok())
        .flatten()
        .and_then(|n| periode(reglage.year, reglage.periodicity, n));
    trouvee.ok_or_else(|| AppError::VatPeriodNotFound {
        year: reglage.year,
        period: brut.to_string(),
        periodicity: reglage.periodicity.as_str(),
        count: periodes_de_l_annee(reglage.year, reglage.periodicity).len() as u32,
    })
}

/// Le formulaire de décompte d'une période **et son entrée**, lus sur la
/// connexion donnée (celle d'un instantané de lecture, pour la concordance).
///
/// Ordre des contrôles (AC-2) : `year_not_set`, puis le numéro de période
/// (`404`), puis méthode, mode et couverture, **par la fonction pure**
/// `motif_d_indisponibilite` ; puis la lecture des lignes de la période
/// calendaire, de leurs codes, des taux à la date, de l'historique des taux, et
/// le calcul. Exige `EXIGENCES_FORMULAIRE_TVA.affichage` avant toute lecture.
pub async fn formulaire_tva_et_entree_sur(
    conn: &mut MySqlConnection,
    acces: &ContexteAcces,
    aujourd_hui: NaiveDate,
    year: i32,
    period: &str,
) -> Result<(EntreeFormulaire, FormulaireTva), AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let company_id = acces.company_id();
    let (reglage, inscriptions) =
        reglage_et_inscriptions(conn, company_id, year, Some(period)).await?;
    let periode = periode_du_chemin(&reglage, period)?;
    if let Some(motif) = motif_d_indisponibilite(&reglage, &periode, &inscriptions) {
        return Err(refus_du_motif(motif, &reglage, Some(period)));
    }
    let lignes =
        vat_form::lignes_codees_suisses(&mut *conn, company_id, periode.du, periode.au).await?;
    let codes = vat_form::codes_des_lignes(&mut *conn, company_id, &lignes).await?;
    let taux = vat_form::taux_des_lignes(conn, company_id, &lignes, &codes).await?;
    let historique_des_taux = vat_form::historique_des_taux(&mut *conn, company_id).await?;
    let entree = EntreeFormulaire {
        reglage,
        periode,
        inscriptions,
        lignes,
        codes,
        taux,
        historique_des_taux,
        aujourd_hui,
    };
    let formulaire = calculer_formulaire(&entree);
    Ok((entree, formulaire))
}

/// Le formulaire de décompte d'une période et son entrée (AC-6, D-1b-1) : la
/// seule fonction qui lit, sur un instantané de lecture pris une fois au pool de
/// la `Lecture`, au jour de son horloge. `year` est contrôlée par le handler
/// (`annee_du_chemin`, `400`) ; `period` est le segment brut du chemin.
pub async fn formulaire_tva_et_entree(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
) -> Result<(EntreeFormulaire, FormulaireTva), AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let mut instantane = ReadSnapshot::begin(lecture.pool()).await?;
    let lu = formulaire_tva_et_entree_sur(
        instantane.conn(),
        acces,
        lecture.aujourd_hui(),
        year,
        period,
    )
    .await?;
    instantane.finish().await?;
    Ok(lu)
}

/// [`formulaire_tva_et_entree`], l'entrée jetée.
pub async fn formulaire_tva(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
) -> Result<FormulaireTva, AppError> {
    formulaire_tva_et_entree(acces, lecture, year, period)
        .await
        .map(|(_, formulaire)| formulaire)
}

/// Une période de la liste (AC-3) : bornes calendaires, bornes assujetties
/// (`null` si aucun jour n'est couvert), caractère provisoire, disponibilité du
/// formulaire et, sinon, son motif — celui que rendrait la route du formulaire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeDeLaListe {
    pub number: u32,
    pub calendar_from: NaiveDate,
    pub calendar_till: NaiveDate,
    pub from: Option<NaiveDate>,
    pub till: Option<NaiveDate>,
    pub provisional: bool,
    pub available: bool,
    pub unavailable_reason: Option<MotifFormulaireIndisponible>,
}

/// La liste des périodes d'une année réglée (AC-3), `GET /vat-periods/{year}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodesDeLAnnee {
    pub year: i32,
    pub method: &'static str,
    pub periodicity: &'static str,
    pub consideration: &'static str,
    #[serde(rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: bool,
    pub periods: Vec<PeriodeDeLaListe>,
}

/// La liste des périodes d'une année (AC-3) : pour une année réglée (sinon `409
/// year_not_set`, `period: null`), chaque période de sa périodicité, calculée
/// par les seules fonctions pures de 83-1a ; le motif d'une période est celui
/// de `motif_d_indisponibilite`, que la route du formulaire appelle aussi.
/// Lecture sans trace (comme `GET /vat-settings`).
pub async fn periodes_de_l_annee_tva(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
) -> Result<PeriodesDeLAnnee, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
    let (reglage, inscriptions) =
        reglage_et_inscriptions(&mut conn, acces.company_id(), year, None).await?;
    let aujourd_hui = lecture.aujourd_hui();
    let periods = periodes_de_l_annee(reglage.year, reglage.periodicity)
        .into_iter()
        .map(|p| {
            let bornes = bornes_assujetties(&p, &inscriptions);
            let motif = motif_d_indisponibilite(&reglage, &p, &inscriptions);
            let fin = bornes.map_or(p.au, |(_, au)| au);
            PeriodeDeLaListe {
                number: p.numero,
                calendar_from: p.du,
                calendar_till: p.au,
                from: bornes.map(|(du, _)| du),
                till: bornes.map(|(_, au)| au),
                provisional: est_provisoire(fin, aujourd_hui),
                available: motif.is_none(),
                unavailable_reason: motif,
            }
        })
        .collect();
    Ok(PeriodesDeLAnnee {
        year: reglage.year,
        method: reglage.method.as_str(),
        periodicity: reglage.periodicity.as_str(),
        consideration: reglage.consideration.as_str(),
        round_payable_to_5ct: reglage.round_payable_to_5ct,
        periods,
    })
}
