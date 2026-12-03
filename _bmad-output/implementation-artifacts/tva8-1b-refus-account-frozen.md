# Story tva8-1b : Refus `ACCOUNT_FROZEN` sur tous les chemins d'écriture

Status: drafted

<!-- Fiche écrite le 2026-12-03 par l'orchestrateur de l'epic (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-8 — Gels de compte et emboîtement des gels (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-tva-8-gels.md`). **Branche** : `story/tva8-1b-refus-account-frozen`, partie de
`epic/tva-8-gels` **après la fusion de tva8-1a**. **Issue** : aucune. **Migration** : non. **Dépend de** : tva8-1a
(les deux bornes `accounts.frozen_full_through`, `frozen_amounts_through`, l'entité `Account`). **Bloque** : tva8-2.

**Splitting préventif** : `kesh-core` (décision pure), `kesh-db` (gardes), `kesh-api` (erreur, refus par proposition
des lots, test d'inventaire), `kesh-i18n` (message), `frontend` (message d'erreur) — cinq modules, le seuil, non
au-delà : la story n'est pas découpée. L'écran qui dit **pourquoi** une écriture est en lecture seule est en tva8-2.

## Story

En tant que **comptable**,
je veux que **Kesh refuse toute écriture qui créerait, modifierait ou supprimerait une ligne d'un compte gelé datée
jusqu'à la borne**, en me disant quel compte et jusqu'à quand,
afin qu'**un compte rapproché ou clôturé ne puisse plus changer en silence**, quel que soit l'écran ou la route
employé.

## Contexte

**La conception** (§ 1.3, § 7.1, § 11 risque 5, hors dépôt) :

- **Le gel se vérifie au niveau de l'écriture.** La modification d'une écriture **remplace toutes ses lignes**
  (`journal_entries::update_in_tx`, `DELETE FROM journal_entry_lines WHERE entry_id = ?` puis réinsertion). Un gel
  tenu par identifiant de ligne se perdrait au premier `PUT`. Une écriture est gelée dès qu'**une** de ses lignes
  porte un compte gelé et que la **date de l'écriture** est au plus la borne.
- **Gel complet** : l'écriture est en lecture seule — ni création, ni modification, ni suppression, ni geste sur ses
  attributs.
- **Gel des montants** : création, suppression, et toute modification du montant, du compte ou de la date refusées ;
  les attributs restent modifiables.
- **Une contre-passation datée après la borne reste permise.**
- **Risque 5** : un geste qui contournerait la garde (import, rejeu, restauration) contournerait le gel. La revue doit
  énumérer **tous les chemins d'écriture** sur `journal_entry_lines`, en inventoriant les sites non gardés (§
  *Inventorier les sites NON RÉSOLUS* de `CLAUDE.md`).

**Le geste « attributs de ligne »** (`PATCH …/line-attributes`) n'est pas écrit ici : il appartient à TVA-2.2
(registre, C-kickoff-2). D'ici là, sous gel des montants, le `PUT` d'une écriture qui ne change ni sa date, ni ses
comptes, ni ses montants (seulement le journal, le libellé, les projets) reste permis (AC-5).

## Acceptance Criteria

### Décision pure

**AC-1 — Module `kesh_core::accounting::freezes`** (nom à confirmer au code, sans I/O) :

- `AccountFreeze { full_through: Option<NaiveDate>, amounts_through: Option<NaiveDate> }` ;
- `FreezeLevel::{Full, Amounts}` ; `fn level_at(&AccountFreeze, date) -> Option<(FreezeLevel, NaiveDate)>` : `Full`
  si `date ≤ full_through`, sinon `Amounts` si `date ≤ amounts_through`, sinon rien (seuil **inclusif**, comme le
  verrou de période) ; la borne rendue est celle qui s'applique ;
- `fn entry_freeze(date, comptes: &[(account_id, account_number, AccountFreeze)]) -> Option<FrozenBy>` : le niveau le
  plus strict sur les comptes de l'écriture (`Full` avant `Amounts`), et, à niveau égal, le compte au plus petit numéro
  (ordre des chaînes `accounts.number`, puis `account_id` en cas d'égalité : déterministe) — `FrozenBy { account_id,
  account_number, level, through }` ;
- `EntryGesture::{Create, ChangeAmounts, ChangeAttributes, Delete}` et `fn refuses(FreezeLevel, EntryGesture) ->
  bool` : `Full` refuse les quatre ; `Amounts` refuse `Create`, `ChangeAmounts`, `Delete`, et admet
  `ChangeAttributes` ;
- `fn classify_update(avant, après) -> EntryGesture` : `ChangeAttributes` si la date, le nombre de lignes et, ligne à
  ligne dans l'ordre, le compte, le débit, le crédit et la partie en devise (montant, cours, provenance) sont
  identiques ; sinon `ChangeAmounts` (des lignes identiques dans un autre ordre comptent comme `ChangeAmounts` :
  choix conservateur, écrit au doc-comment). ⚠️ DRY : `is_no_op_change` (`journal_entries.rs`) compare déjà ces
  champs ; la comparaison « montants » ne s'écrit qu'une fois — `is_no_op_change` = « `classify_update` rend
  `ChangeAttributes` » **et** journal, libellé et projets identiques —, sur une vue des lignes propre à `kesh-core`
  (le dépôt la construit depuis `JournalEntryLine` et `NewJournalEntryLine`) ;
- tests unitaires de la table complète (deux niveaux × quatre gestes × date avant, à, après la borne ; deux comptes
  gelés à des niveaux différents ; classification de chaque champ qui change).

Ce module est **le seul** endroit où se décide qu'un gel de compte refuse un geste ; tva8-2 l'étend en fonction
unique de tous les gels (ne pas dupliquer sa logique dans les dépôts). **Reprise par tva8-2** (orchestrateur, report de la
validation P1 de tva8-2) : `EntryGesture` et `refuses` y sont remplacés par `Gesture` et `verdict_of` ; les entrées
du registre de l'inventaire (AC-10) qui citent une fonction de garde de cette story seront mises à jour par tva8-2.

### Refus

**AC-2 — Erreur.** `DbError::AccountFrozen { account_id, account_number, level, frozen_through, attempted }`
(`crates/kesh-db/src/errors.rs`) → `409 ACCOUNT_FROZEN` (`crates/kesh-api/src/errors.rs`), `details` = `{
"accountId", "accountNumber", "level": "full" | "amounts", "frozenThrough": "AAAA-MM-JJ", "attempted":
"AAAA-MM-JJ" }`, message traduit dans les quatre locales (« Le compte 1020 est gelé jusqu'au 31.12.2026 … »). Aucun
texte français dans l'erreur `DbError` (code + détails seulement ; le texte de repli de `kesh-api/src/errors.rs` suit
le patron de `PERIOD_LOCKED`). `attempted` est la date de l'état gelé : la date de l'écriture à la création et à la
suppression ; au `PUT`, l'ancienne date si c'est l'état « avant » qui refuse, la nouvelle sinon (AC-5).

**AC-3 — Lecture des bornes, sous verrou partagé.** Une **seule** fonction de dépôt (DRY), p. ex.
`accounts::freeze_bounds_in_tx(tx, company_id, account_ids)`, lit `number`, `frozen_full_through` et
`frozen_amounts_through` des comptes donnés **avec `LOCK IN SHARE MODE`** (⛔ pas `FOR SHARE`, refusé par MariaDB
10.11 — doc de `validate_lines_accounts_in_tx`), dans la transaction du geste, **scopée par `company_id`**
(`WHERE company_id = ? AND id IN (…)`) : un compte d'une autre société n'y a pas de borne et ne livre jamais son
numéro (KF-002 — sans ce filtre, le gel complet, jugé **avant** le contrôle d'appartenance de l'étape 2 à la
création, nommerait le compte d'une autre société). La pose et la levée (tva8-1a) prennent le compte `FOR UPDATE`,
si bien qu'un gel et un geste sur le même compte se sérialisent — pas de fenêtre, à la différence du verrou de
période. `validate_lines_accounts_in_tx` n'est **pas** étendue (son rang, l'étape 2 de la création, vient après le
rang du gel complet). Comptes lus, par geste : création — les comptes des lignes ; `PUT` — l'union des comptes des
lignes anciennes (`before_lines`, étape 6-bis) et nouvelles, en un appel ; suppression — les comptes des lignes de
l'écriture ; lettrage et réaffectation — les comptes de **toutes** les lignes des écritures concernées (et non des
seules lignes du groupe, qui sont toutes sur un même compte : le gel peut venir d'un autre compte de l'écriture), ces
lignes lues sous le verrou d'écriture que le geste tient déjà.

**AC-4 — Création** (`create_in_tx_inner`, par où passent toutes les créations : saisie, documents, règlements,
rapprochements, prestataires, réévaluation, ouverture, conversion, contre-passation) : une ligne sur un compte gelé
(l'un ou l'autre niveau) à la date de l'écriture → `AccountFrozen`, au rang de l'AC-5 bis. Les bornes des comptes des
lignes se lisent donc **après** le verrou de l'exercice (étape 1) et **avant** l'évaluation du verrou de période
(étape 1-bis), par la fonction de l'AC-3, distincte de `validate_lines_accounts_in_tx` (ordre des verrous inchangé :
exercice, puis comptes en partagé) ; un compte inconnu **ou d'une autre société** n'y a pas de borne, son refus reste
celui de l'étape 2 (un compte archivé de la société, gelé, rend en revanche `ACCOUNT_FROZEN` avant
`INACTIVE_OR_INVALID_ACCOUNTS` : conséquence assumée du rang, testée). Une contre-passation datée après la borne passe (sa date est
celle de la contre-passation) ; datée au plus la borne, elle est refusée comme toute création.

**AC-5 — Modification** (`update_in_tx`) : l'écriture **avant** (date ancienne, comptes anciens) et **après** (date
nouvelle, comptes nouveaux) sont évaluées ; le geste est classé par `classify_update` ; refus si l'un des deux états
est gelé à un niveau qui refuse ce geste. En particulier : gel complet avant → tout `PUT` effectif refusé ; gel des
montants → seul un `PUT` qui ne change que le journal, le libellé ou les projets passe ; déplacer une écriture
**dans** la période gelée d'un compte (nouvelle date ≤ borne) ou y **ajouter** une ligne sur un compte gelé →
refusé. Rang : celui de l'AC-5 bis, autour du verrou de période (étape 7), **avant** la marque de lettrage (étape 7-bis,
qui doit rester le dernier refus — C126) ; à chaque niveau, l'état « avant » se juge avant l'état « après » (comme
l'ancienne date avant la nouvelle à l'étape 7). Les bornes se lisent après l'étape 6-bis (`before_lines`) et avant
l'étape 7. Le court-circuit no-op (étape 8) ne change pas : un `PUT` identique sur une écriture gelée
complètement est **refusé** (lecture seule veut dire lecture seule, et le doc-comment de `update` le dit déjà des
gels : « un `PUT` identique sur une écriture gelée rend le refus ») ; sous gel des montants seul, il reste un no-op
(`classify_update` rend `ChangeAttributes`) — registre C-1b-2, testé.

**AC-5 bis — Rang du gel parmi les refus.** Dans les trois écrivains (création, modification, suppression), le gel
de compte se place **au rang du verrou de période** : le gel **complet** juste **avant** `PeriodLocked`, le gel **des
montants** juste **après** — classement de tva8-2 (« le plus strict l'emporte » : le gel complet refuse tout, attributs
compris, et se lève comme le verrou ; le verrou de période admet les attributs avec accusé ; le gel des montants les
admet sans accusé). Aucun autre refus ne change de rang ; les tests de précédence existants restent verts sans
modification de leurs assertions ; un test par écrivain fixe l'ordre complet : gel complet, **puis** verrou de
période, **puis** gel des montants (une écriture sous les trois rend `ACCOUNT_FROZEN` niveau `full` ; sous verrou et
gel des montants, `PERIOD_LOCKED`).

**AC-6 — Suppression** (`delete_in_tx`, par la route et par la dévalidation d'une facture) : écriture gelée (l'un ou
l'autre niveau) → `AccountFrozen`, au rang de l'AC-5 bis autour du verrou de période (étape 3-quater), avant la marque
de lettrage (étape 3-quinquies), **quel que soit `enforce_ownership`** (la garde vit dans `delete_in_tx`, non chez
l'appelant — même règle que le drapeau, doc de `delete_in_tx`). Toute suppression de pièce qui passe par
`delete_in_tx` en hérite. Appelants relevés à la rédaction (à recontrôler à l'étape 0) : `delete_by_id` (la route,
`true`), `invoices::unvalidate` (`invoices.rs`, `false`), `supplier_invoices::unvalidate_in_tx`
(`supplier_invoices.rs`, deux appels `false` : la contre-passation, puis l'achat).

**AC-7 — Lettrage** (`letterings::create_group_inner`, `dissolve_group_inner`) : en mode **manuel**, une ligne du
groupe dont l'écriture est gelée **complètement** → `AccountFrozen` (le gel des montants n'empêche pas le lettrage).
En mode **système** (synchronisation d'une pièce, contre-passation : `Mode::System`), **aucun refus par le gel** : ces
lettrages accompagnent un geste déjà jugé (la contre-passation, permise après la borne ; le règlement, daté de son
jour), et les refuser rendrait impossible de régler une facture dont la créance est gelée, ou de contre-passer une
écriture gelée — ce que la conception permet expressément. Choix au registre (C-1b-1), avec cet argument ; question
produit Q1.

**Rang, en mode manuel.** Création (`create_group_inner`) : rang **4 ter**, juste après la règle des périodes (rang 4
bis, `LetteringAllLinesInClosedPeriods`) et avant la pièce (rang 5) ; dissolution (`dissolve_group_inner`) : après le
refus 3 (règle des périodes), dernier refus avant `Allowed`. Pour la dissolution, le refus entre dans la fonction
d'ordre partagée `manual_dissolution_step` (un fait de plus, demandé après la période ; une variante de
`ManualDissolutionBlocker`), pour que la lecture détaillée (`find_group_detail`, `manualDissolutionBlockedBy`) et le
geste ne divergent pas — c'est la raison d'être de cette fonction (Story 15-1c-0, AC15) ; la valeur neuve de
`manualDissolutionBlockedBy` est additive (`docs/api-external.md`). La prédiction `manually_letterable` de la vue des
postes ouverts (`letterings/open_items.rs`) n'est **pas** étendue : angle mort écrit au Change Log, issue à ouvrir
(« À reporter » du registre). Rangs et nouvelle étape écrits aux doc-comments des deux fonctions ; un test de
précédence par geste.

**AC-8 — Réaffectation analytique** (`project_reassignment::reassign_invoice`, Story 36-16a — seul geste de ce patron
présent au code à la rédaction ; les Stories 36-16b et 36-16c n'y sont pas) : une écriture de l'ensemble qui
changerait (`entries_that_change`) gelée **complètement** → `AccountFrozen`, avant tout `UPDATE`. Rang : après le
calcul de l'exposition (étape 6, exercices verrouillés) et **avant** son refus (`refuse_if_exposed`, étape 7) — un
refus que l'accusé ne lève pas parle avant celui qu'il lève, et c'est le classement de tva8-2 (`Refused` l'emporte sur
`NeedsAcknowledgement`), qui ne devra donc pas déplacer ce rang ; écrit dans la liste « Ordre des verrous et des
refus » du doc-comment du module. La garde est une fonction **générique** du module (sur `changing`), pour que les
gestes futurs du patron en héritent. Le gel des montants ne l'empêche pas.

**AC-9 — Lots.** Tout site de production de `kesh-api/src` **et de `kesh-db/src`** qui porte un bras dédié à
`DbError::PeriodLocked` pour le convertir en refus **par proposition** (`failed[]` en `200`, § *Pattern batch* de
`CLAUDE.md`) ou en refus de domaine (p. ex. `grouped_settlements.rs`, qui convertit `DbError::PeriodLocked` en
`GroupRefusal::PeriodLocked`, traduit ensuite par `reconciliation_group.rs` avec son rang numéroté) reçoit un bras
`AccountFrozen` symétrique, code `ACCOUNT_FROZEN`, mêmes `details` qu'en AC-2 (variante de domaine neuve s'il le faut,
rang ajouté à la table des rangs et à ses tests). Inventaire par
`grep -rn "PeriodLocked" crates/kesh-api/src crates/kesh-db/src` (sans le préfixe `DbError::`, pour voir aussi les
conversions de domaine), hors tests, chaque site cité au Change Log avec son traitement — y compris ceux qui ne sont
pas des lots (réponse d'erreur, prédictions de l'AC-9 bis) et sont classés comme tels. Aucun `AccountFrozen` d'une
proposition n'escalade en erreur HTTP de la requête.

**AC-9 bis — Prédictions de lecture.** Plusieurs lectures **annoncent** un refus que le geste rendra (`*Blocker` de
`kesh-db/src/errors.rs` portant une variante `PeriodLocked` : `ModificationBlocker`, `SettlementCancelBlocker` ;
`blockers[]` de l'aperçu de réévaluation, `fx_revaluation.rs` ; `manualDissolutionBlockedBy`, AC-7). Inventaire clos
par le même grep ; pour chacune : `modification_blocker` → **tva8-2** (AC-6 de sa fiche), rien ici ;
`manual_dissolution_step` → étendue ici (AC-7) ; les autres → **angle mort écrit** au Change Log (« la lecture
n'annonce pas `ACCOUNT_FROZEN`, le geste le rend au clic »), une issue à ouvrir par prédiction (« À reporter » du
registre). Le geste reste la seule autorité : aucune prédiction n'autorise.

### Inventaire clos des écrivains

**AC-10 — Test `crates/kesh-api/tests/journal_frozen_inventory.rs`**, sur le patron de
`bank_account_closed_inventory.rs` (module partagé `kesh-db/tests/lexique/mod.rs`) : il lit les sources de production
de `crates/kesh-db/src/` et `crates/kesh-api/src/` hors blocs `#[cfg(test)]` et hors commentaires, extrait tout
littéral qui porte `INSERT [IGNORE] INTO`, `REPLACE INTO`, `UPDATE` ou `DELETE FROM` visant `journal_entries` ou
`journal_entry_lines`, le rattache à sa fonction englobante, et exige que chaque couple `(fichier, fonction)` figure au
registre avec un statut **et une raison non vide** — diff dans les deux sens (site neuf non classé : rouge, en le
nommant ; entrée sans site : rouge). Le nom de table se reconnaît au mot entier (`journal_entry_number_sequences`,
qui commence comme `journal_entr…`, n'est pas visé). Statuts : `Gardee(<fonction de garde et AC>)`,
`GardeeParAppelants(<appelants>)`, `Exception(<raison>)`. Sites relevés à la rédaction (à confirmer au code) :
`journal_entries.rs` — `insert_lines` (gardée par ses deux seuls appelants, `create_in_tx_inner` et
`update_in_tx`), `create_in_tx_inner`, `update_in_tx`, `delete_in_tx`, `delete_all_by_company` (exception : démontage
des tests, sans appelant de production) ; `letterings.rs` — `create_group_inner`, `dissolve_group_inner` ;
`project_reassignment.rs` — `reassign_lines_in_tx` (ses deux `UPDATE`, lignes et `version`, gardés par l'AC-8).

**Inventaires par appelant** (sur le patron du second inventaire de `bank_account_closed_inventory.rs`), diff dans
les deux sens, chaque appel hors tests avec sa raison : (a) les appelants de `insert_lines` ; (b) les sites qui
construisent `letterings::Mode::System` — le lettrage système **n'est pas** jugé par le gel (AC-7), c'est donc un
drapeau de contournement, et un futur appelant l'obtiendrait sans que rien ne rougisse ; relevés à la rédaction :
`sync_document_in_tx` et `dissolve_document_in_tx` (`letterings.rs`), `supplier_invoices.rs` (repassage en
brouillon), `reverse_in_tx_inner` (`journal_entries.rs`), chacun avec le geste déjà jugé qu'il accompagne.

Le doc-comment du test écrit ses **angles morts**, comme son patron : nom de table non littéral (la restauration
d'installation, `backup.rs` ; la remise à zéro de la démo, `kesh-seed`, de plus hors des deux crates) ; SQL hors des
deux crates lues, dont le **rejeu post-restauration** (`post_restore.rs` charge par `include_str!` des migrations de
backfill, dont celles du lettrage `20261010000001` et `20261010000002`, qui écrivent `journal_entry_lines.lettering_key`
— lettrage de pièce, du même ordre que le lettrage système de l'AC-7) ; requête assemblée de plusieurs littéraux ;
appel par chemin importé.

### Tests

**AC-11 — Tests de dépôt** (fichier neuf `crates/kesh-db/tests/account_freezes_refusals.rs`) : pour chaque geste des
AC-4 à AC-8, un test **refusé** (complet et montants, selon la table de l'AC-1) qui vérifie que **rien n'est écrit**
(lignes, en-tête, version, audit) et un test **permis** à la même borne (date du lendemain, autre compte, gel des
montants pour un attribut) ; la contre-passation datée après la borne d'une écriture gelée complètement, **et son
lettrage système** ; le règlement d'une facture dont la ligne de créance est gelée complètement (lettrage système
permis) ; la sérialisation : une pose de gel concurrente d'une création sur le même compte (deux connexions) — l'une
attend l'autre, et le résultat est cohérent (création refusée si la pose a commité avant, ou pose après une création
commitée). 

**AC-12 — Tests de l'API** : le `409 ACCOUNT_FROZEN` et ses `details` traversent la frontière HTTP pour
`POST /journal-entries`, `PUT`, `DELETE`, `POST /letterings`, `DELETE /letterings/{key}`, la réaffectation d'une
facture (`POST /invoices/{id}/reassign-project`), par session et par clé d'API `read-write` (le gel vaut pour tout
acteur, Administrateur compris : seule la levée lui est réservée) ; un lot de rapprochement
(`POST /reconciliation/accept`) rend `ACCOUNT_FROZEN` dans `failed[]` en `200`, et un règlement groupé le rend par son
refus de groupe (AC-9).

**AC-13 — Frontend.** Inventaire des sites de production qui traitent `PERIOD_LOCKED` par son code :
`grep -rln "PERIOD_LOCKED" frontend/src` hors `*.test.ts` (quatorze fichiers relevés à la rédaction, dont
`journal-entries/form-helpers.ts`, `JournalEntryForm.svelte`, `blocker-messages.ts` (prédiction : tva8-2),
`reconciliation/failed-proposal-label.ts`, `reconciliation/reconciliation-cancel.ts`,
`shared/utils/settlement-cancel-blocked.ts`, `supplier-invoices/invoice-cancel.ts`,
`supplier-invoices/supplier-invoice-unvalidate.ts` et trois pages `[id]/+page.svelte`) ; chacun reçoit
`ACCOUNT_FROZEN` (compte et borne en forme suisse) **ou** est cité au Change Log comme retombant sur le message du
serveur, déjà traduit, ou comme relevant de tva8-2. Les tables de libellés des refus par proposition
(`failed-proposal-label.ts` ; `provider/provider-labels.ts`, dont `provider-labels.test.ts` tient la liste des codes
que `failed[]` peut porter) reçoivent le code, et leurs **décomptes de codes** écrits et testés se recomptent depuis
la source.
Textes dans les quatre catalogues, `npm run lint-i18n-ownership` vert, `sitesTotal` de `i18n-keys.test.ts` recompté.
Tests Vitest des sites modifiés. Un test E2E partiel : modifier une écriture d'un compte gelé dans la fiche d'écriture
→ le message s'affiche ; **capture** du message (état d'écran touché), thème clair, sous
`kesh-gate-logs/epic-tva/tva-8/captures/`.

### Documentation

**AC-14** — `docs/manual/fr/user-manual.tex`, sous-section « Geler un compte » (tva8-1a) : ce qui est refusé, à
quel niveau, la contre-passation permise, le lettrage et le règlement permis ; la phrase de tva8-1a qui annonçait le
refus à venir est retirée. `docs/api-external.md` : `409 ACCOUNT_FROZEN` à la table des codes (§ 10), ses `details`,
les routes concernées, le refus par proposition des lots et le refus de groupe du règlement groupé, la valeur neuve de
`manualDissolutionBlockedBy` (AC-7) ; les prédictions qui ne l'annoncent pas (AC-9 bis) ; ⚠️ changement de contrat (un
geste qui réussissait est refusé, sur un compte gelé seulement). PDF non commité.

## Tasks / Subtasks

- [ ] T0 — Relire les points renvoyés « à l'étape 0 » ; citer les lignes lues.
- [ ] T1 — Tests rouges : unitaires (AC-1), dépôt (AC-11), API (AC-12), inventaire (AC-10), Vitest (AC-13).
- [ ] T2 — Module pur (AC-1), erreur (AC-2), lecture des bornes (AC-3).
- [ ] T3 — Gardes : création, modification, suppression, lettrage, réaffectation (AC-4 à AC-8).
- [ ] T4 — Lots (AC-9), prédictions (AC-9 bis), inventaires (AC-10), frontend (AC-13).
- [ ] T5 — Manuel, `api-external.md` (AC-14).
- [ ] T6 — Gates au dernier commit de code : nextest complète, gate frontend, E2E partiel.

## Dev Notes

- Le rang des refus est documenté avec soin dans `journal_entries.rs` (« ne pas réordonner ») : insérer le gel aux
  rangs prescrits, sans déplacer les refus existants ; les tests de précédence existants restent verts **sans**
  modification de leurs assertions.
- La lecture `LOCK IN SHARE MODE` des comptes anciens d'un `PUT` ou d'une suppression se fait **après** le verrou de
  l'écriture (premier acte de la transaction, à ne pas devancer : voir la doc de `update`).
- Verrous neufs : le lettrage et la réaffectation prennent désormais des comptes en partagé **après** leurs
  exercices, comme le `PUT` (cycle hérité exercice ↔ compte avec le règlement client et le complément 25-7, qui
  tiennent un compte `FOR UPDATE` puis l'exercice). Vérifier que leurs routes sont rejouées (`retry_on_deadlock`,
  routes `Rejouee`) et l'écrire à « Ordre des verrous » des doc-comments touchés. La pose et la levée (tva8-1a) ne
  prennent que le compte : aucun cycle avec elles.
- Ne pas confondre avec `DbError::AccountsNotPostable`, `InactiveOrInvalidAccounts` ni la garde du compte miroir
  (Story 47-1), qui refusent un compte, non une date.
- L'epic TVA-1 (1.4) touche aussi `journal_entries.rs` (colonnes de TVA sur la ligne) : conflit attendu à
  l'intégration ; la comparaison de `classify_update` devra alors inclure les attributs de TVA **comme attributs**
  (ils ne changent pas le geste en `ChangeAmounts`) — note pour l'intégration, au registre.

## Notes de version

- **Ajouté** — Un compte gelé refuse, jusqu'à sa borne, la création, la modification et la suppression des écritures
  qui le touchent (gel complet : aussi le lettrage manuel et la réaffectation analytique) ; la contre-passation datée
  après la borne, et le lettrage qu'elle ou un règlement entraîne, restent permis.
- ⚠️ **Contrat de l'API** : `409 ACCOUNT_FROZEN` (`details.accountId`, `accountNumber`, `level`, `frozenThrough`,
  `attempted`) sur un geste qui réussissait, pour un compte gelé seulement ; dans `failed[]` pour les lots.

## Change Log

- 2026-12-03 — Fiche écrite (orchestrateur).
- 2026-12-03 — **Validation P1 (modèle A)**, revue adversariale complète (conception, code, `CLAUDE.md`, fiches
  sœurs). Décompte avant remédiation : **0 CRITICAL, 1 HIGH, 8 MEDIUM, 13 LOW**. Remédié dans la fiche : H1 lecture
  des bornes scopée par société (AC-3, AC-4) ; M1 contradiction AC-3/AC-4 sur le lieu de la lecture à la création
  (fonction unique dédiée, `validate_lines_accounts_in_tx` non étendue) ; M2 lettrage et réaffectation : comptes de
  toutes les lignes des écritures (AC-3) ; M3 rang du lettrage manuel et prédiction de la dissolution par
  `manual_dissolution_step` (AC-7) ; M4 rang de la réaffectation avant `refuse_if_exposed`, aligné sur tva8-2 (AC-8) ;
  M5 inventaire des lots étendu à `kesh-db` (`grouped_settlements.rs`) et aux conversions de domaine (AC-9) ; M6
  prédictions de lecture inventoriées (AC-9 bis) ; M7 inventaires par appelant (`insert_lines`, `Mode::System`) et
  sites relevés (AC-10) ; M8 frontend : quatorze sites et tables de codes comptées, au lieu d'un site unique (AC-13).
  LOW, tous remédiés : ordre du test de l'AC-5 bis ; `C-1b-k` → `C-1b-1` ; 36-16b et 36-16c absentes du code ;
  `attempted` au `PUT` ; ordre des numéros de compte ; capture exigée ; `DELETE /letterings/{key}` et clé d'API à
  l'AC-12 ; mot entier au détecteur (`journal_entry_number_sequences`) ; rejeu post-restauration nommé ; DRY
  `classify_update` / `is_no_op_change` ; appelants de `delete_in_tx` cités ; i18n (`sitesTotal`, propriété des
  clés) ; verrous neufs (Dev Notes). Changements proposés au registre : rapport de passe, section « À reporter ».

## Dev Agent Record

*(à remplir par le développement)*
