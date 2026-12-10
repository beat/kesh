# Story 87-5a : Les acomptes du décompte annuel, côté serveur

Status: ready-for-dev

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception). Fiche écrite le 2026-12-10 en
mode non interactif, en même temps que les fiches 87-4 et 87-5b, qui peuvent encore bouger : elle s'appuie sur les
**noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à
la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 85, 86 et TVA-4b, pour que la validation
le recontrôle. Story découpée au kickoff : elle ne se découpe pas davantage (voir « Dérogation à la règle de
splitting »). **Porte la migration de l'epic** (C-0-2). Les choix sont sous « Choix autonomes et questions produit »
(`C-5a-k`, `Q-5a-k`), à reporter au registre par l'orchestrateur. **Développement après la reprise de l'Epic TVA-4b**
dans `epic/tva-7-recu` (C-0-1) et après 87-4.*

## Story

En tant que **comptable ou administrateur d'une société assujettie au décompte annuel**,
je veux **saisir les acomptes que l'AFC me facture (montant, échéance, référence RF, note), les voir proposés au
rapprochement bancaire quand je les paie — le paiement écrivant banque ↔ compte de décompte TVA et marquant
l'acompte payé —, et lire sur le décompte annuel ce qui reste à payer une fois les acomptes payés imputés, avec un
avertissement quand les acomptes paraissent trop bas au regard de la révocation du décompte annuel**,
afin que **les acomptes suivent le chemin ordinaire du rapprochement, s'imputent d'eux-mêmes sur le solde du compte
de décompte, et que je sache ce que je dois encore à l'AFC sans calcul à part**.

## Contexte

- **Ligne du fichier d'epic** : « migration de l'epic (`vat_instalments`) ; routes des acomptes (saisie, modification,
  suppression d'un acompte non payé) ; cible « acompte » de la proposition `vat_liability` (Epic TVA-4b) ;
  `payment_entry_id` ; imputation : reste à payer du décompte annuel ; avertissement de révocation (moins de 50 % de
  l'impôt, 35 % en TDFN) ; audit ; RBAC ». Dépend de 87-4 et de tva4b-4. Principe 7 : « Les acomptes facturés par
  l'AFC se saisissent, se paient contre le compte de décompte par la proposition `vat_liability` de l'Epic TVA-4b, et
  s'imputent d'eux-mêmes sur le décompte annuel (solde du compte de décompte) ; Kesh avertit quand ils paraissent trop
  bas au regard de la révocation (Info TVA 15, ch. 2.1.5). »
- **Noms partagés** (fait foi) : migration `crates/kesh-db/migrations/20261216000001_vat_instalments.sql`, table
  `vat_instalments` (`id`, `company_id`, `year`, `sequence` 1 à 3, `due_date`, `amount` positif, `rf_reference` même
  forme que `vat_returns.rf_reference`, `payment_entry_id` FK `journal_entries` `ON DELETE RESTRICT`, `note`,
  `version`, `created_at`, `created_by`, `updated_at` ; unicité `(company_id, year, sequence)`), DDL seul ; routes
  `GET|POST /api/v1/vat-instalments`, `PUT|DELETE /api/v1/vat-instalments/{id}` ; refus `409 VAT_INSTALMENT_PAID`,
  `404 VAT_INSTALMENT_NOT_FOUND` ; audit `vat_instalment.created`, `.updated`, `.deleted`, `.paid`,
  `.payment_cancelled`.
- **Conception** § 6.3 : « Décompte annuel avec acomptes — `vat_instalments` … les acomptes facturés par l'AFC se
  saisissent : un quart de l'impôt attendu aux 30 mai, 30 août et 30 novembre en effective ; une moitié au 30 août en
  TDFN (art. 86a LTVA) ; ils se paient contre le compte de décompte, et le décompte annuel les impute ; Kesh avertit
  quand les acomptes paraissent trop bas au regard de la révocation. » § 0 principe 5 (refuser l'impossible, avertir
  sur le discutable), principe 6 (un appariement propose, il ne crée jamais).
- **Droit** (`droit-tva.md` § 3.2) : l'AFC fixe et facture les acomptes sur la base de l'impôt de la période
  précédente ; minimum 500 CHF (1 000 en TDFN) ; ils s'imputent sur le décompte annuel (art. 86a al. 7) ; un retard
  fait courir l'intérêt moratoire (art. 87 al. 1bis) ; **révocation** (Info TVA 15, ch. 2.1.5) dès la période d'après
  si les acomptes sont trop réduits : moins de 50 % de l'impôt, moins de 35 % en TDFN.
- **Registre** : C-0-1 (développement après la reprise de TVA-4b), C-0-2 (une seule migration, ici), Q-0-4
  (avertissement quand la somme des acomptes de l'année est inférieure à 50 % de l'impôt du décompte annuel, 35 % en
  TDFN ; signalé, jamais bloquant).

### Ce qui existe et se réemploie (DRY), lu au code

Sur cette branche (`epic/tva-7-recu`, tête `061a2389e`) :

- **Le modèle de la table** : `crates/kesh-db/migrations/20261211000001_vat_returns.sql` — en-tête (a) à (f) (non
  breaking, P7, SQL qui défait, fenêtre d'import, DDL non transactionnel, contraintes jouées à T0), contraintes
  nommées `fk_…`, `chk_…`, `uq_…`, `BINARY` dans les `CHECK` de chaînes, `chk_vat_returns_rf_reference`
  (`:118-119`, `^RF[0-9]{2}[0-9A-Z]{1,21}$`), `chk_vat_returns_year` (`BETWEEN 1000 AND 9999`), colonnes
  `version INT NOT NULL DEFAULT 0`, `created_at`/`updated_at` `DATETIME(3)`.
- **Les points de contact d'une table neuve**, tels que 84-1 les a tenus (`84-1-schema-persistance.md`, AC-9, AC-10,
  AC-13) : `crates/kesh-db/src/backup.rs` (`TABLES_TO_TRUNCATE` `:46-139`, `vat_returns` à `:69` ;
  `ABSENCES_ADMISES_EPIC_37`, entrées 84-1 `:289-301`) ; `crates/kesh-api/tests/admin_full_import_e2e.rs` (tests
  `full_import_round_trip_keeps_the_vat_returns`, `…_without_vat_returns_leaves_them_empty`, `:6729`, `:6781`) ;
  `admin_full_export_e2e.rs:253-280` (nombre de `data/*.ndjson`) ; `onboarding_audit_e2e.rs:2112`
  (`EMPTY_BEFORE_RESET`) ; `crates/kesh-db/tests/migrations_fresh_install.rs:65` ;
  `crates/kesh-api/src/pre_upgrade_backup/tests.rs:58` (`TABLES_EN_ATTENTE`) ; `exports/global.rs:178` et
  `exports/csv_tables.rs:1216-1250`, `:3449`, `:3543` (sérialiseur et ses tests) ;
  `crates/kesh-db/tests/journal_entries_modification.rs:60-90` (références vers `journal_entries` triées) ;
  `crates/kesh-db/tests/migrations_upgrade_path.rs` (`assert_eq!(total, …)`, P6) ; squash
  `crates/kesh-db/test-schema/0001_schema_squash.sql` (régénéré par `scripts/regen-test-schema.sh`, garde
  `test_schema_guard.rs`) ; `crates/kesh-db/migrations.sha384` ; `docs/migrations-idempotence-audit.md`
  (`## Table d'audit (107 migrations)`, `:17`, à la tête du kickoff — recompté à l'étape 0, les Epics 85, 86 et TVA-4b
  pouvant en avoir ajouté).
- **L'ordre des verrous** des décomptes (doc-comment de tête de `crates/kesh-db/src/repositories/vat_returns.rs` :
  sentinelle `companies` → `vat_years` → exercices → versions `vat_returns` → écritures ; « un geste saute les rangs
  qui ne le concernent pas, il ne les inverse jamais ») ; `acquire_company_sentinel_lock`
  (`repositories/bank_accounts.rs`, importé par `vat_returns.rs:92`).
- **Le réglage de l'année** : `vat_settings::load_for_company_on`, `ReglageAnnee` (`kesh-core/.../vat_settings.rs:326`),
  `VatMethod` (`vat_codes.rs:120`), `VatPeriodicity::Yearly`.
- **Les acomptes légaux** : 87-4 (fiche sœur) pose dans `kesh-core/src/accounting/vat_calendar.rs` `ACOMPTES_EFFECTIVE`,
  `ACOMPTES_TDFN`, `PART_D_ACOMPTE_*`, `MINIMUM_D_ACOMPTE_*`, `acomptes_attendus(reglage)`, `statut_d_acompte` —
  réemployés ici, jamais redéfinis (D-4).
- **L'audit** : `NewAuditLogEntry::for_actor(user_id, actor_api_key_id, action, …)`
  (`crates/kesh-db/src/entities/audit_log.rs:238`) — la clé d'API nommée ; `crates/kesh-api/src/audit_labels.rs`
  (`ACTIONS`, liste triée, `vat_return.*` `:264-268` ; `message_key`) ; registre
  `crates/kesh-api/tests/audit_route_registry.rs` (lignes `vat_returns::…` `:562-565`, décompte des routes rejouées
  `:174-180`).
- **Les rôles** : `EXIGENCE_DEPOSER` (`services/depots_tva.rs:78-81`, `Role::Comptable`) et `EXIGENCE_LIRE_DEPOT`
  pour les décomptes ; routes d'écriture sous `comptable_routes` (`lib.rs:760-790`), lectures aux routes
  authentifiées (`lib.rs:1510-1530`).
- **Les erreurs** : `DbError::OptimisticLockConflict` → `409 OPTIMISTIC_LOCK_CONFLICT` (`errors.rs:6851`) ;
  `AppError::VatReturnNotFound` (`errors.rs:1124`, `:5313`) comme patron d'un `404` codé ; notices
  `Notice { code, params, message }` (`services/depots_tva.rs:1458`).
- **Le garde des dates reçues** : `crates/kesh-api/tests/dates_recues_garde.rs` — tout champ daté d'un corps
  `Deserialize` porte `dates_recues::` (ou une exception motivée).

Sur la branche `epic/tva-4b-comptabiliser` (fiches, lecture seule ; code à recontrôler après la reprise) :

- **tva4b-4** (`tva4b-4-paiement-rapprochement-serveur.md`, AC-1, « Epic 87 » des Dépendances) : module
  `crates/kesh-db/src/repositories/vat_liabilities.rs`, `enum VatLiabilityTarget { Return { vat_return_id } }` dont
  le doc-comment annonce « Epic 87 : ajoute `Instalment { vat_instalment_id: i64 }` (table `vat_instalments`, colonne
  `payment_entry_id`) — aucune route neuve, aucun autre site » ; cinq fonctions à `match` exhaustif sans `_`
  (`find_payable`, `lock_payable_in_tx`, `mark_paid_in_tx`, `find_by_payment_entry`, `clear_payment_in_tx`) ;
  `PayableVatLiability { target, rf_reference, amount_due, facts: PayableFacts }` ; noms d'audit par cible
  (`entity_type()`, `paid_action()`, `payment_cancelled_action()`) ; JSON `{ "kind": "vat_return", "id" }` — « L'Epic 87
  n'ajoute qu'une valeur de `kind` (`vat_instalment`) » ; note pure `propose_vat_liabilities`
  (`kesh-reconciliation/src/vat_liability.rs`) ; acceptation `accept_one_vat_liability`
  (`routes/reconciliation_vat.rs`) ; annulation `ReconciliationKind::VatLiability { target }` ; inventaire AC-16 (a)
  des écrivains de `payment_entry_id` ; libellé d'écriture dans la langue comptable (AC-19).
- **tva4b-3** : `CreditorReference::parse` (`kesh-core/src/types/creditor_reference.rs`) — « `vat_instalments.rf_reference`
  réemploiera `CreditorReference` » ; `montant_de_comparaison(kind, instantané, instantané remplacé, acomptes_payes:
  Option<Decimal>) -> Comparaison { basis, computed_amount_due, period_total, instalments_paid }` (`kesh-core/src/accounting/vat_payment.rs`) — « le reste à payer d'un
  décompte annuel avec acomptes prolongera `montant_de_comparaison`, seule définition » (tva4b-3 a depuis posé l'argument `acomptes_payes` et sa branche `Some`, C-3-20 : 87-5a l'appelle, AC-5) ; notices
  `VAT_AMOUNT_DUE_DIFFERS`, `notices_du_montant`.
- **tva4b-1** : `vat_returns.payment_entry_id`, compte de rôle `VatSettlement` et son aide.
- **tva4b-5** : panneau *Paiement* de l'écran du décompte, `paymentStatus` (D-2 (c)).

### Ce qui manque

Aucune table, aucune route, aucune cible de paiement pour un acompte ; le décompte annuel ne connaît pas les acomptes
payés (`computed_amount_due` de tva4b-3 compare le montant confirmé à l'impôt entier) ; l'échéancier (87-4) n'affiche
que les acomptes légaux.

## Acceptance Criteria

### A. La migration

**AC-1 — `20261216000001_vat_instalments.sql`, DDL seul.** Une `CREATE TABLE vat_instalments` :

| Colonne | Type | Contraintes |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | `PRIMARY KEY` |
| `company_id` | `BIGINT NOT NULL` | `fk_vat_instalments_company` → `companies(id)` `ON DELETE RESTRICT` |
| `year` | `SMALLINT NOT NULL` (comme `vat_returns.year`) | `chk_vat_instalments_year` `BETWEEN 1000 AND 9999` |
| `sequence` | `TINYINT NOT NULL` | `chk_vat_instalments_sequence` `BETWEEN 1 AND 3` |
| `due_date` | `DATE NOT NULL` | — |
| `amount` | `DECIMAL(19,4) NOT NULL` | `chk_vat_instalments_amount` `amount > 0` |
| `rf_reference` | `VARCHAR(25) NULL` | `chk_vat_instalments_rf_reference` : la forme de `chk_vat_returns_rf_reference`, recopiée **à l'octet** (test T-2 qui compare les deux expressions lues dans `information_schema.CHECK_CONSTRAINTS`) |
| `payment_entry_id` | `BIGINT NULL` | `fk_vat_instalments_payment_entry` → `journal_entries(id)` `ON DELETE RESTRICT` ; `uq_vat_instalments_payment_entry UNIQUE` (une écriture paie un acompte au plus) |
| `note` | `VARCHAR(500) NULL` | `chk_vat_instalments_note` `note IS NULL OR CHAR_LENGTH(TRIM(note)) > 0` |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste |
| `created_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` | — |
| `created_by` | `BIGINT NOT NULL` | `fk_vat_instalments_created_by` → `users(id)` `ON DELETE RESTRICT` |
| `updated_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3)` | — |

`uq_vat_instalments_slot UNIQUE (company_id, year, sequence)` ; `idx_vat_instalments_company_due (company_id,
due_date)` (lecture des cibles payables, AC-12). `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci`.
En-tête sur le patron de 84-1 : (a) non breaking (une `CREATE TABLE`, P3 sans opération de la liste,
`kesh_version_min_required` inchangé, aucun bump) ; (b) P7 : DDL seul, rien à trier ; (c) le SQL qui la défait
(`DROP TABLE vat_instalments; DELETE FROM _sqlx_migrations WHERE version = 20261216000001;`) ; (d) fenêtre d'import :
absence admise ; (e) DDL non transactionnel ; (f) contraintes jouées à T0 sur une base jetable MariaDB 10.11 (AC-1 bis).
Commentaires de colonnes en français. ⚠️ **P8** : réversible jusqu'à la fusion de 87-5a dans la branche d'epic, plus
jamais ensuite (pas même un commentaire).

**AC-1 bis — T0 des contraintes.** Avant tout code, chaque contrainte est jouée sur une base jetable (insertion
valide ; `amount = 0` ; `sequence = 4` ; RF minuscule ; note blanche ; doublon `(company_id, year, sequence)` ;
même `payment_entry_id` sur deux lignes ; suppression d'une écriture référencée) et le résultat est écrit au Change
Log.

**AC-2 — Les gardes de migration** (recomptées depuis la source, jamais additionnées) :
1. squash régénéré par `scripts/regen-test-schema.sh` ; `test_schema_guard.rs` vert ;
2. `docs/migrations-idempotence-audit.md` : ligne `20261216000001_vat_instalments.sql` (verdict `tracked-by-sqlx`,
   `CREATE TABLE` sans `IF NOT EXISTS`, DDL seul ⇒ ni registre ni exemption, absence admise, non breaking, Story 87-5a),
   en-tête et ligne `Total` recomptés (`ls crates/kesh-db/migrations/*.sql | wc -l` = `grep -c '^| \`20'
   docs/migrations-idempotence-audit.md`), compteurs de partition recomptés ;
3. `crates/kesh-db/migrations.sha384` : une ligne ajoutée (`sha384sum` du fichier final) ;
4. **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relancé, chaque site inspecté et listé au
   Change Log ; `migrations_upgrade_path.rs` : `assert_eq!(total, N)` relevé du même pas, ligne d'historique
   « Story 87-5a : … » ;
5. **Ordre** par rapport aux migrations des autres epics, **telles que leurs fichiers d'epic les nomment** (relevé de
   la validation P1) : Epic 85 `20261214000001_vat_documents.sql`, Epic TVA-4b `20261215000001_vat_return_payment.sql`,
   Epic 86 `20261218000001_vat_activities.sql` (**postérieure** à celle-ci : si l'Epic 86 est publié avant l'Epic 87,
   une installation aura appliqué `20261218…` avant `20261216…` ; la fiche ne suppose pas que `sqlx` l'accepte — à
   l'étape 0, le comportement de `Migrator::run` pour une migration plus ancienne que la dernière appliquée est
   **lu dans la source de la version épinglée** et écrit au Change Log ; s'il la refuse, renommer **avant** la fusion
   au-delà de la dernière horodatée, P8, fichier, ligne d'audit, `migrations.sha384`, squash et noms partagés compris).
   Aucune des quatre ne référence les tables des autres : l'ordre n'a pas d'autre enjeu que cette règle et les tests
   positionnels du P6. Contrôlé à l'étape 0 (horodatage de 87-5a postérieur à toutes celles déjà dans la branche) et
   rejoué à l'intégration (`CLAUDE.md` § *Fusions*).

**AC-3 — Sauvegarde, import, remise à zéro, export.** (patron 84-1 AC-9 et AC-10)
1. `backup.rs`, `TABLES_TO_TRUNCATE` : `vat_instalments`, avec son commentaire, **avant** `journal_entry_lines` et
   `journal_entries` (elle référence `journal_entries`), à côté des tables de 84-1 ;
   `backup_inventory_matches_schema` et `reset_partition_is_guarded_by_the_schema` verts ;
2. `ABSENCES_ADMISES_EPIC_37` : `Absence::Table("vat_instalments")`, `migration: 20261216000001`, commentaire
   « Story 87-5a — une sauvegarde antérieure se réimporte sans acompte » ; `registry_entries_are_within_import_window`
   vert ;
3. `admin_full_import_e2e.rs` : `full_import_round_trip_keeps_the_vat_instalments` (deux acomptes dont un payé —
   écriture et transaction rapprochée comprises —, note, RF ; aller-retour identique colonne par colonne) et
   `full_import_of_a_backup_without_vat_instalments_leaves_it_empty` ;
4. comptes et listes relevés : `admin_full_export_e2e.rs` (nombre de `data/*.ndjson` + 1, message complété),
   `onboarding_audit_e2e.rs` (`EMPTY_BEFORE_RESET` + la table), `migrations_fresh_install.rs` (+ la table),
   `pre_upgrade_backup/tests.rs` (`TABLES_EN_ATTENTE` + la table) ;
5. export de souveraineté : `exports/global.rs` (liste, commentaire « Story 87-5a »), `csv_tables.rs` :
   `serialize_vat_instalments_csv` (patron `serialize_vat_returns_csv` : BOM, en-tête, montants à quatre décimales,
   `fmt_opt_*`), fichier `vat_instalments.csv` ; tests : en-tête vide, un test peuplé avec une ligne d'une autre
   société absente ; la partition « exportées ∪ `TABLES_HORS_EXPORT` = inventaire » verte sans toucher
   `TABLES_HORS_EXPORT` ;
6. `journal_entries_modification.rs`, `REFERENCES_VERS_ECRITURES_TRIEES` (liste `:60-90`) :
   `("vat_instalments", "payment_entry_id", "MatchedBankTransaction — l'écriture de paiement d'un acompte reste
   possédée par sa transaction bancaire ; posée seulement avec le rapprochement (tva4b-4)")` — même tri que
   `vat_returns.payment_entry_id` de tva4b-1 (D-4b (a)) ; aucune variante neuve de `DocumentKind`.

### B. Le calcul pur — `crates/kesh-core/src/accounting/vat_instalments.rs` (neuf, tests à côté)

**AC-4 — Les notices d'une saisie, liste close.** `notices_d_un_acompte(acompte: &AcompteSaisi, reglage:
Option<&ReglageAnnee>) -> Vec<NoticeAcompte { code: &'static str, params }>` (`code` statique : c'est le type de
`Notice.code`, `depots_tva.rs:1458`), dans cet ordre, constante `NOTICE_CODES` ; **jamais un refus** (l'AFC peut
facturer ce que Kesh ne prévoit pas, principe 5). Une notice qui dépend de la méthode ou de la périodicité n'est
**évaluée que si l'année a un réglage `yearly`** (sans réglage ou hors `yearly`, seule la première s'émet : les trois
autres n'ont pas de référence légale à comparer) :

| Code | Quand | `params` |
|---|---|---|
| `VAT_INSTALMENT_YEAR_NOT_YEARLY` | l'année n'a pas de réglage, ou sa périodicité n'est pas `yearly` (art. 86a : acomptes du seul décompte annuel) | `{ year, periodicity }` (`null` sans réglage) |
| `VAT_INSTALMENT_SEQUENCE_UNEXPECTED` | réglage `yearly` et `sequence` > nombre d'acomptes attendus pour la méthode (`acomptes_attendus(reglage).len()`, 87-4 : trois, ou un en TDFN) | `{ sequence, expectedCount, method }` |
| `VAT_INSTALMENT_DUE_DATE_UNEXPECTED` | réglage `yearly`, `sequence` attendue et `due_date` ≠ date légale de cette séquence pour la méthode | `{ dueDate, expectedDueDate }` |
| `VAT_INSTALMENT_BELOW_MINIMUM` | réglage `yearly` et `amount` < `MINIMUM_D_ACOMPTE_*` de la méthode (87-4) | `{ amount, minimum, method }` |

**AC-5 — Le reste à payer et l'avertissement de révocation.**
- **Le reste à payer n'a pas de fonction propre** (validation P5) : c'est la branche `Some(total)` de
  `montant_de_comparaison`, que tva4b-3 pose et éprouve déjà (tva4b-3 AC-9, C-3-20, son T6 : `computed_amount_due =
  payable_rounded − total`, signé — négatif, l'AFC rembourse le trop-versé —, `instalments_paid = Some(total)`) ;
  `total` = somme des **montants saisis** des acomptes payés (C-5a-13). 87-5a ne recopie pas cette soustraction : elle
  choisit la version qui reçoit `Some(total)` — l'initiale retenue, AC-10 — et passe `None` partout ailleurs (un
  rectificatif, `basis = delta`, et une concordance, `annual`, ne la reçoivent jamais : `Some` sur eux est
  l'invariant de tva4b-3) ;
- une fonction pure, `notice_de_revocation(impot_annuel: Decimal, acomptes_factures: Decimal, methode: VatMethod) ->
  Option<NoticeAcompte>` : `VAT_INSTALMENTS_TOO_LOW`, `params { invoicedTotal, annualTax, ratio, thresholdPercent }`,
  quand `impot_annuel > 0` et `acomptes_factures < impot_annuel × seuil`, seuil `SEUIL_DE_REVOCATION_EFFECTIVE =
  50 %` (effective et taux forfaitaire), `SEUIL_DE_REVOCATION_TDFN = 35 %` (constantes nommées, Info TVA 15
  ch. 2.1.5) ; égalité : pas d'avertissement (« moins de ») ; `impot_annuel <= 0` : jamais ; **aucun acompte saisi**
  pour l'année (`acomptes_factures = 0`, chaque montant étant positif) : jamais (Q-5a-6 — Kesh ne sait pas alors si
  l'AFC n'a rien facturé ou si les acomptes n'ont pas été saisis ; l'échéancier montre déjà les acomptes légaux
  attendus). `acomptes_factures` =
  somme des montants **saisis** de l'année, payés ou non (c'est le montant fixé par l'AFC qui est jugé, Q-5a-2).
  `ratio` en chaîne à deux décimales, **arrondi vers le bas** (pourcent : 4 999.99 sur 10 000 s'écrit `49.99` dans l'API, « 49,99 % » à l'écran en français, jamais
  `50.00` à côté d'un avertissement « moins de 50 % »). `impot_annuel` et `methode` viennent de la **version initiale
  retenue par l'AC-10** (son instantané : `method` et montant calculé), non du réglage courant de l'année.

### C. Le dépôt — `crates/kesh-db/src/repositories/vat_instalments.rs` (neuf)

**AC-6 — Lectures et écritures, `company_id` partout.** `VatInstalmentRecord` (entité
`crates/kesh-db/src/entities/vat_instalment.rs`, neuve, déclarée dans `entities/mod.rs`) ; fonctions :
- `list_by_year(conn, company_id, year) -> Vec<VatInstalmentRecord>` (par `sequence`) ;
- `find_by_id(conn, company_id, id) -> Option<…>` (une autre société : `None`) ;
- `create_in_tx(tx, company_id, NewVatInstalment, created_by) -> VatInstalmentRecord` — doublon de
  `(company_id, year, sequence)` → `DbError::UniqueConstraintViolation` mappée en `409 VAT_INSTALMENT_SEQUENCE_TAKEN`
  (code neuf, C-5a-6) ;
- `lock_for_update_in_tx(tx, company_id, id)` : sentinelle `companies` (rang 1), puis la ligne `FOR UPDATE` (rang
  4 bis, AC-12) ;
- `update_in_tx(tx, company_id, id, version, VatInstalmentChanges)` — `UPDATE … WHERE id = ? AND company_id = ? AND
  version = ?`, `version + 1` ; aucune ligne → relecture : absente → `NotFound`, sinon `OptimisticLockConflict` ;
  **ne nomme jamais `payment_entry_id`** ;
- `delete_in_tx(tx, company_id, id, version)` — mêmes règles, et `AND payment_entry_id IS NULL` dans le `WHERE`
  (seconde garde de l'AC-14 ; la route a déjà refusé un acompte payé sous le verrou, AC-9) ;
- `paid_total_by_year(conn, company_id, year) -> Decimal` et `invoiced_total_by_year(…)` (une requête : `SUM(amount)`
  et `SUM(CASE WHEN payment_entry_id IS NOT NULL THEN amount END)`, `0` si vide). **Lecture ordinaire, jamais
  verrouillante** (règle des verrous, AC-12 : un geste qui tient des versions `vat_returns` — `PUT …/payment`,
  détail, échéancier — lit les acomptes **sans verrou**) ; le total vient d'une seule lecture par année et par
  requête (liste des décomptes comprise : pas une lecture par version) ;
- `list_all_by_company` (export et sauvegarde, patron `vat_returns::list_all_by_company`).
Doc-comment de tête : **inventaire clos des écrivains** de la table (AC-14) et place de la ligne dans l'ordre des
verrous.

### D. Les routes — `crates/kesh-api/src/routes/vat_instalments.rs` (neuf)

**AC-7 — `GET /api/v1/vat-instalments?year=`.** Tous rôles, clés `read` (routes authentifiées de lecture, à côté de
`vat-returns`) ; lecture sans trace. Service de lecture `acomptes_tva::acomptes_de_l_annee(acces, lecture, paires:
&[(String, String)])` — les paramètres de requête bruts, passés tels quels par le handler, **patron du service de
l'échéancier** `echeancier_tva::echeancier(acces, lecture, paires)` de 87-4 (C-4-16) — (règles R1 à R8 de
`services/mod.rs` : `acces.exiger(EXIGENCE_LIRE_ACOMPTES)` en **première instruction** — `Role::Consultation`,
`portee_mcp: None` —, **puis** la validation de l'année **dans le service** (R6) : `year` requis et unique par l'aide
`annee_unique(paires)` de 87-4 (D-4 (c)), puis `annee_du_chemin` ; test de refus — refus avant la validation **et**
avant la lecture, R7, année absente ou invalide comprise — et contrôle positif sur une `Lecture` en lecture seule,
handler inscrit à `HANDLERS_MIGRES` de `crates/kesh-api/tests/services_motif.rs`). Réponse :

```json
{ "year": 2027, "today": "2027-06-02",
  "setting": { "method": "effective", "periodicity": "yearly" },
  "expected": [ { "sequence": 1, "dueDate": "2027-05-30", "share": "0.25" } ],
  "instalments": [ { "id": 7, "year": 2027, "sequence": 1, "dueDate": "2027-05-30", "amount": "1500.00",
                     "rfReference": "RF18539007547034", "note": null, "paymentEntryId": 812,
                     "status": "paid", "interestFrom": null, "version": 2,
                     "createdAt": "…", "updatedAt": "…", "notices": [] } ],
  "summary": { "invoicedTotal": "4500.00", "paidTotal": "1500.00", "annualReturnId": 41,
               "annualTax": "12000.00", "remainingToPay": "10500.00" },
  "notices": [ { "code": "VAT_INSTALMENTS_TOO_LOW", "params": { … }, "message": "…" } ] }
```

`today` = `Lecture::aujourd_hui`, la date qui juge les statuts (servie pour que l'écran n'en calcule aucune, patron
`today` de 87-4, C-4-6 ; C-5a-15) ; `status` et `interestFrom` = `StatutDAcompte { status, interest_from }` rendu par
`statut_d_acompte` de 87-4 (D-4 (a)), qui **délègue** à `vat_payment::statut_du_paiement(rapproche, montant, echeance,
aujourd_hui)` de tva4b-3 (aucune seconde règle du retard ; aucun `JOURS_AVANT_L_INTERET`), appelé avec `saisi = Some((rapproche, amount))`, `rapproche` =
`payment_entry_id` posé et `amount` le montant de l'acompte : `status` ∈ `open`, `paid`, `overdue` ; `nothing_due`
(montant nul, tva4b-3 C-3-19) appartient à la liste close mais n'est **jamais** servi pour un acompte saisi
(`chk_vat_instalments_amount` : `amount > 0`), et `expected` ne vaut que pour un acompte légal non saisi ; `expected` par
`acomptes_attendus` (vide hors `yearly`) ; chaque acompte porte ses notices de l'AC-4 ; `summary.annualReturnId`,
`annualTax`, `remainingToPay` : `null` tant que l'année n'a pas de **version initiale retenue** (AC-10 : la version
`initial`, révision 1, de la période 1 d'une année `yearly`, hors brouillon, quel que soit son statut — une initiale
`superseded` ou `reopened` reste celle sur laquelle les acomptes s'imputent) ; alors aucune notice de révocation ;
sinon `annualTax` = `montant_calcule` de **son** instantané (`depots_tva::montant_calcule`, `:104`, 500 positif, 510
négatif) et `remainingToPay` = le `computed_amount_due` de `montant_de_comparaison` appelé sur cette version avec
`Some(paidTotal)` (AC-5, AC-10). Messages des notices traduits par `depots_tva::notice()`, dont la clé
est **toujours** `cle_de_la_notice(code)` = `vat-return-notice-<code en kebab>` (`:1465`, aucune seconde fabrique de
clés : `vat-return-notice-vat-instalment-below-minimum`, `…-sequence-unexpected`, `…-due-date-unexpected`,
`…-year-not-yearly`, `vat-return-notice-vat-instalments-too-low`).

**AC-8 — `POST /api/v1/vat-instalments`.** Comptable et Administrateur, clés `read-write` (`comptable_routes`,
`acces.exiger(EXIGENCE_SAISIR_ACOMPTES)` en première instruction du handler — constante nommée à côté du service
(R3), de même rôle `Role::Comptable` que `EXIGENCE_DEPOSER`, `portee_mcp: None`, C-5a-8 et C-5a-12). Corps `{ year, sequence,
dueDate, amount, rfReference?, note? }` (`deny_unknown_fields`) :
- `year` borné comme `annee_du_chemin` ; `sequence` 1 à 3 ; `dueDate` par `dates_recues::` (garde
  `dates_recues_garde.rs`) ; `amount` décimal **strictement positif**, au centime au plus (plus de deux décimales →
  `400`) ; `rfReference` vide ou blanc → `null`, sinon `CreditorReference::parse` (tva4b-3) et forme normalisée
  stockée, refus `400 VAT_RF_REFERENCE_INVALID` (code de tva4b-3) ; `note` rognée, vide → `null`, plus de 500
  caractères → `400` ; un champ inconnu → `400` ;
- refus dans cet ordre : validation (`400 VALIDATION_ERROR` ou `VAT_RF_REFERENCE_INVALID`) ; séquence prise →
  `409 VAT_INSTALMENT_SEQUENCE_TAKEN`, `details { year, sequence, existingId }` ;
- une transaction : sentinelle, insertion, audit `vat_instalment.created` (AC-11) ;
- réponse `201`, l'acompte (forme de l'AC-7) avec ses `notices` (jamais un refus).

**AC-9 — `PUT /api/v1/vat-instalments/{id}` et `DELETE /api/v1/vat-instalments/{id}`.** Mêmes rôles.
- `PUT` corps `{ version, dueDate, amount, rfReference?, note? }` — `year` et `sequence` ne changent pas (supprimer et
  recréer, C-5a-4) ; un champ optionnel **absent** du `PUT` (`rfReference`, `note`) garde sa valeur ; **présent** avec `null`, une chaîne vide ou blanche, il l'efface (C-5a-18 : la désérialisation distingue l'absence de `null`, un `Option<String>` ordinaire les confondrait) ; `DELETE` corps `{ version }` (patron `DELETE /vat-returns/{id}`, `apiClient.delete(url, body)`).
- Ordre : validation du corps ; `lock_for_update_in_tx` ; absent ou d'une autre société → `404
  VAT_INSTALMENT_NOT_FOUND`, `details { vatInstalmentId }` ; `version` différente → `409 OPTIMISTIC_LOCK_CONFLICT` ;
  **payé** (`payment_entry_id` posé) → `409 VAT_INSTALMENT_PAID`, `details { vatInstalmentId, paymentEntryId }`, pour
  le `DELETE` et pour tout `PUT` qui change `dueDate`, `amount` ou `rfReference` ; la **note seule** reste modifiable
  sur un acompte payé (C-5a-5) ; valeurs identiques à la ligne → aucune écriture, aucune trace, `200` inchangé
  (`version` comprise ; patron C-3-5 de tva4b-3) ;
- `PUT` : `update_in_tx`, audit `vat_instalment.updated` avec `previous` / `new` ; réponse `200` et notices ;
  `DELETE` : `delete_in_tx`, audit `vat_instalment.deleted` (l'acompte entier en `details`) ; réponse `204`.

**AC-10 — Le reste à payer sur le décompte annuel.** **La version initiale retenue** (C-5a-14) est, pour une année
dont une version porte `periodicity = yearly` : la ligne `vat_returns` `kind = initial`, `revision = 1`, `period = 1`,
`periodicity = yearly` (lue à **son** instantané, non au réglage courant), **hors `draft`**, quel que soit son statut
(`filed`, `reopened`, `superseded`). Pour cette version **seulement** :
- `montant_de_comparaison` (tva4b-3, seule définition, `kesh-core/.../vat_payment.rs`) porte **déjà** l'argument
  `acomptes_payes: Option<Decimal>`, sa branche `Some` (`payable_rounded − total`) et le champ `instalments_paid` de
  `Comparaison` (tva4b-3 AC-9, C-3-20 : tous ses appelants y passent `None`) ; 87-5a **n'en change ni la signature ni
  le corps** : ses appelants passent `Some(total)` pour la version retenue, `None` partout ailleurs — **une**
  définition, appelée et non recopiée ; la notice
  `VAT_AMOUNT_DUE_DIFFERS` compare alors le montant confirmé au reste à payer (le portail de l'AFC demande le reste ;
  Q-5a-1) ; le `basis` reste `"return"` ; le `payable_rounded` de l'instantané, lui, ne change jamais ;
- **inventaire clos des sites du montant calculé d'un décompte** (relevé au code : `grep -n "montant_calcule("
  crates/kesh-api/src`, cinq sites d'appel au 2026-12-10, avant TVA-4b —
  `depots_tva.rs:634`, `:871`, `routes/vat_returns.rs:340`, `:597`, `:745` —, hors la définition `:104` et le test
  `depots_tva_tests.rs:331` ; recompté à l'étape 0 après la reprise de TVA-4b, qui les fait passer
  par `montant_de_comparaison`) — chacun résolu **ou** écrit comme laissé à l'impôt entier :

  | Site | `computed_amount_due` | Statut |
  |---|---|---|
  | `ResumeDuDepot` (`depots_tva.rs:634`, liste des décomptes de l'année et **faits de paiement de l'échéancier**, 87-4 AC-11 étape 5) | reste à payer pour la version retenue | **résolu** : le service lit **une fois** `paid_total_by_year(year)` par requête et le passe à chaque version |
  | `DetailDuDepot` (`depots_tva.rs:871`, `GET /vat-returns/{id}` et toute réponse qui rend le détail, `PUT …/payment` compris) | idem | **résolu** |
  | proposition de montant lue du PDF du portail (tva4b-3 AC-17 : « un montant égal à `computed_amount_due` ») | idem | **résolu** : même appel |
  | `notices_du_montant` du `PUT …/payment` (tva4b-3 AC-9) | idem | **résolu** : même appel |
  | audit de la création (`routes/vat_returns.rs:340`, `vat_return.created`), du dépôt (`:597`, `vat_return.filed`) et de la suppression d'un brouillon (`:745`, `vat_return.draft_deleted`) | l'impôt calculé **à la date du geste** | **laissé à l'impôt entier** : une trace dit ce que Kesh calculait alors (un brouillon n'a pas d'acompte imputé) |
  | `details` de `vat_return.payment_set` (tva4b-3 AC-10, trace **neuve** de l'Epic TVA-4b : aucune ligne de ce nom sur la branche) | lu de `Comparaison` | **résolu** : son `computed_amount_due` est celui de `montant_de_comparaison` (le reste à payer pour la version retenue) et 87-5a y **ajoute** la clé `instalments_paid` quand il est posé (`snake_case` comme les autres clés de la trace ; tva4b-3 AC-10 ne la porte pas, tva4b-3 l'annonçant pour l'Epic 87), dans `routes/vat_returns.rs` |
  Un site neuf qui rendrait `computed_amount_due` sans passer par `montant_de_comparaison` rougit au test de lecture
  des sources T-8b (diff dans les deux sens, patron de l'AC-14) ;
- `GET /api/v1/vat-returns/{id}` (détail, `depots_tva::detail_de_l_enregistrement`) gagne un champ **additif**
  `instalments` : `{ invoicedTotal, paidTotal, annualTax, remainingToPay, count, notices }` (`annualTax` =
  `montant_calcule` de l'instantané de la version retenue, comme `summary.annualTax` de l'AC-7 ; notice de
  révocation comprise), `null` pour toute autre version, brouillon compris ; le `computedAmountDue` du même détail
  devient le reste à payer (ci-dessus), et l'impôt entier se lit à `instalments.annualTax` ; `PUT …/payment` (tva4b-3) rend la même forme dans sa réponse ;
- un rectificatif (`basis = delta`) et une concordance (`annual`) : inchangés (les acomptes sont imputés sur
  l'initial ; C-5a-3) ; l'initiale `superseded` garde son reste à payer **tel qu'il se calcule** (les acomptes payés
  restent imputés sur elle) ;
- le reste à payer est **calculé à la lecture**, jamais stocké : le montant **confirmé** d'un décompte (`amount_due`,
  tva4b-3) est une valeur posée par l'utilisateur à une date ; si un acompte est payé ou annulé **après** cette
  confirmation, le montant confirmé ne bouge pas et la notice `VAT_AMOUNT_DUE_DIFFERS` le signale à la lecture (jamais
  un refus, principe 5).
Les acomptes payés au débit du compte de décompte s'imputent d'eux-mêmes sur son solde (écriture de décompte au
crédit pour l'impôt entier, `payable_rounded` — Q-1-5 de tva4b-1) : aucune écriture neuve n'est passée par cette story
pour l'imputation. **Limite écrite** : le total imputé est celui des montants **saisis** des acomptes payés, non celui
des écritures (C-5a-13) ; un paiement accepté à un autre montant (`amountGap`, tva4b-4 AC-9) laisse le reste à payer
et le solde du compte différer de l'écart, visible à l'audit et au grand livre.

### E. Le paiement — la cible « acompte » de `vat_liability` (Epic TVA-4b, tva4b-4)

**AC-11 — Audit.** Dans la transaction, `NewAuditLogEntry::for_actor(user_id, api_key_id, …)` (clé d'API nommée),
`entity_type = "vat_instalment"`, `entity_id` = l'acompte :
- `vat_instalment.created` : `{ year, sequence, due_date, amount, rf_reference, note, notices }` (clés en `snake_case`,
  comme `vat_return.*` de l'Epic 84, C-5a-17) ;
- `vat_instalment.updated` : `{ previous: {…}, new: {…}, notices }` ;
- `vat_instalment.deleted` : l'acompte supprimé ;
- `vat_instalment.paid` : **exactement** la forme de `vat_return.paid` (tva4b-4 AC-11, clés en `snake_case`, C-4-19
  et C-0-19 du registre TVA-4b) : `{ bank_transaction_id, bank_account_id, payment_entry_id, direction: "payment",
  transaction_amount, amount_due, amount_gap, rf_reference, reference_matched, score }`, `amount_due` = `amount` de
  l'acompte ; ces `details` sont construits **une fois**, par l'acceptation générique de tva4b-4
  (`accept_one_vat_liability`, qui passe `details` au constructeur `paid_audit_entry` de la cible) : 87-5a n'écrit
  **aucune** branche par cible dans ce calcul (C-5a-17) ;
- `vat_instalment.payment_cancelled` : `{ bank_transaction_id, payment_entry_id, reversal_journal_entry_id }` (forme
  de `vat_return.payment_cancelled`, tva4b-4 AC-14, construite de même par l'annulation générique).
Les cinq actions ajoutées à `ACTIONS` d'`audit_labels.rs` (triées) avec leur libellé (`message_key`) dans les quatre
locales, **et** `"vat_instalment"` ajouté à `ENTITY_TYPES` (`audit_labels.rs`, à côté de `"vat_return"`, `:64`) avec
sa clé `audit-log-entity-vat-instalment` dans les quatre locales (sans elle, la garde `audit_label_registry.rs`
rougit : son diff est bilatéral) ; les actions `vat_instalment.paid` et `vat_instalment.payment_cancelled` sont écrites
par le **site indirect** de tva4b-4 — ses constructeurs `paid_audit_entry` et `payment_cancelled_audit_entry` de
`vat_liabilities.rs` (C-4-16 de tva4b-4), que l'acceptation et l'annulation du rapprochement appellent : leurs actions
s'ajoutent aux `match` de `paid_action()` et `payment_cancelled_action()` de la cible `Instalment`, et à la **seule**
ligne de `vat_liabilities.rs` dans `SITES_INDIRECTS` de `audit_label_registry.rs` (une ligne par fichier), avec les codes qu'il produit,
écrits à la main ; les trois routes inscrites à `audit_route_registry.rs` (`("post", "vat_instalments::create_vat_instalment",
Traced, SansEcritureAuJournal)`, `put`, `delete`), le décompte des routes rejouées **recompté** depuis le registre si
les routes passent par `retry_app_on_deadlock` (elles prennent la sentinelle : oui, opérations
`vat_instalments::create|update|delete`).

**AC-12 — La cible `Instalment`.** Dans `vat_liabilities.rs` (tva4b-4) :
- `VatLiabilityTarget::Instalment { vat_instalment_id: i64 }` **et** `VatLiabilityKind::Instalment`, ajoutée à
  `VatLiabilityKind::ALL` (longueur 2) ; `find_payable` et `find_by_payment_entry` — qui ne reçoivent pas de cible —
  parcourent `ALL` et ont **un bras par sorte** (tva4b-4 AC-1) ; le test de lecture des sources T-33 de tva4b-4
  (variantes de `VatLiabilityKind` = éléments de `ALL`, mêmes noms que `VatLiabilityTarget`) est rejoué et doit rester
  vert ; JSON `{ "kind": "vat_instalment", "id" }` (entrée et
  sortie) ; un bras dans chacune des cinq fonctions et des trois noms d'audit (`"vat_instalment"`,
  `"vat_instalment.paid"`, `"vat_instalment.payment_cancelled"`) — **aucun bras `_`** ;
- `find_payable` : ajoute les acomptes de la société dont `payment_entry_id IS NULL` (montant toujours > 0, donc
  toujours un paiement à l'AFC, notés contre un débit seulement), dans la même borne `VAT_PAYABLE_LIMIT` : chaque sorte rend au plus 200 lignes (acompte : `due_date` décroissante puis
  `id` décroissant, index `idx_vat_instalments_company_due`), puis les deux listes se **fusionnent** par date
  décroissante (`period_end` d'un décompte, `due_date` d'un acompte) puis `id`, et se tronquent à 200 (C-5a-9) ;
  **clé de tri de la note** : `propose_vat_liabilities` départage ses ex æquo par `period_end` croissant, `revision`,
  `id` (tva4b-4 AC-4 (5)) — pour un acompte la date de tri est `due_date` et la révision `0`, par une méthode
  `PayableVatLiability::cle_de_tri(&self) -> (NaiveDate, i32, i64)` (tva4b-4 C-4-17 : `(period_end, revision,
  vat_return_id)` pour un décompte, `(due_date, 0, id)` pour un acompte ; la note la lit ; elle n'est donc pas
  « inchangée » sur ce seul point) ;
  `PayableFacts::Instalment { year, sequence, due_date }` ; `rf_reference` peut être absente : la note ne se fait
  alors que par le montant (0,40, tva4b-4 C-4-4) ;
- `lock_payable_in_tx` (acompte) : sentinelle (rang 1), exercice couvrant la date du paiement (rang 3), ligne
  `vat_instalments` `FOR UPDATE` (rang **4 bis**) ; le rang 2 (`vat_years`) est **sauté** : un acompte ne dépend
  d'aucune ligne de l'année de TVA, qui peut ne pas exister (Q-5a-4), et un `FOR UPDATE` sur une ligne absente ne
  poserait qu'un verrou d'intervalle sans effet. Le rang 3 se prend par une fonction de `vat_returns.rs`
  (`pub async fn verrouiller_exercices_du_paiement(tx, company_id, du: NaiveDate, au: NaiveDate) -> Result<(), DbError>` — **`pub`**, non `pub(crate)` : tva4b-4 (C-4-17, validation P5 H1) la pose `pub` parce que ses tests d'intégration (`crates/kesh-db/tests/`) l'appellent seule —, **extraite** de `verrouiller_rangs_2_a_4`, qui l'appelle : `verrouiller_rangs_2_a_4`
  prend le rang 4 sur les versions de la période ou **de toute l'année** — la réemployer telle quelle verrouillerait
  tous les décomptes de l'année) ; rang inscrit au doc-comment de l'ordre des verrous de `vat_returns.rs`.
  **Règle du rang 4 bis, écrite à ce doc-comment** : (i) un geste qui tient des versions `vat_returns` (rang 4) ne
  prend **jamais** de verrou sur `vat_instalments` : il lit les acomptes sans verrou (AC-6) ; (ii) les gestes qui
  verrouillent un acompte (`POST`, `PUT`, `DELETE` : sentinelle puis ligne ; acceptation : sentinelle, exercice, ligne ;
  annulation : exercice puis ligne) ne prennent aucun verrou exclusif sur une version `vat_returns` **après** la ligne
  d'acompte — deux lectures de `vat_returns` restent, toutes deux écrites : la lecture partagée que `create_in_tx` /
  `reverse_in_tx` font eux-mêmes du gel (rang 4, partagée, ligne d'une **autre** nature que celles que (i) interdit),
  et, à l'annulation, la recherche verrouillante de `find_by_payment_entry`, qui parcourt `VatLiabilityKind::ALL` dans
  l'ordre (`vat_returns` par l'index de `payment_entry_id`, rang 4, **puis** `vat_instalments`, rang 4 bis) — ordre
  3 → 4 → 4 bis, jamais l'inverse ; aucun cycle ne s'écrit donc, et T-12 le rejoue (acceptation d'acompte ∥ `PUT …/payment` d'un décompte
  de la même année, 1213 interdit). Éligibilité :
  absent ou autre société → `VAT_INSTALMENT_NOT_FOUND` (`details: null`) ; payé → `VAT_INSTALMENT_PAID`
  (`details { vatInstalmentId, paymentEntryId }`) ; codes dans `failed[]` seulement (§ *Pattern batch*) ;
- `mark_paid_in_tx` / `clear_payment_in_tx` : `UPDATE vat_instalments SET payment_entry_id = …, version = version + 1
  WHERE id = ? AND company_id = ? AND payment_entry_id IS NULL` (resp. `= ?`), une ligne vérifiée, sinon
  `DbError::Invariant` (patron tva4b-4) ;
- `find_by_payment_entry` : cherche dans `vat_returns` puis `vat_instalments` (l'unicité de l'AC-1 et celle de
  tva4b-1 garantissent au plus une cible ; deux → `DbError::Invariant`) ; le SQL de la sorte acompte est **une
  constante publique** (`VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL`, patron `VAT_RETURN_BY_PAYMENT_ENTRY_SQL` de tva4b-4
  AC-13), lue par une seule fonction avec ou sans `FOR UPDATE`, et **son plan est asserté** (`EXPLAIN`, T-32 :
  `uq_vat_instalments_payment_entry`, accès `const`/`ref` sur une ligne — un
  parcours de `idx_vat_instalments_company_due` verrouillerait tous les acomptes de la société à chaque annulation
  d'une écriture propre) ; la lecture verrouillante garde l'ordre : exercice (rang 3) **avant** la ligne (4 bis) ;
- note pure (`propose_vat_liabilities`) : aucune règle de note neuve (elle ne lit que `rf_reference` et `amount_due` = `amount`) ; seule la clé de tri des ex æquo est étendue (ci-dessus) ;
- candidate de proposition : dans l'objet `vatLiability` de tva4b-4 AC-5, `target = { kind: "vat_instalment", id }`,
  `direction: "payment"`, et **deux champs frères** `vatInstalment: { year, sequence, dueDate }` et `vatReturn: null`
  (forme additive : l'objet `vatReturn` de tva4b-4 devient `null` pour une cible acompte, `vatInstalment` `null` pour
  un décompte) ; la vue d'annulation (tva4b-4 AC-15, `vatLiability: { target, direction, vatReturn }`) gagne de même
  `vatInstalment` ;
- libellé de l'écriture, dans la langue comptable (patron tva4b-4 AC-19) :
  `reconciliation-vat-instalment-entry-description = Acompte TVA { $year } n° { $sequence }` (quatre locales) ;
- l'écriture : banque ↔ compte de décompte (`VatSettlement`, aide de tva4b-1), par le même chemin que celui d'un
  décompte (`build_journal_entry_for_counterparty`, `create_in_tx`, mappage partagé des refus) — aucune ligne codée.

**AC-13 — L'annulation du rapprochement** défait le paiement de l'acompte par le chemin de tva4b-4 AC-14
(contre-passation, `clear_payment_in_tx`, audit `vat_instalment.payment_cancelled`) ; un refus existant n'écrit rien
(`payment_entry_id` reste posé). Après annulation, l'acompte est de nouveau modifiable et supprimable.

### F. Inventaire et branchement

**AC-14 — Inventaire clos des écrivains de `vat_instalments`** (test de lecture des sources, patron
`crates/kesh-api/tests/bank_account_closed_inventory.rs`, lexique `crates/kesh-db/tests/lexique/mod.rs`, diff dans les
deux sens) :

| Site | Écrit | Statut |
|---|---|---|
| `vat_instalments::create_in_tx` | `INSERT` | route `POST` |
| `vat_instalments::update_in_tx` | `UPDATE` sans `payment_entry_id` | route `PUT` |
| `vat_instalments::delete_in_tx` | `DELETE` (refusé si payé, en amont **et** par `WHERE payment_entry_id IS NULL`) | route `DELETE` |
| `vat_liabilities::mark_paid_in_tx` | `payment_entry_id` | acceptation `vat_liability` |
| `vat_liabilities::clear_payment_in_tx` | `payment_entry_id = NULL` | annulation du rapprochement |
| import d'installation (`backup.rs`, noms de tables non littéraux) | toute la table | angle mort assumé : état restauré cohérent |
| remise à zéro (`TABLES_TO_TRUNCATE`, `kesh-seed`) | vide la table | angle mort assumé : geste d'installation |

L'inventaire AC-16 (a) de tva4b-4 (écrivains de `payment_entry_id`) s'étend à `vat_instalments` ; un site neuf rougit
en se nommant. Résolus par garde existante : suppression d'une écriture de paiement (refusée par
`MatchedBankTransaction` avant la clé `RESTRICT`), contre-passation directe (idem), suppression d'un import portant
une transaction rapprochée.

**AC-15 — L'échéancier lit les acomptes saisis** (87-4, D-4 (b)) : `GET /api/v1/vat-calendar?year=` rend
`instalments.source = "recorded"` dès qu'un acompte est saisi pour l'année, et la liste des acomptes **saisis**
(`instalmentId`, `sequence`, `dueDate`, `amount`, `status` et `interestFrom` par `statut_d_acompte` avec `saisi = Some((rapproche, amount))`, `rapproche` =
`payment_entry_id` posé et `amount` le montant de l'acompte — mêmes règles que l'AC-7, `nothing_due` jamais servi —,
`share: null`) à la place des acomptes légaux ; aucun acompte saisi → `source: "legal"`
inchangé. **Année sans réglage `yearly`** (Q-5a-4) : 87-4 rend `instalments: null` ; dès qu'un acompte est saisi pour
l'année, **`instalments` est servi quand même** (`source: "recorded"`, les acomptes saisis, aucun légal), pour qu'un
acompte admis ne disparaisse pas de l'échéancier — contrat de 87-4 amendé par cette story (à reprendre à sa fiche). Une fonction pure de `vat_calendar` (`acomptes_de_l_echeancier(attendus, saisis, aujourd_hui)`), appelée
par le service de 87-4 (`echeancier_tva::echeancier(acces, lecture, paires)`, C-4-16 : l'année y est déjà validée,
la lecture des acomptes saisis s'ajoute à ses lectures) ; aucune route neuve. **Si** 87-4 a été développée sans l'Epic TVA-4b (son AC-11 étape 5 :
`payment: null`), cette story branche les faits de paiement des périodes (`paid` = `vat_returns.payment_entry_id`
posé, `amount_due` confirmé) et met à jour le test T-28 de 87-4.

### G. Transverses

**AC-16 — Multi-société.** Toute lecture et toute écriture porte `company_id` ; un acompte d'une autre société est
indiscernable d'un absent (`404`, ou `VAT_INSTALMENT_NOT_FOUND` dans `failed[]`) ; `find_payable` ne lit que la
société ; l'unicité de séquence est par société (deux sociétés peuvent avoir chacune leur acompte n° 1 de 2027).

**AC-17 — RBAC.** Lecture : tous rôles et clés `read`. Écriture : Comptable et Administrateur, clés `read-write` ;
Lecteur → `403` (test) ; clé `read` → `403`. Aucune route fermée aux clés (`admin_pat_denied_e2e.rs` non touché :
saisir un acompte n'est pas plus sensible que déposer un décompte).

**AC-18 — i18n, quatre locales**, bloc `# Story 87-5a` : libellés d'audit (cinq, plus le libellé du type d'entité `audit-log-entity-vat-instalment`), messages des notices, sous les clés de `cle_de_la_notice` (`vat-return-notice-…`, AC-7 ; quatre de l'AC-4, `VAT_INSTALMENTS_TOO_LOW`), messages des refus neufs (`VAT_INSTALMENT_NOT_FOUND`, `VAT_INSTALMENT_PAID`,
`VAT_INSTALMENT_SEQUENCE_TAKEN`), libellé de l'écriture. Traductions réelles. **Pourcentages des messages formatés par la locale** (décision du mainteneur du
2026-12-10 : « 8,1 % » en français) : `params.ratio` et `params.thresholdPercent` restent des chaînes à point dans
l'API (`"49.99"`, `"50"`), mais l'argument Fluent que `depots_tva::notice()` reçoit (`args`, déjà mis en forme par
l'appelant : `notice()` ne formate rien) passe par une fonction **neuve**, `kesh_i18n::format_percent(valeur: Decimal,
locale: Locale) -> String` (`formatting.rs`, tests à côté ; aucun formateur de pourcentage n'existe côté serveur hors
`format_rate` privé de `kesh-report/src/pdf.rs:2031`) : la valeur telle que reçue (deux décimales pour `ratio`, entier
pour le seuil), séparateur décimal virgule en `fr-CH` (« 49,99 % », « 50 % »), point dans les trois autres locales
(« 49.99 % », forme de `format_rate`), espace avant `%` (C-5a-19) ; la locale est celle des messages, lue comme
`errors::t_args` la lit (le `I18N` global ; une aide `errors::locale_des_messages() -> Locale`, `fr-CH` faute de
catalogue chargé, à côté de `t_args`). `amount` et `minimum` passent par `kesh_i18n::format_money` (apostrophe,
point : « 1’500.00 »), seul formateur de montants existant, **sans locale** (sa signature `format_money(&Decimal)` ne prend pas de locale ; la décision du 2026-12-10 ne vise que les pourcentages, et les montants gardent la forme du reste de l'application). `sitesTotal` recompté si la garde
compte ces clés. Garde Rust : chaque code de notice a sa clé dans les quatre catalogues. Les libellés **à l'écran**
des codes de `failed[]` (`failed-proposal-label.ts`) sont de 87-5b (D-5b).

**AC-19 — `docs/api-external.md`.** Ligne « Acomptes de TVA » au tableau des droits (lecture et écriture, rôles) ;
section « Les acomptes du décompte annuel — `/api/v1/vat-instalments` » : corps, réponses, notices, refus et leur
ordre, verrou optimiste, acompte payé (note seule modifiable), reste à payer et champ `instalments` du détail d'un
décompte (`annualTax` compris), **`computedAmountDue` du détail et de la liste devenu le reste à payer pour la version
initiale retenue** (AC-10, AC-21), `today` de la liste, avertissement de révocation (aucun sans acompte saisi) ; § « Payer un décompte de TVA par le rapprochement » (tva4b-4) complété :
`kind: "vat_instalment"`, `vatInstalment`, codes `VAT_INSTALMENT_NOT_FOUND` et `VAT_INSTALMENT_PAID` dans `failed[]` ;
mention « *depuis la release de l'Epic 87* ».

**AC-20 — Manuel et captures.** Aucun contrôle visible : ni capture ni manuel utilisateur ici (87-5b, D-5b). Manuel
d'administration (`docs/manual/fr/chapitres/administration/`, section des sauvegardes et des mises à jour) : une
phrase — la release ajoute la table des acomptes, une sauvegarde antérieure s'y réimporte sans acompte. `.tex`
seulement.

**AC-21 — Migration et contrat.** Une migration non breaking ; routes et champs **ajoutés** seulement (`kind`
`vat_instalment`, champ `instalments` du détail d'un décompte — `annualTax` compris —, `today` de la liste des
acomptes ; `instalments_paid` n'est **pas** un champ de l'API : il vit dans `Comparaison` et dans la trace
`vat_return.payment_set`, le total payé se lit à `instalments.paidTotal`). ⚠️ Un client qui
énumérait `vatLiability.target.kind` rencontrera une valeur neuve. ⚠️ Pour un décompte initial d'une année annuelle
avec acomptes payés, `computedAmountDue` devient le reste à payer (il valait l'impôt entier depuis tva4b-3) :
changement de valeur d'un champ existant, à écrire aux notes de version (si TVA-4b et l'Epic 87 sortent dans la même
release, ce n'est pas un changement pour les clients ; la release le tranche).

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle, cité au Change Log, lignes relues)** : (a) l'Epic TVA-4b est repris : `grep -rn
  "VatLiabilityTarget\|montant_de_comparaison\|CreditorReference\|payment_entry_id" crates/` — noms et signatures
  comparés aux Dépendances D-4b ; (b) 87-4 est fusionnée (`vat_calendar.rs`, constantes, `annee_unique`) ; (c) les
  migrations de la branche (`ls crates/kesh-db/migrations | tail`) : horodatage de 87-5a le dernier ; (d) les comptes
  et listes de l'AC-3 et de l'AC-2 recomptés ; (e) l'inventaire de l'AC-14 relevé
  (`grep -rn "vat_instalments" crates/*/src`). (AC-1–AC-3, AC-10, AC-12, AC-14, AC-15)
- [ ] **T1 — T0 des contraintes** (AC-1 bis), puis **tests d'abord** (section « Tests prescrits »), constatés rouges.
- [ ] **T2 — Migration et gardes** (AC-1, AC-2, AC-3) — gate complet `kesh-db` même en cours de boucle.
- [ ] **T3 — kesh-core** : `vat_instalments.rs` (AC-4, AC-5) ; `acomptes_de_l_echeancier` dans `vat_calendar`
  (AC-15) ; aucun changement de `montant_de_comparaison` (AC-5, AC-10).
- [ ] **T4 — kesh-db** : entité, dépôt `vat_instalments.rs`, bras `Instalment` de `vat_liabilities.rs`, rang 4 bis
  inscrit (AC-6, AC-12, AC-13).
- [ ] **T5 — kesh-api** : routes, service, registres (`lib.rs`, `routes/mod.rs`), erreurs neuves, audit, détail du
  décompte, réponse de `PUT …/payment`, branchement de l'échéancier, candidate et vue d'annulation (AC-7–AC-11,
  AC-15–AC-17).
- [ ] **T6 — kesh-reconciliation / acceptation** : libellé d'écriture, faits d'affichage ; aucune règle de note neuve
  (AC-12).
- [ ] **T7 — Inventaire** (AC-14).
- [ ] **T8 — i18n, audit, docs** (AC-18–AC-20).
- [ ] **T9 — Mutations** (section « Mutations prescrites »).
- [ ] **T10 — Gates** au dernier commit de code : `cargo fmt`, `clippy -D warnings`, nextest complet, Vitest
  (`i18n-keys`), E2E partiel du rapprochement et des décomptes ; `gate-ci` et E2E complet à la fin de l'epic.

## Dev Notes

### Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Schéma, `crates/kesh-db/tests/vat_instalments_schema.rs`** (`#[sqlx::test(migrations = "./test-schema")]`)

- **T-1** les refus de l'AC-1 bis (chaque contrainte, une insertion qui la viole → erreur nommée par la contrainte).
- **T-2** la contrainte RF égale à celle de `vat_returns` (expressions comparées depuis `information_schema`).
- **T-3** une écriture référencée par `payment_entry_id` ne se supprime pas (`RESTRICT`) ; la même écriture ne paie
  pas deux acomptes (`uq_vat_instalments_payment_entry`).

**Pur, `crates/kesh-core/src/accounting/vat_instalments_tests.rs`**

- **T-4** notices de l'AC-4 : année non réglée (seule `YEAR_NOT_YEARLY`, même séquence 4 ou 100 CHF) ; `quarterly` (idem) ; `yearly` effective séquence 3 au 30.11 (aucune) ;
  TDFN séquence 2 (`SEQUENCE_UNEXPECTED`) ; date au 31.05 (`DUE_DATE_UNEXPECTED`, attendue 30.05) ; 499.99 en
  effective, 999.99 en TDFN (`BELOW_MINIMUM`) ; 500.00 (aucune) ; ordre de `NOTICE_CODES`.
- **T-5** révocation : impôt 10 000, acomptes 4 999.99 → notice, ratio `49.99` (arrondi vers le bas, jamais `50.00` à côté de la notice) ; 5 000.00 → aucune ;
  TDFN 3 499.99 → notice, 3 500.00 → aucune ; impôt 0 ou négatif → aucune ; aucun acompte saisi (0) pour un impôt de
  10 000 → aucune (Q-5a-6).
- **T-6** *(retiré en validation P5 : le reste à payer est la branche `Some` de `montant_de_comparaison`, éprouvée par
  le T6 de tva4b-3 ; le cas du trop-versé se joue à l'API, T-26.)*
- **T-7** `acomptes_de_l_echeancier` : aucun saisi → légaux ; un saisi → `recorded` et le seul saisi ; payé, ouvert,
  en retard (`interestFrom`).
- **T-8** choix de la version qui reçoit `Some(total)` (`crates/kesh-api/src/services/depots_tva_tests.rs`, appel
  réel de `montant_de_comparaison`) : initiale `yearly` retenue (déposée, `superseded` comprise) → `Some`,
  `computed_amount_due` réduit, `instalments_paid` posé ; initiale trimestrielle, rectificatif, concordance, brouillon
  → `None`, valeurs de tva4b-3 T6 rejouées ; `paid_total = 0` → `Some(0)`, reste = impôt.
- **T-8b** inventaire des sites du montant calculé (AC-10), par lecture des sources, diff dans les deux sens : tout
  site qui écrit `computed_amount_due` (champ de struct `computed_amount_due:`, ou clé `details["computed_amount_due"]`) ou appelle `montant_calcule(` hors de `montant_de_comparaison`, de sa définition (`depots_tva.rs:104`) et des tests est dans le tableau (le motif `computed_amount_due:` seul ne voit pas les traces d'audit, qui écrivent une clé de `details`).

**Dépôt, `crates/kesh-db/tests/vat_instalments_repository.rs`**

- **T-9** création, doublon de séquence (même société → violation ; autre société → admis), liste par séquence,
  `find_by_id` d'une autre société → `None`.
- **T-10** `update_in_tx` : version périmée → `OptimisticLockConflict` ; id d'une autre société → `NotFound` ;
  `version + 1` ; `payment_entry_id` intact.
- **T-11** totaux : saisis et payés, `0` si vide.
- **T-12** cible `Instalment` : `find_payable` rend un acompte non payé et pas un payé (fusion avec les décomptes,
  borne de 200 et tri de la note : acompte à `due_date`, révision 0) ; `lock_payable_in_tx` en ordre
  (test d'interblocage : une acceptation et un `PUT` concurrents se sérialisent sans 1213 — patron 84-1 AC-12) ;
  `mark_paid_in_tx` deux fois → `Invariant` ; `find_by_payment_entry` rend l'acompte ; `clear_payment_in_tx`.
- **T-12b** (ordre) : une acceptation d'acompte ∥ un `PUT …/payment` du décompte annuel de la même année, et une
  annulation d'acompte ∥ un `PUT` de la note du même acompte : se sérialisent sans 1213.
- **T-32** plan : `EXPLAIN` de `VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL` (AC-12), sans et avec `FOR UPDATE`.
- **T-33** `VatLiabilityKind::ALL` (tva4b-4 T-33) rejoué avec la sorte `Instalment` : une sorte retirée de `ALL`, ou un
  corps de `find_payable` qui ne parcourt pas `ALL`, rougit.

**API, `crates/kesh-api/tests/vat_instalments_e2e.rs`** (neuf)

- **T-20** `POST` : `201`, notices ; `amount` 0, −1, 1.234 → `400` ; RF invalide → `400 VAT_RF_REFERENCE_INVALID` ;
  RF espacée minuscule → stockée normalisée ; séquence prise → `409 VAT_INSTALMENT_SEQUENCE_TAKEN` ; champ inconnu
  → `400` ; date hors bornes → `400` (garde des dates).
- **T-21** `PUT` / `DELETE` : version périmée → `409 OPTIMISTIC_LOCK_CONFLICT` ; autre société → `404
  VAT_INSTALMENT_NOT_FOUND` ; valeurs identiques → `200` sans trace ni `version + 1` ; `PUT` sans `rfReference` garde la référence, `rfReference: null` et `""` l'effacent, de même pour `note` (C-5a-18) ; sur un acompte payé **qui porte une référence**, `rfReference: null` → `409 VAT_INSTALMENT_PAID` et `rfReference` absent → `200` (sur un acompte payé sans référence, `rfReference: null` ne change rien : `200` sans trace).
- **T-22** acompte payé (montage par le rapprochement : transaction bancaire, `POST /reconciliation/accept` type
  `vat_liability` cible `vat_instalment`) → `DELETE` `409 VAT_INSTALMENT_PAID` ; `PUT` du montant `409` ; `PUT` de
  la note seule `200` ; l'écriture banque ↔ compte de décompte existe, libellé dans la langue comptable ; audit
  `vat_instalment.paid` aux clés `snake_case` de `vat_return.paid`, `direction: "payment"` et `amount_due` compris
  (clé d'API nommée quand l'acceptation vient d'une clé) ; `vat_instalment.created` aux clés `snake_case` ; aucune clé
  `camelCase` dans les `details` des cinq traces `vat_instalment.*`.
- **T-23** proposition : `GET /reconciliation/proposals` d'un débit égal au montant et portant la RF → candidate
  `vat_liability` à 1,00, `target.kind = "vat_instalment"`, `vatInstalment` rempli ; un crédit du même montant → aucune.
- **T-24** annulation du rapprochement → contre-passation, `paymentEntryId` remis à `null`, audit
  `vat_instalment.payment_cancelled` ; un refus (exercice clos) → rien d'écrit, `payment_entry_id` posé.
- **T-25** deux propositions du même lot visant le même acompte → la seconde `VAT_INSTALMENT_PAID` dans `failed[]`,
  `200`.
- **T-26** reste à payer : année `yearly` effective, initial déposé (impôt 12 000), deux acomptes payés (3 000 chacun),
  un ouvert → `GET /vat-instalments` `summary.remainingToPay = "6000.00"` ; `GET /vat-returns/{id}` `instalments`
  idem (`annualTax = "12000.00"`) et `computedAmountDue = "6000.00"` ; `PUT …/payment` avec 6 000 → aucune `VAT_AMOUNT_DUE_DIFFERS` ; avec
  12 000 → la notice ; trop-versé (impôt 4 000, acomptes payés 4 500) → `remainingToPay = "-500.00"`.
- **T-27** révocation : acomptes saisis 4 000 pour un impôt de 10 000 → `VAT_INSTALMENTS_TOO_LOW` dans `notices` et
  dans `instalments.notices` du détail, le message français de la notice portant « 40,00 % » pour un ratio `40.00` et « 50 % » pour le seuil, le message allemand « 40.00 % » (AC-18, C-5a-19) ; **avec un rectificatif déposé** (l'initiale `superseded`) : `annualReturnId`
  et `remainingToPay` restent ceux de l'initiale, et le détail du rectificatif porte `instalments: null` ; un décompte
  initial en brouillon : `instalments: null`.
- **T-27b** écart de paiement : un acompte de 3 000 payé par une transaction de 2 900 (acceptation à `amountGap` −100) :
  `remainingToPay` impute 3 000 (C-5a-13), l'écriture porte 2 900, l'audit `vat_instalment.paid` porte l'écart.
- **T-28** échéancier : un acompte saisi → `GET /vat-calendar` `instalments.source = "recorded"`.
- **T-28b** année `quarterly` avec un acompte saisi : `GET /vat-calendar` rend `instalments.source = "recorded"`.
- **T-29** multi-société (AC-16) et RBAC (AC-17) : Lecteur lit et reçoit `403` en écriture ; clé `read` idem ; clé
  `read-write` crée ; service `acomptes_de_l_annee` (R7) : canal refusé → `Forbidden` avant la validation (année absente
  ou doublée comprise) et avant toute lecture ; contrôle positif sur une `Lecture` en lecture seule ; `today` servi.
- **T-30** sauvegarde (AC-3) : aller-retour et sauvegarde antérieure (tests nommés à l'AC-3), export CSV.

**Inventaire, `crates/kesh-api/tests/vat_instalments_inventory.rs`** (ou extension de `vat_payment_inventory.rs` de
tva4b-4)

- **T-31** l'inventaire de l'AC-14 (diff dans les deux sens).

### Mutations prescrites (chacune jouée, rougeur relevée au Change Log, code rétabli)

- **M-1** retirer le refus « payé » du `DELETE` (et le `WHERE payment_entry_id IS NULL`) → T-22.
- **M-2** autoriser le changement de montant d'un acompte payé → T-22.
- **M-3** `<` → `<=` dans `notice_de_revocation` → T-5.
- **M-4** seuil TDFN pris à 50 % → T-5. **M-4b** garde « aucun acompte saisi » retirée → T-5.
- **M-5** `Some(paid_total)` passé aussi au rectificatif → T-8 (et l'invariant de tva4b-3).
- **M-6** `company_id` retiré de `find_by_id` → T-9, T-21.
- **M-7** `update_in_tx` qui écrit aussi `payment_entry_id` → T-31 (inventaire) et T-10.
- **M-8** bras `Instalment` de `find_payable` qui propose aussi les acomptes payés → T-12, T-23.
- **M-9** ordre des verrous inversé (ligne d'acompte prise avant l'exercice) → T-12b (interblocage) ; **M-10** `find_by_payment_entry` d'acompte sans `FOR UPDATE` ou par un autre index → T-32 ; **M-11** `paid_total_by_year` lu `FOR UPDATE` → T-12b.

### Fichiers

- Neufs : `crates/kesh-db/migrations/20261216000001_vat_instalments.sql`,
  `crates/kesh-db/src/entities/vat_instalment.rs`, `crates/kesh-db/src/repositories/vat_instalments.rs`,
  `crates/kesh-core/src/accounting/{vat_instalments.rs, vat_instalments_tests.rs}`,
  `crates/kesh-api/src/routes/vat_instalments.rs`, `crates/kesh-api/src/services/acomptes_tva.rs`,
  `crates/kesh-db/tests/{vat_instalments_schema.rs, vat_instalments_repository.rs}`,
  `crates/kesh-api/tests/{vat_instalments_e2e.rs, vat_instalments_inventory.rs}`.
- Modifiés : `test-schema/0001_schema_squash.sql`, `migrations.sha384`, `docs/migrations-idempotence-audit.md`,
  `crates/kesh-db/src/{backup.rs, entities/mod.rs, repositories/mod.rs, repositories/vat_returns.rs (doc de l'ordre
  des verrous, extraction de `verrouiller_exercices_du_paiement`), repositories/vat_liabilities.rs}`, `crates/kesh-core/src/accounting/{mod.rs, vat_calendar.rs}`, `crates/kesh-api/src/{lib.rs, routes/mod.rs, routes/vat_returns.rs (clé `instalments_paid` de `vat_return.payment_set`), services/mod.rs, errors.rs (`locale_des_messages`), audit_labels.rs,
  services/depots_tva.rs, services/echeancier_tva.rs, routes/reconciliation_vat.rs, exports/global.rs,
  exports/csv_tables.rs, pre_upgrade_backup/tests.rs}`, tests listés à l'AC-3, `audit_route_registry.rs`,
  `crates/kesh-api/tests/{audit_label_registry.rs (SITES_INDIRECTS), services_motif.rs (HANDLERS_MIGRES)}`,
  `crates/kesh-i18n/src/formatting.rs` (`format_percent`, C-5a-19), `crates/kesh-i18n/locales/*/messages.ftl`, `docs/api-external.md`, une phrase du manuel d'administration.
- Pas de PDF, pas de `CHANGELOG.md`.

### Dérogation à la règle de splitting

Modules : kesh-db (migration, dépôt, sauvegarde), kesh-core, kesh-api (routes, rapprochement, détail du décompte,
exports), i18n, documentation — cinq, plus le prolongement de trois sites posés par l'Epic TVA-4b. La règle des cinq
modules est à la limite. **Dérogation** : le fichier d'epic place migration, routes, paiement et imputation dans la
même story (kickoff, C-0-2) ; le paiement n'ajoute qu'un **bras** à des `match` exhaustifs préparés par tva4b-4 pour
cela (aucune route, aucun type d'acceptation neuf) ; l'imputation appelle une fonction pure de tva4b-3 dont l'argument est déjà posé (AC-5, AC-10). Découpage proposé si la
validation le juge nécessaire (**non appliqué**) : 87-5a1 (migration, dépôt, routes CRUD, audit, sauvegarde, export)
puis 87-5a2 (cible `Instalment`, reste à payer, révocation, échéancier). Risque accepté : gate `kesh-db` complet à
chaque passe.

### References

- Conception : § 0 (principes 5, 6), **§ 6.3**, § 9.1 (TVA-7.5), § 11 (risques 5 et 12) ; `droit-tva.md` § 3.2, § 6.
- Fichier d'epic : principe 7, noms partagés (migration, routes, refus, audit), ligne 87-5a, interfaces TVA-4b.
- Registre : C-0-1, C-0-2, Q-0-4. Registre TVA-4b : C-0-2, C-0-9.
- Fiches : `84-1-schema-persistance.md` (patron d'une table neuve), tva4b-1, tva4b-3, tva4b-4 (branche TVA-4b).
- `CLAUDE.md` : § Migration breaking policy (P1–P8), § Pattern batch, § Un appariement automatique propose, il ne crée
  jamais, § Test Locally First (exception `kesh-db`), § Inventorier les sites non résolus.

## Dépendances (ce que la fiche attend, à recontrôler par la validation et à l'étape 0)

- **D-4 — 87-4 (fiche sœur)** : (a) `kesh-core/src/accounting/vat_calendar.rs` avec `ACOMPTES_EFFECTIVE`,
  `ACOMPTES_TDFN`, `PART_D_ACOMPTE_*`, `MINIMUM_D_ACOMPTE_*`, `acomptes_attendus(reglage)`, `statut_d_acompte(due_date,
  saisi: Option<(bool, Decimal)>, aujourd_hui)` (signature de 87-4 AC-5, reprise ici ; `saisi = None` → `expected`, acompte
  légal ; `saisi = Some((rapproche, montant))` pour un acompte saisi, `montant` toujours positif, `nothing_due` n'y étant
  donc jamais servi) rendant `StatutDAcompte { status, interest_from }`, qui délègue à `statut_du_paiement(rapproche,
  montant, echeance, aujourd_hui)` de tva4b-3 (signature de AC-22, C-3-19 : `open`, `paid`, `overdue`, `nothing_due`) ;
  (b) la réponse de
  `GET /vat-calendar` porte déjà `instalments.source`, `items[].amount`, `items[].instalmentId` (contrat inchangé ici) ;
  (c) l'aide `annee_unique` ; (d) si 87-4 a rendu `payment: null` faute de TVA-4b, cette story branche le paiement
  des périodes (AC-15).
- **D-5b — 87-5b (fiche sœur)** : écran de saisie et liste ; libellés à l'écran des codes `VAT_INSTALMENT_NOT_FOUND`,
  `VAT_INSTALMENT_PAID` dans `failed-proposal-label.ts` ; branche `vat_instalment` de la candidate au rapprochement et
  du dialogue d'annulation ; panneau du reste à payer ; manuel utilisateur et captures. 87-5b lit exactement les
  formes des AC-7 à AC-10 et AC-12.
- **D-4b — Epic TVA-4b** (fiches de `epic/tva-4b-comptabiliser`, code après reprise) :
  (a) tva4b-1 : `vat_returns.payment_entry_id` (même tri `MatchedBankTransaction` dans
  `journal_entries_modification.rs`), compte `VatSettlement` et son aide ; écriture de décompte au crédit du compte de
  décompte pour l'impôt entier ;
  (b) tva4b-3 : `CreditorReference::parse` et `VAT_RF_REFERENCE_INVALID` ; `montant_de_comparaison` et `Comparaison`
  dans `kesh-core/src/accounting/vat_payment.rs`, **avec** l'argument `acomptes_payes`, sa branche `Some` et le champ
  `instalments_paid` (C-3-20), `notices_du_montant`, réponse de `PUT …/payment` par
  `detail_de_l_enregistrement` ;
  (c) tva4b-4 : `vat_liabilities.rs` (enum et `VatLiabilityKind` + `ALL` + T-33, `VAT_RETURN_BY_PAYMENT_ENTRY_SQL` et son plan, cinq fonctions sans `_`, `PayableVatLiability`, `PayableFacts`, noms
  d'audit), `VAT_PAYABLE_LIMIT`, JSON `{ kind, id }`, `accept_one_vat_liability` et son mappage partagé, annulation
  `ReconciliationKind::VatLiability { target }` et `refine_vat_liability`, inventaire AC-16, libellé dans la langue
  comptable ; l'ordre des verrous du dépôt des décomptes ;
  (d) tva4b-5 : le détail `GET /vat-returns/{id}` lu par l'écran (champ `instalments` additif lu par 87-5b).
  Si un nom diffère à la reprise, la fiche se réaligne à l'étape 0 et l'écrit au Change Log.
- **D-84 — Epic 84** : `vat_returns`, `depots_tva::montant_calcule`, `detail_de_l_enregistrement`, ordre des verrous,
  patron 84-1 des points de contact d'une table (sur la branche).
- **D-85 — Epic 85** : aucune attente ; sa migration `20261214000001_vat_documents.sql` précède celle-ci (ordre
  contrôlé, AC-2).
- **D-86 — Epic 86 (TDFN)** : sa migration `20261218000001_vat_activities.sql` est **postérieure** à celle-ci (AC-2 (5)) ; seuils et acompte unique de la TDFN tenus par les constantes ; l'écriture de décompte en
  TDFN (refusée par tva4b-1 jusqu'à l'Epic 86) ne change pas le paiement d'un acompte (banque ↔ compte de décompte).
- **D-83 — Epic 83** : aucune (le paiement d'un acompte ne touche aucun compte de TVA due ni d'impôt préalable).
- **D-88 — Epic 88 (gels)** : l'écriture de paiement passe par `create_in_tx`, sa contre-passation par
  `reverse_in_tx` : les gels s'appliquent ; la table des acomptes n'est pas une ligne d'écriture, aucun gel ne la vise.

## Notes de version

- ⚠️ **Migration** `20261216000001_vat_instalments` : une table neuve, celle des acomptes de TVA (DDL seul) ; faites
  une sauvegarde complète avant la mise à jour. Une sauvegarde antérieure s'y réimporte, sans acompte.
- **Acomptes du décompte annuel** : les acomptes facturés par l'AFC se saisissent (montant, échéance, référence RF,
  note) ; leur paiement est **proposé** au rapprochement bancaire et l'accepter passe l'écriture banque ↔ compte de
  décompte TVA ; le décompte annuel montre ce qui reste à payer une fois les acomptes payés imputés ; Kesh avertit
  quand les acomptes paraissent trop bas au regard de la révocation du décompte annuel (moins de 50 % de l'impôt,
  35 % en TDFN). Rien n'est jamais refusé pour un acompte inattendu : Kesh le signale.
- **API** : routes neuves `GET|POST /api/v1/vat-instalments`, `PUT|DELETE /api/v1/vat-instalments/{id}` ; cible
  `kind: "vat_instalment"` de la proposition `vat_liability` ; champ `instalments` du détail d'un décompte ; refus
  `404 VAT_INSTALMENT_NOT_FOUND`, `409 VAT_INSTALMENT_PAID`, `409 VAT_INSTALMENT_SEQUENCE_TAKEN`. ⚠️ Pour un décompte
  initial d'une année annuelle avec acomptes payés, `computedAmountDue` est le reste à payer.

## Choix autonomes et questions produit

### Choix

- **C-5a-1** — **Notices, jamais de refus**, pour l'année non annuelle, la séquence, la date et le minimum (principe 5 ;
  l'AFC peut facturer autrement). Seuls l'impossible (montant ≤ 0, séquence hors 1–3, RF invalide, doublon) se refuse.
- **C-5a-2** — **`year` = année de TVA** (année civile, art. 34 al. 2), non l'exercice comptable.
- **C-5a-3** — **Reste à payer sur l'initial seulement** : les acomptes s'imputent sur le décompte annuel initial ; un
  rectificatif porte son delta, une concordance le sien.
- **C-5a-4** — **`year` et `sequence` immuables** après création (supprimer et recréer) : ils forment la clé métier et
  l'unicité ; un `PUT` qui les change compliquerait le verrou et l'audit pour un geste rare.
- **C-5a-5** — **Acompte payé : la note reste modifiable**, montant, échéance et référence figés (`409
  VAT_INSTALMENT_PAID`) — patron Q-0-2 de TVA-4b pour un décompte payé.
- **C-5a-6** — **Code neuf `409 VAT_INSTALMENT_SEQUENCE_TAKEN`** (non prévu par le fichier d'epic, qui le permet en le
  disant) pour le doublon `(company_id, year, sequence)`.
- **C-5a-7** — **`uq_vat_instalments_payment_entry`** : une écriture paie un acompte au plus (symétrique de
  « un décompte, un paiement accepté », tva4b-4 AC-10) ; colonne posée dès la migration (principe 7 : tout d'emblée).
- **C-5a-8** — **Rôle d'écriture** : celui du dépôt d'un décompte (Comptable et Administrateur, clés `read-write`).
- **C-5a-9** — **Borne de lecture commune** des cibles payables (`VAT_PAYABLE_LIMIT`, tva4b-4 C-4-9) pour décomptes et
  acomptes, par date décroissante. Angle mort hérité : au-delà de la borne, rien n'est proposé.
- **C-5a-10** — **Rang 4 bis** de l'ordre des verrous pour `vat_instalments` (après les versions `vat_returns`, avec la règle de l'AC-12 : aucun geste qui tient des versions ne verrouille un acompte ; le rang 2 est sauté), inscrit
  au doc-comment de l'ordre unique.
- **C-5a-11** — **Révocation jugée sur les acomptes saisis** (montants fixés par l'AFC), payés ou non, contre l'impôt de
  l'initial déposé ; avant le dépôt, aucune notice ; sans acompte saisi, aucune non plus (Q-5a-6).
- **C-5a-12** — **Service `acomptes_tva.rs`** (nom français des services), **deux `Exigence` nommées** (R3 : une par
  opération, à côté du service) : `EXIGENCE_LIRE_ACOMPTES` (`Role::Consultation`) pour la lecture, `EXIGENCE_SAISIR_ACOMPTES`
  (`Role::Comptable`) pour les trois écritures ; `portee_mcp: None`. (La première rédaction réemployait celle du dépôt
  « si elle convient » : la règle R3 veut une constante par opération.)
- **C-5a-13** — **Le reste à payer impute les montants saisis** des acomptes payés (ce que l'AFC a facturé et que
  Kesh a rapproché), non les montants des écritures : lire le montant réellement débité sur le compte de décompte
  exigerait une jointure sur les lignes d'écriture et la désignation du compte à la date du paiement, pour un écart
  rare (`amountGap`, signalé à l'acceptation et à l'audit). Angle mort écrit (AC-10, T-27b) ; **à tracer en issue** si
  le mainteneur veut le solde exact.
- **C-5a-14** — **La version initiale retenue** pour le reste à payer et l'avertissement de révocation est la version
  `initial`, révision 1, période 1, `periodicity = yearly`, non brouillon, de n'importe quel statut, lue à son
  instantané (`method`, montant calculé) : les acomptes s'imputent sur l'initial même quand un rectificatif l'a
  remplacé (C-5a-3).

- **C-5a-15** — **`today` servi par `GET /vat-instalments`** : la date qui juge `status` et `interestFrom`, comme
  `today` de l'échéancier (87-4, C-4-6), pour que l'écran n'en calcule aucune ; champ additif, sans effet sur les
  statuts (reprise demandée par la validation P1 de 87-5b, retenue en P2).
- **C-5a-16** — **Service de lecture sur les paramètres bruts** (`paires`), patron du service de l'échéancier (87-4
  C-4-16) : `exiger` d'abord, la validation de l'année ensuite, dans le service (R2, R6, R7). Le patron plus ancien de
  `depots_de_l_annee` (année validée au handler) n'est pas suivi : il ferait valider avant le refus.
- **C-5a-17** — **Clés des `details` d'audit en `snake_case`, pour les cinq traces `vat_instalment.*`** et pour la clé
  `instalments_paid` ajoutée à `vat_return.payment_set`, comme les traces `vat_return.*` de l'Epic 84
  (`computed_amount_due`, `period_start`, `rounding_5ct` : `routes/vat_returns.rs:334-341`) et selon l'arbitrage
  C-0-19 du registre TVA-4b (tva4b-4 C-4-19). `created`, `.updated`, `.deleted` sont écrites par les routes de cette
  story ; `.paid` et `.payment_cancelled` par le code **générique** de tva4b-4 (`details` bâtis une fois pour les deux
  cibles, `direction` et `amount_due` compris), sans branche par cible. Les clés des réponses de l'API restent en
  `camelCase`. *(Validation P5 : la rédaction de la P4, qui reprenait des clés `camelCase` alors prêtées à
  `vat_return.paid`, est défaite — tva4b-4 les écrit en `snake_case` depuis sa P6.)*
- **C-5a-18** — **Champ optionnel absent d'un `PUT` = valeur inchangée** (`rfReference`, `note`) ; une valeur vide ou
  blanche l'efface (`null`) ; `null` explicite et chaîne vide sont deux écritures de la même intention. Un `PUT` qui
  n'envoie que la note ne lit donc pas la référence comme `null` (reprise de la validation de 87-5b, T-21). `dueDate`
  et `amount` restent requis à chaque `PUT`. **Réalisation** : `rfReference` et `note` du corps du `PUT` sont des `Option<Option<String>>` sous
  `#[serde(default, deserialize_with = "crate::helpers::double_option")]` (aide existante, `helpers.rs:134`, patron
  `routes/reconciliation_rules.rs:162` ; sans `default`, un champ absent serait refusé) : `None` = absent, `Some(None)` =
  `null`, `Some(Some(s))` = une chaîne, rognée, vide → effacement. `dueDate` et `amount` restent des champs requis
  ordinaires (garde `dates_recues_garde.rs` pour `dueDate`).
- **C-5a-19** — **Pourcentages des messages** (décision du mainteneur du 2026-12-10, « 8,1 % » en français) :
  `kesh_i18n::format_percent`, virgule en `fr-CH`, point dans `de-CH`, `it-CH`, `en-CH` (la décision ne vise que le
  français ; forme du rapport TVA PDF, `format_rate`), espace avant `%` ; la valeur n'est pas réarrondie (le `ratio` est
  déjà arrondi vers le bas, AC-5). Les `params` de l'API restent des chaînes à point. Fonction neuve et non réemploi de
  `format_rate` : celle-ci est privée à `kesh-report` et sans locale. Réversible.

### Questions produit

- **Q-5a-1** — Le **montant confirmé** du décompte annuel (référence RF du portail) est-il le reste après acomptes ?
  Tranché **oui** : la comparaison se fait au reste à payer (AC-10), le montant entier déclenche la notice d'écart. À
  confirmer sur un PDF réel du portail.
- **Q-5a-2** — La révocation se juge-t-elle sur les acomptes **facturés** ou **payés** ? Tranché **facturés** (Info TVA
  15 : « acomptes trop réduits » — c'est leur niveau qui est jugé, non le paiement, dont le retard relève de
  l'intérêt moratoire).
- **Q-5a-3** — **Remboursement d'un trop-versé** d'acomptes (reste à payer négatif) : le remboursement de l'AFC se
  rapproche par la proposition du décompte (montant confirmé négatif) ; aucune cible propre à l'acompte.
- **Q-5a-4** — **Un acompte en dehors d'une année annuelle** (l'AFC peut facturer ce que Kesh ne prévoit pas, principe 5) : admis, signalé (`VAT_INSTALMENT_YEAR_NOT_YEARLY`) ; il se lit au `GET /vat-instalments` et à l'échéancier (AC-15), et se paie par le rapprochement comme les autres (aucun rang `vat_years` à tenir, AC-12).
- **Q-5a-5** — **Plus de trois acomptes ou une séquence 4** : refusé (`400`, limite du schéma et de l'art. 86a : trois au plus) ; c'est le seul refus de forme que l'AFC ne peut pas contredire. Un acompte supplémentaire d'une année exceptionnelle se saisit en note ou en écriture ordinaire.
- **Q-5a-6** — **Avertissement de révocation sans aucun acompte saisi** : tranché **non** — une somme nulle ne dit
  pas si l'AFC n'a rien facturé ou si l'utilisateur n'a rien saisi ; avertir chaque assujetti au décompte annuel qui ne
  saisit pas ses acomptes serait un faux signal permanent (principe 5 : avertir sur le discutable, non sur l'inconnu).
  Dès le premier acompte saisi, le seuil s'applique.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : **0 CRITICAL, 0 HIGH, 10 MEDIUM, 3 LOW** avant
  remédiation, tous venus de la fiche d'origine (aucun recyclage : première passe). Statut laissé à `drafted`.
  Remédié dans la fiche : (M1) clés de notices sous `cle_de_la_notice` (`vat-return-notice-…`) et non
  `vat-instalment-notice-*` — AC-7, AC-18 ; (M2) `ENTITY_TYPES` + libellé `audit-log-entity-vat-instalment` et site
  indirect de `SITES_INDIRECTS` — AC-11, Fichiers ; (M3) inventaire clos des six sites du montant calculé, argument
  `acomptes_payes` de `montant_de_comparaison`, résumé de l'échéancier aligné, reste jamais stocké — AC-10, T-8, T-8b ;
  (M4) rang 2 sauté, rang 3 par une fonction extraite de `verrouiller_rangs_2_a_4`, règle du rang 4 bis (lecture des
  acomptes sans verrou sous les versions) — AC-6, AC-12, T-12b, M-9 à M-11 ; (M5) `VatLiabilityKind::Instalment` et
  `ALL`, T-33, constante SQL et plan de `find_by_payment_entry` d'acompte — AC-12, T-32, T-33 ; (M6) l'imputation
  porte les montants saisis, écart de paiement écrit — C-5a-13, T-27b ; (M7) version initiale retenue définie (initiale
  `superseded` comprise, instantané) — AC-10, C-5a-14, T-27 ; (M8) échéancier servi pour une année non annuelle qui
  porte un acompte saisi, contrat de 87-4 amendé — AC-15, T-28b ; (M9) forme de la candidate (`vatInstalment` et
  `vatReturn` frères dans `vatLiability`), clé de tri de la note, fusion bornée des deux sortes — AC-12, T-12 ; (M10)
  deux `Exigence` nommées et handler inscrit à `HANDLERS_MIGRES` (R3, R8) — AC-7, AC-8, C-5a-12 ; (L1) noms et ordre
  des migrations des Epics 85, TVA-4b (`20261215…`, et non `20261214…`) et 86 (`20261218…`) — AC-2 (5) ; (L2) `autres`
  retiré, notices de méthode évaluées sous un réglage `yearly` seulement — AC-4, T-4 ; (L3) ratio arrondi vers le
  bas — AC-5, T-5. Choix neufs : C-5a-13, C-5a-14, Q-5a-5 (à reporter au registre). Valeurs regrepées sur la fiche :
  `vat-instalment-notice`, `EXIGENCE_ACOMPTES`, `20261214000001_vat_return`, `50.00`, `initiale courante`, `rang 2`,
  `inchangée`, `cinq fonctions`. Non exercé : aucun test, aucun code (phase de fiche) ; le comportement de `sqlx`
  pour une migration plus ancienne que la dernière appliquée est renvoyé à l'étape 0 (AC-2 (5)).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, lentille : la remédiation de la P1 et les reprises
  croisées) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 4 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ;
  P3 requise). Remédiations de la P1 relues au code : M1 (`cle_de_la_notice`, `depots_tva.rs:1465`), M2
  (`"vat_return"` d'`ENTITY_TYPES`, `audit_labels.rs:64`), M3 (sites de `montant_calcule`), M4
  (`verrouiller_rangs_2_a_4`, `vat_returns.rs:159-189`), M5 (`ALL` de tva4b-4), M7 (`revision = 1` de l'initiale,
  `chk` de la migration `:124`), M8, M9, M10 justes ; défauts trouvés et remédiés : (M1) `StatutDAcompte { status,
  interest_from }` délégué à `vat_payment::statut_du_paiement(rapproche, montant, echeance, aujourd_hui)`, `nothing_due`
  jamais servi pour un acompte saisi — AC-7, AC-15, D-4 (a) (reprise croisée ; fiche d'origine) ; (M2) service de
  lecture sur les paramètres bruts, `exiger` puis validation de l'année dans le service (R2, R6, R7), patron
  `echeancier(acces, lecture, paires)` de 87-4 — AC-7, AC-15, T-29, C-5a-16 (recyclage : né de la remédiation M10 de
  la P1) ; (M3) `annualTax` ajouté au champ `instalments` du détail, `computedAmountDue` devenu reste à payer écrit au
  contrat, `today` servi par la liste — AC-7, AC-10, AC-19, AC-21, T-26, C-5a-15 (reprise croisée de 87-5b) ; (M4)
  aucun avertissement de révocation sans acompte saisi — AC-5, T-5, M-4b, C-5a-11, Q-5a-6 (fiche d'origine) ; (L1) cinq
  sites d'appel de `montant_calcule`, non six — AC-10 ; (L2) deux sites indirects (acceptation, annulation), une ligne
  chacun dans `SITES_INDIRECTS` — AC-11 ; (L3) règle (ii) du rang 4 bis : la recherche verrouillante de
  `find_by_payment_entry` à l'annulation (rang 4 puis 4 bis) écrite — AC-12 ; (L4) `delete_in_tx` gardé par
  `payment_entry_id IS NULL`, extraction de `verrouiller_exercices_du_paiement` aux Fichiers — AC-6, Fichiers. Valeurs
  regrepées sur la fiche : `lecture, year`, `StatutDAcompte`, `count, notices`, `six sites`, `à la ligne de ce site`,
  `computedAmountDue`. Choix neufs : C-5a-15, C-5a-16, Q-5a-6 (à reporter au registre). Décisions du 2026-12-10 : aucun
  taux écrit dans la fiche ; aucun écran (règle d'interface sans objet).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, lentille : la remédiation de la P2) : **0 CRITICAL, 0
  HIGH, 4 MEDIUM, 2 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P4 requise). Remédiations de la
  P2 relues au code et aux fiches, justes : `montant_calcule` aux cinq sites (`depots_tva.rs:634`, `:871`,
  `routes/vat_returns.rs:340`, `:597`, `:745`), `cle_de_la_notice` (`depots_tva.rs:1465`), `SITES_INDIRECTS` et
  `ENTITY_TYPES` (`audit_labels.rs:64`), service sur `paires` et R2/R6/R7 (`services/mod.rs`), `annualTax` et
  `computedAmountDue`, aucune notice sans acompte, `delete_in_tx` gardé. Défauts trouvés et remédiés : (M1, recyclage
  de la P2 M1) D-4 (a) donnait `statut_d_acompte(due_date, paid: Option<bool>, aujourd_hui)`, sans montant, contre la
  signature de 87-4 AC-5 `statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>, aujourd_hui)` ; signature de 87-4
  reprise, AC-7 et AC-15 appellent `saisi = Some((rapproche, amount))` — D-4 (a), AC-7, AC-15 ; (M2, recyclage de la
  P2 L2) « deux sites indirects, une ligne chacun » contredit tva4b-4 C-4-16 (constructeurs `paid_audit_entry` et
  `payment_cancelled_audit_entry` de `vat_liabilities.rs`, seul site, une ligne) — AC-11 ; (M3, reprise non appliquée)
  traces d'audit en `snake_case` comme `vat_return.*` (`routes/vat_returns.rs:334-341`), `instalments_paid` —
  AC-10, AC-11, C-5a-17 ; (M4, reprise de 87-5b P2 non appliquée) champ optionnel absent d'un `PUT` non défini — AC-9,
  T-21, C-5a-18 ; (L1, reprise tva4b-4 C-4-17) signatures exactes de `cle_de_tri` et de
  `verrouiller_exercices_du_paiement` — AC-12 ; (L2, recyclage de la P2 M4) Q-5a-6 remise après Q-5a-5, où elle se
  lit. Valeurs regrepées sur la fiche : `statut_d_acompte`, `paid: Option<bool>`, `instalmentsPaid`, `cle_de_tri()`,
  `verrouiller_exercices_du_paiement`, `chacun dans son fichier`, `avec \`paid\` =`, `dueDate`, `rfReference`. Choix
  neufs : C-5a-17, C-5a-18 (à reporter au registre). Décisions du 2026-12-10 : aucun taux ni écran dans la fiche
  (sans objet).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, lentille : la remédiation de la P3) : **0 CRITICAL, 0
  HIGH, 6 MEDIUM, 2 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P5 requise). Remédiations de la
  P3 relues au code et aux fiches : justes `statut_d_acompte(due_date, saisi, aujourd_hui)` (D-4 (a), AC-7, AC-15, au
  regard de 87-4 AC-5 l. 227), `cle_de_tri(&self) -> (NaiveDate, i32, i64)` (tva4b-4 l. 122), constructeurs de trace et
  ligne unique de `SITES_INDIRECTS` (tva4b-4 C-4-16), `instalments_paid` de `payment_set` (tva4b-3 AC-10, `snake_case`),
  Q-5a-6 à sa place. Défauts trouvés et remédiés : (M1, recyclage de la P3 L1) `verrouiller_exercices_du_paiement`
  écrite `pub(crate)` alors que tva4b-4 la pose `pub` (validation P5 H1 de tva4b-4 : ses tests d'intégration l'appellent) —
  AC-12 ; (M2, recyclage de la P3 M3) traces `vat_instalment.paid` et `.payment_cancelled` en `snake_case`, sans
  `direction`, avec `amount`, alors que leurs `details` sont bâtis une fois par l'acceptation et l'annulation
  génériques de tva4b-4 en `camelCase` (`amountDue`, `direction`) : forme de tva4b-4 reprise, `snake_case` gardé pour
  `created`, `.updated`, `.deleted` et `payment_set` — AC-11, C-5a-17, T-22 ; (M3, fiche d'origine, P1 M3 non
  recontrôlé au code) le tableau des sites de `montant_calcule` nommait `:745` « `vat_return.payment_set` », alors que
  c'est `vat_return.draft_deleted` (`routes/vat_returns.rs:751`) et que `payment_set` est une trace neuve de tva4b-3
  (reste à payer par `Comparaison`) — AC-10 ; (M4, recyclage de la P3 M3) AC-21 listait encore `instalmentsPaid` comme
  champ de l'API (aucun site : `instalments_paid` vit dans `Comparaison` et la trace) — AC-21 ; (M5, recyclage de la P3
  M4) « absent = inchangé, vide = null » sans dire que `Option<String>` confond absence et `null`, ni le sort de `null`
  explicite, ni test — AC-9, T-21, C-5a-18 ; (M6, fiche d'origine, décision du 2026-12-10) `ratio` et
  `thresholdPercent` des messages de révocation affichés en « 49.99 » : formatés par la locale (« 49,99 % ») — AC-18,
  T-27 ; (L1, L2) deux paragraphes mal indentés (AC-5, AC-12). Valeurs regrepées sur la fiche : `pub(crate)`,
  `instalmentsPaid`, `sans \`direction\``, `snake_case`, `:745`, `payment_set`, `amount_gap`, `49.99`. Choix modifié :
  C-5a-17 (reporter au registre), C-5a-18 précisé. Signal de splitting : sévérité égale à la P3 (4 puis 6 MEDIUM) ;
  quatre des six viennent d'une remédiation (propagation incomplète, non défaut de conception) : signal déclaré,
  découpage non retenu (dérogation inchangée). Décisions du 2026-12-10 : taux en virgule décimale appliqué aux messages
  (M6) ; aucun écran (règle d'interface sans objet).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A, lentille : la remédiation de la P4, et les reprises
  croisées) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P6
  requise). Remédiations de la P4 relues au code et aux fiches, justes : M1 `pub` de
  `verrouiller_exercices_du_paiement` (tva4b-4 l. 234), M3 sites de `montant_calcule` (`routes/vat_returns.rs:340`
  dans `details_de_creation`, `:597` dans `deposer`, `:745` sous `vat_return.draft_deleted`, `:751`), M4
  (`instalmentsPaid` retiré), M5 (trois états du `PUT`). Défauts trouvés et remédiés : (M1, recyclage de la P4 M2,
  arbitrage C-0-19 du registre TVA-4b) `details` de `vat_instalment.paid` et `.payment_cancelled` en `camelCase`,
  alors que tva4b-4 AC-11 et AC-14 les écrivent en `snake_case` (C-4-19) : défait — AC-11, T-22, C-5a-17 ; (M2,
  reprise croisée non appliquée, fiche d'origine depuis la P1 M3) AC-10 disait que `montant_de_comparaison` « gagne »
  l'argument `acomptes_payes` et AC-5 recopiait sa soustraction dans `reste_a_payer`, alors que tva4b-3 (AC-9, C-3-20)
  pose déjà l'argument, sa branche `Some` et `instalments_paid` : `reste_a_payer` retiré, 87-5a ne fait que choisir la
  version qui reçoit `Some` — AC-5, AC-7, AC-10, T-6 (retiré), T-8, T-26, M-5, T3, Contexte, D-4b (b), Dérogation ;
  (M3, recyclage de la P4 M6) « même formateur que les autres notices » : aucun formateur de pourcentage n'existe côté
  serveur (`format_rate` est privé à `kesh-report/src/pdf.rs:2031`), aucune notice de décompte ne formate de montant,
  `notice()` ne formate rien (`depots_tva.rs:1474`) et la locale des messages est le `I18N` global de `t_args`
  (`errors.rs:94`) : fonction neuve `kesh_i18n::format_percent(valeur, locale)`, aide `errors::locale_des_messages`,
  montants par `format_money`, seuil « 50 % » sans décimales — AC-18, T-27, C-5a-19 (neuf), Fichiers ; (L1, recyclage
  de la P4 M5) réalisation des trois états par l'aide existante `crate::helpers::double_option` sous `#[serde(default,
  …)]` (sans `default`, un champ absent serait refusé) — C-5a-18 ; (L2) T-21 : le `409` sur `rfReference: null` d'un
  acompte payé suppose une référence posée ; (L3) clé `instalments_paid` de `vat_return.payment_set` ajoutée par 87-5a
  (non par tva4b-3 AC-10), `routes/vat_returns.rs` aux Fichiers — AC-10 ; (L4) T-28 remis avant T-28b. Valeurs
  regrepées sur la fiche : `camelCase`, `amountDue`, `bankTransactionId`, `reversalJournalEntryId`, `reste_a_payer`,
  `gagne un argument`, `prolonge`, `même formateur`, `49,99`, `deserialize_with`, `Mélange` (restes : entrées passées
  du Change Log seulement). Choix modifiés ou neufs : C-5a-17 (réécrit), C-5a-18 (réalisation), C-5a-19 (neuf), à
  reporter au registre. Décisions du 2026-12-10 : taux en virgule en français (C-5a-19) ; aucun écran (règle
  d'interface sans objet). Signal de splitting : sévérité en baisse (6 puis 3 MEDIUM), dont deux recyclages de la P4 :
  découpage non retenu.
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C, lentille : la remédiation de la P5, et les reprises croisées) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 1 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P7 requise). Remédiations de la P5 relues au code et aux fiches : justes F1 (traces `vat_instalment.paid` et `.payment_cancelled` en `snake_case`, confirmé à tva4b-4 AC-11 et AC-14, C-4-19), F2 (`montant_de_comparaison` avec `acomptes_payes`, branche `Some` et `instalments_paid` posés par tva4b-3 AC-9 et C-3-20), F4 (`crate::helpers::double_option`, `helpers.rs:134`, patron de `reconciliation_rules.rs:162`), F5 à F7 ; F3 juste sur le fond (`kesh_i18n::format_percent`, `errors::locale_des_messages`, `format_money`), mais incomplète (M1). Défauts trouvés et remédiés : (M1, recyclage de la P5 F3) l'en-tête d'AC-18 disait « pourcentages et montants des messages formatés par la locale », alors que les montants passent par `format_money(&Decimal)`, qui ne prend pas de locale — AC-18 ; (M2, recyclage de la P5 F2) `vat_payment.rs` restait aux Fichiers modifiés, contre AC-10 et T3 (`montant_de_comparaison` ne change ni signature ni corps) — Fichiers ; (M3, fiche d'origine, P1 M3) T-8b ne cherchait que le motif `computed_amount_due:` (champ de struct) et ne voyait pas la clé `details["computed_amount_due"]` des traces `vat_return.created`, `.filed` et `.draft_deleted` : un site neuf de ce genre échappait au test, contrairement à ce qu'écrit AC-10 — AC-10, T-8b ; (L1) AC-5 : « 49.99 » est la chaîne de l'API, l'écran affiche « 49,99 % » en français (décision du 2026-12-10, exemples des fiches) — AC-5. Valeurs regrepées sur la fiche : `formatés par la locale`, `format_money`, `computed_amount_due:`, `details["computed_amount_due"]`, `vat_payment.rs`, `49.99`, `49,99 %` ; `reste_a_payer` ne subsiste que dans les entrées passées du Change Log. Non exercé : aucun test, aucun code (phase de fiche). Décision du 2026-12-10 : aucun écran dans la fiche (règle d'interface sans objet).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B, lentille : la remédiation de la P6) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation. Remédiations de la P6 relues au code et aux fiches, toutes justes : M1 (AC-18 : `format_money(&Decimal)`, `kesh-i18n/src/formatting.rs:16`, sans locale ; `t_args` lit le `I18N` global, `errors.rs:94`), M2 (`vat_payment.rs` retiré des Fichiers modifiés, cohérent avec AC-10 et T3 ; tva4b-3 AC-9 porte déjà `acomptes_payes` et `instalments_paid`, l. 165-171), M3 (`details["computed_amount_due"]` aux l. 340, 597, 745 de `routes/vat_returns.rs`, `montant_calcule(` aux `depots_tva.rs:634` et `:871`), L1 (« 49,99 % » à l'écran en français). Défauts trouvés et remédiés (tous LOW, issus de la remédiation de la P6, recyclage) : (L1) T-8b : « tout » doublé ; (L2) T-8b : le motif `montant_calcule(` voyait aussi la définition (`depots_tva.rs:104`) et le test (`depots_tva_tests.rs:331`), que l'AC-10 écarte — exclusions écrites. Valeurs regrepées : `tout`, `montant_calcule(`, `computed_amount_due`, `vat_payment.rs`. Reprises croisées concernant 87-5a vérifiées appliquées. Statut passé à `ready-for-dev` (0 au-dessus de LOW). Non exercé : aucun test, aucun code (phase de fiche) ; recontrôle à l'étape 0 : lignes citées de `routes/vat_returns.rs` et `depots_tva.rs`. Décision du 2026-12-10 : aucun écran dans la fiche.
