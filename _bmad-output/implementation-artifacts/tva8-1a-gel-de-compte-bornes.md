# Story tva8-1a : Gel de compte — les deux bornes, leur pose et leur levée

Status: drafted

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
`companies::unlock_books` (`crates/kesh-db/src/repositories/companies.rs`, vers les lignes 1163 et 1255), routes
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
- P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relu, chaque site inspecté et cité au Change Log
  (assertion de total codée en dur relevée d'une unité si un site en porte une, avec son motif).

**AC-2 — Sauvegarde et restauration.** Les deux colonnes voyagent dans le `.keshbackup` (export et import
d'installation) sans code neuf si le mécanisme est générique — **à vérifier au code** (`crates/kesh-db/src/backup.rs`)
et cité au Change Log. Un `.keshbackup` antérieur, sans les colonnes, s'importe : les bornes y valent `NULL` (aucun
compte gelé). Un test d'import d'un instantané sans ces colonnes le prouve (ou un test existant qui couvre déjà
l'absence d'une colonne nullable est cité, ligne lue). L'export CSV global (`crates/kesh-api/src/exports/`) : si la
table `accounts` y est exportée par liste explicite de colonnes, les deux colonnes s'y ajoutent ; sinon, constat cité.

### Domaine et dépôt

**AC-3 — Entité et lectures.** `Account` (`crates/kesh-db/src/entities/account.rs`) porte
`frozen_full_through: Option<NaiveDate>` et `frozen_amounts_through: Option<NaiveDate>`, lues par la liste de
colonnes du dépôt (`COLUMNS`, `crates/kesh-db/src/repositories/accounts.rs`). **Aucune** écriture existante du compte
ne les modifie : `create`, `update` (remplacement complet), `apply_groups`, `archive`, `reactivate`, `bulk_create*`
les laissent telles quelles (un compte créé naît sans gel). Test : un `update` d'un compte gelé conserve ses deux
bornes.

**AC-4 — Pose (`accounts::freeze`).** `freeze(pool, user_id, company_id, account_id, full_through: Option<NaiveDate>,
amounts_through: Option<NaiveDate>, aujourd_hui: NaiveDate) -> Result<Account, DbError>` pose ou **avance** l'une des
bornes, ou les deux. Une borne `None` en entrée signifie « ne pas toucher cette borne ». Gardes, dans cet ordre :

1. aucune des deux bornes fournie → `InvalidInput("accountFreezeNothingToDo")` ;
2. une borne fournie ≥ `aujourd_hui` → `InvalidInput("accountFreezeBoundNotPast")` — même motif que
   `BOOKS_LOCK_BOUND_NOT_PAST` : une borne posée au jour même refuserait la contre-passation du jour, datée du jour ;
3. transaction ; `SELECT … FROM accounts WHERE id = ? AND company_id = ? FOR UPDATE` ; absent ou autre société →
   `NotFound` ;
4. pour chaque borne fournie dont la valeur courante est non nulle : nouvelle valeur ≤ courante →
   `IllegalStateTransition` (avancer veut dire avancer ; reculer relève de la levée) ;
5. `UPDATE` des seules bornes fournies ; audit `account.frozen` (acteur utilisateur), `details` =
   `{ "before": { "fullThrough", "amountsThrough" }, "after": { … } }` ;
6. `COMMIT` ; rend le compte relu.

Le gel se pose sur un compte **archivé** comme sur un actif (aucune garde d'état : un compte archivé porte des lignes
anciennes). Il se pose sur un compte non imputable sans effet (aucune ligne ne s'y écrit) : l'écran n'offre l'action
que pour un compte imputable (AC-9) — choix au registre.

**AC-5 — Levée (`accounts::unfreeze`).** `unfreeze(pool, user_id, company_id, account_id, full_through:
FreezeTarget, amounts_through: FreezeTarget, motif: String, aujourd_hui) -> Result<Account, DbError>` où
`FreezeTarget` vaut `Keep` (ne pas toucher), `Remove` (retirer la borne) ou `MoveBack(date)` (reculer la borne).
Gardes, dans cet ordre :

1. motif blanc → `InvalidInput("accountUnfreezeMotifRequired")` ;
2. les deux cibles `Keep` → `InvalidInput("accountFreezeNothingToDo")` ;
3. une cible `MoveBack(d)` avec `d ≥ aujourd_hui` → `InvalidInput("accountFreezeBoundNotPast")` (le trou béant
   qu'avait le déverrouillage des livres, fermé ici d'emblée) ;
4. transaction, compte `FOR UPDATE`, absent ou autre société → `NotFound` ;
5. pour chaque cible non `Keep` : borne courante nulle → `IllegalStateTransition` (rien à lever : `account.unfrozen`
   n'a qu'un producteur et ne ment jamais) ; `MoveBack(d)` avec `d ≥` courante → `IllegalStateTransition` (lever
   n'avance pas) ;
6. `UPDATE` ; audit `account.unfrozen`, `details` = `{ "before", "after", "motif" }` ;
7. `COMMIT` ; rend le compte relu.

**AC-6 — Tests du dépôt** (fichier neuf `crates/kesh-db/tests/account_freezes.rs`, base de test par
`#[sqlx::test]` sur le schéma de test) : chaque garde des AC-4 et AC-5 a son test, qui vérifie aussi que **rien n'est
écrit** sur un refus (bornes relues, aucune ligne d'audit) ; la pose de chacune des deux bornes seule et des deux
ensemble ; l'avance ; le recul et le retrait par la levée ; l'isolation entre sociétés (le compte d'une autre société
rend `NotFound`, sans écriture) ; l'audit exact (action, `details`).

### API

**AC-7 — Routes.**

- `POST /api/v1/accounts/{id}/freeze` — rôles Administrateur et Comptable (`comptable_routes`), clé d'API
  `read-write` admise (comme `books-lock`) ; corps `{ "fullThrough"?: "AAAA-MM-JJ", "amountsThrough"?:
  "AAAA-MM-JJ" }` (champs absents = ne pas toucher ; `null` refusé en `400 VALIDATION_ERROR`, pour qu'un client ne
  croie pas lever par la pose) ; `200` avec le compte.
- `POST /api/v1/accounts/{id}/freeze/release` — Administrateur seul (`admin_routes`, donc fermée aux clés :
  `403 API_KEY_ADMIN_FORBIDDEN`) ; corps `{ "fullThrough"?: "AAAA-MM-JJ" | null, "amountsThrough"?: "AAAA-MM-JJ" |
  null, "motif": string }` — champ absent = `Keep`, `null` = `Remove`, date = `MoveBack` ; `200` avec le compte.
- « Aujourd'hui » est la date de Zurich de l'horloge de la requête, comme pour `books-lock` (même source, citée au
  Change Log).
- Codes : les trois codes `InvalidInput` des AC-4 et AC-5 entrent à la liste blanche de `AppError`
  (`crates/kesh-api/src/errors.rs`) avec un message par locale (quatre catalogues `kesh-i18n`) ; `NotFound` → `404` ;
  `IllegalStateTransition` → le code et le statut qu'il a déjà pour le verrou des livres (cité). Les routes entrent
  aux registres que les tests de structure exigent (`audit_route_registry.rs`, `audit_label_registry.rs` et libellés
  `audit_labels.rs` pour `account.frozen` et `account.unfrozen`, garde anti-clé des routes d'administration) — liste
  relevée au code par le développement et citée.
- `AccountResponse` porte `frozenFullThrough` et `frozenAmountsThrough` (`AAAA-MM-JJ` ou `null`), sur `GET
  /accounts` et toutes les réponses qui rendent un compte. Champs additifs.

**AC-8 — Tests de l'API** (fichier e2e de `kesh-api/tests/`, neuf) : les deux routes, chacun des rôles (Comptable
pose et ne lève pas : `403` ; Consultation ne pose pas : `403` ; clé `read-write` pose ; clé refusée à la levée), le
corps `null` refusé à la pose, chaque code de refus traversant la frontière HTTP avec son statut, la réponse portant
les bornes, l'isolation entre sociétés (`404`).

### Écran

**AC-9 — Plan comptable** (`frontend/src/routes/(app)/accounts/+page.svelte`, fonctions d'appel dans
`frontend/src/lib/features/accounts/accounts.api.ts`, types dans `accounts.types.ts`) :

- la liste montre, pour un compte gelé, une marque « Gelé jusqu'au JJ.MM.AAAA » (gel complet) et/ou « Montants gelés
  jusqu'au JJ.MM.AAAA », dates en forme suisse ;
- l'action **Geler…** (rôles Administrateur et Comptable, compte imputable) ouvre un dialogue à deux champs de date
  facultatifs, préremplis vides, qui rappelle les bornes courantes et ce que veut dire chacune (une phrase) ; il
  n'envoie que les champs saisis ; les refus du serveur s'affichent en clair (message traduit, pas de code brut) ;
- l'action **Lever le gel…** (Administrateur seul, compte qui porte au moins une borne) ouvre un dialogue : pour chaque
  borne posée, « garder », « reculer au… » ou « retirer », et un motif obligatoire ;
- textes dans les quatre catalogues (`fr-CH`, `de-CH`, `it-CH`, `en-CH`), propriété des clés conforme
  (`npm run lint-i18n-ownership`), `sitesTotal` de `i18n-keys.test.ts` **recompté** depuis la source s'il change ;
- tests Vitest de la marque, des deux dialogues (champs envoyés, rôle, refus affiché) ;
- un test E2E Playwright (spec neuve) : poser un gel, le voir dans la liste, le lever avec motif ;
- **captures d'écran**, thème clair : liste avec marques, dialogue de pose, dialogue de levée, refus affiché — sous
  `kesh-gate-logs/epic-tva/tva-8/captures/` (hors dépôt).

### Documentation

**AC-10 — Manuel et API.**

- `docs/manual/fr/user-manual.tex`, section *Plan comptable* : une sous-section « Geler un compte » — les deux
  niveaux, qui pose, qui lève, la borne strictement passée, la différence avec le verrou de période (§ *Arrêter les
  livres à une date*) ; elle dit que le refus des écritures arrive avec tva8-1b (une phrase, à retirer par tva8-1b —
  ou, si tva8-1b est fusionnée dans la même release, écrite directement au présent par tva8-1b).
- `docs/manual/fr/admin-manual.tex` : la levée réservée à l'Administrateur, l'audit `account.frozen` et
  `account.unfrozen`.
- `docs/api-external.md` : les deux routes (table des ressources et note), les champs de `AccountResponse`, les codes.
- Le PDF n'est pas commité. Aucun `CHANGELOG.md` : notes de version ci-dessous.

## Tasks / Subtasks

- [ ] T0 — Relire les points renvoyés « à l'étape 0 » par le Change Log ; citer les lignes lues.
- [ ] T1 — Tests rouges : `account_freezes.rs` (AC-6), e2e API (AC-8), Vitest (AC-9).
- [ ] T2 — Migration, audit des migrations, schéma de test, P6, P7 (AC-1) ; constat de la sauvegarde (AC-2).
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
  migrations à l'intégration, résolu en recomptant (§ *Fusions et fichiers communs* de `CLAUDE.md`).

## Notes de version

- **Ajouté** — Geler un compte jusqu'à une date, entièrement ou pour ses seuls montants (plan comptable, *Geler…*) ;
  lever un gel, Administrateur seul, avec motif ; traces `account.frozen` et `account.unfrozen`. Routes
  `POST /api/v1/accounts/{id}/freeze` et `…/freeze/release` ; champs `frozenFullThrough`, `frozenAmountsThrough`.
- ⚠️ Migration (DDL seul, non breaking) : sauvegarde complète avant la mise à jour.

## Change Log

- 2026-12-03 — Fiche écrite (orchestrateur).

## Dev Agent Record

*(à remplir par le développement)*
