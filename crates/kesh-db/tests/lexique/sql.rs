//! Classeur lexical **naïf** du SQL du dépôt, partagé par les gardes des écritures de
//! `kesh-db` et de `kesh-api` (sorti de `kesh_db::sql_lexical` par #2015 : aucun code de
//! production ne l'emploie). Sondes : `kesh-db/tests/lexique_sondes.rs`.
//!
//! **Le principe est celui du triage P7** (`post_restore.rs`) : classer un statement sur
//! son **premier mot-clé**, ce qui donne de la largeur sans énumération à maintenir (une
//! forme imprévue d'`INSERT` reste un `INSERT`). Le prédicat, [`est_ecriture`], est
//! **distinct** de celui du triage (`writes_data`, privé à `post_restore.rs`). Le
//! découpage en statements est `kesh_db::sql_lexical::split_statements`.

/// Remplace chaque commentaire de bloc `/* … */` par une espace (un bloc non
/// fermé court jusqu'à la fin). Passe propre aux gardes des prompts, que le
/// triage P7 n'emploie pas.
pub fn retirer_commentaires_de_bloc(sql: &str) -> String {
    let mut sortie = String::with_capacity(sql.len());
    let mut reste = sql;
    while let Some(debut) = reste.find("/*") {
        sortie.push_str(&reste[..debut]);
        sortie.push(' ');
        match reste[debut + 2..].find("*/") {
            Some(fin) => reste = &reste[debut + 2 + fin + 2..],
            None => return sortie,
        }
    }
    sortie.push_str(reste);
    sortie
}

/// Un jeton du classeur : un mot (identifiant, mot-clé, `{nom}` composé), un
/// littéral entre apostrophes, ou une ponctuation.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Jeton {
    Mot(String),
    Litteral,
    Ponct(char),
}

fn est_car_de_mot(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// Découpe un statement en jetons. Les identifiants entre accents graves
/// perdent leurs accents ; un nom qualifié `a.b` devient `b` ; un `{…}` (nom
/// composé par `format!`) est un mot.
fn jetons(statement: &str) -> Vec<Jeton> {
    let chars: Vec<char> = statement.chars().collect();
    let mut sortie: Vec<Jeton> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '\'' || c == '"' {
            // Littéral : jusqu'à la même apostrophe non doublée.
            let q = c;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == q {
                    if chars.get(i + 1) == Some(&q) {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            sortie.push(Jeton::Litteral);
        } else if c == '`' || c == '{' {
            let fin = if c == '`' { '`' } else { '}' };
            let debut = i;
            i += 1;
            while i < chars.len() && chars[i] != fin {
                i += 1;
            }
            let mot: String = if c == '`' {
                chars[debut + 1..i.min(chars.len())].iter().collect()
            } else {
                chars[debut..(i + 1).min(chars.len())].iter().collect()
            };
            i += 1;
            sortie.push(Jeton::Mot(mot));
        } else if est_car_de_mot(c) {
            let debut = i;
            while i < chars.len() && est_car_de_mot(chars[i]) {
                i += 1;
            }
            sortie.push(Jeton::Mot(chars[debut..i].iter().collect()));
        } else {
            sortie.push(Jeton::Ponct(c));
            i += 1;
        }
        // Un nom qualifié `a.b` : ne garder que `b`.
        if let [.., Jeton::Mot(_), Jeton::Ponct('.'), Jeton::Mot(_)] = sortie.as_slice() {
            let dernier = sortie.pop();
            sortie.pop();
            sortie.pop();
            if let Some(d) = dernier {
                sortie.push(d);
            }
        }
    }
    sortie
}

/// Le premier mot-clé d'un statement, en capitales (`""` s'il n'en a pas).
pub fn premier_mot_cle(statement: &str) -> String {
    match jetons(statement).into_iter().next() {
        Some(Jeton::Mot(m)) => m.to_ascii_uppercase(),
        _ => String::new(),
    }
}

const VERBES_ECRITURE: &[&str] = &["INSERT", "REPLACE", "UPDATE", "DELETE", "TRUNCATE", "LOAD"];

/// Vrai si le statement **écrit** : premier mot-clé `INSERT`, `REPLACE`,
/// `UPDATE`, `DELETE`, `TRUNCATE` ou `LOAD` (toutes formes) ; ou premier mot-clé
/// `WITH` (CTE) suivi, **hors parenthèses**, d'un de ces verbes avant tout
/// `SELECT`. Un `CREATE TABLE … ON DELETE RESTRICT` ou `ON UPDATE
/// CURRENT_TIMESTAMP(3)` a pour premier mot-clé `CREATE` : ce n'en est pas une.
/// Une écriture par procédure stockée (`CALL`) est un angle mort écrit.
pub fn est_ecriture(statement: &str) -> bool {
    let premier = premier_mot_cle(statement);
    if VERBES_ECRITURE.contains(&premier.as_str()) {
        return true;
    }
    if premier != "WITH" {
        return false;
    }
    let mut profondeur = 0i32;
    for j in jetons(statement).into_iter().skip(1) {
        match j {
            Jeton::Ponct('(') => profondeur += 1,
            Jeton::Ponct(')') => profondeur -= 1,
            Jeton::Mot(m) if profondeur == 0 => {
                let m = m.to_ascii_uppercase();
                if m == "SELECT" {
                    return false;
                }
                if VERBES_ECRITURE.contains(&m.as_str()) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// Mots qui ouvrent une position de table.
const OUVRE_TABLE: &[&str] = &[
    "INSERT", "REPLACE", "UPDATE", "DELETE", "TRUNCATE", "LOAD", "INTO", "FROM", "JOIN", "TABLE",
];
/// Mots qui terminent la liste des tables.
const FIN_TABLES: &[&str] = &[
    "SET", "VALUES", "VALUE", "SELECT", "WHERE", "ORDER", "LIMIT",
];
/// Mots sautés sans changer d'état.
const NEUTRES: &[&str] = &[
    "LOW_PRIORITY",
    "HIGH_PRIORITY",
    "DELAYED",
    "IGNORE",
    "QUICK",
    "DATA",
    "LOCAL",
    "INFILE",
    "CONCURRENT",
    "LEFT",
    "RIGHT",
    "INNER",
    "OUTER",
    "CROSS",
    "NATURAL",
    "STRAIGHT_JOIN",
    "AS",
];

/// Les tables qu'un statement **nomme** : les identifiants qui suivent le
/// verbe, `INTO`, `FROM`, `JOIN`, `TABLE` et les virgules d'une liste
/// multi-tables, jusqu'au premier `SET`, `VALUES`, `SELECT` ou `WHERE` hors
/// parenthèses ; accents graves, qualificatifs et **alias** retirés, en
/// minuscules. Un nom composé par `format!` (`{table}`) est rendu tel quel.
/// Une parenthèse (liste de colonnes, sous-requête) est sautée.
pub fn tables_nommees(statement: &str) -> Vec<String> {
    #[derive(PartialEq)]
    enum Pos {
        Table,
        ApresTable,
        ApresAlias,
        Autre,
    }
    let mut pos = Pos::Autre;
    let mut profondeur = 0i32;
    let mut tables = Vec::new();
    for j in jetons(statement) {
        match j {
            Jeton::Ponct('(') => {
                profondeur += 1;
                if profondeur == 1 && pos != Pos::Autre {
                    pos = Pos::Autre;
                }
            }
            Jeton::Ponct(')') => profondeur -= 1,
            _ if profondeur > 0 => {}
            Jeton::Ponct(',') => {
                if matches!(pos, Pos::ApresTable | Pos::ApresAlias) {
                    pos = Pos::Table;
                }
            }
            Jeton::Mot(m) => {
                let haut = m.to_ascii_uppercase();
                if FIN_TABLES.contains(&haut.as_str()) {
                    break;
                }
                if OUVRE_TABLE.contains(&haut.as_str()) {
                    pos = Pos::Table;
                } else if haut == "ON" || haut == "USING" {
                    pos = Pos::Autre;
                } else if NEUTRES.contains(&haut.as_str()) {
                } else {
                    match pos {
                        Pos::Table => {
                            tables.push(m.to_ascii_lowercase());
                            pos = Pos::ApresTable;
                        }
                        Pos::ApresTable => pos = Pos::ApresAlias,
                        Pos::ApresAlias | Pos::Autre => {}
                    }
                }
            }
            _ => {}
        }
    }
    tables
}

/// Les `(verbe, table)` d'écriture qu'un texte porte sur l'une des `tables`, le verbe
/// **où qu'il soit** (un littéral peut le porter après un fragment) : pour chaque verbe
/// d'écriture, au mot entier, la suite du texte est jugée comme un statement par
/// [`est_ecriture`] et [`tables_nommees`]. Sont donc vus `INSERT` sans `INTO`,
/// `DELETE alias FROM`, `UPDATE … JOIN`, les modificateurs (`IGNORE`, `LOW_PRIORITY`…)
/// et `TRUNCATE`. Employé par les inventaires des écrivains de `kesh-api` (#2015).
pub fn ecritures_du_texte<'t>(texte: &str, tables: &[&'t str]) -> Vec<(&'static str, &'t str)> {
    let octets = texte.as_bytes();
    let est_mot = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < octets.len() {
        if !est_mot(octets[i]) || (i > 0 && est_mot(octets[i - 1])) {
            i += 1;
            continue;
        }
        let mut fin = i;
        while fin < octets.len() && est_mot(octets[fin]) {
            fin += 1;
        }
        let mot = &texte[i..fin];
        let suite = &texte[i..];
        if let Some(verbe) = VERBES_ECRITURE.iter().find(|v| mot.eq_ignore_ascii_case(v))
            && est_ecriture(suite)
        {
            for nom in tables_nommees(suite) {
                if let Some(table) = tables.iter().find(|t| nom.eq_ignore_ascii_case(t)) {
                    out.push((*verbe, *table));
                }
            }
        }
        i = fin;
    }
    out
}

/// Les colonnes affectées par le premier `SET` d'un statement (hors
/// parenthèses), alias retirés et en minuscules ; `None` sans `SET`. Les
/// virgules à l'intérieur de parenthèses (`COALESCE(a, b)`) ne séparent pas
/// deux affectations.
pub fn colonnes_du_set(statement: &str) -> Option<Vec<String>> {
    let jetons = jetons(statement);
    let mut profondeur = 0i32;
    let mut debut = None;
    for (i, j) in jetons.iter().enumerate() {
        match j {
            Jeton::Ponct('(') => profondeur += 1,
            Jeton::Ponct(')') => profondeur -= 1,
            Jeton::Mot(m) if profondeur == 0 && m.eq_ignore_ascii_case("SET") => {
                debut = Some(i + 1);
                break;
            }
            _ => {}
        }
    }
    let debut = debut?;
    let mut colonnes = Vec::new();
    let mut attend_colonne = true;
    profondeur = 0;
    for j in &jetons[debut..] {
        match j {
            Jeton::Ponct('(') => profondeur += 1,
            Jeton::Ponct(')') => profondeur -= 1,
            _ if profondeur > 0 => {}
            Jeton::Ponct(',') => attend_colonne = true,
            Jeton::Mot(m) => {
                let haut = m.to_ascii_uppercase();
                if ["WHERE", "ORDER", "LIMIT"].contains(&haut.as_str()) {
                    break;
                }
                if attend_colonne {
                    colonnes.push(m.to_ascii_lowercase());
                    attend_colonne = false;
                }
            }
            _ => {}
        }
    }
    Some(colonnes)
}
