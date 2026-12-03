//! Codes TVA — ce qu'est une opération pour le formulaire de l'AFC (Story tva1-1a).
//!
//! **Un code n'est pas un taux** (conception de la TVA opposable, § 0, principe 2) :
//! le code dit ce qu'est l'opération pour le décompte — son **genre**
//! ([`VatCodeKind`]) et, le cas échéant, son **chiffre** du formulaire
//! (`form_box`) — ; le taux en découle à la date de l'opération par la
//! **catégorie** datée des taux (`rate_category`, table `vat_rates`).
//!
//! Ce module, sans I/O, porte :
//!
//! - les deux énumérations, déclarées **en entier** dès la Story tva1-1a (principe 7 :
//!   aucun epic ultérieur n'aura à élargir la contrainte `CHECK` de la base) ;
//! - la règle de cohérence d'un code, [`valider_code`] (AC-4), que l'API applique à
//!   toute création ou modification ;
//! - le jeu suisse, [`JEU_SUISSE`] (AC-6), et les taux 2018-2023 qui
//!   l'accompagnent, [`TAUX_SUISSES_2018_2023`] (AC-7), installés par
//!   `kesh_db::repositories::vat_codes::install_swiss_set_in_tx`.
//!
//! Les libellés du jeu sont des **clés i18n** (choix C-1-5) : le texte vit dans les
//! catalogues de `kesh-i18n`, non ici.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::fmt;
use std::str::FromStr;

/// Genre d'un code TVA : ce qu'est l'opération pour le formulaire.
///
/// L'ordre de déclaration est celui du tri de `GET /vat-codes` (AC-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatCodeKind {
    /// Chiffre d'affaires : vente imposable, exonérée, exclue, à l'étranger…
    Sale,
    /// Impôt préalable (chiffres 400, 405).
    Purchase,
    /// Impôt sur les acquisitions (art. 45 LTVA).
    Acquisition,
    /// Hors champ de l'impôt (chiffres 900, 910).
    Outside,
    /// Correction de l'impôt préalable (chiffres 410, 415, 420).
    Correction,
}

impl VatCodeKind {
    /// Les cinq genres, dans l'ordre de déclaration.
    pub const ALL: [VatCodeKind; 5] = [
        Self::Sale,
        Self::Purchase,
        Self::Acquisition,
        Self::Outside,
        Self::Correction,
    ];

    /// Représentation persistée et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sale => "sale",
            Self::Purchase => "purchase",
            Self::Acquisition => "acquisition",
            Self::Outside => "outside",
            Self::Correction => "correction",
        }
    }

    /// Les chiffres du formulaire admis pour ce genre (AC-4). Pour `sale`, l'absence
    /// de chiffre est admise en plus (vente imposable, chiffre déduit du taux).
    pub fn form_boxes(&self) -> &'static [u16] {
        match self {
            Self::Sale => &[200, 205, 220, 221, 225, 230, 280],
            Self::Purchase => &[400, 405],
            Self::Acquisition => &[383],
            Self::Outside => &[900, 910],
            Self::Correction => &[410, 415, 420],
        }
    }
}

impl fmt::Display for VatCodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatCodeKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| format!("genre de code TVA inconnu : {s}"))
    }
}

/// Méthode de décompte de la TVA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatMethod {
    /// Méthode effective.
    Effective,
    /// Méthode des taux de la dette fiscale nette (TDFN).
    NetTaxRate,
    /// Méthode des taux forfaitaires.
    FlatRate,
}

impl VatMethod {
    /// Les trois méthodes, dans l'ordre de déclaration.
    pub const ALL: [VatMethod; 3] = [Self::Effective, Self::NetTaxRate, Self::FlatRate];

    /// Représentation persistée et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Effective => "effective",
            Self::NetTaxRate => "net_tax_rate",
            Self::FlatRate => "flat_rate",
        }
    }
}

impl fmt::Display for VatMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatMethod {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|m| m.as_str() == s)
            .ok_or_else(|| format!("méthode de décompte inconnue : {s}"))
    }
}

/// L'ensemble des méthodes pour lesquelles un code est valide (choix C-1-1 : trois
/// booléens en base, `valid_effective`, `valid_net_tax_rate`, `valid_flat_rate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MethodSet {
    /// Valide en méthode effective.
    pub effective: bool,
    /// Valide en méthode TDFN.
    pub net_tax_rate: bool,
    /// Valide en méthode des taux forfaitaires.
    pub flat_rate: bool,
}

impl MethodSet {
    /// La méthode effective seule.
    pub const EFFECTIVE: MethodSet = MethodSet {
        effective: true,
        net_tax_rate: false,
        flat_rate: false,
    };
    /// Les trois méthodes.
    pub const ALL: MethodSet = MethodSet {
        effective: true,
        net_tax_rate: true,
        flat_rate: true,
    };

    /// `true` si le code est valide pour `m`.
    pub fn contains(&self, m: VatMethod) -> bool {
        match m {
            VatMethod::Effective => self.effective,
            VatMethod::NetTaxRate => self.net_tax_rate,
            VatMethod::FlatRate => self.flat_rate,
        }
    }

    /// Ajoute `m` à l'ensemble.
    pub fn insert(&mut self, m: VatMethod) {
        match m {
            VatMethod::Effective => self.effective = true,
            VatMethod::NetTaxRate => self.net_tax_rate = true,
            VatMethod::FlatRate => self.flat_rate = true,
        }
    }

    /// `true` si l'ensemble est vide.
    pub fn is_empty(&self) -> bool {
        !(self.effective || self.net_tax_rate || self.flat_rate)
    }

    /// Les méthodes de l'ensemble, dans l'ordre de déclaration.
    pub fn to_vec(&self) -> Vec<VatMethod> {
        VatMethod::ALL
            .into_iter()
            .filter(|m| self.contains(*m))
            .collect()
    }
}

/// La catégorie de taux qu'aucun code ne peut porter (choix C-1-4, #394) : un régime à
/// 0 % se dit par le genre et le chiffre, jamais par une catégorie de taux nulle.
pub const CATEGORIE_REFUSEE: &str = "exempt";

/// `categorie` est-elle la catégorie refusée, sans égard à la casse ASCII ni aux
/// espaces de bord ? (`"Exempt"`, `" EXEMPT "` le sont.)
pub fn est_categorie_refusee(categorie: &str) -> bool {
    categorie.trim().eq_ignore_ascii_case(CATEGORIE_REFUSEE)
}

/// Ce qui, d'un code TVA, se contrôle sans base (AC-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VatCodeRules<'a> {
    /// Genre.
    pub kind: VatCodeKind,
    /// Chiffre du formulaire, ou aucun.
    pub form_box: Option<u16>,
    /// Catégorie de taux, ou aucune.
    pub rate_category: Option<&'a str>,
    /// Méthodes de validité.
    pub methods: MethodSet,
    /// Part déductible, en pour-cent.
    pub deductible_pct: Decimal,
}

/// Refus de [`valider_code`]. Chaque refus nomme le champ en cause ([`Self::champ`]).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VatCodeRuleError {
    /// Chiffre du formulaire non admis pour ce genre.
    #[error("le chiffre {form_box} du formulaire n'est pas admis pour le genre « {kind} »")]
    FormBoxNotAllowed {
        /// Genre du code.
        kind: VatCodeKind,
        /// Chiffre refusé.
        form_box: u16,
    },
    /// Chiffre absent alors que le genre en exige un.
    #[error("le genre « {0} » exige un chiffre du formulaire")]
    FormBoxRequired(VatCodeKind),
    /// Catégorie de taux absente alors que le code en exige une.
    #[error("ce code exige une catégorie de taux")]
    RateCategoryRequired,
    /// Catégorie de taux posée alors que le code n'en admet aucune.
    #[error("ce code n'admet aucune catégorie de taux (régime sans taux : le chiffre le dit)")]
    RateCategoryForbidden,
    /// Catégorie `exempt` refusée (#394).
    #[error(
        "la catégorie « exempt » n'est pas admise pour un code : un régime à 0 % se dit par le genre et le chiffre"
    )]
    ExemptCategory,
    /// Aucune méthode de validité.
    #[error("un code doit être valide pour au moins une méthode")]
    NoMethod,
    /// Part déductible hors de 0 à 100.
    #[error("la part déductible doit être comprise entre 0 et 100")]
    DeductibleOutOfRange,
    /// Part déductible différente de 100 sur un genre qui ne déduit rien.
    #[error(
        "une part déductible autre que 100 n'est admise que pour l'impôt préalable et les acquisitions"
    )]
    DeductibleNotAllowed,
}

impl VatCodeRuleError {
    /// Le champ JSON de l'API en cause.
    pub fn champ(&self) -> &'static str {
        match self {
            Self::FormBoxNotAllowed { .. } | Self::FormBoxRequired(_) => "formBox",
            Self::RateCategoryRequired | Self::RateCategoryForbidden | Self::ExemptCategory => {
                "rateCategory"
            }
            Self::NoMethod => "methods",
            Self::DeductibleOutOfRange | Self::DeductibleNotAllowed => "deductiblePct",
        }
    }
}

/// La catégorie de taux est-elle exigée (`Some(true)`), interdite (`Some(false)`) pour
/// ce genre et ce chiffre ? `None` : combinaison non admise (refusée avant).
fn categorie_exigee(kind: VatCodeKind, form_box: Option<u16>) -> Option<bool> {
    use VatCodeKind::*;
    match (kind, form_box) {
        (Sale, None) | (Sale, Some(205)) => Some(true),
        (Sale, Some(_)) => Some(false),
        (Purchase, Some(_)) | (Acquisition, Some(_)) => Some(true),
        (Outside, Some(_)) | (Correction, Some(_)) => Some(false),
        (_, None) => None,
    }
}

/// Règle de cohérence d'un code TVA (AC-4).
///
/// | genre | chiffre admis | catégorie |
/// |---|---|---|
/// | `sale` | aucun (vente imposable) ou 205 (option) | obligatoire |
/// | `sale` | 200, 220, 221, 225, 230, 280 | interdite |
/// | `purchase` | 400, 405 | obligatoire |
/// | `acquisition` | 383 | obligatoire |
/// | `outside` | 900, 910 | interdite |
/// | `correction` | 410, 415, 420 | interdite |
///
/// et : la catégorie `exempt` est refusée ; au moins une méthode ; part déductible
/// de 0 à 100, différente de 100 seulement pour `purchase` et `acquisition`.
pub fn valider_code(c: &VatCodeRules<'_>) -> Result<(), VatCodeRuleError> {
    match c.form_box {
        Some(fb) if !c.kind.form_boxes().contains(&fb) => {
            return Err(VatCodeRuleError::FormBoxNotAllowed {
                kind: c.kind,
                form_box: fb,
            });
        }
        None if c.kind != VatCodeKind::Sale => {
            return Err(VatCodeRuleError::FormBoxRequired(c.kind));
        }
        _ => {}
    }
    let categorie = c.rate_category.map(str::trim).filter(|s| !s.is_empty());
    // Sans casse : la base compare les catégories en `utf8mb4_unicode_ci`, si bien
    // que « Exempt » y désigne `exempt` (revue de code P1, H-1). Les variantes
    // accentuées se règlent côté API, sur la graphie canonique relue en base.
    if categorie.is_some_and(est_categorie_refusee) {
        return Err(VatCodeRuleError::ExemptCategory);
    }
    match (categorie_exigee(c.kind, c.form_box), categorie) {
        (Some(true), None) => return Err(VatCodeRuleError::RateCategoryRequired),
        (Some(false), Some(_)) => return Err(VatCodeRuleError::RateCategoryForbidden),
        _ => {}
    }
    if c.methods.is_empty() {
        return Err(VatCodeRuleError::NoMethod);
    }
    if c.deductible_pct < Decimal::ZERO || c.deductible_pct > dec!(100) {
        return Err(VatCodeRuleError::DeductibleOutOfRange);
    }
    if c.deductible_pct != dec!(100)
        && !matches!(c.kind, VatCodeKind::Purchase | VatCodeKind::Acquisition)
    {
        return Err(VatCodeRuleError::DeductibleNotAllowed);
    }
    Ok(())
}

/// Un code du jeu suisse (AC-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeDuJeu {
    /// Code court.
    pub code: &'static str,
    /// Clé i18n du libellé (`vat-code-std-…`).
    pub label_key: &'static str,
    /// Genre.
    pub kind: VatCodeKind,
    /// Chiffre du formulaire.
    pub form_box: Option<u16>,
    /// Catégorie de taux.
    pub rate_category: Option<&'static str>,
    /// Méthodes de validité.
    pub methods: MethodSet,
}

impl CodeDuJeu {
    /// Les règles de ce code, part déductible 100 (AC-6).
    pub fn rules(&self) -> VatCodeRules<'static> {
        VatCodeRules {
            kind: self.kind,
            form_box: self.form_box,
            rate_category: self.rate_category,
            methods: self.methods,
            deductible_pct: dec!(100),
        }
    }
}

const fn c(
    code: &'static str,
    label_key: &'static str,
    kind: VatCodeKind,
    form_box: Option<u16>,
    rate_category: Option<&'static str>,
    methods: MethodSet,
) -> CodeDuJeu {
    CodeDuJeu {
        code,
        label_key,
        kind,
        form_box,
        rate_category,
        methods,
    }
}

use VatCodeKind as K;
const EFF: MethodSet = MethodSet::EFFECTIVE;
const TOUTES: MethodSet = MethodSet::ALL;

/// Le jeu suisse : vingt et un codes (AC-6, choix C-1-6 et C-1-27). Les méthodes
/// « les trois » relèvent d'une lecture du droit à confirmer (question Q-1-2) ; ce sont
/// des données, modifiables par l'utilisateur.
pub const JEU_SUISSE: &[CodeDuJeu] = &[
    c("VN", "vat-code-std-vn", K::Sale, None, Some("normal"), EFF),
    c("VR", "vat-code-std-vr", K::Sale, None, Some("reduced"), EFF),
    c("VS", "vat-code-std-vs", K::Sale, None, Some("special"), EFF),
    c("220", "vat-code-std-220", K::Sale, Some(220), None, TOUTES),
    c("230", "vat-code-std-230", K::Sale, Some(230), None, TOUTES),
    c(
        "205",
        "vat-code-std-205",
        K::Sale,
        Some(205),
        Some("normal"),
        TOUTES,
    ),
    c("221", "vat-code-std-221", K::Sale, Some(221), None, TOUTES),
    c("225", "vat-code-std-225", K::Sale, Some(225), None, TOUTES),
    c("280", "vat-code-std-280", K::Sale, Some(280), None, TOUTES),
    c(
        "900",
        "vat-code-std-900",
        K::Outside,
        Some(900),
        None,
        TOUTES,
    ),
    c(
        "910",
        "vat-code-std-910",
        K::Outside,
        Some(910),
        None,
        TOUTES,
    ),
    c(
        "400N",
        "vat-code-std-400n",
        K::Purchase,
        Some(400),
        Some("normal"),
        EFF,
    ),
    c(
        "400R",
        "vat-code-std-400r",
        K::Purchase,
        Some(400),
        Some("reduced"),
        EFF,
    ),
    c(
        "400S",
        "vat-code-std-400s",
        K::Purchase,
        Some(400),
        Some("special"),
        EFF,
    ),
    c(
        "405N",
        "vat-code-std-405n",
        K::Purchase,
        Some(405),
        Some("normal"),
        EFF,
    ),
    c(
        "405R",
        "vat-code-std-405r",
        K::Purchase,
        Some(405),
        Some("reduced"),
        EFF,
    ),
    c(
        "405S",
        "vat-code-std-405s",
        K::Purchase,
        Some(405),
        Some("special"),
        EFF,
    ),
    c(
        "383",
        "vat-code-std-383",
        K::Acquisition,
        Some(383),
        Some("normal"),
        TOUTES,
    ),
    c(
        "410",
        "vat-code-std-410",
        K::Correction,
        Some(410),
        None,
        EFF,
    ),
    c(
        "415",
        "vat-code-std-415",
        K::Correction,
        Some(415),
        None,
        TOUTES,
    ),
    c(
        "420",
        "vat-code-std-420",
        K::Correction,
        Some(420),
        None,
        EFF,
    ),
];

/// Les chiffres du formulaire que le jeu doit couvrir (AC-6, C-1-27) : ceux du § 1.1 de
/// la conception, sauf 200 (total que le rapport calcule), plus 383.
pub const CHIFFRES_COUVERTS: &[u16] = &[
    205, 220, 221, 225, 230, 280, 383, 400, 405, 410, 415, 420, 900, 910,
];

/// Un taux daté installé avec le jeu (AC-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TauxDuJeu {
    /// Catégorie (`normal`, `special`, `reduced`, `exempt`).
    pub category: &'static str,
    /// Clé i18n du libellé.
    pub label_key: &'static str,
    /// Taux en centièmes de pour-cent (770 = 7,70 %).
    pub rate_centiemes: i64,
    /// Début de validité, inclus (`AAAA-MM-JJ`).
    pub valid_from: &'static str,
    /// Fin de validité, exclue (`AAAA-MM-JJ`).
    pub valid_to: &'static str,
}

impl TauxDuJeu {
    /// Le taux en pour-cent, à deux décimales.
    pub fn rate(&self) -> Decimal {
        Decimal::new(self.rate_centiemes, 2)
    }

    /// Début de validité.
    pub fn valid_from_date(&self) -> chrono::NaiveDate {
        chrono::NaiveDate::parse_from_str(self.valid_from, "%Y-%m-%d")
            .expect("date de TAUX_SUISSES_2018_2023 bien formée (test)")
    }

    /// Fin de validité (exclue).
    pub fn valid_to_date(&self) -> chrono::NaiveDate {
        chrono::NaiveDate::parse_from_str(self.valid_to, "%Y-%m-%d")
            .expect("date de TAUX_SUISSES_2018_2023 bien formée (test)")
    }
}

/// Les taux du 2018-01-01 (inclus) au 2024-01-01 (exclu), dans l'ordre de
/// `DEFAULT_SWISS_RATES` (AC-7, choix C-1-16 et C-1-23).
pub const TAUX_SUISSES_2018_2023: &[TauxDuJeu] = &[
    TauxDuJeu {
        category: "normal",
        label_key: "product-vat-normal-2018",
        rate_centiemes: 770,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
    TauxDuJeu {
        category: "special",
        label_key: "product-vat-special-2018",
        rate_centiemes: 370,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
    TauxDuJeu {
        category: "reduced",
        label_key: "product-vat-reduced-2018",
        rate_centiemes: 250,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
    TauxDuJeu {
        category: "exempt",
        label_key: "product-vat-exempt",
        rate_centiemes: 0,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn r(
        kind: VatCodeKind,
        form_box: Option<u16>,
        rate_category: Option<&'static str>,
    ) -> VatCodeRules<'static> {
        VatCodeRules {
            kind,
            form_box,
            rate_category,
            methods: MethodSet::EFFECTIVE,
            deductible_pct: dec!(100),
        }
    }

    #[test]
    fn enumerations_aller_retour() {
        for k in VatCodeKind::ALL {
            assert_eq!(k.as_str().parse::<VatCodeKind>().unwrap(), k);
        }
        for m in VatMethod::ALL {
            assert_eq!(m.as_str().parse::<VatMethod>().unwrap(), m);
        }
        assert!("Sale".parse::<VatCodeKind>().is_err());
        assert!("tdfn".parse::<VatMethod>().is_err());
        let noms: Vec<_> = VatCodeKind::ALL.iter().map(|k| k.as_str()).collect();
        assert_eq!(
            noms,
            ["sale", "purchase", "acquisition", "outside", "correction"]
        );
        let noms: Vec<_> = VatMethod::ALL.iter().map(|m| m.as_str()).collect();
        assert_eq!(noms, ["effective", "net_tax_rate", "flat_rate"]);
    }

    // Une ligne du tableau de l'AC-4 par test.
    #[test]
    fn vente_imposable_sans_chiffre_exige_une_categorie() {
        assert_eq!(valider_code(&r(K::Sale, None, Some("normal"))), Ok(()));
        assert_eq!(
            valider_code(&r(K::Sale, None, None)),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
    }

    #[test]
    fn vente_205_exige_une_categorie() {
        assert_eq!(valider_code(&r(K::Sale, Some(205), Some("normal"))), Ok(()));
        assert_eq!(
            valider_code(&r(K::Sale, Some(205), None)),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
    }

    #[test]
    fn vente_sans_taux_interdit_la_categorie() {
        for fb in [200, 220, 221, 225, 230, 280] {
            assert_eq!(valider_code(&r(K::Sale, Some(fb), None)), Ok(()), "{fb}");
            assert_eq!(
                valider_code(&r(K::Sale, Some(fb), Some("normal"))),
                Err(VatCodeRuleError::RateCategoryForbidden),
                "{fb}"
            );
        }
    }

    #[test]
    fn impot_prealable_exige_une_categorie() {
        for fb in [400, 405] {
            assert_eq!(
                valider_code(&r(K::Purchase, Some(fb), Some("reduced"))),
                Ok(())
            );
            assert_eq!(
                valider_code(&r(K::Purchase, Some(fb), None)),
                Err(VatCodeRuleError::RateCategoryRequired)
            );
        }
    }

    #[test]
    fn acquisition_383_exige_une_categorie() {
        assert_eq!(
            valider_code(&r(K::Acquisition, Some(383), Some("normal"))),
            Ok(())
        );
        assert_eq!(
            valider_code(&r(K::Acquisition, Some(383), None)),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
    }

    #[test]
    fn hors_champ_interdit_la_categorie() {
        for fb in [900, 910] {
            assert_eq!(valider_code(&r(K::Outside, Some(fb), None)), Ok(()));
            assert_eq!(
                valider_code(&r(K::Outside, Some(fb), Some("normal"))),
                Err(VatCodeRuleError::RateCategoryForbidden)
            );
        }
    }

    #[test]
    fn correction_interdit_la_categorie() {
        for fb in [410, 415, 420] {
            assert_eq!(valider_code(&r(K::Correction, Some(fb), None)), Ok(()));
            assert_eq!(
                valider_code(&r(K::Correction, Some(fb), Some("normal"))),
                Err(VatCodeRuleError::RateCategoryForbidden)
            );
        }
    }

    #[test]
    fn chiffre_hors_de_son_genre_refuse() {
        let cas = [
            (K::Sale, 400),
            (K::Sale, 383),
            (K::Purchase, 220),
            (K::Purchase, 383),
            (K::Acquisition, 400),
            (K::Outside, 230),
            (K::Correction, 900),
            (K::Sale, 99),
            (K::Sale, 302),
        ];
        for (kind, fb) in cas {
            assert_eq!(
                valider_code(&r(kind, Some(fb), None)),
                Err(VatCodeRuleError::FormBoxNotAllowed { kind, form_box: fb }),
                "{kind} {fb}"
            );
        }
    }

    #[test]
    fn chiffre_absent_hors_vente_refuse() {
        for kind in [K::Purchase, K::Acquisition, K::Outside, K::Correction] {
            assert_eq!(
                valider_code(&r(kind, None, Some("normal"))),
                Err(VatCodeRuleError::FormBoxRequired(kind))
            );
        }
    }

    #[test]
    fn categorie_exempt_refusee() {
        assert_eq!(
            valider_code(&r(K::Sale, None, Some("exempt"))),
            Err(VatCodeRuleError::ExemptCategory)
        );
        assert_eq!(
            valider_code(&r(K::Sale, Some(220), Some("exempt"))),
            Err(VatCodeRuleError::ExemptCategory)
        );
        assert_eq!(VatCodeRuleError::ExemptCategory.champ(), "rateCategory");
        // Sans casse (revue de code P1, H-1) : la base tient « Exempt » pour `exempt`.
        for variante in ["Exempt", "EXEMPT", " eXeMpT "] {
            assert_eq!(
                valider_code(&r(K::Sale, None, Some(variante))),
                Err(VatCodeRuleError::ExemptCategory),
                "{variante}"
            );
        }
        assert!(est_categorie_refusee("Exempt"));
        assert!(!est_categorie_refusee("exempted"));
    }

    #[test]
    fn aucune_methode_refusee() {
        let mut c = r(K::Sale, None, Some("normal"));
        c.methods = MethodSet::default();
        assert_eq!(valider_code(&c), Err(VatCodeRuleError::NoMethod));
    }

    #[test]
    fn part_deductible_bornee_et_reservee() {
        let mut c = r(K::Purchase, Some(400), Some("normal"));
        c.deductible_pct = dec!(50);
        assert_eq!(valider_code(&c), Ok(()));
        c.deductible_pct = dec!(0);
        assert_eq!(valider_code(&c), Ok(()));
        c.deductible_pct = dec!(100.01);
        assert_eq!(
            valider_code(&c),
            Err(VatCodeRuleError::DeductibleOutOfRange)
        );
        c.deductible_pct = dec!(-1);
        assert_eq!(
            valider_code(&c),
            Err(VatCodeRuleError::DeductibleOutOfRange)
        );
        let mut a = r(K::Acquisition, Some(383), Some("normal"));
        a.deductible_pct = dec!(80);
        assert_eq!(valider_code(&a), Ok(()));
        for (kind, fb, cat) in [
            (K::Sale, None, Some("normal")),
            (K::Outside, Some(900), None),
            (K::Correction, Some(415), None),
        ] {
            let mut x = r(kind, fb, cat);
            x.deductible_pct = dec!(50);
            assert_eq!(
                valider_code(&x),
                Err(VatCodeRuleError::DeductibleNotAllowed),
                "{kind}"
            );
        }
    }

    #[test]
    fn jeu_suisse_vingt_et_un_codes_valides_et_uniques() {
        assert_eq!(JEU_SUISSE.len(), 21);
        let mut codes = BTreeSet::new();
        let mut cles = BTreeSet::new();
        for c in JEU_SUISSE {
            assert_eq!(valider_code(&c.rules()), Ok(()), "{}", c.code);
            assert!(codes.insert(c.code.to_lowercase()), "doublon {}", c.code);
            assert!(cles.insert(c.label_key), "clé en double {}", c.label_key);
            assert!(c.label_key.starts_with("vat-code-std-"));
            assert!(c.code.len() <= 16);
        }
    }

    #[test]
    fn jeu_suisse_couvre_les_chiffres_du_formulaire() {
        let du_jeu: BTreeSet<u16> = JEU_SUISSE.iter().filter_map(|c| c.form_box).collect();
        let attendu: BTreeSet<u16> = CHIFFRES_COUVERTS.iter().copied().collect();
        assert_eq!(du_jeu, attendu);
        assert_eq!(attendu.len(), 14);
    }

    #[test]
    fn jeu_suisse_les_trois_regimes_a_zero_sont_distincts() {
        // #394 : exonéré (220), exclu (230), hors champ (900/910) — sans catégorie.
        let trouve = |code: &str| JEU_SUISSE.iter().find(|c| c.code == code).unwrap();
        for (code, kind) in [
            ("220", K::Sale),
            ("230", K::Sale),
            ("900", K::Outside),
            ("910", K::Outside),
        ] {
            let c = trouve(code);
            assert_eq!(c.kind, kind);
            assert_eq!(c.rate_category, None);
        }
        assert!(JEU_SUISSE.iter().all(|c| c.rate_category != Some("exempt")));
    }

    #[test]
    fn taux_2018_2023() {
        let cats: Vec<_> = TAUX_SUISSES_2018_2023.iter().map(|t| t.category).collect();
        assert_eq!(cats, ["normal", "special", "reduced", "exempt"]);
        let taux: Vec<_> = TAUX_SUISSES_2018_2023.iter().map(|t| t.rate()).collect();
        assert_eq!(taux, [dec!(7.70), dec!(3.70), dec!(2.50), dec!(0.00)]);
        for t in TAUX_SUISSES_2018_2023 {
            assert_eq!(
                t.valid_from_date(),
                chrono::NaiveDate::from_ymd_opt(2018, 1, 1).unwrap()
            );
            assert_eq!(
                t.valid_to_date(),
                chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
            );
        }
    }
}
