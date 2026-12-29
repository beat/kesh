//! Story 126-1 (#1045) — garde : le contrat lisible par un programme du refus
//! `INVOICE_NOT_PDF_READY` (`details.reason`, `details.field`) est celui que
//! `docs/api-external.md` publie, dans les deux sens.

use kesh_api::routes::invoice_pdf_service::{CHAMPS_DU_REFUS_PDF, RaisonRefusPdf};

const GUIDE: &str = include_str!("../../../docs/api-external.md");

/// Les codes de la première colonne du tableau dont l'en-tête commence par `titre`.
fn premiere_colonne(guide: &str, titre: &str) -> Vec<String> {
    guide
        .lines()
        .skip_while(|l| !l.starts_with(titre))
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .map(|l| {
            l.split('`')
                .nth(1)
                .unwrap_or_else(|| panic!("ligne sans code : {l}"))
                .to_string()
        })
        .collect()
}

#[test]
fn les_raisons_du_guide_sont_celles_du_serveur() {
    let serveur: Vec<&str> = RaisonRefusPdf::ALL.iter().map(|r| r.code()).collect();
    assert_eq!(premiere_colonne(GUIDE, "| `reason` |"), serveur);
}

#[test]
fn les_champs_du_guide_sont_ceux_du_serveur() {
    let serveur: Vec<&str> = CHAMPS_DU_REFUS_PDF.iter().map(|(_, api)| *api).collect();
    assert_eq!(premiere_colonne(GUIDE, "| `field` |"), serveur);
}

#[test]
fn la_garde_lit_un_tableau_et_s_arrete_a_sa_fin() {
    let guide = "x\n| `reason` | s |\n|---|---|\n| `a` | `z` |\n| `b` | |\n\n| `c` | |\n";
    assert_eq!(premiere_colonne(guide, "| `reason` |"), ["a", "b"]);
    assert!(premiere_colonne("rien", "| `reason` |").is_empty());
}
