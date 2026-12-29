//! Story 126-1 (#2156) — garde de source : une route reçoit son corps JSON par
//! `kesh_api::extractors::Json`, ou par un extracteur de la macro
//! `impl_validation_extractor`. L'extracteur natif d'Axum rejette en texte anglais, au
//! statut `422`, `400`, `413` ou `415`.
//!
//! - Un fichier qui extrait un corps **importe** `crate::extractors::Json`, et ne nomme
//!   jamais `extract::Json`, le même type d'Axum à un autre chemin. Un fichier qui
//!   n'emploie `Json` qu'en réponse garde l'import d'Axum.
//! - Un corps en octets se lit par `CorpsBrut`, jamais par `Bytes` nu, et seulement dans
//!   les routes de [`ROUTES_EN_OCTETS`].
//!
//! - Un corps aux champs aplatis (`#[serde(flatten)]`) les lit par
//!   `extractors::champs_aplatis`, sans quoi le refus ne nomme plus le champ.
//!
//! ⚠️ **Ce que la garde ne voit pas** : `Json` renommé par un module intermédiaire ; un
//! corps reçu par `String`, `Form` ou `Request` ; un corps aplati déclaré hors de `routes/`
//! ou sous deux `#[derive]` ; une énumération à étiquette (`tag`, `untagged`), dont le refus
//! ne nomme que l'élément de la liste (`proposals[0]`).

#[path = "common/source_assainie.rs"]
mod assainissement;

use assainissement::{fichiers_de_production, source_assainie};

/// Les seules routes au corps lu en octets : le refus du droit y passe avant la lecture
/// du corps, ou le corps y est facultatif. Le guide de l'API nomme les mêmes.
const ROUTES_EN_OCTETS: [&str; 5] = [
    "invoices.rs",
    "journal_entries.rs",
    "paypal_downloads.rs",
    "reconciliation.rs",
    "stripe_downloads.rs",
];

fn serre(source: &str) -> String {
    source.split_whitespace().collect()
}

/// Vrai si un argument de fonction extrait un corps `Json` : `Json(x): Json<…>`,
/// `x: Json<…>`, ou l'un d'eux sous `Option<…>` ou `Result<…>`.
fn extrait_un_corps(source: &str) -> bool {
    let serre = serre(source);
    [":Json<", ":Option<Json<", ":Result<Json<"]
        .iter()
        .any(|motif| serre.contains(motif))
}

/// Vrai si le fichier importe l'extracteur commun.
fn importe_le_commun(source: &str) -> bool {
    serre(source)
        .split("usecrate::extractors::")
        .skip(1)
        .any(|reste| {
            reste
                .split(';')
                .next()
                .unwrap_or_default()
                .split(['{', '}', ','])
                .any(|nom| nom == "Json")
        })
}

/// Vrai si le fichier reçoit un corps par le `Json` d'Axum, sous l'un de ses chemins.
fn fautif(source: &str) -> bool {
    let compact = serre(source);
    (extrait_un_corps(source) && !importe_le_commun(source))
        || compact.contains("extract::Json")
        || compact.contains("axum::Jsonas")
        || [":axum::Json<", ":Option<axum::Json<", ":Result<axum::Json<"]
            .iter()
            .any(|motif| compact.contains(motif))
}

/// Les arguments de chaque fonction asynchrone, sans blancs.
fn arguments(source: &str) -> Vec<String> {
    serre(source)
        .split("asyncfn")
        .skip(1)
        .map(|f| f.split(")->").next().unwrap_or_default().to_string())
        .collect()
}

/// Vrai si une route — une fonction asynchrone qui reçoit l'état ou l'utilisateur par un
/// extracteur — reçoit son corps en `Bytes` nu.
fn octets_nus(source: &str) -> bool {
    arguments(source).iter().any(|a| {
        (a.contains(":State<") || a.contains(":Extension<"))
            && [
                ":Bytes",
                ":axum::body::Bytes",
                "<Bytes",
                "<axum::body::Bytes",
            ]
            .iter()
            .any(|motif| a.contains(motif))
    })
}

/// Le nombre de routes du fichier au corps lu par `CorpsBrut`.
fn octets_communs(source: &str) -> usize {
    arguments(source)
        .iter()
        .filter(|a| a.contains(":CorpsBrut") || a.contains(":crate::extractors::CorpsBrut"))
        .count()
}

#[test]
fn aucune_route_ne_recoit_son_corps_par_axum() {
    let mut fautifs = Vec::new();
    let mut routes_a_corps = 0;
    for fichier in fichiers_de_production() {
        let chemin = fichier.to_string_lossy().replace('\\', "/");
        if !chemin.contains("kesh-api/src/routes/") {
            continue;
        }
        let source = source_assainie(&std::fs::read_to_string(&fichier).unwrap());
        routes_a_corps += usize::from(extrait_un_corps(&source));
        if fautif(&source) {
            fautifs.push(chemin);
        }
    }
    assert!(
        routes_a_corps >= 30,
        "la garde ne lit plus rien : {routes_a_corps} fichier(s)"
    );
    assert!(
        fautifs.is_empty(),
        "corps reçu par l'extracteur d'Axum (`422` en texte) : prendre \
         `crate::extractors::Json` — {fautifs:#?}"
    );
}

#[test]
fn les_corps_en_octets_sont_une_liste_close() {
    let (mut nus, mut communs) = (Vec::new(), Vec::new());
    for fichier in fichiers_de_production() {
        let chemin = fichier.to_string_lossy().replace('\\', "/");
        let Some((_, nom)) = chemin.split_once("kesh-api/src/routes/") else {
            continue;
        };
        let source = source_assainie(&std::fs::read_to_string(&fichier).unwrap());
        if octets_nus(&source) {
            nus.push(nom.to_string());
        }
        communs.extend(std::iter::repeat_n(
            nom.to_string(),
            octets_communs(&source),
        ));
    }
    assert!(nus.is_empty(), "prendre `CorpsBrut` — {nus:#?}");
    communs.sort();
    assert_eq!(
        communs, ROUTES_EN_OCTETS,
        "une route au corps en octets se nomme ici et au guide de l'API"
    );
}

/// Vrai si une structure **reçue** aplatit des champs sans `champs_aplatis`. Le
/// ramassage des champs inconnus (`BTreeMap<String, Value>`) ne lit aucun champ : admis.
fn aplati_sans_chemin(source: &str) -> bool {
    serre(source).split("#[derive(").skip(1).any(|bloc| {
        let (derives, corps) = bloc.split_once(")]").unwrap_or_default();
        derives.split(',').any(|d| d.ends_with("Deserialize"))
            && corps
                .split("#[serde(")
                .skip(1)
                .filter_map(|a| a.split_once(")]"))
                .any(|(attribut, champ)| {
                    attribut.split(',').any(|m| m == "flatten")
                        && !attribut
                            .contains(r#"deserialize_with="crate::extractors::champs_aplatis""#)
                        && !champ.split_once(':').is_some_and(|(_, t)| {
                            t.starts_with("std::collections::BTreeMap<String,")
                        })
                })
    })
}

#[test]
fn un_corps_aplati_garde_le_chemin_du_champ() {
    let fautifs: Vec<_> = fichiers_de_production()
        .into_iter()
        .filter(|f| {
            f.to_string_lossy()
                .replace('\\', "/")
                .contains("kesh-api/src/routes/")
        })
        .filter(|f| aplati_sans_chemin(&source_assainie(&std::fs::read_to_string(f).unwrap())))
        .collect();
    assert!(
        fautifs.is_empty(),
        "corps aplati : ajouter `deserialize_with = \"crate::extractors::champs_aplatis\"` — \
         {fautifs:#?}"
    );
}

#[test]
fn les_sondes_des_corps_aplatis() {
    let corps = |derive: &str, attribut: &str, champ: &str| {
        format!("#[derive({derive})]\nstruct C {{\n #[serde({attribut})]\n pub a: {champ},\n}}")
    };
    assert!(aplati_sans_chemin(&corps(
        "Debug, Deserialize",
        "flatten",
        "A"
    )));
    assert!(aplati_sans_chemin(&corps(
        "serde::Deserialize",
        "default, flatten",
        "A"
    )));
    assert!(
        !aplati_sans_chemin(&corps("Debug, Serialize", "flatten", "A")),
        "réponse"
    );
    assert!(aplati_sans_chemin(&corps(
        "Deserialize",
        "flatten, deserialize_with = \"x\"",
        "A"
    )));
    assert!(!aplati_sans_chemin(&corps(
        "Deserialize",
        "flatten, deserialize_with = \"crate::extractors::champs_aplatis\"",
        "A"
    )));
    assert!(!aplati_sans_chemin(&corps(
        "Deserialize",
        "flatten",
        "std::collections::BTreeMap<String, serde_json::Value>"
    )));
}

#[test]
fn les_sondes_de_la_garde() {
    let route = "pub async fn r(Json(c): Json<Corps>) {}";
    let facultatif = "pub async fn r(c: Option<Json<Corps>>) {}";
    let reponse = "pub async fn r() -> Result<Json<Corps>, AppError> {}";
    for import in [
        "use axum::Json;",
        "use axum::{Extension, Json};",
        "use axum::{\n    Json,\n    http::StatusCode,\n};",
    ] {
        for corps in [route, facultatif] {
            assert!(fautif(&format!("{import}\n{corps}")), "{import} {corps}");
        }
        assert!(!fautif(&format!("{import}\n{reponse}")), "{import}");
    }
    assert!(fautif("fn r(axum::Json(c): axum::Json<Corps>) {}"));
    // `axum::extract::Json` est le même type, à un autre chemin public.
    for source in [
        "use axum::extract::Json;\nfn r(Json(c): Json<Corps>) {}",
        "use axum::extract::{Json, Path};\nfn r(Json(c): Json<Corps>) {}",
        "use axum::{Extension, extract::Json};\nfn r(Json(c): Json<Corps>) {}",
        "fn r(b: axum::extract::Json<Corps>) {}",
        "use axum::extract;\nfn r(b: extract::Json<Corps>) {}",
        "use axum::Json as J;\nfn r(J(c): J<Corps>) {}",
    ] {
        assert!(fautif(source), "{source}");
    }
    assert!(!fautif(&format!(
        "use crate::extractors::{{CorpsBrut, Json}};\n{route}"
    )));
    assert!(!fautif(&format!("use crate::extractors::Json;\n{route}")));
}

#[test]
fn les_sondes_des_corps_en_octets() {
    for corps in ["Bytes", "axum::body::Bytes", "Option<Bytes>"] {
        let source = format!("pub async fn r(State(s): State<S>, b: {corps}) -> R {{}}");
        assert!(octets_nus(&source), "{source}");
        assert_eq!(octets_communs(&source), 0);
    }
    assert!(!octets_nus("async fn lire(octets: Bytes) -> R {}"), "aide");
    for corps in ["CorpsBrut", "crate::extractors::CorpsBrut"] {
        let source = format!("async fn r(State(s): State<S>, {corps}(b): {corps}) -> R {{}}");
        assert!(!octets_nus(&source), "{source}");
        assert_eq!(octets_communs(&source), 1, "{source}");
    }
}
