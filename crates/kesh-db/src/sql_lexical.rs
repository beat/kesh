//! Découpage **naïf** du SQL du dépôt en statements, employé en production par
//! `post_restore.rs`, et par les gardes des écritures.
//!
//! Le classeur de ces gardes (`est_ecriture`, `tables_nommees`, `ecritures_du_texte`)
//! n'est pas dans la bibliothèque : il vit dans `tests/lexique/sql.rs`.

/// Retire les commentaires `--` (en ligne entière comme en fin de ligne) et
/// découpe le SQL en statements sur les `;`.
///
/// **Le découpage doit être multi-ligne** : plusieurs backfills du dépôt portent
/// leur `SELECT` sur la ligne suivant l'`INSERT`, et un détecteur mono-ligne les
/// rate — c'est ainsi qu'une migration exposée a échappé au triage manuel.
///
/// **Le retrait des commentaires n'est pas cosmétique** : les migrations sont
/// très commentées et plusieurs commentaires contiennent le mot `UPDATE` en
/// prose. Attention en particulier à `ON UPDATE CURRENT_TIMESTAMP`, présent dans
/// une vingtaine de migrations — c'est du DDL, pas un statement `UPDATE`.
///
/// # Deux limites, et elles sont OUTILLÉES et non simplement déclarées
///
/// Cet analyseur est **volontairement naïf** : il ne connaît ni les commentaires
/// de bloc `/* */`, ni les littéraux entre apostrophes. Les deux limites sont
/// tenues par un test chacune (`post_restore.rs`), parce qu'une hypothèse sur
/// le contenu du dépôt qui n'échoue pas bruyamment quand elle cesse d'être
/// vraie est exactement le « garde-fou muet » que ce module existe pour
/// empêcher.
///
/// 1. **`/* */` — risque de FAUX NÉGATIF au triage.** Un `UPDATE` enfermé dans un
///    commentaire de bloc, ou un `;` à l'intérieur d'un tel bloc, décale le
///    découpage et peut faire rendre `false` au prédicat du triage P7
///    (`writes_data`) : la migration échapperait alors au triage **en
///    silence**. Tenu par `migrations_contain_no_block_comment`. Les gardes des
///    prompts, elles, passent d'abord `retirer_commentaires_de_bloc` (`tests/lexique/sql.rs`).
/// 2. **`--` ou `;` dans un littéral — risque de SQL CORROMPU à l'exécution.** La
///    troncature au premier `--` et la découpe au premier `;` ignorent les
///    apostrophes ; un `SET label = 'poste -- 4000'` partirait tronqué à MariaDB.
///    Le dépôt contient **déjà** un `;` littéral (`20260505000001_bank_profiles`,
///    `IN (',', ';', '\t')`), inoffensif parce que ce fichier n'est pas rejoué —
///    ce qui montre que le risque n'est pas théorique. Tenu, **sur le SQL
///    réellement exécuté** et lui seul, par `registry_sql_has_no_literal_hazard`.
pub fn split_statements(sql: &str) -> Vec<String> {
    let stripped: String = sql
        .lines()
        .map(|line| match line.find("--") {
            Some(idx) => &line[..idx],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n");

    stripped
        .split(';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
