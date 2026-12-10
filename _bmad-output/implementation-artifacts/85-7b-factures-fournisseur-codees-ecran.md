# Story 85-7b : Factures fournisseur codées — l'écran

Status: drafted

Epic 85 « Les documents codés » (TVA-5, story 5.5 de la conception, côté écran). Aucune migration, aucune règle
serveur neuve : l'écran montre et envoie ce que 85-7a sert.

## Story

En tant que **comptable**,
je veux **saisir une facture fournisseur ligne par ligne avec son code TVA, en HT ou en TTC, et la TVA écrite sur la
pièce, en voyant tout de suite la part déductible et les écarts**,
afin que **l'impôt préalable que je déduis soit celui de la pièce, et que je sache ce que la validation écrira**.

## Contexte

- Serveur : 85-7a (`vatCodeId`, `vatCodeSource`, `vatAmount`, `declaredBaseAmount`, `pricesIncludeVat` ; refus
  `VAT_RATE_NOT_VALID_AT_DATE`, `VAT_CODE_REQUIRED`, `SUPPLIER_LINE_DECLARED_BASE_REQUIRED`,
  `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS` ; avertissements `VAT_AMOUNT_DEVIATION`, `VAT_RATE_FROM_CODE`,
  `VAT_DOCUMENT_NOT_CODED`).
- Écrans : `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`, `supplier-invoice-form.ts`
  (miroir de `purchase_line_total`, à étendre en miroir de la fonction des totaux de 85-7a), `SupplierInvoiceTotal.svelte`,
  `frontend/src/lib/features/imported-supplier-invoices/` (complétion d'une pièce importée), `frontend/src/routes/(app)/supplier-invoices/`
  (liste, fiche). Sélecteur unique `features/vat-codes/VatCodeSelect.svelte` (81-1d). Patron de saisie « TTC + TVA
  facturée » : l'assistant de l'Epic 82 (`features/journal-entries/VatAssistant.svelte`, `vat-assistant.ts`).
- Recoupement : Epic 101 (101-3, liste des factures fournisseur : état d'erreur) — fichier différent de ce que cette
  story touche le plus, mais la liste peut montrer le statut de codage : à résoudre par le second arrivé.

## Acceptance Criteria

1. **AC-1** — En tête du formulaire : **Prix de la pièce : HT / TTC** (défaut de l'année, rendu par le serveur à la
   création ; modifiable sur le brouillon), avec une phrase d'aide qui dit le sens des montants de ligne.
2. **AC-2** — Par ligne : **Code** (`VatCodeSelect`, codes d'achat et d'acquisition ; proposition et source montrées),
   montant (net ou brut selon la convention), **TVA facturée** (facultative, préremplie par la TVA attendue, éditable),
   taux en lecture (celui du code à la date). Un écart de plus d'un centime entre la TVA facturée et l'attendue est
   **signalé** à la ligne (avertissement, jamais bloquant) ; la validation reste possible.
3. **AC-3** — **Part non déductible** : pour un code à `deductible_pct` < 100, la ligne montre la part déductible et la
   part portée à la charge (calcul du miroir, égal au serveur).
4. **AC-4** — **Acquisition** : pour un code de genre acquisition, la ligne explique « impôt dû sur l'acquisition et
   déduit, sans TVA payée au fournisseur » et montre les deux montants ; aucune TVA facturée n'est demandée.
5. **AC-5** — **Ligne de TVA d'importation** : une action *Ajouter une ligne de TVA d'importation* crée une ligne au
   montant de TVA et à la **valeur déclarée** (champ obligatoire, refus nommé) ; pas de champ *TVA facturée*.
6. **AC-6** — Totaux de la pièce (`SupplierInvoiceTotal.svelte`) : net, TVA (déductible, non déductible), brut, par le
   **miroir** de la fonction des totaux de 85-7a, tenu égal par une table de vecteurs commune (Rust et Vitest), comme
   85-4b pour le pied des factures client.
7. **AC-7** — Refus nommant la ligne (focus sur la première) : `VAT_RATE_NOT_VALID_AT_DATE` (taux d'une ligne sans
   code hors liste à la date de la pièce), `VAT_CODE_REQUIRED` ; avertissement `VAT_DOCUMENT_NOT_CODED` en tête.
8. **AC-8** — Complétion d'une pièce importée : mêmes champs et mêmes règles (composant commun, pas de copie).
9. **AC-9** — Fiche d'une facture fournisseur : code, TVA facturée et part non déductible par ligne ; numéro TVA du
   fournisseur (contact), s'il existe.
10. **AC-10** — i18n quatre locales ; `sitesTotal` recompté depuis la source ; manuel FR (factures fournisseur :
    convention HT/TTC, TVA facturée, part non déductible, acquisitions, TVA d'importation) avec captures ; aucun PDF
    commité.
11. **AC-11** — Captures (thème clair, hors dépôt `kesh-gate-logs/epic-tva/epic-85/e857b/`) : pièce en TTC avec TVA
    facturée ; écart signalé ; part non déductible ; acquisition ; TVA d'importation ; refus de taux à la date ;
    complétion d'une pièce importée.
12. **AC-12** — Tests : Vitest (miroir sur vecteurs communs ; requête envoie `vatCodeId`, `vatAmount`,
    `declaredBaseAmount`, `pricesIncludeVat`) ; E2E Playwright `supplier-invoice-vat-codes.spec.ts` : pièce TTC à deux
    codes avec TVA facturée → validation → écriture codée visible au journal ; taux hors liste → refus ; TVA
    d'importation sans valeur déclarée → refus. **Mutations** : champ non envoyé → E2E rouge ; calcul hors miroir →
    vecteurs rouges.

## Tâches

- [ ] T1 — Tests d'abord (Vitest, vecteurs, E2E).
- [ ] T2 — Convention, lignes (code, TVA facturée, part non déductible, acquisition, TVA d'importation), totaux.
- [ ] T3 — Complétion d'une pièce importée, fiche.
- [ ] T4 — i18n, manuel, captures.

## Dépendances

- **85-7a** (champs, refus, avertissements, fonction des totaux et sa table de vecteurs : 85-7a l'écrit côté Rust,
  `crates/kesh-core/tests/fixtures/achat-vecteurs.json`, cette story la lit côté Vitest). Epic 81 (`VatCodeSelect`).

## Dev Notes

- Modules : `features/supplier-invoices`, `features/imported-supplier-invoices`, `routes/(app)/supplier-invoices`,
  i18n, manuel. Frontend seul.

## Choix autonomes et questions produit

- **C-7b-1** — TVA facturée préremplie par l'attendue et éditable : la saisie courante (pièce juste) ne coûte rien ;
  l'écart reste visible.
- **C-7b-2** — Un composant commun de lignes pour la saisie et la complétion (DRY).
- **C-7b-3** — Totaux par miroir tenu par vecteurs communs (même choix que C-4b-1).

## Notes de version

- La saisie d'une facture fournisseur montre, par ligne, le code TVA, la TVA facturée, la part déductible, et sait
  écrire une acquisition à l'étranger et une TVA d'importation.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
