//! Story 94-5 (#1760, D9) — sondes de l'outil lexical partagé `lexique` : la forme des
//! items `#[cfg(test)]` et les chaînes brutes d'octets (`br"…"`).
//!
//! Elles vivent **dans ce seul binaire** : `lexique/mod.rs` est inclus par `#[path]` dans
//! six binaires de test, et des sondes écrites dedans tourneraient autant de fois.
//!
//! Chaque sonde part de texte construit (un cas qui rougit si l'outil retombe dans son
//! défaut : un `#[cfg(test)] mod x;` masquait tout jusqu'à la `{` suivante), puis le test
//! des **items réels** range chaque `#[cfg(test)]` de `crates/*/src` dans une forme
//! connue : aucun ne reste « autre ».

#[path = "lexique/mod.rs"]
mod lexique;

use lexique::sql::{
    colonnes_du_set, ecritures_du_texte, est_ecriture, premier_mot_cle,
    retirer_commentaires_de_bloc, tables_nommees,
};
use lexique::{
    FormeItem, blocs_de_test, code_de_production, code_sans_chaines, decouper, item_de_test,
    racine_crates, sources,
};

/// La source dont les items `#[cfg(test)]` sont remplacés par des espaces (masque, comme
/// pour les gardes lexicales).
fn sans_tests(source: &str) -> String {
    let (_, masque) = decouper(source);
    let blocs = blocs_de_test(&masque);
    let mut m = masque.into_bytes();
    for (de, a) in blocs {
        for x in m.iter_mut().take(a + 1).skip(de) {
            if *x != b'\n' {
                *x = b' ';
            }
        }
    }
    String::from_utf8(m).unwrap()
}

/// Le code de production reste lu, l'item de test disparaît.
fn controle(source: &str, retire: &str, reste: &str) {
    let lu = sans_tests(source);
    assert!(
        !lu.contains(retire),
        "« {retire} » devait être retiré : {lu}"
    );
    assert!(lu.contains(reste), "« {reste} » devait rester lu : {lu}");
}

#[test]
fn un_item_sans_accolades_ne_masque_rien() {
    // Le défaut de #1760 : `mod x;` masquait jusqu'à la `{` suivante.
    controle(
        "#[cfg(test)]\nmod essai;\npub mod prod;\nfn code() { PROD_A(1); }\n",
        "mod essai",
        "PROD_A(1)",
    );
    controle(
        "#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;\nfn code() { PROD_B(1); }\n",
        "x_tests",
        "PROD_B(1)",
    );
    controle(
        "#[cfg(test)]\npub(crate) mod synthetique;\nfn code() { PROD_C(1); }\n",
        "synthetique",
        "PROD_C(1)",
    );
    controle(
        "#[cfg(test)]\nuse a::{b, c};\nfn code() { PROD_D(1); }\n",
        "use a",
        "PROD_D(1)",
    );
    controle(
        "#[cfg(test)]\nconst X: [u8; 2] = [1, 2];\nfn code() { PROD_E(1); }\n",
        "const X",
        "PROD_E(1)",
    );
    controle(
        "#[cfg(test)]\npub(crate) const P: &[(u32, u32)] = &[\n    (1, 2),\n];\nfn code() { PROD_F(1); }\n",
        "(1, 2)",
        "PROD_F(1)",
    );
}

#[test]
fn un_item_a_accolades_est_retire_entier_et_la_suite_reste_lue() {
    controle(
        "#[cfg(test)]\npub(crate) mod test_helpers {\n    fn t() { TEST_A(1); }\n}\nfn code() { PROD_G(1); }\n",
        "TEST_A(1)",
        "PROD_G(1)",
    );
    controle(
        "#[cfg(test)]\nmod x { fn t() { TEST_B(1); } }\nfn code() { PROD_H(1); }\n",
        "TEST_B(1)",
        "PROD_H(1)",
    );
    controle(
        "#[cfg(test)]\nfn f() -> [u8; 3] { TEST_C(1); [0; 3] }\nfn code() { PROD_I(1); }\n",
        "TEST_C(1)",
        "PROD_I(1)",
    );
    controle(
        "struct S {\n    #[cfg(test)]\n    fn d(&self) { TEST_D(1); }\n    fn p(&self) { PROD_J(1); }\n}\n",
        "TEST_D(1)",
        "PROD_J(1)",
    );
}

#[test]
fn une_chaine_brute_d_octets_est_lue_comme_brute() {
    // `br"\"` : l'antislash final n'échappe rien ; la `{` qui suit n'est pas dans la chaîne.
    let (litteraux, masque) =
        decouper("fn f() { let _ = br\"\\\"; X(1) }\nfn g() { let _ = br#\"}\"#; X(2) }\n");
    assert_eq!(litteraux.len(), 2, "deux littéraux bruts attendus");
    assert!(
        masque.contains("X(1)") && masque.contains("X(2)"),
        "{masque}"
    );
    assert_eq!(
        masque.matches('{').count(),
        masque.matches('}').count(),
        "{masque}"
    );
    // Un identifiant qui finit par `b` n'ouvre pas une chaîne brute.
    let (litteraux, _) = decouper("fn f() { let ab = 1; let _ = ab; let r = 2; }\n");
    assert!(litteraux.is_empty());
}

/// #727 — les commentaires de bloc s'imbriquent, comme en Rust.
#[test]
fn un_commentaire_de_bloc_imbrique_se_ferme_au_bon_endroit() {
    let (_, masque) = decouper("/* a /* b */ DEDANS(1) */ fn f() { DEHORS(1) }\n");
    assert!(!masque.contains("DEDANS"), "{masque}");
    assert!(masque.contains("DEHORS(1)"), "{masque}");
    // Un bloc non fermé court jusqu'à la fin, sans panique.
    let (_, masque) = decouper("fn f() {} /* a /* b */ DEDANS(1)");
    assert!(!masque.contains("DEDANS"), "{masque}");
}

/// #727 — la quote échappée ne ferme pas son propre caractère ; une durée de vie n'en
/// ouvre pas.
#[test]
fn un_caractere_quote_echappee_ne_decale_pas_la_lecture() {
    let (litteraux, masque) = decouper(
        r#"fn f<'a>(x: &'a str) { g(['\'','{','\\','"','\u{7d}']); X(1) } fn h() { "s" }"#,
    );
    assert!(masque.contains("X(1)"), "{masque}");
    assert_eq!(masque.matches('{').count(), 2, "{masque}");
    assert_eq!(masque.matches('}').count(), 2, "{masque}");
    assert_eq!(litteraux.len(), 1, "{masque}");
}

/// #727 — les cas de montage du balayeur commun : ce que chaque garde lit, et ce qu'elle
/// ne lit pas.
#[test]
fn le_code_de_production_est_lu_et_lui_seul() {
    let source = "//! doc CITE(1)\n\
                  fn a() { g(\"/* // \\\" #[cfg(test)]\"); PROD(1); } // CITE(2)\n\
                  /* CITE(3)\n   /* CITE(4) */ CITE(5) */ fn b() { PROD(2); g(r#\"*/ \"/*\"#); }\n\
                  #[cfg(test)] mod t { fn t() { CITE(6); } }\n\
                  fn c() { PROD(3); }\n";
    for lu in [code_de_production(source), code_sans_chaines(source)] {
        assert_eq!(lu.matches("PROD(").count(), 3, "{lu}");
        assert!(!lu.contains("CITE"), "{lu}");
        // Les numéros de ligne sont conservés, sans blanc laissé en fin de ligne.
        assert_eq!(lu.lines().count(), source.lines().count(), "{lu}");
        assert_eq!(lu.lines().position(|l| l.contains("PROD(3)")), Some(5));
        assert!(lu.lines().all(|l| l == l.trim_end()), "{lu}");
    }
    assert!(code_de_production(source).contains("\"/* // \\\" #[cfg(test)]\""));
    assert!(code_sans_chaines(source).lines().all(|l| !l.contains("/*")));
    // Un fichier qui est lui-même un module de test n'a pas de code de production.
    assert_eq!(
        code_de_production("//! doc\n#![cfg(test)]\nfn t() { X(1); }\n").trim(),
        ""
    );
}

/// La tête d'un item de test, sans numéro de ligne : après les attributs et la visibilité, le
/// texte jusqu'au premier `{`, `;`, `=` ou `:` (jusqu'au `(` d'une `fn`), blancs repliés
/// (`mod essai_groupes`, `fn literal_hazards`, `const X`).
fn tete_d_item(masque: &str, depuis: usize) -> String {
    let b = masque.as_bytes();
    let mut i = depuis;
    loop {
        while b.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
            i += 1;
        }
        if masque[i..].starts_with("#[") {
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
        } else {
            break;
        }
    }
    let reste = &masque[i..];
    let reste = match reste.strip_prefix("pub") {
        Some(r) if r.starts_with(|c: char| c.is_whitespace() || c == '(') => {
            let r = r.trim_start();
            match r.strip_prefix('(') {
                Some(x) => x.split_once(')').map_or("", |(_, y)| y),
                None => r,
            }
        }
        _ => reste,
    };
    let fin = reste.find(['{', ';', '=', ':']).unwrap_or(reste.len());
    let mut tete = &reste[..fin];
    if tete.contains("fn ") {
        tete = &tete[..tete.find('(').unwrap_or(tete.len())];
    }
    tete.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Les `#[cfg(test)]` de `crates/*/src` (hors commentaires et chaînes), avec leur tête et leur forme.
fn items_reels() -> Vec<(String, String, FormeItem)> {
    let mut chemins = Vec::new();
    for c in std::fs::read_dir(racine_crates()).unwrap() {
        let c = c.unwrap().path();
        if c.is_dir() && c.join("src").is_dir() {
            sources(&c.join("src"), &mut chemins);
        }
    }
    chemins.sort();
    let mut out = Vec::new();
    for p in chemins {
        let source = std::fs::read_to_string(&p).unwrap();
        let (_, masque) = decouper(&source);
        let rel = p
            .strip_prefix(racine_crates())
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let mut depuis = 0;
        while let Some(n) = masque[depuis..].find("#[cfg(test)]") {
            let pos = depuis + n;
            depuis = pos + "#[cfg(test)]".len();
            let (forme, _) = item_de_test(&masque, depuis)
                .unwrap_or_else(|| panic!("{rel} : item de test sans fin"));
            out.push((rel.clone(), tete_d_item(&masque, depuis), forme));
        }
    }
    out
}

/// Preuve sur les items réels : chaque `#[cfg(test)]` de `crates/*/src` se range dans une
/// forme connue (aucun ne reste « autre »), et les formes qui avaient posé #1760 sont celles
/// que l'on croit.
#[test]
fn chaque_item_de_test_des_sources_se_range_dans_une_forme_connue() {
    let items = items_reels();
    assert!(items.len() > 200, "anti-muet : {} items lus", items.len());
    let inconnus: Vec<String> = items
        .iter()
        .filter(|(_, _, f)| *f == FormeItem::Inconnue)
        .map(|(f, t, _)| format!("{f} : {t}"))
        .collect();
    assert!(
        inconnus.is_empty(),
        "items de test d'une forme inconnue : {inconnus:#?}"
    );
    // L'ensemble clos des items qui ne sont pas un `mod tests { … }` ordinaire, repérés par
    // fichier, tête et forme, **sans numéro de ligne** (une ligne ajoutée plus haut dans un
    // fichier de production ne doit pas rougir ce test). Un item ajouté, retiré ou renommé
    // rougit : on le range alors ici, avec sa forme.
    // Une tranche, non un tableau de taille fixe : la taille n'est plus une copie du compte
    // (revue P2 de la fusion de la v0.26.0 dans la release des Epics 81 à 83).
    let attendus: &[(&str, &str, FormeItem)] = &[
        (
            "kesh-api/src/auth/bootstrap.rs",
            "mod installations_atteintes",
            FormeItem::ModSansCorps,
        ),
        ("kesh-api/src/auth/jwt.rs", "fn decode", FormeItem::Fonction),
        ("kesh-api/src/auth/jwt.rs", "fn encode", FormeItem::Fonction),
        (
            "kesh-api/src/config.rs",
            "mod cookie_secure_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/config.rs",
            "mod mot_de_passe_base_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/config.rs",
            "mod smtp_config_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/config.rs",
            "mod test_helpers",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/pre_upgrade_backup.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-api/src/qr_decode.rs",
            "mod synthetique",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-api/src/routes/bank_imports.rs",
            "mod file_hash_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/bank_imports.rs",
            "mod import_create_error_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/bank_imports.rs",
            "mod legacy_alias_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/bank_statements_manual.rs",
            "mod tests_arrondi_48_11",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/invoice_email.rs",
            "fn code",
            FormeItem::Fonction,
        ),
        (
            "kesh-api/src/routes/invoice_email.rs",
            "fn details",
            FormeItem::Fonction,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod batch_classification_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod candidate_order_tests",
            FormeItem::ModAvecCorps,
        ),
        // Story 108-1 : les aides communes des tests du constructeur `DATABASE_ERROR`
        // (`pub(crate)`, importées par les tests des autres fichiers de routes).
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod database_error_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod debit_settlement_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod fx_failed_proposal_tests",
            FormeItem::ModAvecCorps,
        ),
        // Story 110-6 : le libellé par défaut d'un rapprochement manuel (#935).
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod libelle_manuel_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod non_credit_settlement_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod period_lock_tests",
            FormeItem::ModAvecCorps,
        ),
        // Story 120-1 : la facture désignée par la référence QR (#2092).
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod rule_mask_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/reconciliation.rs",
            "mod unreject_classification_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/routes/supplier_invoices.rs",
            "mod scan_qr_tests",
            FormeItem::ModAvecCorps,
        ),
        // 111-1 (#825) : la conversion du corps de création en facture fournisseur, avec ses
        // planchers contrôlés en tête de route.
        (
            "kesh-api/src/routes/supplier_invoices.rs",
            "mod to_new_supplier_invoice_tests",
            FormeItem::ModAvecCorps,
        ),
        // #727 : le balayeur commun, chargé par les tests unitaires des deux crates.
        (
            "kesh-api/src/lib.rs",
            "mod lexique",
            FormeItem::ModSansCorps,
        ),
        ("kesh-db/src/lib.rs", "mod lexique", FormeItem::ModSansCorps),
        // #768 : la capture des traces, chargée une seule fois pour les tests unitaires de l'API.
        (
            "kesh-api/src/lib.rs",
            "mod capture_trace",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/bank_imports/manual.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/exchange_rates/parse.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-db/src/post_restore.rs",
            "fn literal_hazards",
            FormeItem::Fonction,
        ),
        (
            "kesh-db/src/post_restore.rs",
            "fn writes_data",
            FormeItem::Fonction,
        ),
        (
            "kesh-db/src/repositories/accounts.rs",
            "mod mirror_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-db/src/repositories/company_invoice_settings.rs",
            "mod designated_changes_tests",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-db/src/repositories/installation_settings.rs",
            "async fn update_session_idle_minutes",
            FormeItem::Fonction,
        ),
        (
            "kesh-db/src/repositories/journal_entries.rs",
            "mod verdict_de_datation",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-payment/src/pain001/mod.rs",
            "mod golden",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-qrbill/src/pdf.rs",
            "fn lignes_adresse",
            FormeItem::Fonction,
        ),
        (
            "kesh-qrbill/src/pdf.rs",
            "mod pagination",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-qrbill/src/texte.rs",
            "const PLAGES_4_1_1",
            FormeItem::ConstOuStatic,
        ),
        (
            "kesh-qrbill/src/texte.rs",
            "fn caracteres_4_1_1",
            FormeItem::Fonction,
        ),
        (
            "kesh-report/src/lib.rs",
            "mod essai_groupes",
            FormeItem::ModSansCorps,
        ),
        // Release des Epics 81, 82, 83 et des gels de l'Epic 88, à la fusion de la v0.26.0 : les
        // modules de test de la TVA et des gels, hors `mod tests { }` ou nommés autrement.
        (
            "kesh-api/src/routes/contrepartie_tva.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-api/src/routes/vat.rs",
            "mod tests_message_requete",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/services/formulaire_tva.rs",
            "mod tests_83_2a",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-api/src/services/vat_xml.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_assistant.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-4 : les tests de l'échéancier, à côté (`vat_calendar_tests.rs`).
        (
            "kesh-core/src/accounting/vat_calendar.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-3a : les tests du bloc des comptes différés, à côté.
        (
            "kesh-core/src/accounting/vat_concordance.rs",
            "mod differes_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_concordance.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-5a : les tests des acomptes, à côté (`vat_instalments_tests.rs`).
        (
            "kesh-core/src/accounting/vat_instalments.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_form.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 86-5a1 : les tests de la méthode simple, fichier à part.
        (
            "kesh-core/src/accounting/vat_form.rs",
            "mod tests_simple",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_lines.rs",
            "mod controles_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_lines.rs",
            "mod plan_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_recoding.rs",
            "mod appariement_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_recoding.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_settings.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story tva4b-1 — les tests de l'écriture de décompte (`#[path]`).
        (
            "kesh-core/src/accounting/vat_settlement.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story tva4b-3 — les tests du paiement d'un décompte et de la
        // référence RF (`#[path]`).
        (
            "kesh-core/src/accounting/vat_payment.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-1a — les tests du mode reçu à la validation (`#[path]`).
        (
            "kesh-core/src/accounting/vat_received.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-2a — les tests du calcul du transfert (`#[path]`).
        (
            "kesh-core/src/accounting/vat_transfert.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/types/creditor_reference.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-db/src/repositories/journal_entries.rs",
            "mod conversion_des_gels",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-report/src/csv.rs",
            "mod tests_formulaire_tva",
            FormeItem::ModAvecCorps,
        ),
        (
            "kesh-report/src/lib.rs",
            "mod vat_form_fixture",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-report/src/pdf/vat_form.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Epic 84, unis par la fusion de la v0.26.0 : les tests du service des dépôts (84-3a),
        // de la concordance annuelle (84-5), du modèle des décomptes (84-1) et des taux figés
        // (84-2).
        (
            "kesh-api/src/services/depots_tva.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_annual.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 86-1a : les tests des règles des activités et des taux nets, dans
        // `vat_activities_tests.rs`.
        (
            "kesh-core/src/accounting/vat_activities.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 86-3 : les tests du calcul des parts, dans `vat_activity_shares_tests.rs`.
        (
            "kesh-core/src/accounting/vat_activity_shares.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 85-3 : les tests du pied, dans `pied_tests.rs`.
        (
            "kesh-core/src/accounting/pied.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 85-4a : les tests des documents de vente codés, à part.
        (
            "kesh-core/src/accounting/vat_lines_documents.rs",
            "mod refus_vente_tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_lines_documents.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        // Story 87-3a : les tests de la transition convenu ↔ reçu, à côté.
        (
            "kesh-core/src/accounting/vat_mode_transition.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/accounting/vat_returns.rs",
            "mod tests",
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-db/src/repositories/vat_rates.rs",
            "mod taux_figes",
            FormeItem::ModAvecCorps,
        ),
    ];
    // Les `mod tests { … }` ordinaires sont hors du tableau : ce test tient la forme des autres
    // items, non la présence de tests dans un fichier.
    let mut vus: Vec<String> = items
        .iter()
        .filter(|(_, t, f)| !(t == "mod tests" && *f == FormeItem::ModAvecCorps))
        .map(|(f, t, forme)| format!("{f} | {t} | {forme:?}"))
        .collect();
    vus.sort();
    let mut voulus: Vec<String> = attendus
        .iter()
        .map(|(f, t, forme)| format!("{f} | {t} | {forme:?}"))
        .collect();
    voulus.sort();
    assert_eq!(
        vus, voulus,
        "ensemble clos des items de test hors `mod tests {{ }}`"
    );
    assert!(
        items
            .iter()
            .any(|(f, _, forme)| f == "kesh-qrbill/src/pdf.rs" && *forme == FormeItem::Fonction),
        "kesh-qrbill/src/pdf.rs : `fn lignes_adresse` sous #[cfg(test)]"
    );
}

// ---------------------------------------------------------------------------
// Le classeur SQL (`lexique/sql.rs`)
// ---------------------------------------------------------------------------

#[test]
fn premier_mot_et_ecriture() {
    assert_eq!(
        premier_mot_cle("  insert ignore into t values (1)"),
        "INSERT"
    );
    for e in [
        "INSERT INTO t VALUES (1)",
        "insert low_priority into t values (1)",
        "REPLACE t (a) VALUES (1)",
        "UPDATE t SET a = 1",
        "DELETE QUICK FROM t",
        "TRUNCATE TABLE t",
        "LOAD DATA INFILE 'x' INTO TABLE t",
        "WITH c AS (SELECT 1) UPDATE t SET a = 1",
        "WITH c AS (SELECT 1), d AS (SELECT 2) DELETE FROM t",
    ] {
        assert!(est_ecriture(e), "{e}");
    }
    for l in [
        "SELECT 1",
        "WITH pieces AS (SELECT 1) SELECT * FROM pieces",
        "CREATE TABLE t (a INT, FOREIGN KEY (a) REFERENCES u(id) ON DELETE RESTRICT)",
        "CREATE TABLE t (d DATETIME ON UPDATE CURRENT_TIMESTAMP(3))",
        "CALL p()",
        "last_insert_id invalide après INSERT companies",
    ] {
        assert!(!est_ecriture(l), "{l}");
    }
}

#[test]
fn tables() {
    let cas: &[(&str, &[&str])] = &[
        ("INSERT INTO prompts_x (a, b) VALUES (?, ?)", &["prompts_x"]),
        ("INSERT prompts_x (a) VALUES (1)", &["prompts_x"]),
        (
            "INSERT LOW_PRIORITY INTO `prompts_x` VALUES (1)",
            &["prompts_x"],
        ),
        ("REPLACE INTO kesh.versions_x SELECT 1", &["versions_x"]),
        (
            "UPDATE prompts_x p JOIN versions_x v ON v.prompt_id = p.id SET v.body = ?",
            &["prompts_x", "versions_x"],
        ),
        ("UPDATE users t SET t.company_id = ?", &["users"]),
        (
            "DELETE v FROM versions_x v WHERE v.id = 1",
            &["v", "versions_x"],
        ),
        ("TRUNCATE TABLE {table}", &["{table}"]),
        ("UPDATE a, b AS bb SET a.x = 1", &["a", "b"]),
        (
            "UPDATE journal_entry_lines jel JOIN journal_entries je ON je.id = jel.entry_id SET jel.k = 1",
            &["journal_entry_lines", "journal_entries"],
        ),
    ];
    for (sql, attendu) in cas {
        assert_eq!(tables_nommees(sql), *attendu, "{sql}");
    }
}

#[test]
fn set() {
    assert_eq!(
        colonnes_du_set(
            "UPDATE cles_x SET revoked_at = NOW(3), version = version + 1 WHERE id = ?"
        ),
        Some(vec!["revoked_at".into(), "version".into()])
    );
    assert_eq!(
        colonnes_du_set("UPDATE users t SET t.company_id = ? WHERE t.company_id = ?"),
        Some(vec!["company_id".into()])
    );
    assert_eq!(
        colonnes_du_set("UPDATE x SET a = COALESCE(b, c), d = 1"),
        Some(vec!["a".into(), "d".into()])
    );
    assert_eq!(colonnes_du_set("INSERT INTO t VALUES (1)"), None);
}

#[test]
fn ecritures_d_un_texte() {
    const T: [&str; 2] = ["lots_x", "comptes_x"];
    for (sql, attendu) in [
        ("INSERT lots_x (a) VALUES (1)", &[("INSERT", "lots_x")][..]),
        (
            "DELETE l FROM lots_x l WHERE l.id = 1",
            &[("DELETE", "lots_x")],
        ),
        (
            "UPDATE autres_x a JOIN lots_x l ON l.id = a.id SET l.k = 1",
            &[("UPDATE", "lots_x")],
        ),
        ("TRUNCATE TABLE `lots_x`", &[("TRUNCATE", "lots_x")]),
        (
            "prose, puis update low_priority COMPTES_X set a = 1",
            &[("UPDATE", "comptes_x")],
        ),
        ("SELECT a FROM lots_x FOR UPDATE", &[]),
        ("INSERT INTO autres_x SELECT a FROM lots_x", &[]),
        ("INSERT INTO lots_x_archive VALUES (1)", &[]),
    ] {
        assert_eq!(ecritures_du_texte(sql, &T), attendu, "{sql}");
    }
}

#[test]
fn blocs() {
    assert_eq!(retirer_commentaires_de_bloc("a /* b; */ c"), "a   c");
    assert_eq!(retirer_commentaires_de_bloc("a /* b"), "a  ");
    assert_eq!(retirer_commentaires_de_bloc("abc"), "abc");
}
