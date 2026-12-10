# Story 86-1b : Activités et taux nets — routes, codes d'activité, proposition, audit

Status: ready-for-dev

<!-- Fiche née le 2026-12-10 du découpage de la fiche 86-1 (arbitrage C-0-16 du registre). Le texte des critères est
     celui de la fiche 86-1 après sa validation P2, renuméroté ; ce qui relève de 86-1a y renvoie.
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : 86 — TDFN et taux forfaitaires (TVA-6 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`). **Branche** : `story/86-1b-activites-taux-nets-routes`,
partie de `epic/tva-6-tdfn`, **après la fusion de 86-1a** dans la branche d'epic. **Issue** : aucune fermée ; une issue
de limite **ouverte** par le développement (tâche 9).
**Migration** : **non** (celle de l'epic est en 86-1a).
**Dépend de** : **86-1a** (schéma, `kesh_vat::droit`, règles pures de l'activité, du taux net et de l'avertissement,
entités, dépôts, sauvegarde), Epic 81 (codes, équivalences, réglages par année — sur la branche). **Bloque** : 86-2 ; et,
pour leurs E2E qui posent activités et taux par l'API, 86-3, 86-4a, 86-5b (et ex-86-6, epic de suite).
**Fiche d'origine** : `86-1-activites-taux-nets-serveur.md` (statut `split`) ; précédente : `86-1a-activites-taux-nets-domaine.md`.

## Story

En tant qu'**Administrateur d'une société au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire**,
je veux **déclarer par l'API les activités de ma société, le taux net que l'AFC applique à chacune pour chaque année, et
des codes TVA d'activité, dont Kesh me propose les noms et les équivalences**,
afin que **les ventes puissent porter l'activité dont le taux s'applique, et que le formulaire et le XML eCH-0217
(`simpleTaxRateMethod`) puissent se calculer par activité dans les stories suivantes**.

## Contexte

86-1a a posé le socle sans route (deux tables, `vat_codes.activity_id`, `kesh_vat::droit`, règles pures `valider_activite`,
`valider_taux_net`, `avertissements_taux_net`, dépôts, sauvegarde). Cette story pose ce qui se voit de l'extérieur :
la **règle du code d'activité** dans `valider_code` et sa **tolérance de l'existant** dans la route, le champ
`activityId` des routes `vat-codes`, les **routes des activités et des taux nets**, la **proposition** des codes
d'activité (règle pure `proposer_codes` et sa lecture) et leur **confirmation** atomique, l'**audit**, les messages
**i18n** (quatre locales), et `docs/api-external.md`. Elle ne calcule **aucun** chiffre du formulaire (86-5a1),
n'avertit ni des parts ni de la caducité (86-3, route `…/shares`), ne gèle aucun taux (`VAT_NET_RATE_FROZEN`, 86-5a2), et
n'a pas d'écran (86-2).

**Droit retenu** : celui de 86-1a (§ *Contexte*) ; ici, le refus HTTP des deux certitudes (code technique inconnu, taux
technique différent de la norme) et la limite du taux annuel (C-0-7) écrite à `docs/api-external.md` avec le numéro de
l'issue ouverte par cette story.

**Taille** (§ *Règle de splitting préventif*) : **cinq crates ou dossiers de premier niveau** — `kesh-core`
(`proposer_codes`, règle de `valider_code`), `kesh-db` (une fonction de dépôt d'ajout d'équivalence, AC-7, et la lecture
des catégories `CH`, C-1b-2), `kesh-api`, catalogues i18n (`crates/kesh-i18n/locales/`), `docs/` (`api-external.md`,
`MULTI-TENANT-SCOPING-PATTERNS.md`, le compte des routes du manuel d'administration, AC-11) — mais **huit modules
métier** (CLAUDE.md compte les « modules métier de premier niveau » ; décision de l'orchestrateur pour 86-4a et 86-1a,
C-1-19) : `kesh-core/accounting` (`vat_activities`, `vat_codes`), `kesh-db` (dépôts `vat_codes`, `vat_rates`),
`kesh-api/routes/vat_codes`, `kesh-api/routes/vat_activities` (neuf), `kesh-api/routes/vat_settings` (`est_association`
en `pub(crate)`), le socle de `kesh-api` (montage `lib.rs`, mappeur `errors.rs`, `audit_labels.rs`), `kesh-i18n`,
`docs/`. Le `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` est **relu** (tâche 6) : la garde compte des
sites d'appel du frontend, des clés serveur seules ne le changent pas ; s'il change, c'est un module de plus, à déclarer
à l'orchestrateur. **Seuil dépassé : dérogation écrite** (section *Dérogation à la règle de splitting*, C-1b-1), la
story étant déjà née d'un découpage (C-0-16) et la cascade close (C-0-18).

### Correspondance des critères (fiche 86-1 → 86-1b)

| Ancien AC (86-1) | Nouvel AC (86-1b) | Objet |
|---|---|---|
| AC-1 à AC-10 | → 86-1a AC-1 à AC-10 | Migration, droit, règles pures de l'activité, du taux, de l'avertissement |
| AC-11 | AC-1 | Proposition de codes, pure (C-1-17) |
| AC-12 | AC-2 | Code d'activité dans `valider_code` (C-1-17) |
| AC-13 à AC-16 | → 86-1a AC-11 à AC-14 | Entités, dépôts, sauvegarde et export |
| AC-17 | AC-3 | `activityId` sur `vat-codes` |
| AC-18 | AC-4 | Routes des activités |
| AC-19 | AC-5 | Désactivation |
| AC-20 | AC-6 | Proposition de codes (route) |
| AC-21 | AC-7 | Confirmation |
| AC-22 | AC-8 | Audit |
| AC-23 | AC-9 | Multi-société |
| AC-24 | AC-10 | `docs/api-external.md` |
| AC-25 | AC-11 (commun, aussi 86-1a AC-15) | Manuel |

## Acceptance Criteria

### A. Règles pures (`kesh-core`)

**AC-1 — Proposition de codes, pure** (module `crates/kesh-core/src/accounting/vat_activities.rs` de 86-1a) :
`pub fn proposer_codes(activite: &ActiviteExistante, categories: &[String], codes: &[CodeExistant], contexte:
&ContexteProposition<'_>) -> PropositionDeCodes`, où `activite` est un type **neuf** de ce module,
`ActiviteExistante { id: i64, numero: String, libelle: String, active: bool }` (`kesh-core` ne connaît pas l'entité de
`kesh-db` ; la route le remplit depuis `VatActivity` de 86-1a, AC-11), `categories` sont les catégories **canoniques** des
taux `CH` de la société (lecture : C-1b-2), `codes` les codes de la société — type **neuf `CodeExistant`** (`id`, `code`, genre, chiffre, catégorie,
juridiction, `activity_id`, méthodes, actif, équivalences `(méthode, id)`), **distinct** de `CodeLu` de `vat_lines.rs`
(sans identifiant ni nom, lu par la saisie ; **aucune** story de l'epic n'y ajoute `activity_id` : 86-3 a sa fonction
pure à part, C-3-1 de sa fiche) — et `contexte` porte
(a) `flat_rate_admis: bool` (la société est une association : `est_association`, le même contrôle que les réglages
par année, `routes/vat_settings.rs:402-412`, fonction privée aujourd'hui, passée en `pub(crate)` pour être appelée sans
seconde requête écrite (DRY), conception § 1.4 : « le taux forfaitaire n'est proposé qu'aux sociétés de
type `Association` ») et (b) `libelle_du_code: &dyn Fn(&str) -> String` (le libellé proposé pour un libellé d'activité,
fourni par la route depuis le catalogue i18n, ci-dessous). **Activité inactive** (`activite.active` faux) : aucune proposition, `codes: []` (C-1b-4 ; la confirmation d'une activité inactive est refusée, AC-7). Elle rend, sinon, pour chaque catégorie parmi `normal`, `reduced`,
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
  (une société qui n'est pas une association ne se voit proposer aucune équivalence `flat_rate`, comme ex-86-6 AC-16
  (epic de suite) le suppose ; le **code** proposé reste valide pour les deux méthodes, donnée modifiable) — **seulement** s'il existe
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

**AC-2 — Code d'activité dans `valider_code`** (`crates/kesh-core/src/accounting/vat_codes.rs:326-362`) :
`VatCodeRules` reçoit `pub activity: bool` (le code porte une activité). Règles ajoutées, **dans cet ordre, après toutes**
les règles existantes (chiffre, catégorie, méthodes, part déductible : un code qui viole une règle ancienne rend le refus
ancien, comme avant) :
1. `activity` et (genre ≠ `sale` ou chiffre ≠ `None`) → `VatCodeRuleError::ActivityNotTaxableSale` (champ `activityId`) ;
2. `activity` et `methods` contient `effective` → `ActivityMethods` (champ `methods`) — méthodes ⊆ {`net_tax_rate`,
   `flat_rate`}, non vide par la règle existante ;
3. **sans** activité, genre `sale`, chiffre `None` et `methods` contient `net_tax_rate` ou `flat_rate` →
   `ActivityRequired` (champ `activityId`) : une vente imposable valide en TDFN ou au taux forfaitaire ne se calcule
   que par son activité (certitude ; ⚠️ changement de contrat, C-1-7). Cette règle est **pure** : la **tolérance** d'un
   code déjà dans ce cas (`PUT` qui ne l'élargit pas) est celle de la route, AC-3 et C-1-11 ; et la règle ne vaut que
   pour un code de juridiction `CH` (la juridiction n'est pas dans `VatCodeRules` : c'est la route qui l'écarte pour un
   autre code, AC-3 et C-1-16 — sinon un code étranger serait à la fois tenu de porter une activité et empêché d'en
   porter une par `ActivityNotSwiss`) ;
4. la catégorie obligatoire et la part déductible 100 sont **déjà** tenues par `categorie_exigee` (`(Sale, None)` →
   catégorie exigée, `:301`) et `DeductibleNotAllowed` (`:357-361`) : aucune règle neuve, un test chacune pour un code
   d'activité.

La juridiction `CH` d'un code d'activité ne se lit pas dans `VatCodeRules` (pure, sans juridiction) : elle se contrôle
dans `controler_en_base` de la route (AC-3), par une fonction pure neuve
`pub fn activite_admise(juridiction: Juridiction) -> Result<(), VatCodeRuleError>` (`ActivityNotSwiss`, champ
`activityId`). Le refus de ces règles reste le refus existant des règles de code : **`400 VALIDATION_ERROR` qui nomme le
champ** (`champ(e.champ(), e)`, `routes/vat_codes.rs:340-347`) — le code `VAT_CODE_ACTIVITY_RULES` du fichier d'epic
**n'est pas créé** (C-1-2). `JEU_SUISSE` reste valide (aucun code `(sale, None)` valide hors `effective` :
`vat_codes.rs:429-456`) ; `CodeDuJeu::rules()` (`:387`) pose `activity: false`. Les cinq littéraux de `VatCodeRules`
(`routes/vat_codes.rs:340`, `vat_codes.rs:388, 797`, `tests/textes_coherents.rs:5028, 5178`) reçoivent le champ.

### B. Routes (`kesh-api`)

**AC-3 — `activityId` sur `vat-codes`** (`crates/kesh-api/src/routes/vat_codes.rs`) :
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
  présent) ; `Analyse.fields.activity_id` lu du corps (remplace les valeurs d'attente posées par 86-1a, C-1-18) ; **la
  ligne d'attente que 86-1a a posée dans `update_vat_code` — `a.fields.activity_id = before.activity_id;`, juste après la
  lecture de `before` — est retirée** : laissée, le `PUT` ne changerait jamais l'activité et `change_le_sens` comparerait
  deux valeurs égales (mutation prescrite) ; le `PUT` remplace tout, si bien qu'un corps sans `activityId` l'efface (ce
  que les règles refusent pour un code d'activité valide en TDFN, et `change_le_sens` pour un code employé) ;
  `valider_code` reçoit `activity: activity_id.is_some()`.
- `controler_en_base` (`:445-492`) : si `activity_id` est posé, l'activité est lue par
  `vat_activities::find_by_id_for_company` (86-1a, AC-12 ; absente ou d'une autre société → `400 VALIDATION_ERROR`
  « l'activité est introuvable », champ `activityId`) ; une activité **inactive** n'est admise que si le code la porte
  déjà (patron des équivalences « neuve », `:475-480`) ; puis `activite_admise(jurisdiction)` (AC-2).
- `change_le_sens` (`:745-748`) inclut `before.activity_id != a.fields.activity_id` : un code **employé** ne change pas
  d'activité (`409 VAT_CODE_IN_USE` ; message des quatre catalogues et de `errors.rs:5177-5189` complété : « … ni
  d'activité … » ; `docs/api-external.md:3071` de même).
- `ne_fait_que_desactiver` (`:404-425`) compare aussi `activity_id`.
- `snapshot` d'audit (`:495-…`) porte `activity_id`.
- `GET /vat-codes` rend `activityId` pour chaque code ; aucun filtre neuf.

**AC-4 — Routes des activités** (fichier neuf `crates/kesh-api/src/routes/vat_activities.rs`, déclaré dans
`routes/mod.rs`) — corps lus par `impl_validation_extractor!` (`400 VALIDATION_ERROR`), mutation = onboarding terminé +
verrou de société (`bank_accounts::acquire_company_sentinel_lock`) + audit dans la transaction (patron de
`create_vat_code`, `:663-700`) ; règles de 86-1a (`valider_activite`, `valider_taux_net`, `avertissements_taux_net`) et
dépôts de 86-1a (AC-12, AC-13) :

| Route | Rôle | Réponse |
|---|---|---|
| `GET /api/v1/vat-activities?includeInactive=` | tout rôle, clés d'API comprises | `200`, activités triées par numéro (octet), chacune avec `inUse` |
| `GET /api/v1/vat-activities/{id}` | idem | `200` ; `404 VAT_ACTIVITY_NOT_FOUND` |
| `POST /api/v1/vat-activities` | Administrateur, fermée aux clés | `201`, `{ activity, codeProposal }` (AC-6) |
| `PUT /api/v1/vat-activities/{id}` | Administrateur | `200` ; corps `{ activityNumber, label, active, version }` |
| `DELETE /api/v1/vat-activities/{id}` | Administrateur | `204` ; corps `{ version }` |
| `GET /api/v1/vat-activities/{id}/net-rates` | tout rôle, clés comprises | `200`, taux par année décroissante, chacun avec `warnings` (86-1a, AC-10) |
| `PUT /api/v1/vat-activities/{id}/net-rates/{year}` | Administrateur | `201` (création, `version` omise) / `200` (remplacement, `version` exigée) ; `{ netRate, warnings }` |
| `DELETE /api/v1/vat-activities/{id}/net-rates/{year}` | Administrateur | `204` ; corps `{ version }` |
| `GET /api/v1/vat-activities/{id}/code-proposal` | tout rôle, clés comprises | `200`, la proposition (AC-6) |
| `POST /api/v1/vat-activities/{id}/codes` | Administrateur | `201`, `{ codes, updatedCodes }` (AC-7, C-1-14) |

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
  `400 VALIDATION_ERROR` qui le nomme (même lecture que `GET /vat-codes`, `routes/vat_codes.rs:66-90` — la méthode
  privée `ListVatCodesQuery::include_inactive` est factorisée en une fonction `pub(crate)` que les deux routes appellent,
  aucune seconde lecture écrite).
  `GET /vat-activities/{id}` : `activity`.
- `GET …/code-proposal` : `codeProposal` = `{ codes: [...] }` (AC-6), la même forme qu'au `POST`.
- `POST …/codes` : réponse `201` `{ codes, updatedCodes }` — `codes` les codes créés et `updatedCodes` les codes de
  vente qui ont reçu une équivalence (leur nouvelle `version`, que l'écran doit reprendre avant un `PUT`), chacun dans la
  forme de `GET /vat-codes` (`VatCodeResponse`, `activityId` compris) (C-1-14) ; un refus d'entrée nomme
  `codes[i].<champ>` dans son message `VALIDATION_ERROR` (AC-7).
- `details.expectedRate` et `details.rate` de `VAT_NET_RATE_TECHNICAL_MISMATCH` : **chaînes décimales en pour-cent** à
  deux décimales (`"3.00"`), comme `rate` — la règle pure rend `attendu` en centièmes (`TaxRate`), la route le convertit.
- Les refus portent le `error.code` et les `details` ci-dessous ; le message est traduit (quatre locales).

**RBAC vérifié au code** (C-1-8) : les mutations des codes et des réglages TVA sont **Administrateur seul**, montées
dans `admin_routes` (`crates/kesh-api/src/lib.rs:326-674`, codes et réglages TVA aux `:364-391`), fermées aux clés d'API ; leurs lectures sont dans
`authenticated_routes` (`:1457-1473`). Les routes neuves suivent exactement ce partage. Le compteur de constructeurs du
bloc `admin_routes` (`tests/admin_pat_denied_e2e.rs:46-50` — 70 dans le test, « 69 » dans le commentaire de
`lib.rs:329`, à recompter) monte de **6** (POST, PUT, DELETE activité ; POST codes ; PUT, DELETE taux) et la liste de
couples du test les reçoit ; le commentaire de `lib.rs:329` est réécrit au chiffre recompté.

**Refus** (mappeur `crates/kesh-api/src/errors.rs`, messages i18n quatre locales, `details` stables) :
- `400 VAT_ACTIVITY_INVALID` — `details: { field, reason }` (`champ()` et `raison()` de 86-1a, AC-8) ;
- `409 VAT_ACTIVITY_DUPLICATE` — numéro déjà pris dans la société (contrôle préalable `number_exists_in_tx` et
  traduction de la violation d'unicité) ; `details: { activityNumber }` (C-1-9) ;
- `404 VAT_ACTIVITY_NOT_FOUND` — activité absente ou d'une autre société (C-1-9) ;
- `409 VAT_ACTIVITY_IN_USE` — `DELETE` d'une activité employée par un code, y compris un emploi posé pendant le
  `DELETE` (1451 traduite, patron de `delete_fk_to_in_use`, `vat_codes.rs:853`, avec son test « ne traduit que la
  1451 ») ; et `PUT` qui change le **numéro** d'une activité employée (le numéro est l'`activityID` des lignes déjà
  codées) ; `details: { id }` ;
- `400 VAT_NET_RATE_INVALID` — `details: { field, reason }` (86-1a, AC-9 : `method_invalid`, `rate_out_of_range`,
  `rate_too_precise`) ; l'**année du chemin** hors de 1000–9999 ou non entière se lit par `annee_du_chemin`
  (`routes/vat_settings.rs:321-331`, `pub(crate)`, déjà réemployée par les périodes de TVA et par 86-3) → `400
  VALIDATION_ERROR` qui nomme `year`, comme partout ailleurs (C-1b-3 ; aucune raison `year_invalid`) ;
- `400 VAT_NET_RATE_TECHNICAL_MISMATCH` — `details: { activityNumber, expectedRate, rate }` (taux en chaînes décimales en pour-cent, `"3.00"`) ; levé aussi par un `PUT`
  d'activité qui passe le numéro à un code technique alors qu'un taux existant en diffère ;
- `409 OPTIMISTIC_LOCK_CONFLICT` existant pour les versions ;
- `404 NOT_FOUND` existant (`DbError::NotFound`, `errors.rs:6735`) pour un `DELETE …/net-rates/{year}` dont l'activité
  existe mais n'a aucun taux pour l'année (aucun code neuf) ;
- `409 VAT_NET_RATE_FROZEN` : **non** (86-5a2).

Six codes neufs en tout (`VAT_ACTIVITY_INVALID`, `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
`VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_INVALID`, `VAT_NET_RATE_TECHNICAL_MISMATCH`), six variantes d'`AppError`.

**Montage** : les lectures `GET /vat-activities` et `GET /vat-activities/{id}` (et `…/net-rates`, `…/code-proposal`)
dans `authenticated_routes`, à côté des lectures TVA ; le segment statique `shares` que 86-3 y ajoute (`GET
/vat-activities/shares`) l'emporte sur `{id}` dans le même routeur (86-3, AC-11 ; aucun test ici, 86-3 l'exerce).
**Aucun rejeu sur interblocage** : tout écrivain de `vat_activities`, `vat_net_rates` et de `vat_codes.activity_id`
prend la sentinelle de société (l'import d'installation est exclusif) ; le `DELETE` d'une activité garde la traduction
de la 1451 en défense, sans enveloppe `retry_app_on_deadlock` — le compte du point (vi) de `audit_route_registry.rs`
ne bouge pas.

**Valeurs « avant » de l'audit des taux** (reprise 86-1a P4/P5, C-1-20 de 86-1a) : le `PUT …/net-rates/{year}` lit le taux de
l'année par `vat_net_rates::find_for_activity_year` **sous le verrou de société**, dans la transaction, avant
`upsert_in_tx` (qui rend le taux écrit : l'« après ») ; le « avant » de `vat_net_rate.deleted` est le taux que rend
`delete_in_tx` (aucune seconde lecture). L'avertissement de méthode (`avertissements_taux_net`) reçoit la méthode du réglage
de l'année (`vat_settings::find_year_for_company(&mut tx, company_id, year)`, `crates/kesh-db/src/repositories/vat_settings.rs:340-353`,
lecture simple dans la transaction du `PUT` ; année sans réglage → aucun avertissement) ; le `GET …/net-rates` lit toutes
les années en **une** requête (`vat_settings::load_for_company`, `:54-65`, le `Vec<VatYear>` de son retour), non une lecture par taux.

**Ordre des contrôles** (précédence testée) : forme du corps (`400`) → onboarding → verrou → lecture de l'activité
(`404`) → version (`409`) → règles (`400`) → doublon / emploi (`409`).

**AC-5 — Désactivation.** `PUT` avec `active: false` est toujours admis (employée ou non) ; une activité inactive ne
se pose pas sur un code neuf ou sur un code qui ne la portait pas (AC-3) ; ses taux restent lisibles et modifiables
(années passées).

**AC-6 — Proposition de codes.** `GET …/{id}/code-proposal` et la réponse du `POST /vat-activities` rendent la même
proposition (`proposer_codes`, AC-1, alimentée par les codes et les catégories canoniques `CH` de la société, lus dans
la transaction) : `{ codes: [{ code, label, kind, rateCategory, methods, activityId, selected, codeTaken,
equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }], equivalenceCandidates: [id],
existingEquivalences: [{ codeId, method }] }] }`. **Rien n'est créé** (aucune ligne écrite, aucun audit) : test qui
compte `vat_codes` et `vat_code_equivalences` avant et après.

**AC-7 — Confirmation : `POST /api/v1/vat-activities/{id}/codes`.** Corps : `{ codes: [{ code, label, rateCategory,
equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }] }] }` (1 à 3 entrées) — ce que
l'utilisateur a confirmé, éventuellement renommé ou réduit ; zéro entrée ou plus de trois → `400 VALIDATION_ERROR` qui
nomme `codes`. L'activité du chemin est lue sous le verrou (`404 VAT_ACTIVITY_NOT_FOUND`) ; **inactive**, la
confirmation est refusée en `400 VALIDATION_ERROR` qui nomme `activityId` (« l'activité est inactive » : AC-5, une
activité inactive ne se pose sur aucun code neuf), avant toute entrée — la proposition, elle, reste lisible et rend `codes: []` (C-1b-4). Chaque refus
qui vient d'une entrée nomme son champ **préfixé de l'entrée** : `codes[i].code`, `codes[i].label`,
`codes[i].rateCategory`, `codes[i].equivalences[k]`, `codes[i].reverseEquivalences[j]` (l'écran, 86-2, affiche le
message du serveur dans un dialogue de trois lignes) ; `409 VAT_CODE_DUPLICATE` garde son `details.code`. Dans **une**
transaction, sous le verrou :
- chaque code est construit `sale`, chiffre `None`, méthodes {`net_tax_rate`, `flat_rate`}, part 100, actif,
  `activity_id = {id}`, passe `analyser`/`valider_code` et `controler_en_base` (**mêmes fonctions** que `POST
  /vat-codes`, DRY — les factoriser si besoin) ; doublon → `409 VAT_CODE_DUPLICATE` ;
- chaque `reverseEquivalences[j]` ajoute au code `codeId` (de la société, actif, non valide pour `method`, `method` ∈
  {`net_tax_rate`, `flat_rate`}) l'équivalence `method → <code créé>` ; si le code cible porte **déjà** une équivalence
  pour cette méthode → `400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]` (jamais de remplacement) ;
- le code de vente qui reçoit une équivalence voit sa **`version` incrémentée** et son `updated_at` posé (verrou
  optimiste : un `PUT` qui partirait de la version lue avant la confirmation est refusé en `409 OPTIMISTIC_LOCK_CONFLICT`
  au lieu d'effacer en silence l'équivalence ajoutée) ; l'écriture passe par une fonction de dépôt neuve
  `vat_codes::add_equivalences_in_tx(tx, company_id, code_id, &[(VatMethod, i64)])`
  (`crates/kesh-db/src/repositories/vat_codes.rs`), qui ajoute les équivalences **sans** réécrire les autres champs du
  code ni effacer ses équivalences existantes (contrairement à `replace_equivalences_in_tx`, `:389-414`) et incrémente
  la version **une fois par appel** ; la route regroupe les `reverseEquivalences` par code cible : **un** appel, **une**
  entrée d'audit et **une** ligne de `updatedCodes` par code de vente touché, même s'il reçoit `net_tax_rate` et
  `flat_rate` ;
- audit : `vat_code.created` par code (instantané avec `activity_id`), `vat_code.updated` par code de vente qui reçoit
  une équivalence (avant/après) ; tout ou rien (un refus annule tout : test) ;
- conséquence écrite à `docs/api-external.md` (et transmise au manuel de 86-2) : une équivalence fait de sa cible un code
  **employé** (`EMPLOIS`, `repositories/vat_codes.rs:51-57`) ; le code d'activité créé (cible de l'équivalence du code de
  vente) et le code de vente (cible de l'équivalence `effective`) le sont donc aussitôt — ni supprimables, ni changeables
  de genre, chiffre, catégorie, méthodes ou activité, tant que l'équivalence existe ;
- réponse `201 { codes, updatedCodes }` (« Formes JSON », AC-4 ; C-1-14).
Motif de cette forme : C-1-5.

**AC-8 — Audit.** `vat_activity.created` (après), `vat_activity.updated` (avant/après), `vat_activity.deleted` (avant,
avec `net_rates` supprimés), `vat_net_rate.set` (avant — le taux lu par `find_for_activity_year` — ou `null`, après — le taux que rend `upsert_in_tx` —, `warnings`), `vat_net_rate.deleted` (avant — le taux que rend `delete_in_tx`) —
`NewAuditLogEntry::for_actor(user_id, api_key_id, …)` (clé d'API attribuée, `audit_acteur_garde.rs`). Entités
`vat_activity` (id de l'activité) et `vat_net_rate` (id du taux). `crates/kesh-api/src/audit_labels.rs` : `ENTITY_TYPES`
(`:24-…`, triées) et `ACTIONS` (`:78-…`, triées) complétées ; libellés `audit-log-entity-vat-activity`,
`audit-log-entity-vat-net-rate`, `audit-log-action-vat-activity-created|updated|deleted`,
`audit-log-action-vat-net-rate-set|deleted` dans les **quatre** `messages.ftl` (près de `fr-CH/messages.ftl:5113`) ;
gardes `audit_label_registry.rs` et `audit_route_registry.rs` (`LIB_ROUTES`, `:536-…` : six entrées `Traced`,
`SansEcritureAuJournal`) vertes ; l'assertion `LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len()` (`:1472-1473`, **195** à la
tête lue) monte de **6**, avec sa ligne de généalogie « 86-1b (Epic 86) » ; et `le_manuel_dit_le_compte_du_registre`
(`:1483-1517`) impose le compte du manuel d'administration (AC-11).

**AC-9 — Multi-société.** Tout identifiant reçu (activité du chemin, `activityId` d'un code, `codeId` et
`equivalentCodeId` de la confirmation) est lu **avec** `company_id` ; test e2e à deux sociétés : chaque route rend `404`
(chemin) ou `400` (corps) pour un identifiant de l'autre société, et rien n'est écrit chez elle.

### C. Documentation

**AC-10 — `docs/api-external.md`.** Section neuve « Activités et taux nets — `/api/v1/vat-activities` » (près de
`:2194-2300`, codes TVA) : routes, corps, réponses, ordre des contrôles, proposition et confirmation (« Kesh propose,
vous confirmez »), limite du taux annuel (C-0-7, avec le numéro de l'issue ouverte) ; `activityId` dans la section des
codes et la règle du code d'activité (dont ⚠️ `ActivityRequired`, codes suisses seulement, et la tolérance de l'existant, C-1-11, C-1-16) ; table des ressources (`:229-249`) : ligne « Activités
TVA » (lecture ouverte aux clés `read`) ; note ¹ (`:2150-2160`) : mutations fermées aux clés ; table des codes d'erreur
(`:3070-3071`) : les six codes neufs, `VAT_CODE_IN_USE` complété ; un code d'activité ou de vente rattaché par la
confirmation est aussitôt employé (AC-7) ; mention *depuis la release de l'Epic 86*. La liste des routes exposées par le
serveur MCP (`crates/kesh-api/src/mcp/registre.rs`) est relue : aucune route neuve n'y entre (écrit au Dev Agent
Record).
**`docs/MULTI-TENANT-SCOPING-PATTERNS.md`** — table de l'ordre des verrous (`:345-346`, lignes `vat-codes` et
`vat-settings`) : une ligne neuve pour les mutations `vat-activities` — **companies (sentinelle,
`acquire_company_sentinel_lock`) → vat_activities (lecture de l'activité) → vat_net_rates → audit_log** (l'ordre de
86-1a, AC-12 : sentinelle → activité → taux nets ; le `PUT …/net-rates/{year}` y lit aussi `vat_years`, lecture simple, pour
l'avertissement de méthode) ; pour `POST …/{id}/codes` : sentinelle → vat_activities → vat_rates
(catégories, lecture simple) → vat_codes → vat_code_equivalences → audit_log ; et la ligne `vat-codes` reçoit la lecture
simple de l'activité (`controler_en_base`). 86-5a2 y ajoutera la lecture des décomptes déposés de son gel.

**AC-11 — Manuel** (commun avec 86-1a, AC-15). Aucun écran dans cette story : le manuel utilisateur est écrit par 86-2
(dépendance). Le manuel d'administration n'est touché que par le **compte des routes tracées**, que la garde
`le_manuel_dit_le_compte_du_registre` (`audit_route_registry.rs:1483-1517`) relie au registre :
`docs/manual/fr/chapitres/administration/securite.tex:107` dit « 181 des 190 routes à verbe mutant » et
« 181 + 4 + 5 = 190 » à la tête lue ; les six routes `Traced` neuves les portent à **187 des 196** et
**187 + 4 + 5 = 196** (valeurs **recomptées** à l'étape 0 depuis `LIB_ROUTES`, d'autres epics repris pouvant les avoir
changées ; `grep -nE '\b(181|190)\b'` sur le chapitre pour les sites). `.tex` seulement : aucun PDF régénéré (fichiers
communs : les PDF se régénèrent à la release).

## Tasks / Subtasks

- [ ] **0. Étape 0** — relire au code chaque ligne citée (tête de la branche au moment du développement, après la fusion
  de 86-1a et la reprise des Epics 84 et 85, C-0-1) ; vérifier ce que 86-1a a réellement livré contre la section
  « Dépendances » ; écrire au Change Log les écarts et leur correction ; recompter constructeurs admin, littéraux
  `VatCodeRules`, `LIB_ROUTES`, l'assertion `195` d'`audit_route_registry.rs` et le compte du manuel d'administration
  (AC-8, AC-11).

*(Deux temps ordonnés, C-1b-1 : temps 1 = tâches 1, 2 et la part `vat_codes.rs` de la tâche 4 (AC-1 à AC-3) ; temps 2
= tâches 3 à 9 (AC-4 à AC-11) ; chacun avec son commit et sa revue de code complète.)*
- [ ] **1. Tests d'abord** (AC-1, AC-2) : tests purs `kesh-core` rouges sans le code.
- [ ] **2. `kesh-core`** : `proposer_codes` (AC-1), règle du code d'activité dans `valider_code` et `activite_admise`
  (AC-2).
- [ ] **3. `kesh-db`** : `vat_codes::add_equivalences_in_tx` (sans réécriture du code, version incrémentée, AC-7) ;
  `vat_rates::categories_in_tx` neuve (catégories distinctes d'une juridiction, C-1b-2) ; la liste close de `vat_rates_acces_garde.rs` n'est pas touchée.
- [ ] **4. Routes** : `vat_codes.rs` (AC-3, ligne d'attente de C-1-18 retirée, lecture d'`includeInactive` factorisée),
  `vat_activities.rs` (AC-4 à AC-7, année du chemin par `annee_du_chemin`), montage `lib.rs`, mappeur `errors.rs`,
  compteur admin ; `est_association` en `pub(crate)`.
- [ ] **5. Audit** (AC-8).
- [ ] **6. i18n** quatre locales (messages d'erreur `error-vat-activity-*`, `error-vat-net-rate-*`, libellés d'audit,
  `vat-activity-proposed-code-label`, message de `VAT_CODE_IN_USE` complété) ; `sitesTotal` de
  `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** si la garde compte les clés serveur (relire).
- [ ] **7. Tests e2e** `crates/kesh-api/tests/vat_activities_e2e.rs` (AC-3 à AC-9) ; inventaire des tests existants de
  `vat_codes_e2e.rs` touchés par `ActivityRequired` (§ *Ce qui doit être préservé*).
- [ ] **8. Documentation** (AC-10, AC-11) : `docs/api-external.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, compte
  des routes de `securite.tex`.
- [ ] **9. Issue de limite** (C-0-7) : ouvrir, par le mainteneur ou l'orchestrateur qui a l'accès (`feature_request.yml`,
  libellé `enhancement`, priorité P3) : « TVA TDFN : le taux net est annuel ; un changement de taux décidé par l'AFC en
  cours de période (art. 81 al. 2 OTVA) n'est pas modélisé » ; numéro reporté dans `docs/api-external.md` et transmis
  à 86-2 (manuel) ; commits en `refs #N` seulement.
- [ ] **10. Gates** (§ *Tests prescrits et gates*), Dev Agent Record, Change Log.

## Dev Notes

### État du code lu (2026-12-10, tête `403b05fe3` de `epic/tva-6-tdfn`, partie de `75f6a73c5` ; relu à la validation P1 sur `8c7e02042`, dernier commit de code `5d38cab06`, lignes inchangées sauf celles corrigées en P1)

- `kesh-core/src/accounting/vat_codes.rs` : `VatCodeRules` (`:229-243`), `VatCodeRuleError` et `champ()` (`:245-295`),
  `categorie_exigee` (`:299-310`), `valider_code` (`:326-362`), `CodeDuJeu::rules` (`:385-395`), `JEU_SUISSE` (`:427-…` :
  `TVA`, `TVARED`, `TVAHEB` effective seulement ; `OPTION` 205, toutes méthodes — non touché par AC-2.3).
- `kesh-api/src/routes/vat_codes.rs` : partage des rôles en tête (`:1-21`) ; `analyser` (`:268-394`) ; `controler_en_base`
  (`:445-492`) ; `update_vat_code` et `change_le_sens` (`:711-778`) ; `delete_fk_to_in_use` (`:853`) ; refus de règle =
  `AppError::Validation` → `400 VALIDATION_ERROR` (`errors.rs:3857`).
- `kesh-api/src/routes/vat_settings.rs:321-331` : `annee_du_chemin` (`pub(crate)`).
- `kesh-db/src/repositories/vat_codes.rs` : `EMPLOIS` (`:51-57`, l'équivalent d'un autre code est employé),
  `replace_equivalences_in_tx` (`:389-414`) ; `vat_rates.rs:163-174` : `list_all_by_company` (pool seulement ; ses appelants sont une liste close, `tests/vat_rates_acces_garde.rs:62-73`, assertion 3 : **non employable ici**) ; `vat_rates.rs:519-535` : `canonical_category_in_tx` (patron de la fonction neuve).
- `kesh-api/tests/audit_route_registry.rs` : `LIB_ROUTES` (`:536-…`), assertion `195` (`:1472-1473`),
  `le_manuel_dit_le_compte_du_registre` (`:1483-1517`) ; `docs/manual/fr/chapitres/administration/securite.tex:107`.
- `kesh-api/src/routes/vat_settings.rs:402-412` : `est_association` (privée) ; `bank_accounts.rs:1194-1207, 1433` :
  langue comptable et retrait des marques d'isolation.
- `kesh-api/src/lib.rs` : `admin_routes` borné (`:326-674`, marqueurs `KESH-ADMIN-ROUTES-BEGIN/END`), lectures TVA (`:1457-1473`).
- Les lignes de 86-1a (dépôts, règles, entités) se lisent au code livré par 86-1a, à l'étape 0.

### Ce qui doit être préservé

- Toutes les règles et refus existants de `valider_code` et des routes `vat-codes`, leur ordre (Story 81-1c, AC-10),
  l'exception de désactivation **et** la tolérance de l'existant ajoutée ici (C-1-11) ; les tests existants de `vat_codes_e2e.rs` restent verts **sauf** ceux qui créent une
  vente `(sale, None)` valide en `net_tax_rate`/`flat_rate` sans activité : les inventorier
  (`grep -rnE 'net_tax_rate|flat_rate' crates/kesh-api/tests/vat_codes_e2e.rs crates/kesh-db/tests/vat_codes_*.rs`) et
  les corriger en code d'activité ou en refus attendu, chacun écrit au Dev Agent Record.
- Les valeurs d'attente de 86-1a (C-1-18 de 86-1a : `None` dans `analyser`, écrasement par `before.activity_id` dans
  `update_vat_code`) sont **remplacées** par celles du corps, et la ligne d'écrasement **retirée** (AC-3).

### Sites non résolus (inventaire clos — l'activité d'un code), part de 86-1b

AC-2 et AC-3 ferment la classe « un champ de code TVA oublié par un site qui compare ou recopie les champs », avec la
part de 86-1a. Inventaire par `grep -rn 'deductible_pct' crates/kesh-api/src/routes/vat_codes.rs
crates/kesh-db/src/repositories/vat_codes.rs crates/kesh-api/src/exports/csv_tables.rs`. **Résolus ici** :
`VatCodeResponse::from`, `analyser`, `ne_fait_que_desactiver`, `change_le_sens`, `snapshot`, et la fonction neuve
d'ajout d'équivalence (AC-7, qui ne réécrit aucun champ). **Résolus par 86-1a** : `create_in_tx`, `update_in_tx`,
`VAT_CODE_COLS`, `serialize_vat_codes_csv`, constructions de `VatCodeFields`. **Angles morts assumés** :
`install_swiss_set_in_tx` (pose `NULL` : le jeu n'a aucun code d'activité) ; les lectures du formulaire (`vat_form.rs`,
`vat_lines.rs`) qui sélectionnent leurs propres colonnes — l'activité y entre en 86-3 et 86-5a1.

### Chemins d'écriture des deux tables

Inventaire clos à la fiche 86-1a (§ *Chemins d'écriture des deux tables*) : les routes de cette story appellent ces
fonctions de dépôt et n'en ajoutent aucune pour `vat_activities` ni `vat_net_rates`.

### Tests prescrits et gates

**Purs** (`kesh-core`) : un test par règle et par refus d'AC-2 ; `proposer_codes` d'une activité inactive → `codes` vide ; `proposer_codes` : zéro, un, deux candidats ; candidat
déjà équivalent pour `net_tax_rate` ; code court pris ; catégories absentes ; aucun nom de code lu (un jeu où le code de
vente s'appelle `XYZ` donne la même proposition) ; libellé d'activité de 128 caractères → libellé proposé de 128 ;
société non association → aucune équivalence `flat_rate`. Libellé proposé sans `U+2068` ni `U+2069` (e2e, quatre
langues comptables).

**Dépôt** (`kesh-db`, C-1b-2) : `vat_rates::categories_in_tx` rend les catégories distinctes des taux de la société pour la
juridiction demandée, taux échus et inactifs compris ; une autre juridiction et une autre société sont exclues. Le
`GET …/code-proposal` d'une activité inactive rend `200 { codes: [] }` (e2e, C-1b-4).

**Tolérance (e2e, AC-3)** — le code existant se pose par le dépôt ou en SQL (le `POST` le refuse désormais), patron de
`vat_codes_e2e.rs:1051-1059` : code `CH` `(sale, None)` de méthodes {`net_tax_rate`} seulement, sans activité ni
emploi : libellé modifié → `200` ; méthode `flat_rate` ajoutée → `400` `activityId` ; `activityId` posé (activité active
de la société) → `200` ; le même code **employé** : libellé modifié → `200`, `activityId` posé → `409 VAT_CODE_IN_USE`
(`change_le_sens`) ; un code de méthodes {`effective`, `net_tax_rate`} qui reçoit `activityId` → `400` `methods`
(`ActivityMethods`) ; le code `DE` de `vat_codes_e2e.rs:1051-1080` (méthodes des trois) : son `PUT` de libellé reste
`200` ; un second code `DE` `(sale, None)` posé en SQL avec `{effective}` seulement : un `PUT` qui lui ajoute
`net_tax_rate` n'est jamais refusé `activityId` (C-1-16) ; un code d'activité non employé : `PUT` qui change
`activityId` → `200` et l'activité changée en base (la ligne d'attente de C-1-18 est retirée).

**E2E serveur** (`kesh-api/tests/vat_activities_e2e.rs`) : chaque route, chaque refus, RBAC (Comptable et Consultation
`403` sur les mutations, clés d'API `403 API_KEY_ADMIN_FORBIDDEN` sur les mutations et `200` en lecture), précédence,
proposition sans écriture, confirmation tout-ou-rien, confirmation d'une activité inactive (`400` `activityId`, rien
d'écrit), refus d'une entrée nommé `codes[i].…` (libellé de 129 caractères en entrée 1 → `codes[1].label`), `codes`
vide ou de quatre entrées, code de vente qui reçoit `net_tax_rate` et `flat_rate` (association) : version + 1, une
entrée d'audit, une ligne de `updatedCodes`, ses équivalences antérieures conservées ; année du chemin `abc` et `999`
→ `400 VALIDATION_ERROR` nommant `year` ; `DELETE` d'un taux absent → `404 NOT_FOUND` ; `activityId` sur `vat-codes`
(création, modification, lecture, code employé, désactivation seule), audit (actions, acteur clé d'API),
multi-société. (Sauvegarde : 86-1a.)

**Mutations prescrites** (chacune tuée par un test nommé au Dev Agent Record) : retirer `ActivityRequired` ; retirer la
tolérance de l'existant (C-1-11) ou la rendre inconditionnelle (un `PUT` qui ajoute `net_tax_rate` doit être refusé) ;
appliquer `ActivityRequired` à un code d'une autre juridiction que `CH` ; reconnaître `ActivityRequired` par son seul
champ `activityId` (un `ActivityNotSwiss` serait alors toléré) ; retirer `activity_id` de `change_le_sens` ; retirer
`activity_id` de `ne_fait_que_desactiver` ; proposer l'équivalence `flat_rate` à une société qui n'est pas une
association ; ne pas tronquer le libellé proposé à 128 caractères ; ne pas incrémenter la `version` du code de vente qui
reçoit une équivalence ; ne pas retirer les marques d'isolation du libellé proposé ; proposer l'équivalence avec deux
candidats ; remplacer une équivalence inverse existante ; laisser la ligne d'attente `a.fields.activity_id =
before.activity_id` dans `update_vat_code` (C-1-18) ; ajouter l'équivalence inverse par `replace_equivalences_in_tx`
(les équivalences existantes du code de vente seraient effacées) ; admettre la confirmation d'une activité inactive ; proposer des codes pour une activité inactive ; lire les catégories par `list_all_by_company` (la garde `vat_rates_acces_garde.rs` rougit).

**Gates** (§ *Test Locally First* ; la story touche `crates/kesh-db/` (AC-7) : **nextest complète, sans ciblage**, base
remise à zéro avant) au dernier commit de code : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
-- -D warnings`, `scripts/test-fast.sh --ci` ; frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run
test:unit` (catalogues touchés), `npm run build` ; E2E Playwright : **sans objet** (aucun écran ; la spec
`smoke.spec.ts` suffit au harnais). `gate-ci` et E2E complet : fin d'epic. Captures d'écran : **sans objet** (aucun
contrôle visible).

### Notes de version (à assembler à la release)

- **Ajouté** : les activités TVA de la société et leurs taux nets par année (TDFN, taux forfaitaire), côté API
  (`/api/v1/vat-activities…`) ; les codes TVA d'activité (`activityId`), dont Kesh propose les noms et les équivalences
  à la création d'une activité, que l'Administrateur confirme.
- ⚠️ **Changé (contrat de l'API)** : `POST`/`PUT /vat-codes` refusent une vente imposable (genre `sale`, sans chiffre)
  valide en TDFN ou au taux forfaitaire sans activité (`400 VALIDATION_ERROR`, champ `activityId`) — un code déjà dans ce
  cas reste modifiable tant qu'on n'élargit pas ses méthodes (la règle ne vise que les codes suisses) ; `VAT_CODE_IN_USE` couvre aussi le changement d'activité
  d'un code employé.
- **Limite** : le taux net est annuel (changement en cours de période non modélisé, issue #N).
- La migration et l'export CSV : notes de 86-1a.

## Dérogation à la règle de splitting

Huit modules métier (§ *Contexte*, *Taille*) pour un seuil de cinq. **Motif** : C-0-15 (borne de dix stories, solde
compris, fixée au kickoff) et C-0-18 (fin de la cascade : un signal de découpage se déclare, aucune story ne sort plus) —
non un argument sur les modules. **Contreparties** :
1. **Développement en deux temps ordonnés**, chacun avec son commit et sa **revue de code complète** : **temps 1**
   (AC-1 à AC-3 : `proposer_codes`, règle du code d'activité dans `valider_code`, `activite_admise`, `activityId` et
   tolérance sur les routes `vat-codes`, retrait de la ligne d'attente de C-1-18 ; les tests montent les activités par
   les dépôts de 86-1a), puis **temps 2** (AC-4 à AC-11 : routes des activités et des taux, proposition et confirmation,
   dépôt d'ajout d'équivalence, audit, i18n, documentation, compte du manuel d'administration). Le temps 2 ne commence
   qu'après la revue close du temps 1.
2. Un défaut **recyclé** vu par une passe de validation ou de revue (né d'une remédiation, ou revenu sous une autre
   forme) se **déclare au Project Lead** (C-0-18) ; la séparation des deux temps devient stricte, sans sortie de story.

## Dépendances (ce que la fiche attend, à recontrôler à la validation)

| De | Attendu exactement |
|---|---|
| **86-1a** | Migration et tables ; `VatCode.activity_id`, `VatCodeFields.activity_id` et les valeurs d'attente des routes (C-1-18) ; module `vat_activities.rs` de `kesh-core` avec `valider_activite`, `valider_taux_net` (`champ()`, `raison()`, `attendu` en centièmes), `avertissements_taux_net` ; dépôts `vat_activities` (dont `find_by_id_for_company`, `number_exists_in_tx`, `references_of_in_tx`, `delete_in_tx` qui rend les taux supprimés) et `vat_net_rates` (dont `find_for_activity_year`, lu sous le verrou pour le « avant » de `vat_net_rate.set` ; `upsert_in_tx` et `delete_in_tx`, qui rendent le taux écrit ou supprimé ; `list_for_activity`) ; `technical_rate`. |
| Epic 81 (sur la branche) | `valider_code`, `VatCodeRules`, routes `vat-codes`, `EMPLOIS`, `vat_years`, `canonical_category_in_tx` (patron de `categories_in_tx`), `annee_du_chemin`, `est_association` aux lignes citées. |
| Epic 84 (reprise, C-0-1) | Aucune dépendance fonctionnelle ; constructeurs admin, `LIB_ROUTES` recomptés. |
| Epic 85 (reprise, C-0-1) | Si 85 crée des codes (articles, documents), ils passent par `valider_code` et respectent AC-2.3 (aucune vente `(sale, None)` valide en TDFN sans activité). |
| 86-2 | Écran sur les routes de l'AC-4, **les formes JSON de l'AC-4** et les formes de l'AC-6/AC-7 (proposition rendue au `POST`, confirmation par `POST …/codes`) ; `activityId` au sélecteur et à l'écran des codes ; **le manuel** (activités, taux, limite du taux annuel avec le numéro de l'issue, codes proposés) ; captures ; E2E. |
| 86-3 | Ses lectures et `avertissements_taux_net` viennent de 86-1a ; de cette story, seulement les routes pour poser activités et taux dans ses tests, et le fichier `routes/vat_activities.rs` où entre sa route `…/shares`. |
| 86-4a, 86-5b, ex-86-6 (epic de suite) | Routes de l'AC-4 pour leurs tests et E2E ; ex-86-6 : équivalence `flat_rate` proposée aux associations seulement (AC-1, C-1-13). |
| 86-5a2 | Ajoute `409 VAT_NET_RATE_FROZEN` au mappeur et aux routes de taux de cette story (les gardes sont aux dépôts de 86-1a), et sa lecture à la ligne de l'ordre des verrous (AC-10). 86-5a1 : aucune attente directe (lit les dépôts de 86-1a). |
| 86-4b, epic « Comptabiliser et payer » (ex-86-7), ex-86-8 (transitions, Epic 87) | Aucune attente directe. |

## Choix autonomes et questions produit

Numéros d'origine conservés (fiche 86-1) ; les choix et questions propres à 86-1a sont dans sa fiche.

- **C-1-2** — **`VAT_CODE_ACTIVITY_RULES` non créé** : le refus existant des règles de code (`400 VALIDATION_ERROR` qui
  nomme le champ, `routes/vat_codes.rs:340-347`) le couvre déjà, comme le fichier d'epic le prévoit (« nom définitif à
  la fiche 86-1 si le refus existant le couvre »). Alternative : un code neuf, qui scinderait les refus de règle en deux
  formes. Réversible : oui.
- **C-1-3** (commun avec 86-1a) — **Code technique inconnu refusé à la création de l'activité** (`VAT_ACTIVITY_INVALID`,
  `unknown_technical_id`) : la règle pure est en 86-1a (AC-8), le refus HTTP ici. Le contrôle du XML le refuse
  (`checks.rs:479-486`), c'est une certitude. Alternative : l'admettre et laisser le XML échouer. Réversible : oui.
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
- **C-1-6** (commun avec 86-1a) — **`vat_net_rates.activity_id` en `RESTRICT`** : la route `DELETE` d'une activité non
  employée supprime ses taux par `vat_activities::delete_in_tx` (86-1a), inscrits dans `vat_activity.deleted` (AC-8) ;
  aucune suppression muette par `CASCADE`. Réversible : non sans migration (choix de schéma), sans effet sur le
  comportement visible.
- **C-1-7** — **Une vente imposable valide en TDFN ou au taux forfaitaire exige une activité** (AC-2.3) : un tel code
  ne peut se placer dans le formulaire par activité ; c'est une certitude, donc un refus (principe 4). ⚠️ Changement de
  contrat de `POST`/`PUT /vat-codes`, écrit aux notes de version. Les codes existants qui le violeraient restent
  désactivables (exception de désactivation, AC-10 de 81-1c) **et modifiables sans élargir leurs méthodes** (C-1-11). La
  règle n'est **pas** dans la liste des refus de certitude du fichier d'epic (principe 4) : c'est un choix de la fiche,
  motivé par l'impossibilité de placer au formulaire par activité (86-5a1) une vente sans activité ; si le mainteneur
  préfère un signalement, la règle devient un avertissement au `POST`/`PUT` (réversible : oui, avant publication).
- **C-1-8** — **RBAC** : le prompt de la story supposait « Comptable ou Administrateur » ; le code dit
  **Administrateur seul** pour les mutations des codes et des réglages (`lib.rs:364-391`). Les routes neuves suivent le
  code : mutations Administrateur, fermées aux clés ; lectures à tout rôle, clés `read` comprises.
- **C-1-9** — **Deux codes de refus ajoutés aux noms partagés** : `409 VAT_ACTIVITY_DUPLICATE` (symétrique de
  `VAT_CODE_DUPLICATE`) et `404 VAT_ACTIVITY_NOT_FOUND` (symétrique de `VAT_RETURN_NOT_FOUND`) — limités aux routes
  neuves. Réversible : oui, avant publication.
- **C-1-10** (commun avec 86-1a) — **Avertissement `VAT_NET_RATE_METHOD_MISMATCH` posé ici** (règle pure de 86-1a,
  AC-10), au `PUT` et à la lecture des taux, et inscrit à `vat_net_rate.set` ; jamais bloquant ; aucun avertissement
  sans réglage de l'année.
- **C-1-11** — **Tolérance de l'existant pour `ActivityRequired`** (AC-3) : le refus porte sur ce qu'on **crée** ou
  **élargit**, non sur l'état déjà posé. Motif : avant l'Epic 86, rendre un code de vente valide en TDFN était le seul moyen
  de servir une société en TDFN (81-1), et un tel code, une fois employé, ne change plus de méthodes (`VAT_CODE_IN_USE`) :
  refuser tout `PUT` le figerait, libellé compris. Alternative : refuser tout `PUT` d'un code non conforme (piège
  décrit) ; ne rien refuser (C-1-7 abandonnée). Réversible : oui. Sans effet sur les données. Pour un code d'une
  autre juridiction, la règle ne s'applique pas du tout (C-1-16).
- **C-1-12** — **Libellé proposé localisé et borné** : le préfixe vient du catalogue i18n de la société (quatre
  locales), le libellé est tronqué à 128 caractères (AC-1). Alternative : littéral français « Ventes — » dans la règle
  pure (écartée : textes visibles en une seule langue, et libellé pouvant dépasser la limite de `analyser`). Réversible :
  oui.
- **C-1-13** — **Équivalence `flat_rate` proposée aux associations seulement** (conception § 1.4 ; ex-86-6 AC-16, epic de
  suite) : le code
  proposé reste valide pour les deux méthodes (donnée modifiable), mais Kesh ne propose pas de rattacher à `flat_rate` le
  code de vente d'une société qui ne peut pas décompter à ce taux. Alternative : la proposer à toutes (écartée :
  proposition inutilisable). Réversible : oui.
- **C-1-14** — **Réponse de la confirmation** `POST …/codes` : `201 { codes, updatedCodes }`, dans la forme de
  `VatCodeResponse`. Motif : le code de vente qui reçoit une équivalence change de `version` (AC-7) ; le rendre évite
  à l'écran un `409` au `PUT` suivant ou une relecture. Alternative : `201` sans corps (86-2 le tolère, mais doit relire
  la liste). Réversible : oui, avant publication.
- **C-1-16** — **`ActivityRequired` limité aux codes `CH`** (AC-2.3, AC-3) : la TDFN et le taux forfaitaire se
  décomptent au formulaire suisse, que filtre la juridiction `CH` (`tva-internationale.md` § 7) ; un code étranger
  valide pour ces méthodes n'a pas d'activité à porter, et ne peut en porter (`ActivityNotSwiss`). Sans cette limite,
  les deux règles se contrediraient pour lui. Aujourd'hui, seuls les `PUT` sont concernés (l'API ne crée que des codes
  `CH`). Alternative : refuser aussi ces codes (contradiction décrite). Réversible : oui.
- **C-1-17** (découpage, commun avec 86-1a) — **La proposition de codes (ancien AC-11, ici AC-1) et la règle du code
  d'activité (ancien AC-12, ici AC-2) sont dans cette story** : coupe de la fiche 86-1 (temps 2) et arbitrage C-0-16 ;
  motif détaillé à la fiche 86-1a (la règle sans la tolérance de la route figerait les codes TDFN existants entre les
  deux stories). Réversible : oui.
- **C-1b-1** (validation P1) — **Dérogation à la règle de splitting** : la fiche déclarait « cinq modules, seuil tenu »
  en comptant les crates ; au décompte par module métier (CLAUDE.md ; décision de l'orchestrateur pour 86-4a, C-1-19 pour
  86-1a), elle en touche huit. Motif et contreparties : section *Dérogation à la règle de splitting* (C-0-15, C-0-18).
  Alternative : un second découpage, écarté par la borne de dix stories et la fin de la cascade (C-0-18). Réversible :
  oui (l'orchestrateur peut en décider autrement).
- **C-1b-2** (validation P1, **corrigé en P2**) — **Lecture des catégories `CH` de la proposition** : fonction de dépôt neuve
  `vat_rates::categories_in_tx(tx, company_id, jurisdiction) -> Vec<String>` (`SELECT DISTINCT category … WHERE company_id = ?
  AND jurisdiction = ?`, taux échus compris, graphie de la base, canonique ; patron de `canonical_category_in_tx`,
  `vat_rates.rs:519-535`, et porte `jurisdiction = ?` comme l'exige l'assertion 4 de `tests/vat_rates_acces_garde.rs`). La P1
  prescrivait de rendre `list_all_by_company` générique et de l'appeler : or l'assertion 3 de cette garde n'admet que deux
  appelants (`routes/vat.rs`, `exports/global.rs`), si bien que la route neuve l'aurait fait rougir — et le motif de la
  garde (pas de relecture de toute la table refiltrée en Rust) vaut ici. Alternative : ajouter `routes/vat_activities.rs` à
  la liste close (écartée : élargit une garde pour un besoin que le dépôt sert en une requête). Réversible : oui. Sans effet
  visible. Un test du dépôt : catégories d'une société, d'une autre juridiction exclue, d'une autre société exclue.
- **C-1b-3** (validation P1) — **Année du chemin des taux nets par `annee_du_chemin`** (`400 VALIDATION_ERROR` qui nomme
  `year`), non par une raison neuve `year_invalid` de `VAT_NET_RATE_INVALID` : la même erreur de chemin a déjà sa forme
  dans les routes des réglages et des périodes de TVA (DRY, une seule forme pour l'utilisateur de l'API). 86-2 (l. 282)
  est à reprendre. Alternative : la raison neuve (deux formes pour le même défaut). Réversible : oui, avant publication.
- **C-1b-4** (validation P2) — **Une activité inactive n'a pas de proposition de codes** (`codes: []`, `GET …/code-proposal` et
  `POST /vat-activities` avec `active: false`) : la confirmation étant refusée pour elle (AC-7), proposer ce qui ne peut
  être confirmé ferait afficher à l'écran (86-2) une proposition vouée au refus. Alternative : la rendre et laisser le refus
  à la confirmation. Réversible : oui, avant publication.
- **Q-1-3** — Le **numéro d'une activité employée** peut-il changer (erreur de saisie) ? *Réponse retenue* — non
  (`409 VAT_ACTIVITY_IN_USE`) : il est l'`activityID` des lignes déjà codées ; on crée une autre activité et on recode.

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
  contrepartie (2) de C-0-15 ; l'orchestrateur a décidé le découpage (C-0-16). Reprend les anciens AC-11, AC-12 et
  AC-17 à AC-24 (renumérotés, table de correspondance ; AC-11 et AC-12 par C-1-17), l'AC-25 en commun, et ce qui s'y
  rattache ; choix C-1-2 à C-1-14 (C-1-3, C-1-6, C-1-10 en commun avec 86-1a), C-1-16, question Q-1-3 ; choix de
  découpage C-1-17 (commun). Cinq modules : section « Dérogation à la règle de splitting » retirée. Aucune passe de
  validation n'a encore porté sur cette fiche telle que découpée. Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, fiche neuve née du découpage, C-0-20) — **0 CRITICAL, 0 HIGH,
  5 MEDIUM, 15 LOW** ; aucun MEDIUM recyclé (M1 et M3 nés du découpage C-0-16, M2, M4, M5 de la fiche d'origine). Remédié
  dans la fiche : (M1) décompte par module métier — huit modules, section *Dérogation à la règle de splitting* et
  **C-1b-1** (deux temps ordonnés, C-0-15, C-0-18) ; (M2) le manuel d'administration est touché : compte des routes
  tracées de `securite.tex:107` (« 181 des 190 », « 181 + 4 + 5 = 190 » → 187/196, recomptés à l'étape 0) imposé par
  `le_manuel_dit_le_compte_du_registre`, et assertion `195` du registre (+6) — AC-8, AC-11, tâches 0 et 8 ; (M3) retrait
  explicite de la ligne d'attente `a.fields.activity_id = before.activity_id` de C-1-18 (AC-3), test et mutation ;
  (M4) année du chemin par `annee_du_chemin` (`400 VALIDATION_ERROR` nommant `year`) au lieu de la raison neuve
  `year_invalid` — **C-1b-3** ; (M5) confirmation : refus d'entrée préfixés `codes[i].`, activité inactive refusée
  (`400` `activityId`), `codes` hors 1 à 3 refusé — tests et mutation. LOW : `ActiviteExistante` défini ; lecture des
  catégories `CH` (**C-1b-2**, `list_all_by_company` générique) ; fonction `add_equivalences_in_tx` nommée, version + 1 et
  une entrée d'audit par code cible ; six codes neufs (non cinq) ; renvois 86-5a → 86-5a1/86-5a2 et 86-6 → ex-86-6 ; phrase
  « 86-3 y ajoutera `activity_id` » corrigée (C-3-1) ; ordre des verrous à `docs/MULTI-TENANT-SCOPING-PATTERNS.md`
  (AC-10) ; lignes citées recalées (`:301`, `:357-361`, `:78`, `:445`, `:66-90`) ; test de tolérance du code `DE`
  (code `{effective}` posé à part) ; `DELETE` d'un taux absent → `404 NOT_FOUND` ; aucun rejeu sur interblocage
  (point (vi) inchangé) ; montage de `{id}` et coexistence avec `…/shares` ; lecture d'`includeInactive` factorisée ;
  codes rattachés aussitôt employés, écrit. Reprises appliquées : 86-1a P1 (C-1-18, ordre des verrous, modules), 86-3 P2
  (l. 76), découpages de 86-4 et 86-5a. Valeurs grepées dans toute la fiche après chaque patch. Statut `drafted`
  (5 MEDIUM : une passe suit).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée — **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW** ; le MEDIUM est
  **recyclé** (né de la remédiation P1, C-1b-2). Remédié : (M1) C-1b-2 faisait appeler `vat_rates::list_all_by_company` par
  la route neuve, ce que la garde `tests/vat_rates_acces_garde.rs` (assertion 3, liste close de deux appelants) fait rougir →
  fonction de dépôt neuve `vat_rates::categories_in_tx` (C-1b-2 corrigé, tâche 3, Dev Notes, Dépendances, mutation) ;
  LOW : activité inactive sans proposition (**C-1b-4**, AC-1, mutation) ; plages `lib.rs` recalées (`:326-674`, `:364-389`) ;
  reprise 86-1a P4/P5 appliquée (« avant » de `vat_net_rate.set` par `find_for_activity_year` sous le verrou, « avant » de
  `.deleted` = retour de `delete_in_tx`, Dépendances, AC-8) ; lecture du réglage de l'année pour l'avertissement nommée.
  Valeurs grepées dans toute la fiche après chaque patch. Statut `drafted` (un MEDIUM : une passe de plus).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** — passe ciblée — **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, tous nés de la
  remédiation P2. Remédié : (L1) lecture du réglage de l'année pour l'avertissement : `find_year_for_company` est au dépôt
  (`kesh-db/src/repositories/vat_settings.rs:340-353`, prend la transaction), non à `routes/vat_settings.rs` ; le `GET
  …/net-rates` lit toutes les années par `load_for_company` (`:54-65`), une requête ; (L2) plage `lib.rs` des mutations codes
  et réglages : `:364-391` (la route `years/{year}` finit à la l. 391), deux sites ; (L3) test du dépôt `categories_in_tx` et
  e2e `code-proposal` d'une activité inactive inscrits aux tests prescrits ; lecture de `vat_years` ajoutée à la ligne de
  l'ordre des verrous des mutations `vat-activities` ; (L4) AC-7 : la proposition d'une activité inactive « reste lisible et
  rend `codes: []` » (C-1b-4). Remédiations P2 vérifiées justes au code : garde `vat_rates_acces_garde.rs` (assertion 3,
  `APPELANTS_LIST_ALL` l. 62-73 ; assertion 4, `jurisdiction = ?` l. 557), `canonical_category_in_tx` (`vat_rates.rs:519-535`),
  marqueurs `KESH-ADMIN-ROUTES-BEGIN/END` (`lib.rs:326`, `:674`), reprise 86-1a P4/P5 conforme à 86-1a (AC-10, AC-13,
  C-1-20). Valeurs grepées dans toute la fiche après chaque patch. Aucun finding au-dessus de LOW : statut **`ready-for-dev`**.

### Note de l'orchestrateur (après la P3) — LOW de 86-2 P6, renvoyé à l'étape 0

L'AC-7 dit que l'écran affiche le refus de confirmation « dans un dialogue de trois lignes » : depuis C-0-22 et 86-2
(C-2-17, AC-9), c'est **le panneau de proposition**. Texte d'écran seulement, sans effet sur le serveur ; l'étape 0 du
développement corrige la phrase, ligne citée au Change Log.
