# Story tva8-1a : Gel de compte — les deux bornes, leur pose et leur levée

Status: ready-for-dev

<!-- Fiche écrite le 2026-12-03 par l'orchestrateur de l'epic (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-8 — Gels de compte et emboîtement des gels (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-tva-8-gels.md`). **Branche** : `story/tva8-1a-gel-de-compte-bornes`, partie de
`epic/tva-8-gels`. **Issue** : aucune. **Migration** : oui, DDL seul, non breaking. **Dépend de** : rien. **Bloque** :
tva8-1b (qui lit les bornes pour refuser), tva8-2.

**Splitting préventif** (§ *Règle de splitting préventif* de `CLAUDE.md`, décompte des crates Rust et des paquets
npm) : `kesh-db`, `kesh-api`, `kesh-i18n` (catalogues), `frontend` — quatre modules, sous le seuil. Le refus des
écritures sur un compte gelé est **hors** de cette story (tva8-1b) : ici, les bornes existent, se posent, se lèvent, se
lisent et se montrent, mais ne refusent encore rien.

## Story

En tant que **comptable ou administrateur d'une société**,
je veux **geler un compte jusqu'à une date, soit entièrement, soit pour ses seuls montants**, et en tant
qu'**administrateur** pouvoir **lever ce gel avec un motif**,
afin que **les lignes d'un compte rapproché ou clôturé ne puissent plus changer** (tva8-1b), sans figer toute la
société comme le fait le verrou de période.

## Contexte

**La conception** (§ 7.1, hors dépôt) : deux colonnes s'ajoutent à `accounts`, `frozen_full_through` et
`frozen_amounts_through`, deux dates nullables. Deux dates plutôt qu'une date et un niveau : on peut geler les
**montants** jusqu'au dernier relevé et **tout** geler jusqu'à la clôture précédente.

- **Complet** : aucune ligne de ce compte datée jusqu'à la borne ne se crée, ne se modifie, ne se supprime ni ne se
  recode. Son écriture est en lecture seule.
- **Montants** : les mêmes refus valent pour le montant, le compte, la date, la création et la suppression. Restent
  modifiables les attributs (libellé, projet, code TVA sauf ligne figée par un décompte, lettrage, justificatifs).
- **Pose** par l'Administrateur ou le Comptable ; **levée** par l'Administrateur seul, avec motif, sur le modèle du
  verrou de période. L'audit enregistre `account.frozen` et `account.unfrozen`. Une contre-passation datée après la
  borne reste permise.

**Le modèle dans le code** : le verrou de période (Story 24-4c, #380) — `companies::lock_books` et
`companies::unlock_books` (`crates/kesh-db/src/repositories/companies.rs`, `pub async fn lock_books` et `pub async fn unlock_books`, vers les lignes 1190 et 1268 au kickoff), routes
`POST /api/v1/companies/current/books-lock` (rôles Admin et Comptable, `comptable_routes`) et
`POST /api/v1/companies/current/books-lock/release` (Admin seul, `admin_routes`), dans
`crates/kesh-api/src/lib.rs`. Cette story en reprend les gardes de valeur, une par une (AC-4, AC-5), en les
appliquant à **chacune** des deux bornes.

**Ce que cette story ne fait pas** : aucun refus d'écriture (tva8-1b) ; aucune fonction de décision (tva8-1b, tva8-2) ;
aucun gel automatique (le rapprochement ne pose rien) ; pas d'effet sur les comptes enfants (un gel vaut pour le compte
qui le porte, et lui seul).

## Acceptance Criteria

### Schéma

**AC-1 — Migration.** Un fichier `crates/kesh-db/migrations/2026121000000N_account_freezes.sql` (horodatage
postérieur à toute migration de `main` et de la branche de l'epic au moment du commit) ajoute à `accounts` deux
colonnes `frozen_full_through DATE NULL` et `frozen_amounts_through DATE NULL`, sans valeur par défaut, en **DDL
seul** (aucun `UPDATE`, `INSERT`, `DELETE`). Elle ne touche pas `_kesh_version` : non breaking (P1, P3 — `ADD COLUMN`
nullable). Elle ajoute :

- la ligne de `docs/migrations-idempotence-audit.md` (verdict et justification), avec l'en-tête `## Table d'audit (N
  migrations)`, la ligne `Total` et les trois compteurs de partition **recomptés** depuis le tableau (P5) ;
- le schéma de test `crates/kesh-db/test-schema/0001_schema_squash.sql` resynchronisé (procédure du `README.md` du
  même dossier ; `test_schema_guard.rs` vert) ;
- le triage P7 : le détecteur de `post_restore.rs` ne la classe pas comme backfill (DDL seul) ;
  `every_data_backfill_migration_is_triaged` reste vert sans entrée nouvelle ;
- P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relu, chaque site inspecté et cité au Change Log.
  Le site positionnel qui porte un total codé en dur existe : `upgrade_path_preserves_data`
  (`crates/kesh-db/tests/migrations_upgrade_path.rs`, `assert_eq!(total, 99, …)` et son message, puis
  `let n_before_upgrade_window = total - 65;`). Les deux nombres se bougent **du même pas** (total + 1,
  soustracteur + 1 : la frontière de 34 migrations ne bouge pas, faute de quoi la fenêtre glisse et le test rougit sur
  `COUNT(accounts)` et non sur son compteur), avec l'historique en commentaire (« Story tva8-1a : 65 → 66, frontière
  inchangée ») et le message de l'assertion de `apply_migrations_up_to` qui cite `total - 65` et `total == 99` ; les
  autres occurrences de ces deux valeurs dans le même fichier suivent (doc-comment « `total - 65` migrations
  appliquées » du test, commentaire « sauf les 65 dernières », `.expect("apply_migrations_up_to(total - 65) failed")`,
  message « 99 migrations attendues (98 précédentes + … ) » et la liste des ajouts en commentaire) — le développeur
  grepe les **valeurs** `\b65\b` et `\b99\b` dans le fichier, non une phrase. Les autres sites du grep sont relatifs
  (`pre_upgrade_backup/tests.rs`, `sauvegarde_avant_migration.rs`, `assert_eq!(total, avec_cle)` de
  `grouped_settlements.rs`) ou résolus par version (`common::migrations_before`, dans `accounts_role_backfill.rs`,
  `audit_log_company_id_backfill.rs`, `closing_accounts_backfill.rs`, `invoice_lines_revenue_account_backfill.rs`,
  `journal_entry_number_sequences_bootstrap.rs`, `lettering_documents_backfill.rs`) et ne bougent pas. Valeurs
  **recomptées** à la fusion (TVA-1 ajoute aussi une migration) ;
- le registre des checksums **`crates/kesh-db/migrations.sha384`** (append-only, une ligne `<version> <sha384>` par
  migration) : la nouvelle migration s'y **inscrit** — c'est le geste qui la déclare publiée —, faute de quoi
  `published_migrations_keep_their_checksums` (`test_schema_guard.rs`) rougit (« migration(s) absente(s) du registre ») ;
  la somme se calcule sur le fichier **final** (P8 : une fois inscrite, elle ne se modifie plus) ; en conflit avec
  TVA-1 à l'intégration, garder les deux lignes.

**AC-2 — Sauvegarde et restauration.** Les deux colonnes voyagent dans le `.keshbackup` (export et import
d'installation) sans code neuf : l'export lit les colonnes au schéma (`backup::export_table`, liste tirée de
`information_schema`), et l'import ne refuse qu'une colonne `ColumnConstraint::is_required` (`NOT NULL` sans
défaut, `backup.rs`, `is_required`) — constat relu au code et cité au Change Log. Un `.keshbackup` antérieur, sans
les colonnes, s'importe : les bornes y valent `NULL` (aucun compte gelé), **sans** entrée à
`ABSENCES_ADMISES_EPIC_37` (réservée à l'Epic 37). Un test le prouve, sur le patron de
`full_import_keeps_mirrors_and_takes_a_0_19_0_backup_without_them` (`kesh-api/tests/admin_full_import_e2e.rs`,
Story 47-1 : une sauvegarde sans `mirror_account_id` s'importe, colonne facultative). L'export CSV global : la table
`accounts` y est exportée par liste explicite de colonnes (`serialize_accounts_csv`,
`crates/kesh-api/src/exports/csv_tables.rs`) et la garde `chaque_colonne_du_schema_est_exportee_ou_ecartee` (même
fichier) rougit sur toute colonne du schéma de test absente de l'en-tête : les deux colonnes **s'y ajoutent**
(`AAAA-MM-JJ` ou cellule vide, par `fmt_opt_date`), **en fin de ligne, après `mirror_account_id`** : les colonnes
d'avant ne bougent pas (convention des Stories 37-1 et 47-1 ; un lecteur par position ne se décale pas), sous les
noms `frozen_full_through` puis `frozen_amounts_through`. À mettre à jour avec elles, tous dans le même fichier : le
littéral `Account { … }` de `sample_account()` (le seul littéral d'`Account` hors du dépôt `kesh-db` : il ne compile
plus sans les deux champs), les en-têtes écrits en dur par les tests de sérialisation d'`accounts.csv`
(`serialize_accounts_csv_includes_role_and_postable`, qui fige l'en-tête entier et son message « 16 colonnes » ;
`serialize_accounts_csv_carries_the_mirror_account`, dont `header.last() == "mirror_account_id"` et
`ends_with(";42")` ne tiennent plus — le miroir se lit alors à son index tiré de l'en-tête, comme dans
`serialize_accounts_csv_carries_currency_and_own_fx_accounts`), avec un test de sérialisation neuf (date posée,
cellule vide). `exports_global_e2e.rs` ne fige pas l'en-tête d'`accounts.csv` (il y lit la seule position de
`company_id`, relu à la validation P5) : rien à y changer.

**AC-2 bis — Une restauration qui lève un gel se voit.** La restauration d'une sauvegarde (import d'installation,
`crates/kesh-api/src/routes/admin.rs`) peut retirer ou reculer une borne : c'est une levée, et elle doit laisser une
trace, comme le recul du verrou de période y écrit `books.restored` (même fichier, bloc « Story 24-4c (#380) : la
borne a-t-elle RECULÉ ? »). Les bornes des comptes de la société sont lues **avant** le remplacement des tables et
relues après, dans la même transaction, appariées par **numéro de compte** (les identifiants d'une sauvegarde ne sont
pas ceux de l'installation ; le numéro est unique par société, `uq_accounts_company_number`, et l'installation n'a
qu'une société : la première, `ORDER BY id LIMIT 1`, comme la lecture de `books_lock_before`) ; la lecture « avant »
se place **avant** `restore_tables_in_tx` (au même endroit que `books_lock_before`, donc **après** l'appel de
`write_pre_import_backup`, ses échecs convertis en `AdminFullImportFailed` comme ceux de `books_lock_before` : le test
`echecs_avant_sauvegarde_tous_convertis` d'`admin.rs` compte les `?` et les constructions d'erreur du segment qui
précède la sauvegarde et rougirait sur une lecture placée plus haut), la lecture « après » à côté de
celle de `books_lock_after`, et un compte sans borne avant n'entre jamais dans la comparaison ; pour chaque compte dont une borne a reculé ou disparu (compte absent après compris), une
entrée `account.freeze_restored` (et non `account.unfrozen`, qui n'a qu'un producteur), entité `account`, identifiant
du compte restauré (ou `0` s'il n'existe plus), signée comme `books.restored` (`MIN(id)` des administrateurs du jeu
restauré, `triggered_by_user` au détail), `details` = `{ "number", "before": { "fullThrough", "amountsThrough" },
"after": { … }, "motif": "restauration de sauvegarde", "triggered_by_user" }`. Libellé d'audit, registre des libellés
et quatre catalogues comme `account.frozen` (AC-7). ⛔ L'écriture se fait **dans `run_backup_and_restore`**
(`routes/admin.rs`), par `NewAuditLogEntry::user(audit_uid, …)` comme `books.restored` : c'est un site de la garde
`audit_acteur_garde.rs`, dont la ligne `("crates/kesh-api/src/routes/admin.rs", "run_backup_and_restore", User, 2,
Restauration, …)` passe à **3** (une boucle sur les comptes reste un seul site textuel) ; sans cette mise à jour la
garde rougit en nommant fichier, fonction et motif. Si l'écriture est déplacée dans une fonction de `kesh-db`, c'est
une ligne neuve de `SITES` (`User, 1, Restauration`) et ses références, non un retrait. Test : une sauvegarde prise
avant la pose d'un gel, importée après, écrit l'entrée ; une sauvegarde qui porte le même gel n'en écrit aucune ; une
sauvegarde qui avance la borne n'en écrit aucune. Le manuel d'administration le dit (AC-10).

### Domaine et dépôt

**AC-3 — Entité et lectures.** `Account` (`crates/kesh-db/src/entities/account.rs`) porte
`frozen_full_through: Option<NaiveDate>` et `frozen_amounts_through: Option<NaiveDate>`, lues par la liste de
colonnes du dépôt (`COLUMNS`, `crates/kesh-db/src/repositories/accounts.rs`). **Aucune** écriture existante du compte
ne les modifie : `create`, `update` (remplacement complet), `apply_groups`, `archive`, `reactivate`, `bulk_create*`
les laissent telles quelles (un compte créé naît sans gel). `NewAccount` et la structure de modification du compte
**ne reçoivent pas** ces champs : les bornes ne s'écrivent que par `freeze` et `unfreeze` (et un littéral de
`NewAccount`, écrit dans des dizaines de tests, ne bouge pas). Test : un `update` d'un compte gelé conserve ses deux
bornes.

Les deux bornes sont **indépendantes** : aucune relation n'est imposée entre elles (un gel complet postérieur au gel
des montants rend celui-ci sans effet jusqu'à sa propre borne ; tva8-1b applique le plus strict à la date). Test :
une pose de `fullThrough` postérieure à `amountsThrough` est acceptée.

**`version` du compte** : la pose et la levée font avancer `version` (`version = version + 1`), comme l'archivage et
la réactivation (`accounts.rs`, `UPDATE accounts SET active = FALSE, version = version + 1`) : une modification
ouverte sur une version antérieure reçoit le `409` de verrou optimiste et relit le compte, au lieu de manquer en
silence un changement du compte (le défaut qu'écrit `docs/api-external.md` pour le parent d'une réactivation, « sans
hausse de sa `version` »). Les routes de gel ne prennent pas de `version` en entrée (comme `books-lock`) : le verrou
`FOR UPDATE` les sérialise. Test : la `version` rendue vaut la précédente plus un, et un refus la laisse inchangée.

**Le snapshot d'audit des comptes ne change pas** : `account_snapshot_json` (`accounts.rs`, lu par `account.created`,
`.updated`, `.archived`, `.reactivated`) ne porte pas les bornes ; un changement de borne se retrouve à
`account.frozen`, `account.unfrozen` et `account.freeze_restored`, non aux autres actions (choix au registre). Les
colonnes entrent, elles, à `COLUMNS`/`columns!()` et à `Account` : le littéral d'`Account` de `csv_tables.rs` est le
seul à compléter (AC-2).

**AC-4 — Pose (`accounts::freeze`).** `freeze(pool, acteur: Acteur, company_id, account_id, full_through:
Option<NaiveDate>, amounts_through: Option<NaiveDate>, aujourd_hui: NaiveDate) -> Result<Account, DbError>` pose ou
**avance** l'une des bornes, ou les deux. Une borne `None` en entrée signifie « ne pas toucher cette borne ».
L'acteur est l'`Acteur` de la requête (`From<&CurrentUser>`, `crates/kesh-api/src/audit.rs`) : la route est ouverte
aux clés `read-write`, et une pose par une clé s'écrit à son nom (#431, Story 35-8a1). ⛔ Pas de `user_id: i64` nu ni
de `NewAuditLogEntry::user` : la garde `crates/kesh-api/tests/audit_acteur_garde.rs` inventorie ces sites (`lock_books`
y figure `AConvertir`, c'est une dette, non un patron). Gardes, dans cet ordre :

1. aucune des deux bornes fournie → `InvalidInput("accountFreezeNothingToDo")` ;
2. une borne fournie ≥ `aujourd_hui` → `InvalidInput("accountFreezeBoundNotPast")` — même motif que
   `BOOKS_LOCK_BOUND_NOT_PAST` : une borne posée au jour même refuserait la contre-passation du jour, datée du jour ;
3. transaction ; lecture verrouillée du compte (`FIND_BY_ID_FOR_UPDATE_SQL` de `accounts.rs`, réutilisée — DRY) ;
   absent, ou `company_id` différent → `ROLLBACK`, `NotFound` (même réponse dans les deux cas : l'existence d'un compte
   d'une autre société ne se révèle pas) ;
4. pour chaque borne fournie dont la valeur courante est non nulle : nouvelle valeur ≤ courante →
   `IllegalStateTransition` (avancer veut dire avancer ; reculer relève de la levée) ;
5. `UPDATE` des seules bornes fournies et de `version` ; audit `account.frozen` par `NewAuditLogEntry::par(acteur,
   …)`, entité `account`, identifiant du compte, `details` = `{ "before": { "fullThrough", "amountsThrough" },
   "after": { … } }` ;
6. `COMMIT` ; rend le compte relu.

Le verrou pris est la seule ligne du compte, en exclusif : aucun autre verrou de compte, de société ni d'écriture, donc
aucun ordre de verrous à tenir avec les écrivains d'écritures, qui liront ces bornes en partage (tva8-1b, AC-3) et se
sérialiseront avec la pose. La lecture `FOR UPDATE` se fait par identifiant seul (`FIND_BY_ID_FOR_UPDATE_SQL`, sans
filtre de société) : le compte d'une autre société est donc verrouillé le temps du `ROLLBACK` qui suit, sans rien
révéler ni modifier — assumé, pour ne pas dupliquer la requête. **Rejeu sur interblocage** : `freeze` et `unfreeze` ne
forment pas de cycle entre elles, mais leur verrou exclusif **en attente** sur un compte peut entrer dans un cycle avec
des écrivains qui lisent plusieurs comptes en partagé (tva8-1b, AC-3 : une demande partagée neuve attend derrière une
demande exclusive en file sur la même ligne), et InnoDB désigne alors comme victime la transaction la plus légère —
la pose ou la levée. Leurs handlers sont donc enveloppés par `crate::retry::retry_app_on_deadlock`, comme
`archive_account` (`routes/accounts.rs`, `retry_app_on_deadlock("accounts::archive", …)`, même enveloppe ; l'archivage
verrouille, lui, d'autres lignes en plus de la sienne — ses doc-comments le disent —, la pose et la levée n'en
verrouillent aucune autre) ; leurs routes restent classées `SansEcritureAuJournal` (AC-7), statut qui ne dit rien de l'enveloppe.

Le gel se pose sur un compte **archivé** comme sur un actif (aucune garde d'état : un compte archivé porte des lignes
anciennes). Il se pose sur un compte non imputable sans effet (aucune ligne ne s'y écrit) : l'écran n'offre l'action
que pour un compte imputable (AC-9) — choix au registre.

**AC-5 — Levée (`accounts::unfreeze`).** `unfreeze(pool, acteur: Acteur, company_id, account_id, full_through:
FreezeTarget, amounts_through: FreezeTarget, motif: String, aujourd_hui) -> Result<Account, DbError>` où
`FreezeTarget` (type public de `crates/kesh-db/src/entities/account.rs`, posé à côté de `MirrorChange::{Unchanged,
Clear, Set}`, dont il reprend le patron à trois états — `MirrorChange` vit dans l'entité, non dans le dépôt) vaut
`Keep` (ne pas toucher), `Remove` (retirer la borne) ou `MoveBack(date)` (reculer la borne).
Gardes, dans cet ordre :

1. motif blanc → `InvalidInput("accountUnfreezeMotifRequired")` ;
2. les deux cibles `Keep` → `InvalidInput("accountFreezeNothingToDo")` ;
3. une cible `MoveBack(d)` avec `d ≥ aujourd_hui` → `InvalidInput("accountFreezeBoundNotPast")` (le trou béant
   qu'avait le déverrouillage des livres, fermé ici d'emblée) ;
4. transaction, compte `FOR UPDATE` (même lecture qu'à l'AC-4), absent ou autre société → `NotFound` ;
5. pour chaque cible non `Keep` : borne courante nulle → `IllegalStateTransition` (rien à lever : `account.unfrozen`
   n'a qu'un producteur et ne ment jamais) ; `MoveBack(d)` avec `d ≥` courante → `IllegalStateTransition` (lever
   n'avance pas ; plus strict que `unlock_books`, qui admet la borne égale) ;
6. `UPDATE` des bornes visées et de `version` ; audit `account.unfrozen` par `NewAuditLogEntry::par(acteur, …)`,
   entité `account`, `details` = `{ "before": { "fullThrough", "amountsThrough" }, "after": { … }, "motif" }` (même
   forme qu'à l'AC-4) ;
7. `COMMIT` ; rend le compte relu.

La levée est fermée aux clés (route d'administration) : l'`Acteur` n'y porte jamais de clé, mais la même signature
qu'à la pose évite un site `NewAuditLogEntry::user` de plus à inventorier.

**AC-6 — Tests du dépôt** (fichier neuf `crates/kesh-db/tests/account_freezes.rs`, base de test par
`#[sqlx::test]` sur le schéma de test) : chaque garde des AC-4 et AC-5 a son test, qui vérifie aussi que **rien n'est
écrit** sur un refus (bornes et `version` relues, aucune ligne d'audit) ; la pose de chacune des deux bornes seule et
des deux ensemble ; l'avance ; le recul et le retrait par la levée ; l'isolation entre sociétés (le compte d'une autre
société rend `NotFound`, sans écriture) ; l'audit exact (action, entité, `details`, acteur : un `Acteur` porteur d'une
clé écrit `actor_type = api_key` et `actor_api_key_id`) ; la `version` avancée d'une unité. `aujourd_hui` y est une
date **fixe** passée en argument (jamais tirée de `Utc::now()` ni de `.date_naive()` : la garde
`crates/kesh-api/tests/date_du_jour_garde.rs` balaie aussi `crates/*/tests` et rougirait).

### API

**AC-7 — Routes.**

- `POST /api/v1/accounts/{id}/freeze` — rôles Administrateur et Comptable (`comptable_routes`), clé d'API
  `read-write` admise (comme `books-lock`), clé `read` refusée (`403 API_KEY_READ_ONLY`) ; corps `{ "fullThrough"?:
  "AAAA-MM-JJ", "amountsThrough"?: "AAAA-MM-JJ" }` (champs absents = ne pas toucher ; `null` refusé en
  `400 VALIDATION_ERROR`, pour qu'un client ne croie pas lever par la pose) ; `200` avec le compte.
- `POST /api/v1/accounts/{id}/freeze/release` — Administrateur seul (`admin_routes`, donc fermée aux clés :
  `403 API_KEY_ADMIN_FORBIDDEN`) ; corps `{ "fullThrough"?: "AAAA-MM-JJ" | null, "amountsThrough"?: "AAAA-MM-JJ" |
  null, "motif": string }` — champ absent = `Keep`, `null` = `Remove`, date = `MoveBack` ; `200` avec le compte.
  `motif` porte `#[serde(default)]` : absent, il vaut la chaîne vide et rend le même `400` que le motif blanc (non le
  `422` en texte d'un champ requis manquant).
- **Les dates reçues** : distinguer « absent » de `null` se fait par le désérialiseur existant `present_or_null`
  (`crates/kesh-api/src/routes/accounts.rs`, réutilisé — DRY) sur des `Option<Option<NaiveDate>>`, sous
  `#[serde(default, deserialize_with = "present_or_null")]` comme les champs à trois états d'`UpdateAccountRequest`
  (sans `default`, un champ absent n'est plus « absent » mais une erreur) ; à la pose, `Some(None)` (le `null`) rend
  `AppError::Validation` (`400 VALIDATION_ERROR`) dans le handler, avant tout appel du dépôt ; ⚠️ `date_opt`
  de `dates_recues.rs` ne convient pas, il rend `null` et l'absence identiques (`None`). La plage d'années se contrôle
  donc dans le handler, avant tout usage, par `dates_recues::borner_opt(req.full_through.flatten(), "fullThrough")`
  et `borner_opt(req.amounts_through.flatten(), "amountsThrough")` (`borner_opt` prend un `Option<NaiveDate>` :
  `flatten()` sur le double `Option` ; `400 VALIDATION_ERROR`, classe B), et les quatre champs entrent à la liste
  `EXCEPTIONS` de `crates/kesh-api/tests/dates_recues_garde.rs` en `ClasseB`, comme `LockBooksRequest.through` et
  `UnlockBooksRequest.through` — sans quoi la garde rougit (la preuve de classe B se cherche au fichier : les deux
  structures de requête ont les mêmes noms de champ, d'où un test par champ et par route). ⚠️ Le même fichier code en
  dur le **nombre de champs datés de l'inventaire** : `const COMPTE_CHAMPS: usize = 74` (`l_inventaire_n_est_pas_vide`,
  qui égale aussi `bornes + EXCEPTIONS.len()` à ce nombre) passe à **78** (quatre champs neufs, tous bornés par
  exception de classe B), avec le décompte en commentaire de la fonction et celui de la constante ; la valeur se
  **recompte** depuis l'inventaire au commit, non depuis celle d'ici. Les **deux structures de
  requête et les deux handlers vivent dans `routes/accounts.rs`** : `present_or_null` y est privé (`fn`, non `pub`),
  et ne se déplace pas. **Noms retenus** (les registres des tests de structure les citent : `EXCEPTIONS` par
  `(fichier, structure, champ)`, `audit_route_registry.rs` par `module::handler`) : structures `FreezeAccountRequest`
  et `UnfreezeAccountRequest` (`#[serde(rename_all = "camelCase")]`), handlers `freeze_account` et
  `unfreeze_account` — d'où `("routes/accounts.rs", "FreezeAccountRequest", "full_through", ClasseB)` et les trois
  autres entrées de même forme, et `("post", "accounts::freeze_account", Traced, SansEcritureAuJournal)` et
  `("post", "accounts::unfreeze_account", Traced, SansEcritureAuJournal)`. Les deux handlers répondent par l'aide
  locale `response(&state, account)` (elle calcule `letterable` et `currency_locked` que demande
  `AccountResponse::new`), comme `archive_account`, et rendent le compte relu par le dépôt. Un test par champ prouve le refus d'une année hors de 1000 à 9999, sous la forme des lignes
  de `dates_bornes_e2e.rs` (`"POST books-lock through"` en est le patron), quatre lignes neuves. ⚠️ Le patron de la
  levée des livres (`c_verrou_retrait`) est `facultatif` parce que `through` absent y **retire** la borne ; ici, un
  champ absent vaut « ne pas toucher », et un corps sans aucune borne rend `accountFreezeNothingToDo` (`400`) : le
  relevé « champ absent » de la macro exige un `2xx`. Chaque ligne porte donc **l'autre borne** dans son corps (une
  date passée valide), et la préparation remet les bornes du compte en SQL avant chaque essai (comme `verrou(m, …)`) :
  à `NULL` pour la pose, à une date postérieure au témoin pour la levée — sans quoi le témoin rend `409`.
- « Aujourd'hui » est la date de Zurich de l'horloge de la requête, comme pour `books-lock` :
  `state.horloge.aujourd_hui()` (`routes/companies.rs`, `lock_company_books`), lue une fois par requête.
- Codes : les trois codes `InvalidInput` des AC-4 et AC-5 (constantes publiques dans `accounts.rs`, comme
  `BOOKS_LOCK_BOUND_NOT_PAST`) entrent à la liste blanche de `AppError` (`crates/kesh-api/src/errors.rs`, à côté de
  `"booksLockBoundNotPast"`) avec un message par locale (quatre catalogues `kesh-i18n`, clés
  `accounts-error-freeze-nothing-to-do`, `accounts-error-freeze-bound-not-past` et
  `accounts-error-unfreeze-motif-required`, sur le patron des `accounts-error-*` existants ; le texte de repli
  écrit dans `errors.rs` **égale** la valeur `fr-CH` de la clé, sans quoi la garde G9 de `textes_coherents.rs`
  rougit) — tous trois traversent la
  frontière en `400` de code `INVALID_INPUT` (bras `DbError::InvalidInput` d'`errors.rs`, comme `booksLockBoundNotPast`) :
  c'est le **message** traduit qui les distingue, et c'est lui que les tests de l'AC-8 vérifient ; `NotFound` → `404` ;
  `IllegalStateTransition` → `409 ILLEGAL_STATE_TRANSITION`, message générique « Transition d'état interdite »
  (`errors.rs`, bras `DbError::IllegalStateTransition`, le texte Rust n'étant que journalisé) — le même que pour le
  verrou des livres ; l'écran prévient ce refus (AC-9) plutôt que de l'expliquer.
- Les registres que les tests de structure exigent, chacun cité au Change Log : `audit_route_registry.rs` (les deux
  handlers, `Traced`, `SansEcritureAuJournal`, comme `archive_account`, rejouée sur interblocage sans écrire au
  journal — AC-4) **et ses assertions de partition, codées en dur**, relevées : dans
  `the_registry_partition_is_what_the_story_declares`, `LIB_ROUTES.len()` (167 à la rédaction → 169), `traced`
  (159 → 161) et `LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len()` (171 → 173) ; dans
  `the_replay_partition_is_what_the_story_declares`, `sans_ecriture` (135 → 137) et `tout.len()` (171 → 173), chacune
  avec son message ; le point (vi) de l'en-tête, qui énumère chaque route `SansEcritureAuJournal` rejouée avec son
  enveloppe et son opération : les deux handlers y entrent (`retry_app_on_deadlock`, opérations `accounts::freeze` et
  `accounts::unfreeze`, aucune preuve dynamique du rejeu, comme `accounts::apply_groups`), et son décompte
  (« trente-sept » → trente-neuf) ; et la phrase du manuel d'administration que
  `le_manuel_dit_le_compte_du_registre` confronte à ces nombres (AC-10). Les valeurs se **recomptent** depuis le
  registre au moment du commit, non s'incrémentent de celles d'ici (un autre epic peut avoir ajouté une route) ;
  `admin_pat_denied_e2e.rs` (la route de
  levée est montée **entre les marqueurs `KESH-ADMIN-ROUTES-BEGIN` et `-END`** de `lib.rs`, à côté de
  `books-lock/release`, et son couple `("POST", "/api/v1/accounts/1/freeze/release")` entre à `ADMIN_COUPLES` ; aucune
  assertion n'y code le total en dur — total, ventilation par méthode et nombre de chemins distincts se dérivent de la
  liste —, mais le décompte écrit en commentaire, au marqueur de `lib.rs` (« exige exactement 57 ») et à la
  doc-comment d'`ADMIN_COUPLES` (« Les 57 constructeurs »), passe à 58 avec son historique) ;
  `audit_labels.rs` (`account.frozen`, `account.unfrozen`, `account.freeze_restored` de l'AC-2 bis, dans l'ordre
  alphabétique de la liste `ACTIONS`, que `les_trois_listes_sont_triees_et_sans_doublon` impose : `account.created`,
  **`account.freeze_restored`, `account.frozen`**, `account.reactivated`, `account.retyped`, **`account.unfrozen`**,
  `account.updated`), sa garde `audit_label_registry.rs`, et les clés `audit-log-action-account-frozen`, `-unfrozen`,
  `-freeze-restored` des quatre catalogues (sur le patron de `audit-log-action-books-unlocked`) ;
  `audit_acteur_garde.rs` : **aucune entrée neuve pour `freeze` et `unfreeze`** (elles écrivent par
  `NewAuditLogEntry::par`, qu'aucun des cinq motifs ne compte), mais la ligne de `run_backup_and_restore` passe de 2
  à 3 (AC-2 bis).
- `AccountResponse` porte `frozenFullThrough` et `frozenAmountsThrough` (`AAAA-MM-JJ`), **absents quand ils sont
  vides** (`skip_serializing_if = "Option::is_none"`, convention de l'Epic 37 pour les champs neufs des comptes :
  le JSON d'un compte non gelé ne change pas), sur `GET /accounts` et toutes les réponses qui rendent un compte
  (`AccountResponse::new`, seul constructeur). Champs additifs. Le serveur MCP (`kesh_plan_comptable`) ne change pas.

**AC-8 — Tests de l'API** (fichier neuf `crates/kesh-api/tests/account_freezes_e2e.rs` ; les tests de l'AC-2 et de
l'AC-2 bis vont dans `admin_full_import_e2e.rs`, à côté de leur patron) : les deux routes, chacun des rôles (Comptable
pose et ne lève pas : `403` ; Consultation ne pose pas : `403` ; clé `read-write` pose, et l'audit porte la clé ;
clé `read` refusée à la pose ; clé refusée à la levée), le corps `null` refusé à la pose, le motif absent rendu en
`400` comme le motif blanc, l'année hors plage refusée, chaque code de refus traversant la frontière HTTP avec son
statut, la réponse portant les bornes (et ne les portant pas pour un compte non gelé), l'isolation entre sociétés
(`404`). Les dates de ces tests se tirent de `common::jour::aujourd_hui_test()` (jamais de `Utc::now()` : la garde
`date_du_jour_garde.rs` rougirait). Un test **de nuit** (patron de `horloge_routes_e2e.rs`, et de `jour_suisse_nuit_e2e.rs`, qui le fait déjà pour
`books-lock` et `books-lock/release` : `HorlogeFixe` à
`2025-12-31T23:30:00Z`, soit le 1er janvier 2026 à Zurich) prouve que « aujourd'hui » est le jour de Zurich : une borne
posée au `2025-12-31` est acceptée, une borne au `2026-01-01` refusée en `accountFreezeBoundNotPast`, à la pose comme
au recul de la levée. Les tests de l'API portent `#[sqlx::test(migrations = "../kesh-db/test-schema")]`, ceux du
dépôt `migrations = "./test-schema"` (les deux graphies que `test_schema_guard.rs` admet).

### Écran

**AC-9 — Plan comptable** (`frontend/src/routes/(app)/accounts/+page.svelte`, fonctions d'appel dans
`frontend/src/lib/features/accounts/accounts.api.ts`, types dans `accounts.types.ts`) :

- la liste montre, pour un compte gelé, une marque « Gelé jusqu'au JJ.MM.AAAA » (gel complet) et/ou « Montants gelés
  jusqu'au JJ.MM.AAAA », dates en forme suisse ;
- l'action **Geler…** (rôles Administrateur et Comptable, compte imputable) ouvre un dialogue à deux champs de date
  facultatifs, préremplis vides, qui rappelle les bornes courantes et ce que veut dire chacune (une phrase) ; chaque
  champ porte un `max` à la veille du jour de Zurich (`dayBefore(todayInZurich())`, comme le verrou de période de
  *Paramètres*) et un `min` au lendemain de la borne courante s'il y en a une. Ce `dayAfter` **existe déjà**
  (`features/exchange-rates/exchange-rates-grid.ts`, `export function dayAfter`, employé par la grille des cours) :
  il **se déplace** dans `shared/utils/local-date.ts` à côté de `dayBefore`, les deux sur **une** fonction privée de
  décalage d'un jour (ni seconde fonction de même nom, ni aucune écriture de plus de l'arithmétique de dates ; la
  grille des cours l'importe de là — le développeur greppe `dayAfter` avant le déplacement, aucun autre appelant n'est
  attendu —, et un test de `local-date` couvre les deux sens, dont un changement de mois et d'année et le 29 février ;
  pas d'import de `features/invoices/invoice-helpers.ts` depuis le plan comptable, aucun écran n'important les aides
  d'une autre fonctionnalité) — confort de saisie, le refus qui fait autorité restant celui du serveur. Quand le
  `min` dépasse le `max` (borne courante à la veille du jour : plus rien à avancer), le champ est désactivé et le
  dialogue le dit ; il n'envoie que les champs saisis ; les refus du serveur s'affichent en
  clair (message traduit du serveur, pas de code brut) ; après un succès, la liste est rechargée (`loadAccounts()`,
  comme après l'archivage), pour que le compte y porte sa `version` neuve ;
- l'action **Lever le gel…** (Administrateur seul, compte qui porte au moins une borne) ouvre un dialogue : pour chaque
  borne posée, « garder », « reculer au… » (date bornée au plus tard à la veille de la borne courante) ou
  « retirer », et un motif obligatoire ; après un succès, la liste est rechargée de même (`version` neuve) ;
- les types (`accounts.types.ts`) portent `frozenFullThrough?: string` et `frozenAmountsThrough?: string`,
  **facultatifs** (champs absents quand vides, AC-7) ;
- textes dans les quatre catalogues (`fr-CH`, `de-CH`, `it-CH`, `en-CH`), propriété des clés conforme
  (`npm run lint-i18n-ownership`) : les clés de l'écran portent le préfixe `accounts-` (pluriel, comme le dossier
  `features/accounts/` et `accounts-mirror-*`) — `accounts-freeze-*` et `accounts-unfreeze-*` —, jamais `account-` si
  un dialogue vit dans ce dossier (dette #30 de la liste `KNOWN_VIOLATIONS`) ; `sitesTotal` de `i18n-keys.test.ts`
  **recompté** depuis la source s'il change ;
- tests Vitest de la marque, des deux dialogues (champs envoyés, rôle, refus affiché) ;
- un test E2E Playwright (spec neuve) : poser un gel, le voir dans la liste, le lever avec motif ; ses dates se
  tirent de `todayInZurich()` et `ajouterJoursIso` (`tests/e2e/helpers/`), jamais d'un `new Date()` ni d'un
  `Date.now` (garde `local-date-guard.test.ts`, qui balaie aussi les specs) ; à l'écran, les dates des marques
  passent par `formatSwissDate` (même garde : pas de date affichée par troncature) ;
- **captures d'écran**, thème clair : liste avec marques, dialogue de pose, dialogue de levée, refus affiché — sous
  `kesh-gate-logs/epic-tva/tva-8/captures/` (hors dépôt).

### Documentation

**AC-10 — Manuel et API.**

- `docs/manual/fr/user-manual.tex`, section *Plan comptable* : une sous-section « Geler un compte » — les deux
  niveaux, qui pose, qui lève, la borne strictement passée, la différence avec le verrou de période (§ *Arrêter les
  livres à une date*) ; elle dit que le refus des écritures arrive avec tva8-1b, en une phrase que tva8-1b retire
  (son AC-14) — les deux stories partant dans la même release, cette phrase ne sera jamais publiée.
- `docs/manual/fr/admin-manual.tex` : la levée réservée à l'Administrateur, l'audit `account.frozen`,
  `account.unfrozen` et `account.freeze_restored` (la restauration qui lève un gel, AC-2 bis, à côté de
  `books.restored`) ; la pose ouverte aux clés `read-write`, à son nom. Et la phrase du journal d'audit
  « 159 des 167 routes à verbe mutant » et sa somme « 159 + 4 + 4 = 167 » (section du journal d'audit), que la garde
  `le_manuel_dit_le_compte_du_registre` (`audit_route_registry.rs`) exige égales à la partition du registre : elles
  passent aux nombres recomptés à l'AC-7 (161 et 169 à la rédaction).
- Textes des deux manuels, de `api-external.md` et des catalogues : l'axe analytique s'écrit « compte analytique »,
  jamais « projet » (garde G25 de `textes_coherents.rs` — la liste des attributs encore modifiables sous gel des
  montants l'appelle) ; le menu s'appelle « Paramètres » (G2) ; un numéro de compte cité en exemple existe dans un
  plan livré, sous son nom (G4-bis).
- `docs/api-external.md` : les deux routes (table des ressources et note), les champs de `AccountResponse`, les codes,
  et le paragraphe de l'export global qui décrit `accounts.csv` (« **seize colonnes** », `mirror_account_id` « en fin
  de ligne, après `updated_at` ») : il passe à **dix-huit** colonnes, les deux neuves nommées après
  `mirror_account_id`, en fin de ligne (AC-2). Un lecteur de ce guide qui compte les colonnes lirait sinon un nombre
  faux ; la phrase est recomptée sur l'en-tête de `serialize_accounts_csv`, non incrémentée de confiance.
- Le PDF n'est pas commité. Aucun `CHANGELOG.md` : notes de version ci-dessous.

## Tasks / Subtasks

- [ ] T0 — Relire les points renvoyés « à l'étape 0 » par le Change Log ; citer les lignes lues.
- [ ] T1 — Tests rouges : `account_freezes.rs` (AC-6), e2e API (AC-8), Vitest (AC-9).
- [ ] T2 — Migration, audit des migrations, schéma de test, P6, P7 (AC-1) ; sauvegarde, CSV et restauration (AC-2,
  AC-2 bis).
- [ ] T3 — Entité, colonnes, `freeze`, `unfreeze` (AC-3 à AC-5).
- [ ] T4 — Routes, liste blanche, i18n des codes, registres (AC-7).
- [ ] T5 — Écran, i18n, E2E, captures (AC-9).
- [ ] T6 — Manuels FR, `api-external.md` (AC-10).
- [ ] T7 — Gates au dernier commit de code : nextest complète (la story touche `kesh-db`), gate frontend, E2E partiel
  des specs touchées et neuves.

## Dev Notes

- Le verrou de période est le patron : gardes de valeur, transaction et `FOR UPDATE`, audit, codes. Ne pas les
  réinventer ; factoriser ce qui peut l'être sans toucher le comportement du verrou des livres (DRY, mais sans
  réécrire `lock_books`).
- Un `InvalidInput` transporte un **code**, jamais une phrase (`companies.rs`, commentaire de `lock_books`).
- Les colonnes sont des dates : aucun inventaire `*_account_id` (`account_columns_inventory.rs`) ne les concerne.
- L'epic TVA-1 ajoute en parallèle `accounts.default_vat_code_id` : conflit attendu au schéma de test et à l'audit des
  migrations à l'intégration, résolu en recomptant (§ *Fusions et fichiers communs* de `CLAUDE.md`). Les mêmes
  fichiers de code sont touchés par les deux epics, et le conflit y est de texte : la macro `columns!()` et
  `Account` (`entities/account.rs`), `AccountResponse` et `AccountResponse::new`, l'en-tête, la ligne et le
  littéral `sample_account()` de `csv_tables.rs`. La résolution garde les deux côtés ; les colonnes de gel restent
  **après** celles de TVA-1 dans le CSV s'il y en a (ordre d'arrivée, à décider à l'intégration, jamais au milieu
  de la ligne). Tout epic qui ajoute une route touche aussi les nombres de partition d'`audit_route_registry.rs` et
  la phrase « N des M routes à verbe mutant » du manuel d'administration (AC-7, AC-10) : recomptés après la fusion.
- **Dérogation règle de splitting** : la story est dense (db, api, restauration, écran, manuels) et, comptée en
  modules métier de premier niveau (dépôt et entité des comptes, restauration, export CSV, liste blanche d'erreurs,
  routes des comptes, écran des comptes, utilitaires de date), elle dépasse cinq ; elle **n'est pas découpée** (choix
  C-1a-11 du registre : quatre crates, relecture par couche ; le chemin d'écriture est unique et linéaire, sans cycle de
  dépendance à couper). Risque accepté : une passe de revue plus large ; la coupe de repli est celle ci-dessous. La coupe qui avait été envisagée — AC-2 bis en story `tva8-1a2` —
  ne se rouvre que par une décision écrite au registre avant le premier commit de code, jamais en cours de route.

## Notes de version

- **Ajouté** — Geler un compte jusqu'à une date, entièrement ou pour ses seuls montants (plan comptable, *Geler…*) ;
  lever un gel, Administrateur seul, avec motif ; traces `account.frozen` et `account.unfrozen` (une pose par une clé
  d'API s'écrit au nom de la clé), et `account.freeze_restored` quand une restauration de sauvegarde lève un gel.
  Routes `POST /api/v1/accounts/{id}/freeze` (clés `read-write` admises) et `…/freeze/release` (fermée aux clés) ;
  champs `frozenFullThrough`, `frozenAmountsThrough` des comptes, absents pour un compte non gelé ; la pose et la
  levée font avancer la `version` du compte. Export CSV global : deux colonnes de plus à `accounts.csv`.
- ⚠️ Migration (DDL seul, non breaking) : sauvegarde complète avant la mise à jour.

## Change Log

- 2026-12-03 — Fiche écrite (orchestrateur).
- 2026-12-03 — **Validation P1 (modèle A)** : 0 CRITICAL, 1 HIGH, 3 MEDIUM, 12 LOW, tous remédiés dans la fiche.
  HIGH : l'audit de la pose était écrit « acteur utilisateur » avec un `user_id` nu, alors que la route admet les clés
  `read-write` — une pose par une clé aurait été tracée au nom d'une personne (#431) et la garde
  `audit_acteur_garde.rs` aurait rougi ; `freeze` et `unfreeze` prennent l'`Acteur`, audit par
  `NewAuditLogEntry::par` (AC-4, AC-5, AC-6, AC-8). MEDIUM : (1) les dates reçues — `null` à distinguer de
  l'absence par `present_or_null` (et non `date_opt`, qui les confond), plage d'années par `borner_opt`, quatre
  entrées `ClasseB` à `dates_recues_garde.rs` (AC-7) ; (2) une restauration de sauvegarde qui retire ou recule une
  borne ne laissait aucune trace — AC-2 bis, `account.freeze_restored`, sur le patron de `books.restored` ; (3) la
  `version` du compte n'était pas réglée — la pose et la levée la font avancer, testé (AC-3). LOW : export CSV rendu
  ferme (garde `chaque_colonne_du_schema_est_exportee_ou_ecartee`) et mécanisme du `.keshbackup` cité (AC-2) ; champs
  de réponse absents quand vides (convention de l'Epic 37) ; registres nommés (`admin_pat_denied_e2e.rs`, clés
  `audit-log-action-*`) ; motif absent en `400` ; clé `read` refusée à la pose ; `min`/`max` des dates à l'écran et
  message générique du `409 ILLEGAL_STATE_TRANSITION` cité ; lignes de `lock_books`/`unlock_books` corrigées ;
  indépendance des deux bornes ; phrase du manuel désambiguïsée ; lecture `FOR UPDATE` réutilisée et `NotFound` sans
  révéler la société ; entité d'audit précisée. Choix à reporter au registre (version, apparier par numéro à la
  restauration, champs absents quand vides) : écrits au rapport de passe, non au registre.
- 2026-12-03 — **Validation P2 (modèle B)** : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 12 LOW, tous remédiés dans la fiche ; les
  remédiations de la P1 (acteur par `Acteur`, `present_or_null`, `account.freeze_restored`, `version`) ont été relues
  au code et tiennent (`NewAuditLogEntry::par`, `FIND_BY_ID_FOR_UPDATE_SQL`, `borner_opt`, `books.restored` lus). MEDIUM :
  (1) l'écriture de `account.freeze_restored` par `NewAuditLogEntry::user` dans `run_backup_and_restore` ajoute un
  site à la garde `audit_acteur_garde.rs` (ligne `User, 2` → `3`), alors que l'AC-7 disait la garde verte sans entrée
  neuve (AC-2 bis, AC-7) ; (2) l'export CSV : position des deux colonnes non fixée (fin de ligne, après
  `mirror_account_id`), littéral `Account` de `sample_account()` et en-têtes écrits en dur des tests non nommés, et le
  paragraphe de `docs/api-external.md` qui compte « seize colonnes » omis du manuel (AC-2, AC-10). LOW : appariement
  et lieu des lectures « avant/après » de la restauration précisés ; structures de requête et handlers dans
  `routes/accounts.rs` (`present_or_null` privé) et `flatten()` devant `borner_opt` ; clés des trois messages
  d'erreur nommées ; quatre lignes de `dates_bornes_e2e.rs` ; marqueurs et compteur de `admin_pat_denied_e2e.rs` ;
  ordre alphabétique de la liste d'actions d'audit ; aide de date du `min` du dialogue (`addDaysIso` ou `dayAfter`) ;
  `FreezeTarget` sur le patron de `MirrorChange` ; snapshot d'audit des comptes inchangé, dit ; verrou sans filtre de
  société et absence de rejeu justifiés, « aucun autre verrou » resserré ; fichiers en conflit avec TVA-1 nommés ;
  densité de la story notée, coupe proposée (AC-2 bis). Choix à reporter au registre (voir le rapport de passe) :
  snapshot sans bornes, pas de rejeu, colonnes de CSV en fin de ligne, verrou sans filtre de société.
- 2026-12-03 — **Validation P3 (modèle A)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW, tous remédiés dans la fiche. Les
  remédiations des P1 et P2 ont été relues au code et tiennent (ligne `SITES` de `run_backup_and_restore` à `User, 2`,
  `audit_acteur_garde.rs:203` ; `present_or_null` privé, `routes/accounts.rs:207` ; motif `borner(?:_opt)?` sur le nom
  en chameau, `dates_recues_garde.rs:455` ; 57 constructeurs d'`ADMIN_COUPLES`, recomptés ; seul littéral d'`Account`
  hors `kesh-db`, `csv_tables.rs:1927` ; « seize colonnes », `api-external.md:1465` ; ordre de `audit_labels.rs`).
  MEDIUM : la pose et la levée étaient déclarées sans rejeu « faute de cycle possible » ; leur verrou exclusif en
  attente peut entrer dans un cycle avec des écrivains qui lisent plusieurs comptes en partagé (tva8-1b) et y être
  désigné victime — handlers enveloppés par `retry_app_on_deadlock`, comme `archive_account` (`routes/accounts.rs:861`,
  une ligne verrouillée), classement `SansEcritureAuJournal` inchangé (AC-4, AC-7). LOW : `FreezeTarget` à côté de
  `MirrorChange`, qui vit dans `entities/account.rs:331` et non dans le dépôt ; `#[serde(default, …)]` des champs de
  date et `null` de la pose refusé dans le handler ; `INVALID_INPUT` commun aux trois refus de valeur, distingués par le
  message ; lecture « avant » de la restauration après `write_pre_import_backup` (garde
  `echecs_avant_sauvegarde_tous_convertis`) ; `dayAfter` sur une fonction de décalage partagée avec `dayBefore`, sans
  import des aides des factures (la variante `addDaysIso` contredisait « aucune troisième écriture ») ; liste rechargée
  après la pose comme après la levée ; champs facultatifs des types de l'écran ; fichier de tests de l'API nommé ;
  Dev Notes alignées sur C-1a-11 (story non découpée). À reporter au registre (C-1a-8 amendé) et à tva8-1b (Dev Note
  « aucun cycle avec elles ») : voir le rapport de passe.
- 2026-12-03 — **Validation P4 (modèle B)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, tous remédiés dans la fiche. Les
  remédiations des P1 à P3 ont été relues au code et tiennent (`NewAuditLogEntry::par`, `Acteur` `Copy`,
  `FIND_BY_ID_FOR_UPDATE_SQL`, `present_or_null` privé, motif de classe B de `dates_recues_garde.rs`, ligne `SITES` de
  `run_backup_and_restore` à `User, 2`, segment de `echecs_avant_sauvegarde_tous_convertis`, « seize colonnes » de
  `api-external.md`, `unlock_books` qui admet la borne égale, `AccountResponse::new` seul constructeur, aucun autre
  littéral d'`Account` hors `kesh-db`). MEDIUM : le `dayAfter` que l'écran devait « poser » existe déjà dans
  `exchange-rates-grid.ts` — une seconde fonction de même nom aurait dupliqué l'arithmétique de dates que l'AC-9
  voulait unique : il se déplace dans `local-date.ts`, sur la fonction de décalage partagée avec `dayBefore` (AC-9).
  LOW : champ de date désactivé quand `min` dépasse `max` ; préfixe `accounts-` des clés de l'écran (ownership) ;
  noms des structures de requête et des handlers fixés, avec les entrées d'`EXCEPTIONS` et du registre de routes
  qui en dépendent, et aide `response` (AC-7) ; repli Rust égal à la valeur `fr-CH` (garde G9) ; ordre de `ACTIONS`
  écrit en entier ; précédent d'`archive_account` ramené à son enveloppe (il verrouille d'autres lignes que la
  sienne). À reporter : voir le rapport de passe.
- 2026-12-03 — **Validation P5 (modèle A)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW, tous remédiés dans la fiche. Les
  remédiations des P1 à P4 ont été relues au code et tiennent (`NewAuditLogEntry::par` reconnu par l'extracteur
  d'`audit_label_registry.rs` ; ligne `SITES` de `run_backup_and_restore` à `User, 2` ; `present_or_null` privé ;
  motif de classe B de `dates_recues_garde.rs` ; `dayAfter` seul dans `exchange-rates-grid.ts`, un seul appelant ;
  `sample_account()` seul littéral d'`Account` hors `kesh-db` ; toutes les lectures d'`Account` passent par
  `columns!()` ; `archive_account` classé `Traced, SansEcritureAuJournal` et enveloppé). MEDIUM : les assertions de
  partition codées en dur d'`audit_route_registry.rs` (`LIB_ROUTES.len()` 167, `traced` 159, registre 171,
  `sans_ecriture` 135, `tout.len()` 171 à la rédaction) et la phrase « 159 des 167 routes à verbe mutant » /
  « 159 + 4 + 4 = 167 » du manuel d'administration, que `le_manuel_dit_le_compte_du_registre` confronte au registre,
  n'étaient pas nommées : deux routes neuves les font rougir (AC-7, AC-10, Dev Notes). LOW : décompte
  d'`admin_pat_denied_e2e.rs` ramené à ce qu'il est (commentaires, aucune assertion de total ni « tuple de
  répartition ») ; lignes de `dates_bornes_e2e.rs` — le patron `facultatif` de la levée des livres ne se recopie pas
  tel quel (corps sans borne = `400`), bornes remises en SQL avant chaque essai ; textes des manuels et catalogues
  sous les gardes G25 (« compte analytique »), G2 et G4-bis ; dates fixes dans les tests du dépôt
  (`date_du_jour_garde.rs`), `todayInZurich`/`ajouterJoursIso` dans la spec E2E et `formatSwissDate` à l'écran
  (`local-date-guard.test.ts`) ; tests CSV précisés (`ends_with(";42")` du miroir, aucun en-tête figé dans
  `exports_global_e2e.rs`). À reporter : voir le rapport de passe.
- 2026-12-03 — **Validation P6 (modèle B)** : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW, tous remédiés dans la fiche. Les
  remédiations des P1 à P5 ont été relues au code et tiennent (ligne `SITES` de `run_backup_and_restore` à `User, 2`
  avec deux `NewAuditLogEntry::user(` aux lignes 595 et 656 d'`admin.rs` ; `present_or_null` privé, `borner_opt` ;
  motif de classe B de `dates_recues_garde.rs` ; partition d'`audit_route_registry.rs` à 167, 159, 171, 135 ; 57
  constructeurs d'`ADMIN_COUPLES` ; `FIND_BY_ID_FOR_UPDATE_SQL` ; `sample_account()` seul littéral d'`Account` ;
  `kesh_plan_comptable` qui construit sa sortie champ par champ). MEDIUM : (1) le registre
  `crates/kesh-db/migrations.sha384`, que `published_migrations_keep_their_checksums` exige complet, n'était pas
  nommé (AC-1) ; (2) le total codé en dur `assert_eq!(total, 99)` et le soustracteur `total - 65` de
  `upgrade_path_preserves_data` (`migrations_upgrade_path.rs`) étaient renvoyés à « si un site en porte une » : ils
  se bougent du même pas, nommés (AC-1) ; (3) `COMPTE_CHAMPS = 74` de `dates_recues_garde.rs`, nombre de champs datés de
  l'inventaire, passe à 78 avec les quatre champs neufs (AC-7). LOW : dates des tests de l'API tirées de
  `common::jour::aujourd_hui_test()` ; test de nuit sur l'horloge de l'état (jour de Zurich) ; graphies de
  `#[sqlx::test(migrations = …)]` que le garde du schéma de test admet (AC-8) ; dérogation à la règle de splitting
  écrite comme telle (Dev Notes). Rien à reporter à une fiche sœur ou au registre.
- 2026-12-03 — **Validation P7 (modèle A)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, tous remédiés dans la fiche. Les
  remédiations des P5 et P6 ont été relues au code et tiennent (`migrations.sha384` et
  `published_migrations_keep_their_checksums`, `test_schema_guard.rs:615` ; `assert_eq!(total, 99` et
  `let n_before_upgrade_window = total - 65;`, `migrations_upgrade_path.rs:142` et `:245` ; `COMPTE_CHAMPS: usize =
  74`, `dates_recues_garde.rs:554`, et un champ en `present_or_null` compté non borné, donc en exception ; partition
  d'`audit_route_registry.rs` à 167, 159, 171, 135, 171 et phrase « 159 des 167 routes à verbe mutant » du manuel
  d'administration ; ligne `SITES` de `run_backup_and_restore` à `User, 2`). LOW : (1) les autres sites du grep P6
  étaient énumérés comme deux fichiers relatifs ; huit autres existent, tous résolus par version ou relatifs —
  nommés, et les autres occurrences de 65 et 99 dans `migrations_upgrade_path.rs` (doc-comment, commentaire,
  `.expect`, message) renvoyées au grep de la valeur (AC-1) ; (2) `NewAccount` et la structure de modification ne
  reçoivent pas les bornes, dit (AC-3) ; (3) le point (vi) d'`audit_route_registry.rs` énumère chaque route rejouée :
  les deux handlers y entrent, non seulement son décompte (AC-7) ; (4) `jour_suisse_nuit_e2e.rs`, qui teste déjà le
  verrou des livres de nuit, cité comme patron (AC-8). Rien à reporter.

## Dev Agent Record

*(à remplir par le développement)*
