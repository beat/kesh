//! Story 85-3 (AC-9) — garde de source : toute facture **créée** par du code de
//! production prend la règle des pièces neuves, `VatRounding::POUR_UNE_PIECE_NEUVE`.
//!
//! Lit chaque fichier `crates/*/src/**/*.rs` **jusqu'au premier `#[cfg(test)]` en
//! colonne 0** (sans `trim()` : un `#[cfg(test)]` indenté, méthode d'aide d'un
//! `impl`, couperait la lecture avant du code de production) ; ignore `tests/`.
//! Chaque construction `NewInvoice {` y doit porter un champ `vat_rounding:` égal
//! à la constante — un `Default::default()` (`per_line`) ou un `PerLine` explicite
//! rougit. **Sonde positive** : les deux appelants nommés par la fiche (la route
//! de création et les données de démonstration) sont retrouvés, sans quoi le
//! garde échoue — un garde qui ne lit rien ne rougit jamais.
//!
//! Sans base de données.

use std::path::{Path, PathBuf};

fn fichiers_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("répertoire lisible") {
        let p = e.expect("entrée").path();
        if p.is_dir() {
            fichiers_rs(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Le code de production d'un fichier : jusqu'au premier `#[cfg(test)]` en
/// colonne 0.
fn production(source: &str) -> Vec<&str> {
    source
        .lines()
        .take_while(|l| !l.starts_with("#[cfg(test)]"))
        .collect()
}

#[test]
fn toute_facture_creee_en_production_arrondit_par_taux() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut fichiers = Vec::new();
    for c in std::fs::read_dir(&crates).expect("crates") {
        let src = c.expect("crate").path().join("src");
        if src.is_dir() {
            fichiers_rs(&src, &mut fichiers);
        }
    }
    assert!(fichiers.len() > 50, "lecture des sources à vide");

    let mut fautes = Vec::new();
    let mut appelants: Vec<String> = Vec::new();
    for f in &fichiers {
        let source = std::fs::read_to_string(f).expect("source lisible");
        let lignes = production(&source);
        for (i, l) in lignes.iter().enumerate() {
            if !l.contains("NewInvoice {") || l.contains("struct NewInvoice") {
                continue;
            }
            // Le champ `vat_rounding:` de cette construction (avant la fin du bloc).
            let champ = lignes[i..]
                .iter()
                .take(40)
                .find(|x| x.trim_start().starts_with("vat_rounding:"));
            let lieu = format!("{}:{}", f.display(), i + 1);
            match champ {
                Some(c) if c.contains("VatRounding::POUR_UNE_PIECE_NEUVE") => appelants.push(lieu),
                Some(c) => fautes.push(format!("{lieu} : {}", c.trim())),
                None => fautes.push(format!("{lieu} : champ vat_rounding absent")),
            }
        }
    }
    assert!(
        fautes.is_empty(),
        "constructions de NewInvoice de production hors de la règle des pièces neuves :\n{}",
        fautes.join("\n")
    );
    // Sonde positive : la route de création et les données de démonstration.
    for attendu in ["kesh-api/src/routes/invoices.rs", "kesh-seed/src/pieges.rs"] {
        assert!(
            appelants.iter().any(|a| a.contains(attendu)),
            "sonde positive : {attendu} introuvable parmi {appelants:?}"
        );
    }
}
