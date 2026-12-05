# Story 82-3a : Recodage — les codes TVA par défaut proposés pour les comptes

Status: drafted

<!-- Fille de `82-3-recodage-defauts-application.md` (mère `split`, 2026-12-05, choix C-82-3-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `e23b2671d`. Les lignes citées valent à `e23b2671d` pour la branche de l'epic et à `d8b50bd2a` pour
     `story/tva1-4a-ligne-codee-schema` (lisible par `git -C <worktree tva1-4> show HEAD:<chemin>`) ; elles se relisent
     à T0. Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principes 3 et 6), § 1.2, § 8 point 1, § 9.2 (ligne TVA-2), § 11 risque 8, § 12 ligne TVA-2.3.
**Branche** : `story/82-3a-recodage-defauts-des-comptes`, partie de `epic/82-saisie-recodage`. **Issues** : aucune
(`refs` seulement si une issue naît en cours de route ; aucun mot-clé de fermeture). **Migration** : **aucune** (la
colonne `accounts.default_vat_code_id` est celle de 81-4a ; l'indication du plan vit dans les fichiers JSON embarqués,
non en base). **Type** : ajout au contrat de l'API (routes neuves), release `c`.

**Modules touchés (crates Rust et paquets npm) : cinq** — `kesh-core` (règle de proposition, indication `vatDefault` des
plans livrés et sa validation), `kesh-db` (lecture des comptes sans défaut, application en lot), `kesh-api` (deux routes,
registres, documentation), `kesh-i18n` (messages, quatre locales), `frontend` (page des défauts). À la borne, non
au-delà : **pas de découpage** de plus (C-82-3a-6) ; échappatoire écrite d'avance : si l'ampleur l'impose, la page
(AC-7) se détache en `82-3a2` sans changer l'API.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`** (directement ou par la fusion de leur branche d'epic). T0 relit au code ce que la fiche en
attend ; tout écart s'écrit au Change Log avant la première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **81-1a** (codes) | tout | table `vat_codes` (`kind`, `form_box`, `rate_category`, `active`, `code`), `VatCode::kind()` ; `vat_codes::list_by_company` (`crates/kesh-db/src/repositories/vat_codes.rs:53`) ; `JEU_SUISSE` (`crates/kesh-core/src/accounting/vat_codes.rs:392` : `VN` vente normal, `400N` matériel normal, `405N` investissements normal, `900`, `910` hors champ) ; `VatCodeKind` (`:31`) | **fusionnée** (`done`) |
| **81-4a** (schéma de la ligne codée, défaut des comptes) | tout | `accounts.default_vat_code_id` ; `Account.default_vat_code_id` ; `AccountUpdate.default_vat_code: DefaultVatCodeChange` ; `accounts::update_in_tx` (`crates/kesh-db/src/repositories/accounts.rs:1403` sur sa branche) qui juge le code (`check_default_vat_code_in_tx`, `:869` : code inconnu ou d'une autre société, inactif, compte de TVA → `DbError::VatCodeReferenceRefused`, `VatDefaultOnVatAccount`) et écrit `account.updated` avec `defaultVatCodeId` dans l'instantané (AC-4 de sa fiche) ; `AccountRole::is_vat_account` et les rôles différés (AC-2) | code **en revue** (`review`), non fusionnée |
| **81-1b** (écran des codes) | AC-7 seulement | feature `frontend/src/lib/features/vat-codes/` : `listVatCodes` (`vat-codes.api.ts`), `codeLabel` (`vat-codes-labels.ts`) | code **en revue** (`review`) |
| **81-5b** (écran des comptes) | AC-7 seulement | `defaultVatCodeId?` dans `AccountResponse` (`frontend/src/lib/features/accounts/accounts.types.ts`, AC-1 de sa fiche) ; le champ *Code TVA par défaut* des dialogues, où l'utilisateur voit et corrige un défaut accepté ici | fiche **`drafted`** |

**Ne dépend pas** de 81-4b (la proposition d'un **défaut de compte** n'est pas datée : elle ne lit ni le réglage de
l'année ni les équivalences — c'est la proposition **sur la ligne** de 81-4b qui les applique, principe « le compte
propose, la ligne décide »), ni de 82-2, ni de l'Epic 88 (changer un défaut ne touche aucune ligne : conception § 0,
principe 3 ; aucun gel ne s'y applique). Si 81-1b ou 81-5b manquent au démarrage, le serveur (AC-1 à AC-6) se
développe et la page attend (ou se détache, échappatoire ci-dessus).

## Story

En tant qu'**Administrateur ou Comptable d'une société qui commence à coder sa TVA**, je veux que Kesh **me propose un
code TVA par défaut pour chacun de mes comptes** — d'après ce qu'est le compte (produit, charge, immobilisation, compte
de TVA, de bilan) — et **accepter, corriger ou laisser vide** chaque proposition en une fois, afin que **la saisie et le
recodage (82-3b) proposent ensuite le bon code sur chaque ligne**, sans que Kesh ne pose jamais un défaut sans mon
accord.

## Contexte

- **Conception § 8, point 1** : « Kesh propose un code par compte d'après sa classe et son rôle (produits → vente au
  taux normal ; charges → impôt préalable sur le matériel ; immobilisations → investissements ; comptes de TVA et de
  bilan → aucun). L'utilisateur accepte, corrige ou laisse vide. » **§ 1.2** : le défaut **propose**, il ne s'impose
  pas ; un compte de TVA n'a jamais de défaut ; un compte de bilan n'a en général pas de code ; changer un défaut ne
  touche aucune ligne (§ 0, principe 3).
- **La « classe » sans numéro.** Kesh ne déduit rien d'un numéro de compte (`crates/kesh-core/src/chart_of_accounts/mod.rs`,
  doc d'`AccountRole` : « Aucune logique applicative ne doit déduire un rôle d'un numéro » ; manuel, *Rôles des
  comptes*). La classe se lit donc au **type** du compte (`AccountType` : `Asset`, `Liability`, `Revenue`, `Expense`) et
  à son **rôle**. Le type ne distingue pas une immobilisation d'un actif circulant, ni un salaire d'un achat : ce que la
  conception demande pour les immobilisations, et ce qu'exige la justesse pour les charges sans TVA, vient d'une
  **indication du plan livré**, donnée et non code (patron des marqueurs `rounding_difference` et `write_off_nature` du
  même `ChartEntry`, `mod.rs:252-287`, « le numéro vit dans les données »), reconnue seulement sur un compte resté tel
  que le plan l'a posé (C-82-3a-1, C-82-3a-2).
- **L'existant pour poser un défaut** : `PUT /api/v1/accounts/{id}` de 81-4a (`defaultVatCodeId`, absent = inchangé),
  compte par compte. **Le précédent du lot** sur les comptes : la création de groupes (Story 46-5a,
  `POST /api/v1/accounts/groups`, `crates/kesh-api/src/lib.rs:655-658`, `accounts::apply_groups`,
  `crates/kesh-db/src/repositories/accounts.rs:1742` sur la branche de l'epic) appelle `update_in_tx` dans une seule
  transaction ; elle est **tout ou rien**. Ici chaque compte est indépendant : le lot suit le **patron batch** de
  `CLAUDE.md` (`{ accepted, failed }`, un point de sauvegarde par élément, patron `accept_batch`,
  `crates/kesh-api/src/routes/reconciliation.rs:2192`, `SAVEPOINT sp_<id>` `:2236-2237`) (C-82-3a-4).

## Acceptance Criteria

**AC-1 — La règle de proposition (`kesh-core`, fonction pure).** Module neuf
`crates/kesh-core/src/accounting/vat_defaults.rs` (déclaré et ré-exporté dans `accounting/mod.rs`) :

- `enum DefautPropose { Vente, Materiel, Investissement, HorsChampSubvention, HorsChampDon, Aucun }` — ce que le
  compte devrait porter, **indépendamment** des codes de la société ;
- `enum SourceDefaut { Plan, Type }` et `enum MotifAucun { CompteDeTva, NonImputable, Bilan, Plan }` ;
- `proposer_defaut(compte: &CompteAProposer, indication: Option<IndicationTva>) -> (DefautPropose, SourceDefaut,
  Option<MotifAucun>)`, où `CompteAProposer { account_type: AccountType, role: Option<AccountRole>, postable: bool,
  est_compte_de_tva: bool }` (`est_compte_de_tva` = rôle `VatPayable`, `VatRecoverable` ou un rôle différé — calculé par
  l'appelant depuis `AccountRole::is_vat_account` de 81-4a, une seule définition). Ordre :
  1. compte de TVA → `Aucun` (`MotifAucun::CompteDeTva`), **même si une indication dit autre chose** (conception § 1.2) ;
  2. compte non imputable → `Aucun` (`NonImputable`) ;
  3. indication du plan présente (AC-2) → elle (`SourceDefaut::Plan`, `MotifAucun::Plan` si `none`) ;
  4. sinon, par le type : `Revenue` → `Vente` ; `Expense` → `Materiel` ; `Asset`, `Liability` → `Aucun` (`Bilan`).
  Un rôle (`DefaultRevenue`, `Receivable`…) ne change rien d'autre que le point 1 : le type suffit (C-82-3a-3).
- `DefautPropose::criteres() -> Option<CriteresCode { kind: VatCodeKind, form_box: Option<u16>, rate_category:
  Option<&'static str> }>` : `Vente` → (`Sale`, aucun chiffre, `normal`) ; `Materiel` → (`Purchase`, 400, `normal`) ;
  `Investissement` → (`Purchase`, 405, `normal`) ; `HorsChampSubvention` → (`Outside`, 900, aucune) ; `HorsChampDon` →
  (`Outside`, 910, aucune) ; `Aucun` → `None`. Test : chaque critère est satisfait par **exactement un** code de
  `JEU_SUISSE` (garde de cohérence avec le jeu livré : un jeu modifié qui casserait la correspondance rougit), et ce code
  est celui qu'écrit `code_du_jeu()` (`VN`, `400N`, `405N`, `900`, `910`).
- `choisir_code(criteres, codes: &[CodeCandidat { id, code: &str, kind, form_box, rate_category, active }]) ->
  Option<i64>` : parmi les codes **actifs** dont les trois attributs égalent les critères, celui dont le `code` égale
  `code_du_jeu()` s'il en est un, sinon le plus petit `id` ; aucun → `None`. **Le code se cherche par ses attributs, non
  par son nom** : un code du jeu renommé par l'utilisateur reste trouvé ; un code supprimé ou désactivé ne l'est pas
  (C-82-3a-5).
- Tests unitaires : chaque branche de l'ordre (compte de TVA avec une indication contraire, non imputable, indication
  `none` sur un produit, indication `investment` sur un actif, produit, charge, actif, passif sans indication) ;
  `choisir_code` (aucun candidat, inactif écarté, deux candidats dont le code du jeu, deux candidats sans lui → plus
  petit `id`, renommé trouvé).

**AC-2 — L'indication des plans livrés (`kesh-core`, données).**

- `ChartEntry` (`crates/kesh-core/src/chart_of_accounts/mod.rs:252`) gagne `#[serde(default)] pub vat_default:
  Option<IndicationTva>`, `IndicationTva` désérialisée en camelCase : `"investment"`, `"none"`, `"outsideSubsidy"`,
  `"outsideDonation"` (les règles « vente » et « matériel » sont celles du type et n'ont pas d'indication : une
  indication ne sert qu'à **dire autre chose** que le type). Doc-comment : patron des marqueurs voisins, « une
  indication et non un rôle ; elle ne propose rien seule, elle affine la règle générique ».
- `validate_chart` (`:329`) refuse : `investment` hors d'un compte `Asset` ; `outsideSubsidy` / `outsideDonation` hors
  d'un compte `Revenue` ; une indication sur une entrée qui porte un rôle de TVA. `vat_default` **ne compte pas** parmi
  les marqueurs exclusifs (`rounding_difference`, `write_off_nature` : test `validate_chart_rejects_an_entry_with_two_markers`,
  `:1349`) — `6900` porte `writeOffNature` et `vatDefault` à la fois ; un test le dit.
- Les trois plans (`crates/kesh-core/assets/charts/pme.json`, `independant.json`, `association.json`) reçoivent les
  indications suivantes, et rien d'autre (Q-82-3-1 de la mère : lecture à confirmer) :

| Indication | `pme` | `independant` | `association` |
|---|---|---|---|
| `investment` | 1500, 1510, 1520 | 1500, 1510, 1520, 1600 (véhicule) | 1500, 1510, 1520 |
| `none` (produits) | 3900, 6950, 8000 | 6950, 8000 | 3000 (cotisations), 6950, 8000 |
| `none` (charges) | 5000, 5700, 5800, 6000, 6300, 6800, 6900, 6940, 8010, 8900 | 5000, 5700, 5800, 5900, 6000, 6030, 6300, 6800, 6900, 6940, 8010, 8900 | 5000, 5700, 5800, 5900, 6000, 6300, 6800, 6900, 6940, 8010, 8900 |
| `outsideDonation` (910) | — | — | 3100 (dons reçus) |
| `outsideSubsidy` (900) | — | — | 3200 (subventions) |

  Les comptes d'amortissements cumulés (1509…), les titres, les immeubles et tout le bilan restent sans indication : la
  règle du type rend déjà `Aucun`. Test par plan : `load_chart` charge les trois plans, et la liste des numéros indiqués
  égale ce tableau (une liste en dur dans le test, recopiée d'ici : un plan modifié sans la fiche rougit).
- **Reconnaissance sur un compte de la société** (C-82-3a-2) : fonction pure `indication_pour(compte: (&str numero,
  AccountType, &str nom), plan: &[ChartEntry]) -> Option<IndicationTva>` : l'entrée du plan de **même numéro**, de
  **même type**, et dont l'un des quatre noms (`fr`, `de`, `it`, `en`) égale le nom du compte (comparaison exacte après
  `trim`) ; sinon `None`. Le plan est celui de l'`org_type` de la société (`load_chart(company.org_type.as_str())`,
  patron de l'onboarding, `crates/kesh-api/src/routes/onboarding.rs:469`). Tests : compte du plan intact → indication ;
  renuméroté, retypé ou renommé → `None` ; nom allemand d'une société en allemand → indication ; compte créé par
  l'utilisateur au numéro d'une entrée du plan mais d'un autre nom → `None`.

**AC-3 — Proposition, route de lecture.** `GET /api/v1/accounts/vat-defaults/proposals` (Administrateur et Comptable,
monté sous `comptable_routes`, `crates/kesh-api/src/lib.rs:651`, à côté de `/api/v1/accounts/groups` ; clés d'API
`read-write` admises, `read-only` → `403`, comme `PUT /api/v1/accounts/{id}`, `routes/accounts.rs:555`, qui n'en refuse
aucune ; Consultation → `403`). Réponse :

```json
{
  "accounts": [
    { "accountId": 41, "number": "3000", "name": "Ventes de marchandises", "accountType": "Revenue",
      "version": 3, "proposal": { "rule": "sale", "source": "type", "vatCodeId": 7 } },
    { "accountId": 52, "number": "5000", "name": "Salaires", "accountType": "Expense",
      "version": 1, "proposal": { "rule": "none", "source": "plan", "vatCodeId": null, "reason": "PLAN" } },
    { "accountId": 60, "number": "4000", "name": "Achats de marchandises", "accountType": "Expense",
      "version": 1, "proposal": { "rule": "material", "source": "type", "vatCodeId": null, "reason": "NO_MATCHING_CODE" } }
  ],
  "excluded": { "withDefault": 12, "vatAccounts": 3, "notPostable": 9, "archived": 2 }
}
```

- Comptes listés : ceux de la société, **actifs**, **imputables**, **sans défaut** (`default_vat_code_id IS NULL`),
  **hors comptes de TVA** ; triés par numéro (ordre de `accounts::list_by_company`, `repositories/accounts.rs:803`,
  relu à T0). Les autres sont **comptés** dans `excluded`, non listés (C-82-3a-7).
- `rule` ∈ `sale`, `material`, `investment`, `outsideSubsidy`, `outsideDonation`, `none` ; `source` ∈ `plan`, `type` ;
  `vatCodeId` = `choisir_code` sur les codes de la société (lus **une fois**, `vat_codes::list_by_company`) ; `reason`
  présent seulement quand `vatCodeId` est `null` : `BALANCE_SHEET`, `PLAN`, `NO_MATCHING_CODE` (critère sans code actif
  correspondant — le jeu suisse n'est pas installé, ou le code est désactivé).
- Lectures dans **une transaction de lecture** (instantané unique, patron des lectures d'écran, 88-2 C-15-1b-0-4) : la
  société (`org_type`), les comptes, les codes. Aucune écriture, aucun audit.
- Tests e2e : société PME neuve avec jeu installé (proposition attendue pour chaque compte du tableau de l'AC-2 et pour
  un produit et une charge sans indication) ; compte renommé (règle du type) ; jeu non installé (`NO_MATCHING_CODE`) ;
  code `VN` désactivé et un second code de mêmes attributs créé (celui-ci proposé) ; compte qui porte un défaut (compté,
  non listé) ; isolation multi-société (les comptes et les codes d'une autre société n'apparaissent jamais).

**AC-4 — Accepter ou corriger, route de lot.** `POST /api/v1/accounts/vat-defaults` (mêmes rôles et clés que l'AC-3).
Corps :

```json
{ "accounts": [ { "accountId": 41, "version": 3, "vatCodeId": 7 }, { "accountId": 60, "version": 1, "vatCodeId": 12 } ] }
```

- `vatCodeId` **exigé** (entier) : accepter = renvoyer le code proposé ; corriger = en envoyer un autre ; **laisser
  vide = ne pas envoyer le compte**. Ce lot **pose** des défauts ; il n'en retire ni n'en remplace aucun (retirer ou
  changer un défaut posé reste le `PUT` du compte, 81-5b) : un compte qui porte déjà un défaut est refusé par élément
  (ci-dessous).
- Refus de forme, **avant toute lecture**, `400 VALIDATION_ERROR` : `accounts` absent ou vide ; plus de
  `MAX_VAT_DEFAULTS_PER_REQUEST` éléments (**500**, constante nommée, C-82-3a-8) ; `accountId` en double ; `version` ou
  `vatCodeId` absent ou non entier.
- Traitement : une transaction ; les comptes **triés par `accountId` croissant** (ordre des verrous) ; pour chacun, un
  `SAVEPOINT sp_<accountId>` (patron `reconciliation.rs:2236-2242`), puis : compte lu dans la société (absent →
  élément refusé `NOT_FOUND`, code de `DbError::NotFound`) ; **défaut déjà posé** → `VAT_DEFAULT_ALREADY_SET` (`details.defaultVatCodeId`) ;
  sinon `accounts::update_in_tx` avec un `AccountUpdate` qui **reprend tous les champs du compte lu** et pose
  `DefaultVatCodeChange::Set(vatCodeId)` (une seule fonction de construction, `AccountUpdate::default_vat_code_only(&Account,
  code_id)` dans `entities/account.rs`, à réutiliser si 81-4a ou 46-5a en a déjà une — relire `apply_groups`, `:2038` sur
  la branche de 81-4a, à T0 ; DRY), `confirm_retype` faux. Les refus de `update_in_tx` deviennent l'élément refusé :
  `OPTIMISTIC_LOCK_CONFLICT` (version périmée), `VALIDATION_ERROR` (code inconnu, d'une autre société ou inactif —
  `DbError::VatCodeReferenceRefused` de 81-4a), `VAT_DEFAULT_ON_VAT_ACCOUNT` ; le point de sauvegarde est rétabli
  (`ROLLBACK TO SAVEPOINT`) avant de passer au suivant. Un refus par élément **n'annule pas** les autres.
- **Erreurs globales seulement** (patron batch de `CLAUDE.md`) : `401`, `403`, `400` de forme, `500` (interblocage
  épuisé après rejeu, erreur SQL, pool). Un interblocage annule la transaction entière : la route est **rejouée**
  (`retry_app_on_deadlock`, `crates/kesh-api/src/retry.rs:40`), tout le lot à chaque tentative ; un `ROLLBACK TO
  SAVEPOINT` en échec (1305 : la transaction a été annulée sous lui) remonte en erreur, jamais en refus d'élément
  (patron `grouped_settlements.rs`, fonction `refuse`).
- Réponse `200` :

```json
{ "accepted": [ { "accountId": 41, "version": 4, "defaultVatCodeId": 7 } ],
  "failed": [ { "accountId": 60, "errorCode": "OPTIMISTIC_LOCK_CONFLICT", "details": null } ] }
```

  `FailedVatDefault { account_id, error_code: String, details: Option<Value> }` — identifiant métier, code constant,
  jamais un message interpolé ; `details` structuré (`{ "defaultVatCodeId": 5 }`, `{ "accountId": 60 }`). Les codes
  d'erreur sont des constantes ; `errorCode` d'un `DbError` se prend par `DbError::error_code` (`kesh-db/src/errors.rs`),
  sans table recopiée.
- **Audit** : aucune action neuve — `account.updated` par compte modifié, écrit par `update_in_tx` dans la transaction
  (instantané avec `defaultVatCodeId`, 81-4a AC-4) ; un élément refusé n'écrit rien (le point de sauvegarde l'efface).
  C-82-3a-9.
- Changer un défaut **ne touche aucune ligne** (conception § 0, principe 3) : test (une ligne sans code sur le compte
  reste sans code ; une ligne codée garde son code).
- Tests e2e (`crates/kesh-api/tests/account_vat_defaults_e2e.rs`) : lot de trois dont un refusé par version → deux
  acceptés, `version` + 1, audit présent pour eux seuls ; défaut déjà posé ; code inactif ; code d'une autre société ;
  compte de TVA ; compte d'une autre société (`NOT_FOUND`, aucune fuite) ; 501 éléments → `400` ; doublon →
  `400` ; Consultation → `403` ; clé `read-only` → `403`, clé `read-write` → `200`.

**AC-5 — Registres et documentation.**
- `audit_route_registry.rs` : `("get", "accounts::vat_default_proposals", …)` et `("post", "accounts::apply_vat_defaults",
  Traced, SansEcritureAuJournal)` (patron `accounts::apply_groups`, `crates/kesh-api/tests/audit_route_registry.rs:584` ;
  noms des handlers à confirmer) ; le handler du `POST` est rejoué (`retry_app_on_deadlock`).
- `admin_pat_denied_e2e.rs` : aucune entrée (routes du Comptable). `dates_recues_garde.rs` : aucun champ daté reçu.
- **Multi-société** : la société de l'utilisateur ; comptes, codes et plan (`org_type`) de cette société.
- **`docs/api-external.md`** : section « Les codes TVA par défaut proposés — `GET /api/v1/accounts/vat-defaults/proposals`,
  `POST /api/v1/accounts/vat-defaults` » (règle de proposition, indication du plan reconnue sur un compte intact,
  forme du lot, `{ accepted, failed }`, codes d'erreur par élément, ce que le lot ne fait pas : retirer, remplacer,
  toucher une ligne) ; tableau des codes d'erreur (§ 10) : `VAT_DEFAULT_ALREADY_SET` ;
  paragraphe « Interblocages » : la route s'ajoute aux routes rejouées.
- **Serveur MCP** : inchangé (lecture seule ; il n'expose pas les comptes en écriture).

**AC-6 — i18n serveur.** Les messages des refus neufs (`error-vat-default-already-set`) dans les quatre catalogues
(`crates/kesh-i18n/locales/*/messages.ftl`) ; aucune clé de libellé d'audit neuve (AC-4).

**AC-7 — La page « Codes TVA par défaut » (`frontend`).**
- **Où** : `frontend/src/routes/(app)/accounts/vat-defaults/+page.svelte` (+ `+page.ts`, `messages.ts` si le patron
  l'emploie), patron de la page des groupes (`frontend/src/routes/(app)/accounts/groups/`, Story 46-5b) ; un bouton
  « Codes TVA par défaut » dans l'en-tête du plan comptable, à côté de « Créer des groupes »
  (`frontend/src/routes/(app)/accounts/+page.svelte:629-632`, derrière `canModify()`), affiché seulement quand la
  société a au moins un code actif (même source que 81-5b : `listVatCodes`).
- **Le tableau** : numéro, nom, type, proposition (libellé du code par `codeLabel` de 81-1b, ou « Aucun » avec la raison :
  « compte de bilan », « sans TVA d'après le plan comptable », « aucun code actif ne correspond — installez le jeu
  suisse ou créez le code »), source (« d'après le plan comptable » / « d'après le type du compte »), un sélecteur
  natif du code (codes actifs + *Aucun*, valeur initiale = la proposition) et une case « appliquer » cochée quand un
  code est choisi. **Accepter** = laisser ; **corriger** = choisir un autre code ; **laisser vide** = *Aucun* ou décocher.
  Un filtre « afficher aussi les comptes sans proposition » (décoché par défaut). Les comptes exclus se résument en une
  phrase (`excluded`).
- **Envoi** : un bouton « Appliquer (N) » envoie les lignes cochées avec un code, par **lots de 500** au plus (un appel
  par lot, séquentiels) ; le résultat dit combien sont posés et liste les refus avec leur motif traduit
  (`OPTIMISTIC_LOCK_CONFLICT` : « le compte a changé depuis l'affichage, rechargez » ; `VAT_DEFAULT_ALREADY_SET` ;
  `VALIDATION_ERROR` ; `VAT_DEFAULT_ON_VAT_ACCOUNT`) ; la page se relit ensuite (les comptes posés disparaissent du
  tableau).
- Client `getVatDefaultProposals()`, `applyVatDefaults(body)` dans `features/accounts/accounts.api.ts` ; types dans
  `accounts.types.ts` ; fonction pure de construction du corps (`vat-default-proposals.ts`, testée seule : lignes
  cochées avec code seulement, découpage par 500).
- **i18n** : quatre catalogues, un seul repli `i18nMsg` par clé égal à la valeur fr-CH (gardes
  `i18n-un-repli-par-cle.test.ts`, `lint-i18n-ownership`) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
  **recompté** depuis la source après la fusion.
- **Vitest** : rendu (proposition, raison, source), sélection et décochage, filtre, corps envoyé (cas « laisser vide »
  absent du corps ; correction), découpage par 500, affichage des refus, bouton masqué sans code actif et pour la
  Consultation.
- **E2E partiel** (Playwright) : société de démonstration avec jeu suisse ; la page propose `VN` pour 3000 et `405N`
  pour 1500, « Aucun » pour 5000 ; l'utilisateur corrige 3200 vers `VR`, laisse 6500 vide, applique ; le plan comptable
  montre les défauts posés (champ de 81-5b), 6500 sans défaut.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : le bouton dans le plan
  comptable, la page avec propositions, le filtre ouvert, une correction, le résultat avec un refus — jointes au Dev
  Agent Record et au prompt de la revue de code.

**AC-8 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex` : une sous-section « Codes
TVA par défaut proposés » (après « Rôles des comptes ») — ce que Kesh propose et d'après quoi (type et rôle, indication
du plan livré reconnue sur un compte intact), accepter / corriger / laisser vide, ce que le lot ne fait pas (retirer,
remplacer, toucher une ligne : « changer le défaut d'un compte ne touche aucune ligne existante »), renvoi au recodage
des lignes (82-3c). Le PDF n'est pas commité dans la branche (règle des fichiers communs).

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** (aucune ligne de code avant) : 81-4a fusionnée
  (`default_vat_code_id`, `DefaultVatCodeChange`, `update_in_tx` et ses refus, `is_vat_account`, instantané d'audit) ;
  81-1a (`JEU_SUISSE`, `list_by_company`) ; pour la page, 81-1b et 81-5b (`codeLabel`, `listVatCodes`,
  `defaultVatCodeId` des types). Relire les lignes citées (elles bougent avec ces fusions), la construction
  d'`AccountUpdate` dans `apply_groups`, l'ordre de `list_by_company`. Écarts au Change Log, ligne lue citée.
- [ ] **T1 — Règle pure et plans** (AC-1, AC-2) : tests rouges d'abord ; `vat_defaults.rs` ; `ChartEntry.vat_default`,
  `validate_chart`, indications des trois plans, `indication_pour`.
- [ ] **T2 — Lecture et route de proposition** (AC-3) ; tests e2e.
- [ ] **T3 — Lot** (AC-4) : `AccountUpdate::default_vat_code_only`, points de sauvegarde, `{ accepted, failed }`, rejeu ;
  tests e2e.
- [ ] **T4 — Registres, i18n serveur, documentation** (AC-5, AC-6).
- [ ] **T5 — Page** (AC-7) : client, types, page, bouton, i18n, Vitest, E2E partiel, captures.
- [ ] **T6 — Manuel** (AC-8).
- [ ] **T7 — Gates** : par story, nextest (gate complet : la story touche un dépôt de `kesh-db`, ciblage interdit en
  boucle), frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel ; `gate-ci` et E2E complet à la
  fin de l'epic. Base de gate remise à zéro avant tout gate complet. Propagation après chaque correctif : greper
  `vat-defaults`, `vatDefault`, `VAT_DEFAULT_ALREADY_SET`, `MAX_VAT_DEFAULTS_PER_REQUEST` et la valeur `500` sur code,
  fiche, i18n (quatre locales), manuel et `docs/api-external.md`.

## Dev Notes

### L'existant, lu au code (branche de l'epic, `e23b2671d`, sauf mention)

- **Plans** : `ChartEntry` `crates/kesh-core/src/chart_of_accounts/mod.rs:252-287` (marqueurs `rounding_difference`,
  `write_off_nature`, `#[serde(default)]`) ; `resolve_name` `:290` ; `load_chart` `:312` ; `validate_chart` `:329` ;
  test des deux marqueurs `:1349`. Fichiers `crates/kesh-core/assets/charts/{pme,independant,association}.json` (86
  entrées dans `pme.json`, une par ligne, clés `number`, `name` en quatre langues, `type`, `parentNumber`, `role`,
  `postable`, `roundingDifference`, `writeOffNature`).
- **Onboarding** : le plan est chargé par `load_chart(company.org_type.as_str())`, noms résolus dans la langue
  comptable (`crates/kesh-api/src/routes/onboarding.rs:469-473`) — d'où la comparaison aux **quatre** noms.
- **Codes** : `JEU_SUISSE` `crates/kesh-core/src/accounting/vat_codes.rs:392` (21 codes, test `:796`) ;
  `VatCodeKind::form_boxes` ; `list_by_company` `crates/kesh-db/src/repositories/vat_codes.rs:53`.
- **Comptes** (branche de 81-4a, `d8b50bd2a`) : `check_default_vat_code_in_tx` `crates/kesh-db/src/repositories/accounts.rs:869`,
  `update_in_tx` `:1403`, résolution du défaut `:1553-1554`, `apply_groups` `:1832` (sa construction d'`AccountUpdate`
  `:2038`), `list_by_company` (branche de l'epic `:803`).
- **Routes** : `comptable_routes` `crates/kesh-api/src/lib.rs:651`, groupes `:655-658` ; `update_account`
  `crates/kesh-api/src/routes/accounts.rs:555` (contrôle IDOR en tête, aucun refus de clé) ; `apply_groups` et son
  rejeu `:674-766` ; `FailedProposal` `crates/kesh-api/src/routes/reconciliation.rs:600` (patron des champs, le type
  neuf ne le réemploie pas : son identifiant est `bank_transaction_id`) ; points de sauvegarde `:2236-2237`.
- **Écran** : en-tête du plan comptable `frontend/src/routes/(app)/accounts/+page.svelte:620-638` ; page des groupes
  `frontend/src/routes/(app)/accounts/groups/` ; `features/accounts/` (`accounts.api.ts`, `accounts.types.ts`,
  `group-proposals.ts`, patron de fonction pure testée seule).

### Pièges

- **Ne jamais proposer d'office** : rien n'est posé sans l'envoi explicite (conception § 0, principe 6 ; `CLAUDE.md`,
  « un appariement automatique propose, il ne crée jamais »).
- **Pas de numéro dans le code** : les numéros vivent dans les JSON ; le code compare un compte à **son** plan, entrée
  par entrée, numéro **et** type **et** nom.
- **`AccountUpdate` est full-replace** : reprendre tous les champs du compte lu ; un champ oublié serait remis à sa
  valeur par défaut (précédent : la devise, Story 37-1). Le contrôle de `version` d'`update_in_tx` protège d'un compte
  changé entre la lecture et le verrou.
- **`update_in_tx` court-circuite un no-op** (`is_no_op_change`) sans `rollback` : sans effet ici (le défaut change
  toujours, le compte n'en avait pas), mais un test le confirme.
- Le lot suit `CLAUDE.md` § *Pattern batch* : aucune erreur d'élément en `AppError` globale.

### References

- Conception § 0, § 1.2, § 8 point 1, § 9.2, § 11 risque 8, § 12 TVA-2.3.
- Fiches : 81-4a (AC-2, AC-4), 81-1a (AC-6, jeu suisse), 81-1b, 81-5b (AC-1) ; 46-5a / 46-5b (patron de la page de
  lot sur les comptes) ; mère 82-3 (C-82-3-1, C-82-3-2, Q-82-3-1).

## Notes de version

*Ajout, sans migration.* **Codes TVA par défaut proposés** : depuis le plan comptable, Kesh propose un code TVA par
défaut pour chaque compte qui n'en a pas — vente au taux normal pour un produit, impôt préalable sur le matériel pour
une charge, sur les investissements pour une immobilisation, aucun pour un compte de bilan ou de TVA —, affiné pour les
comptes des plans livrés restés intacts (salaires, assurances, amortissements sans TVA ; dons et subventions d'une
association hors champ). Vous acceptez, corrigez ou laissez vide, puis appliquez en une fois ; aucune écriture n'est
touchée. API : `GET /api/v1/accounts/vat-defaults/proposals`, `POST /api/v1/accounts/vat-defaults` (lot, réponse
`{ accepted, failed }`, clés `read-write`).

## Choix autonomes et questions produit

### Choix

- **C-82-3a-1** — *La classe sans numéro* : règle générique par **type** (et rôle de TVA), affinée par une **indication
  du plan livré** (`vatDefault`), donnée JSON et non code. Contexte : la conception dit « d'après sa classe et son rôle »
  et cite les immobilisations, que le type ne distingue pas ; le code refuse toute logique sur les numéros. Alternatives :
  (a) type seul — les immobilisations et les charges sans TVA (salaires, assurances, amortissements) recevraient une
  proposition fausse ou nulle ; (b) numéros (classe 1, 14xx…) en dur — contraire à la règle des rôles et propre au plan
  suisse ; (c) colonne en base — migration, exclue. Réversible : l'indication est une donnée ; un plan livré futur porte
  les siennes.
- **C-82-3a-2** — L'indication ne vaut que pour un compte **intact** (même numéro, même type, l'un des quatre noms de
  l'entrée). Contexte : un compte renuméroté, retypé, renommé, ou créé par l'utilisateur au numéro libre d'un autre,
  n'est plus le compte du plan. Alternative : numéro seul (faux rattachement muet, que `CLAUDE.md` désigne comme le
  vrai danger). Coût : un compte renommé perd l'indication et reçoit la règle du type — l'utilisateur corrige.
- **C-82-3a-3** — Le rôle ne compte que pour exclure les comptes de TVA ; `DefaultRevenue` ou `Receivable` n'ajoutent
  rien au type.
- **C-82-3a-4** — Le lot suit le **patron batch** (`{ accepted, failed }`, un point de sauvegarde par compte), non le
  tout-ou-rien des groupes : chaque compte est indépendant, et une version périmée sur un compte ne doit pas faire
  échouer les 499 autres. Une transaction par lot (conception § 11, risque 8).
- **C-82-3a-5** — Le code se choisit par ses **attributs** (genre, chiffre, catégorie de taux), le code du jeu en tête,
  puis le plus petit `id`. Alternative : par le nom `VN` — perdu si l'utilisateur renomme le code.
- **C-82-3a-6** — Pas de découpage supplémentaire (cinq modules, à la borne) ; échappatoire de la page en `82-3a2`.
- **C-82-3a-7** — Seuls les comptes actifs, imputables, sans défaut et hors TVA sont listés ; les autres sont comptés.
  Les comptes portant déjà un défaut ne reçoivent pas de « nouvelle proposition » : on ne remplace pas un choix de
  l'utilisateur (principe 6).
- **C-82-3a-8** — Borne du lot : **500** comptes par requête (les plans livrés en ont moins de cent ; une société en a
  rarement plus de quelques centaines) ; l'écran découpe au-delà.
- **C-82-3a-9** — Aucune action d'audit neuve : `account.updated` par compte suffit (avant / après portent
  `defaultVatCodeId`). Alternative : une entrée de lot — redondante.
- **C-82-3a-10** — Clés d'API `read-write` admises (régime du `PUT` d'un compte) ; la page des groupes, qui les refuse,
  n'est pas le patron des droits.

### Questions produit

- **Q-82-3a-1** — Une société **non inscrite** voit-elle le bouton ? Proposé : oui dès qu'elle a un code actif (le jeu
  est installé à toute société neuve) — poser des défauts avant l'inscription ne code aucune ligne (la proposition de
  ligne de 81-4b ne propose alors que les codes hors champ). Alternative : masquer comme le champ de 81-5b
  (`showVatCodeField`, société non inscrite → masqué). À trancher avec 81-5b pour que les deux écrans disent la même
  chose.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-3 : huit AC, cinq modules (pas de découpage
  de plus, échappatoire de la page), dépendances 81-1a (fusionnée), 81-4a (en revue), 81-1b (en revue), 81-5b (fiche).
  Choix C-82-3a-1 à C-82-3a-10, question Q-82-3a-1. Statut `drafted`, validation à lancer.
