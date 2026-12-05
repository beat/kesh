# Story 81-6 : Solde de l'Epic 81

Status: drafted

**Epic** : 81 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-6-solde`,
partie de l'epic **après la fusion de 81-1b, 81-2b, 81-4a, 81-4b, 81-5a et 81-5b** (la solde se développe en
dernier). **Issue** : aucune (le `closes` éventuel est porté par la PR de l'epic). **Migration** : non.
**Dépend de** : toutes les stories de l'epic. **Plafond** : 4 issues de dette (fichier d'epic, § *Story de solde*) :
quatre points, un par issue de dette, plafond tenu.

**Modules touchés** : `kesh-core` (`vat_codes.rs`), `kesh-api` (module `routes/`, test `textes_coherents.rs`),
`frontend` (écran des codes, assistant partagé), `kesh-i18n` (famille de clés), documentation (`docs/`).
Aucune migration, aucune route, aucun changement de contrat de l'API hors le refus du chiffre 200 (AC-3).

## Story

En tant que **mainteneur**, je veux **solder la dette que les stories de l'Epic 81 ont laissée** (un chiffre de
formulaire admis à tort, deux doublons de code, un nom d'epic incohérent), afin de **livrer l'epic sans reliquat
évitable** et de ne pas reporter ces points d'epic en epic.

**Ce que cette story ne fait pas** : aucune fonction nouvelle ; aucune des issues du § *Hors périmètre* ; aucun
changement de comportement des routes (point 3 : même code, même message d'erreur).

## Contexte

Quatre points de dette, nés de revues de l'epic. L'existant est établi au code ; **les lignes citées pour le point 1
valent à la branche de 81-1b** (non encore fusionnée à la rédaction de cette fiche) : T0 les relit sur l'epic
d'alors.

### Existant, lu au code

**Point 1 — le chiffre 200.**
- `crates/kesh-core/src/accounting/vat_codes.rs:67-75` : `VatCodeKind::form_boxes()` admet `200` pour `sale`
  (`&[200, 205, 220, 221, 225, 230, 280]`). `valider_code` (`:299-310`) refuse tout chiffre hors de cette liste
  (`FormBoxNotAllowed`) ; la table de commentaire de `valider_code` (`:290`) et le test
  `vente_sans_taux_interdit_la_categorie` (`:639`, boucle sur `[200, 220, …]`) citent 200.
- `:507-508` : `CHIFFRES_COUVERTS` omet déjà 200 (« total que le rapport calcule ») ; le jeu suisse ne le porte pas.
- Conception § 3.1 et `droit-tva.md` § 9.2 : le chiffre 200 est un **total calculé** du décompte, qu'aucune ligne
  ne porte.
- Écran (branche 81-1b) : `frontend/src/lib/features/vat-codes/vat-codes.rules.ts:32` (`{ kind: 'sale', formBox:
  200, … }`) et `:54` (`CHIFFRES_NON_PROPOSES = [200]`), repris par `ruleOf`/`availableFormBoxes` (`:76-82`) ;
  `vat-codes-labels.ts:41` (`200: ['200', 'Total des contre-prestations']`) ; tests `vat-codes.rules.test.ts:18-24`,
  `vat-codes-labels.test.ts:47-57` (« quinze chiffres, 200 compris »), `VatCodeDialog.test.ts:142` et `:255-258`
  (« valeur courante : 200 posé par l'API reste montré »).
- Gardes miroir (`crates/kesh-api/tests/textes_coherents.rs`, branche 81-1b) : G31 (`:4837`, `:4980`) égale
  `VAT_CODE_RULES` et `CHIFFRES_NON_PROPOSES` à `form_boxes()` ; G32 (`:4838`, `:5120-5150`) égale les tables de
  libellés aux ensembles fermés, dont les chiffres de `form_boxes()` — la clé `vat-codes-box-…` du 200 existe dans
  les quatre catalogues.

**Point 2 — libellés des méthodes, traduits deux fois.**
- Écran des réglages : `frontend/src/lib/features/vat-settings/vat-settings-labels.ts:84-93` (`methodLabel`, clés
  `vat-settings-method-effective|net-tax-rate|flat-rate`, catalogue `fr-CH/messages.ftl:5016-5018`) ; emploi
  `VatSettingsScreen.svelte:141`, `:546`.
- Écran des codes (branche 81-1b) : `vat-codes-labels.ts:66-69` (`methodLabel`, table `VAT_CODE_METHOD_LABELS`, clés
  `vat-codes-method-…`, catalogue `:5031-5033`). **Les textes divergent** : « Taux forfaitaires » (codes) contre
  « Taux forfaitaire » (réglages).
- Gardes : `i18n-keys.test.ts` (déclarations de famille `'vat-codes-method-'` aux lignes `1572`, `1659`, `1758` de la
  branche 81-1b ; la famille `vat-settings-method-` n'y a pas de garde propre) ; G32 (`textes_coherents.rs:5139`).
- Patron : `frontend/src/lib/shared/utils/vat-category-label.ts` (81-1b), hors de `lib/features/` parce que
  `lint-i18n-ownership.js` n'admet, dans un dossier de feature à tiret, que les clés qui portent son nom.

**Point 3 — `begin`/`commit` recopiés.** Quatre copies identiques de deux fonctions de transaction (message
d'erreur `begin tx: …` / `commit tx: …`, `AppError::Internal`) : `routes/mcp_prompts.rs:427-441`,
`routes/mcp_keys.rs:228-242`, `routes/vat_settings.rs:416-430`, `routes/vat_codes.rs:405-419` (81-1a). Seules les
signatures diffèrent par la qualification des types (`sqlx::Transaction<'static, sqlx::MySql>` ou imports ;
`commit` prend `Transaction<'_, MySql>` dans les deux routes TVA). Autres sites qui ouvrent une transaction en
ligne (`state.pool.begin()` : `company_dunning_settings.rs:62`, `invoice_pdf_service.rs:242`, `bank_accounts.rs`,
`onboarding.rs`, `admin.rs`, avec des messages ou des conversions d'erreur différents) : **hors périmètre**, un
changement de message d'erreur n'étant pas « sans changement de comportement ».

**Point 4 — nom de l'epic.** Occurrences de « Epic TVA-1 » et `tva1-…` hors code : `docs/api-external.md` (19 fois
« Epic TVA-1 », dont le tableau des routes, les notes ¹ᶜ et ¹ᵈ, le tableau d'erreurs) ;
`docs/migrations-idempotence-audit.md` (2 « Epic TVA-1 », `tva1-1a`, `tva1-3`, lignes `123-124` et notes) ;
`docs/MULTI-TENANT-SCOPING-PATTERNS.md` (`tva1-1a` ×3, `tva1-3` ×1). Les commentaires de code, les en-têtes de
migration (P8 : un fichier appliqué ne se modifie pas, pas même un commentaire), les catalogues (commentaires) et
les tests citent aussi `tva1-…` : **historique laissé tel quel**.

## Acceptance Criteria

### Point 1 — le chiffre 200

**AC-1 — Le serveur refuse 200.** `VatCodeKind::form_boxes()` de `sale` devient `[205, 220, 221, 225, 230, 280]` ;
`valider_code` refuse un code `sale` de chiffre 200 par `FormBoxNotAllowed` (`400`, même code d'erreur et même
message que tout chiffre non admis). Le commentaire de `form_boxes()`, la table de `valider_code`, les tests
(boucles sur `[220, 221, …]` sans 200 ; test neuf : 200 refusé, avec et sans catégorie) et le test d'API
`vat_codes_e2e.rs` (`POST` et `PUT` d'un code de chiffre 200 : `400`) suivent. Le jeu suisse n'est pas touché.

**AC-2 — L'écran n'a plus à cacher 200.** `VAT_CODE_RULES` perd la ligne du 200 ; `CHIFFRES_NON_PROPOSES`
(`vat-codes.rules.ts`) et son emploi dans `availableFormBoxes` sont supprimés **s'ils ne servent plus** (T0 le
vérifie : s'ils n'avaient que le 200 pour valeur, ils disparaissent, avec leur en-tête, leur test et la ligne
`OUVERTURE_NON_PROPOSES` de G31 ; sinon la liste garde son rôle et perd seulement le 200). La table de libellés des
chiffres perd 200 et sa clé `vat-codes-box-…` des quatre catalogues. La « valeur courante hors tableau » reste
montrée par le dialogue (comportement existant : un chiffre posé par l'API s'affiche) : le test
« valeur courante : 200 » devient « valeur courante : un chiffre hors tableau », sur un autre chiffre fictif.

**AC-3 — Les gardes suivent, sans perdre leur sens.** G31 et G32 sont adaptées : les ensembles de chiffres
attendus sont ceux de `form_boxes()` sans 200 ; une sonde négative (le 200 rajouté à `form_boxes()` ou à l'écran
fait rougir la garde) est jouée une fois à la main et déclarée au Change Log. `sitesTotal` de `i18n-keys.test.ts`
est **recompté depuis la source**, non fusionné.

**AC-4 — Les données existantes.** L'Epic 81 n'étant pas publié (aucune installation ne porte de code de chiffre
200 posé par l'écran, qui ne le proposait pas), **aucune migration** ni aucune reprise. Un code de chiffre 200 posé
par l'API pendant le développement reste lisible ; sa modification est refusée tant que le chiffre n'est pas
changé. Choix C-6-1. Une note de l'API (`docs/api-external.md`, rubrique des codes TVA) dit les chiffres admis par
genre, 200 absent, avec la raison (total calculé).

### Point 2 — libellés des méthodes

**AC-5 — Une famille partagée.** `frontend/src/lib/shared/utils/vat-method-label.ts` exporte `vatMethodLabel(method:
string): string` (clé `vat-method-<méthode en tirets>` — `effective`, `net-tax-rate`, `flat-rate` —, repli
français, méthode brute si inconnue) et la table `VAT_METHOD_LABELS`, sur le patron de `vat-category-label.ts`
(en-tête sur la place hors `lib/features/`). Les `methodLabel` de `vat-settings-labels.ts` et de `vat-codes-labels.ts`
sont supprimés ; leurs appelants (`VatSettingsScreen.svelte`, écran des codes, tests) emploient l'assistant. Les
clés `vat-settings-method-*` et `vat-codes-method-*` sont supprimées des quatre catalogues et la famille
`vat-method-` ajoutée aux quatre (trois clés chacune).

**AC-6 — Gardes recomptées.** `i18n-keys.test.ts` : les déclarations des familles `vat-codes-method-` sont
remplacées par `vat-method-` (clés attendues, cardinal `Object.keys(VAT_METHOD_LABELS).length`, fichier propriétaire
`lib/shared/utils/vat-method-label.ts`) ; `sitesTotal` recompté. G32 perd sa table des méthodes (deux tables
restent) et **une garde de même forme égale `VAT_METHOD_LABELS` à `VatMethod::ALL`** et à ses clés des quatre
catalogues (numéro libre au moment du développement, lu dans `textes_coherents.rs`). Le `data-testid` des cases à
cocher du dialogue (`vat-codes-method-<m>`) ne change pas (ce n'est pas une clé).

**AC-7 — Le texte retenu.** Les libellés sont ceux des réglages : « Méthode effective », « Taux de la dette
fiscale nette (TDFN) », « Taux forfaitaire » (singulier : nom de la méthode), dans les quatre langues ; la
divergence « Taux forfaitaires » de l'écran des codes disparaît. Choix C-6-2. Les captures et tests E2E qui lisent
le libellé pluriel sont mis à jour.

### Point 3 — transaction

**AC-8 — Un utilitaire.** Un module `crates/kesh-api/src/routes/tx.rs` (`pub(crate) mod tx` dans `routes/mod.rs`)
porte `begin(state: &AppState) -> Result<Transaction<'static, MySql>, AppError>` et `commit(tx: Transaction<'_,
MySql>) -> Result<(), AppError>`, **messages d'erreur identiques** (`begin tx: …`, `commit tx: …`,
`AppError::Internal`), documentés (`///`). Les quatre routes (`mcp_prompts`, `mcp_keys`, `vat_settings`,
`vat_codes`) l'emploient et perdent leurs copies. Aucun test de comportement ne change ; un test unitaire du module
vérifie la forme des messages (via une fonction pure de construction du message, ou par `AppError` rendu sur un pool
fermé si le patron du dépôt l'admet : T0 en décide).

**AC-9 — Rien d'autre ne bouge.** Les sites à `state.pool.begin()` en ligne (liste de l'existant) ne sont pas
touchés. `cargo fmt`, `clippy -D warnings` verts ; les suites `mcp_*_e2e`, `vat_settings_e2e`, `vat_codes_e2e`
passent sans modification de test.

### Point 4 — nom de l'epic

**AC-10 — Un seul nom.** Dans `docs/api-external.md`, `docs/migrations-idempotence-audit.md` et
`docs/MULTI-TENANT-SCOPING-PATTERNS.md` : « Epic TVA-1 » devient « Epic 81 » (« depuis la release de l'Epic 81 »),
`tva1-N[x]` devient « Story 81-N[x] ». Le numéro de version des nouveautés de `docs/api-external.md` n'est **pas**
posé (il se pose à la release). Aucune migration, aucun commentaire de code, aucun catalogue n'est modifié (P8 et
historique). Contrôle : `grep -nEi "epic tva-?1|tva1-[0-9]" docs/api-external.md docs/migrations-idempotence-audit.md
docs/MULTI-TENANT-SCOPING-PATTERNS.md` ne rend rien ; les tests qui lisent ces fichiers (garde de l'audit
d'idempotence, compteurs) restent verts.

### Traçage

**AC-11 — Issues du hors-périmètre.** Les points ci-dessous s'ouvrent en issues (ou sont demandés à
l'orchestrateur, l'agent n'ayant pas d'accès GitHub), numéros au Change Log ; **ils ne comptent pas dans le plafond
de 4** (ils ne sont pas absorbés) :
1. paramètres de requête inconnus ignorés en silence (routes TVA) ;
2. séparateurs `_` acceptés dans les montants ;
3. fenêtre de course du gel des champs structurants d'un code ;
4. course d'un changement de réglage TVA ;
5. Q-3-3 (changement d'`org_type` d'une société avec une année en taux forfaitaire) ;
6. Q-3-4 (collectivités publiques et fondations non modélisées) ;
7. numéro de version des nouveautés de `docs/api-external.md` (à la release, non une issue si la release le fait).

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [ ] **T0 — Étape 0** : sur l'epic d'alors, relire au code chaque ligne citée ; relever les `form_box`, méthodes et
  `begin`/`commit` ajoutés par 81-1b, 81-2b, 81-4a/b, 81-5a/b (un site neuf employant les copies, ou `200`, entre
  dans la tâche) ; recompter les occurrences du point 4 ; écart déclaré au Change Log, ligne lue citée.
- [ ] **T1 — Point 1, serveur** (AC-1, AC-4) : tests rouges (200 refusé, boucles), puis `vat_codes.rs`, test d'API,
  note d'API.
- [ ] **T2 — Point 1, écran et gardes** (AC-2, AC-3) : tests Vitest rouges, puis règles, libellés, catalogues,
  G31/G32 ; sonde négative à la main.
- [ ] **T3 — Point 2** (AC-5 à AC-7) : tests de l'assistant, puis assistant, remplacement des appelants, catalogues
  ×4, gardes, `sitesTotal` recompté.
- [ ] **T4 — Point 3** (AC-8, AC-9) : test du module, puis `routes/tx.rs` et les quatre routes.
- [ ] **T5 — Point 4** (AC-10) : remplacements par l'outil d'édition ; contrôle par `grep`.
- [ ] **T6 — Traçage** (AC-11).
- [ ] **T7 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-core` et `kesh-api`),
  gate frontend, E2E partiel des specs des codes TVA et des réglages TVA ; ne déclarer que ce qui a tourné, avec
  ses chiffres. Captures : les libellés des méthodes aux deux écrans (contrôle visible modifié).

## Dev Notes

- **Pièges.** (1) `lint-i18n-ownership.js` : la famille `vat-method-` ne peut vivre que dans un fichier hors d'un
  dossier de feature à tiret. (2) Un test Rust lit `vat-settings-labels.ts` (G28) et `vat-codes-labels.ts` (G32)
  par un extracteur de forme imposée : retirer `methodLabel` ne doit pas casser la forme des tables qui restent
  (une entrée par ligne, aucun commentaire dans le bloc). (3) `sitesTotal` se recompte, ne se fusionne pas.
  (4) Retirer 200 de `form_boxes()` change le résultat de `FormBoxNotAllowed` pour ce chiffre : le message du
  refus nomme le chiffre et le genre, il reste juste. (5) Une garde qui cite 200 en dur (liste d'attendus)
  rougit : c'est voulu, la corriger plutôt que l'assouplir.
- **Documentation.** Manuel utilisateur (écran des codes) : vérifier qu'il ne cite pas le chiffre 200 ni « Taux
  forfaitaires » ; `.tex` seul, aucun PDF. Pas de `CHANGELOG.md`.
- **Revue.** Passe sur le périmètre complet (quatre points, modules distincts mais corrections mécaniques) ;
  prompt versionné à côté de la fiche si une passe ciblée est jouée.

## Notes de version

- **Codes TVA** : le chiffre 200 du formulaire (total des contre-prestations) n'est plus admis pour un code de
  vente : c'est un total que le décompte calcule. API : `POST` et `PUT /vat-codes` refusent ce chiffre en `400`.
- Libellé de la méthode « Taux forfaitaire » harmonisé entre *Paramètres → TVA* et *Paramètres → Codes TVA*.

## Questions produit

Aucune (le point 1 suit la conception § 3.1).

## Choix pour le registre (C-6-k, à reporter par union dans `epic-81-choix-autonomes.md`)

- **C-6-1** — Retrait du 200 sans migration ni reprise : l'epic n'est pas publié et l'écran ne proposait pas ce
  chiffre. Alternative : migration qui efface ou réécrit les lignes de 200 (écartée : aucune base publiée n'en
  porte ; une migration pour un cas hypothétique ajoute du risque P7/P8). Réversible (une ligne de `form_boxes()`).
- **C-6-2** — Libellé de méthode : « Taux forfaitaire » (singulier) partout, texte des réglages. Alternative : le
  pluriel des codes ; écartée, la méthode porte un nom. Réversible (textes).
- **C-6-3** — `routes/tx.rs` ne couvre que les quatre routes à copies identiques ; les sites en ligne aux messages
  différents restent, pour ne changer aucun message. Alternative : tout unifier (écartée : changement de
  comportement observable). Réversible.
- **C-6-4** — Le nom « Epic 81 » s'applique à `docs/MULTI-TENANT-SCOPING-PATTERNS.md` aussi (même défaut que les
  deux fichiers nommés). Réversible.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche écrite (statut `drafted`), existant établi au code de la branche de l'epic (81-1a, 81-2a,
  81-3, main v0.24.1) et, pour le point 1 et la moitié du point 2, de la branche de 81-1b ; validation à lancer.
