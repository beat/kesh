# Story tva8-2 : Le plus strict l'emporte — une seule fonction de décision des gels, et la cause à l'écran

Status: drafted

<!-- Fiche écrite le 2026-12-03 par l'orchestrateur de l'epic (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-8 — Gels de compte et emboîtement des gels (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-tva-8-gels.md`). **Branche** : `story/tva8-2-le-plus-strict-l-emporte`, partie
de `epic/tva-8-gels` **après la fusion de tva8-1b**. **Issue** : aucune. **Migration** : non. **Dépend de** : tva8-1b
(module `kesh_core::accounting::freezes`, `DbError::AccountFrozen`, gardes aux rangs de l'AC-5 bis). Le gel
« décompte déposé » (TVA-4.1) n'existe pas encore : il a sa place dans la fonction (AC-1), inerte.

**Splitting préventif** : `kesh-core` (fonction), `kesh-db` (faits et appels, `modification_blocker`), `kesh-api`
(projection de la fiche d'écriture), `kesh-i18n`, `frontend` (fiche d'écriture) — cinq modules, le seuil : la story
n'est pas découpée.

## Story

En tant que **comptable**,
je veux que **Kesh décide d'une seule façon si un geste sur une écriture est permis, permis avec accusé ou refusé,
quel que soit le gel en cause, et me dise lequel**,
afin de **comprendre pourquoi une écriture est en lecture seule et ce qu'il me reste permis d'y faire**, et que deux
gels qui se superposent ne se contredisent jamais.

## Contexte

**La conception** (§ 7.2, hors dépôt) :

| Gel | Portée | Montants | Attributs TVA | Autres attributs | Levée |
|---|---|---|---|---|---|
| Verrou de période (société) | écritures datées ≤ borne | refusés | avec accusé de l'Administrateur | avec accusé | Administrateur, motif |
| Exercice clos | l'exercice | refusés | refusés | avec accusé (comme 36-16a) | réouverture |
| Gel complet de compte | lignes du compte ≤ borne, donc leur écriture | refusés | refusés | refusés | Administrateur, motif |
| Gel des montants | lignes du compte ≤ borne, donc leur écriture | refusés | permis | permis | Administrateur, motif |
| Décompte déposé | écritures comptées, quelle que soit leur date, et lignes codées de la période | refusés | refusés | permis | réouverture du décompte |

« Une seule fonction de décision (`edit_permission(entry)`) combine ces cinq gels et rend, pour chaque geste, le refus
le plus strict **avec sa cause**. L'écran dit pourquoi une écriture est en lecture seule. »

**Ce qui existe** : les gels d'exercice (`FiscalYearClosed`, `LaterFiscalYearClosed` — un exercice postérieur clos,
le bilan étant cumulatif, Story 15-12b) et le verrou de période (`PeriodLocked`) sont jugés à plusieurs rangs de trois
écrivains (`create_in_tx_inner`, `update_in_tx`, `delete_in_tx`), et `modification_blocker` les reprend pour l'écran
(`modificationBlockedBy` / `modificationBlockedLabel`, `crates/kesh-api/src/routes/journal_entries.rs`). Le gel de
compte arrive par tva8-1b, au rang du verrou de période. La réaffectation analytique (`project_reassignment`, 36-16a)
juge l'« exposition » aux périodes closes (accusé de l'Administrateur) ; le lettrage manuel a sa propre règle de
période (au moins une ligne ouverte), qui n'est **pas** un gel de l'écriture et ne change pas ici.

## Acceptance Criteria

### La fonction

**AC-1 — `edit_permission`** (`kesh_core::accounting::freezes`, sans I/O), la **seule** table de décision des gels :

- `Gel` (cause) : `FiscalYearClosed`, `LaterFiscalYearClosed { fiscal_year_name }`, `VatReturnFiled { … }` (**inerte**
  jusqu'à TVA-4.1 : jamais construit en production, tests seulement ; doc-comment qui le dit), `AccountFrozenFull {
  account_id, account_number, through }`, `PeriodLocked { through }`, `AccountFrozenAmounts { … }` ;
- `Gesture` : `Amounts` (créer, supprimer, changer date, compte ou montant), `VatAttributes`, `OtherAttributes` ;
- `Verdict` : `Allowed`, `NeedsAcknowledgement(Gel)`, `Refused(Gel)` ;
- `fn verdict_of(&Gel, Gesture) -> Verdict` : **la table de la conception, ligne à ligne** (testée exhaustivement :
  six gels × trois gestes) ;
- `fn edit_permission(gels: &[Gel]) -> EditPermission` : pour chaque geste, le verdict le plus strict (`Refused` >
  `NeedsAcknowledgement` > `Allowed`) et, à verdict égal, la cause de **rang** le plus strict ; plus la liste de tous les
  gels actifs, du plus strict au moins strict.
- **Rang** (du plus strict au moins strict), écrit en tête du module avec son motif : `FiscalYearClosed`,
  `LaterFiscalYearClosed` (levée par réouverture d'un exercice), `VatReturnFiled` (réouverture du décompte),
  `AccountFrozenFull` (refuse tout, Administrateur et motif), `PeriodLocked` (attributs avec accusé, Administrateur et
  motif), `AccountFrozenAmounts` (attributs permis). Ce rang est celui des refus des écrivains (AC-3) : il garde la
  précédence existante (exercice clos, exercice postérieur clos, …, verrou de période) et place les gels de compte
  comme tva8-1b (AC-5 bis).

**AC-2 — Faits.** Une fonction de dépôt rassemble les gels d'une écriture existante — exercice (statut), exercice
postérieur clos, borne du verrou de période, bornes des comptes de ses lignes (tva8-1b, AC-3) — en `Vec<Gel>`, en
**lecture de conseil** pour l'écran (dans la transaction de lecture, sans verrou, comme `modification_blocker`) et
sous les verrous existants pour les écrivains. Une seule fonction de construction des `Gel` à partir des faits (DRY).

### Les écrivains

**AC-3 — Une décision, aux rangs existants.** Dans `create_in_tx_inner`, `update_in_tx` et `delete_in_tx`, chaque refus
de gel (exercice clos, exercice postérieur clos, gel complet, verrou de période, gel des montants) se décide par
`edit_permission` sur le geste `Amounts` (création, suppression et modification qui change date, compte ou montant)
ou sur le geste que rend `classify_update` (tva8-1b) pour un `PUT` d'attributs seuls (`OtherAttributes`) — la
logique propre au gel de compte de tva8-1b dans les dépôts est remplacée par cet appel, sans doublon. Les rangs des
refus ne changent pas : les deux gels d'exercice gardent leur rang précoce, comme **raccourci** dont un test prouve
qu'il rend la cause que rendrait `edit_permission` (le rang 1 et 2 de la table) ; les autres gels se jugent à la
position du verrou de période, par **un** appel. Les tests de précédence existants (et ceux de tva8-1b) restent verts
sans modification de leurs assertions.

**AC-4 — Les gestes d'attributs existants.** La réaffectation analytique (`project_reassignment`) obtient son verdict
par `edit_permission` sur `OtherAttributes` : `Refused` → le refus de sa cause (`AccountFrozen` pour le gel complet) ;
`NeedsAcknowledgement` → son régime d'accusé actuel (`403`/`409`, `refuse_if_exposed`), **inchangé** ; le refus
propre au gel de compte écrit par tva8-1b (AC-8) est remplacé par cet appel. Le lettrage manuel : son refus par le gel
complet (tva8-1b, AC-7) s'obtient de même ; sa règle de période (au moins une ligne ouverte) reste la sienne.

**AC-5 — Le point d'accroche de TVA-2.2 et TVA-4.1** : un doc-comment de `edit_permission` dit que le geste
« attributs de ligne » (TVA-2.2) l'appellera sur `VatAttributes` et `OtherAttributes`, et que le dépôt d'un décompte
(TVA-4.1) y ajoutera `VatReturnFiled` à la construction des faits (AC-2) ; aucune autre fonction ne décide d'un gel.

### L'écran

**AC-6 — Projection.** La lecture d'une écriture (`GET /api/v1/journal-entries/{id}`, et la réponse des gestes qui la
rendent) porte, en plus de `modificationBlockedBy` / `modificationBlockedLabel` (inchangés, compatibilité), un champ
additif `editPermission` : `{ "amounts": { "verdict": "allowed" | "needsAcknowledgement" | "refused", "cause": {
"code", "label" } | null }, "vatAttributes": {…}, "otherAttributes": {…}, "gels": [ { "code", "label" } ] }`. Codes :
`FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `ACCOUNT_FROZEN_FULL`, `PERIOD_LOCKED`, `ACCOUNT_FROZEN_AMOUNTS`
(`VAT_RETURN_FILED` réservé) ; étiquettes : nom de l'exercice, borne `AAAA-MM-JJ`, et pour un gel de compte le numéro
du compte et sa borne. `modification_blocker` se construit sur la même fonction pour ses rangs de gel (un seul
calcul).

**AC-7 — Fiche d'écriture** (`frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, messages de
`frontend/src/lib/features/journal-entries/blocker-messages.ts`) : quand le geste `amounts` est refusé, la fiche dit
la cause la plus stricte (une phrase traduite, avec le compte et la date en forme suisse pour un gel de compte), puis
ce qui reste permis (« le libellé et les projets restent modifiables » pour un gel des montants ; « tout est en
lecture seule » pour un gel complet), et, s'il y a plusieurs gels, les autres en une ligne (« Aussi : … »). Les quatre
catalogues ; `sitesTotal` recompté ; tests Vitest (une écriture par cause, et une à deux gels) ; un E2E partiel (gel
complet et gel des montants vus à la fiche) ; **captures** thème clair (gel complet, gel des montants, deux gels) sous
`kesh-gate-logs/epic-tva/tva-8/captures/`.

**AC-8 — Le `PUT` d'attributs seuls depuis la fiche** : sous gel des montants, le bouton *Modifier* reste offert ; le
formulaire d'édition rend non modifiables la date, les comptes et les montants (désactivés, avec l'explication), et
laisse le journal, le libellé et les projets. Test Vitest et E2E (modifier le libellé d'une écriture gelée en
montants : `200`). Sous gel complet, *Modifier* et *Supprimer* ne sont pas offerts.

### Tests et documentation

**AC-9 — Tests.** Unitaires : la table (AC-1), le rang, la combinaison de deux et trois gels, le raccourci des gels
d'exercice (AC-3). Dépôt et API : pour chaque écrivain, une écriture sous deux gels à la fois (verrou de période et gel
complet ; exercice clos et gel des montants) rend la cause du rang le plus strict ; la projection `editPermission`
traverse la frontière HTTP (test e2e de l'API).

**AC-10 — Documentation.** `docs/manual/fr/user-manual.tex` : une sous-section « Pourquoi une écriture est en lecture
seule » — le tableau des gels (sans le décompte déposé, qui arrive avec TVA-4), le plus strict l'emporte, ce que dit la
fiche. `docs/api-external.md` : le champ `editPermission`, ses codes. PDF non commité.

## Tasks / Subtasks

- [ ] T0 — Relire les points renvoyés « à l'étape 0 » ; citer les lignes lues.
- [ ] T1 — Tests rouges (AC-9, AC-7, AC-8).
- [ ] T2 — Fonction et rang (AC-1), faits (AC-2).
- [ ] T3 — Écrivains et gestes d'attributs (AC-3, AC-4, AC-5) ; `modification_blocker` (AC-6).
- [ ] T4 — Projection API, fiche d'écriture, formulaire (AC-6 à AC-8) ; captures.
- [ ] T5 — Manuel, `api-external.md` (AC-10).
- [ ] T6 — Gates au dernier commit de code : nextest complète, gate frontend, E2E partiel.

## Dev Notes

- Ne pas déplacer les rangs documentés des refus (« ne pas réordonner ») : la fonction décide, les écrivains gardent
  leurs positions.
- `modificationBlockedBy` garde ses valeurs (compatibilité de l'API) ; `editPermission` est additif.
- Le décompte déposé n'existe pas : ne pas créer de table ni de lecture ; la variante est inerte.

## Notes de version

- **Ajouté** — La fiche d'une écriture dit pourquoi elle est en lecture seule (exercice clos, verrou de période, gel
  complet ou des montants d'un compte), ce qui reste permis, et les autres gels. Sous gel des montants, le libellé, le
  journal et les projets restent modifiables. Champ `editPermission` (additif) sur la lecture d'une écriture.

## Change Log

- 2026-12-03 — Fiche écrite (orchestrateur).

## Dev Agent Record

*(à remplir par le développement)*
