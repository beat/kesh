# Story 81-5 : Ligne d'écriture codée, côté saisie

Status: drafted

<!-- Fiche écrite le 2026-12-05 (bmad-create-story, non interactive). Statut `drafted` jusqu'à la clôture de la boucle
     de validation. Les lignes citées valent à `b293a4a8c` (branche `story/tva1-5-ligne-codee-saisie`, partie de
     `epic/tva-1-codes` : main v0.24.0, 81-1a, 81-2a, 81-3), sans le code de 81-1b, 81-2b, 81-4a ni 81-4b. -->

**Epic** : 81 — Codes TVA, réglages par année, ligne codée (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`,
ligne « tva1-5 » ; conception § 12, ligne 1.5). **Branche** : `story/tva1-5-ligne-codee-saisie`, partie de
`epic/tva-1-codes`, **après la fusion de 81-4a et 81-4b** dans la branche de l'epic. **Issue** : refs #396 (aucune
fermeture : #396 se ferme en TVA-5.5 ; commits et PR en `refs #396`). **Migration** : aucune.

**Dépend de** :
- **81-4a** (colonnes et transport) : objet `vat` des lignes (`VatLineRequest` / réponse `{ codeId, role, group,
  baseAmount? }`, omis sans TVA), `defaultVatCodeId` des comptes (absent = inchangé, `null` = retiré, omis de la
  réponse quand il n'est pas posé, C-4a-v1-4), rôles de compte `VatPayableDeferred` et `VatRecoverableDeferred`
  (C-4-7 laisse l'écran à cette story), et **C-4a-p3-2** : un `PUT` dont une ligne omet `vat` l'écrit sans code ;
- **81-4b** (contrôles) : route `GET /api/v1/vat-codes/proposal?accountId=&date=` (`{ vatCodeId, source, method }`,
  C-4-13, source unique de la proposition), dix refus de fond en `400` avec `details.line` (et `details.group`,
  `details.reason`), `warnings` de la réponse du `POST` / `PUT` (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`),
  `scinder_tva` et sa table de vecteurs de test partagée (AC-5 de 81-4b : « à recopier dans le test TypeScript de
  tva1-5 ») ;
- **81-1b** (écran des codes) : feature `frontend/src/lib/features/vat-codes/` (types, client de `GET /vat-codes`) —
  cette story l'**emploie** et ne la recopie pas ; si 81-1b n'est pas fusionnée au démarrage, T0 ;
- **81-2b** (taux à la date, écrans) : chargeur daté `frontend/src/lib/features/vat-rates/vat-rates-at-date.svelte.ts`
  (un seul chargeur des taux à une date, DRY, AC-1 de 81-2b) ;
- **81-3** (réglages par année) : `GET /api/v1/vat-settings/status?date=` et son client
  `getVatStatus(date)` (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:34`, type `VatStatusResponse`,
  `vat-settings.types.ts:58-64`).

**Modules touchés (règle de splitting, choix C-0-2 : crates Rust et paquets npm seuls) : trois** — `frontend`
(formulaire, fiche de l'écriture, écran des comptes, vues du grand livre et du journal, tests), `kesh-i18n` (textes des
écrans, quatre locales), `kesh-report` (le code de la ligne au JSON du grand livre et du journal). `kesh-api` n'est
pas touché : les routes des rapports sérialisent les structures de `kesh-report` telles quelles
(`crates/kesh-api/src/routes/reports.rs:400-410`, `:492`). Hors modules : `docs/manual/fr/chapitres/utilisateur/*.tex`,
`docs/api-external.md`.

⚠️ **Signal de taille (sans splitting de modules)** : trois modules, sous la borne ; mais la story porte quatre écrans
(formulaire et fiche de l'écriture, écran des comptes, grand livre, journal). **Découpe proposée, non appliquée** :
**81-5a** — formulaire et fiche de l'écriture (AC-1 à AC-9, AC-12 part formulaire, AC-13 à AC-15 part formulaire ;
`frontend`, `kesh-i18n`) ; **81-5b** — écran des comptes, grand livre et journal (AC-10, AC-11, et leur part des AC-12
à AC-15 ; `frontend`, `kesh-i18n`, `kesh-report`). La validation tranche (registre C-5-13, Q-5-6).

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA**,
je veux **choisir le code TVA de chaque ligne de mon écriture, voir Kesh me proposer celui du compte, générer la ligne
de TVA liée à sa base (scindée si la TVA n'est que partiellement déductible) et être averti d'un écart**, puis
**retrouver ce code au grand livre, au journal et sur la fiche de l'écriture**,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1), sans que
la saisie d'une société sans TVA ne change.

## Contexte

Conception finale de la TVA opposable (hors dépôt, citée « conception ») :

- **§ 1.3** — la ligne porte `vat_code_id`, `vat_role` (`base`, `tax`, …), `vat_group` (« deux bases au même code
  partagent une ligne de TVA, deux codes en ont deux »), `vat_base_amount` (base déclarée d'une ligne de TVA sans base
  dans l'écriture). **Ordre de proposition** : code saisi, code de l'article (documents, hors périmètre), défaut du
  compte, son équivalent pour la méthode à la date ; à défaut, aucun. Avertissement quand la TVA s'écarte de base ×
  taux de plus d'un centime par ligne de base ; **Kesh ne recalcule pas** la TVA facturée (art. 28 al. 1 LTVA, #396 c).
- **§ 1.4, dernier point** — en TDFN et en taux forfaitaire, la ligne de vente porte un code d'activité, en rôle
  `base`, pour le montant **TVA comprise**, et **aucune ligne de TVA** (refus `VAT_TAX_LINE_NOT_ALLOWED` de 81-4b).
- **§ 3.1, déductibilité** (#393) — la part non déductible d'un code d'achat ne va pas au compte d'impôt préalable :
  « À la saisie, Kesh scinde la ligne de TVA en une part déductible (compte de TVA) et une part non déductible, portée
  au compte de la charge » ; ligne ordinaire sans code (C-4-18).
- **§ 12, ligne 1.5** — formulaire d'écriture : colonne de code, proposition, ligne de TVA générée et liée, écart
  d'arrondi averti ; code affiché au grand livre et au journal. **TVA-2.1** passera l'assistant d'achat au serveur
  (« le calcul frontal retiré ») : cette story ne le refait pas, mais ne le casse pas.

Principe d'ensemble : **une société sans code TVA actif voit exactement le formulaire d'aujourd'hui** (pas de colonne,
aucun appel neuf), comme la colonne analytique n'apparaît que s'il y a des comptes analytiques
(`JournalEntryForm.svelte:193-196`). Le serveur reste juge (81-4b) : l'écran propose, génère et avertit, il ne
refuse rien que le serveur admettrait.

Note du mainteneur : les réglages TVA iront dans l'onglet TVA de *Paramètres* (`/settings/vat`), préparé par un epic
interne — sans effet ici, sinon que les renvois du manuel et des messages nomment *Paramètres → TVA* et
*Paramètres → Codes TVA* tels qu'ils existent au développement (relus à T0).

## Acceptance Criteria

### Formulaire d'écriture

**AC-1 — Colonne « Code TVA », sans effet pour une société sans code.** `JournalEntryForm.svelte` reçoit une prop
`vatCodes: VatCodeResponse[]` (défaut `[]`, type de la feature `vat-codes` de 81-1b), chargée par les deux pages qui
montent le formulaire (`routes/(app)/journal-entries/+page.svelte:421`, `routes/(app)/journal-entries/[id]/+page.svelte:610`)
comme les comptes analytiques (`projects`). Colonne affichée si `vatCodes` compte au moins un code actif **ou** si une
ligne porte un code (patron `showProjectColumn`, `:193-196` ; `tableColCount` suit, `:196`). La cellule offre une
liste des codes **actifs** (code court et libellé résolu par `i18nMsg(label, label)`), plus *Aucun* ; un code inactif
déjà porté par une ligne relue s'affiche et reste choisi (patron du compte analytique absent, `:1134-1138` ; le serveur
l'admet au `PUT`, C-4-15). Sans colonne, **aucun** appel neuf n'est fait (ni statut, ni taux, ni proposition) — test :
les tests existants du formulaire (`JournalEntryForm.*.test.ts`), qui ne passent pas `vatCodes`, restent verts sans
modification de leurs mocks, et un test neuf constate l'absence d'appel.

**AC-2 — Réglage de la date et taux à la date.** Quand la colonne est affichée, le formulaire lit le statut TVA de la
date de l'écriture par `getVatStatus(entryDate)` (81-3), une fois par date valide (même rebond que les cours,
`refreshOnDate`, `:306-318`, et même garde de date, `lookupDateValid`, `:249`), réponse périmée ignorée ; et les taux
à cette date par le chargeur daté de 81-2b (une instance par formulaire). `méthode` = `setting.method` si `subject`,
sinon aucune. Échec du statut : aucune génération (AC-4), un avis discret « Réglage TVA illisible : la ligne de TVA
n'est pas générée » ; la saisie reste possible (le serveur juge).

**AC-3 — Proposition du code.** Au choix d'un compte sur une ligne (`selectAccount`, `:321`), si la colonne est
affichée et que la ligne n'a pas de code **choisi par l'utilisateur**, le formulaire appelle
`GET /vat-codes/proposal?accountId=&date=` (81-4b, client neuf `proposeVatCode` dans la feature `vat-codes`) et pose
`vatCodeId` s'il n'est pas `null`, avec la provenance (`account` ou `equivalence`) rendue lisible : « proposé par le
compte » / « équivalent pour la méthode ». Choisir un code, ou *Aucun*, marque la ligne « choisie » : aucune
proposition ne la touche plus. Au changement de date, les lignes dont le code vient d'une proposition sont reproposées
(la méthode a pu changer) ; une réponse périmée (compte ou date changés depuis) est ignorée (compteur de séquence par
ligne, patron `reloadSeq`). Un compte de rôle `VatPayable`, `VatRecoverable` ou d'une variante différée n'est jamais
proposé (aucun défaut, C-4a). Échec de la proposition : aucun code posé, sans message bloquant. Tests : proposition
posée, `null`, réponse périmée ignorée, ligne choisie non touchée, reproposition au changement de date.

**AC-4 — Rôle, groupe, ligne de TVA générée et liée.** Fonctions pures dans un module neuf
`frontend/src/lib/features/journal-entries/vat-lines.ts` (testé seul), appelées par le formulaire :
- **rôle dérivé du compte** (C-5-11) : une ligne codée sur un compte de rôle `VatPayable` ou `VatRecoverable` est
  `tax`, toute autre ligne codée est `base` (les rôles différés ne sont pas offerts, `VAT_ROLE_DEFERRED_NOT_SUPPORTED`
  jusqu'à TVA-7) ;
- **groupe par code** (C-5-3) : les lignes `base` d'un même code partagent un groupe ; un code neuf prend le plus petit
  numéro libre (1-999) ; une ligne relue garde son groupe (une écriture posée par l'API peut porter deux groupes au même
  code) ;
- **génération** : si la méthode à la date est `effective`, pour un groupe dont le code est de genre `sale` ou
  `purchase` **avec** une catégorie de taux, qui n'a **aucune** ligne `tax`, le formulaire **ajoute** une ligne `tax`
  du même code et du même groupe, **du même côté** que la base (crédit pour une vente au crédit, débit pour un achat au
  débit ; sens net de la somme des bases), sur le compte de rôle `VatPayable` (vente) ou `VatRecoverable` (achat) —
  rôles singletons (`crates/kesh-core/src/chart_of_accounts/mod.rs:121-135`), trouvés dans `accounts` —, montant
  `lineVatAmount(B, taux)` (`vat-purchase.ts:40`, parité avec `line_vat_amount` du serveur ; DRY : aucune seconde
  fonction d'arrondi), `B` = somme nette des bases du groupe en valeur absolue, taux = celui de la catégorie du code au
  chargeur daté. La ligne générée porte une marque « générée » et se **recalcule** quand une base du groupe, le code ou
  la date change, tant que l'utilisateur n'a pas retouché son montant ; retouchée, elle est gardée telle quelle
  (AC-6 avertit). Supprimer la ligne générée la retire ; elle n'est pas regénérée pour ce groupe tant que le code ne
  change pas (marque « TVA retirée » du groupe). Ne génère **rien** : méthode `net_tax_rate` ou `flat_rate` (§ 1.4 :
  la base se saisit TVA comprise, une phrase sous le tableau le dit), société non assujettie, code de genre
  `acquisition`, `outside` ou `correction`, code sans catégorie, aucun taux à la date (avis « aucun taux en vigueur au
  … » de 81-2b, `common-vat-rates-none-at-date`), compte de TVA du rôle voulu absent du plan (avis nommant le rôle et
  *Plan comptable*), statut illisible (AC-2). Une base en devise génère comme une autre : la ligne `tax` est toujours en
  CHF, calculée sur le CHF de la base (`debit` / `credit` de la ligne, jamais le montant en devise) ;
- **ligne `tax` sans base** : une ligne codée sur un compte de TVA dont le groupe n'a aucune base montre un champ
  « Base déclarée » (`baseAmount`, montant positif, même lecture que les montants, `readJournalAmount`) ; vide, la ligne
  sera refusée par le serveur (`VAT_TAX_LINE_WITHOUT_BASE`) : le formulaire le signale sous la ligne avant l'envoi,
  sans bloquer (le serveur juge).
Tests (`vat-lines.test.ts`) : vente et achat (côté, compte, montant), deux bases au même code (une ligne de TVA, somme),
deux codes (deux groupes, deux lignes), recalcul tant que non retouchée, gardée après retouche, retrait non regénéré,
chacun des cas « ne génère rien », numéro de groupe libre, groupe relu gardé, rôle dérivé du compte.

**AC-5 — Scission déductible / non déductible.** Pour un code d'achat dont `deductiblePct` < 100, la ligne générée
porte la **part déductible** et une ligne **ordinaire, sans code** (C-4-18), au compte de la première base du groupe,
même côté, porte la part non déductible ; les deux se recalculent ensemble et se retirent ensemble. Fonction pure
`scinderTva(montant, pct)` dans `vat-lines.ts`, qui réemploie `lineVatAmount` pour la part déductible (non
déductible = montant − déductible, somme exacte), testée sur la **table de vecteurs de 81-4b recopiée telle quelle**
(100, 0, 50, 33,33, demi-centimes) — le test cite la source de la table. Test : achat 1000.00 à 8,1 % déductible à
50 % → 40.50 sur l'impôt préalable (`tax`), 40.50 sur la charge (sans code) ; à 33,33 % → somme exacte.

**AC-6 — Écart averti, à l'écran et après l'envoi.** (a) **À l'écran** : pour chaque ligne `tax` d'un groupe dont le
code a une catégorie, le formulaire calcule l'attendu selon la règle de 81-4b AC-5 (base `baseAmount` si posée, sinon
somme des bases du groupe ; part déductible pour un compte `VatRecoverable` ; tolérance 0,01 × max(1, nombre de bases))
et, au-delà, affiche sous la ligne « TVA attendue X, saisie Y (écart Z) » — avertissement, jamais blocage ; un groupe
imposable sans ligne `tax` en méthode effective (génération retirée) montre « TVA attendue X, aucune ligne de TVA ».
La règle de comparaison est **une** fonction pure de `vat-lines.ts`, testée sur les cas de 81-4b AC-5 (exacte, un
centime, deux centimes, deux bases, `baseAmount`, déductible 50 %, deux lignes `tax`). (b) **Après l'envoi** : les
`warnings` de la réponse du `POST` / `PUT` (81-4b) s'affichent en avis non bloquant (toast d'avertissement, une ligne
par avertissement, rang de ligne du formulaire par `formIndexOfServerLine`, `fx-lines.ts`, montants au format suisse) :
`VAT_AMOUNT_DEVIATION` (« Ligne n : TVA attendue X, saisie Y ») et `VAT_RATE_MISSING_AT_DATE` (« Ligne n : aucun taux
de la catégorie … à cette date ») ; un code d'avertissement inconnu s'affiche par son code. L'écriture est enregistrée :
`onSuccess` est appelé comme aujourd'hui. Types : `JournalEntryResponse` (`journal-entries.types.ts:62`) gagne
`warnings?: VatEntryWarning[]`.

**AC-7 — Envoi : `vat` de chaque ligne, au `POST` comme au `PUT`.** `LineDraft` (`form-helpers.ts:14-34`) gagne
`vat?: LineVatDraft` (`codeId`, `role`, `group`, `baseAmount`, plus l'état d'écran : provenance, « choisie »,
« générée », « retouchée ») ; `CreateJournalEntryLineRequest` (`journal-entries.types.ts:158`) gagne
`vat?: { codeId: number; role: 'base' | 'tax'; group: number; baseAmount?: string }` et
`JournalEntryLineResponse` (`:11`) `vat?: { codeId; role; group; baseAmount? }`. Les **deux** chemins de construction
du corps le portent : `lineToPayload` (`fx-lines.ts:189-214`, lignes en devise et société multi-devises) et la
construction CHF de `handleSubmit` (`JournalEntryForm.svelte:716-725`) — une fonction unique `vatToPayload(line)`
(DRY) ; une ligne sans code n'envoie **pas** de clé `vat` (corps identique à aujourd'hui, test d'égalité sur un corps
de référence). **Modification** : `lineResponseToDraft` (`form-helpers.ts:55-68`) relit `vat` (provenance « relue »,
« choisie », ligne `tax` « retouchée » : aucun recalcul silencieux d'une écriture posée par l'API), si bien que le
`PUT` **renvoie** le `vat` de chaque ligne — exigence de C-4a-p3-2 (sinon le `PUT` retire les codes). Test (fiche
d'abord, rouge) : une écriture codée relue, dont on ne change que le libellé, part au `PUT` avec ses quatre attributs
par ligne, à l'identique. Le corps gardé du doublon (`kept`, `:567`) porte `vat` sans traitement propre. Le
lien « ligne en devise » : `vat` et `foreign` coexistent (81-4a AC-5).

**AC-8 — Refus du serveur, sous la ligne.** Les dix codes de 81-4b (`VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`,
`VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_TAX_LINE_NOT_ALLOWED`,
`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`,
`VAT_GROUP_MIXED_CODES`, `VAT_TAX_LINE_WITHOUT_BASE`), `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (81-4a) et le
`VALIDATION_ERROR` nommant `lines[].vat.codeId` (1452, sans `details.line`) s'affichent : sous la ligne de
`details.line` (traduite par `formIndexOfServerLine`, rang 1-based, patron du traitement des refus de devise,
`JournalEntryForm.svelte:843-858`) avec le **message du serveur** (déjà traduit), sinon en refus de formulaire
(`formRefusal`). Une table `isVatRefusalCode` dans un module neuf `vat-refusals.ts` (patron `fx-refusals.ts`), testée
contre la liste des codes (garde : une liste écrite en dur, comparée au tableau de `docs/api-external.md` § 10 par un
test qui lit ce fichier, lignes `| \`VAT_` des codes de ligne — sonde : une liste à laquelle il manque un code
rougit). La saisie reste modifiable (J1), comme pour les autres refus.

**AC-9 — Assistant TVA achat : inchangé dans son calcul, ses lignes codées par le formulaire.** `VatPurchaseAssistant`
et `vat-purchase.ts` ne changent pas de calcul (TVA-2.1 les remplacera). À l'insertion (`applyAssistant`,
`JournalEntryForm.svelte:578-596`), si la colonne est affichée (AC-1), le formulaire demande la proposition pour la
ligne de charge (AC-3) ; si elle rend un code d'achat et que la méthode à la date est `effective`, la ligne de charge
devient `base` de ce code et la ligne d'impôt préalable de l'assistant devient la ligne `tax` du même groupe, marquée
« retouchée » (aucune génération ni recalcul : la ligne de TVA de l'assistant **est** celle du groupe ; pas de
doublon) ; sinon les lignes restent sans code. ⚠️ L'assistant désigne le compte d'impôt préalable par le réglage de
facturation (`defaultVatRecoverableAccountId`, `journal-entries/+page.svelte:205`), le serveur juge la ligne `tax` par
le **rôle** du compte (C-4-17) : si ce compte n'a pas le rôle `VatRecoverable`, la ligne reste sans code (sinon
`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`), et la charge seule est codée `base` — le serveur avertira « aucune ligne de TVA »
(AC-6 de 81-4b) ; le manuel le dit. Tests : `JournalEntryForm.assistant.test.ts` reste vert sans modification ;
tests neufs : insertion codée (effective, code d'achat proposé), insertion non codée (pas de proposition ; TDFN ;
compte désigné sans rôle). E2E `vat-purchase-assistant.spec.ts` vert.

**AC-10 — Fiche de l'écriture.** La fiche (`routes/(app)/journal-entries/[id]/+page.svelte:728-780`) montre une colonne
« Code TVA » si une ligne en porte un : le code court (et son libellé en bulle), le rôle « TVA » pour une ligne `tax`,
la base déclarée si posée. Le code se lit par la liste des codes (`GET /vat-codes`, inactifs compris, via la feature de
81-1b) ; un identifiant absent de la liste s'affiche `#id`. Test de page.

### Écran des comptes

**AC-11 — Rôles différés et code par défaut.** (C-4-7 de 81-4, laissé à cette story.)
- `AccountRole` et `ACCOUNT_ROLES` (`frontend/src/lib/features/accounts/accounts.types.ts:10-34`, commentaire « Les 10
  rôles » recompté) gagnent `VatPayableDeferred` et `VatRecoverableDeferred` (ordre : après `VatPayable`) ;
  `ROLE_FALLBACK` (`routes/(app)/accounts/+page.svelte:68`, `Record<AccountRole, string>` : le compilateur l'exige) et
  les clés `account-role-vat-payable-deferred` / `account-role-vat-recoverable-deferred` (dérivées par `accountRoleKey`,
  `accounts.types.ts:41`) dans les quatre catalogues ; le test miroir `accounts.test.ts:55-75` (« les 10 rôles du
  contrat backend ») passe à douze, liste en dur recopiée de `AccountRole::ALL` de 81-4a. Libellés : « TVA due
  (contre-prestations reçues) », « Impôt préalable (contre-prestations reçues) » (fr-CH ; les trois autres locales
  traduites). Le manuel dit que leur emploi viendra avec le mode « reçu » (TVA-7).
- Les dialogues de création et de modification (`:733-834`, `:836-942`) gagnent un champ **Code TVA par défaut**
  (liste des codes actifs + *Aucun* ; un code inactif déjà posé s'affiche et reste choisi), désactivé avec une phrase
  d'explication quand le rôle choisi est l'un des quatre rôles de TVA (conception § 1.2 ; le choix d'un tel rôle vide
  le champ). `createAccount` (`:271`) envoie `defaultVatCodeId` seulement s'il est posé ; `updateAccount` (`:351`)
  l'envoie (`null` = retiré) **seulement si la liste des codes s'est chargée** — sinon il l'**omet** (absent =
  inchangé, 81-4a AC-4) : un échec de chargement ne retire jamais un défaut (C-5-8). Champ masqué si la société n'a
  aucun code et que le compte n'en porte pas. Refus du serveur (`VALIDATION_ERROR` nommant `defaultVatCodeId`,
  `VAT_DEFAULT_ON_VAT_ACCOUNT`) : message du serveur sous le champ. `AccountResponse`, `CreateAccountRequest`,
  `UpdateAccountRequest` (`accounts.types.ts:45`, `:115`, `:143`) gagnent le champ facultatif. Tests de page
  (`accounts-page.test.ts`) : création avec et sans code, modification qui retire, échec de chargement des codes →
  clé absente du corps, rôle de TVA → champ désactivé et vidé, refus affiché.

### Grand livre et journal

**AC-12 — Le code de la ligne au grand livre et au journal (JSON et écran).** `kesh-report` :
`LedgerLine` (`crates/kesh-report/src/general_ledger.rs:233`) et `JournalEntryLineRow`
(`crates/kesh-report/src/journal_report.rs:57`) gagnent `vat_code: Option<String>` (code court, `vat_codes.code`) avec
`#[serde(skip_serializing_if = "Option::is_none")]` — le JSON d'une ligne sans code ne change pas (test d'égalité) ;
lu par `LEFT JOIN vat_codes vc ON vc.id = jel.vat_code_id` dans la requête des lignes du grand livre (`:506`) et les
deux requêtes du journal (`journal_report.rs:131-148`, `:159-175`), aucune requête ajoutée ; isolation par société
assurée par la ligne (le code d'une ligne est de sa société, 81-4b rang 1) — test à deux sociétés quand même. Les
sites de construction (`general_ledger.rs:1029`, `journal_report.rs:223`, et ceux des tests : `general_ledger.rs:1186`,
`csv.rs:1792`, `:1963`, `:2167`, `pdf.rs:2930`, `:3580`, `:3592`, `:3635`, `benches/export.rs:163`, `:175`) reçoivent le
champ (recomptés au Dev Agent Record). **Le CSV et le PDF ne changent pas** (C-5-7, précédents C-15-1b-6 et 37-4) :
leurs tests à l'octet restent verts. Écrans : `GeneralLedgerView.svelte` (liste de colonnes `:242`, libellés `:289`,
cellules `:527-583`) et `JournalReportView.svelte` (`:97`) montrent une colonne « Code TVA » **seulement si** une ligne
du rapport en porte un ; types `reports.types.ts:219` et le type du grand livre gagnent `vatCode?: string`. Tests :
Rust (une ligne codée, une sans code, JSON), Vitest des deux vues (colonne absente sans code, présente avec).
`docs/api-external.md` : le champ `vatCode` des deux rapports, « depuis la release de l'Epic 81 » (C-1a-dev-7).

### Textes, manuel, recette

**AC-13 — i18n, quatre locales, gardes.** Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), dans un **bloc propre** à la story : colonne,
provenances, avis (statut illisible, rôle de TVA absent, TDFN TVA comprise, base déclarée manquante), écart (avec
`$expected`, `$found`, `$diff`), avertissements après envoi (`$line`, `$expected`, `$found`, `$category`), part non
déductible, fiche, champ des comptes et son explication, deux rôles, colonnes des rapports. Préfixes conformes au
lint de propriété (`journal-entry-vat-*` dans `features/journal-entries`, `reports-ledger-*` / `reports-journal-*` dans
`features/reports` ; les textes de l'écran des comptes, hors `features`, sous `accounts-*`) — `npm run
lint-i18n-ownership` vert, sans entrée neuve à `KNOWN_VIOLATIONS`. `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts:1458` (4317 à `b293a4a8c`) **recompté** depuis la source après le code, et
de nouveau par le second arrivé après les fusions de 81-1b et 81-2b. `i18n-entrees-a-variables.test.ts` (mêmes
variables dans les quatre locales) vert. Gardes du serveur sur les catalogues (`parity_between_locales`,
`textes_coherents.rs` G9, G29 pour les chapitres du manuel) vertes ; G24 et G28 ne lisent pas ces fichiers (relu à
T0). Tout repli Svelte égale la valeur `fr-CH` de sa clé.

**AC-14 — Manuel utilisateur FR.** Sans PDF (consignes communes). G29 : aucun `\section` neuf, sous-sections dans les
chapitres existants (liste de `docs/manual/chapitres.txt` inchangée).
- `chapitres/utilisateur/ecritures-comptables.tex` (section *Saisie d'une écriture*, `:4-47`) : une sous-section
  *Code TVA des lignes* — la colonne, la proposition par le compte (et l'équivalent), la ligne de TVA générée et liée,
  son recalcul et la retouche, la scission déductible, l'écart averti (à l'écran et après l'enregistrement), la TDFN
  et le taux forfaitaire (base TVA comprise, aucune ligne de TVA), la base déclarée, ce que fait l'assistant TVA achat
  (`:47`) quand la colonne est là, la modification qui garde les codes, les refus courants et leur remède ;
  `\keshscreenshot` des captures de l'AC-15 ;
- `chapitres/utilisateur/plan-comptable.tex` (*Ajout d'un compte* `:24-47`, *Rôles des comptes* `:261`) : le code TVA
  par défaut (il propose, il ne s'impose pas ; changer le défaut ne touche aucune ligne ; jamais sur un compte de TVA)
  et les deux rôles différés ;
- `chapitres/utilisateur/rapports-comptables.tex` (*Grand livre* `:309`, *Journal des écritures* `:476`) : la colonne
  « Code TVA », absente des exports CSV et PDF.
Le manuel d'administration ne change pas.

**AC-15 — Tests, E2E et captures.**
- Vitest : `vat-lines.test.ts` (AC-4 à AC-6), `vat-refusals.test.ts` (AC-8), tests du formulaire
  (`JournalEntryForm.vat.test.ts` neuf : colonne, proposition, génération, scission, écart, envoi, modification,
  refus, assistant), fiche, écran des comptes, vues des rapports, client `proposeVatCode`.
- E2E neuve `frontend/tests/e2e/journal-entry-vat-codes.spec.ts` (préréglage `with-company` ; montage par l'API :
  jeu suisse installé, `POST /vat-codes/swiss-set`, année réglée en méthode effective par l'API de 81-3, rôles
  `VatPayable` / `VatRecoverable` présents au plan livré — relu à T0) : poser le défaut d'un compte de produit par
  l'écran des comptes ; nouvelle écriture sur ce compte → code proposé, ligne de TVA générée sur le compte de TVA due,
  contrepartie saisie, enregistrée ; fiche : code affiché ; modifier le seul libellé → codes gardés (relus par l'API,
  `vat` présent) ; grand livre et journal : colonne « Code TVA » ; achat à 50 % déductible → scission ; TVA retouchée
  d'un franc → avertissement affiché après l'enregistrement. Specs existantes vertes : `journal-entries.spec.ts`,
  `journal-entry-unknown-outcome.spec.ts`, `vat-purchase-assistant.spec.ts`, `accounts.spec.ts`, et celles du grand
  livre et du journal (relues à T0).
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/tva15/captures/`) : formulaire sans colonne (société
  sans code) ; colonne avec code proposé et sa provenance ; ligne de TVA générée (vente) ; achat scindé ; écart affiché
  sous une ligne ; avertissement après l'enregistrement ; refus sous une ligne ; TDFN (phrase « TVA comprise », sans
  ligne de TVA) ; assistant TVA achat inséré et codé ; fiche de l'écriture ; dialogue d'un compte (champ actif, puis
  désactivé sur un rôle de TVA) ; grand livre et journal avec la colonne.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [ ] **T0 — Étape 0** : 81-4a, 81-4b, 81-1b, 81-2b fusionnées dans la branche de l'epic (sinon : s'arrêter et le
  dire ; aucune copie provisoire de leurs clients) ; relire au code chaque ligne citée (valables à `b293a4a8c`),
  écarts au Change Log, ligne lue citée ; relire la forme exacte de `GET /vat-codes/proposal`, des `warnings`, de la
  table de vecteurs de `scinder_tva`, du chargeur daté et du client des codes ; les rôles `VatPayable` /
  `VatRecoverable` du plan livré (`assets/charts/*.json`) ; `sitesTotal` relu.
- [ ] **T1 — Logique pure** (AC-4, AC-5, AC-6 a, AC-8) : `vat-lines.test.ts`, `vat-refusals.test.ts` (rouges), puis
  `vat-lines.ts`, `vat-refusals.ts`.
- [ ] **T2 — Types et clients** (AC-3, AC-6 b, AC-7, AC-11) : types des écritures, des comptes, des rapports ;
  `proposeVatCode` (test du client).
- [ ] **T3 — Formulaire** (AC-1 à AC-9) : `JournalEntryForm.vat.test.ts` (rouge), puis formulaire, `form-helpers.ts`,
  `fx-lines.ts` (`vatToPayload`), pages qui chargent `vatCodes`.
- [ ] **T4 — Fiche et comptes** (AC-10, AC-11) : tests de page (rouges), puis fiche, `accounts.types.ts`, page des
  comptes, test miroir à douze rôles.
- [ ] **T5 — Rapports** (AC-12) : tests Rust (JSON, deux sociétés) et Vitest des vues (rouges), puis `kesh-report`
  et vues ; CSV et PDF inchangés constatés ; `docs/api-external.md`.
- [ ] **T6 — Textes et manuel** (AC-13, AC-14) : clés ×4, `sitesTotal` recompté, manuel FR.
- [ ] **T7 — E2E et captures** (AC-15).
- [ ] **T8 — Gates** (consignes communes, au dernier commit de code) : `cargo fmt`, `clippy` ; nextest **complète**
  (`kesh-report` est touché ; la consigne « complète » ne s'impose qu'à `kesh-db`, mais les tests du grand livre et
  du journal tournent sur base) ; gate frontend (`front.sh`) ; E2E partiel des specs touchées et neuves (AC-15) ; ne
  déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`b293a4a8c`)

- **Formulaire** `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` (1549 lignes) : props `:89-152`
  (`accounts`, `projects`, `initialEntry`, `recoverableAccountId`, `multiCurrency`…) ; état des lignes `:178-185`
  (`LineDraft[]`, deux lignes vides) ; colonne analytique conditionnelle `:193-196` ; rebond des cours sur la date
  `:294-318` ; `selectAccount` `:321-338` (applique `applyAccountChange` de `fx-lines.ts`) ; refus par ligne
  `lineRefusals` `:449`, `formRefusal` `:455` ; assistant : `applyAssistant` `:578-596`, confirmation de remplacement
  `:598-622`, montage de `VatPurchaseAssistant` en création seulement `:993-1003` ; équilibre `computeBalance` `:625` ;
  envoi `handleSubmit` `:688-750` — deux constructions de ligne : `lineToPayload` (multi-devises ou ligne en devise) et
  littéral CHF `:716-725` ; `transmit` `:773-905`, refus de devise traduits vers la ligne par
  `formIndexOfServerLine` `:843-858` ; tableau `:1005-1300`.
- **États de saisie** `entry-submit-state.ts` (J1…J7, doublon, résultat inconnu) : `vat` voyage dans le corps gardé
  sans traitement propre.
- **Brouillon** `form-helpers.ts` : `LineDraft` `:14-34`, `lineResponseToDraft` `:55-68`,
  `fromJournalEntryResponse` `:73`.
- **Types** `journal-entries.types.ts` : `JournalEntryLineResponse` `:11`, `JournalEntryResponse` `:62`,
  `CreateJournalEntryLineRequest` `:158`, `CreateJournalEntryRequest` `:190`, `UpdateJournalEntryRequest` `:213`.
- **Assistant d'achat** `vat-purchase.ts` : `lineVatAmount` `:40` (arrondi demi supérieur, parité avec
  `line_vat_amount` ; à réemployer, DRY), `buildPurchaseVatLines` `:77`, `isDraftLineNonEmpty` `:253` ;
  `VatPurchaseAssistant.svelte` lit les taux par `getVatRates` `:9`, `:72-79` (81-2b le passe au chargeur daté) ;
  compte d'impôt préalable = réglage de facturation (`journal-entries/+page.svelte:65`, `:205`), non le rôle.
- **Pages** : `routes/(app)/journal-entries/+page.svelte` (monte le formulaire `:421`) ; fiche `[id]/+page.svelte`
  (formulaire en modification `:610`, tableau des lignes `:728-780`, libellé analytique `:292-299`).
- **Comptes** : `accounts.types.ts` (rôles `:10-34`, `accountRoleKey` `:41`, `AccountResponse` `:45`,
  `CreateAccountRequest` `:115`, `UpdateAccountRequest` `:143`, sémantique full-replace) ; page
  `routes/(app)/accounts/+page.svelte` (1070 lignes : `ROLE_FALLBACK` `:68`, création `:271`, modification `:319-351`,
  sélecteurs de rôle `:783`, `:886`, champs de devise et de miroir `:804-822`, `:907-927`) ; test miroir
  `features/accounts/accounts.test.ts:55-75`.
- **Rapports** : `kesh-report` — `LedgerLine` `general_ledger.rs:233-283` (champs facultatifs en
  `skip_serializing_if`, patron `rate_source`), requête des lignes `:506`, construction `:1029` ;
  `JournalEntryLineRow` `journal_report.rs:57-84`, requêtes `:131-148`, `:159-175`, construction `:223`.
  Routes `kesh-api/src/routes/reports.rs:400`, `:492` (sérialisation directe). Vues `GeneralLedgerView.svelte`
  (`:242`, `:289`, `:527-583`) et `JournalReportView.svelte` (`:97`).
- **Réglage TVA** (81-3) : `getVatStatus(date)` `vat-settings.api.ts:34`, `VatStatusResponse` `vat-settings.types.ts:58-64`
  (`subject`, `reason`, `setting`).
- **Codes** (81-1a) : `GET /api/v1/vat-codes` (`crates/kesh-api/src/lib.rs:1356`), `VatCodeResponse`
  `routes/vat_codes.rs:85-102` (`code`, `label`, `kind`, `rateCategory`, `methods`, `deductiblePct` en chaîne,
  `active`) ; pas encore de client frontal (81-1b).
- **Manuel** : chapitres `docs/manual/fr/chapitres/utilisateur/` (77-0) ; `ecritures-comptables.tex:4-47`,
  `plan-comptable.tex:24-49`, `:261`, `rapports-comptables.tex:309`, `:476` ; l'assistant en devise :
  `comptabilite-multi-devises.tex:241`.

### Pièges

- **Le `PUT` retire les codes qu'il n'envoie pas** (C-4a-p3-2) : toute ligne relue doit repartir avec son `vat`, la
  ligne `tax` relue ne se recalcule pas (marque « retouchée »). C'est le test rouge de T3.
- **Pas de doublon de ligne de TVA** : la génération ne vise qu'un groupe **sans** ligne `tax` ; l'assistant et les
  écritures relues ont déjà la leur.
- **L'équilibre** : la ligne générée déséquilibre l'écriture tant que la contrepartie n'est pas ajustée ; c'est voulu
  (saisie HT, conception), l'écran l'affiche par le bandeau d'équilibre existant. La saisie TTC est TVA-2.1.
- **Lignes en devise** : la ligne `tax` est en CHF ; une base en devise donne une ligne de TVA sur le CHF dérivé ;
  multi-devises : rien de neuf côté cours (la TVA n'a pas de devise propre). Tester une base en devise.
- **Arrondi** : `lineVatAmount` arrondit demi supérieur sur des montants positifs (≡ demi loin de zéro) ; ne pas
  écrire de second arrondi ; la garde `arrondi_centime_garde.rs` (Rust) ne concerne que `kesh-report` si l'on y
  formatait un montant (ici, une chaîne de code seulement).
- **Société sans TVA** : aucun appel, aucune colonne (AC-1) — c'est ce qui garde verts les tests existants.

### Notes de version (à reprendre au CHANGELOG à la release)

- **Ajouté** — Saisie d'une écriture : colonne « Code TVA » (sociétés ayant des codes TVA), code proposé par le compte,
  ligne de TVA générée et liée à sa base, scission de la TVA partiellement déductible, écart signalé à l'écran et après
  l'enregistrement ; en TDFN et taux forfaitaire, la base TVA comprise sans ligne de TVA. Code TVA par défaut d'un
  compte, et deux rôles de compte pour les contre-prestations reçues (employés à partir d'une release ultérieure).
  Code TVA affiché sur la fiche de l'écriture, au grand livre et au journal (écran et API, `vatCode`).
- **Inchangé** — Société sans code TVA : formulaire identique. Exports CSV et PDF du grand livre et du journal sans
  code. Assistant TVA achat : même calcul ; ses lignes sont codées quand un code d'achat est proposé.

### Questions produit (registre, par union)

Q-5-1 à Q-5-6 au registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` ; choix C-5-1 à C-5-13.
En résumé : génération automatique (Q-5-1) ; ligne générée au compte par rôle (Q-5-2) ; part non déductible au compte
de la première base (Q-5-3) ; exports sans code (Q-5-4) ; lignes de l'assistant codées seulement si le compte désigné
porte le rôle (Q-5-5) ; découpe 5a / 5b (Q-5-6).

### Références

- Conception (hors dépôt) § 1.2, § 1.3, § 1.4, § 3.1, § 12 ligne 1.5.
- Fiches `81-4a-ligne-codee-schema.md` (AC-3, AC-4, AC-5, C-4a-p3-2), `81-4b-ligne-codee-controles.md` (AC-3 à AC-6),
  `81-1b-codes-tva-ecran.md` (AC-1), `81-2b-taux-a-la-date-ecrans.md` (AC-1, chargeur daté), `81-3-reglages-tva-par-annee.md`.
- `CLAUDE.md` § *Recette visuelle*, § *Test Locally First*, § *Travailler à plusieurs développeurs* (fichiers communs :
  catalogues par bloc, `sitesTotal` recompté, pas de PDF).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — fiche écrite (bmad-create-story) : 15 AC, choix C-5-1 à C-5-13, questions Q-5-1 à Q-5-6 ; trois modules ;
  signal de taille, découpe 5a / 5b proposée et non appliquée ; validation à lancer.
