//! Routes `/api/v1/vat-periods` — les périodes de TVA d'une année et le
//! formulaire de décompte de chacune (Story 83-1b, TVA-3).
//!
//! - `GET /vat-periods/{year}` : la liste des périodes de l'année réglée
//!   (bornes calendaires et assujetties, caractère provisoire, disponibilité du
//!   formulaire et son motif) — sans trace, comme `GET /vat-settings` ;
//! - `GET /vat-periods/{year}/{period}/form` : le formulaire de décompte de la
//!   période (méthode effective), trace `report.generated` (`vat-form`).
//!
//! Tous rôles, clés d'API comprises (`authenticated_routes`) ; la société est
//! celle de `current_user`, jamais un paramètre. Les handlers passent par les
//! services (`services::formulaire_tva`, `services::rapports`), jamais par le
//! pool. Refus : `400 VALIDATION_ERROR` (année du chemin), `409
//! VAT_FORM_UNAVAILABLE` (motif), `404 VAT_PERIOD_NOT_FOUND` (numéro) — aucun
//! n'écrit de trace.

use axum::extract::{Path, State};
use axum::{Extension, Json};
use kesh_core::accounting::vat_form::FormulaireTva;

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::routes::vat_settings::annee_du_chemin;
use crate::services::acces::ContexteAcces;
use crate::services::formulaire_tva::{self, PeriodesDeLAnnee};
use crate::services::rapports::{self, Affichage};

/// GET /api/v1/vat-periods/{year}
pub async fn get_vat_periods(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(year): Path<String>,
) -> Result<Json<PeriodesDeLAnnee>, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let periodes = formulaire_tva::periodes_de_l_annee_tva(&acces, &state.lecture(), year).await?;
    Ok(Json(periodes))
}

/// GET /api/v1/vat-periods/{year}/{period}/form
pub async fn get_vat_period_form(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((year, period)): Path<(String, String)>,
) -> Result<Json<FormulaireTva>, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let rapport =
        rapports::formulaire_tva_rapport(&acces, &state.lecture(), year, &period, Affichage)
            .await?;
    Ok(Json(rapport.afficher(&state.trace()).await))
}
