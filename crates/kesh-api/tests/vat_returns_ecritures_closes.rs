//! Story 84-6a (AC-16) — l'inventaire **clos** des sites du code de production
//! qui écrivent un décompte de TVA ou ses pièces : tout `UPDATE vat_returns`,
//! `DELETE FROM vat_returns`, `UPDATE vat_return_documents` et `DELETE FROM
//! vat_return_documents` des sources `crates/*/src` (avant la première ligne
//! `#[cfg(test)]`, fichiers `*_tests.rs` et lignes `//` écartés) est dans la
//! liste écrite ci-dessous, nommé par son fichier et sa fonction ; un site neuf
//! fait rougir la garde.
//!
//! « Un décompte déposé ne se réécrit jamais » (conception § 0) : les seules
//! écritures d'un non-brouillon sont les trois transitions `filed → reopened`
//! ([`mark_reopened_in_tx`]), `reopened → superseded` ([`mark_filed_in_tx`]
//! d'un rectificatif) et `reopened → filed` ([`mark_reopened_refiled_in_tx`], au
//! dépôt d'une concordance annuelle, C-0-16) ; le dépôt lui-même passe un
//! brouillon à `filed` ([`mark_filed_in_tx`]) ; seul un brouillon se supprime
//! ([`delete_draft_in_tx`]). Aucune pièce ne se modifie ni ne se supprime
//! (art. 70 LTVA). Les colonnes `rf_reference`, `amount_due` et
//! `settlement_entry_id` sont de la story « Comptabiliser et payer », hors de
//! l'Epic 84 : aucun site ici.
//!
//! **Angle mort assumé** (conception § 11, risque 5) : la restauration d'une
//! sauvegarde complète vide et remplit les tables par un nom de table **lié**
//! (`TABLES_TO_TRUNCATE`, `kesh-db/src/backup.rs`) — geste d'installation, hors
//! du gel, que la garde ne voit pas : elle ne cherche que les instructions qui
//! nomment la table en toutes lettres.
//!
//! [`mark_reopened_in_tx`]: kesh_db::repositories::vat_returns::mark_reopened_in_tx
//! [`mark_filed_in_tx`]: kesh_db::repositories::vat_returns::mark_filed_in_tx
//! [`mark_reopened_refiled_in_tx`]: kesh_db::repositories::vat_returns::mark_reopened_refiled_in_tx
//! [`delete_draft_in_tx`]: kesh_db::repositories::vat_returns::delete_draft_in_tx

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use regex::Regex;

/// La liste close : `(fichier relatif à crates/, fonction, nombre d'instructions)`.
const SITES_ATTENDUS: &[(&str, &str, usize)] = &[
    // Suppression d'un brouillon (84-3a), gardée par `status = 'draft'`.
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "delete_draft_in_tx",
        1,
    ),
    // Le dépôt (`draft → filed`) et, pour un rectificatif, la version remplacée
    // (`reopened → superseded`).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "mark_filed_in_tx",
        2,
    ),
    // La réouverture (`filed → reopened`, 84-4a).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "mark_reopened_in_tx",
        1,
    ),
    // Le regel au dépôt d'une concordance (`reopened → filed`, C-0-16, 84-5).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "mark_reopened_refiled_in_tx",
        1,
    ),
];

/// Les instructions qui écrivent un décompte ou une pièce, nommant la table en
/// toutes lettres, sur plusieurs lignes, sans égard à la casse.
fn motif() -> Regex {
    Regex::new(
        r"(?i)\b(UPDATE\s+vat_returns|DELETE\s+FROM\s+vat_returns|UPDATE\s+vat_return_documents|DELETE\s+FROM\s+vat_return_documents|REPLACE\s+INTO\s+vat_return(s|_documents))\b",
    )
    .unwrap()
}

/// Le code de production d'une source : avant la première ligne
/// `#[cfg(test)]`, lignes `//` remplacées par une ligne vide (les numéros de
/// ligne restent ceux du fichier).
fn code_de_production(source: &str) -> String {
    source
        .lines()
        .take_while(|l| l.trim() != "#[cfg(test)]")
        .map(|l| {
            if l.trim_start().starts_with("//") {
                ""
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Le nom de la dernière fonction déclarée avant l'octet `position`.
fn fonction_englobante(code: &str, position: usize) -> String {
    let decl = Regex::new(r"\bfn\s+([a-z_][a-z0-9_]*)").unwrap();
    decl.captures_iter(&code[..position])
        .last()
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| "<hors fonction>".to_string())
}

/// Les sites d'un code : `fonction → nombre d'instructions`.
fn sites_du_code(code: &str) -> BTreeMap<String, usize> {
    let mut sites = BTreeMap::new();
    for m in motif().find_iter(code) {
        *sites
            .entry(fonction_englobante(code, m.start()))
            .or_insert(0) += 1;
    }
    sites
}

fn sources_rust(dir: &Path, out: &mut Vec<PathBuf>) {
    for entree in std::fs::read_dir(dir).unwrap() {
        let p = entree.unwrap().path();
        if p.is_dir() {
            sources_rust(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs")
            && !p
                .file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with("_tests.rs"))
        {
            out.push(p);
        }
    }
}

#[test]
fn les_ecritures_d_un_decompte_et_de_ses_pieces_sont_closes() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut fichiers = Vec::new();
    for c in std::fs::read_dir(crates).unwrap() {
        let src = c.unwrap().path().join("src");
        if src.is_dir() {
            sources_rust(&src, &mut fichiers);
        }
    }
    assert!(
        fichiers.len() > 100,
        "assertion de montage : les sources des crates doivent être trouvées"
    );
    let mut trouves: Vec<(String, String, usize)> = Vec::new();
    for f in &fichiers {
        let code = code_de_production(&std::fs::read_to_string(f).unwrap());
        let rel = f
            .strip_prefix(crates)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        for (fonction, n) in sites_du_code(&code) {
            trouves.push((rel.clone(), fonction, n));
        }
    }
    trouves.sort();
    let mut attendus: Vec<(String, String, usize)> = SITES_ATTENDUS
        .iter()
        .map(|(f, n, c)| (f.to_string(), n.to_string(), *c))
        .collect();
    attendus.sort();
    assert_eq!(
        trouves, attendus,
        "site neuf (ou disparu) qui écrit un décompte de TVA ou ses pièces : un décompte \
         déposé ne se réécrit jamais et une pièce ne se modifie ni ne se supprime (AC-16 de \
         la Story 84-6a) ; inscrire le site ici avec sa garde, ou le retirer"
    );
}

/// Anti-test-muet : le détecteur voit les formes multi-lignes, la casse
/// indifférente, les deux tables et la fonction qui les porte ; il ignore les
/// commentaires, le code de test et les tables voisines.
#[test]
fn le_detecteur_voit_les_formes_et_ignore_le_reste() {
    let source = r#"
fn une() {
    sqlx::query("update vat_returns
        SET status = ?");
}
fn deux() {
    q("DELETE   FROM vat_return_documents WHERE id = ?");
    q("Update vat_return_documents SET kind = ?");
}
fn trois() {
    // UPDATE vat_returns SET status = 'x'
    q("UPDATE vat_return_lines SET amount = 0");
    q("SELECT * FROM vat_returns");
    q("INSERT INTO vat_return_documents (id) VALUES (1)");
}
#[cfg(test)]
mod tests {
    fn quatre() { q("DELETE FROM vat_returns"); }
}
"#;
    let sites = sites_du_code(&code_de_production(source));
    assert_eq!(
        sites,
        BTreeMap::from([("deux".to_string(), 2), ("une".to_string(), 1)])
    );
}
