# Story 85-4b : Articles, factures client et contacts — l'écran

Status: drafted

Epic 85 « Les documents codés » (TVA-5, story 5.2 de la conception, côté écran). Aucune migration, aucune règle neuve
côté serveur : l'écran montre et envoie ce que 85-4a et 85-3 servent.

## Story

En tant que **comptable**,
je veux **choisir et voir le code TVA de chaque article et de chaque ligne de facture, avec ce qui l'a proposé, et
lire au pied de la facture le net, la TVA par taux et le brut**,
afin que **je sache, avant de valider, ce que la facture déclarera, et que je corrige un code au lieu de le subir**.

## Contexte

- Serveur : 85-4a (champs `vatCodeId`, `vatCodeSource`, `priceType`, `productId` transitoire sur la ligne envoyée,
  `warnings`, `GET /vat-codes/proposal?context=sale_document&productId=` — **`productId` n'est admis qu'avec
  `context=sale_document`** (sinon `400 VALIDATION_ERROR`), contexte où `accountId` devient facultatif (absent : compte
  de produit des réglages) et où le filtre de genre d'un document de vente s'applique (85-4a AC-4, C-4a-19) —,
  l'avertissement `VAT_CODE_PROPOSAL_NOT_APPLIED` (C-4a-17), refus et avertissements de son AC-4 à AC-7 et AC-12,
  `vatNumber` du contact, `supplyCountry`, `customerVatNumber`, `defaultProductPriceType`) ; 85-3 (`footer` en lecture :
  `net`, `vatByRate[{rate, net, vat, gross}]`, `gross`, `rounding`, `total`, `vatRounding`, sur `GET /invoices/{id}`
  seulement — **ni `warnings` ni `vatCodeSource` ne sont rendus par un `GET`**, 85-4a AC-4 et AC-6).
- Composant unique du sélecteur de code (Epic 81, 81-1d) : `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`
  (employé par `accounts/AccountVatDefaultField.svelte`, `journal-entries/VatAssistant.svelte`,
  `provider/VatProposalLine.svelte`, `vat-recoding/VatRecodingEntry.svelte`). **Relevé au code, et la fiche d'origine
  l'avait faux (« réutilisé tel quel »)** : (a) il ne **filtre** pas par genre, il **groupe** — `kind` et
  `GENRES_PAR_TYPE_DE_COMPTE` (`vat-code-select.ts:25`) choisissent les groupes « principaux », les autres codes valides
  restent offerts sous « Autres codes… » (`optionsDuSelecteur`, l. 121-168) : avec `accountType = 'Revenue'` il offre
  encore un code d'achat, un code d'une autre juridiction et le code de diminution (genre `sale`, chiffre 235), que le
  serveur refuse (`VAT_SALE_CODE_EXPECTED`, 85-4a AC-1) ; (b) `ProvenanceDuCode = 'account' | 'equivalence' | null`
  (`vat-code-select.ts:270`) : aucune provenance « article » ; (c) `proposeVatCode(accountId, date)`
  (`vat-codes.api.ts:39`) ne porte pas `productId` ; `VatCodeProposal.source` (`vat-codes.types.ts`) non plus.
  Quatre **extensions** minces et rétrocompatibles du composant, de son client et de `VatEntry`, décrites à l'AC-2.
- Prédicat d'affichage du champ de code : `showVatCodeField` (`vat-codes/vat-code-visibility.ts:35`), employé par
  `JournalEntryForm.svelte:450` et l'écran des comptes (81-5b) ; état de l'inscription par `registrationOfStatus` et
  `getVatStatus(date)` (`vat-settings.api.ts:34`) ; chargeur daté des codes `CodesALaDate`
  (`vat-codes/vat-codes-at-date.svelte.ts`) ; les deux sont déjà tenus ensemble par `VatEntry`
  (`journal-entries/vat-entry.svelte.ts:22-70`).
- Écrans : `frontend/src/routes/(app)/products/+page.svelte` (articles ; `createProduct` l. 512, `updateProduct`
  l. 509, `PUT` en remplacement complet), `frontend/src/lib/components/invoices/InvoiceForm.svelte` (formulaire :
  `onProductSelect` l. 570 recopie nom, prix, **taux** et compte de l'article ; compte de produit effectif d'une
  ligne par `effectiveRevenueAccountId` l. 339 (le sien, sinon le défaut des réglages — le repli de la validation) ; pied aujourd'hui = « Total HT »
  seul, l. 1382 ; `LINE_TABLE_COLUMNS = 7` l. 662 ; contrôle du taux contre la liste datée dans `validateClient`,
  l. 755-767 ; après l'enregistrement, `goto('/invoices/{id}')`, l. 932 — les réponses d'écriture ne sont donc plus
  lues), `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (fiche : colonnes l. 1625-1650, `COLONNES_LIGNES` ;
  **pied existant** l. 1673-1722 : « Sous-total HT », « TVA x% » par `vatBreakdown`, « Arrondi », « Total TTC » ;
  `confirmValidate` l. 600 relit la facture après la validation), `frontend/src/routes/(app)/contacts/+page.svelte`
  (`ideNumber` l. 457, 578 ; `updateContact` l. 595, remplacement complet),
  `frontend/src/routes/(app)/settings/invoicing/+page.svelte`. Helpers : `features/invoices/invoice-lines.ts`
  (`LigneFormulaire`, `ligneDepuisReponse`, `ligneAEnvoyer`), `invoice-helpers.ts` (`computeLineTotal`, `formatInvoiceTotal`),
  `features/products/`, `features/contacts/`. `big.js` est déjà une dépendance (`package.json`).
- Recoupements, **lus aux branches du mainteneur** (`git show origin/epic/70-factures-recurrentes:…`) : l'Epic 70,
  fiche `70-1b-2-facture-prix-dates.md` (E2), ajoute à `LigneFormulaire` les champs d'écran **`_productId?: number`** et
  `_pickedPrice?: string`, « jamais envoyés au serveur », et prescrit un test (m) : `ligneAEnvoyer` d'une ligne qui les
  porte rend un objet **strictement égal** à celui d'une ligne sans eux ; sa fiche `70-1b-1` écrit des clés
  `product-type-…` dans `products/+page.svelte`. Epic 101 (101-4, #1990) efface les messages des dialogues de
  `invoices/[id]/+page.svelte`. Le second arrivé résout et garde les deux intentions (AC-14).
- Fiches sœurs qui comptent sur celle-ci : **85-5** (AC-11) attend un **composant d'affichage du libellé d'un code**
  (lecture seule) et un **mécanisme d'avertissements de l'écran** ; **85-7b** (AC-6) attend un miroir tenu par table de
  vecteurs « comme 85-4b » ; **85-8** (AC-3) relit la constante *TTC non servi*. Leurs noms sont fixés ici (AC-10, AC-8,
  AC-7, AC-12).

## Acceptance Criteria

### Le sélecteur de code, la proposition, le champ visible

1. **AC-1** — **Codes offerts** (une seule fonction, `codesDeVente(codes)`, dans `features/vat-codes/vat-code-select.ts`,
   testée) : les codes de genre `sale` ou `outside`, de juridiction `CH` (la constante
   `ASSISTANT_JURISDICTION` de `journal-entries/vat-assistant.ts:42` : **la réutiliser ou la déplacer vers
   `features/vat-codes` en la renommant, n'écrire aucun littéral `'CH'` de plus** — il en existe déjà plusieurs :
   `SUISSE` de `vat-code-select.ts:19` et de `journal-entries/vat-lines.ts:387`, `"CH"` de `VatProposalLine.svelte:118`),
   **hors diminution** — un code dont
   `formBox === CHIFFRE_DIMINUTIONS` (constante nommée, 235, qui miroite `kesh-core vat_form.rs:74`, citée à son
   origine ; aucun nom de code en dur). **`codesDeVente` ne filtre ni l'activité ni la méthode** : le sélecteur le fait
   déjà (`offerts` d'`optionsDuSelecteur`, `vat-code-select.ts:126-133`), et la valeur gardée (`stored`, `value`) n'est
   retrouvée que si elle **figure dans la liste reçue** (`codes.find`, l. 150-153) — un code inactif retiré par
   `codesDeVente` s'afficherait « #id » (`texteDeValeur`, l. 293). Cette liste est la **seule** que passent à
   `VatCodeSelect` le champ de l'article et la colonne de la ligne ; `jurisdiction`, `accountType = 'Revenue'` et `method`
   du sélecteur restent posés comme ceux de l'écran d'écriture (81-5a). Un code **déjà porté** puis désactivé reste
   affiché et marqué par la valeur gardée du sélecteur (`stored`), jamais offert. *Tests : un code d'achat, un code de
   diminution et un code d'une autre juridiction ne figurent pas dans `codesDeVente` ; un code de vente inactif y
   figure, n'est offert dans aucun groupe (« Autres codes… » compris) et, porté par la ligne (`stored`), s'affiche par
   son libellé marqué, jamais « #id » ; mutations : ne pas filtrer le genre → rouge ; filtrer l'activité dans
   `codesDeVente` → le test du code porté inactif rougit.*
2. **AC-2** — **Quatre extensions rétrocompatibles** (aucun appelant existant ne change, leurs tests restent verts) :
   (a) `ProvenanceDuCode` gagne `'article'` et `texteDeValeur` le texte « Selon l'article : { $label } »
   (`vat-codes-select-by-article`) à côté de « Selon compte : … » et « Selon compte, équivalent pour la méthode : … »
   existants ; (b) `VatCodeProposal.source` gagne `'article'` ; (c) `proposeVatCode(accountId, date, venteDe?)` — `venteDe` absent :
   requête actuelle inchangée (`accountId` requis) ; `venteDe = { productId?: number }` posé : la requête porte
   `context=sale_document`, `accountId` **seulement s'il n'est pas `null`** (absent : le serveur prend le compte des
   réglages, 85-4a AC-4) et `productId` seulement s'il est posé — jamais `productId` sans `context` (refusé en `400`) ;
   (d) `VatEntry.propose` (`journal-entries/vat-entry.svelte.ts:86`) accepte la même requête et une clé de ligne
   `number | string` (le formulaire de facture identifie ses lignes par `_uiKey`, chaîne), séquence et péremption
   inchangées pour l'écran d'écriture. Tests : `VatCodeSelect.test.ts`, `vat-code-select.test.ts`,
   `vat-codes.api.test.ts` (URL construite dans les trois cas) étendus, les cas existants intacts ; `VatEntry` n'a pas
   de test propre (`vat-entry.svelte.ts`, aucun `.test.ts` voisin) : sa séquence par clé chaîne se teste à son ajout.
3. **AC-3** — **Champ visible** : la colonne *Code* du formulaire de facture, le champ *Code TVA* de l'article et la
   colonne *Code* de la fiche suivent `showVatCodeField` (jamais pour une société non inscrite à la date de la facture
   sans code porté ; toujours si une ligne porte déjà un code). **Facture (formulaire et fiche)** : l'inscription se lit
   par `getVatStatus(date)` et `registrationOfStatus`, les codes par `CodesALaDate` à la date de la facture — **en
   instanciant ou en extrayant ce que `VatEntry` tient déjà, sans le recopier** (DRY ; l'extraction éventuelle ne change
   aucun test de l'écran d'écriture). **Article** (aucune date) : le patron de l'écran des comptes (81-5b) —
   `vatDefaultShown` et `registrationOf` (`features/accounts/vat-default.ts:50`, `:66` : inscription de toute période
   par `getVatSettings`, codes par `CodesALaDate` au jour de Zurich), réemployé, non recopié. Le **pied** (AC-6) et le type de prix (AC-12) ne dépendent pas de ce prédicat. Une société non
   assujettie voit donc le formulaire d'avant, plus le pied.
4. **AC-4** — **Proposition visible, avant l'enregistrement** (C-4b-4). À l'ajout d'une ligne chiffrée (depuis un
   article ou libre), au choix ou à l'effacement de son compte de produit, au changement de date de la facture, et à
   l'ouverture d'un brouillon pour ses lignes chiffrées **sans code**, l'écran appelle
   `GET /vat-codes/proposal?context=sale_document&accountId=&date=&productId=` (AC-2 (c), (d)) — `accountId` =
   `effectiveRevenueAccountId(ligne.revenueAccountId)` (`InvoiceForm.svelte:339`), **omis** s'il est `null` (le serveur
   prend alors le compte des réglages : 85-4a AC-4, le même compte effectif que la validation ; **jamais le compte de
   l'article**, que la validation ne connaît pas, C-4a-16 — `onProductSelect` l'a déjà recopié sur la ligne) ;
   `productId` = `_productId` s'il est posé. Les réponses passent par la séquence de `VatEntry` **par clé de ligne**
   (`_uiKey`) : une réponse périmée (date, compte ou article changés depuis, ligne supprimée, lignes remplacées après un
   conflit — `reset()`) est ignorée ; un choix de l'utilisateur périme la demande en vol de sa ligne (`cancel`) ;
   l'envoi attend les propositions en vol (patron `track`/`inflight` de l'écran d'écriture). Le code rendu se place
   dans la colonne avec sa **provenance** (`article`, `account`, `equivalence`), comme l'écran d'écriture de l'Epic 81,
   **à une condition** (C-4b-11, symétrique de C-4a-17) : que le taux du code à la date de la facture (`atDate.rate`,
   `0` sans catégorie) **égale le taux de la ligne**, ou que la catégorie du code n'ait aucun taux à cette date ; sinon
   le champ reste vide et la ligne montre, sous elle, « Proposé : { $label } ({ $rate } %) — non appliqué : le taux
   de la ligne diffère » avec un bouton **« Appliquer »** qui pose le code comme **choisi** (le taux de la ligne devient
   alors celui du code, AC-5) : une proposition ne change jamais d'elle-même le montant saisi. Règles :
   un code **choisi** par l'utilisateur n'est jamais remplacé (changement de date ou de compte compris : seul le libellé
   se recalcule) ; un code **proposé** et non choisi se re-propose quand le compte, l'article ou la date changent ; un
   échec ou une absence de proposition laisse le champ vide, sans message (le serveur re-propose à l'enregistrement et
   le dit : AC-8). **Ce qui part** (C-4b-10) : le code affiché dans la colonne — proposé et placé, ou choisi — part en
   `vatCodeId` (ce que l'utilisateur voit est ce qui s'enregistre ; le serveur le contrôle comme un code saisi, 85-4a
   AC-3) ; une colonne vide part en `null`, avec `productId`, et le serveur propose selon la même règle
   (`VAT_CODE_PROPOSAL_NOT_APPLIED` s'il ne pose rien, AC-8). Limite écrite au manuel : un code proposé puis enregistré
   se relit sans provenance, comme un code choisi, et ne se re-propose plus au changement de date. **L'écran ne recopie jamais le code de l'article sur la ligne** : le rang « article » est filtré par
   le serveur (actif, valide pour la méthode, 85-4a AC-4, C-4a-9) ; le copier le ferait passer pour un code saisi et la
   validation le refuserait. La ligne garde en mémoire d'écran **`_productId`** (le même champ que l'Epic 70, E2 de
   `70-1b-2`) ; `ligneAEnvoyer` l'envoie sous la clé **`productId`** (transitoire côté serveur), jamais `_productId`
   ni `_pickedPrice` ni `_provenance` ; une ligne relue d'un brouillon n'a pas d'article (limite écrite au manuel,
   comme 70-1b-2) et garde le code déjà enregistré.
5. **AC-5** — **Ligne chiffrée** : colonne *Code* (`VatCodeSelect`, offre d'AC-1, `idPrefix` unique par ligne) ; le
   **taux** d'une ligne codée est celui du code **à la date de la facture** (`code.atDate.rate`, liste chargée à la date ;
   un code sans catégorie, `rateCategory === null`, vaut 0), affiché **en lecture seule** et envoyé tel quel (le serveur
   le remplace de toute façon, 85-4a AC-5) ; **exception** : si la catégorie du code n'a **aucun taux** à cette date
   (`rateCategory` posée et `atDate.rate` nul), le champ de taux reste **saisissable** comme aujourd'hui et la ligne
   porte l'avertissement `VAT_RATE_MISSING_AT_DATE` à l'enregistrement. Liste des codes non chargée (échec, lecture en
   vol) : le taux d'une ligne codée reste celui de la ligne, en lecture seule, et part tel quel (le serveur le
   recalcule). Une ligne **sans code** garde le champ de taux actuel. `validateClient` (`InvoiceForm.svelte:755`) ne juge plus le taux d'une ligne codée contre la liste des taux
   (le serveur le fait, 85-4a AC-5 et AC-7) mais continue de juger celui d'une ligne sans code ; `LINE_TABLE_COLUMNS`
   passe de 7 à 8 et chaque `colspan` du tableau le lit (comme `tableColCount`, `JournalEntryForm.svelte:455` ; le
   `colspan="5"` littéral de la ligne de pied, l. 1381, disparaît avec le pied actuel, AC-6) ; une
   ligne de commentaire ou de titre ne porte ni code ni type (`ligneAEnvoyer` n'en envoie aucun, 85-4a AC-3).
   `LigneFormulaire` gagne `vatCodeId: number | null`, `priceType`, `_productId?`, `_provenance?` ; `ligneDepuisReponse`
   et `ligneAEnvoyer` restent **les seules** conversions (49-1c) ; `InvoiceLineResponse`, `CreatePricedInvoiceLineRequest`
   gagnent `vatCodeId`, `priceType` (`'net' | 'gross'`) et, à l'envoi, `productId?`.

### Le pied

6. **AC-6** — **Pied**, un seul composant `features/invoices/DocumentFooter.svelte` (clés `invoices-footer-…`, préfixe
   du dossier : `lint-i18n-ownership`), employé par le formulaire **et par la fiche** (DRY ; 85-5 et 85-6 le
   reprendront pour l'avoir) : *Net*, une ligne *TVA x,x %* par taux **strictement positif** (net du taux et TVA —
   `par_taux` complet reste côté calcul, C-3-8 de 85-3), *Brut*, *Arrondi* (si non nul, « estimé » tant que la pièce
   n'est pas émise, comme l'écran actuel), *Total à payer*. **Il remplace le pied de la fiche** (`+page.svelte:1673-1722` :
   « Sous-total HT », « TVA x% », « Arrondi », « Total TTC », sa branche « Total » sans taxe, `hasRounding`,
   `roundingPreview`) : les `data-testid` existants (`invoice-detail-rounding`) et les clés `invoice-detail-*` retirées
   se traitent **dans cette story** — tests Vitest et E2E qui les lisent (`invoice-rounding-5-centimes.spec.ts`, tests
   de la page) réécrits, **aucune** clé orpheline (grep des clés retirées sur les quatre `.ftl` et le code). Sur la fiche,
   les montants sont ceux de `footer` ; **`vatBreakdown`, `totalTtc` et `roundingAmount` ne sont plus lus par l'écran**
   (ils restent au contrat de l'API, 85-3 AC-10).
7. **AC-7** — **Miroir frontal du pied** (C-4b-1), `features/invoices/document-footer.ts`, pur, en `big.js` : prend les
   lignes chiffrées (montant de ligne par `computeLineTotal`, **jamais recalculé à part** ; taux ; type de prix), la
   règle `vatRounding` et `roundTo5Centimes` (déjà lu par le formulaire, `getInvoiceSettings`) ; rend `net`,
   `vatByRate`, `brut`, `arrondi`, `total`. **Règle** : une facture **neuve** prend la constante
   `REGLE_D_ARRONDI_PIECE_NEUVE = 'per_rate'` (miroir de `VatRounding::POUR_UNE_PIECE_NEUVE`, 85-3 AC-9, citée à son
   origine) ; un brouillon relu prend `footer.vatRounding` de sa réponse (un brouillon d'avant l'epic reste `per_line`) ;
   le miroir implémente les deux règles et l'arrondi « demi vers le haut » (`Big.roundHalfUp`, déjà employé à
   `invoices/[id]/+page.svelte:832`). **Branche `gross` : non servie** — une ligne `gross` rend le refus déclaré, sans
   calcul (8.3). **Table de vecteurs commune** : le fichier de 85-3 `crates/kesh-core/tests/fixtures/pied-vecteurs.json`
   (85-3 AC-14 l'écrit, avant 85-4a et 85-4b : cette story **ne le crée pas** ; absent à l'ouverture du développement,
   elle s'arrête et le dit) est lu par un test Vitest (chemin résolu depuis `import.meta.url`, `fs.readFileSync`) qui
   compare, pour chaque vecteur `net`, `par_taux` filtré aux taux positifs, `brut`, `arrondi` et `total` (les
   répartitions `par_code` ne sont pas calculées à l'écran) ; **garde anti-silence** : au moins vingt vecteurs lus, un
   fichier vide ou absent rougit ; le refus d'une ligne `gross` se vérifie par un cas Vitest propre (la table de 85-3
   n'en prescrit pas : 85-3 AC-14), et par les vecteurs `gross` de la table **s'il y en a** ; un vecteur à arrondi figé
   (`Fige`) se compare de même, le miroir prenant alors l'arrondi donné. Pendant la saisie le pied
   suit le miroir ; **à la relecture d'une facture enregistrée il suit `footer`**, jamais le miroir (aucun troisième
   calcul).

### Avertissements, refus

8. **AC-8** — **Avertissements non bloquants** (`warnings` des réponses d'écriture, 85-4a AC-6 ; aucun `GET` ne les
   porte) : `VAT_CODE_COUNTRY_MISMATCH` (nomme la ligne, le cas `domestic_customer` ou
   `foreign_customer_with_vat_number` et le pays du client), `VAT_RATE_FROM_CODE` (taux envoyé, taux appliqué),
   `VAT_RATE_MISSING_AT_DATE`, `VAT_AMOUNT_DEVIATION`, `VAT_CODE_PROPOSAL_NOT_APPLIED` (85-4a AC-4, C-4a-17 : nomme
   la ligne, le libellé du code proposé, le taux envoyé et celui du code — `details.proposedVatCodeId`, `sent`,
   `codeRate` —, et dit que la ligne est restée sans code, à coder avant la validation), `VAT_DOCUMENT_NOT_CODED` (formulé pour l'utilisateur : « cette
   année n'est pas encore comptée par ce décompte — la facture s'écrit sans code », jamais un numéro d'epic ; raison
   `net_tax_rate`, `flat_rate` ou `received` dans une phrase de chaque). Le texte vient d'**une** table
   `code → clé i18n + gabarit` (`features/invoices/invoice-warnings.ts`), un code inconnu s'affiche par son code et son
   `details` (jamais perdu). **Mécanisme** (C-4b-5, le « mécanisme d'avertissements de l'écran » qu'attend 85-5) :
   `features/invoices/invoice-warnings.svelte.ts` retient les avertissements d'une écriture par **clé de pièce**
   (`retenir(cle, warnings)`, `prendre(cle)`, clé `invoice:<id>` ici ; 85-5 y retient l'avoir sous `credit-note:<id>`),
   le formulaire les retient avant `goto('/invoices/{id}')`, la fiche les
   affiche en bandeau (composant `InvoiceWarnings.svelte`) tant qu'on ne quitte pas la page, et le geste de
   **validation** les retient de sa propre réponse **avant** la relecture `getInvoice` de `confirmValidate`
   (`+page.svelte:605-610`, qui les perdrait). Un rechargement de la page les efface : ils sont une information du
   geste, non une donnée de la facture.
9. **AC-9** — **Refus** (corps d'erreur, `details` lus par l'écran, jamais le texte seul) : `VAT_CODE_REQUIRED` à la
   validation → le dialogue de validation de la fiche liste **les lignes** de `details.lines[].position` (numéro,
   description, et le libellé du code proposé quand `proposedVatCodeId` est posé) et offre **« Modifier la facture »**
   (la fiche est en lecture seule : le focus d'un champ n'y existe pas ; l'édition re-propose les codes manquants à
   l'enregistrement, 85-4a AC-4) ; **aucun** « appliquer en un clic » qui écrirait sur la fiche (C-4b-8) ; dans le
   formulaire, un refus d'**enregistrement** nommant une ligne (`details.line`, 1-based : `VAT_CODE_NOT_FOUND`,
   `VAT_SALE_CODE_EXPECTED`) place le focus sur le code de cette ligne ; refus de la validation nommant une ligne
   (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`) :
   message du serveur, ligne nommée dans le dialogue ; `PRICE_TYPE_NOT_SERVED` : message du serveur (atteignable par
   l'API seulement, jamais par l'écran) ; `CONTACT_VAT_NUMBER_INVALID` sous le champ du contact (`details.field`).

### Fiche, contact, article, réglage

10. **AC-10** — **Fiche de facture** : colonne *Code* en lecture seule par ligne (`COLONNES_LIGNES`,
    `+page.svelte:177`, passe de 6 à 7 quand elle est affichée : le `colspan` des lignes de texte le lit déjà, l. 1636), libellé par un composant
    **`VatCodeLabel.svelte`** (`features/vat-codes/`, lecture seule, qui rend `libelleOption` d'un code, « — » sans code ;
    **c'est lui** que 85-5 emploie pour la fiche de l'avoir) ; pour une facture **validée**, le **pays** (`supplyCountry`)
    et le **numéro TVA du client** (`customerVatNumber`) figés, s'ils existent, **absents sinon** (jamais « CH » par
    défaut : un pays inconnu est inconnu, 85-4a AC-12) ; le numéro s'affiche par la **même fonction** que le champ du
    contact (AC-11). Sur une facture non assujettie à la date, la colonne *Code* n'apparaît que si une ligne porte un code.
11. **AC-11** — **Contact** (client ou fournisseur : le même formulaire) : champ **Numéro TVA** à côté de l'IDE, aide
    « numéro d'un autre pays, ou numéro TVA suisse complet » ; envoyé en **remplacement complet** (`vatNumber` toujours
    présent dans `CreateContactRequest` et `UpdateContactRequest`, de type `string | null`, **non optionnel pour le
    compilateur** — sur le modèle de `defaultRevenueAccountId` de l'article (`products/products.types.ts:53`), et
    **non** sur celui d'`ideNumber`, qui est aujourd'hui facultatif (`contacts/contacts.types.ts:111`, `ideNumber?:`) ;
    l'omettre effacerait le numéro, 85-4a AC-11) ; la forme stockée `CHE…` est affichée avec séparateurs et suffixe par une fonction
    **unique** `formatVatNumber` (réutilisant `formatIdeNumber`, `features/contacts/contact-helpers.ts` ; un numéro
    étranger s'affiche tel quel) ; refus `CONTACT_VAT_NUMBER_INVALID` sous le champ.
12. **AC-12** — **Type de prix** (C-4b-3, registre C-0-7). Une constante unique `TYPES_DE_PRIX_SERVIS`
    (`features/products/price-type.ts`) vaut `['net']` ; **celle que la story 8.3 de l'Epic 88 retournera**
    (`['net', 'gross']`) ; `net` s'écrit *HT* et `gross` *TTC* (clés `products-price-type-net` et `products-price-type-gross` ; la seconde s'ajoute avec 8.3, non avant). **Tant que la constante
    ne compte qu'un type, aucun sélecteur n'est rendu** : la fiche et le formulaire de l'article montrent une ligne de
    texte « Prix saisis hors taxe (HT) » et envoient `priceType: 'net'` ; le sélecteur, le jour où la constante en compte
    deux, est un `<select>` de ses éléments. L'article porte aussi son **Code TVA** (`VatCodeSelect`, offre d'AC-1) :
    `vatCodeId` est **toujours présent** dans `CreateProductRequest` et `UpdateProductRequest` (`number | null`, non
    optionnel : le `PUT` remplace tout, 85-4a AC-1, sur le modèle de `defaultRevenueAccountId`, 16-2a D5). **Champ non
    rendu** (société non inscrite sans code porté, lecture des codes ou des réglages en échec ou en vol : AC-3) :
    `vatCodeId` part avec la **valeur enregistrée** de l'article (`editing.vatCodeId`, `null` à la création), jamais
    `null` par défaut — à l'inverse de l'écran des comptes, qui omet la clé (`vatDefaultFieldForUpdate`,
    `vat-default.ts:93`), ce que le remplacement complet de l'article interdit. La liste des articles montre le code
    (libellé, « — » sans code). Quand un code est posé sur l'article, le champ *Taux* de l'article passe en lecture
    et montre le taux du code **au jour de Zurich** (`atDate.rate` de la liste chargée à ce jour, `0` sans catégorie ;
    le serveur le recalcule de même, 85-4a AC-1) avec la phrase qui le dit ; **exception** (85-4a AC-1 (b)) : catégorie du
    code sans taux actif ce jour (`rateCategory` posée, `atDate.rate` nul) → le champ reste saisissable, et la garde
    de la 89-7 (`vatRateDisabled`, `vatChoiceMissing`, `products/+page.svelte:353-370` : un taux désactivé se vide,
    un taux actif est exigé) s'y applique inchangée ; elle ne s'applique pas à un champ en lecture, dont la valeur vient
    du code. Les avertissements de la réponse d'écriture de l'article (`VAT_RATE_FROM_CODE`,
    `VAT_RATE_MISSING_AT_DATE`) s'affichent en notification par la table d'AC-8. Un article neuf reçoit le type par
    défaut des réglages. **Réglages de facturation** : *Type de prix des articles neufs* suit la même règle (texte seul
    tant qu'un type) ; `defaultProductPriceType` est lu et, **absent du corps, préservé** : l'écran ne l'envoie pas tant
    que le sélecteur n'existe pas.

### i18n, manuel, captures, tests

13. **AC-13** — i18n quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) : libellés,
    sources de proposition, avertissements, refus, aides, pied ; préfixes imposés par `lint-i18n-ownership` (le nom du
    dossier : `vat-codes-…` dans `features/vat-codes`, `invoices-…` dans `features/invoices`, `products-…` dans
    `features/products`, `contacts-…` dans `features/contacts` — `contact-…` ou `product-…` y seraient refusés, la règle
    comparant le premier segment au dossier, `scripts/lint-i18n-ownership.js:156-179` ; les pages de `routes/` ne sont pas
    contrôlées ; une clé qui sert deux dossiers va dans un espace global, jamais en `KNOWN_VIOLATIONS`) ; `sitesTotal` de
    `frontend/src/lib/shared/i18n-keys.test.ts` **recompté depuis la source** (le fichier est à `sitesTotal: 5173` en
    tête de branche au relevé de cette fiche, valeur périmée dès la première fusion : se recompte, ne se fusionne pas) ;
    `npm run lint-i18n-ownership` vert (au développement).
14. **AC-14** — Recoupements : à la reprise de `main` ou de l'Epic 70 (le second arrivé), `ligneAEnvoyer` garde **les deux
    intentions** — `_productId` et `_pickedPrice` ne partent jamais ; `productId` part, lui — et le test (m) de la
    70-1b-2 (égalité stricte avec une ligne sans ces champs) est **réécrit** pour dire exactement cela, jamais supprimé ;
    `products/+page.svelte` garde les clés `product-type-…` de l'Epic 70 et le champ *Code TVA* ; les dialogues de la
    fiche gardent l'effacement des messages de 101-4 à l'ouverture, champs de code compris.
15. **AC-15** — Manuel FR (`.tex`, jamais de PDF) : `docs/manual/fr/chapitres/utilisateur/facturation.tex` (code d'une
    ligne, d'où il vient — article, compte, équivalence —, champ vide re-proposé, pied net / TVA par taux / brut,
    avertissements dont le faux positif d'exonération de 85-4a C-4a-13, refus `VAT_CODE_REQUIRED`, **limite : une ligne
    relue d'un brouillon n'a plus d'article**, société non assujettie : rien ne change, sauf le pied), `carnet-d-adresses.tex`
    (numéro TVA), et le chapitre d'administration de la facturation pour le type de prix (*HT* seul pour l'instant, une
    phrase : les prix TTC viendront) ; figures `docs/manual/fr/screenshots/` produites par les captures de l'E2E
    (variable `KESH_E2E_CAPTURES_DIR`, données synthétiques sans « E2E », comme `figure-tva-saisie-*`) et référencées.
16. **AC-16** — Captures (thème clair), hors dépôt sous `kesh-gate-logs/epic-tva/epic-85/e854b/` : article avec code ;
    facture en saisie (proposition visible avec sa provenance, deux taux, pied) ; avertissement de pays ; refus
    `VAT_CODE_REQUIRED` (dialogue de la fiche) ; fiche d'une facture validée (pays, numéro TVA) ; contact avec numéro TVA ;
    réglage du type ; **société non assujettie** (formulaire sans colonne *Code*, avec pied).
17. **AC-17** — Tests. **Vitest** : `codesDeVente` (AC-1) ; extensions du sélecteur (AC-2) ; miroir du pied sur la table
    de vecteurs commune et sa garde (AC-7) ; `ligneAEnvoyer` envoie `vatCodeId`, `priceType`, `productId`, jamais
    `_productId` ; `ligneDepuisReponse` relit `vatCodeId` et `priceType` ; ligne de texte sans code ; `UpdateProductRequest`
    et `UpdateContactRequest` portent toujours `vatCodeId` / `vatNumber` (test de type) ; constante `TYPES_DE_PRIX_SERVIS` ;
    table des avertissements ; `formatVatNumber` ; `showVatCodeField` appliqué (société non inscrite : pas de colonne) ;
    `_provenance` jamais envoyé ; proposition incompatible avec le taux de la ligne non placée, « Appliquer » la pose
    comme choisie (C-4b-11) ; réponse de proposition périmée ignorée (date changée, choix fait) ; requête de proposition
    avec `context=sale_document`, sans `accountId` quand le compte effectif est inconnu ; champ de code de l'article non
    rendu → `vatCodeId` envoyé = valeur enregistrée.
    **E2E Playwright** `invoice-vat-codes.spec.ts`, sur le **montage de `journal-entry-vat-codes.spec.ts`** (préréglage
    `with-company`, jeu suisse `POST /vat-codes/swiss-set`, comptes de rôle et inscription par l'API, helpers
    `tests/e2e/helpers/vat-form-fixtures.ts` — `creerCompte`, `compteDeRole`, `codesDeRecette` — et `vat-settings.ts`) :
    (1) client à adresse étrangère sans numéro TVA (aucun avertissement de pays attendu) ; article codé au taux normal
    → ligne 1, provenance « Selon l'article » ; ligne 2 libre dont l'utilisateur **choisit** le code d'exportation (trouvé
    par genre et chiffre — 220, sans catégorie —, jamais par son nom, comme `codesDeRecette`), différent de ce que le
    compte proposerait → pied par taux → enregistrement → fiche → validation → écriture codée (deux codes) ; (2) **ligne
    sans proposition possible** (article sans code ; ni le compte de la ligne ni le compte de produit des réglages ne
    portent de code par défaut) en année effective → la validation est refusée, le dialogue nomme la ligne, « Modifier
    la facture » ouvre l'édition ; (3) contact à **pays d'adresse étranger** (`address_country` posé : sans pays, aucun
    avertissement, 85-4a AC-12) avec numéro TVA et ligne imposable → avertissement de pays après l'enregistrement, présent
    sur la fiche ; (4) société non inscrite → ni colonne ni code, pied présent. **Mutations** : retirer `vatCodeId` de la
    requête → E2E (1) rouge (le code **choisi** de la ligne 2 est perdu : le serveur proposerait celui du compte) ; calculer le pied hors du miroir → test des vecteurs rouge ; copier
    le code de l'article sans passer par la proposition → test d'`onProductSelect` rouge ; ne pas filtrer `codesDeVente` →
    AC-1 rouge ; laisser l'ancien pied de la fiche → E2E (1) rouge.

## Tâches

- [ ] T1 — Tests d'abord (Vitest ; table de vecteurs lue ; E2E, montage de `journal-entry-vat-codes.spec.ts`).
- [ ] T2 — Sélecteur : `codesDeVente`, extensions, `VatCodeLabel` (AC-1, AC-2, AC-10).
- [ ] T3 — Articles, contacts, réglages, constante des types de prix (AC-11, AC-12). **Livrable seul** (coupure
      possible, voir la dérogation).
- [ ] T4 — Formulaire de facture : colonne, proposition, taux, `productId`, miroir (AC-3 à AC-7).
- [ ] T5 — Pied commun et fiche : remplacement du pied existant, colonne, pays et numéro figés, avertissements, refus
      (AC-6, AC-8 à AC-10).
- [ ] T6 — i18n, manuel, captures, relevé des recoupements (AC-13 à AC-16).

## Dépendances

- **85-4a** (champs, refus, avertissements, `productId`, route de proposition), **85-3** (`footer`, `vatRounding`,
  **table de vecteurs** `crates/kesh-core/tests/fixtures/pied-vecteurs.json`, qu'elle écrit : cette story la lit
  seulement), **Epic 81** (`VatCodeSelect`, `showVatCodeField`, `CodesALaDate`, `VatEntry`).
- Interface avec la story 8.3 de l'Epic 88 : la constante `TYPES_DE_PRIX_SERVIS` (AC-12) et la branche `gross` du miroir
  (AC-7) ; ni l'une ni l'autre ne calcule de TTC ici. Si 8.3 arrive avant, elle pose la constante à `['net', 'gross']`
  et le miroir de ses vecteurs `gross` ; cette story reprend (AC-14).

## Dev Notes

- Modules : `features/vat-codes` (sélecteur, `VatCodeLabel`), `features/products` + page, `components/invoices/InvoiceForm.svelte`
  + `features/invoices` (`DocumentFooter`, miroir, avertissements, lignes), `invoices/[id]`, `features/contacts` + page,
  `settings/invoicing` ; i18n ; manuel. Frontend seul (plus les catalogues `.ftl` de `kesh-i18n`). Aucune route
  neuve, aucune règle serveur.
- Le formulaire d'écriture de l'Epic 81 (81-5a, `JournalEntryForm.svelte`, `vat-entry.svelte.ts`) est le patron de la
  colonne de code, de la proposition avec provenance et du prédicat d'affichage : **le lire avant d'écrire**.
- RBAC : la colonne et le champ suivent les rôles du formulaire de facture et de l'écran des articles (écriture :
  Comptable, Administrateur ; lecture seule pour les autres) ; le réglage reste à l'Administrateur ; toute requête neuve
  est scopée par la société par le serveur (`GET /vat-codes`, `/proposal`).
- Après chaque patch d'une revue : greper la **valeur** (`5173`, `235`, `LINE_TABLE_COLUMNS`, `invoice-detail-`).

### Dérogation à la règle de splitting

Sept modules du frontend (`vat-codes`, `products`, `invoices` formulaire et fiche, `contacts`, `settings/invoicing`, i18n,
manuel), aucun module serveur. Les ajouts d'une relecture honnête (extension du sélecteur, pied commun, mécanisme
d'avertissements, proposition) font de cette story la plus large de l'epic ; le motif d'origine (« article et ligne se
testent ensemble ») ne vaut que pour l'E2E (1), non pour le contact, le réglage ni l'article, qui se livrent seuls.
**Risque accepté** parce que l'epic est à dix stories (borne du `CLAUDE.md`) et qu'un découpage demande l'accord de
l'orchestrateur ; **coupure prête** : T2 + T3 (sélecteur, article, contact, réglage) d'un côté, T4 + T5 (facture, pied,
fiche) de l'autre, chacune avec ses tests ; si le développement montre une passe de revue qui ne converge pas (règle
de splitting préventif, sévérité égale ou supérieure), la coupure se fait là et se déclare au Project Lead. La coupure
porterait l'epic à onze stories (douze si 85-4a se coupe aussi), au-delà de la borne : elle se décide alors avec
l'orchestrateur, comme celle de 85-4a.

## Choix autonomes et questions produit

- **C-4b-1** — Pied pendant la saisie par miroir frontal tenu par vecteurs communs, plutôt qu'un appel au serveur à
  chaque frappe : réactif, et l'égalité est testée. Alternative : route de prévisualisation (une requête par
  modification). Réversible : le composant du pied ne lit qu'une structure `Pied`.
- **C-4b-2** — Taux d'une ligne codée en lecture seule **quand le code le connaît** : le code décide (C-4a-1) ; changer
  de taux, c'est changer de code. Exception : catégorie sans taux à la date, le champ reste saisissable (85-4a C-4a-6).
- **C-4b-3** — Le choix *TTC* n'est **ni rendu ni grisé** tant que `TYPES_DE_PRIX_SERVIS` n'a qu'un élément ; une ligne
  de texte dit le type en vigueur, un contrôle visible mais inutilisable inviterait à chercher pourquoi, et un
  sélecteur à une seule option n'est pas un choix. Une phrase du manuel dit que les prix TTC viendront.
- **C-4b-4** — **La proposition se montre par la route de proposition, avant l'enregistrement**, et se place dans le champ
  avec sa provenance (patron de l'Epic 81). Alternatives écartées : (a) recopier le code de l'article sur la ligne
  (contourne le filtre serveur, produit un code « saisi » que la validation peut refuser) ; (b) laisser le champ vide et
  attendre la réponse de l'enregistrement (illisible : l'écran navigue vers la fiche et un `GET` ne rend pas
  `vatCodeSource`). Réversible sans effet sur le serveur.
- **C-4b-5** — Les avertissements d'une écriture se **retiennent** par clé de pièce (`invoice:<id>`, `credit-note:<id>`
  pour 85-5) dans un petit module, le temps du passage du formulaire à la fiche et de la validation, plutôt que d'ajouter un état de navigation (`goto`
  state, à typer dans `app.d.ts`) ou de les rendre par un `GET` (non voulu par 85-4a AC-6). Limite écrite : un
  rechargement les efface.
- **C-4b-6** — Un **composant de pied** commun au formulaire et à la fiche, qui **remplace** le pied existant de la
  fiche : deux pieds côte à côte (« Sous-total HT » et « Net ») seraient deux présentations du même calcul.
- **C-4b-7** — Le champ de code suit `showVatCodeField` (une société non inscrite ne le voit pas) : une colonne de codes
  sur chaque facture d'une société non assujettie serait du bruit, et l'Epic 81 a déjà tranché (C-5-27).
- **C-4b-8** — Le refus `VAT_CODE_REQUIRED` n'offre **pas** de bouton « appliquer les codes proposés » sur la fiche : elle
  est en lecture seule, le geste serait une écriture de brouillon cachée dans un dialogue de validation ; l'édition
  re-propose déjà les champs vides à l'enregistrement. Alternative : un bouton qui rejoue un `PUT` avec les codes
  proposés (version à gérer, lignes à renvoyer entières). ⚠️ 85-4a (AC-4, dernier alinéa de la compatibilité, et
  AC-7) écrit encore que « l'écran l'offre en un clic » : cette fiche s'en écarte, motif ci-dessus ; signalé pour
  reprise de la phrase de 85-4a (le contrat serveur, `details.lines[].proposedVatCodeId`, reste lu tel quel).
- **C-4b-9** — Une seule fonction `codesDeVente` filtre les codes offerts à l'article **et** à la ligne (le serveur
  applique le même contrôle aux deux, 85-4a AC-1), plutôt qu'un paramètre de plus sur `VatCodeSelect` que quatre autres
  écrans n'emploieraient pas.
- **C-4b-10** — **Ce qui s'affiche est ce qui part** : le code placé dans la colonne (proposé ou choisi) part en
  `vatCodeId`, plutôt que d'envoyer `null` pour un code proposé et de laisser le serveur re-proposer. Motif : le serveur
  pourrait proposer autre chose que ce que l'utilisateur a vu (réglage modifié entre-temps) ; un code venu de la route
  est déjà filtré (actif, méthode, genre : 85-4a AC-4), contrairement à une copie du code de l'article (C-4b-4 (a)).
  Conséquence écrite : le serveur le reçoit comme saisi, et un brouillon rouvert le relit sans provenance. Alternative
  écartée : `null` + `productId` pour tout code non choisi (provenance gardée côté serveur, mais divergence possible et
  réponse non lue, l'écran naviguant vers la fiche). Réversible sans effet sur le serveur.
- **C-4b-11** — **L'écran applique la règle de compatibilité du serveur** (C-4a-17) : une proposition dont le taux à la
  date diffère du taux de la ligne n'est pas placée ; elle s'affiche « non appliquée » avec « Appliquer ». Motif : une
  proposition ne remplace jamais une saisie (le taux tapé en est une) — placée, elle changerait le montant de la ligne
  par AC-5. Une ligne ajoutée depuis un article porte le taux de l'article, qui est celui de son code au jour : la
  proposition s'y place dans le cas courant. Alternative écartée : placer la proposition et remplacer le taux (le montant
  bougerait sans geste de l'utilisateur). Réversible.
- **Q-4b-1** — Le **pied d'une société non assujettie** montre-t-il une ligne de TVA ? Tranché : **oui, comme la fiche
  d'aujourd'hui** (une facture d'un taux non nul affiche sa TVA, le prédicat du code n'y touche pas) ; seul le champ de
  code disparaît.

## Notes de version

- Le code TVA se choisit sur l'article et sur chaque ligne de facture (proposé par l'article ou le compte, jamais
  imposé) ; le pied de la facture, au formulaire comme à la fiche, montre le net, la TVA par taux et le brut ; le
  contact porte un numéro TVA ; une société non assujettie ne voit pas le champ de code. Les prix restent saisis hors
  taxe (HT) : les prix TTC viendront.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — Validation P1 : 0 CRITICAL, 2 HIGH, 8 MEDIUM, 5 LOW avant remédiation ; passe complète, modèle A.
  Remédié dans la fiche : copie du code de l'article sur la ligne remplacée par la proposition filtrée du serveur et
  `productId` transitoire, nom commun avec `_productId` de l'Epic 70 (AC-4, AC-14, C-4b-4) ; réponses d'écriture perdues
  par `goto` et par la relecture de `confirmValidate` : mécanisme d'avertissements retenus par facture (AC-8, C-4b-5) ;
  « réutilisé tel quel » faux : `codesDeVente`, trois extensions du sélecteur et du client de proposition, `VatCodeLabel`
  (AC-1, AC-2, AC-10) ; prédicat `showVatCodeField` oublié (AC-3, C-4b-7) ; pied existant de la fiche et ses
  `data-testid` et clés, pied commun, miroir précisé (règle, 5 centimes, `big.js`, `computeLineTotal`), table de vecteurs
  de 85-3 seulement lue, garde anti-silence (AC-6, AC-7, C-4b-6) ; avertissements et refus de 85-4a complétés, focus
  impossible sur la fiche (AC-8, AC-9, C-4b-8) ; source du taux d'une ligne codée, `validateClient`, `LINE_TABLE_COLUMNS`,
  remplacements complets du `PUT` article et contact (AC-5, AC-11, AC-12) ; type de prix : constante nommée, texte seul
  au lieu d'un sélecteur à une option (AC-12, C-4b-3) ; E2E sur le montage existant, quatre scénarios, mutations
  (AC-17) ; manuel : fichiers nommés, figures, limite du brouillon relu (AC-15) ; i18n : préfixes d'ownership et
  `sitesTotal` (AC-13) ; dérogation au splitting réécrite avec coupure prête. Les AC passent de 11 à 17 (aucune autre
  fiche ne les cite). Statut `drafted` (un HIGH et des MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P2 (passe complète, modèle B) : 0 CRITICAL, 1 HIGH, 10 MEDIUM, 9 LOW avant remédiation. HIGH :
  la route de proposition de 85-4a après sa P2 n'admet `productId` qu'avec `context=sale_document` (sinon `400`), seul
  contexte où s'appliquent le filtre de genre et le compte des réglages : l'appel prescrit aurait échoué, ou montré une
  autre proposition que celle de l'enregistrement → `proposeVatCode(accountId, date, venteDe?)` et `VatEntry.propose`
  étendus (AC-2 (c), (d), AC-4, Contexte). MEDIUM remédiés : compte effectif par `effectiveRevenueAccountId`, jamais le
  compte de l'article (C-4a-16), `accountId` omis s'il est inconnu (AC-4) ; `codesDeVente` ne filtre plus l'activité,
  sans quoi un code porté inactif s'afficherait « #id » (AC-1) ; proposition placée seulement si compatible avec le taux
  de la ligne, « Appliquer » sinon (AC-4, C-4b-11) ; ce qui part pour un code proposé (AC-4, C-4b-10) ; réponses
  périmées et propositions en vol par la séquence de `VatEntry` par `_uiKey` (AC-2 (d), AC-4) ;
  `VAT_CODE_PROPOSAL_NOT_APPLIED` ajouté à la table (AC-8) ; article : inscription selon le patron de l'écran des
  comptes, `vatCodeId` envoyé à sa valeur enregistrée quand le champ n'est pas rendu (AC-3, AC-12) ; article : taux du
  code au jour, exception `SansTaux` et garde de la 89-7 (AC-12) ; `ideNumber` n'est pas non optionnel, modèle
  `defaultRevenueAccountId` (AC-11) ; E2E : code choisi pour que la mutation de `vatCodeId` tue, aucun défaut sur le
  compte des réglages en (2), pays d'adresse en (3) (AC-17). LOW remédiés : renvois d'AC du Contexte ; littéraux `'CH'`
  existants ; chemins des locales et préfixes du lint (AC-13) ; vecteurs `gross` non prescrits par 85-3 (AC-7) ;
  `COLONNES_LIGNES` et `colspan` du pied (AC-5, AC-10) ; clé de pièce du mécanisme d'avertissements pour 85-5 (AC-8,
  C-4b-5) ; coupure à onze stories (dérogation) ; `_provenance` non envoyé, avertissements de l'article, liste non
  chargée (AC-4, AC-5, AC-12) ; déclencheurs ligne libre et brouillon rouvert (AC-4). Écart avec 85-4a (« l'écran
  l'offre en un clic ») écrit à C-4b-8 et signalé. Statut laissé `drafted` (un HIGH et des MEDIUM : une passe de plus
  est requise).
