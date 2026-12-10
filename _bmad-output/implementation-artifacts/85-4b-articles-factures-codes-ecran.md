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
  `warnings`, `GET /vat-codes/proposal?productId=`, refus et avertissements de son AC-4 à AC-7 et AC-12, `vatNumber` du
  contact, `supplyCountry`, `customerVatNumber`, `defaultProductPriceType`) ; 85-3 (`footer` en lecture :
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
  Trois **extensions** minces et rétrocompatibles du composant et de son client, décrites à l'AC-2.
- Prédicat d'affichage du champ de code : `showVatCodeField` (`vat-codes/vat-code-visibility.ts:35`), employé par
  `JournalEntryForm.svelte:450` et l'écran des comptes (81-5b) ; état de l'inscription par `registrationOfStatus` et
  `getVatStatus(date)` (`vat-settings.api.ts:34`) ; chargeur daté des codes `CodesALaDate`
  (`vat-codes/vat-codes-at-date.svelte.ts`) ; les deux sont déjà tenus ensemble par `VatEntry`
  (`journal-entries/vat-entry.svelte.ts:22-70`).
- Écrans : `frontend/src/routes/(app)/products/+page.svelte` (articles ; `createProduct` l. 512, `updateProduct`
  l. 509, `PUT` en remplacement complet), `frontend/src/lib/components/invoices/InvoiceForm.svelte` (formulaire :
  `onProductSelect` l. 570 recopie nom, prix, **taux** et compte de l'article ; pied aujourd'hui = « Total HT »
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
  vecteurs « comme 85-4b » ; **85-8** (AC-3) relit la constante *TTC non servi*. Leurs noms sont fixés ici (AC-5, AC-9,
  AC-3, AC-1).

## Acceptance Criteria

### Le sélecteur de code, la proposition, le champ visible

1. **AC-1** — **Codes offerts** (une seule fonction, `codesDeVente(codes)`, dans `features/vat-codes/vat-code-select.ts`,
   testée) : les codes **actifs**, de genre `sale` ou `outside`, de juridiction `CH` (la constante
   `ASSISTANT_JURISDICTION` de `journal-entries/vat-assistant.ts:42` : **la réutiliser ou la déplacer vers
   `features/vat-codes` en la renommant, ne pas en écrire une troisième** — `VatProposalLine.svelte:118` porte `"CH"` en dur), **hors diminution** — un code dont
   `formBox === CHIFFRE_DIMINUTIONS` (constante nommée, 235, qui miroite `kesh-core vat_form.rs:74`, citée à son
   origine ; aucun nom de code en dur). Cette liste est la **seule** que passent à `VatCodeSelect` le champ de
   l'article et la colonne de la ligne ; `jurisdiction`, `accountType = 'Revenue'` et `method` du sélecteur restent posés
   comme ceux de l'écran d'écriture (81-5a). Un code **déjà porté** puis désactivé reste affiché et marqué par la valeur
   gardée du sélecteur (`stored`), jamais offert. *Test : un code d'achat, un code de diminution, un code d'une autre
   juridiction et un code inactif ne figurent dans aucun groupe, « Autres codes… » compris ; mutation : ne pas filtrer →
   rouge.*
2. **AC-2** — **Trois extensions rétrocompatibles** (aucun appelant existant ne change, leurs tests restent verts) :
   (a) `ProvenanceDuCode` gagne `'article'` et `texteDeValeur` le texte « Selon l'article : { $label } »
   (`vat-codes-select-by-article`) à côté de « Selon compte : … » et « Selon compte, équivalent pour la méthode : … »
   existants ; (b) `VatCodeProposal.source` gagne `'article'` ; (c) `proposeVatCode(accountId, date, productId?)` ajoute
   `&productId=` seulement s'il est posé. Tests : `VatCodeSelect.test.ts` et `vat-code-select.test.ts` étendus, les
   cas existants intacts.
3. **AC-3** — **Champ visible** : la colonne *Code* du formulaire de facture, le champ *Code TVA* de l'article et la
   colonne *Code* de la fiche suivent `showVatCodeField` (jamais pour une société non inscrite à la date de la facture
   sans code porté ; toujours si une ligne porte déjà un code) ; l'inscription se lit par `getVatStatus(date)` et
   `registrationOfStatus`, les codes par `CodesALaDate` à la date de la facture — **en instanciant ou en extrayant ce que
   `VatEntry` tient déjà, sans le recopier** (DRY ; l'extraction éventuelle ne change aucun test de l'écran
   d'écriture). Le **pied** (AC-6) et le type de prix (AC-12) ne dépendent pas de ce prédicat. Une société non
   assujettie voit donc le formulaire d'avant, plus le pied.
4. **AC-4** — **Proposition visible, avant l'enregistrement** (C-4b-4). À l'ajout d'une ligne chiffrée depuis un
   article, au choix d'un compte de produit, ou au changement de date de la facture, l'écran appelle
   `GET /vat-codes/proposal?accountId=&date=&productId=` (AC-2) — `accountId` = compte de la ligne, sinon compte par
   défaut de l'article, sinon `defaultRevenueAccountId` des réglages de facturation (déjà lus par le formulaire) ;
   **aucun appel sans compte résolu** (le serveur proposera à l'enregistrement, 85-4a AC-4) — et place le code rendu dans
   la colonne avec sa **provenance** (`article`, `account`, `equivalence`), comme l'écran d'écriture de l'Epic 81. Règles :
   un code **choisi** par l'utilisateur n'est jamais remplacé (changement de date ou de compte compris : seul le libellé
   se recalcule) ; un code **proposé** et non choisi se re-propose quand le compte, l'article ou la date changent ; un
   échec ou une absence de proposition laisse le champ vide, sans message (le serveur re-propose à l'enregistrement et
   le dit : AC-7). **L'écran ne recopie jamais le code de l'article sur la ligne** : le rang « article » est filtré par
   le serveur (actif, valide pour la méthode, 85-4a AC-4, C-4a-9) ; le copier le ferait passer pour un code saisi et la
   validation le refuserait. La ligne garde en mémoire d'écran **`_productId`** (le même champ que l'Epic 70, E2 de
   `70-1b-2`) ; `ligneAEnvoyer` l'envoie sous la clé **`productId`** (transitoire côté serveur), jamais `_productId`
   ni `_pickedPrice` ; une ligne relue d'un brouillon n'a pas d'article (limite écrite au manuel, comme 70-1b-2) et
   garde le code déjà enregistré.
5. **AC-5** — **Ligne chiffrée** : colonne *Code* (`VatCodeSelect`, offre d'AC-1, `idPrefix` unique par ligne) ; le
   **taux** d'une ligne codée est celui du code **à la date de la facture** (`code.atDate.rate`, liste chargée à la date ;
   un code sans catégorie, `rateCategory === null`, vaut 0), affiché **en lecture seule** et envoyé tel quel (le serveur
   le remplace de toute façon, 85-4a AC-5) ; **exception** : si la catégorie du code n'a **aucun taux** à cette date
   (`rateCategory` posée et `atDate.rate` nul), le champ de taux reste **saisissable** comme aujourd'hui et la ligne
   porte l'avertissement `VAT_RATE_MISSING_AT_DATE` à l'enregistrement. Une ligne **sans code** garde le champ de taux
   actuel. `validateClient` (`InvoiceForm.svelte:755`) ne juge plus le taux d'une ligne codée contre la liste des taux
   (le serveur le fait, 85-4a AC-5 et AC-7) mais continue de juger celui d'une ligne sans code ; `LINE_TABLE_COLUMNS`
   passe de 7 à 8 et chaque `colspan` du tableau le lit (comme `tableColCount`, `JournalEntryForm.svelte:455`) ; une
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
   fichier vide ou absent rougit, et les vecteurs `gross` portent l'attendu « refus » vérifié. Pendant la saisie le pied
   suit le miroir ; **à la relecture d'une facture enregistrée il suit `footer`**, jamais le miroir (aucun troisième
   calcul).

### Avertissements, refus

8. **AC-8** — **Avertissements non bloquants** (`warnings` des réponses d'écriture, 85-4a AC-6 ; aucun `GET` ne les
   porte) : `VAT_CODE_COUNTRY_MISMATCH` (nomme la ligne, le cas `domestic_customer` ou
   `foreign_customer_with_vat_number` et le pays du client), `VAT_RATE_FROM_CODE` (taux envoyé, taux appliqué),
   `VAT_RATE_MISSING_AT_DATE`, `VAT_AMOUNT_DEVIATION`, `VAT_DOCUMENT_NOT_CODED` (formulé pour l'utilisateur : « cette
   année n'est pas encore comptée par ce décompte — la facture s'écrit sans code », jamais un numéro d'epic ; raison
   `net_tax_rate`, `flat_rate` ou `received` dans une phrase de chaque). Le texte vient d'**une** table
   `code → clé i18n + gabarit` (`features/invoices/invoice-warnings.ts`), un code inconnu s'affiche par son code et son
   `details` (jamais perdu). **Mécanisme** (C-4b-5, le « mécanisme d'avertissements de l'écran » qu'attend 85-5) :
   `features/invoices/invoice-warnings.svelte.ts` retient les avertissements d'une écriture par identifiant de facture
   (`retenir(id, warnings)`, `prendre(id)`), le formulaire les retient avant `goto('/invoices/{id}')`, la fiche les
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

10. **AC-10** — **Fiche de facture** : colonne *Code* en lecture seule par ligne, libellé par un composant
    **`VatCodeLabel.svelte`** (`features/vat-codes/`, lecture seule, qui rend `libelleOption` d'un code, « — » sans code ;
    **c'est lui** que 85-5 emploie pour la fiche de l'avoir) ; pour une facture **validée**, le **pays** (`supplyCountry`)
    et le **numéro TVA du client** (`customerVatNumber`) figés, s'ils existent, **absents sinon** (jamais « CH » par
    défaut : un pays inconnu est inconnu, 85-4a AC-12) ; le numéro s'affiche par la **même fonction** que le champ du
    contact (AC-11). Sur une facture non assujettie à la date, la colonne *Code* n'apparaît que si une ligne porte un code.
11. **AC-11** — **Contact** (client ou fournisseur : le même formulaire) : champ **Numéro TVA** à côté de l'IDE, aide
    « numéro d'un autre pays, ou numéro TVA suisse complet » ; envoyé en **remplacement complet** (`vatNumber` toujours
    présent dans `UpdateContactRequest`, **non optionnel pour le compilateur**, comme l'est déjà `ideNumber` : l'omettre
    effacerait le numéro, 85-4a AC-11) ; la forme stockée `CHE…` est affichée avec séparateurs et suffixe par une fonction
    **unique** `formatVatNumber` (réutilisant `formatIdeNumber`, `features/contacts/contact-helpers.ts` ; un numéro
    étranger s'affiche tel quel) ; refus `CONTACT_VAT_NUMBER_INVALID` sous le champ.
12. **AC-12** — **Type de prix** (C-4b-3, registre C-0-7). Une constante unique `TYPES_DE_PRIX_SERVIS`
    (`features/products/price-type.ts`) vaut `['net']` ; **celle que la story 8.3 de l'Epic 88 retournera**
    (`['net', 'gross']`) ; `net` s'écrit *HT* et `gross` *TTC* (clés `products-price-type-net` et `products-price-type-gross` ; la seconde s'ajoute avec 8.3, non avant). **Tant que la constante
    ne compte qu'un type, aucun sélecteur n'est rendu** : la fiche et le formulaire de l'article montrent une ligne de
    texte « Prix saisis hors taxe (HT) » et envoient `priceType: 'net'` ; le sélecteur, le jour où la constante en compte
    deux, est un `<select>` de ses éléments. L'article porte aussi son **Code TVA** (`VatCodeSelect`, offre d'AC-1) :
    `vatCodeId` est **toujours présent** dans `CreateProductRequest` et `UpdateProductRequest` (`number | null`, non
    optionnel : le `PUT` remplace tout, 85-4a AC-1, sur le modèle de `defaultRevenueAccountId`, 16-2a D5) ; la liste des
    articles montre le code (libellé, « — » sans code). Quand un code est posé sur l'article, le champ *Taux* de l'article
    passe en lecture (le serveur le recalcule, 85-4a AC-1) avec la phrase qui le dit. Un article neuf reçoit le type par
    défaut des réglages. **Réglages de facturation** : *Type de prix des articles neufs* suit la même règle (texte seul
    tant qu'un type) ; `defaultProductPriceType` est lu et, **absent du corps, préservé** : l'écran ne l'envoie pas tant
    que le sélecteur n'existe pas.

### i18n, manuel, captures, tests

13. **AC-13** — i18n quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}/messages.ftl`) : libellés, sources de
    proposition, avertissements, refus, aides, pied ; préfixes imposés par `lint-i18n-ownership` (`vat-codes-…` dans
    `features/vat-codes`, `invoices-…` dans `features/invoices`, `product-…`/`products-…` et `contact-…` selon leur
    dossier ; une clé qui sert deux dossiers va dans un espace global, jamais en `KNOWN_VIOLATIONS`) ; `sitesTotal` de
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
    table des avertissements ; `formatVatNumber` ; `showVatCodeField` appliqué (société non inscrite : pas de colonne).
    **E2E Playwright** `invoice-vat-codes.spec.ts`, sur le **montage de `journal-entry-vat-codes.spec.ts`** (préréglage
    `with-company`, jeu suisse `POST /vat-codes/swiss-set`, comptes de rôle et inscription par l'API, helpers
    `tests/e2e/helpers/vat-form-fixtures.ts` — `creerCompte`, `compteDeRole`, `codesDeRecette` — et `vat-settings.ts`) :
    (1) article codé → facture à deux codes (taux normal et exportation) → provenance « Selon l'article » → pied par taux →
    enregistrement → fiche → validation → écriture codée ; (2) **ligne sans proposition possible** (article sans code,
    compte de produit sans défaut) en année effective → la validation est refusée, le dialogue nomme la ligne, « Modifier
    la facture » ouvre l'édition ; (3) contact avec numéro TVA étranger et ligne imposable → avertissement de pays après
    l'enregistrement, présent sur la fiche ; (4) société non inscrite → ni colonne ni code, pied présent. **Mutations** :
    retirer `vatCodeId` de la requête → E2E (1) rouge ; calculer le pied hors du miroir → test des vecteurs rouge ; copier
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
de splitting préventif, sévérité égale ou supérieure), la coupure se fait là et se déclare au Project Lead.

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
- **C-4b-5** — Les avertissements d'une écriture se **retiennent** par identifiant de facture dans un petit module, le
  temps du passage du formulaire à la fiche et de la validation, plutôt que d'ajouter un état de navigation (`goto`
  state, à typer dans `app.d.ts`) ou de les rendre par un `GET` (non voulu par 85-4a AC-6). Limite écrite : un
  rechargement les efface.
- **C-4b-6** — Un **composant de pied** commun au formulaire et à la fiche, qui **remplace** le pied existant de la
  fiche : deux pieds côte à côte (« Sous-total HT » et « Net ») seraient deux présentations du même calcul.
- **C-4b-7** — Le champ de code suit `showVatCodeField` (une société non inscrite ne le voit pas) : une colonne de codes
  sur chaque facture d'une société non assujettie serait du bruit, et l'Epic 81 a déjà tranché (C-5-27).
- **C-4b-8** — Le refus `VAT_CODE_REQUIRED` n'offre **pas** de bouton « appliquer les codes proposés » sur la fiche : elle
  est en lecture seule, le geste serait une écriture de brouillon cachée dans un dialogue de validation ; l'édition
  re-propose déjà les champs vides à l'enregistrement. Alternative : un bouton qui rejoue un `PUT` avec les codes
  proposés (version à gérer, lignes à renvoyer entières).
- **C-4b-9** — Une seule fonction `codesDeVente` filtre les codes offerts à l'article **et** à la ligne (le serveur
  applique le même contrôle aux deux, 85-4a AC-1), plutôt qu'un paramètre de plus sur `VatCodeSelect` que quatre autres
  écrans n'emploieraient pas.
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
