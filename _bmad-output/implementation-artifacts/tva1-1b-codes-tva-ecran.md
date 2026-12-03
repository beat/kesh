# Story tva1-1b : Codes TVA, écran, textes, manuel

Status: drafted

<!-- Fille de tva1-1 (découpe du 2026-12-03, règle de splitting préventif). Fiche autonome ; la mère
     `tva1-1-codes-tva.md` reste pour l'historique, statut `split`. -->

**Epic** : TVA-1 (fichier `_bmad-output/planning-artifacts/epic-tva-1-codes.md`). **Branche** :
`story/tva1-1b-codes-tva-ecran`, partie de `epic/tva-1-codes` **après la fusion de tva1-1a dans la branche de
l'epic**. **Issue** : refs #394 (le `closes` est porté par la PR de l'epic). **Migration** : non. **Dépend de** :
tva1-1a (API `/api/v1/vat-codes`, jeu suisse, clés de libellé `vat-code-std-…`). **Bloque** : tva1-3 (écran
*Paramètres → TVA* voisin, mêmes fichiers `settings/` et catalogues).

**Modules touchés (trois, borne respectée)** : `frontend`, `kesh-i18n` (messages de l'écran, bloc propre), manuels
(`docs/manual/fr/*.tex`, sans PDF) ; plus un test de `kesh-db` (G1, `vat_rates.rs`, lecture seule du manuel, aucun
code de production). **Aucune migration, aucune route.**

**Correspondance avec la mère `tva1-1-codes-tva.md`** : AC-16 mère → AC-1 ici ; AC-17 mère (messages de l'écran) →
AC-2 ici (les libellés du jeu sont à tva1-1a AC-18) ; AC-18 mère (manuels, test G1) → AC-3 ici (volet
`api-external.md` à tva1-1a AC-17) ; AC-20 mère → AC-4 ici.

## Story

En tant qu'**administrateur d'une société assujettie à la TVA**,
je veux **un écran *Paramètres → Codes TVA*** où je vois les codes, les complète, les désactive et installe le jeu
suisse d'un geste, et **un manuel qui me l'explique**,
afin d'**exploiter sans l'API** le référentiel que tva1-1a a posé (les trois régimes à 0 % distincts, #394).

**Ce que cette story ne fait pas** : aucune route ni règle de validation nouvelle (tout vient de tva1-1a) ; aucun
réglage par année (tva1-3) ; aucun code posé sur une ligne (tva1-4, tva1-5).

## Contexte

*Code TVA, `kind`, `form_box`, `rate_category`, méthodes, codes employés* : voir tva1-1a (Contexte, AC-2, AC-4,
AC-11). Principe : *un code n'est pas un taux* ; le code dit ce qu'est l'opération pour le formulaire, le taux en
découle à la date par la catégorie datée de `vat_rates`. L'écran n'invente aucune règle : il propose genre, chiffre et
catégorie selon la table de l'AC-4 de tva1-1a et montre le message du serveur à chaque refus.

## Acceptance Criteria

### Écran, textes

**AC-1 — Écran *Paramètres → Codes TVA*.** *(AC-16 de la mère.)* Route `frontend/src/routes/(app)/settings/vat-codes/`, réservée à
l'Administrateur (patron `settings/vat-rates/+page.ts`), feature `frontend/src/lib/features/vat-codes/` (types,
client API, validation). La page *Paramètres* porte une carte « Codes TVA » avec *Gérer*, à côté de la carte « Taux de
TVA » (`settings/+page.svelte:1266-1270`). L'écran :
- liste les codes groupés par genre (Ventes, Impôt préalable, Acquisitions, Hors champ, Corrections) : code, libellé
  (clé i18n résolue, texte libre sinon), chiffre du formulaire (ou « selon le taux »), catégorie de taux, méthodes,
  part déductible, état ; case *Afficher les codes inactifs* ;
- crée et modifie un code dans un dialogue (genre, chiffre, catégorie proposés selon le genre, conformément à l'AC-4 de tva1-1a, `valider_code`) ;
  méthodes en cases à cocher ; équivalences par méthode non couverte) ; les champs figés d'un code employé sont en
  lecture seule, avec la raison ;
- désactive et réactive ; supprime un code sans emploi, après confirmation ; le bouton *Supprimer* n'est pas offert
  pour un code employé ;
- offre *Installer le jeu suisse* : un dialogue de confirmation dit, en termes généraux, que l'action ajoute les codes
  et les taux 2018-2023 qui manquent sans rien modifier (tva1-1a n'a pas de route d'aperçu : la liste exacte ne se
  connaît qu'après), puis le compte rendu détaillé de la route (`codesInstalled`, `codesSkipped`, `ratesInstalled`,
  `ratesSkipped` avec `reason` : `exists` « déjà présent », `overlap` « un taux actif de la catégorie couvre déjà la
  période » — tva1-1a AC-8) ;
- montre le message du serveur à chaque refus (400, 409), et recharge au conflit de version.


**AC-2 — Messages de l'écran.** Clés i18n des quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`),
dans un bloc propre à la story, **distinct** du bloc des libellés du jeu de tva1-1a : genres, méthodes, chiffres du
formulaire, intitulés, boutons, avis et messages de l'écran, dont les deux raisons du compte rendu (`exists`,
`overlap`). **Repli Svelte du nombre de tables de l'export** : `frontend/src/routes/(app)/export/+page.svelte:76`
(repli de la clé `export-global-content-includes`) passe de « 31 tables » à « 33 tables » et gagne « codes TVA » dans
son énumération, comme le texte des catalogues, que tva1-1a corrige (AC-14 de tva1-1a, C-1-28). `npm run lint-i18n-ownership` vert ; `sitesTotal` de
`i18n-keys.test.ts` **recompté** depuis la source. *(Volet « messages » de l'AC-17 de la mère.)*

### Manuel

**AC-3 — Manuel et test G1.** *(Volet manuel de l'AC-18 de la mère ; le volet `docs/api-external.md` est à tva1-1a.)*
- `docs/manual/fr/user-manual.tex` : une section *Codes TVA* (ce qu'est un code, différence avec un taux, les trois
  régimes à 0 % et leur code, le jeu suisse et son installation, la règle des codes employés), et la mention des taux
  2018-2023 installés avec le jeu ; renvoi depuis la ligne `\textbf{Taux TVA}` (`:1704`) ;
- `docs/manual/fr/admin-manual.tex` : le paragraphe de mise à jour de la release dit que les sociétés existantes
  installent le jeu par l'action explicite, et que la mise à jour exige la sauvegarde complète (migration) ;
- le test **G1** `le_manuel_cite_les_taux_poses_par_kesh` (`crates/kesh-db/src/repositories/vat_rates.rs:387-421`),
  qui refuse aujourd'hui toute mention de 2.5 / 3.7 / 7.7 dans un manuel (`:406`), est adapté : il admet ces taux sur
  les seules lignes du passage qui les présente comme taux 2018-2023 (repère textuel nommé dans le test) et exige que
  ce passage cite les trois taux non nuls de `kesh_core::accounting::vat_codes::TAUX_SUISSES_2018_2023` (AC-7 de
  tva1-1a ; `kesh-db` dépend de `kesh-core`) ; toute autre occurrence reste refusée. Test
  d'abord : rouge sur le manuel modifié, puis adapté. ⚠️ Ce fichier est dans `kesh-db` : **nextest complète**
  obligatoire (consignes communes) ;
- **aucun PDF** commité (régénérés à la release).

### Recette

**AC-4 — Tests et recette visuelle.** *(AC-20 de la mère.)*
- E2E Playwright neuve `frontend/tests/e2e/vat-codes.spec.ts` : la société du préréglage `with-company` **ne porte
  pas** le jeu (`seed_accounting_company`, C-1-18 de tva1-1a) ; la spec l'installe d'abord par le bouton *Installer le
  jeu suisse* (compte rendu : vingt et un codes et quatre taux installés), puis l'écran le liste ; créer un code, le modifier, le désactiver, le supprimer ; un refus (code en double) affiché ; *Installer le
  jeu suisse* sur une société où un code a été supprimé : il revient, les autres sont « déjà présents » ; un
  Comptable est redirigé. Les specs `vat-rates.spec.ts` et `vat-rates-form.spec.ts` restent vertes (AC-12 de tva1-1a).
- Vitest : client API, validation du formulaire (règles de l'AC-4 côté écran), page.
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/tva11b/captures/`) : la carte de *Paramètres* ; la liste
  (actifs, puis inactifs affichés) ; le dialogue de création, genre `sale` puis `purchase` ; un refus ; le dialogue
  d'un code employé (champs figés) ; la confirmation de suppression ; le dialogue *Installer le jeu suisse* et son
  compte rendu.


## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [ ] **T0 — Étape 0** : tva1-1a fusionnée dans la branche de l'epic ; relire au code chaque ligne citée par cette
  fiche (elles valent à `fb291efc2`, hors apport de tva1-1a) ; écart déclaré au Change Log, ligne lue citée.
- [ ] **T1 — Écran** (AC-1, AC-2) : Vitest (client, validation, page), puis feature et route, carte de *Paramètres*,
  clés i18n ×4, `sitesTotal`.
- [ ] **T2 — Manuel et test G1** (AC-3) : test G1 adapté (rouge sur le manuel modifié), puis manuels.
- [ ] **T3 — E2E et captures** (AC-4).
- [ ] **T4 — Gates** (consignes communes) : nextest **complète** (le test G1 est dans `kesh-db`), gate frontend, E2E
  partiel (`vat-codes.spec.ts`, `vat-rates*.spec.ts`) ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

- **Écran des taux** : `frontend/src/routes/(app)/settings/vat-rates/` (`+page.ts` : redirection d'un non-administrateur ;
  `+page.svelte`, 456 lignes, patron du CRUD groupé par catégorie), feature `frontend/src/lib/features/vat-rates/`.
- **Carte de *Paramètres*** : `settings/+page.svelte:1266-1270` (carte « Taux de TVA »).
- **Test G1** : `crates/kesh-db/src/repositories/vat_rates.rs:387-421` (refus ligne `:406`).
- **API à consommer** (tva1-1a AC-10) : `GET/POST /vat-codes`, `PUT/DELETE /vat-codes/{id}`,
  `POST /vat-codes/swiss-set` ; représentation camelCase (`inUse`, `equivalences`, `methods`…), verrou optimiste
  `version`, refus `400`, `409 VAT_CODE_DUPLICATE`, `409 VAT_CODE_IN_USE`, `409 OPTIMISTIC_LOCK_CONFLICT`.
- **`GET /vat-rates`** (tva1-1a AC-12) ne rend plus les taux échus sans paramètre et gagne `?date=` (consommé par
  tva1-2, non par cet écran) ; l'écran *Taux de TVA* lit `?history=true` (`settings/vat-rates/+page.svelte:87`) et
  montre donc toujours les taux 2018-2023, libellés par leurs clés propres `product-vat-…-2018` (C-1-23).

### Décisions de conception propres à la story

Registre `_bmad-output/implementation-artifacts/epic-tva-1-choix-autonomes.md` : C-1-5 (libellés du jeu en clés i18n,
résolues par l'écran, texte libre sinon), C-1-14 (écran réservé à l'Administrateur, patron de *Taux de TVA*),
C-1-15 (la découpe).

### Pièges

- **Le test G1** rougira dès que le manuel cite 7.7 % : l'adapter (AC-3), ne pas éviter de documenter.
- **Fichiers communs** avec tva1-3 (`settings/`, catalogues i18n) : un bloc propre par story ; `sitesTotal` recompté à
  la fusion.
- **Un libellé du jeu est une clé** (`vat-code-std-…`) : l'écran la résout ; un code créé par l'utilisateur porte un
  texte libre. Ne pas afficher la clé brute.

### Project Structure Notes

Fichiers neufs : `frontend/src/lib/features/vat-codes/`, `frontend/src/routes/(app)/settings/vat-codes/`,
`frontend/tests/e2e/vat-codes.spec.ts`. Modifiés : `settings/+page.svelte`, catalogues i18n (bloc propre),
`i18n-keys.test.ts` (`sitesTotal`), `docs/manual/fr/{user-manual,admin-manual}.tex`,
`crates/kesh-db/src/repositories/vat_rates.rs` (test G1 seulement).

### References

- Fiche `tva1-1a-codes-tva-serveur.md` (API, jeu suisse, AC-4) ; fiche mère `tva1-1-codes-tva.md`.
- `_bmad-output/planning-artifacts/epic-tva-1-codes.md` ; `CLAUDE.md` : *Recette visuelle*, *Review Iteration Rule*.

## Notes de version

- **Écran *Paramètres → Codes TVA*** : liste des codes par genre, création, modification, désactivation, suppression
  d'un code sans emploi, et *Installer le jeu suisse* (n'ajoute que ce qui manque, ne modifie rien ; compte rendu des
  codes et taux ajoutés ou ignorés).
- **Manuel** : section *Codes TVA* ; les taux 2018-2023 (7,7 / 2,5 / 3,7 %) installés avec le jeu y sont cités ;
  rappel de la sauvegarde complète avant mise à jour.

## Questions produit

Aucune propre à cette fiche. Voir le registre `epic-tva-1-choix-autonomes.md` (Q-1-1 à Q-1-3 de tva1-1a ; Q-1-4 :
dérogation à la borne de six stories, sept).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-03 — Fiche fille issue de la découpe de `tva1-1-codes-tva.md` (règle de splitting préventif, six modules) ;
  AC de la mère renumérotés (correspondance en tête) ; statut `drafted`, validation à lancer.
- 2026-12-03 — Propagation de la **validation P3 de tva1-1a** (passe P3 (modèle A)) : AC-1 (pas de route d'aperçu,
  confirmation en termes généraux, compte rendu détaillé avec `reason` `exists`/`overlap`) ; AC-2 (messages des deux
  raisons) ; AC-3 (constante du G1 nommée, `TAUX_SUISSES_2018_2023`, trois taux non nuls) ; AC-4 (le préréglage des E2E
  ne porte pas le jeu, C-1-18 : la spec l'installe d'abord — contradiction relevée en M-3) ; Dev Notes (`GET /vat-rates`
  filtré et `?date=`, clés de libellé `product-vat-…-2018`, C-1-23). Aucune validation de cette fiche n'a encore eu lieu.
- 2026-12-03 — Propagation de la **validation P8 de tva1-1a** (passe P8 (modèle B)) : AC-4, compte rendu de l'E2E
  « dix-sept codes » → « vingt et un codes » (propagation de la P7 de tva1-1a, C-1-27) ; AC-2, repli Svelte du nombre de
  tables de l'export global (`export/+page.svelte:76`, 31 → 33, C-1-28). Aucune validation de cette fiche n'a encore eu lieu.
