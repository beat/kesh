//! Story 83-6 (AC-1) — l'ancien rapport par taux n'est plus servi :
//! `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export?format=pdf` ne
//! sont plus montées (changement de contrat de l'API, sans dépréciation).
//!
//! Deux montages : (a) dossier statique inexistant ; (b) dossier statique réel, comme
//! l'image publiée. Une route absente de l'API rend `404 NOT_FOUND` en JSON aux deux
//! (#2000) ; hors de `/api/`, le montage (b) rend toujours la page de l'application.
//!
//! Sonde positive aux deux montages : `GET /api/v1/vat-periods/{year}` rend
//! `200` ou `409 VAT_FORM_UNAVAILABLE`, en `application/json` (le routeur est
//! monté).
//! Fixtures fictives.

mod common;

use std::net::SocketAddr;

use common::mcp::{INDEX_HTML, static_dir};
use common::tva::{Ctx, etat, setup};
use kesh_api::build_router;
use sqlx::MySqlPool;

/// Les deux routes retirées, avec des paramètres que l'ancien rapport lisait.
const RETIREES: [&str; 2] = [
    "/api/v1/reports/vat?fiscalYearId=1&periodStart=2025-01-01&periodEnd=2025-12-31",
    "/api/v1/reports/vat/export?format=pdf&fiscalYearId=1&periodStart=2025-01-01&periodEnd=2025-12-31",
];

/// D'autres chemins de l'API qui ne sont pas montés, et la racine de l'API.
const ABSENTES: [&str; 4] = ["/api", "/api/", "/api/v1/inexistante", "/api/v2/users"];

/// La sonde positive : une route du décompte qui, elle, est montée.
const SONDE: &str = "/api/v1/vat-periods/2025";

/// Réponse brute : statut, type de contenu, corps.
struct Brute {
    statut: u16,
    type_contenu: String,
    corps: Vec<u8>,
}

async fn get_brut(c: &Ctx, base_url: &str, bearer: &str, chemin: &str) -> Brute {
    let resp = c
        .client
        .get(format!("{base_url}{chemin}"))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap();
    let statut = resp.status().as_u16();
    let type_contenu = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let corps = resp.bytes().await.unwrap().to_vec();
    Brute {
        statut,
        type_contenu,
        corps,
    }
}

/// Un second serveur sur la même base, servant un dossier statique réel.
async fn servir_avec_statique(pool: &MySqlPool, statique: &std::path::Path) -> String {
    let app = build_router(etat(pool, None), statique.to_string_lossy().into_owned());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    format!("http://{addr}")
}

/// La sonde positive : `200` ou `409 VAT_FORM_UNAVAILABLE`, en JSON.
async fn sonde_positive(c: &Ctx, base_url: &str, bearer: &str, montage: &str) {
    let r = get_brut(c, base_url, bearer, SONDE).await;
    assert!(
        r.type_contenu.starts_with("application/json"),
        "{montage} : la sonde rend du JSON ({})",
        r.type_contenu
    );
    let corps: serde_json::Value = serde_json::from_slice(&r.corps).expect("JSON");
    match r.statut {
        200 => assert_eq!(corps["year"], 2025, "{montage} : {corps}"),
        409 => assert_eq!(
            corps["error"]["code"], "VAT_FORM_UNAVAILABLE",
            "{montage} : {corps}"
        ),
        s => panic!("{montage} : sonde en {s} : {corps}"),
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ancien_rapport_de_tva_n_est_plus_servi(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (_, cle) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    let porteurs = [("session", c.admin.as_str()), ("clé d'API", cle.as_str())];

    let statique = static_dir();
    let base_b = servir_avec_statique(&pool, statique.path()).await;
    for (montage, base) in [("(a)", c.base_url.as_str()), ("(b)", base_b.as_str())] {
        for (qui, bearer) in porteurs {
            for route in RETIREES.into_iter().chain(ABSENTES) {
                let r = get_brut(&c, base, bearer, route).await;
                absente(&r, &format!("{montage} {qui} {route}"));
            }
            sonde_positive(&c, base, bearer, &format!("{montage} {qui}")).await;
        }
    }

    // Tout verbe, sans jeton : la même réponse, et non le `405` du dossier statique.
    let r = c
        .client
        .post(format!("{base_b}/api/v1/inexistante"))
        .json(&serde_json::json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
    let corps: serde_json::Value = r.json().await.unwrap();
    assert_eq!(corps["error"]["code"], "NOT_FOUND", "{corps}");

    // Hors de l'API, le repli rend toujours la page de l'application.
    for page in ["/invoices/12", "/apiculture", "/health/inexistante"] {
        let r = get_brut(&c, &base_b, &c.admin, page).await;
        assert_eq!(r.statut, 200, "{page}");
        assert!(r.type_contenu.starts_with("text/html"), "{page}");
        assert_eq!(r.corps, INDEX_HTML.as_bytes(), "{page}");
    }
}

/// Une route absente : `404 NOT_FOUND`, en JSON.
fn absente(r: &Brute, ou: &str) {
    assert_eq!(r.statut, 404, "{ou}");
    assert!(
        r.type_contenu.starts_with("application/json"),
        "{ou} : {}",
        r.type_contenu
    );
    let corps: serde_json::Value = serde_json::from_slice(&r.corps).expect("JSON");
    assert_eq!(corps["error"]["code"], "NOT_FOUND", "{ou} : {corps}");
}
