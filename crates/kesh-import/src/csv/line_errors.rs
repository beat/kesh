//! Collecte plafonnée des erreurs de ligne d'un export lu par noms de colonnes
//! (PayPal, Wise, Stripe) : une seule définition pour les trois lecteurs.
//!
//! Chaque lecteur garde son type d'erreur (codes et champs propres) ; il en dit
//! ici la ligne et la forme de l'erreur de largeur ([`LineError`]).

use crate::error::MAX_CSV_LINE_ERRORS;

/// Une erreur de ligne d'un lecteur.
pub(crate) trait LineError {
    /// Numéro de ligne dans le fichier (1 = l'en-tête).
    fn line(&self) -> usize;
    /// L'erreur `FIELD_COUNT` d'une ligne de mauvaise largeur ou illisible.
    fn field_count(line: usize, value: &str) -> Self;
}

/// Les erreurs de ligne collectées, au plus [`MAX_CSV_LINE_ERRORS`].
pub(crate) struct LineErrors<E>(Vec<E>);

impl<E: LineError> LineErrors<E> {
    /// Une collecte ouverte sur les lignes écartées par
    /// [`crate::csv::read_records`] (`RawRecords::malformed`).
    pub(crate) fn of_malformed(malformed: &[(usize, String)]) -> Self {
        let mut errors = Self(Vec::new());
        for (line, value) in malformed {
            errors.push(E::field_count(*line, value));
        }
        errors
    }

    /// Ajoute une erreur, sauf au plafond.
    pub(crate) fn push(&mut self, error: E) {
        if self.0.len() < MAX_CSV_LINE_ERRORS {
            self.0.push(error);
        }
    }

    /// Aucune erreur collectée.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Les erreurs, dans l'ordre des lignes du fichier (à ligne égale, dans
    /// l'ordre de leur collecte).
    pub(crate) fn into_sorted(mut self) -> Vec<E> {
        self.0.sort_by_key(E::line);
        self.0
    }
}
