//! Le gel de compte — **la décision pure** (Story tva8-1b, AC-1).
//!
//! Un compte porte jusqu'à deux bornes (Story tva8-1a,
//! `accounts.frozen_full_through`, `accounts.frozen_amounts_through`) :
//!
//! - **gel complet** jusqu'à `full_through` : toute écriture qui touche le
//!   compte, datée au plus la borne, est en **lecture seule** — ni création, ni
//!   modification, ni suppression, ni geste sur ses attributs ;
//! - **gel des montants** jusqu'à `amounts_through` : création, suppression et
//!   toute modification du montant, du compte ou de la date refusées ; les
//!   **attributs** (journal, libellé, comptes analytiques) restent modifiables.
//!
//! ⛔ **Le gel se juge au niveau de l'écriture**, non de la ligne : la
//! modification d'une écriture remplace toutes ses lignes, un gel tenu par
//! identifiant de ligne se perdrait au premier `PUT`. Une écriture est gelée dès
//! qu'**une** de ses lignes porte un compte gelé et que la **date de
//! l'écriture** est au plus la borne (seuil **inclusif**, comme le verrou de
//! période).
//!
//! Ce module est **le seul** endroit où se décide qu'un gel de compte refuse un
//! geste ; les dépôts (`kesh-db`) lisent les bornes et appellent ces fonctions,
//! sans dupliquer leur logique. Sans I/O.

use chrono::NaiveDate;
use rust_decimal::Decimal;

/// Les deux bornes de gel d'un compte (`None` = aucune).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AccountFreeze {
    /// Gel complet, borne incluse.
    pub full_through: Option<NaiveDate>,
    /// Gel des montants, borne incluse.
    pub amounts_through: Option<NaiveDate>,
}

/// Le niveau d'un gel. L'ordre des variantes est celui de la sévérité : `Full`
/// est le plus strict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FreezeLevel {
    /// Gel complet : l'écriture est en lecture seule.
    Full,
    /// Gel des montants : seuls les attributs restent modifiables.
    Amounts,
}

impl FreezeLevel {
    /// La valeur exposée par l'API (`details.level`) : `"full"` ou `"amounts"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Amounts => "amounts",
        }
    }
}

/// Le niveau de gel d'un compte à une date, et la borne qui s'applique :
/// `Full` si `date ≤ full_through`, sinon `Amounts` si `date ≤ amounts_through`,
/// sinon rien. Seuil **inclusif**.
pub fn level_at(freeze: &AccountFreeze, date: NaiveDate) -> Option<(FreezeLevel, NaiveDate)> {
    if let Some(full) = freeze.full_through
        && date <= full
    {
        return Some((FreezeLevel::Full, full));
    }
    if let Some(amounts) = freeze.amounts_through
        && date <= amounts
    {
        return Some((FreezeLevel::Amounts, amounts));
    }
    None
}

/// Ce qui gèle une écriture : le compte, son numéro, le niveau et la borne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrozenBy {
    pub account_id: i64,
    pub account_number: String,
    pub level: FreezeLevel,
    pub through: NaiveDate,
}

/// Le gel d'une écriture datée `date` dont les lignes portent les comptes
/// `comptes` (`(identifiant, numéro, bornes)`, doublons admis) : le niveau le
/// **plus strict** (`Full` avant `Amounts`) et, à niveau égal, le compte au plus
/// petit numéro (ordre des chaînes `accounts.number`), puis au plus petit
/// identifiant — un résultat déterministe. `None` si aucun compte n'est gelé à
/// cette date.
pub fn entry_freeze(date: NaiveDate, comptes: &[(i64, String, AccountFreeze)]) -> Option<FrozenBy> {
    comptes
        .iter()
        .filter_map(|(id, number, freeze)| {
            level_at(freeze, date).map(|(level, through)| (level, number, *id, through))
        })
        .min_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)))
        .map(|(level, number, account_id, through)| FrozenBy {
            account_id,
            account_number: number.clone(),
            level,
            through,
        })
}

/// Un geste sur une écriture, tel que le gel le juge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryGesture {
    /// Création d'une écriture.
    Create,
    /// Modification de la date, d'un compte, d'un montant ou de la partie en
    /// devise d'une ligne, ou du nombre ou de l'ordre des lignes.
    ChangeAmounts,
    /// Modification des seuls attributs : journal, libellé, comptes
    /// analytiques — ou aucune modification.
    ChangeAttributes,
    /// Suppression d'une écriture.
    Delete,
}

/// Le gel de niveau `level` refuse-t-il le geste ? `Full` refuse les quatre ;
/// `Amounts` refuse `Create`, `ChangeAmounts` et `Delete`, et admet
/// `ChangeAttributes`.
pub fn refuses(level: FreezeLevel, gesture: EntryGesture) -> bool {
    match level {
        FreezeLevel::Full => true,
        FreezeLevel::Amounts => gesture != EntryGesture::ChangeAttributes,
    }
}

/// La partie « montants » d'une ligne, telle que le gel la compare : compte,
/// débit, crédit et partie en devise (montant, cours, provenance). Les montants
/// se comparent **en valeur** (`1.0 == 1.00`). Le compte analytique n'en fait
/// pas partie : c'est un attribut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineAmounts<'a> {
    pub account_id: i64,
    pub debit: Decimal,
    pub credit: Decimal,
    /// `(montant en devise, cours, provenance)` ; `None` pour une ligne en
    /// devise principale.
    pub foreign: Option<(Decimal, Option<Decimal>, Option<&'a str>)>,
}

/// Classe la modification d'une écriture : `ChangeAttributes` si la date, le
/// nombre de lignes et, ligne à ligne **dans l'ordre**, le compte, le débit, le
/// crédit et la partie en devise sont identiques ; sinon `ChangeAmounts`.
///
/// ⚠️ **Choix conservateur** : des lignes identiques dans un autre ordre
/// comptent comme `ChangeAmounts` — l'ordre fait partie de l'écriture telle
/// qu'elle se lit, et une comparaison en multiensemble ouvrirait une porte que
/// rien n'exige.
///
/// Le **journal**, le libellé et les comptes analytiques n'entrent pas dans la
/// comparaison : ce sont des attributs (registre, C-1b-8).
pub fn classify_update(
    before_date: NaiveDate,
    before: &[LineAmounts<'_>],
    after_date: NaiveDate,
    after: &[LineAmounts<'_>],
) -> EntryGesture {
    if before_date == after_date && before == after {
        EntryGesture::ChangeAttributes
    } else {
        EntryGesture::ChangeAmounts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    const BORNE: (i32, u32, u32) = (2026, 3, 31);

    fn borne() -> NaiveDate {
        d(BORNE.0, BORNE.1, BORNE.2)
    }

    fn complet() -> AccountFreeze {
        AccountFreeze {
            full_through: Some(borne()),
            amounts_through: None,
        }
    }

    fn montants() -> AccountFreeze {
        AccountFreeze {
            full_through: None,
            amounts_through: Some(borne()),
        }
    }

    /// Le seuil est inclusif, et la borne rendue est celle qui s'applique.
    #[test]
    fn level_at_is_inclusive_on_both_levels() {
        let veille = d(2026, 3, 30);
        let lendemain = d(2026, 4, 1);
        assert_eq!(
            level_at(&complet(), veille),
            Some((FreezeLevel::Full, borne()))
        );
        assert_eq!(
            level_at(&complet(), borne()),
            Some((FreezeLevel::Full, borne()))
        );
        assert_eq!(level_at(&complet(), lendemain), None);
        assert_eq!(
            level_at(&montants(), borne()),
            Some((FreezeLevel::Amounts, borne()))
        );
        assert_eq!(level_at(&montants(), lendemain), None);
        assert_eq!(level_at(&AccountFreeze::default(), veille), None);
    }

    /// Les deux bornes posées : le complet jusqu'à sa borne, les montants
    /// au-delà jusqu'à la leur.
    #[test]
    fn level_at_with_both_bounds() {
        let f = AccountFreeze {
            full_through: Some(d(2025, 12, 31)),
            amounts_through: Some(d(2026, 3, 31)),
        };
        assert_eq!(
            level_at(&f, d(2025, 12, 31)),
            Some((FreezeLevel::Full, d(2025, 12, 31)))
        );
        assert_eq!(
            level_at(&f, d(2026, 1, 1)),
            Some((FreezeLevel::Amounts, d(2026, 3, 31)))
        );
        assert_eq!(level_at(&f, d(2026, 4, 1)), None);
    }

    /// La table complète : deux niveaux × quatre gestes × date avant, à et
    /// après la borne.
    #[test]
    fn the_full_table_of_levels_gestures_and_dates() {
        use EntryGesture::*;
        let gestes = [Create, ChangeAmounts, ChangeAttributes, Delete];
        for (freeze, niveau) in [
            (complet(), FreezeLevel::Full),
            (montants(), FreezeLevel::Amounts),
        ] {
            for date in [d(2026, 3, 30), borne(), d(2026, 4, 1)] {
                let gel = level_at(&freeze, date);
                for geste in gestes {
                    let refuse = gel.is_some_and(|(l, _)| refuses(l, geste));
                    let attendu = date <= borne()
                        && (niveau == FreezeLevel::Full || geste != ChangeAttributes);
                    assert_eq!(refuse, attendu, "{niveau:?} {date} {geste:?}");
                }
            }
        }
    }

    /// Deux comptes gelés à des niveaux différents : le plus strict l'emporte ;
    /// à niveau égal, le plus petit numéro, puis le plus petit identifiant.
    #[test]
    fn entry_freeze_takes_the_strictest_then_the_smallest_number() {
        let comptes = vec![
            (1, "1020".to_string(), montants()),
            (2, "3000".to_string(), complet()),
            (3, "6000".to_string(), AccountFreeze::default()),
        ];
        let gel = entry_freeze(borne(), &comptes).unwrap();
        assert_eq!(gel.account_id, 2);
        assert_eq!(gel.account_number, "3000");
        assert_eq!(gel.level, FreezeLevel::Full);
        assert_eq!(gel.through, borne());

        let egaux = vec![
            (9, "2000".to_string(), montants()),
            (4, "1100".to_string(), montants()),
            (5, "1100".to_string(), montants()),
        ];
        let gel = entry_freeze(borne(), &egaux).unwrap();
        assert_eq!((gel.account_id, gel.level), (4, FreezeLevel::Amounts));
        assert_eq!(entry_freeze(d(2026, 4, 1), &comptes), None);
        assert_eq!(entry_freeze(borne(), &[]), None);
    }

    fn ligne(account_id: i64, debit: Decimal, credit: Decimal) -> LineAmounts<'static> {
        LineAmounts {
            account_id,
            debit,
            credit,
            foreign: None,
        }
    }

    /// Chaque champ qui change rend `ChangeAmounts` ; rien de ce qu'on compare
    /// ne change → `ChangeAttributes` (le journal, le libellé et les projets
    /// n'entrent pas dans la comparaison).
    #[test]
    fn classify_update_each_field() {
        let date = borne();
        let base = vec![ligne(1, dec!(100), dec!(0)), ligne(2, dec!(0), dec!(100))];
        assert_eq!(
            classify_update(date, &base, date, &base),
            EntryGesture::ChangeAttributes
        );
        // Montants en valeur : 100 == 100.00.
        let echelle = vec![
            ligne(1, dec!(100.00), dec!(0)),
            ligne(2, dec!(0), dec!(100.00)),
        ];
        assert_eq!(
            classify_update(date, &base, date, &echelle),
            EntryGesture::ChangeAttributes
        );
        // La date.
        assert_eq!(
            classify_update(date, &base, d(2026, 3, 30), &base),
            EntryGesture::ChangeAmounts
        );
        // Le compte.
        let compte = vec![ligne(3, dec!(100), dec!(0)), ligne(2, dec!(0), dec!(100))];
        assert_eq!(
            classify_update(date, &base, date, &compte),
            EntryGesture::ChangeAmounts
        );
        // Le débit et le crédit.
        let montant = vec![ligne(1, dec!(90), dec!(0)), ligne(2, dec!(0), dec!(90))];
        assert_eq!(
            classify_update(date, &base, date, &montant),
            EntryGesture::ChangeAmounts
        );
        // Une ligne de plus.
        let mut plus = base.clone();
        plus.push(ligne(4, dec!(0), dec!(0)));
        assert_eq!(
            classify_update(date, &base, date, &plus),
            EntryGesture::ChangeAmounts
        );
        // Le même multiensemble dans un autre ordre : choix conservateur.
        let inverse = vec![base[1], base[0]];
        assert_eq!(
            classify_update(date, &base, date, &inverse),
            EntryGesture::ChangeAmounts
        );
        // La partie en devise : montant, cours, provenance.
        let devise = |m: Decimal, c: Decimal, s: &'static str| {
            vec![
                LineAmounts {
                    foreign: Some((m, Some(c), Some(s))),
                    ..base[0]
                },
                base[1],
            ]
        };
        let ref_devise = devise(dec!(95), dec!(1.05), "afc");
        assert_eq!(
            classify_update(
                date,
                &ref_devise,
                date,
                &devise(dec!(95), dec!(1.05), "afc")
            ),
            EntryGesture::ChangeAttributes
        );
        for autre in [
            devise(dec!(96), dec!(1.05), "afc"),
            devise(dec!(95), dec!(1.06), "afc"),
            devise(dec!(95), dec!(1.05), "manual"),
            base.clone(),
        ] {
            assert_eq!(
                classify_update(date, &ref_devise, date, &autre),
                EntryGesture::ChangeAmounts
            );
        }
    }

    #[test]
    fn level_names_are_those_of_the_api() {
        assert_eq!(FreezeLevel::Full.as_str(), "full");
        assert_eq!(FreezeLevel::Amounts.as_str(), "amounts");
    }
}
