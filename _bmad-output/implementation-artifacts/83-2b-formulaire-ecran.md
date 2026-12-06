# Story 83-2b — Le formulaire : l'écran du décompte

Status: drafted

<!-- Fille de 83-2 (`83-2-formulaire-ecran-pdf.md`, découpage C-2-1), écrite par bmad-create-story le 2026-12-06 en
autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 en validation, 83-2a à développer). Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective**,
je veux **un écran *Décompte TVA* qui me montre, pour l'année et la période que je choisis, le formulaire de l'AFC
rempli depuis mes livres, et, pour chaque chiffre, les lignes du grand livre qui le font**,
afin de **reporter mon décompte en confiance, de trouver d'un clic l'écriture derrière un montant, et de voir ce que
Kesh n'a pas pu compter**.

- Epic **83**, fille **b** de 83-2. **Aucune migration**, aucun changement de l'API. Modules : `frontend`,
  `kesh-i18n` (catalogues), `docs/manual/fr`, et la garde G33 (`kesh-api/tests`, extension) — sous le seuil.
- L'ancien onglet *Rapports* → *TVA* **reste** dans cette story ; il disparaît en 83-6 (partie A — ex-83-2c, C-0-8).

## Critères d'acceptation

### La page et la navigation

**AC-1 — Une page `/vat`, *Mensuel* → *Décompte TVA*** (C-2-8). Route SvelteKit `frontend/src/routes/(app)/vat/`
(`+page.svelte`, `+page.ts` avec `ssr = false`, patron `routes/(app)/settings/vat/`), **tous rôles** (comme la route
`…/form`, aucune redirection de rôle). Entrée de navigation dans le groupe `mensuel` de
`routes/(app)/+layout.svelte:139-150`, **après** *Rapports* : `{ i18nKey: 'nav-vat-form', fallback: 'Décompte TVA',
href: '/vat' }` (clé `nav-vat-form` dans les quatre catalogues). Titre d'onglet du navigateur par le patron de
`titres-d-onglet.test.ts` (`vat-form-title` — « Décompte TVA »). La vue vit dans
`frontend/src/lib/features/vat-form/` (`VatFormScreen.svelte`, `vat-form.api.ts`, `vat-form.types.ts`,
`vat-form-labels.ts`, `vat-form-url.ts`) ; clés `vat-form-*` seulement (règle de `scripts/lint-i18n-ownership.js`).

**AC-2 — L'état dans l'adresse** (patron Epic 55 : `reports-url.ts`, deux fonctions pures). `vat-form-url.ts` :
`parseVatFormUrl(searchParams)` et `buildVatFormSearch(state)`, ordre canonique `year`, `period`, `box`, `rate` ;
`year` entier de 1000 à 9999, `period` entier positif sûr (`parsePositiveSafeInt`,
`lib/shared/navigation/positive-int.ts`), `box` entier de 100 à 999, `rate` décimal à deux décimales (`8.10`) —
chacun jugé seul, invalide → absent, adresse normalisée par `replaceState` sans entrée d'historique ;
`build(parse(u)) === u` pour toute adresse canonique (test de propriété au patron de `reports-url.test.ts`).
Changer d'année ou de période **pousse** une entrée d'historique (Retour revient à la période précédente) ; ouvrir le
détail d'un chiffre en pousse une ; Retour depuis une écriture ouverte par un lien du détail ramène au **même**
détail, défilement compris (patron `return-scroll.svelte.ts`). Une adresse partagée ouvre le même état.

**AC-3 — Choix de l'année et de la période** (C-2-9). Années : celles de `GET /vat-settings` (`years[].year`,
`getVatSettings`, `lib/features/vat-settings/vat-settings.api.ts:29` — réemployée, non recopiée), décroissantes.
Périodes : `GET /api/v1/vat-periods/{year}` (83-1 AC-4), une option par période, libellée par sa périodicité
(`vat-form-period-<periodicity>`, clés de 83-2a : « 2e trimestre 2025 ») ; une période **non disponible**
(`available: false`) reste listée, **désactivée**, avec son motif (`vat-form-unavailable-<reason>`). **Sans
`year`/`period` dans l'adresse** : la période disponible **la plus récente dont le dernier jour est passé**
(`provisional: false`) de l'année la plus récente qui en a une ; à défaut, la plus récente des périodes disponibles
(provisoire) ; à défaut, l'état vide de l'AC-9. Le choix par défaut s'écrit dans l'adresse par `replaceState`. Les
deux sélecteurs ont un `<label>` (accessibilité, axe à zéro violation).

### Le formulaire

**AC-4 — Les chiffres et leurs libellés** (C-2-13). `GET /api/v1/vat-periods/{year}/{period}/form` (83-1) ; la vue
rend trois sections (mêmes intitulés que le PDF de 83-2a : `vat-form-section-turnover`, `-tax`, `-other`) :
- **I. Chiffre d'affaires** : les chiffres de `figures` inférieurs à 300, dans leur ordre ;
- **II. Calcul de l'impôt** : `suppliesPerRate`, puis `acquisitions` (chiffre, catégorie et taux, base, impôt),
  **399** (`totals.taxDue`), 400 à 420 de `figures`, **479** (`totals.inputTax`), **500** ou **510**, et l'arrondi
  aux 5 centimes s'il s'applique (`roundPayableTo5ct` : `totals.payableRounded`) ;
- **III. Autres flux de fonds** : 900, 910.
Chaque ligne : le **numéro du chiffre**, son **libellé** (table `vat-form-labels.ts` : `formBoxLabel` de
`lib/features/vat-codes/vat-codes-labels.ts:59` pour un chiffre d'un code, `vat-form-box-<n>` pour 200, 289, 299,
399, 479, 500, 510, `vatCategoryLabel` (`lib/shared/utils/vat-category-label.ts`) et le taux pour 3xx/38x), le
montant (`formatReportAmount`, `lib/features/reports/reports.api.ts`, montants suisses). Libellés **dans les quatre
langues** (catalogues ; test Vitest qui rend la vue en `de-CH` et lit un libellé allemand). Aucun numéro de chiffre en
dur dans la vue hors des totaux propres (399, 479, 500, 510 : constantes nommées de `vat-form-labels.ts`) : les
lignes viennent de la réponse. Une méthode, une périodicité et le mode du réglage s'affichent dans l'en-tête de la
vue (`vatMethodLabel`, `lib/shared/utils/vat-method-label.ts`).

**AC-5 — « Provisoire ».** Si `period.provisional` : un bandeau `role="status"` en tête du formulaire
(`vat-form-provisional`, clé de 83-2a), et le titre de la période suffixé « (provisoire) ». Test Vitest : présent si
et seulement si `provisional`.

**AC-6 — Les avertissements.** Si `warnings` n'est pas vide : un bloc **en tête**, `role="alert"` s'il y a au moins un
avertissement `blocking`, `role="status"` sinon ; une ligne par **code** (libellé `vat-form-warning-<code>`, nombre
de lignes) ; avec un bloquant, la phrase `vat-form-pdf-not-fileable` (« … à corriger avant le dépôt ») ; chaque ligne
de code ouvre le détail des **lignes non comptées** (AC-8). Test Vitest : bloquant → `alert` ; non bloquant seul →
`status` ; aucun → pas de bloc.

**AC-7 — Le détail d'un chiffre** (C-2-15). Chaque montant de chiffre (hors 289, 299, 399, 479, 500, 510, qui sont
des totaux : leur ligne dit de quels chiffres ils sont faits, `vat-form-total-of`) est un **bouton** qui ouvre, sous le
formulaire, le détail de ce chiffre (et du taux pour 3xx/38x : `box` et `rate` dans l'adresse) : la liste des `lines`
dont une contribution porte ce chiffre (et ce taux), dans l'ordre de `lines`, avec date (forme suisse,
`lib/shared/utils/swiss-date.ts`), **numéro d'écriture lié** (`EntryLink`, `lib/shared/navigation/EntryLink.svelte`,
`entryId` et `lineId` : l'écriture s'ouvre, la ligne surlignée), journal, compte (numéro et intitulé), code TVA, rôle
(`base`/`tax`), débit, crédit, base déclarée, libellé, et le **montant de la contribution** à ce chiffre ; un pied
« Total » égal au chiffre (assertion Vitest : somme des contributions affichées = montant du chiffre, sur une fixture
à deux taux et une ligne à deux contributions). Un détail vide (chiffre à zéro) dit `vat-form-detail-empty`. Fermer le
détail retire `box`/`rate` de l'adresse.

**AC-8 — Les lignes non comptées.** Une section repliée par défaut, `vat-form-uncounted-title` (« Lignes codées non
comptées »), liste les `lines` **sans contribution**, chacune avec l'avertissement qui la nomme (libellé du code) ou,
pour une ligne « sans contribution admise » (83-1 AC-10 bis : base d'un achat ou d'une correction), la mention
`vat-form-uncounted-admitted` (« base d'un achat ou d'une correction : ne se déclare pas »). Même colonnes et mêmes
liens que l'AC-7. Elle s'ouvre d'elle-même quand on vient d'un avertissement (AC-6). Test Vitest : une ligne avertie
et une ligne admise s'y trouvent ; une ligne comptée n'y est pas.

**AC-9 — Refus et états vides.** Aucune année réglée → message `vat-form-no-year` avec un lien vers *Paramètres* →
*TVA* (`/settings/vat`) — pour un non-Administrateur, sans lien et la phrase « demandez à l'administrateur »
(`vat-form-no-year-ask-admin`) ; une période indisponible choisie par l'adresse → le motif (`409
VAT_FORM_UNAVAILABLE`, `details.reason`, libellé `vat-form-unavailable-<reason>`, et pour `method_not_served`, la
méthode) ; période inexistante (`404 VAT_PERIOD_NOT_FOUND`) → l'adresse est normalisée vers le choix par défaut ;
toute autre erreur → message d'erreur commun (`lib/shared/utils/error-message.ts`). Une période servie **sans
aucune ligne** affiche le formulaire à zéro, avec la phrase `vat-form-no-coded-line` (« Aucune ligne codée dans la
période. Une écriture se compte au décompte dès qu'elle porte un code TVA. ») — jamais un formulaire caché.

**AC-10 — Exports.** Deux boutons, *PDF* et *CSV* (`vat-form-export-pdf`, `-csv`), appellent
`…/form/export?format=pdf|csv` (83-2a) par `apiClient.getBlob` et enregistrent le fichier **sous le nom que donne le
serveur** (`parseContentDispositionFilename` puis `triggerDownload`, `lib/shared/utils/download.ts:26`, `:65`) : aucun
nom de fichier construit côté client. Un échec s'affiche comme les exports des Rapports. Les boutons sont désactivés
pendant le chargement. Place réservée : 83-5b y ajoutera *XML* (commentaire repère).

**AC-11 — Point de contact de 83-3b.** Sous le formulaire, un commentaire repère `<!-- 83-3b : section Concordance
-->` à l'endroit où 83-3b insérera sa section (une ligne d'import, une balise ; fiche 83-3, C-3-1). La vue expose à
cette section l'année et la période choisies (props), rien d'autre.

### Libellés et garde

**AC-12 — Catalogues et G33 côté écran.** Clés neuves (quatre catalogues, bloc `# Story 83-2b`) : `nav-vat-form`,
`vat-form-title`, `vat-form-year`, `vat-form-period`, `vat-form-unavailable-<reason>` pour chaque valeur de
`MotifFormulaireIndisponible::ALL` (83-1), `vat-form-total-of`, `vat-form-detail-title`, `vat-form-detail-empty`,
`vat-form-detail-total`, `vat-form-uncounted-title`, `vat-form-uncounted-admitted`, `vat-form-no-year`,
`vat-form-no-year-ask-admin`, `vat-form-no-coded-line`, `vat-form-export-pdf`, `vat-form-export-csv`, colonnes du
détail (`vat-form-column-date`, `-entry`, `-journal`, `-account`, `-code`, `-role`, `-debit`, `-credit`,
`-declared-base`, `-description`, `-contribution`). Les clés de 83-2a sont réemployées, non doublées. `sitesTotal`
de `i18n-keys.test.ts` (`:1506`) **recompté** depuis la source par le test lui-même (jamais additionné de confiance),
commentaire daté de la story au patron des entrées voisines. **G33 étendue** (`textes_coherents.rs`) : (e) la table
`VAT_FORM_BOX_LABELS` de `vat-form-labels.ts` a exactement les chiffres propres au formulaire (200, 289, 299, 399, 479,
500, 510) et renvoie les autres à `formBoxLabel` ; (f) les tables des avertissements et des motifs de
`vat-form-labels.ts` ont exactement les codes des listes fermées de 83-1, dans les deux sens (patron G28,
`vat-settings-labels.ts`) ; sonde négative au Dev Agent Record.

### Manuel, E2E, captures

**AC-13 — Manuel utilisateur.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, § `sec:decompte-tva`
(`:521-563`) **réécrit** pour l'écran neuf (C-2-16) : où le trouver (*Mensuel* → *Décompte TVA*), ce qu'il lit (les
lignes **codées** du grand livre, datées de la période et des jours inscrits ; une facture validée ne compte qu'une
fois son écriture codée — jusqu'aux documents codés), le choix de la période, « provisoire », les avertissements et
les lignes non comptées, le détail d'un chiffre et ses liens, PDF et CSV ; le texte de l'ancien rapport (TVA due
depuis les factures, alerte d'écart, « Limitation actuelle (v0.3) ») est **retiré** — l'onglet *TVA* existe encore
jusqu'à 83-6, et le manuel décrit le produit de la release, où il n'existe plus. Une figure par état principal
(captures de l'AC-15, au patron des figures du chapitre). Seul le `.tex` change (aucun PDF commité). `\label`
inchangé (renvois existants). G25, G26, G29 vertes. Le chapitre est achevé par 83-6.

**AC-14 — E2E neuf** `frontend/tests/e2e/vat-form.spec.ts`. Mise en place par l'API (patron
`journal-entry-vat-codes.spec.ts:183-195` : inscription `CHE-109.322.551`, année `effective`, `quarterly`, `agreed`),
deux années : l'année **précédente** (périodes closes) et l'**année du jour** (`todayInZurich`, période en cours
provisoire). Écritures **codées** par `POST /journal-entries` (vente au taux normal avec sa ligne de TVA, une
diminution au 235, un achat avec impôt préalable, une ligne de vente datée avant l'inscription si la fixture le
permet, sinon une ligne `tax` sur un code `sale` de chiffre 220 pour l'avertissement). Parcours : (1) la navigation
mène à `/vat`, la période par défaut est la dernière close ; (2) 200, 3xx, 400, 500 affichés et **égaux au JSON de
`…/form`** lu par l'API dans le même test ; (3) clic sur le 3xx → détail, somme = chiffre, clic sur le numéro
d'écriture → la vue de l'écriture, ligne surlignée, **Retour** → le même détail ; (4) période de l'année du jour →
bandeau provisoire ; (5) avertissement → bloc en tête, lignes non comptées ; (6) PDF et CSV téléchargés
(`page.waitForEvent('download')`), nom conforme à 83-2a, CSV commençant par le BOM et l'en-tête ; (7) axe à zéro
violation, état peuplé ; (8) rôle Consultation : l'écran s'ouvre. Spec ajoutée à la liste de `e2e.sh` du gate ;
`docs/testing.md` § des échecs attendus inchangé.

**AC-15 — Captures (thème clair).** Prises par la spec (`capturePath`, patron
`journal-entry-vat-codes.spec.ts`), une par état : `01-formulaire-periode-close`, `02-detail-chiffre-3xx`,
`03-periode-provisoire`, `04-avertissement-bloquant-et-lignes-non-comptees`, `05-aucune-annee-reglee` (Administrateur,
avec lien), `06-periode-indisponible`, `07-periode-sans-ligne-codee`, `08-navigation-mensuel`, `09-libelles-de-CH`
(société en `de-CH`) ; rangées dans `kesh-gate-logs/epic-tva/epic-83/e832b/captures/`, jointes au Dev Agent Record et
au prompt de revue ; les figures du manuel en sont tirées.

## Tâches

- [ ] T1 — `lib/features/vat-form/` : types (miroir du `FormulaireTva` de 83-1 et de la liste des périodes), API
  (`getVatPeriods`, `getVatForm`, `downloadVatForm`), `vat-form-url.ts` et tests, `vat-form-labels.ts` et tests.
- [ ] T2 — `VatFormScreen.svelte` (AC-3 à AC-11) et tests Vitest (états : peuplé, provisoire, avertissements,
  détail, lignes non comptées, refus, vide, de-CH).
- [ ] T3 — Page `routes/(app)/vat/`, entrée de navigation, titre d'onglet.
- [ ] T4 — Catalogues (AC-12), `sitesTotal` recompté, G33 (e)(f).
- [ ] T5 — Manuel (AC-13).
- [ ] T6 — E2E et captures (AC-14, AC-15).
- [ ] T7 — Gates au dernier commit de code : `front.sh 2b final` ; gate ciblé `binary(textes_coherents)` par
  `lourd.sh` ; E2E partiel `vat-form.spec.ts` (`e2e.sh 2b final <port>`), et `reports*.spec.ts` (non-régression des
  Rapports, encore servis) ; pas de nextest complète requise (aucun fichier Rust de production touché ; la garde est
  un test), sauf si la G33 touche un fichier de `kesh-core`.

## Dev Notes

- **Ce que la page lit** : les deux routes de 83-1 et l'export de 83-2a ; **aucun calcul** côté client hors de la
  somme de contrôle du pied de détail (qui ne remplace aucun chiffre : elle s'affiche, et un test vérifie qu'elle
  égale le chiffre).
- **Montants** : chaînes décimales de l'API, formatées par `formatReportAmount` ; aucune conversion en `number` pour
  calculer (somme du pied : addition décimale sur chaînes, aide existante si elle existe dans `lib/shared/utils/`,
  sinon centimes entiers via `BigInt` — jamais de flottant).
- **Navigation, Retour** : patrons des Epics 55 et 56 (`reports-url.ts`, `return-scroll.svelte.ts`, `EntryLink`,
  `navigating.test-helper.svelte.ts`) ; le lien d'écriture s'ouvre dans le même onglet.
- **Réglages TVA réservés à l'Administrateur** (`routes/(app)/settings/vat/+page.ts`) : le lien de l'AC-9 n'est
  rendu qu'à lui (`authState.currentUser?.role`). `GET /vat-settings` est ouvert à tous les rôles
  (`lib.rs:1366`, routes authentifiées) : le sélecteur d'années marche pour tous.
- **Contre-passation dans la même période** (Q-1-7, Q-2-3) : la vente au 200 et sa contre-passation au 235 s'affichent
  telles que le formulaire les rend ; aucun « netting » à l'écran.
- **Epic 82** (en parallèle) touche le manuel de la TVA et ses écrans : à l'intégration, relire ensemble le
  § `sec:decompte-tva` et les sections de l'Epic 82 (fichier d'epic, « Fichiers communs »).

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `vat-form-url.test.ts` | lecture et écriture, invalides ignorés, `build(parse(u)) === u` |
| `vat-form-labels.test.ts` | chiffre d'un code → `formBoxLabel` ; total → `vat-form-box-<n>` ; 3xx → catégorie et taux ; avertissements et motifs complets |
| `VatFormScreen.test.ts` | peuplé (sections, ordre), provisoire, avertissements (alert/status/rien), détail (somme = chiffre, liens `EntryLink`), lignes non comptées, refus (aucune année : Admin/non-Admin, 409, 404), vide, de-CH, choix par défaut, exports (nom du serveur) |
| `textes_coherents.rs` | G33 (e), (f) |
| `vat-form.spec.ts` | AC-14, captures AC-15 |

## Choix autonomes et questions produit

- **C-2-8** — Page à part `/vat`, *Mensuel* → *Décompte TVA*, et non un onglet des *Rapports* : la période d'un
  décompte se choisit par année de TVA et numéro de période, non par exercice et dates (`reports-url.ts`,
  `ClassicTab`, exige `fiscalYearId`) ; l'Epic 84 (décomptes déposés) y trouvera sa place. Alternative : onglet
  *TVA* refait dans les Rapports (sélecteur étranger aux autres onglets).
- **C-2-9** — Période par défaut : la dernière close disponible ; sinon la dernière disponible. Alternative : la
  période du jour (toujours provisoire, rarement celle qu'on déclare).
- **C-2-13** — Libellés : `vat-codes-box-*` réemployées pour les chiffres d'un code, `vat-form-box-*` pour les totaux,
  catégorie et taux pour 3xx/38x ; une seule table par sorte, G33 dans les deux sens.
- **C-2-15** — Détail d'un chiffre sous le formulaire, état dans l'adresse (`box`, `rate`) ; lignes non comptées dans
  une section à part, repliée.
- **C-2-16** — Le § `sec:decompte-tva` du manuel est réécrit dès 83-2b pour l'écran neuf ; 83-6 l'achève.
- **Q-2-3** — Une écriture contre-passée **dans la même période** apparaît au 200 et au 235 (Q-1-7) : le mainteneur
  veut-il qu'on la « nette » à l'écran ? Suivi : non (le formulaire de 83-1 fait foi).

## Dépendances

Fiche mère (83-1 : routes, `FormulaireTva`, listes closes) ; **83-2a** : export, clés `vat-form-*` du PDF (période,
provisoire, sections, totaux, avertissements), G33 côté catalogue. Contrôle à l'étape 0 : relire les types livrés
par 83-1 et 83-2a et noter tout écart au Change Log, ligne lue citée.

## Notes de version

Voir la fiche mère.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 15 AC, choix C-2-8, C-2-9, C-2-13, C-2-15, C-2-16, question Q-2-3.
