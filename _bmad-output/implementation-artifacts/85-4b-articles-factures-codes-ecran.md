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

- Serveur : 85-4a (champs `vatCodeId`, `vatCodeSource`, `priceType`, refus `VAT_CODE_REQUIRED`,
  `PRICE_TYPE_NOT_SERVED`, avertissements `VAT_RATE_FROM_CODE`, `VAT_CODE_COUNTRY_MISMATCH`,
  `VAT_DOCUMENT_NOT_CODED`, `vatNumber` du contact, `defaultProductPriceType`) ; 85-3 (`footer` en lecture).
- Composant unique du sélecteur de code (Epic 81, 81-1d) : `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`
  (employé par `accounts/AccountVatDefaultField.svelte`, `journal-entries/VatAssistant.svelte`,
  `provider/VatProposalLine.svelte`, `vat-recoding/VatRecodingEntry.svelte`) — réutilisé tel quel (addendum de la
  conception : « un seul composant »).
- Écrans : `frontend/src/routes/(app)/products/+page.svelte` (articles), `frontend/src/lib/components/invoices/InvoiceForm.svelte`
  (formulaire de facture : aujourd'hui seul le « Total HT » est montré, `InvoiceForm.svelte:1382`),
  `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (fiche), `frontend/src/routes/(app)/contacts/+page.svelte`
  et `features/contacts/`, `frontend/src/routes/(app)/settings/invoicing/` (réglages de facturation). Helpers :
  `features/invoices/invoice-lines.ts` (`ligneDepuisReponse`, `ligneAEnvoyer`), `features/products/`.
- Recoupements (fichier d'epic) : Epic 70 réécrit `products/+page.svelte` et `InvoiceForm.svelte` (prix datés) ;
  Epic 101 (101-4, #1990) efface les messages des dialogues de `invoices/[id]/+page.svelte`. Le second arrivé résout et
  garde les deux intentions.

## Acceptance Criteria

### Articles

1. **AC-1** — Le formulaire d'un article porte un champ **Code TVA** (`VatCodeSelect`, codes de vente et hors champ de
   la société, actifs) et un champ **Type de prix** : *HT* seul offert tant que la story 8.3 de l'Epic 88 n'est pas
   livrée (registre C-0-7 : le choix *TTC* n'apparaît pas ; une constante unique du frontend le décide, que 8.3
   retournera). La liste des articles montre le code. Un article neuf reçoit le type par défaut des réglages.

### Formulaire de facture

2. **AC-2** — Chaque ligne chiffrée porte une colonne **Code** (`VatCodeSelect`) ; une ligne créée depuis un article
   reçoit le code et le type de l'article ; le code **proposé** par le serveur (enregistrement du brouillon,
   `vatCodeSource`) est montré avec sa source (« de l'article », « du compte », « équivalent pour la méthode ») et
   reste modifiable. Le taux affiché d'une ligne codée est celui que rend le serveur (taux du code à la date) ; il
   n'est plus saisi librement pour une ligne codée (champ en lecture, avec le code).
3. **AC-3** — **Pied** sous les lignes : *Net*, une ligne *TVA x,x %* par taux (net du taux et TVA), *Brut*, *Arrondi*
   (si non nul), *Total à payer*. Les montants viennent du serveur (`footer` de la réponse du brouillon) ; pendant la
   saisie, avant enregistrement, l'écran les calcule par un **miroir frontal** de `pied` (85-3), tenu égal au calcul
   Rust par une **table de vecteurs de test commune** (fichier JSON versionné lu par les tests Rust et Vitest) ; jamais
   un troisième calcul indépendant (DRY). La règle d'arrondi est celle de la pièce (`vatRounding`).
4. **AC-4** — Avertissements non bloquants montrés à la ligne ou en tête : `VAT_CODE_COUNTRY_MISMATCH` (nomme la ligne
   et le pays du client), `VAT_RATE_FROM_CODE` (taux remplacé), `VAT_DOCUMENT_NOT_CODED` (année non servie : la facture
   s'écrit sans code, le décompte ne la comptera pas avant l'epic concerné). Refus `VAT_CODE_REQUIRED` à la
   validation : le dialogue nomme les lignes et place le focus sur la première. Refus `PRICE_TYPE_NOT_SERVED` : message
   (atteignable seulement par l'API).

### Fiche de facture et contacts

5. **AC-5** — La fiche d'une facture montre le code de chaque ligne, le pied (85-3), et, pour une facture validée, le
   **pays** et le **numéro TVA du client** figés (85-4a), s'ils existent.
6. **AC-6** — Le formulaire d'un contact porte un champ **Numéro TVA** (à côté de l'IDE), avec l'aide « numéro d'un
   autre pays, ou numéro TVA suisse complet » ; refus `CONTACT_VAT_NUMBER_INVALID` affiché sous le champ.
7. **AC-7** — Les réglages de facturation portent **Type de prix des articles neufs** (*HT* seul offert, C-0-7).

### i18n, manuel, captures, tests

8. **AC-8** — i18n quatre locales (libellés, sources de proposition, avertissements, refus, aide) ; `sitesTotal` de
   `frontend/src/lib/shared/i18n-keys.test.ts` **recompté depuis la source** ; `npm run lint-i18n-ownership` vert (au
   développement).
9. **AC-9** — Manuel FR (`docs/manual/fr/…` : articles, facturation, contacts, réglages de facturation) : le code d'une
   ligne, sa proposition, le pied, les avertissements ; le type de prix (*HT* seul pour l'instant) ; captures
   référencées (`screenshots/`). Aucun PDF commité.
10. **AC-10** — Captures (thème clair), hors dépôt sous `kesh-gate-logs/epic-tva/epic-85/e854b/` : article avec code ;
    facture en saisie (proposition visible, deux taux, pied) ; avertissement de pays ; refus `VAT_CODE_REQUIRED` ;
    fiche d'une facture validée (pays, numéro TVA) ; contact avec numéro TVA ; réglage du type.
11. **AC-11** — Tests : Vitest (miroir du pied sur la table de vecteurs commune ; `ligneAEnvoyer` envoie `vatCodeId` et
    `priceType` ; type copié de l'article ; constante *TTC non servi*) ; E2E Playwright
    `invoice-vat-codes.spec.ts` : article codé → facture à deux codes → pied par taux → validation ; ligne sans code
    en année effective → refus nommé ; contact avec numéro TVA étranger et ligne imposable → avertissement.
    **Mutations** : retirer le code de la requête → E2E rouge ; calculer le pied hors du miroir → test des vecteurs
    rouge.

## Tâches

- [ ] T1 — Tests (Vitest, vecteurs communs, E2E) d'abord.
- [ ] T2 — Articles, réglages.
- [ ] T3 — Formulaire de facture (colonne, proposition, pied, avertissements, refus).
- [ ] T4 — Fiche de facture, contacts.
- [ ] T5 — i18n, manuel, captures.

## Dépendances

- **85-4a** (champs, refus, avertissements, proposition au brouillon), **85-3** (`footer`, `vatRounding`, table de
  vecteurs : 85-3 l'écrit côté Rust, cette story la lit côté Vitest — si 85-3 ne l'a pas posée, cette story la crée
  et 85-3 la consomme à la revue).
- Epic 81 (`VatCodeSelect`).

## Dev Notes

- Modules : `features/products` + page, `components/invoices/InvoiceForm.svelte` + `features/invoices`,
  `invoices/[id]`, `features/contacts` + page, `settings/invoicing` ; i18n ; manuel. Frontend seul (plus les
  catalogues `.ftl` de `kesh-i18n`). Le nombre de fichiers est élevé, la règle est mince (montrer, envoyer) :
  pas de découpage (borne de dix stories), dérogation écrite ci-dessous.
- Le formulaire d'écriture de l'Epic 81 (81-5a) est le patron de la colonne de code et de la proposition visible.

### Dérogation à la règle de splitting

Plus de cinq dossiers du frontend, aucun module serveur. Un seul geste répété (le code d'une ligne) ; le découper
mettrait l'article et la ligne de facture dans deux stories qui se testent ensemble (E2E). Risque accepté.

## Choix autonomes et questions produit

- **C-4b-1** — Pied pendant la saisie par miroir frontal tenu par vecteurs communs, plutôt qu'un appel au serveur à
  chaque frappe : réactif, et l'égalité est testée. Alternative : route de prévisualisation (une requête par
  modification).
- **C-4b-2** — Taux d'une ligne codée en lecture seule : le code décide (C-4a-1) ; changer de taux, c'est changer de
  code.
- **C-4b-3** — Le choix *TTC* est caché (pas grisé) jusqu'à 8.3 : un contrôle visible mais inutilisable inviterait à
  chercher pourquoi ; une phrase du manuel dit que les prix TTC viendront.

## Notes de version

- Le code TVA se choisit sur l'article et sur chaque ligne de facture ; le pied de la facture montre le net, la TVA
  par taux et le brut ; le contact porte un numéro TVA.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
