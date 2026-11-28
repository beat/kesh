# Story 56-3 : banque et rapprochement — annulation d'un rapprochement et lettrage (surlignage), comptes bancaires et règles (sans)

Status: ready-for-dev

Epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, décisions D1, D3, D5, D6 et D7. Sites de
l'inventaire :
- avec surlignage : **R7** et **L2** ;
- sans surlignage : **B1** et **R9**.

Issue : #À-VENIR (a). Release : celle de l'epic. **Frontend seulement.** Cette story suit la 56-2, dont elle reprend le
rendu du défilement au *Retour*.

## Story

En tant que comptable,
je veux que les comptes suivants ouvrent le grand livre de ce compte :
- le compte de l'écart d'un rapprochement à annuler ;
- le compte d'un groupe de lettrage ;
- le compte comptable lié d'un compte bancaire ;
- la contrepartie d'une règle d'affectation,

afin de contrôler une transaction ou un solde là où je le vois, puis de revenir par *Retour*.

## Modules touchés (règle de splitting préventif)

*(Depuis D12, 2026-11-26 au soir : **six**, avec `kesh-i18n` — une clé neuve pour l'avis de la garde, AC-9 ;
`lib/shared` compte déjà, par `split-around-placeholder.ts`. Déclaré au mainteneur, fichier d'epic, Q14.)* Cinq modules,
comptés selon la règle du fichier d'epic (D10) :
- `reconciliation` : `CancelReconciliationDialog.svelte`, `rules/RulesList.svelte` ;
- `open-items` : `LetteringGroupPanel.svelte` ;
- `bank-accounts` : `routes/(app)/bank-accounts/+page.svelte` ;
- `lib/shared/utils` : `split-around-placeholder.ts`, neuf (D7), que la 56-4 reprend ;
- `docs/manual/fr/user-manual.tex`.

S'y ajoute `frontend/tests/e2e`.

**Aucune clé i18n neuve** : le message de R7 est coupé sur un marqueur (D7). *(Sauf, depuis D12,
`common-unsaved-changes-blocked`, AC-9.)*

**Aucune page hôte ne charge les exercices** : `AccountLink` résout `at` (56-1). Le défilement vient de la 56-2, et les
postes ouverts tiennent leur état dans l'URL. **Une page pose un `snapshot`** : `/bank-accounts`, pour ses deux bascules
« clos » et « archivés » (AC-3).

## Ce qui se lit au code

Relevé à `origin/main` `fbfa64a27`.

- **R7 — le dialogue d'annulation.**
  - `lib/features/reconciliation/CancelReconciliationDialog.svelte:106-128` compose `groupGapText` à partir de
    `view.differenceAccount` (`{ id, number, name }`, `reconciliation.types.ts:324`), par la clé
    `reconciliation-cancel-confirm-group-gap`. Il est rendu à `:234-235`.
  - Le compte précède la virgule dans les quatre locales (`fr-CH:1839`, `de-CH`, `en-CH` et `it-CH:1756`).
  - La vue porte `matchedEntryId` (`:293`) et `bookingDate` (`:292`), mais **ni la date de valeur ni la date de
    l'écriture**.
  - Or l'écriture d'un règlement est datée de la **date de valeur** : `payment_date(tx) =
    tx.value_date.unwrap_or(tx.booking_date)` (`crates/kesh-db/src/repositories/reconciliation.rs:296-298`) et
    `entry_date: value_date` (`grouped_settlements.rs:1173`).
  - Le dialogue est monté sur `bank-import/[id]/+page.svelte:217`, où le bouton est réservé à Comptable et Admin
    (`:37-39`), et sur `invoices/[id]/+page.svelte:1537` (import à `:53`). Il n'a aucune saisie.
  - Le Vitest existant `CancelReconciliationDialog.test.ts:267-269` lit le `textContent` exact (« … passé au compte 6940
    Frais bancaires, … »).
- **L2 — le panneau d'un groupe.**
  - `lib/features/open-items/LetteringGroupPanel.svelte:68-72` montre `{g.accountNumber} {g.accountName}`.
  - `g.accountId` est connu. Chaque ligne `g.lines[]` porte `id`, `entryId` et `date` (`:95-98`).
  - Ses tests sont dans `panels.test.ts:85-86`.
  - L'URL des postes ouverts tient son état (`open-items/+page.svelte:11`).
- **B1 — le tableau des comptes bancaires.**
  - `routes/(app)/bank-accounts/+page.svelte:354-361` : `accountLabel(ba.journalAccountId)` rend « Non configuré » si le
    compte est nul, et `#id` s'il n'est pas dans la liste. Le rendu est à `:1435`, dans une cellule atténuée
    `{dimClass(ba)}` (`:1434`) pour un compte clos ou archivé.
  - La liste des comptes est chargée sans les archivés (`fetchAccounts()`) et vidée en cas d'échec (`:308-310`).
  - Ses tests sont dans `bank-accounts-page*.test.ts`.
- **R9 — la liste des règles.**
  - `rules/RulesList.svelte:27-31` : `accountLabel(r.counterpartyAccountId)`, rendu à `:181`, avec un repli en `#id`.
  - La page charge les comptes **sans les archivés** (`rules/+page.svelte:30`). Une règle dont la contrepartie est
    archivée affiche donc `#id`.

## Critères d'acceptation

1. **AC-1 — Annulation d'un rapprochement (R7).**
   - **La période.** À l'ouverture du dialogue, s'il y a un écart, le dialogue lit l'écriture
     (`GET /api/v1/journal-entries/{matchedEntryId}`, tous rôles) et prend son `fiscalYearId`.
   - **Le lien.** Le message `reconciliation-cancel-confirm-group-gap` est rendu avec un marqueur à la place de
     `{ $account }`, puis coupé par `splitAroundPlaceholder` (D7). Le compte est rendu par un `AccountLink` entre les deux
     morceaux, avec :
     - `label` = « numéro nom », comme aujourd'hui ;
     - `accountId = view.differenceAccount.id` ;
     - `entryId = view.matchedEntryId` ;
     - `at = { fiscalYearId }`.
   - **Le texte reste identique** dans les quatre locales.
   - Tant que l'écriture n'est pas lue, ou si sa lecture échoue, le compte est du texte. Un `matchedEntryId` nul avec un
     écart donne du texte, sans lecture.
   - Le clic ferme le dialogue (la page est quittée). *Retour* rend la page d'origine, dialogue fermé (D6).
   - *Constat* :
     - Vitest :
       - le `href` exact ;
       - **après** `waitFor` du lien, un `textContent` égal à celui d'aujourd'hui. La sentinelle `:267-269`, lue avant la
         lecture, reste un filet ;
       - le texte sans lien avant la lecture, et en échec.
     - Les Vitest simulent `listFiscalYears` (simulation partielle de `fiscal-years.api`) et `getJournalEntry`
       (`journal-entries.api.ts:38`). Ils posent `authState.currentUser` (`authState.login`), sans quoi il n'y a pas de
       cache et le lien reste du texte (56-1, AC-7), et appellent `resetLinkPeriodCache()` avant chaque test. Il en va de même pour `RulesList`, `panels` et la page
       des comptes bancaires.
     - `splitAroundPlaceholder(text: string, marker: string): { before: string; after: string } | null` (contrat) :
       - le marqueur est `MARKER = '\uE000'` (zone privée), exporté, passé à `i18nMsg` comme valeur de `{ $account }` ;
       - la fonction rend `null` si le marqueur est absent (traduction qui aurait perdu `{ $account }`) ou présent plus
         d'une fois ;
       - sur `null`, R7 rend `text.replaceAll(MARKER, label)` : un seul site d'appel de la clé, ce qui laisse `sitesTotal`
         et la garde « site ↔ repli » inchangés.
       - Les marques d'isolation de Fluent (FSI, PDI) sont consommées par `i18nMsg` (`i18n.svelte.ts:27`) : `before` et
         `after` n'en contiennent aucune.
     - Vitest de `splitAroundPlaceholder` : marqueur au début, au milieu, à la fin (valeurs attendues `before` et
       `after`), absent (`null`), double (`null`).
     - Un Vitest lit les quatre `messages.ftl` et vérifie que `reconciliation-cancel-confirm-group-gap` porte un et un seul
       `{ $account }` dans chaque locale.
     - **Une écriture datée de l'exercice suivant la date de comptabilisation** (Vitest du dialogue) : `bookingDate` le
       30.12, et l'écriture simulée (`getJournalEntry`) dans l'exercice suivant. Le `href` porte les bornes de l'exercice
       de l'écriture. Mutation : prendre `bookingDate`, et le test rougit.
2. **AC-2 — Groupe de lettrage (L2).**
   - Le libellé du groupe devient un `AccountLink`, avec `accountId = g.accountId`. Par `children` (56-1), le numéro garde
     son `font-mono` (`LetteringGroupPanel.svelte:70`).
   - L'écriture visée est **la plus récente du groupe** : date maximale, puis `entryId` maximal à date égale. C'est le
     défaut de Q10.
   - On prend `entryId` de cette écriture, et `at = { fiscalYearId }` de sa ligne (`LetteringDetailLine.fiscalYearId`,
     `open-items.types.ts:126`) : le grand livre de l'exercice de l'écriture.
   - Le manuel dit que le lien montre « la dernière écriture du groupe ».
   - Si le mainteneur retient « toutes les écritures » (Q10), la story s'arrête avant T3, et la 56-1 est reprise
     (`entryId` en liste).
   - *Constat* : Vitest (`panels.test.ts`) : `href`, départage à date égale, et groupe à deux exercices (exercice de la plus
     récente).
3. **AC-3 — Comptes bancaires (B1).**
   - Le libellé de la colonne « Compte comptable lié » devient un `AccountLink`, avec `label` égal au libellé
     d'aujourd'hui, `accountId = ba.journalAccountId` et `at = { today: true }`.
   - « Non configuré » reste du texte. **`#id` est lié** (D3) : c'est le cas du compte archivé, et `label` vaut `#id`.
   - **Les bascules reviennent.**
     - La page tient `includeArchived` et `includeClosed` dans un `$state` (`bank-accounts/+page.svelte:94`, `:96`), lus
       par `listBankAccounts(includeArchived, includeClosed)` (`:291`).
     - Elle pose un `snapshot` : `capture` rend les deux valeurs ; `restore` les remet, puis recharge la liste.
     - **Une réponse périmée est ignorée**, par un numéro de séquence dans `reload()` (`:290-291`). Au *Retour* et au
       rechargement, le montage lance `reload()` (`onMount`, `:324-327`), puis `restore` le relance : deux lectures
       concurrentes. Le numéro couvre aussi la clôture et la réouverture. Le commentaire B-3 (`:935-940`, « la dernière
       réponse arrivée gagne ») est récrit.
     - Comme pour le plan comptable (56-4), un rechargement de la page les garde aussi.
   - La cellule porte déjà `{dimClass(ba)}` (`opacity-50`, `:662-663`). Le lien n'en reçoit pas une seconde fois : sa
     classe est celle par défaut.
   - **Le contraste d'une ligne close** est contrôlé par `axe` sur une ligne close des données de l'E2E. S'il échoue,
     c'est un défaut de l'atténuation existante (le texte d'aujourd'hui l'est aussi). Une issue est ouverte, et la ligne
     est exclue du contrôle, avec la raison au Change Log.
   - *Constat* : Vitest dans `bank-accounts-page*.test.ts` (fichier nommé au T0), sur quatre cas :
     - le `href` ;
     - un compte archivé en `#id` ;
     - « Non configuré » ;
     - `restore({ includeClosed: true })`, qui recharge avec les comptes clos ;
     - la réponse du montage, résolue **après** celle du `restore`, est ignorée (mutation : numéro de séquence retiré).
4. **AC-4 — Règles d'affectation (R9).**
   - La contrepartie de chaque règle devient un `AccountLink`, avec `label` égal au libellé d'aujourd'hui et
     `at = { today: true }`.
   - `#id` est lié (une contrepartie archivée).
   - *Constat* : Vitest de `RulesList`, avec le cas d'une contrepartie archivée.
5. **AC-5 — *Retour*.** `axe` est sans violation sur `/bank-accounts` (bascule des clos mise), `/reconciliation/rules`,
   `/open-items` (groupe ouvert) et `/bank-import/[id]` (dialogue ouvert). Le défilement vient de la 56-2, et l'état des postes ouverts vient de l'URL.
   - *Constat* : E2E `account-links.spec.ts`, bloc `56-3`, fenêtre basse (56-2, AC-7), pages défilées à la main.
   - **Comptes bancaires**
     - Données : six comptes bancaires créés par l'API, sur le modèle de `bank-accounts-closed.spec.ts:62-123`, avec six
       IBAN valides et six comptes de liquidités du plan. L'un est clos par `POST …/close`. Rien n'est à nettoyer :
       chaque spec repart d'une base neuve (`seedTestState`).
     - Parcours : on met la bascule des clos, on défile, puis on clique sur le compte lié de la ligne close.
     - *Retour* ramène à `/bank-accounts` : la bascule est toujours mise, la ligne close à l'écran, et `window.scrollY`
       est rendu à ±2 px. Puis `page.reload()` garde la bascule.
   - **Règles d'affectation**
     - Données : douze règles par l'API.
     - Parcours : clic sur la contrepartie de la dernière, puis *Retour* → `/reconciliation/rules`, et `window.scrollY`
       rendu.
   - **Postes ouverts**
     - Données : un compte lettrable et deux écritures lettrées par l'API, sur le modèle d'`open-items.spec.ts`.
     - Parcours : groupe ouvert, clic sur le compte du groupe → grand livre, ligne surlignée → *Retour* → même URL de
       `/open-items` (compte, `asOf`, `group`), et `window.scrollY` rendu. La page normalise son URL par un `goto` du même
       chemin (`open-items/+page.svelte:11`), le cas que traite le module de *Retour*.
   - **Annulation d'un rapprochement**
     - Données : un règlement groupé avec écart, par l'API, sur le modèle de `reconciliation-group.spec.ts:198-282`
       (`differenceAccountId`).
     - Parcours : sur `/bank-import/[id]`, dialogue ouvert → clic → ligne surlignée → *Retour* → `/bank-import/<id>`,
       dialogue fermé, et `window.scrollY` rendu.
     - Le dialogue pose `overflow: hidden` et `pointer-events: none` sur le `body` (bits-ui,
       `body-scroll-lock.svelte.js:109`), sans changer `scrollY`. On le constate au T0. Si l'écart dépasse 2 px, c'est une
       limite, tracée en issue.
     - Les données viennent d'une **extraction** des fonctions locales de `reconciliation-group.spec.ts` (`openGroup`
       `:118`, `add` `:130`, `clientScene` `:141`, et `clientInvoice`, `expenseAccount` dont elles dépendent) vers `helpers/api-fixtures.ts` (DRY). Les comptes désignés posés pour le test sont restaurés
       en `afterEach`, comme à `:190-198`.
6. **AC-6 — Rien dans les modales de saisie** (D6).
   - `grep -rln "AccountLink" frontend/src/lib/features/reconciliation --include='*Modal.svelte'` est vide. C'est
     récursif, et `rules/RuleFormModal.svelte` est compris. La sortie va au Change Log.
   - Un Vitest rend chacune des cinq modales et vérifie qu'elle n'a aucun `a[href^="/reports"]` :
     `ManualMatchModal`, `TransactionSplitModal`, `GroupSettlementModal`, `LinkSettlementModal`, `RuleFormModal`.
7. **AC-7 — Wise.** Si l'Epic 39 est dans `main` à la reprise, B1 et R9 s'y appliquent, puisque ce sont les mêmes
   fichiers. Le second arrivé garde les deux intentions. Les pages de revue des prestataires (V2 à V4) restent **hors de
   la story** (Q3).
8. **AC-8 — Manuel.** Une phrase chacun :
   - § *Comptes bancaires* (`user-manual.tex:2938`), qui dit aussi que *Retour* garde les bascules « clos » et
     « archivés » ;
   - § *Règles d'affectation* (`:3867`) ;
   - § *Annuler un rapprochement* (`:3899`), où le règlement groupé « nomme l'écart et son compte » : son compte ouvre le
     grand livre de l'exercice de l'écriture, et *Retour* ramène à la page ;
   - § *Voir et défaire un groupe* (`:4103`, « La vue du groupe dit son compte »), avec « la dernière écriture du groupe ».

   Les lignes sont celles d'`origin/main` et se relèvent au T0. Le PDF aplati est contrôlé. `.tex` seul.

9. **AC-9 — Une saisie en cours refuse de partir** (D12 — décision de l'utilisateur et avis UX du 2026-11-26, soir).
   - **Le module** `lib/shared/navigation/unsaved-changes.svelte.ts` (neuf) : `guardUnsavedChanges({ isDirty, focusTarget
     })`, appelée pendant l'initialisation d'une page, pose un `beforeNavigate` : si `isDirty()` est vrai, `cancel()`,
     **quel que soit le type** — `link`, `goto` (menu, onglets), `popstate` (le *Retour* du navigateur) — ; pour `leave`
     (fermeture de l'onglet, rechargement), `cancel()` fait paraître le `beforeunload` générique du navigateur, sans avis
     de Kesh. Pour les autres types, elle passe `blocked` à vrai et rend le focus à `focusTarget()` (le premier champ du
     formulaire). `blocked` retombe dès que `isDirty()` redevient faux.
   - **L'avis** `lib/shared/navigation/UnsavedChangesAlert.svelte` (neuf), placé par la page près du formulaire :
     `role="alert"`, `data-testid="unsaved-changes-blocked"`, « **Modifications non enregistrées.** Enregistrez-les ou
     annulez-les avant de quitter cette page. » (`common-unsaved-changes-blocked`, espace `common`, quatre locales :
     « **Ungespeicherte Änderungen.** Speichern oder verwerfen Sie sie, bevor Sie diese Seite verlassen. », « **Modifiche
     non salvate.** Salvatele o annullatele prima di lasciare questa pagina. », « **Unsaved changes.** Save or discard them
     before leaving this page. » ; la partie en gras est une balise du composant, non une concaténation : deux clés si le
     catalogue ne porte pas de balisage, à trancher au T0 contre `i18n-libelle-en-dur`).
   - **Appliqué à `/bank-accounts`** : `isDirty` est vrai quand un formulaire en ligne est ouvert (`mode.kind` vaut
     `create`, `edit-full`, `edit-journal` ou `opening-balance`, `bank-accounts/+page.svelte:96-104`) **et** qu'une
     valeur diffère de celle relevée à son ouverture ; *Annuler* et l'enregistrement réussi le remettent à faux. Les liens
     B1 des autres lignes restent cliquables, et c'est eux que la garde retient.
   - **Le *Retour* de la 56-2** : une navigation refusée n'a pas d'`afterNavigate` ; l'automate du module de *Retour* revient
     au repos à la navigation suivante (56-2, AC-5) ; c'est constaté.
   - Kesh n'avait aucune garde de ce genre ; la garde de toute l'application est l'issue h) du fichier d'epic.
   - *Constat* : Vitest du module — `cancel` appelé pour `link`, `goto`, `popstate`, `leave` si sale, jamais si propre ;
     `blocked` posé sauf pour `leave` ; focus rendu ; mutation : type `popstate` exclu → rouge. Vitest de la page — formulaire
     ouvert sans changement : le lien B1 part ; un champ changé : il ne part pas, l'avis paraît, le focus revient au champ.
     E2E, bloc `56-3` : champ de création changé, clic sur un lien B1 → URL inchangée, avis visible ; *Retour* du
     navigateur → URL inchangée ; *Annuler* puis *Retour* → la page précédente. `axe` sans violation avec l'avis.

## Tests à écrire, et la preuve du rouge

- **Vitest** : `CancelReconciliationDialog.test.ts`, `split-around-placeholder.test.ts`, `panels.test.ts`,
  `bank-accounts-page*.test.ts`, `RulesList.test.ts` et le test des modales.
- Rouges sans le correctif, **sauf** des filets déclarés tels, sans preuve du rouge : la sentinelle de texte `:267-269`,
  le test des modales, le test des quatre locales, « texte sans lien avant lecture ou en échec », et « Non configuré ». Journal :
  `kesh-gate-logs/s56-3/vitest-rouge-avant.log`.
- **E2E** : voir l'AC-5.

## Recette visuelle

Captures en thème clair, dans `kesh-gate-logs/s56-3/` :
- le dialogue d'annulation ;
- un groupe de lettrage ;
- les comptes bancaires, y compris une ligne atténuée ;
- les règles ;
- le grand livre d'arrivée depuis le lettrage.

## Tâches

- [ ] **T0** — Relever les lignes sur la branche. Vérifier que Q10 a été tranchée, et appliquer le défaut sinon. Nommer
      les fichiers de test réels.
- [ ] **T1** — Écrire les tests rouges.
- [ ] **T2** — `splitAroundPlaceholder` et R7, avec la lecture de l'écriture.
- [ ] **T3** — L2.
- [ ] **T4** — B1 et R9.
- [ ] **T4bis** — La garde (AC-9) : module, avis, clé, `/bank-accounts`.
- [ ] **T5** — Manuel, E2E et captures.
- [ ] **T6** — Gates.

## Gates

- **Frontend** : les quatre commandes.
- **E2E** : `account-links.spec.ts`, `open-items.spec.ts`, `reconciliation-group.spec.ts`, `bank-accounts-crud.spec.ts`,
  `bank-accounts-closed.spec.ts`, `bank-account-journal-link.spec.ts` et `reconciliation-rules.spec.ts`.
- **À la clôture** : `nextest -p kesh-i18n` et `binary(textes_coherents)`, le manuel changeant.

## Note de version

*Banque et rapprochement* :
- le compte de l'écart d'un rapprochement à annuler ouvre le grand livre de l'exercice de l'écriture, la ligne surlignée ;
- le compte d'un groupe de lettrage fait de même, sur sa dernière écriture ;
- le compte comptable d'un compte bancaire, et la contrepartie d'une règle, ouvrent le grand livre de l'exercice en
  cours ; *Retour* garde les bascules « clos » et « archivés » des comptes bancaires.

*Retour* ramène à la page. (refs #À-VENIR)

## Dev Notes

### Choix et écarts

- **C-56-3-1 — Rien dans les modales de saisie** (D6).
- **C-56-3-2 — L'écriture lue pour sa date.** L'écriture d'un règlement est datée de la date de valeur. C'est la seule
  source juste sans changer l'API.
- **C-56-3-3 — Pas de lien depuis l'import bancaire.** Il n'affiche aucun compte du plan, et son lien « Voir l'écriture »
  existe déjà.

### References

- `epic-56-liens-de-compte.md`, D3, D5, D6, D7 et Q10.
- Inventaire : R7, L2, B1 et R9.

## Dev Agent Record

### Agent Model Used

### Completion Notes List

### Issues à ouvrir

Chaque point non corrigé y est écrit : sévérité, site (`chemin:ligne`), texte de l'issue, et « Epic 56, story 56-3 ».

### File List

## Change Log

- 2026-11-26 : fiche créée au kickoff de l'Epic 56.
- 2026-11-26 : validation P1 (Sonnet) 0/0/3/7, remédiée et récrite.
  - V1-1 : la date de valeur ; l'écriture est lue pour son exercice, et un test passe la borne.
  - V1-2 : la période est résolue par `AccountLink` (56-1), sans chargement par les hôtes.
  - V1-3 : `#id` est lié partout (D3), avec un test « compte archivé ».
  - V1-4 et V1-5 : l'écriture la plus récente, avec un départage, et Q10 au mainteneur.
  - V1-6 : `grep` récursif et test des modales.
  - V1-7 : coupe sur marqueur, sans clé neuve ; sentinelle `:268-270`.
  - V1-8 : montages nommés.
  - V1-9 : classe atténuée et fichiers de test réels.
  - V1-10 : montage `:1537`, lignes du manuel à `origin/main`.
- 2026-11-26 : validation P2 (Opus) 0/0/4/8, remédiée.
  - V2-1 : contrat de `splitAroundPlaceholder` (marqueur, `null`, repli).
  - V2-2 : pas de double atténuation, ligne close aux données, contraste tranché.
  - V2-3 : `scrollY` sur les quatre parcours, règles comprises, et le blocage du `body` par le dialogue.
  - V2-4 : titre du lien inchangé, juste pour l'écriture surlignée (Q10 corrigée au fichier d'epic).
  - LOW V2-5 à V2-12 repris :
    - annexe ;
    - quatre locales ;
    - filets déclarés ;
    - `children` et `fiscalYearId` pour L2 ;
    - test de la date de valeur ;
    - manuel `:4103` ;
    - données et `#id` ;
    - specs nommées.
- 2026-11-26 : validation P3 (Sonnet) 0/0/1/10, remédiée.
  - V3-1 : `snapshot` des deux bascules de `/bank-accounts`, dont le parcours passe par une ligne close.
  - LOW repris :
    - sentinelle relue après l'apparition du lien ;
    - marques FSI et PDI consommées ;
    - repli par `replaceAll` ;
    - données des comptes bancaires, sans nettoyage ;
    - repli du dialogue retiré, au profit d'une limite tracée ;
    - simulations et remise à zéro du cache ;
    - extraction des helpers du règlement groupé ;
    - pages de l'`axe` ;
    - `matchedEntryId` nul ;
    - comptage D10.
- 2026-11-26 : validation P4 ciblée (Opus) 0/0/1/5, remédiée : numéro de séquence dans `reload()` et son test, `page.reload()` à l'E2E (V4-1) ; propagation des bascules au manuel et à la note de version (V4-2) ; simulations avec utilisateur posé (V4-3) ; fonctions extraites nommées (V4-4) ; borne de la sentinelle (V4-5) ; états de l'`axe` (V4-6).
- 2026-11-26 : validation P5 ciblée (Sonnet) 0/0/0/2 — **validation terminée**. Tendance : P1 Sonnet 0/0/3/7 → P2 Opus 0/0/4/8 → P3 Sonnet 0/0/1/10 → P4 ciblée Opus 0/0/1/5 → P5 ciblée Sonnet 0/0/0/2. Les deux LOW se reprennent au **T0**, ligne lue citée au Change Log : V5-1 (`authState.login({…}, { broadcast: false })` puis `clearSession()` après chaque test, précédent `reconciliation.api.test.ts:35-36`), V5-2 (`loading` retombe à l'application de la dernière réponse, ou limite notée).
- 2026-11-26 (soir) : **D12 versée** (décision de l'utilisateur et avis UX) — une saisie en cours refuse de partir : module
  `guardUnsavedChanges`, avis `UnsavedChangesAlert`, clé `common-unsaved-changes-blocked`, appliqués à `/bank-accounts`
  (AC-9, T4bis) ; six modules, déclaré (Q14). Sans passe de remédiation (la prochaine passe serait la sixième) : une passe
  ciblée hors décompte la relit, ses points au-dessus de LOW vont au T0.
