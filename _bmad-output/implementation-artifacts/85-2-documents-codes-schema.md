# Story 85-2 : Documents codés — schéma et persistance

Status: drafted

Epic 85 « Les documents codés » (TVA-5). **La migration unique de l'epic** (registre C-0-2). Aucune route, aucun
écran, **aucun comportement neuf** : les valeurs par défaut gardent le comportement actuel ; les règles viennent avec
85-3 à 85-7a.

## Story

En tant que **développeur de l'epic**,
je veux **les colonnes des documents codés posées en une seule migration, lues et écrites par les dépôts**,
afin que **les stories suivantes s'appuient sur un schéma stable, sans migration de plus (ni pour l'Epic 85, ni pour
la story 8.3 de l'Epic 88)**.

## Contexte

- Conception § 1.6 et § 9.1 (TVA-5.2, 5.3, 5.5) ; principe 7 (toutes les valeurs d'énumération dès la première
  migration) ; décision du 2026-12-06 (type de prix par article et par ligne) ; plan des factures, points 1, 2, 9, 10,
  13 ; note internationale § 5.2 (`products.vat_code_id` = défaut suisse).
- Dernière migration de la branche : `20261211000001_vat_returns.sql` ; audit à **107** (`docs/migrations-idempotence-audit.md:17`,
  `:133`). Celle-ci est la **108ᵉ**.
- Précédents : `20261204000001_journal_lines_vat.sql` (colonne `vat_code_id` et FK vers `vat_codes`),
  `20261211000001_vat_returns.sql` et la fiche `84-1-schema-persistance.md` (squash, `migrations.sha384`, audit,
  absences admises).
- Sauvegarde : une colonne ajoutée avec un défaut n'est pas « obligatoire » (`ColumnConstraint::is_required`,
  `backup.rs:865`) et une sauvegarde antérieure qui ne la porte pas s'importe en la prenant à son défaut ; les colonnes
  s'inscrivent néanmoins à `ABSENCES_ADMISES_EPIC_37` (`backup.rs:179`), qui les **garde** (test : la colonne existe,
  n'est pas obligatoire, la migration la crée).
- Epic 70 du mainteneur (`origin/epic/70-factures-recurrentes`) : sa migration `20261202000001_product_prices.sql`
  ajoute `products.product_type` et la table `product_prices`. Horodatage antérieur au nôtre : à l'intégration, elle
  passe avant ; aucune colonne commune ; le squash et les compteurs se recomptent après fusion.

## Acceptance Criteria

### La migration

1. **AC-1** — `crates/kesh-db/migrations/20261214000001_vat_documents.sql`, **DDL seul**, crée exactement :

   | Table | Colonne | Type et contrainte |
   |---|---|---|
   | `products` | `vat_code_id` | `BIGINT NULL`, FK `fk_products_vat_code` → `vat_codes(id)` `ON DELETE RESTRICT` |
   | `products` | `price_type` | `VARCHAR(8) NOT NULL DEFAULT 'net'`, `CHECK (BINARY price_type IN (BINARY 'net', BINARY 'gross'))` |
   | `invoice_lines` | `vat_code_id`, `price_type` | idem (FK `fk_invoice_lines_vat_code`) ; ligne non chiffrée : `vat_code_id` NULL exigé (étendre `chk_invoice_lines_unpriced_neutral` par une **nouvelle** contrainte `chk_invoice_lines_unpriced_no_vat_code`, sans modifier l'ancienne) |
   | `credit_note_lines` | `vat_code_id`, `price_type` | idem, contrainte `chk_credit_note_lines_unpriced_no_vat_code` |
   | `invoices` | `vat_rounding` | `VARCHAR(10) NOT NULL DEFAULT 'per_line'`, `CHECK (BINARY vat_rounding IN (BINARY 'per_line', BINARY 'per_rate'))` |
   | `invoices` | `supply_country` | `CHAR(2) NULL`, `CHECK (supply_country IS NULL OR supply_country REGEXP '^[A-Z]{2}$')` (patron `companies.country`) |
   | `invoices` | `customer_vat_number` | `VARCHAR(32) NULL` |
   | `credit_notes` | `vat_rounding` | comme `invoices` |
   | `supplier_invoices` | `prices_include_vat` | `TINYINT(1) NOT NULL DEFAULT 0` |
   | `supplier_invoice_lines` | `vat_code_id` | `BIGINT NULL`, FK `fk_supplier_invoice_lines_vat_code` |
   | `supplier_invoice_lines` | `vat_amount` | `DECIMAL(19,4) NULL`, `CHECK (vat_amount IS NULL OR vat_amount >= 0)` |
   | `supplier_invoice_lines` | `declared_base_amount` | `DECIMAL(19,4) NULL`, `CHECK (declared_base_amount IS NULL OR declared_base_amount > 0)` |
   | `contacts` | `vat_number` | `VARCHAR(32) NULL` |
   | `company_invoice_settings` | `default_product_price_type` | `VARCHAR(8) NOT NULL DEFAULT 'net'`, même `CHECK` que `price_type` |

   Index : `(vat_code_id)` est créé par chaque FK (InnoDB) ; aucun autre index n'est requis par l'epic (les lectures
   se font par document). Aucune donnée écrite (aucun `UPDATE`/`INSERT`).
   ⚠️ `supplier_invoice_lines.line_total` et `unit_price` gardent leurs contraintes `> 0` : une ligne de **TVA seule**
   (TVA d'importation, 85-7a) porte son montant de TVA en `line_total` avec `declared_base_amount` ; la fiche 85-7a le
   confirme au code (si la contrainte s'y oppose, 85-7a le dit **avant** la fusion de 85-2, P8).
2. **AC-2** — **P1–P4** : aucune opération de la liste P3 (`DROP`, `RENAME`, `MODIFY`, `CHANGE`) ; colonnes nullables
   ou à défaut, contraintes neuves sur colonnes neuves : **non breaking**, `kesh_version_min_required` inchangé (aucun
   `UPDATE _kesh_version`). Une contrainte `CHECK` neuve sur une table existante ne rejette aucune ligne existante
   (valeurs par défaut conformes) : à prouver par un test sur une base peuplée (AC-8).
3. **AC-3** — **P5** : ligne de la migration dans `docs/migrations-idempotence-audit.md`, verdict `tracked-by-sqlx`
   avec justification ; en-tête `(108 migrations)` et ligne `Total` portées à 108 et la ventilation complétée
   (`+ 1 Story 85-2`) ; compteurs de partition **recomptés depuis le tableau** (`grep -c '^| \`20'`, `ls … | wc -l`).
4. **AC-4** — **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` ; chaque site inspecté
   (`migrations_upgrade_path.rs` : compte asserté 107 → 108, fenêtre positionnelle et sa frontière). Liste au Dev
   Agent Record.
5. **AC-5** — **P7** : migration DDL seul, donc non détectée par `every_data_backfill_migration_is_triaged` ; le
   vérifier (le test passe sans entrée). Aucune entrée au registre de rejeu.
6. **AC-6** — **P8** : le fichier ne se modifie plus après sa fusion dans la branche d'epic ; `migrations.sha384`
   reçoit sa ligne (`version empreinte`) ; le squash `crates/kesh-db/test-schema/0001_schema_squash.sql` reçoit les
   colonnes et contraintes, et `test_schema_guard.rs` reste vert (le squash égale le schéma réel).

### Sauvegarde et import

7. **AC-7** — Les seize colonnes s’inscrivent à `ABSENCES_ADMISES_EPIC_37` (`Absence::Colonne`, migration
   `20261214000001`) : la garde existante vérifie qu'elles existent, ne sont pas obligatoires et sont créées par la
   migration. Une sauvegarde de la version précédente (sans ces colonnes) s'importe ; les colonnes y prennent leur
   défaut (`net`, `per_line`, `0`, NULL) — c'est exactement le comportement des pièces existantes (C-0-6). Test
   d'import d'une sauvegarde sans les colonnes. L'export d'installation emporte les colonnes (export générique par
   table : à vérifier, et `admin_full_export_e2e.rs` si une liste de colonnes y est figée). L'export de souveraineté
   (`export` des tables) : colonnes emportées si sa liste est générique ; sinon les ajouter.

### Entités et dépôts (persistance seule)

8. **AC-8** — Entités (`crates/kesh-db/src/entities/`) : champs neufs typés — `price_type: PriceType` (enum Rust
   `Net`/`Gross`, `as_str`/`FromStr`, toutes les valeurs), `vat_rounding: VatRounding` (`PerLine`/`PerRate`),
   `vat_code_id: Option<i64>`, `vat_amount`/`declared_base_amount: Option<Decimal>`, `supply_country:
   Option<String>`, `customer_vat_number`/`vat_number: Option<String>`, `prices_include_vat: bool`,
   `default_product_price_type: PriceType`. Les enums vivent dans `kesh-core` (types purs, sans I/O), à côté des types
   TVA existants, et sont réutilisés par 85-3 (pied) et 85-4a.
9. **AC-9** — Dépôts : les listes de colonnes partagées (`invoices::LINE_COLUMNS`, colonnes des articles, des
   avoirs, des factures fournisseur et de leurs lignes, des contacts, des réglages) lisent les colonnes neuves ; les
   `INSERT`/`UPDATE` existants les écrivent avec la valeur portée par les structures `New…`/`Update…` (défauts : NULL,
   `net`, `per_line`, `false`). **Aucune règle** : pas de proposition de code, pas de contrôle, pas de recopie (85-4a,
   85-5, 85-7a). Les sites qui construisent ces structures (routes, tests, seed `kesh-seed`) passent les défauts.
10. **AC-10** — Inventaire clos des chemins d'écriture de ces tables (`grep -rn "INSERT INTO \(products\|invoice_lines\|credit_note_lines\|invoices\|credit_notes\|supplier_invoices\|supplier_invoice_lines\|contacts\|company_invoice_settings\)"`
    et `UPDATE …`) : chaque site écrit les colonnes neuves ou est justifié (un `UPDATE` partiel qui ne les touche pas
    n'a pas à les écrire) ; liste au Dev Agent Record. Duplication d'une facture, conversion, import de pièces,
    seed de démonstration compris.

### Tests (AC-11)

- `migration_vat_documents_colonnes_et_contraintes` — `information_schema` : colonnes, types, défauts, FK,
  `CHECK` (valeur hors liste refusée : `price_type = 'brut'`, `vat_rounding = 'x'`, `supply_country = 'ch'`,
  `vat_amount = -1`).
- `migration_vat_documents_base_peuplee` — base peuplée par les migrations précédentes (articles, factures validées,
  avoirs, factures fournisseur, contacts) : la migration passe, chaque ligne prend son défaut, aucun total ne change
  (`INVOICE_TTC_DERIVED_SQL` identique avant et après).
- `ligne_non_chiffree_sans_code` — ligne de commentaire avec `vat_code_id` : refusée par la contrainte neuve.
- Aller-retour de chaque dépôt (créer, lire, mettre à jour) avec les colonnes neuves.
- `import_sauvegarde_sans_colonnes_tva_documents` (AC-7).
- `migrations_upgrade_path` (108), `test_schema_guard`, `every_data_backfill_migration_is_triaged`,
  la garde de `ABSENCES_ADMISES_EPIC_37`.

**Mutations** : (M1) retirer une valeur d'un `CHECK` → le test de contraintes rougit ; (M2) omettre une colonne d'une
liste partagée → l'aller-retour rougit.

## Tâches

- [ ] T1 — Tests (AC-11) d'abord.
- [ ] T2 — Migration, squash, `migrations.sha384`, audit (compteurs recomptés).
- [ ] T3 — Enums `kesh-core`, entités, dépôts, sites de construction, seed.
- [ ] T4 — Sauvegarde (absences admises, exports), inventaire clos.

## Dépendances

- **Epic 84 terminé** dans la branche (migration `20261211000001` présente ; C-0-1).
- Attendu par **85-3** (enums `PriceType`, `VatRounding`), **85-4a** (colonnes des articles, lignes, factures,
  contacts, réglages), **85-5** (lignes d'avoir, `credit_notes.vat_rounding`), **85-7a** (colonnes fournisseur),
  **8.3 de l'Epic 88** (aucune migration : `price_type` à deux valeurs, `vat_rounding`, `default_product_price_type`).

## Dev Notes

- Modules : `kesh-db` (migration, squash, entités, dépôts, `backup.rs`, tests), `kesh-core` (deux enums), `kesh-seed`
  (défauts), `docs/migrations-idempotence-audit.md`. Les routes de `kesh-api` ne changent que là où elles construisent
  les structures (défauts) ; aucune forme d'API ne change.
- Patron des `CHECK` : `BINARY … IN` (`vat_settings.sql`, `20261211000001_vat_returns.sql`) ; `REGEXP '^[A-Z]{2}$'`
  (`companies.country`, `20261205000002_vat_jurisdiction.sql`).
- Interdit (P8) : ne jamais retoucher une migration appliquée ; ne pas modifier `chk_*_unpriced_neutral` (nouvelle
  contrainte à côté).

## Choix autonomes et questions produit

- **C-2-1** — `price_type` en `VARCHAR` vérifié par `CHECK` à deux valeurs plutôt qu'un booléen : un troisième type
  (listes de prix, plan point 15) s'ajouterait par une migration qui élargit le `CHECK` (breaking à la lettre) ; un
  booléen aurait le même défaut. Les deux valeurs couvrent la décision du 2026-12-06 ; les listes de prix sont
  reportées et iront dans une table à part (pas un troisième type de ligne).
- **C-2-2** — `vat_rounding` figé par pièce (registre C-0-6), défaut `per_line` pour toutes les lignes existantes.
- **C-2-3** — `contacts.vat_number` et `invoices.customer_vat_number` en `VARCHAR(32)` sans `CHECK` de forme : la
  forme dépend du pays (contrôle en Rust, 85-4a, seulement pour un numéro suisse ; C-0-11).
- **C-2-4** — `supplier_invoice_lines.declared_base_amount` pour la ligne de TVA seule (TVA d'importation, plan
  point 9), au lieu d'une ligne de base fictive : même sens que `journal_entry_lines.vat_base_amount`.
- **C-2-5** — `invoices.prices_include_vat` non créée (registre C-0-5).

## Notes de version

- ⚠️ Migration : **sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des documents). Non
  breaking, `kesh_version_min_required` inchangé ; le retour à la version précédente passe par la sauvegarde.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
