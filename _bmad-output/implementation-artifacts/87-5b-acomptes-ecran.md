# Story 87-5b : Les acomptes du décompte annuel, l'écran

Status: ready-for-dev

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception). Fiche écrite le 2026-12-10 en
mode non interactif, en même temps que les fiches 87-4 et 87-5a, qui peuvent encore bouger : elle s'appuie sur les
**noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à
la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 85, 86 et TVA-4b, pour que la validation
le recontrôle. Story découpée au kickoff : elle ne se découpe pas davantage. **Aucune migration, aucune route.** Les
choix sont sous « Choix autonomes et questions produit » (`C-5b-k`, `Q-5b-k`), à reporter au registre par
l'orchestrateur. **Développement après 87-5a** et après la reprise de l'Epic TVA-4b (tva4b-5 et tva4b-6 développées).*

## Story

En tant que **comptable ou administrateur d'une société au décompte annuel** (et, en lecture, tout utilisateur),
je veux **un écran qui liste les acomptes de l'année et permet de saisir, modifier et supprimer ceux que l'AFC m'a
facturés (montant, échéance, référence RF, note), qui me dit lesquels sont payés avec un lien vers l'écriture de
paiement, qui me montre au rapprochement bancaire le paiement d'un acompte comme une proposition à accepter, et qui
affiche sur le décompte annuel ce qui reste à payer après les acomptes, avec l'avertissement quand ils paraissent trop
bas**,
afin de **suivre mes acomptes de TVA sans tableau à part, de les payer par le chemin ordinaire du rapprochement, et de
savoir ce que je dois encore à l'AFC au moment de déposer le décompte annuel**.

## Contexte

- **Ligne du fichier d'epic** : « liste et saisie des acomptes de l'année, statut payé, proposition au rapprochement,
  reste à payer à l'écran du décompte annuel, avertissement de révocation ; manuel ; captures ; E2E ». Dépend de 87-5a,
  tva4b-5, tva4b-6. Mission : « réemploie l'affichage de tva4b-6 » au rapprochement ; « panneau *Paiement* de
  tva4b-5 » pour le reste à payer ; « lien depuis l'échéancier (87-4) ».
- **Conception** § 6.3 (acomptes saisis, payés contre le compte de décompte, imputés par le décompte annuel,
  avertissement de révocation), § 0 principe 6 (un appariement propose, il ne crée jamais) ; `CLAUDE.md` § *Recette
  visuelle* (captures de chaque état touché, thème clair).
- **Registre** : Q-0-4 (acompte trop bas : signalé à l'écran, jamais bloquant).

### Ce qui existe et se réemploie (DRY), lu au code du worktree (branche `epic/tva-7-recu`, tête `061a2389e`)

- **Les écrans de TVA** : *Mensuel → Décompte TVA* (`frontend/src/routes/(app)/vat/+page.svelte`,
  `VatFormScreen.svelte`, état dans l'adresse par `lib/features/vat-form/vat-form-url.ts`) ; le dossier du dépôt
  `frontend/src/lib/features/vat-returns/` : `VatFilingSection.svelte`, `VatFilingPanel.svelte` (version courante
  déposée, repère `<!-- 84-6b : pièces -->`, puis les panneaux de tva4b-5), `VatReturnFiledView.svelte`,
  `vat-returns.api.ts` (gestes en `{ retry: false }`, `apiClient.delete(url, body)`), `vat-returns.types.ts`
  (`VatReturnDetail`), `vat-returns-labels.ts` (`vatReturnPayablePhrase`, `vatReturnStatusLabel`),
  **`vat-returns-access.ts:10` `canWriteVatReturns(role)`** (Administrateur ou Comptable — seule condition d'écriture
  du dossier) ; `vat-returns.test-helper.ts` (fixtures).
- **Les réglages par année** : `lib/features/vat-settings/vat-settings.api.ts:29` `getVatSettings()` (années réglées,
  périodicité, méthode) ; libellés `lib/shared/utils/vat-method-label.ts`.
- **Le rapprochement** : `lib/features/reconciliation/ReconciliationProposals.svelte` (affiche `candidates[0]` par
  genre, construit le corps d'*Accepter* par genre ; patron de la facture fournisseur, Story 30-1b),
  `CancelReconciliationDialog.svelte` (dit, selon `kind`, ce que l'annulation défait),
  `failed-proposal-label.ts` (un libellé par code de `failed[]`, inventaire en tête, test qui compte les codes).
- **Saisie d'un montant** : `amountEntryPayload(raw)`, `amountEntryProblem(raw)`
  (`lib/features/journal-entries/balance.ts:173`, `:183` — « 1'250 » → `1250`, « 1.234 » ambigu) ; dates
  `formatSwissDate` (`lib/shared/utils/swiss-date.ts:67`) et le champ de date suisse des autres dialogues (patron
  `WriteOffDialog.svelte`) ; erreurs `ApiError`, `isApiError`, `errorMessageOf`, `isUnknownOutcome`
  (`lib/shared/utils/unknown-outcome.ts:29`), `notifyError`.
- **Lien vers une écriture** : `/journal-entries/{id}` ; patron « Voir l'écriture de règlement »
  (`routes/(app)/supplier-invoices/[id]/+page.svelte:1262-1269`).
- **Menu** : `routes/(app)/+layout.svelte:151` (`nav-vat-form`) ; 87-4 y ajoute `nav-vat-calendar`.
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (`sec:decompte-tva` `:521`,
  `sec:depot-tva` `:597`, `sec:concordance-tva` `:679`), `reconciliation-bancaire.tex` (où tva4b-6 écrit
  `sec:matching-tva` et complète `sec:annuler-rapprochement`).
- **Inventaire des titres d'onglet** : `routes/(app)/titres-d-onglet.test.ts` (toute page neuve pose un `<title>`).

Sur la branche `epic/tva-4b-comptabiliser` (fiches, lecture seule ; code à recontrôler après la reprise) :

- **tva4b-5** (`tva4b-5-ecran-comptabiliser-payer.md`) : panneaux *Comptabiliser* et *Paiement* sur le décompte
  déposé (dans `VatFilingPanel.svelte`, la concordance déposée et la vue d'une version passée, C-5-2) ; statut de
  paiement servi (`paymentStatus`, `paymentDueDate`, `interestFrom`, C-5-4) ; saisie RF et montant (C-5-5 : aucun
  contrôle ISO 11649 côté client ; C-5-6 : montant positif et sens) ; ligne 387 : « Les acomptes (`vat_instalments`)
  et le « reste à payer » du décompte annuel : Epic 87 (87-5b) » ; ligne 511 : l'Epic 87 « branche les acomptes et le
  « reste à payer » (87-5b) **ailleurs que dans ces panneaux** » ; aide E2E `settleVatReturnViaApi` (D-4 de tva4b-6).
- **tva4b-5**, suite : `formatRfReference(rf)` (groupes de quatre, pure) et `vatReturnPaymentStatusLabel` dans
  `vat-returns-labels.ts` (sa T3) ; aucun repère HTML propre : ses panneaux se montent après `<!-- 84-6b : pièces -->`
  de `VatFilingPanel.svelte`, dans `VatAnnualReconciliation.svelte` et dans la vue d'une version passée de
  `VatFilingSection.svelte` (`:309`, `VatReturnFiledView vatReturn={version}`, `version: VatReturnDetail`) (C-5-2) ;
  manuel : « Payer le décompte » (`sec:decompte-tva-payer`), la comptabilisation étant `sec:decompte-tva-comptabiliser`
  (tva4b-1).
- **tva4b-6** (`tva4b-6-rapprochement-ecriture-ecran.md`) : la candidate `vat_liability` affichée dans
  `ReconciliationProposals.svelte` (AC-1 : « Paiement du décompte TVA {période} », lien `/vat?returnId=`,
  `data-vat-return-id` ; AC-2 : écart ; AC-3 : corps d'acceptation ; AC-4 : bilan d'`accepted[]` ; AC-5 : codes de
  `failed[]` libellés ; AC-6 : phrase d'annulation et toast) ; **`VatReturnRef` et `vatReturnRefLabel(ref)`**
  (`vat-returns-labels.ts`, AC-14, C-6-2), employés par la candidate, le bilan, l'annulation **et** par deux sites qui
  ne visent jamais qu'un décompte (bandeau de la fiche d'écriture `vatSettlement`, AC-9 ; écart de concordance
  `settledVatReturn`, AC-13) ; limite écrite : « la cible « acompte » de `vat_liability` s'affichera par une branche de
  plus dans `ReconciliationProposals.svelte` et `vatReturnRefLabel` ne la couvre pas — à faire par l'Epic 87
  (87-5b) ».
- **tva4b-4** (forme du serveur, que tva4b-6 suit — reprise croisée de TVA-4b) : candidate `vatLiability: { target:
  { kind, id }, direction, rfReference, amountDue, amountGap, referenceMatched, vatReturn }` (AC-5), corps
  `{ type: "vat_liability", bankTransactionId, target: { kind, id } }` (AC-7), `accepted[].vatLiability: { target,
  direction, amountGap, referenceMatched }` (AC-9), vue et réponse d'annulation `vatLiability: { target, direction,
  vatReturn }` (AC-15), codes communs à toute cible : `VAT_LIABILITY_NO_LONGER_MATCHES` (`details: { target,
  rfReference, amountDue }`), `VAT_SETTLEMENT_ACCOUNT_MISSING`, `RECONCILIATION_TRANSACTION_NOT_DEBIT`, refus de
  l'exercice et du mappage partagé (AC-8). 87-5a ajoute, **frère** de `vatReturn` dans `vatLiability`,
  `vatInstalment: { year, sequence, dueDate }` (`vatReturn: null` pour un acompte).

### Ce qui manque

Aucun écran des acomptes ; la candidate « acompte » n'a pas de branche à l'écran de rapprochement ; le décompte annuel
ne dit pas ce qui reste à payer ; l'échéancier (87-4) n'a pas de lien vers la saisie.

## Acceptance Criteria

### A. L'écran des acomptes — `/vat/instalments`

**AC-1 — La page.** `frontend/src/routes/(app)/vat/instalments/+page.svelte` (`<svelte:head>` : « Acomptes TVA —
Kesh ») et `+page.ts` (`ssr = false`), tous rôles ; **pas d'entrée de menu** (C-5b-1) : on y arrive depuis
l'échéancier (AC-10), depuis le panneau du reste à payer (AC-8) et par l'adresse. Dossier
`frontend/src/lib/features/vat-instalments/` : `vat-instalments.types.ts` (formes des AC-7 à AC-10 de 87-5a),
`vat-instalments.api.ts` (`listVatInstalments(year)`, `createVatInstalment(body)`, `updateVatInstalment(id, body)`,
`deleteVatInstalment(id, version)` — gestes en `{ retry: false }`), `vat-instalments-labels.ts`,
`VatInstalmentsScreen.svelte`, `VatInstalmentPanel.svelte` (création et modification : un **panneau de la page**, C-5b-10),
`VatInstalmentDeleteDialog.svelte` (la confirmation, seule fenêtre de l'écran), et leurs tests.

**AC-2 — L'année et son contexte.** L'année dans l'adresse (`?year=`, entrée d'historique poussée au choix ; sans
`year`, l'année de `todayInZurich()` (`lib/shared/utils/local-date.ts:37`), qui ne sert qu'à choisir l'année à lire —
aucun statut ni aucune date n'en dérive, C-5b-8 : `GET /vat-instalments` et `GET /vat-calendar` exigent tous deux
`year` ; la liste sert bien `today` (87-5a AC-7, C-5a-15), mais seulement avec `year` : il ne dit pas quelle année lire, et
l'écran n'en tire aucun statut) ; sélecteur des années réglées (`getVatSettings`) et de l'année courante.
Sous le titre : le réglage servi (`setting` : méthode, périodicité ; `null` → « Année sans réglage TVA ») et,
pour une année non annuelle ou sans réglage, l'avis d'information « Les acomptes ne concernent que le décompte annuel (art. 86a LTVA) ;
vous pouvez tout de même saisir un acompte facturé par l'AFC. » (la saisie reste offerte, C-5a-1). `?highlight=<id>`
met en évidence une ligne (lien de l'échéancier).

**AC-3 — La liste.** Tableau `data-testid="vat-instalments-table"`, une ligne par acompte
(`data-testid="vat-instalment-row"`, `data-sequence`, `data-status`) : n°, échéance (`formatSwissDate`), montant
(`formatReportAmount`, « 1'500.00 »), référence RF (`formatRfReference` de tva4b-5, réemployée, valeur servie
entière en `data-value`), note, **statut** servi (badge à repère visuel **et** texte, libellés de 87-4 réemployés,
C-5b-5 : « Ouvert », « En retard », « Payé » ; toute autre valeur rendue brute) ;
pour « En retard », la phrase « Un intérêt moratoire court depuis le JJ.MM.AAAA (art. 87 LTVA) ; Kesh ne le calcule
pas, l'AFC le facture. » — **la clé de 87-4** (phrase d'intérêt de l'échéancier), réemployée, aucune troisième copie —
avec `interestFrom` **servi** (jamais recalculé) ; pour « Payé », le lien « Voir l'écriture de
paiement » (`/journal-entries/{paymentEntryId}`, `data-testid="vat-instalment-payment-entry"`). Les notices d'un
acompte (`notices[].message`, servies) sous sa ligne, avis d'avertissement. Sous le tableau, les acomptes **attendus**
non saisis (`expected` dont la séquence n'est pas saisie) en lignes grisées « Échéance légale — non saisi »
(`data-status="expected"`, libellé « Attendu » de 87-4 : c'est la catégorie de la ligne, non un statut calculé ;
aucun geste sur elles sauf *Saisir*, qui pré-remplit séquence et échéance, C-5b-3).

**AC-4 — Le résumé et la révocation.** Encadré `data-testid="vat-instalments-summary"` : total facturé, total payé,
et, si `summary.annualReturnId` n'est pas `null`, l'impôt du décompte annuel et le **reste à payer** (« 7'500.00 à payer
à l'AFC » / « 500.00 à recevoir de l'AFC », réemploi de `vatReturnPayablePhrase`) avec le lien vers le décompte
(`/vat?returnId=…`) ; sinon la phrase « Le reste à payer s'affiche une fois le décompte annuel déposé. ». Les notices
de la liste (`notices`, dont `VAT_INSTALMENTS_TOO_LOW`) en avis d'avertissement `border-warning`, message servi.

**AC-5 — Saisir, modifier, supprimer** (rôle `canWriteVatReturns`, C-5b-2 ; boutons absents pour un Lecteur).
- *Saisir un acompte* ouvre `VatInstalmentPanel` (`data-testid="vat-instalment-panel"`) : **un panneau de la page**,
  inséré entre le résumé et le tableau — le formulaire compte cinq champs, la règle d'interface du 2026-12-10 (C-0-16
  du registre) exclut la fenêtre (C-5b-10) ; un seul panneau à la fois (en ouvrir un autre remplace le premier, sans
  confirmation tant que rien n'est saisi ; si le premier porte une saisie non enregistrée, une confirmation simple, dialogue, C-5b-11), le focus passe à son premier champ, *Annuler* et la touche Échap le ferment (sans confirmation : abandon volontaire), le panneau défile dans la vue à
  l'ouverture, changer d'année le ferme (même confirmation si saisie non enregistrée ; « saisie non enregistrée » = un
  champ différent de sa valeur initiale — séquence et échéance proposées ne comptent pas, C-5b-11),
  le tableau reste lisible et utilisable autour de lui. Champs : séquence (1 à 3, la première libre proposée), échéance (proposée :
  la date légale de la séquence pour la méthode, lue dans `expected` ; vide si `expected` ne porte pas la séquence),
  montant (`amountEntryPayload`,
  `amountEntryProblem` sous le champ ; positif seulement, aucun sens à choisir), référence RF (rognée, envoyée telle
  quelle : aucun contrôle ISO 11649 côté client, le serveur juge et le message `VAT_RF_REFERENCE_INVALID` s'affiche
  **sous le champ** — patron tva4b-5 C-5-5 ; vide → `null` envoyé explicitement), note (rognée, `maxlength` 500 comme le
  serveur, 87-5a AC-8 ; vide → `null` envoyé explicitement). Envoi `POST` du corps `{ year, sequence, dueDate, amount,
  rfReference, note }` (87-5a AC-8 ; `year` = l'année de l'écran, jamais saisie), bouton
  désactivé pendant l'envoi ; succès : panneau fermé, toast « Acompte enregistré. », relecture — les notices de
  l'acompte (`notices`, celles de la réponse, resservies par la liste) paraissent **sous sa ligne** (AC-3), une seule
  source ; `409
  VAT_INSTALMENT_SEQUENCE_TAKEN` : message sous la séquence ; autre erreur : message servi ; issue inconnue
  (`isUnknownOutcome`) : relecture puis phrase « Vérifiez la liste : l'acompte a peut-être été enregistré. ».
- *Modifier* (ligne non payée) : même panneau, séquence affichée non modifiable (C-5a-4), corps `{ version, dueDate,
  amount, rfReference, note }` (forme de 87-5a AC-9 : `dueDate` et `amount` requis, `deny_unknown_fields`) ; ligne
  **payée** : seul le champ note est modifiable, les autres en lecture avec la phrase « Acompte payé : montant,
  échéance et référence ne se modifient plus. » ; le corps reste **complet** — `dueDate`, `amount` et `rfReference`
  recopiés **tels que servis** par la liste (chaînes inchangées, jamais relues d'un champ ; `rfReference` toujours
  envoyé, la chaîne servie ou `null`, jamais omis : une clé absente pourrait se lire comme un changement), `note`
  nouvelle, `version` — car 87-5a refuse en `400` un corps sans `dueDate` ni `amount` et en `409 VAT_INSTALMENT_PAID` un corps
  qui les change (C-5b-9) ; `409 OPTIMISTIC_LOCK_CONFLICT` :
  relecture et phrase de conflit (patron `PHRASE_CONFLIT` de `VatFilingPanel`) ; `409 VAT_INSTALMENT_PAID` : relecture
  et message servi.
- *Supprimer* (ligne non payée seulement ; absent sur une ligne payée) : confirmation, `DELETE` avec `{ version }`,
  `204` → relecture ; mêmes traitements de conflit.
- Aucun calcul d'échéance, de statut, de reste ou de révocation côté client (mutation M-1).

### B. Le rapprochement — la candidate « acompte »

**AC-6 — La proposition.** Dans `ReconciliationProposals.svelte`, la branche `vat_liability` de tva4b-6 gagne le cas
`vatLiability.target.kind = "vat_instalment"` (référence lue dans `vatLiability.vatInstalment`, frère de
`vatReturn`). **`vatLiabilityTargetLabel(vatLiability)` est la fonction de tva4b-6** (AC-1 : le `switch` sur
`target.kind` qui rend `vatReturnRefLabel(vatReturn)` pour `vat_return`, la phrase neutre
`reconciliation-vat-liability-unknown-target` pour un `kind` inconnu — C-6-12) ; **cette story n'y ajoute que le bras
`vat_instalment`**, qui rend `vatInstalmentRefLabel(vatInstalment)` (cette story, « 2027 n° 2 — échéance 30.08.2027 ») —
`vatInstalment` absent ou `null` : « n° { $id } » par `target.id`, repli de tva4b-6 AC-1 pour un décompte —, le type
structurel de la fonction gagnant `vatInstalment?` à côté de `vatReturn?`,
sans toucher au bras `vat_return` ni à celui de l'inconnu (C-5b-4, registre C-0-14). Le **cadre** de la ligne dépend du
genre, car celui de tva4b-6 (« Paiement du décompte TVA {cible} ») nomme un décompte : pour un acompte, « Paiement de
l'acompte TVA { $cible } » (clé neuve ; une cible acompte est toujours un paiement — `direction = payment`, 87-5a
AC-11 —, jamais « Remboursement ») ; le libellé de la référence est un **lien** vers
`/vat/instalments?year=2027&highlight=<id>` (au lieu de `/vat?returnId=`) ;
référence RF (si présente, `formatRfReference`), montant, écart (`amountGap` ; la
phrase de tva4b-6 AC-2 dit « du montant confirmé du décompte » : pour un acompte, une variante « … diffère de { $gap }
du montant de l'acompte ({ $amountDue }) : si vous acceptez, l'écart reste au compte de décompte de la TVA. », choisie
par un `switch` sur `target.kind`) et `referenceMatched` rendus par le **même** code que pour un décompte (aucune copie) ;
`data-candidate-type="vat_liability"`, `data-target-kind="vat_instalment"`, `data-vat-instalment-id` (et **pas** de
`data-vat-return-id`). *Accepter*
envoie `{ type: "vat_liability", bankTransactionId, target: { kind: "vat_instalment", id } }` (corps de tva4b-4 AC-7,
que tva4b-6 envoie déjà pour un décompte). Le **bilan** de l'acceptation (tva4b-6 AC-4) dit, pour un élément
d'`accepted[]` dont `vatLiability.target.kind = "vat_instalment"`, « Acompte TVA { $cible } : paiement rapproché. »
(`{ $cible }` relu de la candidate affichée **avant** la relecture qui suit le lot, comme tva4b-6 C-6-10, et, la candidate introuvable,
« n° { $id } » par `target.id` ; `accepted[]` ne porte que `target`), avec l'écart s'il y en a un.

**AC-7 — Refus et annulation.** `failed-proposal-label.ts` : libellés de `VAT_INSTALMENT_NOT_FOUND` (« L'acompte de
TVA n'existe plus. ») et `VAT_INSTALMENT_PAID` (« Cet acompte de TVA est déjà payé. ») ; les libellés des codes
**communs** aux deux cibles posés par tva4b-6 (`VAT_LIABILITY_NO_LONGER_MATCHES`, dont `details.target` peut être un
acompte ; `VAT_SETTLEMENT_ACCOUNT_MISSING` ; refus de sens et d'exercice) relus : aucun ne nomme « décompte » quand
`details.target.kind = "vat_instalment"` (formulation neutre « la dette de TVA » : `details` ne porte ni `vatReturn` ni `vatInstalment`, donc aucune référence n'y est lisible, tva4b-4 AC-7) ; l'inventaire en tête du fichier — relevé par les deux commandes de l'en-tête — `grep -ohE 'error_code: "[A-Z_]+"' crates/kesh-api/src/routes/reconciliation*.rs | sort -u` (`reconciliation_vat.rs` de tva4b-4 compris) et, pour `reconciliation_group.rs`, dont les codes s'écrivent sur une ligne à part, `grep -oE '"[A-Z][A-Z_]{4,}"'` sur le corps de `group_refusal_to_failed_proposal` —, plus les codes de `DbError::error_code()` que l'en-tête énumère — et le compte des codes du test **recomptés**. `CancelReconciliationDialog.svelte`,
genre `vat_liability` : la phrase de tva4b-6 AC-6, gabarit commun, nomme pour une cible acompte « … le paiement de
l'acompte TVA { $cible } sera retiré et l'acompte redeviendra à payer ; la transaction redeviendra à rapprocher. »
(date et exercice comme pour un décompte ; `{ $cible }` par `vatLiabilityTargetLabel` sur `vatLiability` de la vue — la
variable de cette phrase est propre à sa variante, tva4b-6 AC-6 gardant `{ $period }` pour celle du décompte —, la
phrase étant choisie par `target.kind`) ; le
toast de succès (`reconciliationCancelDoneMessage`) nomme l'acompte de même.

### C. Le décompte annuel — le reste à payer

**AC-8 — Le panneau des acomptes.** Un composant `VatInstalmentsSummary.svelte` (dossier `vat-instalments`), monté
dans `VatFilingPanel.svelte` (branche de la version courante) **après** les panneaux de tva4b-5 — eux-mêmes montés après
`<!-- 84-6b : pièces -->` ; repère `<!-- 87-5b : acomptes -->` posé juste après eux, sans modifier ces panneaux,
conforme à tva4b-5 l. 511 « ailleurs que dans ces panneaux » — et dans la vue d'une version passée de
`VatFilingSection.svelte` (`:309`, après les panneaux que tva4b-5 y monte), en lecture seule, **seulement** quand le
détail du décompte porte `instalments` non `null` (version initiale de la période unique d'une année annuelle, y
compris l'initiale remplacée — `superseded` —, 87-5a AC-10) : nombre d'acomptes, **impôt du décompte**
(`instalments.annualTax`, servi par 87-5a AC-10, D-5a (c)), total facturé, total payé, **reste à payer** (phrase de
`vatReturnPayablePhrase`), notice de révocation servie, lien « Gérer les acomptes » vers `/vat/instalments?year=…`
(`year` du détail), et la phrase « Le montant calculé du panneau *Paiement* est ce reste à payer : les acomptes payés
en sont déduits. » — car 87-5a fait de `computedAmountDue` le reste à payer pour ce décompte (87-5a AC-10, T-26), que
le panneau de tva4b-5 affiche comme « montant calculé par Kesh ». Le panneau *Paiement* garde son montant confirmé et
son écart : le serveur compare au reste à payer, l'écran n'ajoute rien à la comparaison. Aucune donnée ne vient d'une
seconde lecture : tout est dans le détail du décompte.

**AC-9 — Les types.** `VatReturnDetail` (`vat-returns.types.ts`) gagne `instalments?: VatReturnInstalments | null`
(`invoicedTotal`, `paidTotal`, `remainingToPay`, `count`, `notices`, et `annualTax` servi par 87-5a AC-10 ;
s'il est absent, la ligne « impôt du décompte » est omise, jamais recalculée) ; les candidates et vues du
rapprochement (`reconciliation.types.ts`) gagnent `vatLiability.vatInstalment: { year, sequence, dueDate } | null` ; fixtures de `vat-returns.test-helper.ts`
complétées (`instalments: null` par défaut).

### D. L'échéancier — le lien

**AC-10 — Depuis l'échéancier (87-4).** Dans `VatCalendarScreen.svelte`, section des acomptes (affichée dès que
`instalments` est servi non `null` — y compris hors année annuelle quand un acompte y est saisi, reprise de 87-4 ;
aucun test de périodicité côté client) : avec `source =
"legal"`, la phrase des échéances légales gagne le lien « Saisir les acomptes » (`/vat/instalments?year=…`, rôle
d'écriture ; pour un Lecteur, « Voir les acomptes ») ; avec `source = "recorded"`, chaque ligne mène à
`/vat/instalments?year=…&highlight=<instalmentId>`. Le test Vitest de 87-4 (T-30) est complété, non réécrit.

### E. Transverses

**AC-11 — i18n, quatre locales**, bloc `# Story 87-5b` (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) :
titre, colonnes, phrases (payé, reste, échéance légale, année non annuelle ou sans réglage, issue inconnue,
conflit, montant calculé du panneau *Paiement*), boutons, champs et erreurs du panneau, référence d'acompte
(`vatInstalmentRefLabel`), libellés de la candidate « acompte » (cadre de la ligne, écart, bilan), les deux libellés de
`failed[]`, la phrase d'annulation et le toast. **Aucune** clé de statut d'acompte, de phrase d'intérêt ni de
groupement RF : celles de 87-4 et de tva4b-5 sont réemployées (C-5b-5, C-5b-7). Traductions réelles. `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
**recompté** ; `npm run lint-i18n-ownership` vert.

**AC-12 — Manuel FR** (`.tex` seulement) : `rapports-comptables.tex`, après `sec:echeancier-tva` (87-4) :
`\subsubsection{Les acomptes du décompte annuel}` (`\label{sec:acomptes-tva}`) — quand l'AFC facture des acomptes
(art. 86a : un quart aux 30 mai, 30 août, 30 novembre en méthode effective et au taux forfaitaire ; une moitié au
30 août en TDFN), les saisir, les payer par le rapprochement (renvoi à `sec:matching-tva` de tva4b-6), le statut et
l'intérêt signalé, le reste à payer au décompte annuel et le montant calculé du panneau *Paiement* qui en tient compte
(renvoi à `sec:decompte-tva-payer` de tva4b-5 ; la comptabilisation, `sec:decompte-tva-comptabiliser` de tva4b-1,
impute les acomptes par le solde du compte de décompte), l'avertissement de révocation (moins de 50 % de l'impôt, 35 % en
TDFN ; Info TVA 15) et ce qu'on ne peut plus modifier d'un acompte payé. `reconciliation-bancaire.tex`,
`sec:matching-tva` : une phrase sur la cible acompte ; `sec:annuler-rapprochement` : une phrase. Renvoi depuis
`sec:echeancier-tva`. Une ou deux figures (captures de l'AC-13 retenues) dans `docs/manual/fr/screenshots/`. Aucun PDF.

**AC-13 — Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`, jointes au Dev Agent
Record et au prompt de revue) : (a) liste avec un acompte payé, un ouvert, un en retard, un attendu non saisi ;
(b) panneau de saisie ouvert dans la page avec le refus RF sous le champ, puis la ligne enregistrée avec sa notice (date inattendue)
sous elle ; (c) acompte payé en
modification (note seule) ; (d) avertissement de révocation dans le résumé ; (e) la candidate « acompte » au
rapprochement ; (f) la confirmation d'annulation ; (g) le panneau du reste à payer sur le décompte annuel ; (h) l'écran
d'un Lecteur (aucun geste).

**AC-14 — RBAC et multi-société.** Les gestes ne s'affichent que pour `canWriteVatReturns` ; le serveur reste juge
(un `403` s'affiche par son message). L'écran ne lit que les routes de la société de l'utilisateur ; aucun identifiant
d'une autre société n'est construit côté client.

**AC-15 — Aucune route, aucune migration, aucun changement de contrat.**

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle, cité au Change Log)** : (a) formes servies par 87-5a (AC-7 à AC-10, AC-12 de sa
  fiche) relues au code, dont `vatLiability.vatInstalment` et `instalments.annualTax` ; (b) tva4b-5 et tva4b-6
  développées : noms réels des composants, de l'emplacement des panneaux dans `VatFilingPanel` et `VatFilingSection`,
  de `formatRfReference`, de `VatReturnRef` et `vatReturnRefLabel`, de la branche `vat_liability`, du bilan, du toast
  d'annulation, de l'aide E2E `settleVatReturnViaApi` ; libellés de statut et phrase d'intérêt de 87-4 ;
  (c) 87-4 développée : `VatCalendarScreen.svelte` et son test ; (d) lignes citées au Contexte. (tous)
- [ ] **T1 — Tests d'abord** (section « Tests prescrits »), constatés rouges.
- [ ] **T2 — Écran des acomptes** (AC-1 à AC-5).
- [ ] **T3 — Rapprochement** (AC-6, AC-7).
- [ ] **T4 — Décompte annuel** (AC-8, AC-9).
- [ ] **T5 — Échéancier** (AC-10).
- [ ] **T6 — i18n** (AC-11), `sitesTotal` recompté.
- [ ] **T7 — Manuel et captures** (AC-12, AC-13).
- [ ] **T8 — Mutations** (section « Mutations prescrites »).
- [ ] **T9 — Gates** au dernier commit de code : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; `cargo
  fmt`/`clippy`/nextest ciblé si un catalogue i18n est lu par une garde Rust ; E2E partiel (`vat-instalments.spec.ts`,
  specs du rapprochement et des décomptes) ; E2E complet et `gate-ci` à la fin de l'epic.

## Dev Notes

### Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Vitest, `frontend/src/lib/features/vat-instalments/`**

- **T-1** `VatInstalmentsScreen.test.ts` : rendu des trois statuts servis d'un acompte saisi et d'une valeur inconnue
  (texte et `data-status`) et de la ligne attendue (`data-status="expected"`) ; phrase d'intérêt avec
  la date **servie** (fixture dont `interestFrom` n'est pas `dueDate + 1`) ; lien d'écriture d'un acompte payé ;
  notices servies sous la ligne ; attendus non saisis grisés ; résumé avec et sans décompte déposé ; révocation ;
  année non annuelle (avis, saisie offerte) ; Lecteur sans aucun bouton ; `highlight`.
- **T-2** `VatInstalmentPanel.test.ts` (panneau dans la page, aucune fenêtre ; un seul à la fois ; Échap le ferme ; ouvrir un autre panneau ou changer d'année sur une saisie non enregistrée → confirmation ; sur les seules valeurs proposées → aucune, C-5b-11) : corps exact du `POST` (« 1'500.50 » → `"1500.50"`, RF rognée telle quelle,
  note vide → absente ou `null`) ; date proposée = `expected` de la séquence ; « 1.234 » → problème sous le champ,
  bouton désactivé ; `VAT_RF_REFERENCE_INVALID` sous le champ RF ; `VAT_INSTALMENT_SEQUENCE_TAKEN` sous la séquence ;
  modification d'un acompte payé : le corps porte `dueDate`, `amount` et `rfReference` **égaux aux chaînes servies**
  (fixture dont les champs du formulaire, s'ils étaient relus, différeraient), la note nouvelle et `version` ; conflit
  de version → relecture ; issue inconnue → relecture et phrase.
- **T-3** `VatInstalmentDeleteDialog.test.ts` : corps `{ version }`, `204` → relecture ; absent sur une ligne payée.
- **T-4** `vat-instalments.api.test.ts` : URL et méthodes, `{ retry: false }` sur les gestes.
- **T-5** `vat-instalments-labels.test.ts` : `vatInstalmentRefLabel` (année, séquence, échéance suisse, « 2027 n° 2 —
  échéance 30.08.2027 ») ; aucun
  libellé de statut défini dans le dossier (les statuts passent par les libellés de 87-4).
- **T-6** `VatInstalmentsSummary.test.ts` : rendu avec `instalments` et masqué sans ; reste négatif → « à recevoir » ;
  notice de révocation ; lien vers `/vat/instalments?year=` ; phrase du montant calculé du panneau *Paiement* ;
  `annualTax` absent → ligne omise.

**Vitest, rapprochement** (`lib/features/reconciliation/`)

- **T-7** `ReconciliationProposals` : candidate `vat_liability` cible `vat_instalment` → cadre « Paiement de
  l'acompte TVA … » (et non « du décompte »), lien `/vat/instalments?year=…&highlight=…`, montant, variante de la phrase d'écart,
  `data-target-kind`, `data-vat-instalment-id`, aucun `data-vat-return-id` ; corps d'*Accepter* exact ; bilan
  « Acompte TVA … : paiement rapproché. » ; cible décompte inchangée (tests de tva4b-6 verts sans modification).
- **T-8** `vatLiabilityTargetLabel` (le test de tva4b-6, complété et non réécrit) : le bras `vat_instalment` rend
  `vatInstalmentRefLabel` (`vatInstalment` absent → « n° { $id } ») ; les bras `vat_return` et inconnu (phrase neutre, jamais celle d'un décompte) inchangés,
  leurs assertions de tva4b-6 vertes sans modification.
- **T-9** `failed-proposal-label.test.ts` : les deux codes neufs libellés ; `VAT_LIABILITY_NO_LONGER_MATCHES` avec
  `details.target.kind = "vat_instalment"` ne dit pas « décompte » ; compte des codes recompté.
- **T-10** `CancelReconciliationDialog` : phrase de la cible acompte (gabarit de tva4b-6, date et exercice) ; toast.

**Vitest, décompte et échéancier**

- **T-11** `VatFilingPanel` et `VatFilingSection` (vue d'une version passée) : le panneau des acomptes monté pour un
  détail portant `instalments`, absent sinon ; les panneaux de tva4b-5 inchangés (leurs tests verts).
- **T-12** `VatCalendarScreen` (87-4, T-30 complété) : lien « Saisir les acomptes » (`legal`) et lien par ligne
  (`recorded`, `highlight`).

**E2E, `frontend/tests/e2e/vat-instalments.spec.ts`** (cinq parcours, T-20 à T-24 ; montage par l'API : année annuelle effective réglée,
inscription, compte de décompte, compte bancaire lié au grand livre ; chaque parcours ouvre l'écran avec `?year=` explicite — l'année par défaut vient de l'horloge du navigateur, non de celle du serveur ; échéances choisies **après** la date du jour
du serveur pour les statuts « Ouvert » attendus, et une échéance passée pour « En retard » — le statut se lit,
l'E2E ne dépend pas de la date du run)

- **T-20** saisir trois acomptes par l'écran (le troisième avec une RF invalide d'abord : message sous le champ, puis
  corrigée) ; la liste les montre « Ouvert » ; modifier le montant du deuxième ; supprimer le troisième.
- **T-21** paiement : un relevé saisi à la main (débit égal au premier acompte, RF dans la référence) → la candidate
  « Acompte TVA … n° 1 » au rapprochement ; *Accepter* → l'écran des acomptes dit « Payé » et le lien d'écriture mène
  à l'écriture banque ↔ compte de décompte ; la suppression n'est plus offerte ; annuler le rapprochement → « Ouvert ».
- **T-22** décompte annuel : dépôt de l'initial (aide de montage existante) → le panneau des acomptes montre le reste
  à payer et le lien « Gérer les acomptes ».
- **T-23** échéancier : le lien « Saisir les acomptes » ouvre l'écran à la bonne année.
- **T-24** Lecteur : l'écran s'affiche sans aucun geste.
Captures de l'AC-13 prises au passage.

### Mutations prescrites (chacune jouée, rougeur relevée au Change Log, code rétabli)

- **M-1** l'écran calcule le statut « En retard » ou `interestFrom` depuis `dueDate` au lieu de lire la valeur servie
  → T-1.
- **M-2** le panneau relit `amount`, `dueDate` ou `rfReference` d'un champ du formulaire (au lieu des chaînes
  servies) pour un acompte payé → T-2 ; le panneau omet `dueDate`/`amount`/`rfReference` du corps d'un acompte payé → T-2.
- **M-8** la saisie s'ouvre dans une fenêtre modale au lieu du panneau de la page → T-2, T-20.
- **M-3** *Supprimer* offert sur une ligne payée → T-3, T-21.
- **M-4** `canWriteVatReturns` remplacé par un test de rôle recopié qui oublie le Comptable → T-1 (Comptable voit les
  gestes).
- **M-5** le bras `vat_instalment` absent, ou un bras par défaut qui libelle tout comme un décompte → T-8, T-7.
- **M-7** le lien de la candidate « acompte » pointe vers `/vat?returnId=<id>` → T-7.
- **M-6** le panneau des acomptes monté sans condition → T-11.
- **M-9** le remplacement du panneau écrase une saisie non enregistrée sans confirmation, ou demande confirmation sur les
  seules valeurs proposées → T-2.

### Inventaire

La story n'écrit aucune donnée par un chemin neuf : tous ses gestes passent par les routes de 87-5a et du
rapprochement (tva4b-4). L'inventaire utile est celui des **branches par genre de cible** à l'écran : après la story,
`grep -rn "vat_return'\|\"vat_return\"\|kind === 'vat_return'" frontend/src` ne doit rendre que des sites qui traitent
aussi `vat_instalment` par un `switch` exhaustif (ou le libellé unique `vatLiabilityTargetLabel`) ; chaque site restant
est nommé au Change Log avec sa raison (relevé à l'étape 0, recompté à la fin). Second relevé, clos de même :
`grep -rn "vatReturnRefLabel(" frontend/src` — chaque appel reçoit soit un `vatLiability` (candidate, bilan,
annulation, toast : déjà remplacé par `vatLiabilityTargetLabel` par tva4b-6 — vérifié, non refait ici), soit une
référence qui ne peut être qu'un décompte (bandeau `vatSettlement` de la fiche d'écriture, écart `settledVatReturn` de
la concordance : gardé, raison écrite) ; `vatLiabilityTargetLabel` reste **défini une fois**, par tva4b-6 (cette story
n'y ajoute que le bras `vat_instalment`, sans second fichier ni seconde fonction).

### Fichiers

- Neufs : `frontend/src/routes/(app)/vat/instalments/{+page.svelte, +page.ts}`,
  `frontend/src/lib/features/vat-instalments/*` (types, API, libellés, écran, panneau de saisie, dialogue de suppression, résumé, tests),
  `frontend/tests/e2e/vat-instalments.spec.ts`, une ou deux figures sous `docs/manual/fr/screenshots/`.
- Modifiés : `frontend/src/lib/features/reconciliation/{ReconciliationProposals.svelte, CancelReconciliationDialog.svelte,
  failed-proposal-label.ts}` et leurs tests, `vatLiabilityTargetLabel` **de tva4b-6, dans son
  fichier** (nom relevé à l'étape 0 ; un bras de plus, son test complété) ; `vatReturnRefLabel` **inchangé**,
  `frontend/src/lib/features/reconciliation/{reconciliation.types.ts, reconciliation-cancel.ts}`,
  `frontend/src/lib/features/vat-returns/{VatFilingPanel.svelte, VatFilingSection.svelte, vat-returns.types.ts,
  vat-returns.test-helper.ts}` (et leurs tests),
  `frontend/src/lib/features/vat-calendar/VatCalendarScreen.svelte` (+ test), `crates/kesh-i18n/locales/*/messages.ftl`,
  `frontend/src/lib/shared/i18n-keys.test.ts`, `docs/manual/fr/chapitres/utilisateur/{rapports-comptables.tex,
  reconciliation-bancaire.tex}`.
- Aucune migration, aucune route, aucun PDF, pas de `CHANGELOG.md`.

### Dérogation à la règle de splitting

Non requise : frontend, catalogues i18n et manuel (trois modules). Les écrans touchés sont quatre (acomptes,
rapprochement, décompte, échéancier), mais chacun par une branche ou un composant monté, sans règle métier neuve.

### References

- Conception : § 0 (principe 6), **§ 6.3** ; `droit-tva.md` § 3.2, § 6.
- Fichier d'epic : principe 7, noms partagés, ligne 87-5b, interfaces TVA-4b (« écran du décompte (tva4b-5) où
  s'affiche le reste à payer »).
- Registre : Q-0-4. Fiches tva4b-5 (C-5-2, C-5-4, C-5-5, C-5-6, l. 387, l. 511), tva4b-6 (D-4, limite Epic 87).
- `CLAUDE.md` : § Recette visuelle, § E2E (le seul test qui vérifie la frontière HTTP), § Le prompt d'une passe doit
  nommer le manuel.

## Dépendances (ce que la fiche attend, à recontrôler par la validation et à l'étape 0)

- **D-5a — 87-5a (fiche sœur)** : (a) `GET /api/v1/vat-instalments?year=` à la forme de son AC-7 (`today` — non lu —, `setting`,
  `expected`, `instalments[]` avec `status`, `interestFrom`, `paymentEntryId`, `version`, `notices` ; `summary` ;
  `notices`) ; (b) `POST`, `PUT` (`{ version, dueDate, amount, rfReference?, note? }`), `DELETE` (`{ version }`) et
  leurs refus (`400 VALIDATION_ERROR`, `400 VAT_RF_REFERENCE_INVALID`, `404 VAT_INSTALMENT_NOT_FOUND`, `409
  VAT_INSTALMENT_PAID`, `409 VAT_INSTALMENT_SEQUENCE_TAKEN`, `409 OPTIMISTIC_LOCK_CONFLICT`) ; note seule modifiable
  sur un acompte payé — le `PUT` d'un acompte payé porte toujours `dueDate` et `amount` (inchangés) ; (c) champ
  `instalments` du détail `GET /vat-returns/{id}` (AC-10), non `null` aussi pour l'initiale remplacée, **avec
  `annualTax`** (l'impôt de l'initiale, comme `summary.annualTax` de la liste — écrit à 87-5a AC-10, à recontrôler au code à l'étape 0) ; (d) candidate `vatLiability.target = { kind: "vat_instalment", id }` et `vatLiability.vatInstalment: { year,
  sequence, dueDate }` (frère de `vatLiability.vatReturn`, `null`) ; vue et réponse d'annulation de même ; codes
  `VAT_INSTALMENT_NOT_FOUND` (`details: null`) et `VAT_INSTALMENT_PAID` (`details { vatInstalmentId, paymentEntryId
  }`) dans `failed[]` ; (e) `GET /vat-calendar` en `source: "recorded"` avec `instalmentId`.
- **D-4 — 87-4 (fiche sœur)** : `VatCalendarScreen.svelte` et la section des acomptes (phrase des échéances légales
  sans lien, prête à recevoir le lien) ; libellés des statuts d'acompte (`vat-calendar-labels.ts`) et la phrase de
  l'intérêt moratoire — l'écran des acomptes **réemploie** ces libellés (`expected`, `open`, `overdue`, `paid`, et
  toute valeur que 87-4 ajoute) et cette phrase au lieu d'en définir d'autres (C-5b-5).
- **D-4b — Epic TVA-4b** : (a) tva4b-5 : `VatFilingPanel.svelte`, `VatFilingSection.svelte` (vue d'une version
  passée) et l'emplacement de ses panneaux (après `<!-- 84-6b : pièces -->`), où monter le panneau des acomptes
  **hors** de ses panneaux ; `vatReturnPayablePhrase`, `formatRfReference`, les champs de paiement du détail ; (b)
  tva4b-6 : la branche `vat_liability` de `ReconciliationProposals.svelte`, son corps d'acceptation (forme de tva4b-4
  AC-7, `target`), le bilan d'`accepted[]`, `VatReturnRef` et `vatReturnRefLabel` (**inchangés**), et
  **`vatLiabilityTargetLabel`**, posé par tva4b-6 (AC-1, C-6-12 ; registre C-0-14) — cette story y ajoute le bras
  `vat_instalment`, la confirmation d'annulation du genre `vat_liability` et
  son toast, `failed-proposal-label.ts` et son compte ; `sec:matching-tva` et `sec:annuler-rapprochement` du manuel ;
  (c) tva4b-5 : `sec:decompte-tva-payer` (tva4b-1 : `sec:decompte-tva-comptabiliser`) ; aide E2E de dépôt et
  `settleVatReturnViaApi`. Si un nom diffère à la reprise, la fiche se réaligne à l'étape 0 et l'écrit au Change Log.
- **D-84 — Epic 84** : lien `/vat?returnId=` (84-4b), `VatFilingSection`, aides E2E de dépôt (`vat-returns.spec.ts`).
- **D-83, D-85, D-86, D-88** : aucune attente propre à l'écran (la méthode TDFN n'agit que par `expected` et les
  notices servies).

## Notes de version

- **Acomptes de TVA à l'écran** (*Échéancier TVA → Acomptes*, ou depuis le décompte annuel) : liste des acomptes de
  l'année avec leur statut (attendu, ouvert, en retard, payé) et le lien vers l'écriture de paiement ; saisie,
  modification et suppression d'un acompte non payé ; paiement proposé au rapprochement bancaire ; reste à payer et
  avertissement de révocation sur le décompte annuel.

## Choix autonomes et questions produit

### Choix

- **C-5b-1** — **Pas d'entrée de menu** pour les acomptes : l'échéancier (menu de 87-4) et le décompte annuel y mènent ;
  le menu *Mensuel* reste court. Alternative : une entrée « Acomptes TVA » (visible aussi pour les sociétés sans
  décompte annuel, sans objet pour elles).
- **C-5b-2** — **Condition d'écriture** : `canWriteVatReturns` réemployée (même rôle que le dépôt, C-5a-8), aucune
  seconde règle de rôle.
- **C-5b-3** — **Attendus non saisis affichés** avec *Saisir* pré-rempli (séquence et date légale) : la saisie suit le
  calendrier légal, l'utilisateur confirme le montant facturé.
- **C-5b-4** — **`vatLiabilityTargetLabel` appartient à tva4b-6** (décision du mainteneur, registre C-0-14 :
  « posé par tva4b-6, 87-5b y ajoute seulement le cas de l'acompte »). Cette story **n'écrit ni fichier ni fonction** :
  elle ajoute au `switch` exhaustif de tva4b-6 le bras `vat_instalment` (`vatInstalmentRefLabel`,
  `vat-instalments-labels.ts`), laisse intacts le bras `vat_return` (`vatReturnRefLabel`, propriété de tva4b-6) et celui
  du `kind` inconnu (phrase neutre, C-6-12), et complète le test de tva4b-6 au lieu de le réécrire. Les sites qui
  libellent une cible emploient déjà la fonction (tva4b-6) ; le bandeau de la fiche d'écriture et la concordance, qui ne
  visent qu'un décompte, gardent `vatReturnRefLabel`. Le **cadre** de phrase dépend du genre (« Paiement de l'acompte
  TVA … » contre « du décompte »), choisi par `target.kind` à la candidate, au bilan et à l'annulation. Alternative
  écartée : une seconde fonction de cette story (deux définitions du libellé d'une cible).
- **C-5b-5** — **Libellés de statut d'acompte et phrase d'intérêt communs** avec l'échéancier (87-4), un seul jeu de
  clés ; les lignes attendues non saisies portent la catégorie `expected` et son libellé.
- **C-5b-6** — **Panneau des acomptes hors des panneaux de tva4b-5**, monté seulement si le serveur sert
  `instalments` ; aucun test de périodicité côté client.
- **C-5b-7** — **Référence RF** affichée par `formatRfReference` de tva4b-5 (groupes de quatre, réemployée, aucune
  seconde définition), valeur entière en `data-value`, envoyée inchangée ; aucun contrôle côté client (patron
  tva4b-5 C-5-5).
- **C-5b-8** — **Année par défaut de l'écran** : celle de `todayInZurich()`, pour choisir l'année à lire seulement ;
  les statuts et dates restent servis. Motif : `GET /vat-instalments` et `GET /vat-calendar` exigent `year` ; `today`, que la
  liste sert (87-5a C-5a-15), ne vient qu'avec elle, si bien qu'une lecture de plus pour connaître l'année n'apporterait rien
  (l'écran ne lit pas `today`). Le jour exact de
  Zurich ne change que l'année proposée le 31 décembre ou le 1er janvier, que le sélecteur corrige.
- **C-5b-9** — **Modifier la note d'un acompte payé** : le corps du `PUT` reste complet, `dueDate`, `amount` et
  `rfReference` recopiés des chaînes servies (87-5a AC-9 : corps requis, valeurs identiques admises, changement refusé
  en `409 VAT_INSTALMENT_PAID`) ; aucune route ni forme neuve demandée à 87-5a.

- **C-5b-10** — **Saisie dans un panneau de la page** (règle d'interface du 2026-12-10, registre C-0-16) : le formulaire
  d'un acompte compte cinq champs (séquence, échéance, montant, référence RF, note) ; il s'ouvre dans un panneau inséré
  dans l'écran, non dans une fenêtre. La suppression, simple confirmation, reste un dialogue
  (`VatInstalmentDeleteDialog`). L'écran n'a pas de fiche à historique : pas de page propre par acompte.

- **C-5b-11** — **Remplacement d'un panneau ouvert** (règle d'interface du 2026-12-10, C-0-16) : ouvrir *Saisir* ou *Modifier* sur une autre ligne remplace le panneau courant ; si celui-ci porte une saisie non enregistrée, une confirmation simple (dialogue, `VatInstalmentDeleteDialog`-patron) demande d'abandonner la saisie avant de remplacer, sinon le remplacement est immédiat ; la même règle vaut pour le changement d'année. La confirmation est une seconde
  utilisation du patron de `VatInstalmentDeleteDialog` (primitive `lib/components/ui/dialog`), sans composant de plus
  que son texte. Alternative écartée : griser les autres gestes tant qu'un panneau est ouvert, qui gêne la lecture du tableau.

### Questions produit

- **Q-5b-1** — **Saisie d'un acompte hors année annuelle** : offerte, avec l'avis d'information (C-5a-1 ; l'AFC peut
  facturer autrement). À confirmer.
- **Q-5b-2** — **Faut-il proposer de saisir les trois acomptes d'un coup** (montants égaux, un quart de l'impôt de
  l'année précédente) ? Tranché **non** : l'AFC fixe les montants, Kesh ne les devine pas (principe 6) ; *Saisir*
  pré-remplit seulement séquence et date.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle A) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 9 LOW** avant
  remédiation, tous de la fiche d'origine (aucun recyclage). HIGH : la modification d'un acompte payé envoyait la note
  et `version` seules, corps que 87-5a AC-9 refuse (`dueDate`, `amount` requis) — corps complet aux chaînes servies
  (AC-5, T-2, M-2, C-5b-9). MEDIUM : (1) libellé de cible — `vatLiabilityTargetLabel` défini une fois par cette story
  (`reconciliation/vat-liability-label.ts`), qui appelle `vatReturnRefLabel` de tva4b-6, inchangé et toujours sien,
  et ne le remplace qu'aux sites d'une cible (C-5b-4, inventaire, Fichiers) ; (2) candidate « acompte » incomplète
  face à tva4b-6 — lien vers l'écran des acomptes, `data-vat-instalment-id`, phrase d'écart, bilan, toast, codes
  communs sans « décompte », `vatLiability.vatInstalment` frère de `vatReturn` (AC-6, AC-7, AC-9, T-7 à T-10, M-7) ;
  (3) renvoi du manuel `sec:comptabiliser-tva` inexistant → `sec:decompte-tva-payer` (tva4b-5) et
  `sec:decompte-tva-comptabiliser` (tva4b-1) (AC-12, D-4b) ; (4) DRY — libellés de statut, phrase d'intérêt (87-4) et
  `formatRfReference` (tva4b-5) réemployés, aucune clé de statut neuve (AC-3, AC-11, T-5, C-5b-5, C-5b-7) ; (5) année
  par défaut irréalisable (`today` absent de la liste, routes à `year` requis) → `todayInZurich()` pour l'année seule
  (AC-2, C-5b-8) ; (6) panneau du décompte — `computedAmountDue` devenu le reste à payer, dit par une phrase, impôt
  `instalments.annualTax` attendu de 87-5a, montage dans la vue passée de `VatFilingSection.svelte`, initiale
  `superseded` (AC-8, AC-9, T-6, T-11, D-5a, Fichiers). LOW remédiés : ligne attendue `data-status="expected"`,
  emplacement réel des panneaux de tva4b-5, taux forfaitaire au manuel, notices sous la ligne (capture (b)), dates de
  l'E2E indépendantes du jour du run, note vide → `null`, échéance proposée vide hors `expected`, section des acomptes
  de l'échéancier sur `instalments` servi (reprise de 87-4), corps d'acceptation cité de tva4b-4 AC-7, année sans
  réglage. Reprise croisée appliquée (`vatInstalment` frère de `vatReturn`, initiale `superseded`). Statut laissé
  `drafted`.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle B), lentille : la remédiation de la P1 : **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 3 LOW** avant remédiation. HIGH de la P1 (corps complet du `PUT`) vérifié juste à 87-5a AC-8/AC-9 ;
  M-2 à M-6 de la P1 relus, sans défaut. MEDIUM : (1) **recyclage de la remédiation M-1 de la P1** — elle faisait
  définir `vatLiabilityTargetLabel` par cette story dans un fichier neuf, contre la décision du mainteneur (registre
  C-0-14, reprise croisée) : la fonction est posée par tva4b-6 (AC-1, C-6-12), cette story n'y ajoute que le bras
  `vat_instalment` (C-5b-4 réécrit, AC-6, inventaire, Fichiers, D-4b, T-8, M-5) ; (2) **fiche d'origine** — le
  formulaire de cinq champs s'ouvrait dans une fenêtre, contre la règle d'interface du 2026-12-10 (C-0-16) : panneau de
  la page `VatInstalmentPanel`, la suppression restant un dialogue (AC-1, AC-5, AC-11, AC-13, T-2, M-2, M-8, C-5b-10) ;
  (3) **recyclage de la remédiation M-2 de la P1** — le cadre « Paiement du décompte TVA {cible} » de tva4b-6 nomme un
  décompte, et « valeur inconnue → `kind` brut » contredisait la phrase neutre de tva4b-6 (C-6-12) : cadre par genre
  (acompte : toujours un paiement), bilan et annulation en `{ $cible }`, bras inconnu laissé à tva4b-6 (AC-6, AC-7,
  T-7, T-8). LOW remédiés : `rfReference` du `PUT` d'un acompte payé toujours envoyé (jamais omis) ; `maxlength` 500 de la
  note ; E2E ouverts avec `?year=` explicite (horloge du navigateur). Taux : aucun taux dans la fiche (grep `8.1`
  vide). Reprises croisées de la fiche vérifiées (`vatInstalment` frère de `vatReturn`, initiale `superseded`,
  `annualTax` et `year` requis à signaler). Statut laissé `drafted` (MEDIUM rendus ; P3 requise).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), lentille : la remédiation de la P2. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW**. Aucun CRITICAL ni HIGH, donc aucune affirmation de présence ou
  d'absence de texte à vérifier par `grep -nF` ; les textes cités ont été relus au fichier final. Reprises croisées de la fiche vérifiées : `vatInstalment`
  frère de `vatReturn` et initiale `superseded` (87-5a AC-9, AC-10), `vatLiabilityTargetLabel` posée par tva4b-6
  (registre C-0-14, tva4b-6 AC-1 et C-6-12), `year` requis par `GET /vat-calendar` (87-4), `annualTax` servi (87-5a
  AC-10) ; reprises sans objet pour cette fiche (signature du service de l'échéancier, 87-4 : la fiche ne l'appelle pas).
  MEDIUM (recyclage de la remédiation P1, « codes communs sans décompte ») : AC-7 renvoyait à `vatLiabilityTargetLabel`
  « quand `details` la porte », or `details` de `VAT_LIABILITY_NO_LONGER_MATCHES` (tva4b-4 AC-7) ne porte ni `vatReturn`
  ni `vatInstalment` : la condition ne se réalisait jamais. Remédié : formulation neutre seule (AC-7). LOW remédiés :
  (1) AC-5, panneau remplacé sur une saisie non enregistrée — règle laissée floue ; tranchée, C-5b-11, T-2 (recyclage de
  la P2) ; (2) « neuf » parcours E2E contre cinq identifiants T-20 à T-24 — « cinq » (fiche d'origine) ; (3) `annualTax`
  du détail déjà servi par 87-5a AC-10 — AC-8, AC-9, D-5a (c) le disent, la ligne reste omise si absente (reprise de la
  P1 close côté 87-5a) ; (4) inventaire de AC-7 : la commande de l'en-tête de `failed-proposal-label.ts` est nommée, avec
  `reconciliation*.rs` (`reconciliation_vat.rs` compris) ; (5) variable `{ $period }` de tva4b-6 AC-6 notée à reprendre
  là-bas (une seule variable `{ $cible }`) ; (6) bilan : `{ $cible }` relu de la candidate avant la relecture, renvoi à
  tva4b-6 C-6-10. Statut laissé `drafted` (MEDIUM rendu ; passe suivante requise).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), lentille : la remédiation de la P3. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW**. Remédiations de la P3 relues au code des fiches sœurs : formulation
  neutre de `VAT_LIABILITY_NO_LONGER_MATCHES` (juste : `details` ne porte que `{ target, rfReference, amountDue }`, tva4b-4
  AC-7), `annualTax` servi (87-5a AC-10), bilan relu avant la relecture (tva4b-6 C-6-10), cinq parcours E2E T-20 à T-24,
  reprises croisées de la fiche vérifiées. LOW remédiés : (1) C-5b-11 (recyclage de la P3) — « saisie non enregistrée »
  non définie, Échap et changement d'année muets, aucune mutation : définition (champ différent de sa valeur initiale),
  M-9, T-2 ; (2) `»` orphelin laissé par la P3 en D-5a (c) ; (3) recyclage de la P3 — la demande de renommer `{ $period }`
  chez tva4b-6 n'était pas nécessaire (variante propre), repli « n° { $id } » du bras `vat_instalment` et du bilan
  (tva4b-6 AC-1, AC-4), T-8 ; (4) inventaire d'AC-7 : la commande de l'en-tête omettait les codes sur ligne à part de
  `reconciliation_group.rs` ; (5) reprise de 87-5a (C-5a-15) : la liste sert `today`, la fiche disait le contraire (AC-2,
  C-5b-8, D-5a (a)) ; (6) fiche d'origine : corps du `POST` sans `year` (AC-5). Aucun finding au-dessus de LOW : statut
  passé à `ready-for-dev`.
