//! La source de production, **prête à être lue** par une garde lexicale :
//! fichiers de `crates/*/src`, commentaires retirés, items
//! `#[cfg(test)]` masqués par appariement d'accolades, arguments d'un appel
//! découpés.
//!
//! Écrit à la Story 25-1c-a pour la garde des libellés du journal d'audit
//! (`audit_label_registry.rs`), mis en commun par la Story 35-8a1 (#431, D2 :
//! « pas de parseur neuf ») pour servir aussi la garde des acteurs
//! (`audit_acteur_garde.rs`). La lecture elle-même est le balayeur commun
//! (`kesh-db/tests/lexique/mod.rs`, #727).
//!
//! Inclus par `#[path = "common/source_assainie.rs"] mod assainissement;` —
//! **pas** par `mod common;`, qui tirerait l'amorce de `common/mod.rs` dans des
//! binaires qui ne l'emploient pas (patron de `common/autour_appel.rs`).

#![allow(dead_code)] // chaque binaire de test n'emploie qu'une partie du module

use std::path::{Path, PathBuf};

#[path = "../../../kesh-db/tests/lexique/mod.rs"]
pub mod lexique;

/// La racine `crates/` du dépôt.
pub fn racine_crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/kesh-api a un parent")
        .to_path_buf()
}

/// Tous les `.rs` de production — `crates/*/src/**`, les répertoires `tests/`
/// exclus par construction.
pub fn fichiers_de_production() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for crate_dir in std::fs::read_dir(racine_crates()).expect("lire crates/") {
        let src = crate_dir.expect("entrée de crates/").path().join("src");
        if src.is_dir() {
            collecter(&src, &mut out);
        }
    }
    out.sort();
    out
}

/// Ajoute à `out` tous les `.rs` sous `dir`, récursivement.
pub fn collecter(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("lire un répertoire source") {
        let p = e.expect("entrée de répertoire").path();
        if p.is_dir() {
            collecter(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// La source d'un fichier, prête à être lue : commentaires et items `#[cfg(test)]`
/// retirés, chaînes gardées, numéros de ligne conservés.
///
/// Depuis #727, c'est le **balayeur commun** (`lexique::code_de_production`) : un `//`
/// ou un `/*` dans une chaîne ne coupe rien, les commentaires de bloc et les chaînes
/// brutes sont compris, un `#[cfg(test)]` est masqué où qu'il soit sur sa ligne.
///
/// ⛔ **On MASQUE l'item, on ne TRONQUE pas le fichier** : un `#[cfg(test)]` posé sur
/// une méthode ou un `mod tests` placé au milieu d'un fichier sont deux arrangements
/// ordinaires, et tronquer à la première occurrence a fait perdre des centaines de
/// lignes de production.
///
/// ⚠️ **Limite** : un `#[cfg(test)]` posé sur un **champ** de struct ou un **bras** de
/// `match` est d'une forme inconnue ; seul son attribut échappe au masque, l'item reste
/// lu. `kesh-db/tests/lexique_sondes.rs` interdit cette forme dans `crates/*/src`.
pub fn source_assainie(brut: &str) -> String {
    lexique::code_de_production(brut)
}

/// Compte les accolades d'une ligne **en ignorant celles des chaînes et des
/// littéraux de caractère**.
///
/// ⛔ **`'{'` compte pour une accolade si on ne le traite pas — et ce n'était pas
/// théorique.** `kesh-i18n/src/loader.rs:386` porte `ligne[..pos].contains('{')`
/// **à l'intérieur** de son bloc de test : la profondeur n'y retombait jamais à
/// zéro, et ce bloc n'était masqué correctement que **par accident**, parce
/// qu'il court jusqu'à la dernière ligne du fichier. Toute production ajoutée
/// après lui aurait été avalée en silence.
///
/// ⚠️ Une apostrophe n'est pas toujours un littéral : `&'static str` en porte
/// une qui ne ferme jamais. On ne saute donc que la forme complète — `'x'` ou
/// `'\n'` —, et une **lifetime** est laissée telle quelle, sans effet sur le
/// compte.
pub fn accolades_hors_chaines(ligne: &str) -> (i32, i32) {
    let (mut ouvrantes, mut fermantes) = (0, 0);
    let (mut dans_chaine, mut echappe) = (false, false);
    let chars: Vec<char> = ligne.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if dans_chaine {
            if echappe {
                echappe = false;
            } else if ch == '\\' {
                echappe = true;
            } else if ch == '"' {
                dans_chaine = false;
            }
            i += 1;
            continue;
        }
        match ch {
            '"' => dans_chaine = true,
            '\'' => {
                // `'x'` (3 caractères) ou `'\n'` (4) : un littéral, qu'on saute
                // en entier. Tout le reste est une lifetime.
                if i + 2 < chars.len() && chars[i + 1] != '\\' && chars[i + 2] == '\'' {
                    i += 3;
                    continue;
                }
                if i + 3 < chars.len() && chars[i + 1] == '\\' && chars[i + 3] == '\'' {
                    i += 4;
                    continue;
                }
            }
            '{' => ouvrantes += 1,
            '}' => fermantes += 1,
            _ => {}
        }
        i += 1;
    }
    (ouvrantes, fermantes)
}

/// Découpe les arguments d'un appel — `src` commence **après** la parenthèse
/// ouvrante. Rend `None` si l'appel n'est pas refermé.
pub fn args_de(src: &str) -> Option<Vec<String>> {
    let (mut depth, mut cur, mut out) = (0usize, String::new(), Vec::new());
    let (mut in_str, mut echappe) = (false, false);
    for ch in src.chars() {
        if in_str {
            cur.push(ch);
            if echappe {
                echappe = false;
            } else if ch == '\\' {
                echappe = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_str = true;
                cur.push(ch);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(ch);
            }
            ')' | ']' | '}' => {
                if depth == 0 {
                    out.push(cur);
                    return Some(out);
                }
                depth -= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => {
                out.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    None
}
