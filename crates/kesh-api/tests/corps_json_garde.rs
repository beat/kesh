//! Story 126-1 (#2156) — garde de source : aucune route ne reçoit son corps par
//! l'extracteur natif d'Axum (`axum::Json`), dont le rejet est un texte en anglais au
//! statut `422`, `400`, `413` ou `415`. Une route prend `kesh_api::extractors::Json`,
//! ou un extracteur de la macro `impl_validation_extractor`.
//!
//! Un fichier qui n'emploie `Json` qu'en réponse garde l'import d'Axum.
//!
//! ⚠️ **Ce que la garde ne voit pas** : un `axum::Json` réexporté sous un autre nom ;
//! un corps lu en `Bytes` puis désérialisé dans la route.

#[path = "common/source_assainie.rs"]
#[allow(dead_code)]
mod assainissement;

use assainissement::{fichiers_de_production, source_assainie};

/// Vrai si un argument de fonction extrait un corps `Json` : `Json(x): Json<…>`,
/// `x: Json<…>`, ou l'un d'eux sous `Option<…>` ou `Result<…>`.
fn extrait_un_corps(source: &str) -> bool {
    let serre: String = source.split_whitespace().collect();
    [
        ":Json<",
        ":Option<Json<",
        ":Result<Json<",
        ":axum::Json<",
        ":Option<axum::Json<",
        ":Result<axum::Json<",
    ]
    .iter()
    .any(|motif| serre.contains(motif))
}

/// Vrai si `Json` désigne celui d'Axum dans ce fichier.
fn json_d_axum(source: &str) -> bool {
    let serre: String = source.split_whitespace().collect();
    let importe = serre.split("useaxum::").skip(1).any(|reste| {
        let item = reste.split(';').next().unwrap_or_default();
        item == "Json"
            || item
                .trim_start_matches('{')
                .split(['{', '}', ','])
                .any(|nom| nom == "Json")
    });
    importe || serre.contains(":axum::Json<") || serre.contains("<axum::Json<")
}

fn fautif(source: &str) -> bool {
    extrait_un_corps(source) && json_d_axum(source)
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
    assert!(!fautif(&format!("use crate::extractors::Json;\n{route}")));
}
