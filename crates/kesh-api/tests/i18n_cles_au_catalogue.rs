//! **Aucune clé i18n appelée par le serveur ne manque aux catalogues** (#1406).
//!
//! `I18nBundle::format` rend la **clé brute** quand elle manque : l'utilisateur la lit à
//! l'écran, et elle s'imprimerait telle quelle sur la QR-facture. La #1348 a corrigé
//! vingt et une clés connues ; cette garde tient toutes les autres.
//!
//! Elle ne suit pas les appels : une soixantaine de sites passent leur clé par une
//! variable (`t(key, fallback)`). Elle part du symptôme : **tout littéral en forme de
//! clé** (`mots-a-tirets`) du code de production des crates est
//! une clé des quatre catalogues, ou figure à la liste close [`HORS_CATALOGUE`] ; tout
//! littéral qui **commence** une clé composée figure à [`COMPOSEES`]. S'y ajoutent le
//! premier argument littéral de `t` et `t_args`, le deuxième de `.format`, quelle que
//! soit leur forme, et les types de rapport de `resolve_type_slug`. Chaque liste est
//! contrôlée dans les deux sens : une entrée sans site rougit.
//!
//! La source est lue par le balayeur commun (`kesh-db/tests/lexique/mod.rs`).
//!
//! Toutes les crates sont lues, sauf `kesh-i18n`, qui porte le catalogue : des clés
//! naissent aussi hors de `kesh-api` (`kesh-core`, les mentions de TVA de la facture ;
//! `kesh-import`, les erreurs de ligne d'un CSV ; `kesh-db`, les libellés des taux).
//!
//! ⚠️ **Angles morts** : une clé sans tiret passée par une variable ; les valeurs des
//! clés composées, que tiennent les gardes nommées à [`COMPOSEES`] ; une clé composée qui
//! **commence** par une variable (`{cle_de_repli}-{}`, `services/vat_xml.rs`, qui retombe
//! sur la clé de repli) ; une clé qui porte `_` (deux au catalogue, aucune citée ici).

use std::collections::{BTreeMap, BTreeSet};

#[path = "../../kesh-db/tests/lexique/mod.rs"]
mod lexique;

use lexique::{code_de_production, decouper, racine_crates, sources};

/// La seule crate non lue : elle porte le catalogue.
const CRATE_DU_CATALOGUE: &str = "kesh-i18n";

const LOCALES: [&str; 4] = ["fr-CH", "de-CH", "it-CH", "en-CH"];

/// Les littéraux en forme de clé qui n'en sont pas, et ce qu'ils sont.
const HORS_CATALOGUE: &[(&str, &str)] = &[
    (
        "actor-type",
        "préfixe des types d'auteur du journal d'audit",
    ),
    ("aged-receivables", "type de rapport"),
    ("balance-sheet", "type de rapport"),
    ("change-me", "valeur factice refusée dans la configuration"),
    ("chart-of-accounts", "type de rapport"),
    ("condensat-operations", "champ de l'empreinte d'un PDF"),
    ("content-type", "en-tête HTTP"),
    (
        "dummy-password-never-matches-anything",
        "mot de passe factice",
    ),
    ("general-ledger", "type de rapport"),
    ("income-statement", "type de rapport"),
    ("kebab-case", "attribut de sérialisation"),
    ("kesh-assistant", "nom d'un prompt standard"),
    ("kesh-developpement", "nom d'un prompt standard"),
    (
        "kesh-manual-statement-v1",
        "domaine d'une empreinte de relevé",
    ),
    ("kesh-qrbill", "producteur du PDF"),
    ("mcp-protocol-version", "en-tête HTTP"),
    ("media-box", "champ de l'empreinte d'un PDF"),
    ("no-store", "valeur d'en-tête HTTP"),
    ("nombre-operations", "champ de l'empreinte d'un PDF"),
    ("post-onboarding", "jeu de données de test"),
    ("pre-import", "sorte de sauvegarde"),
    ("pre-upgrade", "dossier de sauvegarde"),
    ("project-expenses", "type de rapport"),
    ("project-return", "type de rapport"),
    ("read-write", "portée d'une clé d'API"),
    ("setup-required", "jeu de données de test"),
    ("source-document", "nom de fichier de repli"),
    ("sous-total", "repère d'une fixture"),
    ("test-support", "fonctionnalité Cargo"),
    ("trial-balance", "type de rapport"),
    ("vat-concordance", "type de rapport"),
    ("vat-form", "type de rapport"),
    ("vat-return", "type de rapport"),
    ("with-company", "jeu de données de test"),
    ("with-company-no-fy", "jeu de données de test"),
    ("with-data", "jeu de données de test"),
    ("wrong-dummy-password", "mot de passe factice"),
    ("x-forwarded-for", "en-tête HTTP"),
    ("x-kesh-backup-exceeds-import-limit", "en-tête HTTP"),
    ("x-kesh-backup-files", "en-tête HTTP"),
    ("x-kesh-backup-files-not-included", "en-tête HTTP"),
    ("x-real-ip", "en-tête HTTP"),
];

/// Les débuts de clé composée (`format!`), et la garde qui en tient les valeurs. Une
/// justification qui commence par `Hors catalogue` désigne autre chose qu'une clé.
const COMPOSEES: &[(&str, &str)] = &[
    ("audit-log-", "audit_label_registry.rs"),
    ("kesh-", "Hors catalogue : noms de fichiers et de documents"),
    ("kesh-auto-", "Hors catalogue : nom de sauvegarde"),
    ("kesh-cn-", "Hors catalogue : identifiant de document"),
    ("kesh-pre-import-", "Hors catalogue : nom de sauvegarde"),
    ("kesh-pre-upgrade-", "Hors catalogue : nom de sauvegarde"),
    (
        "reports-filename-",
        "les_types_de_rapport_ont_leur_nom_de_fichier, ci-dessous",
    ),
    (
        "saisie-manuelle-",
        "Hors catalogue : nom d'un relevé manuel",
    ),
    (
        "vat-category-",
        "repli sur la catégorie elle-même, jamais sur la clé (libelle_de_categorie)",
    ),
    ("vat-codes-box-", "textes_coherents.rs, G32 et G33"),
    ("vat-form-box-", "textes_coherents.rs, G33"),
    ("vat-form-period-", "textes_coherents.rs, G33"),
    ("vat-form-warning-", "textes_coherents.rs, G33"),
    ("vat-method-", "textes_coherents.rs, G32"),
    (
        "vat-return-notice-",
        "les_notices_de_tva_ont_leur_cle, ci-dessous",
    ),
    ("vat-xml-finding-", "textes_coherents.rs, G34"),
];

/// `mots-a-tirets` : au moins deux mots de minuscules ou de chiffres, la première
/// lettre en minuscule.
fn est_forme_de_cle(s: &str) -> bool {
    s.contains('-')
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.split('-').all(|m| {
            !m.is_empty()
                && m.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Le début d'une clé composée : ce qui précède la première variable `{…}`, ou le
/// littéral entier, quand il a la forme d'une clé suivie d'un tiret. Hors variables, le
/// littéral ne porte que des caractères de clé (`rappel-{}.pdf` nomme un fichier).
fn debut_compose(s: &str) -> Option<&str> {
    let debut = s.split('{').next()?;
    let suite_de_cle = s
        .split('{')
        .skip(1)
        .all(|m| m.split_once('}').is_some_and(|(_, r)| caracteres_de_cle(r)));
    let mots = debut.strip_suffix('-')?;
    (suite_de_cle && est_forme_de_cle(&format!("{mots}-x"))).then_some(debut)
}

/// Rien que des minuscules, des chiffres et des tirets.
fn caracteres_de_cle(s: &str) -> bool {
    s.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Les clés d'un catalogue `.ftl` (têtes de ligne).
fn cles_du_catalogue(texte: &str) -> BTreeSet<String> {
    texte
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(tete, _)| tete.trim_end())
        .filter(|t| {
            t.starts_with(|c: char| c.is_ascii_alphabetic())
                && t.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .map(str::to_string)
        .collect()
}

fn catalogues() -> Vec<(&'static str, BTreeSet<String>)> {
    LOCALES
        .into_iter()
        .map(|l| {
            let chemin = racine_crates().join(format!("kesh-i18n/locales/{l}/messages.ftl"));
            let texte = std::fs::read_to_string(&chemin)
                .unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
            (l, cles_du_catalogue(&texte))
        })
        .collect()
}

/// Un littéral du code de production : son texte, et s'il est la clé littérale d'un
/// appel de traduction (`t(`, `t_args(`, `.format(locale, `).
#[derive(Debug, PartialEq)]
struct Litteral {
    ligne: usize,
    texte: String,
    cle_d_appel: bool,
}

/// L'appel dont le littéral qui commence après `avant` est la clé, s'il y en a un.
fn est_cle_d_appel(avant: &str) -> bool {
    let avant = avant.trim_end();
    let appelle = |nom: &str| {
        avant.strip_suffix(nom).is_some_and(|reste| {
            !reste.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.')
        })
    };
    if appelle("t(") || appelle("t_args(") {
        return true;
    }
    // `.format(&locale, "clé", …)` : le premier argument est un chemin simple.
    let Some(tete) = avant.strip_suffix(',') else {
        return false;
    };
    let locale = tete
        .rfind(|c: char| !(c.is_alphanumeric() || "_.&:".contains(c)))
        .map_or(0, |i| i + 1);
    tete[..locale].trim_end().ends_with(".format(") && locale < tete.len()
}

/// Les littéraux du code de production d'une source.
fn litteraux(source: &str) -> Vec<Litteral> {
    let code = code_de_production(source);
    let (lus, _) = decouper(&code);
    lus.iter()
        .map(|l| Litteral {
            ligne: code[..l.debut].matches('\n').count() + 1,
            texte: l.texte.clone(),
            cle_d_appel: est_cle_d_appel(&code[..l.debut]),
        })
        .collect()
}

/// Les littéraux des crates lus, par fichier. Un fichier de tests entier (`…tests.rs`,
/// déclaré par son parent sous `#[cfg(test)] mod x;`) n'est pas du code de production.
fn sources_lues() -> Vec<(String, Vec<Litteral>)> {
    let racine = racine_crates();
    let mut fichiers = Vec::new();
    for c in std::fs::read_dir(&racine).expect("crates/") {
        let c = c.expect("crate").path();
        if c.join("src").is_dir() && !c.ends_with(CRATE_DU_CATALOGUE) {
            sources(&c.join("src"), &mut fichiers);
        }
    }
    fichiers.sort();
    fichiers
        .iter()
        .filter(|p| !p.to_string_lossy().ends_with("tests.rs"))
        .map(|p| {
            let texte = std::fs::read_to_string(p).expect("source lisible");
            let nom = p.strip_prefix(&racine).unwrap().display().to_string();
            (nom, litteraux(&texte))
        })
        .collect()
}

/// Fonction pure : les fautes d'un relevé, dans les deux sens.
fn fautes(
    releve: &[(String, Vec<Litteral>)],
    catalogues: &[(&str, BTreeSet<String>)],
    hors_catalogue: &[(&str, &str)],
    composees: &[(&str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    let mut vus: BTreeSet<&str> = BTreeSet::new();
    for (fichier, lus) in releve {
        for l in lus {
            let t = l.texte.as_str();
            if let Some(debut) = debut_compose(t) {
                vus.insert(debut);
                if !composees.iter().any(|(d, _)| *d == debut) {
                    out.push(format!(
                        "{fichier}:{} : clé composée « {t} » hors liste",
                        l.ligne
                    ));
                }
                continue;
            }
            if !l.cle_d_appel {
                if !est_forme_de_cle(t) {
                    continue;
                }
                if hors_catalogue.iter().any(|(h, _)| *h == t) {
                    vus.insert(t);
                    continue;
                }
            }
            for (locale, cles) in catalogues {
                if !cles.contains(t) {
                    out.push(format!(
                        "{fichier}:{} : « {t} » absente de {locale}",
                        l.ligne
                    ));
                }
            }
        }
    }
    for (entree, _) in hors_catalogue.iter().chain(composees) {
        if !vus.contains(entree) {
            out.push(format!("« {entree} » : entrée de liste sans site"));
        }
    }
    for (locale, cles) in catalogues {
        for (h, _) in hors_catalogue {
            if cles.contains(*h) {
                out.push(format!(
                    "« {h} » est une clé de {locale} : à ôter de la liste"
                ));
            }
        }
        for (d, garde) in composees {
            let hors = garde.starts_with("Hors catalogue");
            if hors == cles.iter().any(|c| c.starts_with(d)) {
                out.push(format!("« {d} » : {locale} contredit « {garde} »"));
            }
        }
    }
    out
}

#[test]
fn toute_cle_du_serveur_est_aux_quatre_catalogues() {
    let releve = sources_lues();
    let catalogues = catalogues();
    let f = fautes(&releve, &catalogues, HORS_CATALOGUE, COMPOSEES);
    assert!(f.is_empty(), "\n{}", f.join("\n"));

    // Le relevé n'est pas vide : les clés de la QR-facture y sont toutes, et des
    // centaines de clés d'appel.
    let tous: BTreeSet<&str> = releve
        .iter()
        .flat_map(|(_, l)| l.iter().map(|l| l.texte.as_str()))
        .collect();
    for cle in kesh_qrbill::types::I18N_KEYS {
        assert!(tous.contains(cle), "clé de la QR-facture non lue : {cle}");
    }
    let appels = releve
        .iter()
        .flat_map(|(_, l)| l)
        .filter(|l| l.cle_d_appel)
        .count();
    assert!(appels > 400, "relevé des appels tronqué : {appels}");
}

/// Les types de rapport passés en littéral à `resolve_type_slug` ont leur clé
/// `reports-filename-<type>` dans les quatre catalogues.
#[test]
fn les_types_de_rapport_ont_leur_nom_de_fichier() {
    let racine = racine_crates().join("kesh-api/src");
    let mut fichiers = Vec::new();
    sources(&racine, &mut fichiers);
    let mut types: BTreeMap<String, String> = BTreeMap::new();
    let mut calcules = Vec::new();
    for p in &fichiers {
        let code = code_de_production(&std::fs::read_to_string(p).expect("source lisible"));
        for (i, _) in code.match_indices("resolve_type_slug(") {
            if code[..i].ends_with("fn ") {
                continue;
            }
            let appel = &code[i..i + code[i..].find(')').expect("appel fermé")];
            match appel.split('"').nth(1) {
                Some(t) => {
                    types.insert(t.to_string(), p.display().to_string());
                }
                None => calcules.push(format!("{} : {appel}", p.display())),
            }
        }
    }
    assert!(
        calcules.is_empty(),
        "type de rapport calculé : {calcules:?}"
    );
    assert_eq!(types.len(), 8, "types de rapport lus : {types:?}");
    for (locale, cles) in catalogues() {
        for t in types.keys() {
            let cle = format!("reports-filename-{t}");
            assert!(cles.contains(&cle), "{cle} absente de {locale}");
        }
    }
}

/// Les codes de notice (`const NOTICE_… : &str = "CODE"`, `kesh-api` et `kesh-core`)
/// ont leur clé `vat-return-notice-<code>` dans les quatre catalogues.
#[test]
fn les_notices_de_tva_ont_leur_cle() {
    let mut fichiers = Vec::new();
    for c in ["kesh-api", "kesh-core"] {
        sources(&racine_crates().join(c).join("src"), &mut fichiers);
    }
    let mut codes = BTreeSet::new();
    for p in &fichiers {
        let code = code_de_production(&std::fs::read_to_string(p).expect("source lisible"));
        for ligne in code.lines().filter(|l| l.contains("const NOTICE_")) {
            if let Some((_, valeur)) = ligne.split_once(": &str = \"") {
                codes.insert(valeur.trim_end_matches("\";").to_string());
            }
        }
    }
    assert_eq!(codes.len(), 31, "codes de notice lus : {codes:?}");
    for (locale, cles) in catalogues() {
        for c in &codes {
            let cle = kesh_api::services::depots_tva::cle_de_la_notice(c);
            assert!(cles.contains(&cle), "{cle} absente de {locale}");
        }
    }
}

/// Les clés nées hors de `kesh-api` sont lues : ôtées du catalogue, elles rougissent, à
/// leur fichier.
#[test]
fn les_cles_des_autres_crates_sont_lues() {
    let releve = sources_lues();
    for (fichier, debut) in [
        (
            "kesh-core/src/accounting/mentions_tva.rs",
            "invoice-pdf-mention-",
        ),
        ("kesh-import/src/error.rs", "bank-import-csv-errors-"),
        ("kesh-db/src/repositories/vat_rates.rs", "product-vat-"),
        ("kesh-qrbill/src/types.rs", "invoice-pdf-"),
    ] {
        let mut catalogues = catalogues();
        for (_, cles) in &mut catalogues {
            cles.retain(|c| !c.starts_with(debut));
        }
        let f = fautes(&releve, &catalogues, HORS_CATALOGUE, COMPOSEES);
        assert!(
            f.iter()
                .any(|f| f.starts_with(fichier) && f.contains("absente de")),
            "{fichier} : une clé `{debut}…` absente du catalogue doit rougir : {f:?}"
        );
    }
}

/// Sondes : chaque famille de sites rougit sur une clé manquante, et chaque liste
/// rougit sur une entrée sans site.
#[test]
fn les_sondes_rougissent() {
    let cat = |cles: &[&str]| {
        let c: BTreeSet<String> = cles.iter().map(|c| c.to_string()).collect();
        vec![("fr-CH", c)]
    };
    let jouer = |source: &str, cles: &[&str]| {
        fautes(
            &[("x.rs".to_string(), litteraux(source))],
            &cat(cles),
            &[],
            &[],
        )
    };
    for source in [
        "fn f() { t(\"error-x\", \"X\"); }",
        "fn f() { t_args(\n    \"error-x\",\n    \"X\", &a); }",
        "fn f() { state.i18n.format(&locale, \"error-x\", None); }",
        "fn f() { let (key, r) = (\"error-x\", \"X\"); t(key, r); }",
        "pub const I18N_KEYS: &[&str] = &[\"error-x\"];",
        "fn f() { g(\"/*\"); t(\"error-x\", \"X\"); }",
    ] {
        assert_eq!(jouer(source, &[]).len(), 1, "{source}");
        assert!(jouer(source, &["error-x"]).is_empty(), "{source}");
    }
    // Une clé d'appel qui n'a pas de tiret est lue ; un autre littéral, non.
    assert_eq!(jouer("fn f() { t(\"loading\", \"…\"); }", &[]).len(), 1);
    assert!(jouer("fn f() { put(\"loading\"); d.format(\"%d.%m\"); }", &[]).is_empty());
    // Commentaires et tests ne comptent pas.
    assert!(
        jouer(
            "// t(\"error-x\")\n#[cfg(test)]\nmod tests { fn t1() { t(\"error-x\", \"X\"); } }",
            &[]
        )
        .is_empty()
    );
    // Une clé composée neuve, par `format!` ou par préfixe.
    assert!(jouer("fn f() { format!(\"rappel-{}.pdf\", n); }", &[]).is_empty());
    for source in [
        "fn f() { format!(\"error-kind-{k}\"); }",
        "fn f() { format!(\"error-{k}-{}\", x); }",
        "const P: &str = \"error-kind-\";",
    ] {
        assert_eq!(jouer(source, &[]).len(), 1, "{source}");
    }
    // Les listes se contrôlent dans l'autre sens.
    let releve = [("x.rs".to_string(), Vec::new())];
    assert_eq!(
        fautes(&releve, &cat(&[]), &[("no-store", "en-tête")], &[]).len(),
        1
    );
    let source = [("x.rs".to_string(), litteraux("fn f() { g(\"no-store\"); }"))];
    assert_eq!(
        fautes(
            &source,
            &cat(&["no-store"]),
            &[("no-store", "en-tête")],
            &[]
        )
        .len(),
        1
    );
    let compose = [("x.rs".to_string(), litteraux("fn f() { g(\"a-b-{x}\"); }"))];
    assert_eq!(
        fautes(&compose, &cat(&[]), &[], &[("a-b-", "une garde")]).len(),
        1,
        "préfixe sans aucune clé"
    );
    assert!(fautes(&compose, &cat(&["a-b-c"]), &[], &[("a-b-", "une garde")]).is_empty());
}
