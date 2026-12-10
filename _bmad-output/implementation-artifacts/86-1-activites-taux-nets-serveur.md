# Story 86-1 : Activités et taux nets, côté serveur

Status: drafted

<!-- Fiche écrite le 2026-12-10 par l'agent de fiche (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : 86 — TDFN et taux forfaitaires (TVA-6 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`). **Branche** : `story/86-1-activites-taux-nets-serveur`,
partie de `epic/tva-6-tdfn`. **Issue** : aucune fermée ; une issue de limite **ouverte** par le développement (tâche 11).
**Migration** : **oui**, la seule de l'epic (`20261218000001_vat_activities.sql`), DDL seul, non breaking.
**Dépend de** : Epic 81 (codes, équivalences, réglages par année — sur la branche), Epic 83-5a (crate `kesh-vat`, sur la
branche). **Bloque** : 86-2, 86-3, 86-5a, 86-6, 86-8 (et 86-4 par 86-3).

## Story

En tant qu'**Administrateur d'une société au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire**,
je veux **déclarer les activités de ma société, le taux net que l'AFC applique à chacune pour chaque année, et des
codes TVA d'activité, dont Kesh me propose les noms et les équivalences**,
afin que **les ventes puissent porter l'activité dont le taux s'applique, et que le formulaire et le XML eCH-0217
(`simpleTaxRateMethod`) puissent se calculer par activité dans les stories suivantes**.

## Contexte

La conception (§ 1.1, § 1.4) pose deux tables neuves et une colonne : `vat_activities` (le numéro d'activité à cinq
chiffres de l'élément `activityID` d'eCH-0217, ou un code technique `T…`), `vat_net_rates` (le taux de l'année tel que
l'AFC l'applique) et `vat_codes.activity_id` (le code d'activité). « Un code n'est pas un taux » : le code d'activité dit
l'activité et le **taux légal affiché** sur la facture (`rate_category`) ; le taux net se lit dans `vat_net_rates` pour
l'année de la ligne. Le jeu suisse n'a aucun code de vente valide en TDFN (`codes-tva-final.md` : « Codes TDFN : définis
par l'Epic 86 »).

Cette story pose **le socle serveur** : schéma, entités, dépôts, règles pures, routes, sauvegarde, audit,
documentation de l'API, et le module de droit `kesh_vat::droit` (C-0-6). Elle ne calcule **aucun** chiffre du
formulaire (86-5a), n'avertit ni des parts ni de la caducité (86-3, route `…/shares`), ne gèle aucun taux
(`VAT_NET_RATE_FROZEN`, 86-5a), et n'a pas d'écran (86-2).

**Droit retenu** (`droit-tva.md` § 1, 1.1, 9.1 ; art. 37 LTVA, art. 86 OTVA ; eCH-0217 § 5.3.11 et tableau 15) :
- TDFN : contre-prestations **TVA comprise** × taux autorisé ; plusieurs taux depuis 2025 ; taux propre exigé pour une
  activité au-delà de **10 %** du chiffre d'affaires imposable (art. 86 al. 1 OTVA) ; un taux devient caduc au début de
  la **quatrième** période sous ce seuil (art. 86 al. 4 OTVA). Ces deux nombres sont des constantes de
  `kesh_vat::droit`, **à confirmer** (état 2025).
- `activityID` : cinq chiffres, ou un code technique `T` + quatre chiffres ; les codes techniques `T0001`–`T0020` ont un
  taux **fixé par la norme** (`kesh_vat::checks::TECHNICAL_ACTIVITY_IDS`), et un code technique inconnu est refusé par
  le contrôle du XML : deux certitudes, donc deux refus.
- Le taux est **annuel** (C-0-7) : le changement de taux en cours de période (art. 81 al. 2 OTVA) n'est pas modélisé —
  limite, issue ouverte par cette story.

**Taille et splitting** (§ *Règle de splitting préventif*) : voir § *Dérogation à la règle de splitting* plus bas
(six modules : `kesh-vat`, `kesh-core`, `kesh-db`, `kesh-api`, catalogues i18n, `docs/`). Dérogation acceptée par
l'orchestrateur (C-0-15), avec ses deux contreparties.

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
l'activité : la suppression d'une activité supprime ses taux **explicitement**, dans la transaction de la route,
qui les inscrit à l'audit (C-1-6). Bornes et années comme `chk_vat_years_year`
(`20261203000003_vat_settings.sql:79`).

**AC-4 — `vat_codes.activity_id`.** Un seul `ALTER TABLE vat_codes` : `ADD COLUMN activity_id BIGINT NULL COMMENT
'Activité dont le taux net s''applique (code d''activité) ; NULL hors TDFN et taux forfaitaire'`, `ADD CONSTRAINT
fk_vat_codes_activity FOREIGN KEY (activity_id) REFERENCES vat_activities(id) ON DELETE RESTRICT`, `ADD INDEX
idx_vat_codes_activity (activity_id)`. **Aucun `CHECK`** sur la règle du code d'activité : elle vit dans `kesh-core`
(AC-12), comme toutes les règles de `valider_code`. Un code existant reçoit `NULL` (aucune écriture de données).

**AC-5 — Accompagnement de la migration** (§ *Migration breaking policy*) :
1. **P5** — ligne à `docs/migrations-idempotence-audit.md`, **dans le tableau**, à sa place chronologique (après
   `20261211000001`, et après les migrations de l'Epic 85 si elles sont dans la branche, C-0-1), verdict
   `tracked-by-sqlx`, sur le modèle de la ligne `20261211000001` (`:129`). En-tête `## Table d'audit (N migrations)`, ligne
   `Total` (avec « + 1 Story 86-1 ») et compteur `tracked-by-sqlx` **recomptés depuis le tableau**
   (`ls crates/kesh-db/migrations/*.sql | wc -l` et `grep -c '^| \`20' docs/migrations-idempotence-audit.md` égaux ;
   **107** fichiers et **107** lignes à la tête lue (`403b05fe3`), **108** avec la nôtre, plus les migrations des
   Epics 85 (`20261214000001_vat_documents`), 84 bis (`20261215000001_vat_return_payment`) et 87
   (`20261216000001_vat_instalments`) que la branche aura reprises à l'étape 0 : tous ces horodatages précèdent le nôtre,
   qui reste le dernier — l'ordre se contrôle quand même à l'intégration).
2. **P6** — `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` lancé, chaque site inspecté et listé au Dev
   Agent Record ; `crates/kesh-db/tests/migrations_upgrade_path.rs:154-181` : l'assertion `total == 107` (codée en dur,
   couplage assumé) passe à la valeur recomptée (108 seule ; plus si d'autres epics sont repris), **et le soustracteur
   `total - 73` (`:49`, `:68`, `:274`, `:277`, message d'assertion et commentaires) monte du même pas** (74 pour 108),
   de sorte que la frontière `total - N` reste **34** ; ligne de généalogie « Story 86-1 : 73 → 74, frontière inchangée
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
  confirmer** de ce module — **cinq** : `SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE` (art. 86),
  `SEUIL_TDFN_CHIFFRE_AFFAIRES`, `SEUIL_TDFN_IMPOT`, `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` ; les deux durées confirmées
  (`PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE`, et toute constante confirmée que 86-5a, 86-6 ou
  86-8 ajoutera) n'y figurent **pas** et leur doc dit « Confirmée », jamais « à confirmer » ; la doc du registre reprend
  l'avertissement de `vat_settings.rs:275-288` (valeurs aussi écrites en toutes lettres dans des textes : clés i18n
  `vat-settings-warning-net-tax-rate-too-early`, manuel) ;
- la doc du module dit que les constantes que 86-5a, 86-6 et 86-8 ajoutent viennent ici, et que la périodicité du
  taux forfaitaire (aujourd'hui `PERIODICITES_TAUX_FORFAITAIRE` dans `kesh-core` et `PERIOD_MONTHS_FLAT_TAX_RATE`,
  `checks.rs:65`, divergentes) y sera ramenée par 86-6.

Tests (dans `droit.rs`, `mod tests`) : une valeur attendue par constante (assertion littérale, une par test) ; chaque
`nom` du registre est une `pub const` de `droit.rs` dont la doc contient « à confirmer » (patron de
`vat_settings_tests.rs:155-180`, `include_str!("droit.rs")`) ; chaque `valeur` du registre égale `to_string()` de la
constante nommée (table de correspondance écrite dans le test, une ligne par entrée — un nom sans ligne fait rougir ;
une constante tableau se rend par ses éléments joints par `", "`, `[3, 12]` → `"3, 12"`, forme que 86-6 emploie pour
`PERIODICITES_TAUX_FORFAITAIRE`, un tableau n'ayant pas de `to_string()`) ;
aucune constante documentée « à confirmer » n'est absente du registre (balayage du source).

**AC-7 — `kesh-core` lit, sans second littéral.** Dans `vat_settings.rs` :
- `PERIODES_MIN_EFFECTIVE_AVANT_TDFN`, `PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE` deviennent
  `pub use kesh_vat::droit::{…};` (les sites d'appel `vat_settings.rs:972-984, 1127` ne changent pas) ;
- `SEUIL_TDFN_CHIFFRE_AFFAIRES` et `SEUIL_TDFN_IMPOT` restent des `pub const …: Decimal` de même nom, **dérivés** par
  une `const fn centimes_en_francs(c: u64) -> Decimal` (fondée sur `Decimal::from_parts(lo, mid, 0, false, 2)` ;
  dépassement de 64 bits impossible par le type) ; aucun `5_024_000` ni `108_000` ne reste en code de production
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
`accounting/mod.rs`) :
- `pub fn valider_activite(numero: &str, libelle: &str) -> Result<(), VatActivityRuleError>` :
  - le numéro se lit par **`kesh_vat::ActivityId::parse`** (`crates/kesh-vat/src/model.rs:256-268`, DRY : aucune
    seconde expression de la forme) → `NumeroInvalide` ;
  - un numéro technique (`is_technical`) absent de `TECHNICAL_ACTIVITY_IDS` → `NumeroTechniqueInconnu` (C-1-3) ;
  - libellé vide après `trim` → `LibelleRequis` ; plus de 128 caractères → `LibelleTropLong` ;
  - aucune autre règle (pas de liste de numéros « officiels » : Kesh ne la connaît pas).
- `VatActivityRuleError::champ()` rend `activityNumber` ou `label`, et `raison()` un code stable (`invalid_format`,
  `unknown_technical_id`, `label_required`, `label_too_long`) porté par `details.reason`.

**AC-9 — Taux net, règle pure** (même module) :
- `pub fn valider_taux_net(numero: &ActivityId, rate: Decimal, method: &str) -> Result<VatMethod, VatNetRateRuleError>` :
  méthode ∈ {`net_tax_rate`, `flat_rate`} (`effective` et toute autre chaîne → `MethodeInvalide`) ; taux `> 0`,
  `≤ 100`, au plus deux décimales **significatives** (`2.50` et `2.500` sont admis, `2.555` refusé : le taux est
  normalisé avant le contrôle, et la colonne `DECIMAL(5,2)` n'arrondit donc jamais en silence) → `TauxHorsBornes` /
  `TauxTropPrecis` ; **code technique** : le taux (en centièmes,
  `TaxRate::from_hundredths`) doit égaler celui de la norme → sinon `TauxTechniqueDifferent { attendu }` ;
- la lecture du taux d'un code technique passe par une fonction neuve de `kesh-vat`,
  `pub fn technical_rate(id: &ActivityId) -> Option<TaxRate>` (`checks.rs`, à côté de `TECHNICAL_ACTIVITY_IDS`),
  **réutilisée** par le contrôle métier existant (`checks.rs:475-501`, qui cesse de refaire la recherche) — un seul
  accès à la table ;
- `TauxTechniqueDifferent` se traduit en `400 VAT_NET_RATE_TECHNICAL_MISMATCH`, les autres en `400 VAT_NET_RATE_INVALID`
  (`details.field`, `details.reason` : `method_invalid`, `rate_out_of_range`, `rate_too_precise`).

**AC-10 — Avertissement de méthode** (même module, pur) : `pub fn avertissements_taux_net(method: VatMethod,
methode_de_l_annee: Option<VatMethod>) -> Vec<AvertissementTauxNet>` — **publique** : 86-3 l'appelle sous ce nom
(`vat_activities::avertissements_taux_net`, AC-4 de 86-3) depuis sa propre fonction de saisie,
`avertissements_taux_net_des_lignes` (`vat_lines.rs`), qui porte un nom distinct (C-1-15) : `VAT_NET_RATE_METHOD_MISMATCH` quand l'année porte
un réglage (`vat_years`) dont la méthode diffère de celle du taux (y compris une année `effective`) ; aucun
avertissement sans réglage pour l'année. **Jamais bloquant.** (Les autres avertissements de l'epic sont de 86-3.)

**AC-11 — Proposition de codes, pure** (même module) :
`pub fn proposer_codes(activite: &ActiviteExistante, categories: &[String], codes: &[CodeExistant], contexte:
&ContexteProposition<'_>) -> PropositionDeCodes`, où `categories` sont les catégories **canoniques** des taux `CH` de la
société, `codes` les codes de la société — type **neuf `CodeExistant`** (`id`, `code`, genre, chiffre, catégorie,
juridiction, `activity_id`, méthodes, actif, équivalences `(méthode, id)`), **distinct** de `CodeLu` de `vat_lines.rs`
(sans identifiant ni nom, lu par la saisie ; 86-3 y ajoutera `activity_id` pour son propre besoin) — et `contexte` porte
(a) `flat_rate_admis: bool` (la société est une association : `est_association`, le même contrôle que les réglages
par année, `routes/vat_settings.rs:402-412`, fonction privée aujourd'hui, passée en `pub(crate)` pour être appelée sans
seconde requête écrite (DRY), conception § 1.4 : « le taux forfaitaire n'est proposé qu'aux sociétés de
type `Association` ») et (b) `libelle_du_code: &dyn Fn(&str) -> String` (le libellé proposé pour un libellé d'activité,
fourni par la route depuis le catalogue i18n, ci-dessous). Elle rend, pour chaque catégorie parmi `normal`, `reduced`,
`special` **présente** dans `categories` (C-1-4) :
- un code proposé : code court `ACT<numéro>` + suffixe (`""`, `RED`, `HEB` ; au plus 11 caractères pour 16 admis),
  libellé `libelle_du_code(<libellé de l'activité>)` **tronqué à 128 caractères** (`LABEL_MAX_LEN`, le contrôle de
  `analyser` : un libellé d'activité de 128 caractères précédé de « Ventes — » dépasse la limite, et la proposition
  ne doit jamais être refusée à la confirmation sans que l'utilisateur ait rien changé), genre
  `sale`, chiffre `None`, catégorie, méthodes {`net_tax_rate`, `flat_rate`}, `activity_id`, part déductible 100 ;
  `selected = true` pour `normal`, `false` pour les deux autres ; `codeTaken = true` si le code court existe déjà dans
  la société (comparaison insensible à la casse ASCII et aux espaces de bord, comme `code_exists_in_tx`) ;
- l'équivalence `effective → <code de vente suisse>` sur le code proposé, et les équivalences
  `net_tax_rate → <code proposé>` et — **si `flat_rate_admis`** (C-1-13) — `flat_rate → <code proposé>` sur ce code de vente
  (une société qui n'est pas une association ne se voit proposer aucune équivalence `flat_rate`, comme 86-6 AC-16 le
  suppose ; le **code** proposé reste valide pour les deux méthodes, donnée modifiable) — **seulement** s'il existe
  **exactement un** code candidat : actif, genre `sale`, chiffre `None`, même catégorie, juridiction `CH`, sans
  activité, valide pour `effective` et non valide pour la méthode visée ; zéro ou plusieurs candidats → aucune
  équivalence proposée, `equivalenceCandidates` liste les ids (C-1-5 ; « un appariement propose, il ne crée jamais ») ;
- une équivalence inverse déjà portée par le candidat pour la méthode → non proposée, rendue en
  `existingEquivalences[{ method, codeId }]` (jamais remplacée).

La fonction ne lit **aucun nom** de code du jeu suisse : le candidat se trouve par genre, chiffre, catégorie,
juridiction et activité. Les trois noms de catégorie et les trois suffixes sont une table nommée
`CATEGORIES_PROPOSEES: [(&str, &str); 3]` documentée (C-1-4).

**Libellé localisé** (C-1-12) : le préfixe « Ventes — » n'est pas un littéral de la règle pure ; la route le lit au
catalogue (`state.i18n.format(&locale, "vat-activity-proposed-code-label", Some(&args))`, `args` portant `label`) dans la
**langue comptable** de la société (`Locale::from(company.accounting_language.as_str())`, comme
`routes/bank_accounts.rs:1433`), et **retire les marques d'isolation** que Fluent pose autour d'une variable
(`.replace(['\u{2068}', '\u{2069}'], "")`, comme `opening_entry_description`, `bank_accounts.rs:1194-1207`) : le
libellé est stocké à la confirmation, et ces deux caractères invisibles compteraient dans les 128 et se recopieraient
dans les exports. Clé `vat-activity-proposed-code-label` aux **quatre** catalogues (`Ventes — { $label }`,
`Verkäufe — …`, `Vendite — …`, `Sales — …`). Une seule fonction de la route fabrique ce libellé (passée en
`libelle_du_code`, DRY). Le libellé proposé est une donnée que l'utilisateur renomme ; le serveur n'y revient jamais.

**AC-12 — Code d'activité dans `valider_code`** (`crates/kesh-core/src/accounting/vat_codes.rs:326-362`) :
`VatCodeRules` reçoit `pub activity: bool` (le code porte une activité). Règles ajoutées, **dans cet ordre, après toutes**
les règles existantes (chiffre, catégorie, méthodes, part déductible : un code qui viole une règle ancienne rend le refus
ancien, comme avant) :
1. `activity` et (genre ≠ `sale` ou chiffre ≠ `None`) → `VatCodeRuleError::ActivityNotTaxableSale` (champ `activityId`) ;
2. `activity` et `methods` contient `effective` → `ActivityMethods` (champ `methods`) — méthodes ⊆ {`net_tax_rate`,
   `flat_rate`}, non vide par la règle existante ;
3. **sans** activité, genre `sale`, chiffre `None` et `methods` contient `net_tax_rate` ou `flat_rate` →
   `ActivityRequired` (champ `activityId`) : une vente imposable valide en TDFN ou au taux forfaitaire ne se calcule
   que par son activité (certitude ; ⚠️ changement de contrat, C-1-7). Cette règle est **pure** : la **tolérance** d'un
   code déjà dans ce cas (`PUT` qui ne l'élargit pas) est celle de la route, AC-17 et C-1-11 ; et la règle ne vaut que
   pour un code de juridiction `CH` (la juridiction n'est pas dans `VatCodeRules` : c'est la route qui l'écarte pour un
   autre code, AC-17 et C-1-16 — sinon un code étranger serait à la fois tenu de porter une activité et empêché d'en
   porter une par `ActivityNotSwiss`) ;
4. la catégorie obligatoire et la part déductible 100 sont **déjà** tenues par `categorie_exigee` (`(Sale, None)` →
   catégorie exigée, `:315`) et `DeductibleNotAllowed` (`:355`) : aucune règle neuve, un test chacune pour un code
   d'activité.

La juridiction `CH` d'un code d'activité ne se lit pas dans `VatCodeRules` (pure, sans juridiction) : elle se contrôle
dans `controler_en_base` de la route (AC-17), par une fonction pure neuve
`pub fn activite_admise(juridiction: Juridiction) -> Result<(), VatCodeRuleError>` (`ActivityNotSwiss`, champ
`activityId`). Le refus de ces règles reste le refus existant des règles de code : **`400 VALIDATION_ERROR` qui nomme le
champ** (`champ(e.champ(), e)`, `routes/vat_codes.rs:340-347`) — le code `VAT_CODE_ACTIVITY_RULES` du fichier d'epic
**n'est pas créé** (C-1-2). `JEU_SUISSE` reste valide (aucun code `(sale, None)` valide hors `effective` :
`vat_codes.rs:429-456`) ; `CodeDuJeu::rules()` (`:387`) pose `activity: false`. Les cinq littéraux de `VatCodeRules`
(`routes/vat_codes.rs:340`, `vat_codes.rs:388, 797`, `tests/textes_coherents.rs:5028, 5178`) reçoivent le champ.

### C. Persistance (`kesh-db`)

**AC-13 — Entités** (`crates/kesh-db/src/entities/vat_activity.rs`, exportées par `entities/mod.rs`) : `VatActivity`
(`sqlx::FromRow`, sans `Serialize`, comme `VatCode`, `entities/vat_code.rs:23-27`), `VatNetRate` (`method` lu en
`String`, `fn method() -> Option<VatMethod>`, `rate: Decimal`, `granted_on: Option<NaiveDate>`), `VatActivityFields`,
`VatNetRateFields`. `VatCode` reçoit `pub activity_id: Option<i64>` et `VAT_CODE_COLS`
(`repositories/vat_codes.rs:38-40`) la colonne ; `VatCodeFields` (`entities/vat_code.rs:97-107`) reçoit
`activity_id: Option<i64>`, écrite par `create_in_tx` (`:268-303`) et `update_in_tx` (`:306-350`) ;
`install_swiss_set_in_tx` laisse `NULL`. Les constructions de `VatCodeFields` (`routes/vat_codes.rs`,
`repositories/vat_codes.rs`, `tests/vat_codes_repository.rs` ×2) reçoivent le champ.

**AC-14 — Dépôt des activités** (`crates/kesh-db/src/repositories/vat_activities.rs`) : `list_by_company(executor,
company_id, include_inactive)` — **générique en `Executor`** (86-3 la lit dans sa transaction), `find_by_id_for_company(executor, company_id, id)`, `create_in_tx`, `update_in_tx`
(verrou optimiste, `NotFound`, `OptimisticLockConflict`, patron de `vat_codes::update_in_tx`), `delete_in_tx`
(verrou optimiste ; supprime d'abord ses taux nets, rend l'activité et les taux supprimés pour l'audit),
`number_exists_in_tx(tx, company_id, numero, except_id)`, et la **liste close des emplois** :
`pub const EMPLOIS: &[(&str, &str)] = &[("vat_codes", "activity_id")]`,
`pub const CLES_QUI_NE_SONT_PAS_DES_EMPLOIS: &[(&str, &str)] = &[("vat_net_rates", "activity_id")]`,
`references_of_in_tx(tx, activity_id)` (patron de `vat_codes.rs:41-60, 416-433`). Garde neuve
`toute_cle_vers_vat_activities_est_triee` (patron de `tests/vat_codes_repository.rs:62`, lecture de
`information_schema.KEY_COLUMN_USAGE`).

**AC-15 — Dépôt des taux nets** (`crates/kesh-db/src/repositories/vat_net_rates.rs`) :
`list_for_activity(executor, company_id, activity_id)` (année décroissante), `find_for_activity_year(executor,
company_id, activity_id, year)` et `list_for_company_year(executor, company_id, year)` — **les deux lectures dont 86-3 et
86-5a ont besoin** (« le taux net d'une activité pour une année » ; tous les taux d'une année, une requête) —, génériques
en `Executor` comme `find_by_ids_for_company` (`vat_codes.rs:203`) ; `upsert_in_tx(tx, company_id, activity_id, year,
&VatNetRateFields, expected_version: Option<i32>)` (création sans version, remplacement avec version égale ; sinon
`OptimisticLockConflict` — patron de `put_year`, `routes/vat_settings.rs:857-861`) ; `delete_in_tx(tx, company_id,
activity_id, year, expected_version)`. Toute requête filtre `company_id` ; `company_id` d'un taux est celui de
l'activité lue sous verrou (test : une écriture avec une activité d'une autre société rend `NotFound`).

**AC-16 — Sauvegarde et export** :
1. `TABLES_TO_TRUNCATE` (`crates/kesh-db/src/backup.rs:27-140`) : `"vat_net_rates"` puis `"vat_activities"`, **après**
   `"vat_codes"` (`:129`) et avant `"vat_years"` (enfants → parents : `vat_codes` et `vat_net_rates` référencent
   `vat_activities`), commentaire de story ; `backup_inventory_matches_schema` vert.
2. `ABSENCES_ADMISES_EPIC_37` (`:180-299`) : `Absence::Table("vat_activities")`, `Absence::Table("vat_net_rates")`,
   `Absence::Colonne("vat_codes", "activity_id")`, migration `20261218000001`, commentaire : une sauvegarde antérieure se
   réimporte sans activité ni taux, codes sans activité. Test d'import d'une sauvegarde antérieure (patron de
   `tests/admin_full_import_e2e.rs:6772`, tables retirées) : import accepté, tables vides, `activity_id` `NULL`.
3. Aller-retour : une installation avec deux activités, trois taux et un code d'activité s'exporte et se réimporte à
   l'identique (`admin_full_export_e2e`/`admin_full_import_e2e`), FK respectées à l'import (ordre inverse de la liste).
4. Export CSV global (`crates/kesh-api/src/exports/global.rs:143-181`) : `vat_activities` et `vat_net_rates` ajoutées
   (données comptables : un autre logiciel relit l'activité d'une ligne), sérialiseurs dans
   `exports/csv_tables.rs` sur le patron de `serialize_vat_codes_csv` (`:1010`), qui reçoit la colonne `activity_id` ;
   la garde de `TABLES_HORS_EXPORT` reste verte. `exports_global_e2e` relu.
5. Autres listes de tables relues et complétées par le même grep que pour `vat_return_documents`
   (`grep -rln 'vat_return_documents' crates`) : `pre_upgrade_backup/tests.rs:56`, `tests/onboarding_audit_e2e.rs:2136`,
   `kesh-db/tests/common/mod.rs:229` (bases partielles), `migrations_fresh_install.rs` ; chaque site écrit au Dev Agent
   Record, avec « complété » ou « sans objet » et sa raison.

### D. Routes (`kesh-api`)

**AC-17 — `activityId` sur `vat-codes`** (`crates/kesh-api/src/routes/vat_codes.rs`) :
- **Tolérance de l'existant (C-1-11)** : au `POST`, tout refus de règle est levé (l'API ne crée que des codes `CH`,
  `create_vat_code`). Au `PUT`, un refus **`ActivityRequired` seul** n'est pas levé quand le code lu **est déjà** une
  vente sans chiffre et sans activité valide pour `net_tax_rate` ou `flat_rate`, et que les méthodes du corps parmi
  {`net_tax_rate`, `flat_rate`} sont **incluses** dans celles du code lu (le `PUT` ne rend le code valide pour aucune
  méthode de plus) ; et il n'est **jamais** levé pour un code lu d'une autre juridiction que `CH` (C-1-16 : la règle
  ne vaut que pour la classification suisse, `tva-internationale.md` § 7 ; un tel code ne peut porter d'activité,
  `ActivityNotSwiss`). Pour décider, `analyser` (`:268-394`) rend la **variante** `VatCodeRuleError` du refus de règle
  différé, non l'`AppError` déjà formée (aujourd'hui `.map_err(|e| champ(e.champ(), e))`, `:340-347`) :
  `ActivityNotTaxableSale` et `ActivityNotSwiss` nomment aussi `activityId`, le champ ne suffit pas à reconnaître
  `ActivityRequired` ; la conversion en `400 VALIDATION_ERROR` se fait au moment de lever. L'exception existante de
  désactivation seule (`ne_fait_que_desactiver`) reste la seule autre. Sans cette tolérance, un code que 81 a permis de
  valider en TDFN **employé par des lignes** deviendrait ni modifiable (libellé, équivalences) ni corrigeable (ses
  méthodes ne se changent plus : `409 VAT_CODE_IN_USE`) : seul le désactiver resterait. Le corps qui **ajoute** une de ces
  méthodes ou qui pose `activityId` sur un code non conforme reste jugé par les règles.
- `VatCodeBody` (`:189-211`) : `#[serde(default)] activity_id: Option<i64>` ; un nombre non positif → `400
  VALIDATION_ERROR` qui nomme `activityId` ; `VatCodeResponse` (`:118-158`) : `activityId` (nombre ou `null`, toujours
  présent) ; `Analyse.fields.activity_id` ; `valider_code` reçoit `activity: activity_id.is_some()`.
- `controler_en_base` (`:448-492`) : si `activity_id` est posé, l'activité est lue par
  `vat_activities::find_by_id_for_company` (absente ou d'une autre société → `400 VALIDATION_ERROR` « l'activité est
  introuvable », champ `activityId`) ; une activité **inactive** n'est admise que si le code la porte déjà (patron des
  équivalences « neuve », `:475-480`) ; puis `activite_admise(jurisdiction)` (AC-12).
- `change_le_sens` (`:745-748`) inclut `before.activity_id != a.fields.activity_id` : un code **employé** ne change pas
  d'activité (`409 VAT_CODE_IN_USE` ; message des quatre catalogues et de `errors.rs:5177-5189` complété : « … ni
  d'activité … » ; `docs/api-external.md:3071` de même).
- `ne_fait_que_desactiver` (`:404-425`) compare aussi `activity_id`.
- `snapshot` d'audit (`:495-…`) porte `activity_id`.
- `GET /vat-codes` rend `activityId` pour chaque code ; aucun filtre neuf.

**AC-18 — Routes des activités** (fichier neuf `crates/kesh-api/src/routes/vat_activities.rs`, déclaré dans
`routes/mod.rs`) — corps lus par `impl_validation_extractor!` (`400 VALIDATION_ERROR`), mutation = onboarding terminé +
verrou de société (`bank_accounts::acquire_company_sentinel_lock`) + audit dans la transaction (patron de
`create_vat_code`, `:663-700`) :

| Route | Rôle | Réponse |
|---|---|---|
| `GET /api/v1/vat-activities?includeInactive=` | tout rôle, clés d'API comprises | `200`, activités triées par numéro (octet), chacune avec `inUse` |
| `GET /api/v1/vat-activities/{id}` | idem | `200` ; `404 VAT_ACTIVITY_NOT_FOUND` |
| `POST /api/v1/vat-activities` | Administrateur, fermée aux clés | `201`, `{ activity, codeProposal }` (AC-20) |
| `PUT /api/v1/vat-activities/{id}` | Administrateur | `200` ; corps `{ activityNumber, label, active, version }` |
| `DELETE /api/v1/vat-activities/{id}` | Administrateur | `204` ; corps `{ version }` |
| `GET /api/v1/vat-activities/{id}/net-rates` | tout rôle, clés comprises | `200`, taux par année décroissante, chacun avec `warnings` (AC-10) |
| `PUT /api/v1/vat-activities/{id}/net-rates/{year}` | Administrateur | `201` (création, `version` omise) / `200` (remplacement, `version` exigée) ; `{ netRate, warnings }` |
| `DELETE /api/v1/vat-activities/{id}/net-rates/{year}` | Administrateur | `204` ; corps `{ version }` |
| `GET /api/v1/vat-activities/{id}/code-proposal` | tout rôle, clés comprises | `200`, la proposition (AC-20) |
| `POST /api/v1/vat-activities/{id}/codes` | Administrateur | `201`, `{ codes, updatedCodes }` (AC-21, C-1-14) |

**Formes JSON** (camelCase ; `86-2` les consomme, D-1 de sa fiche) :
- `POST /vat-activities` : corps `{ activityNumber, label, active? }` (`active` vrai par défaut) ; réponse `201`
  `{ activity, codeProposal }` ; `activity` = `{ id, activityNumber, label, active, inUse, version, createdAt, updatedAt }`.
  `PUT` : `{ activityNumber, label, active, version }` → `200`, `activity`. `DELETE` : `{ version }` → `204`.
  `activityNumber` et `label` sont rognés ; longueurs : numéro 5, libellé 128 caractères.
- `PUT /vat-activities/{id}/net-rates/{year}` : corps `{ method, rate, ownRate?, grantedOn?, afcReference?, version? }` ;
  `rate` en **chaîne décimale** (`"7.80"`, comme `deductiblePct`), `ownRate` vrai par défaut, `grantedOn` en `AAAA-MM-JJ`
  ou `null`, `afcReference` de 64 caractères au plus ou `null` (vide refusé : `chk_vat_net_rates_afc_reference`) ;
  réponse `{ netRate, warnings }`, `netRate` = `{ id, activityId, year, method, rate, ownRate, grantedOn, afcReference,
  version, createdAt, updatedAt }` et `warnings` = `[{ code, params }]` (`VAT_NET_RATE_METHOD_MISMATCH`, `params`
  `{ year, method, yearMethod }`). `GET …/net-rates` : `[netRate + { warnings }]`, année décroissante. `DELETE` :
  `{ version }` → `204`.
- `GET /vat-activities?includeInactive=` : tableau d'`activity` triées par numéro à l'octet ; sans le paramètre, les
  activités **actives** seulement ; `includeInactive` vaut `true` ou `false`, toute autre valeur →
  `400 VALIDATION_ERROR` qui le nomme (même lecture que `GET /vat-codes`, `routes/vat_codes.rs:62-90`, réemployée).
  `GET /vat-activities/{id}` : `activity`.
- `GET …/code-proposal` : `codeProposal` = `{ codes: [...] }` (AC-20), la même forme qu'au `POST`.
- `POST …/codes` : réponse `201` `{ codes, updatedCodes }` — `codes` les codes créés et `updatedCodes` les codes de
  vente qui ont reçu une équivalence (leur nouvelle `version`, que l'écran doit reprendre avant un `PUT`), chacun dans la
  forme de `GET /vat-codes` (`VatCodeResponse`, `activityId` compris) (C-1-14).
- `details.expectedRate` et `details.rate` de `VAT_NET_RATE_TECHNICAL_MISMATCH` : **chaînes décimales en pour-cent** à
  deux décimales (`"3.00"`), comme `rate` — la règle pure rend `attendu` en centièmes (`TaxRate`), la route le convertit.
- Les refus portent le `error.code` et les `details` ci-dessous ; le message est traduit (quatre locales).

**RBAC vérifié au code** (C-1-8) : les mutations des codes et des réglages TVA sont **Administrateur seul**, montées
dans `admin_routes` (`crates/kesh-api/src/lib.rs:333-391`), fermées aux clés d'API ; leurs lectures sont dans
`authenticated_routes` (`:1457-1473`). Les routes neuves suivent exactement ce partage. Le compteur de constructeurs du
bloc `admin_routes` (`tests/admin_pat_denied_e2e.rs:46-50` — 70 dans le test, « 69 » dans le commentaire de
`lib.rs:329`, à recompter) monte de **6** (POST, PUT, DELETE activité ; POST codes ; PUT, DELETE taux) et la liste de
couples du test les reçoit ; le commentaire de `lib.rs:329` est réécrit au chiffre recompté.

**Refus** (mappeur `crates/kesh-api/src/errors.rs`, messages i18n quatre locales, `details` stables) :
- `400 VAT_ACTIVITY_INVALID` — `details: { field, reason }` (AC-8) ;
- `409 VAT_ACTIVITY_DUPLICATE` — numéro déjà pris dans la société (contrôle préalable `number_exists_in_tx` et
  traduction de la violation d'unicité) ; `details: { activityNumber }` (C-1-9) ;
- `404 VAT_ACTIVITY_NOT_FOUND` — activité absente ou d'une autre société (C-1-9) ;
- `409 VAT_ACTIVITY_IN_USE` — `DELETE` d'une activité employée par un code, y compris un emploi posé pendant le
  `DELETE` (1451 traduite, patron de `delete_fk_to_in_use`, `vat_codes.rs:853`, avec son test « ne traduit que la
  1451 ») ; et `PUT` qui change le **numéro** d'une activité employée (le numéro est l'`activityID` des lignes déjà
  codées) ; `details: { id }` ;
- `400 VAT_NET_RATE_INVALID` — `details: { field, reason }` (AC-9) ; année du chemin hors de 1000–9999 ou non entière :
  `field: "year"`, `reason: "year_invalid"` ;
- `400 VAT_NET_RATE_TECHNICAL_MISMATCH` — `details: { activityNumber, expectedRate, rate }` (taux en chaînes décimales en pour-cent, `"3.00"`) ; levé aussi par un `PUT`
  d'activité qui passe le numéro à un code technique alors qu'un taux existant en diffère ;
- `409 OPTIMISTIC_LOCK_CONFLICT` existant pour les versions ;
- `409 VAT_NET_RATE_FROZEN` : **non** (86-5a).

**Ordre des contrôles** (précédence testée) : forme du corps (`400`) → onboarding → verrou → lecture de l'activité
(`404`) → version (`409`) → règles (`400`) → doublon / emploi (`409`).

**AC-19 — Désactivation.** `PUT` avec `active: false` est toujours admis (employée ou non) ; une activité inactive ne
se pose pas sur un code neuf ou sur un code qui ne la portait pas (AC-17) ; ses taux restent lisibles et modifiables
(années passées).

**AC-20 — Proposition de codes.** `GET …/{id}/code-proposal` et la réponse du `POST /vat-activities` rendent la même
proposition (`proposer_codes`, AC-11, alimentée par les codes et les catégories canoniques `CH` de la société, lus dans
la transaction) : `{ codes: [{ code, label, kind, rateCategory, methods, activityId, selected, codeTaken,
equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }], equivalenceCandidates: [id],
existingEquivalences: [{ codeId, method }] }] }`. **Rien n'est créé** (aucune ligne écrite, aucun audit) : test qui
compte `vat_codes` et `vat_code_equivalences` avant et après.

**AC-21 — Confirmation : `POST /api/v1/vat-activities/{id}/codes`.** Corps : `{ codes: [{ code, label, rateCategory,
equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }] }] }` (1 à 3 entrées) — ce que
l'utilisateur a confirmé, éventuellement renommé ou réduit. Dans **une** transaction, sous le verrou :
- chaque code est construit `sale`, chiffre `None`, méthodes {`net_tax_rate`, `flat_rate`}, part 100, actif,
  `activity_id = {id}`, passe `analyser`/`valider_code` et `controler_en_base` (**mêmes fonctions** que `POST
  /vat-codes`, DRY — les factoriser si besoin) ; doublon → `409 VAT_CODE_DUPLICATE` ;
- chaque `reverseEquivalences[j]` ajoute au code `codeId` (de la société, actif, non valide pour `method`, `method` ∈
  {`net_tax_rate`, `flat_rate`}) l'équivalence `method → <code créé>` ; si le code cible porte **déjà** une équivalence
  pour cette méthode → `400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]` (jamais de remplacement) ;
- le code de vente qui reçoit une équivalence voit sa **`version` incrémentée** et son `updated_at` posé (verrou
  optimiste : un `PUT` qui partirait de la version lue avant la confirmation est refusé en `409 OPTIMISTIC_LOCK_CONFLICT`
  au lieu d'effacer en silence l'équivalence ajoutée) ; l'écriture passe par une fonction de dépôt neuve qui ajoute
  l'équivalence **sans** réécrire les autres champs du code ;
- audit : `vat_code.created` par code (instantané avec `activity_id`), `vat_code.updated` par code de vente qui reçoit
  une équivalence (avant/après) ; tout ou rien (un refus annule tout : test) ;
- réponse `201 { codes, updatedCodes }` (« Formes JSON », AC-18 ; C-1-14).
Motif de cette forme : C-1-5.

**AC-22 — Audit.** `vat_activity.created` (après), `vat_activity.updated` (avant/après), `vat_activity.deleted` (avant,
avec `net_rates` supprimés), `vat_net_rate.set` (avant ou `null`, après, `warnings`), `vat_net_rate.deleted` (avant) —
`NewAuditLogEntry::for_actor(user_id, api_key_id, …)` (clé d'API attribuée, `audit_acteur_garde.rs`). Entités
`vat_activity` (id de l'activité) et `vat_net_rate` (id du taux). `crates/kesh-api/src/audit_labels.rs` : `ENTITY_TYPES`
(`:24-61`, triées) et `ACTIONS` (`:73-…`, triées) complétées ; libellés `audit-log-entity-vat-activity`,
`audit-log-entity-vat-net-rate`, `audit-log-action-vat-activity-created|updated|deleted`,
`audit-log-action-vat-net-rate-set|deleted` dans les **quatre** `messages.ftl` (près de `fr-CH/messages.ftl:5113`) ;
gardes `audit_label_registry.rs` et `audit_route_registry.rs` (`LIB_ROUTES`, `:536-565` : six entrées `Traced`,
`SansEcritureAuJournal`) vertes.

**AC-23 — Multi-société.** Tout identifiant reçu (activité du chemin, `activityId` d'un code, `codeId` et
`equivalentCodeId` de la confirmation) est lu **avec** `company_id` ; test e2e à deux sociétés : chaque route rend `404`
(chemin) ou `400` (corps) pour un identifiant de l'autre société, et rien n'est écrit chez elle.

### E. Documentation

**AC-24 — `docs/api-external.md`.** Section neuve « Activités et taux nets — `/api/v1/vat-activities` » (près de
`:2194-2300`, codes TVA) : routes, corps, réponses, ordre des contrôles, proposition et confirmation (« Kesh propose,
vous confirmez »), limite du taux annuel (C-0-7, avec le numéro de l'issue ouverte) ; `activityId` dans la section des
codes et la règle du code d'activité (dont ⚠️ `ActivityRequired`, codes suisses seulement, et la tolérance de l'existant, C-1-11, C-1-16) ; table des ressources (`:229-249`) : ligne « Activités
TVA » (lecture ouverte aux clés `read`) ; note ¹ (`:2150-2160`) : mutations fermées aux clés ; table des codes d'erreur
(`:3070-3071`) : les cinq codes neufs, `VAT_CODE_IN_USE` complété ; mention *depuis la release de l'Epic 86*. La liste
des routes exposées par le serveur MCP (`crates/kesh-api/src/mcp/registre.rs`) est relue : aucune route neuve n'y entre
(écrit au Dev Agent Record).

**AC-25 — Manuel.** Aucun écran dans cette story : le manuel utilisateur est écrit par 86-2 (dépendance). Le manuel
d'administration n'est pas touché (aucune configuration). Aucun PDF régénéré.

## Tasks / Subtasks

- [ ] **0. Étape 0** — relire au code chaque ligne citée (tête de la branche au moment du développement, après reprise
  des Epics 84 et 85, C-0-1) ; écrire au Change Log les écarts et leur correction ; recompter migrations, constructeurs
  admin, littéraux `VatCodeRules`, constructions `VatCodeFields`.
- [ ] **1. Tests d'abord** (AC-6 à AC-12) : tests purs `kesh-vat` et `kesh-core` rouges sans le code.
- [ ] **2. `kesh_vat::droit`** et `technical_rate` (AC-6, AC-9) ; refactor du contrôle métier `checks.rs:475-501`.
- [ ] **3. `kesh-core`** : constantes lues (AC-7), `vat_activities.rs` (AC-8 à AC-11), `valider_code` (AC-12).
- [ ] **4. Migration** (AC-1 à AC-5), T0 sur base jetable, squash, `sha384`, audit P5, P6, P7.
- [ ] **5. `kesh-db`** : entités, dépôts, garde des clés (AC-13 à AC-15) ; `VatCode`/`VatCodeFields`.
- [ ] **6. Sauvegarde et export** (AC-16).
- [ ] **7. Routes** : `vat_codes.rs` (AC-17), `vat_activities.rs` (AC-18 à AC-21), montage `lib.rs`, mappeur
  `errors.rs`, compteur admin.
- [ ] **8. Audit** (AC-22) et i18n quatre locales (messages d'erreur `error-vat-activity-*`, `error-vat-net-rate-*`,
  libellés d'audit) ; `sitesTotal` de `frontend/src/lib/i18n-keys.test.ts` **recompté** si la garde compte les clés
  serveur (relire).
- [ ] **9. Tests e2e** `crates/kesh-api/tests/vat_activities_e2e.rs` (AC-17 à AC-23).
- [ ] **10. Documentation** (AC-24).
- [ ] **11. Issue de limite** (C-0-7) : ouvrir, par le mainteneur ou l'orchestrateur qui a l'accès (`feature_request.yml`,
  libellé `enhancement`, priorité P3) : « TVA TDFN : le taux net est annuel ; un changement de taux décidé par l'AFC en
  cours de période (art. 81 al. 2 OTVA) n'est pas modélisé » ; numéro reporté dans `docs/api-external.md` et transmis
  à 86-2 (manuel) ; commits en `refs #N` seulement.
- [ ] **12. Gates** (§ *Tests prescrits et gates*), Dev Agent Record, Change Log.

## Dev Notes

### État du code lu (2026-12-10, tête `403b05fe3` de `epic/tva-6-tdfn`, partie de `75f6a73c5`)

- `kesh-vat` : aucune dépendance (`Cargo.toml`) ; `ActivityId::parse` / `is_technical` (`model.rs:252-278`) ;
  `TaxRate` en centièmes, `from_hundredths` borne à 10 000 (`amount.rs:91-120`) ; `TECHNICAL_ACTIVITY_IDS`
  (`checks.rs:30-51`) et son contrôle (`:475-501`), test `constants_are_consistent` (`:592`) ;
  `PERIOD_MONTHS_FLAT_TAX_RATE = [3, 12]` (`:65`). `kesh-core` dépend déjà de `kesh-vat` (`kesh-core/Cargo.toml:14-16`).
- `kesh-core/src/accounting/vat_settings.rs:203-305` : constantes et registre `CONSTANTES_A_CONFIRMER` ; tests
  `vat_settings_tests.rs:90-185`.
- `kesh-core/src/accounting/vat_codes.rs` : `VatCodeRules` (`:229-243`), `VatCodeRuleError` et `champ()` (`:245-295`),
  `categorie_exigee` (`:299-310`), `valider_code` (`:326-362`), `CodeDuJeu::rules` (`:385-395`), `JEU_SUISSE` (`:427-…` :
  `TVA`, `TVARED`, `TVAHEB` effective seulement ; `OPTION` 205, toutes méthodes — non touché par AC-12.3).
- `kesh-api/src/routes/vat_codes.rs` : partage des rôles en tête (`:1-21`) ; `analyser` (`:268-394`) ; `controler_en_base`
  (`:448-492`) ; `update_vat_code` et `change_le_sens` (`:711-778`) ; `delete_fk_to_in_use` (`:853`) ; refus de règle =
  `AppError::Validation` → `400 VALIDATION_ERROR` (`errors.rs:3857`).
- `kesh-api/src/lib.rs` : `admin_routes` borné (`:326-391`), lectures TVA (`:1457-1473`).
- `kesh-db` : `VAT_CODE_COLS`, `EMPLOIS` (`repositories/vat_codes.rs:38-60`) ; `create_in_tx`, `update_in_tx`,
  `delete_in_tx`, `references_of_in_tx` (`:268-433`) ; `backup.rs:27-140` (inventaire), `:180-299` (absences
  admises) ; dernière migration `20261211000001_vat_returns.sql` ; 107 fichiers ; audit P5 : 107 lignes, 93
  `tracked-by-sqlx`, 14 `yes`.
- Epic 85 (lecture seule, `91734d9fe`) : migration attendue `20261214000001_vat_documents.sql`, antérieure à la nôtre ;
  elle ajoute des emplois de `vat_codes` (lignes de document, articles) et des absences admises — compteurs et listes
  recomptés à la reprise.

### Ce qui doit être préservé

- Toutes les règles et refus existants de `valider_code` et des routes `vat-codes`, leur ordre (Story 81-1c, AC-10),
  l'exception de désactivation **et** la tolérance de l'existant ajoutée ici (C-1-11) ; les tests existants de `vat_codes_e2e.rs` restent verts **sauf** ceux qui créent une
  vente `(sale, None)` valide en `net_tax_rate`/`flat_rate` sans activité : les inventorier
  (`grep -rnE 'net_tax_rate|flat_rate' crates/kesh-api/tests/vat_codes_e2e.rs crates/kesh-db/tests/vat_codes_*.rs`) et
  les corriger en code d'activité ou en refus attendu, chacun écrit au Dev Agent Record.
- Les contrôles des réglages par année (81-3) : non refaits ; seules les constantes changent de lieu, valeurs égales.
- Le XML (`checks.rs`) : même comportement après le refactor de `technical_rate` (tests existants verts).

### Sites non résolus (inventaire clos — l'activité d'un code)

AC-12 et AC-17 ferment la classe « un champ de code TVA oublié par un site qui compare ou recopie les champs ». Sites qui
lisent ou recopient **tous** les champs d'un code, à résoudre chacun (inventaire par
`grep -rn 'deductible_pct' crates/kesh-api/src/routes/vat_codes.rs crates/kesh-db/src/repositories/vat_codes.rs
crates/kesh-api/src/exports/csv_tables.rs`) : `VatCodeResponse::from`, `analyser`, `ne_fait_que_desactiver`,
`change_le_sens`, `snapshot`, `create_in_tx`, `update_in_tx`, `VAT_CODE_COLS`, `serialize_vat_codes_csv`. **Angles
morts assumés** : `install_swiss_set_in_tx` (pose `NULL` : le jeu n'a aucun code d'activité) ; les lectures du
formulaire (`vat_form.rs`, `vat_lines.rs`) qui sélectionnent leurs propres colonnes — l'activité y entre en 86-3 et 86-5a.

### Chemins d'écriture des deux tables (inventaire clos)

`vat_activities` : `create_in_tx`, `update_in_tx`, `delete_in_tx` (routes AC-18), import d'installation (sauvegarde),
vidage de test. `vat_net_rates` : `upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx`, import. 86-5a ajoutera
la garde `VAT_NET_RATE_FROZEN` à `upsert_in_tx`, `delete_in_tx` et à la suppression par l'activité — et à rien d'autre.

### Tests prescrits et gates

**Purs** (`kesh-vat`, `kesh-core`) : un test par règle et par refus d'AC-8, AC-9, AC-12 (y compris : `T0005` à 3.00
admis, à 3.01 refusé avec `attendu = 300` ; `T0021` refusé ; `t0001` et `1234` et `123456` refusés ; libellé de 128
admis, 129 refusé ; taux 0, 100.01, 2.555 refusés, 100 admis ; méthode `effective` refusée) ; `proposer_codes` : zéro,
un, deux candidats ; candidat déjà équivalent pour `net_tax_rate` ; code court pris ; catégories absentes ; aucun nom de
code lu (un jeu où le code de vente s'appelle `XYZ` donne la même proposition) ; libellé d'activité de 128 caractères →
libellé proposé de 128 ; libellé proposé sans `U+2068` ni `U+2069` (e2e, quatre langues comptables) ; société non
association → aucune équivalence `flat_rate` ; constantes (AC-6, AC-7). **Tolérance (e2e, AC-17)** — le code
existant se pose par le dépôt ou en SQL (le `POST` le refuse désormais), patron de `vat_codes_e2e.rs:1051-1059` : code
`CH` `(sale, None)` de méthodes {`net_tax_rate`} seulement, sans activité ni emploi : libellé modifié → `200` ; méthode
`flat_rate` ajoutée → `400` `activityId` ; `activityId` posé (activité active de la société) → `200` ; le même code
**employé** : libellé modifié → `200`, `activityId` posé → `409 VAT_CODE_IN_USE` (`change_le_sens`) ; un code de
méthodes {`effective`, `net_tax_rate`} qui reçoit `activityId` → `400` `methods` (`ActivityMethods`) ; le code `DE` de
`vat_codes_e2e.rs:1051-1080` (méthodes des trois) : son `PUT` de libellé reste `200` et un `PUT` qui lui ajoute une
méthode n'est jamais refusé `activityId` (C-1-16).

**Dépôt** (`kesh-db/tests/vat_activities_repository.rs`, `vat_activities_schema.rs`) : chaque `CHECK` et clé de
l'AC-2 à l'AC-4 refuse ce qu'il doit (dont `t0001`, taux 0, méthode `effective`, doublon `(activity_id, year)`) ;
verrou optimiste ; société étrangère ; garde des clés ; `list_for_company_year`.

**E2E serveur** (`kesh-api/tests/vat_activities_e2e.rs`) : chaque route, chaque refus, RBAC (Comptable et Consultation
`403` sur les mutations, clés d'API `403 API_KEY_ADMIN_FORBIDDEN` sur les mutations et `200` en lecture), précédence,
proposition sans écriture, confirmation tout-ou-rien, `activityId` sur `vat-codes` (création, modification, lecture,
code employé, désactivation seule), audit (actions, acteur clé d'API), multi-société, sauvegarde (aller-retour et import
antérieur).

**Mutations prescrites** (chacune tuée par un test nommé au Dev Agent Record) : retirer le contrôle du code technique
inconnu ; inverser la comparaison du taux technique ; accepter `effective` comme méthode de taux net ; retirer
`ActivityRequired` ; retirer la tolérance de l'existant (C-1-11) ou la rendre inconditionnelle (un `PUT` qui ajoute
`net_tax_rate` doit être refusé) ; appliquer `ActivityRequired` à un code d'une autre juridiction que `CH` ; reconnaître
`ActivityRequired` par son seul champ `activityId` (un `ActivityNotSwiss` serait alors toléré) ; retirer `activity_id` de `change_le_sens` ; retirer `activity_id` de `ne_fait_que_desactiver` ;
proposer l'équivalence `flat_rate` à une société qui n'est pas une association ; ne pas tronquer le libellé proposé à 128
caractères ; ne pas incrémenter la `version` du code de vente qui reçoit une équivalence ; ne pas retirer les marques d'isolation
du libellé proposé ; proposer l'équivalence avec
deux candidats ; remplacer une équivalence inverse existante ; retirer le filtre
`company_id` de `find_for_activity_year` ; retirer `vat_net_rates` de `TABLES_TO_TRUNCATE`.

**Gates** (§ *Test Locally First* ; la story touche `crates/kesh-db/` : **nextest complète, sans ciblage**, base remise à
zéro avant) au dernier commit de code : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
warnings`, `scripts/test-fast.sh --ci` ; frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`
(catalogues touchés), `npm run build` ; E2E Playwright : **sans objet** (aucun écran ; la spec `smoke.spec.ts` suffit
au harnais). `gate-ci` et E2E complet : fin d'epic. Captures d'écran : **sans objet** (aucun contrôle visible).

### Notes de version (à assembler à la release)

- **Ajouté** : les activités TVA de la société et leurs taux nets par année (TDFN, taux forfaitaire), côté API
  (`/api/v1/vat-activities…`) ; les codes TVA d'activité (`activityId`), dont Kesh propose les noms et les équivalences
  à la création d'une activité, que l'Administrateur confirme.
- ⚠️ **Changé (contrat de l'API)** : `POST`/`PUT /vat-codes` refusent une vente imposable (genre `sale`, sans chiffre)
  valide en TDFN ou au taux forfaitaire sans activité (`400 VALIDATION_ERROR`, champ `activityId`) — un code déjà dans ce
  cas reste modifiable tant qu'on n'élargit pas ses méthodes (la règle ne vise que les codes suisses) ; `VAT_CODE_IN_USE` couvre aussi le changement d'activité
  d'un code employé.
- **Limite** : le taux net est annuel (changement en cours de période non modélisé, issue #N).
- ⚠️ Migration (sauvegarde complète avant la mise à jour) — en tête des notes de l'epic.

### Dérogation à la règle de splitting

Six modules (`kesh-vat`, `kesh-core`, `kesh-db`, `kesh-api`, catalogues i18n, `docs/`) pour un seuil de cinq, et 25
critères. **Motif : l'arbitrage C-0-15 du registre** — aucune fiche de l'epic ne se découpe, la borne de dix stories
fixée au kickoff l'interdisant (un découpage porterait l'epic à onze stories ou plus). (Le motif d'origine, « des tables
sans écrivain », ne tenait pas : validation P1.) Deux contreparties, qui font partie de la story :

1. **Développement en deux temps ordonnés**, chacun avec son commit et sa revue de code : **temps 1** (AC-1 à AC-16 :
   migration, `kesh_vat::droit`, règles pures de l'activité et du taux net, entités, dépôts, sauvegarde et export, garde
   des clés ; ni route ni i18n), puis **temps 2** (AC-17 à AC-24 : `activityId` sur `vat-codes`, routes, proposition et
   confirmation des codes — `proposer_codes` et la règle de `valider_code` y vont —, audit, i18n, documentation). Le
   temps 2 ne commence qu'après la clôture de la revue du temps 1 ; les gates de la fiche s'appliquent au dernier commit
   de code de chaque temps (nextest complète dès le temps 1, qui touche `crates/kesh-db/`).
2. **Découpage rétabli** si une passe de validation ou de revue voit un défaut **recyclé** (né d'une remédiation, ou
   revenu sous une autre forme) : 86-1a et 86-1b selon la coupe ci-dessus, et l'orchestrateur retire une autre story
   de l'epic pour rester dans la borne (C-0-15).

⚠️ **Constat de la validation P2** : deux défauts nés de la remédiation P1 ont été vus (le nom de la fonction de
l'AC-10, renommée à tort, et les marques d'isolation du libellé localisé, C-1-12). La condition (2) est donc remplie ;
le découpage relève de l'orchestrateur, qui le décide (la fiche ne se découpe pas d'elle-même, C-0-5).

## Dépendances (ce que la fiche attend, à recontrôler à la validation)

| De | Attendu exactement |
|---|---|
| Epic 81 (sur la branche) | `valider_code`, `VatCodeRules`, routes `vat-codes`, `EMPLOIS`, `vat_years`, `canonical_category_in_tx` aux lignes citées. |
| Epic 83-5a (sur la branche) | `ActivityId`, `TaxRate`, `TECHNICAL_ACTIVITY_IDS` aux lignes citées ; 86-1 ajoute `technical_rate` et `droit` sans changer l'API publique existante de la crate. |
| Epic 84 (reprise, C-0-1) | Aucune dépendance fonctionnelle ; compteurs de migrations, constructeurs admin, `LIB_ROUTES` recomptés. |
| Epic 85 (reprise, C-0-1) | Migration `20261214000001` (antérieure) ; ses emplois neufs de `vat_codes` n'interfèrent pas avec `activity_id` ; si 85 crée des codes (articles, documents), ils passent par `valider_code` et respectent AC-12.3 (aucune vente `(sale, None)` valide en TDFN sans activité). |
| 86-2 | Écran sur les routes de l'AC-18, **les formes JSON de l'AC-18** et les formes de l'AC-20/21 (proposition rendue au `POST`, confirmation par `POST …/codes`) ; `activityId` au sélecteur et à l'écran des codes ; **le manuel** (activités, taux, limite du taux annuel avec le numéro de l'issue, codes proposés) ; captures ; E2E. |
| 86-3 | Appelle `vat_activities::avertissements_taux_net` (AC-10, C-1-15) et `vat_activities::list_by_company` dans sa transaction (AC-14, `Executor`) ; lit `vat_net_rates::find_for_activity_year` et `list_for_company_year`, `SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE`, `own_rate` ; pose `VAT_NET_RATE_MISSING`, `…SHARE_ABOVE_THRESHOLD`, `…LAPSED` et la route `…/shares` (absents ici). |
| 86-5a | Lit `list_for_company_year` ; ajoute `409 VAT_NET_RATE_FROZEN` aux trois chemins d'écriture des taux (inventaire ci-dessus) ; ses constantes vont dans `kesh_vat::droit` et son registre. |
| 86-6 | Ramène `PERIODICITES_TAUX_FORFAITAIRE` (kesh-core) et `PERIOD_MONTHS_FLAT_TAX_RATE` (kesh-vat) à une seule constante de `kesh_vat::droit` (C-1-1) ; emploie les taux `flat_rate` de cette story. |
| 86-8 | Ses constantes dans `kesh_vat::droit` ; aucun appel aux routes de 86-1 attendu. |
| 86-4, 86-5b, 86-7 | Aucune attente directe ; via 86-3 et 86-5a. |

## Choix autonomes et questions produit

- **C-1-1** — **Périmètre du passage des constantes (C-0-6)** : 86-1 passe dans `kesh_vat::droit` les cinq constantes
  scalaires (deux seuils TDFN en centimes, trois durées) ; `PERIODICITES_TAUX_FORFAITAIRE`, liste de `VatPeriodicity`
  (type de `kesh-core`, que la crate sans dépendance ne peut nommer), reste dans `kesh-core` jusqu'à 86-6, qui la
  ramène avec `PERIOD_MONTHS_FLAT_TAX_RATE` à une seule constante (ligne 86-6 du fichier d'epic). Alternative : la
  passer ici en mois `[1, 3, 6, 12]`, ce qui laisserait deux constantes divergentes dans la même crate jusqu'à 86-6.
  Réversible : oui. Sans effet sur le comportement.
- **C-1-2** — **`VAT_CODE_ACTIVITY_RULES` non créé** : le refus existant des règles de code (`400 VALIDATION_ERROR` qui
  nomme le champ, `routes/vat_codes.rs:340-347`) le couvre déjà, comme le fichier d'epic le prévoit (« nom définitif à
  la fiche 86-1 si le refus existant le couvre »). Alternative : un code neuf, qui scinderait les refus de règle en deux
  formes. Réversible : oui.
- **C-1-3** — **Code technique inconnu refusé à la création de l'activité** (`VAT_ACTIVITY_INVALID`,
  `unknown_technical_id`) : le contrôle du XML le refuse (`checks.rs:479-486`), c'est une certitude. Alternative :
  l'admettre et laisser le XML échouer. Réversible : oui.
- **C-1-4** — **Catégories proposées** : `normal`, `reduced`, `special` (suffixes `""`, `RED`, `HEB`, C-0-9), seulement
  si la société a des taux `CH` de cette catégorie ; `normal` présélectionné, les deux autres proposés non cochés ; une
  catégorie propre à la société n'est pas proposée (code à créer à la main). Les noms de catégorie sont ceux du modèle
  (`rate_category`), non des noms de code. Réversible : oui.
- **C-1-5** — **Forme de la proposition** : lecture (`GET …/code-proposal`, et la même proposition dans la réponse du
  `POST`) puis confirmation explicite (`POST …/codes`) qui crée codes et équivalences **dans une transaction**, avec les
  identifiants confirmés. Motifs : rien n'est créé d'office ; l'équivalence inverse touche un code existant, ce que
  `POST /vat-codes` ne sait pas faire sans un `PUT` complet du code de vente (corps entier + version), en deux requêtes
  non atomiques ; les identifiants explicites évitent une proposition périmée silencieuse. Un candidat ambigu ou une
  équivalence déjà prise ne sont jamais tranchés par Kesh. Alternatives : réponse seule + routes `vat-codes`
  existantes (non atomique) ; création d'office (interdite). Réversible : oui.
- **C-1-6** — **`vat_net_rates.activity_id` en `RESTRICT`** : la suppression d'une activité non employée supprime ses
  taux par la route, inscrits dans `vat_activity.deleted` ; aucune suppression muette par `CASCADE`. Réversible : non
  sans migration (choix de schéma), sans effet sur le comportement visible.
- **C-1-7** — **Une vente imposable valide en TDFN ou au taux forfaitaire exige une activité** (AC-12.3) : un tel code
  ne peut se placer dans le formulaire par activité ; c'est une certitude, donc un refus (principe 4). ⚠️ Changement de
  contrat de `POST`/`PUT /vat-codes`, écrit aux notes de version. Les codes existants qui le violeraient restent
  désactivables (exception de désactivation, AC-10 de 81-1c) **et modifiables sans élargir leurs méthodes** (C-1-11). La
  règle n'est **pas** dans la liste des refus de certitude du fichier d'epic (principe 4) : c'est un choix de la fiche,
  motivé par l'impossibilité de placer au formulaire par activité (86-5a) une vente sans activité ; si le mainteneur
  préfère un signalement, la règle devient un avertissement au `POST`/`PUT` (réversible : oui, avant publication).
- **C-1-8** — **RBAC** : le prompt de la story supposait « Comptable ou Administrateur » ; le code dit
  **Administrateur seul** pour les mutations des codes et des réglages (`lib.rs:333-391`). Les routes neuves suivent le
  code : mutations Administrateur, fermées aux clés ; lectures à tout rôle, clés `read` comprises.
- **C-1-9** — **Deux codes de refus ajoutés aux noms partagés** : `409 VAT_ACTIVITY_DUPLICATE` (symétrique de
  `VAT_CODE_DUPLICATE`) et `404 VAT_ACTIVITY_NOT_FOUND` (symétrique de `VAT_RETURN_NOT_FOUND`) — limités aux routes
  neuves. Réversible : oui, avant publication.
- **C-1-10** — **Avertissement `VAT_NET_RATE_METHOD_MISMATCH` posé ici** (AC-10), au `PUT` et à la lecture des taux, et
  inscrit à `vat_net_rate.set` ; jamais bloquant ; aucun avertissement sans réglage de l'année.
- **C-1-11** — **Tolérance de l'existant pour `ActivityRequired`** (AC-17) : le refus porte sur ce qu'on **crée** ou
  **élargit**, non sur l'état déjà posé. Motif : avant l'Epic 86, rendre un code de vente valide en TDFN était le seul moyen
  de servir une société en TDFN (81-1), et un tel code, une fois employé, ne change plus de méthodes (`VAT_CODE_IN_USE`) :
  refuser tout `PUT` le figerait, libellé compris. Alternative : refuser tout `PUT` d'un code non conforme (piège
  décrit) ; ne rien refuser (C-1-7 abandonnée). Réversible : oui. Sans effet sur les données. Pour un code d'une
  autre juridiction, la règle ne s'applique pas du tout (C-1-16).
- **C-1-12** — **Libellé proposé localisé et borné** : le préfixe vient du catalogue i18n de la société (quatre
  locales), le libellé est tronqué à 128 caractères (AC-11). Alternative : littéral français « Ventes — » dans la règle
  pure (écartée : textes visibles en une seule langue, et libellé pouvant dépasser la limite de `analyser`). Réversible :
  oui.
- **C-1-13** — **Équivalence `flat_rate` proposée aux associations seulement** (conception § 1.4 ; 86-6 AC-16) : le code
  proposé reste valide pour les deux méthodes (donnée modifiable), mais Kesh ne propose pas de rattacher à `flat_rate` le
  code de vente d'une société qui ne peut pas décompter à ce taux. Alternative : la proposer à toutes (écartée :
  proposition inutilisable). Réversible : oui.
- **C-1-14** — **Réponse de la confirmation** `POST …/codes` : `201 { codes, updatedCodes }`, dans la forme de
  `VatCodeResponse`. Motif : le code de vente qui reçoit une équivalence change de `version` (AC-21) ; le rendre évite
  à l'écran un `409` au `PUT` suivant ou une relecture. Alternative : `201` sans corps (86-2 le tolère, mais doit relire
  la liste). Réversible : oui, avant publication.
- **C-1-15** — **Nom `avertissements_taux_net` gardé** pour la règle pure de l'AC-10 : la validation P1 l'avait renommé
  `avertissements_methode_du_taux` en croyant que 86-3 posait le même nom ; 86-3 appelle cette fonction de 86-1 sous
  son nom d'origine et nomme la sienne `avertissements_taux_net_des_lignes` (fiche 86-3, AC-4). Le renommage est
  annulé. Réversible : oui.
- **C-1-16** — **`ActivityRequired` limité aux codes `CH`** (AC-12.3, AC-17) : la TDFN et le taux forfaitaire se
  décomptent au formulaire suisse, que filtre la juridiction `CH` (`tva-internationale.md` § 7) ; un code étranger
  valide pour ces méthodes n'a pas d'activité à porter, et ne peut en porter (`ActivityNotSwiss`). Sans cette limite,
  les deux règles se contrediraient pour lui. Aujourd'hui, seuls les `PUT` sont concernés (l'API ne crée que des codes
  `CH`). Alternative : refuser aussi ces codes (contradiction décrite). Réversible : oui.
- **Q-1-1** — Un **taux net d'une année antérieure à 2025** (TDFN à deux taux au plus, XML `netTaxRateMethod` non
  servi) : *réponse retenue en attendant* — admis sans avertissement (pas de certitude ; le XML de ces années n'est pas
  servi par Kesh).
- **Q-1-2** — Un **code technique `T…` au taux forfaitaire** : la norme (tableau 15) ne distingue pas ; *réponse
  retenue* — le contrôle du taux technique s'applique quelle que soit la méthode.
- **Q-1-3** — Le **numéro d'une activité employée** peut-il changer (erreur de saisie) ? *Réponse retenue* — non
  (`409 VAT_ACTIVITY_IN_USE`) : il est l'`activityID` des lignes déjà codées ; on crée une autre activité et on recode.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW ; tous issus de la fiche
  d'origine (aucune remédiation antérieure). Remédié : (M1) refus `ActivityRequired` qui figeait un code existant →
  tolérance de l'existant, C-1-11, AC-17 ; (M2) équivalence `flat_rate` proposée à toutes les sociétés → associations
  seulement, C-1-13, AC-11 ; (M3) libellé proposé en français en dur et pouvant dépasser 128 caractères → localisé et
  tronqué, C-1-12, AC-11 ; (M4) corps et réponses des routes non définis → « Formes JSON », AC-18 ; (M5) soustracteur
  `total - 73` oublié et « 108 » faux → AC-5.1 et AC-5.2 ; (M6) dérogation de splitting non tenue → signal levé,
  coupe 86-1a / 86-1b proposée ; LOW : registre à cinq entrées et état lu des constantes de l'art. 86 (AC-6), doc de
  `kesh-core` pour `SEUIL_LIBERATION` (AC-7), précision du taux (AC-9), nom `avertissements_methode_du_taux` (AC-10),
  type `CodeExistant` (AC-11), ordre des règles (AC-12), version du code de vente qui reçoit une équivalence (AC-21),
  squash par `scripts/regen-test-schema.sh` et `sha384sum` (AC-5.5, AC-5.6), migrations des Epics 84 bis et 87 (AC-5.1).
  Statut laissé à `drafted` : MEDIUM rendus, passe suivante requise.
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW avant
  remédiation. MEDIUM : (M1, **recyclé**, né du LOW L5 de la P1) l'AC-10 renommée `avertissements_methode_du_taux` sur
  une prémisse fausse — 86-3 appelle `vat_activities::avertissements_taux_net` et nomme la sienne
  `avertissements_taux_net_des_lignes` → nom d'origine rétabli, publique, C-1-15 ; (M2, **recyclé**, né du M3 de la P1)
  libellé proposé localisé dans une « locale de la société » vague et sans retrait des marques d'isolation de Fluent
  (`U+2068`, `U+2069`), qui seraient stockées → langue comptable et retrait, comme `bank_accounts.rs:1194-1207`, test et
  mutation ; (M3, fiche d'origine, vu par l'axe C-1-11) `ActivityRequired` et `ActivityNotSwiss` contradictoires pour un
  code d'une autre juridiction que `CH` → règle limitée aux codes suisses, C-1-16. LOW remédiés : `analyser` rend la
  variante du refus différé (le champ `activityId` ne suffit pas à reconnaître `ActivityRequired`) ; tests e2e de la
  tolérance précisés (montage en SQL, méthodes sans `effective`, code employé → `409`, code `DE`) ; `est_association`
  passée en `pub(crate)` ; citations du test P6 (`:166-182`, `:268-272`, sites de 72/73/107) ; registre : valeur d'un
  tableau rendue `"3, 12"` (reprise 86-6) ; `list_by_company` générique en `Executor` (reprise 86-3) ; formes JSON
  complétées (réponse `201 { codes, updatedCodes }` de la confirmation, C-1-14 ; `expectedRate` en chaîne décimale en
  pour-cent ; `GET /{id}` ; valeurs de `includeInactive`) (reprise 86-2) ; contexte « Taille et splitting ». Arbitrage
  C-0-15 appliqué à la dérogation (motif et deux contreparties ; le MEDIUM M6 de la P1 est clos par lui) ; **constat
  écrit** : deux défauts recyclés vus, la contrepartie (2) de C-0-15 est remplie — découpage à décider par
  l'orchestrateur. Statut laissé à `drafted` : MEDIUM rendus, passe suivante requise.
