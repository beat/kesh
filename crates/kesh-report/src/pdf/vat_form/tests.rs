//! Tests du PDF du formulaire de décompte (Story 83-2a, AC-4) : texte relu par
//! l'extracteur du dépôt ([`crate::texte_pdf`]), libellés de test à jetons
//! uniques.

use std::collections::BTreeMap;

use kesh_core::accounting::vat_chiffres::{
    CHIFFRE_ACQUISITION_2024, CHIFFRE_VENTE_NORMAL_2018, CHIFFRE_VENTE_NORMAL_2024,
};
use kesh_core::accounting::vat_form::{
    AvertissementFormulaire, CHIFFRE_IMPOT_DU, CHIFFRE_OPTION, CHIFFRES_DU_FORMULAIRE,
    CodeAvertissementFormulaire, FormulaireTva,
};
use kesh_vat::tax::{Rounding, merge_acquisitions, round};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::texte_pdf::{lignes, poses};
use crate::vat_form_fixture::{d, formulaire_a_montants_uniques, par_taux};

/// Des libellés de test à jetons uniques (aucun n'est un préfixe d'un autre
/// relu par les assertions).
fn labels(form: &FormulaireTva) -> VatFormPdfLabels {
    let mut boxes: BTreeMap<u16, String> = form
        .figures
        .iter()
        .map(|f| (f.chiffre, format!("LIBC{}", f.chiffre)))
        .collect();
    boxes.insert(CHIFFRE_TOTAL_IMPOT_DU, "LIBTOTDU".into());
    boxes.insert(CHIFFRE_TOTAL_IMPOT_PREALABLE, "LIBTOTPREAL".into());
    VatFormPdfLabels {
        title: "TITREFORM".into(),
        period_name: "NOMPERIODE".into(),
        uid: "LIBUID".into(),
        established_on: "LIBETABLI".into(),
        provisional: "MENTIONPROVISOIRE".into(),
        warnings_count: "COMPTEAVERT".into(),
        not_fileable: "NONDEPOSABLE".into(),
        section_turnover: "SECTIONI".into(),
        section_tax: "SECTIONII".into(),
        section_other: "SECTIONIII".into(),
        column_box: "COLCHIFFRE".into(),
        column_rate: "COLTAUX".into(),
        column_base: "COLBASE".into(),
        column_tax: "COLIMPOT".into(),
        column_amount: "COLMONTANT".into(),
        boxes,
        supplies: (0..form.supplies_per_rate.len())
            .map(|i| format!("LIBVENTE{i}"))
            .collect(),
        acquisitions: (0..form.acquisitions.len())
            .map(|i| format!("LIBACQ{i}"))
            .collect(),
        acquisition_total: "TOTALACQ".into(),
        acquisition_mixed_rates: "TAUXREUNIS".into(),
        payable_rounded: "SOLDEARRONDI".into(),
        warnings: CodeAvertissementFormulaire::ALL
            .iter()
            .map(|c| (*c, format!("TITRE{}", c.as_str())))
            .collect(),
    }
}

fn entete() -> VatFormPdfEntete {
    VatFormPdfEntete {
        vat_number: Some("CHE-109.322.551".into()),
        established_on: d(2025, 7, 10),
    }
}

fn rendre(form: &FormulaireTva) -> Vec<u8> {
    let ctx = PdfContext::fr_ch_default("Societe Test");
    render_vat_form_pdf(form, &ctx, &entete(), &labels(form)).expect("rendu")
}

/// Deux ventes au chiffre normal de 2024 à deux taux (changement de taux) et
/// une au chiffre ancien (diminution d'une vente ancienne, Q-1-8).
fn ventes() -> Vec<kesh_core::accounting::vat_form::LigneParTaux> {
    vec![
        par_taux(CHIFFRE_VENTE_NORMAL_2024, dec!(8.10), dec!(1000), dec!(81)),
        par_taux(CHIFFRE_VENTE_NORMAL_2024, dec!(7.70), dec!(100), dec!(7.70)),
        par_taux(
            CHIFFRE_VENTE_NORMAL_2018,
            dec!(7.70),
            dec!(-10),
            dec!(-0.77),
        ),
    ]
}

/// Deux acquisitions au même chiffre, à deux taux.
fn acquisitions_deux_taux() -> Vec<kesh_core::accounting::vat_form::LigneParTaux> {
    vec![
        par_taux(CHIFFRE_ACQUISITION_2024, dec!(8.10), dec!(100), dec!(8.10)),
        par_taux(CHIFFRE_ACQUISITION_2024, dec!(2.60), dec!(100), dec!(2.60)),
    ]
}

fn contient(lignes: &[String], texte: &str) -> bool {
    lignes.iter().any(|l| l.contains(texte))
}

#[test]
fn signature_et_chaque_chiffre_avec_son_libelle_et_son_montant() {
    let form = formulaire_a_montants_uniques(ventes(), acquisitions_deux_taux());
    let pdf = rendre(&form);
    assert!(pdf.starts_with(b"%PDF-1."));
    let l = lignes(&pdf);
    assert!(!form.figures.is_empty());
    for f in &form.figures {
        let attendu = format!(
            "{} LIBC{} {}",
            f.chiffre,
            f.chiffre,
            format_swiss_amount(f.amount)
        );
        // 500 et 510 : un seul des deux s'imprime (celui qui n'est pas nul ; 500
        // ici, les deux étant non nuls dans cette fixture).
        if f.chiffre == kesh_core::accounting::vat_form::CHIFFRE_AVOIR {
            assert!(!contient(&l, &attendu), "510 sans 500 nul : {l:?}");
            continue;
        }
        assert!(contient(&l, &attendu), "{attendu} absent : {l:?}");
    }
    for texte in [
        "TITREFORM",
        "NOMPERIODE",
        "LIBUID : CHE-109.322.551",
        "LIBETABLI : 10.07.2025",
        "SECTIONI",
        "SECTIONII",
        "SECTIONIII",
        "LIBTOTDU",
        "LIBTOTPREAL",
    ] {
        assert!(contient(&l, texte), "{texte} absent : {l:?}");
    }
    // Les deux taux du même chiffre de vente, et le chiffre ancien.
    assert!(contient(
        &l,
        &format!("{CHIFFRE_VENTE_NORMAL_2024} LIBVENTE0 8.10 % 1'000.00 81.00")
    ));
    assert!(contient(
        &l,
        &format!("{CHIFFRE_VENTE_NORMAL_2024} LIBVENTE1 7.70 % 100.00 7.70")
    ));
    assert!(contient(
        &l,
        &format!("{CHIFFRE_VENTE_NORMAL_2018} LIBVENTE2 7.70 % -10.00 -0.77")
    ));
    // Les sections dans l'ordre : I, II, III.
    let rang = |t: &str| l.iter().position(|x| x.contains(t)).unwrap();
    assert!(rang("SECTIONI") < rang("SECTIONII") && rang("SECTIONII") < rang("SECTIONIII"));
}

#[test]
fn numero_tva_omis_sans_inscription() {
    let form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let ctx = PdfContext::fr_ch_default("Societe Test");
    let mut e = entete();
    e.vat_number = None;
    let pdf = render_vat_form_pdf(&form, &ctx, &e, &labels(&form)).unwrap();
    let l = lignes(&pdf);
    assert!(!contient(&l, "LIBUID"), "{l:?}");
    assert!(contient(&l, "LIBETABLI"));
}

#[test]
fn provisoire_si_et_seulement_si_la_periode_l_est() {
    let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
    assert!(!contient(&lignes(&rendre(&form)), "MENTIONPROVISOIRE"));
    form.period.provisional = true;
    assert!(contient(&lignes(&rendre(&form)), "MENTIONPROVISOIRE"));
}

#[test]
fn le_bloc_des_avertissements_si_et_seulement_s_il_y_en_a() {
    let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let l = lignes(&rendre(&form));
    assert!(!contient(&l, "COMPTEAVERT") && !contient(&l, "NONDEPOSABLE"));

    // Un avertissement non bloquant nommant une ligne : le bloc, sans la mention.
    form.warnings = vec![AvertissementFormulaire::de_ligne(
        CodeAvertissementFormulaire::DeclaredBaseIgnored,
        4,
    )];
    let l = lignes(&rendre(&form));
    assert!(contient(&l, "COMPTEAVERT"));
    assert!(
        contient(&l, "TITREVAT_FORM_DECLARED_BASE_IGNORED 1"),
        "{l:?}"
    );
    assert!(!contient(&l, "NONDEPOSABLE"));

    // Deux avertissements bloquants d'un même code, sans `lineId` : compte 2
    // (avertissements, non lignes), et la mention du dépôt.
    form.warnings.push(AvertissementFormulaire::nouveau(
        CodeAvertissementFormulaire::BoxUnresolved,
    ));
    form.warnings.push(AvertissementFormulaire::nouveau(
        CodeAvertissementFormulaire::BoxUnresolved,
    ));
    let l = lignes(&rendre(&form));
    assert!(contient(&l, "TITREVAT_FORM_BOX_UNRESOLVED 2"), "{l:?}");
    assert!(contient(&l, "NONDEPOSABLE"));
    // L'ordre des codes est celui de `ALL`.
    let rang = |t: &str| l.iter().position(|x| x.contains(t)).unwrap();
    assert!(rang("TITREVAT_FORM_DECLARED_BASE_IGNORED") < rang("TITREVAT_FORM_BOX_UNRESOLVED"));
}

/// La ligne unique d'un chiffre d'acquisition à deux taux est celle de
/// `merge_acquisitions` : taux le plus élevé, base ≠ somme des bases, impôt =
/// `merged_tax` arrondi au centime.
#[test]
fn la_ligne_unique_d_acquisition_est_celle_de_la_crate() {
    let acq = acquisitions_deux_taux();
    let form = formulaire_a_montants_uniques(ventes(), acq.clone());
    let l = lignes(&rendre(&form));
    let attendu = merge_acquisitions(&[
        kesh_vat::RatedTurnover {
            tax_rate: kesh_vat::TaxRate::from_hundredths(810).unwrap(),
            turnover: kesh_vat::Amount::from_cents(10_000),
        },
        kesh_vat::RatedTurnover {
            tax_rate: kesh_vat::TaxRate::from_hundredths(260).unwrap(),
            turnover: kesh_vat::Amount::from_cents(10_000),
        },
    ])
    .unwrap()
    .unwrap();
    let impot = round(attendu.merged_tax, Rounding::Cent).unwrap();
    let base = Decimal::new(attendu.line.turnover.cents(), 2);
    assert_ne!(base, dec!(200), "la base n'est pas la somme des bases");
    let texte = format!(
        "{CHIFFRE_ACQUISITION_2024} TOTALACQ 8.10 % {} {}",
        format_swiss_amount(base),
        format_swiss_amount(Decimal::new(impot.cents(), 2))
    );
    assert!(contient(&l, &texte), "{texte} absent : {l:?}");
    assert!(contient(&l, "TAUXREUNIS"));
    // La fonction pure rend la même ligne.
    assert_eq!(acquisition_fusionnee(&acq), Some(attendu));
    // Les lignes par taux restent.
    assert!(contient(&l, "LIBACQ0") && contient(&l, "LIBACQ1"));
}

#[test]
fn pas_de_ligne_unique_pour_un_seul_taux() {
    let acq = vec![par_taux(
        CHIFFRE_ACQUISITION_2024,
        dec!(8.10),
        dec!(100),
        dec!(8.10),
    )];
    let l = lignes(&rendre(&formulaire_a_montants_uniques(ventes(), acq)));
    assert!(contient(&l, "LIBACQ0"));
    assert!(
        !contient(&l, "TOTALACQ") && !contient(&l, "TAUXREUNIS"),
        "{l:?}"
    );
}

/// Une base qui n'est pas au centime omet la ligne unique et sa mention ; les
/// lignes par taux restent.
#[test]
fn pas_de_ligne_unique_si_une_base_n_est_pas_au_centime() {
    let mut acq = acquisitions_deux_taux();
    acq[1].base = dec!(100.005);
    assert_eq!(acquisition_fusionnee(&acq), None);
    let l = lignes(&rendre(&formulaire_a_montants_uniques(ventes(), acq)));
    assert!(contient(&l, "LIBACQ0") && contient(&l, "LIBACQ1"));
    assert!(
        !contient(&l, "TOTALACQ") && !contient(&l, "TAUXREUNIS"),
        "{l:?}"
    );
}

#[test]
fn la_conversion_de_la_ligne_fusionnee_est_exacte() {
    let m = acquisition_fusionnee(&acquisitions_deux_taux()).unwrap();
    let e = ligne_fusionnee_en_decimal(&m).unwrap();
    assert_eq!(e.rate, dec!(8.10));
    assert_eq!(Decimal::new(m.line.turnover.cents(), 2), e.base);
    assert!(m.merged_tax.is_exact());
    assert_eq!(
        e.tax * dec!(100),
        e.base * e.rate,
        "impôt exact = base × taux"
    );
}

/// Un libellé de 200 caractères passe à la ligne ; le montant reste dans sa
/// colonne (même abscisse qu'avec un libellé court) et s'aligne sur la dernière
/// ligne du libellé.
#[test]
fn un_libelle_long_passe_a_la_ligne_sans_deplacer_le_montant() {
    let form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let montant = format_swiss_amount(form.chiffre(CHIFFRE_OPTION).unwrap());
    let abscisse = |labels: &VatFormPdfLabels| {
        let pdf = render_vat_form_pdf(
            &form,
            &PdfContext::fr_ch_default("Societe Test"),
            &entete(),
            labels,
        )
        .unwrap();
        let p = poses(&pdf);
        let m = p
            .iter()
            .find(|x| x.texte == montant)
            .expect("montant")
            .clone();
        (m, p)
    };
    let court = labels(&form);
    let (m_court, _) = abscisse(&court);
    let mut long = labels(&form);
    let mot = "Libelle ";
    long.boxes
        .insert(CHIFFRE_OPTION, mot.repeat(25).trim().to_string());
    assert!(long.boxes[&CHIFFRE_OPTION].chars().count() >= 199);
    let (m_long, p) = abscisse(&long);
    assert!(
        (m_court.x_pt - m_long.x_pt).abs() < 0.01,
        "abscisse du montant"
    );
    let morceaux: Vec<_> = p
        .iter()
        .filter(|x| x.texte.starts_with("Libelle"))
        .collect();
    assert!(
        morceaux.len() >= 2,
        "le libellé passe à la ligne : {morceaux:?}"
    );
    let dernier = morceaux.last().unwrap();
    assert!(
        (dernier.y_pt - m_long.y_pt).abs() < 0.01,
        "montant sur la dernière ligne"
    );
    // Aucune ligne du libellé ne déborde sur la colonne du montant.
    for m in &morceaux {
        let fin = m.x_pt + largeur_mm(&m.texte, FONT_SIZE_PT, false) * 72.0 / 25.4;
        assert!(fin < m_long.x_pt, "{m:?} déborde");
    }
}

#[test]
fn couper_en_lignes_coupe_dans_le_mot_en_dernier_recours() {
    assert!(couper_en_lignes("", 50.0, false).is_empty());
    assert_eq!(couper_en_lignes("deux mots", 100.0, false), ["deux mots"]);
    let long = "x".repeat(200);
    let l = couper_en_lignes(&long, 20.0, false);
    assert!(l.len() > 1);
    assert_eq!(l.concat(), long);
    assert!(l.iter().all(|s| largeur_mm(s, FONT_SIZE_PT, false) <= 20.0));
    // Colonne plus étroite qu'un caractère : un caractère par ligne, sans boucle.
    assert_eq!(couper_en_lignes("ab", 0.1, false), ["a", "b"]);
}

/// Un formulaire tout à zéro s'imprime avec ses zéros (aucun message « vide ») :
/// il porte 200 et 500.
#[test]
fn un_formulaire_tout_a_zero_s_imprime() {
    let mut form = formulaire_a_montants_uniques(Vec::new(), Vec::new());
    for f in &mut form.figures {
        f.amount = Decimal::ZERO;
    }
    let pdf = rendre(&form);
    assert!(pdf.len() > 500);
    let l = lignes(&pdf);
    assert!(
        contient(
            &l,
            &format!(
                "{} LIBC{} 0.00",
                CHIFFRES_DU_FORMULAIRE[0], CHIFFRES_DU_FORMULAIRE[0]
            )
        ),
        "{l:?}"
    );
    assert!(
        contient(
            &l,
            &format!("{CHIFFRE_IMPOT_DU} LIBC{CHIFFRE_IMPOT_DU} 0.00")
        ),
        "{l:?}"
    );
}

/// L'avoir s'imprime au lieu du montant à payer quand celui-ci est nul ; le
/// solde arrondi suit si demandé.
#[test]
fn l_avoir_et_le_solde_arrondi() {
    use kesh_core::accounting::vat_form::CHIFFRE_AVOIR;
    let mut form = formulaire_a_montants_uniques(Vec::new(), Vec::new());
    for f in &mut form.figures {
        if f.chiffre == CHIFFRE_IMPOT_DU {
            f.amount = Decimal::ZERO;
        }
    }
    form.round_payable_to_5ct = true;
    form.totals.payable_rounded = dec!(-510.05);
    let l = lignes(&rendre(&form));
    assert!(
        contient(&l, &format!("{CHIFFRE_AVOIR} LIBC{CHIFFRE_AVOIR} 510.07")),
        "{l:?}"
    );
    assert!(!contient(&l, &format!("{CHIFFRE_IMPOT_DU} LIBC")), "{l:?}");
    assert!(contient(&l, "SOLDEARRONDI 510.05"), "{l:?}");
}
