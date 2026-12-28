//! Analyse lexicale des sources Rust de production, partagée par les tests
//! structurels — extraite de `letterings_lexical.rs` (Story 15-1a-i) par la
//! Story 28-4a (#642), qui en a besoin pour son registre des écrivains
//! (`crates/kesh-api/tests/bank_account_closed_inventory.rs`, qui l'inclut par
//! `#[path]`). Le code est celui d'origine, déplacé sans changement de sens.
//!
//! Ce que l'analyse sait faire : séparer les littéraux de chaîne (ordinaires et
//! bruts) du code, masquer chaînes et commentaires pour compter les accolades,
//! repérer les blocs `#[cfg(test)]` et les fonctions (nom, corps), et lister
//! les sources `crates/*/src/**/*.rs`.
//!
//! **Items `#[cfg(test)]`** (Story 94-5, #1760) : définis par leur forme, voir
//! [`item_de_test`] (un item sans accolades ne masque rien) ; les chaînes brutes
//! d'octets (`br"…"`) sont lues, ainsi que les `/* */` imbriqués et `'\''` (#727).
//! Sondes : `kesh-db/tests/lexique_sondes.rs`.
//!
//! **Le balayeur commun des gardes lexicales** (#727) : une garde qui lit du code Rust
//! part de [`code_de_production`] (commentaires et tests retirés, chaînes gardées) ou de
//! [`code_sans_chaines`] (chaînes et caractères vidés en plus), jamais d'un tri des
//! lignes qui commencent par `//`. Les tests unitaires de `kesh-api` et de `kesh-db`
//! l'emploient par `crate::lexique`, ceux de `tests/` par `#[path]`.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// Le classeur SQL des gardes des écritures.
pub mod sql;

/// Un littéral de chaîne et sa position (octet de début) dans la source.
pub struct Litteral {
    pub debut: usize,
    pub texte: String,
}

/// Un `r` en position `i` ouvre une chaîne brute (`r"…"`, `r#"…"#`, `br"…"`,
/// `br#"…"#`) : le caractère qui précède n'est pas un identifiant, **ou** c'est un
/// `b` lui-même non précédé d'un identifiant (#1099 / #1760 : `br"…"` était lu comme
/// une chaîne échappée, dont l'antislash final n'est pas un échappement).
fn debut_de_brute(b: &[u8], i: usize) -> bool {
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    i == 0 || !ident(b[i - 1]) || (b[i - 1] == b'b' && (i == 1 || !ident(b[i - 2])))
}

/// Découpe une source Rust : rend ses littéraux de chaîne (ordinaires et
/// bruts), et une copie « masquée » où le contenu des chaînes et des
/// commentaires est remplacé par des espaces — de quoi compter les accolades
/// sans être trompé par un `"{ids}"`.
pub fn decouper(source: &str) -> (Vec<Litteral>, String) {
    let (litteraux, masque, _) = balayer(source);
    (litteraux, masque)
}

/// Le balayage lui-même : les littéraux, la copie masquée (voir [`decouper`]) et les
/// intervalles `[début, fin[` des commentaires.
fn balayer(source: &str) -> (Vec<Litteral>, String, Vec<(usize, usize)>) {
    let b = source.as_bytes();
    let mut masque = b.to_vec();
    let mut litteraux = Vec::new();
    let mut commentaires = Vec::new();
    let mut i = 0;
    let effacer = |m: &mut Vec<u8>, de: usize, a: usize| {
        for x in m.iter_mut().take(a).skip(de) {
            if *x != b'\n' {
                *x = b' ';
            }
        }
    };
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                let fin = source[i..].find('\n').map_or(b.len(), |n| i + n);
                effacer(&mut masque, i, fin);
                commentaires.push((i, fin));
                i = fin;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let fin = fin_de_bloc_de_commentaire(b, i);
                effacer(&mut masque, i, fin);
                commentaires.push((i, fin));
                i = fin;
            }
            b'r' if matches!(b.get(i + 1), Some(b'"') | Some(b'#')) && debut_de_brute(b, i) => {
                let mut j = i + 1;
                let mut dieses = 0;
                while b.get(j) == Some(&b'#') {
                    dieses += 1;
                    j += 1;
                }
                if b.get(j) != Some(&b'"') {
                    i += 1;
                    continue;
                }
                let fermeture = format!("\"{}", "#".repeat(dieses));
                let debut = j + 1;
                let fin = source[debut..]
                    .find(&fermeture)
                    .map_or(b.len(), |n| debut + n);
                litteraux.push(Litteral {
                    debut: i,
                    texte: source[debut..fin].to_string(),
                });
                effacer(&mut masque, debut, fin);
                i = fin + fermeture.len();
            }
            b'"' => {
                let debut = i + 1;
                let mut j = debut;
                while j < b.len() && b[j] != b'"' {
                    if b[j] == b'\\' {
                        j += 1;
                    }
                    j += 1;
                }
                let fin = j.min(b.len());
                litteraux.push(Litteral {
                    debut: i,
                    texte: source[debut..fin].to_string(),
                });
                effacer(&mut masque, debut, fin);
                i = fin + 1;
            }
            b'\'' => {
                // Caractère (`'"'`, `'\''`, `'{'`) ou durée de vie (`'a`).
                if b.get(i + 1) == Some(&b'\\') {
                    // La quote fermante se cherche après le caractère échappé, qui peut
                    // être une quote lui-même (`'\''`).
                    let fin = b
                        .iter()
                        .skip(i + 3)
                        .position(|c| *c == b'\'')
                        .map_or(b.len(), |n| i + 3 + n);
                    effacer(&mut masque, i + 1, fin);
                    i = fin + 1;
                } else if let Some(c) = source[i + 1..].chars().next() {
                    let apres = i + 1 + c.len_utf8();
                    if b.get(apres) == Some(&b'\'') {
                        effacer(&mut masque, i + 1, apres);
                        i = apres + 1;
                    } else {
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    let masque = String::from_utf8(masque).expect("utf8");
    (litteraux, masque, commentaires)
}

/// La fin (exclue) du commentaire de bloc ouvert en `i`, blocs imbriqués appariés
/// comme le fait Rust ; la fin de la source s'il n'est pas fermé.
fn fin_de_bloc_de_commentaire(b: &[u8], mut i: usize) -> usize {
    let mut profondeur = 0usize;
    while i + 1 < b.len() {
        match (b[i], b[i + 1]) {
            (b'/', b'*') => {
                profondeur += 1;
                i += 2;
            }
            (b'*', b'/') => {
                profondeur -= 1;
                i += 2;
                if profondeur == 0 {
                    return i;
                }
            }
            _ => i += 1,
        }
    }
    b.len()
}

/// Le code de production d'une source, **chaînes gardées** : commentaires et items
/// `#[cfg(test)]` retirés. Vide si le fichier entier est un module de test
/// (`#![cfg(test)]`).
///
/// Les numéros de ligne sont conservés : une ligne retirée devient une ligne vide, et
/// les blancs qui précédaient un commentaire de fin de ligne partent avec lui.
pub fn code_de_production(source: &str) -> String {
    let (_, masque, commentaires) = balayer(source);
    production(source, &masque, &commentaires)
}

/// Comme [`code_de_production`], le contenu des chaînes et des caractères remplacé en
/// plus par des espaces : pour une garde qui cherche un **appel** ou qui compte des
/// parenthèses, un jeton écrit dans une chaîne n'est pas du code.
pub fn code_sans_chaines(source: &str) -> String {
    let (_, masque, commentaires) = balayer(source);
    production(&masque, &masque, &commentaires)
}

/// `texte` (la source ou son masque, de même longueur) sans les commentaires ni les
/// items de test repérés dans le masque.
fn production(texte: &str, masque: &str, commentaires: &[(usize, usize)]) -> String {
    if masque.contains("#![cfg(test)]") {
        return "\n".repeat(texte.matches('\n').count());
    }
    let mut retire = vec![false; masque.len()];
    let tests = blocs_de_test(masque).into_iter().map(|(de, a)| (de, a + 1));
    for (de, a) in commentaires.iter().copied().chain(tests) {
        retire[de..a].fill(true);
    }
    let mut sortie = String::with_capacity(texte.len());
    let mut position = 0;
    for ligne in texte.split_inclusive('\n') {
        let mut gardee = String::with_capacity(ligne.len());
        let mut coupee = false;
        for (n, c) in ligne.char_indices() {
            if c == '\n' {
                break;
            }
            if retire[position + n] {
                // Un commentaire sépare deux jetons, comme une espace.
                if !coupee || !gardee.ends_with(' ') {
                    gardee.push(' ');
                }
                coupee = true;
            } else {
                gardee.push(c);
            }
        }
        sortie.push_str(if coupee { gardee.trim_end() } else { &gardee });
        if ligne.ends_with('\n') {
            sortie.push('\n');
        }
        position += ligne.len();
    }
    sortie
}

/// Rend l'intervalle `[ouvrante, fermante]` du premier bloc `{ … }` qui suit
/// `depuis` dans la source masquée.
pub fn bloc_apres(masque: &str, depuis: usize) -> Option<(usize, usize)> {
    let ouvrante = depuis + masque[depuis..].find('{')?;
    let mut profondeur = 0usize;
    for (n, c) in masque[ouvrante..].char_indices() {
        match c {
            '{' => profondeur += 1,
            '}' => {
                profondeur -= 1;
                if profondeur == 0 {
                    return Some((ouvrante, ouvrante + n));
                }
            }
            _ => {}
        }
    }
    None
}

/// La forme d'un item précédé de `#[cfg(test)]` (voir [`item_de_test`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormeItem {
    /// `mod x;` : aucun corps, rien d'autre n'est retiré.
    ModSansCorps,
    /// `mod x { … }`, accolade fermante comprise.
    ModAvecCorps,
    /// `use a::b;` ou `use a::{b, c};` (ses accolades sont les siennes).
    Use,
    /// `const` ou `static`, initialiseur compris (jusqu'au `;`).
    ConstOuStatic,
    /// `fn`, `async fn`, `unsafe fn`, `const fn`… et leur corps.
    Fonction,
    /// `struct`, `enum`, `union`, `trait`, `impl`, `type`, `macro_rules!`.
    Type,
    /// Aucune des formes ci-dessus : l'outil ne sait pas où l'item finit.
    Inconnue,
}

/// Saute, à partir de `i`, les blancs.
fn sauter_blancs(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

/// L'item qui suit un `#[cfg(test)]` dont la fin est en `depuis` : sa forme et la
/// position de **son dernier octet** (le `;`, ou l'accolade fermante).
///
/// L'item est défini **par la forme** (#1760). Après d'éventuels autres attributs
/// (`#[path = …]`, `#[allow(…)]`) et une visibilité (`pub`, `pub(crate)`…), il finit au
/// **premier `;` ou `{` rencontré au niveau zéro** (parenthèses et crochets comptés :
/// `const X: [u8; 3] = …;`, `&[ … ];`). Un `;` d'abord : l'item finit à ce `;` et
/// **rien de ce qui suit n'est retiré** (`mod x;`, `const`, `static`). Un `{` d'abord :
/// le bloc finit à son accolade fermante. **`use a::{b, c};` fait exception** : ses
/// accolades sont les siennes, on va jusqu'au `;`.
///
/// Les commentaires `/* */` imbriqués et le `'\''`, angles morts jusqu'à #727, sont lus
/// par `decouper`.
pub fn item_de_test(masque: &str, depuis: usize) -> Option<(FormeItem, usize)> {
    let b = masque.as_bytes();
    let mut i = sauter_blancs(b, depuis);
    // Autres attributs : `#[…]`, crochets appariés.
    while b.get(i) == Some(&b'#') && b.get(i + 1) == Some(&b'[') {
        let mut prof = 0usize;
        while i < b.len() {
            match b[i] {
                b'[' => prof += 1,
                b']' => {
                    prof -= 1;
                    if prof == 0 {
                        i += 1;
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        i = sauter_blancs(b, i);
    }
    // Visibilité.
    if masque[i..].starts_with("pub") && !b.get(i + 3).is_some_and(|c| c.is_ascii_alphanumeric()) {
        i = sauter_blancs(b, i + 3);
        if b.get(i) == Some(&b'(') {
            while i < b.len() && b[i] != b')' {
                i += 1;
            }
            i = sauter_blancs(b, i + 1);
        }
    }
    let mot = |de: usize| -> &str {
        let fin = masque[de..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map_or(masque.len(), |n| de + n);
        &masque[de..fin]
    };
    let premier = mot(i);
    let forme = match premier {
        "use" => FormeItem::Use,
        "mod" => FormeItem::ModSansCorps, // précisé par la fin trouvée
        "const" | "static" => {
            let suite = sauter_blancs(b, i + premier.len());
            match mot(suite) {
                "fn" | "unsafe" | "async" | "extern" => FormeItem::Fonction,
                _ => FormeItem::ConstOuStatic,
            }
        }
        "fn" | "async" | "unsafe" | "extern" => FormeItem::Fonction,
        "struct" | "enum" | "union" | "trait" | "impl" | "type" | "macro_rules" => FormeItem::Type,
        _ => return Some((FormeItem::Inconnue, i.min(masque.len().saturating_sub(1)))),
    };
    let mut prof = 0i32;
    let mut j = i;
    while j < b.len() {
        match b[j] {
            b'(' | b'[' => prof += 1,
            b')' | b']' => prof -= 1,
            b';' if prof == 0 => {
                return Some((forme, j));
            }
            b'{' if prof == 0 => {
                if forme == FormeItem::Use {
                    // Les accolades d'un `use` sont les siennes : jusqu'au `;`.
                    j += 1;
                    continue;
                }
                let (_, fin) = bloc_apres(masque, j)?;
                let f = if forme == FormeItem::ModSansCorps {
                    FormeItem::ModAvecCorps
                } else {
                    forme
                };
                return Some((f, fin));
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// Les intervalles des items `#[cfg(test)]` (module, fonction, `use`, `const`…),
/// définis par la forme de l'item (voir [`item_de_test`]) : un item sans accolades ne
/// masque pas ce qui le suit. Un `#[cfg(test)]` dont l'item reste d'une forme inconnue
/// ne retire que son attribut (la garde des items réels de `lexique_sondes` l'interdit
/// sur `crates/*/src`).
pub fn blocs_de_test(masque: &str) -> Vec<(usize, usize)> {
    let mut blocs = Vec::new();
    let mut depuis = 0;
    while let Some(n) = masque[depuis..].find("#[cfg(test)]") {
        let pos = depuis + n;
        let apres = pos + "#[cfg(test)]".len();
        match item_de_test(masque, apres) {
            Some((FormeItem::Inconnue, _)) => depuis = apres,
            Some((_, fin)) => {
                blocs.push((pos, fin));
                depuis = fin + 1;
            }
            None => break,
        }
    }
    blocs
}

/// Le texte d'un littéral avec chaque séquence d'échappement — la barre
/// oblique inverse ET le caractère qui la suit — remplacée par deux espaces.
///
/// Le texte d'un littéral est la source **brute** (`decouper` ne décode
/// rien) : sans cette neutralisation, `"…;\nUPDATE …"` se découpe en
/// `nUPDATE`, qui n'est aucun verbe — idem `\t`, `\r`, `\0` (revue de code
/// P2, B2-1 / E2-1, régression née de B6). Couper sur la paire entière couvre
/// aussi `\\` (la paire est consommée d'un bloc, le mot suivant reste
/// entier) et la continuation de ligne (`\` suivi du saut de ligne).
///
/// ⚠️ Seule, elle **rétrécit** le détecteur : dans une chaîne brute, où `\`
/// n'échappe rien, `\UPDATE` devient `  PDATE` (revue P3 ciblée, F1). C'est
/// pourquoi un détecteur cherche le verbe dans le texte neutralisé **et** dans
/// le texte brut, la barre oblique y servant de séparateur : l'union des deux
/// lectures ne rate aucune des deux formes (P7 : chercher large).
pub fn neutraliser_echappements(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    let mut caracteres = texte.chars();
    while let Some(c) = caracteres.next() {
        if c == '\\' {
            sortie.push(' ');
            if caracteres.next().is_some() {
                sortie.push(' ');
            }
        } else {
            sortie.push(c);
        }
    }
    sortie
}

/// Les fonctions d'une source masquée : `(nom, début du corps, fin du corps)`.
/// Une déclaration sans corps (`fn x();`) est ignorée.
pub fn fonctions(masque: &str) -> Vec<(String, usize, usize)> {
    let b = masque.as_bytes();
    let mut out = Vec::new();
    let mut depuis = 0;
    while let Some(n) = masque[depuis..].find("fn ") {
        let pos = depuis + n;
        depuis = pos + 3;
        if pos > 0 && (b[pos - 1].is_ascii_alphanumeric() || b[pos - 1] == b'_') {
            continue;
        }
        let nom: String = masque[pos + 3..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if nom.is_empty() {
            continue;
        }
        let Some((de, a)) = bloc_apres(masque, pos) else {
            continue;
        };
        if masque[pos..de].contains(';') {
            continue;
        }
        out.push((nom, de, a));
    }
    out
}

/// La fonction la plus intérieure qui contient la position `p`.
pub fn fonction_englobante(
    fns: &[(String, usize, usize)],
    p: usize,
) -> Option<&(String, usize, usize)> {
    fns.iter()
        .filter(|(_, de, a)| *de <= p && p <= *a)
        .min_by_key(|(_, de, a)| a - de)
}

/// Les fichiers `.rs` sous `dir`, récursivement.
pub fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entree in std::fs::read_dir(dir).expect("lecture du répertoire") {
        let chemin = entree.expect("entrée").path();
        if chemin.is_dir() {
            sources(&chemin, out);
        } else if chemin.extension().is_some_and(|e| e == "rs") {
            out.push(chemin);
        }
    }
}

/// Le répertoire `crates/` du dépôt (parent de la crate du test).
pub fn racine_crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .to_path_buf()
}
