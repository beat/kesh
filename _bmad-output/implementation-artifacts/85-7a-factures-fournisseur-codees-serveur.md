# Story 85-7a : Factures fournisseur codées — serveur

Status: drafted

Epic 85 « Les documents codés » (TVA-5, story 5.5 de la conception, côté serveur). **closes #396** (a : taux contrôlé à
la date ; b, c : TVA facturée saisie — l'assistant de l'Epic 82 les sert déjà pour l'écriture manuelle, cette story
les sert pour la facture fournisseur). Aucune migration (colonnes de 85-2). L'écran est 85-7b.

## Story

En tant que **comptable d'une société assujettie**,
je veux **saisir sur chaque ligne d'une facture fournisseur son code TVA et la TVA facturée, en HT ou en TTC selon la
convention de la pièce, et que la validation écrive des lignes codées**,
afin que **l'impôt préalable déduit soit celui qui est facturé (art. 28 LTVA), compté au bon chiffre (400, 405, part
non déductible, acquisitions), et que le décompte le reprenne sans recodage**.

## Contexte

- Conception § 1.6 (`supplier_invoice_lines.vat_code_id`, `vat_amount` — TVA **facturée**, saisie, #396 c ;
  `supplier_invoices.prices_include_vat` recopiée de l'année ; « le taux est contrôlé à la date du document »), § 1.3
  (contrôles ; l'écart TVA ↔ base × taux de plus d'un centime **avertit** : Kesh ne recalcule pas), § 3.1
  (déductibilité, #393 : part non déductible portée à la charge), § 9.2 (⚠️ taux contrôlé contre la liste datée,
  400 neuf ; `vatAmount` facultatif). Plan des factures, points 8 (prestations acquises à l'étranger : impôt sur les
  acquisitions, art. 45 LTVA), 9 (TVA d'importation : pièce à part au montant de TVA seul, base déclarée), 10 (numéro
  TVA du fournisseur).
- Existant : `purchase_lines_form` (`supplier_invoices.rs:395` : positivité, centime, bornes 0-100 du taux — **aucun
  contrôle à la date**) ; `generate_purchase_journal_lines` (`:147` : débit de charge par ligne HT, débit de l'impôt
  préalable **agrégé** sur le compte des réglages, crédit des créanciers ; `vat: None`) ;
  `kesh_core::accounting::purchase_invoice_totals` (`purchase.rs:96`, TVA calculée par ligne, `invoice_total_ttc`) ;
  brouillon et validation (`create_draft_in_tx` `:907`, `update_draft_in_tx` `:1085`, `validate_in_tx` `:2075`,
  `create_validated_in_tx` `:716`) ; complétion d'une pièce importée (`routes/imported_supplier_invoices.rs`,
  `POST …/{id}/complete`, et `repositories/imported_supplier_invoices.rs`). Tests :
  `crates/kesh-api/tests/vat_rate_at_date_e2e.rs:7` et `:659` (« aucun contrôle de taux côté serveur avant TVA-5.5,
  #396 a »).
- Symétriques à réutiliser (DRY) : l'assistant de TVA de l'Epic 82 (`kesh-core/src/accounting/vat_assistant.rs` : TTC +
  TVA facturée, jamais recalculée, scission) ; `vat_lines::scinder_tva` (`kesh-core vat_lines.rs:863`),
  `tva_attendue` (`:879`), `tolerance_tva` (`:895`) ; `planifier_codage` (`:989`) ; les contrôles
  `controler_lignes` ; la proposition `proposer_code` (compte de charge et équivalence).
- Codes d'acquisition (`codes-tva-final.md` : APSETRM…, chiffre 38x « à confirmer », déduction 400 ou 405) ; le
  formulaire de l'Epic 83 les lit (C-1-7 de l'Epic 83 : `tax` côté TVA due → 38x ; côté impôt préalable → 400).
  `planifier_codage` refuse aujourd'hui le genre `acquisition` (« non automatisé », `RefusPlan::GenreNonAutomatise`,
  C-82-5-8).

## Acceptance Criteria

### Saisie

1. **AC-1** — Les lignes de `POST`/`PUT /api/v1/supplier-invoices` (brouillon, création validée) et de la complétion
   d'une pièce importée acceptent `vatCodeId`, `vatAmount` (≥ 0, au centime), `declaredBaseAmount` (> 0) ; la pièce
   accepte `pricesIncludeVat` (défaut : `vat_years.prices_include_vat` de l'année de la date de la pièce, sinon
   `false`, recopié **à la création** ; modifiable sur le brouillon).
2. **AC-2** — **Sens de la ligne** : `pricesIncludeVat = false` → `line_total` est le **net** (comportement actuel) ;
   `true` → `line_total` est le **brut**, et le net = brut − TVA de la ligne. La TVA de la ligne est `vatAmount` s'il
   est fourni, sinon la TVA attendue (`tva_attendue` : net × taux en HT, `vat_from_gross` en TTC). La fonction pure
   des totaux (`purchase_invoice_totals`, `purchase.rs`) devient `(net, tva, brut)` par ligne selon ces règles, seule
   définition (écran, validation, règlement) ; elle n'appelle plus `invoice_total_ttc` (qui relève du pied des
   factures client, 85-3).
3. **AC-3** — **Proposition** : une ligne sans code reçoit le code proposé par `proposer_code` (défaut du compte de
   charge, équivalence pour la méthode, à la date de la pièce ; codes d'achat et d'acquisition) ; réponse :
   `vatCodeId`, `vatCodeSource`.
4. **AC-4** — **Taux** : une ligne codée prend le taux de la catégorie du code à la date de la pièce (instantané, comme
   85-4a AC-5, avertissement `VAT_RATE_FROM_CODE` si un taux contraire est envoyé) ; une ligne **sans code** voit son
   taux **contrôlé contre la liste datée** à la date de la pièce (`vat_rates::ensure_rates_valid`, `VatRateBasis::
   DocumentDate`) → `400 VAT_RATE_NOT_VALID_AT_DATE` (#396 a), sur le brouillon, la création validée **et** la
   complétion d'une pièce importée. Le test `vat_rate_at_date_e2e.rs:659` est réécrit pour rougir sur l'ancien
   comportement.
5. **AC-5** — **TVA facturée** : un écart `|vatAmount − tva_attendue| > tolerance_tva(1)` (un centime par ligne)
   **avertit** (`VAT_AMOUNT_DEVIATION`, ligne nommée), ne refuse jamais (conception § 11, risque 9 : un écart
   volontaire reste possible) ; `vatAmount` supérieur ou égal au brut d'une ligne TTC → refus (`400
   SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, symétrique de `VAT_ASSISTANT_VAT_NOT_BELOW_GROSS` : réutiliser le code s'il
   convient).

### Validation

6. **AC-6** — Contrôles à la date de la pièce, par les contrôles de l'Epic 81 (code actif, valide pour la méthode,
   impôt préalable seulement sur une date assujettie, code d'achat ou d'acquisition sur une ligne de charge — un code
   de vente refusé) ; `400 VAT_CODE_REQUIRED` en année assujettie en méthode effective pour une ligne sans code
   (registre C-0-8) ; brouillon libre.
7. **AC-7** — **Écriture codée** (année effective, convenue, assujettie) : par ligne, la charge au débit (net, ou
   net + part non déductible), `vat_role = 'base'`, code, groupe ; par code, la TVA déductible au débit du compte
   d'impôt préalable (réglage `default_vat_recoverable_account_id`, juridiction du code), `vat_role = 'tax'`, même
   groupe ; la **part non déductible** (`deductible_pct` < 100) scindée par `scinder_tva` et portée à la charge de la
   ligne (conception § 3.1) ; créanciers au crédit (brut). L'écriture passe `controler_tva_in_tx`.
8. **AC-8** — **Impôt sur les acquisitions** (code de genre `acquisition`, plan point 8) : la ligne de charge est la
   base (montant facturé sans TVA) ; Kesh écrit, par code, une ligne `tax` au **crédit du compte de TVA due** (impôt
   sur les acquisitions, base du groupe) et une ligne `tax` au **débit de l'impôt préalable** (déduction, part
   déductible du code), même groupe ; la dette envers le fournisseur reste le montant facturé (pas de TVA payée au
   fournisseur). Le formulaire compte 38x et 400/405 (C-1-7 de l'Epic 83) : test d'intégration avec
   `calculer_formulaire`. Taux du code à la date. Le refus `GenreNonAutomatise` de `planifier_codage` ne s'applique
   pas ici (assembleur propre aux factures fournisseur, ou extension motivée).
9. **AC-9** — **Ligne de TVA seule** (TVA d'importation facturée par le transporteur ou la douane, plan point 9) :
   ligne au code d'impôt préalable, `line_total` = montant de TVA, `declaredBaseAmount` = valeur déclarée ; écrite en
   une ligne `tax` au débit de l'impôt préalable avec `vat_base_amount = declaredBaseAmount`, **sans ligne de base** ;
   refusée sans `declaredBaseAmount` (`400 SUPPLIER_LINE_DECLARED_BASE_REQUIRED`) et sur un code de vente. Contrôle de
   l'Epic 81 « ligne tax sans base sauf `vat_base_amount` » respecté. Vérifier au code que la contrainte
   `chk_supplier_invoice_lines_line_total_positive` l'admet (montant de TVA > 0).
10. **AC-10** — **Années non servies** (C-0-4) : TDFN, forfait, reçu → écriture actuelle (impôt préalable agrégé sans
    code ; en TDFN, aucune déduction n'est permise par la loi : lire au code ce que fait l'écriture actuelle et ne
    rien régresser), avertissement `VAT_DOCUMENT_NOT_CODED` ; date non assujettie → écriture actuelle.
11. **AC-11** — Gel : `create_in_tx` ; `409 VAT_PERIOD_FILED` pour une ligne codée d'une période déposée.
12. **AC-12** — Dévalidation, annulation, règlement, lot de paiement : le total (brut) vient de la même fonction (AC-2) ;
    aucune régression (tests existants verts, attentes inchangées pour `pricesIncludeVat = false` sans `vatAmount`).

### Fournisseur, contrat, manuel

13. **AC-13** — Le numéro TVA du fournisseur est le `vatNumber` du contact (85-4a) ; la fiche de la facture
    fournisseur le rend en lecture (piste d'audit, plan point 10) ; rien n'est figé sur la pièce.
14. **AC-14** — `docs/api-external.md` (factures fournisseur, complétion) : champs, refus, avertissements, ⚠️ taux
    contrôlé à la date (400 neuf), écriture codée. Manuel FR (factures fournisseur, chapitre TVA : impôt préalable,
    part non déductible, acquisitions, TVA d'importation). i18n quatre locales des refus et avertissements.

### Tests prescrits (AC-15)

- Taux sans code hors liste à la date : brouillon, création validée, complétion → 400 (et le test `:659` réécrit).
- HT et TTC, avec et sans `vatAmount` : totaux, écriture, écart averti à 2 centimes, admis.
- Part non déductible (code à 50 %) : scission, charge augmentée.
- Acquisition : deux lignes `tax`, formulaire 38x et 400.
- TVA d'importation : ligne `tax` à base déclarée, formulaire 400 ; refus sans base déclarée.
- Années non servies ; gel.
- Règlement et lot après validation : montant brut.
- Multi-société : code d'une autre société refusé.
- **Mutations** : (M1) recalculer la TVA au lieu de garder `vatAmount` ; (M2) refuser l'écart au lieu d'avertir ;
  (M3) ne pas contrôler le taux à la complétion ; (M4) écrire l'acquisition en une seule ligne.

## Tâches

- [ ] T1 — Tests d'abord.
- [ ] T2 — Fonction pure des totaux (HT, TTC, TVA facturée), `purchase_lines_form` étendu.
- [ ] T3 — Proposition, taux à la date, contrôles, `VAT_CODE_REQUIRED`.
- [ ] T4 — Écriture codée (scission, acquisitions, TVA seule), années non servies, gel.
- [ ] T5 — Complétion des pièces importées, `docs/api-external.md`, manuel, i18n.

## Dépendances

- **85-2** (colonnes, `prices_include_vat`), **85-4a** (`vatNumber` du contact ; avertissement `VAT_RATE_FROM_CODE` et
  refus `VAT_CODE_REQUIRED` : mêmes codes). Epic 81 (contrôles, scission), Epic 82 (assistant : symétrique), Epic 83
  (chiffres 38x, 400, 405), Epic 84 (gel).
- Attendu par **85-7b** (champs, refus, avertissements).

## Inventaire des chemins qui créent ou valident une facture fournisseur

À clore au développement (`grep -rn "create_validated_in_tx\|create_draft_in_tx\|validate_in_tx\|purchase_lines_form" crates/`) :
saisie à l'écran, API, complétion d'une pièce importée, création depuis une transaction bancaire ou un prestataire
(Epics 38 à 40, s'ils créent des factures fournisseur), assistant d'achat. Chacun passe par la même forme et la même
écriture, ou s'écrit comme angle mort avec issue.

## Dev Notes

- Modules : `kesh-core` (`purchase.rs`, assembleur des lignes codées d'achat), `kesh-db` (`supplier_invoices.rs`,
  `imported_supplier_invoices.rs`), `kesh-api` (routes, `errors.rs`), `kesh-i18n`, `docs/`. Cinq modules.

### Dérogation à la règle de splitting

Cinq modules autour d'une seule pièce ; l'écran est déjà séparé (85-7b). Acquisitions et TVA d'importation sont deux
formes de la même écriture codée d'achat ; les sortir dépasserait la borne de dix stories. Risque accepté ; la revue
P1 juge si les acquisitions doivent partir dans une story d'un epic suivant (signal à l'orchestrateur, sans découpage
d'office).

## Choix autonomes et questions produit

- **C-7a-1** — `pricesIncludeVat` par pièce, recopié de l'année à la création (conception § 1.6) ; aucune convention
  par ligne pour les fournisseurs (pas d'article).
- **C-7a-2** — `vatAmount` facultatif : à défaut, la TVA attendue ; avec, gardée telle quelle et l'écart averti.
- **C-7a-3** — Ligne de TVA seule à base déclarée (85-2, C-2-4).
- **C-7a-4** — Acquisitions : deux lignes `tax` dans le même groupe (dette et déduction), compte d'impôt préalable et
  compte de TVA due des réglages.
- **Q-7a-1** — Chiffre 38x des acquisitions « à confirmer » (`codes-tva-final.md`) : constante de l'Epic 83, sans
  changement ici.

## Notes de version

- La facture fournisseur porte, par ligne, un code TVA et la TVA facturée ; sa convention HT ou TTC suit celle de
  l'année ; la validation écrit l'impôt préalable codé, la part non déductible, l'impôt sur les acquisitions et la TVA
  d'importation. ⚠️ Contrat : taux contrôlé à la date (`400 VAT_RATE_NOT_VALID_AT_DATE`) sur la saisie et la complétion
  d'une pièce importée ; `VAT_CODE_REQUIRED` à la validation (#396).

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
