# Solde, lot 1D : multi-devises, côté serveur

Status: review

*Lot de l'epic de solde, code lu à `2e3df367f` (`main`, version 0.31.0). Douze issues, toutes retenues. Ni migration, ni route, ni champ, ni code d'erreur d'API nouveau.*

## Issues et verdicts

| Issue | Verdict | Fichier de production |
|---|---|---|
| #1280 | corrigée | `kesh-api/src/routes/accounts.rs` |
| #1281 | corrigée | `kesh-db/src/repositories/accounts.rs`, `kesh-api/src/errors.rs` |
| #1290 | corrigée | `kesh-api/src/routes/journal_entries.rs`, `errors.rs` |
| #1293 | corrigée | mêmes fichiers |
| #1294 | corrigée | `kesh-db/src/repositories/journal_entry_fx.rs` |
| #1302 | corrigée | descriptions MCP, guide de l'API, manuel |
| #1303 | corrigée | `kesh-db/src/repositories/account_balances.rs` |
| #1307 | corrigée (texte et test) | même fichier |
| #1308 | corrigée | même fichier |
| #1311 | corrigée | `kesh-api/src/routes/journal_entries.rs` |
| #1319 | corrigée (texte) | guide de l'API, fiche 37-3b |
| #1323 | corrigée | `kesh-api/src/routes/journal_entries.rs` |

## Geste et test par issue

- **#1280** — La réactivation d'un compte passe par `retry_app_on_deadlock`, comme l'archivage. Test : `account_reactivation_is_replayed_when_it_is_the_deadlock_victim` (rouge : 500).
- **#1281** — Créer, dans une société multi-devises, un compte sans devise avec des comptes de change propres : le message parle du compte, non du mode. Raison interne `UnexpectedOnCreate`, rendue `unexpected` à l'API : code et `details` inchangés. Une société mono-devise garde son message. Test : `creation_sans_devise_avec_comptes_propres_le_message_parle_du_compte`.
- **#1290 et #1293** — `FX_AMOUNT_MISMATCH` a un message par cause : CHF contraire au cours (inchangé), aucun cours possible, `chf` contraire à `debit`/`credit`. Code et `details` inchangés. Un seul commit : même geste. Tests : `chf_contraire_au_debit_le_message_le_dit`, `chf_sans_cours_possible_le_message_demande_le_cours`.
- **#1294** — Le dépôt rejuge la partie en devise de chaque ligne (`check_foreign_line`), une fois la provenance et le cours arrêtés. La contre-passation, qui recopie des lignes enregistrées, en reste exemptée : elle n'est jamais refusée de ce fait. Erreur `DbError::FxLine`, rendue comme `AppError::FxLine`. Test : `le_depot_refuse_une_ligne_en_devise_fausse` (rouge : contrainte `CHECK`).
- **#1302** — « devise principale » remplace « CHF » dans les descriptions MCP des quatre rapports et dans le guide, là où le texte énonce la règle. « CHF » reste où il est un fait : `baseCurrency`, champ `chf`, montants légaux, comptabilité fournisseurs. Le chapitre multi-devises du manuel dit déjà que le CHF est la devise principale : inchangé. Test : `descriptions_sans_devise_en_dur`.
- **#1303** — `somme_en_devise` ne prend plus que des `&'static str`. L'exemple `compile_fail` de sa documentation le garde.
- **#1307** — La documentation de `balances_as_of` dit que `None` rend aussi les comptes archivés. Aucun appel de production ne passe `None`. Test : `none_rend_aussi_les_comptes_archives` (vert par nature).
- **#1308** — Au-delà de 10 000 identifiants, la requête lit tous les comptes de la société, puis filtre. Test : `une_tres_longue_liste_rend_les_memes_soldes`, 70 000 identifiants (rouge : erreur 1390 de MariaDB).
- **#1311** — Avec `side`, des colonnes `debit` et `credit` à 0 valent des colonnes absentes : le CHF est calculé, à l'écriture, à l'ouverture et au complément. Sans `side`, la ligne reste refusée. Tests : `colonnes_a_zero_avec_un_cote_le_chf_est_calcule`, `colonnes_a_zero_sans_cote_restent_refusees`.
- **#1319** — Le code est juste. Le guide et l'exigence FR-37-3b-8 disent maintenant quel `FX_ACCOUNT_INVALID` porte `details.entry`.
- **#1323** — Message de catalogue, quatre langues. Test : `conversion_sans_deux_ecritures_message_du_catalogue`.

`messages_dans_les_quatre_langues` contrôle les quatre clés ajoutées.

## Essais joués

Règle du lot : seuls les tests des corrections. Le gate complet et l'E2E complet se jouent sur la fusion des lots.

- **Rouge**, sur `2e3df367f` avec les tests neufs seuls : 17 tests, 10 rouges, chacun pour la raison attendue ; les 7 verts sont les tests existants de `account_balances` et celui de #1307.
- **Vert**, avec tous les correctifs, même code que le dernier commit de code : 72 tests, 72 verts. Tests neufs ; binaires `account_balances`, `journal_entries_foreign_currency`, `journal_entry_conversions` ; tests choisis des écritures en devise par l'API, des comptes propres et des descriptions MCP.
- `cargo fmt` et `clippy` de l'espace de travail : verts, joués avant l'allègement de la règle d'essais.

**N'a pas tourné** : l'exemple `compile_fail` de #1303 (`nextest` ne lance pas les exemples de documentation) ; les tests de cohérence des textes et du manuel (`textes_coherents`, `mcp_matrice_manuel`) ; les commits intermédiaires un à un. Le test de #1302 n'a pas été vu rouge : les textes d'avant contiennent « CHF ».

## Notes de version

- Réactiver un compte ne rend plus une erreur interne quand une écriture se passe au même moment.
- Un montant CHF refusé sur une ligne en devise dit maintenant ce qui ne va pas : le cours saisi, l'absence de cours possible, ou un montant contraire au débit ou au crédit.
- Créer un compte sans devise avec des comptes de change propres : le message demande de donner une devise au compte.
- API : une ligne en devise envoyée avec `side` et des colonnes `debit` et `credit` à 0 est acceptée, le montant CHF est calculé (écritures, soldes d'ouverture et complément).
- API : le refus d'une conversion qui n'a pas deux écritures s'affiche dans la langue de l'installation.
