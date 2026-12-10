# Story 88-3b : Prix TVA comprise — les écrans

Status: drafted

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.3, côté écran ; plan
des factures, points 12 à 14). Serveur : 88-3a. Aucune migration (la colonne d'affichage, s'il en faut une, est posée
par 88-3a, AC-13). Story d'**écran et de présentation** : le choix HT/TTC sur l'article, la ligne de facture et les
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
  ligne garde le prix saisi ; le pied montre toujours net, TVA par taux, brut (art. 26 LTVA, `droit-tva.md` § 1.2).
- Registre du reste : C-0-4 (type d'une ligne libre selon la convention de l'année : **appliqué par l'écran**, 88-3a
  C-3a-3), C-0-5 (arrondi de la pièce), C-0-8 (colonne d'affichage `price_display`).
- **Livré par l'Epic 85** (fiches `drafted` de `epic/tva-5-documents`, à recontrôler à l'étape 0) :
  - 85-4b AC-1 : champ *Type de prix* de l'article, **HT seul** offert tant que 8.3 n'est pas livrée — « une
    constante unique du frontend le décide, que 8.3 retournera » ; C-4b-3 : le choix *TTC* est **caché** ; une phrase
    du manuel dit que les prix TTC viendront.
  - 85-4b AC-3 : pied *Net*, *TVA x,x %* par taux, *Brut*, *Arrondi*, *Total à payer* au formulaire de facture,
    calculé pendant la saisie par un **miroir frontal** de `pied` tenu par la table de vecteurs commune
    `crates/kesh-core/tests/fixtures/pied-vecteurs.json`, puis remplacé par le `footer` du serveur.
  - 85-4b AC-7 : réglage *Type de prix des articles neufs* (*HT* seul) dans les réglages de facturation.
  - 85-4b AC-5 : le pied sur la fiche d'une facture.
  - 85-6 : le PDF de la facture et de l'avoir imprime le pied (net, TVA par taux, brut) et les mentions.
  - **Donc, ce que 88-3b ne refait pas** : le pied, son miroir, le réglage du type par défaut, l'impression du pied.
    Elle **ouvre** le choix TTC partout où 85-4b l'a caché, ajoute le type par ligne, la branche `gross` au miroir, le
    réglage d'affichage et la présentation HT/TTC des lignes.
- **Livré par 88-3a** : `priceType = "gross"` accepté (article, ligne, réglage du type par défaut) et
  `PRICE_TYPE_NOT_SERVED` retiré ; `footer` servi pour les lignes `gross` ; `priceDisplay` aux réglages de facturation
  (Administrateur) ; vecteurs `gross` dans `pied-vecteurs.json`.
- **Code de la branche aujourd'hui** (lignes lues, avant l'Epic 85) :
  - `frontend/src/lib/components/invoices/InvoiceForm.svelte` (1498 lignes) : ligne neuve l. 142-143 (`unitPrice:
    '0.00'`, `vatRate: DEFAULT_VAT`) ; `addFreeLine` l. 534-541 ; ligne vide l. 563-564 ; ligne depuis l'article
    l. 576-577 (`unitPricePayload`, `vatRate: p.vatRate`) ; envoi l. 652, 879 (`ligneAEnvoyer`) ; pied l. 1378-1388
    (« Story 90-1 (#1874) : le pied montre le hors taxe ; il le dit », clé `invoice-form-total-ht`) ; boutons *Ligne
    libre* et *Depuis catalogue* l. 1393-1400 ; `ProductPicker` l. 1460.
  - `frontend/src/lib/components/invoices/ProductPicker.svelte:113` (prix et taux de l'article dans la liste).
  - `frontend/src/routes/(app)/products/+page.svelte` (970 lignes) : prix l. 322-325, 492-501 ; taux l. 333-374 ;
    liste l. 697-700.
  - `frontend/src/routes/(app)/credit-notes/[id]/+page.svelte` : colonnes *Total HT* l. 179, totaux l. 219-226
    (`credit-notes-col-total`, `credit-notes-col-total-ttc`). L'avoir se crée d'un bouton depuis la facture
    (`invoices/[id]/+page.svelte:145-168`, `createCreditNote({ invoiceId, date })`) : **il n'a pas de formulaire de
    lignes** — ses lignes et leur type viennent de la facture (85-5). « Formulaire d'avoir » se lit donc ici : la
    fiche de l'avoir et le dialogue de création.
  - `frontend/src/routes/(app)/settings/invoicing/+page.svelte` (réglages de facturation, `isAdmin` l. 249,
    lecture seule hors Administrateur l. 454).
  - Convention de l'année côté frontal : `frontend/src/lib/features/vat-settings/vat-settings.types.ts:35, 92`
    (`pricesIncludeVat`), servie par `GET /api/v1/vat-settings` (`crates/kesh-api/src/lib.rs:1467`, tous rôles,
    l. 378).
  - PDF : `crates/kesh-qrbill/src/types.rs:208-218` (`InvoiceLinePdf { unit_price, vat_rate, line_total }`),
    `crates/kesh-qrbill/src/pdf.rs:784-798` (colonnes prix, taux, total) ; `crates/kesh-api/src/routes/invoice_pdf_service.rs`
    (PDF figé au premier envoi par `issued_invoice_pdf::get_or_freeze`, l. 283).
  - i18n : `frontend/src/lib/shared/i18n-keys.test.ts:1666` (`sitesTotal: 5173` au 2026-12-10 — se recompte après
    les Epics 85 et 88-3a, ne se fusionne pas).
  - Manuel : `docs/manual/fr/chapitres/utilisateur/facturation.tex` (§ *Le prix et le taux de TVA d'une ligne*,
    l. 153, `sec:prix-taux-ligne` ; § *Le total arrondi à 5 centimes*, l. 271 ; § *Ce que le PDF imprime*, l. 536 ;
    § *L'avoir*, l. 1057) ; `carnet-d-adresses.tex:80` (§ *Catalogue produits*).
  - E2E voisins : `frontend/tests/e2e/invoice-rounding-5-centimes.spec.ts`, `credit-notes.spec.ts`,
    `invoice-validation-pdf.spec.ts`.

## Acceptance Criteria

### Article

1. **AC-1 — Type de prix servi.** La constante frontale de 85-4b (*TTC non servi*) est retournée : le champ *Type de
   prix* de l'article offre **HT** et **TTC** (deux boutons radio ou un sélecteur à deux valeurs, libellés « Prix
   HT » / « Prix TTC (TVA comprise) »). Le libellé du champ *Prix unitaire* suit le type (« Prix unitaire HT » /
   « TTC »). Un article neuf reçoit le type par défaut des réglages (`defaultProductPriceType`). La liste des articles
   montre le type à côté du prix (« 108.10 TTC »), et le `ProductPicker` aussi (l. 113). La constante est **retirée**
   (plus aucun site ne la lit : grep à zéro), non laissée vraie.

### Formulaire de facture

2. **AC-2 — Type par ligne.** Chaque ligne chiffrée porte un contrôle **HT / TTC** (colonne compacte à côté du prix,
   accessible au clavier, `aria-label` « Type de prix de la ligne N »). Une ligne créée depuis un article reçoit le
   type de l'article (l. 576-577) ; une ligne libre (l. 534-541) reçoit **TTC si la convention de l'année de la date de
   la facture est « prix TVA comprise »** (`pricesIncludeVat` de `GET /api/v1/vat-settings`), **HT sinon ou si la
   convention ne se charge pas** (C-3b-2) ; la ligne reste modifiable tant que la pièce est en brouillon. Changer la
   date de la facture ne change pas le type d'une ligne existante. Le type est envoyé (`priceType`, `ligneAEnvoyer`)
   et relu (`ligneDepuisReponse`). Une ligne de commentaire ou de titre n'a pas de type.
3. **AC-3 — Pied pendant la saisie.** Le miroir frontal du pied (85-4b) reçoit la **branche `gross`** de 88-3a
   (mêmes sous-groupes par taux, même répartition, même arrondi), tenue égale au Rust par les **vecteurs `gross`** de
   `pied-vecteurs.json` (lus par le test Vitest existant de 85-4b, aucun second fichier). Le pied affiche *Net*, *TVA
   x,x %* (net du taux et TVA) par taux, *Brut*, *Arrondi* si non nul, *Total à payer* ; après enregistrement, les
   montants sont ceux du `footer` du serveur. Jamais un troisième calcul indépendant.
4. **AC-4 — Affichage HT ou TTC des lignes.** Selon `priceDisplay` (réglages de la société) : `net` → prix unitaire
   et total de ligne montrés **HT** ; `gross` → montrés **TTC**. Une ligne dont le type diffère de l'affichage montre
   la valeur convertie **en lecture**, la valeur saisie restant celle de son type (le champ de saisie garde le prix tel
   qu'il est saisi ; la valeur convertie s'affiche sous le champ, en petit, avec son type : « soit 100.00 HT »). La
   conversion d'une ligne est celle de la fonction pure d'AC-9, au centime. Le pied ne change pas avec l'affichage.

### Fiche de facture et avoir

5. **AC-5 — Fiche de facture.** Les lignes montrent leur type (« HT » / « TTC ») et leurs montants selon l'affichage
   (AC-4) ; le pied est celui de 85-4b (`footer`).
6. **AC-6 — Avoir.** La fiche de l'avoir (`credit-notes/[id]/+page.svelte`) montre le type de chaque ligne (repris de
   la facture, 85-5), ses montants selon l'affichage, et le pied (`footer` de l'avoir, 85-3) — en remplaçant les seuls
   *Total HT* et *Total TTC* (l. 219-226) par *Net*, *TVA par taux*, *Brut*, *Arrondi*, *Total*. Le dialogue de
   création d'un avoir (fiche de facture, l. 145-168) annonce le total TTC de l'avoir, qui est celui de la facture.

### Réglages de la société

7. **AC-7 — Réglages de facturation.** La page des réglages de facturation porte :
   - *Type de prix des articles neufs* (85-4b AC-7) : **HT et TTC** offerts (constante retournée) ;
   - **Affichage des prix** (neuf) : « HT » / « TTC », aide : « Choisit comment l'écran et le PDF montrent les prix des
     lignes. Ne change aucun montant : le pied montre toujours le net, la TVA par taux et le brut. » ; écrit par
     `priceDisplay` (88-3a AC-13) ; Administrateur seul, en lecture pour les autres rôles (patron de la page,
     l. 249, 454). Un refus du serveur (`400`) s'affiche sous le champ, la saisie gardée.

### PDF

8. **AC-8 — PDF selon l'affichage.** Le PDF de la facture et de l'avoir (85-6) imprime les colonnes *Prix unitaire* et
   *Total* **HT ou TTC selon `priceDisplay`**, avec l'en-tête qui le dit (« Prix unitaire TTC », « Total TTC ») ; le
   pied (net, TVA par taux, brut, arrondi, total) est celui de 85-6, inchangé. `InvoiceLinePdf` reçoit les valeurs déjà
   converties par le service (AC-9) et un indicateur d'affichage pour l'en-tête ; `kesh-qrbill` ne calcule rien. Le
   montant de la QR est `footer.total` (inchangé). **Un PDF figé** (premier envoi, `get_or_freeze`) garde l'affichage
   de son gel : changer le réglage ne réécrit aucun PDF figé (test). Capacité de la page : l'en-tête allongé ne réduit
   pas le nombre de lignes admis par le refus existant « des lignes qui ne tiennent pas sur la page » (test sur la
   facture la plus longue admise).
9. **AC-9 — Une seule conversion d'affichage.** Fonction pure `kesh-core` (près du pied) :
   `ligne_affichee(montant, prix_unitaire, quantite, taux, type, affichage) -> (prix_unitaire_affiche, total_affiche)` —
   type = affichage : valeurs telles quelles ; `net` → TTC : `total + line_vat_amount(total, taux)`, prix unitaire
   × (100 + taux) / 100 arrondi au centime ; `gross` → HT : `total − vat_from_gross(total, taux)`, prix unitaire × 100 /
   (100 + taux) arrondi au centime. Miroir frontal tenu par une **section `affichage`** ajoutée à `pied-vecteurs.json`
   (au moins dix cas). ⚠️ La somme des totaux affichés peut différer du pied d'un centime par taux (arrondi par ligne
   contre arrondi par taux) : **le pied fait foi** ; une ligne de note sous le tableau le dit quand les lignes sont
   converties (« Montants des lignes convertis pour l'affichage ; le total fait foi »), à l'écran et sur le PDF.

### i18n, manuel, captures, E2E

10. **AC-10 — i18n.** Clés neuves dans les quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
    et fallbacks Svelte) : libellés HT/TTC de l'article, de la ligne et des réglages, en-têtes du PDF, aide de
    l'affichage, note de conversion ; **retrait** des messages de `PRICE_TYPE_NOT_SERVED` posés par 85-4b (code
    retiré par 88-3a) ; `sitesTotal` de `i18n-keys.test.ts` **recompté depuis la source** après la fusion de
    l'Epic 85 et de 88-3a (valeur et ventilation écrites au Change Log) ; `npm run lint-i18n-ownership` vert. Les
    libellés du PDF suivent la langue du document (85-6, registre 85 C-0-9).
11. **AC-11 — Manuel FR** (`.tex` seul, aucun PDF commité) :
    - `facturation.tex` : sous-section neuve « Prix HT ou TTC d'une ligne » après `sec:prix-taux-ligne`
      (`\keshconcept` : qui supporte un changement de taux selon le type ; `\keshmiseenoeuvre` ; `\keshregles` : type
      repris de l'article, ligne libre selon la convention de l'année, TVA ajoutée ou extraite, arrondi de la pièce,
      code sans taux, taux mixte ; `\keshrefus` s'il y en a) ; § *Ce que le PDF imprime* (l. 536) : l'affichage ;
      § *Le total arrondi à 5 centimes* (l. 271) : le brut arrondi lignes TTC comprises ; § *L'avoir* (l. 1057) : le
      type repris ;
    - `carnet-d-adresses.tex` § *Catalogue produits* (l. 80) : le champ *Type de prix* ;
    - la page des réglages de facturation (section à situer au code du manuel à l'étape 0) : les deux réglages ;
    - retrait de la phrase de 85-4b « les prix TTC viendront » (C-4b-3) ;
    - chaque phrase vérifiée au code, ligne citée au Change Log ; captures référencées (`\keshscreenshot`).
12. **AC-12 — Captures** (thème clair, base de démonstration jetable), hors dépôt sous
    `kesh-gate-logs/epic-tva/epic-88-reste/e883b/`, référencées dans le Dev Agent Record et le prompt de revue :
    article TTC (formulaire et liste) ; facture en saisie à lignes mixtes, pied par taux ; même facture avec
    l'affichage TTC (valeurs converties et note) ; fiche d'une facture validée ; fiche de l'avoir ; réglages de
    facturation (Administrateur, puis Comptable en lecture) ; PDF en affichage HT et en affichage TTC. Les captures du
    manuel (`docs/manual/fr/screenshots/`) en sont tirées.
13. **AC-13 — Tests.**
    - **Vitest** : miroir du pied sur les vecteurs `gross` ; conversion d'affichage sur la section `affichage` ;
      `ligneAEnvoyer` envoie `priceType` ; ligne depuis l'article → type de l'article ; ligne libre → TTC si la
      convention est TTC, HT si elle est HT **ou ne se charge pas** ; changer la date ne change pas le type ; constante
      *TTC non servi* absente ; réglages : champ en lecture hors Administrateur.
    - **E2E** Playwright `frontend/tests/e2e/invoice-prix-ttc.spec.ts` : (1) **une facture TTC** — article TTC 108.10
      à 8.1 %, facture, pied net 100.00 / TVA 8.10 / brut 108.10, validation, montant de la QR et reste dû = total ;
      (2) **une facture HT** — inchangée (net, TVA ajoutée), même parcours ; (3) **une facture mixte** — une ligne HT
      et une TTC au même taux et une ligne à un autre taux, pied par taux, validation, avoir, fiche de l'avoir au même
      total ; (4) l'affichage TTC : valeurs converties à l'écran, en-têtes TTC du PDF, total inchangé ; (5) Comptable :
      réglages en lecture.
    - **Mutations** : (M1) envoyer la ligne sans `priceType` → E2E (1) rouge ; (M2) calculer le pied `gross` hors du
      miroir (ajouter la TVA) → vecteurs rouges ; (M3) convertir l'affichage en changeant la valeur stockée → E2E (4)
      rouge (total changé) ; (M4) ligne libre toujours HT → test Vitest de la convention rouge.

## Tâches

- [ ] **T0 — Étape 0** (Change Log, lignes lues) : constante *TTC non servi* de 85-4b (nom, sites) ; miroir frontal du
      pied et chargeur des vecteurs (85-4b) ; réglage `defaultProductPriceType` à l'écran ; impression du pied (85-6) ;
      `priceType`/`priceDisplay`/`footer` servis par 88-3a ; section du manuel des réglages de facturation.
- [ ] T1 — Tests d'abord : Vitest, vecteurs `affichage`, E2E (AC-13).
- [ ] T2 — Article et réglages (AC-1, AC-7).
- [ ] T3 — Formulaire de facture : type par ligne, convention de l'année, miroir `gross`, affichage (AC-2 à AC-4).
- [ ] T4 — Fiche de facture et avoir (AC-5, AC-6).
- [ ] T5 — Conversion `kesh-core`, PDF (AC-8, AC-9).
- [ ] T6 — i18n et `sitesTotal`, manuel, captures (AC-10 à AC-12).

## Dépendances

- **88-3a** (bloquant) : `gross` accepté sur l'article, la ligne et le réglage du type par défaut ; `PRICE_TYPE_NOT_SERVED`
  retiré ; `footer` servi pour les lignes `gross` (factures et avoirs) ; `priceDisplay` lu et écrit (Administrateur) ;
  vecteurs `gross` dans `pied-vecteurs.json` ; choix C-3a-3 (l'API garde `net` pour une ligne libre sans type :
  l'écran applique la convention).
- **Epic 85** : **85-4b** (constante *TTC non servi*, champ et liste du type de l'article, pied et miroir frontal,
  chargeur des vecteurs côté Vitest, réglage du type par défaut, fiche de facture) ; **85-5** (type repris par l'avoir) ;
  **85-6** (pied imprimé, mentions, langue du document, capacité du PDF) ; **85-3** (`footer` de l'avoir, table de
  vecteurs). Si 85-4b n'a pas posé le chargeur Vitest des vecteurs, 88-3b le crée (85-4b le prévoit dans l'autre
  sens).
- **Epic 81** : aucune attente nouvelle (le sélecteur de code est celui de 85-4b).
- **Epics 83, 84, TVA-4b** : aucune attente.
- **Epic 86** (TDFN, 86-4) : la facture d'une année en TDFN affiche le taux légal et le pied (net, TVA, brut) ;
  l'affichage HT/TTC s'y applique tel quel ; aucune attente.
- **Epic 87** (reçu) : aucune attente.
- **88-4** : relit le chapitre écrit ici (AC-11) contre le code.
- **88-5** : les LOW hors périmètre de cette story, s'il y en a.

## Dev Notes

- **Modules** : frontend (`components/invoices/InvoiceForm.svelte`, `ProductPicker.svelte`, `features/invoices`,
  `features/products` + page, `credit-notes/[id]`, `invoices/[id]`, `settings/invoicing`), `kesh-core` (une fonction
  de conversion), `kesh-qrbill` (en-têtes et indicateur d'affichage), `kesh-api` (`invoice_pdf_service.rs`,
  PDF de l'avoir dans `routes/credit_notes.rs`), `kesh-i18n` (catalogues), `docs/manual/fr`. Voir la dérogation.
- **DRY** : un seul miroir du pied (celui de 85-4b, étendu), une seule conversion d'affichage (Rust, miroir tenu par les
  vecteurs), un seul fichier de vecteurs.
- **Recoupements** (fichier de l'Epic 85) : Epic 70 réécrit `products/+page.svelte` et `InvoiceForm.svelte` (prix
  datés : le type de l'article vaut pour tous ses prix datés) ; Epic 101 (101-4, #1990) touche les dialogues de
  `invoices/[id]/+page.svelte`. Le second arrivé résout et garde les deux intentions.
- **Audit** : aucune action neuve (les entrées des articles, factures et réglages portent `priceType`/`priceDisplay`,
  88-3a). **RBAC** : réglages Administrateur, le reste inchangé. **Multi-société** : le réglage et la convention sont
  ceux de la société courante (aucune donnée d'une autre lue — le test multi-société est côté serveur, 88-3a).
- Accessibilité : contrôle HT/TTC atteignable au clavier, état annoncé, contraste du jeton existant.
- Aucun nom de code du jeu suisse en dur.

### Dérogation à la règle de splitting

Plus de cinq dossiers du frontend et trois crates (`kesh-core` une fonction, `kesh-qrbill` un en-tête, `kesh-api` le
service du PDF). Un seul geste répété : montrer et envoyer le type d'un prix, et le présenter selon un réglage. Séparer
le PDF de l'écran laisserait l'écran et le PDF montrer des prix différents pour la même facture ; la story est déjà
découpée serveur / écran au kickoff. Risque accepté ; la revue relit l'égalité écran ↔ PDF par l'E2E (4).

## Choix autonomes et questions produit

- **C-3b-1** — Le contrôle HT/TTC de la ligne est visible pour toutes les sociétés (non caché quand la convention est
  HT) : un article TTC peut entrer dans n'importe quelle facture, la ligne doit le montrer.
- **C-3b-2** — Ligne libre : convention de l'année à la date de la facture, **HT si la convention ne se charge pas** ou
  si l'année n'a pas de réglage (non assujettie) — repli sûr : il reproduit le comportement d'avant.
- **C-3b-3** — L'affichage converti s'affiche **sous** le champ, la saisie restant dans le type de la ligne : convertir
  le champ de saisie lui-même changerait le prix stocké au premier aller-retour (arrondi au centime).
- **C-3b-4** — Conversion d'affichage calculée en Rust et miroir frontal par vecteurs, comme le pied : l'écran et le
  PDF ne peuvent pas diverger.
- **C-3b-5** — Note « le total fait foi » quand des lignes sont converties : l'écart d'un centime possible entre
  lignes converties et pied se signale au lieu de se cacher.
- **C-3b-6** — Le PDF figé garde l'affichage de son gel (le PDF est une pièce émise).
- **C-3b-7** — L'avoir n'a pas de formulaire de lignes : sa fiche et son dialogue suffisent (AC-6) ; aucun écran neuf.
- **Q-3b-1** — L'affichage TTC doit-il aussi montrer, par ligne, la TVA contenue ? Tranché : **non** ; le pied par
  taux suffit (art. 26 LTVA) et la ligne garde une seule valeur lisible.
- **Q-3b-2** — Faut-il un affichage par client (B2B HT, B2C TTC) ? Tranché : **non**, réglage de la société seulement
  (plan, point 13) ; l'affichage par client relève des listes de prix reportées (Q-0-3, issue de 88-5).

## Notes de version

- **Prix TTC à l'écran** : l'article et chaque ligne de facture se saisissent HT ou TTC ; une ligne libre suit la
  convention de l'année ; le pied montre net, TVA par taux, brut et total arrondi pendant la saisie.
- **Affichage des prix** (réglages de facturation) : l'écran et le PDF montrent les prix des lignes HT ou TTC, sans
  changer aucun montant ; un PDF déjà figé ne change pas.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif), après le réalignement du reste sur l'Epic 85
  (`5a341ac41`) et la fiche 88-3a (`674a87f09`). Statut `drafted`.
