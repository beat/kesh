# Story 82-3c : Recodage — l'écran « Recoder la TVA des écritures »

Status: drafted

<!-- Fille de `82-3-recodage-defauts-application.md` (mère `split`, 2026-12-05, choix C-82-3-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `e23b2671d`. Les lignes citées valent à `e23b2671d` pour la branche de l'epic et à `816e77980` pour
     `epic/tva-8-gels` ; elles se relisent à T0. Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principe 6), § 7.2, § 8 (points 2 et 4), § 11 (risque 8 : « un aperçu avant d'appliquer »), § 12
ligne TVA-2.3. **Branche** : `story/82-3c-recodage-application-ecran`, partie de `epic/82-saisie-recodage`. **Issues** :
aucune. **Migration** : **aucune**. **Type** : écran neuf, aucun changement de l'API (les routes sont celles de 82-3b).

**Modules touchés (crates Rust et paquets npm) : deux** — `frontend` (page, feature, tests), `kesh-i18n` (textes, quatre
locales). Pas de découpage.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`.** T0 relit au code ce que la fiche en attend ; écarts au Change Log avant la première ligne.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-3b** (serveur du recodage) | tout | `GET /api/v1/vat-recoding/lines` (paramètres `from`, `to`, `accountIds`, `cursor`, `limit` ; réponse `firstAssessedYear`, `totals`, `entries[]` avec toutes les lignes, `candidate`, `proposal { vatCodeId, source, group | reason }`, `vatAttributes` (forme `GestureVerdictResponse`), `fxRevaluation`, `check`, paires contre-passées, `nextCursor`) et `POST /api/v1/vat-recoding/apply` (`entries[{ entryId, version, lines[{ lineId, vatCodeId }] }]`, `acknowledgeClosedPeriods`, réponse `{ accepted, failed }`, bornes 200 écritures / 1000 lignes) — AC-2 à AC-4 de sa fiche | fiche **`drafted`** |
| **81-1b** (écran des codes) | tout | feature `frontend/src/lib/features/vat-codes/` : `listVatCodes`, `codeLabel` (sélecteur du code d'une ligne) | code **en revue** (`review`) |
| **88-2** (le plus strict l'emporte) | causes des gels | `freezeCauseLabel(cause)` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17` sur `epic/tva-8-gels`) et le type `FreezeCause` de `journal-entries.types.ts` : la cause d'un verdict s'affiche par **cette** fonction, non par une seconde table | **done** sur `epic/tva-8-gels`, non fusionnée |
| **81-5a** (formulaire codé) | avertissements | les messages des avertissements de TVA (`vat-entry-warnings.ts`, AC de sa fiche) et des refus de 81-4b côté client, réemployés pour `check` et `warnings` | fiche **`drafted`** |
| **82-2** (geste) | refus d'accusé | traduction côté client de `LINE_ATTRIBUTES_CLOSED_PERIOD(_ADMIN_ONLY)` et dialogue d'accusé (`ProjectReassignDialog.svelte`, patron, `frontend/src/lib/features/projects/ProjectReassignDialog.svelte:75-84`) — si 82-2 a extrait un composant d'accusé partagé (AC-11 de sa fiche), il est réemployé | fiche **`drafted`** |
| **82-3a** (défauts des comptes) | lien seulement | la page `/accounts/vat-defaults`, vers laquelle l'écran renvoie quand la liste est vide faute de défauts | fiche **`drafted`** ; si absente, le lien vise le plan comptable |

## Story

En tant qu'**Administrateur ou Comptable d'une société assujettie**, je veux un écran où **choisir une période et des
comptes**, **voir écriture par écriture** les lignes sans code avec le code proposé et ce qui empêcherait de les recoder,
**corriger le code** d'une ligne, **sélectionner** ce que j'applique (une écriture et sa contre-passation ensemble), et
**appliquer par lots** avec un compte rendu, afin de **recoder mes écritures passées en sachant exactement ce qui change**.

## Contexte

- Le serveur (82-3b) liste, propose, juge à blanc et applique ; l'écran **n'ajoute aucune règle** : il montre la
  proposition et les verdicts du serveur, laisse choisir, envoie le choix et rend le compte rendu. Le serveur rejuge
  tout à l'application (« l'écran conseille, le serveur tranche »).
- **Ce que la liste montre pour une ligne non recodable** (C-82-3c-3) : l'écriture reste affichée, **grisée**, ses cases
  désactivées, avec sa **cause** — exercice clos (« rouvrez l'exercice <nom> pour recoder »), exercice postérieur clos,
  compte gelé complètement (numéro et borne), écriture de réévaluation de change, refus de contrôle à blanc (motif de
  81-4b, ligne citée), ou ligne sans proposition (« compte sans code par défaut », « date hors assujettissement »,
  « défaut non valide pour la méthode de l'année ») — cette dernière restant **codable à la main** par le sélecteur.
  Une écriture d'une **période verrouillée** est sélectionnable par un Administrateur, avec l'accusé ; un Comptable la
  voit avec la phrase « seul un Administrateur peut recoder une écriture d'une période verrouillée » et ses cases
  désactivées.

## Acceptance Criteria

**AC-1 — Où.** Page `frontend/src/routes/(app)/journal-entries/vat-recoding/+page.svelte` (+ `+page.ts`), patron de la
page statique voisine `journal-entries/conversion` ; bouton « Recoder la TVA » dans l'en-tête de la liste des écritures
(`frontend/src/routes/(app)/journal-entries/+page.svelte:404-415`, à côté de « Conversion de devises »), visible pour
l'Administrateur et le Comptable (`canEnterEntries`) **et** quand la société a au moins une année de TVA réglée (lue par
`getVatSettings` de 81-3, `frontend/src/lib/features/vat-settings/vat-settings.api.ts`) ; un lien depuis *Paramètres →
TVA* (`VatSettingsScreen.svelte`) sous la liste des années. Feature neuve `frontend/src/lib/features/vat-recoding/`
(client, types, fonctions pures, composants).

**AC-2 — Les filtres.** Période (du / au, champs de date suisse, défaut : du 1er janvier de `firstAssessedYear` au
31 décembre de la même année) ; comptes (sélection multiple parmi les comptes imputables hors TVA ; vide = « comptes qui
portent un code par défaut ») ; bouton « Afficher ». Un `from` antérieur à la borne : le refus du serveur (`400`,
`details.firstAssessedYear`) s'affiche sous le champ, et le champ propose la borne. `firstAssessedYear: null` → message
« Réglez d'abord une année de TVA » avec un lien vers *Paramètres → TVA*, rien d'autre. Total du filtre
(`totals.linesWithoutCode`) affiché : « 1834 lignes sans code dans cette période ». Liste vide faute de défaut → lien
« Proposer les codes par défaut des comptes » (82-3a).

**AC-3 — L'aperçu, écriture par écriture.** Pour chaque écriture de la page : date (forme suisse, `formatSwissDate`,
`frontend/src/lib/shared/utils/swiss-date.ts:67`), numéro (lien vers la fiche, nouvel onglet), journal, libellé, et
**toutes ses lignes** (compte, débit, crédit, code actuel) ; pour les candidates : le code proposé (`codeLabel`), sa
source (« défaut du compte » / « équivalent pour la méthode de l'année »), un **sélecteur natif** du code (codes actifs
+ *Aucun*, valeur initiale = proposition) et une case. **États** (une fonction pure `etatEcriture(entry, role,
session)` de `vat-recoding.ts`, testée seule, seule source de la désactivation) :
- `refused` (verdict `refused`, `fxRevaluation`, ou `check.refusal`) → grisée, cases désactivées, cause par
  `freezeCauseLabel` (88-2) ou par le message du refus de TVA ;
- `needsAcknowledgement` → sélectionnable par un Administrateur en session (pastille « période verrouillée — à
  confirmer ») ; pour tout autre, désactivée avec la phrase d'explication ;
- `allowed` → sélectionnable ; `check.warnings` affichés sous l'écriture (messages de 81-5a).
- Ligne **sans proposition** : raison affichée, case décochée, cochée dès qu'un code est choisi au sélecteur.
- **Paire contre-passée** : « contre-passée par n° … » / « contre-passe n° … » ; cocher l'une coche l'autre si elle est
  sur la page et sélectionnable ; si elle est hors de la page ou non sélectionnable, une phrase le dit (« sa
  contre-passation n° … est à recoder aussi ») sans bloquer (82-2, Q-82-2-3).
- Les cases d'une écriture refusée ne se cochent jamais, même par « tout sélectionner ».

**AC-4 — Sélection et envoi.** « Tout sélectionner sur la page » (écritures sélectionnables, lignes avec un code) ;
compteur « N lignes de M écritures sélectionnées » ; bouton « Recoder la sélection ». Le corps se construit par une
fonction pure `corpsApplication(selection, entries)` (`vat-recoding.ts`, testée seule) : par écriture, `entryId`,
`version` **de l'aperçu**, les lignes cochées avec leur code ; **découpé** en appels de 200 écritures et 1000 lignes au
plus (constantes partagées avec le serveur par la documentation, recopiées une fois dans `vat-recoding.types.ts` avec un
commentaire qui renvoie à 82-3b), envoyés **l'un après l'autre**. `acknowledgeClosedPeriods` : `true` seulement après la
confirmation de l'AC-5. Une écriture ne part jamais si elle n'a aucune ligne cochée.

**AC-5 — L'accusé.** Si la sélection contient une écriture `needsAcknowledgement` (Administrateur), une confirmation
**avant l'envoi** nomme les exercices et la borne du verrou (dates suisses), patron du dialogue d'accusé de 82-2 / 36-16a
(composant partagé réemployé s'il existe) ; « Confirmer » envoie avec `acknowledgeClosedPeriods: true`, « Annuler »
n'envoie rien. Un refus d'élément `LINE_ATTRIBUTES_CLOSED_PERIOD` (verrou posé entre l'aperçu et l'envoi) apparaît au
compte rendu (AC-6) avec un bouton « Confirmer et réessayer » pour ces écritures seules.

**AC-6 — Le compte rendu.** Après les appels : « N écritures recodées, M refusées » ; la liste des refusées avec le motif
traduit depuis `errorCode` (une fonction `motifRefus(errorCode, details)` de `vat-recoding.ts`, qui réemploie les
traductions existantes — 81-4b, 82-2, 88-2 — et n'ajoute que celles des codes neufs de 82-3b :
`VAT_RECODING_BEFORE_FIRST_YEAR`, `VAT_RECODING_LINE_ALREADY_CODED`, `VAT_RECODING_TOO_MANY_GROUPS` ;
`OPTIMISTIC_LOCK_CONFLICT` : « l'écriture a changé depuis l'affichage ») ; les avertissements des écritures recodées ;
puis la page **se relit** (les lignes recodées disparaissent de la liste). Une erreur globale (`400`, `403`, `500`)
arrête les appels restants et le dit (« les lots suivants n'ont pas été envoyés »), avec le nombre déjà recodé.

**AC-7 — Pagination.** « Page suivante » par `nextCursor` ; la sélection est **par page** (changer de page la vide, après
confirmation si elle n'est pas vide) ; `limit` 50 par défaut, choix 50 / 100 / 200.

**AC-8 — i18n.** Toutes les chaînes dans les quatre catalogues (`crates/kesh-i18n/locales/*/messages.ftl`), préfixe
`vat-recoding-`, un seul repli `i18nMsg` par clé égal à la valeur fr-CH (gardes `i18n-un-repli-par-cle.test.ts`,
`lint-i18n-ownership`) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la source après
la fusion ; titre d'onglet (garde `titres-d-onglet.test.ts`).

**AC-9 — Tests.**
- **Vitest** : `etatEcriture` (chaque verdict × rôle × session, réévaluation, refus à blanc) ; `corpsApplication`
  (lignes cochées seules, correction de code, découpage 200 / 1000, écriture sans ligne omise, accusé) ; `motifRefus`
  (chaque code) ; page : filtres et borne, `firstAssessedYear: null`, liste vide et lien 82-3a, rendu d'une écriture de
  chaque état, paire contre-passée cochée ensemble, sélecteur, confirmation d'accusé, compte rendu avec refus, erreur
  globale qui arrête les lots, bouton absent pour la Consultation et sans année réglée.
- **E2E partiel** (Playwright, `frontend/tests/e2e/vat-recoding.spec.ts`) : société de démonstration assujettie (année
  réglée et inscription posées par l'API), défauts posés (par 82-3a ou l'API des comptes), trois écritures d'achat et une
  facture validée sans code, un exercice clos antérieur avec une écriture ; l'écran montre les propositions, l'écriture
  de l'exercice clos grisée avec sa cause ; l'utilisateur corrige un code, recode la sélection ; la fiche d'une écriture
  recodée montre le code (colonne de 81-5a), ses montants inchangés ; la liste relue ne montre plus ces lignes. Puis
  période verrouillée : un Administrateur confirme l'accusé et recode.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : le bouton de la liste des
  écritures, les filtres, une page d'aperçu avec chaque état (permis, à confirmer, refusé, sans proposition, paire), le
  sélecteur ouvert, la confirmation d'accusé, le compte rendu avec un refus, le message « réglez d'abord une année » —
  jointes au Dev Agent Record et au prompt de la revue de code.

**AC-10 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` : une sous-section
« Recoder la TVA des écritures existantes » (après celle de 82-2, « Modifier les attributs d'une écriture ») — à quoi
sert le recodage (le décompte tiré du grand livre), la borne (première année de TVA réglée), le choix des comptes, ce
que montre chaque état (table des gels, renvoi à la section des gels de l'Epic 88), corriger un code, la paire
contre-passée, l'accusé de l'Administrateur, les lots, le compte rendu, ce qui n'est pas recodé ici (lignes des comptes
de TVA → appariement ; exercices clos → réouverture) ; renvoi depuis `plan-comptable.tex` (codes par défaut, 82-3a). PDF
non commité dans la branche.

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** : 82-3b fusionnée (forme exacte des réponses,
  `vat` des lignes, codes d'erreur, bornes) ; 81-1b (`codeLabel`, `listVatCodes`) ; 88-2 (`freezeCauseLabel`,
  `FreezeCause`) ; 81-5a (messages d'avertissement et de refus de TVA) ; 82-2 (composant d'accusé, traductions) ; lignes
  citées de la liste des écritures et de `VatSettingsScreen.svelte`. Écarts au Change Log, ligne lue citée.
- [ ] **T1 — Feature** (AC-3 à AC-6) : client, types, `etatEcriture`, `corpsApplication`, `motifRefus` ; Vitest rouges d'abord.
- [ ] **T2 — Page et liens** (AC-1, AC-2, AC-7) ; Vitest de page.
- [ ] **T3 — i18n** (AC-8).
- [ ] **T4 — E2E partiel et captures** (AC-9).
- [ ] **T5 — Manuel** (AC-10).
- [ ] **T6 — Gates** : frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel ; `gate-ci` et E2E
  complet à la fin de l'epic. Propagation après chaque correctif : greper `vat-recoding`, `VAT_RECODING_`, `200`, `1000`
  dans la feature, la page, les catalogues et le manuel.

## Dev Notes

- **Existant** : liste des écritures `frontend/src/routes/(app)/journal-entries/+page.svelte:400-415` (bouton de la
  conversion, `canEnterEntries`) ; page statique voisine `journal-entries/conversion/` ; `VatSettingsScreen.svelte`
  (`frontend/src/lib/features/vat-settings/`) ; `formatSwissDate` `frontend/src/lib/shared/utils/swiss-date.ts:67`.
- **Aucune règle côté client** : verdicts, propositions, groupes et contrôles viennent du serveur. L'écran ne calcule
  que l'état d'affichage (`etatEcriture`) et le corps (`corpsApplication`).
- **Une seule table des causes** : `freezeCauseLabel` de 88-2 ; une seule table des refus de TVA : celle de 81-5a.
- **Ne rien envoyer d'implicite** : une ligne sans case cochée ne part pas ; *Aucun* au sélecteur décoche.

### References

- Conception § 0, § 7.2, § 8, § 11 risque 8, § 12 TVA-2.3 ; fiches 82-3b (AC-2 à AC-5), 82-2 (AC-5, AC-11), 88-2 (AC-6),
  81-1b, 81-5a ; mère 82-3.

## Notes de version

*Ajout.* **Écran « Recoder la TVA »** (Écritures comptables → *Recoder la TVA*) : choisissez une période et des comptes,
voyez écriture par écriture le code proposé pour chaque ligne sans code et ce qui empêche de recoder (exercice clos,
compte gelé, période verrouillée), corrigez un code, sélectionnez — une écriture et sa contre-passation ensemble — et
recodez par lots, avec un compte rendu des écritures recodées et refusées.

## Choix autonomes et questions produit

### Choix

- **C-82-3c-1** — La page vit sous *Écritures comptables* (`/journal-entries/vat-recoding`), avec un lien depuis
  *Paramètres → TVA* : le recodage agit sur les écritures et s'adresse au Comptable, alors que *Paramètres → TVA* est un
  écran d'Administrateur. Alternative : `/settings/vat/recoding`.
- **C-82-3c-2** — Sélection **par page**, lots envoyés l'un après l'autre : chaque appel est une transaction (conception
  § 11, risque 8) et l'utilisateur voit le compte rendu de ce qu'il a vu.
- **C-82-3c-3** — Les écritures non recodables restent **affichées, grisées, avec leur cause** (plutôt que masquées) :
  l'utilisateur sait pourquoi une ligne reste sans code. Pas de filtre « masquer » dans cette story.
- **C-82-3c-4** — L'accusé se confirme **avant** l'envoi quand l'aperçu l'annonce, et se rejoue pour les seules
  écritures refusées faute d'accusé.
- **C-82-3c-5** — Les bornes du lot sont recopiées une fois côté client, avec renvoi à 82-3b ; aucun lot ne dépasse la
  borne du serveur, qui reste la seule garde.

### Questions produit

- **Q-82-3c-1** — Faut-il un filtre « masquer les écritures non recodables » ? Proposé : non pour cette story (C-82-3c-3) ;
  à ajouter si les exercices clos encombrent la liste.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-3 : dix AC, deux modules, dépendances 82-3b
  (fiche), 81-1b (en revue), 88-2 (done sur sa branche), 81-5a, 82-2 et 82-3a (fiches). Choix C-82-3c-1 à C-82-3c-5,
  question Q-82-3c-1. Statut `drafted`, validation à lancer.
