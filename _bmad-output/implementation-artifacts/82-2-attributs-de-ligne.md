# Story 82-2 : Le geste « attributs de ligne » — modifier code TVA, rôle, groupe, base, libellé et projet sans remplacer les lignes

Status: drafted

<!-- Fiche écrite le 2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur
     `epic/82-saisie-recodage` à `4b904e8f6`. Statut `drafted` jusqu'à la clôture de la boucle de validation ;
     `ready-for-dev` ensuite. Les lignes citées valent à `4b904e8f6` pour la branche de l'epic, à `816e77980` pour
     `epic/tva-8-gels` et à `d8b50bd2a` pour `story/tva1-4a-ligne-codee-schema` ; elles se relisent à T0. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 1.3, § 7.2, § 7.3, § 8, § 9.2 (ligne
TVA-2), § 11 (risques 5 et 8), § 12 (ligne TVA-2.2). **Branche** : `story/82-2-attributs-de-ligne`, partie de
`epic/82-saisie-recodage`. **Issues** : aucune (`refs` seulement si une issue naît en cours de route ; aucun mot-clé de
fermeture). **Migration** : **aucune** — une migration exigée par cette story serait un défaut de la fiche.
**Type** : ajout au contrat de l'API (route neuve), release `c`.

**Modules touchés (règle de splitting préventif, crates Rust et paquets npm) : quatre** — `kesh-db` (dépôt du geste,
faits de gel sous verrou, variantes d'erreur), `kesh-api` (route, réponse, traduction des refus, registres, documentation
de l'API), `kesh-i18n` (messages serveur, libellé d'audit), `frontend` (dialogue de la fiche d'écriture). `kesh-core`
n'est **pas modifié** : la story **appelle** `freezes::edit_permission` (Epic 88) et `vat_lines::controler_lignes`
(81-4b) sans les toucher. Sous la borne de cinq : **pas de découpage**. Échappatoire écrite d'avance (précédent 88-2) :
si l'ampleur du code l'impose au développement, l'écran (AC-11) se détache en une story sœur `82-2b` **sans changer
l'API** ; 82-3 et 82-4 ne dépendent que du serveur.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`** (directement, ou par la fusion de leur branche d'epic). T0 relit au code ce que la fiche en
attend ; tout écart s'écrit au Change Log avant la première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **81-4a** (ligne codée, schéma et transport) | tout | colonnes `journal_entry_lines.vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` et leurs contraintes (`chk_jel_vat_all_or_none`, `chk_jel_vat_group`, `chk_jel_vat_base_amount`, AC-1 de sa fiche) ; `kesh_core::accounting::vat_lines::{VatLineRole, LineVat}` (AC-3) ; `JournalEntryLine::vat()` et les quatre champs de l'entité ; `LINE_COLUMNS` qui les lit ; `line_snapshot_json` qui écrit `vat` seulement si la ligne en porte (AC-3) ; forme de requête `VatLineRequest { codeId, role, group, baseAmount? }` et ses **contrôles de forme** (AC-5 : rôle hors des quatre valeurs, groupe 1-999, `baseAmount` > 0 à quatre décimales et seulement sur `tax`, rôles différés refusés `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`) ; réponse `vat` omise sans TVA ; traduction de la 1452 de `fk_jel_vat_code` (AC-7) | code **en revue** sur `story/tva1-4a-ligne-codee-schema` (fiche `review`) ; **non fusionnée** dans `epic/tva-1-codes` |
| **81-4b** (proposition, contrôles, scission) | tout | `vat_lines::controler_lignes(lignes, statut, codes, codes_avant, taux)` (AC-2 de sa fiche, **pure**, qui ne connaît pas la contre-passation : l'exclusion de C-4-10 est au **site d'appel**) ; `LigneACoder`, `CodeLu`, `RefusTva`, `AvertissementTva` ; refus `DbError::VatLineRefused(RefusTva)` et sa table `vat_line_db_refusal` (AC-4) ; champ `warnings` de la réponse et `JournalEntryWithLines.vat_warnings`, clé `vatWarnings` à la racine de l'audit (AC-5) ; l'exception du rang 2 (`codes_avant`, C-4-15). ⚠️ **Ce que sa fiche ne promet PAS** *(validation P1)* : une fonction de dépôt réemployable. Elle place le contrôle **en ligne** dans `create_in_tx_inner` (hors contre-passation, `reverses_entry_id.is_none()`) et `update_in_tx` (après `validate_lines_accounts_in_tx` étendue, qui lit `role` et `account_type` des comptes de lignes **à enregistrer**), sa « condition d'entrée » exclut les contre-passations, et ses AC ne nomment aucune fonction que le geste puisse appeler sur des lignes **déjà en base**. La story **extrait** donc ce branchement en une fonction de dépôt unique (T2, C-82-2-15) | fiche **`drafted`** (validation en cours), non développée |
| **81-3** (réglages par année) | tout | `vat_settings::status_at_on` (lecture du statut à la date dans la transaction), lu par 81-4b | **fusionnée** dans la branche de l'epic (`b293a4a8c`) |
| **88-1a**, **88-1b** (gel de compte) | tout | bornes `accounts.frozen_full_through`, `frozen_amounts_through` ; `accounts::freeze_bounds_in_tx(conn, company_id, ids, Lecture)` (`crates/kesh-db/src/repositories/accounts.rs:4429`), `freeze_refusal(by, attempted)` (`:4475`, seul constructeur de `DbError::AccountFrozen`) ; `LockedLine.account_id` dans `project_reassignment.rs` ; l'inventaire clos des écrivains `crates/kesh-api/tests/journal_frozen_inventory.rs` (`REGISTRE`, inventaires par appelant (a) à (c)) | **done** sur `epic/tva-8-gels` (`816e77980`) ; **ni dans `main`, ni dans la branche de l'epic** |
| **88-2** (le plus strict l'emporte) | tout | `kesh_core::accounting::freezes` : `Gesture::{Amounts, VatAttributes, OtherAttributes}` (`freezes.rs:157`), `Gel` et `Gel::rank` (`:174`, `:214`), `verdict_of` (`:341`), `EditPermission` et `edit_permission` (`:372`, `:406` ; AC-5 de sa fiche : « le geste attributs de ligne (TVA-2.2) l'appellera sur `VatAttributes` et `OtherAttributes` »), `GelFacts`, `EtatEcriture`, `gels_from_facts` (`:461`, `:479`, `:488`) ; `refuse_if_frozen` dans `project_reassignment.rs` (`:235`) ; projection `editPermission` du `GET /journal-entries/{id}` (AC-6 de sa fiche), lue par l'écran (AC-11) | **done** sur `epic/tva-8-gels` ; mêmes réserves que 88-1b |
| **81-5a** (formulaire et fiche de l'écriture codée) | AC-11 seulement | module à runes `frontend/src/lib/features/journal-entries/vat-entry.svelte.ts` et les cellules TVA de ligne du formulaire (AC de sa fiche), client `proposeVatCode` ; colonne TVA de la fiche (`[id]/+page.svelte`, AC-10 de sa fiche) | fiche **`drafted`** |
| **81-1b** (écran des codes) | AC-11 seulement | feature `frontend/src/lib/features/vat-codes/` (types, client de `GET /vat-codes`) pour la liste des codes du dialogue | fiche **`drafted`** |

**Si l'Epic 88 n'est pas fusionné au démarrage** : on **attend** (choix du kickoff C-82-0-1, question Q-82-0-2 au
registre) — la story ne réécrit aucun contrôle des verrous de période ni des exercices clos, et ne pose aucune « table
provisoire » à rebrancher. Si seul 81-5a (ou 81-1b) manque, le serveur (AC-1 à AC-10) peut se développer et l'écran
attend (ou se détache en `82-2b`, décision de l'orchestrateur).

**Ce que 82-3 et 82-4 attendent de cette story** : la **fonction de dépôt** `line_attributes::apply_in_tx` (AC-9), qui
juge et applique un **lot** d'écritures dans une transaction ouverte par l'appelant ; la route `PATCH` de cette story
n'en passe qu'une.

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA** (et d'intégrateur qui passe par l'API),
je veux **corriger le code TVA, le rôle, le groupe ou la base déclarée d'une ligne, le libellé d'une écriture ou le projet
d'une ligne sans réécrire l'écriture** — y compris sur une écriture dont les montants sont gelés, ou, pour un
Administrateur qui le confirme, d'une période verrouillée —,
afin de **recoder les écritures existantes** (socle du recodage, 82-3 et 82-4) et de corriger un attribut **sans
toucher aux montants** que gèlent le verrou de période, l'exercice clos ou le gel de compte (conception § 7.1 à 7.3).

## Contexte

- **Le `PUT` remplace toutes les lignes** (`DELETE FROM journal_entry_lines WHERE entry_id = ?`,
  `crates/kesh-db/src/repositories/journal_entries.rs:2224`, puis `insert_lines`) : leurs identifiants changent, et tout
  ce qui tiendrait une ligne par son `id` se perdrait. Le geste de cette story **met à jour les lignes en place**
  (`UPDATE … WHERE id = ?`), identifiants, ordre, montants, comptes, lettrage et partie en devise intacts.
- **Le `PUT` n'a aucun canal d'accusé** (88-2, AC-1 bis) : sur une écriture d'une période verrouillée ou d'un exercice
  clos, il refuse même un changement d'attribut. Le geste est le seul chemin qui offre l'accusé de la table des gels
  (conception § 7.2 : verrou de période → attributs « avec accusé de l'Administrateur » ; exercice clos → attributs TVA
  refusés, autres attributs « avec accusé (comme 36-16a) »).
- **Le patron** est la réaffectation analytique d'une facture (Story 36-16a,
  `crates/kesh-db/src/repositories/project_reassignment.rs`) : sentinelle de société (`lock_company_sentinel_in_tx`,
  `:93`), écritures puis lignes `FOR UPDATE` par `id` croissant (`lock_entries_and_lines_in_tx`, `:149`), exercices
  `FOR UPDATE` par `start_date` puis exercice postérieur clos (`period_exposure_in_tx`, `:238`), refus de l'exposition
  (`refuse_if_exposed`, `:336` : `403` hors Administrateur en session, `409` sans accusé), `UPDATE`, audit, `COMMIT` —
  « aucun `UPDATE` ne précède » le dernier pas ; route rejouée sur interblocage
  (`crates/kesh-api/src/routes/invoices.rs:1509-1534`).
- **La décision des gels est unique** : `freezes::edit_permission` (Epic 88) ; cette story n'écrit aucune table de
  gels. **Les contrôles de TVA sont uniques** : ceux de 81-4b, appliqués à l'écriture **après** modification, et
  seulement quand le geste **change** un attribut de TVA (C-82-2-14).
- **Le geste n'infère jamais un code** (« un appariement propose, il ne crée jamais ») : il pose ce que le client
  envoie, sans défaut du compte ni équivalent de méthode ; la proposition d'un code est l'affaire de 81-4b (route de
  proposition) et du recodage (82-3).

## Acceptance Criteria

**AC-1 — Route.** `PATCH /api/v1/journal-entries/{id}/line-attributes`, montée sous les routes du Comptable
(`crates/kesh-api/src/lib.rs`, à côté de `/api/v1/journal-entries/{id}/reverse`, `:723`) : Administrateur et Comptable
en session, clés d'API `read-write` ; Consultation et clé `read-only` → `403` (patron des routes d'écriture). Corps :

```json
{
  "version": 3,
  "description": "Achat de matériel",
  "lines": [
    { "lineId": 812, "vat": { "codeId": 14, "role": "base", "group": 1 } },
    { "lineId": 813, "vat": { "codeId": 14, "role": "tax", "group": 1 }, "projectId": null }
  ],
  "acknowledgeClosedPeriods": false
}
```

- `version` (entier) **exigé** : la `version` de l'écriture ; périmée → `409 OPTIMISTIC_LOCK_CONFLICT`.
- `description` : **absent = inchangé** ; une chaîne = le **libellé de l'écriture** (C-82-2-1), mêmes règles que la
  saisie (trim, longueur `MAX_DESCRIPTION_LEN` = 500, `routes/journal_entries.rs:499`, et la règle « non vide » de la
  saisie, relue à T0 dans `parse_entry_body`, `:667`, et `accounting::validate`) — DRY : la règle s'extrait en une
  fonction partagée avec `parse_entry_body`, non recopiée (le « non vide » est celui de `kesh_core::accounting::validate`, `balance.rs:183`, `CoreError::EntryDescriptionEmpty` : la fonction partagée le refuse par le même `AppError`, sans toucher `kesh-core`) ; `null` → `400 VALIDATION_ERROR` nommant `description` (désérialiseur `present_or_null`, qui distingue `null` de l'absent).
- `lines` : facultatif ; chaque élément désigne une ligne **de cette écriture** par `lineId` (l'`id` de
  `JournalEntryLineResponse`, `routes/journal_entries.rs:174`). Pour chaque champ d'attribut : **absent = inchangé,
  `null` = retiré, valeur = posée** (C-82-2-3) — `vat` (forme `VatLineRequest` de 81-4a, mêmes contrôles de forme,
  **même fonction d'analyse**, extraite de `parse_entry_body` si 81-4a l'y a écrite en ligne) et `projectId`. Une ligne
  non citée est inchangée. Aucun autre champ n'est admis : un `debit`, `credit`, `accountId`, `foreign` ou `lineOrder`
  présent → `400 VALIDATION_ERROR` nommant le champ ; le message dit que les montants se modifient par `PUT`.
  ⚠️ **`#[serde(deny_unknown_fields)]` ne le rend pas** *(validation P1)* : un champ inconnu y devient le `422` natif
  d'Axum, sans nom de champ. Le corps se lit par un extracteur de la famille `impl_validation_extractor`
  (`crates/kesh-api/src/extractors.rs:21`, tout rejet du corps → `400 VALIDATION_ERROR`, patron `ConversionBody`,
  `routes/journal_entries.rs:1093`), et les champs étrangers se **capturent** (`#[serde(flatten)] extra:
  BTreeMap<String, serde_json::Value>`, sans `deny_unknown_fields`, incompatible avec `flatten`) puis se refusent
  **par leur nom**, au corps et à chaque élément de `lines` (`details.line` = rang dans `lines` pour un élément). Le
  corps lui-même (`version` d'un autre type, `lines` qui n'est pas une liste) rend le `400` générique de
  l'extracteur.
- `acknowledgeClosedPeriods` (booléen, défaut `false`) : l'accusé, sans effet hors Administrateur en session (AC-5).
- Refus de forme, **avant toute lecture en base**, `400 VALIDATION_ERROR` (variante `ValidationAtLine` avec
  `details.line` = rang 1-based dans `lines` quand le refus porte sur un élément) : ni `description` ni élément dans
  `lines` (rien à demander, C-82-2-13) ; `lineId` absent ou en double ; plus de `MAX_LINES_PER_ENTRY` éléments ; un
  élément qui ne porte ni `vat` ni `projectId` ; les refus de forme de `vat` de 81-4a (AC-5 de sa fiche), rôles différés
  compris (`400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`).
- `lineId` qui n'est pas une ligne de l'écriture (autre écriture, autre société, inexistant) → `400 VALIDATION_ERROR`
  nommant `lines[i].lineId`, `details.line`, jugé **après** le verrou des lignes (AC-3, pas 2), par une variante de `DbError` dédiée (AC-5, troisième variante) ; écriture inexistante
  ou d'une autre société → `404`.

**AC-2 — Réponse.** `200` avec le corps de la réponse du `PUT` (`JournalEntryResponse`, lu **dans la transaction**, patron
33-6 : aucune relecture après le `COMMIT`), `version` à jour, lignes avec leurs **mêmes `id`**, et `warnings` (81-4b,
AC-5) **omis** quand vide. **Rien à faire** (chaque attribut demandé égale déjà l'état en base, en valeur : `1.0` =
`1.00` pour `baseAmount`) → `200`, rien d'écrit, ni `version`, ni audit, ni contrôle de gel ni de TVA (patron « rien à
faire » de 36-16a, `project_reassignment.rs`, étape 4 ; C-82-2-7) ; la réponse est l'écriture lue, sans `warnings`.

**AC-3 — Ordre des verrous et des refus** (doc-comment du module, patron de `project_reassignment.rs:17-50`) :

1. sentinelle `companies … FOR UPDATE` (`lock_company_sentinel_in_tx`), qui rend `books_locked_through` lue sous ce
   verrou — prise par l'**appelant** de `apply_in_tx` (route : `apply_one`, AC-9) et passée dans `Ctx` ;
2. en-têtes puis lignes de l'écriture (du lot) `FOR UPDATE`, par `id` croissant (`lock_entries_and_lines_in_tx`, étendue
   si besoin pour rendre ce que le geste compare — attributs de TVA, projet, compte ; lecture **une** fois) ;
   écriture absente → `404` ; **`version`** → `409 OPTIMISTIC_LOCK_CONFLICT` (C-82-2-7) ; `lineId` étranger → `400`
   (AC-1) ;
3. **rien à faire** → `200` (AC-2) ;
4. **écriture de réévaluation** (`has_revaluation_line`, `journal_entries.rs:139`) → `409 ENTRY_IS_FX_REVALUATION`, quel
   que soit l'attribut (le `PUT` la refuse de même, étape 3-bis) ;
5. **garde de propriété**, pour les **autres attributs seulement** (libellé, projet), **et seulement quand l'un d'eux change** (une requête de TVA seule ne la lit pas ; une requête mixte sur une écriture de pièce est refusée entière, rien n'est écrit) : `modification_guard`
   (`journal_entries.rs:1629`) → le refus de `modification_refusal` (`:1677` : `409 ENTRY_IS_REVERSED`, ou
   `ENTRY_NOT_MODIFIABLE` avec la pièce, `IS_A_REVERSAL`, `DETACHED_SUPPLIER_SETTLEMENT`). Les **attributs de TVA n'y
   sont pas soumis** : une écriture de facture, d'avoir, de facture fournisseur, une contre-passée ou une
   contre-passation se recodent (conception § 8, point 4 ; C-82-2-5). La **marque de lettrage** n'empêche rien (le
   lettrage est un attribut, conception § 7.1) ;
6. **projets nouveaux** (absents de l'écriture avant) : `projects::validate_taggable_in_tx` (*grandfathering* d'un projet déjà présent, comme le `PUT`, étape 1-bis) → `404` / `409` existants. ⚠️ Contrairement au `PUT`, qui diffère ce refus après les gels (`journal_entries.rs:2052-2073`, rendu à l'étape 6), le geste le juge **avant** eux, au rang de 36-16a (`project_reassignment.rs`, étape 5) : un projet archivé parle avant un gel (test d'ordre) ;
7. **faits de gel sous verrou** (AC-4) : exercices `FOR UPDATE` par `start_date` croissant, statut lu sous ce verrou,
   puis l'exercice postérieur clos (`fiscal_years::find_later_closed_in_tx`), puis les bornes des comptes de **toutes
   les lignes** (`freeze_bounds_in_tx`, `Lecture::Verrouillante`, `LOCK IN SHARE MODE`) ;
8. **décision des gels** (AC-4) : refus d'abord (gel complet, exercice clos sur la TVA…), puis l'accusé (AC-5) ;
9. **contrôles de TVA** de 81-4b sur l'écriture **après** modification, **quand le geste change un attribut de TVA** (AC-6) ;
10. les `UPDATE` (AC-7), l'audit (AC-8) et la relecture de l'écriture, **dans la transaction de l'appelant** ; le `COMMIT` est celui de l'appelant (la route, par `apply_one`, AC-9).

**Aucun `UPDATE` ne précède le pas 10** : un refus n'écrit rien (test par refus : `version` et `updated_at` de
l'écriture, lignes et audit inchangés). Cycles de verrous connus (exercice ↔ `companies`, lignes ↔ écriture avec l'acte
1 du lettrage, compte en partagé ↔ pose d'un gel `FOR UPDATE`, et écriture `FOR UPDATE` ↔ sentinelle de société en partagé avec la contre-passation, le `PUT` et toute création d'écriture, que le geste prend avant l'écriture, sentinelle puis écriture, là où elles prennent l'écriture puis la sentinelle) : bornés par le **rejeu** (`retry_on_deadlock`), la
`version` rendant le rejeu sûr. La séquence s'ajoute à la table « Where This Applies » de Pattern 5
(`docs/MULTI-TENANT-SCOPING-PATTERNS.md:330`).

**AC-4 — Gels : `edit_permission`, une seule décision.** Pour chaque écriture :

- **Le geste** (C-82-2-4) : `Gesture::VatAttributes` si au moins une ligne voit changer `vat` (code, rôle, groupe ou
  base, retrait compris) ; `Gesture::OtherAttributes` si le libellé ou un projet change ; une requête qui fait les
  deux juge **les deux**.
- **Les faits** : `GelFacts { fiscal_year: Some(statut lu sous verrou, nom), later_closed, books_locked_through (pas 1),
  accounts: bornes des comptes de toutes les lignes, vat_returns_filed: vide }` ; les gels par
  `gels_from_facts(&faits, EtatEcriture { date: entry_date, account_ids })` — **un seul état** : le geste ne change ni
  la date ni les comptes. Les faits se lisent par **une** fonction du patron, `entry_gel_facts_in_tx` (nom à confirmer
  au développement), qui prend les verrous de `period_exposure_in_tx` dans le même ordre ; `period_exposure_in_tx` est
  **réécrite sur elle** (DRY, C-82-2-11), sans changer son contrat ni le comportement de 36-16a (ses tests
  `project_reassignment_e2e.rs` et le test de concordance de 88-2 AC-4 restent verts sans modification de leurs
  assertions). ⚠️ 88-2 a laissé `period_exposure_in_tx` « inchangée » (AC-4 de sa fiche, qui y refuse de faire rendre
  des faits par écriture) : la réécrire est un choix de **cette** story, relu à T0 contre la fonction telle que 88-2 la
  laisse. **Point d'accroche de TVA-4.1** : `vat_returns_filed` se remplit **dans cette fonction**, et nulle part ailleurs
  (un décompte déposé y deviendra un gel de la même décision).
- **La décision** : `edit_permission(&gels)`, **pour chaque geste en jeu** (`VatAttributes` seul, `OtherAttributes` seul,
  ou les deux) ; **seuls les gestes en jeu comptent** (un `vatAttributes` refusé ne refuse pas une requête de libellé).
  Un `Refused` → refus ; la cause est celle du `Refused` de **rang `Gel::rank` le plus strict** parmi les gestes en jeu
  (ex æquo : `VatAttributes` avant `OtherAttributes`, puis l'écriture de plus petit `id` du lot) — la cause que
  `edit_permission` donne par geste, non celle d'un écrivain (`writer_refusal`, AC-1 bis de 88-2, qui choisit au rang
  seul : sous exercice clos et gel complet, un libellé est ici `409 ACCOUNT_FROZEN`, au `PUT` `400 FISCAL_YEAR_CLOSED`).
  Elle se traduit par **la conversion existante** `journal_entries::refusal_of(gel, entry_date)` (88-2, `pub(crate)`,
  `journal_entries.rs:1770` sur `epic/tva-8-gels` ; DRY : aucune seconde table des refus) : `FiscalYearClosed` → `400
  FISCAL_YEAR_CLOSED` ; `LaterFiscalYearClosed` → `400 LATER_FISCAL_YEAR_CLOSED` (identifiant et nom) ;
  `AccountFrozenFull` → `409 ACCOUNT_FROZEN` (par `freeze_refusal`, seul constructeur) ; `VatReturnFiled` (inerte jusqu'à
  TVA-4.1) → `tracing::error!` + `DbError::Invariant`. Sinon, au moins un `NeedsAcknowledgement` → l'accusé (AC-5).
  Sinon permis.
- **La table, appliquée** (conception § 7.2) — tests e2e, un par case :

| Gel | TVA (`vatAttributes`) | Libellé, projet (`otherAttributes`) |
|---|---|---|
| aucun | permis | permis |
| exercice clos, exercice postérieur clos | `400 FISCAL_YEAR_CLOSED` / `LATER_FISCAL_YEAR_CLOSED` | accusé |
| gel complet d'un compte | `409 ACCOUNT_FROZEN` | `409 ACCOUNT_FROZEN` |
| verrou de période | accusé | accusé |
| gel des montants d'un compte | permis | permis |

  plus : deux gels (exercice clos et gel des montants : TVA refusée, libellé avec accusé) ; une requête mixte sous
  exercice clos (TVA + libellé → `400 FISCAL_YEAR_CLOSED`, rien d'écrit) ; gel complet **et** période verrouillée non
  accusée → `409 ACCOUNT_FROZEN` (un refus que l'accusé ne lève pas parle avant celui qu'il lève, 88-2 AC-4).

**AC-5 — L'accusé.** Régime de 36-16a, inchangé : `may_acknowledge` = rôle Administrateur **et** session (pas de clé
d'API, `routes/invoices.rs:1517-1518`) ; un geste en `NeedsAcknowledgement` → `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`
pour tout autre auteur, accusé ou non ; `409 LINE_ATTRIBUTES_CLOSED_PERIOD` pour l'Administrateur qui n'a pas accusé ;
accusé → permis. `details { entryCount, fiscalYears, lockedThrough }` (`ClosedPeriodExposure`,
`kesh-db/src/errors.rs:1398`), calculés **depuis les gels** `NeedsAcknowledgement` des écritures du lot (une seule
source). **Trois** variantes neuves de `DbError` : `LineAttributesClosedPeriod(ClosedPeriodExposure)`,
`LineAttributesClosedPeriodAdminOnly(ClosedPeriodExposure)` et `LineAttributesUnknownLine { position }` (un `lineId` qui
n'est pas une ligne de l'écriture, AC-1, jugé sous verrou — le dépôt n'a pas d'`AppError::ValidationAtLine` à rendre :
la route la traduit en `400 VALIDATION_ERROR`, `details.line` = `position`, message nommant `lines[i].lineId`) *(validation
P1 : la fiche n'en avait que deux)* ; leurs bras de `DbError::error_code` et du `match db_err`
d'`AppError::into_response` (exhaustifs) ; la réponse se construit par `closed_period_response`
(`kesh-api/src/errors.rs:2121`) **généralisée** par un paramètre (code, clé, repli) plutôt que recopiée (DRY,
C-82-2-6) — les deux codes de 36-16a et leurs octets inchangés (test existant). Messages : `error-line-attributes-closed-period`, **à deux formes** selon `$entryCount` comme celui de 36-16a
(`messages.ftl` : « … toucherait une écriture … » au singulier, « … toucherait { $entryCount } écritures … » sinon — la même
fonction sert le lot de 82-3, et la fonction de réponse pose déjà l'argument), le singulier étant « Modifier ces
attributs toucherait une écriture d'un exercice clos ou d'une période verrouillée. Confirmez pour continuer. », et `error-line-attributes-closed-period-admin-only` (« Seul un Administrateur connecté à l'interface web
peut modifier les attributs d'une écriture d'un exercice clos ou d'une période verrouillée : demandez-le à un
Administrateur. »), quatre catalogues.

**AC-6 — Contrôles de TVA après modification.** *(Réécrit à la validation P1 : la fiche nommait une fonction de dépôt et
une « condition d'entrée » de 81-4b que sa fiche ne définit pas comme réemployables, et dont la condition exclut les
contre-passations.)*

- **Déclencheur** (C-82-2-14) : les contrôles courent **si et seulement si** le geste change au moins un attribut de TVA
  (`Gesture::VatAttributes` en jeu, pose, changement ou retrait) **et** que l'écriture **après** modification porte au
  moins une ligne codée. Une requête de libellé ou de projet seule ne juge pas la TVA de l'écriture : sans cela, un
  libellé corrigé sur une écriture dont un code est devenu invalide pour la méthode de l'année (rang 4 de 81-4b, que
  l'exception de `codes_avant` ne couvre pas), ou sur une **contre-passation** (qui recopie les codes sans contrôle,
  C-4-10), serait refusé pour un défaut que le geste ne touche pas. Une requête qui retire tous les codes : aucun
  contrôle, aucun avertissement.
- **La contre-passation se contrôle quand on la recode** : le contrôle central de 81-4b l'exclut **à la création** (la
  copie n'est pas un nouveau codage), non ici, où l'utilisateur pose un code : la fonction de dépôt ci-dessous n'exclut
  **aucune** écriture ; c'est le site d'appel de la création qui garde son `reverses_entry_id.is_none()`. Test : recoder
  une contre-passation vers un code invalide pour la méthode est refusé (rang 4) ; en changer le seul libellé passe.
- **La fonction de dépôt** (C-82-2-15) : 81-4b branche `controler_lignes` en ligne dans `create_in_tx_inner` et
  `update_in_tx`. Cette story l'**extrait**, sans changement de comportement de ces deux appelants (leurs tests de 81-4b
  restent verts sans retouche d'assertion), en une fonction de `repositories/journal_entries.rs` (nom à fixer à T0,
  p. ex. `controler_tva_in_tx`) qui prend la transaction, la société, la date de l'écriture, les lignes **sous une forme
  que les deux sources fournissent** (ligne à enregistrer ou ligne lue en base : rang, débit, crédit, `vat`, compte) et
  `codes_avant`, lit les rôle et type des comptes, les codes (`find_by_id_for_company`, non verrouillante), le réglage
  (`status_at_on`) et les taux par catégorie (une lecture par catégorie), appelle `vat_lines::controler_lignes` et rend les
  avertissements ou `DbError::VatLineRefused`. La lecture des rôle et type des comptes de lignes **déjà en base** est
  celle que 81-4b fait pour des lignes à enregistrer (`validate_lines_accounts_in_tx`, `journal_entries.rs:269`, qui
  porte aussi le verrou partagé) : si l'extraction l'exige, la fonction de 81-4b reçoit les identifiants de comptes, non
  des `NewJournalEntryLine`. Si 81-4b a déjà livré une telle fonction au moment du développement, T0 la réemploie et ce
  point se réduit à la liste des appelants (DRY).
- **Appel** : sur **toutes les lignes** de l'écriture après modification (celles de la requête appliquées par-dessus les
  lignes lues sous les verrous du pas 2), à la **date de l'écriture**, `codes_avant` = les `vat_code_id` des lignes
  **avant** la modification (exception du rang 2 : un code devenu inactif qui était déjà sur l'écriture reste admis,
  C-4-15). Refus → `400` du code de 81-4b (`VAT_CODE_NOT_FOUND` … `VAT_TAX_LINE_WITHOUT_BASE`), `details.line` = **rang de
  la ligne dans l'écriture** (`line_order`, 1-based), non dans `lines` de la requête — écrit à `docs/api-external.md` ;
  rien n'est écrit. Les avertissements (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`) sont rendus dans `warnings`
  et écrits à l'audit (AC-8).
- **Aucune lecture neuve** quand le déclencheur est faux (requête de libellé ou de projet, ou rien à faire) — test
  structurel : le déclencheur est une fonction nommée, testée sur ses branches (TVA changée / libellé seul / retrait de
  tous les codes / contre-passation), et c'est elle seule qui ouvre les lectures du réglage, des codes, des comptes et
  des taux.
- **Tests** : un refus par famille (code d'une autre société, code non valide pour la méthode à la date, `tax` hors compte
  de TVA, groupe à deux codes, `tax` sans base — l'écriture entière jugée : retirer la `base` d'un groupe dont la `tax`
  reste), **un refus par méthode et statut** (ligne `tax` en méthode TDFN et en taux forfaitaire, `VAT_TAX_LINE_NOT_ALLOWED` ;
  date non assujettie, rang 3, avec `reason` `not_registered` et `year_not_set`), un rôle différé
  (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`, refus de forme), un avertissement, l'exception du rang 2, la contre-passation
  recodée, une écriture issue de la scission (la ligne non déductible, sans attribut, reste intacte ; recoder le groupe
  garde l'écart nul).

**AC-7 — Écriture en place.** Pour chaque ligne qui change : `UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = ?,
vat_group = ?, vat_base_amount = ?, project_id = ? WHERE id = ? AND entry_id = ?` (les quatre colonnes de TVA écrites
**ensemble**, `NULL` ensemble au retrait : `chk_jel_vat_all_or_none`), `rows_affected` contrôlé (1, sinon
`DbError::Invariant`) ; `UPDATE journal_entries SET description = ?, version = version + 1, updated_at = CURRENT_TIMESTAMP(3)
WHERE id = ? AND company_id = ?` **une fois par écriture qui change**. Rien d'autre ne change : test d'égalité, avant et
après, des `id`, `line_order`, `account_id`, `debit`, `credit`, colonnes en devise, `lettering_key`, `lettering_origin`
de chaque ligne, et de `entry_date`, `journal`, `entry_number`, `fiscal_year_id` de l'écriture. Le libellé seul
incrémente la `version` (comme un `PUT`).

**AC-8 — Audit.** Une entrée `journal_entry.line_attributes_changed` par écriture qui change, entité `journal_entry`,
par l'**acteur** (la clé d'API quand il y en a une, `NewAuditLogEntry::par`), **avant le `COMMIT`** (un échec de la trace
fait échouer le geste) ; `details_json = { "before": …, "after": …, "closedPeriodsAcknowledged": bool,
"vatWarnings"?: [ … ] }` — `before` / `after` par `entry_snapshot_json` (`journal_entries.rs:1516`, l'instantané du
`PUT`, qui porte `vat` par ligne depuis 81-4a), `vatWarnings` à la racine seulement s'il en est (forme de 81-4b, AC-5).
Le libellé d'action entre dans `kesh-api/src/audit_labels.rs` (liste des actions, patron `invoice.project_reassigned`,
`:163`) et les quatre catalogues (garde `audit_label_registry.rs`).

**AC-9 — Le lot : la fonction de dépôt.** Module neuf `crates/kesh-db/src/repositories/line_attributes.rs` (C-82-2-2) :

- `apply_in_tx(tx, ctx: &Ctx { company_id, acteur, may_acknowledge, acknowledge, books_locked_through }, changes: &[EntryAttributesChange])
  -> Result<Vec<AppliedEntry>, LineAttributesError>` ; `EntryAttributesChange { entry_id, version, description:
  Option<String>, lines: Vec<LineAttributesChange { line_id, vat: Change<LineVat>, project_id: Change<i64> }> }`
  (`Change` à trois états `Unchanged` / `Clear` / `Set`, patron `DefaultVatCodeChange` de 81-4a) ; `AppliedEntry { entry,
  lines, warnings, changed: bool }`.
- L'**appelant** ouvre la transaction, prend la sentinelle (pas 1) **une fois** par `lock_company_sentinel_in_tx` et passe la borne qu'elle rend (`Ctx.books_locked_through` : la fonction ne la relit pas, et ne peut pas la lire sous verrou sans reprendre la sentinelle), puis fait le `COMMIT` ; la fonction trie les écritures par
  `id`, verrouille, juge et écrit selon l'AC-3 ; un refus **nomme l'écriture** (`LineAttributesError { entry_id, error:
  DbError }`) pour que 82-3 puisse le présenter par écriture ; un refus annule tout le lot (une transaction par lot,
  conception § 11, risque 8). L'accusé et son exposition se jugent **sur le lot entier** (une seule réponse 403/409
  pour le lot, `entryCount` = écritures exposées qui changeraient).
- La route de cette story l'appelle avec **une** écriture. **82-3 ouvre sa propre route de lot** (forme, borne du lot,
  aperçu, présentation `{ accepted, failed }` ou tout-ou-rien) et appelle la même fonction : la borne du lot est l'affaire
  de 82-3 (C-82-2-2).
- **L'enveloppe de la route** *(validation P1 : `retry_on_deadlock` ne rejoue qu'une closure qui rend `Result<_, DbError>`, et `apply_in_tx` rend une `LineAttributesError`)* : `line_attributes::apply_one(pool, acteur, may_acknowledge, company_id, change, acknowledge) -> Result<AppliedEntry, DbError>` ouvre la transaction, prend la sentinelle, appelle `apply_in_tx` avec **une** écriture, **commit** et déballe `LineAttributesError.error` ; c'est ce que la route passe à `kesh_db::retry::retry_on_deadlock("journal_entries::patch_line_attributes", …)` (patron `reassign_invoice`). Un lot (82-3) rejoue par `kesh_db::retry::retry_with` avec le prédicat `|e: &LineAttributesError| is_deadlock_error(&e.error)`.
- Doc-comment : patron, ordre, cycles, ce que la fonction ne juge pas (montants, date, comptes).

**AC-10 — Inventaires, registres, documentation.**
- **Inventaire clos des écrivains** (`crates/kesh-api/tests/journal_frozen_inventory.rs`, 88-1b, AC-10) : chaque fonction
  neuve qui porte un `UPDATE journal_entry_lines` ou `UPDATE journal_entries` est inscrite au `REGISTRE` en
  `Statut::Gardee("edit_permission sur VatAttributes / OtherAttributes, faits par entry_gel_facts_in_tx, avant tout
  UPDATE (82-2 AC-4)")` ; un test de dépôt prouve que la garde **s'exécute** (gel complet → `ACCOUNT_FROZEN`, rien
  d'écrit). Si l'écriture est confiée à une fonction sans garde propre, elle est `GardeeParAppelants` et un inventaire par
  appelant s'y ajoute (patron de l'inventaire (c), `reassign_lines_in_tx`).
  Le test de **garde avant écriture** du patron (`reassignment_callers_call_the_freeze_guard_first`) s'étend à cette
  fonction : tout `UPDATE` de `line_attributes.rs` est précédé, dans la fonction qui le porte ou dans son appelant classé,
  d'un appel à `edit_permission(` (lecture du texte masqué, comme ce test). Les SQL d'écriture vivent dans **une** fonction
  privée de `line_attributes.rs`, inscrite au `REGISTRE` (des `UPDATE` éparpillés se classeraient fonction par fonction).
  `entry_snapshot_json` (`journal_entries.rs:1516`, privée) passe `pub(crate)`.
- **Registre des routes** (`audit_route_registry.rs`) : `("patch", "journal_entries::patch_line_attributes", Traced,
  Rejouee)` (nom du handler à confirmer ; patron `:675`) ; le handler appelle `retry_on_deadlock`.
- `admin_pat_denied_e2e.rs` : **aucune entrée** (route du Comptable, non d'administration) — vérifié à la revue ;
  `dates_recues_garde.rs` : aucun champ daté reçu.
- **Multi-société** : société de l'utilisateur ; écriture, lignes, codes (rang 1 de 81-4b), projets, comptes, tous portés
  par la société ; test d'isolation (écriture et code d'une autre société → `404` et `400 VAT_CODE_NOT_FOUND`).
- **`docs/api-external.md`** : section « Modifier les attributs d'une écriture — `PATCH
  /api/v1/journal-entries/{id}/line-attributes` » (corps, sémantique absent / `null` / valeur, ce qui ne change pas,
  table des gels et de l'accusé, refus de TVA et `details.line` = rang dans l'écriture, `warnings`, rien à faire) ;
  tableau des codes d'erreur (§ 10) : les deux codes neufs (le refus d'un `lineId` étranger est un `400
  VALIDATION_ERROR`, sans code neuf) ; paragraphe « Interblocages » (`:1948`) : la route s'ajoute
  à la liste des routes rejouées ; « *(Depuis la v<release>.)* » écrit à la release.
- **Serveur MCP** : inchangé — il est en lecture seule et ne rend ni les motifs de blocage ni l'accusé
  (`mcp/outils/ecritures.rs:1-7`) ; aucun outil d'écriture (C-82-2-12).

**AC-11 — Écran : « Modifier les attributs » sur la fiche d'écriture** (C-82-2-9).
- **Où** : fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, dans le bloc des actions
  (`{#if entry && canWrite && !editing}`, `:530`), un bouton « Modifier les attributs », offert quand **le `PUT` ne
  couvre pas le besoin** — `entry.modifiable` faux **ou** `editPermission.amounts.verdict` différent de `allowed` — **et**
  qu'**au moins un champ du dialogue soit modifiable** (un verdict `vatAttributes` ou `otherAttributes` non `refused`
  **et**, pour `otherAttributes` seul, une écriture sans garde de propriété : sinon le dialogue s'ouvrirait entièrement
  désactivé, test), et que l'écriture n'est pas une réévaluation. Quand le `PUT` est offert, le formulaire existant (81-5a) reste le chemin (pas deux boutons pour le même
  effet).
- **Le dialogue** `frontend/src/lib/features/journal-entries/LineAttributesDialog.svelte` : les lignes (compte, débit,
  crédit **en lecture seule**), et par ligne les cellules TVA **de 81-5a** (code, rôle, groupe, base ; module
  `vat-entry.svelte.ts` et proposition `proposeVatCode` réemployés, non recopiés) et le projet ; le libellé de
  l'écriture. Les champs se désactivent selon `editPermission` : TVA si `vatAttributes` est `refused`, libellé et
  projet si `otherAttributes` est `refused` ou si l'écriture porte une garde de propriété (`modificationBlockedBy` d'une
  pièce, d'une contre-passation) : phrase « Le libellé d'une écriture de pièce ne se change pas ; son projet se change
  depuis la pièce, quand elle l'offre » *(validation P1 : « le libellé et le projet se changent depuis la pièce »
  promettait un geste de libellé qu'aucune pièce n'offre — seul le projet a un geste, 36-16a pour la facture client ; une
  contre-passation n'en a pas avant Epic 51)*.
  Le dialogue n'envoie que **ce qui a changé** (diff local ; la `version` de la fiche).
- **L'accusé** : patron du dialogue partagé de la réaffectation (`frontend/src/lib/features/projects/ProjectReassignDialog.svelte`,
  `send(acknowledge)`, `:75-84`) — sur `409 LINE_ATTRIBUTES_CLOSED_PERIOD`, une confirmation qui nomme les exercices et
  la borne (dates en forme suisse), puis le renvoi avec `acknowledgeClosedPeriods: true` ; sur `403 …_ADMIN_ONLY`, le
  message du serveur. Un Comptable voit d'avance, sous le verdict `needsAcknowledgement`, la phrase « Seul un
  Administrateur peut modifier les attributs d'une écriture d'une période close » et les champs concernés désactivés
  (l'écran conseille, le serveur tranche).
- **Après succès** : la fiche se relit (88-2 : les réponses du `PUT` et du geste ne portent pas `editPermission`) ; les
  `warnings` s'affichent comme ceux du formulaire (messages de 81-5a, `vat-entry-warnings.ts`).
- Client `patchLineAttributes(id, body)` dans le module API des écritures ; types TypeScript de la requête et des codes
  d'erreur neufs.
- **i18n** : quatre catalogues (`crates/kesh-i18n/locales/*/messages.ftl`), un seul repli `i18nMsg` par clé égal à la
  valeur fr-CH (gardes `i18n-un-repli-par-cle.test.ts`, `lint-i18n-ownership`), **`sitesTotal`** de `i18n-keys.test.ts`
  recompté depuis la source après la fusion.
- **Tests Vitest** : visibilité du bouton (modifiable sans gel : absent ; verrou de période : présent ; gel complet :
  absent ; gel des montants : présent ; Consultation : absent), champs désactivés par verdict et par garde, diff envoyé,
  parcours d'accusé (409 puis renvoi), 403 affiché.
- **E2E partiel** (Playwright) : sur une écriture d'une période verrouillée, l'Administrateur change le code d'une ligne
  et confirme : la fiche montre le nouveau code, la `version` a augmenté, les montants sont inchangés ; un Comptable voit
  la phrase et ne peut pas envoyer.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : la fiche avec le bouton, le
  dialogue sans gel, sous gel des montants, sous exercice clos (TVA désactivée), la confirmation d'accusé, le refus
  `403` d'un Comptable — jointes au Dev Agent Record et au prompt de la revue de code.

**AC-12 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` : une sous-section
« Modifier les attributs d'une écriture » — ce qui change (code TVA, rôle, groupe, base déclarée, projet, libellé), ce
qui ne change pas (montants, comptes, date), quand le bouton apparaît, la table des gels (renvoi à la section des gels
de l'Epic 88), l'accusé de l'Administrateur, les écritures de pièce (TVA oui ; libellé non ; projet depuis la pièce quand elle l'offre, aujourd'hui la facture client) ; renvoi
depuis `tracabilite-journal-d-audit.tex` pour l'action d'audit. Le **PDF n'est pas commité** dans la branche (règle des
fichiers communs) : il se régénère à la release ; la revue contrôle le `.tex` et, à la release, le PDF aplati
(`pdftotext … | tr '\n' ' '`).

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** (aucune ligne de code avant) : 81-4a et 81-4b fusionnées
  dans la branche (colonnes, `LineVat`, `VatLineRequest` et sa fonction d'analyse, `controler_lignes` et le branchement
  à extraire (AC-6), `vat_warnings`, `vatWarnings` d'audit, `line_snapshot_json`) ; Epic 88 fusionné (`freezes.rs` : `Gesture`,
  `edit_permission`, `gels_from_facts`, `GelFacts` ; `accounts::freeze_bounds_in_tx`, `freeze_refusal` ;
  `project_reassignment::refuse_if_frozen`, `LockedLine.account_id` ; `journal_frozen_inventory.rs`) ; pour l'écran,
  81-5a et 81-1b (`vat-entry.svelte.ts`, cellules TVA, `proposeVatCode`, `features/vat-codes/`) et `editPermission`
  (88-2 AC-6). Relire les lignes citées de cette fiche (elles ont bougé avec ces fusions) et la règle « libellé non
  vide ». Écarts au Change Log, ligne lue citée. Si l'Epic 88 manque : **attendre** (C-82-0-1).
- [ ] **T1 — Dépôt** (AC-3, AC-4, AC-7, AC-9) : tests de dépôt rouges d'abord (ordre des refus, rien d'écrit sur refus,
  table des gels case par case, lot de deux écritures dont la seconde refusée → rien d'écrit et `entry_id` nommé, égalité
  des colonnes non touchées) ; `entry_gel_facts_in_tx` et la réécriture de `period_exposure_in_tx` sur elle (tests 36-16a
  verts sans retouche) ; `line_attributes::apply_in_tx` ; variantes `DbError` (AC-5).
- [ ] **T2 — Contrôles de TVA** (AC-6) : **extraction** du branchement de 81-4b en une fonction de dépôt unique (ses
  tests de 81-4b verts sans retouche), déclencheur nommé et testé, `codes_avant`, lecture des comptes de lignes en base,
  tests (dont contre-passation recodée, TDFN, non assujetti).
- [ ] **T3 — Route et erreurs** (AC-1, AC-2, AC-5) : handler rejoué, analyse du corps (fonction d'analyse de `vat` et
  règle du libellé partagées avec `parse_entry_body`), `closed_period_response` généralisée, réponses ; tests e2e
  (`crates/kesh-api/tests/journal_entry_line_attributes_e2e.rs`) : rôles et clés, multi-société, chaque refus, rien à
  faire, accusé (Admin session, Admin par clé → 403, Comptable → 403).
- [ ] **T4 — Audit et registres** (AC-8, AC-10) : `audit_labels.rs`, `audit_route_registry.rs`,
  `journal_frozen_inventory.rs`, Pattern 5, `docs/api-external.md`.
- [ ] **T5 — Écran** (AC-11) : dialogue, bouton, client, i18n, Vitest, E2E partiel, captures.
- [ ] **T6 — Manuel** (AC-12).
- [ ] **T7 — Gates** : par story, nextest (gate complet : la story touche des dépôts de `kesh-db`, ciblage interdit en
  boucle), frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel de la story ; `gate-ci` et E2E
  complet à la fin de l'epic. Base de gate remise à zéro avant tout gate complet. Propagation : après chaque correctif,
  greper le symptôme (`line-attributes`, `LINE_ATTRIBUTES_`, `line_attributes_changed`, `closed_period_response`) sur
  code, fiche, i18n (quatre locales), manuel et `docs/api-external.md`.

## Dev Notes

### L'existant, lu au code (branche de l'epic, `4b904e8f6`)

- **Patron** `crates/kesh-db/src/repositories/project_reassignment.rs` (670 lignes) : doc du module et ordre des
  verrous `:1-50` ; `LockedEntry` `:64`, `LockedLine` `:72` (sans `account_id` ici ; 88-1b l'ajoute) ;
  `lock_company_sentinel_in_tx` `:93` ; `entry_ids_in_tx` `:122` ; `lock_entries_and_lines_in_tx` `:149` (message
  d'invariant propre à la réaffectation : à rendre neutre ou paramétrer si la fonction est réemployée) ;
  `entries_that_change` `:210` ; `period_exposure_in_tx` `:238-330` (réserve P2-1 #1218 sur les exercices
  intermédiaires, `:280-292`, héritée) ; `refuse_if_exposed` `:336` ; `reassign_lines_in_tx` `:358` (toutes les lignes
  d'une écriture : **ne convient pas** au geste, qui écrit ligne par ligne) ; `reassign_invoice` `:423`.
  Route : `crates/kesh-api/src/routes/invoices.rs:1471-1534` (`ReassignProjectRequest`, `may_acknowledge`,
  `retry_on_deadlock`) ; montage `crates/kesh-api/src/lib.rs:944`.
- **Écritures** `crates/kesh-db/src/repositories/journal_entries.rs` : `modification_guard` `:1629`,
  `modification_refusal` `:1677`, `modification_blocker` `:1777` (88-2 le remplace par `modification_state`) ; `update`
  `:1997`, `update_in_tx` `:2020` (verrou de l'écriture `:2033-2043`, projets 1-bis `:2052-2073`, exercices `:2077-2094`,
  borne lue ordinairement `:2096-2103`, `DELETE` des lignes `:2224`) ; `entry_snapshot_json` `:1516`,
  `line_snapshot_json` `:1532` ; `has_revaluation_line` `:139` ; `lines_of_entry_sql` `:119`.
- **Entité** `JournalEntryLine` `crates/kesh-db/src/entities/journal_entry.rs:152-188` : **aucun libellé de ligne** (d'où
  C-82-2-1).
- **Route des écritures** `crates/kesh-api/src/routes/journal_entries.rs` : `JournalEntryLineResponse` `:173` (porte
  `id`) ; `MAX_DESCRIPTION_LEN` `:499` ; `parse_entry_body` `:667` ; `update_journal_entry` `:1179` (rejeu `:1195`).
- **Erreurs** : `ClosedPeriodExposure` `crates/kesh-db/src/errors.rs:1398` ; `closed_period_response`
  `crates/kesh-api/src/errors.rs:2121` ; bras 36-16a `:7063-7068` ; `present_or_null`
  `crates/kesh-api/src/routes/accounts.rs:207` (désérialiseur « absent / `null` / valeur », à réemployer ou à déplacer
  dans un module commun plutôt que recopier).
- **Registres** : `crates/kesh-api/tests/audit_route_registry.rs:675` (ligne 36-16a) ; `audit_labels.rs:163` ;
  Pattern 5 `docs/MULTI-TENANT-SCOPING-PATTERNS.md:330` ; interblocages `docs/api-external.md:1948`, codes 36-16a `:1824`.
- **Écran** : actions de la fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:530-540` ; dialogue
  d'accusé `frontend/src/lib/features/projects/ProjectReassignDialog.svelte:75-84`.
- **Epic 88** (branche `epic/tva-8-gels`) : `crates/kesh-core/src/accounting/freezes.rs` (table `verdict_of` `:341` :
  exercice clos → TVA refusée, autres attributs accusé ; verrou → accusé ; gel des montants → permis ; gel complet →
  refusé) ; `accounts.rs:4429`, `:4475`, `:4498` ; `project_reassignment.rs:235` ; `journal_frozen_inventory.rs`
  (`REGISTRE`). ⚠️ `classify_update` (`freezes.rs:562`) ne connaît pas encore `VatAttributes` (« s'y ajoutera à
  l'intégration de TVA-1.4 ») : c'est le **`PUT`**, non ce geste (Q-82-2-2).

### Pièges

- **Lu à la validation P1, pour T0** : `journal_entries::refusal_of(gel, attempted)` (88-2, `pub(crate)`) traduit déjà un
  `Gel` en `DbError` ; `Lecture` et `freeze_bounds_in_tx` sont `pub(crate)` sur la branche de l'Epic 88 ; `present_or_null`
  (`routes/accounts.rs:207`) est **privée** : à déplacer dans un module commun ; `entry_snapshot_json` est privée ; la
  validation du libellé « non vide » est dans `kesh-core` (`balance.rs:183`), la route la partage sans modifier `kesh-core` ;
  `LockedEntry` ne porte pas la `version` (à ajouter si `lock_entries_and_lines_in_tx` est étendue) ; la contre-passation
  copie ses attributs sans contrôle (C-4-10), le geste, lui, les contrôle quand il les change (AC-6).
- **Ne pas recoder les gels** : aucune comparaison de dates de verrou ni de statut d'exercice hors `gels_from_facts` /
  `edit_permission` ; les faits se lisent, la décision ne s'écrit pas.
- **Lecture des bornes avant décision** : `books_locked_through` est lue **sous la sentinelle** (patron), non
  ordinairement comme au `PUT`.
- **`rows_affected`** : MariaDB compte les lignes *changées* ; une ligne réécrite à l'identique rend 0 — le « rien à
  faire » ligne par ligne doit exclure ces lignes de l'`UPDATE` (ou le contrôle compter les lignes *trouvées*, option
  `CLIENT_FOUND_ROWS` non posée : relire à T0).
- **`baseAmount`** se compare en valeur (`Decimal`), non en chaîne.
- **Un `PUT` ultérieur** d'un client qui ne connaît pas `vat` retire les codes posés par ce geste (81-4a C-4a-p3-2) :
  écrit à `docs/api-external.md`, déjà dit par 81-4a.
- **Une seule source de l'accusé** : `entryCount` et `fiscalYears` viennent des gels, non d'un second calcul.

### Notes de projet

- Langue : messages et manuel en français ; libellés i18n en quatre locales.
- Revue de code : le prompt de chaque passe nomme le manuel (`.tex`, puis le PDF à la release) et l'inventaire des
  écrivains ; passes complètes en rotation de modèles, passe ciblée en fin de boucle ; une boucle ne se clôt que sur une
  passe sans finding au-dessus de LOW.

### References

- Conception § 1.3, § 7.2, § 7.3, § 8, § 9.2, § 11 (risques 5, 8), § 12 TVA-2.2.
- Fiches : 81-4a (`story/tva1-4a-ligne-codee-schema`, AC-1, AC-3, AC-5, AC-7), 81-4b (AC-1 à AC-5), 81-5a, 81-1b ;
  88-1b (AC-2, AC-3, AC-10), 88-2 (AC-1, AC-1 bis, AC-4, AC-5, AC-6) ; 36-16a (patron).
- Registre de l'epic : C-82-0-1, Q-82-0-2.

## Notes de version

*Ajout, sans migration.* **Modifier les attributs d'une écriture sans la réécrire** : le code TVA, le rôle, le groupe et
la base déclarée d'une ligne, son projet, et le libellé de l'écriture se corrigent sans toucher aux montants, aux
comptes ni à la date — sur une écriture gelée en montants, et, pour un Administrateur qui le confirme, sur une écriture
d'une période verrouillée (attributs TVA et autres) ou d'un exercice clos (libellé et projet seulement). Les contrôles
de TVA s'appliquent à l'écriture modifiée ; l'audit garde l'avant et l'après. API : `PATCH
/api/v1/journal-entries/{id}/line-attributes` (clés `read-write`), codes neufs `LINE_ATTRIBUTES_CLOSED_PERIOD` (409) et
`LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` (403).

## Choix autonomes et questions produit

### Choix

- **C-82-2-1** — *Libellé* = le libellé de l'**écriture** (`journal_entries.description`). Contexte : la conception
  nomme « libellé » parmi les attributs, mais une ligne n'a pas de libellé (`JournalEntryLine`, `journal_entry.rs:152-188`)
  et en ajouter un exigerait une migration, exclue de l'epic. Alternative : libellé de ligne (migration, refusée).
  Réversible : un libellé de ligne futur s'ajouterait au corps (`lines[].description`).
- **C-82-2-2** — Route **unitaire** ; la fonction de dépôt `line_attributes::apply_in_tx` juge et applique un **lot** dans
  une transaction de l'appelant ; 82-3 a sa propre route de lot et fixe la borne. Contexte : la question du prompt
  (« plusieurs écritures ? »). Alternative : une route de lot ici (forme `{ accepted, failed }` ou tout-ou-rien, aperçu)
  — c'est la conception de 82-3, qui la décidera avec son écran. Réversible.
- **C-82-2-3** — `PATCH` à trois états par champ (absent / `null` / valeur), lignes désignées par `id`. Alternative : une
  liste complète d'attributs par ligne (sémantique de remplacement du `PUT`, qui retire ce qu'un client oublie) —
  écartée : c'est précisément le défaut du `PUT` que le geste évite.
- **C-82-2-4** — Le geste se classe `VatAttributes` (code, rôle, groupe, base) et/ou `OtherAttributes` (libellé, projet) ;
  une requête mixte juge les deux, le plus strict l'emporte. Conforme à 88-2 AC-5.
- **C-82-2-5** — La garde de propriété (`modification_guard`) vaut pour le libellé et le projet, **pas** pour les
  attributs de TVA ; le lettrage n'empêche rien ; la réévaluation refuse tout. Motif : recoder les écritures de pièces
  (conception § 8.4) ; la réimputation analytique d'une pièce ou d'une paire contre-passée a ses gestes (36-16a, Epic 51)
  qui maintiennent leurs invariants (projet de la pièce = projet de toutes ses lignes). Alternative : soumettre tout à la
  garde (bloquerait le recodage des factures) ; ne rien soumettre (désynchroniserait `invoices.project_id`).
- **C-82-2-6** — Accusé au régime de 36-16a, **codes neufs** `LINE_ATTRIBUTES_CLOSED_PERIOD(_ADMIN_ONLY)`, réponse par
  `closed_period_response` généralisée. Alternative : réutiliser les codes `PROJECT_REASSIGNMENT_*` (sens faux pour un
  code TVA).
- **C-82-2-7** — Ordre du patron 36-16a : `version` juste après le verrou de l'écriture, « rien à faire » avant les gels
  (200, rien d'écrit). Alternative : l'ordre du `PUT` (gels avant la version, no-op après tout) — écartée au profit du
  patron que nomme la conception ; un « rien à faire » sur une écriture gelée n'écrit rien.
- **C-82-2-8** — Contrôles de 81-4b sur l'écriture **entière après** modification, `codes_avant` = codes avant ; `details.line`
  = rang dans l'écriture.
- **C-82-2-9** — L'écran est **dans** cette story (bouton de la fiche, offert quand le `PUT` ne l'est pas) : sans lui,
  un code faux sur une écriture d'une période verrouillée n'aurait pas d'interface avant 82-3, qui est un écran de lot.
  Échappatoire : détacher l'écran en `82-2b` sans changer l'API.
- **C-82-2-10** — Audit `journal_entry.line_attributes_changed` avec les instantanés du `PUT` (`entry_snapshot_json`).
  Alternative : un diff par ligne (plus court, mais un second format d'instantané).
- **C-82-2-11** — Une fonction `entry_gel_facts_in_tx` du patron lit les faits par écriture sous les verrous de
  `period_exposure_in_tx`, qui est réécrite sur elle (une lecture, deux consommateurs).
- **C-82-2-12** — Serveur MCP inchangé (lecture seule).
- **C-82-2-13** — Corps sans `description` ni ligne → `400` (erreur de client), non un « rien à faire ».
- **C-82-2-14** *(validation P1)* — Les contrôles de TVA ne courent que si le geste **change** un attribut de TVA (pose,
  changement, retrait). Contexte : 81-4b refuse, même sur un `PUT` de libellé seul, une écriture dont un code est devenu
  invalide pour la méthode ou la date (rangs 3 et 4, hors exception du rang 2), et exclut les contre-passations à la
  création ; appliquer cela à un libellé ou un projet corrigé refuserait un geste inoffensif sur des écritures que
  Kesh a lui-même laissées passer. Alternative : juger la TVA à chaque geste (cohérent avec le `PUT`, mais ferme la
  correction d'un libellé sur une contre-passation ou sur un exercice dont le réglage a changé). Réversible : un
  déclencheur plus large n'est qu'une condition.
- **C-82-2-15** *(validation P1)* — La story **extrait** le branchement de `controler_lignes` de 81-4b en une fonction
  de dépôt, sans changement de comportement des deux appelants de 81-4b. Contexte : 81-4b ne livre que des contrôles en
  ligne dans `create_in_tx_inner` et `update_in_tx`, sur des lignes à enregistrer. Alternative : recopier le branchement
  (refusé, DRY) ; faire livrer la fonction par 81-4b (meilleur si sa fiche s'amende avant son développement : à
  proposer à l'orchestrateur, Q-82-2-5). Réversible.
- **C-82-2-16** *(validation P1)* — Corps lu par un extracteur de la famille `impl_validation_extractor`, champs
  étrangers capturés (`flatten`) et refusés par leur nom, non `deny_unknown_fields` (qui rend le `422` d'Axum, sans nom de
  champ). Réversible.

### Questions produit

- **Q-82-2-1** — **Recouvrement avec l'Epic 51** (48-2a, « réimputation d'une écriture manuelle ») : ce geste change déjà
  le projet d'une ligne d'une écriture libre (ni pièce, ni contre-passée). Proposition : 48-2a, quand il se fera,
  appelle `line_attributes::apply_in_tx` et n'y ajoute que la règle de la paire contre-passée ; à dire au responsable de
  l'Epic 51 (fichiers communs : `project_reassignment.rs`, `routes/journal_entries.rs`).
- **Q-82-2-2** — **Le `PUT` et les attributs de TVA sous gel** : `freezes::classify_update` classe aujourd'hui un `PUT` qui
  ne change qu'un code en `OtherAttributes` (`VatAttributes` « s'ajoutera à l'intégration de TVA-1.4 ») ; sous exercice
  clos le `PUT` refuse de toute façon (pas d'accusé), mais sous **gel des montants** un `PUT` de code passerait, ce que la
  table permet aussi. Proposition : l'ajout de `VatAttributes` au classement du `PUT` se fait au raccord de l'Epic 88 avec
  81-4a, non dans 82-2.
- **Q-82-2-3** — **Paire contre-passée** : recoder l'origine sans sa contre-passation laisse deux codes différents. Le
  geste ne l'impose pas ; proposition : 82-3 et 82-4 proposent les deux écritures dans le même lot.
- **Q-82-2-4** — **Exercice clos** : la table refuse tout attribut de TVA (réouverture nécessaire), ce qui borne le
  recodage historique de 82-3 aux exercices ouverts. Proposition : suivre la conception (§ 7.2) ; la concordance (TVA-3)
  se borne de toute façon aux années assujetties réglées.
- **Q-82-2-5** *(validation P1)* — **Taille et découpage** : quatre modules, sous la borne de cinq, mais douze AC, un dépôt
  à lot, la réécriture d'un morceau de 36-16a (`period_exposure_in_tx`), l'extraction d'un branchement de 81-4b et un écran
  qui attend 81-5a et 81-1b (fiches `drafted`). Proposition : détacher l'écran (AC-11, AC-12 pour sa part) en `82-2b`
  dès maintenant plutôt que sur échappatoire, la fiche mère devenant `82-2a` (serveur) ; et demander à 81-4b de livrer
  elle-même la fonction de dépôt de l'AC-6 (C-82-2-15), faute de quoi 82-2 l'extrait. Décision de l'orchestrateur ;
  cette fiche reste en une seule story.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif) : douze AC, quatre modules (pas de découpage,
  échappatoire écran → `82-2b`), dépendances 81-3 (fusionnée), 81-4a (en revue), 81-4b (fiche), 81-5a et 81-1b (écran),
  Epic 88 (88-1a, 88-1b, 88-2 done sur leur branche, non fusionnés). Choix C-82-2-1 à C-82-2-13, questions Q-82-2-1 à
  Q-82-2-4. Statut `drafted`, validation à lancer.
- 2026-12-05 — **Validation P1** (revue adversariale, passe complète, contexte frais ; rapport
  `82-2-validate-p1.md`) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 10 LOW** avant remédiation, tous venus de la conception
  d'origine de la fiche (aucun recyclage : première passe). Remédiés : H1 (AC-6 réécrit : la fonction de dépôt et la
  « condition d'entrée » de 81-4b n'existent pas sous cette forme et excluent les contre-passations → extraction,
  C-82-2-15, tableau des dépendances) ; M1 (déclencheur des contrôles de TVA : seulement si le geste change la TVA,
  C-82-2-14) ; M2 (troisième variante `DbError`, `LineAttributesUnknownLine`) ; M3 (corps `400` par extracteur de la
  famille `impl_validation_extractor` et champs étrangers capturés, C-82-2-16) ; M4 (transaction, `COMMIT`, `Ctx`,
  `apply_one` et rejeu typé) ; M5 (réemploi de `journal_entries::refusal_of`) ; M6 (phrase « libellé depuis la pièce »
  fausse, écran et manuel) ; LOW : AC-1 « pas 4 » → pas 2, cause d'un refus (rang, gestes en jeu), ordre du refus de
  projet par rapport au `PUT`, requête mixte sur une pièce, bouton à champs tous désactivés, message à pluriel,
  point d'accroche de TVA-4.1, cycle écriture ↔ sentinelle, tests TDFN / non assujetti / rôle différé / scission,
  `period_exposure_in_tx` laissée « inchangée » par 88-2. Q-82-2-5 (découpage). Statut laissé `drafted` : un finding
  au-dessus de LOW appelle une passe P2 (contexte frais, modèle différent).
