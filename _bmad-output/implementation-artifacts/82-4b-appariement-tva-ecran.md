# Story 82-4b : Recodage — l'onglet « Lignes de TVA à apparier »

Status: drafted

<!-- Fille de `82-4-recodage-appariement-tva.md` (mère `split`, 2026-12-05, choix C-82-4-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `6ae7fbb3d`. Les lignes citées valent à `6ae7fbb3d` ; elles se relisent à T0. Statut `drafted` jusqu'à la clôture
     de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principe 6), § 7.2, § 8 (point 3), § 11 (risque 8 : « un aperçu avant d'appliquer »), § 12 ligne
TVA-2.4. **Branche** : `story/82-4b-appariement-tva-ecran`, partie de `epic/82-saisie-recodage`. **Issues** : aucune.
**Migration** : **aucune**. **Type** : onglet neuf d'un écran existant (82-3c), aucun changement de l'API (routes de 82-4a).

**Modules touchés (crates Rust et paquets npm) : deux** — `frontend` (onglet, fonctions pures, tests), `kesh-i18n`
(textes, quatre locales). Pas de découpage.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`.** T0 relit au code ce que la fiche en attend ; écarts au Change Log avant la première ligne.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-4a** (appariement, serveur) | tout | `GET /api/v1/vat-recoding/pairings` (`from`, `to`, `cursor`, `limit` ; réponse `firstAssessedYear`, `totals.vatLinesToPair`, `entries[]` = projection de 82-3b + `pairing { reason, pairs[{ taxLineId, vatCodeId, group, baseLineIds, newBaseLineIds }], toAttach[{ lineId, reason }] }` + `check`, `nextCursor`) et `POST /api/v1/vat-recoding/pairings/apply` (`entries[{ entryId, version, pairs[{ taxLineId, vatCodeId, baseLineIds }] }]`, `acknowledgeClosedPeriods`, `{ accepted, failed }`, bornes de 82-3b) ; raisons `RECEIVED_MODE`, `NET_RATE_VAT_LINE`, `NOT_ASSESSED`, `DEFERRED_VAT_ACCOUNT`, `AMBIGUOUS`, `RATE_MISSING`, `SEVERAL_CODES`, `NO_BASE`, `NO_MATCH` ; code d'élément `VAT_PAIRING_NO_LONGER_MATCHES` — AC-1 à AC-4 de sa fiche | fiche **`drafted`** |
| **82-3c** (écran du recodage) | tout | page `frontend/src/routes/(app)/journal-entries/vat-recoding/+page.svelte` et `+page.ts`, `frontend/src/lib/features/vat-recoding/VatRecodingScreen.svelte` ; fonctions pures `etatEcriture`, `corpsApplication`, `motifRefus` (`vat-recoding.ts`) ; filtres de période, pagination à pile de curseurs, confirmation d'accusé et rejeu, compte rendu, découpage en lots, accessibilité (AC-1 à AC-8 de sa fiche) — ⚠️ écrits pour **un** onglet : ce qui doit y devenir réemployable est en C-82-4b-2 et Q-82-4b-1 | fiche **`drafted`** (validation P1 faite) |
| **81-1b** (écran des codes) | libellés des codes | `listVatCodes()`, `codeLabel(c)` (feature `frontend/src/lib/features/vat-codes/`, sur sa branche) | code **en revue**, non fusionnée |
| **88-2** (le plus strict l'emporte) | causes des gels | `freezeCauseLabel(cause)` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17` sur `epic/tva-8-gels`), par `etatEcriture` de 82-3c | **done** sur `epic/tva-8-gels`, non fusionnée |
| **82-2b** (dialogue « Modifier les attributs ») | remède d'une ligne à rattacher | le bouton « Modifier les attributs » de la fiche d'écriture (AC-1 de sa fiche) : une ligne « à rattacher » se rattache à la main par ce dialogue ; l'onglet n'y ajoute qu'un lien vers la fiche (`EntryLink`, `newTab`) | fiche **`drafted`** |

## Story

En tant qu'**Administrateur ou Comptable d'une société assujettie**, je veux, sur l'écran du recodage, un onglet où **voir
écriture par écriture les lignes de TVA sans code**, **les liens base ↔ TVA que Kesh propose** et **la raison** de celles
qu'il laisse à rattacher, **sélectionner** les liens que je confirme (une écriture et sa contre-passation ensemble) et
**les appliquer par lots** avec un compte rendu, afin de **rattacher la TVA de mes écritures passées en sachant
exactement ce qui change**.

## Contexte

- Le serveur (82-4a) décide, propose, juge à blanc et recalcule à l'application ; l'onglet **n'ajoute aucune règle** :
  il montre ce que le serveur rend, laisse choisir et rend le compte rendu (« l'écran conseille, le serveur tranche »).
- **Générique** : méthode, convenu ou reçu, assujettissement se règlent par année ; l'onglet ne les connaît pas : ils lui
  arrivent comme raisons (`NET_RATE_VAT_LINE`, `RECEIVED_MODE`, `NOT_ASSESSED`).
- **Un seul écran** (C-82-4-2) : la page de 82-3c gagne deux onglets, « Lignes sans code » (82-3c) et « Lignes de TVA à
  apparier » (cette story), qui partagent la période, l'accusé, le compte rendu et la pagination.

## Acceptance Criteria

**AC-1 — Où.** La page `/journal-entries/vat-recoding` (82-3c) porte deux onglets (rôle ARIA `tablist`), l'onglet choisi
dans l'URL (`?vue=lignes` par défaut, `?vue=appariement` ; une valeur inconnue retombe sur `lignes` ; un changement d'onglet ajoute une entrée d'historique, `goto` sans `replaceState`, pour que le retour arrière y ramène), sans changer le titre d'onglet de la page. Patron ARIA des onglets : `role="tablist"`, `role="tab"` avec `aria-selected` et `aria-controls`, `role="tabpanel"` étiqueté par son onglet, un seul onglet dans l'ordre de tabulation, flèches gauche et droite pour passer de l'un à l'autre. Composant
`frontend/src/lib/features/vat-recoding/VatPairingTab.svelte` ; client et types dans la feature `vat-recoding/`
(`vat-pairing.api.ts`, `vat-pairing.types.ts`), fonctions pures dans `vat-pairing.ts`. Même garde de rôle (`+page.ts` de
82-3c, inchangé), même bouton d'entrée depuis la liste des écritures. **Période partagée** entre les deux onglets (une seule
valeur ; changer d'onglet ne relance aucun appel avant « Afficher »). **Après un compte rendu d'application, les résultats de l'autre onglet sont périmés** (les bases appariées ont reçu un code : elles quittent « Lignes sans code ») : ils sont vidés et l'onglet l'indique (« Relancez l'affichage »), sans appel automatique.

**AC-2 — Filtres et borne.** Ceux de 82-3c (AC-2 de sa fiche), **réemployés** (composant de filtre de période ; C-82-4b-2),
sans liste de comptes. Borne basse, `firstAssessedYear: null` et refus `400` : mêmes affichages que 82-3c. Total : « N lignes
de TVA sans code dans cette période » (`totals.vatLinesToPair`).

**AC-3 — L'aperçu.** Pour chaque écriture : en-tête de 82-3c (date suisse, `EntryLink`, journal, libellé, paire
contre-passée), toutes ses lignes (compte, débit, crédit, code actuel). Puis :
- **chaque paire proposée** : « TVA ligne n ↔ base ligne(s) m » avec le code (`codeLabel`), la TVA et la base (montants en
  forme suisse), la mention « la base recevra aussi ce code » quand `newBaseLineIds` n'est pas vide, et une **case
  décochée au départ** (un lien n'est posé que sur confirmation ; `CLAUDE.md` § *Un appariement propose*) ;
- **chaque ligne à rattacher** : sa raison traduite par `raisonARattacher(reason)` (`vat-pairing.ts`, table close, AC-6), une
  phrase de remède **par famille** : `AMBIGUOUS`, `NO_MATCH`, `NO_BASE` : « rattachez-la à la main depuis la fiche de
  l'écriture » (*Modifier les attributs*, 82-2b ; pour `NO_BASE`, la base d'une TVA à l'importation s'y déclare) ;
  `SEVERAL_CODES` : « une seule ligne de TVA pour plusieurs codes : corrigez l'écriture pour scinder la ligne » (le dialogue
  de 82-2b ne scinde aucune ligne et ne change aucun montant : il ne remédie pas à cette raison) ; `NET_RATE_VAT_LINE` :
  « en TDFN ou au taux forfaitaire, l'écriture ne porte pas de ligne de TVA : corrigez-la » ; `NOT_ASSESSED` : « la société
  n'est pas assujettie à cette date » ; `RECEIVED_MODE`, `DEFERRED_VAT_ACCOUNT` : « pas encore pris en charge par Kesh » ;
  `RATE_MISSING` : « aucun taux de TVA à cette date : complétez les taux » — et le lien vers la fiche de l'écriture
  (`EntryLink`, `newTab`) ; aucune case ; une raison d'écriture (`pairing.reason`) se dit **une fois** pour l'écriture, non
  par ligne ;
- **états** : `etatEcriture` de 82-3c **réemployée** (précédence réévaluation > refus de gel > refus à blanc > accusé >
  permis, rôle `Admin` / `Comptable`), appelée **sans `choix`** (aucun sélecteur) : un refus à blanc (`check.refusal`)
  désactive les cases de l'écriture **sans libération possible** (la remédiation passe par la fiche ; C-82-4b-3) et
  s'affiche par `motifRefus(check.refusal.code, …)` de 82-3c avec le rang de la ligne ; `check.warnings` affichés par
  `vat-entry-warnings.ts` (81-5a) ;
- **paire contre-passée** : une paire se **reconnaît par le rang de sa ligne de TVA** (position de `taxLineId` dans `lines[]`
  de son écriture) **et son `vatCodeId`** ; cocher une paire d'une écriture coche, dans sa contre-passation (nommée par
  `reversesEntryId` / `reversedByEntryId`), la paire de même rang de ligne de TVA et de même code, si elle est sur la page
  et sélectionnable ; sinon (absente de la page, refusée, ou aucune paire de ce rang et de ce code) une phrase le dit, sans
  bloquer (82-2, Q-82-2-3) ;
- **filtre local** « masquer les écritures sans proposition » (case, page courante seulement, aucun appel) ;
- **accessibilité** (exigences de 82-3c, AC-3) : cause en texte lié (`aria-describedby`), nom accessible de chaque case
  (« Apparier la TVA de la ligne 3 de l'écriture n° 41 »), compteur et compte rendu en `aria-live="polite"`.

**AC-4 — Sélection, envoi, accusé, compte rendu.** « Tout sélectionner sur la page » (paires des écritures
sélectionnables) ; compteur « N liens dans M écritures » ; « Apparier la sélection », désactivé pendant l'envoi et sur
sélection vide. Corps par une fonction pure `corpsAppariement(selection, entries)` (`vat-pairing.ts`) : par écriture,
`entryId`, `version` de l'aperçu, les paires cochées (`taxLineId`, `vatCodeId`, `baseLineIds` tels que lus) ; découpage en
lots aux bornes de 82-3b (constantes de `vat-recoding.types.ts`, 82-3c, réemployées ; lignes comptées = `newBaseLineIds` des
paires cochées + leurs lignes de TVA, comme le serveur compte les lignes posées, 82-4a AC-4), une écriture et sa contre-passation gardées ensemble — **par la fonction de découpage de 82-3c**, rendue
générique sur l'élément si besoin (C-82-4b-2). Accusé avant l'envoi, rejeu « Confirmer et réessayer » avec le corps
conservé, compte rendu (« N écritures appariées, M refusées »), arrêt sur erreur globale, réponse perdue : **ceux de
82-3c** (AC-5, AC-6 de sa fiche), réemployés. `motifRefus` de 82-3c gagne `VAT_PAIRING_NO_LONGER_MATCHES` (« la
proposition a changé depuis l'affichage : rechargez la page », avec le rang de la ligne de TVA lu par `details.taxLineId`
dans l'aperçu) ; le compte rendu de 82-3c liste aussi les avertissements des écritures appariées (`warnings` de
`accepted[]`) et signale une paire contre-passée **appariée d'un seul côté** ; après le compte rendu, la page se relit (les
lignes appariées disparaissent ; une écriture dont une ligne de TVA reste à rattacher demeure listée).

**AC-5 — Pagination.** Celle de 82-3c (pile de curseurs, sélection par page, 50 / 100 / 200), réemployée.

**AC-6 — i18n et gardes.** Chaînes dans les quatre catalogues, préfixe `vat-recoding-pairing-` (la feature `vat-recoding/`
garde son préfixe pour `lint-i18n-ownership`) ; `raisonARattacher` est une table close (raison → `[suffixe de clé, repli
français]`, un seul site de gabarit `i18nMsg`, patron de `motifRefus`) inscrite aux tables des gardes de clés dynamiques de
`frontend/src/lib/shared/i18n-keys.test.ts` (relues à T0) ; une raison inconnue s'affiche par son code, jamais vide ;
`sitesTotal` recompté depuis la source après la fusion ; aucune fonction `*Label` à littéral ; un repli par clé. **Garde de
81-5a sur `docs/api-external.md`** : 82-4a ajoute `VAT_PAIRING_NO_LONGER_MATCHES` (qui commence par `VAT_`) au tableau des
codes d'erreur ; la story le **classe dans `AUTRES_CODES_VAT`** (comme 82-3c pour `VAT_RECODING_*`), la forme de la garde
relue à T0, faute de quoi elle rougit. La phrase de `VAT_PAIRING_NO_LONGER_MATCHES` s'ajoute à la table de `motifRefus`
(même gabarit, une seule clé, dans le bloc `vat-recoding-pairing-`), non à une seconde table.

**AC-7 — Tests.**
- **Vitest** : `corpsAppariement` (paires cochées seules, lot découpé, paire contre-passée gardée, écriture sans paire
  cochée omise, accusé) ; `raisonARattacher` (chaque raison, raison inconnue) ; onglet : onglets et URL, période partagée,
  rendu d'une écriture de chaque état et de chaque raison, case décochée au départ, mention « la base recevra aussi ce
  code », filtre local, paire contre-passée cochée ensemble (rang et code identiques ; sans paire de même rang : phrase),
  `SEVERAL_CODES` sans renvoi au dialogue, onglet périmé après application, valeur de `vue` inconnue, clavier des onglets,
  confirmation d'accusé, compte rendu avec
  `VAT_PAIRING_NO_LONGER_MATCHES`, relecture, double clic (un envoi), pagination.
- **E2E partiel** (`frontend/tests/e2e/vat-pairing.spec.ts`, sélecteurs par `data-testid`) : société de démonstration
  assujettie (année réglée posée par l'API **après** la création des écritures, pour que celles-ci restent sans code), défaut
  de compte sur les charges, trois écritures d'achat sans code portant l'impôt préalable (une exacte, une à deux centimes,
  une à deux charges de codes par défaut distincts au même taux et deux lignes de TVA égales) ; l'onglet propose la
  première, laisse les deux autres à rattacher (`NO_MATCH`, `AMBIGUOUS`) ; l'utilisateur coche et applique ; la fiche de
  l'écriture appariée montre les codes, rôles et groupes (colonne de 81-5a), montants inchangés ; la liste relue ne la
  montre plus.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : les deux onglets, une page
  d'aperçu avec paire proposée (base déjà codée et base à coder), chaque famille de raison, une écriture gelée, la
  confirmation d'accusé, le compte rendu avec `VAT_PAIRING_NO_LONGER_MATCHES` — jointes au Dev Agent Record et au prompt de
  la revue de code.

**AC-8 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, dans la sous-section de
82-3c « Recoder la TVA des écritures existantes » : un paragraphe « Apparier les lignes de TVA » — ce que fait l'onglet, la
règle (base × taux à un centime près par ligne de base, part déductible, une seule lecture possible), la case jamais cochée
d'office, chaque raison « à rattacher » et son remède (fiche de l'écriture et dialogue « Modifier les attributs » de 82-2b ;
correction de l'écriture pour une TVA commune à plusieurs codes et en TDFN ; base déclarée d'une TVA à l'importation), le recalcul au moment d'appliquer ; un `\keshscreenshot` de
l'onglet. PDF non commité dans la branche.

**AC-9 — Transversal.** *Audit* : rien côté client (une entrée du geste par écriture, 82-4a). *RBAC* : Administrateur et
Comptable (garde de 82-3c, `403` du serveur) ; l'accusé est celui de l'Administrateur connecté. *Multi-société* : aucun
identifiant de société passé, aucun cache entre sociétés. *Registres de routes, API externe, MCP* : aucun changement.
*Migration* : aucune.

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** : 82-4a fusionnée (formes exactes, raisons, code
  d'élément, bornes) ; 82-3c fusionnée (page, écran, `etatEcriture`, `corpsApplication`, `motifRefus`, filtres, pagination,
  accusé, compte rendu) et ce qui en est réemployable tel quel — sinon le rendre générique sans changer le comportement de
  l'onglet de 82-3c (ses tests verts sans retouche d'assertion) ; 81-1b, 88-2, 81-5a (`vat-entry-warnings.ts`), 82-2b (bouton
  de la fiche). Écarts au Change Log, ligne lue citée.
- [ ] **T1 — Fonctions pures et client** (AC-3, AC-4, AC-6) : `corpsAppariement`, `raisonARattacher` ; Vitest rouges d'abord.
- [ ] **T2 — Onglets et onglet d'appariement** (AC-1 à AC-5) ; Vitest.
- [ ] **T3 — i18n et gardes** (AC-6).
- [ ] **T4 — E2E partiel et captures** (AC-7).
- [ ] **T5 — Manuel** (AC-8).
- [ ] **T6 — Gates** : frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel ; `gate-ci` et E2E
  complet à la fin de l'epic. Propagation après chaque correctif : greper `vat-recoding-pairing`, `VAT_PAIRING_`, les noms
  des raisons, dans la feature, la page, les catalogues et le manuel.

## Dev Notes

- **Aucune règle côté client** : paires, raisons, verdicts et contrôles viennent du serveur ; l'onglet ne calcule que
  l'état d'affichage (`etatEcriture` de 82-3c) et le corps (`corpsAppariement`).
- **Réemployer, non recopier** : filtre de période, pagination, accusé, compte rendu, découpage en lots, `etatEcriture`,
  `motifRefus` sont ceux de 82-3c ; si 82-3c les a écrits dans `VatRecodingScreen.svelte` sans les détacher, T0 les extrait
  en composants ou fonctions de la feature (C-82-4b-2).
- **Aucun sélecteur de code** dans cet onglet : un lien se confirme tel que proposé, ou se pose à la main depuis la fiche
  (82-2b). Kesh ne devine pas d'alternative.
- **Existant** (branche de l'epic) : liste des écritures `frontend/src/routes/(app)/journal-entries/+page.svelte` ;
  `EntryLink.svelte` (`frontend/src/lib/shared/navigation/`) ; `formatSwissDate` `frontend/src/lib/shared/utils/swiss-date.ts:67`.

### References

- Conception § 0, § 7.2, § 8 point 3, § 11 risque 8, § 12 TVA-2.4 ; fiches 82-4a (AC-1 à AC-4), 82-3c (AC-1 à AC-8), 82-2b
  (AC-1), 88-2 (AC-6), 81-1b, 81-5a ; mère 82-4.

## Notes de version

*Ajout.* **Onglet « Lignes de TVA à apparier »** de l'écran *Recoder la TVA* : pour les écritures qui portent la TVA sur un
compte de TVA sans code, voyez les liens base ↔ TVA que Kesh propose et pourquoi il laisse les autres à rattacher,
confirmez les liens choisis — une écriture et sa contre-passation ensemble — et appliquez par lots, avec un compte rendu.

## Choix autonomes et questions produit

### Choix

- **C-82-4b-1** — **Onglet de l'écran de 82-3c**, non page neuve (C-82-4-2) ; onglet dans l'URL pour que le lien et le
  retour arrière y ramènent.
- **C-82-4b-2** — **Réemploi des pièces de 82-3c** (filtre de période, pagination, accusé, compte rendu, découpage,
  `etatEcriture`, `motifRefus`) ; extraites à T0 si 82-3c ne les a pas détachées. Alternative : recopier — refusé (DRY).
  ⚠️ *(validation P1)* **82-3c ne nomme aucune de ces pièces et ne prévoit aucun onglet** (sa fiche : un seul écran
  monolithique, `corpsApplication` qui découpe en lots à l'intérieur, `etatEcriture(entry, role, choix)` typée sur
  l'écriture de 82-3b avec `candidate` et `proposal`). **Contrat que cette story relit puis, au besoin, fait extraire à
  T0** : (a) une coque d'écran à onglets qui tient la période, l'accusé et le compte rendu ; (b) un composant de filtre de
  période ; (c) une fonction de découpage en lots générique sur l'élément (clé d'écriture, nombre de lignes, partenaire
  contre-passé) ; (d) `etatEcriture` sur un type structurel commun aux deux projections (identité, `version`, verdicts,
  `check`, partenaire), `choix` facultatif ; (e) le dialogue d'accusé et le compte rendu. Les tests de 82-3c restent verts
  sans retouche d'assertion ; si l'extraction touche plus que ces pièces, la story est redécoupée.
- **C-82-4b-3** — **Pas de sélecteur de code ni de rattachement manuel dans l'onglet** : la proposition se confirme ou non ;
  le rattachement manuel passe par la fiche (dialogue de 82-2b). Alternative : un éditeur de paires dans l'onglet — un
  second écran du geste, à ajouter si l'usage le demande (Q-82-4b-2).
- **C-82-4b-4** — **Cases décochées au départ**, « Tout sélectionner » comme confirmation en bloc (C-82-3c-7).
- **C-82-4b-5** — **Filtre local** « masquer les écritures sans proposition » sur la page courante seulement : le serveur ne
  sait pas filtrer par résultat sans calculer toute la période (pagination par curseur).

### Questions produit

- **Q-82-4b-1** *(pour 82-3c, à porter par l'orchestrateur)* — 82-3c peut-elle détacher dès son développement ses pièces
  réemployables (composant de filtre de période, pagination, dialogue d'accusé, compte rendu, découpage en lots générique
  sur l'élément) et prévoir les onglets de sa page ? Proposé : oui ; sinon 82-4b les extrait (C-82-4b-2).
- **Q-82-4b-2** — Faut-il, plus tard, un rattachement manuel **dans** l'onglet (choisir la base d'une ligne `AMBIGUOUS`) ?
  Proposé : non pour TVA-2 ; la fiche de l'écriture suffit, et chaque cas ambigu y reste visible.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-4 : neuf AC, deux modules, dépendances 82-4a,
  82-3c, 82-2b (fiches), 81-1b (en revue), 88-2 (done sur sa branche). Choix C-82-4b-1 à C-82-4b-5, questions Q-82-4b-1,
  Q-82-4b-2. Statut `drafted`, validation à lancer.
- 2026-12-05 — **Validation P1** (contexte frais) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 5 LOW** avant remédiation ; origine :
  conception d'origine de la fiche, aucun recyclage. MEDIUM : remède de `SEVERAL_CODES` faux (le dialogue de 82-2b ne scinde
  aucune ligne ; il faut corriger l'écriture, 82-4a AC-1) et `RATE_MISSING` sans remède (AC-3, AC-8) ; garde de 81-5a sur
  `docs/api-external.md` : `VAT_PAIRING_NO_LONGER_MATCHES` à classer dans `AUTRES_CODES_VAT` (AC-6) ; « paire de même rang »
  indéfinie pour la contre-passation (AC-3 : rang de la ligne de TVA et code) ; l'autre onglet restait périmé après une
  application (AC-1) ; pièces « réemployables » de 82-3c inexistantes sous ces noms, `etatEcriture` typée sur la projection
  de 82-3b (C-82-4b-2, contrat à extraire). LOW remédiés : refus à blanc sans motif affiché ni `choix` (AC-3), patron ARIA
  des onglets, valeur de `vue` inconnue et historique (AC-1), compte rendu incomplet et rang de `VAT_PAIRING_NO_LONGER_MATCHES`
  (AC-4), comptage des lignes d'un lot (AC-4), scénario E2E ambigu (AC-7). Axes exercés : contrat 82-4a (1), pièces de
  82-3c (2), renvoi à 82-2b (3), i18n, gardes, manuel, captures, E2E, accessibilité (4), RBAC, accusé, paire contre-passée
  (5) ; non exercé : exécution (aucun gate, par consigne). Statut laissé `drafted` : une passe P2 est requise après un
  MEDIUM+ remédié. Point à porter à 82-3c (fiche non modifiée ici) : prévoir les onglets de sa page et détacher les pièces
  de C-82-4b-2 (Q-82-4b-1).
