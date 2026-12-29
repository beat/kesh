//! Extracteurs de corps JSON partagés — Story v016-2a (#816), Story 94-5 (#829),
//! Story 126-1 (#2156).
//!
//! **[`Json`] est l'extracteur de corps de toutes les routes** (#2156) : celui
//! d'Axum, dont le rejet rend `400 VALIDATION_ERROR` avec un message traduit qui
//! nomme le champ. La garde `corps_json_garde.rs` refuse l'extracteur natif
//! d'Axum en argument d'une route.
//!
//! La macro [`impl_validation_extractor`] vivait dans `routes/bank_accounts.rs`
//! (Story 8-5a-zero), locale à ce fichier. Elle en est **extraite**, sans
//! changement de comportement, pour servir aussi la saisie d'un relevé à la main
//! (`routes/bank_statements_manual.rs`) — décision de l'orchestrateur à la
//! validation P3 de la v016-2a (C-v016-2-19, a). Les copies du dépôt sont réunies
//! (#829, #2156). Seule la route de test garde son message propre.
//!
//! **Une seule règle** : tout rejet du corps — JSON illisible, champ requis absent
//! ou d'un autre type, `Content-Type` absent, corps au-delà de la limite
//! (`DefaultBodyLimit`) — rend `400 VALIDATION_ERROR` (`AppError::Validation`),
//! et non le `422` natif d'Axum 0.8, statut des refus métier.

use axum::body::Bytes;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, FromRequestParts, OptionalFromRequest, Query, Request};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use kesh_i18n::FluentArgs;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::dates_recues::HORS_PLAGE;
use crate::errors::{AppError, t, t_args};
use crate::services::parametres::refuser_les_inconnus;

/// Une route qui ne lit **aucun** paramètre de requête (#2019) : le premier reçu est
/// refusé en `400 VALIDATION_ERROR` et nommé, avant la lecture du corps et toute
/// écriture. Un `?dryRun=true` envoyé à une route qui n'a pas d'essai à blanc ne
/// passe plus en silence. Toute route de TVA porte cet extracteur, ou une requête
/// typée ; `les_routes_de_tva_refusent_un_parametre_inconnu`
/// (`vat_calendar_e2e.rs`) les appelle toutes.
pub struct SansRequete;

impl<S: Send + Sync> FromRequestParts<S> for SansRequete {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, AppError> {
        let Query(paires) = Query::<Vec<(String, String)>>::try_from_uri(&parts.uri)
            .map_err(|_| AppError::Validation("paramètre de requête invalide".to_string()))?;
        refuser_les_inconnus(&paires, &[]).map(|()| Self)
    }
}

/// Le corps JSON d'une requête ou d'une réponse. En réponse, c'est `axum::Json` ; en
/// requête, tout rejet du corps rend `400 VALIDATION_ERROR` en JSON, avec un message
/// traduit ([`message_de_rejet`]), et non le `422`, `400`, `413` ou `415` en texte
/// d'Axum (#2156).
#[derive(Debug, Clone, Copy, Default)]
pub struct Json<T>(pub T);

impl<T, S> FromRequest<S> for Json<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, AppError> {
        match <axum::Json<T> as FromRequest<S>>::from_request(req, state).await {
            Ok(axum::Json(corps)) => Ok(Self(corps)),
            Err(rej) => Err(rejet_json(&rej, "Json", std::any::type_name::<T>())),
        }
    }
}

/// `Option<Json<T>>` : `None` sans `Content-Type`, comme l'extracteur d'Axum.
impl<T, S> OptionalFromRequest<S> for Json<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Option<Self>, AppError> {
        match <axum::Json<T> as OptionalFromRequest<S>>::from_request(req, state).await {
            Ok(corps) => Ok(corps.map(|axum::Json(c)| Self(c))),
            Err(rej) => Err(rejet_json(&rej, "Json", std::any::type_name::<T>())),
        }
    }
}

/// Le corps **en octets** d'une route qui doit juger avant de le lire, ou dont le corps
/// est facultatif. Un corps trop volumineux y rend le même `400 VALIDATION_ERROR`
/// qu'avec [`Json`] ; le `Content-Type` n'est pas contrôlé. `corps_json_garde.rs` tient
/// la liste close de ces routes et refuse `Bytes` nu.
pub struct CorpsBrut(pub Bytes);

impl<S: Send + Sync> FromRequest<S> for CorpsBrut {
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, AppError> {
        match Bytes::from_request(req, state).await {
            Ok(octets) => Ok(Self(octets)),
            Err(rej) => Err(rejet_json(&rej.into(), "CorpsBrut", "")),
        }
    }
}

/// Un corps JSON déjà lu ([`CorpsBrut`]), pour une route qui doit refuser avant de le
/// juger ; mêmes refus que [`Json`], hors `Content-Type`, non contrôlé.
pub(crate) fn lire_corps<T: DeserializeOwned>(octets: &[u8]) -> Result<T, AppError> {
    axum::Json::<T>::from_bytes(octets)
        .map(|axum::Json(corps)| corps)
        .map_err(|rej| rejet_json(&rej, "lire_corps", std::any::type_name::<T>()))
}

impl<T: Serialize> IntoResponse for Json<T> {
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}

/// Le message traduit d'un rejet de corps JSON : `Content-Type` absent, corps trop
/// volumineux, JSON illisible, ou champ refusé ([`message_du_champ`]). Le texte de
/// serde et d'hyper, en anglais, ne passe ni au client ni au journal : il cite la
/// valeur refusée, un mot de passe par exemple. Le journal reçoit ce message, le statut
/// d'Axum, le nom de l'`extracteur` et les champs `attendus`.
pub(crate) fn message_de_rejet(rej: &JsonRejection, extracteur: &str, attendus: &str) -> String {
    let message = message_du_rejet(rej);
    tracing::debug!(
        refus = %message,
        rejet = rej.status().as_u16(),
        extracteur,
        attendus,
        "corps JSON refusé"
    );
    message
}

fn message_du_rejet(rej: &JsonRejection) -> String {
    match rej {
        JsonRejection::JsonDataError(e) => message_du_champ(&e.body_text()),
        JsonRejection::MissingJsonContentType(_) => t(
            "error-json-content-type",
            "Content-Type attendu : application/json",
        ),
        _ if rej.status() == StatusCode::PAYLOAD_TOO_LARGE => t(
            "error-json-too-large",
            "Corps de la requête trop volumineux.",
        ),
        _ => t(
            "error-json-unreadable",
            "Corps de la requête illisible : ce n'est pas un JSON valide.",
        ),
    }
}

/// Au plus tant de caractères d'un nom de champ dans un message : un champ inconnu
/// porte le nom que le client a envoyé.
const CHAMP_MAX: usize = 120;

/// Le message d'un champ refusé, lu dans le détail (anglais) de serde :
/// `lines[0]: missing field `vatRate` at line 1 column 20`. Le chemin est absent à la
/// racine du corps.
fn message_du_champ(detail: &str) -> String {
    let detail = detail
        .strip_prefix("Failed to deserialize the JSON body into the target type: ")
        .unwrap_or(detail);
    // Un chemin n'a ni blanc ni accent grave ; sans lui, le texte commence par le motif.
    let (chemin, motif) = match detail.split_once(": ") {
        Some((c, m)) if !c.contains([' ', '`']) => (c, m),
        _ => ("", detail),
    };
    let nomme = |prefixe: &str| {
        let nom = motif.strip_prefix(prefixe)?.split('`').next()?;
        // Le chemin d'un champ inconnu porte déjà son nom.
        let dernier = chemin.rsplit('.').next().unwrap_or_default();
        Some(match chemin {
            "" => nom.to_string(),
            c if prefixe.starts_with("unknown") && dernier == nom => c.to_string(),
            c => format!("{c}.{nom}"),
        })
    };
    if let Some(champ) = nomme("missing field `") {
        return avec_champ(
            "error-json-field-missing",
            |champ| format!("Champ « {champ} » manquant."),
            &champ,
        );
    }
    if let Some(champ) = nomme("unknown field `") {
        return avec_champ(
            "error-json-field-unknown",
            |champ| format!("Champ « {champ} » inconnu."),
            &champ,
        );
    }
    let champ = nomme("duplicate field `").unwrap_or_else(|| chemin.to_string());
    if champ.is_empty() {
        return t(
            "error-json-invalid",
            "Une valeur du corps de la requête est refusée.",
        );
    }
    if motif.starts_with(HORS_PLAGE) {
        return avec_champ(
            "error-json-field-year",
            |champ| format!("Champ « {champ} » : année hors de 1000 à 9999."),
            &champ,
        );
    }
    let valeurs = valeurs_admises(motif);
    if valeurs.is_empty() {
        return avec_champ(
            "error-json-field-invalid",
            |champ| format!("Valeur refusée au champ « {champ} »."),
            &champ,
        );
    }
    let champ = borne(&champ);
    let mut args = FluentArgs::new();
    args.set("field", champ.clone());
    args.set("values", valeurs.clone());
    t_args(
        "error-json-field-choices",
        &format!("Valeur refusée au champ « {champ} ». Valeurs admises : {valeurs}."),
        &args,
    )
}

/// Le message `cle`, dont `$field` est le nom du champ.
fn avec_champ(cle: &str, repli: impl Fn(&str) -> String, champ: &str) -> String {
    let champ = borne(champ);
    let mut args = FluentArgs::new();
    args.set("field", champ.clone());
    t_args(cle, &repli(&champ), &args)
}

fn borne(champ: &str) -> String {
    champ.chars().take(CHAMP_MAX).collect()
}

/// Les valeurs d'une énumération, d'après `unknown variant `x`, expected one of `a`,
/// `b`` : « a, b ». Vide pour tout autre motif.
fn valeurs_admises(motif: &str) -> String {
    if !motif.starts_with("unknown variant `") {
        return String::new();
    }
    motif
        .rsplit_once(", expected ")
        .map(|(_, liste)| liste.split('`').skip(1).step_by(2).collect::<Vec<_>>())
        .unwrap_or_default()
        .join(", ")
}

/// [`message_de_rejet`] en `AppError::Validation` (`400 VALIDATION_ERROR`).
pub(crate) fn rejet_json(rej: &JsonRejection, extracteur: &str, attendus: &str) -> AppError {
    AppError::Validation(message_de_rejet(rej, extracteur, attendus))
}

/// Déclare un extracteur `$extractor(pub $body)` qui désérialise le corps JSON
/// en `$body` et convertit tout rejet en `AppError::Validation` (`400`).
/// `$field_doc` décrit les champs attendus, pour le journal ; le message du refus
/// nomme le champ en cause ([`message_de_rejet`]).
macro_rules! impl_validation_extractor {
    ($extractor:ident, $body:ty, $field_doc:expr) => {
        pub struct $extractor(pub $body);

        impl<S> ::axum::extract::FromRequest<S> for $extractor
        where
            S: Send + Sync,
        {
            type Rejection = ::axum::response::Response;

            async fn from_request(
                req: ::axum::extract::Request,
                state: &S,
            ) -> Result<Self, Self::Rejection> {
                use ::axum::response::IntoResponse;
                match ::axum::Json::<$body>::from_request(req, state).await {
                    Ok(::axum::Json(body)) => Ok(Self(body)),
                    Err(rej) => Err($crate::extractors::rejet_json(
                        &rej,
                        stringify!($extractor),
                        $field_doc,
                    )
                    .into_response()),
                }
            }
        }
    };
}

pub(crate) use impl_validation_extractor;

/// Lit les champs **aplatis** d'un corps en gardant le chemin du champ refusé :
/// `#[serde(flatten, deserialize_with = "crate::extractors::champs_aplatis")]`.
///
/// Sous `#[serde(flatten)]` seul, serde met les champs de côté puis les relit hors de
/// la vue de l'extracteur : le chemin est perdu, et le refus ne nomme plus le champ
/// (#2156). Ici l'erreur porte son chemin, sous la forme `chemin: motif` que lit
/// [`message_du_champ`]. Le corps accepté, les champs inconnus et le statut ne changent
/// pas. `corps_json_garde.rs` l'exige de tout corps aplati.
pub(crate) fn champs_aplatis<'de, T, D>(de: D) -> Result<T, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    serde_path_to_error::deserialize(de).map_err(serde::de::Error::custom)
}

/// Désérialise un champ en distinguant **absent** de **`null`**.
///
/// `Option<Option<T>>` seul ne suffit pas : serde mappe `null` sur le `None`
/// **externe**, rendant les deux cas indiscernables. En déléguant à
/// `Option<T>` puis en enveloppant systématiquement dans `Some`, on obtient
/// `None` uniquement quand serde n'appelle pas ce désérialiseur — c'est-à-dire
/// quand la clé est absente (grâce à `#[serde(default)]`).
///
/// Déplacé de `routes/accounts.rs` par la Story 82-2a (DRY) : le geste
/// « attributs de ligne » l'emploie aussi (`description`, `vat`, `projectId`).
pub(crate) fn present_or_null<'de, T, D>(de: D) -> Result<Option<Option<T>>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    <Option<T> as serde::Deserialize>::deserialize(de).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    #[derive(Debug, serde::Deserialize)]
    struct Corps {
        #[allow(dead_code)]
        a: i32,
    }

    /// `JsonRejection` n'est pas constructible hors d'axum : chaque bras se produit par
    /// `axum::Json::<T>::from_request` sur une `Request` fabriquée.
    async fn rejet(req: Request) -> JsonRejection {
        match <axum::Json<Corps> as FromRequest<()>>::from_request(req, &()).await {
            Err(rej) => rej,
            Ok(_) => panic!("le corps aurait dû être rejeté"),
        }
    }

    fn requete(content_type: Option<&str>, corps: &'static str) -> Request {
        let mut b = Request::builder().method("POST").uri("/");
        if let Some(ct) = content_type {
            b = b.header("content-type", ct);
        }
        b.body(Body::from(corps)).unwrap()
    }

    /// #2020 — ce que le guide de l'API écrit : un `_` entre deux chiffres d'un montant
    /// est ignoré (comportement de `rust_decimal`, gardé tel quel).
    #[test]
    fn un_souligne_entre_deux_chiffres_d_un_montant_est_ignore() {
        let lu: rust_decimal::Decimal = serde_json::from_str("\"1_000.50\"").unwrap();
        assert_eq!(lu.to_string(), "1000.50");
    }

    /// #2019 — le message du refus d'une route sans paramètre, `None` si elle passe.
    async fn sans_requete(uri: &str) -> Option<String> {
        let (mut parts, ()) = axum::http::Request::builder()
            .uri(uri)
            .body(())
            .unwrap()
            .into_parts();
        match SansRequete::from_request_parts(&mut parts, &()).await {
            Ok(_) => None,
            Err(AppError::Validation(m)) => Some(m),
            Err(e) => panic!("{uri} : {e:?}"),
        }
    }

    #[tokio::test]
    async fn sans_requete_refuse_et_nomme_le_premier_parametre() {
        for uri in ["/x", "/x?"] {
            assert_eq!(sans_requete(uri).await, None, "{uri}");
        }
        for (uri, nom) in [
            ("/x?zzz", "zzz"),
            ("/x?zzz=1", "zzz"),
            ("/x?a=1&a=2", "a"),
            ("/x?ann%C3%A9e=1", "année"),
        ] {
            let attendu = format!("paramètre « {nom} » inconnu");
            assert_eq!(sans_requete(uri).await, Some(attendu), "{uri}");
        }
    }

    /// Le message du refus de `corps` par `T`, sans la valeur reçue.
    async fn refus<T: DeserializeOwned>(corps: &str) -> String {
        let requete = Request::builder()
            .method("POST")
            .header("content-type", "application/json")
            .body(Body::from(corps.to_string()))
            .unwrap();
        match <Json<T> as FromRequest<()>>::from_request(requete, &()).await {
            Err(AppError::Validation(m)) => {
                assert!(!m.contains("recu-42"), "valeur reçue : {m}");
                m
            }
            Err(e) => panic!("{corps} : {e:?}"),
            Ok(_) => panic!("{corps} : accepté"),
        }
    }

    fn valeur_refusee(champ: &str) -> String {
        format!("Valeur refusée au champ « {champ} ».")
    }

    #[tokio::test]
    async fn un_code_tva_aplati_nomme_le_champ_refuse() {
        use crate::routes::vat_codes::UpdateVatCodeBody as Corps;
        let avec = |suite: &str| {
            format!(
                r#"{{"version": 1, "code": "A", "label": "A", "kind": "sale", "methods": []{suite}}}"#
            )
        };
        assert_eq!(
            refus::<Corps>(&avec(r#", "reverseCharge": "recu-42""#)).await,
            valeur_refusee("reverseCharge")
        );
        assert_eq!(
            refus::<Corps>(&avec(
                r#", "equivalences": [{"method": "x", "equivalentCodeId": "recu-42"}]"#
            ))
            .await,
            valeur_refusee("equivalences[0].equivalentCodeId")
        );
        assert_eq!(
            refus::<Corps>(r#"{"version": 1, "code": "A"}"#).await,
            "Champ « label » manquant."
        );
        // Un champ inconnu reste ignoré.
        serde_json::from_str::<Corps>(&avec(r#", "zzz": 1"#)).unwrap();
    }

    #[tokio::test]
    async fn une_facture_fournisseur_aplatie_nomme_le_champ_refuse() {
        use crate::routes::supplier_invoices::UpdateSupplierInvoiceRequest as Corps;
        let avec = |lignes: &str| {
            format!(
                r#"{{"version": 1, "contactId": 1, "invoiceDate": "2027-01-01", "lines": {lignes}}}"#
            )
        };
        assert_eq!(
            refus::<Corps>(&avec(r#""recu-42""#)).await,
            valeur_refusee("lines")
        );
        assert_eq!(
            refus::<Corps>(&avec("[{}]")).await,
            "Champ « lines[0].description » manquant."
        );
    }

    #[tokio::test]
    async fn une_ecriture_aplatie_nomme_le_champ_refuse() {
        use crate::routes::journal_entries::CreateJournalEntryBody as Corps;
        let avec = |lignes: &str| {
            format!(
                r#"{{"entryDate": "2027-01-01", "journal": "OD", "description": "A", "lines": {lignes}}}"#
            )
        };
        assert_eq!(
            refus::<Corps>(&avec(
                r#"[{"accountId": "recu-42", "debit": "1", "credit": "0"}]"#
            ))
            .await,
            valeur_refusee("lines[0].accountId")
        );
        // Le guide de l'API cite ce chemin.
        assert_eq!(
            refus::<Corps>(&avec(
                r#"[{"accountId": 1, "debit": "1", "credit": "0", "vat": {"codeId": "recu-42", "role": "base", "group": 1}}]"#
            ))
            .await,
            valeur_refusee("lines[0].vat.codeId")
        );
        assert_eq!(
            refus::<Corps>(r#"{"journal": "OD"}"#).await,
            "Champ « entryDate » manquant."
        );
    }

    #[tokio::test]
    async fn une_inscription_tva_creee_nomme_le_champ_refuse() {
        use crate::routes::vat_settings::CreateRegistrationBody as Corps;
        assert_eq!(
            refus::<Corps>(r#"{"registeredFrom": "recu-42", "vatNumber": "x"}"#).await,
            valeur_refusee("registeredFrom")
        );
    }

    #[tokio::test]
    async fn une_inscription_tva_modifiee_nomme_le_champ_refuse() {
        use crate::routes::vat_settings::UpdateRegistrationBody as Corps;
        assert_eq!(
            refus::<Corps>(r#"{"version": 1, "registeredFrom": "2027-01-01", "vatNumber": 42}"#)
                .await,
            valeur_refusee("vatNumber")
        );
    }

    /// #2156 — le journal, même au niveau `debug`, ne porte pas la valeur refusée.
    #[tokio::test]
    async fn la_valeur_refusee_ne_va_pas_au_journal() {
        let rej = rejet(requete(Some("application/json"), "{\"a\": \"secret-42\"}")).await;
        assert!(rej.body_text().contains("secret-42"), "témoin");
        let (_, journal) =
            crate::config::tests::LogCapture::au_niveau(tracing::Level::DEBUG, || {
                message_de_rejet(&rej, "Essai", "")
            });
        assert!(
            journal.contains("Valeur refusée au champ « a »."),
            "{journal}"
        );
        assert!(!journal.contains("secret-42"), "{journal}");
    }

    /// #2156 — un corps qui n'est pas du JSON, puis un champ requis absent.
    #[tokio::test]
    async fn message_de_rejet_corps_illisible_puis_champ_manquant() {
        for (corps, attendu) in [
            (
                "{pas du json",
                "Corps de la requête illisible : ce n'est pas un JSON valide.",
            ),
            ("{\"b\": 1}", "Champ « a » manquant."),
            ("{\"a\": \"x\"}", "Valeur refusée au champ « a »."),
        ] {
            let rej = rejet(requete(Some("application/json"), corps)).await;
            assert_eq!(message_de_rejet(&rej, "Essai", ""), attendu, "{corps}");
        }
    }

    /// #829 — bras `Content-Type` absent.
    #[tokio::test]
    async fn message_de_rejet_sans_content_type() {
        let rej = rejet(requete(None, "{\"a\": 1}")).await;
        assert_eq!(
            message_de_rejet(&rej, "Essai", ""),
            "Content-Type attendu : application/json"
        );
    }

    /// #829 — bras « autre » : un corps au-delà d'une limite, dit comme tel, sans détail
    /// interne.
    #[tokio::test]
    async fn message_de_rejet_corps_trop_volumineux() {
        let corps = http_body_util::Limited::new(Body::from("{\"a\": 1}"), 2);
        let req = Request::builder()
            .method("POST")
            .uri("/")
            .header("content-type", "application/json")
            .body(Body::new(corps))
            .unwrap();
        let rej = rejet(req).await;
        assert!(matches!(rej, JsonRejection::BytesRejection(_)), "{rej:?}");
        assert_eq!(
            message_de_rejet(&rej, "Essai", ""),
            "Corps de la requête trop volumineux."
        );
    }

    /// #829 — `rejet_json` rend `AppError::Validation` avec ce même message.
    #[tokio::test]
    async fn rejet_json_est_une_validation() {
        let rej = rejet(requete(None, "{}")).await;
        match rejet_json(&rej, "Essai", "") {
            AppError::Validation(m) => assert_eq!(m, "Content-Type attendu : application/json"),
            autre => panic!("Validation attendue : {autre:?}"),
        }
    }

    /// #2156 — l'extracteur commun : rejet en `AppError`, corps facultatif absent.
    #[tokio::test]
    async fn json_rend_une_validation_et_le_corps_facultatif_reste_facultatif() {
        let lu = <Json<Corps> as FromRequest<()>>::from_request(
            requete(Some("application/json"), "{}"),
            &(),
        )
        .await;
        assert!(
            matches!(&lu, Err(AppError::Validation(m)) if m == "Champ « a » manquant."),
            "{lu:?}"
        );
        let absent =
            <Json<Corps> as OptionalFromRequest<()>>::from_request(requete(None, ""), &()).await;
        assert!(matches!(absent, Ok(None)), "{absent:?}");
        let faux = <Json<Corps> as OptionalFromRequest<()>>::from_request(
            requete(Some("application/json"), "{}"),
            &(),
        )
        .await;
        assert!(matches!(faux, Err(AppError::Validation(_))), "{faux:?}");
    }

    #[derive(Debug, serde::Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    #[allow(dead_code)]
    struct Piece {
        #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
        start_date: Option<chrono::NaiveDate>,
        #[serde(default)]
        lines: Vec<Ligne>,
    }

    #[derive(Debug, serde::Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    #[allow(dead_code)]
    struct Ligne {
        vat_rate: String,
        #[serde(default)]
        kind: Option<Genre>,
    }

    #[derive(Debug, serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    enum Genre {
        Free,
        Text,
    }

    /// #2156 — le message nomme le champ par son chemin, à la racine comme dans une
    /// ligne, sans un mot de serde.
    #[tokio::test]
    async fn le_message_nomme_le_champ() {
        let long = format!("{{\"{}\": 1}}", "x".repeat(5000));
        for (corps, attendu) in [
            (
                r#"{"startDate": "0999-12-31"}"#,
                "Champ « startDate » : année hors de 1000 à 9999.",
            ),
            (
                r#"{"startDate": "2026-13-01"}"#,
                "Valeur refusée au champ « startDate ».",
            ),
            (r#"{"zzz": 1}"#, "Champ « zzz » inconnu."),
            (r#"{"lines": [{}]}"#, "Champ « lines[0].vatRate » manquant."),
            (
                r#"{"lines": [{"vatRate": "8.1", "zzz": 1}]}"#,
                "Champ « lines[0].zzz » inconnu.",
            ),
            (
                r#"{"lines": [{"vatRate": 8.1}]}"#,
                "Valeur refusée au champ « lines[0].vatRate ».",
            ),
            (
                r#"{"lines": [{"vatRate": "8.1", "kind": "x`, expected `y"}]}"#,
                "Valeur refusée au champ « lines[0].kind ». Valeurs admises : free, text.",
            ),
            (
                r#"{"lines": [], "lines": []}"#,
                "Valeur refusée au champ « lines ».",
            ),
            ("3", "Une valeur du corps de la requête est refusée."),
            (
                long.as_str(),
                &format!("Champ « {} » inconnu.", "x".repeat(CHAMP_MAX)),
            ),
        ] {
            let req = Request::builder()
                .method("POST")
                .uri("/")
                .header("content-type", "application/json")
                .body(Body::from(corps.to_string()))
                .unwrap();
            match <Json<Piece> as FromRequest<()>>::from_request(req, &()).await {
                Err(AppError::Validation(m)) => assert_eq!(m, attendu, "{corps:.80}"),
                autre => panic!("{corps:.80} : {autre:?}"),
            }
        }
    }

    /// #2156 — les neuf messages sont aux quatre catalogues, avec leurs variables, et
    /// chaque repli du code égale le texte français.
    #[test]
    fn les_messages_du_corps_sont_traduits() {
        let locales = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let source = include_str!("extractors.rs");
        for (cle, variables) in [
            ("error-json-content-type", &[][..]),
            ("error-json-too-large", &[]),
            ("error-json-unreadable", &[]),
            ("error-json-invalid", &[]),
            ("error-json-field-missing", &["field"]),
            ("error-json-field-unknown", &["field"]),
            ("error-json-field-invalid", &["field"]),
            ("error-json-field-year", &["field"]),
            ("error-json-field-choices", &["field", "values"]),
        ] {
            for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
                let texte =
                    std::fs::read_to_string(locales.join(locale).join("messages.ftl")).unwrap();
                let valeur = texte
                    .lines()
                    .find_map(|l| l.strip_prefix(&format!("{cle} = ")))
                    .unwrap_or_else(|| panic!("{locale} : {cle} absente"));
                for v in variables {
                    assert!(valeur.contains(&format!("{{ ${v} }}")), "{locale} : {cle}");
                }
                if locale == "fr-CH" {
                    let repli = valeur
                        .replace("{ $field }", "{champ}")
                        .replace("{ $values }", "{valeurs}");
                    assert!(
                        source.contains(&format!("\"{repli}\"")),
                        "repli de {cle} : {repli}"
                    );
                }
            }
        }
    }
}
