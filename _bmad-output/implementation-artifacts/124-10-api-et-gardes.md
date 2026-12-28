# Story 124-10 : API et gardes (lot 4J)

Status: review

*Fiche écrite le 2026-12-28, code lu à `fb5b2a22a` (branche `story/solde-4j`). Ni migration, ni changement d'API, ni règle comptable.*

## Story

En tant que développeur de Kesh,
je veux que les gardes qui relisent le code voient tout le code, et que les textes de repli soient ceux du catalogue,
afin qu'un défaut ne passe pas derrière une garde verte.

| Issue | Prio | Verdict |
|---|---|---|
| #727 | P3 | corrigée |
| #2015 | P3 | corrigée |
| #758 | P3 | corrigée |
| #1406 | P3 | corrigée : aucune clé ne manquait, la garde manquait |
| #2191 | P3 | faite par le lot 3D (mêmes fonctions) ; rien ici |
| #2000 | P3 | sort du lot : contrat de l'API, à décider |
| #2156 | P3 | sort du lot : contrat de l'API, à décider |
| #1045 | P3 | sort du lot : contrat de l'API, à décider |

## #727 — un seul balayeur lexical

**Défaut.** Chaque garde avait sa façon de retirer commentaires et tests. Un `/*` ou un `//` dans une chaîne, un commentaire imbriqué ou un `#[cfg(test)]` mal placé pouvait lui cacher du code.

**Geste.** Le balayeur est `crates/kesh-db/tests/lexique/mod.rs`. Il gagne `code_de_production` (sans commentaires ni tests) et `code_sans_chaines` (sans le contenu des chaînes non plus), lit les commentaires imbriqués et le caractère `'\''`, et garde les numéros de ligne. Les tests unitaires de `kesh-api` et de `kesh-db` le chargent sous `#[cfg(test)]`.

L'emploient désormais : `auto_backup`, `exchange_rates`, `services/ecritures` (la garde y était passée depuis `routes/journal_entries.rs`), `services/factures`, `routes/admin`, `routes/vat_codes`, `provider_env`, `admin_backup/export`, `document_storage`, `kesh-db/backup`, `closing_checks`, `common/source_assainie` (et les gardes qui passent par lui), `vat_rates_acces_garde`, `prompts_amorcage`. `util::code` est retiré.

**Test.** `lexique_sondes.rs` : trois sondes neuves (commentaire imbriqué, quote échappée, code de production). Rouges sur le balayeur remis dans son ancien état, vertes ensuite. Des cas de montage dans `admin`, `auto_backup`, `export`, `document_storage`, `closing_checks`, `audit_label_registry` et `prompts_amorcage`.

**Reste.** Gardent leur propre lecteur : `mcp_gardes_lexicales`, `mcp_prompts_lexical`, `textes_coherents`, `audit_route_registry`, `exports_global_e2e`, `admin_pat_denied_e2e`, `refresh_tokens_repository`, `services_motif`, `arrondi_centime`, `date_du_jour`. L'issue ne les nomme pas.

## #2015 — le détecteur d'écritures des comptes clos

**Défaut.** `bank_account_closed_inventory.rs` avait sa copie du détecteur. Elle ne voyait ni `INSERT` sans `INTO`, ni `DELETE alias FROM`, ni `UPDATE … JOIN`, ni `TRUNCATE`.

**Geste.** Le détecteur de `journal_frozen_inventory.rs` passe dans `kesh_db::sql_lexical::ecritures_du_texte` ; les deux inventaires l'appellent.

**Test.** Les quatre formes, dans `the_diff_reports_both_directions_on_a_built_case` : aucune vue par l'ancien détecteur, toutes vues ensuite. Sites relevés : 50 → 52. Les deux de plus sont des messages d'erreur (« … après INSERT bank_accounts »), dans des fonctions déjà classées : aucun écrivain nouveau.

## #758 — tout repli égale le catalogue

**Inventaire** (5640 clés littérales de `frontend/src`) : 5558 justes, 57 en écart, 11 à deux replis (déjà tolérées, motif écrit), 14 à repli non littéral, aucune absente. Des 57, 15 ne différaient que par l'écriture Fluent des variables et des accolades.

**Geste.**
- 41 clés (53 sites) prennent le texte du catalogue, celui que l'écran montre déjà.
- `error-conflict` disait autre chose que son repli : à un conflit de numéro d'écriture, l'écran montrait « Ressource déjà existante ». Nouvelle clé `journal-entries-number-conflict`, dans les quatre langues : « Conflit de numérotation — veuillez réessayer ».
- Garde générale dans `i18n-repli-divergent-actif.test.ts` : toute clé littérale, sans préfixe. Deux listes closes d'exceptions (11 et 14) ; une exception sans écart rougit.

**Angles morts.** Les 14 replis non littéraux (gabarit JS, constante) ne sont pas comparés par la garde ; relus un à un, ils disent le texte du catalogue. Les clés composées restent à `i18n-keys.test.ts`.

## #1406 — toute clé du serveur est au catalogue

**Inventaire.** Aucune clé manquante.

**Geste.** `crates/kesh-api/tests/i18n_cles_au_catalogue.rs` part du symptôme : tout littéral en forme de clé du code de `kesh-api` et de `kesh-qrbill` est dans les quatre catalogues, ou dans une liste close de ce qui n'est pas une clé. Les débuts de clé composée ont leur liste, avec la garde qui tient leurs valeurs. Les types de rapport et les 30 codes de notice de TVA y sont contrôlés.

**Test.** Sondes par famille de sites. Mutations sur une copie : quatre clés ôtées d'un catalogue (une de la QR-facture, une d'erreur, une de notice, une de rapport), trois tests rouges, chaque clé nommée.

**Angle mort.** Une clé sans tiret passée par une variable.

## Tests exécutés

Essais ciblés seulement ; ni gate complet, ni `clippy`, ni E2E (à la réunion des lots).

- **Rust** : 452 tests choisis (gardes, `kesh-i18n`, modules touchés) sur l'arbre non commité : 451 verts, un rouge, la sonde neuve de `document_storage` (le détecteur sautait un appel écrit sur la ligne d'un `fn`). Corrigé, puis `document_storage` rejoué : 27 sur 27.
- **Front** : 4906 tests de 242 fichiers : 4904 verts, deux rouges qui attendaient l'ancien texte de repli. Accordés, puis rejoués avec les gardes i18n : 241 passed (241).
- `npm run check` : 0 erreur (avant la correction de ces deux tests). `npm run lint-i18n-ownership` : vert.
- `cargo fmt --all --check` : vert.

## Notes de version

- **Écritures** : quand deux écritures reçoivent le même numéro au même moment, le message dit maintenant « Conflit de numérotation — veuillez réessayer », et non plus « Ressource déjà existante » (#758).
