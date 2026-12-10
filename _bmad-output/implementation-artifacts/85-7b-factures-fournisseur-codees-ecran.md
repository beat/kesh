# Story 85-7b : Factures fournisseur codées — l'écran

Status: drafted

Epic 85 « Les documents codés » (TVA-5, story 5.5 de la conception, côté écran). Aucune migration, aucune règle
serveur neuve : l'écran montre et envoie ce que 85-7a sert.

## Story

En tant que **comptable**,
je veux **saisir une facture fournisseur ligne par ligne avec son code TVA, en HT ou en TTC selon la convention de la
pièce, et la TVA écrite sur la pièce, en voyant tout de suite la part déductible et les écarts**,
afin que **l'impôt préalable que je déduis soit celui de la pièce, et que je sache ce que la validation écrira**.

## Contexte

- **Serveur (85-7a, relu à la validation P1 de cette fiche, état après sa P4)** :
  - requête (lignes) : `vatCodeId`, `vatAmount` (≥ 0, au centime ; **0 vaut absent**, 85-7a AC-5),
    `declaredBaseAmount` (> 0) ; `vatRate` reste **requis** ; pièce : `pricesIncludeVat` (absent à la création :
    convention de l'année de la date ; absent au `PUT` : valeur du brouillon gardée, jamais recopiée de l'année — 85-7a
    AC-1) ;
  - réponse : par ligne `vatCodeId`, `vatAmount`, `declaredBaseAmount`, `lineTotal` (montant saisi, net ou brut),
    `lineNet`, `lineVat`, `lineGross`, `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` (85-7a AC-16) ; sur les
    réponses d'écriture seulement, `vatCodeSource` et `acquisitionCodeId` (proposition d'acquisition, **jamais posée** :
    85-7a AC-3) ; pièce : `pricesIncludeVat`, `supplierVatNumber` (lu au contact à la lecture, absent sinon : 85-7a
    AC-13) ; `warnings` (`{ code, line?, details }`) sur `POST`, `PUT`, complétion et validation — **aucun `GET` ne les
    rend** ;
  - **trois formes de ligne** (85-7a AC-2) : *ordinaire* ; *d'acquisition* (code de genre `acquisition` : TVA 0,
    brut = montant facturé, `vat_rate = 0`) ; *de TVA seule* (reconnue **par la seule présence** de
    `declaredBaseAmount` : `quantity = 1`, `unitPrice = lineTotal` = montant de la TVA, `vatRate = 0`, sans
    `vatAmount`, code de genre `purchase`) ;
  - proposition (85-7a AC-3, C-7a-15) : à l'enregistrement, pour une ligne sans code ; route
    `GET /vat-codes/proposal?context=purchase_document&accountId=&date=` **égale à l'enregistrement** (filtre de genre :
    seules les lignes ordinaires admises, genre `purchase`, juridiction `CH` ; un défaut de compte d'acquisition, de
    vente, de correction ou étranger est sauté) ; une proposition **incompatible avec le taux envoyé n'est pas posée**
    (avertissement `VAT_CODE_PROPOSAL_NOT_APPLIED`, `details { proposedVatCodeId, source, sent, codeRate }`) ; une ligne
    de TVA seule n'est **jamais** proposée ;
  - refus à l'**enregistrement** (`POST`, `PUT`, complétion) : `VAT_CODE_NOT_FOUND` (`details.line`, position),
    `VAT_RATE_NOT_VALID_AT_DATE` (ligne sans code, ou code sans taux à la date ; `details { date, rates, basis }` —
    **sans numéro de ligne**, `crates/kesh-api/src/errors.rs:3604-3661`), `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`,
    `SUPPLIER_LINE_VAT_NOT_ALLOWED` (`vatAmount` sur une acquisition ou une TVA seule), `VALIDATION_ERROR` (TVA seule à
    `vatRate` ≠ 0, à `quantity` ≠ 1 ou à `unitPrice` ≠ `lineTotal`), `AMOUNT_MISMATCH` (complétion, jugé **après** les
    refus de code et de taux, sur le Σ brut : 85-7a C-7a-13) ;
  - refus à la **validation** (fiche) : `VAT_CODE_REQUIRED` (`details.lines[] = { position, proposedVatCodeId,
    proposedSource }`, forme de 85-4a), `SUPPLIER_LINE_VAT_CODE_KIND` (`details { line, kind, jurisdiction }`),
    `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_CODE_NOT_REGISTERED`
    (`details.line` = position de la ligne de la pièce, 85-7a AC-6), `VAT_RATE_NOT_VALID_AT_DATE` (brouillon antérieur),
    `VAT_ACQUISITION_RATE_MISSING` (`details { line, vatCodeId, date }`, 85-7a AC-8), refus du compte de TVA
    (`reason: not_configured | wrong_role`, 85-7a AC-17), `409 VAT_PERIOD_FILED` ; dévalidation : `409
    VAT_RETURN_FROZEN` ;
  - avertissements : `VAT_AMOUNT_DEVIATION` (de ligne, et de groupe à la validation), `VAT_RATE_FROM_CODE`,
    `VAT_RATE_MISSING_AT_DATE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_DOCUMENT_NOT_CODED` (`reason`, rendue par le
    prédicat unique de 85-4a) ;
  - **le serveur n'a pas de refus « ligne de TVA seule sans valeur déclarée »** : le refus
    `SUPPLIER_LINE_DECLARED_BASE_REQUIRED` a été retiré de 85-7a (C-7a-3) — sans `declaredBaseAmount`, la ligne est
    une ligne ordinaire. **Le garde est de cet écran** (AC-9).
- **Écrans, relevés au code** :
  - **un seul formulaire**, `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte` (1498 lignes),
    employé par la **création** et la **complétion d'une pièce importée** (`routes/(app)/supplier-invoices/new/+page.svelte`,
    `?document=<id>` : `save` l. 176-180 appelle `completeImport` ou `createSupplierInvoice`, puis
    `goto('/supplier-invoices/{id}')`) et par l'**édition d'un brouillon** (`[id]/edit/+page.svelte`, `PUT`, puis
    `goto` l. 168). `features/imported-supplier-invoices/` ne porte **aucun formulaire** (liste des documents, aperçu,
    client d'API) : la complétion a déjà son composant commun (30-2b, C-30-2-11) ;
  - lignes : grille de douze colonnes par ligne (`SupplierInvoiceForm.svelte:1186-1297`), indexées **par rang**
    (`{#each fLines as line, idx (idx)}`) ; taux par un `<select>` (options `0%`, taux hors date marqués, `{r.rate}%`,
    l. 1219-1235) ; `emptyLine()` pose `vatRate: '0'` (`supplier-invoice-form.ts:38`) ; erreur serveur d'une ligne par
    `lineServerError` (`index = e.line − 1`, l. 678) ;
  - total vivant : `sumTtc` (`supplier-invoice-form.ts:93`, Σ `line_total + line_vat_amount`) et `amountMismatch`
    (l. 118 : comparaison au montant du QR) ; **ce n'est pas `SupplierInvoiceTotal.svelte`**, qui est un composant de
    la **fiche** (TTC exact et avertissement sous le centime, `[id]/+page.svelte:912`) ;
  - fiche `routes/(app)/supplier-invoices/[id]/+page.svelte` : tableau des lignes (l. 1155-1188, colonnes « HT »,
    « TVA » `{line.vatRate}%`, « Total HT » = `lineTotal`) ; validation par le dialogue `confirmValidate` (l. 537-560 :
    un refus n'y affiche que `err.message`) ;
  - sélecteur unique `features/vat-codes/VatCodeSelect.svelte` (81-1d) : il **groupe** par genre sans filtrer
    (`GENRES_PAR_TYPE_DE_COMPTE`, `vat-code-select.ts:25` : `Expense` → `purchase`, `acquisition`, **`correction`** en
    tête ; les autres sous « Autres codes… ») ; `acquisitionEnTete` (83-4a) ; `ProvenanceDuCode` ;
  - orchestration TVA d'un formulaire : `journal-entries/vat-entry.svelte.ts` (`VatEntry` : statut de la date par
    `getVatStatus` — dont `setting.pricesIncludeVat` —, codes à la date `CodesALaDate`, propositions par
    `propose(uid, accountId, date, apply)` rendant `acquisitionCodeId`, séquences, `track`/`inflight`) ; prédicat
    d'affichage du champ de code `showVatCodeField` (`vat-codes/vat-code-visibility.ts:36`) ; client
    `proposeVatCode(accountId, date)` (`vat-codes/vat-codes.api.ts:39`), que 85-4b AC-2 (c) étend pour la vente ;
  - miroirs déjà écrits, **à réutiliser** : `lineVatAmount` (`journal-entries/vat-amount.ts:26`), `scinderTva` et
    `tvaAttendue` (`journal-entries/vat-lines.ts:304`, `:313`, parité avec `scinder_tva` et `tva_attendue`),
    `isPartlyDeductible` (`:89`) ; **aucun** miroir de `vat_from_gross` (`kesh-core/src/accounting/vat.rs:83`) n'existe
    à l'écran ;
  - de 85-4b : `codesDeVente` et la constante de juridiction (AC-1), `VatCodeLabel.svelte` (AC-10), table des
    avertissements `features/invoices/invoice-warnings.ts` et mécanisme `invoice-warnings.svelte.ts`
    (`retenir`/`prendre` par clé de pièce) avec `InvoiceWarnings.svelte` (AC-8), `formatVatNumber` (AC-11), **formateur
    de taux unique `formatVatRate(d, locale)`** (AC-18, C-4b-12 ; fichier d'epic, « une seule fonction par côté »).
- Recoupement : Epic 101 (101-3, liste des factures fournisseur : état d'erreur) — fichier différent de ce que cette
  story touche ; le second arrivé résout et garde les deux intentions.

## Acceptance Criteria

### Convention, champ visible

1. **AC-1** — **Prix de la pièce : HT / TTC**, en tête du formulaire, avec une phrase d'aide qui dit le sens des
   montants de ligne (« montants hors taxe, la TVA s'ajoute » / « montants TVA comprise, la TVA est extraite »).
   **Ce qui s'affiche est ce qui part** (C-7b-4) : le formulaire envoie **toujours** `pricesIncludeVat`, création,
   complétion et édition. Valeur affichée : **création et complétion** — la convention de l'année de la date de la
   pièce, lue par le statut de `VatEntry` (`status.setting.pricesIncludeVat` ; `false` sans réglage ou hors
   assujettissement), **suivie au changement de date tant que l'utilisateur n'a pas touché la bascule** ; statut en vol :
   l'envoi l'attend (`inflight`, comme les propositions) ; statut en échec : HT, avec la phrase « convention de l'année
   non lue : vérifiez » sous la bascule ; **édition** — la valeur du brouillon relu, **jamais** recopiée de l'année,
   même si la date change d'année (85-7a AC-1). Les libellés suivent la bascule (« Prix HT » / « Prix TTC »,
   placeholder du prix compris). Une pièce sans date encore saisie (complétion d'un QR) montre HT, marqué « selon la
   date », et se relit dès la date saisie.
2. **AC-2** — **Champ de code visible** : la colonne *Code* suit `showVatCodeField` (inscription de la date de la pièce
   par `VatEntry.registration`, codes par `VatEntry.codes`, chargés à la date de la pièce — **une instance de
   `VatEntry` par formulaire**, réemployée, non recopiée) : jamais pour une société non inscrite à la date sans code
   porté ; toujours si une ligne porte un code. Une société non assujettie voit le formulaire d'avant, plus la bascule
   et la *TVA facturée*. **L'écran ne recalcule pas le prédicat « année servie »** (85-4a, une seule définition, au
   serveur ; règle transversale du fichier d'epic) : une année non servie se dit par `VAT_DOCUMENT_NOT_CODED`, rendu par
   la réponse et montré par l'AC-12 (C-7b-8) ; les explications de l'acquisition et de la TVA seule (AC-8, AC-9) le
   rappellent en une phrase (« si l'année n'est pas comptée par ce décompte, la ligne s'écrit comme une charge
   ordinaire : l'avertissement le dira »).

### Les lignes

3. **AC-3** — **Codes offerts** : une fonction unique `codesDAchat(codes)` dans `features/vat-codes/vat-code-select.ts`,
   **à côté de `codesDeVente`** (85-4b AC-1), testée : genre `purchase` ou `acquisition`, juridiction suisse par **la
   même constante** que `codesDeVente` (aucun littéral `'CH'` de plus), **sans filtre d'activité ni de méthode** (le
   sélecteur le fait ; une valeur portée inactive doit rester dans la liste reçue, comme 85-4b AC-1). Seule liste passée
   à `VatCodeSelect` par les lignes ; une ligne de **TVA seule** reçoit `codesDAchat` restreint au genre `purchase`.
   Raison : `GENRES_PAR_TYPE_DE_COMPTE.Expense` met `correction` en tête, et le serveur refuse tout autre genre ou
   juridiction (`SUPPLIER_LINE_VAT_CODE_KIND`, 85-7a AC-6, C-7a-10). Aucun nom de code du jeu suisse : genre et
   juridiction seulement.
4. **AC-4** — **Proposition visible, avant l'enregistrement** (patron de 85-4b AC-4). Chaque ligne reçoit un
   **identifiant d'écran stable** (`_uid`, nombre, jamais envoyé) : les propositions se rangent par `_uid`, jamais par
   rang (une ligne supprimée décale les rangs). À l'ajout d'une ligne ordinaire, au choix ou au changement de son
   compte de charge, au changement de date de la pièce, et à l'ouverture d'un brouillon pour ses lignes ordinaires
   **sans code**, l'écran appelle `VatEntry.propose` avec la requête **`context=purchase_document`** (une extension
   rétrocompatible de `proposeVatCode` et de `VatEntry.propose`, à côté de celle de 85-4b AC-2 (c) : `accountId` requis,
   jamais `productId` ; sans contexte, la requête actuelle inchangée) — pour que la proposition montrée soit celle de
   l'enregistrement (85-7a AC-3) ; sans compte ou sans date, rien ; **jamais pour une ligne de TVA seule** (85-7a
   C-7a-15). Le code rendu se place avec sa **provenance** (`account`, `equivalence`) **à la condition du serveur**
   (C-7a-15, C-4b-11) : le taux du code à la date (`atDate.rate`, 0 sans catégorie) égale le taux de la ligne, ou la
   catégorie du code n'a aucun taux à la date ; sinon « Proposé : { $label } — non appliqué : le taux de la ligne
   diffère » et un bouton **Appliquer** (le code devient choisi, le taux suit l'AC-5). `acquisitionCodeId` est passé à
   `acquisitionEnTete` du sélecteur : en tête de son groupe, **jamais choisi d'office** (« un appariement propose, il
   ne crée jamais »). Un code **choisi** n'est jamais remplacé ; un code proposé et non choisi se re-propose quand le
   compte ou la date changent ; échec ou absence : champ vide, sans message. **Ce qui part** : le code affiché (proposé
   et placé, ou choisi) part en `vatCodeId` ; une colonne vide part en `null` (le serveur propose selon la même règle
   et le dit par `VAT_CODE_PROPOSAL_NOT_APPLIED`, AC-12). L'envoi attend les propositions en vol.
5. **AC-5** — **Taux et ce qui part, par forme de ligne** (la règle de 85-7a AC-4, que l'écran applique pour ne pas
   provoquer d'avertissement parasite) :
   - ligne **ordinaire codée** : taux du code à la date (`atDate.rate`, 0 sans catégorie), **en lecture seule**, envoyé
     tel quel ; **exception** : catégorie du code sans taux à la date (`rateCategory` posée, `atDate.rate` nul) → le
     `<select>` actuel reste saisissable et `VAT_RATE_MISSING_AT_DATE` viendra du serveur ; liste des codes non chargée :
     taux de la ligne gardé, en lecture seule ;
   - ligne **sans code** : le `<select>` actuel, avec la marque des taux hors date (tva1-2b) ; le serveur juge le taux
     contre la liste datée (`VAT_RATE_NOT_VALID_AT_DATE`, AC-14) ;
   - ligne **d'acquisition** : `vatRate` envoyé **`0`** ; l'écran montre le taux du code à la date comme « taux de
     l'impôt sur les acquisitions » (lecture seule) ; code sans taux à la date : la ligne le signale (la validation
     refusera `VAT_ACQUISITION_RATE_MISSING`) ;
   - ligne **de TVA seule** : `vatRate` envoyé `0`, aucun champ de taux.
   Les taux affichés (options du `<select>`, `0%` compris) passent par `formatVatRate(d, locale)` (AC-13).
6. **AC-6** — **TVA facturée** (ligne ordinaire seulement ; C-7b-1). Champ facultatif : **vide**, il montre la TVA
   attendue en indication (« attendue : … », par le miroir : `lineVatAmount(net, taux)` en HT, `vatFromGross(brut,
   taux)` en TTC) et **n'envoie rien** (`vatAmount` absent : le serveur retient l'attendue, 85-7a C-7a-2) ; **saisi**,
   il part en `vatAmount` (lu et refusé comme le prix : `amountEntryProblem`, au centime). Un écart de plus d'un
   centime avec l'attendue (`|saisie − attendue| > 0,01`, miroir de `tolerance_tva(1)`) est **signalé sous la ligne**,
   jamais bloquant. **0 saisi** : le serveur le lit comme absent (85-7a AC-5) — la ligne le dit (« 0 vaut sans saisie :
   la TVA attendue sera retenue ; si la pièce n'a pas de TVA, choisissez un code sans TVA ») et le miroir retient
   l'attendue, comme le serveur (Q-7b-2). En TTC, une TVA saisie ≥ brut est signalée sous la ligne et bloque l'envoi
   (le serveur refuserait `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`). Ligne d'acquisition ou de TVA seule : **aucun champ**,
   et une valeur saisie avant le changement de code est retirée de l'envoi (le serveur refuserait
   `SUPPLIER_LINE_VAT_NOT_ALLOWED`).
7. **AC-7** — **Part non déductible** : pour un code à `deductiblePct` < 100 (`isPartlyDeductible`), la ligne montre la
   part **déductible** et la part **portée à la charge** (`scinderTva(TVA de la ligne, deductiblePct)`, réemployé), sur
   la TVA retenue (saisie, sinon attendue).
8. **AC-8** — **Acquisition** : pour un code de genre `acquisition`, la ligne explique « impôt sur les acquisitions :
   dû et déduit, aucune TVA payée au fournisseur ; la dette envers lui est le montant facturé » et montre la TVA due
   (`lineVatAmount(montant, taux du code)`) et sa part déductible (`scinderTva`), avec la phrase de l'AC-2 sur les
   années non comptées.
9. **AC-9** — **Ligne de TVA d'importation** : une action *Ajouter une ligne de TVA d'importation* ajoute **dans la
   page**, sous les lignes, une ligne de forme *TVA seule* (aucune fenêtre : règle d'interface du 2026-12-10, C-7b-7) :
   *Description* (aide : « référence de la décision de taxation »), *Montant de la TVA*, **Valeur déclarée**, *Code*
   (`codesDAchat` genre `purchase`, aucune proposition), *Compte de charge* (obligatoire ; aide : « compte de frais de
   douane ou de transport : il ne reçoit que la part non déductible », 85-7a AC-9). Envoi : `quantity: '1'`,
   `unitPrice` = montant de la TVA, `vatRate: '0'`, `declaredBaseAmount` = valeur déclarée, sans `vatAmount`. **Garde
   de l'écran** (le serveur n'en a pas, Contexte) : une ligne de TVA seule sans valeur déclarée lisible et > 0 **bloque
   l'envoi**, message sous le champ (`aria-describedby`), focus sur le champ ; sans ce garde, la ligne partirait comme
   une ligne ordinaire (la TVA passée en charge, rien de déduit). Une ligne relue d'un brouillon est de TVA seule **si et
   seulement si** `declaredBaseAmount` est posé (85-7a C-7a-3).

### Totaux

10. **AC-10** — **Total vivant du formulaire, par le miroir** de `purchase_invoice_totals(prices_include_vat, lignes)`
    (85-7a AC-2) : `features/supplier-invoices/purchase-totals.ts`, pur, en `big.js`, qui **remplace** le calcul de
    `sumTtc` (et donc `amountMismatch`, comparaison au QR) : trois formes de ligne, `vatAmount` 0 = absent, net / TVA /
    brut par ligne et Σ ; la TVA se somme par ligne (jamais regroupée par taux). Il réemploie `lineVatAmount`,
    `scinderTva` et un **`vatFromGross`** neuf placé à côté de `lineVatAmount` (`journal-entries/vat-amount.ts`, miroir
    de `vat_from_gross`), sans recopie. Le formulaire montre : *Net*, *TVA* (dont déductible, non déductible), *Impôt
    sur les acquisitions* (s'il y en a), *Brut* — et compare le brut au montant du QR. **Table de vecteurs commune** :
    `crates/kesh-core/tests/fixtures/achat-vecteurs.json` (écrite par 85-7a AC-15 : cette story **ne la crée pas** ;
    absente à l'ouverture du développement, elle s'arrête et le dit), lue par un test Vitest (chemin résolu depuis
    `import.meta.url`) qui compare, par vecteur, le net, la TVA, le brut par ligne et leurs Σ, et les parts déductible,
    non déductible et d'acquisition si la table les porte (« à reprendre ailleurs » : 85-7a) ; **garde anti-silence** :
    au moins dix vecteurs lus, chaque forme de ligne et les deux conventions présentes, un fichier vide ou absent rougit.
11. **AC-11** — **Fiche** (`[id]/+page.svelte`) : par ligne, *Code* (`VatCodeLabel`, « — » sans code ; colonne affichée
    si une ligne porte un code ou par `showVatCodeField`), *Net*, *TVA* (et, si non nulle, la part non déductible),
    *Brut*, taux par `formatVatRate` ; une ligne d'acquisition montre son impôt (`acquisitionTax`), une ligne de TVA
    seule sa valeur déclarée. **Montants lus au serveur** (`lineNet`, `lineVat`, `lineGross`, `deductibleVat`,
    `nonDeductibleVat`, `acquisitionTax`, 85-7a AC-16), jamais par le miroir (aucun troisième calcul) ; totaux de la
    fiche = Σ de ces champs, le brut restant `totalAmount` (`SupplierInvoiceTotal.svelte`, inchangé). Les en-têtes
    « HT » et « Total HT » (`lineTotal`), faux pour une pièce en TTC, sont remplacés (clés retirées sans orpheline,
    tests de la page réécrits). La convention de la pièce s'affiche (« Prix saisis HT » / « TTC »). **Numéro TVA du
    fournisseur** : `supplierVatNumber` de la réponse, par `formatVatNumber` (85-4b AC-11), absent s'il n'existe pas.

### Avertissements, refus

12. **AC-12** — **Avertissements** (`warnings` des réponses d'écriture ; aucun `GET` ne les rend) : le texte vient de
    **la table de 85-4b** (`features/invoices/invoice-warnings.ts`), que cette story complète des cas de la facture
    fournisseur s'il en manque (`VAT_AMOUNT_DEVIATION` de ligne et de groupe, `VAT_RATE_FROM_CODE`,
    `VAT_RATE_MISSING_AT_DATE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_DOCUMENT_NOT_CODED` et ses raisons, le cas
    acquisition ou TVA seule en année non servie) — aucune seconde table ; la ligne nommée est la **position de la
    ligne de la pièce**. Le formulaire **retient** les `warnings` de sa réponse par le mécanisme de 85-4b sous la clé
    **`supplier-invoice:<id>`** **avant** le `goto` vers la fiche (création, complétion : `new/+page.svelte:179` ;
    édition : `[id]/edit/+page.svelte:168`) ; la fiche les **prend** et les montre en bandeau (`InvoiceWarnings.svelte`) ;
    le geste de validation montre ceux de sa propre réponse. Un rechargement les efface (limite de 85-4b, C-4b-5).
13. **AC-13** — **Écriture des taux** (règle transversale du 2026-12-10) : tout taux des écrans de cette story (options
    du `<select>`, taux en lecture, taux d'acquisition, fiche) passe par **`formatVatRate(d, locale)`** (85-4b AC-18 ; en
    français `8,1 %`, virgule, espace insécable avant `%` ; dans les autres langues, la forme d'avant la reprise de la
    v0.26.0) — aucun second formateur ; absent à l'ouverture du développement, la story s'arrête et le dit. Les sites
    relevés `0%` et `{r.rate}%` (`SupplierInvoiceForm.svelte:1225`, `:1233`) et `{line.vatRate}%`
    (`[id]/+page.svelte:1182`) disparaissent. Test : « 8,1 % » en `fr-CH` (espace insécable) sur le formulaire et la
    fiche.
14. **AC-14** — **Refus.** *Dans le formulaire* (enregistrement) : un refus portant `details.line`
    (`VAT_CODE_NOT_FOUND`, `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `SUPPLIER_LINE_VAT_NOT_ALLOWED`, `VALIDATION_ERROR` d'une
    TVA seule) s'affiche sous la ligne (`lineServerError`, `index = line − 1`) et place le focus sur le champ en cause
    (code, TVA facturée, montant) ; `VAT_RATE_NOT_VALID_AT_DATE` n'a pas de numéro de ligne : l'écran **marque les lignes
    sans code dont le taux figure dans `details.rates`** et place le focus sur la première ; message du serveur en tête.
    *Sur la fiche* (validation : la fiche est en lecture seule, aucun focus de champ) : `VAT_CODE_REQUIRED` → le dialogue
    de validation liste les lignes de `details.lines[].position` (numéro, description, libellé du code proposé quand
    `proposedVatCodeId` est posé) et offre **Modifier la facture** (aucun « appliquer en un clic », comme 85-4b C-4b-8 ;
    écart avec 85-7a signalé, C-7b-9) ; `SUPPLIER_LINE_VAT_CODE_KIND`, `VAT_CODE_INACTIVE`,
    `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_FOUND`, `VAT_ACQUISITION_RATE_MISSING` →
    message du serveur et ligne nommée (position, description) ; `VAT_RATE_NOT_VALID_AT_DATE` → message du serveur et
    lignes marquées comme ci-dessus ; refus du compte de TVA, `VAT_PERIOD_FILED`, `VAT_RETURN_FROZEN` → message du
    serveur (comportement actuel). Les dialogues restent des fenêtres sans champ (règle d'interface du 2026-12-10 : aucun
    champ n'y est ajouté).

### Composant, i18n, manuel, captures, tests

15. **AC-15** — **Composant commun** : création, complétion et édition passent déjà par `SupplierInvoiceForm` ; la
    ligne enrichie s'extrait dans **un** composant `SupplierInvoiceLine.svelte` (ligne ordinaire, d'acquisition et de
    TVA seule), employé par le formulaire seul ; conversions `formLineFromResponse` / `linesForServer` étendues, **seules**
    conversions (pas de copie) ; `CreateSupplierInvoiceLineRequest` gagne `vatCodeId: number | null`, `vatAmount?`,
    `declaredBaseAmount?` ; `CreateSupplierInvoiceRequest` gagne `pricesIncludeVat: boolean` (toujours présent) ;
    `SupplierInvoiceLineResponse` et `SupplierInvoiceResponse` gagnent les champs de 85-7a ; `_uid` et la provenance
    ne partent jamais.
16. **AC-16** — i18n quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), préfixes de
    `lint-i18n-ownership` : `supplier-invoices-…` dans `features/supplier-invoices`, `vat-codes-…` dans
    `features/vat-codes`, `invoices-…` pour les entrées ajoutées à la table de 85-4b ; `sitesTotal` de
    `frontend/src/lib/shared/i18n-keys.test.ts` **recompté depuis la source** (5173 au relevé : valeur périmée dès la
    première fusion) ; aucune clé orpheline après le retrait des en-têtes de la fiche.
17. **AC-17** — **Manuel FR** (`.tex`, aucun PDF commité) :
    `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` — **l'usage de l'écran** : bascule
    HT/TTC et sa valeur par défaut, code proposé et sa provenance, *TVA facturée* (vide = attendue, 0 = attendue, écart
    signalé), part non déductible, ligne d'acquisition, ligne de TVA d'importation (valeur déclarée, compte de charge,
    référence de la décision de taxation), refus de validation et *Modifier la facture* ; le droit (impôt préalable,
    acquisitions, décision de taxation) est au chapitre TVA de 85-7a (AC-14 de 85-7a : pas de double rédaction).
    Figures produites par les captures de l'E2E (`KESH_E2E_CAPTURES_DIR`, données synthétiques).
18. **AC-18** — **Captures** (thème clair, hors dépôt `kesh-gate-logs/epic-tva/epic-85/e857b/`) : pièce en TTC avec TVA
    facturée ; écart signalé ; part non déductible ; acquisition ; TVA d'importation (garde de la valeur déclarée
    compris) ; refus de taux à la date ; dialogue `VAT_CODE_REQUIRED` de la fiche ; complétion d'une pièce importée ;
    fiche d'une pièce validée (colonnes, convention, numéro TVA du fournisseur) ; société non assujettie (sans colonne
    *Code*).
19. **AC-19** — **Tests.** *Vitest* : miroir sur la table commune et sa garde (AC-10) ; `vatFromGross` ; `codesDAchat`
    (un code de vente, de correction, hors champ ou d'une autre juridiction exclu ; un code d'achat inactif gardé ;
    mutation : ne pas filtrer le genre → rouge) ; requête de proposition `context=purchase_document` (URL construite ;
    sans contexte, inchangée) ; `linesForServer` envoie `vatCodeId`, `vatAmount` (seulement saisi, jamais pour une
    acquisition ou une TVA seule), `declaredBaseAmount`, `vatRate` par forme (AC-5), et la requête `pricesIncludeVat`
    toujours ; jamais `_uid` ; bascule suivant la date tant que non touchée, figée à l'édition ; proposition périmée
    ignorée par `_uid` (ligne supprimée), non placée si le taux diffère, `acquisitionCodeId` jamais posé, aucune pour
    une TVA seule ; écart > 1 centime signalé, 0 = attendue ; garde de la valeur déclarée ; lignes marquées par
    `details.rates` ; « 8,1 % ». *E2E Playwright* `supplier-invoice-vat-codes.spec.ts`, sur le **montage de
    `journal-entry-vat-codes.spec.ts`** (préréglage `with-company`, jeu suisse `POST /vat-codes/swiss-set`, comptes de
    rôle et inscription par l'API, helpers `tests/e2e/helpers/vat-form-fixtures.ts` et `vat-settings.ts`), **codes
    trouvés par genre, chiffre et catégorie, jamais par leur nom** ; un code d'achat à 50 % créé par l'API si le jeu
    n'en porte pas : (1) année en TTC → pièce à deux codes dont un choisi différent de la proposition, TVA facturée sur
    l'une → enregistrement → fiche → validation → écriture codée au journal (deux groupes) ; (2) ligne d'acquisition →
    validation → trois lignes de groupe, créancier = montant facturé ; (3) ligne de TVA d'importation sans valeur
    déclarée → envoi bloqué, message ; avec → ligne `tax` à base déclarée au journal ; (4) taux sans code hors liste →
    refus, ligne marquée ; (5) ligne sans code ni proposition en année effective → validation refusée, dialogue,
    *Modifier la facture*. Les E2E existants des factures fournisseur (inventaire de 85-7a) restent verts.
    **Mutations** : ne pas envoyer `vatCodeId` → E2E (1) rouge (le code choisi est perdu) ; ne pas envoyer
    `pricesIncludeVat` ou l'envoyer à `false` → E2E (1) rouge (net et TVA de l'écriture) ; ne pas envoyer
    `declaredBaseAmount` → E2E (3) rouge (aucune ligne `tax`) ; envoyer `vatAmount` sur une acquisition → E2E (2)
    rouge ; calcul hors miroir → vecteurs rouges.

## Tâches

- [ ] T1 — Tests d'abord (Vitest, vecteurs, E2E).
- [ ] T2 — `VatEntry` dans le formulaire, bascule HT/TTC, `codesDAchat`, proposition `purchase_document` par `_uid`
      (AC-1 à AC-4).
- [ ] T3 — `SupplierInvoiceLine.svelte` : taux par forme, TVA facturée, part non déductible, acquisition, TVA seule,
      conversions (AC-5 à AC-9, AC-15).
- [ ] T4 — Miroir des totaux, `vatFromGross`, total vivant et QR (AC-10).
- [ ] T5 — Fiche, avertissements retenus, refus (AC-11 à AC-14).
- [ ] T6 — i18n, manuel, captures (AC-16 à AC-18).

## Dépendances

- **85-7a** (champs, refus, avertissements, formes de ligne, proposition `purchase_document`, réponse par ligne,
  fonction des totaux et sa table de vecteurs `crates/kesh-core/tests/fixtures/achat-vecteurs.json` : 85-7a l'écrit,
  cette story la lit). **85-4b** (`codesDeVente` et sa constante de juridiction, extension de `proposeVatCode` et de
  `VatEntry.propose`, `VatCodeLabel`, table et mécanisme des avertissements, `formatVatNumber`, `formatVatRate(d,
  locale)`). **85-4a** (prédicat unique « année servie », lu au serveur seulement). Epic 81 (`VatCodeSelect`,
  `VatEntry`, `showVatCodeField`, `scinderTva`).

## Dev Notes

- Modules : `features/supplier-invoices` (formulaire, ligne, miroir), `routes/(app)/supplier-invoices` (`new`, `[id]`,
  `[id]/edit`), `features/vat-codes` (`codesDAchat`, contexte d'achat du client de proposition),
  `features/journal-entries` (`vatFromGross`, contexte d'achat de `VatEntry.propose`), `features/invoices` (entrées de
  la table des avertissements), i18n, manuel. Frontend seul ; aucune route ni règle serveur.
- RBAC : le formulaire reste Comptable et Administrateur (`canWrite` des pages) ; la fiche est lue par tous les rôles ;
  les lectures neuves (`/vat-settings/status`, `/vat-codes`, `/vat-codes/proposal`) sont scopées par la société au
  serveur.
- Après chaque patch d'une revue : greper la **valeur** (`5173`, `sumTtc`, `'CH'`, `{r.rate}%`).

### Dérogation à la règle de splitting

Sept modules du frontend, aucun serveur. `features/journal-entries` (une fonction de miroir, un contexte de requête) et
`features/invoices` (entrées d'une table) n'y reçoivent que des ajouts ; le cœur est la ligne de la facture
fournisseur. Risque accepté : l'epic est à sa borne de dix stories. **Coupure prête** : T2 + T3 + T4 (saisie) d'un côté,
T5 (fiche, avertissements, refus) de l'autre, chacune avec ses tests ; si une passe de revue de code ne converge pas
(sévérité égale ou supérieure, défauts recyclés), la coupure se fait là, avec l'orchestrateur, et se déclare au Project
Lead.

## Choix autonomes et questions produit

- **C-7b-1** *(revu à la validation P1)* — *TVA facturée* **vide par défaut, l'attendue en indication** (et non
  préremplie et envoyée) : un préremplissage envoyé se périmerait au changement du prix ou du code et ferait naître un
  écart fantôme ; vide, le serveur retient l'attendue (85-7a C-7a-2), et seule une saisie part. Le geste courant (pièce
  juste) ne coûte toujours rien. Réversible.
- **C-7b-2** *(revu à la validation P1)* — Le composant commun existe déjà (`SupplierInvoiceForm` : création,
  complétion, édition) ; la story extrait la ligne en `SupplierInvoiceLine.svelte` (le formulaire compte 1498 lignes)
  plutôt que d'y ajouter trois formes en place.
- **C-7b-3** — Totaux par miroir tenu par vecteurs communs (même choix que C-4b-1) ; la fiche lit le serveur.
- **C-7b-4** *(validation P1)* — **La convention part toujours** : l'écran lit la convention de l'année par le statut
  de la date et envoie `pricesIncludeVat`. Alternative écartée : l'omettre à la création (le serveur recopie l'année) —
  l'écran calculerait sans connaître le sens des montants, et une valeur affichée différente de celle écrite fausserait
  la saisie en silence. Réversible.
- **C-7b-5** *(validation P1)* — `codesDAchat` à côté de `codesDeVente`, plutôt qu'un paramètre de filtre sur
  `VatCodeSelect` que quatre autres écrans n'emploieraient pas (même motif que C-4b-9).
- **C-7b-6** *(validation P1)* — La proposition se montre avant l'enregistrement par la route `purchase_document`, avec
  la règle de compatibilité des taux du serveur (C-7a-15, C-4b-11) : une proposition ne change jamais d'elle-même le
  montant d'une ligne ni l'égalité au QR. Alternative écartée : laisser le serveur proposer seul à l'enregistrement
  (réponse perdue par le `goto`, `vatCodeSource` non relu par un `GET`).
- **C-7b-7** *(validation P1)* — La ligne de TVA d'importation s'ajoute **dans la page**, non dans une fenêtre (cinq
  champs : règle d'interface du 2026-12-10).
- **C-7b-8** *(validation P1)* — L'écran ne recalcule pas l'« année servie » : il s'en remet à `VAT_DOCUMENT_NOT_CODED`
  (règle transversale du prédicat unique). Coût : avant l'enregistrement, une ligne d'acquisition d'une année en TDFN
  montre les montants d'une année servie, avec la phrase qui prévient. Alternative écartée : une copie du prédicat
  côté écran (deux définitions, que l'Epic 86 et 87-1a devraient toutes deux changer).
- **C-7b-9** *(validation P1)* — `VAT_CODE_REQUIRED` sur la fiche : *Modifier la facture*, **sans** application en un
  clic des codes proposés (comme C-4b-8 : la fiche est en lecture seule, le geste serait une écriture de brouillon
  cachée dans le dialogue de validation). 85-7a (AC-3) écrit « l'écran l'offre en un clic » : écart signalé pour reprise
  de sa phrase ; le contrat (`details.lines[].proposedVatCodeId`) est lu tel quel.
- **Q-7b-1** *(validation P1)* — Une société non assujettie voit-elle la bascule HT/TTC ? Tranché : **oui** — la
  convention sert aux totaux en toute année (85-7a AC-2, AC-10) ; sans réglage d'année, elle vaut HT par défaut.
- **Q-7b-2** *(validation P1)* — Un 0 saisi en *TVA facturée* signifie souvent « pièce sans TVA » ; le serveur le lit
  comme absent (85-7a AC-5). Tranché : l'écran le dit et renvoie au choix d'un code sans TVA ; à reprendre par 85-7a si
  le mainteneur veut qu'un 0 soit une TVA facturée nulle.

## Notes de version

- La saisie d'une facture fournisseur suit la convention HT ou TTC de l'année (modifiable sur la pièce), propose le
  code TVA de chaque ligne et montre la TVA facturée, la part déductible et l'écart ; elle sait écrire une acquisition
  à l'étranger et une TVA d'importation ; la fiche montre net, TVA et brut par ligne et le numéro TVA du fournisseur.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, modèle B) : 0 CRITICAL, 2 HIGH, 14 MEDIUM, 4 LOW avant remédiation.
  85-7a relue dans son état après sa P4 (proposition `purchase_document`, compatibilité des taux, `VAT_ACQUISITION_RATE_MISSING`)
  et 85-4b après sa P3 (`formatVatRate(d, locale)`). Remédié dans la fiche : garde de la ligne de TVA seule, le refus
  serveur `SUPPLIER_LINE_DECLARED_BASE_REQUIRED` n'existant plus, et forme de la ligne (H1, AC-9, C-7b-7) ; convention
  lue au statut de l'année et toujours envoyée (H2, AC-1, C-7b-4) ; Contexte réaligné sur 85-7a (formes, refus,
  avertissements, réponse par ligne) et sur le code (complétion et édition par `SupplierInvoiceForm`,
  `SupplierInvoiceTotal` composant de la fiche) (M1, M11) ; `codesDAchat` (M2, AC-3, C-7b-5) ; taux et `vatRate`
  envoyés par forme de ligne (M3, AC-5) ; proposition avant l'enregistrement par `_uid`, route `purchase_document`,
  compatibilité des taux, acquisition jamais posée, aucune pour une TVA seule (M4, AC-4, C-7b-6) ; avertissements
  retenus sous `supplier-invoice:<id>` (M5, AC-12) ; refus de validation listés sur la fiche, `VAT_RATE_NOT_VALID_AT_DATE`
  sans ligne, *Modifier la facture* (M6, AC-14, C-7b-9) ; miroir du total vivant et du QR, vecteurs, garde,
  `vatFromGross` (M7, AC-10) ; TVA facturée vide par défaut, 0 = attendue (M8, AC-6, C-7b-1, Q-7b-2) ; fiche lue au
  serveur, en-têtes HT faux en TTC, `supplierVatNumber` (M9, AC-11) ; règle d'interface et écriture des taux (M10, AC-9,
  AC-13, AC-14) ; champ visible, année non servie sans copie du prédicat (M12, AC-2, C-7b-8) ; E2E, codes par genre,
  mutations (M13, AC-19) ; dérogation au splitting (M14) ; LOW : préfixes i18n et `sitesTotal`, fichier du manuel et
  partage avec 85-7a, dépendances, RBAC. Les AC passent de 12 à 19 (seule 85-7a cite un AC de cette fiche, « 85-7b
  AC-5 » pour le garde de la TVA seule, devenu AC-9 : signalé). Statut laissé `drafted` (HIGH et MEDIUM remédiés : une
  passe de plus).
