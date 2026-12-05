//! Le gel de compte — **la décision pure** (Story 88-1b, AC-1).
//!
//! Un compte porte jusqu'à deux bornes (Story 88-1a,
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
        FreezeLevel::Amounts => gesture != Gesture::OtherAttributes,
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
        Gesture::OtherAttributes
    } else {
        Gesture::Amounts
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

    /// Les gels de compte d'un état : deux niveaux × date avant, à et après la
    /// borne, jugés par la table (`writer_refusal`, construite sur
    /// `verdict_of`) sur les trois gestes (Story 88-2 : repris du test de
    /// `refuses`, supprimée).
    #[test]
    fn the_full_table_of_levels_gestures_and_dates() {
        for (freeze, niveau) in [
            (complet(), FreezeLevel::Full),
            (montants(), FreezeLevel::Amounts),
        ] {
            for date in [d(2026, 3, 30), borne(), d(2026, 4, 1)] {
                let faits = GelFacts {
                    accounts: vec![(7, "1000".to_string(), freeze)],
                    ..GelFacts::default()
                };
                let gels = gels_from_facts(
                    &faits,
                    EtatEcriture {
                        date,
                        account_ids: &[7],
                    },
                );
                for geste in GESTES {
                    let refuse = writer_refusal(&gels, geste).is_some();
                    let attendu = date <= borne()
                        && (niveau == FreezeLevel::Full || geste == Gesture::Amounts);
                    assert_eq!(refuse, attendu, "{niveau:?} {date} {geste:?}");
                }
            }
        }
    }

    /// Story 88-2 (AC-1) — `entry_freeze` rend au plus un gel par niveau, du
    /// plus strict au moins strict ; à niveau égal, le plus petit numéro, puis
    /// le plus petit identifiant.
    #[test]
    fn entry_freeze_gives_one_freeze_per_level() {
        let comptes = vec![
            (1, "1020".to_string(), montants()),
            (2, "3000".to_string(), complet()),
            (3, "6000".to_string(), AccountFreeze::default()),
            (8, "1010".to_string(), montants()),
        ];
        let gels = entry_freeze(borne(), &comptes);
        assert_eq!(gels.len(), 2, "{gels:?}");
        assert_eq!(
            (gels[0].account_id, gels[0].account_number.as_str()),
            (2, "3000")
        );
        assert_eq!(gels[0].level, FreezeLevel::Full);
        assert_eq!(gels[0].through, borne());
        assert_eq!(
            (gels[1].account_id, gels[1].level),
            (8, FreezeLevel::Amounts),
            "le plus petit numéro des comptes gelés en montants"
        );

        let egaux = vec![
            (9, "2000".to_string(), montants()),
            (4, "1100".to_string(), montants()),
            (5, "1100".to_string(), montants()),
        ];
        let gels = entry_freeze(borne(), &egaux);
        assert_eq!(gels.len(), 1);
        assert_eq!(
            (gels[0].account_id, gels[0].level),
            (4, FreezeLevel::Amounts)
        );
        assert!(entry_freeze(d(2026, 4, 1), &comptes).is_empty());
        assert!(entry_freeze(borne(), &[]).is_empty());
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
            Gesture::OtherAttributes
        );
        // Montants en valeur : 100 == 100.00.
        let echelle = vec![
            ligne(1, dec!(100.00), dec!(0)),
            ligne(2, dec!(0), dec!(100.00)),
        ];
        assert_eq!(
            classify_update(date, &base, date, &echelle),
            Gesture::OtherAttributes
        );
        // La date.
        assert_eq!(
            classify_update(date, &base, d(2026, 3, 30), &base),
            Gesture::Amounts
        );
        // Le compte.
        let compte = vec![ligne(3, dec!(100), dec!(0)), ligne(2, dec!(0), dec!(100))];
        assert_eq!(
            classify_update(date, &base, date, &compte),
            Gesture::Amounts
        );
        // Le débit et le crédit.
        let montant = vec![ligne(1, dec!(90), dec!(0)), ligne(2, dec!(0), dec!(90))];
        assert_eq!(
            classify_update(date, &base, date, &montant),
            Gesture::Amounts
        );
        // Une ligne de plus.
        let mut plus = base.clone();
        plus.push(ligne(4, dec!(0), dec!(0)));
        assert_eq!(
            classify_update(date, &base, date, &plus),
            Gesture::Amounts
        );
        // Le même multiensemble dans un autre ordre : choix conservateur.
        let inverse = vec![base[1], base[0]];
        assert_eq!(
            classify_update(date, &base, date, &inverse),
            Gesture::Amounts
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
            Gesture::OtherAttributes
        );
        for autre in [
            devise(dec!(96), dec!(1.05), "afc"),
            devise(dec!(95), dec!(1.06), "afc"),
            devise(dec!(95), dec!(1.05), "manual"),
            base.clone(),
        ] {
            assert_eq!(
                classify_update(date, &ref_devise, date, &autre),
                Gesture::Amounts
            );
        }
    }

    // -----------------------------------------------------------------------
    // Story 88-2 — la table, le rang, la combinaison, les deux lectrices
    // -----------------------------------------------------------------------

    const GESTES: [Gesture; 3] = [
        Gesture::Amounts,
        Gesture::VatAttributes,
        Gesture::OtherAttributes,
    ];

    fn lendemain() -> NaiveDate {
        d(2026, 4, 1)
    }

    fn exercice_clos() -> Gel {
        Gel::FiscalYearClosed {
            fiscal_year_name: None,
        }
    }

    fn exercice_posterieur() -> Gel {
        Gel::LaterFiscalYearClosed {
            fiscal_year_id: 42,
            fiscal_year_name: "2027".into(),
        }
    }

    fn decompte() -> Gel {
        Gel::VatReturnFiled {
            period_start: d(2026, 1, 1),
            period_end: d(2026, 3, 31),
        }
    }

    fn gel_complet_de(account_id: i64, numero: &str) -> Gel {
        Gel::AccountFrozenFull {
            account_id,
            account_number: numero.into(),
            through: borne(),
        }
    }

    fn gel_montants_de(account_id: i64, numero: &str) -> Gel {
        Gel::AccountFrozenAmounts {
            account_id,
            account_number: numero.into(),
            through: borne(),
        }
    }

    fn gel_complet(numero: &str) -> Gel {
        gel_complet_de(1, numero)
    }

    fn gel_montants(numero: &str) -> Gel {
        gel_montants_de(2, numero)
    }

    fn verrou() -> Gel {
        Gel::PeriodLocked { through: borne() }
    }

    /// Les six gels, dans l'ordre du rang.
    fn six_gels() -> Vec<Gel> {
        vec![
            exercice_clos(),
            exercice_posterieur(),
            decompte(),
            gel_complet("1000"),
            verrou(),
            gel_montants("1100"),
        ]
    }

    /// AC-1 — la table de la conception, ligne à ligne : six gels × trois
    /// gestes, dix-huit cases.
    #[test]
    fn verdict_of_the_eighteen_cells() {
        #[derive(Clone, Copy)]
        enum A {
            Permis,
            Accuse,
            Refuse,
        }
        use A::*;
        let table = [
            (exercice_clos(), [Refuse, Refuse, Accuse]),
            (exercice_posterieur(), [Refuse, Refuse, Accuse]),
            (decompte(), [Refuse, Refuse, Permis]),
            (gel_complet("1000"), [Refuse, Refuse, Refuse]),
            (verrou(), [Refuse, Accuse, Accuse]),
            (gel_montants("1100"), [Refuse, Permis, Permis]),
        ];
        let mut cases = 0;
        for (gel, attendus) in &table {
            for (geste, attendu) in GESTES.iter().zip(attendus) {
                let attendu = match attendu {
                    Permis => Verdict::Allowed,
                    Accuse => Verdict::NeedsAcknowledgement(gel.clone()),
                    Refuse => Verdict::Refused(gel.clone()),
                };
                assert_eq!(verdict_of(gel, *geste), attendu, "{gel:?} {geste:?}");
                cases += 1;
            }
        }
        assert_eq!(cases, 18);
    }

    /// AC-1 — le rang, du plus strict au moins strict, est l'ordre de
    /// `six_gels` ; `edit_permission` rend `freezes` dans cet ordre, quel que
    /// soit l'ordre reçu.
    #[test]
    fn the_rank_orders_the_freezes() {
        let gels = six_gels();
        for w in gels.windows(2) {
            assert!(w[0].rank() < w[1].rank(), "{:?} avant {:?}", w[0], w[1]);
        }
        let mut melange = gels.clone();
        melange.reverse();
        assert_eq!(edit_permission(&melange).freezes, gels);
    }

    /// AC-1 — deux gels : le verdict le plus strict ; à verdict égal, la cause
    /// du rang le plus strict.
    #[test]
    fn edit_permission_combines_two_freezes() {
        // Verrou de période et gel des montants : montants refusés par le
        // verrou (rang), attributs avec accusé (verrou).
        let p = edit_permission(&[gel_montants("1100"), verrou()]);
        assert_eq!(p.amounts, Verdict::Refused(verrou()));
        assert_eq!(p.vat_attributes, Verdict::NeedsAcknowledgement(verrou()));
        assert_eq!(p.other_attributes, Verdict::NeedsAcknowledgement(verrou()));
        assert_eq!(p.freezes, vec![verrou(), gel_montants("1100")]);

        // Exercice clos et gel complet : autres attributs refusés par le gel
        // complet (verdict le plus strict), non par l'exercice (accusé).
        let p = edit_permission(&[exercice_clos(), gel_complet("1000")]);
        assert_eq!(p.amounts, Verdict::Refused(exercice_clos()));
        assert_eq!(p.vat_attributes, Verdict::Refused(exercice_clos()));
        assert_eq!(p.other_attributes, Verdict::Refused(gel_complet("1000")));

        // Aucun gel : tout est permis.
        let p = edit_permission(&[]);
        for geste in GESTES {
            assert_eq!(*p.verdict(geste), Verdict::Allowed);
        }
        assert!(p.freezes.is_empty());
    }

    /// AC-1 — trois gels à la fois.
    #[test]
    fn edit_permission_combines_three_freezes() {
        let p = edit_permission(&[gel_montants("1100"), verrou(), gel_complet("1000")]);
        assert_eq!(p.amounts, Verdict::Refused(gel_complet("1000")));
        assert_eq!(p.vat_attributes, Verdict::Refused(gel_complet("1000")));
        assert_eq!(p.other_attributes, Verdict::Refused(gel_complet("1000")));
        assert_eq!(
            p.freezes,
            vec![gel_complet("1000"), verrou(), gel_montants("1100")]
        );
        let p = edit_permission(&[gel_montants("1100"), decompte(), verrou()]);
        assert_eq!(p.amounts, Verdict::Refused(decompte()));
        assert_eq!(p.vat_attributes, Verdict::Refused(decompte()));
        assert_eq!(p.other_attributes, Verdict::NeedsAcknowledgement(verrou()));
    }

    /// AC-1 bis — pour un écrivain, tout verdict autre que `Allowed` est un
    /// refus, et la cause se choisit au rang, puis à l'indice.
    #[test]
    fn writer_refusal_takes_the_first_by_rank_then_index() {
        assert_eq!(writer_refusal(&[], Gesture::Amounts), None);
        assert_eq!(
            writer_refusal(&[gel_montants("1100")], Gesture::OtherAttributes),
            None
        );
        assert_eq!(
            writer_refusal(&[verrou()], Gesture::OtherAttributes),
            Some(0),
            "un accusé vaut refus pour l'écrivain"
        );
        // Tranche « avant » puis « après » d'un `PUT` : l'ancienne date sous
        // le verrou, l'état « après » sous gel complet → le gel complet (rang).
        let tranche = [verrou(), gel_complet("1100")];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(1));
        // À rang égal, l'état « avant » d'abord.
        let tranche = [gel_complet("1000"), gel_complet("1100")];
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(0));
        // Sous gel des montants seul, un attribut passe.
        let tranche = [gel_montants("1000"), gel_montants("1100")];
        assert_eq!(writer_refusal(&tranche, Gesture::OtherAttributes), None);
        assert_eq!(writer_refusal(&tranche, Gesture::Amounts), Some(0));
    }

    /// AC-1 bis, AC-9 — l'écart assumé : exercice clos et gel complet, geste
    /// `OtherAttributes` : `FiscalYearClosed` pour l'écrivain (rang),
    /// `AccountFrozenFull` pour l'écran (verdict le plus strict). Pour
    /// `Amounts`, les deux causes coïncident toujours.
    #[test]
    fn writer_refusal_and_edit_permission_differ_only_where_assumed() {
        let gels = [gel_complet("1000"), exercice_clos()];
        let i = writer_refusal(&gels, Gesture::OtherAttributes).unwrap();
        assert_eq!(gels[i], exercice_clos());
        assert_eq!(
            edit_permission(&gels).other_attributes,
            Verdict::Refused(gel_complet("1000"))
        );
        for a in six_gels() {
            for b in six_gels() {
                let gels = [a.clone(), b.clone()];
                let i = writer_refusal(&gels, Gesture::Amounts).unwrap();
                assert_eq!(
                    edit_permission(&gels).amounts,
                    Verdict::Refused(gels[i].clone()),
                    "{a:?} {b:?}"
                );
            }
        }
    }

    /// AC-3 — l'appel précoce, sur les seuls gels d'exercice, rend la même
    /// cause que l'appel complet, pour les trois gestes ; et l'appel précoce
    /// sur `OtherAttributes` (le `PUT`, dont le vrai geste n'est pas encore
    /// connu) rend la cause de l'appel complet sur chacun des trois gestes.
    #[test]
    fn the_early_call_gives_the_same_cause_as_the_full_call() {
        let autres = [
            decompte(),
            gel_complet("1000"),
            verrou(),
            gel_montants("1100"),
        ];
        for exercice in [vec![exercice_clos()], vec![exercice_posterieur()]] {
            let mut complet = autres.to_vec();
            complet.extend(exercice.iter().cloned());
            for geste in GESTES {
                let precoce = writer_refusal(&exercice, geste).map(|i| exercice[i].clone());
                let tout = writer_refusal(&complet, geste).map(|i| complet[i].clone());
                assert!(precoce.is_some(), "un gel d'exercice n'est jamais permis");
                assert_eq!(precoce, tout, "{geste:?}");
                let precoce_put = writer_refusal(&exercice, Gesture::OtherAttributes)
                    .map(|i| exercice[i].clone());
                assert_eq!(precoce_put, tout, "PUT {geste:?}");
            }
        }
    }

    /// AC-2 — `gels_from_facts` juge chaque état à sa date et sur ses comptes,
    /// jamais sur le produit des deux : le compte non gelé daté avant la borne
    /// (avant), le compte gelé daté après elle (après) — aucun gel.
    #[test]
    fn gels_from_facts_judges_each_state_without_cross_product() {
        let faits = GelFacts {
            accounts: vec![
                (1, "1000".to_string(), AccountFreeze::default()),
                (2, "1100".to_string(), complet()),
            ],
            ..GelFacts::default()
        };
        let avant = gels_from_facts(
            &faits,
            EtatEcriture {
                date: d(2026, 3, 1),
                account_ids: &[1],
            },
        );
        let apres = gels_from_facts(
            &faits,
            EtatEcriture {
                date: lendemain(),
                account_ids: &[2],
            },
        );
        assert!(avant.is_empty() && apres.is_empty(), "{avant:?} {apres:?}");
        // L'état « avant » gelé seul.
        let avant = gels_from_facts(
            &faits,
            EtatEcriture {
                date: d(2026, 3, 1),
                account_ids: &[2],
            },
        );
        assert_eq!(avant, vec![gel_complet_de(2, "1100")]);
    }

    /// AC-2 — tous les faits : exercice clos (nom facultatif), exercice
    /// postérieur clos, décompte déposé (inerte), comptes, verrou ; le verrou
    /// et les gels de compte seulement si la date est au plus leur borne ; les
    /// comptes hors de l'état n'y comptent pas.
    #[test]
    fn gels_from_facts_builds_every_freeze() {
        let faits = GelFacts {
            fiscal_year: Some(FiscalYearFact {
                closed: true,
                name: Some("2026".into()),
            }),
            later_closed: Some((42, "2027".into())),
            books_locked_through: Some(borne()),
            accounts: vec![
                (1, "1000".to_string(), complet()),
                (2, "1100".to_string(), montants()),
                (3, "9999".to_string(), complet()),
            ],
            vat_returns_filed: vec![(d(2026, 1, 1), d(2026, 3, 31))],
        };
        let gels = gels_from_facts(
            &faits,
            EtatEcriture {
                date: borne(),
                account_ids: &[1, 2],
            },
        );
        assert_eq!(
            gels,
            vec![
                Gel::FiscalYearClosed {
                    fiscal_year_name: Some("2026".into())
                },
                exercice_posterieur(),
                decompte(),
                gel_complet_de(1, "1000"),
                verrou(),
                gel_montants_de(2, "1100"),
            ]
        );
        let ouvert = GelFacts {
            fiscal_year: Some(FiscalYearFact {
                closed: false,
                name: None,
            }),
            later_closed: None,
            ..faits
        };
        let gels = gels_from_facts(
            &ouvert,
            EtatEcriture {
                date: lendemain(),
                account_ids: &[1, 2],
            },
        );
        assert!(gels.is_empty(), "{gels:?}");
    }

    /// AC-6 — le code et l'étiquette de chaque cause, écrits une fois.
    #[test]
    fn codes_and_labels_of_the_causes() {
        let attendus = [
            (exercice_clos(), "FISCAL_YEAR_CLOSED", None),
            (
                Gel::FiscalYearClosed {
                    fiscal_year_name: Some("2025".into()),
                },
                "FISCAL_YEAR_CLOSED",
                Some("2025"),
            ),
            (
                exercice_posterieur(),
                "LATER_FISCAL_YEAR_CLOSED",
                Some("2027"),
            ),
            (decompte(), "VAT_RETURN_FILED", None),
            (gel_complet("1000"), "ACCOUNT_FROZEN_FULL", Some("1000")),
            (verrou(), "PERIOD_LOCKED", Some("2026-03-31")),
            (gel_montants("1100"), "ACCOUNT_FROZEN_AMOUNTS", Some("1100")),
        ];
        for (gel, code, label) in attendus {
            assert_eq!(gel.code(), code);
            assert_eq!(gel.label().as_deref(), label, "{gel:?}");
        }
    }

    #[test]
    fn level_names_are_those_of_the_api() {
        assert_eq!(FreezeLevel::Full.as_str(), "full");
        assert_eq!(FreezeLevel::Amounts.as_str(), "amounts");
    }
}
