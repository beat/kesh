//! Lignes d'écriture codées TVA (Story tva1-4a, #396) — types purs, sans I/O.
//!
//! Une ligne d'écriture peut porter un code TVA, son **rôle** (base ou TVA, et
//! leurs variantes différées du mode « contre-prestations reçues »), le
//! **groupe** qui lie une ligne de TVA à sa base dans l'écriture, et, pour une
//! ligne de TVA sans base dans l'écriture, la **base déclarée** (CHF, positive ;
//! le sens vient du côté de la ligne).
//!
//! Ce module ne déclare que les données ; les contrôles (code existant, rôle
//! cohérent avec le code, base et taux) et la proposition viennent de la story
//! suivante (tva1-4b), qui y ajoute ses fonctions pures. `kesh-db` réutilise ces
//! types sans copie (la colonne `vat_role` se lit en `Option<String>` et se lie
//! par [`VatLineRole::as_str`]).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Rôle TVA d'une ligne d'écriture. Les quatre valeurs sont déclarées dès
/// TVA-1 (principe 7 de la conception) ; les deux différées servent le mode
/// « contre-prestations reçues » (TVA-7) et sont refusées par l'API d'ici là.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VatLineRole {
    /// Ligne de base (chiffre d'affaires ou charge soumis à la TVA).
    Base,
    /// Ligne de TVA (TVA due ou impôt préalable).
    Tax,
    /// Ligne de base, mode « contre-prestations reçues ».
    BaseDeferred,
    /// Ligne de TVA, mode « contre-prestations reçues ».
    TaxDeferred,
}

impl VatLineRole {
    /// Les quatre rôles, dans l'ordre de déclaration.
    pub const ALL: [VatLineRole; 4] =
        [Self::Base, Self::Tax, Self::BaseDeferred, Self::TaxDeferred];

    /// La valeur stockée en base et échangée par l'API (`base`, `tax`,
    /// `base_deferred`, `tax_deferred`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Tax => "tax",
            Self::BaseDeferred => "base_deferred",
            Self::TaxDeferred => "tax_deferred",
        }
    }

    /// `true` pour un rôle de ligne de TVA (`tax`, `tax_deferred`) — seul
    /// rôle qui admet une base déclarée.
    pub fn is_tax(&self) -> bool {
        matches!(self, Self::Tax | Self::TaxDeferred)
    }

    /// `true` pour un rôle du mode « contre-prestations reçues ».
    pub fn is_deferred(&self) -> bool {
        matches!(self, Self::BaseDeferred | Self::TaxDeferred)
    }
}

impl std::str::FromStr for VatLineRole {
    type Err = String;
    /// Lecture **à l'octet** : `Tax` ou `BASE` sont refusés, comme par la
    /// contrainte `chk_jel_vat_role`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .find(|r| r.as_str() == s)
            .copied()
            .ok_or_else(|| format!("VatLineRole inconnu : {s}"))
    }
}

/// Attributs TVA d'une ligne d'écriture. Absent (`None` au champ de la ligne) =
/// ligne sans TVA, qui se comporte exactement comme avant la Story tva1-4a.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineVat {
    /// Le code TVA (`vat_codes.id`).
    pub code_id: i64,
    /// Le rôle de la ligne.
    pub role: VatLineRole,
    /// Le groupe, propre à l'écriture, qui lie une ligne de TVA à sa base
    /// (1 à 999, contrôlé par l'API et par `chk_jel_vat_group`).
    pub group: i16,
    /// Base déclarée d'une ligne de TVA sans base dans l'écriture (CHF,
    /// positive) ; `None` sinon.
    pub base_amount: Option<Decimal>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_str_et_from_str_sont_reciproques_a_l_octet() {
        for r in VatLineRole::ALL {
            assert_eq!(r.as_str().parse::<VatLineRole>(), Ok(r));
        }
        for faux in ["Tax", "BASE", "vat", "", "tax "] {
            assert!(faux.parse::<VatLineRole>().is_err(), "{faux} admis");
        }
    }

    #[test]
    fn roles_de_tva_et_differes() {
        assert!(VatLineRole::Tax.is_tax() && VatLineRole::TaxDeferred.is_tax());
        assert!(!VatLineRole::Base.is_tax() && !VatLineRole::BaseDeferred.is_tax());
        assert!(VatLineRole::BaseDeferred.is_deferred() && VatLineRole::TaxDeferred.is_deferred());
        assert!(!VatLineRole::Base.is_deferred() && !VatLineRole::Tax.is_deferred());
    }
}
