# Story 82-5b : Prestataires et règles de rapprochement codés — écrans

Status: drafted

<!-- Fille de `82-5-prestataires-regles-codes.md` (mère `split`, 2026-12-05, choix C-82-5-1). Les lignes citées valent
     à `4b904e8f6` (branche `epic/82-saisie-recodage`). Ce qui n'existe pas encore se cite par la fiche qui le
     promet. -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md` ;
conception § 12, ligne TVA-2.5). **Branche** : `story/82-5b-prestataires-regles-codes-ecrans`, partie de
`epic/82-saisie-recodage` **après la fusion de 82-5a**. **Issue** : refs #1605. **Migration** : aucune.

**Modules touchés : deux** — `frontend` (pages de revue PayPal, Stripe, Wise, page commune, propositions du
rapprochement bancaire), `kesh-i18n` (catalogues des quatre locales). Aucun fichier Rust de production.

## Dépendances

| Story | État au 2026-12-05 | Ce que cette fiche en attend |
|---|---|---|
| **82-5a** — serveur | fiche ouverte (`drafted`) | champ `vat` (`VatProposalView` : `status`, `vatCodeId`, `code`, `label`, `source`, `method`, `taxLine { accountId, amount }`, `nonDeductibleAmount`, `baseAmount`) des propositions de la revue (`fee`, `rule`, `card_group`) et des candidats de règle (AC-7 de sa fiche) ; `vatCodeId` à trois états des corps `fee`, `rule`, `card_group` et du `rule` bancaire (AC-5) ; codes de refus par proposition (AC-6) ; `warnings` des acceptées (AC-8) |
| **81-1b** — écran des codes | fiche ouverte (`drafted`, worktree `tva1-1b`) | feature `frontend/src/lib/features/vat-codes/` (types, client de `GET /api/v1/vat-codes`) : la liste des codes actifs du choix ; **employée**, non recopiée (si elle n'est pas fusionnée au démarrage : T0, client minimal à rebrancher, Change Log) |
| **81-5a** — formulaire | fiche ouverte (`drafted`) | la présentation d'un code (libellé « code — libellé », provenance « du compte » / « équivalent ») et ses clés i18n s'il en crée de réutilisables : reprises, non dupliquées |
| 81-3 — réglages | fusionnée | rien de plus que la `method` rendue par 82-5a |

## Story

En tant qu'**utilisateur qui revoit les propositions d'un compte PayPal, Stripe ou Wise, ou les propositions de règle
du rapprochement bancaire**,
je veux voir, **avant d'accepter**, le code TVA que Kesh posera et la ligne de TVA qu'il écrira, et pouvoir **choisir un
autre code ou aucun**,
afin que rien ne soit codé sans que je l'aie vu (« un appariement propose, il ne crée jamais »).

## Contexte

- La revue des prestataires est une page commune, `frontend/src/lib/features/provider/ProviderReviewPage.svelte`
  (759 lignes) : tableau des propositions (`:562-603`), colonne « Ce qui sera fait » (`provider-col-action`, `:571`)
  rendue par le snippet `proposalAction` de chaque page (`frontend/src/routes/(app)/reconciliation/paypal/+page.svelte:179-199`,
  `…/stripe/+page.svelte:154`, `…/wise/+page.svelte:109`) ; les corps d'acceptation se construisent par
  `acceptBodies` (`ProviderReviewPage.svelte:99`, appel `:348`). Précédent d'un choix **dans la ligne** : le compte de
  destination d'un retrait PayPal (`paypal/+page.svelte:180-195`, `<select>` par proposition).
- Les propositions du rapprochement bancaire : `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte`
  (candidat de règle `:830-853`, corps `rule` `:607-613`).

## Acceptance Criteria

**AC-1 — La revue des prestataires montre le code proposé.** Pour une proposition `fee`, `rule` ou `card_group` dont
`vat` est présent, la colonne « Ce qui sera fait » ajoute, sous le texte actuel, une ligne :
- `coded` : « TVA : *code — libellé* » et, s'il y a une ligne de TVA, « dont TVA *montant* (compte *numéro*) » ;
  une part non déductible : « dont *montant* non déductible » ; la provenance en petit (« défaut du compte » /
  « équivalent pour la méthode … ») ; en TDFN ou taux forfaitaire : « TVA comprise, sans ligne de TVA » ;
- `vat` absent (aucun code proposé) : aucune ligne ajoutée — l'écran d'une société sans défaut ne change pas ;
- `foreign_counterparty`, `kind_not_automated` : « Sans code TVA (*motif*) — à recoder » ;
- `rate_missing` : avis « Aucun taux à cette date pour la catégorie *x* : l'acceptation sera refusée ; choisissez
  « Sans code » ou réglez le taux » ;
- `vat_account_missing` : avis « Aucun compte de TVA (rôle *x*) : l'acceptation sera refusée ; choisissez « Sans code »
  ou désignez le compte ».
Montants à la forme suisse de l'écran (`formatSwissAmount` ou l'aide existante de la page) ; clés i18n neuves dans un
bloc propre (AC-5).

**AC-2 — Choisir un autre code, ou aucun, avant d'accepter.** À côté de la ligne de l'AC-1 (statuts `coded`,
`rate_missing`, `vat_account_missing`, et, quand la société a des codes actifs, toute proposition `fee`, `rule` ou
`card_group` sans `vat`), un `<select>` étiqueté
« Code TVA » (patron du retrait PayPal, `paypal/+page.svelte:180-195`) offre : le code proposé (présélectionné), les
autres codes **actifs** de la société (feature `vat-codes` de 81-1b), et « Sans code ». Changer le choix **ne
recalcule pas** la ligne de TVA à l'écran (le serveur la calcule ; la phrase devient « TVA : *code choisi* — calculée
à l'acceptation ») — choix C-82-5-17. Le corps envoyé porte **toujours** `vatCodeId` : le code affiché, le code
choisi, ou `null` pour « Sans code » (C-82-5-11) ; pour une proposition sans `vat` laissée sur « Sans code » (présélectionné), le
champ n'est pas envoyé (proposition du serveur : aucune). Le choix
se garde par proposition (clé `proposalKey`) jusqu'au rechargement de la revue, comme celui du retrait. `card_group` :
un seul choix (la charge) ; les frais suivent leur compte (C-82-5-12), dit en petit sous le choix.

**AC-3 — Propositions de règle du rapprochement bancaire.** Même présentation (AC-1) et même choix (AC-2) sous le
candidat de règle (`ReconciliationProposals.svelte:830-853`) ; le corps `rule` (`:607-613`) porte `vatCodeId`. Les
autres candidats (factures) ne changent pas.

**AC-4 — Refus et avertissements.** Les codes de refus de 82-5a AC-6 (`VAT_RATE_MISSING_AT_DATE`,
`CONFIGURATION_REQUIRED` avec `role`, `VAT_CODE_NOT_FOUND`, `VAT_CODE_KIND_NOT_AUTOMATED`, et les dix de 81-4b) ont un
libellé dans `failed-proposal-label.ts` (`frontend/src/lib/features/reconciliation/failed-proposal-label.ts`) et dans
le compte rendu d'acceptation de la page commune ; s'ils ont déjà un libellé chez 81-5a (refus de 81-4b), il est
**réutilisé** (DRY). Un `warnings` non vide d'une proposition acceptée s'affiche dans le compte rendu (« Écart de TVA
sur l'écriture n° … »), lien vers l'écriture.

**AC-5 — i18n.** Clés neuves dans un **bloc propre** (`# Story 82-5b`) des quatre catalogues
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, préfixe `provider-vat-` (page commune) et
`reconciliation-vat-` (rapprochement), variables identiques dans les quatre locales (maillon 2 de
`i18n-entrees-a-variables.test.ts`) ; chaque site `i18nMsg` a son repli français égal à la valeur `fr-CH` ;
`sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la source (garde B), jamais
incrémenté de confiance ; `npm run lint-i18n-ownership` vert (fichiers sous `frontend/src/lib/features/`).

**AC-6 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex` : un paragraphe commun
aux §§ Wise (`:400`), PayPal (`:523`) et Stripe (`:583`) — ou un renvoi à un paragraphe unique —, « Le code TVA à
l'acceptation » : d'où vient le code (défaut du compte de contrepartie, équivalent pour la méthode de l'année), ce que
Kesh écrit selon la méthode (effective : ligne de TVA tirée du montant TVA comprise, la base absorbe l'arrondi ; TDFN
et taux forfaitaire : TVA comprise, sans ligne de TVA ; non assujetti : aucun code imposable), comment choisir un
autre code ou aucun, les refus (taux absent, compte de TVA absent), les limites (devise, acquisitions, rapprochement
manuel et éclatement non codés : recodage) ; `reconciliation-bancaire.tex` § « Application des règles » (`:257`) : la
même chose pour une règle, par renvoi. Le **`.tex` seul** est modifié (PDF régénérés à la release, CLAUDE.md
§ *Travailler à plusieurs développeurs*) ; le prompt de revue nomme le manuel et l'aplatissement du PDF à la release.
Manuel d'administration : inchangé.

**AC-7 — Captures (recette visuelle).** Sur une base de démonstration, thème clair : revue PayPal avec une proposition
`rule` codée en effective (ligne de TVA annoncée), une en TDFN, une `rate_missing`, le `<select>` ouvert, le compte
rendu d'un refus ; propositions du rapprochement avec un candidat de règle codé. Hors dépôt, sous
`kesh-gate-logs/epic-82/82-5b/`, jointes au Dev Agent Record et au prompt de revue.

**AC-8 — Tests.**
- Vitest : `ProviderReviewPage.test.ts` (ligne TVA par statut, `vat` absent sans ligne ajoutée, choix et corps envoyé :
  code affiché, autre code, `null`, champ absent sans `vat`) ; `ReconciliationProposals.test.ts` (idem pour la règle) ;
  `failed-proposal-label.test.ts` (nouveaux codes).
- E2E Playwright : `frontend/tests/e2e/reconciliation-rules.spec.ts` gagne un scénario (compte de produit à défaut
  « vente 8,1 % », règle, acceptation : l'écriture porte la ligne de base et la ligne de TVA, lues par l'API) et un
  scénario « Sans code » ; un spec de revue de prestataire (PayPal, import CSV de démonstration existant de
  `paypal-import.spec.ts`) avec une proposition `rule` codée, acceptée, lignes vérifiées par l'API — c'est le seul test
  qui voit `vatCodeId` traverser la frontière HTTP.

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** : 82-5a fusionnée (forme exacte de `vat`, de
  `vatCodeId`, des codes de refus) ; feature `vat-codes` de 81-1b et présentations de 81-5a (clés réutilisables) ;
  écarts au Change Log, ligne lue citée.
- [ ] **T1 — Types et constructeurs de corps** : `provider-review.types.ts` (`ProviderProposalBase.vat`), types des
  pages PayPal, Stripe, Wise, `reconciliation.types.ts` ; `acceptBodies` et le corps `rule` portent `vatCodeId`
  (tests d'abord).
- [ ] **T2 — Présentation et choix** (AC-1 à AC-3) : composant partagé `VatProposalLine.svelte` (feature `provider`,
  réutilisé par `ReconciliationProposals.svelte` : un seul composant), branché dans les trois `proposalAction` et sous
  le candidat de règle.
- [ ] **T3 — Refus et avertissements** (AC-4) ; **T4 — i18n** (AC-5) ; **T5 — manuel** (AC-6).
- [ ] **T6 — Captures** (AC-7) ; **T7 — E2E** (AC-8).
- [ ] **T8 — Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; E2E partiel des specs touchées
  par story ; E2E complet et `gate-ci` à la fin de l'epic.

## Dev Notes

- **Un seul composant** pour la présentation et le choix (DRY) : `VatProposalLine.svelte`, props `vat`, `codes`,
  `choice` (bindable), `testId`.
- **Accessibilité** : `<label class="sr-only">` pour le `<select>` (patron du retrait).
- **Pas de calcul de TVA à l'écran** : l'écran n'appelle ni `lineVatAmount` ni une fonction « TVA comprise » ; il lit
  les montants de `vat` (C-82-5-17).
- **Registres** : aucune route neuve ; RBAC inchangé (l'écran de revue est déjà réservé aux rôles qui acceptent).
- **Fichiers communs** : `ProviderReviewPage.svelte` et pages des prestataires (Epic 74, corrections des
  prestataires) ; `ReconciliationProposals.svelte` (Epic 88 : 88-1b, libellé `ACCOUNT_FROZEN` dans
  `failed-proposal-label.ts`) ; catalogues i18n (un bloc par story, `sitesTotal` recompté après fusion).

## Notes de version

- Revue PayPal, Stripe et Wise, et propositions de règle du rapprochement : le **code TVA proposé** et la ligne de TVA
  qui sera écrite s'affichent avant l'acceptation ; un choix permet un autre code ou « Sans code ».

## Choix autonomes et questions produit

Communs : fiche mère. Propres aux écrans :
- **C-82-5-17** — Un code choisi à la place du proposé n'est pas recalculé à l'écran (« calculée à l'acceptation ») :
  l'écran n'a pas le taux à la date ni le statut du code ; recalculer à l'écran dupliquerait la règle du serveur.
  Alternative : rappeler la revue pour ce choix (route de plus). Réversible.
- **C-82-5-18** — Le `<select>` est offert aussi sur une proposition codable sans `vat` quand la société a des codes actifs :
  l'utilisateur peut coder une contrepartie sans défaut, sans aller poser le défaut du compte. Sans codes actifs, rien
  ne s'affiche (société non concernée par la TVA : écran inchangé).

Questions : aucune propre aux écrans.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (fille 82-5b de la mère découpée). Statut `drafted`.
