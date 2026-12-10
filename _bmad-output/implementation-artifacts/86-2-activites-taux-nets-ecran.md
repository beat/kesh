# Story 86-2 — Activités et taux nets, l'écran

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête `403b05fe3` : kickoff de l'Epic 86 sur `75f6a73c5` — Epics 81, 82, 88-gels, 83 jusqu'à 83-5b, 84-1 à 84-5).
Aucune fiche sœur n'existait à l'écriture (`ls _bmad-output/implementation-artifacts/ | grep '^86-'` : vide) : ce que
cette story attend de 86-1 et laisse à 86-3 est écrit à la section « Dépendances » sur la foi des **noms partagés** du
fichier d'epic, et se recontrôle à l'étape 0 (T0). Lignes citées : ce commit. Préparation seule : rien n'a été
compilé ni exécuté. -->

## Story

En tant qu'**administrateur d'une société assujettie qui décompte (ou va décompter) selon la méthode des taux de la
dette fiscale nette (TDFN) ou des taux forfaitaires**,
je veux, **dans *Paramètres → TVA*, déclarer les activités de la société (numéro de l'AFC et libellé), leur taux net
de chaque année tel que l'AFC l'applique, accepter les codes TVA d'activité que Kesh me propose, et retrouver
l'activité de chaque code partout où je choisis un code**,
afin que **mes ventes puissent être codées par activité et que le décompte TDFN se calcule plus tard sans que Kesh
devine rien à ma place**.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-2** du découpage du kickoff
  (C-0-5) : l'écran des activités ; le serveur est 86-1. Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`.
- **Aucune migration. Aucun changement de contrat de l'API** : l'écran consomme les routes de 86-1 (`vat-activities`,
  taux nets, `code-proposal`, `POST …/codes`) et le champ `activityId` de `vat-codes` posé par 86-1 (fiche 86-1 lue à
  la validation P1 : les formes de la section « Dépendances » en sont recopiées). `docs/api-external.md` n'est pas touché par cette
  story (relu seulement, AC-17).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Contrôles visibles** : oui — captures d'écran de chaque état (AC-16).
- Modules : voir « Règle de splitting » (trois modules au sens de la règle, aucune dérogation).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt) : § 0, § 1.1, **§ 1.4**, § 2.2, § 12 *TVA-6*, addendum du
2026-12-05 ; fichier d'epic (principes 1 à 5, noms partagés) ; registre (C-0-7, C-0-8, C-0-9, Q-0-1) ; `droit-tva.md`
§ 1.1, § 4.1.

1. **Activités** (§ 1.4) : `vat_activities` recense les activités de la société, avec le numéro à cinq chiffres de
   l'élément `activityID` d'eCH-0217 (ou un code technique `T` suivi de quatre chiffres, nom partagé). Une activité
   employée par un code **ne se supprime pas : elle se désactive**.
2. **Taux nets** (§ 1.4, C-0-7) : `vat_net_rates` donne le taux de **l'année civile**, tel que l'AFC l'a accordé, pour
   la méthode `net_tax_rate` ou `flat_rate`. **Plusieurs taux sont admis depuis 2025** (un par activité). Le taux est
   **annuel** : le changement décidé par l'AFC en cours d'année (art. 81 al. 2 OTVA) n'est pas modélisé — limite écrite
   au manuel, issue ouverte par 86-1.
3. **Taux propre ou non** (C-0-8) : chaque taux porte `own_rate` — le taux propre accordé à l'activité, ou le taux
   d'une autre activité que l'AFC lui applique ; Kesh ne déduit **aucun** taux d'une règle de droit qu'il ne connaît
   pas. Date et référence de la décision de l'AFC, facultatives.
4. **Un code n'est pas un taux** (principe 3) : un code d'activité dit l'activité (`activity_id`) et le taux **légal
   affiché** sur la facture (`rate_category`, Info TVA 12, ch. 1.2) ; le taux net se lit dans `vat_net_rates`.
5. **Kesh propose, l'utilisateur confirme** (principe 5, C-0-9 ; CLAUDE.md § « Un appariement automatique propose, il
   ne crée jamais ») : à la création d'une activité, Kesh propose un code d'activité (`ACT<numéro>`, suffixes `RED`,
   `HEB`, libellé « Ventes — <libellé> ») et les équivalences avec le code de vente suisse de même catégorie ;
   l'utilisateur **confirme, renomme ou refuse**. Rien n'est écrit d'office.
6. **Sélecteur de code unique** (addendum, Epic 82) : un seul composant pour l'écran des codes, le code par défaut d'un
   compte, la ligne d'écriture ; un code d'activité y montre son activité.
7. **Signaler, jamais bloquer, sauf certitude** (principe 4) : le taux net d'une autre méthode que celle de l'année
   **avertit** (`VAT_NET_RATE_METHOD_MISMATCH`) ; seuls se refusent l'impossible (`VAT_NET_RATE_TECHNICAL_MISMATCH`,
   numéro ou libellé invalides, numéro déjà pris, suppression d'une activité employée ; `VAT_NET_RATE_FROZEN` est de
  86-5a, qui l'ajoute à cet écran). Les parts des activités
   et leurs avertissements (10 %, caducité) sont **la 86-3** : cette story n'en réserve que l'emplacement.
8. **Générique** : aucune règle propre à un utilisateur ; **aucun nom de code du jeu suisse en dur** — un code
   d'activité se reconnaît à `activityId`, jamais au préfixe `ACT` de son nom (C-0-9 : « Kesh ne lit jamais le nom
   d'un code »).

## Contexte au code (relevé à la tête `403b05fe3`)

### État du code lu

- **Page *Paramètres → TVA*** : `frontend/src/routes/(app)/settings/vat/+page.svelte` (14 lignes) monte
  `VatSettingsScreen` ; `+page.ts:10` redirige tout rôle autre qu'`Admin` (`authState.currentUser?.role !== 'Admin'`).
- **`frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte`** (664 lignes) : statut du jour, section
  *Inscriptions*, section *Années* (titre `vat-settings-years-title`, l. 432 ; tableau des années avec méthode,
  `data.years`), lien vers le recodage, un `Dialog` unique piloté par l'union `Dialogue` (inscription, année,
  suppressions), simulation `dryRun` puis enregistrement, conflit de version → `rafraichirDialogue`. **Le fichier est
  déjà long** : les activités vont dans un composant neuf (C-2-1), monté après la section *Années*, qui reçoit
  `data.years` (méthode de chaque année) en prop.
- **Libellés** : `vat-settings-labels.ts` — tables `VAT_SETTINGS_WARNING_LABELS` et `VAT_SETTINGS_REFUSAL_LABELS` à
  **forme imposée** (une entrée par ligne, clé littérale, aucun commentaire dans le bloc), lues par la garde **G28** de
  `crates/kesh-api/tests/textes_coherents.rs` qui les égale aux listes closes de `kesh-core`
  (`CodeAvertissement::ALL`, `CODES_REFUS`, `vat_settings.rs:755`) ; `refusalText(err)` (l. 74) : libellé traduit du
  code s'il est à la table, sinon le message du serveur. **Patron réemployé** pour les tables des activités (AC-12).
- **Libellé d'une méthode** : `frontend/src/lib/shared/utils/vat-method-label.ts` (`vatMethodLabel`, l. 31, gardé par
  G32) — réemployé, aucune clé neuve de méthode.
- **Validation d'un taux** : `frontend/src/lib/features/vat-rates/vat-rates.validate.ts:25` (`validateRateInput` :
  vide, non nombre, hors `[0, 100]`, plus de deux décimales jugées sur le texte) et `decimalOf`
  (`shared/utils/number-input.ts`) — réemployés ; le taux net ajoute seulement « strictement positif » (AC-5).
- **Codes TVA** :
  - types `frontend/src/lib/features/vat-codes/vat-codes.types.ts:33` (`VatCodeResponse` : pas d'`activityId`) ;
    `VatCodePayload` (l. 71) ;
  - client `vat-codes.api.ts` : ⚠️ **le `PUT` remplace tout** (en-tête du module) ; `payloadOf(c)` (l. 69) recopie les
    valeurs reçues pour la désactivation et la réactivation (`settings/vat-codes/+page.svelte:146`) — **un champ
    oublié s'efface** ;
  - dialogue `VatCodeDialog.svelte` : champs code, libellé, genre, chiffre, catégorie, méthodes, part déductible,
    équivalences (sélecteur `VatCodeSelect`) ; code employé (`inUse`) → genre, chiffre, catégorie et méthodes figés
    (`frozen`, l. 85) ; corps construit l. 248 ;
  - règles `vat-codes.rules.ts` : `VAT_CODE_RULES`, **miroir exact** de `valider_code`, gardé par **G31** (forme
    imposée) ;
  - page `routes/(app)/settings/vat-codes/+page.svelte` (487 lignes) : codes groupés par genre, colonnes Code,
    Libellé, Chiffre, Catégorie, Méthodes, Part déductible, État (`vat-codes-col-status`, l. 254), Actions.
- **Sélecteur de code** (81-1d, Epic 82) : `VatCodeSelect.svelte` (un seul composant, combobox) et ses fonctions pures
  `vat-code-select.ts` : `optionsDuSelecteur` (filtres genre, méthode, juridiction), `libelleOption` (l. 179 : « nom,
  taux % (CODE · chiffre) » ; un code d'une autre juridiction porte la juridiction **à la place du chiffre**),
  `correspond` (l. 243 : recherche par nom, description, code, chiffre), `texteDeValeur`. Les codes viennent
  de `CodesALaDate` (`vat-codes-at-date.svelte.ts`, `GET /vat-codes?includeInactive=true&date=`) **ou**, sur plusieurs
  écrans, de `listVatCodes()` appelé directement (`journal-entries/+page.svelte:168`, `journal-entries/[id]/+page.svelte:313`,
  `ReconciliationProposals.svelte:246`, `ProviderReviewPage.svelte:317`) : la réponse de `vat-codes` ne rend que
  `activityId` (86-1, AC-17), non un résumé de l'activité — d'où le magasin des activités de C-2-4, chargé par le
  composant `VatCodeSelect` lui-même.
- **i18n** : catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (91 clés `vat-settings-`
  chacun) ; `frontend/scripts/lint-i18n-ownership.js` : une clé de feature ne s'emploie que dans le dossier qui porte
  son préfixe — d'où le dossier neuf `features/vat-activities/` et ses clés `vat-activities-*`, et des clés
  `vat-codes-*` pour ce qui vit dans `vat-codes/` ; `frontend/src/lib/shared/i18n-keys.test.ts:1666`
  (`sitesTotal: 5173`) se **recompte** à la fin.
- **E2E** : `frontend/tests/e2e/vat-settings.spec.ts` (inscription et année sur l'année de Zurich, nettoyage en tête
  et en fin, captures dans `KESH_E2E_CAPTURES_DIR`) — patron de la spec neuve.
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` — `\subsection{Paramètres TVA}`
  (`sec:parametres-tva`, l. 494), `\subsection{Codes TVA}` (`sec:codes-tva`, l. 701), `\paragraph{Le sélecteur de
  code TVA.}` (`sec:selecteur-code-tva`, l. 775).
- **Côté serveur, rien de 86-1 n'existe encore** : pas de route `vat-activities` (`grep -n vat-activities
  crates/kesh-api/src/lib.rs` vide), pas de `vat_codes.activity_id`. Cette story ne se développe qu'après 86-1.

### Ce qui doit être préservé

- Le comportement complet de `VatSettingsScreen` (inscriptions, années, simulation, motif, conflits) : la section
  neuve n'y ajoute qu'un montage et une prop ; ses tests (`VatSettingsScreen.test.ts`) restent verts sans retouche
  autre que l'éventuel bouchon du client neuf.
- Le sélecteur : libellés, filtres, valeurs gardées, recherche des codes **sans** activité inchangés (tests
  `vat-code-select.test.ts`, `VatCodeSelect.test.ts` verts) ; seules les branches « code d'activité » s'ajoutent.
- G28, G31, G32 verts : aucune table gardée existante ne change de forme ; `VAT_CODE_RULES` (couples genre, chiffre,
  catégorie) **ne change pas** : les règles de 86-1 (AC-12 : activité, méthodes, `ActivityRequired`) portent sur
  `VatCodeRules.activity` et se reflètent dans `validateVatCodeForm`, hors du tableau que G31 égale (relu à T0 : si
  86-1 ajoute un couple au tableau, miroir).

## Décisions de la fiche (C-2-k : à reporter au registre par l'orchestrateur)

- **C-2-1** — **Composant neuf** `frontend/src/lib/features/vat-activities/VatActivitiesSection.svelte`, monté par
  `VatSettingsScreen` sous la section *Années* (titre « Activités (TDFN et taux forfaitaires) »), avec son propre
  dialogue. Alternative : un onglet, ou tout dans `VatSettingsScreen` (664 lignes déjà ; une troisième famille de
  dialogues dans l'union `Dialogue` l'alourdirait). Réversible : oui.
- **C-2-2** — **La section est toujours affichée**, même sans année réglée en TDFN ou au taux forfaitaire : on prépare
  ses activités avant de régler l'année. Une phrase d'aide le dit (« Les activités servent aux années réglées en TDFN
  ou au taux forfaitaire »). Alternative : n'afficher la section qu'avec une telle année (cacherait les activités
  d'une société revenue à l'effective). Réversible : oui.
- **C-2-3** — **Les taux nets se lisent par activité** (`GET /vat-activities/{id}/net-rates`), en parallèle au
  chargement (une société a peu d'activités), et s'affichent sous chaque activité (sous-tableau par année).
  Alternative : chargement à l'ouverture d'une activité (un clic de plus pour voir l'essentiel). Réversible : oui.
- **C-2-4** — **L'activité d'un code se lit par `activityId` dans un magasin des activités, chargé par le sélecteur
  lui-même.** 86-1 (AC-17) ne rend que `activityId` dans `vat-codes` — aucun résumé `activity`. Le sélecteur est reçu de
  tous les écrans, dont plusieurs appellent `listVatCodes()` sans `CodesALaDate` : le magasin vit donc **dans le
  composant unique** `VatCodeSelect.svelte`, pas dans un chargeur. Fichier neuf `vat-activities/vat-activities-store.svelte.ts` :
  `ActivitesDeLaSociete` (module à instance partagée, un seul `GET /vat-activities?includeInactive=true` en vol ou en
  cache, `charger()`, `recharger()`, `parId(id)`), lisible par **tous les rôles** (lecture ouverte, 86-1 AC-18) ;
  `VatCodeSelect` l'appelle seulement si la liste de ses options porte un `activityId` non nul. `libelleOption`,
  `libelleMarque` et `correspond` reçoivent l'activité résolue en paramètre (fonctions restées pures). **Activité
  introuvable** (chargement échoué ou en cours) : le libellé du code d'activité s'affiche sans la partie activité, sans
  erreur, et le sélecteur se relibelle au chargement. Le même magasin sert la colonne de la page des codes et les
  avertissements de saisie de 86-3 (AC-13 de 86-3 : « liste des activités chargée par 86-2 »). Alternatives : un résumé
  `activity` rendu par `vat-codes` (à proposer à 86-1, qui ne l'a pas retenu : « À reprendre ailleurs » du rapport de
  validation) ; charger les activités dans chaque écran appelant (sept sites, états d'erreur multipliés). Réversible :
  oui.
- **C-2-5** — **Libellé d'un code d'activité au sélecteur** : « <nom>, <taux> % (<CODE> · act. <numéro> <libellé de
  l'activité>) » — l'activité prend la place du chiffre, comme la juridiction d'un code étranger (C-1d-2) ; le taux
  affiché reste le **taux légal** de la catégorie à la date (`atDate.rate`), jamais le taux net (principe 3). Une
  activité désactivée ajoute la marque « (activité inactive) ». La recherche trouve aussi le numéro et le libellé de
  l'activité. Alternative : afficher le taux net de l'année (écarté : « un code n'est pas un taux » ; le sélecteur n'a
  pas l'année fiscale, seulement la date ; Q-2-1). Réversible : oui.
- **C-2-6** — **Proposition : lue du serveur, présentée, confirmée par un seul appel.** Après la création d'une activité,
  la réponse du `POST` porte `codeProposal` (86-1, AC-20) ; l'écran ouvre un dialogue qui la montre **telle que le
  serveur la rend** : pour chaque code proposé (`code`, `label` modifiables ; `rateCategory`, méthodes en lecture), une
  case **initialement cochée selon `selected`** du serveur (`normal` cochée, `reduced` et `special` non cochées : l'écran
  ne tranche pas à sa place) ; `codeTaken: true` → case décochée et grisée tant que le code court n'est pas changé ;
  l'équivalence du code proposé vers le code de vente suisse (`equivalences`) et celles que le code de vente recevrait
  (`reverseEquivalences`), **une case chacune, cochée**, grisées si le code proposé est décoché ;
  `equivalenceCandidates` (zéro ou plusieurs candidats : aucune équivalence proposée) → phrase « plusieurs codes de vente
  possibles : rattachez à l'écran des codes » ; `existingEquivalences` → ligne « déjà rattaché à <code> ; inchangé ».
  Boutons *Créer les codes cochés* et *Plus tard*. **Rien n'est écrit avant le clic ; *Plus tard* n'écrit rien.** *Proposer
  les codes* rouvre la proposition depuis n'importe quelle activité par `GET /vat-activities/{id}/code-proposal` (offerte
  pour toute activité : le serveur dit `codeTaken` et ne propose rien de déjà fait). Les noms de code et de catégorie
  viennent du serveur : l'écran n'écrit ni `ACT` ni catégorie. Réversible : oui.
- **C-2-7** — **Acceptation : `POST /vat-activities/{id}/codes`, tout ou rien.** 86-1 livre la route atomique (AC-21) que
  la première rédaction de cette fiche ne connaissait pas : l'écran envoie `{ codes: [{ code, label, rateCategory,
  equivalences, reverseEquivalences }] }` **réduit à ce qui est coché et confirmé** (une équivalence dont le code est
  décoché n'est pas envoyée), et c'est le serveur qui crée les codes, pose les équivalences, **refuse de remplacer** une
  équivalence existante (`400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]`) et audite. Un refus annule
  tout (`409 VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR`) : le message du serveur s'affiche dans le dialogue, qui reste
  ouvert, rien n'est créé. Aucun `PUT` du code suisse par l'écran, aucun `payloadOf` dans ce parcours (le risque « champ
  oublié » ne s'y pose donc pas). Compte rendu : « N codes créés » et, par code, l'équivalence rattachée. Alternative
  écartée : les routes `vat-codes` en plusieurs appels (non atomique). Réversible : oui.
- **C-2-8** — **Avertissement de méthode** : `VAT_NET_RATE_METHOD_MISMATCH` est **lu du serveur** (86-1, AC-10 : `warnings`
  de chaque taux à la lecture, `{ netRate, warnings }` à l'écriture) et affiché dans la ligne du taux et, après un
  enregistrement qui le fait apparaître, dans le dialogue (étape d'information, *Fermer*) — une seule source, le
  serveur. Le texte nomme l'année et la méthode **de la ligne** et la méthode de l'année lue de `years` (la forme des
  `params` du serveur n'est pas fixée par 86-1 : l'écran ne la lit pas). Aucun calcul client du cas. Réversible : oui.
- **C-2-9** — **Méthode proposée** dans le dialogue d'un taux : celle de l'année si elle est `net_tax_rate` ou
  `flat_rate`, sinon `net_tax_rate` ; `flat_rate` n'est offert que si l'année est au taux forfaitaire ou si le taux
  reçu l'est déjà (le serveur reste l'autorité, `VAT_NET_RATE_INVALID` ; 86-6, AC-19, complète cette règle par
  `flatRateAllowed`). Année proposée : celle du jour (Zurich) si
  l'activité n'a pas de taux pour elle, sinon la suivante après le plus grand taux saisi. Réversible : oui.
- **C-2-10** — **Activité dans le dialogue des codes** : champ *Activité* (liste des activités **actives**, plus
  l'activité reçue si elle est désactivée, marquée), offert pour le genre `sale` ; une activité choisie fixe le genre
  `sale`, masque le chiffre (`null`) et la part déductible (100), exige la catégorie et restreint les méthodes à
  `net_tax_rate`, `flat_rate` (cases `effective` désactivées et décochées). Code employé (`inUse`) : le champ est en
  lecture seule, comme genre, catégorie et méthodes (86-1, AC-17 : `change_le_sens` compare `activity_id`, `409
  VAT_CODE_IN_USE`). **Règle de l'epic** (86-1, AC-12.3, C-1-7) : une vente imposable sans chiffre valide en TDFN ou au
  taux forfaitaire **exige une activité** — le dialogue le dit avant l'envoi (`activity-required`). Réversible : oui.
- **C-2-11** — **Aucune figure neuve au manuel** : les captures vont aux journaux de la story (`kesh-gate-logs/`) ; le
  manuel décrit la section en texte. Alternative : une figure PNG sous `docs/manual/fr/screenshots/` (possible à la
  86-9 si le mainteneur la veut). Réversible : oui.
- **C-2-12** — **Désactiver une activité ne touche pas ses codes** : la confirmation le dit (« ses codes restent
  actifs ; désactivez-les à l'écran des codes ») ; aucune désactivation en cascade (un geste n'en fait pas un autre
  d'office). Réversible : oui.
- **C-2-13** — **Emplacement des parts (86-3)** : un `{#snippet}` / prop facultatif `parts` de `VatActivitiesSection`,
  rendu sous la liste dans une zone `data-testid="vat-activities-shares-slot"` (vide dans 86-2). 86-3 y monte son panneau
  (`VatActivitySharesPanel`) sans déplacer la mise en page. Aucune cellule de parts par ligne (le panneau de 86-3 est un
  tableau à lui : une cellule vide par ligne serait du balisage mort). Réversible : oui.
- **C-2-14** — **Adresse de l'écran** (attente de 86-5b, D-2) : `vat-activities/vat-activities.href.ts` exporte
  `VAT_ACTIVITIES_HREF = '/settings/vat#vat-activities'` et `vatActivitiesHref(activityId?, year?)` qui y ajoute
  `?activity=<id>&year=<année>` ; la section porte `id="vat-activities"` et, si les deux paramètres sont là au
  chargement, **ouvre le dialogue du taux de cette activité et de cette année** (création ou modification), sans rien
  écrire. Réversible : oui.
- **C-2-15** — **Quels refus l'écran traduit lui-même** : `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
  `VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_TECHNICAL_MISMATCH` (leur libellé dépend du dialogue : proposition de désactiver,
  recharger…). `VAT_ACTIVITY_INVALID` et `VAT_NET_RATE_INVALID` portent chacun plusieurs raisons (`details.reason`) que
  le serveur dit déjà en quatre locales (86-1, AC-18) : l'écran montre **le message du serveur** (repli de `refusalText`),
  sans seconde table de raisons. Réversible : oui.
- **C-2-16** — **Pas de garde Rust** : 86-1 n'expose aucune liste close des codes de refus de ces routes dans
  `kesh-core` (elle ne pose que le mappeur d'`errors.rs`), et le numéro G34 est déjà pris (83-5b) : la fiche d'origine
  prévoyait un G34 « si 86-1 expose les listes ». La garantie est un test Vitest qui fige les codes exacts des tables
  et leurs clés dans les quatre catalogues (AC-12) ; le Change Log le dit. Si 86-1 livre des listes closes, une garde
  G35 les égale aux tables (réemploi de `cles_d_une_table`). Réversible : oui.

## Critères d'acceptation

### La section et ses données

1. **AC-1 — Montage et accès.** `VatSettingsScreen` monte `VatActivitiesSection` après la section *Années*
   (`data-testid="vat-activities-section"`), en lui passant `years` (`data.years`) ; la page reste réservée à
   l'Administrateur (`+page.ts` inchangé). La section charge `GET /api/v1/vat-activities?includeInactive=true`
   (D-1) puis les taux nets de chaque activité (C-2-3) ; chargement, erreur (`vat-activities-load-error`) et liste vide
   (`vat-activities-empty`, « Aucune activité. ») ont chacun leur état ; une erreur de la section n'empêche pas le
   reste de l'écran. Phrase d'aide (C-2-2). *Test* : Vitest du composant (bouchon du client) — les quatre états ; un
   échec du chargement des activités laisse les sections *Inscriptions* et *Années* rendues.
2. **AC-2 — Liste.** Une ligne par activité (`vat-activities-row`, `data-activity-number`), triée par numéro :
   numéro, libellé, état (*active* / *inactive*, la case « afficher les inactives » décochée par défaut filtre côté
   client), marque *employée* si `inUse`, actions *Modifier*, *Désactiver* / *Réactiver*, *Supprimer*, *Ajouter un taux* et
   *Proposer les codes* (C-2-6). Sous la liste, la zone réservée aux parts (C-2-13). Sous chaque ligne, le sous-tableau
   des taux (AC-5).

### Créer, modifier, désactiver, supprimer une activité

3. **AC-3 — Créer et modifier.** Dialogue (`vat-activities-dialog`) : numéro (`vat-activities-number`) et libellé
   (`vat-activities-label`). Validation client avant envoi (`vat-activities.validate.ts`, fonction pure
   `validateActivityForm`) : numéro vide, ou ni cinq chiffres ni `T` suivi de quatre chiffres (`^\d{5}$|^T\d{4}$`,
   jugé sur le texte sans espaces de tête et de queue) ; libellé vide ou de plus de **128 caractères** (86-1, AC-2 : `VARCHAR(128)` ; constante `ACTIVITY_LABEL_MAX_LEN`
   du module de validation, **miroir** de la borne du serveur, son test la nomme). Création : `POST /vat-activities` ; modification : `PUT /vat-activities/{id}` avec `version` (corps plein :
   `activityNumber`, `label`, `active`). Refus serveur (`VAT_ACTIVITY_INVALID` : message du serveur ; `409 VAT_ACTIVITY_DUPLICATE` : numéro déjà pris, champ
   numéro signalé ; `409 VAT_ACTIVITY_IN_USE` : le numéro d'une activité employée ne change pas, 86-1 Q-1-3 — le champ
   numéro est **en lecture seule** quand `inUse`, et le refus reste traduit si l'activité est devenue employée entre
   deux lectures ; `400 VAT_NET_RATE_TECHNICAL_MISMATCH` d'un `PUT` qui passe le numéro à un code technique alors qu'un
   taux existant diffère ; `404 VAT_ACTIVITY_NOT_FOUND`) affichés par `refusalText` des activités (AC-12) ; conflit de version ou activité disparue → message, liste
   relue, dialogue repris sur la ligne à jour ou fermé (patron `rafraichirDialogue`). Après une création réussie (`201 { activity, codeProposal }`), le
   dialogue de proposition s'ouvre (AC-8) si `codeProposal.codes` n'est pas vide. *Tests* : Vitest de
   `validateActivityForm` (libellé de 128 caractères ✓, 129 ✗ ; table : `12345` ✓, `T0001` ✓, `1234` ✗, `123456` ✗, `t0001` ✗, `T12345` ✗, `ABCDE` ✗,
   ` 12345 ` ✓ envoyé `12345`) ; Vitest du dialogue (corps envoyé, version au `PUT`).
4. **AC-4 — Désactiver, réactiver, supprimer.** *Désactiver* / *Réactiver* : `PUT` plein des valeurs reçues avec
   `active` inversé et `version` ; la confirmation de désactivation dit que les codes restent actifs (C-2-12).
   *Supprimer* : confirmation, `DELETE /vat-activities/{id}` avec `{ version }` ; `409 VAT_ACTIVITY_IN_USE` → message
   traduit qui **propose la désactivation** (bouton *Désactiver plutôt* dans le même dialogue) ; le bouton
   *Supprimer* reste offert même si `inUse` (le serveur décide ; l'infobulle dit « employée : se désactive »). *Tests* :
   Vitest — désactivation envoie tous les champs reçus ; 409 `VAT_ACTIVITY_IN_USE` → texte et bouton de repli, qui
   envoie le `PUT` de désactivation.

### Les taux nets par année

5. **AC-5 — Lire, saisir, modifier, supprimer un taux.** Sous-tableau par activité (`vat-activities-rates-<id>`) :
   année, méthode (`vatMethodLabel`), taux (au séparateur de la locale, « % »), *taux propre* (Oui/Non), date de la
   décision (`formatSwissDate`), référence, avertissements (AC-7), actions *Modifier*, *Supprimer*. Dialogue
   (`vat-activities-rate-dialog`) : année (entier, figée en modification), méthode (C-2-9), taux, case *Taux propre de
   l'activité* (cochée par défaut, C-0-8) avec une phrase d'aide (« décochez si l'AFC applique à cette activité le
   taux d'une autre »), date de la décision (facultative), référence (facultative, **64 caractères** au plus, 86-1 AC-3, miroir `AFC_REFERENCE_MAX_LEN`). Année : entier de 1000 à
9999 (`VAT_NET_RATE_INVALID`, `year_invalid`).
   Validation client `validateNetRateInput` = `validateRateInput` (réemployé, **sans copie**) + « strictement positif »
   (`0` refusé). Envoi `PUT /vat-activities/{id}/net-rates/{year}` (corps `{ method, rate, ownRate, grantedOn,
   afcReference, version? }`, `version` en modification seulement, date et référence vides envoyées `null` ; réponse
   `201` à la création, `200` au remplacement, `{ netRate, warnings }`).
   Suppression : `DELETE …/net-rates/{year}` avec `{ version }`. Refus : `VAT_NET_RATE_INVALID` (message du serveur, C-2-15), `VAT_NET_RATE_TECHNICAL_MISMATCH` (« le code technique de
   cette activité impose le taux de la norme » — sans chiffre : 86-1 ne fixe pas l'unité de `expectedRate`). **`409
   VAT_NET_RATE_FROZEN` n'existe pas à cette story** (86-5a l'ajoute aux trois chemins d'écriture des taux, 86-1) :
   un code de refus inconnu de la table montre le message du serveur, et 86-5a ajoute son libellé et son test.
   *Tests* : Vitest de `validateNetRateInput` (`0` ✗, `0.01` ✓, `100` ✓, `100.01` ✗, `6.234` ✗, vide ✗) ;
   Vitest du dialogue (corps, `null` des facultatifs, version) ; refus `VAT_NET_RATE_TECHNICAL_MISMATCH` affiché,
   dialogue ouvert.
6. **AC-6 — Taux annuel, limite écrite.** Le dialogue d'un taux porte la phrase « Un taux vaut pour toute l'année
   civile ; un changement décidé par l'AFC en cours d'année n'est pas pris en charge (voir le manuel). » Aucune date de
   début dans l'année n'est saisie (C-0-7).
7. **AC-7 — Avertissement de méthode.** Un taux dont la réponse porte `VAT_NET_RATE_METHOD_MISMATCH` (C-2-8) montre
   dans sa ligne une marque (`vat-activities-rate-warning`, `data-code`) et le texte traduit (« Année { $year } : ce
   taux est de la méthode { $method }, l'année est réglée en { $yearMethod }. », valeurs de la ligne et de `years`,
   C-2-8) ; un enregistrement qui le fait
   apparaître passe le dialogue à une étape d'information (*Fermer*) au lieu de le fermer. **Jamais bloquant** :
   l'enregistrement est déjà fait. *Test* : Vitest — réponse `PUT` avec l'avertissement → étape d'information, taux
   affiché dans la liste ; réponse sans avertissement → dialogue fermé. *Mutation M5.*

### Les codes proposés

8. **AC-8 — Proposition, rien d'office.** Dialogue de proposition (`vat-activities-proposal-dialog`, C-2-6), alimenté
   par `codeProposal` de la réponse du `POST /vat-activities` ou par `GET …/{id}/code-proposal` : une ligne par code
   proposé (case `vat-activities-proposal-code`, **état initial = `selected` du serveur**, champs code court et libellé
   modifiables, catégorie et méthodes en lecture ; `codeTaken` → case décochée et grisée jusqu'au changement du code
   court) ; sous chaque code, ses équivalences (`equivalences`, `reverseEquivalences` : case
   `vat-activities-proposal-equivalence`, texte « <code> → <code> pour la méthode <méthode> », les codes nommés par
   leur identifiant résolu dans la liste des codes) ; `equivalenceCandidates` plusieurs → phrase de rattachement
   manuel ; `existingEquivalences` → « déjà rattaché ; inchangé ». **Aucun appel d'écriture** à l'ouverture ni à *Plus
   tard*. Une équivalence dépendant d'un code décoché se décoche et se grise. *Tests* : Vitest — ouverture puis *Plus
   tard* : zéro appel d'écriture après la création de l'activité (espion du client ; *Mutation M3*) ; état initial lu
   de `selected` (normal cochée, les autres non) ; `codeTaken` décoché ; code décoché → ses équivalences grisées.
9. **AC-9 — Acceptation.** *Créer les codes cochés* envoie **un seul** `POST /vat-activities/{id}/codes` (C-2-7), corps
   `{ codes: [{ code, label, rateCategory, equivalences, reverseEquivalences }] }` construit par la fonction pure
   `corpsDeConfirmation(proposition, etat)` de `vat-activities-proposal.ts` : seulement les codes cochés, avec leurs
   noms éventuellement modifiés, et seulement les équivalences cochées dont le code l'est aussi ; aucune case cochée →
   bouton désactivé (le serveur exige 1 à 3 codes). Succès → compte rendu (« N codes créés », équivalences
   rattachées), puis relecture du magasin des activités, de la liste des codes de l'écran s'il y en a une et de la
   section. Refus (`409 VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR`) : message du serveur dans le dialogue, qui reste
   ouvert avec les cases telles quelles ; **rien n'est créé** (tout ou rien, 86-1 AC-21). *Tests* : Vitest du module pur
   (`corpsDeConfirmation` : code décoché → absent et ses équivalences aussi ; nom modifié repris ; *Mutation M2* : une
   équivalence d'un code décoché est envoyée) ; Vitest du dialogue : un seul appel, corps exact, refus affiché et
   dialogue ouvert, succès → compte rendu.

### L'activité à l'écran des codes et au sélecteur

10. **AC-10 — Écran des codes.** `VatCodeResponse` reçoit `activityId: number | null` (aucun résumé : C-2-4) ; `VatCodePayload` reçoit `activityId: number | null` ; **`payloadOf` le recopie** (le `PUT` remplace tout, 86-1 : sans lui,
    désactiver un code d'activité effacerait son activité) ; le corps du dialogue (`VatCodeDialog.svelte`,
    l. 248) l'envoie. La page `settings/vat-codes` ajoute la colonne *Activité* (`vat-codes-col-activity` ;
    « <numéro> <libellé> » lus du magasin des activités par `activityId` (C-2-4), « — » sans activité, marque si
    l'activité est inactive ;
    `data-testid="vat-codes-activity-<code>"`). Le dialogue ajoute le champ *Activité* (C-2-10 ;
    `data-testid="vat-codes-activity-select"`), alimenté par le magasin des activités (C-2-4).
    Validation client des règles d'un code d'activité (`validateVatCodeForm` étendu d'un champ `activityId` : méthode
    `effective` cochée, chiffre posé, catégorie absente → erreurs `activity-methods`, `activity-form-box`,
    `category-required` ; **et** une vente sans chiffre ni activité dont les méthodes comprennent `net_tax_rate` ou
    `flat_rate` → `activity-required`, règle de l'epic, 86-1 AC-12.3) ; le refus serveur de ces règles est le refus
    existant **`400 VALIDATION_ERROR` nommant le champ** (86-1, C-1-2 : `VAT_CODE_ACTIVITY_RULES` n'est pas créé) :
    le dialogue montre le message du serveur comme pour tout refus de règle, aucune table neuve. *Tests* : Vitest `payloadOf`
    (code d'activité → `activityId` recopié ; *Mutation M1*) ; Vitest du dialogue (activité choisie → genre `sale`,
    chiffre masqué, cases `effective` désactivées ; corps envoyé avec `activityId` ; vente sans activité cochée
    `net_tax_rate` → `activity-required` ; code employé → champ en lecture seule) ; test de la page (colonne).
11. **AC-11 — Sélecteur.** `libelleOption` (`vat-code-select.ts:179`, reçoit l'activité résolue par le magasin, C-2-4) : un code dont `activityId
    !== null` est libellé selon C-2-5 (clés littérales `vat-codes-select-option-activity` et `…-activity-no-rate` ; **activité
    non résolue** → libellé sans la partie activité, aucune erreur) ; un code
    d'activité **renommé** (code court quelconque) l'est aussi — **la reconnaissance passe par `activityId`, jamais par
    le nom** (*Mutation M4*). `libelleMarque` ajoute « (activité inactive) » (`vat-codes-select-activity-inactive-mark`)
    si `activity.active === false`. `correspond` (l. 243) trouve un code par le numéro (début) et le libellé
    (sous-chaîne) de son activité. Aucun autre comportement du sélecteur ne change. *Tests* : `vat-code-select.test.ts`
    — libellé avec et sans taux, code renommé `XYZ` d'activité, marque inactive, recherche « 123 » et « conseil » ;
    tests existants verts.

### Libellés, documentation, preuves

12. **AC-12 — Libellés et i18n.** `frontend/src/lib/features/vat-activities/vat-activities-labels.ts` : table
    `VAT_ACTIVITIES_REFUSAL_LABELS` (code → `[suffixe, repli]` : `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
    `VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_TECHNICAL_MISMATCH` — les deux `…_INVALID` montrent le message du serveur,
    C-2-15) et table `VAT_ACTIVITIES_WARNING_LABELS` (`VAT_NET_RATE_METHOD_MISMATCH` ; les trois autres avertissements de
    l'epic sont de la 86-3, qui les ajoute), **à la forme imposée de G28** (une entrée par ligne, clé littérale, aucun
    commentaire dans le bloc) ; `refusalText` et `warningText` au patron de `vat-settings-labels.ts`. Aucun libellé de
    refus de règle de code (refus existant, C-2-15). Toutes les clés neuves (`vat-activities-*`, `vat-codes-*`) dans les
    **quatre** catalogues, aux mêmes variables ; `lint-i18n-ownership` vert ; `sitesTotal` (`i18n-keys.test.ts:1666`)
    **recompté** depuis la source et la ligne de commentaire qui l'accompagne écrite (« Story 86-2 : 5173 → N », N
    mesuré). **Garde** : un test Vitest `vat-activities-labels.test.ts` fige les codes exacts des deux tables, leurs
    clés dans les quatre catalogues, aux mêmes variables, et le repli au message du serveur d'un code inconnu (dont
    `VAT_NET_RATE_FROZEN`, de 86-5a) ; **pas de garde Rust** (C-2-16, écrit au Change Log).
13. **AC-13 — Audit.** Chaque geste qui écrit passe par une route de 86-1 qui écrit son entrée (`vat_activity.created`,
    `.updated`, `.deleted`, `vat_net_rate.set`, `.deleted` ; codes : `vat_code.created`, `.updated`) ; l'écran n'écrit
    rien à l'audit lui-même. L'E2E vérifie une entrée `vat_activity.created` et une `vat_net_rate.set` par
    `GET /api/v1/audit-log` (AC-15).
14. **AC-14 — RBAC et multi-société.** La section n'est rendue que dans la page réservée à l'Administrateur ; aucun
    identifiant de société n'est envoyé (la société vient de la session, 86-1). L'E2E vérifie qu'un Comptable est
    redirigé hors de *Paramètres → TVA* (patron de `vat-settings.spec.ts`) et que le sélecteur d'une écriture lui montre
    l'activité d'un code (lecture de `vat-codes`, tous rôles).
15. **AC-15 — E2E du parcours** : spec neuve `frontend/tests/e2e/vat-activities.spec.ts`, sur l'**année de Zurich**,
    numéro d'activité **unique par passage** (cinq chiffres tirés de l'horloge, jamais un numéro en dur), base persistante nettoyée en tête et en fin (**dans l'ordre des clés** : équivalence ajoutée au code suisse retirée
    par `PUT` (sinon le code créé est « employé » et sa suppression refusée), puis codes créés supprimés, taux, activité,
    année et inscription supprimées ; la spec échoue si elle ne vide pas tout). Mise en place par
    l'API : jeu suisse (idempotent), inscription couvrant l'année, année réglée en TDFN semestriel avec motif. Parcours
    à l'écran : (1) créer l'activité → dialogue de proposition → garder l'état proposé (code `normal` coché, les deux autres
    non), *Créer les codes cochés* → compte rendu « 1 code créé » ; le même dialogue rouvert par *Proposer les codes* dit
    `codeTaken` et « déjà rattaché » ; (2) *Paramètres → Codes TVA* : la ligne du code montre l'activité ; désactiver puis réactiver le code →
    l'activité reste (preuve bout à bout de M1) ; (3) saisir un taux TDFN de l'année (taux propre) ; puis régler
    l'année en méthode effective par l'API (motif fourni), relire l'écran : la ligne du taux porte l'avertissement de
    méthode (AC-7), sans rien bloquer ; remettre l'année en TDFN (par l'API) ; (4) tenter de supprimer
    l'activité employée → message et *Désactiver plutôt* ; (5) le sélecteur de code d'une écriture datée de l'année
    montre « act. <numéro> » (Comptable) ; (6) audit (AC-13). Captures à chaque état (AC-16).
16. **AC-16 — Captures** (thème clair, base de démonstration, `KESH_E2E_CAPTURES_DIR`, hors dépôt) : section vide ;
    liste avec une activité et deux taux ; dialogue d'activité (création, refus de numéro) ; dialogue de proposition
    (cochée, une équivalence « déjà rattachée ») ; compte rendu d'acceptation (et refus d'une acceptation, tout ou rien) ; dialogue de taux (création, refus
    `VAT_NET_RATE_TECHNICAL_MISMATCH` obtenu par l'API sur une activité `T…`) ; étape d'avertissement de méthode ; confirmation de
    désactivation ; refus de suppression avec *Désactiver plutôt* ; écran des codes avec la colonne *Activité* ;
    dialogue de code avec le champ *Activité* ; sélecteur ouvert sur un code d'activité. Jointes au Dev Agent Record
    et au prompt de la revue de code.
17. **AC-17 — Manuel et documentation.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (`.tex`
    seulement, **aucun PDF**) : sous `sec:parametres-tva`, un `\paragraph{Les activités et leurs taux nets.}`
    (`\label{sec:activites-tva}`) — numéro de l'AFC (cinq chiffres ou code technique), libellé, désactivation plutôt
    que suppression, taux par année et par méthode, taux propre ou non (et pourquoi Kesh ne déduit aucun taux),
    décision de l'AFC, avertissement de méthode, refus (code technique ; le taux figé par un décompte déposé viendra avec 86-5a), **limite :
    taux annuel, changement en cours d'année non pris en charge (issue de 86-1, numéro cité)**, codes proposés et leur
    confirmation, emplacement des parts « à venir » non écrit (86-3 l'écrira) ; sous `sec:codes-tva`, la colonne et le
    champ *Activité* et les règles d'un code d'activité ; sous `sec:selecteur-code-tva`, le libellé d'un code
    d'activité (le taux montré est le taux légal affiché, non le taux net). `docs/api-external.md` relu : aucune
    modification par cette story (contrat de 86-1) ; écrit au Dev Agent Record.
18. **AC-18 — Adresse de l'écran** (C-2-14, attente de 86-5b). `vat-activities.href.ts` exporte `VAT_ACTIVITIES_HREF` et
    `vatActivitiesHref(activityId?, year?)` ; la section porte `id="vat-activities"` ; `?activity=<id>&year=<année>` au
    chargement ouvre le dialogue du taux de cette activité et de cette année (création si le taux n'existe pas,
    modification sinon), **sans rien écrire**, et se vide de l'adresse à la fermeture ; un identifiant inconnu n'ouvre
    rien. *Tests* : Vitest — la constante et la fonction (forme exacte) ; section montée avec les deux paramètres →
    dialogue ouvert, année pré-remplie ; activité inconnue → rien.

## Tâches

- [ ] **T0 — Étape 0** (AC tous) : relire au code les dépendances D-1 à D-4 (routes, formes, proposition et confirmation,
  `activityId` de `vat-codes`) contre ce que 86-1 a **réellement livré** (la fiche 86-1 a été lue à la validation P1 ;
  le code peut s'en écarter) ; recontrôler les lignes citées par cette fiche à la tête du développement ; noter
  chaque écart et la décision prise au Change Log, ligne lue citée ; relever le numéro de l'issue de limite de 86-1
  (manuel, AC-17).
- [ ] **T1 — Types et client** (AC-1, 3, 4, 5, 10) : `vat-activities.types.ts`, `vat-activities.api.ts` (`listVatActivities`,
  `createVatActivity`, `updateVatActivity`, `deleteVatActivity`, `listNetRates`, `putNetRate`, `deleteNetRate`, et
  `getVatActivity`, `getCodeProposal`, `confirmCodes`) ; `vat-activities-store.svelte.ts` (C-2-4) ;
  `vat-activities.href.ts` (C-2-14) ; `vat-codes.types.ts` (`activityId`), `payloadOf`. Tests d'abord.
- [ ] **T2 — Validation et proposition pures** (AC-3, 5, 9) : `vat-activities.validate.ts` (`validateActivityForm`,
  `validateNetRateInput` sur `validateRateInput`), `vat-activities-proposal.ts` (`corpsDeConfirmation`, état initial depuis `selected`). Tests d'abord, mutations M2, M6.
- [ ] **T3 — Libellés** (AC-12) : `vat-activities-labels.ts` ; clés `vat-codes-*` neuves dans `vat-code-select.ts` et
  `VatCodeDialog.svelte` (champ *Activité*, erreurs `activity-*`).
- [ ] **T4 — Section** (AC-1 à 9, 13 côté écran, 18) : `VatActivitiesSection.svelte` (liste, dialogues d'activité, de taux,
  de proposition, compte rendu), montage dans `VatSettingsScreen.svelte` ; emplacement des parts (C-2-13).
- [ ] **T5 — Écran des codes et sélecteur** (AC-10, 11) : colonne, champ *Activité*, `validateVatCodeForm` étendu,
  `libelleOption`, `libelleMarque`, `correspond`.
- [ ] **T6 — i18n** (AC-12) : quatre catalogues, `lint-i18n-ownership`, `sitesTotal` recompté ; test Vitest des tables
  (pas de garde Rust, C-2-16).
- [ ] **T7 — E2E et captures** (AC-14, 15, 16).
- [ ] **T8 — Manuel** (AC-17) ; `docs/api-external.md` relu.
- [ ] **T9 — Gates** (ci-dessous) ; Dev Agent Record (décomptes recomptés depuis la source, périmètre déclaré).

## Dev Notes

### Ce que cette story ne fait pas

- Aucune route, aucune règle serveur, aucune migration (86-1). Aucun calcul de part ni avertissement des 10 % ou de
  la caducité (86-3 : emplacement seulement). Aucune proposition de code à la saisie (86-3). Aucun refus `VAT_NET_RATE_FROZEN` (86-5a). Aucun formulaire TDFN
  (86-5a, 86-5b). Aucune écriture de transition (86-8). Aucun changement des réglages par année (Epic 81).

### Séquence de l'écran

1. `VatSettingsScreen` charge ses données comme aujourd'hui ; `VatActivitiesSection years={data.years}` se monte
   quand `data` est là.
2. La section charge les activités, puis `Promise.all` des taux par activité ; une erreur d'un taux marque l'activité
   (« taux non chargés », relire) sans masquer les autres.
3. Création d'une activité → réponse `{ activity, codeProposal }` → dialogue de proposition (AC-8) → un seul
   `POST …/codes` (AC-9) → compte rendu → relecture des activités et des codes.
4. Taux : dialogue → `PUT` → réponse `{ netRate, warnings }` → fermeture ou étape d'information (AC-7) → relecture des taux de
   l'activité seule.

### Pièges

- **`PUT` plein des codes** : tout champ neuf de `VatCodePayload` doit passer par `payloadOf` **et** par le corps du
  dialogue ; c'est l'objet de M1 et de l'étape (2) de l'E2E. L'acceptation des codes proposés n'en fait pas partie
  (route de 86-1, C-2-7).
- **Aucun nom de code en dur** : ni `ACT`, ni `TVA`, ni `TVARED` dans le code de production de cette story ; le code suisse cible d'une équivalence vient de la proposition (identifiant du serveur), jamais d'une recherche par nom.
  Vérification : `grep -rnE "'ACT|\"ACT|'TVA(RED|HEB)?'" frontend/src/lib/features/vat-activities frontend/src/lib/features/vat-codes`
  attendu vide hors tests, au Dev Agent Record.
- **Taux décimal** : le taux part en **chaîne** (`decimalOf`), jamais `parseFloat` ; affiché par `tauxCourt`
  (`vat-code-select.ts`) ou `Intl.NumberFormat` sur la chaîne.
- **Svelte 5** : `<input type="number">` lié par `bind:value` donne un nombre ou `null` (`number-input.ts`) : passer par
  `decimalOf`/`integerOf`.
- **`lint-i18n-ownership`** : une clé `vat-activities-*` ne s'emploie que sous `features/vat-activities/` ; le montage
  dans `VatSettingsScreen` n'emploie aucune de ces clés.
- **E2E** : l'équivalence ajoutée au code suisse survit au passage si le nettoyage l'oublie, et la proposition
  suivante la dira « déjà rattaché » — le nettoyage la retire **avant** de supprimer le code créé, et vérifie.

### Fichiers

| Fichier | Nature |
|---|---|
| `frontend/src/lib/features/vat-activities/` : `VatActivitiesSection.svelte`, `vat-activities.types.ts`, `vat-activities.api.ts`, `vat-activities.validate.ts`, `vat-activities-proposal.ts`, `vat-activities-labels.ts`, `vat-activities-store.svelte.ts`, `vat-activities.href.ts`, et leurs `.test.ts` | neufs |
| `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte` (+ test) | montage |
| `frontend/src/lib/features/vat-codes/vat-codes.types.ts`, `vat-codes.api.ts`, `VatCodeDialog.svelte`, `vat-codes.validate.ts`, `vat-code-select.ts`, `VatCodeSelect.svelte` (magasin, C-2-4) (+ tests) | modifiés |
| `frontend/src/routes/(app)/settings/vat-codes/+page.svelte` (+ `vat-codes-page.test.ts`) | colonne, chargement des activités |
| `frontend/src/lib/shared/i18n-keys.test.ts` | `sitesTotal` recompté |
| `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` | clés neuves |

| `frontend/tests/e2e/vat-activities.spec.ts` | neuf |
| `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` | `.tex` seulement |

### Tests prescrits (tests d'abord : chacun rougit sans le code)

Vitest : `vat-activities.validate.test.ts`, `vat-activities-proposal.test.ts`, `vat-activities.api.test.ts` (URL,
verbes, corps, `version`), `vat-activities-labels.test.ts` (tables, repli au message serveur),
`VatActivitiesSection.test.ts` (états, dialogues, refus, avertissement, proposition, compte rendu),
`vat-codes.api.test.ts` (`payloadOf`), `VatCodeDialog.test.ts` (champ *Activité*), `vat-code-select.test.ts`,
`vat-codes-page.test.ts` (colonne), `VatSettingsScreen.test.ts` (montage), `vat-activities-store.test.ts` (un seul appel
partagé, relecture, activité introuvable), `VatCodeSelect.test.ts` (le magasin n'est appelé que si un code porte une
activité). E2E : `vat-activities.spec.ts`. Aucun test Rust (C-2-16).

### Mutations prescrites (règles critiques ; chacune doit rendre au moins un test rouge, relevé au Dev Agent Record)

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `payloadOf` ne recopie pas `activityId` | `vat-codes.api.test.ts` ; E2E étape (2) |
| M2 | `corpsDeConfirmation` envoie l'équivalence d'un code décoché (ou ignore `selected` du serveur) | `vat-activities-proposal.test.ts` |
| M3 | le dialogue de proposition écrit à l'ouverture (ou à *Plus tard*) | `VatActivitiesSection.test.ts` |
| M4 | `libelleOption` reconnaît un code d'activité au préfixe `ACT` au lieu d'`activityId` | `vat-code-select.test.ts` (code renommé `XYZ`) |
| M5 | l'avertissement de méthode ferme le dialogue sans le montrer, ou l'enregistrement est bloqué par lui | `VatActivitiesSection.test.ts` |
| M6 | `validateNetRateInput` admet `0` (ou recopie `validateRateInput` au lieu de l'appeler — vérifié par lecture) | `vat-activities.validate.test.ts` |
| M7 | le corps du `VatCodeDialog` omet `activityId` | `VatCodeDialog.test.ts` |

### Gates (au dernier commit de code de la story)

- Backend : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, **nextest
  complète** (catalogues `kesh-i18n` touchés — les gardes G28 à G34 de `textes_coherents.rs` les lisent ; la story ne
  touche pas `crates/kesh-db/`) — `scripts/test-fast.sh`, base remise à zéro avant.
- Frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`.
- E2E **partiel** : `vat-activities.spec.ts`, `vat-settings.spec.ts`, `vat-codes.spec.ts`,
  `journal-entry-vat-codes.spec.ts`, `account-vat-defaults.spec.ts` (sélecteur touché). gate-ci et E2E complet : fin
  d'epic.
- Le Dev Agent Record n'affirme que ce qui a tourné (CLAUDE.md § *Test Locally First*).

## Dépendances (à recontrôler à l'étape 0)

Fiche 86-1 lue à la validation P1 (`86-1-activites-taux-nets-serveur.md`, AC-17 à AC-22) : les formes ci-dessous en sont
recopiées ; à l'étape 0, les relire **au code** livré par 86-1.

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-1 | (a) **Routes** (AC-18 de 86-1) : `GET /api/v1/vat-activities?includeInactive=true` (tout rôle) → activités triées par numéro, chacune avec `inUse` ; `GET /{id}` ; `POST` corps `{ activityNumber, label }` → `201 { activity, codeProposal }` ; `PUT /{id}` corps `{ activityNumber, label, active, version }` ; `DELETE /{id}` corps `{ version }` → `204` ou `409 VAT_ACTIVITY_IN_USE` ; `GET /{id}/net-rates` → taux par année décroissante, chacun avec `warnings` ; `PUT /{id}/net-rates/{year}` → `201` (création, `version` omise) / `200` (remplacement, `version` exigée), `{ netRate, warnings }` ; `DELETE /{id}/net-rates/{year}` corps `{ version }` → `204` ; `GET /{id}/code-proposal` ; `POST /{id}/codes`. Mutations : Administrateur seul, fermées aux clés ; lectures : tout rôle. **Noms JSON des champs d'une activité et d'un taux** (`id`, `activityNumber`, `label`, `active`, `inUse`, `version` ; `year`, `method`, `rate`, `ownRate`, `grantedOn`, `afcReference`, `version`) : 86-1 ne les écrit qu'à moitié — à relire au code (T0). Longueurs : libellé **128**, référence **64** (86-1, AC-2 et AC-3). (b) **Proposition** (AC-20) : `codeProposal.codes[]` : `{ code, label, kind, rateCategory, methods, activityId, selected, codeTaken, equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }], equivalenceCandidates: [id], existingEquivalences: [{ codeId, method }] }` ; **confirmation** (AC-21) : `POST /{id}/codes` corps `{ codes: [{ code, label, rateCategory, equivalences, reverseEquivalences }] }` (1 à 3 entrées), tout ou rien, `409 VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]` si l'équivalence existe déjà ; la forme de la réponse de succès n'est pas fixée (l'écran n'en lit que le statut `201` et, si elle est là, la liste des codes créés). (c) **`vat-codes`** (AC-17) : chaque code rend **`activityId`** (nombre ou `null`, toujours présent) ; **aucun résumé `activity`** (d'où C-2-4) ; `POST`/`PUT` acceptent `activityId` ; un `PUT` sans `activityId` l'efface (remplacement complet : M1 le protège) ; un code employé ne change pas d'activité (`409 VAT_CODE_IN_USE`). (d) **Refus** : `400 VAT_ACTIVITY_INVALID` (`details.field`, `details.reason`), `409 VAT_ACTIVITY_DUPLICATE`, `404 VAT_ACTIVITY_NOT_FOUND`, `409 VAT_ACTIVITY_IN_USE` (suppression, et changement du numéro d'une activité employée), `400 VAT_NET_RATE_INVALID`, `400 VAT_NET_RATE_TECHNICAL_MISMATCH` (aussi au `PUT` d'activité) ; messages traduits côté serveur en quatre locales ; **`VAT_NET_RATE_FROZEN` : non** (86-5a). Règles d'un code d'activité : refus existant `400 VALIDATION_ERROR` nommant le champ (`activityId`, `methods`) ; `VAT_CODE_ACTIVITY_RULES` n'existe pas (C-1-2). Avertissement : `VAT_NET_RATE_METHOD_MISMATCH` (AC-10), forme des `params` non fixée. (e) Audit des cinq actions (AC-22 de 86-1). (f) L'issue de la limite du taux annuel, ouverte par 86-1 (tâche 11) : son numéro, cité au manuel (T0). |
| **D-2** | 86-3 | **Ce que 86-2 laisse** : la zone `vat-activities-shares-slot` et le snippet `parts` (C-2-13) ; le magasin des activités (`vat-activities-store.svelte.ts`, C-2-4), que 86-3 réemploie pour nommer l'activité d'un avertissement de saisie (AC-13 de 86-3) ; la table `VAT_ACTIVITIES_WARNING_LABELS` à compléter de `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`, `VAT_NET_RATE_MISSING` (et le test des tables à suivre) ; le libellé d'un code d'activité au sélecteur (AC-11). 86-3 ne recrée ni client ni types des activités. |
| **D-3** | 86-5a, 86-5b, 86-6, 86-8 | 86-5b réemploie `VAT_ACTIVITIES_HREF` / `vatActivitiesHref` (C-2-14, AC-18) ; 86-5a ajoute `409 VAT_NET_RATE_FROZEN` aux trois chemins d'écriture des taux **et** son libellé à `VAT_ACTIVITIES_REFUSAL_LABELS` (avec le test des tables) ; 86-6 réemploie `vat-activities.api.ts`, `.types.ts` et `-labels.ts` (aucun second client) et complète la méthode offerte au dialogue d'un taux par `rules.flatRateAllowed` (AC-19 de 86-6 : la section ne reçoit aujourd'hui que `years` ; 86-6 y ajoute ce qu'il lui faut) ; 86-8 met son dialogue de transitions sur l'écran des réglages, hors de cette section. |
| **D-4** | Epics 81, 82, 85 | Inchangés depuis `75f6a73c5` sur les fichiers cités (`VatSettingsScreen.svelte`, `vat-codes/*`, `vat-code-select.ts`) ; à la reprise des têtes des Epics 84 et 85 (C-0-1), recontrôle des lignes citées. **Epic 85** : ses fiches 85-4b et 85-7b emploient `VatCodeSelect` sans le modifier (lues à la validation P1) ; si l'Epic 85 modifie `VatCodeSelect` ou `payloadOf`, la fusion garde les deux intentions. |

## Inventaire des sites non résolus (AC qui ferment une classe)

- **Champ `activityId` perdu par un `PUT` plein de code** (AC-10) : ensemble clos des sites du frontend qui
  construisent un corps de `PUT /vat-codes/{id}` ou de `POST /vat-codes` — relevé à la tête par
  `grep -rn "updateVatCode\|createVatCode" frontend/src --include=*.ts --include=*.svelte | grep -v test` :
  `settings/vat-codes/+page.svelte:146` (`payloadOf`) et `VatCodeDialog.svelte` (corps l. 248, appels l. 262-263) ;
  l'acceptation des codes proposés passe par la route de 86-1 (`POST …/codes`) et n'y entre pas. Chacun envoie
  `activityId` ; la liste est
  recomptée à l'étape 0 et au Dev Agent Record. Angle mort assumé : les clients externes de l'API (contrat de 86-1,
  `docs/api-external.md`).
- **Code d'activité reconnu par son nom** (AC-11, principe 8) : sites du frontend qui décident du rendu d'un code —
  `libelleOption`, `libelleMarque`, `correspond`, `texteDeValeur` (`vat-code-select.ts`), colonne de la page des
  codes, dialogue des codes ; chacun lit `activityId` (et l'activité résolue par le magasin), aucun ne lit `code.code` pour en décider (grep de
  la section *Pièges*). Angle mort assumé : les libellés des codes du jeu (`codeLabel`), inchangés.

## Règle de splitting — aucune dérogation nécessaire

Au sens de la règle (crates Rust, paquets npm), la story touche `frontend` (un paquet npm : dossiers neuf
`vat-activities/`, `vat-settings/`, `vat-codes/`, la page des codes, une spec E2E) et `kesh-i18n` (catalogues) —
**deux modules** ; `docs/` n'est pas un module et aucun test Rust n'est écrit (C-2-16). Sous le seuil de cinq : ni
dérogation ni découpage. La dispersion dans le frontend (trois dossiers) reste un point d'attention de la revue de
code. Story déjà découpée au kickoff (serveur 86-1, écran 86-2) : non redécoupée.

## Notes de version (à assembler à la release)

- **Activités et taux nets** : *Paramètres → TVA* a une section *Activités* — numéro de l'AFC (cinq chiffres, ou code
  technique), libellé, et pour chaque année le taux net ou forfaitaire que l'AFC applique (taux propre ou non, date et
  référence de la décision). Une activité employée se désactive au lieu de se supprimer. Un taux d'une autre méthode
  que celle de l'année est signalé, sans bloquer ; un taux figé par un décompte déposé ne change plus. Limite : le taux
  vaut pour l'année civile entière.
- À la création d'une activité, Kesh **propose** son code TVA de vente et les équivalences avec le code de vente
  suisse ; rien n'est créé sans confirmation, et la confirmation est tout ou rien.
- L'écran des codes TVA montre l'activité de chaque code d'activité, et le sélecteur de code la nomme partout.

## Choix autonomes et questions produit

Choix : **C-2-1 à C-2-16** ci-dessus (à reporter au registre par l'orchestrateur).

- **Q-2-1** — Le sélecteur doit-il montrer le **taux net** de l'année à côté d'un code d'activité ? *Réponse retenue
  en attendant* : non — un code n'est pas un taux (principe 3) ; le sélecteur montre le taux légal affiché et
  l'activité ; le taux net se lit à l'écran des activités (et au formulaire TDFN, 86-5b).
- **Q-2-2** — Les cases de la proposition sont-elles **cochées** par défaut ? *Réponse retenue en attendant* : comme le
  serveur (`selected` : le code `normal` coché, les deux autres non), les équivalences cochées ; la confirmation est le
  bouton *Créer les codes cochés*, et *Plus tard* n'écrit rien (C-2-6).
- **Q-2-3** — Désactiver une activité désactive-t-il ses codes ? *Réponse retenue en attendant* : non, et la
  confirmation le dit (C-2-12).
- **Q-2-4** — La section s'affiche-t-elle sans année réglée en TDFN ou au taux forfaitaire ? *Réponse retenue en
  attendant* : oui, avec une phrase d'aide (C-2-2).
- **Q-2-5** — Quand le code suisse a déjà une équivalence pour la méthode (une autre activité), faut-il proposer de la
  **remplacer** ? *Réponse retenue en
  attendant* : non ; Kesh ne remplace jamais un rattachement choisi, il dit « déjà rattaché » (`existingEquivalences`,
  C-2-6) et le serveur refuse tout remplacement (C-2-7) ; l'utilisateur le change à l'écran des codes s'il le veut.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`bmad-create-story`, non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, fiche d'origine ; aucune passe précédente, donc aucun recyclage).
  Décompte avant remédiation : **0 CRITICAL, 2 HIGH, 5 MEDIUM, 5 LOW**. Axes exercés : cohérence avec la fiche 86-1
  (routes, formes, refus, RBAC, proposition et confirmation, `activityId`), sélecteur unique de l'Epic 82 et appelants
  de `listVatCodes`, `payloadOf` et ses sites, captures, E2E, i18n et garde G28, manuel, fiches sœurs 86-3, 86-5b,
  86-6, 86-8, Epic 85 (85-4b, 85-7b), droit (aucune constante écrite ici), absence de nom de code en dur,
  multi-société et RBAC. Lignes citées de la fiche recontrôlées au `grep -nF` (toutes justes à la tête du worktree,
  sauf G34, déjà pris). Remédié : **HIGH** proposition et acceptation réécrites sur ce que 86-1 prescrit
  (`codeProposal`, `selected`, `codeTaken`, `equivalenceCandidates`, `existingEquivalences`, `GET …/code-proposal`,
  `POST …/codes` atomique : C-2-6, C-2-7, AC-8, AC-9, M2, E2E) ; **HIGH** `activity` absent de `vat-codes` (86-1 ne rend
  que `activityId`) : magasin des activités chargé par `VatCodeSelect` (C-2-4, AC-10, AC-11) ; **MEDIUM** refus
  `VAT_ACTIVITY_DUPLICATE`, `_NOT_FOUND`, `_IN_USE` au `PUT` (numéro figé si employée), C-2-15 ; **MEDIUM**
  `VAT_NET_RATE_FROZEN` retiré (86-5a) ; **MEDIUM** `VAT_CODE_ACTIVITY_RULES` n'existe pas (refus existant) et règle
  client `activity-required` (86-1, AC-12.3) ; **MEDIUM** garde Rust abandonnée (G34 déjà pris, aucune liste close
  livrée par 86-1 : C-2-16, test Vitest) ; **MEDIUM** `VAT_ACTIVITIES_HREF` attendu par 86-5b (C-2-14, AC-18) ; LOW :
  longueurs 128 et 64, cellule de parts supprimée (C-2-13), `params` d'avertissement non lus (C-2-8), ordre du
  nettoyage E2E, dépendances et splitting (deux modules). Choix ajoutés : C-2-14 à C-2-16. Statut : `drafted`
  (des HIGH ont été remédiés : une passe de plus est requise).
