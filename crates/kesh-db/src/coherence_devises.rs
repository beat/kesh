//! Contrôle de cohérence des données multi-devises après une restauration
//! (Story 123-8, #1291, #1380).
//!
//! Le schéma ne lie pas une ligne d'écriture à la devise de son compte, ni un
//! compte de change désigné à sa société (`CHECK` et clé étrangère n'y suffisent
//! pas : migrations `20261114000001` et `20261114000003`). Seuls les dépôts
//! tiennent ces règles, et une restauration ne passe pas par eux : une archive
//! retouchée à la main entre avec ses incohérences.
//!
//! Ce module les **signale** et ne refuse rien : une sauvegarde acceptée jusqu'ici
//! le reste, aucune donnée n'est corrigée. L'appelant inscrit le résultat au
//! journal du serveur et au détail d'`admin.full_import`.
//!
//! **Ce qu'il ne dit pas** : qu'une ligne de provenance `revaluation` vienne d'une
//! vraie réévaluation. Rien d'autre que cette provenance ne marque une telle
//! écriture en base ; aucun contrôle ne pourrait la confirmer.

use sqlx::MySqlConnection;

use crate::errors::{DbError, map_db_error};

/// Nombre d'identifiants cités par règle ; le décompte, lui, est entier.
pub const IDENTIFIANTS_CITES: usize = 20;

/// Une règle enfreinte par la base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoherence {
    /// Code stable, écrit au journal d'audit : ne pas le renommer.
    pub code: &'static str,
    /// Table des lignes citées.
    pub table: &'static str,
    /// Nombre de lignes en cause.
    pub nombre: usize,
    /// Leurs premiers identifiants ([`IDENTIFIANTS_CITES`] au plus), croissants.
    pub ids: Vec<i64>,
}

/// Les règles : code, table des lignes citées, requête de leurs identifiants.
const REGLES: &[(&str, &str, &str)] = &[
    (
        "foreign_line_on_chf_account",
        "journal_entry_lines",
        "SELECT l.id FROM journal_entry_lines l JOIN accounts a ON a.id = l.account_id \
         WHERE l.amount_currency IS NOT NULL AND a.currency IS NULL ORDER BY l.id",
    ),
    (
        "chf_line_on_foreign_account",
        "journal_entry_lines",
        "SELECT l.id FROM journal_entry_lines l JOIN accounts a ON a.id = l.account_id \
         WHERE l.amount_currency IS NULL AND a.currency IS NOT NULL ORDER BY l.id",
    ),
    (
        "foreign_account_without_multi_currency",
        "accounts",
        "SELECT a.id FROM accounts a JOIN companies c ON c.id = a.company_id \
         WHERE a.currency IS NOT NULL AND c.multi_currency_enabled = FALSE ORDER BY a.id",
    ),
    // Un compte de change désigné est un compte de la société, sans devise.
    (
        "company_fx_account_invalid",
        "companies",
        "SELECT c.id FROM companies c \
         WHERE (c.fx_gain_account_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM accounts a \
                WHERE a.id = c.fx_gain_account_id AND a.company_id = c.id AND a.currency IS NULL)) \
            OR (c.fx_loss_account_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM accounts a \
                WHERE a.id = c.fx_loss_account_id AND a.company_id = c.id AND a.currency IS NULL)) \
            OR (c.fx_transit_account_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM accounts a \
                WHERE a.id = c.fx_transit_account_id AND a.company_id = c.id \
                  AND a.currency IS NULL)) \
         ORDER BY c.id",
    ),
    (
        "account_fx_account_invalid",
        "accounts",
        "SELECT o.id FROM accounts o \
         WHERE (o.fx_gain_account_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM accounts a \
                WHERE a.id = o.fx_gain_account_id AND a.company_id = o.company_id \
                  AND a.currency IS NULL)) \
            OR (o.fx_loss_account_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM accounts a \
                WHERE a.id = o.fx_loss_account_id AND a.company_id = o.company_id \
                  AND a.currency IS NULL)) \
         ORDER BY o.id",
    ),
];

/// Les règles enfreintes par la base, dans l'ordre de [`REGLES`] ; vide quand
/// tout concorde. Lectures seules, sur la connexion reçue (la transaction de la
/// restauration, qui n'a pas encore commité).
pub async fn incoherences(conn: &mut MySqlConnection) -> Result<Vec<Incoherence>, DbError> {
    let mut trouvees = Vec::new();
    for (code, table, sql) in REGLES.iter().copied() {
        let mut ids: Vec<i64> = sqlx::query_scalar(sql)
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        if ids.is_empty() {
            continue;
        }
        let nombre = ids.len();
        ids.truncate(IDENTIFIANTS_CITES);
        trouvees.push(Incoherence {
            code,
            table,
            nombre,
            ids,
        });
    }
    Ok(trouvees)
}
