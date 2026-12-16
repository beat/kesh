//! Story tva1-1a (AC-18) — les libellés du jeu suisse et des taux 2018-2023
//! existent dans les quatre locales, et le texte de chaque clé de taux porte
//! **son** taux, dans la graphie de sa locale (virgule en `fr-CH` et `it-CH`,
//! point en `de-CH` et `en-CH`).
//!
//! Ce test refuse la réutilisation d'une clé des taux de 2024, dont le texte
//! porte 8.10, 3.80 ou 2.60 : un taux de 7.70 s'afficherait alors « 8,10 % ».
//! Depuis la Story 85-4b, ces clés sont des gabarits (`{ $rate }`) : le test
//! exige le gabarit de la locale et l'absence de tout taux écrit en dur.

use std::collections::HashMap;
use std::path::PathBuf;

use kesh_core::accounting::vat_codes::{JEU_SUISSE, TAUX_SUISSES_2018_2023};

/// `(locale, séparateur décimal)`.
const LOCALES: [(&str, char); 4] = [
    ("fr-CH", ','),
    ("de-CH", '.'),
    ("it-CH", ','),
    ("en-CH", '.'),
];

/// Les messages simples d'un catalogue : `clé = valeur` sur une ligne.
fn catalogue(locale: &str) -> HashMap<String, String> {
    let chemin = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("kesh-i18n/locales")
        .join(locale)
        .join("messages.ftl");
    let texte = std::fs::read_to_string(&chemin).unwrap();
    texte
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with(' '))
        .filter_map(|l| l.split_once(" = "))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

#[test]
fn chaque_cle_du_jeu_existe_dans_les_quatre_locales() {
    for (locale, _) in LOCALES {
        let cat = catalogue(locale);
        for c in JEU_SUISSE {
            // Story 81-1c (AC-14, C-1c-19) : le nom clair ET la description.
            for cle in [c.label_key, c.description_key] {
                let v = cat
                    .get(cle)
                    .unwrap_or_else(|| panic!("{locale} : clé {cle} absente"));
                assert!(!v.is_empty(), "{locale} : {cle} vide");
            }
            let v = &cat[c.label_key];
            assert!(!v.is_empty(), "{locale} : {} vide", c.label_key);
        }
        for t in TAUX_SUISSES_2018_2023 {
            assert!(
                cat.contains_key(t.label_key),
                "{locale} : clé {} absente",
                t.label_key
            );
        }
    }
}

/// Story 81-1c (AC-11, C-1c-5) — les clés `vat-code-std-…` des catalogues sont
/// exactement celles du jeu définitif : les anciennes (`vat-code-std-vn` …
/// `vat-code-std-420`) sont retirées.
#[test]
fn les_cles_du_jeu_sont_celles_du_jeu_definitif() {
    let attendues: std::collections::BTreeSet<&str> = JEU_SUISSE
        .iter()
        .flat_map(|c| [c.label_key, c.description_key])
        .collect();
    // Deux clés par code : 30 codes depuis la Story 85-7a (C-0-17), 31 depuis la
    // Story 85-6b1 (`PSETRUE`).
    assert_eq!(attendues.len(), 62);
    for (locale, _) in LOCALES {
        let cat = catalogue(locale);
        let lues: std::collections::BTreeSet<&str> = cat
            .keys()
            .map(String::as_str)
            .filter(|k| k.starts_with("vat-code-std-"))
            .collect();
        assert_eq!(lues, attendues, "{locale}");
    }
}

/// Story 85-4b (AC-18, C-4b-29) — les clés `product-vat-*` sont devenues des
/// gabarits : le taux n'est plus écrit dans le texte, il est passé par
/// `{ $rate }` depuis la donnée (`formatSwissRate`, virgule en `fr-CH`
/// seulement). Le défaut que ce test gardait — un taux de 7.70 affiché
/// « 8,10 % » par une clé de 2024 réutilisée — ne peut plus venir du texte : on
/// exige donc que chaque clé de taux commence par le gabarit « % » de sa locale
/// (`{ $rate } %` en fr et de, `{ $rate }%` en it et en) et ne porte **aucun**
/// taux écrit en dur.
#[test]
fn chaque_cle_de_taux_porte_son_taux_dans_la_graphie_de_sa_locale() {
    for (locale, _) in LOCALES {
        let cat = catalogue(locale);
        let gabarit = if matches!(locale, "fr-CH" | "de-CH") {
            "{ $rate } %"
        } else {
            "{ $rate }%"
        };
        for t in TAUX_SUISSES_2018_2023 {
            let texte = &cat[t.label_key];
            assert!(
                texte.starts_with(gabarit),
                "{locale} : {} = « {texte} », attendu le gabarit « {gabarit} »",
                t.label_key
            );
            let taux_en_dur = texte.as_bytes().windows(3).any(|w| {
                w[0].is_ascii_digit() && (w[1] == b'.' || w[1] == b',') && w[2].is_ascii_digit()
            });
            assert!(
                !taux_en_dur,
                "{locale} : {} = « {texte} », un taux est écrit en dur",
                t.label_key
            );
        }
    }
}

#[test]
fn les_cles_de_taux_2018_ne_sont_pas_celles_de_2024() {
    for t in TAUX_SUISSES_2018_2023
        .iter()
        .filter(|t| t.rate_centiemes > 0)
    {
        assert!(
            t.label_key.ends_with("-2018"),
            "{} : clé propre aux taux 2018-2023 attendue",
            t.label_key
        );
    }
}

/// Story 85-4b (revue P1, M1) — les trois refus `VAT_RATE_NOT_VALID_AT_DATE` :
/// le serveur écrit chaque taux « % » compris (`format_vat_rate`), le gabarit
/// n'ajoute donc aucun « % » après `{ $rates }`, dans aucune locale.
#[test]
fn les_refus_de_taux_hors_vigueur_n_ajoutent_pas_de_pourcent() {
    for (locale, _) in LOCALES {
        let cat = catalogue(locale);
        for cle in [
            "error-vat-rate-not-valid-at-date",
            "error-vat-rate-not-valid-at-invoice-date",
            "error-vat-rate-not-valid-today",
        ] {
            let texte = cat
                .get(cle)
                .unwrap_or_else(|| panic!("{locale} : clé {cle} absente"));
            let apres = texte
                .split_once("{ $rates }")
                .unwrap_or_else(|| panic!("{locale} : {cle} sans {{ $rates }}"))
                .1;
            assert!(
                !apres.trim_start().starts_with('%'),
                "{locale} : {cle} ajoute un « % » au taux déjà écrit"
            );
        }
    }
}
