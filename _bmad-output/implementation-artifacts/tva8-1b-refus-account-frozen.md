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
  (déterministe) — `FrozenBy { account_id, account_number, level, through }` ;
- `EntryGesture::{Create, ChangeAmounts, ChangeAttributes, Delete}` et `fn refuses(FreezeLevel, EntryGesture) ->
  bool` : `Full` refuse les quatre ; `Amounts` refuse `Create`, `ChangeAmounts`, `Delete`, et admet
  `ChangeAttributes` ;
- `fn classify_update(avant, après) -> EntryGesture` : `ChangeAttributes` si la date, le nombre de lignes et, ligne à
  ligne dans l'ordre, le compte, le débit, le crédit et la partie en devise (montant, cours, provenance) sont
  identiques ; sinon `ChangeAmounts` ;
- tests unitaires de la table complète (deux niveaux × quatre gestes × date avant, à, après la borne ; deux comptes
  gelés à des niveaux différents ; classification de chaque champ qui change).

Ce module est **le seul** endroit où se décide qu'un gel de compte refuse un geste ; tva8-2 l'étend en fonction
unique de tous les gels (ne pas dupliquer sa logique dans les dépôts).

### Refus

**AC-2 — Erreur.** `DbError::AccountFrozen { account_id, account_number, level, frozen_through, attempted }`
(`crates/kesh-db/src/errors.rs`) → `409 ACCOUNT_FROZEN` (`crates/kesh-api/src/errors.rs`), `details` = `{
"accountId", "accountNumber", "level": "full" | "amounts", "frozenThrough": "AAAA-MM-JJ", "attempted":
"AAAA-MM-JJ" }`, message traduit dans les quatre locales (« Le compte 1020 est gelé jusqu'au 31.12.2026 … »). Aucun
texte français dans l'erreur Rust (code + détails seulement).

**AC-3 — Lecture des bornes, sous verrou partagé.** Les bornes se lisent sur les comptes des lignes **avec `LOCK IN
SHARE MODE`**, dans la transaction du geste : la pose et la levée (tva8-1a) prennent le compte `FOR UPDATE`, si bien
qu'un gel et une écriture sur le même compte se sérialisent — pas de fenêtre, à la différence du verrou de période. À
la création et pour les lignes **nouvelles** d'un `PUT`, la lecture se fait dans `validate_lines_accounts_in_tx`
(déjà `LOCK IN SHARE MODE`, `journal_entries.rs`), étendue aux deux colonnes ; pour les lignes **anciennes** d'un
`PUT` et d'une suppression, et pour les gestes de lettrage et de réaffectation, une lecture partagée des comptes de
ces lignes. Une seule fonction de dépôt lit les bornes de comptes donnés (DRY).

**AC-4 — Création** (`create_in_tx_inner`, par où passent toutes les créations : saisie, documents, règlements,
rapprochements, prestataires, réévaluation, ouverture, conversion, contre-passation) : une ligne sur un compte gelé
(l'un ou l'autre niveau) à la date de l'écriture → `AccountFrozen`, au rang de l'AC-5 bis. Les bornes des comptes des
lignes se lisent donc **après** le verrou de l'exercice (étape 1) et **avant** l'évaluation du verrou de période
(étape 1-bis), par une lecture partagée distincte de celle de `validate_lines_accounts_in_tx` (ordre des verrous
inchangé : exercice, puis comptes) ; un compte inconnu n'y a simplement pas de borne, son refus reste celui de
l'étape 2. Une contre-passation datée après la borne passe (sa date est
celle de la contre-passation) ; datée au plus la borne, elle est refusée comme toute création.

**AC-5 — Modification** (`update_in_tx`) : l'écriture **avant** (date ancienne, comptes anciens) et **après** (date
nouvelle, comptes nouveaux) sont évaluées ; le geste est classé par `classify_update` ; refus si l'un des deux états
est gelé à un niveau qui refuse ce geste. En particulier : gel complet avant → tout `PUT` effectif refusé ; gel des
montants → seul un `PUT` qui ne change que le journal, le libellé ou les projets passe ; déplacer une écriture
**dans** la période gelée d'un compte (nouvelle date ≤ borne) ou y **ajouter** une ligne sur un compte gelé →
refusé. Rang : celui de l'AC-5 bis, autour du verrou de période (étape 7), **avant** la marque de lettrage (étape 7-bis,
qui doit rester le dernier refus — C126). Le court-circuit no-op (étape 8) ne change pas : un `PUT` identique sur une écriture gelée
reste-t-il un no-op `200` ou un refus ? → **refus** si le gel complet s'applique (lecture seule veut dire lecture
seule), no-op sinon ; décision écrite au registre et testée.

**AC-5 bis — Rang du gel parmi les refus.** Dans les trois écrivains (création, modification, suppression), le gel
de compte se place **au rang du verrou de période** : le gel **complet** juste **avant** `PeriodLocked`, le gel **des
montants** juste **après** — classement de tva8-2 (« le plus strict l'emporte » : le gel complet refuse tout, attributs
compris, et se lève comme le verrou ; le verrou de période admet les attributs avec accusé ; le gel des montants les
admet sans accusé). Aucun autre refus ne change de rang ; les tests de précédence existants restent verts sans
modification de leurs assertions ; un test par écrivain fixe l'ordre complet, verrou, gel complet, gel des montants.

**AC-6 — Suppression** (`delete_in_tx`, par la route et par la dévalidation d'une facture) : écriture gelée (l'un ou
l'autre niveau) → `AccountFrozen`, au rang de l'AC-5 bis autour du verrou de période (étape 3-quater), avant la marque
de lettrage (étape 3-quinquies). Toute suppression de pièce qui passe par `delete_in_tx` en hérite (dévalidation d'une facture client,
repassage en brouillon d'une facture fournisseur — liste des appelants relevée au code et citée).

**AC-7 — Lettrage** (`letterings::create_group_inner`, `dissolve_group_inner`) : en mode **manuel**, une ligne du
groupe dont l'écriture est gelée **complètement** → `AccountFrozen` (le gel des montants n'empêche pas le lettrage).
En mode **système** (synchronisation d'une pièce, contre-passation : `Mode::System`), **aucun refus par le gel** : ces
lettrages accompagnent un geste déjà jugé (la contre-passation, permise après la borne ; le règlement, daté de son
jour), et les refuser rendrait impossible de régler une facture dont la créance est gelée, ou de contre-passer une
écriture gelée — ce que la conception permet expressément. Choix au registre (C-1b-k), avec cet argument.

**AC-8 — Réaffectation analytique** (`project_reassignment`, gestes des Stories 36-16a à 36-16c) : une écriture de
l'ensemble qui changerait (`entries_that_change`) gelée **complètement** → `AccountFrozen`, avant tout `UPDATE`, rang
écrit au module (après l'exposition aux périodes closes : l'accusé ne lève pas un gel de compte). Le gel des montants
ne l'empêche pas.

**AC-9 — Lots.** Tout site de `kesh-api/src` qui porte un bras dédié à `DbError::PeriodLocked` pour le convertir en
refus **par proposition** (`failed[]` en `200`, § *Pattern batch* de `CLAUDE.md`) ou en refus de groupe reçoit un bras
`DbError::AccountFrozen` symétrique, code `ACCOUNT_FROZEN`, mêmes `details` qu'en AC-2 : inventaire par
`grep -rn "DbError::PeriodLocked" crates/kesh-api/src`, chaque site cité au Change Log avec son traitement. Aucun
`AccountFrozen` d'une proposition n'escalade en erreur HTTP de la requête.

### Inventaire clos des écrivains

**AC-10 — Test `crates/kesh-api/tests/journal_frozen_inventory.rs`**, sur le patron de
`bank_account_closed_inventory.rs` (module partagé `kesh-db/tests/lexique/mod.rs`) : il lit les sources de production
de `crates/kesh-db/src/` et `crates/kesh-api/src/` hors blocs `#[cfg(test)]` et hors commentaires, extrait tout
littéral qui porte `INSERT [IGNORE] INTO`, `REPLACE INTO`, `UPDATE` ou `DELETE FROM` visant `journal_entries` ou
`journal_entry_lines`, le rattache à sa fonction englobante, et exige que chaque couple `(fichier, fonction)` figure au
registre avec un statut **et une raison non vide** — diff dans les deux sens (site neuf non classé : rouge, en le
nommant ; entrée sans site : rouge). Statuts : `Gardee(<fonction de garde et AC>)`, `Exception(<raison>)`. Les
exceptions attendues, à confirmer au code : `delete_all_by_company` (démontage des tests, sans appelant de
production) ; la remise à zéro de la démo (`kesh-seed`, hors des deux crates lues : angle mort écrit) ; la
restauration d'installation (`backup.rs`, tables nommées dynamiquement : angle mort écrit) ; le `UPDATE
journal_entries SET version` de la réaffectation (gardé avec elle). Le doc-comment du test écrit ses **angles morts**
(nom de table non littéral, SQL hors des deux crates, requête assemblée de plusieurs littéraux), comme son patron.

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
`POST /journal-entries`, `PUT`, `DELETE`, `POST /letterings`, la réaffectation d'une facture ; un lot de rapprochement
(`POST /reconciliation/accept`) rend `ACCOUNT_FROZEN` dans `failed[]` en `200`.

**AC-13 — Frontend** : le code `ACCOUNT_FROZEN` est traduit là où les erreurs d'API le sont (site relevé au code, à
côté de `PERIOD_LOCKED`), avec le compte et la borne en forme suisse ; test Vitest. Un test E2E partiel : modifier une
écriture d'un compte gelé dans la fiche d'écriture → le message s'affiche (aucune capture exigée si aucun contrôle
neuf n'est visible ; une capture du message tout de même, thème clair, sous
`kesh-gate-logs/epic-tva/tva-8/captures/`).

### Documentation

**AC-14** — `docs/manual/fr/user-manual.tex`, sous-section « Geler un compte » (tva8-1a) : ce qui est refusé, à
quel niveau, la contre-passation permise, le lettrage et le règlement permis ; la phrase de tva8-1a qui annonçait le
refus à venir est retirée. `docs/api-external.md` : `409 ACCOUNT_FROZEN` à la table des codes (§ 10), ses `details`,
les routes concernées, le refus par proposition des lots ; ⚠️ changement de contrat (un geste qui réussissait est
refusé, sur un compte gelé seulement). PDF non commité.

## Tasks / Subtasks

- [ ] T0 — Relire les points renvoyés « à l'étape 0 » ; citer les lignes lues.
- [ ] T1 — Tests rouges : unitaires (AC-1), dépôt (AC-11), API (AC-12), inventaire (AC-10), Vitest (AC-13).
- [ ] T2 — Module pur (AC-1), erreur (AC-2), lecture des bornes (AC-3).
- [ ] T3 — Gardes : création, modification, suppression, lettrage, réaffectation (AC-4 à AC-8).
- [ ] T4 — Lots (AC-9), inventaire (AC-10), frontend (AC-13).
- [ ] T5 — Manuel, `api-external.md` (AC-14).
- [ ] T6 — Gates au dernier commit de code : nextest complète, gate frontend, E2E partiel.

## Dev Notes

- Le rang des refus est documenté avec soin dans `journal_entries.rs` (« ne pas réordonner ») : insérer le gel aux
  rangs prescrits, sans déplacer les refus existants ; les tests de précédence existants restent verts **sans**
  modification de leurs assertions.
- La lecture `LOCK IN SHARE MODE` des comptes anciens d'un `PUT` ou d'une suppression se fait **après** le verrou de
  l'écriture (premier acte de la transaction, à ne pas devancer : voir la doc de `update`).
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

## Dev Agent Record

*(à remplir par le développement)*
