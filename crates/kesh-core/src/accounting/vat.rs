//! Calcul de la TVA d'une ligne (FR55), et ventilation d'un solde.
//!
//! La TVA d'une ligne est arrondie au centime en arrondi commercial (demi vers
//! le haut, [`line_vat_amount`]). Le **pied** d'une facture ou d'un avoir client
//! (net, TVA par taux, brut, arrondi, total) n'est plus calculé ici : il est
//! défini une seule fois par [`super::pied`] (Story 85-3), selon la règle figée
//! sur la pièce — **par ligne pour `per_line`** (les pièces d'avant l'Epic 85 :
//! TVA arrondie ligne par ligne puis sommée, l'ancien interdit DC7), **par taux
//! pour `per_rate`** (les pièces neuves, décision du 2026-12-06 : la TVA d'un
//! taux est arrondie une fois, au centime).
//!
//! Toute l'arithmétique est en [`rust_decimal::Decimal`] — jamais de `f64`.

use super::pied::TauxPied;
use crate::types::Money;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Un taux court pour le texte, sans zéro final, au séparateur décimal de la
/// langue : `8.10` → `"8,1"` pour une locale française (`fr-CH`, `fr`), `"8.1"`
/// en allemand, en italien et en anglais ; `100.00` → `"100"`, `0.00` → `"0"`.
/// Le « % » est l'affaire de l'appelant. Décision du mainteneur pour la release
/// des Epics 81 à 83 : la virgule en français, le point ailleurs. Le pendant
/// frontend est `formatSwissRate` (`frontend/src/lib/shared/utils/amount-format.ts`) ;
/// les deux lisent la même table de cas, `kesh-core/tests/fixtures/taux-courts.json`.
pub fn taux_court(rate: Decimal, locale: &str) -> String {
    let texte = rate.normalize().to_string();
    if locale.to_ascii_lowercase().starts_with("fr") {
        texte.replace('.', ",")
    } else {
        texte
    }
}

/// Calcule le montant de TVA d'une ligne à partir de sa base HT et de son
/// taux, arrondi au centime en **arrondi commercial** (`MidpointAwayFromZero`,
/// demi vers le haut) via [`Money::round_to_centimes`].
///
/// # Unité du taux
///
/// `rate_percent` est exprimé en **pourcent** (ex. `8.1` pour 8.1 %, comme la
/// colonne `invoice_lines.vat_rate DECIMAL(5,2)` qui stocke `8.10`), **pas** en
/// décimal (`0.081`). La division par 100 en dépend.
///
/// # Une ligne, ou un taux
///
/// Cette fonction arrondit **un** montant. Le pied d'une pièce `per_line`
/// l'applique ligne par ligne puis somme ; celui d'une pièce `per_rate`
/// l'applique une fois à la base de chaque taux ([`super::pied`]).
///
/// # Exemples
///
/// ```
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::vat::line_vat_amount;
///
/// assert_eq!(line_vat_amount(dec!(100), dec!(8.1)), dec!(8.10));
/// ```
pub fn line_vat_amount(base_ht: Decimal, rate_percent: Decimal) -> Decimal {
    Money::new(base_ht * rate_percent / dec!(100))
        .round_to_centimes()
        .amount()
}

/// La TVA **contenue** dans un montant TVA comprise (Story 82-1a, AC-1) :
/// `gross × rate / (100 + rate)`, arrondie au centime par le même arrondi que
/// [`line_vat_amount`] ([`Money::round_to_centimes`], demi loin de zéro) — un
/// seul arrondi, jamais un second.
///
/// `rate_percent` est en **pourcent** (`8.1` pour 8,1 %), comme pour
/// [`line_vat_amount`]. Réemployée par l'assistant de TVA de la saisie
/// (`vat_assistant`) et par le codage des documents (story TVA-8.3, choix
/// C-82-1-6).
///
/// # Écart au contrôle base × taux (Story 82-5a, AC-1)
///
/// Avec `base = gross − tva` (la base absorbe l'arrondi, `base + tva = gross`
/// exactement), l'attendu du contrôle de 81-4b, `line_vat_amount(base, rate)`,
/// est à **au plus un centime** de `tva` pour tout taux `≤ 100` : soit
/// `x = gross·t/(100+t)` et `tva = x + e`, `|e| ≤ 0,005` ; alors
/// `base·t/100 − tva = −e·(1 + t/100)`, au plus `0,01` en valeur absolue ;
/// l'arrondi de `base·t/100` en est à au plus `0,005`, et les deux valeurs étant
/// sur la grille du centime, l'écart est d'au plus `0,01` — sous la tolérance de
/// l'avertissement `VAT_AMOUNT_DEVIATION` pour un groupe qui porte une ligne de
/// TVA. La scission d'une part déductible (`scinder_tva`) le conserve. ⚠️ Un
/// groupe **sans** ligne de TVA (part déductible nulle, ou `tva` nulle) dont
/// l'attendu n'est pas nul peut avertir d'un centime (C-82-5-28).
///
/// ⚠️ **L'appelant borne l'entrée** (choix C-82-1a-5) : la multiplication de
/// `Decimal` panique au dépassement ; la route de l'assistant plafonne le montant
/// à `MAX_LINE_TOTAL` (10¹²) avant tout calcul.
///
/// # Exemples
///
/// ```
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::vat::vat_from_gross;
///
/// assert_eq!(vat_from_gross(dec!(108.10), dec!(8.1)), dec!(8.10));
/// assert_eq!(vat_from_gross(dec!(100), dec!(8.1)), dec!(7.49));
/// ```
pub fn vat_from_gross(gross: Decimal, rate_percent: Decimal) -> Decimal {
    Money::new(gross * rate_percent / (dec!(100) + rate_percent))
        .round_to_centimes()
        .amount()
}

/// Le TTC de lignes à **TVA arrondie par ligne** : Σ de
/// `line_total + line_vat_amount(line_total, vat_rate)`.
///
/// ⛔ **Réservé aux factures fournisseur** (`purchase.rs`, C-3-5, C-3-7) : leur
/// règle est par ligne. Ce n'est **pas** le total d'une facture ou d'un avoir
/// client — celui-là est le pied ([`super::pied::pied`], Story 85-3), seule
/// définition du montant dû des documents de vente, selon la règle de la pièce.
pub fn total_ttc_par_ligne<I>(lines: I) -> Decimal
where
    I: IntoIterator<Item = (Decimal, Decimal)>,
{
    lines
        .into_iter()
        .fold(Decimal::ZERO, |acc, (line_total, vat_rate)| {
            acc + line_total + line_vat_amount(line_total, vat_rate)
        })
}

/// La part de TVA corrigée, pour un taux, d'un **solde** (Story 25-4-d2a, #384).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatRateShare {
    /// Taux en **pourcent** (ex. `dec!(8.10)`).
    pub rate_percent: Decimal,
    /// Part de la base HT soldée — **informative** (rapport TVA, Story 25-4-d2c) :
    /// l'écriture n'en dépend pas.
    pub base_ht: Decimal,
    /// TVA corrigée à ce taux, au centime.
    pub vat_amount: Decimal,
}

/// Ventile, au prorata des taux de la facture, la TVA que corrige le **solde**
/// d'un montant `amount` (escompte accordé, perte sur débiteur — Story 25-4-d2a).
///
/// Une diminution de contre-prestation (LTVA art. 41) corrige la TVA dans la
/// proportion où elle réduit le prix : pour chaque taux **strictement positif** du
/// pied de la facture (`par_taux`, Story 85-3 : la TVA par taux selon la règle de
/// la pièce), `vat_amount = amount × TVA du taux / total_ttc` et
/// `base_ht = amount × base du taux / total_ttc`, chacun arrondi au centime
/// ([`Money::round_to_centimes`]). `total_ttc` est le total **figé** du pied
/// (`Pied.total`, arrondi à 5 centimes compris : cette part, sans TVA, n'en porte
/// pas). La formule vaut aussi pour un reste après règlement partiel : le reste
/// suit la composition du total. Ordre : celui de `par_taux` (taux décroissants).
///
/// Les parts dont la TVA arrondie est nulle sont omises. Le reliquat de centimes
/// n'est réparti nulle part : l'appelant impute `amount − Σ vat_amount` au compte
/// de la nature, ce qui garde l'écriture équilibrée. La ventilation par code est
/// la Story 85-5.
///
/// `total_ttc <= 0` ou `amount <= 0` → aucune part.
pub fn write_off_vat_shares(
    par_taux: &[TauxPied],
    total_ttc: Decimal,
    amount: Decimal,
) -> Vec<VatRateShare> {
    if total_ttc <= Decimal::ZERO || amount <= Decimal::ZERO {
        return Vec::new();
    }
    par_taux
        .iter()
        .filter(|t| t.taux > Decimal::ZERO)
        .filter_map(|rate| {
            let vat_amount = Money::new(amount * rate.tva / total_ttc)
                .round_to_centimes()
                .amount();
            if vat_amount.is_zero() {
                return None;
            }
            Some(VatRateShare {
                rate_percent: rate.taux,
                base_ht: Money::new(amount * rate.net / total_ttc)
                    .round_to_centimes()
                    .amount(),
                vat_amount,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounting::VatRounding;
    use crate::accounting::pied::{ArrondiPied, LignePied, Pied, pied};

    /// Le pied `per_line` de paires (montant, taux), arrondi figé donné.
    fn pied_par_ligne(lines: &[(Decimal, Decimal)], arrondi: Decimal) -> Pied {
        let lignes: Vec<LignePied> = lines.iter().map(|(m, t)| LignePied::net(*m, *t)).collect();
        pied(&lignes, VatRounding::PerLine, ArrondiPied::Fige(arrondi)).expect("pied")
    }

    /// La table commune des taux courts, lue aussi par le frontend
    /// (`amount-format.test.ts`) : les deux formats ne divergent pas.
    #[test]
    fn taux_court_suit_la_table_commune() {
        use std::str::FromStr;
        let table: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/taux-courts.json"))
                .expect("table des taux courts lisible");
        let cas = table["cas"].as_array().expect("cas");
        assert!(cas.len() >= 10, "table lue à vide");
        for c in cas {
            let taux = rust_decimal::Decimal::from_str(c["taux"].as_str().unwrap()).unwrap();
            let locale = c["locale"].as_str().unwrap();
            assert_eq!(
                super::taux_court(taux, locale),
                c["attendu"].as_str().unwrap(),
                "{c}"
            );
        }
    }

    // Story 82-1a (AC-1) — la TVA contenue dans un montant TVA comprise.

    #[test]
    fn vat_from_gross_exemples_de_la_fiche() {
        // 108.10 à 8,1 % : exactement 8.10.
        assert_eq!(vat_from_gross(dec!(108.10), dec!(8.1)), dec!(8.10));
        // 100 à 8,1 % : 7.4930… → 7.49.
        assert_eq!(vat_from_gross(dec!(100), dec!(8.1)), dec!(7.49));
        // 0 % : aucune TVA.
        assert_eq!(vat_from_gross(dec!(100), dec!(0)), dec!(0.00));
        // Un TTC à 7,7 % (2023) : 107.70 → 7.70.
        assert_eq!(vat_from_gross(dec!(107.70), dec!(7.7)), dec!(7.70));
    }

    #[test]
    fn vat_from_gross_demi_centime_loin_de_zero() {
        // Cas construit : à 100 %, la TVA contenue est la moitié ; 0.01 / 2 =
        // 0.005, arrondi demi loin de zéro (le même que `line_vat_amount`).
        assert_eq!(vat_from_gross(dec!(0.01), dec!(100)), dec!(0.01));
        assert_eq!(vat_from_gross(dec!(0.03), dec!(100)), dec!(0.02));
    }

    #[test]
    fn vat_from_gross_rend_des_centimes() {
        for (ttc, taux) in [
            (dec!(108.15), dec!(8.1)),
            (dec!(53.99), dec!(2.6)),
            (dec!(1.00), dec!(3.8)),
        ] {
            let tva = vat_from_gross(ttc, taux);
            assert_eq!(tva, tva.round_dp(2), "{ttc} à {taux}");
            assert!(tva < ttc, "{ttc} à {taux}");
        }
    }

    #[test]
    fn standard_rate() {
        // 1000.00 HT à 8.1 % = 81.00
        assert_eq!(line_vat_amount(dec!(1000), dec!(8.1)), dec!(81.00));
    }

    #[test]
    fn unit_is_percent_not_decimal() {
        // Le taux est en pourcent : 100 × 8.1 / 100 = 8.10 (et NON 0.081 × 100).
        assert_eq!(line_vat_amount(dec!(100), dec!(8.1)), dec!(8.10));
    }

    #[test]
    fn commercial_rounding_half_up() {
        // 12345.5 × 1.0 / 100 = 123.455 → 123.46 (demi vers le haut).
        assert_eq!(line_vat_amount(dec!(12345.5), dec!(1.0)), dec!(123.46));
    }

    #[test]
    fn zero_base() {
        assert_eq!(line_vat_amount(dec!(0), dec!(8.1)), dec!(0.00));
    }

    #[test]
    fn zero_rate_exempt() {
        // Taux 0 % (exonéré) → TVA nulle, quelle que soit la base.
        assert_eq!(line_vat_amount(dec!(1000), dec!(0)), dec!(0.00));
    }

    #[test]
    fn negative_base_credit_note() {
        // Avoir / contre-passation : base négative, arrondi symétrique.
        assert_eq!(line_vat_amount(dec!(-100), dec!(8.1)), dec!(-8.10));
        assert_eq!(line_vat_amount(dec!(-12345.5), dec!(1.0)), dec!(-123.46));
    }

    // --- total_ttc_par_ligne (factures fournisseur ; ex-invoice_total_ttc, #246) ---

    #[test]
    fn ttc_single_line() {
        // 100.00 @ 8.1 % → 108.10.
        assert_eq!(
            total_ttc_par_ligne([(dec!(100.00), dec!(8.1))]),
            dec!(108.10)
        );
    }

    #[test]
    fn ttc_rounds_per_line_not_on_aggregate() {
        // Deux lignes 0.05 @ 8.1 % : TVA par ligne = round(0.00405) = 0.00,
        // TTC = 0.10 (la règle par ligne des factures fournisseur).
        assert_eq!(
            total_ttc_par_ligne([(dec!(0.05), dec!(8.1)), (dec!(0.05), dec!(8.1))]),
            dec!(0.10)
        );
    }

    #[test]
    fn ttc_par_ligne_egal_au_pied_per_line() {
        // Le pied d'une pièce `per_line` et le TTC par ligne coïncident (même règle).
        let lines = [
            (dec!(100.00), dec!(8.1)),
            (dec!(12345.5), dec!(1.0)), // arrondi half-away 123.455 → 123.46
            (dec!(50.00), dec!(2.6)),
            (dec!(10.00), dec!(0)),
        ];
        assert_eq!(
            total_ttc_par_ligne(lines),
            pied_par_ligne(&lines, Decimal::ZERO).total
        );
    }

    #[test]
    fn ttc_zero_rate_equals_ht() {
        assert_eq!(
            total_ttc_par_ligne([(dec!(1234.56), dec!(0))]),
            dec!(1234.56)
        );
    }

    #[test]
    fn ttc_negative_base_symmetric() {
        // Propriété générique : robustesse sur base négative (arrondi symétrique).
        assert_eq!(
            total_ttc_par_ligne([(dec!(-100.00), dec!(8.1))]),
            dec!(-108.10)
        );
    }

    #[test]
    fn ttc_empty_is_zero() {
        assert_eq!(total_ttc_par_ligne([]), Decimal::ZERO);
    }

    // --- Story 25-4-d2a : le prorata de TVA d'un solde (sur le pied, Story 85-3) ---

    #[test]
    fn write_off_vat_shares_single_rate() {
        // 1000.00 HT à 8.1 % → TTC 1081.00 ; un escompte de 21.62 (2 %) corrige 1.62.
        let p = pied_par_ligne(&[(dec!(1000.00), dec!(8.10))], Decimal::ZERO);
        let shares = write_off_vat_shares(&p.par_taux, dec!(1081.00), dec!(21.62));
        assert_eq!(
            shares,
            vec![VatRateShare {
                rate_percent: dec!(8.10),
                base_ht: dec!(20.00),
                vat_amount: dec!(1.62),
            }]
        );
    }

    #[test]
    fn write_off_vat_shares_whole_ttc_returns_the_invoiced_vat() {
        // Solder tout le TTC corrige exactement la TVA facturée, taux par taux.
        let p = pied_par_ligne(
            &[
                (dec!(100.00), dec!(8.10)),
                (dec!(50.00), dec!(2.60)),
                (dec!(30.00), dec!(0)),
            ],
            Decimal::ZERO,
        );
        let shares = write_off_vat_shares(&p.par_taux, p.total, p.total);
        assert_eq!(shares.len(), 2, "le taux à 0 % ne porte aucune part");
        for (share, rate) in shares.iter().zip(p.taux_positifs()) {
            assert_eq!(share.rate_percent, rate.taux);
            assert_eq!(share.vat_amount, rate.tva);
            assert_eq!(share.base_ht, rate.net);
        }
    }

    #[test]
    fn write_off_vat_shares_several_rates_on_a_partial_remainder() {
        // TTC 100×1.081 + 100×1.026 = 210.70 ; reste 21.07 (10 %) → 0.81 et 0.26.
        let p = pied_par_ligne(
            &[(dec!(100.00), dec!(8.10)), (dec!(100.00), dec!(2.60))],
            Decimal::ZERO,
        );
        let shares = write_off_vat_shares(&p.par_taux, dec!(210.70), dec!(21.07));
        let vats: Vec<_> = shares
            .iter()
            .map(|s| (s.rate_percent, s.vat_amount))
            .collect();
        assert_eq!(
            vats,
            vec![(dec!(8.10), dec!(0.81)), (dec!(2.60), dec!(0.26))]
        );
    }

    #[test]
    fn write_off_vat_shares_rounding_part_carries_no_vat() {
        // 10.00 HT à 8.1 % → 10.81, arrondi figé −0.01 → total 10.80 : solder ce
        // total corrige la TVA des lignes (0.81), l'arrondi n'en portant aucune.
        let p = pied_par_ligne(&[(dec!(10.00), dec!(8.10))], dec!(-0.01));
        assert_eq!(p.total, dec!(10.80));
        let shares = write_off_vat_shares(&p.par_taux, p.total, p.total);
        assert_eq!(shares[0].vat_amount, dec!(0.81));
    }

    #[test]
    fn write_off_vat_shares_follows_the_rule_of_the_piece() {
        // Une pièce `per_rate` : la part de TVA d'un solde total est la TVA du
        // taux du pied (0.81), non la somme par ligne (0.80).
        let lignes = [
            LignePied::net(dec!(4.9950), dec!(8.10)),
            LignePied::net(dec!(4.9950), dec!(8.10)),
        ];
        let p = pied(
            &lignes,
            VatRounding::PerRate,
            ArrondiPied::Fige(Decimal::ZERO),
        )
        .unwrap();
        let shares = write_off_vat_shares(&p.par_taux, p.total, p.total);
        assert_eq!(shares[0].vat_amount, dec!(0.81));
    }

    #[test]
    fn write_off_vat_shares_four_decimal_amount_and_tiny_amounts() {
        let p = pied_par_ligne(&[(dec!(1000.00), dec!(8.10))], Decimal::ZERO);
        // Montant à quatre décimales : la TVA reste au centime.
        let shares = write_off_vat_shares(&p.par_taux, dec!(1081.00), dec!(10.0050));
        assert_eq!(shares[0].vat_amount, dec!(0.75));
        // Un montant minuscule : part de TVA nulle → omise.
        assert!(write_off_vat_shares(&p.par_taux, dec!(1081.00), dec!(0.0040)).is_empty());
        // Montant ou TTC non positif : aucune part.
        assert!(write_off_vat_shares(&p.par_taux, dec!(1081.00), dec!(0)).is_empty());
        assert!(write_off_vat_shares(&p.par_taux, dec!(0), dec!(10)).is_empty());
    }
}
