# Story 82-1b : Assistant de TVA côté serveur — l'écran

Status: drafted

<!-- Fille de `82-1-assistant-tva-serveur.md` (mère `split`, découpée à sa création le 2026-12-05, choix C-82-1-8).
     Les dépendances, le contexte, les choix C-82-1-1 à C-82-1-7 et les questions Q-82-1-1 à Q-82-1-3 sont dans la
     mère. Lignes citées vérifiées au `grep -nF` sur `epic/82-saisie-recodage` à `4b904e8f6` : elles valent **avant**
     81-5a, qui touchera les mêmes fichiers ; T0 les relit. -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Branche** : `story/82-1b-assistant-tva-ecran`, partie de `epic/82-saisie-recodage` **après la fusion de 82-1a et de
81-5a** (et donc de 81-1b, 81-2b, 81-4a, 81-4b) dans la branche de l'epic. **Issue** : refs #396 (b, c) — aucun
mot-clé de fermeture. **Migration** : aucune.

**Modules touchés : deux** — `frontend` (assistant, formulaire, pages, tests, E2E) et `kesh-i18n` (textes, quatre
locales). Hors modules : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` et
`comptabilite-multi-devises.tex` (sans PDF : régénérés à la release). Aucun crate Rust touché hors catalogues.

## Dépendances

| Story | Ce que cette fiche en attend | État au 2026-12-05 |
|---|---|---|
| **82-1a** | `POST /api/v1/journal-entries/vat-assistant` (AC-3 : corps, réponse `lines[]` postable avec `part`, `amountMode`, `codeSource`, `vatSource`, `warnings`), refus `VAT_ASSISTANT_*` (AC-4) et leurs messages i18n | fiche drafted |
| **81-5a** | `LineDraft.vat` et `uid` (AC-7), l'envoi de `vat` au `POST` ; l'état `vatCodes` (AC-1, chargé par `listVatCodes()` de 81-1b) et le statut TVA de la date (AC-2, `getVatStatus(entryDate)`) tenus par le formulaire ; le module `vat-lines.ts` (AC-4), qui réemploie `lineVatAmount` ; l'affichage de l'écart (AC-6) et des refus sous la ligne (AC-8) ; **AC-9, que cette fiche remplace** (ci-dessous) | fiche drafted |
| **81-2b** | AC-3 : `VatPurchaseAssistant.svelte` charge les taux **à la date** (`vat-rates-at-date.svelte.ts`) — ce chargement **disparaît** avec le choix du taux | fiche drafted |
| **81-1b** | `frontend/src/lib/features/vat-codes/` (types `VatCode…`, `listVatCodes()`, libellés `vat-codes-labels.ts`) | fiche review |
| **81-3** | `VatStatusResponse.setting.pricesIncludeVat` et `.method` (`frontend/src/lib/features/vat-settings/vat-settings.types.ts:28-37`, `:58-64`) | fusionnée |
| **81-4b** | refus `VAT_*` rendus aussi par la route de 82-1a (`details.line` = rang dans `lines` de la réponse) | fiche drafted |

**Ce que cette fiche fait de 81-5a AC-9.** Elle le **remplace** : l'assistant ne pose plus de lignes non codées que le
formulaire coderait après coup ; il insère les lignes **déjà codées** rendues par la route. Disparaissent donc : la
proposition demandée à l'insertion pour la ligne de charge, le codage tardif repéré par `uid`, les règles de réponse
périmée de ce codage, le renoncement à coder quand `deductiblePct` < 100 (la route scinde). Restent, repris : la
confirmation de remplacement du brouillon (`JournalEntryForm.svelte:598-622`, modale `:1523-1545`), l'insertion par
`uid` frais (AC-7 de 81-5a), et l'absence de codage quand le compte d'impôt préalable désigné n'a pas le rôle
`VatRecoverable` — devenue le refus `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` affiché dans l'assistant. Les tests de l'AC-9
de 81-5a qui portent sur le codage tardif sont retirés (liste à T0, Change Log).

## Story

En tant qu'**utilisateur qui saisit un achat ou une vente à la main**,
je veux **un Assistant TVA, Achat ou Vente, où je choisis le compte, le code TVA (proposé), le montant de la pièce et sa
TVA facturée, et qui insère dans mon écriture les lignes codées que Kesh calcule**,
afin de **saisir la pièce telle qu'elle est** (TTC ou HT selon la convention de l'année, TVA facturée) et de ne plus
dépendre d'un calcul fait dans le navigateur.

## Acceptance Criteria

**AC-1 — L'Assistant TVA remplace l'assistant d'achat.** `VatPurchaseAssistant.svelte` (441 lignes) est remplacé par
`frontend/src/lib/features/journal-entries/VatAssistant.svelte`, monté au même endroit (`JournalEntryForm.svelte:993-1003`,
création seulement, `{#if !isEdit}`), titre « Assistant TVA », racine `data-testid="vat-assistant"`. Il porte : un
choix **Achat / Vente** (`vat-assistant-kind`, Achat par défaut) ; le **compte** (« Compte de charge » à l'achat,
« Compte de produit » à la vente, `AccountAutocomplete`) ; le **code TVA** (sélecteur, option par défaut « Proposé par
le compte », puis les codes **actifs** de `vatCodes` du genre `purchase` à l'achat ou `sale` à la vente, libellés par
81-1b) ; le **montant** ; la **TVA facturée** (facultative) ; la **contrepartie** ; en multi-devises, le **cours**
(AC-5) ; le bouton « Insérer les lignes » (`vat-assistant-insert`). Le choix d'un **taux** et le chargement de la liste
des taux (`getVatRates`, `VatPurchaseAssistant.svelte:9`, `:72-81` ; le chargeur daté de 81-2b) disparaissent.

**AC-2 — Le montant suit la convention de l'année.** Le libellé du montant se lit du statut de la date que tient le
formulaire (81-5a AC-2) : assujettie en méthode effective et `pricesIncludeVat` vrai → « Montant TTC » ; effective et
faux → « Montant HT » ; TDFN ou taux forfaitaire → « Montant TVA comprise » ; non assujettie ou statut inconnu →
« Montant ». La TVA facturée n'est offerte qu'en méthode effective (sinon masquée, et jamais envoyée). Après
l'appel, `amountMode` de la réponse fait foi : s'il diffère du libellé (statut changé entre-temps), l'assistant
n'insère rien et affiche l'avis « La convention de prix de l'année a changé : vérifiez le montant » avec le bon
libellé. Le montant se lit par la lecture du journal (`readJournalAmount`, règles de la 36-3 : apostrophe des milliers
admise, « 1.234 » ambigu, montant qui s'arrondit à 0.00 refusé), messages existants (`journal-entry-form-amount-*`,
`VatPurchaseAssistant.svelte:307-328`) ; même lecture pour la TVA facturée (0.00 admis).

**AC-3 — L'insertion appelle la route, puis insère.** « Insérer les lignes » appelle `POST
/api/v1/journal-entries/vat-assistant` (client neuf `postVatAssistant` dans `journal-entries.api.ts`) avec `kind`,
`date` (date de l'écriture du formulaire), les deux comptes, `vatCodeId` (absent sur « Proposé par le compte »),
`amount` et `invoicedVat` normalisés (point décimal, sans apostrophe). Bouton désactivé (et motif affiché, patron
d'aujourd'hui `:189-202`, `:400-432`) tant que : un compte manque, le montant n'est pas utilisable, les deux comptes
sont égaux, la date n'est pas valide, un appel est en vol, ou la saisie est figée (`canWriteEntry(phase)`). À la
réponse `200` : les `lines` deviennent des `LineDraft` (`uid` frais, `vat` recopié, `debit` / `credit` en chaînes, la
valeur `"0.00"` du côté vide devenant `''`, patron d'aujourd'hui), le code retenu s'affiche dans le sélecteur avec sa
source (« proposé par le compte », « équivalent pour la méthode »), et l'insertion passe par `handleAssistantApply`
(confirmation de remplacement si le brouillon n'est pas vierge, `:598-605`) ; le journal devient « Achats » à l'achat,
« Ventes » à la vente (`applyAssistant`, `:578-596`, gagne le journal dans son résultat) ; le libellé proposé
(seulement si le libellé est vide, comme aujourd'hui) : « Achat — {code} » / « Vente — {code} », ou « Achat » /
« Vente » sans code. Les `warnings` de la réponse s'affichent dans l'assistant après l'insertion (« TVA facturée 8.15,
attendue 8.10 : vérifiez la pièce ») ; elles n'empêchent rien. Une réponse arrivée après un changement de date, de
genre ou d'un compte, ou alors que la saisie s'est figée, est **ignorée** (jeton d'appel, patron `fxLookupToken`,
`:145-162`). Refus `400` : le message du serveur s'affiche dans l'assistant, sans rien insérer (`VAT_ASSISTANT_*`,
`VAT_CODE_*` et les refus de 81-4b, avec la ligne nommée) ; erreur réseau : avis générique, rien n'est inséré, la saisie
de l'assistant reste.

**AC-4 — Le calcul frontal retiré.** `frontend/src/lib/features/journal-entries/vat-purchase.ts` est **supprimé** :
`buildPurchaseVatLines` (`:77-103`), `purchaseVatEntry` (`:150-159`), `foreignPurchaseVatEntry` (`:189-245`) et
`round2` (`:48-50`) disparaissent sans remplaçant ; `lineVatAmount` (`:40-45`) **déménage** dans `vat-lines.ts` (le
module de 81-5a, qui l'emploie déjà) avec ses tests, et ses importeurs suivent
(`frontend/src/lib/features/supplier-invoices/supplier-invoice-form.ts:11` — la facture fournisseur garde son calcul
jusqu'à TVA-5.5 —, `vat-lines.ts`) ; `isDraftLineNonEmpty` (`:253-260`) déménage dans `form-helpers.ts`
(importeur `JournalEntryForm.svelte:40`) ; `readHtAmount` et `htAmountProblem` (`:120-141`) deviennent la lecture des
montants de l'assistant dans `vat-assistant.ts` (module neuf, fonctions pures : lecture des montants, corps de la
requête, conversion de la réponse en `LineDraft`, libellé). `vat-purchase.test.ts` et
`VatPurchaseAssistant.fx.test.ts` sont remplacés par `vat-assistant.test.ts` et `VatAssistant.test.ts` (le client
d'API simulé). Contrôle : `grep -rn "vat-purchase'" frontend/src` ne rend rien ; `grep -rnF "lineVatAmount"
frontend/src` ne rend que `vat-lines.ts`, ses tests, `supplier-invoice-form.ts` et les usages de 81-5a.

**AC-5 — Devises (C-82-1-5).** En société multi-devises, les règles de 37-3b restent : la charge (ou le produit) et la
contrepartie ne peuvent être de deux devises différentes (`vat-assistant-two-currencies`), le sélecteur de l'autre
compte n'offre que CHF et la devise choisie (`accountsForCurrencies`), le cours est proposé par `lookupRate` et
modifiable (`vat-assistant-fx-rate`, validé par `readRate`). La route reçoit les montants **dans la devise de la pièce** ;
la conversion de sa réponse, dans `vat-assistant.ts`, reprend la règle de `foreignPurchaseVatEntry` (`vat-purchase.ts:201-230`) :
une ligne sur un compte en devise porte `foreign { amount, side, rate }` et son CHF `syncDerivedChf` ; une ligne sur
un compte CHF — la ligne de TVA toujours — reçoit `computeChf(montant, cours)` marquée `chfFromForeign`. Une ligne CHF
qui s'arrondit à 0.00 : refus `FX_LINE_ROUNDS_TO_ZERO` affiché, rien n'est inséré (comportement d'aujourd'hui,
`VatPurchaseAssistant.svelte:408-415`). L'écart d'un centime des arrondis reste soldé par le bouton de différence de
change du formulaire.

**AC-6 — Le compte d'impôt préalable ne passe plus par les pages.** La route choisit le compte de TVA (C-82-1-4) :
la propriété `recoverableAccountId` du formulaire (`JournalEntryForm.svelte:112-113`, `:145`) et sa lecture par les
pages (`routes/(app)/journal-entries/+page.svelte:65`, `:205-206`, `:425` ; `[id]/+page.svelte:402`, `:425`, `:615`)
sont retirées **si** 81-5a ne les emploie plus ailleurs (T0 le relit ; sinon elles restent et le Change Log le dit). Le
refus `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` (`not_configured` : « Désignez le compte d'impôt préalable [de TVA due] dans
Administration → Facturation » ; `wrong_role` : « Le compte désigné n'a pas le rôle de TVA attendu ») remplace l'avis
`vat-purchase-config-required` (`VatPurchaseAssistant.svelte:259-265`).

**AC-7 — i18n, quatre locales, gardes.** Clés neuves, bloc propre à la story, dans
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : `vat-assistant-title`, `-kind-purchase`,
`-kind-sale`, `-account-purchase`, `-account-sale`, `-code`, `-code-proposed`, `-code-source-account`,
`-code-source-equivalence`, `-amount`, `-amount-net`, `-amount-gross`, `-amount-vat-included`, `-invoiced-vat`,
`-invoiced-vat-hint`, `-counterparty`, `-insert`, `-description-purchase`, `-description-sale`, `-mode-changed`,
`-warning-deviation`, `-network-error`, `-two-currencies`, `-fx-rate`, `-same-account`, `-amount-below-centime`.
Retirées (plus aucun site) : les clés `vat-purchase-*` de `VatPurchaseAssistant.svelte` (`fr-CH/messages.ftl:427-440`),
**sauf** `vat-purchase-replace-title`, `-message`, `-confirm` (`:441-443`), employées par la modale du formulaire
(`JournalEntryForm.svelte:1531-1545`) et gardées telles quelles (C-82-1b-2). Gardes : parité des catalogues ;
`frontend/src/lib/shared/i18n-keys.test.ts` — `sitesTotal` (`:1458`) **recompté** depuis la source après les
changements (jamais incrémenté de confiance), entrée de propriété `VatPurchaseAssistant.svelte vat-category-` (`:1700`)
retirée ; `i18n-repli-divergent-actif.test.ts:231` (`vat-purchase-no-rates`) retirée ; `i18n-entrees-a-variables.test.ts`
(variables identiques) ; `npm run lint-i18n-ownership` vert ; `e2e-selecteurs-traduits.test.ts:177`
(`vat-purchase-assistant.spec.ts :: Valider`) suit le renommage de la spec.

**AC-8 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` : la mention de l'assistant à
`:21` (« L'assistant TVA achat applique la même règle à son montant HT… ») et le paragraphe « Remplacer le brouillon »
(`:47`) suivent le nouveau nom ; un paragraphe neuf « L'Assistant TVA » : Achat ou Vente, code proposé, montant TTC ou
HT selon la convention de l'année (*Paramètres → TVA*), TVA facturée prise telle quelle et écart averti (exemple :
TTC 108.15, TVA facturée 8.15), part non déductible portée au compte de la charge, en TDFN ou au taux forfaitaire aucune
ligne de TVA, société non assujettie : deux lignes ; ce qu'il faut configurer (compte d'impôt préalable et de TVA due
désignés et de rôle TVA) ; un avoir se saisit au formulaire (C-82-1-7). `comptabilite-multi-devises.tex:241-243` : le
paragraphe « Achat avec TVA en devise » suit (montant dans la devise, TVA calculée par Kesh, conversion au même cours),
capture `md-assistant-tva-usd.png` reprise. **Aucun PDF commité** (régénérés à la release). Le prompt de revue nomme
le manuel (`CLAUDE.md`, § *Le prompt d'une passe doit NOMMER le manuel*).

**AC-9 — Tests et E2E.**
- Vitest : `vat-assistant.test.ts` (lecture des montants, corps de la requête, conversion de la réponse en `LineDraft`
  CHF et en devise, ligne CHF à zéro, libellé) ; `VatAssistant.test.ts` (client simulé : libellé du montant par
  statut, TVA facturée masquée hors effective, bouton désactivé et motifs, insertion, refus affiché, `amountMode`
  divergent, réponse ignorée après un changement de date, warnings affichés) ; `JournalEntryForm.assistant.test.ts`
  (`:28` : le stub `test-stubs/VatAssistantStub.svelte` remplace le nouveau composant, chemin du `vi.mock` suivi) reste
  vert, le journal « Ventes » ajouté ; les tests de `lineVatAmount` et d'`isDraftLineNonEmpty` déménagent avec elles.
- E2E : `frontend/tests/e2e/vat-purchase-assistant.spec.ts` renommée `vat-assistant.spec.ts` et réécrite : achat
  effective HT (trois lignes codées, enregistrée) ; achat TTC avec TVA facturée à 5 centimes d'écart (avertissement,
  ligne au montant facturé, enregistrée) ; vente (trois lignes, journal « Ventes ») ; « 1.234 » refusé ; la
  confirmation de remplacement et son focus (78-3, `:150`) ; compte d'impôt préalable non désigné (refus affiché).
  Le montage de la société de démonstration pose inscription et année réglées (API de 81-3) ; T0 relit le seed E2E.
  `frontend/tests/e2e/fx-entries.spec.ts:307-316` suit les testids (`vat-assistant`, `vat-assistant-fx-rate`,
  `vat-assistant-insert`, sélecteur de code au lieu de `vat-purchase-rate`).
- **Captures** (recette visuelle, thème clair, hors dépôt sous `kesh-gate-logs/`) : assistant Achat en HT, en TTC avec
  TVA facturée, Vente, refus du compte non désigné, avertissement d'écart, assistant en devise ; jointes au Dev Agent
  Record et au prompt de revue.

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances** : fusions de 82-1a et de 81-5a (et 81-1b, 81-2b) dans la branche de
  l'epic ; forme réelle de la réponse de la route ; noms réels de l'état `vatCodes`, du statut de la date, de `uid`, de
  `LineDraft.vat` et de `vat-lines.ts` dans le formulaire de 81-5a ; ce que 81-5a a écrit de l'AC-9 (tests à retirer,
  lignes) ; emploi restant de `recoverableAccountId` (AC-6) ; seed E2E (inscription TVA de la société de
  démonstration) ; toutes les lignes citées ici (elles valent avant 81-5a). Écarts au Change Log, lignes lues citées.
- [ ] **T1 — Fonctions pures** (AC-4, AC-5) : `vat-assistant.test.ts` rouge, puis `vat-assistant.ts` ; déménagement de
  `lineVatAmount` et d'`isDraftLineNonEmpty` avec leurs tests.
- [ ] **T2 — Composant et formulaire** (AC-1, AC-2, AC-3, AC-6) : `VatAssistant.test.ts` rouge, puis le composant, le
  client `postVatAssistant`, `applyAssistant` (journal), retrait de `VatPurchaseAssistant.svelte` et de `vat-purchase.ts`.
- [ ] **T3 — i18n** (AC-7) : clés, retraits, `sitesTotal` recompté.
- [ ] **T4 — Manuel** (AC-8).
- [ ] **T5 — E2E et captures** (AC-9).
- [ ] **T6 — Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; parité i18n (`cargo test -p
  kesh-i18n`) et G9 (`textes_coherents.rs`) ; E2E partiel (`vat-assistant.spec.ts`, `fx-entries.spec.ts`,
  `journal-entries.spec.ts`) au dernier commit de code. Ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code (avant 81-5a)

- `VatPurchaseAssistant.svelte` : props `:29-55` (`accounts`, `accountsLoadError`, `recoverableAccountId`, `onApply`,
  `multiCurrency`, `entryDate`, `lookupRate`) ; taux `:68-89` ; lecture du HT `:106-108` ; gardes `:110-119` ; devise
  `:121-187` ; `canInsert` `:189-202` ; `insert()` `:204-238` ; gabarit `:241-441`.
- `JournalEntryForm.svelte` : imports `:40`, `:43` ; prop `recoverableAccountId` `:112-113`, `:145` ;
  `pendingAssistant` `:575` ; `applyAssistant` `:578-596` (journal forcé à « Achats » `:591`) ; `handleAssistantApply`
  `:598-605` ; effet de gel `:613-615` ; `confirmAssistantReplace` `:617-620` ; montage `:993-1003` ; modale
  `:1523-1545`.
- `vat-purchase.ts` : voir AC-4 ; `fx-lines.ts` : `newForeign` `:80`, `foreignChf` `:117`, `syncDerivedChf` `:132`,
  `applyLookup` `:298`.
- Stub de test : `test-stubs/VatAssistantStub.svelte` (53-1a), mocké par `JournalEntryForm.assistant.test.ts:28`.
- Manuel : `ecritures-comptables.tex:21`, `:47` ; `comptabilite-multi-devises.tex:241-243`.

### Pièges

- **Le brouillon de 81-5a porte des `uid`** : insérer des `LineDraft` sans `uid` casserait le repérage des lignes
  (AC-7 de 81-5a) ; T0 relit la fabrique des lignes.
- **Ne pas recalculer à l'écran** ce que la route rend (montants, TVA, scission) : l'écran convertit seulement les
  devises (C-82-1-5). Toute arithmétique de TVA restante dans `journal-entries/` hors `vat-lines.ts` (81-5a) est un
  défaut de cette story.
- **Une réponse périmée n'insère rien** (jeton d'appel) — même faute que celle que 37-3b a évitée pour les cours.
- **Le formulaire juge encore** : les lignes insérées passent ensuite par l'écart de 81-5a (AC-6) et les refus du
  `POST` (81-4b) ; l'assistant n'ajoute aucun contrôle qu'il ne tienne de la route.
- **Propagation** : greper `vat-purchase`, `VatPurchaseAssistant`, `recoverableAccountId`, `Assistant TVA achat` sur
  `frontend/`, les catalogues, le manuel, `docs/` et les tests après chaque correctif.

### Project Structure Notes

Neufs : `VatAssistant.svelte`, `vat-assistant.ts`, `vat-assistant.test.ts`, `VatAssistant.test.ts`,
`tests/e2e/vat-assistant.spec.ts` (renommée). Supprimés : `VatPurchaseAssistant.svelte`, `vat-purchase.ts`,
`vat-purchase.test.ts`, `VatPurchaseAssistant.fx.test.ts`. Modifiés : `JournalEntryForm.svelte`, `form-helpers.ts`,
`vat-lines.ts` (81-5a), `journal-entries.api.ts`, `supplier-invoice-form.ts` (import), les deux pages d'écritures
(AC-6), `test-stubs/VatAssistantStub.svelte` (commentaire), `JournalEntryForm.assistant.test.ts`,
`AccountAutocomplete.svelte:81` (commentaire qui cite l'ancien composant), `fx-entries.spec.ts`, les tests de gardes
i18n, les quatre catalogues, deux chapitres du manuel.

### Multi-société, RBAC, audit

L'écran ne lit que ce que la session autorise ; Consultation ne voit pas le formulaire de saisie (inchangé) ; aucun
audit (l'écriture enregistrée est auditée par le `POST`).

### References

- Conception (hors dépôt) § 1.3, § 1.4, § 3.1, § 12 (TVA-2.1). Fiches : mère `82-1-assistant-tva-serveur.md`,
  `82-1a-assistant-tva-route.md`, `81-5a-ligne-codee-formulaire.md` (AC-1, AC-2, AC-4, AC-6, AC-7, AC-9),
  `81-2b-taux-a-la-date-ecrans.md` (AC-3), `81-1b-codes-tva-ecran.md`. `CLAUDE.md` : *Recette visuelle*, *Test Locally
  First* (E2E), *Le prompt d'une passe doit NOMMER le manuel*.

## Notes de version

- **Assistant TVA** (écran de saisie d'une écriture) : l'assistant d'achat devient l'Assistant TVA, *Achat* ou
  *Vente* ; on y choisit un code TVA (proposé par le compte), on saisit le montant TTC ou HT selon la convention de
  l'année et la TVA facturée de la pièce ; les lignes insérées sont codées, et le calcul se fait au serveur.

## Choix autonomes et questions produit

Ceux de la mère (C-82-1-1 à C-82-1-7, Q-82-1-1 à Q-82-1-3). Propres à cette fille :

- **C-82-1b-1 — Insertion directe, sans aperçu dans l'assistant.** *Retenu* : la route est appelée à « Insérer les
  lignes » et ses lignes vont au formulaire, qui **est** l'aperçu (lignes modifiables, écart affiché, rien d'enregistré
  avant « Valider »). *Alternative* : un tableau d'aperçu dans l'assistant puis un second bouton (un clic et un écran de
  plus pour la même information). *Réversible* : oui.
- **C-82-1b-2 — Les clés de la modale gardent leur nom `vat-purchase-replace-*`.** *Retenu* : elles appartiennent au
  formulaire et ne changent pas de texte ; les renommer coûterait quatre catalogues et la garde des sélecteurs traduits
  pour rien. *Alternative* : `vat-assistant-replace-*`. *Réversible* : oui.
- **C-82-1b-3 — Le statut et les codes viennent du formulaire (81-5a), non d'un second chargement.** *Retenu* : props
  de l'assistant. *Alternative* : l'assistant appelle `getVatStatus` et `listVatCodes` lui-même (deux appels de plus par
  ouverture). *Réversible* : oui.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (`bmad-create-story`, non interactif), fille de 82-1 (C-82-1-8). Deux modules. Remplace
  l'AC-9 de 81-5a (assistant codé après coup) par l'insertion des lignes codées de la route de 82-1a, et retire le
  chargement daté des taux de l'assistant (81-2b AC-3). Choix C-82-1b-1 à C-82-1b-3. Lignes citées avant 81-5a : T0
  les relit.
