//! Cas de test **synthétiques** : sociétés fictives, UID fictifs au chiffre de contrôle calculé,
//! montants inventés. Aucune donnée réelle (fiche tva3-5a, AC9).
//!
//! Plus l'exemple officiel de la norme (valeurs de remplissage `a`, `1.12`, `0`), régénéré par les
//! tests `exemple_officiel_*`.

#![allow(dead_code)]

use kesh_vat::*;

/// Montant en francs écrit en texte (`"1234.50"`).
pub fn chf(s: &str) -> Amount {
    Amount::parse(s).unwrap()
}

/// Taux écrit en texte (`"8.1"`).
pub fn rate(s: &str) -> TaxRate {
    TaxRate::parse(s).unwrap()
}

/// Ligne taux et base.
pub fn line(r: &str, base: &str) -> RatedTurnover {
    RatedTurnover {
        tax_rate: rate(r),
        turnover: chf(base),
    }
}

/// Ligne d'activité de la méthode simple.
pub fn activity(id: &str, r: &str, base: &str) -> ActivityTurnover {
    ActivityTurnover {
        activity_id: ActivityId::parse(id).unwrap(),
        tax_rate: rate(r),
        turnover: chf(base),
    }
}

/// UID fictif au chiffre de contrôle juste : `CHE` + `huit` + le chiffre de contrôle calculé.
pub fn fictional_uid(eight: &str) -> Uid {
    assert_eq!(eight.len(), 8);
    let weights = [5, 4, 3, 2, 7, 6, 5, 4];
    let sum: u32 = eight
        .bytes()
        .zip(weights)
        .map(|(b, w)| u32::from(b - b'0') * w)
        .sum();
    let c = (11 - sum % 11) % 11;
    assert!(c < 10, "préfixe sans chiffre de contrôle : {eight}");
    let u = Uid::parse(&format!("CHE{eight}{c}")).unwrap();
    assert!(u.has_valid_check_digit());
    u
}

/// En-tête commun : société fictive, période donnée.
pub fn general(kind: SubmissionType, from: &str, till: &str) -> GeneralInformation {
    GeneralInformation {
        uid: fictional_uid("10000001"),
        organisation_name: "Atelier Fictif Sàrl".into(),
        generation_time: Timestamp::parse("2026-01-20T07:45:00Z").unwrap(),
        reporting_period_from: Date::parse(from).unwrap(),
        reporting_period_till: Date::parse(till).unwrap(),
        type_of_submission: kind,
        form_of_reporting: FormOfReporting::Agreed,
        business_reference_id: format!("TEST-{from}"),
        sending_application: SendingApplication {
            manufacturer: "Kesh".into(),
            product: "Kesh".into(),
            product_version: "0.23.0".into(),
        },
    }
}

/// Partie I avec un total et des déductions facultatives.
pub fn turnover(total: &str) -> TurnoverComputation {
    TurnoverComputation {
        total_consideration: chf(total),
        supplies_to_foreign_countries: None,
        supplies_abroad: None,
        transfer_notification_procedure: None,
        supplies_exempt_from_tax: None,
        reduction_of_consideration: None,
        various_deduction: None,
    }
}

/// Méthode effective vide (nette).
pub fn effective(gross_or_net: GrossOrNet) -> EffectiveMethod {
    EffectiveMethod {
        gross_or_net,
        opted: None,
        supplies_per_tax_rate: vec![],
        acquisition_tax: vec![],
        input_tax_material_and_services: None,
        input_tax_investments: None,
        subsequent_input_tax_deduction: None,
        input_tax_corrections: None,
        input_tax_reductions: None,
    }
}

/// Effective nette, premier dépôt, T4 2025 :
/// 200 = 150 000 ; 220 = 20 000 ; 230 = 5 000 ; 235 = 1 000 ; 299 = 124 000
/// = 100 000 à 8,1 % (8 100) + 20 000 à 2,6 % (520) + 4 000 à 3,8 % (152) ;
/// 383 : 3 000 à 8,1 % (243) ; 400 = 2 500 ; 405 = 1 000 ; 500 = 5 515,00.
pub fn effective_net_first_filing() -> VatReturn {
    let mut t = turnover("150000");
    t.supplies_to_foreign_countries = Some(chf("20000"));
    t.supplies_exempt_from_tax = Some(chf("5000"));
    t.reduction_of_consideration = Some(chf("1000"));
    let mut e = effective(GrossOrNet::Net);
    e.supplies_per_tax_rate = vec![
        line("8.1", "100000"),
        line("2.6", "20000"),
        line("3.8", "4000"),
    ];
    e.acquisition_tax = vec![line("8.1", "3000")];
    e.input_tax_material_and_services = Some(chf("2500"));
    e.input_tax_investments = Some(chf("1000"));
    VatReturn {
        general: general(SubmissionType::FirstFiling, "2025-10-01", "2025-12-31"),
        turnover: t,
        method: ReportingMethod::Effective(e),
        payable_tax: None,
        other_flows: OtherFlowsOfFunds {
            subsidies: Some(chf("2000")),
            donations: None,
        },
    }
}

/// Effective brute, décompte rectificatif, T3 2025 :
/// 10 810 à 8,1 % TTC (810) + 1 026 à 2,6 % TTC (26) ; 400 = 300 ; 500 = 536,00.
pub fn effective_gross_corrective() -> VatReturn {
    let mut e = effective(GrossOrNet::Gross);
    e.supplies_per_tax_rate = vec![line("8.1", "10810"), line("2.6", "1026")];
    e.input_tax_material_and_services = Some(chf("300"));
    VatReturn {
        general: general(SubmissionType::Corrective, "2025-07-01", "2025-09-30"),
        turnover: turnover("11836"),
        method: ReportingMethod::Effective(e),
        payable_tax: None,
        other_flows: OtherFlowsOfFunds::default(),
    }
}

/// Effective nette, concordance annuelle 2025, un delta négatif :
/// 200 = −2 000 ; 220 = −500 ; −1 500 à 8,1 % (−121,50) ; 400 = −40 ; 510 = −81,50.
pub fn effective_annual_reconciliation() -> VatReturn {
    let mut t = turnover("-2000");
    t.supplies_to_foreign_countries = Some(chf("-500"));
    let mut e = effective(GrossOrNet::Net);
    e.supplies_per_tax_rate = vec![line("8.1", "-1500")];
    e.input_tax_material_and_services = Some(chf("-40"));
    VatReturn {
        general: general(
            SubmissionType::AnnualReconciliation,
            "2025-01-01",
            "2025-12-31",
        ),
        turnover: t,
        method: ReportingMethod::Effective(e),
        payable_tax: None,
        other_flows: OtherFlowsOfFunds::default(),
    }
}

/// TDFN, premier dépôt, S1 2025 (chiffres d'affaires TVA comprise) :
/// 54 000 à 6,2 % (3 348) + 10 000 à 3,7 % (370) + 500 au code technique T0001, 0,1 % (0,50) ;
/// 383 : 1 000 à 8,1 % (81) ; 415 = 12 ; 500 = 3 811,50.
pub fn simple_net_tax_rate() -> VatReturn {
    VatReturn {
        general: general(SubmissionType::FirstFiling, "2025-01-01", "2025-06-30"),
        turnover: turnover("64500"),
        method: ReportingMethod::SimpleTaxRate(SimpleTaxRateMethod {
            variant: SimpleVariant::NetTaxRate,
            supplies_per_activity: vec![
                activity("10001", "6.2", "54000"),
                activity("10002", "3.7", "10000"),
                activity("T0001", "0.1", "500"),
            ],
            acquisition_tax: vec![line("8.1", "1000")],
            input_tax_corrections: Some(chf("12")),
        }),
        payable_tax: None,
        other_flows: OtherFlowsOfFunds::default(),
    }
}

/// Taux forfaitaire, premier dépôt, T2 2025 : 20 000 à 1,3 % (260) ; 500 = 260,00.
pub fn simple_flat_tax_rate() -> VatReturn {
    VatReturn {
        general: general(SubmissionType::FirstFiling, "2025-04-01", "2025-06-30"),
        turnover: turnover("20000"),
        method: ReportingMethod::SimpleTaxRate(SimpleTaxRateMethod {
            variant: SimpleVariant::FlatTaxRate,
            supplies_per_activity: vec![activity("20001", "1.3", "20000")],
            acquisition_tax: vec![],
            input_tax_corrections: None,
        }),
        payable_tax: None,
        other_flows: OtherFlowsOfFunds::default(),
    }
}

/// Les cas synthétiques valides, nommés, avec leur 500/510 attendu.
pub fn valid_cases() -> Vec<(&'static str, VatReturn, Amount)> {
    vec![
        (
            "effective-nette-type1",
            effective_net_first_filing(),
            chf("5515"),
        ),
        (
            "effective-brute-type2",
            effective_gross_corrective(),
            chf("536"),
        ),
        (
            "effective-type3",
            effective_annual_reconciliation(),
            chf("-81.50"),
        ),
        ("tdfn-type1", simple_net_tax_rate(), chf("3811.50")),
        ("forfait-type1", simple_flat_tax_rate(), chf("260")),
    ]
}

/// L'exemple officiel de la norme (`eCH-0217_V2.0.0_example_effectiveReportingMethod.xml`) :
/// valeurs de remplissage, à régénérer sans contrôles métier.
pub fn official_example() -> VatReturn {
    let a = || "a".to_string();
    let v = chf("1.12");
    VatReturn {
        general: GeneralInformation {
            uid: Uid::parse("CHE123456789").unwrap(),
            organisation_name: a(),
            generation_time: Timestamp::parse("2001-12-17T09:30:47Z").unwrap(),
            reporting_period_from: Date::parse("1967-08-13").unwrap(),
            reporting_period_till: Date::parse("1967-08-13").unwrap(),
            type_of_submission: SubmissionType::FirstFiling,
            form_of_reporting: FormOfReporting::Agreed,
            business_reference_id: a(),
            sending_application: SendingApplication {
                manufacturer: a(),
                product: a(),
                product_version: a(),
            },
        },
        turnover: TurnoverComputation {
            total_consideration: v,
            supplies_to_foreign_countries: Some(v),
            supplies_abroad: Some(v),
            transfer_notification_procedure: Some(v),
            supplies_exempt_from_tax: Some(v),
            reduction_of_consideration: Some(v),
            various_deduction: Some(VariousDeduction {
                amount: v,
                description: "token".into(),
            }),
        },
        method: ReportingMethod::Effective(EffectiveMethod {
            gross_or_net: GrossOrNet::Net,
            opted: Some(v),
            supplies_per_tax_rate: vec![line("0", "1.12")],
            acquisition_tax: vec![line("0", "1.12")],
            input_tax_material_and_services: Some(v),
            input_tax_investments: Some(v),
            subsequent_input_tax_deduction: Some(v),
            input_tax_corrections: Some(v),
            input_tax_reductions: Some(v),
        }),
        payable_tax: Some(v),
        other_flows: OtherFlowsOfFunds {
            subsidies: Some(v),
            donations: Some(v),
        },
    }
}

/// Options de la régénération de l'exemple officiel.
pub fn example_options() -> Options {
    Options {
        rounding: Rounding::Cent,
        business_checks: false,
    }
}

/// Valeurs des feuilles `<préfixe:nom>valeur</préfixe:nom>` du XML, dans l'ordre, nom sans
/// préfixe. Lecteur volontairement indépendant de l'écrivain de la crate.
pub fn leaves(xml: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for l in xml.lines() {
        let l = l.trim_start_matches('\t');
        let Some(rest) = l.strip_prefix('<') else {
            continue;
        };
        let Some((tag, tail)) = rest.split_once('>') else {
            continue;
        };
        if tag.starts_with('/') || tag.starts_with('?') || tag.contains(' ') {
            continue;
        }
        let close = format!("</{tag}>");
        if let Some(value) = tail.strip_suffix(close.as_str()) {
            let name = tag.split_once(':').map(|(_, n)| n).unwrap_or(tag);
            out.push((name.to_string(), value.to_string()));
        }
    }
    out
}

/// Noms des éléments ouverts, dans l'ordre (feuilles et conteneurs), sans préfixe.
pub fn element_names(xml: &str) -> Vec<String> {
    xml.lines()
        .filter_map(|l| {
            let l = l.trim_start_matches('\t');
            let rest = l.strip_prefix('<')?;
            if rest.starts_with('/') || rest.starts_with('?') {
                return None;
            }
            let tag = rest.split(['>', ' ']).next()?;
            Some(
                tag.split_once(':')
                    .map(|(_, n)| n)
                    .unwrap_or(tag)
                    .to_string(),
            )
        })
        .collect()
}
