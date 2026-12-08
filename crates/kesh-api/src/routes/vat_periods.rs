//! Routes `/api/v1/vat-periods` — les périodes de TVA d'une année et le
//! formulaire de décompte de chacune (Story 83-1b, TVA-3), et ses exports
//! (Story 83-2a).
//!
//! - `GET /vat-periods/{year}` : la liste des périodes de l'année réglée
//!   (bornes calendaires et assujetties, caractère provisoire, disponibilité du
//!   formulaire et son motif) — sans trace, comme `GET /vat-settings` ;
//! - `GET /vat-periods/{year}/{period}/form` : le formulaire de décompte de la
//!   période (méthode effective), trace `report.generated` (`vat-form`) ;
//! - `GET /vat-periods/{year}/{period}/form/export?format=pdf|csv` : le PDF du
//!   formulaire (dans la langue de la comptabilité) ou le CSV des lignes
//!   comptées, trace `report.exported` (Story 83-2a) ;
//! - `GET /vat-periods/{year}/{period}/concordance` : la concordance de la
//!   période — l'impôt du formulaire en regard du mouvement des comptes de TVA,
//!   et les lignes qui expliquent la différence —, trace `report.generated`
//!   (`vat-concordance`, Story 83-3a).
//!
//! Tous rôles, clés d'API comprises (`authenticated_routes`) ; la société est
//! celle de `current_user`, jamais un paramètre. Les handlers passent par les
//! services (`services::formulaire_tva`, `services::rapports`), jamais par le
//! pool. Refus : `400 VALIDATION_ERROR` (format de l'export, puis année du
//! chemin), `409 VAT_FORM_UNAVAILABLE` (motif), `404 VAT_PERIOD_NOT_FOUND`
//! (numéro) — aucun n'écrit de trace.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::{Extension, Json};
use kesh_core::accounting::vat_codes::CHIFFRES_COUVERTS;
use kesh_core::accounting::vat_concordance::ConcordanceTva;
use kesh_core::accounting::vat_form::{
    CodeAvertissementFormulaire, FormulaireTva, PeriodeDuFormulaire,
};
use kesh_core::types::CheNumber;
use kesh_i18n::{FluentArgs, I18nBundle, Locale};
use kesh_report::{
    CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE, VatFormPdfEntete, VatFormPdfLabels,
    render_vat_form_csv, render_vat_form_pdf,
};
use serde::Deserialize;

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::routes::reports::{
    BornesDuFichier, attendu, build_export_response_with_locale, load_pdf_context, mesurer,
    render_csv_to_vec, validate_format,
};
use crate::routes::vat_settings::annee_du_chemin;
use crate::services::acces::ContexteAcces;
use crate::services::formulaire_tva::{
    self, PeriodesDeLAnnee, cle_du_titre_d_avertissement, numero_tva_a_la_date,
};
use crate::services::rapports::{self, Affichage, Export, FormatExport};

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

/// GET /api/v1/vat-periods/{year}/{period}/concordance (Story 83-3a, AC-10) :
/// l'impôt du formulaire en regard du mouvement des comptes de TVA, et chaque
/// ligne qui explique la différence. Mêmes refus que le formulaire, dans le même
/// ordre ; trace `report.generated` (`vat-concordance`).
pub async fn get_vat_period_concordance(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((year, period)): Path<(String, String)>,
) -> Result<Json<ConcordanceTva>, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let rapport =
        rapports::concordance_tva_rapport(&acces, &state.lecture(), year, &period, Affichage)
            .await?;
    Ok(Json(rapport.afficher(&state.trace()).await))
}

/// Paramètres de l'export du formulaire : le format seul.
#[derive(Debug, Deserialize)]
pub struct ExportFormulaireQuery {
    /// `pdf` ou `csv` (minuscules strictes).
    pub format: Option<String>,
}

/// GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv
/// (Story 83-2a, AC-1).
///
/// Ordre des contrôles : `format` (`validate_format`), puis `year`
/// (`annee_du_chemin`), puis **exactement** les refus du formulaire, par le
/// service tracé de 83-1b en `Export(format)` ; puis les lectures propres à
/// l'export (identité de la société, inscriptions suisses) — un échec de l'une
/// d'elles abandonne le `Rapport` sans trace. Le rendu se fait dans la fermeture
/// d'`exporter` (synchrone) : libellés, numéro TVA choisi au dernier jour
/// assujetti, bornes du nom de fichier ; la trace suit un rendu réussi. Jamais
/// refusé pour un avertissement (C-2-6).
pub async fn export_vat_period_form(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((year, period)): Path<(String, String)>,
    Query(query): Query<ExportFormulaireQuery>,
) -> Result<Response, AppError> {
    let format = validate_format(&query.format)?;
    let year = annee_du_chemin(&year)?;

    let span = tracing::info_span!(
        "report_export",
        report_type = "vat-form",
        format = format.as_str(),
        byte_size = tracing::field::Empty,
        duration_ms = tracing::field::Empty
    );
    let _enter = span.enter();
    let start = std::time::Instant::now();

    let acces = ContexteAcces::depuis_api(&current_user);
    let lecture = state.lecture();
    let rapport =
        rapports::formulaire_tva_rapport(&acces, &lecture, year, &period, Export(format)).await?;
    let (mut ctx, company_name) = load_pdf_context(&acces, &lecture).await?;
    let inscriptions = formulaire_tva::inscriptions_suisses(&acces, &lecture).await?;
    let locale = Locale::from(ctx.locale.as_str());
    ctx.section_labels.header_period = texte(&state.i18n, &locale, "vat-form-period-label", None);
    let aujourd_hui = lecture.aujourd_hui();

    let mut nom: Option<(String, BornesDuFichier)> = None;
    let body = rapport
        .exporter(&state.trace(), |form| {
            nom = Some(nom_du_fichier(&state.i18n, &locale, &form.period));
            let body = match format {
                FormatExport::Pdf => {
                    let fin = form.period.till.unwrap_or(form.period.calendar_till);
                    let entete = VatFormPdfEntete {
                        vat_number: numero_tva_a_la_date(&inscriptions, fin).map(numero_affiche),
                        established_on: aujourd_hui,
                    };
                    let labels = libelles_du_pdf(&state.i18n, &locale, form);
                    render_vat_form_pdf(form, &ctx, &entete, &labels)?
                }
                FormatExport::Csv => render_csv_to_vec(|w| render_vat_form_csv(form, w))?,
            };
            mesurer(&span, start, &body);
            Ok(body)
        })
        .await?;

    let (slug, bornes) = attendu(nom)?;
    build_export_response_with_locale(format, body, &slug, &company_name, bornes, &ctx.locale)
}

// ---------------------------------------------------------------------------
// Présentation de l'export (Story 83-2a) : fonctions pures
// ---------------------------------------------------------------------------

/// Une clé résolue dans la locale, les marques d'isolation de Fluent (U+2068,
/// U+2069) **retirées** : Helvetica ne les écrit pas (patron `errors::t_args`).
/// Une clé absente d'une locale retombe sur `fr-CH` (`kesh-i18n`).
fn texte(i18n: &I18nBundle, locale: &Locale, cle: &str, args: Option<&FluentArgs<'_>>) -> String {
    i18n.format(locale, cle, args)
        .replace(['\u{2068}', '\u{2069}'], "")
}

/// Le numéro TVA tel qu'imprimé : `CHE-xxx.xxx.xxx` s'il est un numéro IDE
/// valide, sinon tel qu'enregistré.
fn numero_affiche(numero: &str) -> String {
    CheNumber::new(numero).map_or_else(|_| numero.to_string(), |n| n.formatted())
}

/// Le slug du type et les bornes du nom de fichier (AC-2) : `vat-form-filename`
/// dans la langue de la comptabilité, bornes **calendaires** de la période
/// (C-2-5), suffixe `vat-form-filename-provisional` si la période est
/// provisoire (slugifiés par `build_filename`).
fn nom_du_fichier(
    i18n: &I18nBundle,
    locale: &Locale,
    period: &PeriodeDuFormulaire,
) -> (String, BornesDuFichier) {
    let slug = texte(i18n, locale, "vat-form-filename", None);
    let suffixe = period
        .provisional
        .then(|| texte(i18n, locale, "vat-form-filename-provisional", None));
    (
        slug,
        BornesDuFichier {
            du: period.calendar_from,
            au: period.calendar_till,
            suffixe,
        },
    )
}

/// La clé du libellé d'un chiffre : `vat-codes-box-<n>` pour un chiffre d'un
/// code (`CHIFFRES_COUVERTS`), sinon `vat-form-box-<n>` (200, 289, 299, 399,
/// 479, 500, 510).
fn cle_du_chiffre(chiffre: u16) -> String {
    if CHIFFRES_COUVERTS.contains(&chiffre) {
        format!("vat-codes-box-{chiffre}")
    } else {
        format!("vat-form-box-{chiffre}")
    }
}

/// Le libellé d'une catégorie de taux : `vat-category-<c>`, ou la catégorie
/// elle-même pour une catégorie propre à la société (sans clé), jamais la clé
/// brute.
fn libelle_de_categorie(i18n: &I18nBundle, locale: &Locale, categorie: &str) -> String {
    let cle = format!("vat-category-{categorie}");
    let v = texte(i18n, locale, &cle, None);
    if v == cle { categorie.to_string() } else { v }
}

/// Le nom de la période (`vat-form-period-<périodicité en kebab>`).
fn nom_de_la_periode(i18n: &I18nBundle, locale: &Locale, period: &PeriodeDuFormulaire) -> String {
    let mut args = FluentArgs::new();
    args.set("number", period.number.to_string());
    args.set("year", period.year.to_string());
    let cle = format!(
        "vat-form-period-{}",
        period.periodicity.as_str().replace('_', "-")
    );
    texte(i18n, locale, &cle, Some(&args))
}

/// Les libellés du PDF, résolus dans la langue de la comptabilité **à partir
/// du formulaire rendu** (AC-5) : un par chiffre présent (plus 399 et 479), par
/// ligne par taux (même rang), par code d'avertissement présent, plus les
/// libellés fixes.
fn libelles_du_pdf(i18n: &I18nBundle, locale: &Locale, form: &FormulaireTva) -> VatFormPdfLabels {
    let t = |cle: &str| texte(i18n, locale, cle, None);
    let mut boxes: BTreeMap<u16, String> = form
        .figures
        .iter()
        .map(|f| (f.chiffre, t(&cle_du_chiffre(f.chiffre))))
        .collect();
    for total in [CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE] {
        boxes.insert(total, t(&cle_du_chiffre(total)));
    }
    let par_categorie = |cle: &str, categorie: &str| {
        let mut args = FluentArgs::new();
        args.set("category", libelle_de_categorie(i18n, locale, categorie));
        texte(i18n, locale, cle, Some(&args))
    };
    let bloquants = form.warnings.iter().filter(|w| w.blocking).count();
    let mut args = FluentArgs::new();
    args.set("blocking", bloquants.to_string());
    args.set("other", (form.warnings.len() - bloquants).to_string());
    let warnings: BTreeMap<CodeAvertissementFormulaire, String> = CodeAvertissementFormulaire::ALL
        .into_iter()
        .filter(|c| form.warnings.iter().any(|w| w.code == *c))
        .map(|c| (c, t(&cle_du_titre_d_avertissement(c.as_str()))))
        .collect();
    VatFormPdfLabels {
        title: t("vat-form-pdf-title"),
        period_name: nom_de_la_periode(i18n, locale, &form.period),
        uid: t("vat-form-uid"),
        established_on: t("vat-form-established-on"),
        provisional: t("vat-form-provisional"),
        warnings_count: texte(i18n, locale, "vat-form-warnings-count", Some(&args)),
        not_fileable: t("vat-form-pdf-not-fileable"),
        section_turnover: t("vat-form-section-turnover"),
        section_tax: t("vat-form-section-tax"),
        section_other: t("vat-form-section-other"),
        column_box: t("vat-form-column-box"),
        column_rate: t("vat-form-column-rate"),
        column_base: t("vat-form-column-base"),
        column_tax: t("vat-form-column-tax"),
        column_amount: t("vat-form-column-amount"),
        boxes,
        supplies: form
            .supplies_per_rate
            .iter()
            .map(|l| par_categorie("vat-form-supply-rate", &l.category))
            .collect(),
        acquisitions: form
            .acquisitions
            .iter()
            .map(|l| par_categorie("vat-form-acquisition-rate", &l.category))
            .collect(),
        acquisition_total: t("vat-form-acquisition-total"),
        acquisition_mixed_rates: t("vat-form-acquisition-mixed-rates"),
        payable_rounded: t("vat-form-payable-rounded"),
        warnings,
        // Story 83-3b (AC-10) — les mêmes clés que l'écran (C-2-13).
        corrections_title: t("vat-form-corrections-title"),
        column_entry: t("vat-form-column-entry"),
        non_deductible_title: t("vat-form-non-deductible-title"),
        non_deductible_note: t("vat-form-non-deductible-note"),
        non_deductible_pct: t("vat-form-non-deductible-column-pct"),
        non_deductible_base: t("vat-form-non-deductible-column-base"),
        expected_tax: t("vat-form-non-deductible-column-expected-tax"),
        expected_deductible: t("vat-form-non-deductible-column-expected-deductible"),
        expected_non_deductible: t("vat-form-non-deductible-column-expected-non-deductible"),
        deducted_tax: t("vat-form-non-deductible-column-deducted-tax"),
        unknown_rate: t("vat-form-non-deductible-unknown-rate"),
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use kesh_core::accounting::vat_chiffres::{
        CHIFFRE_ACQUISITION_2024 as ACQUISITION, CHIFFRE_VENTE_NORMAL_2024 as VENTE_NORMAL,
        CHIFFRE_VENTE_REDUIT_2024 as VENTE_REDUIT,
    };
    use kesh_core::accounting::vat_codes::VatCodeKind;
    use kesh_core::accounting::vat_codes::VatMethod;
    use kesh_core::accounting::vat_form::{
        AvertissementFormulaire, CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_DEGREVEMENT_ULTERIEUR,
        CHIFFRE_PREALABLE_CHARGES, CHIFFRES_DU_FORMULAIRE, CorrectionDuFormulaire, LigneParTaux,
        MontantDuChiffre, PartNonDeductible, TotauxDuFormulaire,
    };
    use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
    use rust_decimal::Decimal;

    use super::*;
    use crate::routes::reports::build_filename;

    const LOCALES: [&str; 4] = ["fr-CH", "de-CH", "it-CH", "en-CH"];

    fn bundle() -> I18nBundle {
        I18nBundle::load(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales"),
        )
        .expect("catalogues")
    }

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    fn periode(provisional: bool, periodicity: VatPeriodicity) -> PeriodeDuFormulaire {
        PeriodeDuFormulaire {
            year: 2025,
            number: 2,
            periodicity,
            calendar_from: d(2025, 4, 1),
            calendar_till: d(2025, 6, 30),
            from: Some(d(2025, 4, 15)),
            till: Some(d(2025, 6, 30)),
            provisional,
        }
    }

    fn ligne(chiffre: u16, category: &str, rate: Decimal) -> LigneParTaux {
        LigneParTaux {
            chiffre,
            category: category.into(),
            rate,
            base: Decimal::ONE_HUNDRED,
            tax: rate,
        }
    }

    /// Tous les chiffres, deux taux par section, une catégorie propre à la
    /// société, un avertissement de chaque code, période provisoire.
    fn formulaire_complet() -> FormulaireTva {
        FormulaireTva {
            period: periode(true, VatPeriodicity::Quarterly),
            method: VatMethod::Effective,
            consideration: VatConsideration::Agreed,
            round_payable_to_5ct: true,
            figures: CHIFFRES_DU_FORMULAIRE
                .iter()
                .map(|c| MontantDuChiffre {
                    chiffre: *c,
                    amount: Decimal::ZERO,
                })
                .collect(),
            supplies_per_rate: vec![
                ligne(VENTE_NORMAL, "normal", Decimal::new(810, 2)),
                ligne(VENTE_REDUIT, "reduced", Decimal::new(260, 2)),
                ligne(VENTE_NORMAL, "maison", Decimal::new(500, 2)),
            ],
            acquisitions: vec![
                ligne(ACQUISITION, "normal", Decimal::new(810, 2)),
                ligne(ACQUISITION, "special", Decimal::new(380, 2)),
            ],
            totals: TotauxDuFormulaire {
                tax_due: Decimal::ZERO,
                input_tax: Decimal::ZERO,
                payable: Decimal::ZERO,
                payable_rounded: Decimal::ZERO,
                acquisition_base: Decimal::ZERO,
                acquisition_tax: Decimal::ZERO,
            },
            lines: Vec::new(),
            warnings: CodeAvertissementFormulaire::ALL
                .iter()
                .map(|c| AvertissementFormulaire::nouveau(*c))
                .collect(),
            corrections: corrections_de_test(),
            non_deductible: parts_non_deductibles_de_test(),
        }
    }

    /// Story 83-3b (AC-10) — deux corrections (dont un motif long, à saut de
    /// ligne), pour que les libellés neufs du PDF passent les contrôles cp1252.
    fn corrections_de_test() -> Vec<CorrectionDuFormulaire> {
        [
            (CHIFFRE_DEGREVEMENT_ULTERIEUR, "Dégrèvement ultérieur"),
            (
                CHIFFRE_CORRECTION_PREALABLE,
                "Part privée du véhicule d’entreprise, usage mixte\nselon le carnet de bord de l’exercice",
            ),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (chiffre, reason))| CorrectionDuFormulaire {
            chiffre,
            entry_id: 10 + i as i64,
            entry_number: 1234 + i as i64,
            entry_date: d(2025, 5, 12),
            vat_code_id: 3,
            vat_code: "COR".into(),
            reason: reason.into(),
            amount: Decimal::new(-123_456, 2),
        })
        .collect()
    }

    /// Story 83-3b (AC-10) — une part non déductible à taux connu, une à taux
    /// inconnu (attendus `null`).
    fn parts_non_deductibles_de_test() -> Vec<PartNonDeductible> {
        [Some(Decimal::new(810, 2)), None]
            .into_iter()
            .map(|rate| PartNonDeductible {
                vat_code_id: 5,
                vat_code: "IPM50".into(),
                kind: VatCodeKind::Purchase,
                chiffre: Some(CHIFFRE_PREALABLE_CHARGES),
                category: Some("normal".into()),
                rate,
                deductible_pct: Decimal::new(50, 0),
                base: Decimal::new(123_456_789, 2),
                expected_tax: rate.map(|_| Decimal::new(9_999_999, 2)),
                expected_deductible: rate.map(|_| Decimal::new(4_999_999, 2)),
                expected_non_deductible: rate.map(|_| Decimal::new(5_000_000, 2)),
                deducted_tax: Decimal::new(9_876_543, 2),
            })
            .collect()
    }

    /// Tous les textes des libellés.
    fn textes(l: &VatFormPdfLabels) -> Vec<String> {
        let mut v = vec![
            l.title.clone(),
            l.period_name.clone(),
            l.uid.clone(),
            l.established_on.clone(),
            l.provisional.clone(),
            l.warnings_count.clone(),
            l.not_fileable.clone(),
            l.section_turnover.clone(),
            l.section_tax.clone(),
            l.section_other.clone(),
            l.column_box.clone(),
            l.column_rate.clone(),
            l.column_base.clone(),
            l.column_tax.clone(),
            l.column_amount.clone(),
            l.acquisition_total.clone(),
            l.acquisition_mixed_rates.clone(),
            l.payable_rounded.clone(),
            l.corrections_title.clone(),
            l.column_entry.clone(),
            l.non_deductible_title.clone(),
            l.non_deductible_note.clone(),
            l.non_deductible_pct.clone(),
            l.non_deductible_base.clone(),
            l.expected_tax.clone(),
            l.expected_deductible.clone(),
            l.expected_non_deductible.clone(),
            l.deducted_tax.clone(),
            l.unknown_rate.clone(),
        ];
        v.extend(l.boxes.values().cloned());
        v.extend(l.supplies.iter().cloned());
        v.extend(l.acquisitions.iter().cloned());
        v.extend(l.warnings.values().cloned());
        v
    }

    /// AC-5 (a, b) — dans les quatre locales, chaque libellé du PDF (et ceux de
    /// l'en-tête et du nom de fichier) est résolu (jamais la clé brute), tient en
    /// cp1252 et ne porte aucune marque d'isolation ; les nombres des variables
    /// sont écrits.
    #[test]
    fn les_libelles_des_quatre_locales_tiennent_en_cp1252() {
        let i18n = bundle();
        let mut fautes = Vec::new();
        for code in LOCALES {
            let locale = Locale::from(code);
            let form = formulaire_complet();
            let l = libelles_du_pdf(&i18n, &locale, &form);
            assert_eq!(l.boxes.len(), CHIFFRES_DU_FORMULAIRE.len() + 2);
            assert_eq!(l.warnings.len(), CodeAvertissementFormulaire::ALL.len());
            assert_eq!(l.supplies.len(), 3);
            assert_eq!(l.acquisitions.len(), 2);
            let mut tous = textes(&l);
            for p in VatPeriodicity::ALL {
                tous.push(nom_de_la_periode(&i18n, &locale, &periode(true, p)));
            }
            tous.push(texte(&i18n, &locale, "vat-form-period-label", None));
            let (slug, bornes) = nom_du_fichier(&i18n, &locale, &form.period);
            tous.push(slug);
            tous.extend(bornes.suffixe);
            for t in &tous {
                // Une clé non résolue se rend telle quelle (`vat-form-…`) ; le slug
                // anglais `vat-settlement` est, lui, une valeur.
                let cle_brute = ["vat-form-", "vat-codes-", "vat-category-"]
                    .iter()
                    .any(|p| t.starts_with(p));
                if t.is_empty() || cle_brute {
                    fautes.push(format!("{code} : libellé non résolu « {t} »"));
                }
                for c in t.chars().filter(|c| !kesh_report::est_cp1252(*c)) {
                    fautes.push(format!("{code} : « {t} » porte U+{:04X}", c as u32));
                }
            }
            assert!(
                l.warnings_count.contains(&format!("{}", 4)),
                "{code} : {}",
                l.warnings_count
            );
            assert!(l.period_name.contains("2025") && l.period_name.contains('2'));
            // La catégorie propre à la société : son nom, jamais la clé.
            assert!(
                l.supplies[2].contains("maison"),
                "{code} : {}",
                l.supplies[2]
            );
        }
        assert!(fautes.is_empty(), "{fautes:#?}");
    }

    /// AC-2 — le nom du fichier : bornes calendaires, slug traduit, suffixe
    /// « provisoire » traduit et slugifié.
    #[test]
    fn le_nom_du_fichier() {
        let i18n = bundle();
        let nom = |code: &str, provisoire: bool, ext: &str| {
            let (slug, bornes) = nom_du_fichier(
                &i18n,
                &Locale::from(code),
                &periode(provisoire, VatPeriodicity::Quarterly),
            );
            build_filename(&slug, "Société Fictive SA", bornes, ext)
        };
        assert_eq!(
            nom("fr-CH", false, "pdf"),
            "kesh-decompte-tva-societe-fictive-sa-2025-04-01_2025-06-30.pdf"
        );
        assert_eq!(
            nom("fr-CH", true, "pdf"),
            "kesh-decompte-tva-societe-fictive-sa-2025-04-01_2025-06-30-provisoire.pdf"
        );
        assert_eq!(
            nom("de-CH", true, "csv"),
            "kesh-mwst-abrechnung-societe-fictive-sa-2025-04-01_2025-06-30-provisorisch.csv"
        );
        assert!(nom("en-CH", false, "csv").starts_with("kesh-vat-settlement-"));
        assert!(nom("it-CH", true, "csv").contains("rendiconto-iva"));
        assert!(nom("it-CH", true, "csv").ends_with("-provvisorio.csv"));
    }

    /// Story 83-3b (AC-10, C-3b-6) — avec les **vrais** libellés des quatre
    /// locales, le PDF d'un formulaire à corrections et à part non déductible
    /// (dont une entrée à taux inconnu) porte ses deux sections, et, sur chaque
    /// ligne qui finit par un montant, le texte du libellé finit avant
    /// l'abscisse du montant (abscisses relues par `poses`, largeurs par
    /// `kesh_qrbill::largeur_mm`, corps du texte du PDF : 10 pt).
    ///
    /// Périmètre exact (revue de code P1, L3) : toute pose est mesurée en police
    /// **maigre**, ce qui est juste pour les lignes à montant des sections de
    /// 83-3b (maigres) et n'est qu'une approximation, plus étroite que le gras,
    /// pour les lignes de totaux de 83-2a ; une ligne par taux n'est comparée
    /// qu'à son dernier montant, non à la colonne du taux.
    #[test]
    fn les_vrais_libelles_des_quatre_locales_tiennent_avant_les_montants() {
        use kesh_report::PdfContext;
        use kesh_report::texte_pdf::{TextePose, poses};
        const CORPS_PT: f32 = 10.0;
        // L'extracteur décode en Latin-1 : les octets 0x80 à 0x9F de WinAnsi s'y lisent en
        // caractères de contrôle, que `largeur_mm` compterait zéro. On les rend à cp1252.
        const C1: [char; 32] = [
            '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž',
            '\u{8F}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ',
            '\u{9D}', 'ž', 'Ÿ',
        ];
        let en_cp1252 = |t: &str| -> String {
            t.chars()
                .map(|c| match c as u32 {
                    0x80..=0x9F => C1[(c as u32 - 0x80) as usize],
                    _ => c,
                })
                .collect()
        };
        let est_montant = |t: &str| {
            let t = t.strip_prefix('-').unwrap_or(t);
            t.split_once('.').is_some_and(|(e, f)| {
                f.len() == 2
                    && f.chars().all(|c| c.is_ascii_digit())
                    && !e.is_empty()
                    && e.chars().all(|c| c.is_ascii_digit() || c == '\'')
            })
        };
        let i18n = bundle();
        let mut fautes = Vec::new();
        for code in LOCALES {
            let locale = Locale::from(code);
            let form = formulaire_complet();
            let l = libelles_du_pdf(&i18n, &locale, &form);
            let pdf = render_vat_form_pdf(
                &form,
                &PdfContext::fr_ch_default("Societe Test"),
                &VatFormPdfEntete {
                    vat_number: None,
                    established_on: d(2025, 7, 10),
                },
                &l,
            )
            .expect("rendu");
            let p = poses(&pdf);
            // L'extracteur décode en Latin-1 (l'apostrophe WinAnsi `0x92` s'y lit
            // `\u{92}`) : la comparaison porte sur les seules lettres et chiffres ASCII.
            let ascii =
                |t: &str| -> String { t.chars().filter(char::is_ascii_alphanumeric).collect() };
            let textes: Vec<String> = p.iter().map(|x| ascii(&x.texte)).collect();
            for attendu in [&l.corrections_title, &l.non_deductible_title] {
                assert!(
                    textes.iter().any(|t| t.contains(&ascii(attendu))),
                    "{code} : {attendu} absent"
                );
            }
            // Les lignes : poses consécutives de même ordonnée.
            let mut groupes: Vec<Vec<&TextePose>> = Vec::new();
            for x in &p {
                match groupes.last_mut() {
                    Some(g) if (g[0].y_pt - x.y_pt).abs() < 0.01 => g.push(x),
                    _ => groupes.push(vec![x]),
                }
            }
            let mut vues = 0;
            for g in &groupes {
                let Some(dernier) = g.last() else { continue };
                if g.len() < 2 || !est_montant(&dernier.texte) {
                    continue;
                }
                vues += 1;
                for x in &g[..g.len() - 1] {
                    if est_montant(&x.texte) {
                        continue;
                    }
                    let fin = x.x_pt
                        + kesh_qrbill::largeur_mm(&en_cp1252(&x.texte), CORPS_PT, false) * 72.0
                            / 25.4;
                    if fin >= dernier.x_pt {
                        fautes.push(format!(
                            "{code} : « {} » déborde sur « {} »",
                            x.texte, dernier.texte
                        ));
                    }
                }
            }
            assert!(vues > 20, "{code} : {vues} lignes à montant relues");
        }
        assert!(fautes.is_empty(), "{fautes:#?}");
    }

    #[test]
    fn le_numero_affiche() {
        assert_eq!(numero_affiche("CHE109322551"), "CHE-109.322.551");
        assert_eq!(numero_affiche("XYZ"), "XYZ");
    }
}
