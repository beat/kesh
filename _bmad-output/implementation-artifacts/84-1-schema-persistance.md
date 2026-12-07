# Story 84-1 : Décomptes déposés — schéma et persistance

Status: drafted

<!-- Fiche écrite le 2026-12-07 par l'agent de fiche (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : 84 — Les décomptes TVA déposés (TVA-4 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`). **Branche** : `story/84-1-schema-persistance`, partie de
`epic/tva-4-depots` (Epics 81, 82, 88-gels et une partie de l'Epic 83 fusionnés). **Issue** : aucune. **Migration** :
**oui**, la seule de l'epic, DDL seul, non breaking. **Dépend de** : Epic 83, story 83-1a (`FormulaireTva`, présent sur
la branche) et 83-1b (lectures `vat_form`, présentes). **Bloque** : 84-2, 84-3a, 84-4a, 84-5, 84-6a.

**Splitting** (§ *Règle de splitting préventif*) : trois crates touchées — `kesh-core` (types purs et conversion),
`kesh-db` (migration, entités, dépôt, sauvegarde), `kesh-api` (export de souveraineté et tests de la sauvegarde, aucune
route) — plus `docs/`. Sous le seuil de cinq modules : **pas de découpage**, ni dérogation à écrire. La story est déjà
découpée au kickoff (C-0-6).

## Story

En tant que **comptable d'une société assujettie à la TVA**,
je veux que **Kesh puisse garder, pour chaque période, un décompte figé par valeur — ses chiffres, ses lignes comptées,
ses réglages, puis son statut de dépôt et ses versions successives —**,
afin que **le dépôt (84-3a), le gel (84-2), le rectificatif (84-4a), la concordance (84-5) et les pièces (84-6a)
s'appuient sur un seul stockage, qui ne se réécrit jamais après le dépôt** (art. 70 LTVA : conservation, reproductibilité
du décompte depuis les livres).

## Contexte

**Ce que dit la conception** (§ 6.1, § 6.2, § 9.1 ; principes 1, 7 de la conception et principes 1, 6, 7 du fichier
d'epic) :

- `vat_returns` porte une ligne par dépôt ou brouillon, **jamais réécrite après le dépôt** ; une correction crée une
  version nouvelle de la période entière, l'ancienne passe `superseded` et reste lisible ;
- `vat_return_lines` est un **instantané par valeur** de chaque ligne comptée (sans clé étrangère vers les lignes
  d'écriture : une ligne réécrite après une réouverture n'emporte pas l'instantané d'une version passée) ;
- `vat_return_documents` garde les pièces du dépôt ; **aucune suppression** (art. 70 al. 2-3 LTVA : 10 ans, 20 pour les
  immeubles) ;
- **toutes les valeurs d'énumération** (`kind`, `status`, `method`, `periodicity`, `consideration`, `kind` des pièces)
  sont déclarées dès cette migration : un epic ultérieur n'aura pas à élargir une contrainte `CHECK` (ce serait une
  migration breaking à la lettre de P3) ;
- une seule migration pour les trois tables (C-0-2) ; `revision` est le numéro de version d'un décompte, `version` le
  verrou optimiste (C-0-4) ; `settlement_entry_id` est déclaré, écrit par une story hors de l'epic (C-0-3).

**Ce que fait cette story** : la migration, ses gardes (squash, audit, `sha384`, P6, P7, inventaire de la sauvegarde,
absences admises de l'import, export de souveraineté), les types purs de `kesh-core` (genres, statuts, transitions,
instantané, conversion depuis le formulaire et retour), les entités et le dépôt `kesh-db` (créer un brouillon avec son
instantané, le remplacer, le supprimer, le verrouiller pour le dépôt, le marquer déposé, le rouvrir, lire, lister,
lire les lignes, et les lectures dont 84-2 a besoin), et le **branchement du point d'accroche**
`vat_settings::year_has_filed_period` (garde `l_accroche_des_depots_est_branchee_quand_vat_returns_existe`, qui rougit
dès que la table existe).

**Ce qu'elle ne fait pas** : aucune route, aucun écran, aucune trace d'audit (les gestes tracés sont ceux des routes :
84-3a, 84-4a, 84-6a) ; aucun gel (84-2 : faits `GelFacts.vat_returns_filed`, `modification_guard`, taux figés) ; aucun
calcul de XML (84-3a, par `vers_vat_return` de 83-5b) ; pas l'écriture des pièces ni leurs fichiers dans le
`.keshbackup` (84-6a) ; pas la référence RF ni le montant confirmé (84-6a, `PUT …/payment`).

**Le droit** (`droit-tva.md`) : art. 70 LTVA (al. 1 : le décompte se reproduit depuis les livres ; al. 2-3 :
conservation 10 / 20 ans) ; art. 72 LTVA et art. 129 OTVA (correction d'un décompte déposé par une version complète
qui se substitue à la précédente ; concordance annuelle) ; eCH-0217 TVA-0002 (pas de changement de méthode dans une
année déposée : c'est le refus `VAT_YEAR_FILED` de l'Epic 81, que le branchement de l'AC-11 rend effectif).

## Acceptance Criteria

### A. Schéma

**AC-1 — Migration unique, DDL seul.** Un fichier `crates/kesh-db/migrations/20261211000001_vat_returns.sql`
(horodatage postérieur à `20261210000001_account_freezes.sql`, dernière migration de la branche ; à recontrôler à
l'étape 0 contre `epic/tva-3-xml` et `main` : s'il en est apparu une plus récente, prendre l'horodatage suivant et le
dire au Change Log — P8 ne s'applique qu'après la fusion de 84-1) crée **trois** tables, dans cet ordre, par
`CREATE TABLE <nom> (` **sans** `IF NOT EXISTS` (forme qu'exige `absences_admises_epic_37_sont_gardees`,
`crates/kesh-db/src/backup.rs` ; C-3-20 de l'Epic 81) : `vat_returns`, `vat_return_lines`, `vat_return_documents`.
Aucun `INSERT`, `UPDATE`, `REPLACE` ni `DELETE` ; aucune modification d'une table existante ; `kesh_version_min_required`
inchangé, aucun bump Cargo (P1, P2, P2-bis, P3 : aucune opération de la liste). L'en-tête, sur le modèle de
`20261210000001_account_freezes.sql` et `20261203000003_vat_settings.sql`, dit : (a) non breaking et pourquoi ; (b) P7 :
DDL seul, rien à trier ; (c) **le SQL qui la défait** :
`DROP TABLE vat_return_documents; DROP TABLE vat_return_lines; DROP TABLE vat_returns;
DELETE FROM _sqlx_migrations WHERE version = 20261211000001;` ; (d) l'absence admise à l'import (AC-9) ; (e) le DDL
n'étant pas transactionnel sous MariaDB, un échec de la deuxième ou de la troisième instruction laisse les premières
posées (retour par le SQL ci-dessus ou la sauvegarde d'avant la mise à jour) ; (f) **l'étape T0** (AC-1 bis).

**AC-1 bis — T0 : la migration jouée avant tout code.** Avant d'écrire une ligne de Rust, la migration est appliquée sur
une base jetable de la place assignée (dev4, base `kesh_84_1_t0`, jamais 3306 ni les instances 8888/8889) : chaque
contrainte prescrite ci-dessous est acceptée par MariaDB 10.11. Une contrainte refusée (précédent : ERROR 1901 de la
47-1, colonne `AUTO_INCREMENT` interdite dans un `CHECK`) est **retirée**, sa règle tenue par le code (dépôt ou
`kesh-core`) avec un test, et l'écart est écrit au Change Log (« écart constaté au T0 ») et dans la fiche (AC
concerné). Rien n'est écrit dans la migration qui n'ait passé le T0.

**AC-2 — Table `vat_returns`.** Colonnes (noms partagés du fichier d'epic), `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
COLLATE=utf8mb4_unicode_ci` :

| Colonne | Type | Contrainte / sens |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | clé primaire |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` |
| `year` | `SMALLINT NOT NULL` | année de TVA (civile) ; `CHECK (year BETWEEN 1000 AND 9999)` (comme `vat_years`) |
| `period` | `SMALLINT NOT NULL` | numéro de la période dans l'année selon la périodicité (comme `…/vat-periods/:year/:period`) ; `0` = concordance annuelle ; `CHECK (period BETWEEN 0 AND 12)` |
| `period_start`, `period_end` | `DATE NOT NULL` | bornes **calendaires** de la période (C-1-6) ; `CHECK (period_end >= period_start)` |
| `kind` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY kind IN (BINARY 'initial', BINARY 'correction', BINARY 'annual'))` |
| `revision` | `INT NOT NULL` | `CHECK (revision >= 1)` |
| `status` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY status IN (BINARY 'draft', BINARY 'filed', BINARY 'reopened', BINARY 'superseded'))` |
| `method` | `VARCHAR(16) NOT NULL` | mêmes trois valeurs et même écriture que `chk_vat_years_method` |
| `periodicity` | `VARCHAR(16) NOT NULL` | mêmes quatre valeurs que `chk_vat_years_periodicity` |
| `consideration` | `VARCHAR(16) NOT NULL` | mêmes deux valeurs que `chk_vat_years_consideration` |
| `figures` | `JSON NOT NULL` | l'instantané des chiffres (AC-5), validé par MariaDB (`json_valid`, posé par l'alias `JSON`) |
| `rounding_5ct` | `BOOLEAN NOT NULL` | arrondi aux 5 centimes de l'instantané |
| `xml_sha256` | `CHAR(64) NULL` | `CHECK (xml_sha256 IS NULL OR BINARY xml_sha256 REGEXP '^[0-9a-f]{64}$')` ; posé au dépôt (84-3a) |
| `rf_reference` | `VARCHAR(25) NULL` | référence SCOR normalisée, sans blanc : `CHECK (rf_reference IS NULL OR BINARY rf_reference REGEXP '^RF[0-9]{2}[0-9A-Z]{1,21}$')` ; le chiffre de contrôle est du code (84-6a) |
| `amount_due` | `DECIMAL(19,4) NULL` | montant **confirmé** (84-6a), signé : dû à l'AFC positif, remboursement négatif ; `NULL` tant que non confirmé (C-1-8) |
| `filed_at` | `DATETIME(3) NULL` | |
| `filed_by` | `BIGINT NULL` | FK `users(id)` `ON DELETE RESTRICT` |
| `supersedes_id` | `BIGINT NULL` | FK `vat_returns(id)` `ON DELETE RESTRICT` ; `UNIQUE (supersedes_id)` (une version n'est remplacée que par une seule) |
| `settlement_entry_id` | `BIGINT NULL` | FK `journal_entries(id)` `ON DELETE RESTRICT` (écrit hors de l'epic, C-0-3) |
| `reopened_at` | `DATETIME(3) NULL` | |
| `reopened_by` | `BIGINT NULL` | FK `users(id)` `ON DELETE RESTRICT` |
| `reopen_reason` | `VARCHAR(500) NULL` | `CHECK (reopen_reason IS NULL OR CHAR_LENGTH(TRIM(reopen_reason)) > 0)` |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste (convention de `vat_years`) |
| `created_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` | |
| `created_by` | `BIGINT NOT NULL` | FK `users(id)` `ON DELETE RESTRICT` |
| `updated_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3)` | |
| `current_slot` | `VARCHAR(8) GENERATED ALWAYS AS (CASE WHEN status IN ('filed','reopened') THEN 'current' WHEN status = 'draft' THEN 'draft' ELSE NULL END) VIRTUAL` | colonne synthétique de l'unicité partielle (C-1-3) |

Contraintes croisées (table-level), **volontairement lâches** pour ne jamais devoir les élargir (C-1-4) :

- `chk_vat_returns_annual` : `(BINARY kind = BINARY 'annual') = (period = 0)` ;
- `chk_vat_returns_initial` : `BINARY kind <> BINARY 'initial' OR (supersedes_id IS NULL AND revision = 1)` ;
- `chk_vat_returns_filed` : `BINARY status = BINARY 'draft'` ⇒ `filed_at IS NULL AND filed_by IS NULL` ; sinon
  `filed_at IS NOT NULL AND filed_by IS NOT NULL` ;
- `chk_vat_returns_reopened` : `BINARY status <> BINARY 'reopened' OR (reopened_at IS NOT NULL AND reopened_by IS NOT
  NULL AND reopen_reason IS NOT NULL)`.

**Unicité « au plus une version déposée et non remplacée par période »** (et au plus un brouillon) :
`UNIQUE uq_vat_returns_slot (company_id, year, period, current_slot)` — patron de `active_uniq`,
`20260513000001_reconciliation_rules.sql:54,68` (UNIQUE sur colonne `VIRTUAL`, MariaDB ≥ 10.6, compose épinglé en
10.11) ; `NULL` (statut `superseded`) n'entre pas dans l'unicité. La clé ne porte **pas** `kind` (C-1-3) : `initial` et
`correction` sont deux versions du décompte d'une même période, `annual` se distingue par `period = 0`
(`chk_vat_returns_annual`). Index : `idx_vat_returns_company_status_start (company_id, status, period_start)` (lecture
« déposés couvrant une date », AC-8) ; la clé unique sert la lecture par société, année, période.

Pas de `CHECK supersedes_id <> id` (colonne `AUTO_INCREMENT` interdite, ERROR 1901) : la règle est du dépôt (AC-7).

**AC-3 — Table `vat_return_lines`.** Une ligne par **(ligne d'écriture comptée, chiffre, taux)** (C-1-1) :

| Colonne | Type | Contrainte / sens |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | clé primaire |
| `vat_return_id` | `BIGINT NOT NULL` | FK `vat_returns(id)` `ON DELETE RESTRICT` (C-1-9) |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` ; égale à celle du décompte (gardé par le dépôt, AC-7) |
| `journal_entry_id` | `BIGINT NOT NULL` | **sans** clé étrangère (C-1-2) |
| `journal_entry_line_id` | `BIGINT NOT NULL` | **sans** clé étrangère (nom partagé) |
| `entry_number` | `BIGINT NOT NULL` | numéro de l'écriture, par valeur — **colonne ajoutée** aux noms partagés (C-1-1) |
| `entry_date` | `DATE NOT NULL` | |
| `account_id` | `BIGINT NOT NULL` | sans clé étrangère (C-1-2) |
| `account_number` | `VARCHAR(32) NOT NULL` | par valeur (C-1-10) |
| `vat_code_id` | `BIGINT NOT NULL` | sans clé étrangère (C-1-2) |
| `vat_code` | `VARCHAR(32) NOT NULL` | par valeur |
| `rate_category` | `VARCHAR(32) NULL` | catégorie de taux du code, par valeur — **colonne ajoutée** (C-1-1 : pour `VAT_RATE_FROZEN`, 84-2) |
| `vat_role` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY vat_role IN (BINARY 'base', BINARY 'tax', BINARY 'base_deferred', BINARY 'tax_deferred'))` (les quatre valeurs de `chk_jel_vat_role`, principe 7) |
| `line_amount` | `DECIMAL(19,4) NOT NULL` | montant signé de la ligne, débit − crédit — **colonne ajoutée** (C-1-1) |
| `form_box` | `SMALLINT NULL` | chiffre du décompte suisse ; `NULL` = ligne comptée **sans contribution** ; `CHECK (form_box IS NULL OR form_box BETWEEN 100 AND 999)` (comme `chk_vat_codes_form_box`) |
| `rate` | `DECIMAL(5,2) NULL` | taux de la contribution (ventes imposables et acquisitions), sinon `NULL` |
| `amount` | `DECIMAL(19,4) NOT NULL` | somme des contributions **impôt** de la ligne à (chiffre, taux) |
| `base_amount` | `DECIMAL(19,4) NOT NULL` | somme des contributions **base** de la ligne à (chiffre, taux) |

`CHECK (form_box IS NOT NULL OR (rate IS NULL AND amount = 0 AND base_amount = 0))`. Index :
`idx_vat_return_lines_company_entry (company_id, journal_entry_id)` (écritures comptées, 84-2) et
`idx_vat_return_lines_company_category_date (company_id, rate_category, entry_date)` (taux figés, 84-2) ; la FK pose
l'index de `vat_return_id`.

**AC-4 — Table `vat_return_documents`.** Schéma posé ici (P8 : il ne bougera plus), écrit par 84-6a :

| Colonne | Type | Contrainte |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | clé primaire |
| `vat_return_id` | `BIGINT NOT NULL` | FK `vat_returns(id)` `ON DELETE RESTRICT` |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` |
| `kind` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY kind IN (BINARY 'xml_sent', BINARY 'portal_pdf', BINARY 'other'))` |
| `storage_path` | `VARCHAR(512) NOT NULL` | chemin relatif au dossier des documents (patron `imported_supplier_invoices.storage_path`) ; `CHECK (CHAR_LENGTH(TRIM(storage_path)) > 0)` |
| `original_filename` | `VARCHAR(255) NOT NULL` | `CHECK (CHAR_LENGTH(TRIM(original_filename)) > 0)` |
| `mime_type` | `VARCHAR(100) NOT NULL` | |
| `size_bytes` | `BIGINT NOT NULL` | `CHECK (size_bytes >= 0)` |
| `sha256` | `CHAR(64) NOT NULL` | `CHECK (BINARY sha256 REGEXP '^[0-9a-f]{64}$')` ; `UNIQUE (vat_return_id, sha256)` (C-1-11) |
| `uploaded_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` | |
| `uploaded_by` | `BIGINT NOT NULL` | FK `users(id)` `ON DELETE RESTRICT` |

**Aucune suppression** : ni fonction de dépôt, ni route (84-6a), et la FK `RESTRICT` empêche de supprimer un décompte
qui porte une pièce.

**Test SQL direct** (`crates/kesh-db/tests/vat_returns_schema.rs`, `#[sqlx::test(migrations = "./test-schema")]`, patron
`vat_settings_schema.rs`) : pour **chaque** contrainte des AC-2 à AC-4, une ligne qui la viole est refusée (valeur
d'énumération inconnue, casse comprise — `'Filed'` : `BINARY` —, année 999 et 10000, période 13 et −1, `period_end`
avant `period_start`, `annual` en période 3 et `initial` en période 0, `initial` à la révision 2 ou avec
`supersedes_id`, `filed` sans `filed_at`, `draft` avec `filed_at`, `reopened` sans motif, motif blanc, `xml_sha256` en
majuscules ou de 63 caractères, `rf_reference` avec un blanc ou en minuscules, JSON invalide, `vat_role` inconnu,
`form_box` 99 et 1000, ligne sans chiffre portant un montant, pièce de genre inconnu, `sha256` invalide, taille
négative, doublon `(vat_return_id, sha256)`) ; et l'**unicité partielle** : deux `filed` de la même période refusés ;
`filed` + `reopened` refusés ; `reopened` + `draft` admis ; deux `draft` refusés ; `filed` + `superseded` × 2 admis ; la
même période dans une **autre société** ou une **autre année** admise ; `annual` (période 0) et `initial` période 1 de
la même année admis ensemble ; deux pointeurs `supersedes_id` vers la même version refusés.

### B. Domaine pur (`kesh-core`)

**AC-5 — Module `crates/kesh-core/src/accounting/vat_returns.rs`** (tests dans `vat_returns_tests.rs`, patron
`vat_form.rs` / `vat_form_tests.rs`), déclaré dans `accounting/mod.rs` :

1. `VatReturnKind { Initial, Correction, Annual }` et `VatReturnStatus { Draft, Filed, Reopened, Superseded }`, avec
   `ALL`, `as_str`, `FromStr` (patron `VatPeriodicity`, `vat_settings.rs:46-80`) ; jetons identiques à ceux des `CHECK`
   (un test lit le texte de la migration et vérifie que chaque `as_str` de `ALL` y figure entre quotes, et réciproquement
   que les `CHECK` de `kind` et `status` ne portent pas d'autre valeur — garde d'alignement Rust ↔ SQL).
2. **Transitions** : `VatReturnStatus::peut_passer_a(self, vers) -> bool`, vrai pour **exactement** trois couples :
   `Draft → Filed`, `Filed → Reopened`, `Reopened → Superseded`. Test exhaustif des seize couples. La suppression n'est
   pas une transition : `est_supprimable(self) -> bool` vrai pour `Draft` seul.
3. **Règles de création d'un brouillon**, fonction pure `controler_creation(demande, existants) -> Result<i32, RefusDecompte>`
   qui rend la `revision` à poser : `demande` = genre, année, période, et, pour une correction, la version remplacée
   (`id`, statut, genre, année, période, révision) ; `existants` = statuts des versions de la même société, année et
   période. Refus (enum `RefusDecompte`, `as_str` stable) :

   | Cas | Refus | Code |
   |---|---|---|
   | un brouillon existe déjà pour la période | `BrouillonExistant` | `VAT_RETURN_DRAFT_EXISTS` (C-1-12, Q-1-2) |
   | `Initial` alors qu'une version a déjà été déposée (`filed`, `reopened` ou `superseded`) | `DejaDepose` | `VAT_RETURN_ALREADY_FILED` |
   | `Correction` sans version remplacée, ou version remplacée non `reopened` | `NonRouvert` | `VAT_RETURN_NOT_REOPENABLE` |
   | `Correction` dont la version remplacée est d'une autre année ou période, ou de genre `annual` | `PeriodeDifferente` | `VAT_RETURN_PERIOD_MISMATCH` |
   | `Annual` hors période 0, ou `Initial`/`Correction` en période 0 | `GenreIncompatible` | `VAT_RETURN_KIND_MISMATCH` |
   | `Annual` alors qu'une concordance de l'année a déjà été déposée | `DejaDepose` | `VAT_RETURN_ALREADY_FILED` |

   Révision rendue : 1 pour `Initial` et `Annual`, révision remplacée + 1 pour `Correction`. Une table de cas par refus
   et un cas admis par genre.
4. **Instantané** : `InstantaneDecompte` (persisté dans `vat_returns.figures`) et `LigneInstantanee` (persistée dans
   `vat_return_lines`), `Serialize + Deserialize`, **formats propres, découplés de la sérialisation d'API de
   `FormulaireTva`** (C-1-5) : clé `format` (entier, `1`), puis période (`year`, `number`, `periodicity`, bornes
   calendaires, bornes assujetties, `provisional`), `method`, `consideration`, `roundPayableTo5ct`, `figures`
   (chiffre → montant), `suppliesPerRate`, `acquisitions`, `totals` (`taxDue`, `inputTax`, `payable`, `payableRounded`,
   `acquisitionBase`, `acquisitionTax`), `warnings` (`code`, `lineId`, `category`, `date`, `box`, `expected`, `found`,
   `blocking`), `corrections`, `nonDeductible` — tous montants en **chaînes décimales** (feature `serde-str` de
   `rust_decimal`, `kesh-core/Cargo.toml:21`). La lecture d'un `format` inconnu est une erreur (jamais un défaut).
5. **Conversion aller** `instantane_du_formulaire(f: &FormulaireTva, codes: &HashMap<i64, CodeDuFormulaire>) ->
   Result<(InstantaneDecompte, Vec<LigneInstantanee>), ErreurInstantane>`, pure : elle **déstructure `FormulaireTva`
   sans `..`** (un champ ajouté par une story de l'Epic 83 casse la compilation : il faut le persister ou le déclarer
   écarté, C-1-5) ; chaque `LigneDuFormulaire` donne une `LigneInstantanee` par couple (chiffre, taux) de ses
   contributions, dans l'ordre (chiffre croissant, taux décroissant, `None` en dernier), `amount` = Σ des parts `Tax`,
   `base_amount` = Σ des parts `Base` ; une ligne sans contribution donne **une** ligne `form_box = None`, montants nuls ;
   `line_amount = debit − credit` ; `rate_category` lu de `codes[vat_code_id].lu.rate_category` (`None` si le code est
   absent de la table : la ligne est alors gardée, `vat_code` vide comme dans le formulaire). Erreur si un montant porte
   plus de quatre décimales ou sort de `DECIMAL(19,4)`, si un taux sort de `DECIMAL(5,2)` (jamais d'arrondi muet en
   base), ou si un code dépasse 32 caractères.
6. **Conversion retour** `formulaire_de_l_instantane(i: &InstantaneDecompte) -> FormulaireTva` (lignes vides) : la forme
   que lit `vers_vat_return` de 83-5b, pour que 84-3a écrive le XML **de l'instantané** sans recalcul et par un seul
   chemin (DRY).
7. **Tests de fidélité** (`vat_returns_tests.rs`, avec le générateur `vat_form_generateur`, feature `test-support`) :
   (a) aller-retour : `formulaire_de_l_instantane(instantane_du_formulaire(f).0) == f` lignes retirées, sur le
   générateur et sur trois cas écrits ; (b) JSON : sérialiser puis relire rend l'égalité, et un montant
   `0.0001`/`12345678901234.5678` survit sans perte ; (c) **reproductibilité** : pour chaque chiffre fixe (sans taux) du
   formulaire autre que les chiffres dérivés (289, 299, 500, 510), Σ(`amount` + `base_amount`) des lignes de ce chiffre
   et sans taux égale `figures[chiffre]` ; pour chaque (chiffre, taux), Σ `base_amount` et Σ `amount` égalent la ligne de
   `suppliesPerRate` ou la somme des lignes d'`acquisitions` de ce couple ; (d) une base portant **deux lignes de TVA** de
   taux différents dans le même groupe donne les bonnes lignes ; (e) une ligne sans contribution (base d'achat,
   `SANS_CONTRIBUTION_ADMISE`) donne sa ligne `form_box = None` ; (f) chaque erreur de l'item 5 provoquée.

### C. Persistance (`kesh-db`)

**AC-6 — Entités.** `crates/kesh-db/src/entities/vat_return.rs` (déclaré dans `entities/mod.rs`) :
`VatReturnRecord`, `VatReturnLineRecord`, `VatReturnDocumentRecord` (`sqlx::FromRow`, chaînes pour les énumérations,
accesseurs `kind()`, `status()`, `method()`, `periodicity()`, `consideration()`, `instantane()` qui rendent les types de
`kesh-core` ou `DbError::Invariant` sur une valeur inconnue — patron `VatYear::reglage()`,
`entities/vat_settings.rs`). Suffixe `Record` (C-1-7) : `kesh_vat::model::VatReturn` existe et 84-3a importe les deux.
`current_slot` n'est pas lu.

**AC-7 — Dépôt `crates/kesh-db/src/repositories/vat_returns.rs`** (déclaré dans `repositories/mod.rs`). Toutes les
fonctions exigent `company_id` ; une ligne d'une autre société est **indiscernable** d'une ligne absente
(`NotFound` / `None`). Refus de règle : `DbError::IllegalStateTransition(code)`, `code` = `RefusDecompte::as_str()` ou
`VAT_RETURN_IMMUTABLE` / `VAT_RETURN_ALREADY_FILED` / `VAT_RETURN_NOT_REOPENABLE` ; version périmée :
`OptimisticLockConflict`. Fonctions :

| Fonction | Contrat |
|---|---|
| `create_draft_in_tx(tx, company_id, user_id, kind, supersedes_id, &InstantaneDecompte, &[LigneInstantanee]) -> VatReturnRecord` | lit (verrouillées `FOR UPDATE`, par `id` croissant) les versions de la période et la version remplacée ; `controler_creation` (AC-5.3) ; version remplacée d'une autre société → `NotFound` ; insère la ligne (année, période, bornes, réglages et arrondi **tirés de l'instantané**, jamais d'un second argument) puis ses lignes, `company_id` de chaque ligne = celui du décompte ; une course sur l'unicité partielle rend `UniqueConstraintViolation` |
| `replace_draft_snapshot_in_tx(tx, company_id, id, expected_version, &InstantaneDecompte, &[LigneInstantanee])` | brouillon seulement (`VAT_RETURN_IMMUTABLE` sinon) ; même année et même période (sinon `VAT_RETURN_PERIOD_MISMATCH`) ; lignes supprimées puis réinsérées ; `version + 1` (pour un brouillon périmé, 84-3a) |
| `delete_draft_in_tx(tx, company_id, id, expected_version)` | brouillon seulement (`VAT_RETURN_IMMUTABLE` sinon) ; supprime ses lignes **puis** la ligne (FK `RESTRICT`, C-1-9) ; un brouillon portant une pièce est refusé par la FK (`ForeignKeyViolation`, 84-6a décide de l'en garder) |
| `lock_for_filing_in_tx(tx, company_id, id, expected_version) -> VatReturnRecord` | lit le brouillon sans verrou (pour connaître `supersedes_id`, immuable), puis verrouille `FOR UPDATE` **les lignes `vat_returns` concernées par `id` croissant** (la version remplacée, puis le brouillon), contrôle version et statut `draft` (`VAT_RETURN_ALREADY_FILED` sinon), puis verrouille `FOR UPDATE` **les écritures comptées** (`journal_entries`, `id` croissant, celles de `vat_return_lines`). Ordre documenté au doc-comment (C-1-13) |
| `mark_filed_in_tx(tx, company_id, id, user_id, xml_sha256: Option<&str>)` | à appeler après `lock_for_filing_in_tx` ; transition `Draft → Filed` par `peut_passer_a` ; si `supersedes_id` : la version remplacée passe **d'abord** `Reopened → Superseded` (même société, année, période ; sinon `IllegalStateTransition`), **puis** le brouillon `Filed` (l'ordre tient l'unicité partielle) ; `filed_at` = horodatage passé par l'appelant ou `CURRENT_TIMESTAMP(3)` (C-1-14), `filed_by`, `xml_sha256`, `version + 1` |
| `mark_reopened_in_tx(tx, company_id, id, expected_version, user_id, reason)` | `Filed → Reopened` seulement (`VAT_RETURN_NOT_REOPENABLE` sinon) ; motif non blanc (sinon `IllegalStateTransition("VAT_RETURN_REOPEN_REASON_REQUIRED")`) ; `reopened_at`, `reopened_by`, `reopen_reason`, `version + 1` (pour 84-4a ; le rôle Administrateur est de la route) |
| `find_by_id(acq, company_id, id) -> Option<VatReturnRecord>` | |
| `list_by_year(acq, company_id, year) -> Vec<VatReturnRecord>` | triée par `period`, puis `revision`, puis `id` |
| `find_current_for_period(acq, company_id, year, period) -> Option<VatReturnRecord>` | la version `filed` ou `reopened` (au plus une, AC-2) |
| `list_lines(acq, company_id, vat_return_id) -> Vec<VatReturnLineRecord>` | triée par `entry_date`, `entry_number`, `journal_entry_line_id`, `form_box` (`NULL` en dernier), `rate` décroissant ; `None`/vide pour un décompte d'une autre société |
| `filed_returns_covering_in_tx(tx, company_id, dates: &[NaiveDate]) -> Vec<DepotCouvrant>` | **lecture verrouillante** (`LOCK IN SHARE MODE`) des décomptes `filed` dont `[period_start, period_end]` contient l'une des dates ; `DepotCouvrant { id, kind, year, period, period_start, period_end }` (pour 84-2 : `VAT_PERIOD_FILED`, faits `vat_returns_filed`) |
| `filed_returns_counting_entries_in_tx(tx, company_id, entry_ids: &[i64]) -> BTreeMap<i64, Vec<DepotCouvrant>>` | lecture verrouillante : pour chaque écriture, les décomptes `filed` dont une ligne la compte (pour 84-2 : `VAT_RETURN_FROZEN`, quelle que soit la date) |
| `filed_lines_exist_for_category_in_tx(tx, company_id, rate_category, from, to: Option<NaiveDate>) -> bool` | lecture verrouillante : une ligne d'un décompte `filed` de cette catégorie datée dans `[from, to]` (`to = None` : sans borne) (pour 84-2 : `VAT_RATE_FROZEN`) |
| `list_all_by_company`, `list_all_lines_by_company`, `list_all_documents_by_company` (pool) | lectures de l'export de souveraineté (AC-10), triées par `id` |

Le module porte un doc-comment de tête (multi-société, verrous, « un décompte déposé ne se réécrit jamais : aucune
fonction n'écrit une ligne `filed`, `reopened` ou `superseded` hors des trois transitions »). Les lectures `_in_tx`
prennent `&mut Transaction` ; les autres sont génériques en `Acquire` (patron `vat_settings::status_at`).

**AC-8 — Lectures de 84-2, sémantique arrêtée.** Seul le statut `filed` gèle (un `reopened` est dégelé, un `superseded`
est remplacé par une version `filed` de la même période, qui gèle à sa place) ; les trois lectures ne filtrent **pas**
le genre (`annual` compris) : 84-2 décide (Dépendances). Elles sont verrouillantes pour voir le dernier état commité
après le verrou de l'écriture (REPEATABLE READ : une lecture consistante antérieure de la transaction cacherait un dépôt
concurrent).

**AC-9 — Sauvegarde et import d'installation.**

1. `crates/kesh-db/src/backup.rs`, `TABLES_TO_TRUNCATE` : `vat_return_documents`, `vat_return_lines`, `vat_returns`, dans
   cet ordre, **après** `supplier_invoices` et **avant** `journal_entry_lines` (les trois sont enfants de `vat_returns` /
   `companies` / `users`, et `vat_returns` référence `journal_entries`), chacune avec son commentaire (patron des
   lignes voisines). `backup_inventory_matches_schema` et `reset_partition_is_guarded_by_the_schema` restent verts (les
   trois tables sont vidées à la remise à zéro : données de la société).
2. `ABSENCES_ADMISES_EPIC_37` : trois entrées `Absence::Table(...)`, `migration: 20261211000001`, avec le commentaire
   « Story 84-1 — une sauvegarde antérieure se réimporte sans décompte déposé ». Effets : l'import d'une sauvegarde
   antérieure est admis (tables vides) ; `post_restore::creates_application_table` ignore ces tables, si bien que la
   fenêtre de rejeu ne recule pas (`registry_entries_are_within_import_window` vert).
3. La colonne générée `current_slot` est exclue de l'export et de l'import par `non_generated_columns`
   (`backup.rs:361-369`) : rien à écrire, mais un test le vérifie (aller-retour ci-dessous).
4. Tests, `crates/kesh-api/tests/admin_full_import_e2e.rs` (patron `full_import_of_a_backup_without_vat_settings_leaves_them_empty`,
   l. 6627) : (a) `full_import_round_trip_keeps_the_vat_returns` — une société porte une version `superseded`
   (rouverte, motif), sa correction `filed` avec `xml_sha256`, un brouillon d'une autre période, une concordance `annual`
   `filed`, leurs lignes (dont une sans chiffre) et une pièce ; export, import, contenu **identique** colonne par colonne
   (`column_snapshot`, patron `admin_backup_e2e.rs:245-265`, `current_slot` hors liste) ; (b)
   `full_import_of_a_backup_without_vat_returns_leaves_them_empty` — les trois tables retirées du manifeste et des
   données, la base en portant avant : `200`, trois tables vides.
5. Comptes et listes à relever (recomptés, jamais additionnés de confiance) : `admin_full_export_e2e.rs:280`
   (`49` fichiers `data/*.ndjson` → **52**, message complété) ; `onboarding_audit_e2e.rs:2112`
   (`EMPTY_BEFORE_RESET` : + les trois tables) ; `migrations_fresh_install.rs:40-63` (+ les trois) ;
   `crates/kesh-api/src/pre_upgrade_backup/tests.rs:56-64` (`TABLES_EN_ATTENTE` : + les trois, créées après la base
   partielle, commentaire complété).
6. **P7** : DDL seul ; `every_data_backfill_migration_is_triaged` ne la relève pas (aucune entrée au registre ni aux
   exemptions) — vérifié par l'exécution du test, déclaré au Change Log avec son résultat.

**AC-10 — Export de souveraineté.** Les trois tables sont **exportées** (C-1-15, patron des réglages TVA de la tva1-3) :
`crates/kesh-api/src/exports/global.rs` (liste des tables exportées, commentaire « Story 84-1 ») et
`exports/csv_tables.rs` : `serialize_vat_returns_csv`, `serialize_vat_return_lines_csv`,
`serialize_vat_return_documents_csv` (patron `serialize_vat_years_csv`, l. 1137 : BOM, en-tête, `fmt_dt`, `fmt_opt_*`,
montants à quatre décimales ; `figures` écrit tel quel, en texte JSON ; `current_slot` absent) ; fichiers
`vat_returns.csv`, `vat_return_lines.csv`, `vat_return_documents.csv`. Le test de garde de la partition (tables
exportées ∪ `TABLES_HORS_EXPORT` = inventaire) reste vert sans toucher `TABLES_HORS_EXPORT` (les « quatorze » du
commentaire et du manuel administrateur, `sauvegarde-et-restauration.tex:143`, ne bougent pas). Tests :
`exports_global_e2e.rs:1114-1120` (liste des fichiers d'une société sans décompte : + les trois, `0` ligne) et un test
peuplé (un décompte `filed`, deux lignes dont une sans chiffre, une pièce : en-têtes exacts, valeurs, une ligne d'une
**autre société** absente), plus un test d'en-tête vide par sérialiseur (patron `csv_tables.rs:3233`).

**AC-11 — Point d'accroche des années déposées.** `vat_settings::year_has_filed_period`
(`crates/kesh-db/src/repositories/vat_settings.rs:147-170`) est branché : `true` si la société porte, pour cette année,
un décompte **déjà déposé** — `filed_at IS NOT NULL` (statuts `filed`, `reopened`, `superseded` ; `annual` compris :
TVA-0002 interdit de changer de méthode dans une année qui a un dépôt, rouvert ou non, C-1-16) —, par une lecture
**verrouillante** (`LOCK IN SHARE MODE`) qui attend un dépôt concurrent. Le marqueur `ACCROCHE-TVA-4` est retiré du
doc-comment. Si le corps qui appelle `acquire().await` rend le futur d'un handler non `Send` (C-3-31 de l'Epic 81), la
forme sur connexion `year_has_filed_period_on(&mut MySqlConnection, …)` est ajoutée (patron `status_at` / `status_at_on`)
et les trois appels de `crates/kesh-api/src/routes/vat_settings.rs` (l. 536, 864, 945) y passent. La garde
`l_accroche_des_depots_est_branchee_quand_vat_returns_existe` (`tests/vat_settings_repository.rs:302`) reste et passe
verte. Tests : `vat_settings_repository.rs` — un brouillon seul → `false` ; `filed` → `true` ; `reopened` → `true` ;
autre année ou autre société → `false` ; l'appel en transaction attend un dépôt concurrent non commité puis rend `true`
(deux connexions, `test_fixtures::attendre_une_requete_en_cours`) ; `crates/kesh-api/tests/vat_settings_e2e.rs` — un
décompte `filed` posé par le dépôt, puis le `PUT` qui change la méthode de l'année → `409 VAT_YEAR_FILED`, et le `PUT`
qui ne touche que `roundPayableTo5ct` → `200` (le refus existait, il devient atteignable).

**AC-12 — Tests d'intégration du dépôt** (`crates/kesh-db/tests/vat_returns_repository.rs`, squash) :

1. **Instantané fidèle, de bout en bout** : une société assujettie (réglage `effective`, `quarterly`, `agreed`), codes
   installés (`install_swiss_set_in_tx`), une vente dont la base porte **deux lignes de TVA** de taux différents, un
   achat, une ligne de base d'achat (sans contribution), une ligne d'un code **non `CH`** (juridiction étrangère) et une
   ligne d'une **autre société** ; l'entrée du formulaire est lue par `vat_form::lignes_codees_suisses`,
   `codes_des_lignes`, `taux_des_lignes`, `historique_des_taux` (patron `formulaire_tva.rs:120-140`), calculée par
   `calculer_formulaire`, convertie, puis `create_draft_in_tx` ; `list_lines` rend exactement les lignes attendues
   (valeurs, ordre), **aucune** du code étranger ni de l'autre société ; `find_by_id(...).instantane()` relu égale
   l'instantané écrit ; les montants relus égalent les montants écrits au centime de centime.
2. **Transitions refusées** : déposer un `filed`, un `reopened`, un `superseded` ; rouvrir un `draft`, un `reopened`, un
   `superseded` ; supprimer ou remplacer l'instantané d'un `filed` ; créer un `initial` sur une période déposée ; une
   `correction` d'une version non rouverte, d'une autre période, d'une **autre société** (`NotFound`) ; un second
   brouillon de la période ; une version périmée sur chaque mutation (`OptimisticLockConflict`).
3. **Chaîne complète** : `initial` déposé → rouvert → `correction` (révision 2) → déposée : l'ancienne est `superseded`,
   la nouvelle `filed`, `find_current_for_period` rend la nouvelle, les lignes de l'ancienne sont **intactes**.
4. **Multi-société** : chaque lecture et chaque mutation appelée avec la société B sur un décompte de A rend
   `None`/`NotFound` et ne change rien.
5. **Lectures de 84-2** : `filed_returns_covering_in_tx` (bornes incluses, `reopened` et `draft` ignorés),
   `filed_returns_counting_entries_in_tx` (écriture datée **hors** de la période mais comptée : rendue),
   `filed_lines_exist_for_category_in_tx` (dans, hors, borne ouverte).
6. **Verrous** : pendant qu'une transaction tient `lock_for_filing_in_tx`, une lecture verrouillante d'une écriture
   comptée attend (`test_fixtures::sonde_verrou_nowait`).

**AC-13 — Gardes de migration** (recomptées depuis la source, jamais additionnées) :

1. squash régénéré par `scripts/regen-test-schema.sh` (jamais édité à la main ; bruit du client de dump écarté, patron
   47-1) ; `test_schema_guard.rs` vert ;
2. `docs/migrations-idempotence-audit.md` : ligne `20261211000001_vat_returns.sql` au tableau (verdict
   `tracked-by-sqlx`, trois `CREATE TABLE` sans `IF NOT EXISTS`, re-exécution en 1050 ; DDL seul ⇒ ni registre ni
   exemption ; absences admises ; non breaking ; SQL qui la défait en tête ; Story 84-1), en-tête
   `## Table d'audit (107 migrations)`, ligne `Total` (107, « + 1 Story 84-1 »), compteurs de partition recomptés
   (`ls crates/kesh-db/migrations/*.sql | wc -l` = `grep -c '^| \`20' docs/migrations-idempotence-audit.md` = 107) ;
3. `crates/kesh-db/migrations.sha384` : une ligne **ajoutée** (`sha384sum` du fichier final ; elle suit le fichier tant
   que 84-1 n'est pas fusionnée, plus jamais après) ;
4. **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relancé, chaque site inspecté et listé au
   Change Log ; `migrations_upgrade_path.rs:154-158` : `assert_eq!(total, 107)`, `N` incrémenté du même pas (frontière
   **34** inchangée), ligne d'historique « Story 84-1 : … → …, frontière inchangée (107 − … = 34) », message
   d'assertion complété ; les sites `migrations_before(<version>)` des backfills résolvent par version (insensibles).

### D. Documentation

**AC-14** — `docs/manual/fr/chapitres/utilisateur/exports-de-souverainete.tex` (liste « Paramètres et traçabilité »,
l. 49-54) : les trois fichiers, « les décomptes de TVA, leurs lignes comptées et leurs pièces » (`.tex` seul, aucun PDF).
Aucune autre page du manuel ne change ici (rien de visible ; la phrase de compatibilité des sauvegardes du manuel
administrateur, l. 799, s'écrit à la release : Notes de version). `docs/api-external.md` : **aucun changement** (aucune
route ; la phrase de `VAT_YEAR_FILED`, l. 2607, « les dépôts n'existent pas encore », reste vraie jusqu'à 84-3a, qui
la corrige). i18n : aucune clé. Audit : aucun geste. RBAC : aucune route. Captures : aucun contrôle visible.

## Tasks / Subtasks

- [ ] T0 — Étape 0 : recontrôler l'horodatage (AC-1) ; jouer la migration sur `kesh_84_1_t0` (dev4) ; écarts au Change Log (AC-1 bis).
- [ ] T1 — Tests d'abord : `vat_returns_schema.rs` (AC-2 à AC-4), `vat_returns_tests.rs` (AC-5), `vat_returns_repository.rs` (AC-12), tests de l'AC-11 ; constater qu'ils rougissent (compilation ou assertion) sans le code.
- [ ] T2 — Migration (AC-1 à AC-4), squash, `sha384`, audit, `migrations_upgrade_path` (AC-13).
- [ ] T3 — `kesh-core` : `vat_returns.rs` (AC-5).
- [ ] T4 — `kesh-db` : entités (AC-6), dépôt (AC-7, AC-8), `year_has_filed_period` (AC-11).
- [ ] T5 — Sauvegarde (AC-9) et export (AC-10), avec leurs tests et comptes.
- [ ] T6 — Manuel (AC-14).
- [ ] T7 — Mutations (§ Mutations prescrites), gates (§ Tests prescrits), Change Log et Dev Agent Record.

## Dev Notes

### État du code lu (2026-12-07, tête `3d8c680f0` de `epic/tva-4-depots`)

- Dernière migration : `20261210000001_account_freezes.sql` (forme d'en-tête à suivre). 106 migrations ; audit à 106
  (`docs/migrations-idempotence-audit.md:17,132`) ; `migrations_upgrade_path.rs:154-158` asserte 106.
- `vat_years` (`20261203000003_vat_settings.sql`) : écriture des `CHECK` d'énumération `BINARY … IN (BINARY …)`,
  `version INT NOT NULL DEFAULT 0`, `DATETIME(3)` — modèle direct.
- Unicité partielle sur colonne `VIRTUAL` : `20260513000001_reconciliation_rules.sql:21-28,54,68`.
- `FormulaireTva` : `crates/kesh-core/src/accounting/vat_form.rs:808-834` (champs `period`, `method`,
  `consideration`, `round_payable_to_5ct`, `figures`, `supplies_per_rate`, `acquisitions`, `totals`, `lines`, `warnings`,
  `corrections`, `non_deductible`) ; `LigneDuFormulaire` l. 782-805 (avec `contributions`) ; `Contribution` l. 521-530
  (`chiffre`, `rate`, `part`, `amount`) ; `calculer_formulaire` l. 949 : une ligne d'un code étranger est **écartée**
  (l. 986-992), une ligne hors inscription ou sans code garde une `LigneDuFormulaire` sans contribution (l. 977-1001),
  rôles différés jamais comptés (l. 973). Ces types ne dérivent que `Serialize` : d'où les formats persistés propres
  (C-1-5), sans toucher `vat_form.rs` (fichier encore travaillé par l'Epic 83 : moins de conflits).
- Lecture du formulaire : `crates/kesh-db/src/repositories/vat_form.rs:59,171,197,231` (filtre `CH` à la lecture,
  `JURIDICTION_DU_FORMULAIRE` l. 50) ; assemblage `crates/kesh-api/src/services/formulaire_tva.rs:112-144`.
- Gels : `crates/kesh-core/src/accounting/freezes.rs:186-193` (`Gel::VatReturnFiled`, inerte), l. 461-473
  (`GelFacts.vat_returns_filed: Vec<(NaiveDate, NaiveDate)>`), l. 503-509 ; points d'accroche
  `crates/kesh-db/src/repositories/project_reassignment.rs:412,534` et `journal_entries.rs:1913-1941,2190` — **pour
  84-2**, non touchés ici.
- Ordre des verrous du `PUT` d'une écriture : `journal_entries.rs:2446-2459` (« écriture → [sentinelle] → exercice →
  … ») ; cycles hérités rejoués par `retry::retry_on_deadlock` (l. 2485-2490).
- Sauvegarde : `backup.rs:46-139` (`TABLES_TO_TRUNCATE`), l. 162-300 (`ABSENCES_ADMISES_EPIC_37`, entrées tva1-1a et
  tva1-3 l. 240-262), l. 361-399 (colonnes générées exclues), l. 1275 et 1379 (gardes). `post_restore.rs:942-1060`
  (fenêtre, `creates_application_table`, triage).
- Point d'accroche des années : `vat_settings.rs:147-170` et sa garde `tests/vat_settings_repository.rs:297-330` ;
  appelants `routes/vat_settings.rs:536,864,945`.
- Export : `exports/global.rs:140-171` (liste), l. 172-200 (`TABLES_HORS_EXPORT`, 14) ; `exports/csv_tables.rs:1085-1173`.
- Erreurs : `DbError::{NotFound, OptimisticLockConflict, UniqueConstraintViolation, ForeignKeyViolation,
  CheckConstraintViolation, IllegalStateTransition(String)}` (`errors.rs:1559-1593`) ; aucun variant neuf.
- Aides de test : `test_fixtures::{seed_accounting_company, attendre_une_requete_en_cours, sonde_verrou_nowait}`
  (`test_fixtures.rs:104,663,730`) ; générateur `vat_form_generateur` (feature `test-support`, `kesh-core/Cargo.toml:36`).

### Ordre des verrous (C-1-13)

Dépôt (84-3a) : `vat_returns` (version remplacée puis brouillon, `id` croissant, `FOR UPDATE`) → écritures comptées
(`journal_entries`, `id` croissant, `FOR UPDATE`) → (84-3a recalcule le formulaire et compare, `VAT_RETURN_STALE`) →
`mark_filed_in_tx`. Garde d'écriture (84-2) : écriture (`FOR UPDATE`) → … → `vat_returns`/`vat_return_lines` en
partagé. Le cycle « dépôt tient `vat_returns`, attend l'écriture ; `PUT` tient l'écriture, attend `vat_returns` » est
détecté par InnoDB (1213) et **rejoué** (`retry_on_deadlock`), comme les cycles hérités du `PUT` ; 84-3a enveloppe le
dépôt de cette reprise. Pourquoi `vat_returns` d'abord : une création de ligne codée datée de la période qui commit
**avant** le verrou est vue par le recalcul de 84-3a ; une création **après** lit `vat_returns` en partagé (84-2),
attend le dépôt, puis voit `filed` et refuse (`VAT_PERIOD_FILED`). Aucun trou entre le recalcul et le dépôt.

### Ce qui doit être préservé

Le formulaire et ses routes (83-1b, 83-3a) ne changent pas ; `vat_form.rs` n'est pas modifié ; la sauvegarde d'une base
sans décompte est identique à avant, au manifeste près (trois tables vides) ; une sauvegarde antérieure s'importe ; la
remise à zéro vide les trois tables ; `VAT_YEAR_FILED` ne se produit que si un décompte a été déposé.

### Sites non résolus (inventaire clos des points d'accroche « dépôts »)

`grep -rn "TVA-4\|ACCROCHE-TVA\|vat_returns_filed" crates/ frontend/src` (2026-12-07) rend :

| Site | Résolu par |
|---|---|
| `kesh-db/src/repositories/vat_settings.rs:148-170` (+ garde `tests/vat_settings_repository.rs:297-330`) | **84-1** (AC-11) |
| `kesh-db/src/repositories/project_reassignment.rs:412,534` | 84-2 |
| `kesh-db/src/repositories/journal_entries.rs:1913-1941,2190,4115` | 84-2 |
| `kesh-core/src/accounting/freezes.rs:28,47-48,186-193,404-405,471-472` | 84-2 (C-2-11 de l'Epic 88) |
| `frontend/src/lib/features/journal-entries/journal-entries.types.ts:261` | 84-2 / 84-3b |
| `docs/api-external.md:2607` (« les dépôts n'existent pas encore ») | 84-3a |

Le développement relance ce grep à la fin et vérifie que seule la première ligne a disparu.

### Tests prescrits et gates

Tests d'abord (T1). Fichiers neufs : `crates/kesh-db/tests/vat_returns_schema.rs`,
`crates/kesh-db/tests/vat_returns_repository.rs`, `crates/kesh-core/src/accounting/vat_returns_tests.rs` ; complétés :
`vat_settings_repository.rs`, `vat_settings_e2e.rs`, `admin_full_import_e2e.rs`, `admin_full_export_e2e.rs`,
`exports_global_e2e.rs`, `csv_tables.rs` (tests), `onboarding_audit_e2e.rs`, `migrations_fresh_install.rs`,
`migrations_upgrade_path.rs`, `pre_upgrade_backup/tests.rs`. **Gates** (`consignes-communes.md`) : la story touche
`crates/kesh-db/` ⇒ **nextest complète** à chaque commit de code (place 2, `nextest.sh 1 …`), clippy et fmt du
workspace ; gate frontend (`front.sh 1 final`) au dernier commit de code (rien n'y change, mais la règle de l'epic le
demande) ; aucun E2E à jouer (aucune spec touchée — le déclarer). Ne déclarer que ce qui a tourné, chiffres compris.

### Mutations prescrites (règles critiques, chacune tuée par un test nommé au Dev Agent Record)

1. `peut_passer_a` admet `Filed → Draft` → tué par le test exhaustif des transitions (AC-5.2) et par l'AC-12.2.
2. `mark_filed_in_tx` passe le brouillon `Filed` **avant** de remplacer l'ancienne → l'unicité partielle rougit
   (AC-12.3).
3. Conversion aller : `amount` et `base_amount` permutés → tué par la reproductibilité (AC-5.7 c).
4. Conversion aller : une ligne sans contribution omise → tué par AC-5.7 e et AC-12.1.
5. `year_has_filed_period` filtre `status = 'filed'` au lieu de `filed_at IS NOT NULL` → tué par le cas `reopened`
   (AC-11).
6. `filed_returns_covering_in_tx` sans `LOCK IN SHARE MODE` → tué par le test de lecture concurrente (même patron que
   AC-11, sur cette lecture).
7. `create_draft_in_tx` sans le filtre `company_id` sur la version remplacée → tué par AC-12.2 (autre société).
8. Migration : `current_slot` traite `reopened` comme `NULL` → tué par `filed` + `reopened` refusés (AC-2).

### Notes de version (à assembler à la release)

- ⚠️ **Migration** `20261211000001_vat_returns` : trois tables neuves (décomptes de TVA, lignes comptées, pièces), DDL
  seul, non breaking, `kesh_version_min_required` inchangé ; comme toute migration, la version précédente refuse de
  démarrer sur une base qui la porte : **sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des
  documents). Retour : la sauvegarde, ou le SQL en tête de la migration.
- Sauvegarde : une sauvegarde antérieure se réimporte (aucun décompte déposé) ; une version antérieure refuse une
  sauvegarde qui porte ces tables (`INVALID_BACKUP_STRUCTURE`). Phrase à porter au manuel administrateur
  (`sauvegarde-et-restauration.tex`, paragraphe *Compatibilité*, l. 799) avec le numéro de la release : « La X.Y.0
  ajoute trois tables, celles des décomptes de TVA déposés ; une sauvegarde antérieure s'y réimporte, sans décompte ;
  l'inverse est refusé. »
- Export de souveraineté : trois fichiers neufs, `vat_returns.csv`, `vat_return_lines.csv`, `vat_return_documents.csv`.
- Le refus `409 VAT_YEAR_FILED` (Epic 81) devient atteignable dès qu'un décompte est déposé (84-3a).

## Dépendances (ce que la fiche attend, à recontrôler à la validation)

| De | Attendu exactement |
|---|---|
| 83-1a (sur la branche) | `FormulaireTva` et sous-types aux lignes citées ; `CodeDuFormulaire.lu.rate_category` ; `calculer_formulaire` ; générateur `vat_form_generateur` sous `test-support`. **Toute story de l'Epic 83 encore à fusionner (83-2b à 83-6) qui ajoute un champ à `FormulaireTva`** casse la compilation de la conversion (déstructuration sans `..`) : à la reprise de l'Epic 83, le champ se persiste dans `InstantaneDecompte` (`format` inchangé tant qu'aucun décompte n'est publié) ou se déclare écarté, ligne citée. |
| 83-1b (sur la branche) | `vat_form::{lignes_codees_suisses, codes_des_lignes, taux_des_lignes, historique_des_taux}` (filtre `CH`) ; assemblage de `formulaire_tva_et_entree_sur`. 84-3a appelle `instantane_du_formulaire(&formulaire, &entree.codes)`. |
| 83-5b (pas encore sur la branche) | `vers_vat_return(&FormulaireTva, &Entete)` lit `figures`, `suppliesPerRate`, `acquisitions`, `totals`, `consideration`, `period`, `roundPayableTo5ct`, `warnings` — tous portés par `InstantaneDecompte` et rendus par `formulaire_de_l_instantane` ; si 83-5b lit un autre champ, l'instantané le porte (même règle). |
| 84-2 | Lit les trois lectures de l'AC-7 (sémantique de l'AC-8 : `filed` seul, genre non filtré — à elle de dire si une concordance `annual` gèle) ; remplit `GelFacts.vat_returns_filed` aux deux points d'accroche ; aligne `Gel::VatReturnFiled` / `VAT_RETURN_FILED` sur `VAT_RETURN_FROZEN` / `VAT_PERIOD_FILED` (C-2-11 de l'Epic 88) ; lit `vat_returns` **après** le verrou de l'écriture, en partagé ; tient compte des bases partielles des tests (`kesh-db/tests/common/mod.rs`) si la garde d'écriture y lit `vat_returns` (tables absentes des bases montées avant `20261211000001`). |
| 84-3a | Appelle `create_draft_in_tx` (kind `initial`), `replace_draft_snapshot_in_tx` (brouillon périmé), `delete_draft_in_tx`, puis pour « J'ai déposé » : `lock_for_filing_in_tx` → recalcul et comparaison (`VAT_RETURN_STALE`) → XML de l'instantané (`formulaire_de_l_instantane` + `vers_vat_return`) → `mark_filed_in_tx` avec `xml_sha256`, le tout sous `retry_on_deadlock` ; mappe les codes de `IllegalStateTransition` en `409` (dont `VAT_RETURN_DRAFT_EXISTS` neuf, ou rend le brouillon existant : Q-1-2) ; trace `vat_return.created`, `vat_return.draft_deleted`, `vat_return.filed` ; corrige `api-external.md:2607`. |
| 84-4a | `mark_reopened_in_tx` (Administrateur, motif ; refus `VAT_RETURN_NOT_REOPENABLE`), `create_draft_in_tx` (kind `correction`, `supersedes_id`, révision rendue) ; delta par chiffre lu dans `InstantaneDecompte.figures` des deux versions. |
| 84-5 | Construit un `InstantaneDecompte` de période `0` (genre `annual`) et ses lignes, et l'écrit par `create_draft_in_tx` ; `period_start`/`period_end` = bornes qu'elle choisit (année civile ou exercice : à elle de trancher) ; une seule concordance déposée par année (unicité et `controler_creation`). |
| 84-6a | Écrit `vat_return_documents` (schéma de l'AC-4, figé), son entité est `VatReturnDocumentRecord` ; `rf_reference` (format du `CHECK`, chiffre de contrôle en code) et `amount_due` (confirmé ; `NULL` avant) ; inscrit `storage_path` aux fichiers du `.keshbackup` ; décide si une pièce peut être ajoutée à un brouillon (la FK interdit alors sa suppression). |

## Choix autonomes et questions produit

- **C-1-1** — `vat_return_lines` : une ligne par (ligne d'écriture comptée, chiffre, taux), `amount` = part impôt,
  `base_amount` = part base, et une ligne `form_box NULL` pour une ligne comptée sans contribution ; trois colonnes
  **ajoutées** aux noms partagés : `entry_number` (affichage d'une version passée, par valeur), `line_amount` (montant de
  la ligne, par valeur, utile au brouillon périmé et à l'historique) et `rate_category` (taux figés de 84-2 sans
  dépendre du code courant). Motif : sans cela l'instantané perd les lignes sans contribution (qui sont pourtant
  comptées et gelées) et ne reproduit pas chaque chiffre (art. 70 al. 1). Alternatives : une ligne par contribution
  avec une colonne `part` (plus de lignes, même information) ; une ligne par ligne d'écriture (perd la ventilation par
  chiffre). Réversible : avant la fusion de 84-1 seulement (P8).
- **C-1-2** — Aucune clé étrangère vers `journal_entries`, `journal_entry_lines`, `accounts`, `vat_codes` depuis les
  lignes : instantané par valeur ; une écriture supprimée après une réouverture ne doit ni être bloquée par une version
  `superseded` ni l'emporter. Alternative : FK `RESTRICT` sur `journal_entry_id` (bloquerait la correction).
- **C-1-3** — Invariant d'unicité par colonne générée `current_slot` (`filed`/`reopened` → `current`, `draft` →
  `draft`) et clé `(company_id, year, period, current_slot)`, sans `kind` ; garde en base plutôt que sous verrou (MariaDB
  le permet, précédent `active_uniq`). Alternative : garde du dépôt sous la sentinelle (course possible si un chemin
  l'oublie).
- **C-1-4** — `CHECK` croisés lâches (pas de `filed ⇒ reopen_* NULL`, pas de `correction ⇒ supersedes_id NOT NULL`) :
  un rectificatif d'une période déposée avant Kesh, ou l'annulation d'une réouverture, resteront possibles sans élargir
  une contrainte (ce serait breaking).
- **C-1-5** — Formats persistés propres (`InstantaneDecompte`, `LigneInstantanee`, clé `format`), découplés de la
  sérialisation d'API de `FormulaireTva` : une donnée gardée dix ans ne doit pas changer avec l'API ; conversion retour
  vers `FormulaireTva` pour un seul chemin XML. Alternative : dériver `Deserialize` sur les types de 83-1a (couple le
  stockage à l'API, et touche un fichier encore travaillé par l'Epic 83).
- **C-1-6** — `period_start`/`period_end` = bornes calendaires (les bornes assujetties restent dans le JSON) : le gel
  couvre toute la période.
- **C-1-7** — Entités suffixées `Record` (`VatReturnRecord`…) : `kesh_vat::model::VatReturn` existe déjà.
- **C-1-8** — `amount_due` reste `NULL` jusqu'à la confirmation (84-6a) ; le solde calculé vit dans `figures.totals`.
- **C-1-9** — FK `RESTRICT` (et non `CASCADE`) des lignes vers `vat_returns` ; `delete_draft_in_tx` supprime les lignes
  explicitement : aucune suppression en cascade d'un décompte, même par un `DELETE` manuel.
- **C-1-10** — `account_number` et `vat_code` en `VARCHAR(32)` (au lieu de 10 et 16) : une largeur future des tables
  sources ne tronquera pas l'instantané.
- **C-1-11** — `UNIQUE (vat_return_id, sha256)` sur les pièces : la même pièce deux fois au même décompte est un
  doublon ; la même pièce à deux décomptes reste possible.
- **C-1-12** — Code neuf `VAT_RETURN_DRAFT_EXISTS` (et `VAT_RETURN_PERIOD_MISMATCH`, `VAT_RETURN_KIND_MISMATCH`,
  `VAT_RETURN_REOPEN_REASON_REQUIRED`) pour les refus du dépôt hors des noms partagés ; leur exposition HTTP est de
  84-3a / 84-4a.
- **C-1-13** — Ordre des verrous du dépôt : `vat_returns` puis écritures comptées (§ Ordre des verrous), cycle avec le
  `PUT` rejoué par `retry_on_deadlock`.
- **C-1-14** — `mark_filed_in_tx` accepte l'horodatage de l'appelant (horloge injectable de l'API), sinon
  `CURRENT_TIMESTAMP(3)`.
- **C-1-15** — Les trois tables sont **exportées** en CSV (souveraineté, conservation), comme les réglages TVA de la
  tva1-3 ; les fichiers des pièces restent dans la seule sauvegarde.
- **C-1-16** — Année « déposée » pour `VAT_YEAR_FILED` : un décompte ayant `filed_at` (déposé, rouvert ou remplacé,
  concordance comprise).
- **Q-1-1** — Faut-il exporter l'historique des dépôts dans l'export de souveraineté ? Suivi : oui (C-1-15).
- **Q-1-2** — Un second « Préparer le dépôt » sur une période qui a déjà un brouillon : refus `409
  VAT_RETURN_DRAFT_EXISTS` ou retour du brouillon existant ? Suivi : la base refuse un second brouillon ; 84-3a choisit
  la réponse (proposition : rendre le brouillon existant, l'utilisateur le rafraîchit).
- **Q-1-3** — Une concordance annuelle déposée gèle-t-elle les écritures qu'elle compte ? Suivi : la lecture la rend
  (genre non filtré), 84-2 et 84-5 tranchent (proposition : oui, une concordance ne se corrige plus).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-07 — Fiche créée (agent de fiche, mode non interactif). Statut `drafted`.
