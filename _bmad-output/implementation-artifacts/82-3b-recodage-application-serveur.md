# Story 82-3b : Recodage — les lignes sans code, proposées puis recodées par lots (serveur)

Status: drafted

<!-- Fille de `82-3-recodage-defauts-application.md` (mère `split`, 2026-12-05, choix C-82-3-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `e23b2671d`. Les lignes citées valent à `e23b2671d` pour la branche de l'epic, à `816e77980` pour
     `epic/tva-8-gels` et à `d8b50bd2a` pour `story/tva1-4a-ligne-codee-schema` ; elles se relisent à T0. Statut
     `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principes 1, 3, 4, 6), § 1.3 (ordre de proposition, groupes), § 7.2, § 7.3, § 8 (points 2 et 4,
et « le recodage refuse ce que refusent les gels »), § 9.2 (ligne TVA-2 : « route de recodage »), § 11 (risques 5, 7, 8),
§ 12 ligne TVA-2.3. **Branche** : `story/82-3b-recodage-application-serveur`, partie de `epic/82-saisie-recodage`.
**Issues** : aucune (`refs` seulement si une issue naît en cours de route ; aucun mot-clé de fermeture). **Migration** :
**aucune**. **Type** : ajout au contrat de l'API (deux routes neuves), release `c`.

**Modules touchés (crates Rust et paquets npm) : quatre** — `kesh-core` (première année assujettie réglée, attribution
des groupes, classement d'une ligne candidate : fonctions pures), `kesh-db` (lecture paginée des lignes sans code, faits
de gel d'écran en lot, orchestration du lot), `kesh-api` (deux routes, registres, documentation), `kesh-i18n` (messages
serveur). L'écran est la fille 82-3c. Sous la borne : **pas de découpage** de plus.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`** (directement, ou par la fusion de leur branche d'epic). T0 relit au code ce que la fiche en
attend ; tout écart s'écrit au Change Log avant la première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-2** (geste « attributs de ligne ») | l'application (AC-5) | `crates/kesh-db/src/repositories/line_attributes.rs` : `apply_in_tx(tx, &Ctx { company_id, acteur, may_acknowledge, acknowledge }, &[EntryAttributesChange]) -> Result<Vec<AppliedEntry>, LineAttributesError>` (AC-9 de sa fiche : l'appelant ouvre la transaction et prend la sentinelle **une fois** ; la fonction verrouille, juge les gels par `edit_permission` sur `Gesture::VatAttributes`, applique les contrôles de 81-4b à l'écriture après modification, écrit **en place**, audite `journal_entry.line_attributes_changed`) ; `Change<LineVat>` à trois états ; refus `LineAttributesClosedPeriod(_AdminOnly)` (AC-5) ; `version` incrémentée par écriture qui change (AC-7) ; inscription au `REGISTRE` de `journal_frozen_inventory.rs` (AC-10) | fiche **`drafted`** |
| **81-4a** (ligne codée, schéma) | tout | colonnes `journal_entry_lines.vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` (contraintes `chk_jel_vat_all_or_none`, `chk_jel_vat_group` 1-999) ; `LineVat`, `VatLineRole::Base` ; `accounts.default_vat_code_id` ; `AccountRole::is_vat_account` (AC-1 à AC-4 de sa fiche) | code **en revue**, non fusionnée |
| **81-4b** (proposition, contrôles) | tout | `vat_lines::proposer_code(EntreeProposition) -> Proposition { code_id, source }` (AC-2 : défaut actif et valide pour la méthode, sinon son équivalent, non assujetti → seulement un défaut hors champ ou `sale` sans catégorie) ; `vat_lines::controler_lignes(lignes, statut, codes, codes_avant, taux) -> Result<Vec<AvertissementTva>, RefusTva>` (AC-2, AC-4, AC-5) ; `CodeLu`, `LigneACoder`, `RefusTva`, `CodeRefusTva`, `AvertissementTva` ; la lecture des comptes étendue (rôle, type) | fiche **`drafted`** |
| **81-3** (réglages par année) | tout | `vat_settings::load_for_company` (`crates/kesh-db/src/repositories/vat_settings.rs:31`) ; `statut_a_la_date` et `couverture` (`crates/kesh-core/src/accounting/vat_settings.rs:469`, `:339`) | **fusionnée** (`done`) |
| **81-2a** (taux à la date) | contrôles à blanc (AC-3) | `vat_rates::find_for_category_at_date` (`crates/kesh-db/src/repositories/vat_rates.rs:226`), seul accès daté aux taux | **fusionnée** |
| **81-1a** (codes) | tout | `vat_codes::list_by_company` (`crates/kesh-db/src/repositories/vat_codes.rs:53`), `list_equivalences_by_company` (`:73`) | **fusionnée** (`done`) |
| **88-2** (le plus strict l'emporte) | verdicts d'écran (AC-3) | `freezes::{gels_from_facts, edit_permission, Gesture::VatAttributes, GelFacts, EtatEcriture}` (`crates/kesh-core/src/accounting/freezes.rs:157`, `:406`, `:461`, `:479`, `:488` sur `epic/tva-8-gels`) ; `screen_freeze_facts` (`crates/kesh-db/src/repositories/journal_entries.rs:1926`, même branche : faits **sans verrou**, en `Lecture::Conseil`) ; `GestureVerdictResponse` et `FreezeCauseResponse` (`crates/kesh-api/src/routes/journal_entries.rs:299`, `:309`, même branche) | **done** sur `epic/tva-8-gels`, ni dans `main` ni dans la branche de l'epic |
| **82-3a** (défauts des comptes) | **non exigée** | les défauts se posent aussi par le `PUT` d'un compte (81-4a, 81-5b) ; 82-3a ne fait qu'aider à les poser | fiche **`drafted`** |

**Si 82-2 ou l'Epic 88 manquent au démarrage** : on **attend** — la story ne réécrit ni le geste ni la décision des gels
(C-82-0-1 du registre). La lecture (AC-2, AC-3) dépend de 88-2 pour ses verdicts ; elle ne se livre pas sans eux.

## Story

En tant qu'**Administrateur ou Comptable d'une société assujettie**, je veux **choisir une période (à partir de la
première année assujettie réglée) et des comptes**, voir **les lignes sans code TVA** de ces écritures avec **le code
que Kesh propose** (défaut du compte, ou son équivalent pour la méthode de l'année) et **ce qui empêcherait de les
recoder**, puis **confirmer par lots**, afin que **les écritures passées avant le codage — factures, avoirs et factures
fournisseur validées comprises — portent leur code** et comptent au décompte tiré du grand livre (TVA-3), sans
qu'aucun code ne soit posé sans ma confirmation ni qu'un gel soit contourné.

## Contexte

- **Conception § 8, point 2** : « sur une période choisie (à partir de la première année assujettie réglée) et des
  comptes choisis, Kesh liste les lignes sans code et le code qu'il propose, en tenant compte des équivalences de
  méthode. La confirmation applique le lot par le geste du § 7.3. » **Point 4** : les documents déjà validés se
  recodent **par leurs écritures**, de la même façon (le code sur leurs **lignes de document** n'existe qu'en TVA-5, qui
  ajoute `invoice_lines.vat_code_id` : hors de cette story, C-82-3b-9). « Le recodage refuse ce que refusent les gels
  (§ 7.2) ». **§ 11, risque 8** : « lots bornés, une transaction par lot, l'audit, et un aperçu avant d'appliquer ».
  **§ 11, risque 7** : la concordance se borne aux années assujetties réglées — d'où la borne basse.
- **Le geste existe (82-2)** : `line_attributes::apply_in_tx` juge **et** écrit, gels et contrôles de TVA compris. Cette
  story **ne réécrit aucun contrôle** : elle **lit** (liste, proposition, aperçu des verdicts et des contrôles, à blanc)
  et **appelle** le geste (C-82-2-2 de 82-2 : « 82-3 ouvre sa propre route de lot et fixe la borne »).
- **Les gels, ce que la liste montre** (table de 88-2, geste `VatAttributes`) : exercice clos ou exercice postérieur
  clos → **refusé** (« rouvrez l'exercice ») ; gel complet d'un compte de l'écriture → **refusé** ; verrou de période →
  **avec accusé de l'Administrateur** ; gel des montants → **permis** ; écriture de réévaluation de change → **refusée**
  (82-2, AC-3 pas 4). Une ligne d'une écriture refusée est montrée, **non sélectionnable**, avec sa cause.
- **Le patron du lot** : `CLAUDE.md` § *Pattern batch — FailedProposal per-proposal* ; points de sauvegarde par élément
  dans une transaction (`crates/kesh-api/src/routes/reconciliation.rs:2236-2237`, `accept_batch` `:2192` ;
  `crates/kesh-db/src/repositories/grouped_settlements.rs:45`, `:437`, et sa fonction `refuse` : un `ROLLBACK TO
  SAVEPOINT` en échec remonte en erreur, jamais en refus).
- **Paire contre-passée** (82-2, Q-82-2-3) : recoder une écriture sans sa contre-passation laisse deux codes différents.
  Le geste ne l'impose pas ; la liste **nomme le partenaire** et l'écran les sélectionne ensemble (82-3c).

## Acceptance Criteria

**AC-1 — Fonctions pures (`kesh-core`).**
- `vat_settings::premiere_annee_assujettie_reglee(inscriptions: &[Inscription], annees: &[ReglageAnnee]) -> Option<i32>`
  (`crates/kesh-core/src/accounting/vat_settings.rs`, à côté de `couverture`, `:339`) : la plus petite année réglée
  dont `couverture(inscriptions, année)` n'est pas `None` ; aucune → `None`. Tests : aucune année ; année réglée sans
  inscription ; inscription commencée en cours d'année ; deux années, la première non couverte.
- Module neuf `crates/kesh-core/src/accounting/vat_recoding.rs` :
  - `attribuer_groupes(existantes: &[LigneCodee { code_id, group }], nouvelles: &[(line_id, code_id)]) ->
    Result<Vec<(line_id, i16)>, DepassementGroupes>` : pour chaque code, le **plus petit groupe** déjà porté dans
    l'écriture par une ligne de ce code (base ou TVA) ; sinon un groupe neuf, `max(groupes de l'écriture et déjà
    attribués) + 1`, à partir de 1 ; deux lignes neuves du même code partagent leur groupe (conception § 1.3 : « deux
    bases au même code partagent une ligne de TVA, deux codes en ont deux ») ; au-delà de 999 → `Err`. Tests : écriture
    sans code ; deux codes ; un code déjà présent en TVA seule (groupe repris) ; un code présent dans deux groupes
    (le plus petit) ; dépassement.
  - `classer_candidate(proposition: Proposition, statut: &StatutTva) -> Option<RaisonSansProposition>` :
    `NoDefault` (compte sans défaut), `NotAssessed` (date non assujettie et défaut imposable : 81-4b ne le propose pas),
    `DefaultNotValid` (défaut inactif ou non valide pour la méthode, sans équivalent valide). Tests par cas.

**AC-2 — La lecture : `GET /api/v1/vat-recoding/lines`.** Administrateur et Comptable (`comptable_routes`,
`crates/kesh-api/src/lib.rs:651`), clés d'API `read-write` admises, `read-only` et Consultation → `403` (régime des
routes d'écriture des écritures, comme `PATCH …/line-attributes` de 82-2). Paramètres :

| Paramètre | Sens |
|---|---|
| `from`, `to` (exigés, `AAAA-MM-JJ`) | bornes **incluses** de `entry_date` ; analysées à la main puis bornées par `dates_recues::borner` (`crates/kesh-api/src/dates_recues.rs:55`) ; `from > to` → `400 VALIDATION_ERROR` nommant `to` |
| `accountIds` (facultatif, entiers séparés par des virgules, 200 au plus) | comptes choisis ; **absent** = les comptes de la société qui portent un défaut (`default_vat_code_id IS NOT NULL`) ; un compte d'une autre société ou inconnu → `400 VALIDATION_ERROR` nommant `accountIds` ; un compte de TVA cité → `400 VALIDATION_ERROR` (ses lignes relèvent de l'appariement, 82-4) |
| `cursor` (facultatif) | curseur opaque rendu par la page précédente (`nextCursor`) ; mal formé → `400 VALIDATION_ERROR` |
| `limit` (facultatif, 1-200, défaut 50) | écritures par page |

- **Borne basse** : `firstAssessedYear` = `premiere_annee_assujettie_reglee` sur `load_for_company` ; `from` antérieur au
  1er janvier de cette année → `400 VALIDATION_ERROR` nommant `from`, `details.firstAssessedYear` (message
  `error-vat-recoding-before-first-year`). **Aucune année** → `200` avec `firstAssessedYear: null`, `entries: []` et
  `totals.linesWithoutCode: 0` (l'écran dit « réglez d'abord une année de TVA » ; C-82-3b-2).
- **Lignes candidates** : `vat_code_id IS NULL`, écriture de la société datée dans `[from, to]`, compte dans la sélection,
  compte **hors comptes de TVA**. **Écritures listées** : celles qui portent au moins une candidate, triées par
  (`entry_date`, `id`) croissants, paginées par curseur (`nextCursor` `null` à la dernière page) ; index
  `idx_journal_entries_company_date` (`crates/kesh-db/migrations/20260412000001_journal_entries.sql:33`).
- **Réponse** :

```json
{
  "firstAssessedYear": 2024,
  "totals": { "linesWithoutCode": 1834 },
  "entries": [
    { "entryId": 812, "entryNumber": 41, "entryDate": "2024-03-04", "journal": "Achats", "description": "…",
      "version": 2, "reversesEntryId": null, "reversedByEntryId": 950,
      "vatAttributes": { "verdict": "allowed", "cause": null },
      "fxRevaluation": false,
      "lines": [
        { "lineId": 2301, "lineOrder": 1, "accountId": 60, "accountNumber": "4000", "debit": "100.00", "credit": "0.00",
          "vat": null, "candidate": true,
          "proposal": { "vatCodeId": 12, "source": "account", "group": 1 } },
        { "lineId": 2302, "lineOrder": 2, "accountId": 5, "accountNumber": "1020", "debit": "0.00", "credit": "100.00",
          "vat": null, "candidate": false }
      ],
      "check": { "warnings": [] }
    }
  ],
  "nextCursor": "MjAyNC0wMy0wNDo4MTI"
}
```

  - `totals.linesWithoutCode` : nombre de candidates du **filtre entier** (un `COUNT`), non de la page ;
  - chaque écriture rend **toutes ses lignes** (contexte de l'aperçu), `candidate` marquant celles du filtre ; `vat` =
    l'attribut actuel, **dans la forme de `JournalEntryLineResponse` de 81-4a** (omis quand la ligne n'en porte pas,
    selon cette forme relue à T0 ; l'exemple ci-dessus l'écrit `null` pour la lisibilité) ;
  - `proposal` (candidates seulement) : `vatCodeId` et `source` (`account` | `equivalence`) de
    `proposer_code(EntreeProposition { saisi: None, article: None, defaut: le défaut du compte, equivalences, statut à
    la date de l'écriture })` ; `group` = `attribuer_groupes` sur les codes proposés de l'écriture ; sans proposition :
    `{ "vatCodeId": null, "reason": "NO_DEFAULT" | "NOT_ASSESSED" | "DEFAULT_NOT_VALID" }` ;
  - `reversesEntryId` / `reversedByEntryId` : la paire contre-passée (`journal_entries.reverses_entry_id`,
    `crates/kesh-db/src/entities/journal_entry.rs:144`), l'un et l'autre lus **même hors de la page** ;
  - `vatAttributes` : le verdict du geste `VatAttributes` (`allowed`, `needsAcknowledgement`, `refused`) et sa cause,
    **forme `GestureVerdictResponse` de 88-2 réemployée** (code d'écran, libellé non traduit, `details`) ;
  - `fxRevaluation` : `true` pour une écriture de réévaluation (`has_revaluation_line`,
    `crates/kesh-db/src/repositories/journal_entries.rs:139`) — refusée par le geste quel que soit l'attribut ;
  - `check` (AC-3) : `{ "warnings": [ … ] }` ou `{ "refusal": { "code": "VAT_…", "line": n, "group": g } }`.
- Tests e2e (`crates/kesh-api/tests/vat_recoding_e2e.rs`) : filtre par période et par comptes ; comptes par défaut
  (absents) ; compte de TVA cité → `400` ; lignes déjà codées absentes ; ligne d'un compte de TVA jamais candidate ;
  pagination (deux pages, curseur, dernière page) ; borne basse (`400`, `details.firstAssessedYear`) ; société sans
  année (`200` vide) ; proposition par défaut et par équivalence (année réglée en TDFN où l'équivalent du défaut est
  un code de vente valide pour la TDFN, créé avec son équivalence par l'API de 81-1a, sans dépendre des activités de
  TVA-6) ; date non assujettie (inscription commencée en juillet : ligne de mars `NOT_ASSESSED`, défaut hors champ proposé) ;
  facture validée (son écriture listée, ses lignes de produit candidates) ; paire contre-passée nommée ; multi-société
  (aucune écriture, ligne ni compte d'une autre société, `accountIds` étranger → `400`).

**AC-3 — L'aperçu : verdicts des gels et contrôles à blanc.**
- **Gels** : les faits d'écran se lisent **sans verrou**, dans la **transaction de lecture** de la route (instantané
  unique), par une fonction **en lot** `screen_freeze_facts_many(conn, company_id, entry_ids) -> HashMap<i64,
  (GelFacts, NaiveDate, Vec<i64>)>` écrite dans `journal_entries.rs` à côté de `screen_freeze_facts` (`:1926` sur la
  branche de l'Epic 88), qui est **réécrite sur elle** (DRY, une seule lecture des faits d'écran ; ses consommateurs
  — `modification_state`, la projection `editPermission` — inchangés, leurs tests verts sans retouche). Requêtes en
  nombre **borné** pour une page (exercices de la page, exercice postérieur clos par exercice distinct, borne des livres
  une fois, bornes des comptes de toutes les lignes en une lecture `freeze_bounds_in_tx(…, Lecture::Conseil)`), non une
  série par écriture : test structurel (compteur de requêtes, ou revue nommée au prompt). Puis, par écriture,
  `edit_permission(&gels_from_facts(&faits, EtatEcriture { date, account_ids }))` → verdict de `Gesture::VatAttributes`.
  **L'écran conseille, le geste tranche** : le verdict de la liste ne vaut que conseil ; l'application rejuge sous verrou
  (82-2).
- **Contrôles de TVA à blanc** : pour une écriture **non refusée** qui porte au moins une proposition, l'écriture
  **après** pose des codes proposés (rôle `base`, groupes de l'AC-1) passe par `vat_lines::controler_lignes` (81-4b),
  avec le statut à la date (`statut_a_la_date`, réglages lus **une fois** par la page), les codes de la société (lus
  une fois, `CodeLu`), `codes_avant` = codes de l'écriture avant, les taux par catégorie à la date
  (`find_for_category_at_date`, **mémorisés** par couple catégorie-date dans la page). Refus → `check.refusal`
  (code de 81-4b, rang de la ligne dans l'écriture) ; sinon `check.warnings`. **Aucune écriture** en base, aucun audit.
- La page entière se lit dans **une** transaction de lecture (patron des lectures d'écran de 88-2, « une transaction,
  pas une connexion »).
- Tests : chaque cause de la table (exercice clos → `refused` `FISCAL_YEAR_CLOSED` ; postérieur clos ; gel complet ;
  verrou → `needsAcknowledgement` ; gel des montants → `allowed`) ; réévaluation ; un refus à blanc (code de vente au
  débit d'une charge : défaut de vente posé sur un compte de charge, refus rang de 81-4b) ; un avertissement (écriture
  avec ligne de TVA dont le montant s'écarte : `VAT_AMOUNT_DEVIATION` quand le groupe repris lie la base proposée à une
  ligne de TVA déjà codée) ; une page de 200 écritures sans croissance du nombre de requêtes par écriture.

**AC-4 — L'application : `POST /api/v1/vat-recoding/apply`.** Mêmes rôles et clés que l'AC-2. Corps :

```json
{
  "entries": [
    { "entryId": 812, "version": 2, "lines": [ { "lineId": 2301, "vatCodeId": 12 } ] },
    { "entryId": 950, "version": 1, "lines": [ { "lineId": 2702, "vatCodeId": 12 } ] }
  ],
  "acknowledgeClosedPeriods": false
}
```

- `vatCodeId` **exigé** pour chaque ligne : le code proposé (accepter) ou un autre (corriger) ; une ligne non envoyée
  n'est pas touchée (laisser sans code). Rôle **`base`** posé par le serveur, groupe **attribué par le serveur**
  (`attribuer_groupes` sur l'état **verrouillé**) : le client n'envoie ni rôle ni groupe (C-82-3b-4).
- Refus de forme, **avant toute lecture**, `400 VALIDATION_ERROR` : `entries` absent ou vide ; plus de
  **`MAX_RECODING_ENTRIES` = 200** écritures ou plus de **`MAX_RECODING_LINES` = 1000** lignes au total (constantes
  nommées, C-82-3b-5) ; `entryId` en double ; `lineId` en double (dans tout le lot) ; écriture sans ligne ; champ
  absent ou non entier. `acknowledgeClosedPeriods` facultatif (défaut `false`).
- **Traitement** — une transaction ; la sentinelle de société prise **une fois** (`lock_company_sentinel_in_tx`,
  `crates/kesh-db/src/repositories/project_reassignment.rs:93`, comme l'exige `apply_in_tx`) ; les écritures **triées
  par `entryId` croissant** ; pour chacune, `SAVEPOINT sp_<entryId>`, puis, dans une fonction de dépôt
  `vat_recoding::apply_entry_in_tx` (module neuf `crates/kesh-db/src/repositories/vat_recoding.rs`) :
  1. écriture et lignes **`FOR UPDATE`** dans l'ordre du patron (`lock_entries_and_lines_in_tx`, `:149`, ou la lecture
     verrouillée que 82-2 en a tirée — relue à T0, réemployée, non recopiée) ; absente ou d'une autre société →
     élément refusé `NOT_FOUND` ;
  2. `version` différente → `OPTIMISTIC_LOCK_CONFLICT` (avant tout jugement : l'aperçu est périmé) ;
  3. date antérieure au 1er janvier de la première année assujettie réglée (relue dans la transaction) →
     `VAT_RECODING_BEFORE_FIRST_YEAR` (`details.firstAssessedYear`) ;
  4. chaque `lineId` : ligne de l'écriture, sinon `VALIDATION_ERROR` (`details.lineId`) ; **déjà codée** →
     `VAT_RECODING_LINE_ALREADY_CODED` (`details.lineId` ; défense en profondeur : la `version` l'attrape d'ordinaire) ;
  5. groupes par `attribuer_groupes` (dépassement → `VAT_RECODING_TOO_MANY_GROUPS`) ;
  6. `line_attributes::apply_in_tx(tx, &ctx, &[EntryAttributesChange { entry_id, version, description: None, lines:
     [{ line_id, vat: Change::Set(LineVat { code_id, role: Base, group, base_amount: None }), project_id:
     Change::Unchanged }] }])` — **une** écriture par appel : gels (`VatAttributes`), accusé, contrôles de 81-4b,
     `UPDATE` en place, audit, tout y est jugé ; son refus devient l'élément refusé.
  Un refus d'élément : `ROLLBACK TO SAVEPOINT sp_<entryId>` puis l'écriture suivante ; **les autres ne sont pas
  annulées**. Succès : `RELEASE SAVEPOINT` (ou laissé, relu à T0 dans le patron).
- **L'accusé** (régime de 82-2, AC-5) : `may_acknowledge` = Administrateur **en session** (pas de clé d'API) ; une écriture
  d'une période verrouillée sans accusé → élément refusé `LINE_ATTRIBUTES_CLOSED_PERIOD` (Administrateur) ou
  `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` (autre auteur), `details` de `ClosedPeriodExposure` ; avec accusé,
  appliquée. L'accusé se donne **pour le lot** (un booléen), il ne vaut que pour les écritures qui l'exigent.
- **Erreurs globales seulement** (patron batch de `CLAUDE.md`) : `401`, `403`, `400` de forme (y compris la borne),
  `500`. Un **interblocage** annule toute la transaction : la route est rejouée en entier (`retry_app_on_deadlock`,
  `crates/kesh-api/src/retry.rs:40`), la `version` rendant le rejeu sûr ; un `ROLLBACK TO SAVEPOINT` en échec (1305)
  remonte en `500`, jamais en refus d'élément. `DbError::Invariant` (dont `VatReturnFiled` inerte, 82-2 AC-4) → erreur
  globale.
- **Réponse** `200` :

```json
{
  "accepted": [ { "entryId": 812, "version": 3, "lines": [ { "lineId": 2301, "vatCodeId": 12, "group": 1 } ],
                  "warnings": [] } ],
  "failed": [ { "entryId": 950, "errorCode": "FISCAL_YEAR_CLOSED", "details": null } ]
}
```

  `FailedRecoding { entry_id, error_code, details }` : identifiant métier, `errorCode` = `DbError::error_code` du refus
  (constante, jamais un message interpolé), `details` structuré — pris à la **même** source que la réponse d'erreur
  unitaire de 82-2 pour ce code (une fonction de détails partagée, extraite de la traduction de `kesh-api/src/errors.rs`
  si elle n'existe pas ; aucune table recopiée ; C-82-3b-6). `warnings` : ceux de 81-4b pour l'écriture (forme de 82-2,
  AC-2), omis quand vides.
- **Audit** : celui du geste, **une entrée `journal_entry.line_attributes_changed` par écriture recodée**, écrite par
  `apply_in_tx` avant le `COMMIT`, effacée avec le point de sauvegarde pour une écriture refusée. Aucune action neuve
  (C-82-3b-7).
- Tests e2e : lot de trois écritures, la deuxième dans un exercice clos → deux recodées (codes, rôles `base`, groupes,
  `version` + 1, audit), la deuxième dans `failed`, intacte ; version périmée ; ligne déjà codée ; ligne d'une autre
  écriture ; date avant la borne ; période verrouillée (Administrateur en session sans accusé → `failed`
  `LINE_ATTRIBUTES_CLOSED_PERIOD` ; avec accusé → recodée ; Comptable → `…_ADMIN_ONLY` ; Administrateur par clé →
  `…_ADMIN_ONLY`) ; gel complet → `ACCOUNT_FROZEN` ; gel des montants → recodée ; refus de 81-4b (code d'une autre
  société → `VAT_CODE_NOT_FOUND` ; code de vente au débit d'une charge) ; correction (un autre code que la proposition) ;
  facture validée recodée (ses montants, son lettrage, ses identifiants de ligne inchangés) ; paire contre-passée
  dans le même lot ; groupe repris d'une ligne de TVA déjà codée ; 201 écritures / 1001 lignes / doublons → `400` ;
  Consultation et clé `read-only` → `403` ; multi-société (écriture d'une autre société → `failed` `NOT_FOUND`, aucune
  fuite de ses données) ; **rien d'écrit** pour un élément refusé (version, `updated_at`, lignes, audit).

**AC-5 — Inventaires, registres, documentation.**
- **Inventaire clos des écrivains** (`crates/kesh-api/tests/journal_frozen_inventory.rs`, Epic 88) : la story **n'écrit
  aucun `UPDATE journal_entry_lines` ni `UPDATE journal_entries`** de son cru ; elle appelle `apply_in_tx`. Si 82-2 l'a
  inscrite `Gardee`, rien à ajouter ; si elle l'a inscrite `GardeeParAppelants`, la route de cette story s'ajoute à
  son inventaire par appelant (T0). Un test de dépôt prouve que le refus du gel **s'exécute** par ce chemin (gel
  complet → `failed` `ACCOUNT_FROZEN`, rien d'écrit).
- **Registre des routes** (`crates/kesh-api/tests/audit_route_registry.rs`) : `("get", "vat_recoding::list_lines", …)`
  (lecture) et `("post", "vat_recoding::apply", Traced, Rejouee)` (noms à confirmer ; patron des lignes
  `journal_entries::*`, `:588`).
- **`dates_recues_garde.rs`** : la route de lecture reçoit deux dates (`from`, `to`) : elles s'inscrivent à la garde
  (patron du `GET /vat-settings/status` de 81-3), bornées par `dates_recues::borner`.
- `admin_pat_denied_e2e.rs` : aucune entrée (routes du Comptable).
- **Pattern 5** (`docs/MULTI-TENANT-SCOPING-PATTERNS.md`, table « Where This Applies ») : la séquence de l'application
  (sentinelle, écritures par `id` croissant, celle de `apply_in_tx`) s'y ajoute.
- **`docs/api-external.md`** : section « Recoder les écritures sans code TVA — `GET /api/v1/vat-recoding/lines`,
  `POST /api/v1/vat-recoding/apply` » (borne basse, filtre, proposition et équivalences, toutes les lignes et
  `candidate`, verdict des gels et contrôles à blanc « conseil, non garantie », pagination, forme du lot, rôle `base` et
  groupe attribués par le serveur, accusé, `{ accepted, failed }` et codes par élément, audit par écriture, ce que la
  route ne fait pas : lignes des comptes de TVA (82-4), lignes de document (TVA-5), exercice clos) ; tableau des codes
  d'erreur (§ 10) : `VAT_RECODING_BEFORE_FIRST_YEAR`, `VAT_RECODING_LINE_ALREADY_CODED`, `VAT_RECODING_TOO_MANY_GROUPS` ;
  paragraphe « Interblocages » : la route s'ajoute aux routes rejouées.
- **Serveur MCP** : inchangé (lecture seule, aucun outil d'écriture ; C-82-2-12).

**AC-6 — i18n serveur.** Messages (`crates/kesh-i18n/locales/*/messages.ftl`, quatre locales) : `error-vat-recoding-before-first-year`
(argument : l'année), `error-vat-recoding-line-already-coded`, `error-vat-recoding-too-many-groups` ; les codes d'élément
qui n'ont pas de réponse d'erreur unitaire en ont une pour l'écran (82-3c les traduit côté client depuis le code).

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** (aucune ligne de code avant) : 82-2 fusionnée
  (`apply_in_tx`, `Ctx`, `EntryAttributesChange`, `Change`, `LineAttributesError`, statut au `REGISTRE` de l'inventaire,
  lecture verrouillée des lignes, fonction de détails des refus) ; 81-4a et 81-4b fusionnées (`LineVat`, `proposer_code`
  et sa forme d'entrée, `controler_lignes`, `CodeLu`, forme de `JournalEntryLineResponse.vat`) ; Epic 88 fusionné
  (`screen_freeze_facts`, `freeze_bounds_in_tx`, `GestureVerdictResponse`) ; 81-3 (`load_for_company`, `couverture`).
  Relire les lignes citées et la libération des points de sauvegarde dans `reconciliation.rs`. Écarts au Change Log,
  ligne lue citée. Si 82-2 ou l'Epic 88 manquent : **attendre**.
- [ ] **T1 — Fonctions pures** (AC-1) : tests rouges d'abord.
- [ ] **T2 — Lecture** (AC-2) : requête des candidates, `COUNT`, curseur, paires, proposition ; tests e2e.
- [ ] **T3 — Aperçu** (AC-3) : `screen_freeze_facts_many` et la réécriture de `screen_freeze_facts` sur elle (tests 88-2
  verts sans retouche), contrôles à blanc, taux mémorisés ; tests.
- [ ] **T4 — Application** (AC-4) : `vat_recoding::apply_entry_in_tx`, route, points de sauvegarde, rejeu, détails des
  refus partagés ; tests e2e (dont « rien d'écrit » par refus).
- [ ] **T5 — Registres, i18n, documentation** (AC-5, AC-6).
- [ ] **T6 — Gates** : par story, nextest (gate complet : dépôts de `kesh-db` touchés, ciblage interdit en boucle) ; le
  frontend n'est pas touché (vérifier `npm run check` et `lint-i18n-ownership` si des clés serveur se lisent côté
  client) ; `gate-ci` et E2E complet à la fin de l'epic. Base de gate remise à zéro avant tout gate complet.
  Propagation après chaque correctif : greper `vat-recoding`, `VAT_RECODING_`, `MAX_RECODING_`, les valeurs `200` et
  `1000` dans les fichiers de la story, `screen_freeze_facts` sur code, fiche, i18n et `docs/api-external.md`.

## Dev Notes

### L'existant, lu au code

- **Réglages** (branche de l'epic) : `load_for_company` `crates/kesh-db/src/repositories/vat_settings.rs:31`,
  `status_at_on` `:82` (deux requêtes par date : la page ne l'appelle pas par écriture, elle charge une fois et juge par
  `statut_a_la_date`, `crates/kesh-core/src/accounting/vat_settings.rs:469`) ; `couverture` `:339`.
- **Codes** : `list_by_company` `crates/kesh-db/src/repositories/vat_codes.rs:53`, `list_equivalences_by_company` `:73`,
  `find_by_id_for_company` `:108`.
- **Taux** : `find_for_category_at_date` `crates/kesh-db/src/repositories/vat_rates.rs:226`.
- **Écritures** : `has_revaluation_line` `crates/kesh-db/src/repositories/journal_entries.rs:139` ; `reverses_entry_id`
  `crates/kesh-db/src/entities/journal_entry.rs:144` ; `MAX_LINES_PER_ENTRY` = 500
  (`crates/kesh-api/src/routes/journal_entries.rs:496`) : un lot de 1000 lignes tient au moins deux écritures pleines.
- **Patron du geste** : `crates/kesh-db/src/repositories/project_reassignment.rs` (`lock_company_sentinel_in_tx` `:93`,
  `lock_entries_and_lines_in_tx` `:149`).
- **Lot** : `accept_batch` `crates/kesh-api/src/routes/reconciliation.rs:2192`, points de sauvegarde `:2236-2237` ;
  `grouped_settlements.rs` `:45` (nom constant), `:437` (`savepoint`), fonction `refuse` (échec du retour au point de
  sauvegarde → `Err`).
- **Epic 88** (`epic/tva-8-gels`, `816e77980`) : `screen_freeze_facts` `crates/kesh-db/src/repositories/journal_entries.rs:1926`,
  `modification_state` (doc « une transaction, pas une connexion ») ; `freezes.rs` `Gesture` `:157`, `Gel::rank` `:214`,
  `edit_permission` `:406`, `GelFacts` `:461`, `gels_from_facts` `:488` ; `EditPermissionResponse`,
  `GestureVerdictResponse`, `FreezeCauseResponse` `crates/kesh-api/src/routes/journal_entries.rs:287`, `:299`, `:309`.
- **Routes** : `comptable_routes` `crates/kesh-api/src/lib.rs:651` ; `dates_recues::borner` `crates/kesh-api/src/dates_recues.rs:55`.

### Pièges

- **Ne rien juger deux fois** : la décision des gels est `edit_permission`, les contrôles de TVA sont ceux de 81-4b, le
  geste est `apply_in_tx`. La lecture **conseille** avec les mêmes fonctions ; l'application **tranche** par le geste.
- **Ne pas recoder les lignes des comptes de TVA** : elles relèvent de l'appariement (82-4). Une base codée ici peut être
  liée plus tard à une ligne de TVA par 82-4 : le groupe attribué ici est celui que 82-4 reprendra (groupe par code).
- **N+1 requêtes** : charger les réglages, codes, équivalences et défauts **une fois** par requête ; faits de gel en
  lot ; taux mémorisés.
- **Point de sauvegarde et interblocage** : InnoDB annule la transaction entière sur un interblocage ; le `ROLLBACK TO
  SAVEPOINT` qui suit échoue (1305) : c'est une erreur globale, rejouée, jamais un refus d'élément.
- **L'accusé par clé d'API** : jamais (`may_acknowledge` exige la session), même pour un Administrateur.
- **Les montants ne changent pas** : le geste l'assure ; un test d'égalité avant / après (82-2, AC-7) s'étend au lot.

### Fichiers communs (avec d'autres stories ou epics)

- `crates/kesh-db/src/repositories/journal_entries.rs` (`screen_freeze_facts`, propriété de l'Epic 88) : la fonction en
  lot s'ajoute, la fonction unitaire se réécrit sur elle sans changer son contrat — à dire au responsable de l'Epic 88
  s'il y travaille encore.
- `crates/kesh-core/src/accounting/vat_settings.rs` (81-3, fusionnée) : une fonction ajoutée.
- Registres (`audit_route_registry.rs`, `dates_recues_garde.rs`, `journal_frozen_inventory.rs`), catalogues i18n,
  `docs/api-external.md` : un bloc par story, compteurs recomptés après la fusion.

### References

- Conception § 0, § 1.3, § 7.2, § 7.3, § 8, § 9.2, § 11 (risques 5, 7, 8), § 12 TVA-2.3.
- Fiches : 82-2 (AC-1 à AC-10, C-82-2-2, Q-82-2-3, Q-82-2-4), 81-4a (AC-1 à AC-4), 81-4b (AC-1 à AC-5), 81-3 (AC-9),
  88-2 (AC-1, AC-4 à AC-6) ; mère 82-3.
- `CLAUDE.md` § *Pattern batch*, § *Un appariement automatique propose*, § *Migration breaking policy* (aucune migration).

## Notes de version

*Ajout, sans migration.* **Recoder les écritures sans code TVA** : sur une période choisie à partir de la première
année de TVA réglée, et sur les comptes choisis (par défaut, ceux qui portent un code par défaut), Kesh liste les
lignes sans code avec le code qu'il propose — le défaut du compte, ou son équivalent pour la méthode de l'année — et dit
ce qui empêcherait de les recoder (exercice clos, compte gelé, période verrouillée à confirmer par un Administrateur).
Vous confirmez par lots ; chaque écriture recodée est tracée à l'audit, les montants ne changent pas, et les factures,
avoirs et factures fournisseur validées se recodent par leurs écritures. API : `GET /api/v1/vat-recoding/lines`,
`POST /api/v1/vat-recoding/apply` (lot de 200 écritures et 1000 lignes au plus, réponse `{ accepted, failed }`, clés
`read-write`).

## Choix autonomes et questions produit

### Choix

- **C-82-3b-1** — Deux routes neuves sous `/api/v1/vat-recoding/` (lecture paginée, application) plutôt qu'une route de
  lot sur `/journal-entries` : le recodage est une opération de TVA sur un filtre, non un geste sur une écriture.
- **C-82-3b-2** — Borne basse = 1er janvier de la **première année réglée couverte par une inscription** ; société sans
  telle année → `200` vide (`firstAssessedYear: null`), non une erreur : l'écran guide. Alternative : `409` — un état
  de la société n'est pas une erreur du client.
- **C-82-3b-3** — Comptes **par défaut** = ceux qui portent un code par défaut (sans eux, les lignes de banque et de
  bilan inonderaient la liste) ; un compte cité explicitement est listé même sans défaut (lignes « sans proposition »,
  codables à la main). Les comptes de TVA sont exclus (82-4).
- **C-82-3b-4** — Le serveur pose **`base`** et **attribue le groupe** (un groupe par code dans l'écriture, repris d'une
  ligne de ce code s'il en est) ; le client ne choisit qu'un code. Alternative : groupe envoyé par le client — deux
  sources du groupe, et un client pourrait lier une base au mauvais groupe.
- **C-82-3b-5** — Lot borné à **200 écritures et 1000 lignes** (un appel ≈ une page de l'écran à la taille maximale) ;
  pages de 50 écritures par défaut, 200 au plus.
- **C-82-3b-6** — **Patron batch** (`{ accepted, failed }`, un point de sauvegarde par écriture, une transaction par lot),
  non le tout-ou-rien de `apply_in_tx` sur un lot : une écriture gelée entre l'aperçu et la confirmation ne doit pas
  faire échouer les 199 autres. `apply_in_tx` est appelée **une écriture à la fois**, ce que sa signature permet.
  Conforme à `CLAUDE.md` § *Pattern batch* ; l'accusé, propre à chaque écriture exposée, devient un refus d'élément.
- **C-82-3b-7** — Aucune action d'audit neuve : l'entrée du geste par écriture (avant / après) est la trace. Alternative :
  une entrée de lot (période, comptes, nombres) — redondante ; à ajouter si le mainteneur la veut (Q-82-3b-2).
- **C-82-3b-8** — L'aperçu lit **toutes les lignes** de chaque écriture listée (contexte, contrôles à blanc sur
  l'écriture entière), `candidate` marquant celles du filtre.
- **C-82-3b-9** — Les **lignes de document** (`invoice_lines`, `credit_note_lines`, `supplier_invoice_lines`) ne reçoivent
  pas de code : la colonne n'existe qu'en TVA-5 (migration de cet epic-là). Conception § 8, point 4 : « le code s'y pose
  avec le recodage » — reporté à TVA-5, qui recopiera le code de l'écriture recodée (question au mainteneur Q-82-3b-1).
- **C-82-3b-10** — Le verdict et les contrôles de l'aperçu sont un **conseil** (lecture sans verrou) ; l'application
  rejuge sous verrou par le geste. Patron de `editPermission` (88-2).

### Questions produit

- **Q-82-3b-1** — **Lignes de document et TVA-5** : quand `invoice_lines.vat_code_id` naîtra, faudra-t-il recopier sur
  les lignes d'une facture déjà validée le code posé sur son écriture par ce recodage ? Proposé : oui, par TVA-5
  (5.x), d'après le compte et le taux de chaque ligne ; à inscrire à sa fiche.
- **Q-82-3b-2** — Une entrée d'audit **de lot** (qui, période, comptes, nombres recodés et refusés) en plus des entrées
  par écriture ? Proposé : non (C-82-3b-7).
- **Q-82-3b-3** — **Factures à plusieurs taux sur un même compte de produit** : la proposition vient du défaut du compte
  (taux normal) ; une écriture de facture dont une partie est au taux réduit reçoit la mauvaise proposition, que
  l'utilisateur corrige ligne par ligne (82-3c), et que l'appariement (82-4) révèlera (TVA ≠ base × taux). Proposé :
  s'en tenir là ; une proposition tirée du taux des lignes de la facture serait une règle de plus, à TVA-5.
- **Q-82-3b-4** — **Exercice clos** (82-2, Q-82-2-4) : ses lignes sont listées non recodables ; le recodage historique
  d'un exercice clos exige sa réouverture. Proposé : suivre la conception (§ 7.2).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-3 : six AC, quatre modules (pas de découpage
  de plus), dépendances 82-2 (fiche), 81-4a (en revue), 81-4b (fiche), 81-3, 81-2a, 81-1a (fusionnées), 88-2 (done sur sa
  branche, non fusionnée). Choix C-82-3b-1 à C-82-3b-10, questions Q-82-3b-1 à Q-82-3b-4. Statut `drafted`, validation à
  lancer.
