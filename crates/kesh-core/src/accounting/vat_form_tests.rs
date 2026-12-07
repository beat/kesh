//! Tests du formulaire de TVA (Story 83-1a) : tests purs par critère, garde des
//! numéros des chiffres datés, et propriétés sur le générateur déterministe
//! (`vat_form_generateur`). Fixtures fictives ; codes construits par genre,
//! chiffre, catégorie et juridiction, jamais par nom.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_form_generateur::{
    CATEGORIE_MAISON, CODE_ABSENT, JEUX_DES_PROPRIETES, code_de_fixture, historique_suisse,
    juridiction_etrangere, ligne_de_fixture, reglage_effectif, taux_des_lignes, tirer_entree,
};
use crate::accounting::vat_settings::{StatutTva, couverture, plage_dans, statut_a_la_date};

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn ins(du: NaiveDate, au: Option<NaiveDate>) -> Inscription {
    Inscription { id: None, du, au }
}

fn toujours() -> Vec<Inscription> {
    vec![ins(d(2010, 1, 1), None)]
}

fn pc(du: NaiveDate, au: NaiveDate) -> PeriodeCalendaire {
    PeriodeCalendaire { numero: 1, du, au }
}

/// L'année 2024 entière (une seule période).
fn an_2024() -> PeriodeCalendaire {
    pc(d(2024, 1, 1), d(2024, 12, 31))
}

fn c(id: i64, kind: VatCodeKind, fb: Option<u16>, cat: Option<&str>) -> CodeDuFormulaire {
    code_de_fixture(id, kind, fb, cat, Juridiction::CH)
}

fn base(
    id: i64,
    entry: i64,
    date: NaiveDate,
    code: i64,
    debit: Decimal,
    credit: Decimal,
) -> LigneCodeeLue {
    ligne_de_fixture(id, entry, date, code, VatLineRole::Base, 1, debit, credit)
}

fn tax(
    id: i64,
    entry: i64,
    date: NaiveDate,
    code: i64,
    debit: Decimal,
    credit: Decimal,
    role: AccountRole,
) -> LigneCodeeLue {
    let mut l = ligne_de_fixture(id, entry, date, code, VatLineRole::Tax, 1, debit, credit);
    l.account_role = Some(role);
    l
}

fn avec_base_declaree(mut l: LigneCodeeLue, b: Decimal) -> LigneCodeeLue {
    l.vat_base_amount = Some(b);
    l
}

fn entree(
    periode: PeriodeCalendaire,
    codes: Vec<CodeDuFormulaire>,
    lignes: Vec<LigneCodeeLue>,
) -> EntreeFormulaire {
    let codes: HashMap<i64, CodeDuFormulaire> = codes.into_iter().map(|c| (c.id, c)).collect();
    let taux = taux_des_lignes(&lignes, &codes);
    EntreeFormulaire {
        reglage: reglage_effectif(periode.du.year()),
        periode,
        inscriptions: toujours(),
        lignes,
        codes,
        taux,
        historique_des_taux: historique_suisse(),
        aujourd_hui: d(2030, 1, 1),
    }
}

fn calcul(
    periode: PeriodeCalendaire,
    codes: Vec<CodeDuFormulaire>,
    lignes: Vec<LigneCodeeLue>,
) -> FormulaireTva {
    calculer_formulaire(&entree(periode, codes, lignes))
}

fn ch(f: &FormulaireTva, b: u16) -> Decimal {
    f.chiffre(b).unwrap_or_else(|| panic!("chiffre {b} absent"))
}

/// Les lignes par taux d'un chiffre : `(taux, base, impôt)`.
fn par_taux(v: &[LigneParTaux], b: u16) -> Vec<(Decimal, Decimal, Decimal)> {
    v.iter()
        .filter(|l| l.chiffre == b)
        .map(|l| (l.rate, l.base, l.tax))
        .collect()
}

fn avert(f: &FormulaireTva, code: CodeAvertissementFormulaire) -> Vec<&AvertissementFormulaire> {
    f.warnings.iter().filter(|w| w.code == code).collect()
}

fn ligne(f: &FormulaireTva, id: i64) -> &LigneDuFormulaire {
    f.lines
        .iter()
        .find(|l| l.line_id == id)
        .unwrap_or_else(|| panic!("ligne {id} absente"))
}

/// Les chiffres fixes non nuls de `figures`.
fn non_nuls(f: &FormulaireTva) -> BTreeMap<u16, Decimal> {
    f.figures
        .iter()
        .filter(|x| !x.amount.is_zero())
        .map(|x| (x.chiffre, x.amount))
        .collect()
}

use crate::accounting::vat_codes::VatCodeKind::{Acquisition, Correction, Outside, Purchase, Sale};
use chrono::Datelike;

// ---------------------------------------------------------------------------
// AC-1 — périodes et bornes assujetties
// ---------------------------------------------------------------------------

#[test]
fn periodes_des_quatre_periodicites_sans_trou_ni_chevauchement() {
    for year in [2023, 2024] {
        for (p, n) in [
            (VatPeriodicity::Monthly, 12),
            (VatPeriodicity::Quarterly, 4),
            (VatPeriodicity::HalfYearly, 2),
            (VatPeriodicity::Yearly, 1),
        ] {
            let v = periodes_de_l_annee(year, p);
            assert_eq!(v.len(), n, "{year} {p}");
            assert_eq!(v[0].du, d(year, 1, 1));
            assert_eq!(v[n - 1].au, d(year, 12, 31));
            for (i, x) in v.iter().enumerate() {
                assert_eq!(x.numero, i as u32 + 1);
                assert!(x.du <= x.au);
            }
            for w in v.windows(2) {
                assert_eq!(w[0].au.succ_opt().unwrap(), w[1].du, "{year} {p}");
            }
        }
    }
    let t = periodes_de_l_annee(2024, VatPeriodicity::Quarterly);
    let bornes: Vec<_> = t.iter().map(|x| (x.du, x.au)).collect();
    assert_eq!(
        bornes,
        vec![
            (d(2024, 1, 1), d(2024, 3, 31)),
            (d(2024, 4, 1), d(2024, 6, 30)),
            (d(2024, 7, 1), d(2024, 9, 30)),
            (d(2024, 10, 1), d(2024, 12, 31)),
        ]
    );
    let s = periodes_de_l_annee(2024, VatPeriodicity::HalfYearly);
    assert_eq!(s[0].au, d(2024, 6, 30));
    // Bissextile : février a 29 jours en 2024, 28 en 2023.
    assert_eq!(
        periodes_de_l_annee(2024, VatPeriodicity::Monthly)[1].au,
        d(2024, 2, 29)
    );
    assert_eq!(
        periodes_de_l_annee(2023, VatPeriodicity::Monthly)[1].au,
        d(2023, 2, 28)
    );
}

#[test]
fn periode_par_numero() {
    assert_eq!(periode(2024, VatPeriodicity::Quarterly, 0), None);
    assert_eq!(periode(2024, VatPeriodicity::Quarterly, 5), None);
    assert_eq!(periode(2024, VatPeriodicity::Yearly, 2), None);
    assert_eq!(
        periode(2024, VatPeriodicity::Quarterly, 2),
        Some(pc_n(2, d(2024, 4, 1), d(2024, 6, 30)))
    );
    assert_eq!(
        periode(2024, VatPeriodicity::Monthly, 12),
        Some(pc_n(12, d(2024, 12, 1), d(2024, 12, 31)))
    );
}

fn pc_n(numero: u32, du: NaiveDate, au: NaiveDate) -> PeriodeCalendaire {
    PeriodeCalendaire { numero, du, au }
}

#[test]
fn bornes_assujetties_des_inscriptions() {
    let t2 = periode(2024, VatPeriodicity::Quarterly, 2).unwrap();
    let t3 = periode(2024, VatPeriodicity::Quarterly, 3).unwrap();
    assert_eq!(
        bornes_assujetties(&t2, &[ins(d(2024, 4, 15), None)]),
        Some((d(2024, 4, 15), d(2024, 6, 30)))
    );
    assert_eq!(
        bornes_assujetties(&t3, &[ins(d(2020, 1, 1), Some(d(2024, 8, 31)))]),
        Some((d(2024, 7, 1), d(2024, 8, 31)))
    );
    // Deux inscriptions jointives : la période entière.
    assert_eq!(
        bornes_assujetties(
            &t3,
            &[
                ins(d(2020, 1, 1), Some(d(2024, 8, 10))),
                ins(d(2024, 8, 11), None)
            ]
        ),
        Some((d(2024, 7, 1), d(2024, 9, 30)))
    );
    // Un trou intérieur : premier et dernier jour couverts, trou compris.
    assert_eq!(
        bornes_assujetties(
            &t3,
            &[
                ins(d(2024, 7, 10), Some(d(2024, 7, 20))),
                ins(d(2024, 8, 1), Some(d(2024, 9, 5)))
            ]
        ),
        Some((d(2024, 7, 10), d(2024, 9, 5)))
    );
    assert_eq!(bornes_assujetties(&t3, &[]), None);
    assert_eq!(bornes_assujetties(&t3, &[ins(d(2024, 10, 1), None)]), None);
}

#[test]
fn plage_dans_une_periode_et_couverture_inchangee() {
    let i = ins(d(2024, 4, 15), Some(d(2024, 8, 31)));
    assert_eq!(
        plage_dans(&i, d(2024, 4, 1), d(2024, 6, 30)),
        Some((d(2024, 4, 15), d(2024, 6, 30)))
    );
    assert_eq!(plage_dans(&i, d(2024, 10, 1), d(2024, 12, 31)), None);
    assert_eq!(couverture(&[i], 2024).as_str(), "partial");
}

// ---------------------------------------------------------------------------
// AC-2 — motifs d'indisponibilité
// ---------------------------------------------------------------------------

#[test]
fn motifs_dans_les_deux_sens() {
    let attendus = [
        "year_not_set",
        "not_registered",
        "method_not_served",
        "consideration_not_served",
    ];
    assert_eq!(MotifFormulaireIndisponible::ALL.len(), attendus.len());
    for (m, s) in MotifFormulaireIndisponible::ALL.iter().zip(attendus) {
        assert_eq!(m.as_str(), s);
        assert_eq!(s.parse::<MotifFormulaireIndisponible>(), Ok(*m));
    }
    assert!("not_served".parse::<MotifFormulaireIndisponible>().is_err());
    for m in [
        MotifNonAssujetti::AnneeNonReglee,
        MotifNonAssujetti::HorsInscription,
    ] {
        assert_eq!(MotifFormulaireIndisponible::from(m).as_str(), m.as_str());
    }
}

#[test]
fn motif_d_indisponibilite_dans_l_ordre() {
    let t2 = periode(2024, VatPeriodicity::Quarterly, 2).unwrap();
    let r = reglage_effectif(2024);
    let insc = toujours();
    assert_eq!(motif_d_indisponibilite(&r, &t2, &insc), None);
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let r2 = ReglageAnnee {
            method: m,
            ..r.clone()
        };
        assert_eq!(
            motif_d_indisponibilite(&r2, &t2, &insc),
            Some(MotifFormulaireIndisponible::MethodNotServed)
        );
        // TDFN et non inscrit : la méthode d'abord.
        assert_eq!(
            motif_d_indisponibilite(&r2, &t2, &[]),
            Some(MotifFormulaireIndisponible::MethodNotServed)
        );
    }
    let recu = ReglageAnnee {
        consideration: VatConsideration::Received,
        ..r.clone()
    };
    assert_eq!(
        motif_d_indisponibilite(&recu, &t2, &insc),
        Some(MotifFormulaireIndisponible::ConsiderationNotServed)
    );
    assert_eq!(
        motif_d_indisponibilite(&recu, &t2, &[]),
        Some(MotifFormulaireIndisponible::ConsiderationNotServed)
    );
    assert_eq!(
        motif_d_indisponibilite(&r, &t2, &[]),
        Some(MotifFormulaireIndisponible::NotRegistered)
    );
    // Une inscription couvrant un seul jour : servi.
    assert_eq!(
        motif_d_indisponibilite(&r, &t2, &[ins(d(2024, 6, 30), None)]),
        None
    );
    // Couverture partielle : servi.
    assert_eq!(
        motif_d_indisponibilite(&r, &t2, &[ins(d(2020, 1, 1), Some(d(2024, 5, 3)))]),
        None
    );
}

// ---------------------------------------------------------------------------
// AC-3 — juridiction suisse seulement
// ---------------------------------------------------------------------------

#[test]
fn lignes_etrangeres_ignorees_avec_avertissement() {
    let de = juridiction_etrangere();
    let codes = vec![
        c(1, Sale, None, Some("normal")),
        code_de_fixture(2, Sale, None, Some("normal"), de),
        code_de_fixture(3, Purchase, Some(400), Some("normal"), de),
    ];
    let jour = d(2024, 5, 2);
    let suisses = vec![
        base(1, 1, jour, 1, dec!(0), dec!(1000)),
        tax(2, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
    ];
    let mut avec = suisses.clone();
    avec.push(base(3, 2, jour, 2, dec!(0), dec!(500)));
    avec.push(tax(
        4,
        2,
        jour,
        2,
        dec!(0),
        dec!(95),
        AccountRole::ForeignVatPayable,
    ));
    avec.push(tax(
        5,
        3,
        jour,
        3,
        dec!(19),
        dec!(0),
        AccountRole::ForeignVatRecoverable,
    ));
    let seul = calcul(an_2024(), codes.clone(), suisses);
    let mixte = calcul(an_2024(), codes, avec);
    assert_eq!(seul.figures, mixte.figures);
    assert_eq!(seul.supplies_per_rate, mixte.supplies_per_rate);
    assert_eq!(seul.totals, mixte.totals);
    let w = avert(&mixte, CodeAvertissementFormulaire::ForeignLineIgnored);
    let ids: BTreeSet<i64> = w.iter().map(|w| w.line_id.unwrap()).collect();
    assert_eq!(ids, BTreeSet::from([3, 4, 5]));
    assert!(w.iter().all(|w| !w.blocking));
    assert!(mixte.lines.iter().all(|l| l.line_id <= 2));
    assert!(!mixte.a_un_avertissement_bloquant());
}

#[test]
fn code_absent_de_l_entree_averti_et_liste() {
    let codes = vec![c(1, Sale, None, Some("normal"))];
    let l = base(1, 1, d(2024, 5, 2), CODE_ABSENT, dec!(0), dec!(1000));
    let f = calcul(an_2024(), codes, vec![l]);
    assert!(non_nuls(&f).is_empty());
    let w = avert(&f, CodeAvertissementFormulaire::BoxUnresolved);
    assert_eq!(w.len(), 1);
    assert_eq!(w[0].line_id, Some(1));
    assert!(w[0].blocking);
    let x = ligne(&f, 1);
    assert_eq!(x.vat_code, "");
    assert!(x.contributions.is_empty());
}

// ---------------------------------------------------------------------------
// AC-4 — bases et impôts sommés séparément
// ---------------------------------------------------------------------------

#[test]
fn groupe_une_base_deux_lignes_de_tva() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![c(1, Sale, None, Some("normal"))],
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(1000)),
            tax(2, 1, jour, 1, dec!(0), dec!(50), AccountRole::VatPayable),
            tax(3, 1, jour, 1, dec!(0), dec!(31), AccountRole::VatPayable),
        ],
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(1000), dec!(81))]
    );
    assert_eq!(ch(&f, 200), dec!(1000));
    assert_eq!(f.totals.tax_due, dec!(81));
}

#[test]
fn groupe_deux_bases_une_ligne_de_tva() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![c(1, Sale, None, Some("normal"))],
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(600)),
            base(2, 1, jour, 1, dec!(0), dec!(400)),
            tax(3, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
        ],
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(1000), dec!(81))]
    );
    assert_eq!(ch(&f, 200), dec!(1000));
}

#[test]
fn base_declaree_d_une_ligne_de_tva_sans_base() {
    let jour = d(2024, 5, 2);
    let codes = vec![
        c(1, Sale, None, Some("normal")),
        c(2, Acquisition, None, Some("normal")),
    ];
    let f = calcul(
        an_2024(),
        codes,
        vec![
            avec_base_declaree(
                tax(1, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
                dec!(1000),
            ),
            // Avoir : TVA au débit, base déclarée signée −.
            avec_base_declaree(
                tax(2, 2, jour, 1, dec!(8.1), dec!(0), AccountRole::VatPayable),
                dec!(100),
            ),
            avec_base_declaree(
                tax(3, 3, jour, 2, dec!(0), dec!(16.2), AccountRole::VatPayable),
                dec!(200),
            ),
        ],
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(900), dec!(72.9))]
    );
    assert_eq!(ch(&f, 200), dec!(1000));
    assert_eq!(ch(&f, 235), dec!(100));
    assert_eq!(
        par_taux(&f.acquisitions, 383),
        vec![(dec!(8.1), dec!(200), dec!(16.2))]
    );
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
}

#[test]
fn base_declaree_ignoree_si_le_groupe_porte_une_base() {
    let jour = d(2024, 5, 2);
    let codes = vec![
        c(1, Sale, None, Some("normal")),
        c(2, Acquisition, None, Some("normal")),
    ];
    let f = calcul(
        an_2024(),
        codes,
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(1000)),
            avec_base_declaree(
                tax(2, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
                dec!(1000),
            ),
            // Acquisition : charge codée au débit, TVA due à base déclarée.
            base(3, 2, jour, 2, dec!(500), dec!(0)),
            avec_base_declaree(
                tax(4, 2, jour, 2, dec!(0), dec!(40.5), AccountRole::VatPayable),
                dec!(500),
            ),
        ],
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(1000), dec!(81))]
    );
    assert_eq!(
        par_taux(&f.acquisitions, 383),
        vec![(dec!(8.1), dec!(500), dec!(40.5))]
    );
    let w = avert(&f, CodeAvertissementFormulaire::DeclaredBaseIgnored);
    let ids: BTreeSet<i64> = w.iter().map(|w| w.line_id.unwrap()).collect();
    assert_eq!(ids, BTreeSet::from([2, 4]));
    assert!(w.iter().all(|w| !w.blocking));
}

#[test]
fn acquisition_deux_lignes_de_tva_de_sens_opposes() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![c(1, Acquisition, None, Some("normal"))],
        vec![
            avec_base_declaree(
                tax(1, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
                dec!(1000),
            ),
            avec_base_declaree(
                tax(
                    2,
                    1,
                    jour,
                    1,
                    dec!(81),
                    dec!(0),
                    AccountRole::VatRecoverable,
                ),
                dec!(1000),
            ),
        ],
    );
    assert_eq!(
        par_taux(&f.acquisitions, 383),
        vec![(dec!(8.1), dec!(1000), dec!(81))]
    );
    assert_eq!(ch(&f, CHIFFRE_PREALABLE_DES_ACQUISITIONS), dec!(81));
    assert_eq!(f.totals.tax_due, dec!(81));
    assert_eq!(f.totals.input_tax, dec!(81));
    assert_eq!(f.totals.payable, dec!(0));
    assert_eq!(f.totals.acquisition_base, dec!(1000));
    assert_eq!(f.totals.acquisition_tax, dec!(81));
}

/// Story 83-4a (AC-11) — le côté impôt préalable d'une acquisition va au chiffre
/// de déduction de son code (400 ou 405) ; un code antérieur sans chiffre, ou à
/// chiffre hors règle (383), retombe au 400 ; la dette reste au 38x de la date,
/// jamais « non résolue », et aucune contribution d'impôt préalable n'est au 383.
#[test]
fn acquisition_au_chiffre_de_deduction_du_code() {
    let jour = d(2024, 5, 2);
    let lignes = || {
        vec![
            avec_base_declaree(
                tax(1, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
                dec!(1000),
            ),
            avec_base_declaree(
                tax(
                    2,
                    1,
                    jour,
                    1,
                    dec!(81),
                    dec!(0),
                    AccountRole::VatRecoverable,
                ),
                dec!(1000),
            ),
        ]
    };
    for (fb, prealable_attendu) in [
        (
            Some(CHIFFRE_PREALABLE_INVESTISSEMENTS),
            CHIFFRE_PREALABLE_INVESTISSEMENTS,
        ),
        (Some(CHIFFRE_PREALABLE_CHARGES), CHIFFRE_PREALABLE_CHARGES),
        (None, CHIFFRE_PREALABLE_DES_ACQUISITIONS),
        (Some(383), CHIFFRE_PREALABLE_DES_ACQUISITIONS),
    ] {
        let f = calcul(
            an_2024(),
            vec![c(1, Acquisition, fb, Some("normal"))],
            lignes(),
        );
        assert!(f.warnings.is_empty(), "{fb:?} : {:?}", f.warnings);
        assert_eq!(
            par_taux(&f.acquisitions, 383),
            vec![(dec!(8.1), dec!(1000), dec!(81))],
            "{fb:?}"
        );
        assert_eq!(ch(&f, prealable_attendu), dec!(81), "{fb:?}");
        let autre = if prealable_attendu == CHIFFRE_PREALABLE_CHARGES {
            CHIFFRE_PREALABLE_INVESTISSEMENTS
        } else {
            CHIFFRE_PREALABLE_CHARGES
        };
        assert_eq!(ch(&f, autre), dec!(0), "{fb:?}");
        assert_eq!(
            ligne(&f, 2).contributions,
            vec![Contribution {
                chiffre: prealable_attendu,
                rate: None,
                part: PartContribution::Tax,
                amount: dec!(81),
            }],
            "{fb:?}"
        );
        assert_eq!(f.totals.input_tax, dec!(81));
        assert_eq!(f.totals.tax_due, dec!(81));
    }
}

#[test]
fn lignes_differees_jamais_comptees() {
    let jour = d(2024, 5, 2);
    let codes = vec![c(1, Sale, None, Some("normal"))];
    let mut b = base(1, 1, jour, 1, dec!(0), dec!(1000));
    b.vat_role = VatLineRole::BaseDeferred;
    let mut t = tax(
        2,
        1,
        jour,
        1,
        dec!(0),
        dec!(81),
        AccountRole::VatPayableDeferred,
    );
    t.vat_role = VatLineRole::TaxDeferred;
    let f = calcul(an_2024(), codes, vec![b, t]);
    assert!(non_nuls(&f).is_empty());
    assert!(f.lines.is_empty());
    assert!(f.warnings.is_empty());
}

// ---------------------------------------------------------------------------
// AC-5 — chiffres datés, taux à la date
// ---------------------------------------------------------------------------

#[test]
fn deux_versions_du_formulaire_dans_une_periode() {
    let codes = vec![c(1, Sale, None, Some("normal"))];
    let f = calcul(
        pc(d(2023, 12, 1), d(2024, 1, 31)),
        codes,
        vec![
            base(1, 1, d(2023, 12, 31), 1, dec!(0), dec!(1000)),
            tax(
                2,
                1,
                d(2023, 12, 31),
                1,
                dec!(0),
                dec!(77),
                AccountRole::VatPayable,
            ),
            base(3, 2, d(2024, 1, 1), 1, dec!(0), dec!(1000)),
            tax(
                4,
                2,
                d(2024, 1, 1),
                1,
                dec!(0),
                dec!(81),
                AccountRole::VatPayable,
            ),
        ],
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 302),
        vec![(dec!(7.7), dec!(1000), dec!(77))]
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(1000), dec!(81))]
    );
    assert_eq!(ch(&f, 299), dec!(2000));
}

#[test]
fn deux_taux_d_une_categorie_dans_la_periode() {
    let codes = vec![c(1, Sale, None, Some("normal"))];
    let mut e = entree(
        an_2024(),
        codes,
        vec![
            base(1, 1, d(2024, 2, 1), 1, dec!(0), dec!(100)),
            base(2, 2, d(2024, 8, 1), 1, dec!(0), dec!(200)),
        ],
    );
    e.taux
        .insert(("normal".into(), d(2024, 8, 1)), Some(dec!(8.5)));
    let f = calculer_formulaire(&e);
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![
            (dec!(8.5), dec!(200), dec!(0)),
            (dec!(8.1), dec!(100), dec!(0))
        ]
    );
}

#[test]
fn chiffre_non_resolu_compte_nulle_part() {
    let codes = vec![
        c(1, Sale, Some(235), Some(CATEGORIE_MAISON)),
        c(2, Sale, Some(205), Some("normal")),
        c(3, Sale, None, None),
        c(4, Sale, None, Some(CATEGORIE_MAISON)),
    ];
    let mut e = entree(
        pc(d(2017, 12, 1), d(2024, 12, 31)),
        codes,
        vec![
            base(1, 1, d(2024, 5, 2), 1, dec!(100), dec!(0)),
            base(2, 2, d(2017, 12, 31), 2, dec!(0), dec!(500)),
            base(3, 3, d(2024, 5, 2), 3, dec!(0), dec!(10)),
            tax(
                4,
                4,
                d(2024, 5, 2),
                4,
                dec!(0),
                dec!(10),
                AccountRole::VatPayable,
            ),
        ],
    );
    e.taux
        .insert((CATEGORIE_MAISON.into(), d(2024, 5, 2)), Some(dec!(5)));
    e.taux
        .insert(("normal".into(), d(2017, 12, 31)), Some(dec!(8)));
    let f = calculer_formulaire(&e);
    assert!(non_nuls(&f).is_empty(), "{:?}", non_nuls(&f));
    assert!(f.supplies_per_rate.is_empty());
    let ids: BTreeSet<i64> = avert(&f, CodeAvertissementFormulaire::BoxUnresolved)
        .iter()
        .map(|w| w.line_id.unwrap())
        .collect();
    assert_eq!(ids, BTreeSet::from([1, 2, 3, 4]));
    assert!(f.lines.iter().all(|l| l.contributions.is_empty()));
}

/// C-1a-18 : une ligne hors de la période calendaire n'est ni comptée, ni
/// listée, ni avertie (la lecture porte sur la période ; le garde est ici le
/// seul filet si la requête dérive).
#[test]
fn ligne_hors_de_la_periode_ignoree_sans_avertissement() {
    let nov = pc(d(2024, 11, 1), d(2024, 11, 30));
    let codes = vec![
        c(1, Sale, Some(220), None),
        c(2, Sale, None, Some("normal")),
    ];
    let f = calcul(
        nov,
        codes,
        vec![
            // La veille et le lendemain de la période.
            base(1, 1, d(2024, 10, 31), 1, dec!(0), dec!(500)),
            base(2, 2, d(2024, 12, 1), 1, dec!(0), dec!(700)),
            // Une ligne de TVA d'un code imposable compterait au 3xx si elle
            // était dans la période : elle est hors période, donc ignorée.
            tax(
                3,
                3,
                d(2024, 10, 31),
                2,
                dec!(0),
                dec!(8.1),
                AccountRole::VatPayable,
            ),
        ],
    );
    assert!(f.lines.is_empty(), "{:?}", f.lines);
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
    assert!(non_nuls(&f).is_empty(), "{:?}", non_nuls(&f));
    assert!(f.supplies_per_rate.is_empty());
}

/// C-1a-20 : une vente, un achat ou une correction dont le chiffre n'est pas de
/// son genre, un code hors champ sans 900/910 ne comptent nulle part et portent
/// l'avertissement bloquant (aucune contribution). Story 83-4a (AC-11) : une
/// acquisition à chiffre posé n'est plus « non résolue » (son chiffre est celui de
/// sa déduction : `acquisition_au_chiffre_de_deduction_du_code`) ; le cas 1 est
/// désormais une vente à chiffre d'achat.
#[test]
fn chiffre_fixe_etranger_au_genre_non_resolu() {
    let codes = vec![
        c(1, Sale, Some(400), None),
        c(2, Purchase, Some(410), None),
        c(3, Correction, Some(400), None),
        c(4, Outside, None, None),
        c(5, Purchase, None, None),
        c(6, Correction, Some(900), None),
    ];
    let f = calcul(
        an_2024(),
        codes,
        vec![
            base(1, 1, d(2024, 5, 2), 1, dec!(100), dec!(0)),
            tax(
                2,
                2,
                d(2024, 5, 2),
                2,
                dec!(8.1),
                dec!(0),
                AccountRole::VatRecoverable,
            ),
            tax(
                3,
                3,
                d(2024, 5, 2),
                3,
                dec!(8.1),
                dec!(0),
                AccountRole::VatRecoverable,
            ),
            base(4, 4, d(2024, 5, 2), 4, dec!(0), dec!(100)),
            tax(
                5,
                5,
                d(2024, 5, 2),
                5,
                dec!(8.1),
                dec!(0),
                AccountRole::VatRecoverable,
            ),
            tax(
                6,
                6,
                d(2024, 5, 2),
                6,
                dec!(8.1),
                dec!(0),
                AccountRole::VatRecoverable,
            ),
        ],
    );
    assert!(non_nuls(&f).is_empty(), "{:?}", non_nuls(&f));
    assert!(f.supplies_per_rate.is_empty() && f.acquisitions.is_empty());
    assert!(f.lines.iter().all(|l| l.contributions.is_empty()));
    let ids: BTreeSet<i64> = avert(&f, CodeAvertissementFormulaire::BoxUnresolved)
        .iter()
        .map(|w| w.line_id.unwrap())
        .collect();
    assert_eq!(ids, BTreeSet::from([1, 2, 3, 4, 5, 6]));
    assert_eq!(f.warnings.len(), 6, "{:?}", f.warnings);
    assert_eq!(f.totals.tax_due, Decimal::ZERO);
    assert_eq!(f.totals.input_tax, Decimal::ZERO);
}

/// Limite connue de Q-1-8 (C-1a-14) : sur une base minuscule, la tolérance d'un
/// centime ne départage pas l'ancien taux du taux du jour ; le taux de la date
/// l'emporte (effet de quelques centimes). Une diminution de 10 CHF au taux
/// réduit, TVA 0,25, est lue à 2,6 % (313) et non à 2,5 % (312).
#[test]
fn diminution_a_petite_base_le_taux_du_jour_l_emporte() {
    let jour = d(2024, 3, 1);
    let f = calcul(
        an_2024(),
        vec![c(1, Sale, None, Some("reduced"))],
        vec![
            base(1, 1, jour, 1, dec!(10), dec!(0)),
            tax(2, 1, jour, 1, dec!(0.25), dec!(0), AccountRole::VatPayable),
        ],
    );
    assert!(par_taux(&f.supplies_per_rate, 312).is_empty());
    assert_eq!(
        par_taux(&f.supplies_per_rate, 313),
        vec![(dec!(2.6), dec!(-10), dec!(-0.25))]
    );
}

#[test]
fn taux_absent_a_la_date() {
    let codes = vec![
        c(1, Sale, None, Some("normal")),
        c(2, Acquisition, None, Some("reduced")),
    ];
    let jour = d(2024, 5, 2);
    let mut e = entree(
        an_2024(),
        codes,
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(1000)),
            base(2, 2, jour, 2, dec!(300), dec!(0)),
        ],
    );
    e.taux.insert(("normal".into(), jour), None);
    e.taux.remove(&("reduced".to_string(), jour));
    let f = calculer_formulaire(&e);
    assert!(non_nuls(&f).is_empty());
    let w = avert(&f, CodeAvertissementFormulaire::RateMissingAtDate);
    assert_eq!(w.len(), 2);
    assert_eq!(w[0].category.as_deref(), Some("normal"));
    assert_eq!(w[0].date, Some(jour));
    assert!(w.iter().all(|w| w.blocking));
}

#[test]
fn achat_d_une_categorie_sans_taux_compte() {
    let jour = d(2024, 5, 2);
    let mut e = entree(
        an_2024(),
        vec![c(1, Purchase, Some(400), Some(CATEGORIE_MAISON))],
        vec![tax(
            1,
            1,
            jour,
            1,
            dec!(8),
            dec!(0),
            AccountRole::VatRecoverable,
        )],
    );
    e.taux.clear();
    let f = calculer_formulaire(&e);
    assert_eq!(ch(&f, 400), dec!(8));
    assert!(f.warnings.is_empty());
}

// ---------------------------------------------------------------------------
// AC-6 — ventes, 235, 205
// ---------------------------------------------------------------------------

#[test]
fn diminutions_au_235() {
    let jour = d(2024, 5, 2);
    let codes = vec![
        c(1, Sale, None, Some("normal")),
        c(2, Sale, Some(220), None),
        c(3, Sale, Some(235), Some("reduced")),
    ];
    let f = calcul(
        an_2024(),
        codes,
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(1000)),
            // Diminution sur un code imposable : au débit.
            base(2, 2, jour, 1, dec!(100), dec!(0)),
            tax(3, 2, jour, 1, dec!(8.1), dec!(0), AccountRole::VatPayable),
            // Exportation, puis sa diminution : nette au 220.
            base(4, 3, jour, 2, dec!(0), dec!(500)),
            base(5, 4, jour, 2, dec!(50), dec!(0)),
            // Code de diminution.
            base(6, 5, jour, 3, dec!(40), dec!(0)),
        ],
    );
    assert_eq!(ch(&f, 200), dec!(1450));
    assert_eq!(ch(&f, 220), dec!(450));
    assert_eq!(ch(&f, 235), dec!(140));
    assert_eq!(ch(&f, 289), dec!(590));
    assert_eq!(ch(&f, 299), dec!(860));
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(900), dec!(-8.1))]
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 313),
        vec![(dec!(2.6), dec!(-40), dec!(0))]
    );
    let bases: Decimal = f.supplies_per_rate.iter().map(|l| l.base).sum();
    assert_eq!(ch(&f, 299), bases);
}

/// Décision Q-1-3 : une remise sur une exportation porte le code de la vente
/// diminuée, au débit ; elle réduit le 200 et le 220, jamais le 235.
#[test]
fn remise_sur_une_exportation_reduit_200_et_220_jamais_235() {
    let codes = vec![c(1, Sale, Some(220), None)];
    let f = calcul(
        an_2024(),
        codes,
        vec![
            base(1, 1, d(2024, 2, 1), 1, dec!(0), dec!(1000)),
            base(2, 2, d(2024, 5, 1), 1, dec!(100), dec!(0)),
        ],
    );
    assert_eq!(
        non_nuls(&f),
        BTreeMap::from([(200, dec!(900)), (220, dec!(900)), (289, dec!(900))])
    );
    assert_eq!(ch(&f, 235), dec!(0));
    assert_eq!(ch(&f, 299), dec!(0));
}

/// Décision Q-1-8 : la diminution, en 2024, d'une vente de 2023 compte au
/// chiffre et au taux anciens (302 à 7,7 %), que le formulaire de 2024 porte
/// encore — code imposable, code de diminution et groupe à base déclarée.
#[test]
fn diminution_d_une_vente_ancienne_au_chiffre_et_au_taux_anciens() {
    let jour = d(2024, 3, 1);
    let codes = vec![
        c(1, Sale, None, Some("normal")),
        c(2, Sale, Some(235), Some("normal")),
    ];
    let f = calcul(
        an_2024(),
        codes,
        vec![
            base(1, 1, jour, 1, dec!(1000), dec!(0)),
            tax(2, 1, jour, 1, dec!(77), dec!(0), AccountRole::VatPayable),
            base(3, 2, jour, 2, dec!(500), dec!(0)),
            tax(4, 2, jour, 2, dec!(38.5), dec!(0), AccountRole::VatPayable),
            avec_base_declaree(
                tax(5, 3, jour, 1, dec!(15.4), dec!(0), AccountRole::VatPayable),
                dec!(200),
            ),
        ],
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 302),
        vec![(dec!(7.7), dec!(-1700), dec!(-130.9))]
    );
    assert!(par_taux(&f.supplies_per_rate, 303).is_empty());
    assert_eq!(ch(&f, 235), dec!(1700));
    assert_eq!(ch(&f, 299), dec!(-1700));
    assert_eq!(f.totals.tax_due, dec!(-130.9));
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
}

/// Q-1-8 : sans TVA, à la TVA du taux de la date, hors de la tolérance, au
/// crédit (une vente, non une diminution) ou sans historique, la ligne garde le
/// chiffre et le taux de la date.
#[test]
fn diminution_au_chiffre_de_la_date_sinon() {
    let jour = d(2024, 3, 1);
    let codes = vec![c(1, Sale, None, Some("normal"))];
    let lignes = vec![
        // TVA au taux de la date.
        base(1, 1, jour, 1, dec!(1000), dec!(0)),
        tax(2, 1, jour, 1, dec!(81), dec!(0), AccountRole::VatPayable),
        // Sans TVA.
        base(3, 2, jour, 1, dec!(100), dec!(0)),
        // Hors de la tolérance d'un centime par ligne de base.
        base(4, 3, jour, 1, dec!(1000), dec!(0)),
        tax(5, 3, jour, 1, dec!(76.98), dec!(0), AccountRole::VatPayable),
        // Une vente au crédit, TVA à l'ancien taux : pas une diminution.
        base(6, 4, jour, 1, dec!(0), dec!(1000)),
        tax(7, 4, jour, 1, dec!(0), dec!(77), AccountRole::VatPayable),
    ];
    let f = calcul(an_2024(), codes.clone(), lignes);
    assert!(par_taux(&f.supplies_per_rate, 302).is_empty());
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(-1100), dec!(-80.98))]
    );
    // Dans la tolérance (un centime) : chiffre ancien.
    let f = calcul(
        an_2024(),
        codes.clone(),
        vec![
            base(1, 1, jour, 1, dec!(1000), dec!(0)),
            tax(2, 1, jour, 1, dec!(76.99), dec!(0), AccountRole::VatPayable),
        ],
    );
    assert_eq!(
        par_taux(&f.supplies_per_rate, 302),
        vec![(dec!(7.7), dec!(-1000), dec!(-76.99))]
    );
    // Sans historique des taux : chiffre et taux de la date.
    let mut e = entree(
        an_2024(),
        codes,
        vec![
            base(1, 1, jour, 1, dec!(1000), dec!(0)),
            tax(2, 1, jour, 1, dec!(77), dec!(0), AccountRole::VatPayable),
        ],
    );
    e.historique_des_taux.clear();
    let f = calculer_formulaire(&e);
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(-1000), dec!(-77))]
    );
}

#[test]
fn option_au_205() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![c(1, Sale, Some(205), Some("normal"))],
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(1000)),
            tax(2, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
        ],
    );
    assert_eq!(ch(&f, 200), dec!(1000));
    assert_eq!(ch(&f, 205), dec!(1000));
    assert_eq!(ch(&f, 289), dec!(0));
    assert_eq!(ch(&f, 299), dec!(1000));
    assert_eq!(
        par_taux(&f.supplies_per_rate, 303),
        vec![(dec!(8.1), dec!(1000), dec!(81))]
    );
}

#[test]
fn hors_champ_aux_900_et_910_hors_du_200() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![
            c(1, Outside, Some(900), None),
            c(2, Outside, Some(910), None),
        ],
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(300)),
            base(2, 2, jour, 2, dec!(0), dec!(70)),
        ],
    );
    assert_eq!(
        non_nuls(&f),
        BTreeMap::from([(900, dec!(300)), (910, dec!(70))])
    );
}

// ---------------------------------------------------------------------------
// AC-7 — acquisitions
// ---------------------------------------------------------------------------

#[test]
fn acquisitions_par_taux_non_agregees() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![
            c(1, Acquisition, None, Some("normal")),
            c(2, Acquisition, None, Some("reduced")),
        ],
        vec![
            base(1, 1, jour, 1, dec!(1000), dec!(0)),
            tax(2, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
            base(3, 2, jour, 2, dec!(100), dec!(0)),
            tax(4, 2, jour, 2, dec!(0), dec!(2.6), AccountRole::VatPayable),
        ],
    );
    assert_eq!(
        par_taux(&f.acquisitions, 383),
        vec![
            (dec!(8.1), dec!(1000), dec!(81)),
            (dec!(2.6), dec!(100), dec!(2.6))
        ]
    );
    assert_eq!(f.acquisitions[0].category, "normal");
    assert_eq!(f.totals.acquisition_base, dec!(1100));
    assert_eq!(f.totals.acquisition_tax, dec!(83.6));
    assert!(f.supplies_per_rate.is_empty());
    assert_eq!(ch(&f, 200), dec!(0));
}

// ---------------------------------------------------------------------------
// AC-8 — impôt préalable et corrections
// ---------------------------------------------------------------------------

#[test]
fn prealable_et_corrections_par_genre_et_par_cote() {
    let jour = d(2024, 5, 2);
    let codes = vec![
        c(1, Purchase, Some(400), Some("normal")),
        c(2, Purchase, Some(405), Some("reduced")),
        c(3, Correction, Some(410), Some("normal")),
        c(4, Correction, Some(415), Some("normal")),
        c(5, Correction, Some(420), None),
    ];
    let f = calcul(
        an_2024(),
        codes,
        vec![
            base(1, 1, jour, 1, dec!(1000), dec!(0)),
            avec_base_declaree(
                tax(
                    2,
                    1,
                    jour,
                    1,
                    dec!(81),
                    dec!(0),
                    AccountRole::VatRecoverable,
                ),
                dec!(999),
            ),
            // Avoir fournisseur : TVA au crédit.
            tax(
                3,
                2,
                jour,
                1,
                dec!(0),
                dec!(8.1),
                AccountRole::VatRecoverable,
            ),
            tax(
                4,
                3,
                jour,
                2,
                dec!(26),
                dec!(0),
                AccountRole::VatRecoverable,
            ),
            tax(
                5,
                4,
                jour,
                3,
                dec!(10),
                dec!(0),
                AccountRole::VatRecoverable,
            ),
            base(6, 5, jour, 4, dec!(0), dec!(100)),
            tax(7, 5, jour, 4, dec!(0), dec!(7), AccountRole::VatRecoverable),
            tax(8, 6, jour, 5, dec!(0), dec!(3), AccountRole::VatRecoverable),
        ],
    );
    assert_eq!(
        non_nuls(&f),
        BTreeMap::from([
            (400, dec!(72.9)),
            (405, dec!(26)),
            (410, dec!(10)),
            (415, dec!(7)),
            (420, dec!(3)),
            (510, dec!(98.9)),
        ])
    );
    assert_eq!(f.totals.input_tax, dec!(98.9));
    assert!(ligne(&f, 1).contributions.is_empty());
    assert!(ligne(&f, 6).contributions.is_empty());
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
}

// ---------------------------------------------------------------------------
// AC-9 — inventaire des non-résolus, codes d'avertissement
// ---------------------------------------------------------------------------

#[test]
fn codes_d_avertissement_dans_les_deux_sens_et_bloquants() {
    let attendus = [
        (VAT_FORM_FOREIGN_LINE_IGNORED, false),
        (VAT_FORM_DECLARED_BASE_IGNORED, false),
        (VAT_FORM_BOX_UNRESOLVED, true),
        (VAT_RATE_MISSING_AT_DATE, true),
        (VAT_TAX_ON_UNTAXED_CODE, true),
        (VAT_FORM_LINE_OUTSIDE_REGISTRATION, true),
    ];
    assert_eq!(CodeAvertissementFormulaire::ALL.len(), attendus.len());
    for (code, (s, bloquant)) in CodeAvertissementFormulaire::ALL.iter().zip(attendus) {
        assert_eq!(code.as_str(), s);
        assert_eq!(s.parse::<CodeAvertissementFormulaire>(), Ok(*code));
        assert_eq!(code.est_bloquant(), bloquant, "{s}");
        assert_eq!(serde_json::to_value(code).unwrap(), serde_json::json!(s));
        assert_eq!(AvertissementFormulaire::nouveau(*code).blocking, bloquant);
    }
    assert!("VAT_FORM_X".parse::<CodeAvertissementFormulaire>().is_err());
}

#[test]
fn vente_220_avec_ligne_de_tva() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![
            c(1, Sale, Some(220), Some("normal")),
            c(2, Outside, Some(900), None),
        ],
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(500)),
            avec_base_declaree(
                tax(2, 1, jour, 1, dec!(0), dec!(40), AccountRole::VatPayable),
                dec!(500),
            ),
            tax(3, 2, jour, 2, dec!(0), dec!(5), AccountRole::VatPayable),
        ],
    );
    assert_eq!(
        non_nuls(&f),
        BTreeMap::from([(200, dec!(500)), (220, dec!(500)), (289, dec!(500))])
    );
    let ids: BTreeSet<i64> = avert(&f, CodeAvertissementFormulaire::TaxOnUntaxedCode)
        .iter()
        .map(|w| w.line_id.unwrap())
        .collect();
    assert_eq!(ids, BTreeSet::from([2, 3]));
    assert!(ligne(&f, 2).contributions.is_empty());
}

// ---------------------------------------------------------------------------
// AC-10 — 500, 510, arrondi, effet sur les totaux
// ---------------------------------------------------------------------------

#[test]
fn arrondis_du_solde() {
    assert_eq!(arrondir_solde(dec!(950.54), true), Ok(dec!(950.50)));
    assert_eq!(arrondir_solde(dec!(-950.51), true), Ok(dec!(-950.55)));
    assert_eq!(arrondir_solde(dec!(950.54), false), Ok(dec!(950.54)));
    assert_eq!(arrondir_solde(dec!(12.3450), false), Ok(dec!(12.35)));
    assert_eq!(arrondir_solde(dec!(12.3449), false), Ok(dec!(12.34)));
    assert_eq!(arrondir_solde(dec!(-12.3450), false), Ok(dec!(-12.35)));
    assert_eq!(arrondir_solde(Decimal::new(1, 13), false), Err(Overflow));
    assert_eq!(arrondir_solde(Decimal::MAX, true), Err(Overflow));
    assert_eq!(arrondir_solde(Decimal::MIN, false), Err(Overflow));
}

#[test]
fn conversions_vers_kesh_vat() {
    assert_eq!(
        decimal_en_exact(dec!(1.25)).map(|x| x.floor_units()),
        Ok(1_250_000_000_000)
    );
    assert_eq!(
        decimal_en_exact(Decimal::new(-5, 12)).map(|x| x.floor_units()),
        Ok(-5)
    );
    assert_eq!(decimal_en_exact(Decimal::new(1, 13)), Err(Overflow));
    assert_eq!(
        centimes_en_decimal(Amount::from_cents(-95055)),
        dec!(-950.55)
    );
    assert_eq!(centimes_en_decimal(Amount::from_cents(7)).scale(), 2);
}

#[test]
fn chiffres_500_et_510() {
    let jour = d(2024, 5, 2);
    let codes = vec![
        c(1, Sale, None, Some("normal")),
        c(2, Purchase, Some(400), Some("normal")),
    ];
    let mut e = entree(
        an_2024(),
        codes.clone(),
        vec![
            tax(
                1,
                1,
                jour,
                1,
                dec!(0),
                dec!(1000.5449),
                AccountRole::VatPayable,
            ),
            tax(
                2,
                2,
                jour,
                2,
                dec!(50),
                dec!(0),
                AccountRole::VatRecoverable,
            ),
        ],
    );
    let f = calculer_formulaire(&e);
    assert_eq!(f.totals.payable, dec!(950.5449));
    assert_eq!(f.totals.payable_rounded, dec!(950.54));
    assert_eq!(ch(&f, 500), dec!(950.5449));
    assert_eq!(ch(&f, 510), dec!(0));
    e.reglage.round_payable_to_5ct = true;
    let f = calculer_formulaire(&e);
    assert_eq!(f.totals.payable_rounded, dec!(950.50));
    assert!(f.round_payable_to_5ct);
    let f = calcul(
        an_2024(),
        codes,
        vec![tax(
            1,
            1,
            jour,
            2,
            dec!(950.51),
            dec!(0),
            AccountRole::VatRecoverable,
        )],
    );
    assert_eq!(ch(&f, 500), dec!(0));
    assert_eq!(ch(&f, 510), dec!(950.51));
    assert_eq!(f.totals.payable, dec!(-950.51));
    assert_eq!(f.totals.payable_rounded, dec!(-950.51));
}

#[test]
fn debordement_de_l_arrondi_sans_panique() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![c(1, Purchase, Some(400), Some("normal"))],
        vec![tax(
            1,
            1,
            jour,
            1,
            Decimal::new(1, 13),
            dec!(0),
            AccountRole::VatRecoverable,
        )],
    );
    assert_eq!(f.totals.payable_rounded, f.totals.payable);
    let w = avert(&f, CodeAvertissementFormulaire::BoxUnresolved);
    assert_eq!(w.len(), 1);
    assert_eq!(w[0].line_id, None);
    assert!(f.a_un_avertissement_bloquant());
}

#[test]
fn effet_de_chaque_chiffre_sur_les_totaux() {
    let c_ = |chiffre, rate, part| Contribution {
        chiffre,
        rate,
        part,
        amount: dec!(10),
    };
    use PartContribution::{Base, Tax};
    let z = Decimal::ZERO;
    assert_eq!(
        effet_sur_les_totaux(&c_(303, Some(dec!(8.1)), Tax)),
        (dec!(10), z)
    );
    assert_eq!(
        effet_sur_les_totaux(&c_(383, Some(dec!(8.1)), Tax)),
        (dec!(10), z)
    );
    assert_eq!(
        effet_sur_les_totaux(&c_(303, Some(dec!(8.1)), Base)),
        (z, z)
    );
    for b in [400, 405, 410] {
        assert_eq!(effet_sur_les_totaux(&c_(b, None, Tax)), (z, dec!(10)));
    }
    for b in [415, 420] {
        assert_eq!(effet_sur_les_totaux(&c_(b, None, Tax)), (z, dec!(-10)));
    }
    for b in [200, 205, 220, 235, 900] {
        assert_eq!(effet_sur_les_totaux(&c_(b, None, Base)), (z, z));
    }
    // Impôt sans taux d'un autre chiffre : jamais construit, sans effet ni panique.
    assert_eq!(effet_sur_les_totaux(&c_(200, None, Tax)), (z, z));
}

// ---------------------------------------------------------------------------
// AC-12 — le détail des lignes
// ---------------------------------------------------------------------------

#[test]
fn detail_des_lignes_dans_l_ordre_recu() {
    let jour = d(2024, 5, 2);
    let mut l1 = base(7, 3, jour, 1, dec!(0), dec!(1000));
    l1.journal = Journal::Banque;
    l1.description = "Encaissement".into();
    l1.account_number = "3200".into();
    let l2 = tax(5, 3, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable);
    let f = calcul(
        an_2024(),
        vec![c(1, Sale, None, Some("normal"))],
        vec![l1, l2],
    );
    let ids: Vec<i64> = f.lines.iter().map(|l| l.line_id).collect();
    assert_eq!(ids, vec![7, 5]);
    let x = &f.lines[0];
    assert_eq!(x.journal, Journal::Banque);
    assert_eq!(x.description, "Encaissement");
    assert_eq!(x.account_number, "3200");
    assert_eq!(x.vat_code, "F1");
    assert_eq!(x.entry_id, 3);
    assert_eq!(x.declared_base, None);
    assert!(x.contributions.contains(&Contribution {
        chiffre: 200,
        rate: None,
        part: PartContribution::Base,
        amount: dec!(1000)
    }));
}

#[test]
fn le_journal_ne_change_aucun_chiffre() {
    let jour = d(2024, 5, 2);
    let codes = vec![c(1, Sale, None, Some("normal"))];
    let mk = |j: Journal| {
        let mut l = base(1, 1, jour, 1, dec!(0), dec!(1000));
        l.journal = j;
        calcul(an_2024(), codes.clone(), vec![l])
    };
    assert_eq!(mk(Journal::Ventes).figures, mk(Journal::Banque).figures);
}

// ---------------------------------------------------------------------------
// AC-13 — les jours inscrits
// ---------------------------------------------------------------------------

#[test]
fn lignes_hors_des_jours_inscrits() {
    let t2 = periode(2024, VatPeriodicity::Quarterly, 2).unwrap();
    let codes = vec![
        c(1, Sale, Some(220), None),
        c(2, Sale, None, Some("normal")),
    ];
    let mut e = entree(
        t2,
        codes,
        vec![
            base(1, 1, d(2024, 4, 10), 1, dec!(0), dec!(500)),
            tax(
                2,
                2,
                d(2024, 4, 10),
                2,
                dec!(0),
                dec!(8.1),
                AccountRole::VatPayable,
            ),
            base(3, 3, d(2024, 4, 20), 1, dec!(0), dec!(300)),
            // Dans le trou entre deux inscriptions.
            base(4, 4, d(2024, 5, 15), 1, dec!(0), dec!(1000)),
        ],
    );
    e.inscriptions = vec![
        ins(d(2024, 4, 15), Some(d(2024, 5, 10))),
        ins(d(2024, 5, 20), None),
    ];
    let f = calculer_formulaire(&e);
    assert_eq!(
        non_nuls(&f),
        BTreeMap::from([(200, dec!(300)), (220, dec!(300)), (289, dec!(300))])
    );
    for id in [1, 2, 4] {
        assert!(ligne(&f, id).contributions.is_empty(), "{id}");
    }
    let w = avert(&f, CodeAvertissementFormulaire::LineOutsideRegistration);
    assert_eq!(w.len(), 1);
    assert_eq!(w[0].line_id, Some(2));
    assert!(w[0].blocking);
    assert_eq!(f.period.from, Some(d(2024, 4, 15)));
    assert_eq!(f.period.till, Some(d(2024, 6, 30)));
}

#[test]
fn statut_a_la_date_lit_inscription_a_la_date() {
    let insc = vec![ins(d(2024, 4, 15), Some(d(2024, 5, 10)))];
    assert_eq!(inscription_a_la_date(&insc, d(2024, 4, 14)), None);
    assert_eq!(inscription_a_la_date(&insc, d(2024, 4, 15)), Some(&insc[0]));
    assert_eq!(inscription_a_la_date(&insc, d(2024, 5, 10)), Some(&insc[0]));
    assert_eq!(inscription_a_la_date(&insc, d(2024, 5, 11)), None);
    let annees = vec![reglage_effectif(2024)];
    assert!(matches!(
        statut_a_la_date(&insc, &annees, d(2024, 5, 1)),
        StatutTva::Assujetti { .. }
    ));
}

// ---------------------------------------------------------------------------
// AC-14 — structure, provisoire, sérialisation
// ---------------------------------------------------------------------------

#[test]
fn periode_provisoire() {
    let fin = d(2024, 6, 30);
    assert!(est_provisoire(fin, d(2024, 6, 29)));
    assert!(est_provisoire(fin, d(2024, 6, 30)));
    assert!(!est_provisoire(fin, d(2024, 7, 1)));
}

#[test]
fn periode_du_formulaire_et_periode_future() {
    let t3 = periode(2024, VatPeriodicity::Quarterly, 3).unwrap();
    let mut e = entree(t3, vec![], vec![]);
    e.aujourd_hui = d(2024, 5, 1);
    let f = calculer_formulaire(&e);
    assert_eq!(
        f.period,
        PeriodeDuFormulaire {
            year: 2024,
            number: 3,
            periodicity: VatPeriodicity::Quarterly,
            calendar_from: d(2024, 7, 1),
            calendar_till: d(2024, 9, 30),
            from: Some(d(2024, 7, 1)),
            till: Some(d(2024, 9, 30)),
            provisional: true,
        }
    );
    assert!(f.figures.iter().all(|x| x.amount.is_zero()));
    e.aujourd_hui = d(2024, 10, 1);
    assert!(!calculer_formulaire(&e).period.provisional);
    // Radiation au 31 août : provisoire jugé sur la borne assujettie.
    e.inscriptions = vec![ins(d(2020, 1, 1), Some(d(2024, 8, 31)))];
    e.aujourd_hui = d(2024, 9, 15);
    let f = calculer_formulaire(&e);
    assert_eq!(f.period.till, Some(d(2024, 8, 31)));
    assert!(!f.period.provisional);
}

#[test]
fn figures_dans_l_ordre_fixe() {
    let f = calcul(an_2024(), vec![], vec![]);
    let ordre: Vec<u16> = f.figures.iter().map(|x| x.chiffre).collect();
    assert_eq!(ordre, CHIFFRES_DU_FORMULAIRE.to_vec());
    assert_eq!(
        CHIFFRES_DU_FORMULAIRE,
        [
            200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 400, 405, 410, 415, 420, 500, 510,
            900, 910
        ]
    );
}

#[test]
fn serialisation_du_formulaire() {
    let jour = d(2024, 5, 2);
    let f = calcul(
        an_2024(),
        vec![
            c(1, Sale, None, Some("normal")),
            c(2, Acquisition, None, Some("normal")),
        ],
        vec![
            base(1, 1, jour, 1, dec!(0), dec!(1000)),
            tax(2, 1, jour, 1, dec!(0), dec!(81), AccountRole::VatPayable),
            avec_base_declaree(
                tax(3, 2, jour, 2, dec!(0), dec!(8.1), AccountRole::VatPayable),
                dec!(100),
            ),
            base(4, 3, jour, 9_998, dec!(0), dec!(1)),
        ],
    );
    let v = serde_json::to_value(&f).unwrap();
    let p = &v["period"];
    for k in [
        "year",
        "number",
        "periodicity",
        "calendarFrom",
        "calendarTill",
        "from",
        "till",
        "provisional",
    ] {
        assert!(p.get(k).is_some(), "period.{k}");
    }
    assert_eq!(p.as_object().unwrap().len(), 8);
    assert_eq!(p["periodicity"], "quarterly");
    assert_eq!(p["calendarFrom"], "2024-01-01");
    assert_eq!(v["method"], "effective");
    assert_eq!(v["consideration"], "agreed");
    assert_eq!(v["roundPayableTo5ct"], false);
    assert_eq!(v["figures"][0]["box"], 200);
    assert_eq!(v["figures"][0]["amount"], "1000");
    assert_eq!(v["suppliesPerRate"][0]["box"], 303);
    assert_eq!(v["suppliesPerRate"][0]["rate"], "8.1");
    assert_eq!(v["suppliesPerRate"][0]["category"], "normal");
    assert_eq!(v["acquisitions"][0]["box"], 383);
    for k in [
        "taxDue",
        "inputTax",
        "payable",
        "payableRounded",
        "acquisitionBase",
        "acquisitionTax",
    ] {
        assert!(v["totals"][k].is_string(), "totals.{k}");
    }
    let l = &v["lines"][1];
    assert_eq!(l["vatRole"], "tax");
    assert_eq!(l["journal"], "OD");
    assert_eq!(l["declaredBase"], serde_json::Value::Null);
    assert_eq!(l["contributions"][0]["part"], "tax");
    assert_eq!(l["contributions"][0]["box"], 303);
    assert_eq!(v["lines"][2]["declaredBase"], "100");
    let w = &v["warnings"][0];
    assert_eq!(w["code"], VAT_FORM_BOX_UNRESOLVED);
    assert_eq!(w["lineId"], 4);
    assert_eq!(w["blocking"], true);
    for k in ["box", "expected", "found", "category", "date"] {
        assert!(w.get(k).is_none(), "warnings.{k} présent");
    }
}

/// La valeur d'un littéral entier de `jeton` : chiffres et `_`, suffixe de type
/// facultatif (`383u16`, `3_83`, `0x…` exclu). `None` si le jeton n'en est pas un.
fn valeur_litterale(jeton: &str) -> Option<u64> {
    let fin = jeton
        .find(|c: char| !(c.is_ascii_digit() || c == '_'))
        .unwrap_or(jeton.len());
    let (nombre, suffixe) = jeton.split_at(fin);
    let suffixe_admis = suffixe.is_empty()
        || [
            "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "usize", "isize",
            "f32", "f64",
        ]
        .contains(&suffixe);
    let chiffres: String = nombre.chars().filter(|c| *c != '_').collect();
    if !suffixe_admis || chiffres.is_empty() || !nombre.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    chiffres.parse().ok()
}

/// Garde mécanique de l'AC-5 : aucun littéral entier de 300 à 399 (suffixe de
/// type et séparateurs `_` compris) dans le code (hors commentaires) de
/// `vat_form.rs` ; ces chiffres se lisent dans la table datée.
#[test]
fn aucun_chiffre_trois_cents_ecrit_dans_le_calcul() {
    let src = include_str!("vat_form.rs");
    let mut fautes = Vec::new();
    for (n, l) in src.lines().enumerate() {
        let code = l.find("//").map_or(l, |i| &l[..i]);
        for jeton in code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if valeur_litterale(jeton).is_some_and(|v| (300..400).contains(&v)) {
                fautes.push(format!("vat_form.rs:{} : {jeton}", n + 1));
            }
        }
    }
    assert!(fautes.is_empty(), "numéros 3xx écrits en dur : {fautes:?}");
}

/// La garde reconnaît les formes qui contournaient l'ancien test (L1 de la
/// revue P1) et laisse passer ce qui n'est pas un numéro de chiffre.
#[test]
fn la_garde_des_chiffres_trois_cents_reconnait_les_suffixes() {
    for jeton in [
        "383", "383u16", "383_u16", "3_83", "3_83u16", "300", "399i32", "383u128", "383i128",
        "383i8",
    ] {
        assert!(
            valeur_litterale(jeton).is_some_and(|v| (300..400).contains(&v)),
            "{jeton}"
        );
    }
    for jeton in ["299", "400", "3830", "x383", "_383", "abc", "383abc", ""] {
        assert!(
            !valeur_litterale(jeton).is_some_and(|v| (300..400).contains(&v)),
            "{jeton}"
        );
    }
}

// ---------------------------------------------------------------------------
// Propriétés (AC-6, AC-9, AC-10, AC-12) sur le générateur
// ---------------------------------------------------------------------------

/// Les trois issues d'une ligne d'un jour inscrit (AC-9).
const AVERTISSEMENTS_DE_NON_RESOLU: [CodeAvertissementFormulaire; 3] = [
    CodeAvertissementFormulaire::BoxUnresolved,
    CodeAvertissementFormulaire::RateMissingAtDate,
    CodeAvertissementFormulaire::TaxOnUntaxedCode,
];

fn proprietes(graine: u64, e: &EntreeFormulaire, f: &FormulaireTva) {
    let ctx = || format!("graine {graine}, jeu {e:#?}");
    let zero = Decimal::ZERO;
    let contributions: Vec<&Contribution> = f
        .lines
        .iter()
        .flat_map(|l| l.contributions.iter())
        .collect();

    // 299 = Σ des bases 3xx (TVA-0005).
    let bases: Decimal = f.supplies_per_rate.iter().map(|l| l.base).sum();
    assert_eq!(ch(f, 299), bases, "299 ≠ Σ 3xx — {}", ctx());
    assert_eq!(ch(f, 299), ch(f, 200) - ch(f, 289), "{}", ctx());
    let deductions: Decimal = CHIFFRES_DES_DEDUCTIONS.iter().map(|&b| ch(f, b)).sum();
    assert_eq!(ch(f, 289), deductions, "{}", ctx());

    // Σ contributions = chiffre (chiffres fixes).
    for x in &f.figures {
        if [289, 299, 500, 510].contains(&x.chiffre) {
            continue;
        }
        let s: Decimal = contributions
            .iter()
            .filter(|c| c.rate.is_none() && c.chiffre == x.chiffre)
            .map(|c| c.amount)
            .sum();
        assert_eq!(s, x.amount, "chiffre {} — {}", x.chiffre, ctx());
    }
    for c in contributions.iter().filter(|c| c.rate.is_none()) {
        assert!(
            CHIFFRES_DU_FORMULAIRE.contains(&c.chiffre),
            "{c:?} — {}",
            ctx()
        );
    }
    // … et par (chiffre, taux, partie) pour 3xx et 38x.
    let mut par: BTreeMap<(u16, Decimal), (Decimal, Decimal)> = BTreeMap::new();
    for c in contributions.iter().filter(|c| c.rate.is_some()) {
        let e = par.entry((c.chiffre, c.rate.unwrap())).or_default();
        match c.part {
            PartContribution::Base => e.0 += c.amount,
            PartContribution::Tax => e.1 += c.amount,
        }
    }
    let mut lu: BTreeMap<(u16, Decimal), (Decimal, Decimal)> = BTreeMap::new();
    for l in f.supplies_per_rate.iter().chain(f.acquisitions.iter()) {
        let e = lu.entry((l.chiffre, l.rate)).or_default();
        e.0 += l.base;
        e.1 += l.tax;
    }
    assert_eq!(par, lu, "{}", ctx());

    // Totaux : une seule écriture de l'effet.
    let (mut du, mut prealable) = (zero, zero);
    for c in &contributions {
        if c.part == PartContribution::Tax && c.rate.is_none() {
            assert!(
                [400, 405, 410, 415, 420].contains(&c.chiffre),
                "impôt sans taux au {} — {}",
                c.chiffre,
                ctx()
            );
        }
        let (a, b) = effet_sur_les_totaux(c);
        du += a;
        prealable += b;
    }
    assert_eq!(f.totals.tax_due, du, "{}", ctx());
    assert_eq!(f.totals.input_tax, prealable, "{}", ctx());
    assert_eq!(f.totals.payable, du - prealable, "{}", ctx());
    assert_eq!(ch(f, 500) - ch(f, 510), f.totals.payable, "{}", ctx());
    assert!(ch(f, 500) >= zero && ch(f, 510) >= zero);
    let acq: Decimal = f.acquisitions.iter().map(|l| l.base).sum();
    assert_eq!(f.totals.acquisition_base, acq, "{}", ctx());

    // Chaque ligne dans une et une seule issue.
    for l in &e.lignes {
        let w_de = |code: CodeAvertissementFormulaire| {
            f.warnings
                .iter()
                .filter(|w| w.line_id == Some(l.line_id) && w.code == code)
                .count()
        };
        if l.vat_role.is_deferred() {
            assert!(f.lines.iter().all(|x| x.line_id != l.line_id), "{}", ctx());
            continue;
        }
        let Some(code) = e.codes.get(&l.vat_code_id) else {
            assert!(ligne(f, l.line_id).contributions.is_empty());
            assert_eq!(
                w_de(CodeAvertissementFormulaire::BoxUnresolved),
                1,
                "{}",
                ctx()
            );
            continue;
        };
        if !code.lu.jurisdiction.est_suisse() {
            assert!(f.lines.iter().all(|x| x.line_id != l.line_id), "{}", ctx());
            assert_eq!(
                w_de(CodeAvertissementFormulaire::ForeignLineIgnored),
                1,
                "{}",
                ctx()
            );
            continue;
        }
        let x = ligne(f, l.line_id);
        if inscription_a_la_date(&e.inscriptions, l.entry_date).is_none() {
            assert!(x.contributions.is_empty(), "{}", ctx());
            let attendu = usize::from(l.vat_role == VatLineRole::Tax);
            assert_eq!(
                w_de(CodeAvertissementFormulaire::LineOutsideRegistration),
                attendu
            );
            continue;
        }
        let a = !x.contributions.is_empty();
        if a {
            // Une ligne qui contribue ne porte aucun avertissement de non-résolu.
            assert_eq!(
                AVERTISSEMENTS_DE_NON_RESOLU
                    .iter()
                    .map(|&k| w_de(k))
                    .sum::<usize>(),
                0,
                "ligne {} : contributions et avertissement bloquant — {}",
                l.line_id,
                ctx()
            );
        }
        let b = x.contributions.is_empty()
            && SANS_CONTRIBUTION_ADMISE.contains(&(l.vat_role, code.lu.kind));
        let c = AVERTISSEMENTS_DE_NON_RESOLU
            .iter()
            .map(|&k| w_de(k))
            .sum::<usize>()
            == 1
            && x.contributions.is_empty();
        assert_eq!(
            [a, b, c].iter().filter(|&&v| v).count(),
            1,
            "ligne {} : issues (a, b, c) = ({a}, {b}, {c}) — {}",
            l.line_id,
            ctx()
        );
    }
    // Aucun avertissement hors de la liste fermée, `blocking` lu du code.
    for w in &f.warnings {
        assert!(CodeAvertissementFormulaire::ALL.contains(&w.code));
        assert_eq!(w.blocking, w.code.est_bloquant());
    }
}

#[test]
fn proprietes_sur_le_generateur() {
    const { assert!(JEUX_DES_PROPRIETES >= 2_000) };
    for graine in 0..JEUX_DES_PROPRIETES {
        let e = tirer_entree(graine);
        assert!(!e.lignes.is_empty() && e.lignes.len() <= 12);
        let f = calculer_formulaire(&e);
        proprietes(graine, &e, &f);
    }
}

#[test]
fn generateur_deterministe() {
    assert_eq!(tirer_entree(42), tirer_entree(42));
    assert_ne!(tirer_entree(42), tirer_entree(43));
}

/// Le cas d'une ligne d'un jour inscrit au tableau de l'AC-9, ou `None`.
fn cas_de_la_table(l: &LigneCodeeLue, e: &EntreeFormulaire) -> Option<&'static str> {
    if l.vat_role.is_deferred() {
        return None;
    }
    let code = e.codes.get(&l.vat_code_id)?;
    if !code.lu.jurisdiction.est_suisse()
        || inscription_a_la_date(&e.inscriptions, l.entry_date).is_none()
    {
        return None;
    }
    let est_base = l.vat_role == VatLineRole::Base;
    let dans_la_table = matches!(
        code.lu.rate_category.as_deref(),
        Some("normal" | "reduced" | "special")
    );
    Some(match code.lu.kind {
        Sale => match code.lu.form_box {
            Some(b) if CHIFFRES_NON_IMPOSABLES.contains(&b) => {
                if est_base {
                    "vente non imposable, base"
                } else {
                    "vente non imposable, TVA"
                }
            }
            _ if dans_la_table => {
                if est_base {
                    "vente imposable, base"
                } else {
                    "vente imposable, TVA"
                }
            }
            _ => {
                if est_base {
                    "vente non résolue, base"
                } else {
                    "vente non résolue, TVA"
                }
            }
        },
        Outside => {
            if est_base {
                "hors champ, base"
            } else {
                "hors champ, TVA"
            }
        }
        Acquisition if est_base => "acquisition, base",
        Acquisition if est_cote_impot_prealable(l.account_role) => "acquisition, TVA préalable",
        Acquisition => "acquisition, TVA due",
        Purchase => {
            if est_base {
                "achat, base"
            } else {
                "achat, TVA"
            }
        }
        Correction => {
            if est_base {
                "correction, base"
            } else {
                "correction, TVA"
            }
        }
    })
}

#[test]
fn le_generateur_couvre_chaque_cas() {
    let mut vus: BTreeSet<&'static str> = BTreeSet::new();
    let mut autres: BTreeSet<&'static str> = BTreeSet::new();
    for graine in 0..JEUX_DES_PROPRIETES {
        let e = tirer_entree(graine);
        let mut groupes_tva: HashMap<(i64, i16), usize> = HashMap::new();
        let groupes_base: BTreeSet<(i64, i16)> = e
            .lignes
            .iter()
            .filter(|l| l.vat_role == VatLineRole::Base)
            .map(|l| (l.entry_id, l.vat_group))
            .collect();
        for l in &e.lignes {
            if let Some(c) = cas_de_la_table(l, &e) {
                vus.insert(c);
                if l.vat_role == VatLineRole::Tax {
                    *groupes_tva.entry((l.entry_id, l.vat_group)).or_default() += 1;
                }
                if l.vat_base_amount.is_some() {
                    if groupes_base.contains(&(l.entry_id, l.vat_group)) {
                        autres.insert("base déclarée, groupe avec base");
                    } else {
                        autres.insert("base déclarée, groupe sans base");
                    }
                }
                if l.debit > Decimal::ZERO {
                    autres.insert("débit");
                } else if l.credit > Decimal::ZERO {
                    autres.insert("crédit");
                }
                if l.entry_date.year() == 2023 {
                    autres.insert("version 2018");
                } else {
                    autres.insert("version 2024");
                }
            }
            if l.vat_role.is_deferred() {
                autres.insert("différée");
            }
            match e.codes.get(&l.vat_code_id) {
                None => {
                    autres.insert("code absent");
                }
                Some(c) if !c.lu.jurisdiction.est_suisse() => {
                    autres.insert("étrangère");
                }
                Some(c) => {
                    if let Some(cat) = &c.lu.rate_category {
                        match e.taux.get(&(cat.clone(), l.entry_date)) {
                            Some(Some(_)) => autres.insert("taux présent"),
                            _ => autres.insert("taux absent"),
                        };
                    }
                    if inscription_a_la_date(&e.inscriptions, l.entry_date).is_none() {
                        autres.insert("jour non inscrit");
                    }
                }
            }
        }
        // Une diminution, en 2024, d'une vente ancienne (Q-1-8).
        let f = calculer_formulaire(&e);
        if f.lines.iter().any(|l| {
            l.entry_date.year() == 2024
                && l.contributions
                    .iter()
                    .any(|c| c.rate.is_some() && c.chiffre == 302)
        }) {
            autres.insert("diminution d'une vente ancienne");
        }
        if groupes_tva.values().any(|&n| n >= 2) {
            autres.insert("deux lignes de TVA dans un groupe");
        }
        if e.lignes
            .iter()
            .filter(|l| l.vat_role == VatLineRole::Base)
            .count()
            >= 2
        {
            autres.insert("plusieurs bases");
        }
    }
    let cas = [
        "vente imposable, base",
        "vente imposable, TVA",
        "vente non imposable, base",
        "vente non imposable, TVA",
        "vente non résolue, base",
        "vente non résolue, TVA",
        "hors champ, base",
        "hors champ, TVA",
        "acquisition, base",
        "acquisition, TVA due",
        "acquisition, TVA préalable",
        "achat, base",
        "achat, TVA",
        "correction, base",
        "correction, TVA",
    ];
    for c in cas {
        assert!(vus.contains(c), "cas jamais tiré : {c}");
    }
    for c in [
        "base déclarée, groupe avec base",
        "base déclarée, groupe sans base",
        "débit",
        "crédit",
        "version 2018",
        "version 2024",
        "différée",
        "code absent",
        "étrangère",
        "taux présent",
        "taux absent",
        "jour non inscrit",
        "deux lignes de TVA dans un groupe",
        "plusieurs bases",
        "diminution d'une vente ancienne",
    ] {
        assert!(autres.contains(c), "cas jamais tiré : {c}");
    }
}
