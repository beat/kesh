# Story 88-3b : Prix TVA comprise — les écrans

Status: ready-for-dev

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.3, côté écran ; plan
des factures, points 12 à 14). Serveur : 88-3a1 (calcul pur) et 88-3a2 (validation, API, réglage). Aucune migration (la colonne d'affichage `price_display` est posée par
l'Epic 85, 85-2 AC-1, registre C-0-12 ; 88-3a2 la lit et l'écrit, AC-8). Story d'**écran et de présentation** : le choix HT/TTC sur l'article, la ligne de facture et les
réglages ; le pied de la facture et de l'avoir ; l'affichage HT ou TTC à l'écran et sur le PDF.

## Story

En tant que **comptable qui facture à prix TVA comprise**,
je veux **choisir sur l'article et sur chaque ligne si le prix est HT ou TTC, voir au pied le net, la TVA par taux, le
brut et le total arrondi pendant la saisie, et régler si mes factures montrent les prix HT ou TTC**,
afin que **le montant que je lis à l'écran soit, au centime, celui du PDF, de la QR-facture et de l'écriture, et que
mes clients particuliers lisent des prix TVA comprise**.

## Contexte

- Décision du 2026-12-06 (plan, points 12 à 14) : type HT ou TTC par article ; réglages de la société : **type par
  défaut des articles neufs** et **affichage (HT ou TTC) à l'écran et sur les factures**, indépendants du stockage ; la
  ligne garde le prix saisi ; le pied montre toujours net, TVA par taux, brut (`droit-tva.md` § 1.2 : les mentions de
  l'art. 26 LTVA, que le destinataire peut exiger).
- Registre du reste : C-0-4 et **C-0-9** (type d'une ligne libre selon la convention de l'année : **appliqué par
  l'écran seul** ; l'API garde `net` sans `priceType`, 88-3a2 C-3a-3), C-0-5 (arrondi de la pièce), **C-0-12** (colonne
  d'affichage `price_display` posée par l'Epic 85, aucune migration dans ce reste ; remplace C-0-8), **C-0-10** (taux écrits « 8,1 % » en français), **C-0-11** (règle d'interface du
  2026-12-10 : formulaire de quatre champs ou plus dans un panneau de la page ; s'applique à la fiche d'article et aux
  réglages).
- **Livré par l'Epic 85** (fiches `drafted` de `epic/tva-5-documents`, à recontrôler à l'étape 0) :
  - 85-4b AC-12 : constante unique **`TYPES_DE_PRIX_SERVIS`** (`features/products/price-type.ts`), qui vaut `['net']`
    — « celle que la story 8.3 retournera » ; tant qu'elle ne compte qu'un type, **aucun sélecteur** n'est rendu (ligne
    de texte « Prix saisis hors taxe (HT) », `priceType: 'net'` envoyé) ; le jour où elle en compte deux, le sélecteur
    est un `<select>` de ses éléments ; clés `products-price-type-net` et `products-price-type-gross` (« la seconde
    s'ajoute avec 8.3, non avant ») ; C-4b-3 : le choix *TTC* n'est ni rendu ni grisé ; une phrase du manuel dit que
    les prix TTC viendront. Le réglage *Type de prix des articles neufs* suit la même règle, et
    `defaultProductPriceType`, absent du corps, est préservé (l'écran ne l'envoie pas tant que le sélecteur n'existe
    pas).
  - 85-4b AC-6 et AC-7 : pied *Net*, *TVA x,x %* par taux **strictement positif**, *Brut*, *Arrondi*, *Total à payer*,
    composant unique `features/invoices/DocumentFooter.svelte`, au formulaire et à la fiche ; calculé pendant la saisie
    par le **miroir frontal** `features/invoices/document-footer.ts` (pur, `big.js`), tenu par la table de vecteurs
    commune `crates/kesh-core/tests/fixtures/pied-vecteurs.json` ; **branche `gross` non servie** (une ligne `gross`
    rend le refus déclaré, vérifié par un cas Vitest propre) ; les répartitions `par_code` ne sont pas calculées à
    l'écran ; à la relecture d'une facture enregistrée, le pied suit `footer` (`GET /invoices/{id}`), jamais le
    miroir.
  - 85-4b AC-19 : le formulaire de l'**article** (et celui du contact) s'ouvre dans un **panneau de la page** (`product-form-panel`),
    qui **garde son `<form>`**, son bouton `type="submit"` et ses gardes d'Entrée (36-1) ; l'archivage et le conflit de
    version restent des dialogues. 85-4b AC-18 : `formatVatRate(d, locale)`, « 8,1 % » en français (U+00A0), « 8.1% » dans
    les trois autres langues, un seul formateur de l'écran.
  - 85-4b AC-5 et AC-17 : `ligneAEnvoyer` envoie `priceType` et `productId` (ligne ajoutée depuis un article),
    `ligneDepuisReponse` relit `priceType` ; 85-4b AC-3 : le statut TVA à la date de la facture est lu par
    `getVatStatus(date)` (`vat-settings.api.ts:34`), dont la réponse porte `setting.pricesIncludeVat`
    (`vat-settings.types.ts:58-63`, `:35`).
  - 85-5 AC-2 et AC-11 : les lignes d'avoir recopient `price_type` et l'API les rend (`priceType`, lecture seule) ; la
    fiche de l'avoir reçoit une colonne *Code TVA* ; le dialogue de création de l'avoir reste une confirmation sans
    champ (C-5-11) ; les taux de l'écran passent par **le formateur de taux unique de l'écran** (`formatVatRate`,
    `features/products/product-helpers.ts:43`, qui rend aujourd'hui `8.10%`), que 85-4b adapte au « 8,1 % » et déplace vers `features/vat-codes/vat-code-select.ts` (85-4b AC-18).
  - 85-3 AC-10 : `footer` sur `GET /invoices/{id}` **et** `GET /credit-notes/{id}`.
  - 85-6 (AC-2, C-6-12) : **pour le français seul**, la fonction `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a C-4a-23), atteignable depuis `kesh-qrbill` (« 8,1 % ») ; les autres langues gardent `format_ch` (pied « 8.1% », colonne « 8.10% »).
  - 85-6 : le PDF de la facture, du rappel et de l'avoir imprime le pied (net, TVA x,x % par taux avec sa base, brut,
    arrondi) et les mentions ; `InvoicePdfData` porte le `Pied`, construit par un constructeur unique ; la réserve de
    hauteur (`plancher_des_lignes`) et le contrôle de capacité de la validation (`controler_la_capacite_du_pdf`, avant
    l'attribution du numéro) lisent **les mêmes listes** que le dessin (`lignes_du_pied`, `lignes_de_mentions`, AC-4) ;
    aucune facture validée ne devient inimprimable (AC-5, `format_du_pied`, C-6-4) ; la facture et le rappel se rendent
    dans la langue du client, l'avoir dans celle de l'installation (C-6-7).
  - **Donc, ce que 88-3b ne refait pas** : le pied, son miroir (sauf sa branche `gross`), l'impression du pied, le
    formateur de taux. Elle **ouvre** le choix TTC partout où 85-4b l'a caché, ajoute le type par ligne, la branche
    `gross` au miroir, le réglage d'affichage et la présentation HT/TTC des lignes.
- **Livré par 88-3a1 et 88-3a2** : `priceType = "gross"` accepté (article, ligne, réglage du type par défaut) et
  `PRICE_TYPE_NOT_SERVED` retiré (88-3a2 AC-9) ; `footer` servi pour les lignes `gross` (factures et avoirs) ; `priceDisplay` aux
  réglages de facturation (`GET` ouvert à tous les rôles, `PUT` Administrateur, **facultatif au `PUT`** : absent, la
  valeur est préservée ; hors liste : `400 VALIDATION_ERROR`, 88-3a2 AC-8) ; vecteurs `gross` dans
  `pied-vecteurs.json` ; la répartition au plus fort reste (88-3a1 AC-5), que l'écran ne calcule pas.
- **Code de la branche aujourd'hui** (lignes lues, avant l'Epic 85) :
  - `frontend/src/lib/components/invoices/InvoiceForm.svelte` (1498 lignes) : ligne neuve l. 142-143 (`unitPrice:
    '0.00'`, `vatRate: DEFAULT_VAT`) ; `addFreeLine` l. 534-541 ; ligne de commentaire l. 560-564 ; ligne depuis
    l'article `onProductSelect` l. 570-577 (`unitPriceFieldValue(p.unitPrice)`, `vatRate: p.vatRate`) ; total HT
    calculé l. 648-655 (`computeInvoiceTotal`) ; envoi l. 870, 879 (`ligneAEnvoyer`) ; en-têtes des colonnes en dur
    l. 1201-1204 (« Prix unitaire », « TVA % ») ; options de taux `{v}%` ; pied l. 1378-1388 (« Story 90-1 (#1874) : le
    pied montre le hors taxe ; il le dit », clé `invoice-form-total-ht`) ; boutons *Ligne libre* et *Depuis catalogue*
    l. 1393-1400 ; `ProductPicker` l. 1457-1460 ; `getInvoiceSettings` déjà lu (l. 496, 824).
  - `frontend/src/lib/components/invoices/ProductPicker.svelte:113` (`{formatInvoiceTotal(p.unitPrice)} CHF · TVA
    {p.vatRate}%` : taux écrit sans le formateur unique).
  - `frontend/src/routes/(app)/products/+page.svelte` (970 lignes) : **avant 85-4b AC-19**, formulaire de création et de
    modification dans un dialogue (`Dialog.Root bind:open={formOpen}`, l. 754-922 : nom, description, prix unitaire, taux, compte de
    produit — et, après 85-4b, code TVA et type de prix) ; prix l. 322-325, 492-501 ; taux l. 333-374 ; liste
    l. 697-700 (`formatVatRate`) ; E2E qui lisent ce dialogue par son rôle : `products-vat-disabled.spec.ts:79-104`,
    `products.spec.ts`.
  - `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (2320 lignes) : `COLONNES_LIGNES = 6` (l. 177, 7 après
    85-4b) ; en-tête « Prix unitaire » en dur l. 1616 ; `getInvoiceSettings` lu l. 470 ; dialogue de création d'un avoir
    l. 2281-2310 (confirmation sans champ, « Un avoir total sera créé… »), geste `confirmCreateCreditNote` l. 145-172
    (`createCreditNote({ invoiceId, date })`) : l'avoir **n'a pas de formulaire de lignes** — ses lignes et leur type
    viennent de la facture (85-5).
  - `frontend/src/routes/(app)/credit-notes/[id]/+page.svelte` (233 lignes) : colonne *Total HT* l. 179, totaux
    l. 219-226 (`credit-notes-col-total`, `credit-notes-col-total-ttc`) ; **aucun** `getInvoiceSettings` (commentaire
    l. 55).
  - `frontend/src/routes/(app)/settings/invoicing/+page.svelte` (918 lignes) : page entière, formulaire en sections
    (l. 463) ; `isAdmin` l. 249 ; **un rôle autre qu'Administrateur ne voit que l'avis « Accès réservé aux
    administrateurs »** (l. 454-457), aucun champ en lecture.
  - Convention de l'année côté frontal : `vat-settings.types.ts:35, 92` (`pricesIncludeVat`) ;
    `GET /api/v1/vat-settings` et `/status` (`crates/kesh-api/src/lib.rs:1465-1469`, tous rôles, l. 375-378).
  - PDF : `crates/kesh-qrbill/src/types.rs:208-218` (`InvoiceLinePdf { kind, description, quantity, unit_price,
    vat_rate, line_total }`) ; `crates/kesh-qrbill/src/pdf.rs` : colonnes l. 684-688 (`col_unit = left + 110`,
    `col_vat = left + 140`, `col_tot = left + 160` : **30 mm** pour l'en-tête du prix unitaire), en-têtes l. 691-719
    (`invoice-pdf-unit-price`, `invoice-pdf-line-total`), lignes l. 784-798 (taux `format!("{}%", format_ch(rate, 2))`,
    l. 791, soit « 8.10% »), récapitulatif l. 2176-2181 (« TVA 8.1% »), `largeur_valeur` l. 1366 (largeur d'un texte) ;
    clés `crates/kesh-i18n/locales/fr-CH/messages.ftl:912-914` ; `QrBillI18n::get` refuse une clé inconnue en
    `debug_assert` (`types.rs:237-274`). `crates/kesh-api/src/routes/invoice_pdf_service.rs` : `lignes_pdf` (l. 103,
    une construction pour le rendu et pour la validation), `controler_la_capacite_du_pdf` (l. 138), `render_document`
    (l. 288, facture et **rappel**) ; la facture passe par `issued_invoice_pdf::get_or_freeze`, qui la **fige au premier
    rendu** (l. 281-285) ; le rappel et l'avoir se rendent à chaque demande (`credit_notes::get_credit_note_pdf`).
  - i18n : `frontend/src/lib/shared/i18n-keys.test.ts:1666` (`sitesTotal: 5173` au 2026-12-10 — se recompte après
    les Epics 85 et 88-3a1 et 88-3a2, ne se fusionne pas).
  - Manuel : `docs/manual/fr/chapitres/utilisateur/facturation.tex` (§ *Le prix et le taux de TVA d'une ligne*,
    l. 153, `sec:prix-taux-ligne` ; § *Le total arrondi à 5 centimes*, l. 271 ; § *Ce que le PDF imprime*, l. 536 ;
    § *L'avoir*, l. 1057) ; `carnet-d-adresses.tex:80` (§ *Catalogue produits*).
  - E2E voisins : `frontend/tests/e2e/invoice-rounding-5-centimes.spec.ts`, `credit-notes.spec.ts`,
    `invoice-validation-pdf.spec.ts`, `products.spec.ts`, `products-vat-disabled.spec.ts`.

## Acceptance Criteria

### Article

1. **AC-1 — Type de prix servi.** La constante `TYPES_DE_PRIX_SERVIS` de 85-4b (`features/products/price-type.ts`) devient
   `['net', 'gross']` (« celle que la story 8.3 retournera », 85-4b AC-12) : **la branche « un seul type »** (la ligne de
   texte « Prix saisis hors taxe (HT) » et son `priceType: 'net'` en dur) **est retirée** ; le champ *Type de prix* de
   l'article, le réglage *Type de prix des articles neufs* (AC-8) et le contrôle de la ligne (AC-3) sont des `<select>` **de
   ses éléments** (une seule liste, un seul libellé par type), libellés « Prix HT » / « Prix TTC (TVA comprise) » (clés
   `products-price-type-net`, `products-price-type-gross`, la seconde ajoutée ici). Contrôle de retrait, à l'étape 0 **après
   avoir relevé le nom réel posé par 85-4b** (un grep d'un nom qui n'existe pas est vert à vide) :
   `grep -rn "Prix saisis hors taxe" frontend/src frontend/tests crates/kesh-i18n/locales` à zéro **et** le même grep de **la clé** qui porte cette ligne de texte (nécessairement une clé de catalogue, présente dans les quatre `.ftl` et en repli Svelte ; 85-4b AC-12 ne la nomme pas : son nom est relevé à l'étape 0, ligne lue citée) à zéro — le texte français seul ne voit pas les trois autres traductions — et `grep -rn "TYPES_DE_PRIX_SERVIS" frontend/src` rend la définition à deux valeurs et ses emplois (article, réglage, ligne), relus un à un ; le test Vitest de 85-4b qui fixait la constante à `['net']` est réécrit (le sélecteur offre les deux types),
   jamais supprimé. Le libellé du champ *Prix unitaire* suit le type (« Prix unitaire HT » / « TTC »). Un article neuf reçoit
   le type par défaut des réglages (`defaultProductPriceType`, lu par `getInvoiceSettings` ; lecture en échec : HT).
   **Changer le type d'un article existant ne convertit pas son prix** : un avis sous le champ le dit dès que le type diffère
   de celui enregistré (« Le prix saisi sera lu TVA comprise : vérifiez-le » / « … hors taxe … »), sans bloquer (C-3b-8) ; les
   factures existantes ne changent pas (la ligne garde son prix et son type). La liste des articles montre le type à côté du
   prix (« 108.10 TTC »), et le `ProductPicker` aussi (l. 113), le taux y passant par le formateur unique (« TVA 8,1 % »,
   AC-14).
2. **AC-2 — Le formulaire de l'article, dans le panneau de 85-4b** (C-0-11). Le déplacement du formulaire de l'article
   dans un **panneau de la page** est fait par **85-4b AC-19** (même `<form>`, `type="submit"`, gardes d'Entrée et
   `data-testid` `product-form-*`, plus `product-form-panel` ; archivage et conflit de version restent des dialogues ; focus,
   `Échap`, défilement) : 88-3b **ne le refait pas** et ne reprend pas le patron de `SupplierCreatePanel.svelte` (panneau
   sans `<form>`, dans un autre formulaire). Elle **y ajoute** le champ *Type de prix* (AC-1), son avis de changement de
   type, **dans le panneau** ; la colonne du type dans la liste reste hors du panneau. Étape 0 : relever que le panneau existe (`grep -n
   "product-form-panel" frontend/src`) ; **absent** (85-4b non fusionnée sous cette forme) : écart écrit au rapport, la
   story ne livre pas le déplacement à sa place (le second arrivé reporte les champs de l'autre dans le panneau, 85-4b AC-14).
   Les E2E des articles (`products-vat-disabled.spec.ts`, `products.spec.ts`) sont ceux que 85-4b a réécrits sur le
   panneau ; 88-3b les complète du type de prix, sans en supprimer aucun.

### Formulaire de facture

3. **AC-3 — Type par ligne.** Chaque ligne chiffrée porte un contrôle **HT / TTC** (un `<select>` de `TYPES_DE_PRIX_SERVIS`, AC-1 ; colonne compacte à côté du prix,
   accessible au clavier, `aria-label` « Type de prix de la ligne N » ; `LINE_TABLE_COLUMNS` (85-4b, dérivé de la visibilité des colonnes) compte la colonne
   de plus et chaque `colspan` le lit). Une ligne créée depuis un article reçoit le type de l'article
   (`onProductSelect`, l. 570-577 ; `productId` envoyé, 85-4b) ; une ligne libre (l. 534-541) reçoit **TTC si la
   convention de l'année de la date de la facture est « prix TVA comprise »** (`setting.pricesIncludeVat` du statut à la
   date déjà lu par `getVatStatus(date)`, 85-4b — aucune seconde requête), **HT sinon, si l'année n'a pas de réglage
   (`reason: year_not_set`), si la société n'est pas inscrite, si le statut ne se charge pas ou n'est pas encore
   chargé** (C-3b-2) ; la ligne reste modifiable tant que la pièce est en brouillon. Changer la date de la facture ne
   change pas le type d'une ligne existante. Basculer le type d'une ligne ne convertit pas son prix (le pied change, la
   conversion d'AC-5 se lit sous le champ). Le type est envoyé (`priceType`, `ligneAEnvoyer`) et relu
   (`ligneDepuisReponse`). Une ligne de commentaire ou de titre n'a pas de type.
4. **AC-4 — Pied pendant la saisie.** Le miroir frontal du pied (`document-footer.ts`, 85-4b) reçoit la **branche
   `gross`** de 88-3a1 (mêmes sous-groupes par taux — `net` et `gross` arrondis chacun au centime, puis sommés —, même
   règle de la pièce, même arrondi aux 5 centimes ; les répartitions `par_code` restent non calculées à l'écran), tenue
   égale au Rust par les **vecteurs `gross`** de `pied-vecteurs.json` (lus par le test Vitest existant de 85-4b, aucun
   second fichier) ; le cas Vitest de 85-4b qui fixait le refus d'une ligne `gross` est **réécrit** en cas de la branche
   servie. `DocumentFooter.svelte` affiche *Net*, *TVA 8,1 %* (net du taux et TVA) par taux positif, *Brut*, *Arrondi*
   si non nul, *Total à payer* ; à la relecture d'une facture enregistrée, les montants sont ceux du `footer` du
   serveur. Jamais un troisième calcul indépendant.
5. **AC-5 — Affichage HT ou TTC des lignes.** Selon `priceDisplay` (réglages de la société, lu par
   `getInvoiceSettings` ; lecture en échec : `net`) : `net` → prix unitaire et total de ligne montrés **HT** ; `gross`
   → montrés **TTC** ; les en-têtes des colonnes le disent (« Prix unitaire HT » / « TTC », « Total HT » / « TTC »). Une
   ligne dont le type diffère de l'affichage garde, dans son champ de saisie, le prix tel qu'il est saisi ; la valeur
   convertie s'affiche **sous le champ**, en petit, avec son type (« soit 100.00 HT »), et le total de la ligne est
   montré converti. La conversion est celle de la fonction pure d'AC-10, au centime. Le pied ne change pas avec
   l'affichage.

### Fiche de facture et avoir

6. **AC-6 — Fiche de facture.** Une colonne *Saisi* (« HT » / « TTC ») donne le type de chaque ligne
   (`COLONNES_LIGNES` de 85-4b compte la colonne de plus ; le `colspan` des lignes de texte le lit) ; prix et total sont montrés selon
   l'affichage (AC-5), en-têtes compris ; la note d'AC-10 s'affiche sous le tableau quand une ligne est convertie ; le
   pied est celui de 85-4b (`footer`).
7. **AC-7 — Avoir.** La fiche de l'avoir (`credit-notes/[id]/+page.svelte`) lit désormais les réglages de facturation
   (`getInvoiceSettings`, pour `priceDisplay` ; échec : `net`) et montre le type de chaque ligne (`priceType` rendu par
   l'API, 85-5), ses montants selon l'affichage, et le pied (`DocumentFooter` sur le `footer` de l'avoir, 85-3) — en
   remplaçant les seuls *Total HT* et *Total TTC* (l. 219-226) par *Net*, *TVA par taux*, *Brut*, *Arrondi*, *Total* ;
   les clés retirées (`credit-notes-col-total`, `credit-notes-col-total-ttc`, et `credit-notes-col-line-total` si
   l'en-tête change) se traitent ici, sans clé orpheline, tests Vitest et E2E qui les lisent réécrits. Le dialogue de
   création d'un avoir (`invoices/[id]/+page.svelte:2281-2310`) reste une confirmation sans champ (85-5 C-5-11) ; il
   gagne une phrase qui donne le total de l'avoir (`footer.total` de la facture : l'avoir est total).

### Réglages de la société

8. **AC-8 — Réglages de facturation.** La page des réglages de facturation (page entière, formulaire en sections :
   conforme à C-0-11) porte :
   - *Type de prix des articles neufs* (85-4b AC-12) : **HT et TTC** offerts (un `<select>` de `TYPES_DE_PRIX_SERVIS`, AC-1) ; la page **envoie désormais**
     `defaultProductPriceType` ;
   - **Affichage des prix** (neuf) : « HT » / « TTC », aide : « Choisit comment l'écran et le PDF montrent les prix des
     lignes. Ne change aucun montant : le pied montre toujours le net, la TVA par taux et le brut. Un PDF de facture
     déjà émis ne change pas. » ; écrit par `priceDisplay` (88-3a2 AC-8), toujours envoyé par cette page. Un refus du
     serveur (`400`) s'affiche sous le champ, la saisie gardée ; le conflit de version suit le patron existant de la
     page (relecture l. 425-426).
   - Accès : **inchangé** — un rôle autre qu'Administrateur voit l'avis « Accès réservé aux administrateurs »
     (l. 454-457), comme aujourd'hui ; il lit néanmoins l'effet du réglage partout où il saisit ou lit une facture
     (AC-5 à AC-7 : `GET` ouvert à tous les rôles).

### PDF

9. **AC-9 — PDF selon l'affichage.** Le PDF de la facture, du **rappel** (`render_document`, même construction) et de
   l'avoir (85-6) imprime les colonnes *Prix unitaire* et *Total* **HT ou TTC selon `priceDisplay`**, avec l'en-tête qui
   le dit ; le pied (net, TVA par taux, brut, arrondi, total) est celui de 85-6, inchangé. L'affichage est un champ de
   **`InvoicePdfData`** (un par document, non par ligne : `affichage_des_prix`), posé par le constructeur unique de
   85-6 (`net` pour le spécimen d'e-mail, les exemples et les tests qui ne le donnent pas) ; les valeurs des lignes
   arrivent **déjà converties** par le service (AC-10) ; `kesh-qrbill` ne calcule rien. Le montant de la QR est
   `footer.total` (inchangé).
   - **En-têtes** : clés neuves dans les quatre locales, déclarées à `QrBillI18n` (sans quoi `get` échoue en
     `debug_assert`) ; chaque libellé tient dans sa colonne (30 mm pour le prix unitaire), mesuré par `largeur_valeur`
     dans un test qui parcourt les quatre locales et les deux affichages ; un libellé trop long s'abrège dans le
     catalogue (« Prix unit. TTC »), jamais il ne déborde sur la colonne voisine.
   - **Moment du rendu** : la facture est figée au **premier rendu** (`get_or_freeze`) — changer le réglage ne
     réécrit aucun PDF figé (test : empreinte inchangée après changement du réglage) ; le rappel et l'avoir, rendus à
     chaque demande, suivent le réglage **du moment de leur rendu** (C-3b-6).
   - **Capacité** : la note de conversion (AC-10) est une ligne imprimée. Le contrôle de la validation
     (`controler_la_capacite_du_pdf`) la **réserve toujours**, quel que soit l'affichage du moment (le réglage peut
     changer entre la validation et le premier rendu) : elle entre dans la liste que lisent la réserve et le dessin
     (motif `lignes_du_pied` de 85-6). Au rendu, une fonction pure décide d'imprimer la note si elle tient ; pour une
     pièce validée avant cette story qui n'a plus la place, la note est **omise**, jamais le rendu refusé (« aucune
     facture validée ne devient inimprimable », 85-6 C-6-4). Tests aux limites : place exacte avec note réservée =
     acceptée, une ligne de plus = refusée à la validation ; pièce ancienne pleine rendue en affichage converti sans
     note ; l'en-tête allongé ne change pas l'ordonnée de la première ligne.
10. **AC-10 — Une seule conversion d'affichage.** Fonction pure `kesh-core` (module du pied de 85-3) :
    `ligne_affichee(prix_unitaire, quantite, montant, taux, type, affichage) -> (prix_unitaire_affiche, total_affiche)`
    — type = affichage : valeurs telles quelles (montant arrondi au centime pour l'affichage) ; `net` → TTC :
    `total = arrondi_centime(montant + line_vat_amount(montant, taux))`, prix unitaire × (100 + taux) / 100 arrondi au
    centime ; `gross` → HT : `total = arrondi_centime(montant − vat_from_gross(montant, taux))`, prix unitaire × 100 /
    (100 + taux) arrondi au centime ; taux nul (code sans taux, Q-0-2) : valeurs telles quelles. Arrondi
    `MidpointAwayFromZero`, comme le pied. **Vecteurs** : au moins dix cas (deux sens, taux nul, quantité
    fractionnaire, montant à quatre décimales, demi-centime), lus **par un test Rust de `ligne_affichee` et par le
    test Vitest du miroir frontal** ; ils s'ajoutent à `pied-vecteurs.json` **sans changer le format que lisent les
    tests de 85-3 et de 85-4b** (une clé neuve d'un objet racine, ou, si le fichier est un tableau de vecteurs du pied,
    un fichier voisin `affichage-vecteurs.json` — à décider à l'étape 0 sur le format réel, écrit au Change Log). ⚠️ La
    somme des totaux affichés peut différer du pied d'un centime par taux (arrondi par ligne contre arrondi par taux) :
    **le pied fait foi** ; une note sous le tableau le dit quand au moins une ligne est convertie (« Montants des lignes
    convertis pour l'affichage ; le total fait foi »), à l'écran et sur le PDF.

### i18n, taux, manuel, captures, E2E

11. **AC-11 — i18n.** Clés neuves dans les quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
    et fallbacks Svelte, préfixes de `lint-i18n-ownership`) : libellés HT/TTC de l'article (dont
    `products-price-type-gross`), de la ligne, de la colonne *Saisi* et des réglages, avis du changement de type,
    en-têtes de l'écran et du PDF, aide de l'affichage, note de conversion ; **retrait** de tout ce que 85-4b a posé pour
    `PRICE_TYPE_NOT_SERVED` (85-4b AC-9 affiche le message du serveur : le contrôle est un grep à zéro du code dans
    `frontend/src` et les quatre `.ftl`, hors historique) ; `sitesTotal` de `i18n-keys.test.ts` **recompté depuis la
    source** après la fusion de l'Epic 85 et de 88-3a1 et 88-3a2 (valeur et ventilation écrites au Change Log) ; `npm run
    lint-i18n-ownership` vert. Les libellés du PDF suivent la langue du document (85-6 : client pour la facture et le
    rappel, installation pour l'avoir).
12. **AC-12 — Manuel FR** (`.tex` seul, aucun PDF commité) :
    - `facturation.tex` : sous-section neuve « Prix HT ou TTC d'une ligne » après `sec:prix-taux-ligne`, **étiquette
      `\label{sec:prix-ht-ttc-ligne}`** (que 88-4 recense et cite)
      (`\keshconcept` : qui supporte un changement de taux selon le type ; `\keshmiseenoeuvre` ; `\keshregles` : type
      repris de l'article, ligne libre selon la convention de l'année (à l'écran seulement ; l'API garde HT sans type),
      basculer le type ne convertit pas le prix, TVA ajoutée ou extraite, arrondi de la pièce, code sans taux, taux
      mixte ; environnement `keshrefus` s'il y en a) ; § *Ce que le PDF imprime* (l. 536) : l'affichage, la note de
      conversion et son omission sur une pièce ancienne pleine ; § *Le total arrondi à 5 centimes* (l. 271) : le brut
      arrondi lignes TTC comprises ; § *L'avoir* (l. 1057) : le type repris ;
    - `carnet-d-adresses.tex` § *Catalogue produits* (l. 80) : le champ *Type de prix*, l'avis au changement de type,
      le panneau (déjà décrit par 85-4b) ;
    - les réglages de facturation, décrits dans `facturation.tex` près de *Le montant minimum d'une facture* (l. 298 ; il
      n'existe pas de chapitre d'administration de la facturation, 85-4b AC-15) : les deux réglages, Administrateur seul ;
    - retrait de la phrase de 85-4b « les prix TTC viendront » (C-4b-3) ;
    - taux écrits « 8,1 % » ; chaque phrase vérifiée au code, ligne citée au Change Log ; captures référencées
      (`\keshscreenshot`).
13. **AC-13 — Captures** (thème clair, base de démonstration jetable), hors dépôt sous
    `kesh-gate-logs/epic-tva/epic-88-reste/e883b/`, référencées dans le Dev Agent Record et le prompt de revue :
    article TTC (panneau et liste, avis de changement de type) ; facture en saisie à lignes mixtes, pied par taux ;
    même facture avec l'affichage TTC (valeurs converties et note) ; fiche d'une facture validée ; fiche de l'avoir ;
    réglages de facturation (Administrateur ; avis d'accès pour un Comptable) ; PDF en affichage HT et en affichage
    TTC. Les captures du manuel (`docs/manual/fr/screenshots/`) en sont tirées.
14. **AC-14 — Taux écrits « 8,1 % »** (C-0-10). Tout taux que cette story affiche ou imprime passe par **un seul
    formateur par couche** : à l'écran, le formateur unique adapté par 85-4b (`formatVatRate` ou son successeur :
    français « 8,1 % », virgule, espace insécable avant `%` ; autres langues : forme existante) — `ProductPicker:113`,
    liste des articles, colonne et options de taux du formulaire, pied ; au PDF, **pour le français seul**, la fonction `kesh_core::accounting::vat_lines::format_vat_rate` de 85-6 (C-6-12 ; 85-4a C-4a-23), atteignable depuis `kesh-qrbill` (étape 0 : relever qu'elle existe ; absente, elle est posée ici, jamais en double),
    employée par la colonne des lignes (`pdf.rs:791`) et par le pied (`pdf.rs:2176-2181` ou son remplaçant de 85-6) ; les
    autres langues gardent `format_ch` à ces deux endroits (la fonction unique écrirait `8%` et `0%`) ; espace insécable
    U+00A0 (présent dans l'encodage de la police intégrée). Test : « 8,1 % » en français ; dans les trois autres langues,
    la forme d'aujourd'hui au PDF (« 8.1% » au pied, « 8.10% » en colonne) et celle de 85-4b AC-18 à l'écran (« 8.1% »),
    pour 8.10, 2.60, 3.80 et 0.
15. **AC-15 — Tests.**
    - **Rust** : `ligne_affichee` sur les vecteurs d'affichage (AC-10) ; rendu du PDF de la facture, du rappel et de
      l'avoir en affichage `net` et `gross` (en-têtes, valeurs converties, note), par extraction du texte ; largeur
      des en-têtes (AC-9) ; PDF figé inchangé après changement du réglage ; capacité aux limites avec la note (AC-9) ;
      formateur de taux du PDF (AC-14).
    - **Vitest** : miroir du pied sur les vecteurs `gross` (cas de refus réécrit) ; conversion d'affichage sur les
      vecteurs d'affichage ; `ligneAEnvoyer` envoie `priceType` ; ligne depuis l'article → type de l'article ; ligne
      libre → TTC si la convention est TTC, HT si elle est HT, si l'année n'a pas de réglage **ou si le statut ne se
      charge pas** ; changer la date ne change pas le type ; sélecteur du type de l'article à deux valeurs (test de la
      constante de 85-4b réécrit) ; avis au changement de type d'un article ; réglages : `priceDisplay` et
      `defaultProductPriceType` envoyés ; formateur de taux de l'écran.
    - **E2E** Playwright `frontend/tests/e2e/invoice-prix-ttc.spec.ts` : (1) **une facture TTC** — article TTC 108.10
      à 8,1 % créé dans le panneau (celui de 85-4b), facture, pied net 100.00 / TVA 8,1 % 8.10 / brut 108.10, validation, montant de la
      QR et reste dû = total ; (2) **une facture HT** — inchangée (net, TVA ajoutée), même parcours ; (3) **une facture
      mixte** — une ligne HT et une TTC au même taux et une ligne à un autre taux, pied par taux, validation, avoir,
      fiche de l'avoir au même total ; (4) l'affichage TTC : valeurs converties à l'écran et note, en-têtes TTC du PDF,
      total inchangé ; (5) **Comptable** : page des réglages = avis d'accès, et la facture qu'il saisit montre les
      lignes selon l'affichage réglé par l'Administrateur. E2E des articles de 85-4b complétés du type de prix (AC-2).
    - **Mutations** : (M1) envoyer la ligne sans `priceType` → E2E (1) rouge ; (M2) calculer le pied `gross` hors du
      miroir (ajouter la TVA) → vecteurs rouges ; (M3) convertir l'affichage en changeant la valeur stockée → E2E (4)
      rouge (total changé) ; (M4) ligne libre toujours HT → test Vitest de la convention rouge ; (M5) ne réserver la
      note qu'en affichage converti → test de capacité rouge ; (M6) écrire le taux par `format!("{}%")` au PDF → test du
      formateur rouge.

## Tâches

- [ ] **T0 — Étape 0** (Change Log, lignes lues) : nom réel de la constante de 85-4b et de son test ; miroir frontal du
      pied, son cas de refus `gross` et le chargeur des vecteurs (85-4b) ; format réel de `pied-vecteurs.json` (objet ou
      tableau, AC-10) ; formateur de taux de l'écran adapté par 85-4b et celui du PDF (85-6) ; panneau de l'article posé par 85-4b AC-19 (AC-2) ; `defaultProductPriceType` à l'écran ; impression du pied, constructeur
      d'`InvoicePdfData` et listes de la réserve (85-6) ; `priceType`/`priceDisplay`/`footer` servis par 88-3a1 et 88-3a2 ;
      `priceType` des lignes d'avoir (85-5) ; section du manuel des réglages de facturation.
- [ ] T1 — Tests d'abord : Rust, Vitest, vecteurs d'affichage, E2E (AC-15).
- [ ] T2 — Article (type dans le panneau de 85-4b, avis) et réglages (AC-1, AC-2, AC-8).
- [ ] T3 — Formulaire de facture : type par ligne, convention de l'année, miroir `gross`, affichage (AC-3 à AC-5).
- [ ] T4 — Fiche de facture et avoir (AC-6, AC-7).
- [ ] T5 — Conversion `kesh-core`, PDF (en-têtes, capacité, rappel, avoir), formateurs de taux (AC-9, AC-10, AC-14).
- [ ] T6 — i18n et `sitesTotal`, manuel, captures (AC-11 à AC-13).

## Dépendances

- **88-3a1 et 88-3a2** (bloquantes ; calcul et vecteurs pour 88-3a1, API et réglage pour 88-3a2) : `gross` accepté sur l'article, la ligne et le réglage du type par défaut ; `PRICE_TYPE_NOT_SERVED`
  retiré ; `footer` servi pour les lignes `gross` (factures et avoirs) ; `priceDisplay` lu par tous les rôles et écrit
  par l'Administrateur, préservé s'il est absent du `PUT` ; vecteurs `gross` dans `pied-vecteurs.json` ; choix C-3a-3
  (l'API garde `net` pour une ligne libre sans type : l'écran applique la convention, C-0-9).
- **Epic 85** : **85-4b** (constante `TYPES_DE_PRIX_SERVIS` qu'AC-1 retourne, panneau de l'article AC-19, `<select>` du type, `DocumentFooter.svelte`, miroir
  `document-footer.ts` et chargeur Vitest des vecteurs, `getVatStatus(date)` au formulaire, `productId` envoyé, réglage
  du type par défaut, fiche de facture, formateur de taux de l'écran) ; **85-5** (type repris par l'avoir et rendu par
  l'API) ; **85-6** (pied imprimé, constructeur d'`InvoicePdfData`, listes de la réserve, `format_du_pied`, langue du
  document) ; **85-3** (`footer` de la facture et de l'avoir, table de vecteurs). Si 85-4b n'a pas posé le chargeur
  Vitest des vecteurs, 88-3b le crée (85-4b le prévoit dans l'autre sens).
- **Epic 81** : aucune attente nouvelle (le sélecteur de code est celui de 85-4b).
- **Epics 83, 84, TVA-4b** : aucune attente.
- **Epic 86** (TDFN, 86-4) : la facture d'une année en TDFN affiche le taux légal et le pied (net, TVA, brut) ;
  l'affichage HT/TTC s'y applique tel quel ; aucune attente.
- **Epic 87** (reçu) : aucune attente.
- **88-4** : relit le chapitre écrit ici (AC-12) contre le code.
- **88-5** : les LOW hors périmètre de cette story, s'il y en a.

## Dev Notes

- **Modules** : frontend (`components/invoices/InvoiceForm.svelte`, `ProductPicker.svelte`, `features/invoices`,
  `features/products` + page, `credit-notes/[id]`, `invoices/[id]`, `settings/invoicing`), `kesh-core` (une fonction
  de conversion), `kesh-qrbill` (en-têtes, champ d'affichage, note, formateur de taux), `kesh-api`
  (`invoice_pdf_service.rs` — facture, rappel, capacité —, PDF de l'avoir dans `routes/credit_notes.rs`), `kesh-i18n`
  (catalogues), `docs/manual/fr`. Voir la dérogation.
- **DRY** : un seul miroir du pied (celui de 85-4b, étendu), une seule conversion d'affichage (Rust, miroir tenu par
  les vecteurs), un seul fichier de vecteurs du pied, un seul formateur de taux par couche, une seule lecture du statut
  TVA à la date (celle de 85-4b), le patron de panneau existant.
- **Recoupements** (fichier de l'Epic 85) : Epic 70 réécrit `products/+page.svelte` et `InvoiceForm.svelte` (prix
  datés : le type de l'article vaut pour tous ses prix datés ; le panneau de 85-4b (AC-19) garde les champs de l'Epic 70) ;
  Epic 101 (101-4, #1990) touche les dialogues de `invoices/[id]/+page.svelte`. Le second arrivé résout et garde les
  deux intentions.
- **Audit** : aucune action neuve (les entrées des articles, factures et réglages portent `priceType`/`priceDisplay`,
  88-3a2). **RBAC** : réglages Administrateur (page inchangée pour les autres rôles), le reste inchangé.
  **Multi-société** : le réglage et la convention sont ceux de la société courante (aucune donnée d'une autre lue — le
  test multi-société est côté serveur, 88-3a2).
- Accessibilité : contrôle HT/TTC atteignable au clavier, état annoncé, contraste du jeton existant ; panneau de
  l'article (focus, `Échap`, AC-2).
- Aucun nom de code du jeu suisse en dur.

### Dérogation à la règle de splitting

Plus de cinq dossiers du frontend et trois crates (`kesh-core` une fonction, `kesh-qrbill` l'en-tête, la note et le
formateur, `kesh-api` le service du PDF). Un seul geste répété : montrer et envoyer le type d'un prix, et le présenter
selon un réglage. Séparer le PDF de l'écran laisserait l'écran et le PDF montrer des prix différents pour la même
facture ; la story est déjà découpée serveur / écran au kickoff. Risque accepté ; la revue relit l'égalité écran ↔ PDF
par l'E2E (4). **Signal levé à la validation P1** (au Project Lead) : la story compte quinze AC et le déplacement du
formulaire d'article ; un découpage naturel existe sans état intermédiaire faux — **88-3b1** (saisie : type de l'article dans le panneau de 85-4b,
type par ligne, miroir `gross`, réglage du type par défaut, fiches, avoir, taux « 8,1 % » à l'écran) puis
**88-3b2** (affichage : réglage `priceDisplay`, `ligne_affichee`, conversions écran et PDF, note, capacité, formateur du
PDF) ; entre les deux, chaque ligne se montre dans son propre type, comme avant. Décision (registre C-0-14, validation P1) : la story reste unique ; la couture ci-dessus ne s'applique que si la sévérité stagne ou remonte à la passe suivante. Suivi : P2 puis P3 ont rendu 3 MEDIUM chacune (signal levé à la P3, nés de remédiations) ; la P4 en rend 0 (6 LOW) : la sévérité retombe, la condition de C-0-14 n'est plus remplie et la story reste unique, sauf arbitrage contraire du Project Lead.

## Choix autonomes et questions produit

- **C-3b-1** — Le contrôle HT/TTC de la ligne est visible pour toutes les sociétés (non caché quand la convention est
  HT) : un article TTC peut entrer dans n'importe quelle facture, la ligne doit le montrer.
- **C-3b-2** — Ligne libre : convention de l'année à la date de la facture, lue au statut à la date de 85-4b ; **HT si le
  statut ne se charge pas ou pas encore**, si l'année n'a pas de réglage ou si la société n'est pas inscrite — repli sûr :
  il reproduit le comportement d'avant.
- **C-3b-3** — L'affichage converti s'affiche **sous** le champ, la saisie restant dans le type de la ligne : convertir
  le champ de saisie lui-même changerait le prix stocké au premier aller-retour (arrondi au centime).
- **C-3b-4** — Conversion d'affichage calculée en Rust et miroir frontal, tous deux tenus par les mêmes vecteurs : l'écran
  et le PDF ne peuvent pas diverger.
- **C-3b-5** — Note « le total fait foi » quand des lignes sont converties : l'écart d'un centime possible entre
  lignes converties et pied se signale au lieu de se cacher.
- **C-3b-6** — *Révisé à la validation P1.* Le PDF de la facture, figé au premier rendu, garde l'affichage de son gel (le
  PDF est une pièce émise) ; le rappel et l'avoir, rendus à chaque demande, suivent le réglage du moment (un rappel est
  un document neuf ; l'avoir n'est jamais figé, 85-6).
- **C-3b-7** — L'avoir n'a pas de formulaire de lignes : sa fiche et son dialogue de confirmation suffisent (AC-7) ;
  aucun écran neuf.
- **C-3b-8** *(validation P1)* — Changer le type d'un article existant **ne convertit pas** son prix ; un avis le dit
  (signaler, jamais bloquer) : convertir d'office cacherait un changement de prix, refuser interdirait de corriger un
  type mal choisi.
- **C-3b-9** *(validation P1, révisé en P2)* — La constante `TYPES_DE_PRIX_SERVIS` de 85-4b est **retournée** (`['net',
  'gross']`), comme 85-4b AC-12 le prévoit, et non retirée : seule disparaît sa branche « un seul type » (ligne de texte).
  Une liste unique alimente les trois `<select>` (article, réglage, ligne) ; la retirer aurait écrit les deux types en dur à
  trois endroits. Révision P2 : la P1 la retirait, au prix d'un écart à 85-4b et d'une reprise croisée.
- **C-3b-10** *(validation P1)* — La note de conversion est toujours réservée au contrôle de capacité de la validation,
  et omise au rendu d'une pièce ancienne qui n'a plus la place : le réglage d'affichage peut changer après la
  validation, et aucune facture validée ne doit devenir inimprimable (85-6 C-6-4).
- **C-3b-11** *(validation P1, révisé en P2)* — Le formulaire d'article est dans un panneau de la page (C-0-11), **posé par
  85-4b AC-19** : 88-3b y ajoute ses champs et ne refait pas le déplacement (la P1 le lui attribuait, double travail et
  conflit certain). La page des réglages, déjà une page entière à sections, et le dialogue de l'avoir, une confirmation,
  restent tels.
- **Q-3b-1** — L'affichage TTC doit-il aussi montrer, par ligne, la TVA contenue ? Tranché : **non** ; le pied par
  taux suffit (art. 26 LTVA) et la ligne garde une seule valeur lisible.
- **Q-3b-2** — Faut-il un affichage par client (B2B HT, B2C TTC) ? Tranché : **non**, réglage de la société seulement
  (plan, point 13) ; l'affichage par client relève des listes de prix reportées (Q-0-3, issue de 88-5).

## Notes de version

- **Prix TTC à l'écran** : l'article et chaque ligne de facture se saisissent HT ou TTC ; une ligne libre suit la
  convention de l'année ; le pied montre net, TVA par taux, brut et total arrondi pendant la saisie ; l'article porte
  son type de prix dans le panneau de la page (déplacé par l'Epic 85).
- **Affichage des prix** (réglages de facturation) : l'écran et le PDF montrent les prix des lignes HT ou TTC, sans
  changer aucun montant ; un PDF de facture déjà émis ne change pas.
- Les taux s'écrivent « 8,1 % » en français.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif), après le réalignement du reste sur l'Epic 85
  (`5a341ac41`) et la fiche 88-3a (`674a87f09`). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle A). Décompte avant remédiation : **0 CRITICAL, 1 HIGH,
  7 MEDIUM, 8 LOW** ; tous viennent de la fiche d'origine (première passe, aucun recyclage). Remédié :
  **H** — la note de conversion du PDF n'était pas comptée dans la capacité, alors que l'affichage peut changer après le
  contrôle de la validation et que le rappel et l'avoir se rendent à chaque demande : une facture validée pouvait
  devenir inimprimable (AC-9, C-3b-10) ; **M** — constante désignée « *TTC non servi* » alors que 85-4b la nomme
  `TYPES_DE_PRIX_SERVIS` (liste), grep et test verts à vide, sélecteur `<select>` et cas de refus `gross` du miroir à
  réécrire (AC-1, AC-4, C-3b-9) ; lecture seule des réglages hors Administrateur affirmée à tort (la page n'affiche que
  l'avis d'accès, `settings/invoicing/+page.svelte:454-457`) : AC-8, captures, E2E (5) réécrits ; règle d'interface
  C-0-11 non appliquée au formulaire d'article (`Dialog`, `products/+page.svelte:754-922`) : AC-2 neuf, E2E des
  articles ; aucun test Rust prescrit (`ligne_affichee`, PDF, capacité, gel) et vecteurs d'affichage lus par le seul
  Vitest, format du fichier commun non protégé : AC-10, AC-15 ; décision « 8,1 % » non appliquée (E2E en « 8.1 % »,
  `pdf.rs:791` « 8.10% », `pdf.rs:2176-2181`, `ProductPicker.svelte:113`) : AC-14 neuf ; changement du type d'un
  article existant sans avis (prix lu autrement en silence) : AC-1, C-3b-8 ; en-tête « Prix unitaire TTC » dans une
  colonne de 30 mm (`pdf.rs:686-687`), clés à déclarer à `QrBillI18n`, indicateur placé sur la ligne au lieu du
  document : AC-9. **L** — PDF figé au premier rendu et non au premier envoi (`invoice_pdf_service.rs:281-285`), rappel
  absent de l'inventaire (C-3b-6) ; citations (dialogue de l'avoir l. 2281-2310, total l. 648-655, ligne de commentaire
  l. 560-564) ; convention lue au statut à la date de 85-4b plutôt que par `GET /vat-settings` ; `productId` envoyé ;
  arrondi des totaux convertis, taux nul, en-têtes de l'écran, colonne *Saisi* de la fiche ; repli de `priceDisplay` et
  du type par défaut, lecture des réglages par la fiche de l'avoir ; messages de `PRICE_TYPE_NOT_SERVED` (message du
  serveur chez 85-4b) et clé `products-price-type-gross` ; répartition `par_code` non calculée à l'écran.
  Renumérotation des AC (1 à 15 ; l'ancien AC-13 « Tests » devient AC-15). Valeurs recherchées dans toute la fiche
  après chaque patch (`TTC non servi`, `8.1 %`, `premier envoi`, `145-168`, `en lecture`). Signal de découpage levé
  (88-3b1 / 88-3b2, § Dérogation), à décider. Statut laissé `drafted`.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle B). Lentille : la remédiation de la P1. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW**. Les trois MEDIUM viennent de remédiations de la P1 (recyclage) :
  **M** — AC-2 faisait déplacer le formulaire de l'article dans un panneau alors que 85-4b AC-19 le fait déjà (même
  `<form>`, mêmes gardes d'Entrée) : double travail et conflit certain, patron `SupplierCreatePanel` à ne pas reprendre
  (panneau sans `<form>`) ; AC-2, C-3b-11, Contexte, E2E, T0, T2, Notes de version réécrits ; **M** — la P1 retirait
  `TYPES_DE_PRIX_SERVIS` contre 85-4b AC-12 (« celle que 8.3 retournera ») et contre les reprises croisées : elle est
  retournée à `['net','gross']`, seule la branche « un seul type » disparaît (AC-1, C-3b-9, Dépendances) ; **M** —
  formateur de taux du PDF (AC-14) : 85-6 C-6-12 le pose, 88-3b l'emploie et ne le crée pas. **L** — étiquette
  `sec:prix-ht-ttc-ligne` de la sous-section du manuel (reprise 88-4) ; section des réglages au manuel située
  (`facturation.tex`, près de *Le montant minimum d'une facture*, 85-4b AC-15) ; C-0-8 remplacé par C-0-12 (en-tête,
  Contexte) ; `LINE_TABLE_COLUMNS` / `COLONNES_LIGNES` lus de 85-4b. Valeurs recherchées dans toute la fiche après chaque
  patch (`TYPES_DE_PRIX_SERVIS`, `retiré`, `panneau`, `C-0-8`, `88-3a`). Les renvois « 88-3a » sont laissés tels (88-3a en
  cours de découpage ailleurs). Statut `drafted` (trois MEDIUM : une passe de plus requise).

- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C). Lentille : la remédiation de la P2. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW**. Les trois MEDIUM viennent de remédiations (recyclage) :
  **M** — AC-14 et Contexte (85-6) : « une seule fonction de formatage des taux du PDF » contredisait « autres langues
  inchangées », la contradiction que 85-6 avait déjà corrigée en P3 ; la fonction est `kesh_core::accounting::vat_lines::format_vat_rate`
  (85-4a C-4a-23), pour le français seul, les autres langues gardent `format_ch` (remédié : AC-14, Contexte) ;
  **M** — Dérogation : « À décider avant la passe suivante » contredisait le registre C-0-14 (story unique), et la
  couture 88-3b1 disait encore « article et panneau », alors que le panneau est celui de 85-4b (remédié : Dérogation) ;
  **M** — AC-1 : le grep `Prix saisis hors taxe\|products-price-type-single` visait `frontend/src` seul, avec une clé
  inventée : un contrôle vert à vide (remédié : AC-1, grep sur `frontend/src` et `crates/kesh-i18n/locales`, clé
  relevée à l'étape 0 si 85-4b en pose une). **L** — AC-2 : la colonne de la liste était dite « dans le panneau »
  (remédié) ; Contexte, formateur de taux : son emplacement après 85-4b AC-18 (`features/vat-codes/vat-code-select.ts`)
  (remédié) ; renvois « 88-3a » : 88-3a1 (calcul pur, AC-1 à AC-5 de la table de correspondance de 88-3a1) et 88-3a2
  (API, réglage, C-3a-3), la fiche 88-3a2 n'existait pas encore à l'ouverture de la passe ; à sa clôture elle existe (non versionnée dans le worktree) : renvois alignés sur sa numérotation, réglage `priceDisplay` = AC-8, levée de `PRICE_TYPE_NOT_SERVED` et `gross` accepté = AC-9 (remédié, partout sauf l'historique) ;
  espace final de l'étiquette `sec:prix-ht-ttc-ligne` (remédié). Valeurs recherchées après chaque patch
  (`une seule fonction de formatage`, `products-price-type-single`, `88-3b1** (saisie : article et`,
  `À décider avant la passe suivante`, `la colonne de la liste`, `88-3a` hors historique). Signal de découpage : **levé**
  (sévérité stagnante, 3 MEDIUM en P2 puis 3 en P3, défauts nés de remédiations) ; la couture 88-3b1 / 88-3b2 n'est pas
  appliquée, à arbitrer par le Project Lead (C-0-14). Statut laissé `drafted` (trois MEDIUM : une passe de plus requise).

- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B). Lentille : la remédiation de la P3, relue au code et
  aux fiches 85-4a, 85-4b, 85-6, 88-3a1 et 88-3a2 (`format_vat_rate` de 85-4a C-4a-23 et sa signature, 85-6 C-6-12 et
  son AC-2, 85-4b AC-9, AC-12, AC-18 et AC-19, 88-3a2 AC-8 et AC-9, 88-3a1 AC-5). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW** ; les remédiations de la P3 sont justes (formateur du PDF pour le français
  seul, Dérogation alignée sur C-0-14, renvois 88-3a2 AC-8 et AC-9). Le grep de retrait d'AC-1, exécuté : zéro occurrence
  sur la branche (85-4b non reprise), donc vert à vide jusqu'à l'étape 0. **L** — AC-1 : le grep du texte français ne
  voit ni les trois autres traductions ni les tests E2E, et « si 85-4b la porte par une clé » était faux (toute ligne
  de texte est une clé de catalogue) : grep du texte sur `frontend/tests` aussi, et grep de la clé relevée à l'étape 0
  (recyclage de la P3) ; **L** — AC-14 : « employée par » se rattachait à `format_ch` au lieu de `format_vat_rate`
  (phrase réécrite, recyclage de la P3) ; **L** — AC-14 : test « forme existante » ambigu entre écran (« 8.1% », 85-4b
  AC-18) et PDF (« 8.1% » au pied, « 8.10% » en colonne) : écrit ; **L** — `TYPES_DE_PRIX_SERVIS` non nommée à AC-3 et
  AC-8 (reprise croisée « AC-1 et AC-6 » : les trois `<select>` la lisent, C-3b-9) ; **L** — Contexte : levée de
  `PRICE_TYPE_NOT_SERVED` sans renvoi (88-3a2 AC-9) ; **L** — Dérogation : issue du signal de découpage non écrite
  après la P3. Valeurs recherchées après chaque patch (`forme existante`, `Prix saisis hors taxe`, `employée par`,
  `TYPES_DE_PRIX_SERVIS`, `88-3a` hors historique). Signal de découpage : **non suivi** (P2 3 MEDIUM, P3 3 MEDIUM, P4
  0 : la sévérité retombe). Aucun MEDIUM : statut `ready-for-dev`.
