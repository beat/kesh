# Story tva4b-6 : Le rapprochement et l'écriture de décompte à l'écran

Status: drafted

*Epic TVA-4b « Comptabiliser et payer le décompte de TVA » (numéro d'epic à attribuer, clés provisoires `tva4b-…`),
story « Comptabiliser et payer » (TVA-4.3) de la conception, refs #397. Fiche écrite le 2026-12-10 en mode non
interactif ; les choix sont sous « Choix autonomes et questions produit » (`C-6-k`, `Q-6-k`), à reporter au
registre par l'orchestrateur. Story découpée au kickoff (serveur : tva4b-1 à tva4b-4 ; écran du décompte :
tva4b-5) : celle-ci est l'**écran du rapprochement, la fiche d'écriture et l'écran de concordance**, plus un champ de
lecture sur le détail d'une écriture (C-6-1). Les attentes envers les fiches sœurs, écrites en même temps, sont à la
section **Dépendances** et se recontrôlent à l'étape 0 du développement (T0).*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie qui a déposé un décompte de TVA, l'a
comptabilisé et a confirmé sa référence RF et son montant,
je veux **voir, à l'écran de réconciliation, la transaction bancaire du paiement (ou du remboursement) proposée
contre ce décompte, l'accepter, et pouvoir l'annuler** ; **reconnaître l'écriture de décompte sur sa fiche** (de
quelle période, lien vers le décompte, pourquoi elle ne se modifie pas, et le PDF du portail comme justificatif) ; et
**voir, dans la concordance d'une période, une écriture de décompte d'une autre période signalée comme écart**,
afin que **le paiement de la TVA passe par le rapprochement ordinaire, jamais d'office, et que le lien entre les
livres et le décompte déposé se voie depuis chaque bout**.

En tant qu'utilisateur en **Consultation**, je vois la fiche d'écriture, ses justificatifs et la concordance, sans
aucun geste d'écriture (la page de réconciliation lui reste fermée comme aujourd'hui).

## Contexte

- **Conception § 6.3** : « Le paiement passe par le rapprochement bancaire ordinaire, qui **propose** l'appariement par
  la référence RF et le montant. » « Le PDF du portail est le justificatif de cette écriture. » **§ 6.2** : les
  pièces « s'affichent comme justificatifs de l'écriture de décompte (`GET /api/v1/journal-entries/:id/documents`) ».
  **§ 3.2** : la concordance liste « une écriture de décompte d'une autre période ». **§ 0 principe 6** : un
  appariement propose, il ne crée jamais (`CLAUDE.md`, § « Un appariement automatique propose, il ne crée jamais »).
- **Fichier d'epic** (noms partagés) : proposition `vat_liability` du rapprochement, cible générique (décompte
  déposé ; l'Epic 87 y ajoute l'acompte) ; propriété `DocumentKind::VatReturn`, motif `OwnedByVatReturn` ; audit
  `vat_return.paid` et `vat_return.payment_cancelled` (posés par tva4b-4, rien d'audité ici) ; routes de
  réconciliation existantes, aucune route neuve.
- **Registre** : C-0-3 (lignes tirées de l'instantané), C-0-5 (annuler la comptabilisation par contre-passation,
  refusée si le paiement est rapproché), C-0-9 (proposition générique), Q-0-2 (référence et montant figés une fois
  payé), Q-0-3 (paiement partiel : score plus bas, écart signalé à l'acceptation ; pas de paiement groupé).
- **Ce qui existe au code** (relevé au worktree, lignes citées en Dev Notes) :
  - la liste des propositions `ReconciliationProposals.svelte` affiche `candidates[0]` par genre (règle, facture
    client, facture fournisseur) et construit le corps d'*Accepter* par genre ; le patron à recopier est celui de la
    **facture fournisseur** (Story 30-1b) : badge, libellé, montant, `data-candidate-type` ;
  - le dialogue unique `CancelReconciliationDialog.svelte` dit, selon `kind` de `GET /reconciliation/transactions/{id}`,
    ce que l'annulation défait (règlement client, fournisseur, groupé, écriture propre) ;
  - `failed-proposal-label.ts` traduit chaque code de `failed[]` (67 codes, inventaire en tête de fichier) ;
  - la fiche d'écriture `routes/(app)/journal-entries/[id]/+page.svelte` traduit les motifs de contre-passation et de
    modification (`blocker-messages.ts`, `switch` exhaustifs), le gel de TVA (`vatReturnFreezeOf`, lien
    `/vat?returnId=…`, Story 84-4b) et le document d'une facture fournisseur (`sourceDocument`, Story 30-2c) ; elle
    **ne montre pas** la liste générale des justificatifs (`EntryDocuments.svelte`, monté seulement au Journal et au
    Grand livre, Story 55-3b) ;
  - les justificatifs : `EntryDocumentKind = 'invoice' | 'creditNote' | 'supplierDocument'`, lecteurs par genre
    dans `entry-documents.ts` (`switch` exhaustifs) ;
  - la concordance : `CONCORDANCE_KIND_LABELS` (`vat-concordance-labels.ts`) doit égaler `GenreEcartConcordance::ALL`
    (garde G33 (g), `textes_coherents.rs`) ; la section `VatConcordanceSection.svelte` liste les écarts sans lien
    vers un décompte.

## Acceptance Criteria

### A. Le rapprochement — la proposition `vat_liability`

1. **AC-1 — La ligne proposée.** Une proposition dont `candidates[0].candidateType === 'vat_liability'` (forme
   attendue de tva4b-4, Dépendances D-4) s'affiche dans la colonne *Proposition* avec : un badge « TVA » (couleur
   distincte des trois badges existants, contraste AA contrôlé par axe dans l'E2E) ; le libellé **« Paiement du
   décompte TVA {période} »** pour un débit, **« Remboursement du décompte TVA {période} »** pour un crédit
   (`direction`, D-4), où `{période}` est le libellé de la période du décompte visé (helper unique `vatReturnRefLabel`,
   AC-14) suivi, pour un rectificatif ou une concordance, du genre (`vatReturnKindLabel`) ; le **montant confirmé**
   (`amountDue`, valeur absolue, `formatAmountString`) ; la **référence RF** confirmée quand elle existe ; le score
   (`ScoreBadge`, inchangé). Le libellé de la période est un **lien** vers le décompte (`/vat?returnId={id}`), ouvert
   dans le même onglet. `data-testid="candidate-top-1"`, `data-candidate-type="vat_liability"`,
   `data-vat-return-id`. Aucun calcul de montant à l'écran : chaînes de la réponse.
2. **AC-2 — L'écart de montant, signalé.** Quand la proposition porte un écart non nul entre la transaction et le
   montant confirmé (`gap` de D-4, signé), la ligne l'affiche sous le libellé, en texte (jamais en couleur seule) :
   « Le montant de la transaction diffère de { $gap } du montant confirmé du décompte ({ $amountDue }) : si vous
   acceptez, l'écart reste au compte de décompte de la TVA. » Ligne `data-testid="candidate-vat-liability-gap"`. Il
   ne bloque rien (signaler, jamais bloquer ; Q-0-3). Sans écart (`gap` nul ou absent), rien ne s'affiche.
3. **AC-3 — Accepter.** *Accepter (N)* envoie, pour cette ligne, le corps attendu de D-4 —
   `{ type: 'vat_liability', bankTransactionId, vatReturnId }` (plus les champs que tva4b-4 exige, par exemple sa
   `version`, recopiés de la candidate, jamais saisis) — dans le même lot que les autres genres, sans dialogue propre.
   La branche s'ajoute à la chaîne de `onAccept` (`ReconciliationProposals.svelte:647-674`) avant le `throw` final ;
   le type `AcceptProposalInput` gagne la variante. Les gardes existantes s'appliquent telles quelles : la garde
   « déjà comptabilisée » (`AlreadyBookedConfirmDialog`), le refus d'un versement de prestataire, la case grisée d'une
   ligne sans candidate.
4. **AC-4 — Le bilan de l'acceptation.** Un élément de `accepted[]` qui porte `vatReturnId` (D-4) ajoute au bilan,
   sous le compteur, une ligne par décompte payé : « Décompte TVA {période} : paiement rapproché. » (ou
   « remboursement rapproché »), avec, si l'acceptation a porté un écart, « — écart de { $gap } laissé au compte de
   décompte ». `data-testid="reconciliation-vat-liability-accepted"`. Le bilan survit au rechargement qui suit le lot
   (même mécanisme que `acceptedWarnings`).
5. **AC-5 — Les refus.** Chaque code que tva4b-4 pose dans `failed[]` pour une proposition `vat_liability` reçoit
   un libellé traduit dans `failed-proposal-label.ts` (`switch` existant), qui lit ses `details` quand le code en
   porte (période ou identifiant du décompte, montant). L'inventaire se fait à T0 par la commande de l'en-tête du
   fichier appliquée aux fichiers de tva4b-4 (et non de mémoire) ; l'en-tête est **recompté** (« **N codes** »,
   ventilé) depuis la source, jamais incrémenté. Codes attendus au minimum (D-4) : `VAT_RETURN_NOT_FOUND`,
   `VAT_RETURN_NOT_FILED`, `VAT_SETTLEMENT_ACCOUNT_MISSING`, le refus d'un décompte déjà payé, celui d'une cible qui
   ne correspond plus (version ou montant changés depuis la lecture) ; un code inconnu garde le repli actuel (code
   brut).
6. **AC-6 — Annuler le rapprochement.** Quand `GET /reconciliation/transactions/{id}` rend le genre du paiement d'un
   décompte (`kind` attendu de D-4, `'vat_liability'`, avec la référence du décompte), le dialogue
   `CancelReconciliationDialog.svelte` dit : « Une écriture inverse datée du { $date } (date de l'écriture du
   rapprochement) sera passée dans l'exercice « { $fiscalYear } », le paiement du décompte TVA { $period } sera
   retiré et le décompte redeviendra à payer ; la transaction redeviendra à rapprocher. » (forme remboursement :
   « … le remboursement du décompte TVA { $period } sera retiré et le décompte redeviendra en attente de
   remboursement ; … »). La phrase de TVA de l'écriture propre (`vatText`, `:261`) n'est **pas** montrée : l'écriture de
   paiement ne porte ni ligne ni code de TVA (banque ↔ compte de décompte). Les refus de l'annulation restent ceux
   du serveur (`reconciliationCancelErrorMessage`), sans code neuf attendu ; si tva4b-4 en ajoute un, il reçoit son
   libellé ici (même inventaire qu'AC-5). Le toast de succès (`reconciliationCancelDoneMessage`) nomme le décompte
   quand la réponse porte `vatReturnId`.
7. **AC-7 — Sans fuite d'un genre à l'autre.** Les trois rendus existants (règle, facture, facture fournisseur), le
   corps de leurs acceptations et les phrases d'annulation des autres genres sont **inchangés** (tests existants
   verts sans retouche ; un test neuf prouve qu'une liste mêlant les quatre genres envoie quatre corps distincts).

### B. La fiche d'écriture — l'écriture de décompte

8. **AC-8 — L'écriture reconnue.** Le détail `GET /api/v1/journal-entries/{id}` gagne le champ additif
   **`vatSettlement`** (C-6-1) : `{ vatReturnId, year, period, periodicity, kind, version, periodStart, periodEnd,
   status }` quand l'écriture est la `settlement_entry_id` d'un décompte de la société, `null` sinon (toujours présent
   sur le détail, absent de la liste, comme `sourceDocument`). Lu dans la **même transaction de lecture** que les motifs
   (`services/ecritures.rs:263-277`), filtré par `company_id` **et** `settlement_entry_id` ; une écriture d'une autre
   société reste un `404` (inchangé). Un décompte dont la comptabilisation a été annulée (`settlement_entry_id`
   remis à `NULL`, C-0-5) ne désigne plus l'écriture : `null`.
9. **AC-9 — Le bandeau de la fiche.** Si `vatSettlement` est présent, la fiche affiche, sous les renvois croisés et
   au-dessus du bloc du document fournisseur, **« Écriture de décompte de la TVA — {période} »** (`vatReturnRefLabel`,
   genre compris pour un rectificatif ou une concordance) et un lien **« Voir le décompte »** vers
   `/vat?returnId={vatReturnId}` (`data-testid="entry-vat-settlement"`, `entry-vat-settlement-link`). Visible pour
   **tout rôle** (lecture seule ; Consultation comprise), aussi pendant que la fiche n'est pas en édition.
10. **AC-10 — Lecture seule, avec sa cause.** Le code de motif `OWNED_BY_VAT_RETURN` (attendu de tva4b-1, D-1)
    entre dans `ReversalBlocker` (`journal-entries.types.ts:178-186`) et donc dans `ModificationBlocker` ; il est
    traduit par `reversalBlockerLabel` (et `modificationBlockerLabel`, par le cas commun) : « Cette écriture est
    l'écriture de décompte d'un décompte de TVA déposé : elle se corrige depuis l'écran du décompte (annuler la
    comptabilisation), qui indique si c'est possible. » ; il rejoint `OWNERSHIP_BLOCKERS`
    (`line-attributes-offer.ts:41-50` : libellé et projets gardés) et le cas `stale` d'`editRefusalOutcome`
    (`form-helpers.ts:176-191`). *Modifier*, *Supprimer* et *Contre-passer* restent absents (le serveur rend
    `modifiable: false`, `reversable: false`) ; les gels (`editPermission`, `edit-permission-messages.ts`) restent
    affichés comme aujourd'hui, sans retouche : l'écriture de décompte datée d'une période déposée porte aussi le gel
    de TVA, et les deux blocs coexistent (le motif dit où corriger, le gel dit ce qui reste permis). La clé du motif
    entre dans `blocker-messages-keys.test.ts` (les deux tables).
11. **AC-11 — Les justificatifs sur la fiche.** Si `vatSettlement` est présent, la fiche offre un bouton
    **« Justificatifs »** (`data-testid="entry-documents-open"`) qui ouvre le dialogue existant `EntryDocuments`
    (`openFor(entry.id, entryDocumentsTitle(entry.entryNumber), bouton)`) : une instance montée sur la fiche, rien de
    dupliqué. Le genre neuf des justificatifs (attendu de tva4b-2, D-2 : `kind: 'vatReturnDocument'`, `id` = la pièce,
    `vatReturnId`, `documentKind` ∈ `xml_sent`/`portal_pdf`/`other`, `fileName`) entre dans `EntryDocumentKind` et
    dans les quatre `switch` d'`entry-documents.ts` : lecteur `downloadVatReturnDocument(vatReturnId, id)` de 84-6b
    (D-6b) ; nom = `fileName`, à défaut `decompte-tva-{id}` ; libellé de genre « Pièce du décompte TVA » précisé par
    le genre de pièce (« PDF du portail », « XML envoyé », « Autre pièce ») ; erreur `410
    VAT_RETURN_DOCUMENT_GONE` → « La pièce n'est plus disponible dans le dossier des documents : restaurez-la depuis
    une sauvegarde. ». Un XML s'affiche par le lien « Télécharger » de `DocumentPreview` (type non affichable,
    comportement existant). Le PDF du portail vient en tête si le serveur ne l'ordonne pas déjà (ordre du serveur
    respecté s'il le fixe, D-2). Le Journal et le Grand livre (icône `hasDocuments`) montrent les mêmes pièces sans
    autre changement.
12. **AC-12 — La contre-passation de l'écriture de décompte.** L'écriture inverse passée par `DELETE …/settlement`
    (C-0-5) n'est pas une écriture de décompte (`vatSettlement: null`) : elle garde le renvoi « Contre-passe
    l'écriture n° … » existant, rien de plus (C-6-6).

### C. La concordance — une écriture de décompte d'une autre période

13. **AC-13 — L'écart affiché.** Un écart de genre `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` (nom attendu de tva4b-2,
    D-2 ; son libellé dans `CONCORDANCE_KIND_LABELS` est **posé par tva4b-2**, que la garde G33 (g) oblige) s'affiche
    dans la liste existante avec, dans la cellule *Genre*, la mention « décompte {période} » et un lien vers ce
    décompte (`/vat?returnId={settledVatReturn.vatReturnId}`), lus du champ `settledVatReturn` de l'écart (D-2,
    référence de décompte, forme d'AC-14) ; `data-testid="vat-concordance-settlement-link"`. Sans `settledVatReturn`
    (serveur antérieur ou champ absent), le libellé seul, sans lien. Le pied de la liste (sommes d'effets) est
    inchangé : l'effet de l'écart est celui du serveur. Si la section porte un résumé « à faire » (ex. la phrase des
    lignes sans code, `sansCode`), aucune phrase neuve n'y est ajoutée : le libellé et le lien suffisent (C-6-7).

### D. Commun

14. **AC-14 — Une seule référence de décompte.** Le type `VatReturnRef` (`{ vatReturnId, year, period, periodicity,
    kind, version }` et facultativement `periodStart`, `periodEnd`) et le helper **`vatReturnRefLabel(ref)`** vivent
    dans `vat-returns/vat-returns-labels.ts` : période par `vatAnnualPeriodLabel` (existant, `vat-annual.ts:59`) pour
    `initial` et `correction`, suivie du genre pour `correction` (« Trimestre 2 de 2026 — Décompte rectificatif, version
    2 ») ; pour `annual`, « Concordance annuelle {year} ». Les trois écrans (AC-1, AC-9, AC-13) et le dialogue (AC-6)
    l'emploient ; aucun autre gabarit de période n'est écrit. Si tva4b-5 crée déjà un tel helper (D-5), celui-là est
    réemployé et ce critère se réduit à son emploi.
15. **AC-15 — i18n.** Toute chaîne neuve passe par `i18nMsg` à clé **littérale** (gardes des clés à variables), dans
    les quatre catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`),
    préfixes `reconciliation-vat-liability-*`, `journal-entries-vat-settlement-*`,
    `journal-entries-reverse-blocked-vat-return`, `reports-nav-documents-kind-vat-return-*`,
    `vat-form-concordance-settlement-*`, `vat-returns-ref-*`. `sitesTotal` (`frontend/src/lib/shared/i18n-keys.test.ts`)
    est **relevé par la garde** (« expected N to be M ») et commenté avec sa ventilation, jamais additionné à la main.
16. **AC-16 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` : un paragraphe
    « Le paiement d'un décompte de TVA » (`\label{sec:matching-tva}`) dans *Algorithme de matching* — ce qui est
    proposé (référence RF confirmée, montant, sens), l'écart signalé, l'acceptation, ce que fait l'annulation ;
    renvois vers `\ref{sec:depot-tva}` et la section de tva4b-5. Une phrase dans *Annuler un rapprochement*
    (`\label{sec:annuler-rapprochement}`). `rapports-comptables.tex`, *Concordance* (`sec:decompte-tva-concordance`) :
    l'écart « écriture de décompte d'une autre période », sa cause (date choisie hors de la période, C-0-8) et son
    remède. `ecritures-comptables.tex` : l'écriture de décompte reconnue sur sa fiche, pourquoi elle ne se modifie pas,
    ses justificatifs. `.tex` seulement, **aucun PDF** (règle des fichiers communs). Chaque phrase se vérifie contre
    le code livré (axe « manuel » des passes de revue).
17. **AC-17 — Captures.** Captures (thème clair) prises sur une base de démonstration, hors dépôt
    (`kesh-gate-logs/…`, `KESH_E2E_CAPTURES_DIR`) : la ligne proposée sans écart, avec écart, en remboursement ; le
    bilan après acceptation ; le dialogue d'annulation ; la fiche de l'écriture de décompte (bandeau, motif, bouton) ;
    le dialogue des justificatifs avec le PDF du portail ; l'écart de concordance avec son lien. Jointes au Dev Agent
    Record et au prompt de la revue de code.
18. **AC-18 — RBAC et multi-société.** Aucune route neuve. Le champ `vatSettlement` suit les droits du détail (tout
    rôle authentifié, clés en lecture comprises) et ne lit que la société du contexte (test d'une seconde société :
    `404` inchangé, et un décompte d'une autre société ne désigne jamais l'écriture). L'écran de réconciliation garde
    son accès actuel (Comptable, Administrateur). Aucun geste d'écriture neuf : **rien à auditer** dans cette story
    (`vat_return.paid` et `vat_return.payment_cancelled` sont posés par tva4b-4) ; l'E2E vérifie leur présence au
    journal d'audit après acceptation et annulation (contrat de tva4b-4 vu de bout en bout).
19. **AC-19 — `docs/api-external.md`.** Le paragraphe « Le détail d'une écriture » (`:1674`) documente
    `vatSettlement` (forme, `null`, décompte annulé) ; § « Les justificatifs d'une écriture » (`:1676`) : rien si
    tva4b-2 l'a écrit (D-2), sinon la puce du genre neuf. Version : « *depuis la release de l'Epic TVA-4b* ».

## Tasks / Subtasks

- [ ] **T0 — Recontrôle des dépendances** (avant toute ligne) : lire au code livré de tva4b-1, tva4b-2, tva4b-4,
  tva4b-5 et 84-6b les noms exacts attendus en D-1 à D-6b (candidat, corps d'acceptation, `kind` d'annulation, codes
  de `failed[]`, genre de justificatif, genre d'écart, `settledVatReturn`, motif, helper de période, lecteur de
  pièce) ; écrire au Change Log les écarts et la ligne lue (`grep -nF`). Un nom différent : la fiche suit le code,
  sans renommer chez la sœur.
- [ ] **T1 — Tests d'abord** (AC-1 à AC-14) : écrire les tests Vitest et Rust ci-dessous ; les lancer rouges sans le
  code (gate ciblé), consigner le rouge.
- [ ] **T2 — Serveur : `vatSettlement`** (AC-8, AC-18, AC-19) — *retirée si une sœur l'a déjà livré (T0)*.
  - [ ] `kesh-db` : `vat_returns::find_settlement_ref_of_entry(executor, company_id, entry_id) -> Option<…>`
    (une requête, `WHERE company_id = ? AND settlement_entry_id = ?`), dans `repositories/vat_returns.rs`.
  - [ ] `kesh-api/src/services/ecritures.rs` : champ `decompte_tva` de `DetailEcriture`, lu dans la transaction de
    `detail` (après `piece_source`) ; la garde `get_journal_entry_reads_in_one_transaction` couvre la lecture.
  - [ ] `routes/journal_entries.rs` : `vat_settlement: Option<EntryVatSettlementResponse>` (camelCase) ; `docs/api-external.md`.
  - [ ] Le serveur MCP (`mcp/outils/ecritures.rs`) n'expose pas le champ (C-6-1, écrit).
- [ ] **T3 — Référence de décompte** (AC-14) : `VatReturnRef`, `vatReturnRefLabel` dans `vat-returns-labels.ts`.
- [ ] **T4 — Rapprochement** (AC-1 à AC-7) : types (`reconciliation.types.ts` : `CandidateType`, champ de la
  candidate, variante d'`AcceptProposalInput`, champs d'`AcceptedProposal`, `kind` et champs de
  `ReconciliationTransactionResponse`, `CancelReconciliationResponse`) ; rendu et corps dans
  `ReconciliationProposals.svelte` ; libellés de `failed-proposal-label.ts` (en-tête recompté) ; phrase et toast
  d'annulation (`CancelReconciliationDialog.svelte`, `reconciliation-cancel.ts`).
- [ ] **T5 — Fiche d'écriture** (AC-8 à AC-12) : type `vatSettlement` et motif `OWNED_BY_VAT_RETURN`
  (`journal-entries.types.ts`), `blocker-messages.ts`, `line-attributes-offer.ts`, `form-helpers.ts`,
  `blocker-messages-keys.test.ts` ; bandeau, lien et bouton *Justificatifs* dans
  `routes/(app)/journal-entries/[id]/+page.svelte` (une instance d'`EntryDocuments`) ; genre neuf dans
  `reports.types.ts` et `entry-documents.ts`.
- [ ] **T6 — Concordance** (AC-13) : `settledVatReturn` dans `vat-concordance.types.ts` ; mention et lien dans
  `VatConcordanceSection.svelte`.
- [ ] **T7 — i18n** (AC-15) : quatre catalogues ; `sitesTotal` relevé par la garde.
- [ ] **T8 — Manuel FR et `docs/api-external.md`** (AC-16, AC-19), `.tex` seulement.
- [ ] **T9 — E2E** `frontend/tests/e2e/reconciliation-vat-liability.spec.ts` (ci-dessous) et captures (AC-17).
- [ ] **T10 — Gates** : par story (`CLAUDE.md` ; consigne du mainteneur « par story : nextest + front + E2E
  partiel ; gate-ci et E2E complet en fin d'epic ») : `fmt`, `clippy` du workspace, nextest des binaires touchés
  (`kesh-db` touché par T2 : **gate nextest complet**, exception `kesh-db` de `CLAUDE.md`), `npm run check`,
  `lint-i18n-ownership`, `test:unit`, `build`, les specs E2E de la réconciliation, de la fiche et de la TVA.
- [ ] **T11 — Notes de version** recopiées à la section ci-dessous ; aucun `CHANGELOG.md`.

## Tests prescrits (écrits avant le code)

**Vitest**
- `ReconciliationProposals.test.ts` : (a) une candidate `vat_liability` débit → badge, « Paiement du décompte TVA
  Trimestre 2 de 2026 », montant, RF, lien `/vat?returnId=…` ; (b) crédit → « Remboursement… » ; (c) `gap` non nul
  → la phrase d'écart, `gap` nul → absente ; (d) *Accepter* envoie `{ type: 'vat_liability', bankTransactionId,
  vatReturnId, … }` ; (e) lot mixte des quatre genres → quatre corps distincts ; (f) bilan d'un `accepted[]` portant
  `vatReturnId` et écart ; (g) ligne `vat_liability` signalée « déjà comptabilisée » → la confirmation existante.
- `failed-proposal-label.test.ts` : chaque code de D-4, avec et sans `details`.
- `CancelReconciliationDialog.test.ts` : `kind = 'vat_liability'` → phrase paiement / remboursement, sans `vatText` ;
  les phrases des autres genres inchangées.
- `reconciliation-cancel.test.ts` : toast nommant le décompte.
- `blocker-messages.test.ts`, `blocker-messages-keys.test.ts`, `line-attributes-offer.test.ts`,
  `form-helpers.test.ts` : `OWNED_BY_VAT_RETURN` (libellé, clé, garde de propriété, `stale`).
- `journal-entry-page.test.ts` : `vatSettlement` présent → bandeau, lien, bouton *Justificatifs* (rôle Consultation
  compris) ; absent → rien ; motif `OWNED_BY_VAT_RETURN` affiché, *Modifier*/*Contre-passer* absents.
- `entry-documents.test.ts` (ou le fichier de tests existant du module) : lecteur, nom, libellé, ordre, erreur `410`
  du genre `vatReturnDocument`.
- `VatConcordanceSection.test.ts` : écart `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` avec `settledVatReturn` → lien ; sans →
  libellé seul ; pied inchangé.
- `vat-returns-labels.test.ts` : `vatReturnRefLabel` pour `initial`, `correction` (version), `annual`, périodicité
  inconnue (repli).

**Rust** (`crates/kesh-api/tests/`, fichier du détail existant ou `journal_entry_vat_settlement_e2e.rs`)
- l'écriture de décompte d'un décompte comptabilisé → `vatSettlement` complet ; écriture ordinaire → `null` ; après
  `DELETE …/settlement` → `null` sur l'écriture d'origine et sur son inverse ; seconde société → `404` ; un décompte
  d'une autre société dont `settlement_entry_id` vaudrait le même identifiant est impossible (clé étrangère) mais la
  requête filtre `company_id` : test de la requête du dépôt avec deux sociétés.

**E2E** `reconciliation-vat-liability.spec.ts` (montage de `reconciliation-supplier.spec.ts`, fixture CAMT synthétique
`camt053_v04_minimal.xml` réécrite en `DBIT` avec la référence RF du décompte dans `<Strd><CdtrRefInf><Ref>`) :
1. par l'API : réglages TVA effective, écritures codées d'une période dédiée à la spec (année et période non employées
   par `vat-returns.spec.ts` ni `vat-return-correction.spec.ts`, nommées en tête), `fileVatReturnViaApi`, pièce
   `portal_pdf` jointe (`POST …/documents`), `POST …/settlement`, `PUT …/payment` (RF ISO 11649 valide, montant) ;
2. import du relevé ; *Réconciliation* → la ligne proposée (AC-1), capture ; *Accepter* → bilan (AC-4) ; le décompte
   dit « payé » (écran de tva4b-5, ou `GET /vat-returns/{id}` : `paymentEntryId` posé) ; `vat_return.paid` au journal
   d'audit ;
3. fiche de l'écriture de décompte : bandeau, lien vers le décompte, motif, *Justificatifs* → le PDF du portail
   affiché ;
4. détail de l'import → *Annuler le rapprochement* → phrase d'AC-6 → confirmé → le décompte redevient à payer
   (`paymentEntryId` nul), `vat_return.payment_cancelled` au journal, la ligne revient à la réconciliation ;
5. (second test) une comptabilisation datée hors de sa période (C-0-8) → la concordance de la période de la date liste
   l'écart avec son lien (AC-13).
Montants, références et contreparties uniques par exécution. Un décompte déposé ne se supprime pas
(`VAT_RETURN_IMMUTABLE`) : la spec part de `seedTestState('with-company')` et ne nettoie que ce qui se défait
(rapprochement, import). Axe sur la ligne et le dialogue.

## Mutations prescrites (règles critiques)

- `onAccept` : supprimer la branche `vat_liability` → (d) et (e) rougissent ; envoyer `invoiceId` au lieu de
  `vatReturnId` → (d) rougit.
- `vatSettlement` : retirer le filtre `company_id` de la requête du dépôt → le test à deux sociétés rougit ; lire hors
  de la transaction de `detail` → la garde `get_journal_entry_reads_in_one_transaction` rougit.
- `OWNED_BY_VAT_RETURN` retiré d'`OWNERSHIP_BLOCKERS` → `line-attributes-offer.test.ts` rougit ; retiré du `switch` →
  le type-check (`npm run check`) rougit.
- Écart d'AC-2 affiché quand `gap` vaut `"0.00"` → (c) rougit.
- Phrase de TVA montrée pour `kind = 'vat_liability'` → test du dialogue rougit.

## Inventaire des sites non résolus (genres affichés)

L'écran reçoit trois listes fermées où cette story ajoute une valeur. Pour chacune, les sites qui **ne résolvent
pas** la valeur neuve, à lister à T0 par grep et à résoudre ou écrire comme angle mort :
- `candidateType` : `grep -rnF "candidateType" frontend/src` — tout site qui teste `'invoice'`/`'rule'`/`'supplier_invoice'`
  sans branche de repli (au relevé du 2026-12-10 : `ReconciliationProposals.svelte:647-674` et `:877-956`) ; un site
  de prestataire (`provider/…`) ne reçoit pas `vat_liability` (réconciliation générique seule) : angle mort assumé,
  écrit.
- `kind` du rapprochement : `grep -rnF "grouped_settlement" frontend/src` — `CancelReconciliationDialog.svelte`
  (`:104`, `:128`, `:138`, `:156`, `:203-245`, `:262`), `reconciliation-cancel.ts` ; chaque site dit ce qu'il fait d'un
  `vat_liability`.
- `EntryDocumentKind` : les quatre `switch` d'`entry-documents.ts`, `EntryDocumentsViewer.svelte` (`isNotIssuedInvoice`
  ne concerne que `invoice`) ; tout `switch` sans `default` fait rougir le type-check (voulu).

## Dev Notes

### Code existant à lire (lignes au 2026-12-10, worktree `epic/tva-4b-comptabiliser`)

- Rapprochement : `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte` (en-tête `:1-70`,
  `onAccept` `:628-691`, rendu des candidates `:871-960`, bilan des échecs `:1150-1170`) ; `reconciliation.types.ts`
  (`CandidateType` `:27`, `ReconciliationCandidate`, `AcceptProposalInput`, `AcceptedProposal`,
  `ReconciliationTransactionResponse.kind`) ; `failed-proposal-label.ts` (en-tête d'inventaire, 87 `case`) ;
  `CancelReconciliationDialog.svelte` (`confirmText` `:195-250`, `vatText` `:261`) ; `reconciliation-cancel.ts` ;
  page hôte de l'annulation : `routes/(app)/bank-import/[id]/+page.svelte:175-225` ; libellés de pièce réemployables :
  `supplier-invoices/supplier-invoice-label.ts`.
- Fiche d'écriture : `routes/(app)/journal-entries/[id]/+page.svelte` (boutons `:668-720`, motifs `:722-790`, renvois
  croisés `:840-862`, document fournisseur `:864-900`) ; `journal-entries.types.ts` (`ReversalBlocker` `:178`,
  `JournalEntryDetailResponse`, `EditPermission`) ; `blocker-messages.ts` ; `line-attributes-offer.ts:41-62` ;
  `form-helpers.ts:176-191` ; `edit-permission-messages.ts` (gel de TVA, inchangé).
- Justificatifs : `reports/EntryDocuments.svelte` (`openFor`, snippet `entryDocumentsButton`),
  `EntryDocumentsViewer.svelte`, `entry-documents.ts`, `reports.types.ts:570-590` ; `DocumentPreview.svelte` (PDF et
  images affichés, autres types : lien de téléchargement).
- Concordance : `vat-form/VatConcordanceSection.svelte` (liste `:196-250`), `vat-concordance.types.ts`,
  `vat-concordance-labels.ts` (forme imposée par G33 (g) : une entrée par ligne, aucun commentaire dans le bloc).
- Décomptes : `vat-returns/vat-returns-labels.ts` (`vatReturnKindLabel` `:43`), `vat-annual.ts:59`
  (`vatAnnualPeriodLabel`), `vat-form/vat-form-labels.ts:122` ; lien `/vat?returnId=` (`journal-entries/[id]/+page.svelte:768`,
  Story 84-4b).
- Serveur du détail : `crates/kesh-api/src/routes/journal_entries.rs:337` (`source_document`, patron du champ),
  `:705-736` (`get_journal_entry`) ; `services/ecritures.rs:220-283` (`DetailEcriture`, `detail`) ; dépôt
  `crates/kesh-db/src/repositories/vat_returns.rs` (84-1) ; `imported_supplier_invoices::find_source_document_of_entry`
  (`:409`, patron de la lecture).

### Ce qui doit être préservé

Les trois genres de candidates, leurs corps, la garde « déjà comptabilisée » et celle du versement de prestataire ;
les phrases d'annulation existantes ; le bloc du gel de TVA de la fiche (84-4b AC-15) ; l'icône des justificatifs du
Journal et du Grand livre ; la forme de `vat-concordance-labels.ts` (G33 (g)).

### Garde-fous

- **Aucun calcul de montant à l'écran** (chaînes décimales du serveur, `formatAmountString`/`formatReportAmount`).
- **Aucune clé calculée** : un appel `i18nMsg` à clé littérale par libellé (gardes i18n).
- `switch` exhaustifs avec affectation à `never` et retour `''` (patron de `blocker-messages.ts`).
- Les PDF des manuels ne se commitent pas (fichiers communs) ; `CHANGELOG.md` non plus.
- Aucun nom de code du jeu suisse en dur : la période vient de la référence de décompte, la juridiction n'est pas
  nommée.

### Dérogation à la règle de splitting

La story touche plus de cinq modules au sens de la règle : côté écran, cinq dossiers de fonctionnalité
(`reconciliation`, `journal-entries`, `reports`, `vat-form`, `vat-returns`) et, par T2, `kesh-api` et `kesh-db`. Elle
est gardée entière, comme découpée au kickoff (C-0-10 : aucune fiche ne se découpe davantage sans accord) :
chaque site d'écran est une **branche de plus dans une liste fermée existante** (patron de la facture fournisseur,
Story 30-1b ; patron du document fournisseur, Story 30-2c), sans règle métier neuve — les règles sont dans tva4b-1,
tva4b-2 et tva4b-4 ; T2 est une lecture d'une ligne. Risque accepté : une revue large ; atténuation : l'inventaire
des sites non résolus ci-dessus, et une revue de code qui peut se mener fichier par fichier. Découpage possible si la
validation le demande (proposé au rapport, non appliqué) : (a) rapprochement ; (b) fiche d'écriture et concordance.

### Project Structure Notes

Fichiers neufs : `frontend/tests/e2e/reconciliation-vat-liability.spec.ts` ; éventuellement
`crates/kesh-api/tests/journal_entry_vat_settlement_e2e.rs`. Tous les autres sont modifiés. Aucune migration.

### References

- Conception (hors dépôt) § 0 (5, 6), § 3.2, § 6.2, § 6.3 ; fichier d'epic (noms partagés, ligne tva4b-6) ; registre
  C-0-3, C-0-5, C-0-8, C-0-9, Q-0-2, Q-0-3.
- `CLAUDE.md` : § Recette visuelle, § E2E, § Un appariement automatique propose, § Pattern batch, § Travailler à
  plusieurs développeurs (fichiers communs), § Review Iteration Rule (axe manuel).

## Dépendances (à recontrôler à la validation et à T0)

- **D-1 — tva4b-1** : `DocumentKind::VatReturn` → `ReversalBlocker::OwnedByVatReturn`, code sérialisé
  **`OWNED_BY_VAT_RETURN`**, rendu par `reversalBlockedBy` **et** `modificationBlockedBy` du détail pour l'écriture de
  décompte ; `reversalBlockedLabel` sans exigence ici (la fiche lit `vatSettlement`) ; `settlement_entry_id` remis à
  `NULL` par `DELETE …/settlement`. tva4b-1 ne porte **aucun** changement d'écran (le motif à l'écran est ici).
- **D-2 — tva4b-2** : (a) `GET /journal-entries/{id}/documents` rend pour l'écriture de décompte les pièces du dépôt
  sous `kind: "vatReturnDocument"`, `id` = `vat_return_documents.id`, **`vatReturnId`**, `documentKind`, `fileName`,
  `number: null` ; `hasDocuments` vrai au Journal et au Grand livre ; (b) genre d'écart de concordance
  `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` dans `GenreEcartConcordance::ALL` **avec son libellé dans
  `CONCORDANCE_KIND_LABELS` et les quatre catalogues** (G33 (g) l'impose à sa story) ; (c) l'écart porte
  `settledVatReturn` (forme `VatReturnRef` d'AC-14) ; (d) sa section de `docs/api-external.md`.
- **D-3 — tva4b-3** : `PUT …/payment` et la RF confirmée (montage de l'E2E seulement).
- **D-4 — tva4b-4** : (a) candidate `candidateType: "vat_liability"` portant la référence du décompte (forme
  `VatReturnRef`, à plat ou dans un objet `vatLiability` — l'écran suit le code), `rfReference`, `amountDue` (montant
  confirmé, signé), `direction` (`payment` | `refund`), `gap` (signé, `"0.00"` sans écart), cible générique (champ de
  genre de cible, `vat_return` ; l'acompte de l'Epic 87 n'est pas rendu par cette story) ; (b) corps d'acceptation
  `{ type: "vat_liability", bankTransactionId, vatReturnId, … }` ; (c) `accepted[]` portant `vatReturnId` et l'écart ;
  (d) codes de `failed[]` listés et stables ; (e) `GET /reconciliation/transactions/{id}` : `kind: "vat_liability"`
  et la référence du décompte ; la réponse d'annulation porte `vatReturnId` ; (f) audit `vat_return.paid` et
  `vat_return.payment_cancelled`.
- **D-5 — tva4b-5** : l'écran du décompte (lien d'arrivée `/vat?returnId=`, statut payé ou ouvert visible) ; s'il
  crée un helper de libellé de décompte, cette story le réemploie (AC-14) ; tva4b-5 ne touche ni la page de
  réconciliation, ni la fiche d'écriture, ni la concordance, ni le motif `OWNED_BY_VAT_RETURN`.
- **D-6b — 84-6b** (Epic 84, à développer) : `downloadVatReturnDocument(vatReturnId, docId): Promise<Blob>` dans
  `vat-returns/vat-return-documents.api.ts` ; à défaut de cette signature, un lecteur équivalent écrit ici sur
  `GET /api/v1/vat-returns/{id}/documents/{docId}` (84-6a AC-10), sans dupliquer celui de 84-6b s'il existe.
- **Epic 83** : 83-3b (section de concordance) ; **Epic 84** : 84-3b et 84-4b (lien `/vat?returnId=`, gel de TVA de la
  fiche), 84-6a (route de la pièce, `410 VAT_RETURN_DOCUMENT_GONE`) ; **Epic 86** : aucune attente (TDFN et forfait
  refusés en amont, aucune proposition à afficher) ; **Epic 87** : la cible « acompte » de `vat_liability` s'affichera
  par une branche de plus dans `ReconciliationProposals.svelte` et `vatReturnRefLabel` ne la couvre pas — à faire par
  l'Epic 87 (87-5b), écrit ici comme limite.

## Choix autonomes et questions produit

- **C-6-1** — Le lien de l'écriture vers son décompte passe par un **champ additif `vatSettlement` du détail**, posé
  par cette story (T2), patron de `sourceDocument` (Story 30-2c). Alternatives : coder l'identifiant dans
  `reversalBlockedLabel` (détourne un libellé) ; chercher le décompte depuis l'écran par une liste (requête de plus,
  ambiguë). Si une sœur l'a déjà livré, T2 se retire (T0). Le serveur MCP n'expose pas le champ (son détail est un
  DTO propre ; ajout possible plus tard). Réversible avant fusion.
- **C-6-2** — Une seule référence de décompte (`VatReturnRef`, `vatReturnRefLabel`) pour les quatre emplois (DRY),
  dans `vat-returns-labels.ts`, réemployant `vatAnnualPeriodLabel`.
- **C-6-3** — L'écart de montant se **signale dans la ligne** et au bilan, **sans dialogue de confirmation** :
  l'acceptation par lot reste un clic, la phrase dit ce qui reste au compte de décompte (signaler, jamais bloquer).
  Alternative : dialogue à l'acceptation (plus lourd, aucune certitude d'erreur).
- **C-6-4** — Le libellé de la période est un lien vers le décompte dans la ligne proposée, la fiche et la
  concordance : une seule URL (`/vat?returnId=`), celle de 84-4b.
- **C-6-5** — Les justificatifs s'ouvrent sur la fiche par l'instance existante d'`EntryDocuments` (bouton), plutôt
  qu'une liste inline : même dialogue qu'au Journal. Offert seulement pour une écriture de décompte (le bouton pour
  toute écriture à justificatifs serait une évolution générale, hors périmètre).
- **C-6-6** — L'inverse d'une écriture de décompte n'est pas signalée comme telle : après annulation,
  `settlement_entry_id` est nul ; le journal d'audit (`vat_return.settlement_cancelled`) et le renvoi de contre-passation
  suffisent.
- **C-6-7** — Concordance : la période liée est montrée dans la cellule du genre ; aucune phrase de synthèse neuve.
- **C-6-8** — Badge « TVA » d'une couleur propre (contraste AA vérifié par axe dans l'E2E), distinct des badges
  facture et règle.
- **Q-6-1** — Faut-il proposer le paiement **à l'écran du décompte** aussi (bouton « Rapprocher »)? Tranché non :
  le rapprochement ordinaire est le seul chemin du paiement (conception § 6.3, C-0-9) ; l'écran du décompte
  (tva4b-5) dit le statut et renvoie à la réconciliation.
- **Q-6-2** — Un remboursement (créance) proposé contre un crédit : libellé « Remboursement du décompte TVA … » ;
  l'intérêt rémunératoire (art. 88 al. 4 LTVA) n'est ni calculé ni affiché (comme l'intérêt moratoire, Q-0-4).

## Notes de version

- **Réconciliation** : le paiement (ou le remboursement) d'un décompte de TVA déposé et comptabilisé est **proposé**
  par sa référence RF et son montant confirmés ; un écart de montant est signalé ; l'acceptation et l'annulation
  passent par les gestes habituels.
- **Fiche d'écriture** : l'écriture de décompte se reconnaît (« Écriture de décompte de la TVA — période »), mène
  au décompte, dit pourquoi elle ne se modifie pas, et montre le PDF du portail et les autres pièces du dépôt comme
  justificatifs.
- **Décompte TVA, concordance** : une écriture de décompte d'une autre période est listée comme écart, avec un lien
  vers son décompte.
- **API** : champ additif `vatSettlement` sur `GET /journal-entries/{id}` ; aucun changement d'un comportement
  existant.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
