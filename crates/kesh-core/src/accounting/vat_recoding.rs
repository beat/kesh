//! Le recodage des lignes sans code TVA — les règles pures (Story 82-3b, AC-1 ;
//! conception TVA § 1.3, § 8 points 2 et 4).
//!
//! Le recodage liste, sur une période et des comptes choisis, les lignes
//! d'écriture **sans code TVA** et le code que Kesh propose (le défaut du
//! compte, ou son équivalent pour la méthode de l'année, par
//! [`super::vat_lines::proposer_code`]), puis pose par lots les codes que
//! l'utilisateur confirme, par le geste « attributs de ligne » (Story 82-2a).
//! Ce module ne porte que ce qui se juge sans lire la base :
//!
//! - [`attribuer_groupes`] — le groupe d'une ligne codée, **la règle du groupe
//!   par code** de la saisie (`groupFor` de 81-5a), sans jamais rejoindre le
//!   groupe d'une ligne de TVA sans base (ce serait l'appariement, Story 82-4) ;
//! - [`raison_d_ecriture`] — ce qui, à la date d'une écriture, retient **toute**
//!   proposition sur ses lignes ;
//! - [`classer_candidate`] — pourquoi une ligne n'a pas de proposition.
//!
//! La lecture, l'aperçu et la boucle du lot vivent dans `kesh-db`
//! (`repositories::vat_recoding`) ; les formes JSON dans `kesh-api`
//! (`routes::vat_recoding`) — choix C-82-3b-17.

use std::collections::{BTreeSet, HashMap};

use super::vat_codes::VatMethod;
use super::vat_lines::{EntreeProposition, Proposition, VatLineRole};
use super::vat_settings::{StatutTva, VatConsideration};

/// Le plus grand numéro de groupe (contrainte `chk_jel_vat_group`, 1 à 999).
pub const GROUPE_MAX: i16 = 999;

/// Une ligne **déjà codée** de l'écriture, telle que l'attribution des groupes
/// la lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneCodee {
    pub code_id: i64,
    pub role: VatLineRole,
    pub group: i16,
}

/// Aucun numéro de groupe libre (1 à 999) dans l'écriture. Inatteignable en
/// pratique : une écriture porte au plus 500 lignes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepassementGroupes;

/// Le groupe de chaque ligne **neuve** `(line_id, code_id)` d'une écriture
/// (AC-1, C-82-3b-4) — la règle du « groupe par code » de la saisie (81-5a,
/// AC-4, `groupFor`) :
///
/// 1. le **plus petit groupe porté par une ligne de base** (rôle non `tax`) de
///    son code dans l'écriture ;
/// 2. sinon le groupe déjà attribué, dans cet appel, à une ligne neuve du même
///    code (deux bases au même code partagent une ligne de TVA, conception
///    § 1.3) ;
/// 3. sinon le **plus petit numéro libre** de 1 à 999 : porté par aucune
///    ligne de l'écriture — ligne `tax` comprise, quel que soit son code — ni
///    déjà attribué dans l'appel.
///
/// ⛔ Une ligne neuve ne rejoint **jamais** le groupe d'une ligne `tax` sans
/// base : lier une base à une ligne de TVA est l'appariement (conception § 8,
/// point 3), avec son contrôle base × taux — Story 82-4.
///
/// Rend les groupes dans l'ordre de `nouvelles` ; aucun numéro libre →
/// [`DepassementGroupes`].
pub fn attribuer_groupes(
    existantes: &[LigneCodee],
    nouvelles: &[(i64, i64)],
) -> Result<Vec<(i64, i16)>, DepassementGroupes> {
    let mut pris: BTreeSet<i16> = existantes.iter().map(|l| l.group).collect();
    let mut par_code: HashMap<i64, i16> = HashMap::new();
    for l in existantes.iter().filter(|l| !l.role.is_tax()) {
        par_code
            .entry(l.code_id)
            .and_modify(|g| *g = (*g).min(l.group))
            .or_insert(l.group);
    }
    let mut out = Vec::with_capacity(nouvelles.len());
    for &(line_id, code_id) in nouvelles {
        let groupe = match par_code.get(&code_id) {
            Some(g) => *g,
            None => {
                let libre = (1..=GROUPE_MAX)
                    .find(|g| !pris.contains(g))
                    .ok_or(DepassementGroupes)?;
                pris.insert(libre);
                par_code.insert(code_id, libre);
                libre
            }
        };
        out.push((line_id, groupe));
    }
    Ok(out)
}

/// Pourquoi une ligne candidate n'a pas de proposition (AC-1, AC-2). **Une**
/// énumération, lue par la liste (`proposal.reason`) et par l'application
/// (refus `VAT_RECODING_*`, AC-4 pas 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaisonSansProposition {
    /// Le compte ne porte aucun code par défaut.
    NoDefault,
    /// La société n'est pas assujettie à la date (seul un défaut hors champ ou
    /// une vente sans catégorie se propose, jamais un équivalent).
    NotAssessed,
    /// Le défaut est inactif ou non valide pour la méthode, sans équivalent
    /// actif et valide.
    DefaultNotValid,
    /// L'année est décomptée selon les contre-prestations **reçues** : la TVA
    /// naît du règlement (C-82-3b-11).
    ReceivedMode,
    /// TDFN ou taux forfaitaire, et l'écriture porte une ligne sur un compte
    /// de TVA : tenue « en effective », elle se corrige d'abord (C-82-3b-12).
    NetRateVatLine,
    /// L'écriture porte une ligne sur un compte de TVA **sans code** : sa base
    /// et sa TVA se rattachent ensemble par l'appariement (Story 82-4,
    /// C-82-3b-15).
    VatLineToPair,
    /// L'écriture porte au moins une ligne codée : une ligne laissée sans code
    /// est un choix de la saisie (part non déductible, C-82-3b-13).
    EntryPartlyCoded,
}

impl RaisonSansProposition {
    /// Les sept raisons, dans l'ordre de déclaration.
    pub const ALL: [RaisonSansProposition; 7] = [
        Self::NoDefault,
        Self::NotAssessed,
        Self::DefaultNotValid,
        Self::ReceivedMode,
        Self::NetRateVatLine,
        Self::VatLineToPair,
        Self::EntryPartlyCoded,
    ];

    /// Représentation JSON (`proposal.reason`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NoDefault => "NO_DEFAULT",
            Self::NotAssessed => "NOT_ASSESSED",
            Self::DefaultNotValid => "DEFAULT_NOT_VALID",
            Self::ReceivedMode => "RECEIVED_MODE",
            Self::NetRateVatLine => "NET_RATE_VAT_LINE",
            Self::VatLineToPair => "VAT_LINE_TO_PAIR",
            Self::EntryPartlyCoded => "ENTRY_PARTLY_CODED",
        }
    }
}

/// Ce que [`raison_d_ecriture`] lit d'une écriture (toutes ses lignes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaitsEcriture {
    /// Au moins une ligne porte un code TVA.
    pub porte_une_ligne_codee: bool,
    /// Au moins une ligne est passée sur un compte de TVA (codée ou non).
    pub porte_une_ligne_de_compte_de_tva: bool,
    /// Au moins une ligne est passée sur un compte de TVA **sans code**.
    pub porte_une_ligne_de_tva_sans_code: bool,
}

/// Ce qui, à la date de l'écriture, retient **toute** proposition sur ses
/// lignes (AC-1), dans cet ordre :
///
/// 1. [`RaisonSansProposition::ReceivedMode`] — assujettie, année en
///    contre-prestations reçues ;
/// 2. [`RaisonSansProposition::NetRateVatLine`] — assujettie, méthode TDFN ou
///    taux forfaitaire, et une ligne sur un compte de TVA ;
/// 3. [`RaisonSansProposition::VatLineToPair`] — une ligne sur un compte de
///    TVA sans code ;
/// 4. [`RaisonSansProposition::EntryPartlyCoded`] — une ligne codée ;
///
/// sinon `None`. À l'application, les deux premières refusent l'écriture, les
/// deux autres non : le code y est choisi par l'utilisateur.
pub fn raison_d_ecriture(
    statut: &StatutTva,
    faits: &FaitsEcriture,
) -> Option<RaisonSansProposition> {
    if let StatutTva::Assujetti { reglage, .. } = statut {
        if reglage.consideration == VatConsideration::Received {
            return Some(RaisonSansProposition::ReceivedMode);
        }
        if matches!(reglage.method, VatMethod::NetTaxRate | VatMethod::FlatRate)
            && faits.porte_une_ligne_de_compte_de_tva
        {
            return Some(RaisonSansProposition::NetRateVatLine);
        }
    }
    if faits.porte_une_ligne_de_tva_sans_code {
        return Some(RaisonSansProposition::VatLineToPair);
    }
    if faits.porte_une_ligne_codee {
        return Some(RaisonSansProposition::EntryPartlyCoded);
    }
    None
}

/// Pourquoi une ligne candidate n'a pas de proposition (AC-1) — `None` si
/// `proposition` porte un code ; sinon, dans cet ordre :
/// [`RaisonSansProposition::NoDefault`] (aucun défaut de compte),
/// [`RaisonSansProposition::NotAssessed`] (non assujettie à la date),
/// [`RaisonSansProposition::DefaultNotValid`] (défaut inactif ou non valide
/// pour la méthode, sans équivalent actif et valide).
pub fn classer_candidate(
    entree: &EntreeProposition<'_>,
    proposition: &Proposition,
) -> Option<RaisonSansProposition> {
    if proposition.code_id.is_some() {
        return None;
    }
    if entree.defaut.is_none() {
        return Some(RaisonSansProposition::NoDefault);
    }
    if matches!(entree.statut, StatutTva::NonAssujetti { .. }) {
        return Some(RaisonSansProposition::NotAssessed);
    }
    Some(RaisonSansProposition::DefaultNotValid)
}

#[cfg(test)]
#[path = "vat_recoding_tests.rs"]
mod tests;
