//! Story 85-6 (Epic 85, TVA-5) — les **mentions de TVA** d'une facture ou d'un
//! avoir imprimé (art. 26 LTVA) : la table unique « chiffre du code → mention »,
//! la liste des États de l'Union européenne et la fonction pure qui dit quelles
//! mentions un document porte.
//!
//! La mention se lit **par le genre et le chiffre** (`form_box`) du code de
//! chaque ligne, jamais par son nom (le jeu de codes est réglable), et quelle
//! que soit sa juridiction : le chiffre est la classification suisse de la ligne
//! (Story 81-1c, AC-4). Aucun accès à la base : l'appelant (`kesh-api`) lit les
//! codes des lignes et le statut TVA à la date du document.

use std::collections::BTreeSet;

use super::vat_codes::VatCodeKind;
use super::vat_form::{
    CHIFFRE_A_L_ETRANGER, CHIFFRE_EXCLUES, CHIFFRE_EXONEREES, CHIFFRE_PROCEDURE_DE_DECLARATION,
};

/// Une mention de TVA imprimée sous le total d'un document (C-6-1 : une fois par
/// catégorie présente). L'ordre de déclaration est l'ordre d'impression : 220,
/// 221 (suivie de l'autoliquidation qu'elle appelle), 225, 230.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MentionTva {
    /// Chiffre 220 — prestation exonérée (art. 23 ou 107 LTVA ; texte neutre, Q-6-2).
    Exoneree,
    /// Chiffre 221 — prestation fournie à l'étranger.
    ALetranger,
    /// Autoliquidation par le destinataire : texte au catalogue et au rendu, **mais
    /// rien ne la déclenche** depuis la revue P1 (M-2, Q-6-1 ouverte) — ni
    /// [`mention_du_chiffre`], ni [`mentions_du_document`].
    Autoliquidation,
    /// Chiffre 225 — transfert selon la procédure de déclaration (art. 38 LTVA).
    ProcedureDeDeclaration,
    /// Chiffre 230 — prestation exclue du champ de l'impôt (art. 21 LTVA).
    Exclue,
}

impl MentionTva {
    /// Les cinq mentions, dans l'ordre d'impression.
    pub const ALL: [MentionTva; 5] = [
        Self::Exoneree,
        Self::ALetranger,
        Self::Autoliquidation,
        Self::ProcedureDeDeclaration,
        Self::Exclue,
    ];

    /// La clé de catalogue du texte de la mention (`kesh-i18n` et `I18N_KEYS`
    /// de `kesh-qrbill`).
    pub fn cle(&self) -> &'static str {
        match self {
            Self::Exoneree => "invoice-pdf-mention-exempt",
            Self::ALetranger => "invoice-pdf-mention-abroad",
            Self::Autoliquidation => "invoice-pdf-mention-reverse-charge",
            Self::ProcedureDeDeclaration => "invoice-pdf-mention-reporting-procedure",
            Self::Exclue => "invoice-pdf-mention-excluded",
        }
    }
}

/// **La** table des mentions (AC-7) : la mention qu'appelle une ligne d'un code
/// de genre `genre` et de chiffre `chiffre`, ou `None`. Totale sur les chiffres
/// fixes des genres `Sale` et `Outside` ; un chiffre sans mention (205, 235,
/// 280, 900, 910) rend `None`, de même que tout chiffre d'un autre genre.
pub fn mention_du_chiffre(genre: VatCodeKind, chiffre: u16) -> Option<MentionTva> {
    match (genre, chiffre) {
        (VatCodeKind::Sale, CHIFFRE_EXONEREES) => Some(MentionTva::Exoneree),
        (VatCodeKind::Sale, CHIFFRE_A_L_ETRANGER) => Some(MentionTva::ALetranger),
        (VatCodeKind::Sale, CHIFFRE_PROCEDURE_DE_DECLARATION) => {
            Some(MentionTva::ProcedureDeDeclaration)
        }
        (VatCodeKind::Sale, CHIFFRE_EXCLUES) => Some(MentionTva::Exclue),
        _ => None,
    }
}

/// Les États membres de l'Union européenne, en codes ISO 3166-1 alpha-2
/// (`GR` pour la Grèce, non `EL`), **au 2026-12-10** : vingt-sept États,
/// Royaume-Uni exclu depuis le 2020-02-01, Croatie membre depuis le 2013-07-01.
/// Corrigée ici seulement (C-6-3). Gardée pour la mention d'autoliquidation, dont le
/// déclenchement est retiré en attendant Q-6-1 (revue P1, M-2).
pub const ETATS_DE_L_UE: [&str; 27] = [
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GR", "HR", "HU", "IE", "IT",
    "LT", "LU", "LV", "MT", "NL", "PL", "PT", "RO", "SE", "SI", "SK",
];

/// Le code d'une ligne tel que les mentions le lisent : son genre et son
/// chiffre (`None` pour un code imposable, dont le chiffre se déduit du taux).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeDeMention {
    pub genre: VatCodeKind,
    pub chiffre: Option<u16>,
}

/// Les mentions d'un document (AC-7, AC-8), dans l'ordre d'impression, sans
/// doublon :
///
/// - aucune si la société n'est pas assujettie à la date du document
///   (`assujetti`, C-6-5) ;
/// - une par catégorie appelée par le code d'une ligne ([`mention_du_chiffre`]).
///
/// **L'autoliquidation n'est jamais déclenchée ici** (revue de code P1, M-2,
/// décision du décideur TVA) : le pays et le numéro TVA d'un client sont un indice,
/// non une certitude (le chiffre 221 couvre aussi des livraisons de biens et des
/// services dont le lieu n'est pas chez le preneur). La mention reste au catalogue
/// et au rendu ([`MentionTva::Autoliquidation`]) ; ce qui la déclenchera est
/// renvoyé à la recherche du coordinateur (Q-6-1).
///
/// `codes` : les codes des lignes **codées** (une ligne sans code n'appelle
/// rien).
pub fn mentions_du_document(codes: &[CodeDeMention], assujetti: bool) -> Vec<MentionTva> {
    if !assujetti {
        return Vec::new();
    }
    let mentions: BTreeSet<MentionTva> = codes
        .iter()
        .filter_map(|c| c.chiffre.and_then(|ch| mention_du_chiffre(c.genre, ch)))
        .collect();
    mentions.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(genre: VatCodeKind, chiffre: Option<u16>) -> CodeDeMention {
        CodeDeMention { genre, chiffre }
    }

    /// AC-7 — la table est **totale** sur les chiffres fixes des genres `Sale`
    /// et `Outside` : chaque chiffre a une entrée ou un `None` déclaré. Un
    /// chiffre neuf dans `form_boxes()` rougit ce test au lieu de se taire.
    #[test]
    fn la_table_est_totale_sur_les_chiffres_des_ventes_et_du_hors_champ() {
        let attendu: &[(VatCodeKind, u16, Option<MentionTva>)] = &[
            (VatCodeKind::Sale, 205, None),
            (VatCodeKind::Sale, 220, Some(MentionTva::Exoneree)),
            (VatCodeKind::Sale, 221, Some(MentionTva::ALetranger)),
            (
                VatCodeKind::Sale,
                225,
                Some(MentionTva::ProcedureDeDeclaration),
            ),
            (VatCodeKind::Sale, 230, Some(MentionTva::Exclue)),
            (VatCodeKind::Sale, 235, None),
            (VatCodeKind::Sale, 280, None),
            (VatCodeKind::Outside, 900, None),
            (VatCodeKind::Outside, 910, None),
        ];
        for genre in [VatCodeKind::Sale, VatCodeKind::Outside] {
            for &chiffre in genre.form_boxes() {
                let ligne = attendu
                    .iter()
                    .find(|(g, c, _)| *g == genre && *c == chiffre)
                    .unwrap_or_else(|| {
                        panic!("chiffre {chiffre} ({genre}) sans entrée déclarée dans la table")
                    });
                assert_eq!(
                    mention_du_chiffre(genre, chiffre),
                    ligne.2,
                    "chiffre {chiffre} ({genre})"
                );
            }
        }
        // Et rien de plus que les chiffres réels.
        assert_eq!(
            attendu.len(),
            VatCodeKind::Sale.form_boxes().len() + VatCodeKind::Outside.form_boxes().len()
        );
    }

    /// Les autres genres n'appellent aucune mention, quel que soit le chiffre.
    #[test]
    fn les_genres_d_achat_n_appellent_aucune_mention() {
        for genre in [
            VatCodeKind::Purchase,
            VatCodeKind::Acquisition,
            VatCodeKind::Correction,
        ] {
            for chiffre in [220, 221, 225, 230, 400, 405, 410] {
                assert_eq!(
                    mention_du_chiffre(genre, chiffre),
                    None,
                    "{genre} {chiffre}"
                );
            }
        }
    }

    /// Chaque mention a une clé distincte de catalogue.
    #[test]
    fn chaque_mention_a_sa_cle() {
        let cles: BTreeSet<&str> = MentionTva::ALL.iter().map(MentionTva::cle).collect();
        assert_eq!(cles.len(), MentionTva::ALL.len());
    }

    #[test]
    fn une_categorie_une_fois_dans_l_ordre_d_impression() {
        let codes = [
            code(VatCodeKind::Sale, Some(230)),
            code(VatCodeKind::Sale, Some(220)),
            code(VatCodeKind::Sale, None),
            code(VatCodeKind::Sale, Some(220)),
            code(VatCodeKind::Sale, Some(225)),
            code(VatCodeKind::Sale, Some(221)),
        ];
        assert_eq!(
            mentions_du_document(&codes, true),
            vec![
                MentionTva::Exoneree,
                MentionTva::ALetranger,
                MentionTva::ProcedureDeDeclaration,
                MentionTva::Exclue,
            ]
        );
    }

    /// AC-8 — à une date non assujettie, aucune mention (mutation M3).
    #[test]
    fn aucune_mention_a_une_date_non_assujettie() {
        let codes = [code(VatCodeKind::Sale, Some(221))];
        assert!(mentions_du_document(&codes, false).is_empty());
    }

    /// AC-7 — un code imposable (sans chiffre) et les chiffres sans mention
    /// n'en appellent aucune.
    #[test]
    fn code_imposable_et_chiffres_sans_mention() {
        let codes = [
            code(VatCodeKind::Sale, None),
            code(VatCodeKind::Sale, Some(205)),
            code(VatCodeKind::Sale, Some(235)),
            code(VatCodeKind::Sale, Some(280)),
            code(VatCodeKind::Outside, Some(900)),
            code(VatCodeKind::Outside, Some(910)),
        ];
        assert!(mentions_du_document(&codes, true).is_empty());
    }

    /// Revue P1, M-2 (décision du décideur TVA) — l'autoliquidation n'est **jamais**
    /// déclenchée : aucun code, aucun genre, aucun chiffre ne l'appelle, et la
    /// mention 221 reste seule.
    #[test]
    fn l_autoliquidation_n_est_jamais_declenchee() {
        for genre in VatCodeKind::ALL {
            for chiffre in (100..=999).chain([221]) {
                assert_ne!(
                    mention_du_chiffre(genre, chiffre),
                    Some(MentionTva::Autoliquidation),
                    "{genre} {chiffre}"
                );
            }
        }
        assert_eq!(
            mentions_du_document(
                &[
                    code(VatCodeKind::Sale, Some(230)),
                    code(VatCodeKind::Sale, Some(221))
                ],
                true
            ),
            vec![MentionTva::ALetranger, MentionTva::Exclue]
        );
    }

    /// C-6-3 — vingt-sept États, codes ISO alpha-2, sans doublon, sans `EL` ni
    /// `GB`.
    #[test]
    fn etats_de_l_ue_en_codes_iso() {
        let uniques: BTreeSet<&str> = ETATS_DE_L_UE.iter().copied().collect();
        assert_eq!(uniques.len(), 27);
        assert!(
            ETATS_DE_L_UE
                .iter()
                .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_uppercase()))
        );
        assert!(!ETATS_DE_L_UE.contains(&"EL"));
        assert!(!ETATS_DE_L_UE.contains(&"GB"));
        assert!(!ETATS_DE_L_UE.contains(&"CH"));
        assert!(!ETATS_DE_L_UE.contains(&"LI"));
    }
}
