# Story 86-1a : Activités et taux nets — droit, règles, migration, dépôts, sauvegarde

Status: ready-for-dev

<!-- Fiche née le 2026-12-10 du découpage de la fiche 86-1 (arbitrage C-0-16 du registre). Le texte des critères est
     celui de la fiche 86-1 après sa validation P2, renuméroté ; ce qui passe à 86-1b y renvoie.
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : 86 — TDFN et taux forfaitaires (TVA-6 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`). **Branche** : `story/86-1a-activites-taux-nets-domaine`,
partie de `epic/tva-6-tdfn`. **Issue** : aucune fermée, aucune ouverte (l'issue de limite du taux annuel est ouverte par
86-1b, tâche 9 de sa fiche).
**Migration** : **oui**, la seule de l'epic (`20261218000001_vat_activities.sql`), DDL seul, non breaking.
**Dépend de** : Epic 81 (codes, équivalences, réglages par année — sur la branche), Epic 83-5a (crate `kesh-vat`, sur la
branche). **Bloque** : 86-1b, 86-3, 86-5a1, 86-5a2 (et 86-4a, 86-4b par 86-3) ; ex-86-6 (epic de suite) et ex-86-8 (transitions,
Epic 87) pour leurs constantes.
**Fiche d'origine** : `86-1-activites-taux-nets-serveur.md` (statut `split`) ; suite : `86-1b-activites-taux-nets-routes.md`.

## Story

En tant qu'**Administrateur d'une société au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire**,
je veux **que Kesh sache ce qu'est une activité TVA, le taux net que l'AFC applique à chacune pour chaque année, et
qu'un code TVA puisse porter une activité — avec les règles de droit, la persistance et la sauvegarde qui vont avec**,
afin que **les routes et l'écran (86-1b, 86-2), la saisie (86-3) et le formulaire et le XML eCH-0217
(`simpleTaxRateMethod`, 86-5a1) puissent s'appuyer sur un socle unique**.

## Contexte

La conception (§ 1.1, § 1.4) pose deux tables neuves et une colonne : `vat_activities` (le numéro d'activité à cinq
chiffres de l'élément `activityID` d'eCH-0217, ou un code technique `T…`), `vat_net_rates` (le taux de l'année tel que
l'AFC l'applique) et `vat_codes.activity_id` (le code d'activité). « Un code n'est pas un taux » : le code d'activité dit
l'activité et le **taux légal affiché** sur la facture (`rate_category`) ; le taux net se lit dans `vat_net_rates` pour
l'année de la ligne. Le jeu suisse n'a aucun code de vente valide en TDFN (`codes-tva-final.md` : « Codes TDFN : définis
par l'Epic 86 »).

Cette story pose **le socle sans route** : schéma, module de droit `kesh_vat::droit` (C-0-6), règles pures de
l'activité, du taux net et de l'avertissement de méthode, entités, dépôts, sauvegarde et export. **86-1b** pose ensuite
les routes, la règle du code d'activité dans `valider_code` et sa tolérance, la proposition et la confirmation des
codes, l'audit, l'i18n et `docs/api-external.md`. Cette story ne calcule **aucun** chiffre du formulaire (86-5a1),
n'avertit ni des parts ni de la caducité (86-3), ne gèle aucun taux (`VAT_NET_RATE_FROZEN`, 86-5a2), n'a ni route ni
écran.

**Droit retenu** (`droit-tva.md` § 1, 1.1, 9.1 ; art. 37 LTVA, art. 86 OTVA ; eCH-0217 § 5.3.11 et tableau 15) :
- TDFN : contre-prestations **TVA comprise** × taux autorisé ; plusieurs taux depuis 2025 ; taux propre exigé pour une
  activité au-delà de **10 %** du chiffre d'affaires imposable (art. 86 al. 1 OTVA) ; un taux devient caduc au début de
  la **quatrième** période sous ce seuil (art. 86 al. 4 OTVA). Ces deux nombres sont des constantes de
  `kesh_vat::droit`, **à confirmer** (état 2025).
- `activityID` : cinq chiffres, ou un code technique `T` + quatre chiffres ; les codes techniques `T0001`–`T0020` ont un
  taux **fixé par la norme** (`kesh_vat::checks::TECHNICAL_ACTIVITY_IDS`), et un code technique inconnu est refusé par
  le contrôle du XML : deux certitudes, donc deux refus (règles pures ici, refus HTTP en 86-1b).
- Le taux est **annuel** (C-0-7) : le changement de taux en cours de période (art. 81 al. 2 OTVA) n'est pas modélisé —
  limite, issue ouverte par 86-1b.

**Taille** (§ *Règle de splitting préventif*) : **cinq crates ou dossiers de premier niveau** — `kesh-vat`,
`kesh-core`, `kesh-db`, `kesh-api` (export CSV et constructions mécaniques de `VatCodeFields` seulement, aucune
route), `docs/` (`migrations-idempotence-audit.md`) — mais **huit modules métier** (CLAUDE.md compte les « modules
métier de premier niveau » comme les crates, et la décision prise pour 86-4a vaut ici) : `kesh-vat`,
`kesh-core/accounting` (`vat_settings`, `vat_activities`), `kesh-db` : migration et squash, entités et dépôts,
`backup` (trois modules), `kesh-api` : `exports`, `routes/vat_codes` (une ligne), `docs/`. Aucun catalogue i18n, aucun fichier du
frontend. **Seuil dépassé au second décompte : dérogation écrite** (section *Dérogation à la règle de splitting*,
C-1-19), la story ayant déjà été découpée une fois (C-0-16).

### Correspondance des critères (fiche 86-1 → 86-1a)

| Ancien AC (86-1) | Nouvel AC (86-1a) | Objet |
|---|---|---|
| AC-1 | AC-1 | Fichier et en-tête de la migration |
| AC-2 | AC-2 | `vat_activities` |
| AC-3 | AC-3 | `vat_net_rates` |
| AC-4 | AC-4 | `vat_codes.activity_id` (colonne ; la règle est en 86-1b) |
| AC-5 | AC-5 | Accompagnement de la migration (P5 à P8, squash, empreintes) |
| AC-6 | AC-6 | `kesh_vat::droit` |
| AC-7 | AC-7 | `kesh-core` lit, sans second littéral |
| AC-8 | AC-8 | Activité, règle pure |
| AC-9 | AC-9 | Taux net, règle pure, et `technical_rate` |
| AC-10 | AC-10 | Avertissement de méthode |
| AC-11 | → 86-1b AC-1 | Proposition de codes (C-1-17) |
| AC-12 | → 86-1b AC-2 | Code d'activité dans `valider_code` (C-1-17) |
| AC-13 | AC-11 | Entités |
| AC-14 | AC-12 | Dépôt des activités |
| AC-15 | AC-13 | Dépôt des taux nets |
| AC-16 | AC-14 | Sauvegarde et export |
| AC-17 à AC-24 | → 86-1b AC-3 à AC-10 | Routes, audit, multi-société, documentation |
| AC-25 | AC-15 (commun, aussi 86-1b AC-11) | Manuel |

## Acceptance Criteria

### A. Schéma — la migration `20261218000001_vat_activities.sql`

**AC-1 — Fichier et en-tête.** `crates/kesh-db/migrations/20261218000001_vat_activities.sql`, sur le modèle de
`20261211000001_vat_returns.sql:1-37` : en-tête (a) non breaking (P1, P3 : deux `CREATE TABLE` et un `ADD COLUMN`
nullable + `ADD CONSTRAINT` + `ADD INDEX` ; aucune opération de la liste P3) ; `kesh_version_min_required` inchangé,
aucun bump Cargo (P2, P2-bis) ; (b) P7 : DDL seul, aucune ligne écrite ; (c) **le SQL qui la défait** (dans cet ordre :
`ALTER TABLE vat_codes DROP FOREIGN KEY fk_vat_codes_activity, DROP INDEX idx_vat_codes_activity, DROP COLUMN
activity_id;` `DROP TABLE vat_net_rates;` `DROP TABLE vat_activities;` `DELETE FROM _sqlx_migrations WHERE version =
20261218000001;`) ; (d) fenêtre d'import : les deux tables et la colonne aux absences admises ; (e) DDL non
transactionnel ; (f) T0 : chaque contrainte jouée sur une base **jetable** MariaDB avant tout code (comme 84-1, AC-1 bis),
résultat écrit au Dev Agent Record. Ligne `Idempotence : tracked-by-sqlx`.

**AC-2 — `vat_activities`.**
```
id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
company_id BIGINT NOT NULL,
activity_number VARCHAR(5) NOT NULL  COMMENT 'activityID eCH-0217 : cinq chiffres, ou T + quatre chiffres',
label VARCHAR(128) NOT NULL,
active BOOLEAN NOT NULL DEFAULT TRUE,
version INT NOT NULL DEFAULT 0,
created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
updated_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
CONSTRAINT fk_vat_activities_company FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
CONSTRAINT uq_vat_activities_company_number UNIQUE (company_id, activity_number),
CONSTRAINT chk_vat_activities_number CHECK (BINARY activity_number REGEXP '^([0-9]{5}|T[0-9]{4})$'),
CONSTRAINT chk_vat_activities_label_not_empty CHECK (CHAR_LENGTH(TRIM(label)) > 0),
INDEX idx_vat_activities_company_active (company_id, active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci
```
Le contrôle du numéro est **à l'octet** (`BINARY … REGEXP`, forme de `20261205000002_vat_jurisdiction.sql`) : `t0001`
est refusé. La liste des codes techniques connus n'est **pas** en `CHECK` (elle vit dans `kesh-vat`, AC-9).

**AC-3 — `vat_net_rates`.**
```
id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
company_id BIGINT NOT NULL,
activity_id BIGINT NOT NULL,
year SMALLINT NOT NULL            COMMENT 'Année civile, comme vat_years',
method VARCHAR(16) NOT NULL       COMMENT 'net_tax_rate, flat_rate',
rate DECIMAL(5,2) NOT NULL        COMMENT 'Taux en pour-cent, tel que l''AFC l''applique',
own_rate BOOLEAN NOT NULL DEFAULT TRUE COMMENT 'Taux propre de l''activité (C-0-8)',
granted_on DATE NULL,
afc_reference VARCHAR(64) NULL,
version INT NOT NULL DEFAULT 0,
created_at …, updated_at … (comme ci-dessus),
CONSTRAINT fk_vat_net_rates_company FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT,
CONSTRAINT fk_vat_net_rates_activity FOREIGN KEY (activity_id) REFERENCES vat_activities(id) ON DELETE RESTRICT,
CONSTRAINT uq_vat_net_rates_activity_year UNIQUE (activity_id, year),
CONSTRAINT chk_vat_net_rates_year CHECK (year BETWEEN 1000 AND 9999),
CONSTRAINT chk_vat_net_rates_method CHECK (BINARY method IN (BINARY 'net_tax_rate', BINARY 'flat_rate')),
CONSTRAINT chk_vat_net_rates_rate CHECK (rate > 0 AND rate <= 100),
CONSTRAINT chk_vat_net_rates_afc_reference CHECK (afc_reference IS NULL OR CHAR_LENGTH(TRIM(afc_reference)) > 0),
INDEX idx_vat_net_rates_company_year (company_id, year)
```
Les **deux** valeurs de `method` sont déclarées d'emblée (conception § 0.7 ; C-0-2). `ON DELETE RESTRICT` vers
l'activité : la suppression d'une activité supprime ses taux **explicitement** (`vat_activities::delete_in_tx`, AC-12),
dans la transaction de la route (86-1b), qui les inscrit à l'audit (C-1-6). Bornes et années comme `chk_vat_years_year`
(`20261203000003_vat_settings.sql:79`).

**AC-4 — `vat_codes.activity_id`.** Un seul `ALTER TABLE vat_codes` : `ADD COLUMN activity_id BIGINT NULL COMMENT
'Activité dont le taux net s''applique (code d''activité) ; NULL hors TDFN et taux forfaitaire'`, `ADD CONSTRAINT
fk_vat_codes_activity FOREIGN KEY (activity_id) REFERENCES vat_activities(id) ON DELETE RESTRICT`, `ADD INDEX
idx_vat_codes_activity (activity_id)`. **Aucun `CHECK`** sur la règle du code d'activité : elle vit dans `kesh-core`
(86-1b, AC-2), comme toutes les règles de `valider_code`. Un code existant reçoit `NULL` (aucune écriture de données).

**AC-5 — Accompagnement de la migration** (§ *Migration breaking policy*) :
1. **P5** — ligne à `docs/migrations-idempotence-audit.md`, **dans le tableau**, à sa place chronologique (après
   `20261211000001`, et après les migrations de l'Epic 85 si elles sont dans la branche, C-0-1), verdict
   `tracked-by-sqlx`, sur le modèle de la ligne `20261211000001` (`:129`). En-tête `## Table d'audit (N migrations)`, ligne
   `Total` (avec « + 1 Story 86-1a ») et compteur `tracked-by-sqlx` **recomptés depuis le tableau**
   (`ls crates/kesh-db/migrations/*.sql | wc -l` et `grep -c '^| \`20' docs/migrations-idempotence-audit.md` égaux ;
   **107** fichiers et **107** lignes à la tête lue (`403b05fe3`), **108** avec la nôtre (statistiques : `tracked-by-sqlx`
   93 → **94**, `yes` 14 inchangé, `no` 0 ; la somme égale le total), plus les migrations des
   Epics 85 (`20261214000001_vat_documents`), 84 bis (`20261215000001_vat_return_payment`) et 87
   (`20261216000001_vat_instalments`) que la branche aura reprises à l'étape 0 : tous ces horodatages précèdent le nôtre,
   qui reste le dernier — l'ordre se contrôle quand même à l'intégration).
2. **P6** — `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` lancé, chaque site inspecté et listé au Dev
   Agent Record ; `crates/kesh-db/tests/migrations_upgrade_path.rs:154-181` : l'assertion `total == 107` (codée en dur,
   couplage assumé) passe à la valeur recomptée (108 seule ; plus si d'autres epics sont repris), **et le soustracteur
   `total - 73` (`:49`, `:68`, `:274`, `:277`, message d'assertion et commentaires) monte du même pas** (74 pour 108),
   de sorte que la frontière `total - N` reste **34** ; ligne de généalogie « Story 86-1a : 73 → 74, frontière inchangée
   (108 − 74 = 34) ». Laisser `N` à 73 décale la fenêtre d'un cran et le test échoue ailleurs que sur son compteur
   (règle du fichier même, `:166-182`, et précédent `COUNT(accounts)`, `:268-272`). Sites du nombre à relire :
   `total == 107` (`:51`, `:157-161`, `:171`), `73` (`:49`, `:68-69`, `:163`, `:178`, `:274`, `:277`), « le laisser à 72 »
   (`:180`, qui devient 73) — par `grep -nE '\b(72|73|107)\b'` sur le fichier, les généalogies historiques restant telles
   quelles.
   Les tests positionnels de `kesh-api/src/pre_upgrade_backup/tests.rs:203-210` et
   `kesh-api/tests/sauvegarde_avant_migration.rs:28-43` sont relus (montage par version ou garde fail-loud).
3. **P7** — aucune entrée au registre de rejeu ni à `EXEMPT_MIGRATIONS` : DDL seul, le détecteur de
   `crates/kesh-db/src/post_restore.rs` ne la relève pas ; `every_data_backfill_migration_is_triaged` reste vert
   (écrit au Dev Agent Record avec la ligne lue).
4. **P8** — le nom ne change plus après la première application persistante ; si l'Epic 85 a pris une date
   postérieure à l'intégration, renommer **avant** (C-0-2).
5. **Squash** `crates/kesh-db/test-schema/0001_schema_squash.sql` **régénéré par `scripts/regen-test-schema.sh`**
   (jamais édité à la main ; deux tables, colonne, contraintes, index) ; `crates/kesh-db/tests/test_schema_guard.rs` vert
   (le squash ne dérive pas du schéma réel ; son message d'échec rappelle de forcer la recompilation, `touch
   crates/kesh-db/src/lib.rs`, après l'ajout d'un fichier de migration).
6. **`crates/kesh-db/migrations.sha384`** : une ligne `20261218000001 <empreinte>` **ajoutée** (`sha384sum` du fichier
   final, comme pour `20261211000001` ; le test `published_migrations_keep_their_checksums` l'exige et rougit sinon). Elle
   suit le fichier tant que la story n'est pas fusionnée dans la branche d'epic, plus jamais après (P8).
7. `crates/kesh-db/tests/migrations_fresh_install.rs:63-65` : les deux tables à la liste des tables attendues.

### B. Droit et règles pures (`kesh-vat`, `kesh-core`)

**AC-6 — Module `kesh_vat::droit`** (`crates/kesh-vat/src/droit.rs`, `pub mod droit;` à `lib.rs:85-91`, doc de crate
mise à jour `lib.rs:1-30`). La crate reste **sans dépendance** (`Cargo.toml` inchangé). Il porte :
- `pub const SEUIL_PART_ACTIVITE_PCT: u32 = 10;` — art. 86 al. 1 OTVA ; **à confirmer** : état lu « page de l'AFC sur
  les taux de la dette fiscale nette depuis le 1er janvier 2025 (`droit-tva.md` § 1.1) ; texte de l'OTVA non relu pour
  2026 » (`droit-tva.md` § 11, point 1) ;
- `pub const PERIODES_AVANT_CADUCITE: u32 = 3;` — art. 86 al. 4 OTVA (« caduc au début de la quatrième période ») ;
  **à confirmer**, même état lu ;
- les constantes de la TDFN et du taux forfaitaire passées de `kesh-core` (C-0-6 ; périmètre exact : C-1-1) :
  `SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES: u64 = 502_400_000` (**à confirmer**),
  `SEUIL_TDFN_IMPOT_CENTIMES: u64 = 10_800_000` (**à confirmer**),
  `PERIODES_MIN_EFFECTIVE_AVANT_TDFN: u32 = 3` (**à confirmer**), `PERIODES_MIN_TDFN_AVANT_EFFECTIVE: u32 = 1`
  (confirmée), `PERIODES_MIN_TAUX_FORFAITAIRE: u32 = 1` (confirmée) — chacune avec sa doc recopiée de
  `crates/kesh-core/src/accounting/vat_settings.rs:226-262` (source, état lu, unité) ;
- `pub struct ConstanteAConfirmer { pub nom: &'static str, pub valeur: &'static str, pub source: &'static str, pub
  etat: &'static str }` et `pub const CONSTANTES_A_CONFIRMER: &[ConstanteAConfirmer]` : une entrée par constante **à
  confirmer** de ce module — **cinq**, chacune **sous le nom exact de sa constante** : `SEUIL_PART_ACTIVITE_PCT`,
  `PERIODES_AVANT_CADUCITE` (art. 86), `SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES`, `SEUIL_TDFN_IMPOT_CENTIMES`,
  `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` (les noms sans `_CENTIMES` sont ceux de `kesh-core`, AC-7, et n'entrent pas ici) ;
  `valeur` est la valeur **dans l'unité de la constante** (`"502400000"`, `"10800000"`) et `etat` écrit l'unité et la
  valeur en francs (« centimes ; 5 024 000 CHF ») ; les deux durées confirmées
  (`PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE`, et toute constante confirmée que 86-5a1, ex-86-6 (epic de suite) ou
  ex-86-8 ajoutera) n'y figurent **pas** et leur doc dit « Confirmée », jamais « à confirmer » ; la doc du registre
  reprend l'avertissement de `vat_settings.rs:275-288` (valeurs aussi écrites en toutes lettres dans des textes : clés
  i18n `vat-settings-warning-net-tax-rate-too-early`, manuel) ;
- la doc du module dit que les constantes que 86-5a1, ex-86-6 (epic de suite) et ex-86-8 (transitions, Epic 87) ajoutent viennent ici, et
  que la périodicité du taux forfaitaire (aujourd'hui `PERIODICITES_TAUX_FORFAITAIRE` dans `kesh-core` et
  `PERIOD_MONTHS_FLAT_TAX_RATE`, `checks.rs:65`, divergentes) y sera ramenée par ex-86-6 (epic de suite).

Tests (dans `droit.rs`, `mod tests`) : une valeur attendue par constante (assertion littérale, une par test) ; chaque
`nom` du registre est une `pub const` de `droit.rs` dont la doc contient « à confirmer » (patron de
`vat_settings_tests.rs:155-180`, `include_str!("droit.rs")`, **mais la recherche porte sur `pub const {nom}:` avec les
deux-points** : le patron de `kesh-core` cherche `pub const {nom}` et trouverait `SEUIL_TDFN_CHIFFRE_AFFAIRES` comme
préfixe de `SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES`, si bien qu'un nom faux passerait) ; chaque `valeur` du registre égale `to_string()` de la
constante nommée (table de correspondance écrite dans le test, une ligne par entrée — un nom sans ligne fait rougir ;
une constante tableau se rend par ses éléments joints par `", "`, `[3, 12]` → `"3, 12"`, forme qu'ex-86-6 (epic de suite) emploiera pour
`PERIODICITES_TAUX_FORFAITAIRE` et 86-5a1 pour `CHIFFRES_FORMULAIRE_SIMPLE` (`"200, 220, …"`, la ligne étant ajoutée par
86-5a1), un tableau n'ayant pas de `to_string()`) ;
aucune constante documentée « à confirmer » n'est absente du registre (balayage du source : seules comptent les
`pub const` dont le **bloc de doc contigu** contient « à confirmer » — la doc du module et celle du registre le disent
aussi, sans désigner une constante).

**AC-7 — `kesh-core` lit, sans second littéral.** Dans `vat_settings.rs` :
- `PERIODES_MIN_EFFECTIVE_AVANT_TDFN`, `PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE` deviennent
  `pub use kesh_vat::droit::{…};` (les sites d'appel `vat_settings.rs:972-984, 1127` ne changent pas) ;
- `SEUIL_TDFN_CHIFFRE_AFFAIRES` et `SEUIL_TDFN_IMPOT` restent des `pub const …: Decimal` de même nom, **dérivés** par
  une `const fn centimes_en_francs(c: u64) -> Decimal` (fondée sur `Decimal::from_parts(lo, mid, 0, false, 2)` ;
  dépassement de 64 bits impossible par le type) ; leur doc renvoie à la constante source de `kesh_vat::droit` et **ne dit
  plus « à confirmer »** (une seule liste vivante, C-0-6 : l'état se lit à la source) ; aucun `5_024_000`
  ni `108_000` ne reste en code de production
  (`grep -rnE '\b(5_?024_?000|108_?000|502_?400_?000|10_?800_?000)\b' crates/ --include=*.rs` : seuls `droit.rs` et
  les tests) ;
- `CONSTANTES_A_CONFIRMER` de `kesh-core` (`:289-296`) **retire** les trois noms passés (`PERIODES_MIN_EFFECTIVE_AVANT_TDFN`,
  `SEUIL_TDFN_CHIFFRE_AFFAIRES`, `SEUIL_TDFN_IMPOT`) ; sa doc renvoie à `kesh_vat::droit::CONSTANTES_A_CONFIRMER`
  (« une seule liste vivante par constante », C-0-6) ; `PERIODICITES_TAUX_FORFAITAIRE`, `SEUIL_DECOMPTE_ANNUEL`,
  `SEUIL_LIBERATION` y restent, et **la doc du registre de `kesh-core` garde l'avertissement des valeurs écrites en
  toutes lettres** pour `SEUIL_LIBERATION` (`vat-settings-warning-exemption-threshold`), celui de
  `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` passant à `kesh_vat::droit` ;
- `vat_settings_tests.rs:101-145, 155-180` : les tests de valeur existants restent (ils lisent désormais la valeur
  dérivée : ils gardent l'égalité), la liste attendue du registre est mise à jour ; **un test neuf**
  `les_seuils_tdfn_sont_ceux_de_kesh_vat` compare chaque constante de `kesh-core` à sa source `kesh_vat::droit`
  (francs × 100 = centimes ; égalité des périodes).

**AC-8 — Activité, règle pure** (module neuf `crates/kesh-core/src/accounting/vat_activities.rs`, déclaré dans
`accounting/mod.rs` ; 86-1b y ajoute `proposer_codes`) :
- `pub fn valider_activite(numero: &str, libelle: &str) -> Result<(), VatActivityRuleError>` :
  - le numéro se lit par **`kesh_vat::ActivityId::parse`** (`crates/kesh-vat/src/model.rs:256-268`, DRY : aucune
    seconde expression de la forme) → `NumeroInvalide` ;
  - un numéro technique (`is_technical`) absent de `TECHNICAL_ACTIVITY_IDS` → `NumeroTechniqueInconnu` (C-1-3) ;
  - libellé vide après `trim` → `LibelleRequis` ; plus de 128 caractères → `LibelleTropLong` ;
  - aucune autre règle (pas de liste de numéros « officiels » : Kesh ne la connaît pas).
- `VatActivityRuleError::champ()` rend `activityNumber` ou `label`, et `raison()` un code stable (`invalid_format`,
  `unknown_technical_id`, `label_required`, `label_too_long`), que 86-1b porte dans `details.reason` de
  `400 VAT_ACTIVITY_INVALID`.

**AC-9 — Taux net, règle pure** (même module) :
- `pub fn valider_taux_net(numero: &ActivityId, rate: Decimal, method: &str) -> Result<VatMethod, VatNetRateRuleError>` :
  méthode lue par `VatMethod::from_str` (DRY : aucune seconde liste de chaînes), ∈ {`net_tax_rate`, `flat_rate`}
  (`effective` et toute chaîne inconnue → `MethodeInvalide`) ; taux `> 0`,
  `≤ 100`, au plus deux décimales **significatives** (`2.50` et `2.500` sont admis, `2.555` refusé : le taux est
  normalisé avant le contrôle, et la colonne `DECIMAL(5,2)` n'arrondit donc jamais en silence) → `TauxHorsBornes` /
  `TauxTropPrecis` ; **code technique** : le taux (en centièmes,
  `TaxRate::from_hundredths`) doit égaler celui de la norme → sinon `TauxTechniqueDifferent { attendu }` ;
- la lecture du taux d'un code technique passe par une fonction neuve de `kesh-vat`,
  `pub fn technical_rate(id: &ActivityId) -> Option<TaxRate>` (`checks.rs`, à côté de `TECHNICAL_ACTIVITY_IDS`),
  **réutilisée** par le contrôle métier existant (`checks.rs:475-501`, qui cesse de refaire la recherche) — un seul
  accès à la table ;
- `VatNetRateRuleError::champ()` et `raison()` rendent des codes stables (`method_invalid`, `rate_out_of_range`,
  `rate_too_precise` ; `TauxTechniqueDifferent` porte `attendu` en centièmes) ; 86-1b les traduit en
  `400 VAT_NET_RATE_TECHNICAL_MISMATCH` (`TauxTechniqueDifferent`) et `400 VAT_NET_RATE_INVALID` (les autres,
  `details.field`, `details.reason`).

**AC-10 — Avertissement de méthode** (même module, pur) : `pub fn avertissements_taux_net(method: VatMethod,
methode_de_l_annee: Option<VatMethod>) -> Vec<AvertissementTauxNet>` — **publique** : 86-3 l'appelle sous ce nom
(`vat_activities::avertissements_taux_net`, AC-4 de 86-3) depuis sa propre fonction de saisie,
`avertissements_taux_net_des_lignes` (`vat_lines.rs`), qui porte un nom distinct (C-1-15) : `VAT_NET_RATE_METHOD_MISMATCH`
quand l'année porte un réglage (`vat_years`) dont la méthode diffère de celle du taux (y compris une année `effective`) ;
aucun avertissement sans réglage pour l'année. **Jamais bloquant.** 86-1b le rend au `PUT` et à la lecture des taux et
l'inscrit à l'audit (C-1-10). (Les autres avertissements de l'epic sont de 86-3.)

### C. Persistance (`kesh-db`)

**AC-11 — Entités** (`crates/kesh-db/src/entities/vat_activity.rs`, exportées par `entities/mod.rs`) : `VatActivity`
(`sqlx::FromRow`, sans `Serialize`, comme `VatCode`, `entities/vat_code.rs:23-27`), `VatNetRate` (`method` lu en
`String`, `fn method() -> Option<VatMethod>`, `rate: Decimal`, `granted_on: Option<NaiveDate>`), `VatActivityFields`,
`VatNetRateFields`. `VatCode` reçoit `pub activity_id: Option<i64>` et `VAT_CODE_COLS`
(`repositories/vat_codes.rs:38-40`) la colonne ; `VatCodeFields` (`entities/vat_code.rs:97-107`) reçoit
`activity_id: Option<i64>`, écrite par `create_in_tx` (`:268-303`) et `update_in_tx` (`:306-350`) ;
`install_swiss_set_in_tx` laisse `NULL`. **Sites à compléter** (`grep -rn 'VatCodeFields {\|VatCode {' crates`, relevé à
la tête lue) : `VatCodeFields {` — **trois** : `routes/vat_codes.rs:377` (dans `analyser`, **une seule construction pour
le `POST` (`:668`) et le `PUT` (`:717`)**), `repositories/vat_codes.rs:578` (`install_swiss_set_in_tx`),
`tests/vat_codes_repository.rs:36` (l'aide `champs`, que les autres tests clonent) ; `VatCode {` — **trois** :
`routes/vat_codes.rs:1045` (`code_lu`, dans `mod tests`), `routes/contrepartie_tva_tests.rs:45`,
`tests/vat_form_repository.rs:814`. En attendant 86-1b : `analyser` pose `activity_id: None` (elle ne connaît pas le
code lu) ; **`update_vat_code` écrase ensuite la valeur par celle du code lu** (`a.fields.activity_id =
before.activity_id;`, après la lecture de `before` (`:722-724`) et le contrôle de version (`:725-727`), avant l'appel à
`update_in_tx` (`:758`)), de sorte qu'aucun
`PUT` n'efface une activité posée par l'import d'une sauvegarde (C-1-18) ; 86-1b retire cette ligne et lit le corps.

**AC-12 — Dépôt des activités** (`crates/kesh-db/src/repositories/vat_activities.rs`) : `list_by_company(executor,
company_id, include_inactive)` — **générique en `Executor`** (86-3 la lit dans sa transaction), `find_by_id_for_company(executor, company_id, id)`, `create_in_tx`, `update_in_tx`
(verrou optimiste, `NotFound`, `OptimisticLockConflict`, patron de `vat_codes::update_in_tx`), `delete_in_tx`
(verrou optimiste ; lit d'abord l'activité `FOR UPDATE` — contrôle de version —, puis supprime ses taux nets, puis
l'activité, dans l'ordre des verrous ci-dessous ; rend l'activité et les taux supprimés pour l'audit),
`number_exists_in_tx(tx, company_id, numero, except_id)`, et la **liste close des emplois** :
`pub const EMPLOIS: &[(&str, &str)] = &[("vat_codes", "activity_id")]`,
`pub const CLES_QUI_NE_SONT_PAS_DES_EMPLOIS: &[(&str, &str)] = &[("vat_net_rates", "activity_id")]`,
`references_of_in_tx(tx, activity_id)` (patron de `vat_codes.rs:41-60, 416-433`). **Verrous** : chaque écriture
s'appelle sous le verrou de société (`bank_accounts::acquire_company_sentinel_lock`, que la doc de
`vat_codes::create_in_tx` impose déjà à son appelant) et le dit dans sa doc ; l'ordre est sentinelle → activité →
taux nets. Garde neuve
`toute_cle_vers_vat_activities_est_triee` (patron de `tests/vat_codes_repository.rs:62`, lecture de
`information_schema.KEY_COLUMN_USAGE`).

**AC-13 — Dépôt des taux nets** (`crates/kesh-db/src/repositories/vat_net_rates.rs`) :
`list_for_activity(executor, company_id, activity_id)` (année décroissante), `find_for_activity_year(executor,
company_id, activity_id, year)` (« le taux net d'une activité pour une année » : **86-1b la lit, sous le verrou de
société, pour la valeur « avant » de `vat_net_rate.set`** (celle de `vat_net_rate.deleted` est le taux que rend
`delete_in_tx`) ; ni 86-3 ni 86-5a1 ne l'appellent,
C-1-20) et `list_for_company_year(executor, company_id, year)` — **tous les taux d'une année, une requête, dont 86-3 et
86-5a1 ont besoin** (86-3 ne lit que celle-ci) —, génériques
en `Executor` comme `find_by_ids_for_company` (`vat_codes.rs:203`) ; `upsert_in_tx(tx, company_id, activity_id, year,
&VatNetRateFields, expected_version: Option<i32>)` (création sans version, remplacement avec version égale ; sinon
`OptimisticLockConflict` — patron de `put_year`, `routes/vat_settings.rs:857-861` ; **rend le taux écrit**) ;
`delete_in_tx(tx, company_id, activity_id, year, expected_version)` (**rend le taux supprimé**, pour l'audit ; `NotFound`
si l'activité n'a aucun taux pour l'année). Toute requête filtre `company_id` ; `company_id` d'un taux est celui de
l'activité lue sous verrou (test : une écriture avec une activité d'une autre société rend `NotFound`).

**AC-14 — Sauvegarde et export** :
1. `TABLES_TO_TRUNCATE` (`crates/kesh-db/src/backup.rs:27-140`) : `"vat_net_rates"` puis `"vat_activities"`, **après**
   `"vat_codes"` (`:132`) et avant `"vat_years"` (`:133`) (enfants → parents : `vat_codes` et `vat_net_rates` référencent
   `vat_activities`), commentaire de story ; `backup_inventory_matches_schema` vert.
2. `ABSENCES_ADMISES_EPIC_37` (`:179-303`) : `Absence::Table("vat_activities")`, `Absence::Table("vat_net_rates")`,
   `Absence::Colonne("vat_codes", "activity_id")`, migration `20261218000001`, commentaire : une sauvegarde antérieure se
   réimporte sans activité ni taux, codes sans activité. Test d'import d'une sauvegarde antérieure (patron de
   `tests/admin_full_import_e2e.rs:6772`, tables retirées) : import accepté, tables vides, `activity_id` `NULL`.
3. Aller-retour : une installation avec deux activités, trois taux et un code d'activité (posés par les dépôts de
   l'AC-11 à l'AC-13, aucune route n'existant encore) s'exporte et se réimporte à l'identique
   (`admin_full_export_e2e`/`admin_full_import_e2e`), FK respectées à l'import (ordre inverse de la liste).
4. Export CSV global (`crates/kesh-api/src/exports/global.rs:143-181`) : `vat_activities` et `vat_net_rates` ajoutées
   (données comptables : un autre logiciel relit l'activité d'une ligne), sérialiseurs dans
   `exports/csv_tables.rs` sur le patron de `serialize_vat_codes_csv` (`:1010`), qui reçoit la colonne `activity_id` ;
   la garde de `TABLES_HORS_EXPORT` reste verte. `exports_global_e2e` : les deux fichiers entrent à la liste des comptes de
   lignes (`exports_global_e2e.rs:1095-1130`, `("vat_activities.csv", 0)` et `("vat_net_rates.csv", 0)`, après les lignes
   de `vat_years.csv`) ; le taux s'écrit avec `fmt_decimal_scale(.., DEC_5_2)` comme `deductible_pct`, `activity_id` en
   **dernière colonne** de `vat_codes.csv` (après `jurisdiction`, aucune colonne existante décalée).
5. Autres listes de tables relues et complétées par le même grep que pour `vat_return_documents`
   (`grep -rln 'vat_return_documents' crates`) : `pre_upgrade_backup/tests.rs:65`, `tests/onboarding_audit_e2e.rs:2136`,
   `migrations_fresh_install.rs:63` (ces trois sites portent `vat_return_documents`) ; le grep en relève en outre
   `admin_backup/import.rs`, `tests/admin_full_export_e2e.rs`, `tests/admin_full_import_e2e.rs`,
   `tests/vat_returns_corrections_e2e.rs` (`kesh-db/tests/common/mod.rs:229` porte `vat_returns` et `vat_return_lines`,
   non `vat_return_documents` : hors de cette liste ; les autres sites du grep sont déjà traités ailleurs ou sans objet :
   `backup.rs` et le squash, AC-14.1 et AC-5.5 ; `exports/global.rs`, `csv_tables.rs` et `tests/exports_global_e2e.rs`,
   AC-14.4 ; `vat_returns.rs`,
   `vat_returns_schema.rs` et la migration d'origine, sans objet ; `admin_backup/import.rs:121` ne liste que les tables à
   pièces sur disque, ce que nos deux tables ne sont pas). Chaque site écrit au Dev Agent Record, avec « complété » ou « sans
   objet » et sa raison.

### D. Documentation

**AC-15 — Manuel** (commun avec 86-1b, AC-11). Aucun écran dans cette story : le manuel utilisateur est écrit par 86-2
(dépendance). Le manuel d'administration n'est pas touché (aucune configuration). Aucun PDF régénéré.
`docs/api-external.md` n'est pas touché ici (aucune route ; 86-1b, AC-10).

## Tasks / Subtasks

- [ ] **0. Étape 0** — relire au code chaque ligne citée (tête de la branche au moment du développement, après reprise
  des Epics 84 et 85, C-0-1) ; écrire au Change Log les écarts et leur correction ; recompter migrations, constructions
  `VatCodeFields`.
*(Deux temps strictement séparés, C-1-19 et C-0-18 : temps 1 = tâches 1 à 3 ; temps 2 = tâches 4 à 6 ; chacun avec son
commit et sa revue de code complète ; tâche 7 au dernier commit de code de chaque temps.)*

- [ ] **1. Tests d'abord** (AC-6 à AC-10) : tests purs `kesh-vat` et `kesh-core` rouges sans le code.
- [ ] **2. `kesh_vat::droit`** et `technical_rate` (AC-6, AC-9) ; refactor du contrôle métier `checks.rs:475-501`.
- [ ] **3. `kesh-core`** : constantes lues (AC-7), `vat_activities.rs` (AC-8 à AC-10).
- [ ] **4. Migration** (AC-1 à AC-5), T0 sur base jetable, squash, `sha384`, audit P5, P6, P7.
- [ ] **5. `kesh-db`** : entités, dépôts, garde des clés (AC-11 à AC-13) ; `VatCode`/`VatCodeFields` et leurs
  constructions — les six sites de l'AC-11 (C-1-18).
- [ ] **6. Sauvegarde et export** (AC-14).
- [ ] **7. Gates** (§ *Tests prescrits et gates*), Dev Agent Record, Change Log.

## Dev Notes

### État du code lu (2026-12-10, tête `403b05fe3` de `epic/tva-6-tdfn`, partie de `75f6a73c5`)

- `kesh-vat` : aucune dépendance (`Cargo.toml`) ; `ActivityId::parse` / `is_technical` (`model.rs:252-278`) ;
  `TaxRate` en centièmes, `from_hundredths` borne à 10 000 (`amount.rs:91-120`) ; `TECHNICAL_ACTIVITY_IDS`
  (`checks.rs:30-51`) et son contrôle (`:475-501`), test `constants_are_consistent` (`:592`) ;
  `PERIOD_MONTHS_FLAT_TAX_RATE = [3, 12]` (`:65`). `kesh-core` dépend déjà de `kesh-vat` (`kesh-core/Cargo.toml:14-16`).
- `kesh-core/src/accounting/vat_settings.rs:203-305` : constantes et registre `CONSTANTES_A_CONFIRMER` ; tests
  `vat_settings_tests.rs:90-185`.
- `kesh-db` : `VAT_CODE_COLS`, `EMPLOIS` (`repositories/vat_codes.rs:38-60`) ; `create_in_tx`, `update_in_tx`,
  `delete_in_tx`, `references_of_in_tx` (`:268-433`) ; `backup.rs:27-140` (inventaire), `:179-303` (absences
  admises) ; dernière migration `20261211000001_vat_returns.sql` ; 107 fichiers ; audit P5 : 107 lignes, 93
  `tracked-by-sqlx`, 14 `yes`.
- `kesh-api` : constructions de `VatCodeFields` dans `routes/vat_codes.rs` (touchées mécaniquement, AC-11) ; export CSV
  `exports/global.rs:143-181`, `exports/csv_tables.rs:1010`.
- Epic 85 (lecture seule, `91734d9fe` ; relue en validation P1 à `ee3912e18`, même migration) : migration attendue `20261214000001_vat_documents.sql`, antérieure à la nôtre ;
  elle ajoute des emplois de `vat_codes` (lignes de document, articles) et des absences admises — compteurs et listes
  recomptés à la reprise.

### Ce qui doit être préservé

- Toutes les règles et refus existants de `valider_code` et des routes `vat-codes` : **inchangés** par cette story
  (la règle du code d'activité et sa tolérance sont en 86-1b) ; aucun test de `vat_codes_e2e.rs` ne change de verdict.
- Les contrôles des réglages par année (81-3) : non refaits ; seules les constantes changent de lieu, valeurs égales.
- Le XML (`checks.rs`) : même comportement après le refactor de `technical_rate` (tests existants verts).

### Sites non résolus (inventaire clos — l'activité d'un code), part de 86-1a

La classe « un champ de code TVA oublié par un site qui compare ou recopie les champs » se ferme sur les deux stories.
Inventaire par `grep -rn 'deductible_pct' crates/kesh-api/src/routes/vat_codes.rs crates/kesh-db/src/repositories/vat_codes.rs
crates/kesh-api/src/exports/csv_tables.rs`. **Résolus ici** : `create_in_tx`, `update_in_tx`, `VAT_CODE_COLS`,
`serialize_vat_codes_csv`, et les constructions de `VatCodeFields` avec leurs valeurs d'attente (C-1-18 : `None` dans
`analyser`, `before.activity_id` dans `update_vat_code`). **Résolus par 86-1b** :
`VatCodeResponse::from`, `analyser` (lecture du corps, qui remplace la valeur d'attente), `ne_fait_que_desactiver`, `change_le_sens`, `snapshot`. **Angles morts assumés** :
`install_swiss_set_in_tx` (pose `NULL` : le jeu n'a aucun code d'activité) ; les lectures du formulaire (`vat_form.rs`,
`vat_lines.rs`) qui sélectionnent leurs propres colonnes — l'activité y entre en 86-3 et 86-5a1.

### Chemins d'écriture des deux tables (inventaire clos)

`vat_activities` : `create_in_tx`, `update_in_tx`, `delete_in_tx` (appelés par les routes de 86-1b), import d'installation
(sauvegarde), vidage de test. `vat_net_rates` : `upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx`, import.
86-5a2 ajoutera la garde `VAT_NET_RATE_FROZEN` à `upsert_in_tx`, `delete_in_tx` et à la suppression par l'activité — et à
rien d'autre. D'ici là aucun taux n'est gelé : sans effet, aucun décompte en TDFN ne pouvant être déposé avant 86-5a2 (les dépôts sont de 86-5a2)
(le formulaire reste refusé hors effective, `VAT_FORM_UNAVAILABLE`). 86-1b n'ajoute aucun chemin d'écriture de ces deux tables (sa confirmation écrit `vat_codes` et
`vat_code_equivalences`).

### Tests prescrits et gates

**Purs** (`kesh-vat`, `kesh-core`) : un test par règle et par refus d'AC-8 et AC-9 (y compris : `T0005` à 3.00
admis, à 3.01 refusé avec `attendu = 300` ; `T0021` refusé ; `t0001` et `1234` et `123456` refusés ; libellé de 128
admis, 129 refusé ; taux 0, 100.01, 2.555 refusés, 100 admis ; méthode `effective` refusée) ; AC-10 (année sans
réglage → aucun avertissement ; méthode de l'année différente, `effective` comprise → `VAT_NET_RATE_METHOD_MISMATCH`) ;
constantes (AC-6, AC-7).

**Dépôt** (`kesh-db/tests/vat_activities_repository.rs`, `vat_activities_schema.rs`) : chaque `CHECK` et clé de
l'AC-2 à l'AC-4 refuse ce qu'il doit (dont `t0001`, taux 0, méthode `effective`, doublon `(activity_id, year)`) ;
verrou optimiste ; société étrangère ; garde des clés ; `list_for_company_year` ; `find_for_activity_year` (taux de
l'année, `None` sans taux) ; `upsert_in_tx` et `delete_in_tx` qui rendent le taux écrit ou supprimé ; `delete_in_tx` d'une année sans taux rend
`NotFound` (le `404` de 86-1b) ; `vat_activities::delete_in_tx`
qui supprime les taux.

**Sauvegarde** (`kesh-api/tests/admin_full_export_e2e.rs`, `admin_full_import_e2e.rs`, `exports_global_e2e.rs`) :
aller-retour et import antérieur (AC-14) ; un `PUT /vat-codes` d'un code dont l'activité a été posée par l'import la
conserve (C-1-18).

**Mutations prescrites** (chacune tuée par un test nommé au Dev Agent Record) : retirer le contrôle du code technique
inconnu ; inverser la comparaison du taux technique ; accepter `effective` comme méthode de taux net ; retirer le filtre
`company_id` de `find_for_activity_year` ; retirer `vat_net_rates` de `TABLES_TO_TRUNCATE` ; passer `None` au lieu de
`before.activity_id` à la modification d'un code (C-1-18).

**Gates** (§ *Test Locally First* ; la story touche `crates/kesh-db/` : **nextest complète, sans ciblage**, base remise à
zéro avant) au dernier commit de code : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
warnings`, `scripts/test-fast.sh --ci` ; frontend : **sans objet** (aucun fichier de `frontend/`, aucun catalogue i18n
touché ; si l'étape 0 en touche un, `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`) ;
E2E Playwright : **sans objet** (aucun écran ; la spec `smoke.spec.ts` suffit au harnais). `gate-ci` et E2E complet :
fin d'epic. Captures d'écran : **sans objet** (aucun contrôle visible).

### Dérogation à la règle de splitting

Huit modules métier (dont cinq crates ou dossiers) pour un seuil de cinq, et 15 critères. **Motif : l'arbitrage
C-0-15** (borne de dix stories ; 86-1 est déjà découpée en 86-1a et 86-1b par C-0-16) **et la fin de la cascade
C-0-18** : la borne est atteinte, un signal de découpage ne fait plus sortir de story. (C-0-15 : le motif est ce choix,
non un argument sur les modules.) Deux contreparties, qui font partie de la story :

1. **Développement en deux temps strictement séparés**, chacun avec son commit et sa **revue de code complète**
   (C-0-18) : **temps 1** (AC-6 à AC-10 : `kesh_vat::droit`, `technical_rate`, règles pures de `kesh-core` ; aucun
   accès à la base), puis **temps 2** (AC-1 à AC-5 et AC-11 à AC-14 : migration, entités, dépôts, sauvegarde et
   export). Aucun commit du temps 2 avant la clôture de la revue du temps 1 ; les gates s'appliquent au dernier commit
   de code de chaque temps (nextest complète dès que `crates/kesh-db/` est touché, donc au temps 2 ; au temps 1,
   `fmt`, `clippy` et les binaires de `kesh-vat` et `kesh-core`).
2. **Signal de découpage** : un défaut **recyclé** (né d'une remédiation, ou revenu sous une autre forme) vu par une
   passe de validation ou de revue se **déclare au Project Lead** et s'écrit au Change Log ; il ne fait plus découper
   la story ni sortir une autre story de l'epic (C-0-18) — il confirme la séparation stricte du point 1. Signal déclaré
   en validation P2 (un défaut recyclé, Change Log).

### Notes de version (à assembler à la release)

- ⚠️ **Migration** `20261218000001_vat_activities` (deux tables, une colonne ; DDL seul, non breaking,
  `kesh_version_min_required` inchangé) : sauvegarde complète avant la mise à jour — en tête des notes de l'epic ; le
  retour à la version précédente passe par cette sauvegarde (§ *Migration breaking policy*, P1).
- **Changé** : l'export CSV global porte deux tables de plus (`vat_activities`, `vat_net_rates`) et la colonne
  `activity_id` des codes TVA ; une sauvegarde antérieure se réimporte (sans activité ni taux).
- Le reste (API, contrat de `vat-codes`, limite du taux annuel) : notes de 86-1b.

## Dépendances (ce que la fiche attend, à recontrôler à la validation)

| De | Attendu exactement |
|---|---|
| Epic 81 (sur la branche) | `VatCodeFields`, `create_in_tx`, `update_in_tx`, `EMPLOIS`, `vat_years` aux lignes citées. |
| Epic 83-5a (sur la branche) | `ActivityId`, `TaxRate`, `TECHNICAL_ACTIVITY_IDS` aux lignes citées ; 86-1a ajoute `technical_rate` et `droit` sans changer l'API publique existante de la crate. |
| Epic 84 (reprise, C-0-1) | Aucune dépendance fonctionnelle ; compteurs de migrations recomptés. |
| Epic 85 (reprise, C-0-1) | Migration `20261214000001` (antérieure) ; ses emplois neufs de `vat_codes` n'interfèrent pas avec `activity_id`. |
| 86-1b | Reçoit tout ce qui précède : `vat_activities.rs` (y ajoute `proposer_codes`), `valider_activite`, `valider_taux_net` et leurs `champ()`/`raison()`, `avertissements_taux_net`, les dépôts (y ajoute une fonction d'ajout d'équivalence), `VatCode.activity_id` ; lit `vat_net_rates::find_for_activity_year` pour le « avant » de `vat_net_rate.set` (AC-13, C-1-20) ; `upsert_in_tx` et `delete_in_tx` rendent le taux écrit ou supprimé (ce dernier, « avant » de `vat_net_rate.deleted`). |
| 86-3 | Appelle `vat_activities::avertissements_taux_net` (AC-10, C-1-15) et `vat_activities::list_by_company` dans sa transaction (AC-12, `Executor`) ; lit `vat_net_rates::list_for_company_year` (AC-13, seule lecture des taux de la saisie) ; `SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE` (AC-6), `own_rate` ; pose `VAT_NET_RATE_MISSING`, `…SHARE_ABOVE_THRESHOLD`, `…LAPSED` et la route `…/shares` (absents ici). |
| 86-5a1, 86-5a2 | 86-5a1 lit `list_for_company_year` ; ses constantes vont dans `kesh_vat::droit` et son registre. 86-5a2 ajoute `409 VAT_NET_RATE_FROZEN` aux trois chemins d'écriture des taux (inventaire ci-dessus). |
| ex-86-6 (epic de suite) | Ramènera `PERIODICITES_TAUX_FORFAITAIRE` (kesh-core) et `PERIOD_MONTHS_FLAT_TAX_RATE` (kesh-vat) à une seule constante de `kesh_vat::droit` (C-1-1) ; emploiera les taux `flat_rate` de cette story. |
| ex-86-8 (transitions, Epic 87) | Ses constantes dans `kesh_vat::droit` ; aucun appel aux routes attendu. |
| 86-2, 86-4a, 86-4b, 86-5b, epic « Comptabiliser et payer » (ex-86-7) | Aucune attente directe ; via 86-1b, 86-3, 86-5a1 et 86-5a2. |

## Choix autonomes et questions produit

Numéros d'origine conservés (fiche 86-1) ; les choix et questions propres à 86-1b sont dans sa fiche.

- **C-1-1** — **Périmètre du passage des constantes (C-0-6)** : 86-1a passe dans `kesh_vat::droit` les cinq constantes
  scalaires (deux seuils TDFN en centimes, trois durées) ; `PERIODICITES_TAUX_FORFAITAIRE`, liste de `VatPeriodicity`
  (type de `kesh-core`, que la crate sans dépendance ne peut nommer), reste dans `kesh-core` jusqu'à ex-86-6 (epic de suite), qui la
  ramènera avec `PERIOD_MONTHS_FLAT_TAX_RATE` à une seule constante (ligne « Les taux forfaitaires (ex-86-6, associations) » du fichier d'epic, sortie par C-0-18). `SEUIL_DECOMPTE_ANNUEL`
  et `SEUIL_LIBERATION` (décompte annuel, libération de l'assujettissement : hors TDFN et taux forfaitaire, donc hors
  C-0-6) et les constantes de la méthode effective **restent** dans `kesh-core` avec leur registre. Alternative : la
  passer ici en mois `[1, 3, 6, 12]`, ce qui laisserait deux constantes divergentes dans la même crate jusqu'à ex-86-6.
  Réversible : oui. Sans effet sur le comportement.
- **C-1-3** (commun avec 86-1b) — **Code technique inconnu refusé à la création de l'activité** : la règle pure
  (`NumeroTechniqueInconnu`, `unknown_technical_id`, AC-8) est ici ; le refus `VAT_ACTIVITY_INVALID` en 86-1b. Le
  contrôle du XML le refuse (`checks.rs:479-486`), c'est une certitude. Alternative : l'admettre et laisser le XML
  échouer. Réversible : oui.
- **C-1-6** (commun avec 86-1b) — **`vat_net_rates.activity_id` en `RESTRICT`** : la suppression d'une activité non
  employée supprime ses taux par `vat_activities::delete_in_tx` (AC-12), appelée par la route de 86-1b, inscrits dans
  `vat_activity.deleted` ; aucune suppression muette par `CASCADE`. Réversible : non sans migration (choix de schéma),
  sans effet sur le comportement visible.
- **C-1-10** (commun avec 86-1b) — **Avertissement `VAT_NET_RATE_METHOD_MISMATCH`** : la règle pure (AC-10) est ici ;
  86-1b le pose au `PUT` et à la lecture des taux et l'inscrit à `vat_net_rate.set` ; jamais bloquant ; aucun
  avertissement sans réglage de l'année.
- **C-1-15** — **Nom `avertissements_taux_net` gardé** pour la règle pure de l'AC-10 : la validation P1 l'avait renommé
  `avertissements_methode_du_taux` en croyant que 86-3 posait le même nom ; 86-3 appelle cette fonction sous son nom
  d'origine et nomme la sienne `avertissements_taux_net_des_lignes` (fiche 86-3, AC-4). Le renommage est annulé.
  Réversible : oui.
- **C-1-17** (découpage, commun avec 86-1b) — **La proposition de codes (ancien AC-11) et la règle du code d'activité
  dans `valider_code` (ancien AC-12) vont à 86-1b**, bien que numérotées dans la plage AC-1 à AC-16 : c'est la coupe que
  la fiche 86-1 écrivait (§ *Dérogation*, temps 2 : « `proposer_codes` et la règle de `valider_code` y vont ») et
  l'arbitrage C-0-16 (« proposition et confirmation des codes » en 86-1b). Motif de fond : la règle `ActivityRequired`
  livrée sans la tolérance de la route (C-1-11) ni le champ `activityId` du corps rendrait, entre les deux stories, tout
  code de vente TDFN existant ni modifiable ni corrigeable, et toute création impossible ; `proposer_codes` n'a d'appelant
  que les routes de 86-1b et dépend d'un libellé lu au catalogue i18n. Alternative : la coupe à la lettre (AC-1 à 16),
  écartée pour l'état intermédiaire décrit. Réversible : oui.
- **C-1-18** (découpage ; mécanisme précisé en validation P1) — **Valeurs d'attente de `VatCodeFields.activity_id` dans
  les routes en attendant 86-1b** : `analyser` (construction unique, commune au `POST` et au `PUT`) pose `None` ; le
  `PUT` la remplace par `before.activity_id` après la lecture de `before` ; une activité posée par l'import d'une sauvegarde n'est jamais effacée par un `PUT` qui
  ne la connaît pas. 86-1b remplace ces valeurs par celles du corps. Alternative : `None` partout (perte silencieuse
  possible entre les deux stories). Réversible : oui. Sans effet visible.
- **C-1-19** (validation P1) — **Dérogation à la règle de splitting rétablie** : la fiche déclarait « cinq modules,
  seuil tenu » en comptant les crates seulement. Au décompte par module métier (CLAUDE.md : « modules métier de premier
  niveau » ; décision de l'orchestrateur pour 86-4a), la story en touche huit. Motif et contreparties : section
  *Dérogation à la règle de splitting*. Alternative : un second découpage (temps 1 / temps 2 en deux stories), écarté
  par la borne de dix stories (C-0-15) et par la fin de la cascade (C-0-18 : un signal de découpage se déclare,
  aucune story ne sort plus). Réversible : par décision du Project Lead seulement (validation P2).
- **C-1-20** (validation P3, reprise en P4 et en P5) — **Qui lit `find_for_activity_year`** : ni 86-3 (qui ne lit que
  `list_for_company_year`, saisie : « seule lecture des taux nets ») ni 86-5a1 ; **86-1b**, pour la valeur « avant »
  qu'exige `vat_net_rate.set` (« avant ou `null` ») de son AC-8 : le `PUT` lit le
  taux de l'année avant `upsert_in_tx`, sous le verrou de société, dans la même transaction (86-1b n'a pas de lecture d'un
  seul taux par route) ; le « avant » de `vat_net_rate.deleted` est le taux que rend `delete_in_tx` (validation P5 : une
  seule source par entrée d'audit). La P3 l'avait écrite « sans appelant », ce qui aurait laissé 86-1b sans lecture nommée de l'état
  avant. AC-13 et ses mutations la tiennent (filtre `company_id`). Alternative : `upsert_in_tx` rend aussi l'ancien
  taux (aucune seconde requête). Réversible : oui, sans effet sur le comportement.
- **Q-1-1** — Un **taux net d'une année antérieure à 2025** (TDFN à deux taux au plus, XML `netTaxRateMethod` non
  servi) : *réponse retenue en attendant* — admis sans avertissement (pas de certitude ; le XML de ces années n'est pas
  servi par Kesh).
- **Q-1-2** — Un **code technique `T…` au taux forfaitaire** : la norme (tableau 15) ne distingue pas ; *réponse
  retenue* — le contrôle du taux technique s'applique quelle que soit la méthode (AC-9).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — **Découpage (C-0-16)** — fiche née de la fiche 86-1 (`86-1-activites-taux-nets-serveur.md`, désormais
  `split`), dont l'historique reste au Change Log : création le 2026-12-10 ; **validation P1** (complète) 0 CRITICAL,
  0 HIGH, 6 MEDIUM, 9 LOW, tous de la fiche d'origine ; **validation P2** (ciblée sur la P1) 0 CRITICAL, 0 HIGH,
  3 MEDIUM (dont deux **recyclés**, nés de la remédiation P1), 8 LOW, remédiés. Les deux défauts recyclés remplissent la
  contrepartie (2) de C-0-15 ; l'orchestrateur a décidé le découpage (C-0-16). Reprend les anciens AC-1 à AC-10 et
  AC-13 à AC-16 (renumérotés, table de correspondance), l'AC-25 en commun, et ce qui s'y rattache ; choix C-1-1, C-1-3,
  C-1-6, C-1-10, C-1-15, questions Q-1-1, Q-1-2 ; choix neufs du découpage C-1-17, C-1-18. Cinq modules : section
  « Dérogation à la règle de splitting » retirée. Aucune passe de validation n'a encore porté sur cette fiche telle
  que découpée. Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW — aucun n'est issu d'une
  remédiation d'une passe précédente (fiche d'origine et découpage). **MEDIUM** : (1) registre `CONSTANTES_A_CONFIRMER`
  de `kesh_vat::droit` nommant `SEUIL_TDFN_CHIFFRE_AFFAIRES` et `SEUIL_TDFN_IMPOT` alors que les constantes sont
  `…_CENTIMES` (test « le nom est une `pub const` » insatisfiable, ou satisfait par un préfixe) → noms exacts, unité de
  `valeur`, recherche `pub const {nom}:` ; (2) « cinq modules, seuil tenu » au seul décompte des crates (huit modules
  métier) → section *Dérogation à la règle de splitting* et C-1-19 (deux temps ordonnés) ; (3) C-1-18 placée sur des
  sites inexacts (`analyser` est une construction unique pour `POST` et `PUT`, sans `before` ; `VatCodeFields {` ×3 et non
  ×2 au dépôt de tests ; trois littéraux `VatCode {` omis) → mécanisme et six sites écrits. **LOW remédiés** (9) : balayage du test du registre (bloc de doc contigu) ; numéros de
  ligne de `backup.rs` (`:132`, `:179-303`) ; compteurs d'audit attendus (94) ; liste des comptes de lignes de
  `exports_global_e2e` et colonne `activity_id` en dernier ; `VatMethod::from_str` (DRY) ; C-1-1 dit pourquoi
  `SEUIL_DECOMPTE_ANNUEL` et `SEUIL_LIBERATION` restent ; verrou de société des dépôts ; fenêtre sans garde de gel
  jusqu'à 86-5a ; tête de l'Epic 85 relue. Axes : découpage sans perte ni doublon (comparé à la fiche d'origine),
  C-1-17 et C-1-18, P1–P8, constantes de droit, modules. Statut `drafted` (3 MEDIUM : une passe ciblée suit).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée, une lentille : le commit de la validation P1) :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW. **MEDIUM (recyclé, né de la remédiation P1 du MEDIUM 2)** : la section
  *Dérogation à la règle de splitting* et C-1-19 reprenaient la contrepartie (2) de C-0-15 (« découpage rétabli,
  l'orchestrateur retire une autre story » ; « réversible : l'orchestrateur peut préférer le découpage ») alors que
  C-0-18 a clos la cascade (un signal se déclare, aucune story ne sort, deux temps strictement séparés, chacun avec sa
  revue de code complète), et motivaient la dérogation par un argument sur les modules, que C-0-15 exclut → section
  récrite (motif C-0-15 et C-0-18, revue de code complète par temps, signal déclaré), C-1-19 et la note des tâches
  alignées. **Signal de découpage déclaré** (un défaut recyclé) : C-0-18, aucune sortie, deux temps stricts.
  **LOW remédiés** (5) : lignes de `update_vat_code` (`:722-724`, `:725-727`, `:758` au lieu de `:728-758`) ; inventaire
  des sites non résolus (valeurs d'attente de `analyser` et `update_vat_code` ici, lecture du corps en 86-1b) ; doc des
  seuils dérivés de `kesh-core` sans « à confirmer » (une seule liste vivante) ; ordre des verrous de
  `vat_activities::delete_in_tx` (activité `FOR UPDATE`, puis taux, puis activité) ; renvois « 86-5a » et « 86-6 »
  précisés selon `done/86-5a-split.md` et C-0-18 (86-5a1, 86-5a2, ex-86-6 epic de suite). Remédiations P1 vérifiées au
  code : registre `…_CENTIMES` et recherche `pub const {nom}:` (`vat_settings_tests.rs:174`), six sites `VatCodeFields {`
  / `VatCode {`, `backup.rs:132-133`, `:179-303`, compteurs d'audit (107, 93, 14, 0), `exports_global_e2e.rs:1093-1124`,
  `DEC_5_2`, `jurisdiction` en dernière colonne, `VatMethod::from_str` (`vat_codes.rs:149`). Statut `drafted`
  (1 MEDIUM : une passe suit).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée, une lentille : la remédiation de la validation P2,
  commit `fa74dfcd0`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation. **MEDIUM** (fiche d'origine : reprise
  de 86-3 P4 restée non appliquée, `reprises-croisees.md`, « 86-1a (l. 440/485) : 86-3 ne lit pas
  `find_for_activity_year` ») : les Dépendances et AC-13 faisaient lire `find_for_activity_year` par 86-3 et 86-5a1 ;
  86-3 ne lit que `list_for_company_year` (86-3, saisie : « seule lecture des taux nets »), 86-5a1 non plus (grep
  `find_for_activity_year` sans résultat dans sa fiche) → lignes 86-3 et 86-5a1 corrigées, AC-13 reformulé
  (`find_for_activity_year` gardée, sans appelant connu, C-1-20). Pas de défaut recyclé. **LOW remédiés** (3) : « validation
  P2 » retiré du texte normatif d'AC-7 ; AC-14.5 : `kesh-db/tests/common/mod.rs:229` ne porte pas `vat_return_documents`
  (retiré de la liste, sites du grep relevés) ; C-1-1 : « ligne 86-6 » → « ligne ex-86-6 » du fichier d'epic (libellé
  réel : « Les taux forfaitaires (ex-86-6, associations) »). **Remédiations P2 vérifiées au code** : `update_vat_code`
  (`routes/vat_codes.rs:722` lecture de `before`, `:725-727` contrôle de version, `:758` `update_in_tx`) ; `analyser`
  (`:268`, appelée `:668` et `:717`) ; construction de `VatCodeFields {` (`:377`, `repositories/vat_codes.rs:578`,
  `tests/vat_codes_repository.rs:36`) et de `VatCode {` (`routes/vat_codes.rs:1045`, `routes/contrepartie_tva_tests.rs:45`,
  `tests/vat_form_repository.rs:814`) : six sites, comme AC-11 ; inventaire `deductible_pct` (routes, dépôt, CSV) : aucun
  site oublié par « Résolus ici / par 86-1b / angles morts » ; `ActivityId::parse` (`kesh-vat/src/model.rs:256`),
  `TECHNICAL_ACTIVITY_IDS` (`checks.rs:30`), `PERIOD_MONTHS_FLAT_TAX_RATE` (`checks.rs:65`), `CONSTANTES_A_CONFIRMER`
  (`kesh-core/.../vat_settings.rs:289`), `SEUIL_TDFN_*` (`:258`, `:262`), `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` (`:229`) ;
  `impl FromStr for VatMethod` (`kesh-core/.../vat_codes.rs:149`) ; `vat_settings_tests.rs:174` (`pub const {nom}`, sans
  deux-points, comme cité) ; `backup.rs:132-133` (`vat_codes`, `vat_years`) ; `migrations_upgrade_path.rs:49, 68, 274`
  (`total - 73`) ; `exports_global_e2e.rs:1120` (`vat_years.csv`, dans la plage citée) ; `csv_tables.rs:118` (`DEC_5_2`).
  Registre : C-0-15 (`epic-86-choix-autonomes.md:84`), C-0-18 (`:110`, fin de la cascade), C-0-23 (`:135`, C-1-19 et
  le signal déclaré en P2) : cohérents avec la section *Dérogation* et C-1-19. Renvois « 86-5a » de `done/86-5a-split.md`
  appliqués (86-5a1 et 86-5a2 aux lignes Bloque, Dépendances, Sites non résolus). Recompte, sources lues : `ls
  crates/kesh-db/migrations/*.sql` = 107 = `grep -c '^| \`20'` = la somme `tracked-by-sqlx` 93 + `yes` 14 + `no` 0 ; le
  total « 107 » du titre de la table d'audit est juste ; après la migration, 108 et 94 (AC-5). Signal de découpage :
  aucun (le MEDIUM n'est pas recyclé). **Axes exercés** : chaque remédiation P2 relue au code (lignes citées) ; propagation
  par la valeur (`86-5a`, `86-6`, `find_for_activity_year`, `ex-86-6`, `validation P2`) ; reprises croisées visant 86-1a
  (`reprises-croisees.md`, toutes les sections « 86-1 » et « 86-1a », une seule non appliquée, ci-dessus) ; cohérence
  avec le registre, `done/86-5a-split.md`, les fiches 86-1b, 86-3, 86-5a1, 86-5a2, le fichier d'epic ; recompte des
  migrations et des statuts d'audit. **Axes non exercés** : aucune compilation ni test (lentille de validation) ;
  T0 ; droit (OTVA 2026) ; AC-1 à AC-5 hors compteurs ; AC-8 à AC-10 et leurs tests au-delà des renvois. Statut `drafted`
  (1 MEDIUM remédié : une passe suit).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée, une lentille : la remédiation de la validation P3,
  commit `6fce73378`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW** avant remédiation. **MEDIUM (recyclé, né de la remédiation
  P3)** : C-1-20 et AC-13 déclaraient `find_for_activity_year` « sans appelant connu » et invoquaient « une route
  `…/net-rates/{year}` (86-1b) » ; or 86-1b n'a pas de lecture d'un seul taux par route (tableau des routes : `GET
  …/net-rates`, `PUT` et `DELETE …/net-rates/{year}`), mais son AC-8 exige la valeur « avant » de `vat_net_rate.set`
  (« avant ou `null` ») et de `vat_net_rate.deleted`, sans nommer de lecture ; `upsert_in_tx` et `delete_in_tx` ne disaient
  pas ce qu'ils rendent. Remédié : AC-13 nomme 86-1b comme lecteur de `find_for_activity_year` (sous le verrou de société,
  même transaction), `upsert_in_tx` rend le taux écrit, `delete_in_tx` le taux supprimé (`NotFound` sans taux) ; C-1-20
  réécrit ; ligne 86-1b des Dépendances ; tests du dépôt complétés. **LOW remédié** (1) : AC-14.5 citait `pre_upgrade_backup/tests.rs:56`
  (commentaire ; l'entrée est à `:65`) et laissait sans destin les autres sites du grep (`backup.rs`, squash, `exports/global.rs`,
  `csv_tables.rs`, `vat_returns.rs`, `vat_returns_schema.rs`, `admin_backup/import.rs:121`) : écrits. **Remédiations P3
  vérifiées** : 86-3 l.198 (« seule lecture ») et 86-5a1 (`list_for_company_year`, l.131, l.444 ; aucun `find_for_activity_year`) ;
  `onboarding_audit_e2e.rs:2136`, `migrations_fresh_install.rs:63`, `common/mod.rs:229` ; fichier d'epic l.136 (libellé
  « Les taux forfaitaires (ex-86-6, associations) ») ; `ls crates/kesh-db/migrations/*.sql | wc -l` = 107 ; reprises croisées
  visant 86-1a (P3 : appliquée ; 86-5a2 P1 « 86-5a » → « 86-5a2 » : plus de « 86-5a » nu hors Change Log). Signal de
  découpage : **déclaré** (un défaut recyclé, né de la remédiation P3), sans sortie de story (C-0-18) ; la séparation
  stricte des deux temps est confirmée. Statut `drafted` (1 MEDIUM, remédié en documentation : une passe suit).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée, une lentille : la remédiation de la validation P4,
  commit `d897cb79b`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** avant remédiation. **Remédiations P4 vérifiées** : le patron
  de `put_year` (`routes/vat_settings.rs:857-861`, `(Some(b), Some(v)) if b.version == v`, `(None, None)`, sinon
  `OptimisticLockConflict`) ; `vat_codes.rs:203` (`find_by_ids_for_company`, générique) ; `pre_upgrade_backup/tests.rs:65`
  (entrée, `:56` commentaire) ; `admin_backup/import.rs:121` (tables à pièces sur disque) ; 86-1b : routes (l.199-201),
  `404 NOT_FOUND` d'un `DELETE …/net-rates/{year}` sans taux (l.255), AC-8 (l.318-319) — cohérents avec `NotFound` et le
  retour des deux fonctions. **LOW remédiés** (4) : (1) AC-13 et C-1-20 donnaient deux sources au « avant » de
  `vat_net_rate.deleted` (`find_for_activity_year` et le retour de `delete_in_tx`) : une seule, le retour de
  `delete_in_tx` ; `find_for_activity_year` sert `vat_net_rate.set` (AC-13, C-1-20, ligne 86-1b des Dépendances) ;
  (2) AC-14.5 omettait `tests/exports_global_e2e.rs` du destin des sites du grep (traité par AC-14.4) : ajouté ;
  (3) tests du dépôt : `delete_in_tx` d'une année sans taux → `NotFound` ajouté ; (4) reprise croisée « Depuis 86-5a1 P1 »
  non appliquée : la forme `"200, 220, …"` de `CHIFFRES_FORMULAIRE_SIMPLE` (ligne ajoutée par 86-5a1) écrite à la règle
  des constantes tableau (AC-6). Valeurs grepées dans la fiche : `vat_net_rate.deleted`, `exports_global_e2e`,
  `NotFound`, `CHIFFRES_FORMULAIRE_SIMPLE`. Aucun défaut recyclé au-dessus de LOW ; aucun signal de découpage neuf.
  Remédiations en documentation seule. **Statut `ready-for-dev`** (0 finding au-dessus de LOW).
