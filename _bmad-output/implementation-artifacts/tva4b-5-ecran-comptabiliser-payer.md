# Story tva4b-5 — L'écran du décompte : comptabiliser et payer

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en mode non interactif, sur `epic/tva-4b-comptabiliser`
(tête `61cf2ecb7`, kickoff de l'epic, partie de `75f6a73c5` de `epic/tva-4-depots` : 84-1 à 84-5 développées,
84-6a, 84-6b et 84-7 en `ready-for-dev`). Les fiches sœurs tva4b-1, tva4b-3 et tva4b-6 s'écrivent en même temps et
n'existent pas encore à cette tête : ce que cette story attend d'elles est à la section « Dépendances », sous les noms
partagés du fichier d'epic, et se recontrôle à l'étape 0 (T0). Lignes citées : ce commit, sauf mention. -->

## Story

En tant qu'**assujetti à la TVA (ou son comptable) qui tient ses livres dans Kesh**,
je veux, **sur l'écran d'un décompte déposé, voir l'écriture de décompte que Kesh propose, la confirmer (ou l'annuler),
puis saisir la référence RF et le montant de la partie paiement du PDF du portail et suivre si le décompte est payé,
ouvert ou en retard**,
afin que **le solde de mon compte de décompte dise exactement ce que je dois à l'AFC (ou ce qu'elle me doit), que le
paiement me soit proposé au rapprochement bancaire, et que je sache quand l'intérêt moratoire commence à courir**.

En tant qu'utilisateur en **Consultation** (rôle Lecteur), je vois l'écriture de décompte, la référence, le montant et
le statut du paiement, sans pouvoir rien changer.

- Epic **TVA-4b** (numéro à attribuer, clés provisoires `tva4b-…`), « Comptabiliser et payer le décompte de TVA »,
  #397 ; story **tva4b-5** du découpage du kickoff : l'écran ; le serveur est tva4b-1 (écriture de décompte) et
  tva4b-3 (référence RF et montant). Fichier d'epic : `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`.
- **Aucune migration.** **Aucun changement de contrat de l'API** : l'écran consomme les routes de tva4b-1 et tva4b-3
  (D-1, D-2), et `GET /api/v1/vat-returns/{id}` de 84-3a, enrichi par tva4b-1/tva4b-3 (D-1 (e), D-2 (c)).
  Aucun fichier de `crates/` n'est touché hors des catalogues `crates/kesh-i18n/locales/*/messages.ftl`.
- **Issue** : refs #397 (aucune fermeture : la PR de l'epic la ferme, tva4b-7).

## Ce que la conception demande (recopié, fait foi pour le développement)

- **§ 6.3** : « L'action *Comptabiliser* propose **une** écriture, datée de la fin de la période : en effective, le
  mouvement de la période sur la TVA due et sur l'impôt préalable passe au compte de décompte (rôle `VatSettlement`) ;
  en TDFN et en taux forfaitaire, l'impôt calculé passe au compte de décompte, contre un compte de produit ou de charge
  choisi ; pour un rectificatif ou une concordance, seul le delta se comptabilise. Le PDF du portail est le
  justificatif de cette écriture. Le solde du compte de décompte est la dette envers l'AFC, ou la créance d'un
  remboursement. Le paiement passe par le rapprochement bancaire ordinaire, qui **propose** l'appariement par la
  référence RF et le montant. »
- **§ 6.2** : le PDF du portail porte une partie paiement avec l'IBAN de l'AFC et la référence SCOR « RF… » ; « Kesh
  demande à l'utilisateur la référence RF et le montant, qu'il confirme. Il peut les préremplir si la lecture du texte
  du PDF les trouve : c'est une proposition. »
- **§ 0, principes 5 et 6** : Kesh refuse l'impossible, avertit sur le discutable ; l'écriture du décompte est une
  proposition que l'utilisateur confirme.
- **§ 3.3** : paiement 60 jours après la fin de la période (art. 86 al. 1 LTVA) ; l'intérêt moratoire (art. 87 LTVA)
  est **signalé** avec sa date de départ, **jamais calculé** : l'AFC le facture (registre, Q-0-4).
- **Droit** (`droit-tva.md` § 6) : paiement dans les 60 jours (art. 86 al. 1) ; intérêt moratoire dû sans sommation
  (art. 87 al. 1) ; intérêt rémunératoire dès le 61e jour d'un remboursement (art. 88 al. 4).

## Contexte au code (relevé à la tête `61cf2ecb7`)

- **L'écran du dépôt (84-3b, 84-4b, 84-5 développées)** — dossier `frontend/src/lib/features/vat-returns/`, clés
  `vat-returns-*` (C-3b-1) :
  - `VatFilingSection.svelte` lit la liste de l'année, rend la vue d'ensemble puis `VatFilingPanel` (`:319-332`), la
    vue d'une version passée (`showsVersion`, `:150`, `:268-312`, `VatReturnFiledView vatReturn={version}` `:309`),
    l'historique et la concordance annuelle (`:347`). `canWrite = canWriteVatReturns(role)` (`:58`).
  - `VatFilingPanel.svelte` (657 lignes) : brouillon (`:455-549`, repère `<!-- 84-6b : pièces (brouillon) -->`
    `:527`) ; version courante déposée ou rouverte (`showsFiled`, `:98`, `:551-656`) : `VatReturnFiledView` (`:577`),
    phrase d'immuabilité (`:578-585`), lien vers le verrou (`:586-591`), repère `<!-- 84-4b : rouvrir, historique -->`
    (`:592`), *Rouvrir…*, *Préparer le rectificatif*, puis **repère `<!-- 84-6b : pièces -->` (`:646`)** et la note du
    grand livre (`:647-652`). Props `current: VatReturnDetail | null`, `canWrite`, `onUpdated`, `onStale`, `role`
    (`:44-72`). Traitement d'un échec : `surEchec` (`:230-287`), conflit relu (`PHRASE_CONFLIT`, `:212-216`), issue
    inconnue (`isUnknownOutcome`, `:231`).
  - `VatAnnualReconciliation.svelte` : concordance déposée (`isFiled`, `:90`, branche `:593-603`, repère
    `<!-- 84-6b : pièces (concordance) -->` `:601`) ; le détail d'une concordance déposée **n'est pas lu** (seul le
    brouillon l'est, `loadDraft`, `:115-131`) ; `canWrite` `:86` ; relecture `relire()` `:134-137`.
  - `VatReturnFiledView.svelte` (78 lignes) : vue en lecture seule d'une version déposée, sans geste (réemployée par
    84-4b pour une version passée).
  - `vat-returns.api.ts` (`BASE = '/api/v1/vat-returns'`, `:26` ; gestes en `{ retry: false }`, `:48`, `:64`, `:94`,
    `:103` ; `apiClient.delete(url, body)` `:108`). `vat-returns-access.ts:11` : `canWriteVatReturns(role)` = `Admin`
    ou `Comptable` — **seule** condition d'écriture du dossier.
  - `vat-returns.types.ts` : `VatReturnDetail` (`:85-121`) porte `amountDue`, `rfReference`, `computedAmountDue`,
    `periodStart`, `periodEnd`, `method`, `kind`, `status`, `version` ; **il ne déclare pas `settlementEntryId`**,
    pourtant sérialisé par le serveur (`crates/kesh-api/src/services/depots_tva.rs:753`, `DetailDuDepot` `:727-768`).
  - `vat-returns-labels.ts` : `vatReturnPayablePhrase(payableRounded)` (`:215-223`, « { $amount } à payer à l'AFC »
    / « … à recevoir de l'AFC », négatif par `isNonZeroDelta` de `vat-returns-correction.ts`, montant par
    `formatReportAmount` de `reports/reports.api`), `vatReturnStatusLabel`, `shortHash`.
  - Fixture Vitest : `vat-returns.test-helper.ts` (`rfReference: null`, `:195`).
- **Le symétrique d'une écriture proposée puis confirmée existe** : `lib/features/fiscal-years/RevaluationPanel.svelte`
  (37-5, 537 lignes) — aperçu lu au montage (`load`, `:100-113`), jeton de requête contre les réponses tardives
  (`request`, `:79`, `:101-104`), relecture, `posting`, `postError`, liste des écritures passées (`posted`), date du
  jour de Zurich injectable (`today = todayInZurich()`, `:63-64`), lien de compte `AccountLink`. Cette story en reprend
  le patron (aperçu, jeton, relecture, état de passation), non le code (aucun cours, aucune case).
- **Lien vers une écriture** : `/journal-entries/{id}` (`routes/(app)/journal-entries/[id]/+page.svelte`) ; patron du
  lien d'une écriture de règlement : `routes/(app)/supplier-invoices/[id]/+page.svelte:1262-1269`
  (`data-testid="supplier-invoice-settlement-entry"`, « Voir l'écriture de règlement »).
- **Choix d'un compte** : `lib/features/journal-entries/AccountAutocomplete.svelte` (props `accounts`, `value`,
  `loadError`, `onRetry`, `onSelect`, `allowClear`, `markInvalid`, `requiredAccountType`, `:15-55`) ; liste par
  `fetchAccounts()` (`lib/features/accounts/accounts.api.ts:16`). Patron d'un compte d'arrondi manquant :
  `lib/features/invoices/WriteOffDialog.svelte:190-198` (avis `border-warning bg-warning/10`).
- **Montant saisi** : `amountEntryPayload(raw)` et `amountEntryProblem(raw)` (`lib/features/journal-entries/balance.ts:173`,
  `:183`, Story 36-18a : « 1'250 » → `1250`, « 1.234 » ambigu) — le seul lecteur des montants saisis hors journal.
- **Dates** : `formatSwissDate`, `formatSwissDateTime` (`lib/shared/utils/swiss-date.ts:67`, `:79`) ;
  `todayInZurich` (`lib/shared/utils/local-date.ts:37`).
- **Erreurs** : `ApiError { code, message, details?, status }` ; `isApiError`, `errorMessageOf` (le message traduit
  par le serveur) ; `isUnknownOutcome` (`lib/shared/utils/unknown-outcome.ts:29`) ; `notifyError` (`lib/shared/utils/notify.ts`).
- **Échéance au serveur** : `echeance_de_remise` (`crates/kesh-core/src/accounting/vat_annual.rs:865-873`) et
  `JOURS_DE_REMISE = 60` (`:55`) — 60 jours après la fin d'une période infra-annuelle, dernier jour de février pour la
  périodicité annuelle. L'écran ne recalcule **aucune** échéance (C-5-4).
- **Rôle de compte** : `VatSettlement` (`crates/kesh-core/src/chart_of_accounts/mod.rs:80` ;
  `frontend/src/lib/features/accounts/accounts.types.ts:16`).
- **i18n** : `sitesTotal: 5173` (`frontend/src/lib/shared/i18n-keys.test.ts:1666`) ; règle de propriété des clés
  (`frontend/scripts/lint-i18n-ownership.js`) : ce dossier emploie `vat-returns-*`.
- **E2E** : `fileVatReturnViaApi(ctx, year, period)` (`frontend/tests/e2e/helpers/vat-form-fixtures.ts:66`),
  `compteDeRole`, `creerCompte`, `saisir`, `codesDeRecette` (même fichier, `:27-47`) ; `capturePath` et
  `KESH_E2E_CAPTURES_DIR` (`frontend/tests/e2e/vat-returns.spec.ts:38-40`) ; spec du dépôt `vat-returns.spec.ts`
  (`:110`).
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `\subsection{Décompte TVA}`
  (`sec:decompte-tva`, `:521`), `\subsubsection{Déposer un décompte}` (`sec:depot-tva`, `:597`), « Corriger un
  décompte déposé » (`sec:decompte-tva-corriger`, `:643`), « La concordance annuelle » (`sec:concordance-tva`, `:679`) ;
  84-6b y ajoute « Les pièces du dépôt » (`sec:pieces-depot-tva`, 84-6b AC-14).

## Choix autonomes et questions produit

*(À reporter au registre par l'orchestrateur ; aucun ne change le comportement décrit par la conception.)*

- **C-5-1 — Deux composants autonomes, montés une ligne chacun.** `VatReturnSettlementPanel.svelte` (comptabiliser) et
  `VatReturnPaymentPanel.svelte` (paiement), dans `vat-returns/`, props `returnId`, `canWrite`, `readOnly`,
  `onStale` ; **chacun lit ses propres données** (`GET /vat-returns/{id}` pour la `version` et les champs de paiement ;
  `GET …/settlement`), comme le panneau des pièces de 84-6b (prop `returnId`). Motif : la concordance déposée n'a pas
  de détail chargé (`VatAnnualReconciliation.svelte:115-131`), et la `version` change après chaque geste
  (comptabiliser, annuler, payer) : un détail tenu par l'hôte serait périmé. Alternative : recevoir `current` de
  `VatFilingPanel` (impossible pour la concordance sans la modifier davantage). Réversible.
- **C-5-2 — Où ils se montent.** (a) `VatFilingPanel.svelte`, branche de la version courante, juste après le repère
  `<!-- 84-6b : pièces -->` (`:646`) — ou après le panneau des pièces si 84-6b l'y a inséré —, `returnId = current.id` ;
  (b) `VatAnnualReconciliation.svelte`, concordance déposée, après le repère `<!-- 84-6b : pièces (concordance) -->`
  (`:601`), `returnId = filedId` ; (c) la vue d'une version passée de `VatFilingSection.svelte` (`:309`), avec
  `readOnly` : lien vers l'écriture de décompte et paiement en lecture, aucun bouton. Jamais sur un brouillon.
  Repère laissé pour tva4b-6 : aucun (tva4b-6 travaille au rapprochement, à la fiche d'écriture et à la concordance).
- **C-5-3 — Le serveur décide ce qui est offert.** Le panneau de comptabilisation n'affiche *Comptabiliser* que si
  `GET …/settlement` rend une proposition (`state = "proposed"`, D-1 (a)), *Annuler la comptabilisation* que si elle
  rend une écriture passée (`state = "settled"`) ; aucune règle de statut ni de méthode n'est recopiée côté client
  (pas de `method === 'effective'` à l'écran). Le serveur reste juge de tout geste : un refus s'affiche par son
  message traduit (`errorMessageOf`).
- **C-5-4 — L'échéance, le statut du paiement et la date de départ de l'intérêt viennent du serveur** (D-2 (c)),
  calculés par une fonction de `kesh-core` qui réemploie `echeance_de_remise` (`vat_annual.rs:865`) et l'horloge de
  Zurich du serveur. Motif : une seule règle (l'échéancier de l'Epic 87, 87-4, la lira aussi) ; la périodicité
  annuelle (fin février) se calculerait faux par un « + 60 jours » côté client. Alternative : fonction pure côté
  client (deux règles à tenir). Réversible.
- **C-5-5 — Aucun contrôle ISO 11649 côté client.** Le champ RF est seulement rogné ; espaces intérieurs et casse
  partent tels quels, le serveur normalise et juge (`400 VAT_RF_REFERENCE_INVALID`, message affiché **sous le
  champ**). Motif : une seule règle (tva4b-3) ; un second contrôle divergerait (DRY). Alternative : contrôle
  mod 97 en TypeScript (doublon).
- **C-5-6 — Le montant se saisit positif, avec son sens.** Deux boutons radio *À payer à l'AFC* / *À recevoir de
  l'AFC* et un montant positif lu par `amountEntryPayload` ; la charge envoyée est signée (`amountDue` négatif pour un
  remboursement, colonne `amount_due` : « dû positif, remboursement négatif », migration de l'Epic 84). Le sens par
  défaut suit le signe du montant calculé (`computedAmountDue`), puis celui du montant confirmé s'il existe. Motif :
  un signe moins tapé à la main est l'erreur la plus probable. Réversible.
- **C-5-7 — L'écart au montant calculé se signale à la saisie.** Si le montant saisi (signé) diffère de
  `computedAmountDue`, un avis non bloquant le dit avec les deux montants (« diffère du montant calculé par Kesh
  (chiffres 500 et 510) : … ») ; comparaison de deux décimales par `Big`, aucun calcul de TVA. Les avertissements que
  rend `PUT …/payment` (D-2 (a)) s'affichent en plus, tels quels. Jamais un refus.
- **C-5-8 — *Proposer depuis le PDF du portail* préremplit, n'enregistre rien.** Le bouton appelle `GET …/payment/proposal`
  et remplit les champs encore modifiables avec ce qui a été trouvé, marqués « proposé, à vérifier » ; seul
  *Enregistrer* écrit (principe « Kesh propose, l'utilisateur confirme »). Aucun champ trouvé : une phrase le dit et
  les champs restent tels quels.
- **C-5-9 — La date hors période se signale au client, sur les bornes servies.** Le dialogue compare la date choisie
  aux bornes rendues par la proposition (`periodFrom`, `periodTill`, D-1 (a) ; l'année pour une concordance) : hors
  bornes, avis non bloquant (« L'écriture sera datée hors de la période déclarée… »). Les verrous (période, exercice
  clos) restent au serveur. Alternative : relire la proposition à chaque date (aller-retour pour une comparaison).
- **C-5-10 — Annuler : confirmation, motif selon tva4b-1.** Par défaut, la contre-passation se confirme sans motif
  (C-0-5 : geste existant, `reverseJournalEntry` n'en demande pas, `journal-entries.api.ts:54`). Si tva4b-1 retient un
  motif dans le corps de `DELETE …/settlement`, le dialogue l'exige (1 à 500 caractères, rogné, patron
  `VatReturnReopenDialog.svelte`). T0 tranche selon la fiche tva4b-1 telle qu'elle est ; la décision s'écrit au Change
  Log.
- **C-5-11 — Libellés de statut par `switch` littéral**, sans clé composée (patron C-3b-8) : aucun site de gabarit
  neuf (`MOTIFS_DYNAMIQUES`, `CARDINALITES`, `SITES_GABARIT_ATTENDUS` inchangés) ; valeur inconnue affichée brute
  avec un `console.warn`.
- **C-5-12 — Spec E2E neuve `vat-return-settlement.spec.ts`**, distincte de `vat-returns.spec.ts` : elle comptabilise
  et paie, donc écrit au grand livre ; mise en place par les aides de `vat-form-fixtures.ts`, enrichies d'une aide
  `settleVatReturnViaApi(ctx, id, version)` réemployée par tva4b-6.
- **C-5-13 — Version passée en lecture seule.** Une version `superseded` montre son écriture de décompte (lien) et
  son paiement (référence, montant, statut), sans aucun geste : annuler ou payer une version remplacée relève du
  serveur, qui ne l'offre pas à l'écran dans cette story.

**Questions produit (tranchées comme le dirait la conception ; le développement suit la proposition) :**

- **Q-5-1 — Échéance d'une concordance annuelle.** La loi ne donne pas, dans nos notes, l'échéance du solde d'une
  concordance (art. 72 LTVA ; finalisation au 240e jour). Proposition : pour `kind = annual`, aucune échéance ni
  statut « en retard » ; l'écran dit « L'AFC fixe l'échéance du solde de la concordance dans sa facture. » (le serveur
  rend `paymentDueDate: null`, D-2 (c)). Signaler, jamais bloquer : un « en retard » faux à chaque concordance serait
  du bruit.
- **Q-5-2 — Échéance d'un rectificatif.** Proposition : celle de la période (fin + 60 jours, ou fin février en
  périodicité annuelle) ; un rectificatif déposé après l'échéance paraît donc d'emblée « en retard », avec la phrase
  « L'intérêt moratoire sur le supplément peut courir depuis le … ; l'AFC le facture. » (art. 87 LTVA). Le serveur
  tranche (D-2 (c)) ; l'écran affiche.
- **Q-5-3 — Remboursement en retard.** Proposition : un remboursement non reçu après l'échéance se dit « remboursement
  attendu depuis le … ; l'AFC doit un intérêt rémunératoire dès le 61e jour (art. 88 al. 4 LTVA) », sans calcul,
  comme l'intérêt moratoire (Q-0-4).
- **Q-5-4 — TDFN et taux forfaitaire.** Le panneau de comptabilisation affiche le message du refus
  `VAT_SETTLEMENT_METHOD_NOT_SERVED` (tva4b-1, C-0-6) dans un avis d'information, suivi de « Passez l'écriture à la
  main depuis le journal en attendant ; le paiement se suit ci-dessous comme pour tout décompte. » ; le panneau de
  paiement reste entier (la référence et le montant valent pour toute méthode).

## Critères d'acceptation

### Le panneau de comptabilisation

1. **AC-1 — Place et lecture.** `VatReturnSettlementPanel.svelte` (`data-testid="vat-return-settlement"`), monté aux
   trois places de C-5-2 (une ligne chacune), lit au montage `GET /api/v1/vat-returns/{returnId}/settlement` (fonction
   `getVatSettlement(id)` de `vat-returns.api.ts`) ; une réponse arrivée pour un `returnId` précédent est ignorée
   (jeton de lecture, patron `RevaluationPanel.svelte:79`, `:101-104`). États : chargement (`role="status"`), erreur
   (`role="alert"`, `errorMessageOf`, bouton *Relire*), et les états de l'AC-2 à l'AC-5. Vitest : les états, la
   réponse périmée ignorée, le montage dans les trois hôtes (fixture déposée → panneau présent ; brouillon → absent).
2. **AC-2 — Non comptabilisé : *Comptabiliser…*.** Si la réponse porte `state = "proposed"`, le panneau dit
   « Ce décompte n'est pas encore comptabilisé. » et, pour `canWrite` sans `readOnly`, offre *Comptabiliser…*
   (`data-testid="vat-return-settle"`). Pour le Lecteur ou en `readOnly` : la phrase seule. Vitest : les deux rôles.
3. **AC-3 — Le dialogue de comptabilisation : l'aperçu.** *Comptabiliser…* ouvre un dialogue
   (`$lib/components/ui/dialog`, `data-testid="vat-return-settle-dialog"`) qui montre, tels que servis :
   (a) un tableau des lignes proposées (compte : numéro et nom ; libellé ; débit ; crédit ; montants par
   `formatReportAmount`), la ligne du compte de décompte comprise, `data-testid="vat-return-settle-line"` ;
   (b) le total débit = total crédit servi ; (c) la phrase de sens : « Solde au compte de décompte : { $amount } à
   payer à l'AFC » ou « … à recevoir de l'AFC » (`vatReturnPayablePhrase` réemployée) ; (d) les avertissements
   (`warnings[]`, message serveur, un par ligne, `role="status"`). Aucun montant recalculé côté client. Vitest : lignes,
   totaux, sens dans les deux signes, avertissements.
4. **AC-4 — Date, compte d'arrondi, delta, confirmation.**
   (a) **Date** : champ `type="date"` prérempli par `proposedDate` ; hors des bornes `periodFrom`–`periodTill`, avis
   non bloquant `vat-returns-settlement-date-outside` (C-5-9) ; vide : *Confirmer* inactif.
   (b) **Compte d'arrondi** : si la proposition porte une ligne d'arrondi non nulle (`rounding.amount` ≠ 0), un
   `AccountAutocomplete` prérempli par `rounding.proposedAccountId` ; sans compte proposé ni choisi, *Confirmer* est
   inactif et l'avis `vat-returns-settlement-rounding-missing` dit pourquoi (patron `WriteOffDialog.svelte:190-198`) ;
   sans écart d'arrondi, aucun champ. Liste des comptes par `fetchAccounts()` ; échec de lecture : `loadError` et
   *Réessayer* (props existantes).
   (c) **Delta** : pour un rectificatif ou une concordance (`delta` présent), un encadré
   `data-testid="vat-return-settle-delta"` : « Seul l'écart est comptabilisé : la version { $revision } (ou les
   décomptes de l'année) a déjà été comptabilisée par l'écriture n° { $number } du { $date }. » — une ligne par
   écriture antérieure servie (`delta.previousEntries[]`, lien `/journal-entries/{id}` en nouvel onglet) ; si aucune
   écriture antérieure n'est servie : « Aucune version précédente n'est comptabilisée : cette écriture porte le
   décompte entier. » (C-0-4).
   (d) **Rien à comptabiliser** : si la proposition n'a aucune ligne (`lines` vide, delta nul), le dialogue ne s'ouvre
   pas ; le panneau dit « L'écart avec les écritures déjà passées est nul : rien à comptabiliser. » et n'offre pas le
   bouton.
   (e) **Confirmer** (`data-testid="vat-return-settle-confirm"`) envoie `POST …/settlement`
   `{ version, date, roundingAccountId? }` (`version` = celle du détail relu à l'ouverture du dialogue, jamais une
   lecture ancienne ; `roundingAccountId` seulement s'il y a un écart d'arrondi), `{ retry: false }`, bouton inactif
   pendant l'envoi. Succès : dialogue fermé, toast « Écriture de décompte passée. », relecture du panneau, `onStale()`.
   Vitest : chaque cas ; corps exact envoyé (date modifiée, compte d'arrondi changé, sans compte d'arrondi quand il n'y
   a pas d'écart).
5. **AC-5 — Comptabilisé : lien et *Annuler la comptabilisation…*.** Si `state = "settled"`, le panneau dit
   « Comptabilisé par l'écriture n° { $number } du { $date } » avec le lien *Voir l'écriture de décompte*
   (`href="/journal-entries/{entry.id}"`, `data-testid="vat-return-settlement-entry"`), pour tous les rôles et en
   `readOnly`. Pour `canWrite` sans `readOnly` : *Annuler la comptabilisation…* (`data-testid="vat-return-settlement-cancel"`)
   ouvre une confirmation : « L'écriture n° { $number } sera contre-passée : elle reste au journal avec son écriture
   inverse, et le décompte pourra être comptabilisé à nouveau. » ; champ motif selon C-5-10 ; *Confirmer* envoie
   `DELETE …/settlement` `{ version[, reason] }` (`apiClient.delete` avec corps), `{ retry: false }`. Succès : toast
   « Comptabilisation annulée. », relecture, `onStale()`. Vitest : lien, rôle Lecteur sans bouton, corps envoyé.
6. **AC-6 — TDFN et taux forfaitaire.** Sur `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` à la lecture (ou `state =
   "method_not_served"` si tva4b-1 le rend ainsi, D-1 (a)), le panneau affiche un avis d'information
   (`data-testid="vat-return-settlement-not-served"`) : le message du serveur puis la phrase de Q-5-4 ; aucun bouton,
   aucun état d'erreur ni *Relire*. Vitest : les deux formes.
7. **AC-7 — Refus et courses.** Tout refus d'un geste s'affiche par son message traduit (`errorMessageOf`) ; en
   particulier : `409 VAT_RETURN_ALREADY_SETTLED`, `409 VAT_RETURN_NOT_SETTLED`, `409 VAT_RETURN_NOT_FILED`
   (relecture du panneau et `onStale()`, dialogue fermé) ; `409 VAT_SETTLEMENT_PAID` (dialogue fermé, message suivi de
   « Annulez d'abord le rapprochement du paiement, à l'écran de rapprochement. ») ; `400 VAT_SETTLEMENT_ACCOUNT_MISSING`
   (message, suivi du lien *Plan comptable* `href="/accounts"`) ; refus des gels (`PERIOD_LOCKED`, exercice clos,
   `ACCOUNT_FROZEN`…) : message dans le dialogue, qui reste ouvert (la date peut changer) ; conflit de version
   (`409 OPTIMISTIC_LOCK_CONFLICT`) : phrase `vat-returns-conflict-reloaded` existante, relecture, dialogue fermé ;
   issue inconnue (`isUnknownOutcome`) : phrase `vat-returns-unknown-outcome` existante et relecture, **aucun rejeu** ;
   `404 VAT_RETURN_NOT_FOUND` : `onStale()`. Vitest : un test par famille.

### Le panneau de paiement

8. **AC-8 — Lecture.** `VatReturnPaymentPanel.svelte` (`data-testid="vat-return-payment"`), monté à côté du panneau
   de comptabilisation (C-5-2), lit `GET /vat-returns/{returnId}` (jeton contre les réponses tardives) et montre :
   le **montant calculé par Kesh** (`computedAmountDue`, phrase `vatReturnPayablePhrase`) ; la **référence RF**
   confirmée (groupée par quatre caractères à l'affichage, valeur entière en `data-value`) ou « non saisie » ; le
   **montant confirmé** (`amountDue`, même phrase) ou « non saisi » ; le **statut** (AC-10) ; l'**échéance**
   (`paymentDueDate`, `formatSwissDate`) ou la phrase de Q-5-1 pour une concordance ; si payé, le lien *Voir
   l'écriture de paiement* (`href="/journal-entries/{paymentEntryId}"`, `data-testid="vat-return-payment-entry"`).
   Vitest : chaque champ, rempli et vide.
9. **AC-9 — Saisir la référence et le montant (Comptable, Administrateur).** Pour `canWrite`, sans `readOnly`, tant
   que le décompte n'est pas payé : *Saisir la référence et le montant* (ou *Modifier…* s'ils existent) ouvre un
   formulaire en place : champ **Référence RF** (`data-testid="vat-return-payment-rf"`, rogné à l'envoi, C-5-5) ;
   **sens** (C-5-6, `data-testid="vat-return-payment-direction"`) ; **montant** positif
   (`data-testid="vat-return-payment-amount"`, `amountEntryProblem` affiché sous le champ : « ambigu », « illisible ») ;
   avis d'écart (C-5-7, `data-testid="vat-return-payment-gap"`) ; *Proposer depuis le PDF du portail*
   (`data-testid="vat-return-payment-propose"`, C-5-8) ; *Enregistrer* (`data-testid="vat-return-payment-save"`),
   inactif tant que la référence est vide ou le montant illisible, ambigu ou vide, et pendant l'envoi ; *Annuler*
   referme sans rien écrire. *Enregistrer* envoie `PUT …/payment` `{ version, rfReference, amountDue }` (`amountDue`
   en chaîne décimale signée), `{ retry: false }`. Succès : formulaire fermé, toast « Référence et montant
   enregistrés. », avertissements de la réponse affichés (`warnings[]`), relecture, `onStale()`. Vitest : corps exact
   pour un paiement et pour un remboursement (« 1'250.50 » à recevoir → `"-1250.50"`), garde-fous du bouton, écart
   signalé et non signalé.
10. **AC-10 — Statut et échéance.** Le statut servi (`paymentStatus`, D-2 (c)) s'affiche par
    `vatReturnPaymentStatusLabel` (C-5-11) : `open` « Ouvert », `paid` « Payé » (« Reçu » pour un remboursement),
    `overdue` « En retard » ; badge `data-testid="vat-return-payment-status"` portant `data-status`. Pour `overdue` :
    dû à l'AFC, « L'échéance du { $date } est passée : un intérêt moratoire court depuis le { $from } (art. 87 LTVA) ;
    Kesh ne le calcule pas, l'AFC le facture. » ; remboursement, la phrase de Q-5-3 ; rectificatif, celle de Q-5-2.
    `interestFrom` servi par le serveur, jamais calculé. Vitest : les trois statuts × les deux sens, la concordance
    sans échéance, valeur inconnue rendue brute.
11. **AC-11 — *Proposer depuis le PDF du portail*.** Le bouton appelle `GET …/payment/proposal` ; ce qui est trouvé
    (`rfReference`, `amountDue`) remplit les champs (sens tiré du signe), marqués d'une mention « proposé depuis le
    PDF du portail : vérifiez avant d'enregistrer » (`data-testid="vat-return-payment-proposed"`) ; rien de trouvé, ou
    aucun PDF du portail joint (refus ou réponse vide selon tva4b-3, D-2 (b)) : la phrase « Kesh n'a trouvé ni
    référence ni montant dans le PDF du portail : saisissez-les depuis sa partie paiement. » (ou le message du
    serveur) et les champs restent tels quels. Rien n'est enregistré. Vitest : trouvé (deux champs, un seul), rien
    trouvé, aucun PDF.
12. **AC-12 — Refus du paiement.** `400 VAT_RF_REFERENCE_INVALID` : message du serveur **sous le champ RF**
    (`data-testid="vat-return-payment-rf-error"`, `aria-invalid`, focus rendu au champ), formulaire ouvert ;
    `409 VAT_RETURN_PAID` : formulaire fermé, message, relecture ; `409 VAT_RETURN_NOT_FILED` : message, relecture,
    `onStale()` ; conflit de version, issue inconnue, `404` : comme l'AC-7. Vitest : chacun.
13. **AC-13 — Payé : lecture seule.** Payé (`paymentEntryId` non nul), aucun formulaire ni *Modifier* ; une phrase
    « Pour changer la référence ou le montant, annulez d'abord le rapprochement du paiement. » (Q-0-2). Vitest.

### Accès, textes, documentation, preuves

14. **AC-14 — RBAC à l'écran.** Les boutons d'écriture (*Comptabiliser…*, *Annuler la comptabilisation…*, *Saisir…*,
    *Modifier…*, *Proposer…*) ne paraissent que pour `canWriteVatReturns(role)` (seule condition, `vat-returns-access.ts:11`)
    et jamais en `readOnly`. Le Lecteur voit tout le reste. Le serveur reste juge (`403` affiché par son message).
    Vitest : pour chacun des trois rôles (`Admin`, `Comptable`, `Consultation` — `Role`, `lib/shared/types/user.ts:3`), présence et
    absence de chaque bouton.
15. **AC-15 — i18n quatre locales.** Clés `vat-returns-settlement-*` et `vat-returns-payment-*` dans les quatre
    catalogues (`fr-CH`, `de-CH`, `it-CH`, `en-CH` de `crates/kesh-i18n/locales/`), aucune phrase en dur hors du repli
    `i18nMsg` ; `sitesTotal` de `i18n-keys.test.ts` **recompté depuis la source** par le test (jamais incrémenté de
    confiance) ; aucune clé composée (C-5-11) ; `npm run lint-i18n-ownership` vert. Terminologie : « écriture de
    décompte », « compte de décompte », « référence RF », « intérêt moratoire » (fr) — reprendre, en allemand et en
    italien, les termes déjà employés par les catalogues pour le décompte de TVA (grep avant d'écrire).
16. **AC-16 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** Dans `rapports-comptables.tex`, après « Les pièces du
    dépôt » (`sec:pieces-depot-tva`, 84-6b) ou, à défaut, après `sec:depot-tva`, une sous-section **« Comptabiliser et
    payer un décompte »** (`\label{sec:comptabiliser-tva}`) : l'écriture proposée (lignes, compte de décompte, date de
    fin de période modifiable et son avertissement, compte d'arrondi), le cas du rectificatif et de la concordance (seul
    l'écart), annuler la comptabilisation (contre-passation ; refus si le paiement est rapproché), la référence RF et le
    montant (sens, proposition depuis le PDF, écart signalé), le statut, l'échéance (60 jours, art. 86 al. 1 LTVA ; fin
    février en périodicité annuelle ; aucune pour la concordance) et l'intérêt moratoire signalé non calculé
    (art. 87), TDFN et taux forfaitaire (pas encore), le rôle Lecteur. Le paiement **proposé au rapprochement** n'est
    qu'annoncé, en une phrase et un renvoi : tva4b-6 l'écrit. Renvois depuis `sec:depot-tva`, `sec:decompte-tva-corriger`
    et `sec:concordance-tva`. Figures : les captures de l'AC-18 retenues (deux au plus), au dossier des figures du
    chapitre ; PDF régénéré à la release seulement.
17. **AC-17 — `docs/api-external.md`.** Non modifié par cette story ; T0 vérifie que les sections de tva4b-1 et
    tva4b-3 décrivent les champs que l'écran lit (D-1, D-2) ; un écart s'écrit au rapport, non ici.
18. **AC-18 — Captures d'écran (thème clair).** Prises par la spec E2E dans `KESH_E2E_CAPTURES_DIR` (patron
    `capturePath`), jointes au Dev Agent Record et au prompt de la revue : (1) non comptabilisé ; (2) dialogue
    d'aperçu ; (3) date hors période ; (4) compte d'arrondi manquant (Vitest + capture d'un rendu de composant si la
    E2E ne s'y prête pas) ; (5) delta d'un rectificatif ; (6) comptabilisé, avec lien ; (7) confirmation
    d'annulation ; (8) refus `VAT_SETTLEMENT_PAID` ; (9) TDFN : non servi ; (10) paiement vide ; (11) formulaire
    avec proposition du PDF ; (12) écart signalé ; (13) RF refusée ; (14) ouvert, en retard, payé ; (15) vue du Lecteur ;
    (16) concordance déposée avec ses deux panneaux.
19. **AC-19 — E2E** (`vat-return-settlement.spec.ts`, C-5-12). Mise en place par l'API : société, réglage TVA de
    l'année, comptes de rôle (`compteDeRole` : TVA due, impôt préalable, `VatSettlement`), écritures codées d'une
    période terminée, dépôt (`fileVatReturnViaApi`). Parcours à l'écran : (a) *Comptabiliser…* → aperçu (une ligne par
    compte de TVA et le compte de décompte) → *Confirmer* → lien *Voir l'écriture de décompte* qui ouvre
    `/journal-entries/{id}`, l'écriture portant les lignes de l'aperçu ; (b) *Annuler la comptabilisation…* →
    confirmer → le lien disparaît, *Comptabiliser…* revient, l'écriture inverse existe au journal ; (c) saisir une RF
    invalide (`RF19539007547034`) → message sous le champ, rien d'enregistré ; (d) saisir `RF18 5390 0754 7034` et le
    montant → affichés après relecture (référence normalisée), statut « Ouvert » ou « En retard » selon l'échéance
    servie ; (e) Lecteur (`createUser(page, 'Consultation')`, `api-fixtures.ts:37`) : aucun bouton
    d'écriture, lien et paiement lisibles. *Proposer depuis le PDF* : en E2E seulement si tva4b-3 livre un PDF de
    fixture (D-2 (d)) ; sinon Vitest seul, écrit au Dev Agent Record. Captures de l'AC-18 prises au passage.

## Tâches

- [ ] **T0 — Étape 0 : recontrôle des dépendances** (D-1 à D-6) au code de la branche : routes, corps, champs et codes
  de tva4b-1 et tva4b-3 tels que livrés ; panneau des pièces de 84-6b ; choix C-5-10 tranché ; écarts écrits au Change
  Log, ligne lue citée. Un nom qui diffère suit le code livré (la fiche s'annote).
- [ ] **T1 — Tests d'abord** (rouges sans le code) : `vat-returns.api.test.ts` (nouvelles fonctions),
  `vat-returns-labels.test.ts` (libellés de statut, groupement RF), `VatReturnSettlementPanel.test.ts`,
  `VatReturnPaymentPanel.test.ts`, tests de montage dans `VatFilingPanel.test.ts`, `VatAnnualReconciliation.test.ts`,
  `VatFilingSection.test.ts`. (AC-1 à AC-14)
- [ ] **T2 — Types et client** : `vat-returns.types.ts` (`VatSettlement`, `VatSettlementLine`, `VatSettlementDelta`,
  `VatSettlementRequest`, `VatPaymentProposal`, `VatPaymentRequest`, `VatPaymentStatus` ; `VatReturnDetail` +
  `settlementEntryId`, `paymentEntryId`, `paymentDueDate`, `paymentStatus`, `interestFrom`) ; `vat-returns.api.ts` :
  `getVatSettlement`, `settleVatReturn`, `cancelVatSettlement`, `getVatPaymentProposal`, `setVatReturnPayment`
  (gestes en `{ retry: false }`) ; fixture `vat-returns.test-helper.ts` enrichie. (AC-1, AC-4, AC-5, AC-8, AC-9, AC-11)
- [ ] **T3 — Libellés** : `vat-returns-labels.ts` : `vatReturnPaymentStatusLabel(status, refund)`, `formatRfReference(rf)`
  (groupes de quatre, pure). (AC-8, AC-10)
- [ ] **T4 — `VatReturnSettlementPanel.svelte`** et son dialogue (`VatReturnSettleDialog.svelte`,
  `VatReturnSettlementCancelDialog.svelte`). (AC-1 à AC-7)
- [ ] **T5 — `VatReturnPaymentPanel.svelte`.** (AC-8 à AC-13)
- [ ] **T6 — Montage** : `VatFilingPanel.svelte` (après `<!-- 84-6b : pièces -->`), `VatAnnualReconciliation.svelte`
  (après `<!-- 84-6b : pièces (concordance) -->` de la branche déposée), `VatFilingSection.svelte` (vue d'une version
  passée, `readOnly`) — une ligne d'import et une balise par panneau et par hôte. (AC-1, AC-8, C-5-2)
- [ ] **T7 — i18n** quatre locales, `sitesTotal` recompté. (AC-15)
- [ ] **T8 — Manuel FR** (`.tex`), renvois, figures. (AC-16)
- [ ] **T9 — E2E** `vat-return-settlement.spec.ts`, aide `settleVatReturnViaApi` dans `vat-form-fixtures.ts`,
  captures. (AC-18, AC-19)
- [ ] **T10 — Gates** : frontend complet (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`) ; E2E partiel
  (les specs `vat-*`) par story, complet en fin d'epic ; aucun backend touché hors catalogues (le gate backend tourne
  pour les catalogues : la garde i18n Rust les lit).

## Dev Notes

### Ce que cette story ne fait pas

- Aucune route, aucun calcul de lignes, d'échéance ou de statut : tout vient de tva4b-1 et tva4b-3.
- Le paiement proposé au rapprochement, la fiche d'écriture (« écriture de décompte de la période … », pièces comme
  justificatifs) et l'écart de concordance « écriture de décompte d'une autre période » : **tva4b-6**.
- Les acomptes (`vat_instalments`) et le « reste à payer » du décompte annuel : Epic 87 (87-5b).
- TDFN et taux forfaitaire : Epic 86 lève le refus ; l'écran n'a rien à changer (C-5-3).

### Séquence

1. Montage : panneau de comptabilisation → `GET …/settlement` ; panneau de paiement → `GET /vat-returns/{id}`.
2. *Comptabiliser…* : relire le détail (verrou `version`) **et** la proposition à l'ouverture du dialogue (la
   proposition peut avoir changé : rectificatif déposé, écriture annulée ailleurs) ; puis `POST`.
3. Après tout geste réussi : relire le panneau qui l'a fait, appeler `onStale()` (l'hôte relit la liste et le détail ;
   l'autre panneau se relit par son `returnId`, re-rendu par le `{#key}` de l'hôte ou par un jeton `refreshKey` passé
   par l'hôte — choisir le second si le `{#key}` ne couvre pas la concordance, et le dire au Change Log).

### Pièges

- **`version` du décompte** : comptabiliser et payer l'incrémentent (écriture de `settlement_entry_id`,
  `rf_reference`, `amount_due`) — si tva4b-1/tva4b-3 l'incrémentent ; T0 le vérifie. Ne jamais renvoyer une
  `version` lue avant le geste précédent (patron 84-4b `versionRefusee`, `VatFilingPanel.svelte:207-208`).
- **Le montant signé** : `amountDue` part en chaîne ; `Big` pour la comparaison de l'écart ; jamais `Number`.
- **Le dialogue et le `{#key}` de `VatFilingSection.svelte:318`** (`{#key `${year}/${period}`}`) : un changement de période détruit le panneau ; une
  réponse en vol doit être ignorée (jeton), un dialogue ouvert se ferme sans geste.
- **Deux panneaux, un seul détail relu** : éviter deux lectures concurrentes du même décompte dans une boucle
  (`onStale` → hôte → `{#key}` → re-montage → lecture) ; aucun `$effect` qui relit sur sa propre écriture.
- **Lecteur** : `GET …/settlement` doit lui être ouvert (D-1 (a)) ; s'il ne l'est pas au code livré, le panneau
  affichera un `403` : à remonter à tva4b-1 au T0, non à contourner.
- **Concordance** : le détail de la concordance déposée n'était pas lu (`VatAnnualReconciliation.svelte:115-131`) : le
  panneau de paiement le lit lui-même (C-5-1) ; ne pas ajouter de lecture à l'hôte.

### Fichiers

- Neufs : `frontend/src/lib/features/vat-returns/{VatReturnSettlementPanel.svelte, VatReturnSettleDialog.svelte,
  VatReturnSettlementCancelDialog.svelte, VatReturnPaymentPanel.svelte}` et leurs `.test.ts` ;
  `frontend/tests/e2e/vat-return-settlement.spec.ts`.
- Modifiés : `vat-returns.types.ts`, `vat-returns.api.ts` (+ test), `vat-returns-labels.ts` (+ test),
  `vat-returns.test-helper.ts`, `VatFilingPanel.svelte`, `VatAnnualReconciliation.svelte`, `VatFilingSection.svelte`
  (+ tests de montage) ; `frontend/tests/e2e/helpers/vat-form-fixtures.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts`
  (`sitesTotal`) ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (+ figures).

### Tests prescrits (tests d'abord : chacun rougit sans le code)

- **Vitest — api** : URL, méthode, corps et `{ retry: false }` de chaque fonction ; `DELETE` avec corps.
- **Vitest — libellés** : `formatRfReference("RF18539007547034")` → `"RF18 5390 0754 7034"`, longueur impaire, vide ;
  `vatReturnPaymentStatusLabel` : trois statuts, deux sens, inconnu brut + `console.warn`.
- **Vitest — panneaux** : un test par AC (1 à 14), `fetch` simulé, horloge non requise (aucun calcul de date côté
  client hors comparaison de bornes servies).

### Mutations prescrites (règles critiques ; chaque mutation doit faire rougir au moins un test)

1. Envoyer `amountDue` non signé pour un remboursement → AC-9 rouge.
2. Afficher *Comptabiliser…* au Lecteur, ou en `readOnly` → AC-2/AC-14 rouges.
3. Envoyer `roundingAccountId` sans écart d'arrondi, ou l'omettre avec écart → AC-4 rouge.
4. Rejouer `POST …/settlement` après une issue inconnue → AC-7 rouge.
5. Enregistrer la proposition du PDF sans clic sur *Enregistrer* → AC-11 rouge.
6. Calculer l'échéance côté client (`periodEnd + 60`) au lieu de lire `paymentDueDate` → AC-10 rouge (fixture dont
   l'échéance servie diffère de fin + 60, ex. périodicité annuelle).
7. Offrir *Modifier…* sur un décompte payé → AC-13 rouge.
8. Envoyer une `version` relue avant le geste précédent → AC-4/AC-7 rouges.

### Inventaire des sites non résolus

L'AC-14 ferme une classe (« aucun geste d'écriture hors `canWriteVatReturns` et hors `readOnly` ») : l'inventaire
clos des boutons qui écrivent dans les deux panneaux est **cinq** — *Comptabiliser…* (et son *Confirmer*), *Annuler
la comptabilisation…* (et son *Confirmer*), *Saisir la référence et le montant* / *Modifier…*, *Proposer depuis le
PDF du portail*, *Enregistrer* ; le test de l'AC-14 les énumère par `data-testid` et rougit si un bouton neuf
(`<button>` dans ces fichiers) n'est pas dans la liste (assertion sur le nombre de boutons rendus par rôle). Aucun
autre chemin d'écriture n'est ouvert par cette story ; les gels restent au serveur (`edit_permission`, Epic 88), que
l'écran ne recopie pas.

### Multi-société, audit

- Aucun identifiant de société à l'écran : les routes lisent la société de la session (tva4b-1, tva4b-3 ; `404
  VAT_RETURN_NOT_FOUND` pour une autre société, C-0-10 de l'Epic 84). Rien à tester côté écran au-delà du `404`
  (AC-7).
- Audit : écrit par le serveur (`vat_return.settled`, `vat_return.settlement_cancelled`, `vat_return.payment_set`) ;
  l'écran n'écrit rien. L'E2E vérifie la présence des entrées au journal d'audit par l'API (`GET /api/v1/audit-log`,
  filtre d'action), une assertion par geste.

### Règle de splitting — aucune dérogation nécessaire

Modules touchés : `frontend/src/lib/features/vat-returns/` (un dossier), les catalogues `kesh-i18n`, le manuel FR,
les E2E — quatre, sous la borne de cinq ; aucune règle métier neuve côté client.

## Dépendances (à recontrôler à l'étape 0)

- **D-1 — tva4b-1 (écriture de décompte, serveur)** :
  (a) `GET /api/v1/vat-returns/{id}/settlement`, **ouverte à tout rôle** (lecture, `EXIGENCE_LIRE_DEPOT`), rendant au
  moins : `state` (`proposed` | `settled` | `method_not_served`, ou le refus `409 VAT_SETTLEMENT_METHOD_NOT_SERVED`) ;
  pour `proposed` : `proposedDate`, `periodFrom`, `periodTill` (bornes de la période, de l'année pour une concordance),
  `lines[]` (`accountId`, `accountNumber`, `accountName`, `label`, `debit`, `credit` en chaînes), `totals`
  (`debit`, `credit`), `settlementBalance` (signé : dû positif), `rounding` (`amount`, `proposedAccountId | null`) ou
  `null`, `delta` (`basis` : `correction` | `annual` ; `previousEntries[]` : `entryId`, `entryNumber`, `entryDate`,
  `returnId`, `revision`) ou `null`, `warnings[]` (`code`, `message`) ; pour `settled` : `entry` (`id`, `number`,
  `date`).
  (b) `POST …/settlement` `{ version, date?, roundingAccountId? }` (Comptable, Administrateur), réponse lisible
  (détail ou état), refus nommés du fichier d'epic.
  (c) `DELETE …/settlement` `{ version }` — et `reason` si la fiche le retient (C-5-10).
  (d) Codes : `VAT_RETURN_NOT_FILED`, `VAT_RETURN_ALREADY_SETTLED`, `VAT_RETURN_NOT_SETTLED`, `VAT_SETTLEMENT_PAID`,
  `VAT_SETTLEMENT_METHOD_NOT_SERVED`, `VAT_SETTLEMENT_ACCOUNT_MISSING`, `OPTIMISTIC_LOCK_CONFLICT`, refus des gels,
  tous traduits côté serveur (le `message` du corps).
  (e) `GET /vat-returns/{id}` continue de sérialiser `settlementEntryId` (`depots_tva.rs:753`) et y ajoute
  `paymentEntryId` (colonne de la migration `20261215000001`).
  (f) La `version` du décompte s'incrémente à la comptabilisation et à l'annulation (sinon le dire : l'écran n'enverra
  alors que la version lue au geste).
- **D-2 — tva4b-3 (référence RF et montant, serveur)** :
  (a) `PUT …/payment` `{ version, rfReference, amountDue }` (montant signé en chaîne ; RF normalisée par le serveur),
  réponse : le détail et `warnings[]` (écart au montant calculé) ; refus `400 VAT_RF_REFERENCE_INVALID`,
  `409 VAT_RETURN_PAID`, `409 VAT_RETURN_NOT_FILED`, conflit de version.
  (b) `GET …/payment/proposal` : `{ rfReference | null, amountDue | null, documentId | null, warnings[] }` ; absence de
  PDF du portail : réponse vide ou refus nommé (l'écran affiche le message du serveur dans les deux cas).
  (c) **Échéance et statut au serveur (C-5-4)** : `GET /vat-returns/{id}` sert `paymentDueDate` (`null` pour
  `annual`, Q-5-1), `paymentStatus` (`open` | `paid` | `overdue`) et `interestFrom` (date de départ de l'intérêt, ou
  `null`), calculés en `kesh-core` depuis `echeance_de_remise` et l'horloge de Zurich. **Si tva4b-3 ne le retient
  pas**, la validation le signale à l'orchestrateur (reprise croisée) : l'écran ne calcule pas d'échéance (mutation 6).
  (d) Facultatif : un PDF de fixture lisible par `GET …/payment/proposal` pour l'E2E (AC-19).
- **D-3 — tva4b-4 (rapprochement, serveur)** : `payment_entry_id` posé à l'acceptation, retiré à l'annulation du
  rapprochement ; `paymentStatus = paid` en découle (D-2 (c)). L'écran ne lit rien d'autre de tva4b-4.
- **D-4 — tva4b-6 (écran du rapprochement)** : attend de cette story le panneau de paiement (lien vers l'écriture de
  paiement), la sous-section `sec:comptabiliser-tva` du manuel (qu'elle complète du paragraphe du rapprochement) et
  l'aide E2E `settleVatReturnViaApi`. tva4b-6 ne modifie pas les deux panneaux ; si elle doit le faire, elle le dit.
- **D-5 — Epic 84** : 84-3b, 84-4b, 84-5 livrées (composants cités) ; **84-6b** (`ready-for-dev`) : son panneau des
  pièces au repère `<!-- 84-6b : pièces -->` et sa sous-section `sec:pieces-depot-tva` ; si 84-6b n'est pas encore
  fusionnée au développement de cette story, les panneaux se montent juste après le repère, et le manuel se place
  après `sec:depot-tva` (AC-16). `VatReturnDetail` de 84-3b (`vat-returns.types.ts:85-121`) s'étend, non se récrit.
- **D-6 — Epics 83, 86, 87, 88** : 83 (concordance) — rien d'attendu ici (tva4b-2/tva4b-6) ; **86** lève
  `VAT_SETTLEMENT_METHOD_NOT_SERVED` sans changement d'écran (C-5-3) ; **87** branche les acomptes et le « reste à
  payer » (87-5b) ailleurs que dans ces panneaux, et lit l'échéance au même calcul serveur (C-5-4) ; **88** : les gels
  restent au serveur (`edit_permission`), aucun recopié à l'écran.

## Notes de version (à assembler à la release)

- **Ajouté** — Sur l'écran d'un décompte de TVA déposé : *Comptabiliser* propose l'écriture de décompte (aperçu des
  lignes, date de fin de période modifiable, compte d'arrondi), seul l'écart pour un rectificatif ou une concordance ;
  lien vers l'écriture passée ; *Annuler la comptabilisation* (contre-passation).
- **Ajouté** — Panneau *Paiement* : référence RF et montant à payer (ou à recevoir) depuis la partie paiement du PDF
  du portail, proposés par la lecture du PDF, écart au montant calculé signalé ; statut ouvert, payé ou en retard ;
  échéance à 60 jours (art. 86 al. 1 LTVA) ; intérêt moratoire signalé, jamais calculé.
- TDFN et taux forfaitaire : l'écriture de décompte n'est pas encore proposée (message à l'écran).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`bmad-create-story`, mode non interactif) ; statut `drafted`.
