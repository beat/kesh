//! Routes `/api/v1/vat-returns` — les décomptes de TVA déposés (Story 84-3a,
//! Epic 84, TVA-4 de la conception, § 6.1).
//!
//! - `GET /vat-returns?year=` : les décomptes de l'année et le statut de dépôt
//!   de chaque période ; `GET /vat-returns/{id}` : le décompte ;
//!   `GET /vat-returns/{id}/lines` : les lignes de son instantané ;
//!   `GET /vat-returns/{id}/xml` : le XML eCH-0217 **de l'instantané**, tracé
//!   `report.exported`. Tous rôles, clés d'API comprises.
//! - `POST /vat-returns` : fige le décompte d'une période terminée dans un
//!   brouillon ; `POST /vat-returns/{id}/file` : « J'ai déposé ce décompte » ;
//!   `DELETE /vat-returns/{id}` : supprime un **brouillon** (un dépôt ne se
//!   supprime jamais, art. 70 LTVA). Comptable et Administrateur, clés
//!   `read-write` du même rang.
//!
//! Les lectures passent par `services::depots_tva` ; les trois écritures se
//! font ici, en une transaction chacune, par le dépôt `kesh-db` de 84-1, avec
//! leur audit (acteur par `for_actor`, clé d'API comprise) dans la même
//! transaction (C-3a-12). La société est celle de `current_user`, jamais un
//! paramètre ; un décompte d'une autre société rend `404 VAT_RETURN_NOT_FOUND`.
//!
//! **Ordre des verrous** (C-0-8, C-0-13) : pris par les fonctions de 84-1 et
//! du service ; le dépôt ne lit rien dans sa transaction avant
//! `lock_for_filing_in_tx` (rangs 1 à 5), qui ouvre ainsi la vue de lecture du
//! recalcul **après** ses verrous. Il est enveloppé dans
//! `retry_app_on_deadlock` (opération `vat_returns::file`), et ce rejeu est un
//! **moyen**, non une défense : un écrivain du journal tient l'exercice puis prend
//! le verrou partagé de la clé étrangère sur `companies`, quand le dépôt tient la
//! sentinelle de société puis attend l'exercice — un cycle réel (1213), dont la
//! victime est rejouée.

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::accounting::vat_returns::{RefusDecompte, VatReturnKind};
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{audit_log, vat_returns};
use serde::Deserialize;
use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::errors::AppError;
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::retry::retry_app_on_deadlock;
use crate::routes::vat_periods::reponse_du_xml_avec;
use crate::routes::vat_settings::annee_du_chemin;
use crate::services::acces::ContexteAcces;
use crate::services::depots_tva::{
    self, EXIGENCE_DEPOSER, Ecarts, controler_periode_finie, controler_periode_libre_in_tx,
    creer_brouillon_in_tx, ecarts_du_brouillon_in_tx, erreur_du_depot, montant_calcule,
    xml_de_l_instantane,
};
use crate::services::vat_xml::traduire_par_l_installation;

use super::tx::{begin, commit};

// ---------------------------------------------------------------------------
// Corps des requêtes
// ---------------------------------------------------------------------------

/// Corps de `POST /vat-returns` (AC-2).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVatReturnBody {
    pub year: i32,
    pub period: u32,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default, rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: Option<bool>,
}

impl_validation_extractor!(
    CreateVatReturnExtractor,
    CreateVatReturnBody,
    "year, period, kind?, roundPayableTo5ct?"
);

/// Corps de `POST /vat-returns/{id}/file` (AC-9).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileVatReturnBody {
    pub version: i32,
    #[serde(default)]
    pub acknowledge_stale: Option<bool>,
}

impl_validation_extractor!(
    FileVatReturnExtractor,
    FileVatReturnBody,
    "version, acknowledgeStale?"
);

/// Corps de `DELETE /vat-returns/{id}` (AC-13).
#[derive(Debug, Deserialize)]
pub struct DeleteVatReturnBody {
    pub version: i32,
}

impl_validation_extractor!(DeleteVatReturnExtractor, DeleteVatReturnBody, "version");

/// Le genre demandé à la création (C-3a-5) : `initial` seul ici ; `correction`
/// se crée par `POST /vat-returns/{id}/corrections` (84-4a), `annual` par 84-5.
fn genre_de_la_creation(kind: Option<&str>) -> Result<VatReturnKind, AppError> {
    match kind {
        None => Ok(VatReturnKind::Initial),
        Some(k) => match k.parse::<VatReturnKind>() {
            Ok(VatReturnKind::Initial) => Ok(VatReturnKind::Initial),
            Ok(VatReturnKind::Correction) => Err(AppError::Validation(
                "kind : un décompte rectificatif se crée par POST /api/v1/vat-returns/{id}/corrections"
                    .to_string(),
            )),
            Ok(VatReturnKind::Annual) => Err(AppError::Validation(
                "kind : la concordance annuelle ne se crée pas encore par cette route".to_string(),
            )),
            Err(_) => Err(AppError::Validation(format!(
                "kind : « {k} » n'est pas un genre de décompte (initial)"
            ))),
        },
    }
}

/// La période du corps (C-3a-21 b) : de 1 à 12.
fn periode_du_corps(period: u32) -> Result<u32, AppError> {
    if (1..=12).contains(&period) {
        Ok(period)
    } else {
        Err(AppError::Validation(format!(
            "period : {period} n'est pas une période de 1 à 12"
        )))
    }
}

// ---------------------------------------------------------------------------
// Lectures
// ---------------------------------------------------------------------------

/// `GET /api/v1/vat-returns?year=` (AC-7) : `year` obligatoire (C-3a-14).
pub async fn list_vat_returns(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(paires): Query<Vec<(String, String)>>,
) -> Result<Json<depots_tva::DepotsDeLAnnee>, AppError> {
    let mut annees = paires.iter().filter(|(n, _)| n == "year");
    let brut = match (annees.next(), annees.next()) {
        (Some((_, v)), None) => v.as_str(),
        (None, _) => {
            return Err(AppError::Validation("year : paramètre requis".to_string()));
        }
        (Some(_), Some(_)) => {
            return Err(AppError::Validation(
                "year : le paramètre ne peut être donné qu'une fois".to_string(),
            ));
        }
    };
    let year = annee_du_chemin(brut)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        depots_tva::depots_de_l_annee(&acces, &state.lecture(), year).await?,
    ))
}

/// `GET /api/v1/vat-returns/{id}` (AC-5).
pub async fn get_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<depots_tva::DetailDuDepot>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        depots_tva::detail_du_depot(&acces, &state.lecture(), id).await?,
    ))
}

/// `GET /api/v1/vat-returns/{id}/lines` (AC-6).
pub async fn get_vat_return_lines(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<kesh_core::accounting::vat_returns::LigneInstantanee>>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        depots_tva::lignes_du_depot(&acces, &state.lecture(), id).await?,
    ))
}

/// `GET /api/v1/vat-returns/{id}/xml` (AC-8) : le XML de l'instantané, même
/// réponse que 83-5b, l'en-tête `Kesh-Vat-Xml-Report` augmenté de
/// `vatReturnId`, `status` et `matchesFiledSha256`.
pub async fn export_vat_return_xml(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    let depot = depots_tva::xml_du_depot(&acces, &state.lecture(), &state.trace(), id).await?;
    let en_tete = depot.valeur_de_l_en_tete();
    reponse_du_xml_avec(&state.i18n, depot.fichier, en_tete)
}

// ---------------------------------------------------------------------------
// Écritures
// ---------------------------------------------------------------------------

/// L'audit d'un geste sur un décompte, dans la transaction (AC-15) ; l'entrée
/// est construite au site d'appel, l'action en littéral (garde
/// `tests/audit_label_registry.rs`).
async fn auditer(
    tx: &mut Transaction<'_, MySql>,
    entree: NewAuditLogEntry,
) -> Result<(), AppError> {
    audit_log::insert_in_tx(tx, entree).await?;
    Ok(())
}

/// Les clés communes des `details` d'audit d'un décompte.
fn details_communs(v: &VatReturnRecord) -> serde_json::Value {
    serde_json::json!({
        "year": v.year,
        "period": v.period,
        "kind": v.kind,
        "revision": v.revision,
    })
}

/// `POST /api/v1/vat-returns` (AC-2) : le brouillon d'une période terminée,
/// figé par `creer_brouillon_in_tx` ; `201`, le décompte, `Location`.
pub async fn create_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    CreateVatReturnExtractor(body): CreateVatReturnExtractor,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    let kind = genre_de_la_creation(body.kind.as_deref())?;
    let period = periode_du_corps(body.period)?;
    // L'année, bornée comme celle de `GET /?year=` (revue P1, L5).
    let year = annee_du_chemin(&body.year.to_string())?;
    let mut tx = begin(&state).await?;
    let v = creer_brouillon_in_tx(
        &mut tx,
        &acces,
        &*state.horloge,
        year,
        period,
        kind,
        None,
        body.round_payable_to_5ct,
    )
    .await?;
    let i = v.instantane()?;
    let lignes = vat_returns::list_lines_on(&mut tx, current_user.company_id, v.id).await?;
    let mut details = details_communs(&v);
    details["period_start"] = serde_json::json!(v.period_start.to_string());
    details["period_end"] = serde_json::json!(v.period_end.to_string());
    details["method"] = serde_json::json!(v.method);
    details["periodicity"] = serde_json::json!(v.periodicity);
    details["consideration"] = serde_json::json!(v.consideration);
    details["rounding_5ct"] = serde_json::json!(v.rounding_5ct);
    details["computed_amount_due"] = serde_json::json!(montant_calcule(&i).to_string());
    details["lines"] = serde_json::json!(lignes.len());
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "vat_return.created",
            "vat_return",
            v.id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    // Le détail bâti depuis l'enregistrement lu dans la transaction (revue P1, L8).
    let detail = depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &v).await?;
    let location = HeaderValue::from_str(&format!("/api/v1/vat-returns/{}", v.id))
        .map_err(|e| AppError::Internal(format!("en-tête Location : {e}")))?;
    let mut reponse = (StatusCode::CREATED, Json(detail)).into_response();
    reponse.headers_mut().insert(header::LOCATION, location);
    Ok(reponse)
}

/// Ce que le dépôt rend de sa transaction.
struct Depose {
    stale_acknowledged: bool,
    books_locked_through: Option<NaiveDate>,
    /// L'enregistrement déposé, lu dans la transaction (revue P1, L8).
    deposee: VatReturnRecord,
}

/// La transaction du dépôt (AC-9), rejouée sur interblocage (cycle réel avec les
/// écrivains du journal, doc-comment du module).
async fn deposer(
    state: &AppState,
    user: &CurrentUser,
    acces: &ContexteAcces,
    id: i64,
    body: &FileVatReturnBody,
) -> Result<Depose, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    // Étape 2 : les rangs 1 à 5, **première instruction** (aucune lecture
    // ordinaire avant : la vue du recalcul s'ouvre après les verrous).
    let v = vat_returns::lock_for_filing_in_tx(&mut tx, company_id, id, body.version)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    // Étape 3 : une autre version déposée de la période (défense).
    controler_periode_libre_in_tx(&mut tx, acces, &v).await?;
    let i = v.instantane()?;
    // Étape 4 : période finie (défense).
    controler_periode_finie(&i, state.horloge.aujourd_hui())?;
    // Étape 5 : recalcul et comparaison, `match` exhaustif sur le genre.
    let kind = v.kind()?;
    let ecarts: Ecarts = match kind {
        VatReturnKind::Initial | VatReturnKind::Correction => {
            ecarts_du_brouillon_in_tx(&mut tx, acces, &*state.horloge, &v, &i).await?
        }
        // Servi par 84-5 (concordance annuelle) ; inatteignable avant elle.
        VatReturnKind::Annual => {
            return Err(AppError::VatXmlSubmissionTypeNotServed { submission_type: 3 });
        }
    };
    let perime = !ecarts.est_vide();
    // C-0-20 : un réglage de l'année changé ou disparu refuse le dépôt, accusé ou
    // non ; seul un grand livre changé se dépose avec l'accusé.
    if perime && (!ecarts.acknowledgeable() || body.acknowledge_stale != Some(true)) {
        return Err(AppError::VatReturnStale(Box::new(ecarts)));
    }
    // Étape 6 : le XML de l'instantané et son empreinte.
    let produit = xml_de_l_instantane(Some(id), kind, &i, &traduire_par_l_installation)?;
    let xml_sha256 = crate::exports::metadata::sha256_hex(produit.xml.as_bytes());
    // Étape 7 : le dépôt, à l'instant de l'horloge lu après les verrous (C-0-18).
    let filed_at = state.horloge.maintenant().naive_utc();
    let deposee = vat_returns::mark_filed_in_tx(
        &mut tx,
        company_id,
        id,
        user.user_id,
        filed_at,
        Some(&xml_sha256),
    )
    .await
    .map_err(|e| match e {
        DbError::VatReturnRefused(RefusDecompte::NonCorrigeable {
            status,
            kind,
            revision,
        }) => AppError::VatReturnNotCorrectable {
            reason: "not_reopened",
            status: status.map(|s| s.as_str()),
            kind: kind.map(|k| k.as_str()),
            revision,
        },
        autre => erreur_du_depot(autre, id),
    })?;
    let books_locked_through: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;
    let mut details = details_communs(&deposee);
    details["period_start"] = serde_json::json!(deposee.period_start.to_string());
    details["period_end"] = serde_json::json!(deposee.period_end.to_string());
    details["xml_sha256"] = serde_json::json!(xml_sha256);
    details["computed_amount_due"] = serde_json::json!(montant_calcule(&i).to_string());
    details["xml_payable_tax"] = serde_json::json!(produit.payable_tax.to_string());
    details["stale_acknowledged"] = serde_json::json!(perime);
    details["stale"] = if perime {
        ecarts.pour_audit()
    } else {
        serde_json::Value::Null
    };
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.filed",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Depose {
        stale_acknowledged: perime,
        books_locked_through,
        deposee,
    })
}

/// Le verrou de période proposé, jamais posé (AC-11) : la fin de la période si
/// la borne actuelle est nulle ou antérieure **et** si cette fin précède le
/// jour de Zurich (condition de `lock_books`, `BOOKS_LOCK_BOUND_NOT_PAST`).
pub(crate) fn verrou_propose(
    actuel: Option<NaiveDate>,
    fin: NaiveDate,
    aujourd_hui: NaiveDate,
) -> Option<NaiveDate> {
    (actuel.is_none_or(|b| b < fin) && fin < aujourd_hui).then_some(fin)
}

/// `POST /api/v1/vat-returns/{id}/file` (AC-9) : « J'ai déposé ce décompte ».
pub async fn file_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    FileVatReturnExtractor(body): FileVatReturnExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    // L'identifiant inconnu se juge avant la transaction, sur le pool.
    if vat_returns::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .is_none()
    {
        return Err(AppError::VatReturnNotFound { vat_return_id: id });
    }
    let depose = retry_app_on_deadlock("vat_returns::file", || {
        deposer(&state, &current_user, &acces, id, &body)
    })
    .await?;
    let propose = verrou_propose(
        depose.books_locked_through,
        depose.deposee.period_end,
        state.horloge.aujourd_hui(),
    );
    let detail =
        depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &depose.deposee).await?;
    Ok(Json(serde_json::json!({
        "vatReturn": detail,
        "staleAcknowledged": depose.stale_acknowledged,
        "booksLock": {
            "current": depose.books_locked_through,
            "proposedThrough": propose,
            "canAdvance": propose.is_some(),
        },
        "notices": [],
    })))
}

/// `DELETE /api/v1/vat-returns/{id}` (AC-13) : un brouillon seulement,
/// physiquement ; `204`.
pub async fn delete_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    DeleteVatReturnExtractor(body): DeleteVatReturnExtractor,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    // Rangs 1, 2 et 4 (84-1, par `lock_for_update_in_tx`) ; le brouillon rendu,
    // lu sous verrou, sert à l'audit (revue P1, L6).
    let v = vat_returns::delete_draft_in_tx(&mut tx, company_id, id, body.version)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    let mut details = details_communs(&v);
    details["computed_amount_due"] =
        serde_json::json!(montant_calcule(&v.instantane()?).to_string());
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "vat_return.draft_deleted",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Response::builder()
        .status(StatusCode::NO_CONTENT)
        .body(Body::empty())
        .map_err(|e| AppError::Internal(format!("response build: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    #[test]
    fn le_verrou_propose() {
        let fin = d(2025, 3, 31);
        let jour = d(2025, 4, 10);
        assert_eq!(verrou_propose(None, fin, jour), Some(fin));
        assert_eq!(verrou_propose(Some(d(2024, 12, 31)), fin, jour), Some(fin));
        assert_eq!(verrou_propose(Some(fin), fin, jour), None, "déjà à la fin");
        assert_eq!(verrou_propose(Some(d(2025, 6, 30)), fin, jour), None);
        assert_eq!(verrou_propose(None, fin, fin), None, "fin non passée");
    }

    #[test]
    fn le_genre_et_la_periode_du_corps() {
        assert_eq!(genre_de_la_creation(None).unwrap(), VatReturnKind::Initial);
        assert_eq!(
            genre_de_la_creation(Some("initial")).unwrap(),
            VatReturnKind::Initial
        );
        for k in ["correction", "annual", "x"] {
            let e = genre_de_la_creation(Some(k)).unwrap_err();
            assert!(
                matches!(&e, AppError::Validation(m) if m.starts_with("kind")),
                "{k}"
            );
        }
        assert!(periode_du_corps(1).is_ok() && periode_du_corps(12).is_ok());
        for p in [0, 13] {
            assert!(
                matches!(periode_du_corps(p), Err(AppError::Validation(m)) if m.starts_with("period"))
            );
        }
    }
}
