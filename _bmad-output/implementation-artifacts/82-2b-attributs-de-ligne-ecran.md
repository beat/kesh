# Story 82-2b : Le geste « attributs de ligne », écran — « Modifier les attributs » sur la fiche d'écriture, et le manuel

Status: drafted

<!-- Fille de 82-2 (découpée le 2026-12-05 à la validation P2, décision de l'orchestrateur C-82-0-4, qui tranche
     Q-82-2-5) : l'écran (bouton et dialogue de la fiche d'écriture), son i18n, ses tests Vitest, son E2E partiel, ses
     captures, et le manuel utilisateur. Le serveur est à 82-2a. Contexte commun, choix communs C-82-2-1 à C-82-2-16 et
     correspondance des AC : fiche mère `82-2-attributs-de-ligne.md`. Les lignes citées valent à `4b904e8f6` pour la
     branche de l'epic et à `816e77980` pour `epic/tva-8-gels` ; elles se relisent à T0. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 7.2, § 7.3, § 12 (ligne TVA-2.2).
**Fiche mère** : `82-2-attributs-de-ligne.md` (statut `split`). **Branche** : `story/82-2b-attributs-de-ligne-ecran`,
partie de `epic/82-saisie-recodage`. **Issues** : aucune (`refs` seulement si une issue naît en cours de route ; aucun
mot-clé de fermeture). **Migration** : **aucune**. **Type** : aucun changement du contrat de l'API (consomme la route
de 82-2a), release `c`.

**Modules touchés (règle de splitting préventif) : deux** — `frontend` (bouton, dialogue, client, types, tests),
`kesh-i18n` (libellés de l'écran, quatre catalogues). Aucun crate Rust de code modifié.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`.** T0 relit au code ce que la fiche en attend ; tout écart s'écrit au Change Log avant la
première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-2a** (serveur du geste) | tout | `PATCH /api/v1/journal-entries/{id}/line-attributes` (AC-1 de sa fiche : corps à trois états par champ, `version`, `acknowledgeClosedPeriods`), réponse `JournalEntryResponse` avec `warnings` (AC-2), codes `409 LINE_ATTRIBUTES_CLOSED_PERIOD` et `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` avec `details { entryCount, fiscalYears, lockedThrough }` (AC-5), refus de propriété et de réévaluation (AC-3, pas 4 et 5), messages serveur `error-line-attributes-*` | fiche **`drafted`** |
| **88-2** (le plus strict l'emporte) | tout | projection `editPermission` du `GET /journal-entries/{id}` (AC-6 de sa fiche : `amounts`, `vatAttributes`, `otherAttributes`, chacun `{ verdict: allowed \| needsAcknowledgement \| refused, cause }`, `crates/kesh-api/src/routes/journal_entries.rs:287-303` sur `epic/tva-8-gels`) ; `modificationBlockedBy` (`:258-265`) ; `freezeCauseLabel` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17`) | **done** sur `epic/tva-8-gels` ; ni dans `main`, ni dans la branche de l'epic |
| **81-5a** (formulaire et fiche de l'écriture codée) | tout | module à runes `frontend/src/lib/features/journal-entries/vat-entry.svelte.ts` et les cellules TVA de ligne du formulaire, client `proposeVatCode` (feature `vat-codes`), `vat-entry-warnings.ts` ; colonne TVA de la fiche (`[id]/+page.svelte`, AC-10 de sa fiche) | fiche **`drafted`** |
| **81-1b** (écran des codes) | tout | feature `frontend/src/lib/features/vat-codes/` (types, `listVatCodes`) pour la liste des codes du dialogue | code **en revue** (fiche `review`) |

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie** (Administrateur ou Comptable),
je veux **un bouton « Modifier les attributs » sur la fiche d'une écriture que le formulaire ne peut plus modifier**
(période verrouillée, exercice clos, montants gelés, écriture de pièce), qui ouvre un dialogue où je corrige le code
TVA, le rôle, le groupe, la base, le projet et le libellé — les montants restant visibles et intouchables —,
afin de **corriger un attribut sans attendre l'écran de recodage par lots** (82-3), et de trouver la marche à suivre
dans le manuel.

## Contexte

Voir la fiche mère (§ Contexte) et l'AC-1 à l'AC-5 de 82-2a. L'écran **conseille, le serveur tranche** : un bouton
offert à tort ne laisse jamais passer un geste refusé, il mène à un refus du serveur, affiché par message.

## Acceptance Criteria

**AC-1 — Écran : « Modifier les attributs » sur la fiche d'écriture** (C-82-2-9 de la mère ; AC-11 de la mère).
- **Où** : fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, dans le bloc des actions
  (`{#if entry && canWrite && !editing}`, `:530`), un bouton « Modifier les attributs », offert quand **le `PUT` ne
  couvre pas le besoin** — `entry.modifiable` faux **ou** `editPermission.amounts.verdict` différent de `allowed` — **et**
  qu'**au moins un champ du dialogue soit modifiable** (un verdict `vatAttributes` ou `otherAttributes` non `refused`
  **et**, pour `otherAttributes` seul, une écriture sans garde de propriété : sinon le dialogue s'ouvrirait entièrement
  désactivé, test), et que l'écriture n'est pas une réévaluation. Quand le `PUT` est offert, le formulaire existant
  (81-5a) reste le chemin (pas deux boutons pour le même effet).
- **D'où l'écran tire la garde de propriété et la réévaluation** *(validation P2)* : `modificationBlockedBy` ne porte
  qu'**un** motif, le premier dans l'ordre du serveur (`FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `IS_A_REVERSAL`,
  `ALREADY_REVERSED`, `OWNED_BY_*`, `MATCHED_BANK_TRANSACTION`, `DETACHED_SUPPLIER_SETTLEMENT`,
  `ENTRY_IS_FX_REVALUATION`, `ACCOUNT_FROZEN_FULL`, `PERIOD_LOCKED`, `ENTRY_LETTERED` — doc du champ,
  `routes/journal_entries.rs:258-265` sur `epic/tva-8-gels`) : sur une écriture de pièce d'un exercice clos, il vaut
  `FISCAL_YEAR_CLOSED` et tait la pièce. L'écran **ne s'y fie donc pas seul** : la garde de propriété se lit aussi sur
  `reversalBlockedBy` (motifs de contre-passation, calculés **sans** les gels : toute valeur autre que
  `ACCOUNT_ARCHIVED` est une garde de propriété, celle-là même que `modification_guard` retient, `journal_entries.rs:1637-1640`),
  et sur `modificationBlockedBy` ∈ {`OWNED_BY_*`, `IS_A_REVERSAL`, `ALREADY_REVERSED`, `MATCHED_BANK_TRANSACTION`,
  `DETACHED_SUPPLIER_SETTLEMENT`} ; la réévaluation, sur `modificationBlockedBy` = `ENTRY_IS_FX_REVALUATION`. T0 relit
  le calcul de `reversalBlockedBy`. **Limite écrite** : une réévaluation d'un exercice clos ou d'une période verrouillée
  n'est pas reconnue à l'écran (aucun champ ne la porte alors, et l'API ne s'élargit pas pour elle) ; le bouton s'offre,
  et le serveur la refuse (`409 ENTRY_IS_FX_REVALUATION`), message affiché dans le dialogue. Plus généralement, tout refus
  du serveur (`409 ENTRY_NOT_MODIFIABLE`, `ENTRY_IS_REVERSED`, `ENTRY_IS_FX_REVALUATION`, `OPTIMISTIC_LOCK_CONFLICT`,
  `400` de TVA avec `details.line` = rang de la ligne dans l'écriture) s'affiche par son message dans le dialogue, sans
  le fermer. Tests Vitest : écriture de facture d'un exercice clos (libellé et projet désactivés, TVA désactivée par le
  verdict) ; écriture de pièce d'une période verrouillée (TVA active, libellé et projet désactivés) ; refus `409`
  affiché.
- **Le dialogue** `frontend/src/lib/features/journal-entries/LineAttributesDialog.svelte` : les lignes (compte, débit,
  crédit **en lecture seule**), et par ligne les cellules TVA **de 81-5a** (code, rôle, groupe, base ; module
  `vat-entry.svelte.ts` et proposition `proposeVatCode` réemployés, non recopiés) et le projet ; le libellé de
  l'écriture. Les champs se désactivent selon `editPermission` : TVA si `vatAttributes` est `refused`, libellé et
  projet si `otherAttributes` est `refused` ou si l'écriture porte une garde de propriété (ci-dessus) : phrase « Le
  libellé d'une écriture de pièce ne se change pas ; son projet se change depuis la pièce, quand elle l'offre ».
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
- **i18n** : quatre catalogues (`crates/kesh-i18n/locales/*/messages.ftl`), clés de l'écran au préfixe
  **`journal-entries-line-attributes-`** — le préfixe du **dossier** `features/journal-entries/` qu'exige
  `lint-i18n-ownership` (les clés `journal-entry-…` de ce dossier sont des violations connues,
  `frontend/scripts/lint-i18n-ownership.js:62-66` ; patron de 81-5a, `journal-entries-vat-warning-`) *(validation P2)* ;
  un seul repli `i18nMsg` par clé égal à la valeur fr-CH (gardes `i18n-un-repli-par-cle.test.ts`,
  `lint-i18n-ownership`), **`sitesTotal`** de `i18n-keys.test.ts` recompté depuis la source après la fusion. Les messages
  d'erreur du serveur (`error-line-attributes-*`) sont ceux de 82-2a, non recopiés.
- **Tests Vitest** : visibilité du bouton (modifiable sans gel : absent ; verrou de période : présent ; gel complet :
  absent ; gel des montants : présent ; Consultation : absent ; pièce d'un exercice clos : absent — TVA refusée, autres
  attributs gardés), champs désactivés par verdict et par garde, diff envoyé, parcours d'accusé (409 puis renvoi), 403
  affiché, refus du serveur affiché.
- **E2E partiel** (Playwright) : sur une écriture d'une période verrouillée, l'Administrateur change le code d'une ligne
  et confirme : la fiche montre le nouveau code, la `version` a augmenté, les montants sont inchangés ; un Comptable voit
  la phrase et ne peut pas envoyer.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : la fiche avec le bouton, le
  dialogue sans gel, sous gel des montants, sous exercice clos (TVA désactivée), la confirmation d'accusé, le refus
  `403` d'un Comptable — jointes au Dev Agent Record et au prompt de la revue de code.

**AC-2 — Manuel utilisateur FR** (AC-12 de la mère). `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` :
une sous-section « Modifier les attributs d'une écriture » — ce qui change (code TVA, rôle, groupe, base déclarée,
projet, libellé), ce qui ne change pas (montants, comptes, date), quand le bouton apparaît, la table des gels (renvoi à
la section des gels de l'Epic 88), l'accusé de l'Administrateur, les écritures de pièce (TVA oui ; libellé non ; projet
depuis la pièce quand elle l'offre, aujourd'hui la facture client) ; renvoi depuis `tracabilite-journal-d-audit.tex`
pour l'action d'audit `journal_entry.line_attributes_changed` (82-2a, AC-8). Le **PDF n'est pas commité** dans la
branche (règle des fichiers communs) : il se régénère à la release ; la revue contrôle le `.tex` et, à la release, le
PDF aplati (`pdftotext … | tr '\n' ' '`).

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** : 82-2a fusionnée (route, codes, forme des refus) ;
  88-2 (`editPermission`, `modificationBlockedBy`, `reversalBlockedBy` et leur calcul, `freezeCauseLabel`) ; 81-5a
  (`vat-entry.svelte.ts`, cellules TVA, `proposeVatCode`, `vat-entry-warnings.ts`) ; 81-1b (`features/vat-codes/`).
  Relire les lignes citées. Écarts au Change Log, ligne lue citée.
- [ ] **T1 — Client et types** (AC-1) : `patchLineAttributes`, types, test du client.
- [ ] **T2 — Dialogue et bouton** (AC-1) : tests Vitest rouges d'abord, puis le dialogue et le bouton ; i18n quatre
  catalogues.
- [ ] **T3 — E2E partiel et captures** (AC-1).
- [ ] **T4 — Manuel** (AC-2).
- [ ] **T5 — Gates** : frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel de la story ;
  `gate-ci` et E2E complet à la fin de l'epic. Propagation : après chaque correctif, greper le symptôme
  (`line-attributes`, `LINE_ATTRIBUTES_`, `journal-entries-line-attributes-`) sur code, fiche, i18n (quatre locales) et
  manuel.

## Dev Notes

- **Écran** : actions de la fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:530-540` ; dialogue
  d'accusé `frontend/src/lib/features/projects/ProjectReassignDialog.svelte:75-84`.
- **Projection 88-2** (`epic/tva-8-gels`) : `EditPermissionResponse` et `GestureVerdictResponse`
  (`crates/kesh-api/src/routes/journal_entries.rs:287`, `:299`), verdicts `allowed` / `needsAcknowledgement` / `refused` ;
  `reversalBlockedBy` (même structure de détail, `:246`, premier motif de `reversal_blockers`, `services/ecritures.rs:264-265`) ; `modificationBlockedBy` (`:265`).
- **Garde de propriété au serveur** : `modification_guard` (`crates/kesh-db/src/repositories/journal_entries.rs:1629`)
  retient le premier motif de contre-passation autre que `AccountArchived` (`:1637-1640`), puis le règlement détaché.
- **i18n** : `frontend/scripts/lint-i18n-ownership.js` (préfixe du dossier) ; `sitesTotal` recompté après fusion.
- Revue de code : le prompt de chaque passe nomme le manuel (`.tex`, puis le PDF à la release) et les captures ; passes
  complètes en rotation de modèles, passe ciblée en fin de boucle ; une boucle ne se clôt que sur une passe sans finding
  au-dessus de LOW.

## Notes de version

*(S'assemble avec celle de 82-2a.)* Sur la fiche d'une écriture que le formulaire ne peut plus modifier, un bouton
**Modifier les attributs** corrige le code TVA, le rôle, le groupe, la base, le projet et le libellé, sans toucher aux
montants ; un Administrateur confirme pour une écriture d'une période verrouillée ou d'un exercice clos.

## Choix autonomes et questions produit

Les choix communs **C-82-2-1 à C-82-2-16** et les questions **Q-82-2-1 à Q-82-2-5** sont à la fiche mère et valent pour
cette fille.

### Choix

- **C-82-2-20** *(validation P2)* — **Garde de propriété lue aussi sur `reversalBlockedBy`**, réévaluation lue sur
  `modificationBlockedBy` seul, avec la limite écrite (AC-1) ; pas de champ de réponse neuf. Contexte :
  `modificationBlockedBy` ne porte qu'un motif. Alternative : un champ additif au `GET` du détail (p. ex. la garde de
  propriété et la réévaluation séparées des gels) — élargirait 82-2a et la projection de 88-2 pour un cas où le serveur
  refuse de toute façon proprement. Réversible : un champ additif pourra s'ajouter si la limite gêne.

### Questions produit

(aucune propre à cette fille)

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — **Fiche créée par découpage** de la fiche mère 82-2 à la validation P2 (décision de l'orchestrateur
  C-82-0-4, qui tranche Q-82-2-5) : AC-11 de la mère (devenu AC-1) et AC-12 (devenu AC-2), T5 et T6 de la mère ; deux
  modules (`frontend`, `kesh-i18n`). L'historique des passes P0 et P1 est au Change Log de la mère.
- 2026-12-05 — **Validation P2** (passe complète, contexte frais, sur la mère puis cette fille ; rapport
  `82-2-validate-p2.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** avant remédiation. MEDIUM (origine) : l'écran tirait la
  garde de propriété et la réévaluation de `modificationBlockedBy`, qui ne porte qu'un motif, le premier (exercice clos
  avant la pièce, `routes/journal_entries.rs:258-265` sur `epic/tva-8-gels`) → lecture aussi de `reversalBlockedBy`,
  limite écrite pour la réévaluation, refus du serveur affiché dans le dialogue, tests (C-82-2-20). LOW remédiés :
  préfixe i18n `journal-entries-line-attributes-` (garde `lint-i18n-ownership`) ; état de 81-1b (`review`, non
  `drafted`). Statut laissé `drafted` : un MEDIUM appelle une passe P3.
