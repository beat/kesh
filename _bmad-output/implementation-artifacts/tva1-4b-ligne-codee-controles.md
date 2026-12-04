# Story tva1-4b : Ligne d'écriture codée, proposition, contrôles et scission

Status: drafted

<!-- Fille de tva1-4 (découpée le 2026-12-04, règle de splitting préventif : sept modules). Partie B de la fiche mère
     `tva1-4-ligne-codee-serveur.md` (statut `split`). Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (fichier `_bmad-output/planning-artifacts/epic-tva-1-codes.md`).
**Branche** : `story/tva1-4b-ligne-codee-controles`, partie de `epic/tva-1-codes` **après la fusion de tva1-4a et de
tva1-3**. **Issue** : refs #396 (aucune fermeture : #396 se ferme en TVA-5.5 ; commits et PR en `refs #396`).
**Migration** : aucune (la migration est celle de tva1-4a). **Dépend de** : **tva1-4a** (colonnes, `LineVat`,
`VatLineRole`, rôles de compte, `defaultVatCodeId`, formes de requête et de réponse) ; **tva1-3** (réglage en vigueur à
une date : `vat_settings::status_at`) ; tva1-1a (codes, équivalences, `VatMethod`, `MethodSet`) ; tva1-2a pour l'accès
daté aux taux (`find_for_category_at_date` et le prédicat daté unique) — si tva1-2a n'est pas fusionnée au démarrage,
voir T0. **Bloque** : tva1-5 (le formulaire d'écriture).

**Modules touchés : quatre** — `kesh-core` (fonctions pures de proposition, de contrôle et de scission), `kesh-db`
(lecture du réglage à la date dans la transaction, accès aux taux, lecture des comptes étendue), `kesh-api` (route de
proposition, refus, avertissements, audit), `kesh-i18n` (messages serveur). Sous la borne de cinq ; le frontend n'est pas
touché (tva1-5).

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA** (et d'intégrateur qui passe ses
écritures par l'API),
je veux que Kesh **refuse à l'enregistrement les codages impossibles** selon le réglage TVA de la date de l'écriture,
**m'avertisse quand la TVA s'écarte de base × taux**, et **propose un code par défaut** par une route de lecture,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1) sans
qu'aucune écriture sans code ne change de comportement.

## Contexte

Conception finale de la TVA opposable (hors dépôt, cité « conception ») :

- **§ 1.3** — **Ordre de proposition** : code saisi, code de l'article (documents), défaut du compte ; si ce défaut
  n'est pas valide pour la méthode en vigueur à la date, son équivalent pour cette méthode ; à défaut, aucun.
  **Contrôles** à l'enregistrement, avec la date de la ligne et les réglages de l'année : refus (code inactif ou non
  valide pour la méthode ; code imposable ou d'impôt préalable hors assujettissement ; ligne de TVA hors compte de TVA
  ou base sur un compte de TVA ; ligne de TVA en TDFN ou taux forfaitaire ; code de vente au débit d'une charge ; ligne
  `tax` sans base sauf `vat_base_amount` ; groupe à deux codes) et **avertissement** (TVA écartée de base × taux de plus
  d'un centime par ligne de base ; Kesh ne recalcule pas : la TVA déductible est celle qui a été facturée, art. 28
  al. 1 LTVA, #396 c).
- **§ 3.1, déductibilité** (#393) — la part non déductible d'un code d'achat (`deductible_pct` < 100) ne va pas au
  compte d'impôt préalable : la ligne de TVA se scinde en une part déductible (compte de TVA) et une part non
  déductible, portée au compte de la charge.
- **§ 9.2, ligne TVA-1** : **refus neufs limités aux champs neufs**.

Principe d'ensemble : **une écriture sans attribut de TVA se comporte exactement comme avant** — mêmes refus, même JSON,
même audit à l'octet, aucune lecture neuve en base. Les colonnes, rôles de compte, formes de requête et contrôles de
**forme** sont ceux de tva1-4a ; cette story ajoute les contrôles **de fond**, qui lisent la base.

## Découpage (2026-12-04) — correspondance avec la fiche mère

Fille de `tva1-4-ligne-codee-serveur.md` (statut `split`) : partie B. Les AC sont **renumérotés** :

| Cette fiche | Fiche mère |
|---|---|
| AC-1 — Le réglage de la date | AC-8 |
| AC-2 — Fonctions pures (`kesh-core`) | AC-9 |
| AC-3 — Proposition, route de lecture | AC-10 |
| AC-4 — Contrôles à l'enregistrement, refus | AC-11 |
| AC-5 — Avertissement base × taux, et scission | AC-12 |
| AC-6 — `docs/api-external.md` et i18n (part B) | AC-13 (part B) |

Les AC-1 à AC-7 de la mère (schéma, rôles, entités, comptes, API de forme, inventaire, sauvegarde) sont dans tva1-4a ;
leurs références dans le texte ci-dessous se lisent « AC-n de tva1-4a ».

## Acceptance Criteria

**AC-1 — Le réglage de la date.** *(Mère : AC-8.)* Les contrôles et la proposition lisent `vat_settings::status_at(executor,
company_id, date)` de tva1-3 (AC-9 de sa fiche), **dans la transaction** de l'écriture, à la date de l'écriture
(`journal_entries.entry_date`, la seule date ; les lignes n'en ont pas). `StatutTva::NonAssujetti` ou
`Assujetti { reglage.method, … }`. Rien n'est lu en base si aucune ligne de l'écriture ne porte d'attribut de TVA.

**AC-2 — Fonctions pures (`kesh-core`).** *(Mère : AC-9.)* Le module `crates/kesh-core/src/accounting/vat_lines.rs`, **créé par tva1-4a** (`VatLineRole`, `LineVat`, déclaration et ré-export dans `accounting/mod.rs`) et que cette story complète :
- `proposer_code(entree: EntreeProposition) -> Proposition` : `entree` = code saisi, code de l'article (toujours
  `None` dans cette story : **hors périmètre jusqu'à TVA-5**, le paramètre existe pour l'ordre), défaut du compte
  (`id`, `actif`, `methods`), équivalences du défaut (méthode → code, avec `actif` et `methods` du code cible), statut
  de la date ; `Proposition { code_id: Option<i64>, source: Option<SourceProposition> }`, `SourceProposition` ∈
  `Saisi`, `Article`, `Compte`, `Equivalence`. Règles : le saisi l'emporte ; sinon l'article ; sinon le défaut **s'il
  est actif et valide pour la méthode** ; sinon son équivalent actif et valide pour la méthode ; sinon rien. Société
  **non assujettie** à la date : aucun code proposé hors saisi (un défaut imposable y serait refusé, AC-4). Tests : chaque branche, défaut inactif, équivalent inactif, équivalent non valide, aucune équivalence pour
  la méthode, non assujettie.
- `controler_lignes(lignes: &[LigneACoder], statut, codes: &HashMap<i64, CodeLu>, taux: &HashMap<i64, Option<Decimal>>)
  -> Result<Vec<AvertissementTva>, RefusTva>` : l'ordre des refus de l'AC-4 ; `RefusTva { ligne: usize, motif }`.
- `scinder_tva(montant: Decimal, deductible_pct: Decimal) -> (Decimal, Decimal)` : part déductible =
  `arrondi_centime(montant × pct / 100)` (arrondi de `line_vat_amount`, `accounting/vat.rs:40`), non déductible =
  `montant − déductible` ; somme exacte ; tests à 100, 0, 50, 33,33 et sur des montants à demi-centime.

**AC-3 — Proposition, route de lecture.** *(Mère : AC-10.)* `GET /api/v1/vat-codes/proposal?accountId=…&date=AAAA-MM-JJ` (tout rôle
authentifié, clés d'API comprises, patron des lectures de `routes/vat_codes.rs`) rend `{ "vatCodeId": n|null,
"source": "account"|"equivalence"|null, "method": "effective"|"net_tax_rate"|"flat_rate"|null }` (`method` `null` hors
assujettissement) ; `accountId` d'une autre société → `404` ; paramètres absents ou mal formés → `400
VALIDATION_ERROR` nommant le paramètre (`date` analysé à la main, patron du `GET /vat-settings/status` de tva1-3).
C'est la source unique de la proposition pour tva1-5 (C-4-13). **Le serveur ne recopie jamais d'office** le défaut sur
une ligne reçue sans `vat` : le contrat des clients existants ne change pas (C-4-14, Q-4-4).

**AC-4 — Contrôles à l'enregistrement, refus.** *(Mère : AC-11.)* **Lecture des codes (C-0-4)** : le code de
chaque ligne se lit par la fonction existante, **non verrouillante**, `vat_codes::find_by_id_for_company`
(`repositories/vat_codes.rs:108`) ; aucune lecture verrouillante, aucun verrou de `companies` avancé, aucun rejeu
ajouté. Un code supprimé entre cette lecture et l'`INSERT` des lignes échoue à la clé étrangère (1452), que tva1-4a
traduit en `400 VALIDATION_ERROR` nommant `lines[].vat.codeId` (sans `details.line`) ; un code dont les champs
structurants changent pendant l'écriture fait juger la ligne sur l'état lu — limite écrite par tva1-4a (AC-7, issue
tracée). Pour toute écriture dont une ligne porte `vat`, au `POST` et au `PUT`,
dans la transaction, **après** le contrôle des comptes (`validate_lines_accounts_in_tx`, `journal_entries.rs:269`,
étendu pour lire `role`, `account_type` et `default_vat_code_id`) et le contrôle des devises (`:2166` au `PUT`, son
pendant au `POST`), **avant** `PERIOD_LOCKED` (`:2185`) ; l'ordre se documente au doc-comment d'`update_in_tx`
(`:1979-1995`) et de son pendant. Le premier refus rencontré, ligne par ligne dans l'ordre de la requête puis groupe
par groupe, est rendu en **`400`** par une variante dédiée d'`AppError` (patron `VatCodeDuplicate`, `errors.rs:1026`,
`:4092`) avec `details: { "line": n }` (1-based, comme `ValidationAtLine`) et, pour les refus de groupe, `"group": g` ;
message i18n `error-vat-line-<motif>` dans les **quatre** catalogues. Codes :

| Ordre | Code | Condition |
|---|---|---|
| 1 | `VAT_CODE_NOT_FOUND` | `codeId` inconnu ou d'une autre société |
| 2 | `VAT_CODE_INACTIVE` | code inactif — **sauf**, au `PUT`, s'il était déjà porté par une ligne de l'écriture avant la modification (C-4-15) |
| 3 | `VAT_CODE_NOT_REGISTERED` | date hors assujettissement (`NonAssujetti`) et code imposable ou d'impôt préalable : genre `sale` avec `rate_category` non nulle, `purchase`, `acquisition`, `correction` (C-4-16) |
| 4 | `VAT_CODE_NOT_VALID_FOR_METHOD` | assujettie et code non valide pour la méthode de l'année (`MethodSet::contains`) |
| 5 | `VAT_TAX_LINE_NOT_ALLOWED` | rôle `tax` et méthode `net_tax_rate` ou `flat_rate` (conception § 1.4) |
| 6 | `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` | rôle `tax` sur un compte dont le rôle n'est ni `VatPayable` ni `VatRecoverable` (C-4-17) |
| 7 | `VAT_BASE_LINE_ON_VAT_ACCOUNT` | rôle `base` sur un compte de rôle `VatPayable`, `VatRecoverable`, `VatPayableDeferred` ou `VatRecoverableDeferred` |
| 8 | `VAT_SALE_CODE_ON_EXPENSE_DEBIT` | code de genre `sale`, ligne au débit, compte de type `Expense` |
| 9 | `VAT_GROUP_MIXED_CODES` | deux codes différents dans un même groupe (par groupe) |
| 10 | `VAT_TAX_LINE_WITHOUT_BASE` | ligne `tax` sans `baseAmount` dans un groupe qui n'a aucune ligne `base` (par groupe) |

Les refus de forme de l'AC-5 de tva1-4a et le refus des rôles différés passent avant. Rien n'est écrit en cas de refus.
Tests : un test par code (au `POST` et, pour 2, au `PUT`), un test d'ordre (deux refus sur une écriture, le premier
rendu), un test « écriture sans TVA » où aucune de ces lectures n'a lieu (comportement et audit identiques), isolation
entre deux sociétés, un test par statut (non assujettie, effective, TDFN).

**AC-5 — Avertissement base × taux, et scission.** *(Mère : AC-12.)* Pour chaque ligne `tax` d'un groupe dont le code a une
`rate_category` : taux = `vat_rates` de cette catégorie **à la date de l'écriture** par l'accès daté de tva1-2a
(`find_for_category_at_date`, en version générique sur l'exécuteur) ; base `B` = `baseAmount` de la ligne s'il est
posé, sinon la somme des lignes `base` du groupe (crédit moins débit en valeur absolue, sens de la ligne `tax`
ignoré) ; attendu = `line_vat_amount(B, taux)` ; si la ligne est sur un compte `VatRecoverable` et que
`deductible_pct` < 100, attendu = part déductible de `scinder_tva(attendu, pct)`. Écart > 0,01 × max(1, nombre de
lignes `base` du groupe) → avertissement `{ "code": "VAT_AMOUNT_DEVIATION", "line": n, "group": g, "expected":
"…", "found": "…" }`. Aucun taux à la date pour la catégorie → avertissement `VAT_RATE_MISSING_AT_DATE` (`line`,
`group`, `category`), sans refus (le refus d'un taux absent est l'affaire de tva1-2a pour les documents). Kesh **ne
recalcule rien** et n'écrit aucune ligne de lui-même.
- **Scission** (conception § 3.1) : la part non déductible se porte au compte de la charge par une **ligne ordinaire,
  sans attribut de TVA** (C-4-18, Q-4-1) ; la part déductible est la ligne `tax` sur le compte d'impôt préalable. Le
  serveur la **contrôle** par l'avertissement ci-dessus ; la saisie qui la produit est celle de tva1-5, avec
  `scinder_tva` (exposée par une table de vecteurs de test partagée, à recopier dans le test TypeScript de tva1-5).
- **Réponse** : `POST` et `PUT` portent `warnings: [ … ]` **omis** quand il est vide (le JSON d'une écriture sans
  avertissement ne change pas) ; `JournalEntryResponse` (`:210`).
- **Audit** (principe 5 de la conception) : les détails de `journal_entry.created` (`:904-915`) et de
  `journal_entry.updated` (`:2276-2286`) portent `vatWarnings` quand il en est — absent sinon (octets inchangés).
- Tests : TVA exacte, à un centime (pas d'avertissement), à deux centimes (avertissement), deux bases dans un groupe
  (tolérance 0,02), `baseAmount`, déductible à 50 %, catégorie sans taux à la date, taux 2023 (7,7) pour une écriture
  de 2023 et 8,1 pour 2024.

**AC-6 — `docs/api-external.md` et i18n (part de la story).** *(Correspond à l'AC-13 de la fiche mère, part B.)*
- `docs/api-external.md` : § « Saisir une écriture » / « Modifier une écriture » : les refus de fond (tableau de l'AC-4),
  `warnings` (forme, omis quand vide) ; la route de proposition `GET /vat-codes/proposal` ; tableau des codes d'erreur
  (§ 10) complété des dix codes ; « *depuis la release de l'Epic TVA-1* » (C-1a-dev-7).
- Catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : `error-vat-line-*` (dix motifs de
  l'AC-4), dans un **bloc propre** à la story ; les garde-fous i18n du dépôt (propriété des clés, `sitesTotal` si une
  clé serveur y est comptée) relus à T0 et recomptés.
- Manuel utilisateur : **rien dans cette story** (aucun contrôle visible avant tva1-5, qui documente la saisie) ; le
  manuel d'administration ne change pas.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [ ] **T0 — Relectures** (AC-1, AC-5) : fusions de tva1-4a, de tva1-3 et de tva1-2a dans la branche de l'epic
  constatées (`status_at`, accès daté générique ; à défaut de tva1-2a, rendre `find_for_category_at_date` générique sur
  l'exécuteur dans cette story et le dire au Change Log) ; relire au code les points d'insertion (`create_in_tx_inner`,
  `update_in_tx`, doc-comments d'ordre) ; garde i18n.
- [ ] **T1 — Fonctions pures** (AC-2) : tests unitaires de `proposer_code`, `controler_lignes`, `scinder_tva` (rouges),
  puis le module.
- [ ] **T2 — Contrôles et avertissements** (AC-1, AC-4, AC-5) : tests e2e par code et par statut (montage de
  `vat_settings` par le dépôt de tva1-3), puis le branchement dans `create_in_tx_inner` et `update_in_tx`.
- [ ] **T3 — Proposition** (AC-3) : tests de la route, puis la route (registres de routes, `audit_route_registry.rs` et
  `admin_pat_denied_e2e.rs`, relus : un registre des lectures, s'il en est un, la reçoit).
- [ ] **T4 — Documentation et i18n** (AC-6).
- [ ] **T5 — Gates** : nextest **complète** (la story touche `kesh-db`), gate frontend (aucun fichier frontend touché :
  non-régression), E2E partiel des specs touchant les écritures (`journal-entries*.spec.ts`,
  `vat-purchase-assistant.spec.ts`), au dernier commit de code ; ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code (branche de l'epic, `0b1a1bf75`)

- **`PUT`** : `modification_guard` (`crates/kesh-db/src/repositories/journal_entries.rs:2118`), comptes (`:2151`), devises
  (`:2166`), verrou de période (`:2185`), lettrage (`:2201`), no-op (`:2214`), `DELETE` (`:2224`), en-tête
  (`:2229-2241`), `insert_lines` (`:2242`), équilibre (`:2245`), audit (`:2276`). `validate_lines_accounts_in_tx`
  (`:269`) ; `create_in_tx_inner` (`:579`).
- **API** : `routes/journal_entries.rs` — `parse_entry_body` (`:667`), `JournalEntryResponse` (`:210`) ; erreurs :
  `AppError::Validation` (`errors.rs:195`, français littéral), `ValidationAtLine` (`:662`), variantes i18n par `t_args`
  (`:78`) — patron `VatCodeDuplicate` (`:1026`, `:4092`). Avertissements non bloquants : aucun sur les écritures ;
  précédents `provider_imports.rs:192` (`ImportWarning`), `bank_statements_manual.rs:79`.
- **Codes** : `VatCode` (`entities/vat_code.rs:22`, `kind()`, `methods()`), `VatCodeEquivalence` (`:64`) ;
  `vat_codes::find_by_id_for_company` (`repositories/vat_codes.rs:108`, transaction, **non verrouillante**, celle qui lit le
  code d'une ligne, AC-4, C-0-4), `equivalences_of_in_tx` (`:124`).
- **Taux** : `vat_rates::find_for_category_at_date(pool, company_id, category, date)` (`repositories/vat_rates.rs:89`,
  pool seulement à la fiche ; tva1-2a en fait l'accès daté unique) ; `line_vat_amount` (`kesh-core/src/accounting/vat.rs:40`).
- **Réglages** : `vat_settings::status_at` de tva1-3 (fiche `tva1-3-reglages-tva-par-annee.md`, AC-9), générique en
  exécuteur, deux requêtes indexées.
- **Assistant d'achat** : `frontend/src/lib/features/journal-entries/vat-purchase.ts` calcule côté client et poste des
  lignes ordinaires ; aucun calcul de TVA côté serveur sur les écritures saisies (inchangé ici).

### Pièges

- **Rien ne change pour une écriture sans TVA** : ni lecture neuve, ni champ neuf au JSON, ni octet neuf à l'audit. Un
  test le constate sur une écriture existante.
- **`registered_to` inclusif, `valid_to` exclusif** (tva1-3, Pièges) : ne pas recopier un prédicat.
- **Le jour** : la date de l'écriture, jamais `state.horloge` ; aucune forme interdite par `date_du_jour_garde.rs`.
- **Ne pas classer « compte de TVA » par numéro** (1170/1171, 2200/2201 : l'impôt anticipé n'est pas la TVA, Story
  18-1) : par le rôle seulement.
- **Propagation** : après tout correctif de revue, greper le symptôme (`VAT_*`, `vat_lines`, `warnings`) sur code,
  fiche, `docs/api-external.md` et les quatre catalogues.

### Choix et questions de cette fiche (registre `epic-tva-1-choix-autonomes.md`)

Choix **C-4-13 à C-4-18** (route de proposition, pas de recopie d'office, code inactif admis au `PUT`, codes refusés hors
assujettissement, « compte de TVA » par le rôle, scission) ; **C-4-19** (le découpage). Questions **Q-4-1**, **Q-4-2**,
**Q-4-4**, **Q-4-5** ; **Q-4-6** (dérogation : l'epic compte neuf stories).

### Project Structure Notes

Fichier neuf : `crates/kesh-api/tests/journal_entries_vat_e2e.rs` (nom
libre). Modifiés : ceux cités aux AC, dont `crates/kesh-core/src/accounting/vat_lines.rs` (créé par tva1-4a, complété ici de ses fonctions). Aucune migration, aucun fichier du frontend.

### References

- Conception finale (hors dépôt) : § 0 (principes 1, 3, 5, 7), § 1.3, § 3.1 (déductibilité), § 9.2 (TVA-1).
- Fiches `tva1-4a-ligne-codee-schema.md`, `tva1-1a-codes-tva-serveur.md` (C-1a-rp1-3), `tva1-3-reglages-tva-par-annee.md`
  (AC-9), `tva1-2a-taux-a-la-date-serveur.md` (AC-1), fiche mère `tva1-4-ligne-codee-serveur.md` (`split`).
- `CLAUDE.md` : *Règle de splitting préventif*, *Review Iteration Rule*.

## Notes de version

- **Contrôles de TVA sur les lignes codées (API)** : Kesh refuse les codages impossibles selon le réglage TVA de la
  date de l'écriture (société non assujettie, méthode, ligne de TVA hors compte de TVA, groupe incohérent…) et avertit
  (`warnings`) quand la TVA s'écarte de base × taux. Les écritures sans code ne changent pas.
- **Proposition d'un code** : `GET /api/v1/vat-codes/proposal` rend le code proposé pour un compte et une date
  (défaut du compte, ou son équivalent pour la méthode en vigueur). Kesh ne recopie jamais le défaut d'office.

## Questions produit

Reportées au registre `epic-tva-1-choix-autonomes.md` ; le développement suit la proposition en attendant.

- **Q-4-1** — Part non déductible : ligne ordinaire, sans code, sur le compte de la charge (proposition), ou ligne
  codée (même code, rôle `base`) ? La seconde garde la trace du code mais fausserait la somme des bases du groupe.
- **Q-4-2** — « Compte de TVA » : par le rôle du compte seul (proposition), ou aussi par les désignations des
  paramètres de facturation ?
- **Q-4-4** — Le serveur ne recopie pas d'office le défaut du compte sur une ligne reçue sans code (proposition :
  contrat inchangé pour les intégrations ; la concordance de TVA-3 signalera les lignes de TVA sans code).
- **Q-4-5** — Codes refusés hors assujettissement : `sale` imposables, `purchase`, `acquisition`, `correction`
  (proposition) ; `outside` et les ventes sans catégorie (220, 230…) restent admis.
- **Q-4-6** — Dérogation à la borne de six stories de l'epic (neuf stories, par les découpages de tva1-1, tva1-2 et
  tva1-4). *Proposition suivie* : oui, la découpe n'ajoute rien au périmètre.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-04 — **Découpage (2026-12-04)** : fille de tva1-4 (partie B de la fiche mère, AC-8 à AC-12 devenus AC-1 à
  AC-5, plus la part B de l'AC-13 devenue AC-6), quatre modules, sans dérogation de modules (choix C-4-19, question
  Q-4-6 pour l'epic). Reprend les choix C-4-13 à C-4-18 de la mère. Dépend de tva1-4a et de tva1-3.
- 2026-12-04 — **Correction (validation P2 de tva1-4a)** : `vat_lines.rs` n'est plus un fichier neuf de cette story —
  tva1-4a le crée (`VatLineRole`, `LineVat`) ; l'AC-2 et les *Project Structure Notes* disent désormais que tva1-4b le
  complète. Aucun autre changement.
- 2026-12-04 — **Correction (validation P4 de tva1-4a)** : l'AC-4 et les Dev Notes lisent le code de chaque ligne par
  `find_by_id_for_company_locked(…, Partage)` (créée par tva1-4a, C-4a-p3-1) et non par `find_by_id_for_company`, avec
  l'ordre `companies` → code : à la création, `companies` en partage avant la première lecture d'un code (seulement si
  une ligne porte `vat`), à la modification, lecture avant le `DELETE` des lignes (C-4a-p4-2). Aucun autre changement.
- 2026-12-04 — **Correction (validation P5 de tva1-4a, décision C-0-4)** : le dispositif de verrous est retiré. L'AC-4
  et les Dev Notes lisent le code de chaque ligne par `find_by_id_for_company` (non verrouillante) ; plus de
  `find_by_id_for_company_locked`, plus d'ordre `companies` → code ni de verrou de `companies` avancé à la création.
  Un code supprimé entre la lecture et l'`INSERT` rend le `400` de la traduction de la 1452 de tva1-4a (`lines[].vat.codeId`) ;
  la fenêtre d'un `PUT` structurant concurrent est une limite écrite par tva1-4a. Aucun autre changement.
