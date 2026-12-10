# Story 86-2 — Activités et taux nets, l'écran

Status: ready-for-dev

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
  (C-0-5) : l'écran des activités ; le serveur est 86-1, découpée (C-0-16) en **86-1a** (tables, règles pures,
  dépôts) et **86-1b** (routes, formes JSON, proposition et confirmation des codes, audit). Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`.
- **Aucune migration. Aucun changement de contrat de l'API** : l'écran consomme les routes de 86-1b (`vat-activities`,
  taux nets, `code-proposal`, `POST …/codes`) et le champ `activityId` de `vat-codes` posé par 86-1b (AC-3) (fiches
  86-1a et 86-1b relues à la validation P2 : les formes de la section « Dépendances » en sont recopiées). `docs/api-external.md` n'est pas touché par cette
  story (relu seulement, AC-17).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Contrôles visibles** : oui — captures d'écran de chaque état (AC-16).
- Modules : voir « Règle de splitting » (cinq modules métier au sens de la règle, à la limite sans la dépasser : aucune dérogation).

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
   au manuel, issue ouverte par 86-1b.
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
   86-5a2, qui l'ajoute à cet écran, AC-14 de 86-5a2). Les parts des activités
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
  `activityId` (86-1b, AC-3), non un résumé de l'activité — d'où le magasin des activités de C-2-4, chargé par le
  composant `VatCodeSelect` lui-même.
- **i18n** : catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (91 clés `vat-settings-`
  chacun) ; `frontend/scripts/lint-i18n-ownership.js` : une clé de feature ne s'emploie que dans le dossier qui porte
  son préfixe — d'où le dossier neuf `features/vat-activities/` et ses clés `vat-activities-*`, et des clés
  `vat-codes-*` pour ce qui vit dans `vat-codes/` ; `frontend/src/lib/shared/i18n-keys.test.ts:1666`
  (`sitesTotal: 5173` à `75f6a73c5` ; l'Epic 85 le change avant cette story) se **recompte** à la fin, depuis la valeur lue à T0.
- **E2E** : `frontend/tests/e2e/vat-settings.spec.ts` (inscription et année sur l'année de Zurich, nettoyage en tête
  et en fin, captures dans `KESH_E2E_CAPTURES_DIR`) — patron de la spec neuve.
- **Manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` — `\subsection{Paramètres TVA}`
  (`sec:parametres-tva`, l. 494), `\subsection{Codes TVA}` (`sec:codes-tva`, l. 701), `\paragraph{Le sélecteur de
  code TVA.}` (`sec:selecteur-code-tva`, l. 775).
- **Côté serveur, rien de 86-1a ni de 86-1b n'existe encore** : pas de route `vat-activities` (`grep -n vat-activities
  crates/kesh-api/src/lib.rs` vide), pas de `vat_codes.activity_id`. Cette story ne se développe qu'après 86-1b.

### Ce qui doit être préservé

- Le comportement complet de `VatSettingsScreen` (inscriptions, années, simulation, motif, conflits) : la section
  neuve n'y ajoute qu'un montage et une prop ; ses tests (`VatSettingsScreen.test.ts`) restent verts sans retouche
  autre que l'éventuel bouchon du client neuf.
- Le sélecteur : libellés, filtres, valeurs gardées, recherche des codes **sans** activité inchangés (tests
  `vat-code-select.test.ts`, `VatCodeSelect.test.ts` verts) ; seules les branches « code d'activité » s'ajoutent.
- G28, G31, G32 verts : aucune table gardée existante ne change de forme ; `VAT_CODE_RULES` (couples genre, chiffre,
  catégorie) **ne change pas** : les règles de 86-1b (AC-2 : activité, méthodes, `ActivityRequired`) portent sur
  `VatCodeRules.activity` et se reflètent dans `validateVatCodeForm`, hors du tableau que G31 égale (relu à T0 : si
  86-1b ajoute un couple au tableau, miroir).

## Décisions de la fiche (C-2-k : à reporter au registre par l'orchestrateur)

- **C-2-1** — **Composant neuf** `frontend/src/lib/features/vat-activities/VatActivitiesSection.svelte`, monté par
  `VatSettingsScreen` sous la section *Années* (titre « Activités (TDFN et taux forfaitaires) »), avec sa propre
  fenêtre d'activité et ses panneaux (C-2-17). Alternative : un onglet, ou tout dans `VatSettingsScreen` (664 lignes déjà ; une troisième famille de
  dialogues dans l'union `Dialogue` l'alourdirait). Réversible : oui.
- **C-2-2** — **La section est toujours affichée**, même sans année réglée en TDFN ou au taux forfaitaire : on prépare
  ses activités avant de régler l'année. Une phrase d'aide le dit (« Les activités servent aux années réglées en TDFN
  ou au taux forfaitaire »). Alternative : n'afficher la section qu'avec une telle année (cacherait les activités
  d'une société revenue à l'effective). Réversible : oui.
- **C-2-3** — **Les taux nets se lisent par activité** (`GET /vat-activities/{id}/net-rates`), en parallèle au
  chargement (une société a peu d'activités), et s'affichent sous chaque activité (sous-tableau par année).
  Alternative : chargement à l'ouverture d'une activité (un clic de plus pour voir l'essentiel). Réversible : oui.
- **C-2-4** — **L'activité d'un code se lit par `activityId` dans un magasin des activités, chargé par le sélecteur
  lui-même.** 86-1b (AC-3) ne rend que `activityId` dans `vat-codes` — aucun résumé `activity`. Le sélecteur est reçu de
  tous les écrans, dont plusieurs appellent `listVatCodes()` sans `CodesALaDate` : le magasin vit donc **dans le
  composant unique** `VatCodeSelect.svelte`, pas dans un chargeur. Fichier neuf `vat-activities/vat-activities-store.svelte.ts` :
  `ActivitesDeLaSociete` (module à instance partagée, un seul `GET /vat-activities?includeInactive=true` en vol ou en
  cache, `charger()`, `recharger()`, `parId(id)`), lisible par **tous les rôles** (lecture ouverte, 86-1b AC-4) ;
  `VatCodeSelect` l'appelle seulement si la liste de ses options porte un `activityId` non nul. Les fonctions du sélecteur restent pures
  (paramètre résolveur, ci-dessous). **Activité
  introuvable** (chargement échoué ou en cours) : le libellé du code d'activité s'affiche sans la partie activité, sans
  erreur, et le sélecteur se relibelle au chargement. **Invalidation** : `charger()` rend le résultat gardé (un seul `GET` partagé) ; `recharger()` force la relecture. **Tout
  geste qui écrit une activité appelle `recharger()`** — création, modification, désactivation, réactivation, suppression
  (AC-3, AC-4) et confirmation des codes (AC-9) —, et les deux écrans qui **montrent** les activités (la section et la
  page des codes) appellent `recharger()` à leur montage, `VatCodeSelect` seulement `charger()` : sans cela un libellé
  renommé ou une activité désactivée resterait périmé au sélecteur et à la colonne d'une visite à l'autre. `parId(id)` rend l'`activity` entière du serveur (`{ id, activityNumber,
  label, active, inUse, version, … }`) ou `undefined` (86-3 en lit `activityNumber` et `label`) ; les fonctions pures
  du sélecteur (`libelleOption`, `libelleMarque`, `texteDeValeur`, `correspond`) reçoivent **un seul paramètre
  facultatif** `activite: (id: number) => Activity | undefined`, propagé tel quel, absent = libellé sans activité.
  Le même magasin sert la colonne de la page des codes et les
  avertissements de saisie de 86-3 (AC-13 de 86-3 : `ActivitesDeLaSociete.parId(id)`). Alternatives : un résumé
  `activity` rendu par `vat-codes` (proposé à 86-1 au rapport de validation P1, non retenu : 86-1b AC-3 rend `activityId`
  seul) ; charger les activités dans chaque écran appelant (sept sites, états d'erreur multipliés). Réversible :
  oui.
- **C-2-5** — **Libellé d'un code d'activité au sélecteur** : « <nom>, <taux> % (<CODE> · act. <numéro> <libellé de
  l'activité>) » — l'activité prend la place du chiffre, comme la juridiction d'un code étranger (C-1d-2) ; le taux
  affiché reste le **taux légal** de la catégorie à la date (`atDate.rate`), jamais le taux net (principe 3), formaté
  par **`formatSwissRate(rate, locale)`** (`amount-format.ts`, release) (C-0-24 : « 8,1 % » en `fr-CH`, « % » et espace insécable rendus par
  la fonction) ; les gabarits neufs reçoivent `{ $rate }` **déjà formaté, « % » compris** (aucun « % » dans un
  gabarit). Une
  activité désactivée ajoute la marque « (activité inactive) ». La recherche trouve aussi le numéro et le libellé de
  l'activité. Alternative : afficher le taux net de l'année (écarté : « un code n'est pas un taux » ; le sélecteur n'a
  pas l'année fiscale, seulement la date ; Q-2-1). Réversible : oui.
- **C-2-6** — **Proposition : lue du serveur, présentée, confirmée par un seul appel.** Après la création d'une activité,
  la réponse du `POST` porte `codeProposal` (86-1b, AC-6) ; l'écran ouvre le **panneau de proposition** (dans la page,
  non une fenêtre : C-2-17) qui la montre **telle que le serveur la rend** : pour chaque code proposé (`code`, `label` modifiables ; `rateCategory`, méthodes en lecture), une
  case **initialement cochée selon `selected`** du serveur (`normal` cochée, `reduced` et `special` non cochées : l'écran
  ne tranche pas à sa place) ; `codeTaken: true` → case décochée et grisée tant que le code court n'est pas changé ;
  l'équivalence du code proposé vers le code de vente suisse (`equivalences`) et celles que le code de vente recevrait
  (`reverseEquivalences`), **une case chacune, cochée**, grisées si le code proposé est décoché ;
  `equivalenceCandidates` (zéro ou plusieurs candidats : aucune équivalence proposée) → phrase « plusieurs codes de vente
  possibles : rattachez à l'écran des codes » ; les codes nommés par une équivalence se résolvent par leur identifiant
  dans la liste des codes que le panneau lit à son ouverture (`listVatCodes({ includeInactive: true })`, lecture seule ;
  identifiant non résolu → « code n° <id> ») ; `existingEquivalences` → ligne « déjà rattaché à <code> ; inchangé ».
  Boutons *Créer les codes cochés* et *Plus tard*. **Rien n'est écrit avant le clic ; *Plus tard* n'écrit rien.** *Proposer
  les codes* rouvre la proposition d'une activité **active** par `GET /vat-activities/{id}/code-proposal` (le serveur dit
  `codeTaken` et ne propose rien de déjà fait ; une activité **inactive** n'a aucune proposition, `codes: []`, C-1b-4 de
  86-1b : l'action est désactivée, C-2-20). Les noms de code et de catégorie
  viennent du serveur : l'écran n'écrit ni `ACT` ni catégorie. Réversible : oui.
- **C-2-7** — **Acceptation : `POST /vat-activities/{id}/codes`, tout ou rien.** 86-1b livre la route atomique (AC-7) que
  la première rédaction de cette fiche ne connaissait pas : l'écran envoie `{ codes: [{ code, label, rateCategory,
  equivalences, reverseEquivalences }] }` **réduit à ce qui est coché et confirmé** (une équivalence dont le code est
  décoché n'est pas envoyée), et c'est le serveur qui crée les codes, pose les équivalences, **refuse de remplacer** une
  équivalence existante (`400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]`) et audite. Un refus annule
  tout (`409 VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR`) : le message du serveur s'affiche dans le panneau, qui reste
  ouvert, rien n'est créé. Aucun `PUT` du code suisse par l'écran, aucun `payloadOf` dans ce parcours (le risque « champ
  oublié » ne s'y pose donc pas). Réponse `201 { codes, updatedCodes }` (86-1b AC-4, AC-7, C-1-14) : compte rendu lu
  **de la réponse** — « N codes créés » (`codes.length`) et, par code de `updatedCodes`, l'équivalence rattachée ; les
  codes de vente de `updatedCodes` ont une **nouvelle `version`** : l'écran ne garde aucun code lu avant la confirmation
  (la liste du panneau est jetée à sa fermeture, le magasin des activités et la page des codes relisent), si bien
  qu'aucun `PUT` ne part d'une version périmée (`409 OPTIMISTIC_LOCK_CONFLICT` sinon, 86-1b AC-7). Alternative
  écartée : les routes `vat-codes` en plusieurs appels (non atomique). Réversible : oui.
- **C-2-8** — **Avertissement de méthode** : `VAT_NET_RATE_METHOD_MISMATCH` est **lu du serveur** (86-1a, AC-10 ;
  rendu par 86-1b, AC-4 : `warnings` de chaque taux à la lecture, `{ netRate, warnings }` à l'écriture) et affiché dans
  la ligne du taux et, après un enregistrement qui le fait apparaître, dans le panneau du taux (étape d'information,
  *Fermer*) — une seule source, le serveur. Le texte lit **les `params` du serveur** `{ year, method, yearMethod }`
  (86-1b AC-4), les deux méthodes libellées par `vatMethodLabel` ; `years` n'y sert pas (aucune seconde source).
  Aucun calcul client du cas. Réversible : oui.
- **C-2-9** — **Méthode proposée** dans le panneau d'un taux : celle de l'année si elle est `net_tax_rate` ou
  `flat_rate`, sinon `net_tax_rate` ; `flat_rate` n'est offert que si l'année est au taux forfaitaire ou si le taux
  reçu l'est déjà (le serveur reste l'autorité, `VAT_NET_RATE_INVALID`). La règle « taux forfaitaire réservé aux
  associations » n'est pas recopiée ici : ex-86-6 (epic de suite) la complétera si elle le veut, sans promesse de
  cette story. Année proposée : celle du jour (Zurich) si
  l'activité n'a pas de taux pour elle, sinon la suivante après le plus grand taux saisi. Réversible : oui.
- **C-2-10** — **Activité dans le dialogue des codes** : champ *Activité* (liste des activités **actives**, plus
  l'activité reçue si elle est désactivée, marquée), offert pour le genre `sale` ; une activité choisie fixe le genre
  `sale`, masque le chiffre (`null`) et la part déductible (100), exige la catégorie et restreint les méthodes à
  `net_tax_rate`, `flat_rate` (cases `effective` désactivées et décochées). Code employé (`inUse`) : le champ est en
  lecture seule, comme genre, catégorie et méthodes (86-1b, AC-3 : `change_le_sens` compare `activity_id`, `409
  VAT_CODE_IN_USE`). **Règle de l'epic** (86-1b, AC-2.3, C-1-7) : une vente imposable sans chiffre valide en TDFN ou au
  taux forfaitaire **exige une activité** — le dialogue le dit avant l'envoi (`activity-required`), **avec les deux
  bornes du serveur**, sans quoi l'écran bloquerait ce que le serveur admet : (a) la règle ne vaut que pour un code de
  juridiction `CH` (86-1b C-1-16 ; un code étranger ne reçoit ni l'erreur ni le champ *Activité*, `ActivityNotSwiss`) ;
  (b) en **modification**, elle ne s'applique pas à un code lu **déjà** dans ce cas (vente, sans chiffre, sans
  activité, valide pour au moins une des deux méthodes) tant que les méthodes `net_tax_rate`/`flat_rate` du formulaire
  sont incluses dans celles du code lu (tolérance de l'existant, 86-1b AC-3, C-1-11) — elle ne juge que ce qui **ajoute** une de ces méthodes ou crée le code. Réversible : oui.
- **C-2-11** — **Aucune figure neuve au manuel** : les captures vont aux journaux de la story (`kesh-gate-logs/`) ; le
  manuel décrit la section en texte. Alternative : une figure PNG sous `docs/manual/fr/screenshots/` (possible à la
  86-9 si le mainteneur la veut). Réversible : oui.
- **C-2-12** — **Désactiver une activité ne touche pas ses codes** : la confirmation le dit (« ses codes restent
  actifs ; désactivez-les à l'écran des codes ») ; aucune désactivation en cascade (un geste n'en fait pas un autre
  d'office). Réversible : oui.
- **C-2-13** — **Emplacement des parts (86-3)** : une zone vide `<div data-testid="vat-activities-shares-slot">` de
  `VatActivitiesSection`, sous la liste ; **aucune prop ni `{#snippet}`** (une prop sans appelant dans 86-2 serait du code
  mort). 86-3 y monte lui-même son panneau (`<VatActivitySharesPanel {years} />`, fichier du même répertoire ; `years`
  est déjà une prop de la section, AC-1) sans déplacer la mise en page. Alternative écartée : un snippet `parts` passé
  par `VatSettingsScreen` (une indirection de plus, et un montage à retoucher hors du répertoire). Aucune cellule de parts par ligne (le panneau de 86-3 est un
  tableau à lui : une cellule vide par ligne serait du balisage mort). Réversible : oui.
- **C-2-14** — **Adresse de l'écran** (attente de 86-5b, D-2) : `vat-activities/vat-activities.href.ts` exporte
  `VAT_ACTIVITIES_HREF = '/settings/vat#vat-activities'` et `vatActivitiesHref(activityId?, year?)` qui rend
  `/settings/vat?activity=<id>&year=<année>#vat-activities` (la requête **avant** l'ancre ; sans paramètre, la
  constante elle-même) ; la section porte `id="vat-activities"` et, si les deux paramètres sont là au
  chargement, **ouvre le panneau du taux de cette activité et de cette année** (création ou modification ; panneau de
  la page, C-2-17), sans rien écrire. Réversible : oui.
- **C-2-15** — **Quels refus l'écran traduit lui-même** : `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
  `VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_TECHNICAL_MISMATCH` (leur libellé dépend de la fenêtre ou du panneau : proposition de désactiver,
  recharger…). `VAT_ACTIVITY_INVALID` et `VAT_NET_RATE_INVALID` portent chacun plusieurs raisons (`details.reason`) que
  le serveur dit déjà en quatre locales (86-1b, AC-4) : l'écran montre **le message du serveur** (repli de `refusalText`),
  sans seconde table de raisons. Réversible : oui.
- **C-2-16** — **Pas de garde Rust** : 86-1b n'expose aucune liste close des codes de refus de ces routes dans
  `kesh-core` (elle ne pose que le mappeur d'`errors.rs`), et le numéro G34 est déjà pris (83-5b) : la fiche d'origine
  prévoyait un G34 « si 86-1 expose les listes ». La garantie est un test Vitest qui fige les codes exacts des tables
  et leurs clés dans les quatre catalogues (AC-12) ; le Change Log le dit. Si 86-1b livre des listes closes, une garde
  G35 les égale aux tables (réemploi de `cles_d_une_table`). Réversible : oui.
- **C-2-17** — **Règle d'interface du 10.12 (C-0-22), chaque formulaire et dialogue classé** :

  | Formulaire ou dialogue | Champs | Classe | Forme retenue |
  |---|---|---|---|
  | Activité, création et modification (`vat-activities-dialog`) | 2 (numéro, libellé) | moins de quatre champs | **fenêtre** (dialogue) : ce sont les seuls champs d'une activité, l'état *active* passe par *Désactiver* / *Réactiver* |
  | Taux net d'une année (`vat-activities-rate-panel`) | 6 (année, méthode, taux, taux propre, date, référence) | quatre champs ou plus | **panneau de la page**, ouvert sous la ligne de l'activité, avec son étape d'information (AC-7) |
  | Proposition des codes (`vat-activities-proposal-panel`) | 3 par code proposé (case, code court, libellé) + une case par équivalence, jusqu'à trois codes | quatre champs ou plus | **panneau de la page**, sous la ligne de l'activité, avec son compte rendu (AC-9) |
  | Désactiver une activité, supprimer une activité (avec *Désactiver plutôt*) | 0 | confirmation | **fenêtre de confirmation** |
  | Code TVA (`VatCodeDialog`, Epic 81, existant) | 9 avec le champ *Activité* | quatre champs ou plus | **inchangé dans cette story** (C-2-18) |

  Patron du panneau : composant rendu dans le flux de la page, non dans un `Dialog` — comme
  `LetteringGroupPanel` (`features/open-items/OpenItemsScreen.svelte:483`, `LetteringGroupPanel.svelte:55-65` : une
  `<section>` bordée, un titre `h2`, un bouton *Fermer*). **Ce que le patron n'a pas et que cette story prescrit** (le
  patron ne gère ni Échap ni focus : `grep -n "Escape\|focus" LetteringGroupPanel.svelte` vide) : touche Échap qui
  ferme, focus porté au premier champ à l'ouverture et rendu au bouton qui l'a ouvert à la fermeture, chacun testé ; un seul panneau ouvert
  à la fois dans la section (en ouvrir un autre ferme le premier, sans rien écrire). L'activité n'est pas une « fiche à
  historique » au sens de la règle : ses taux par année se lisent déjà dans la page, sous sa ligne (C-2-3) — aucune page
  entière (Q-2-6). Réversible : oui.
- **C-2-18** — **Le dialogue des codes reste un dialogue dans cette story** : 86-2 n'y ajoute qu'un champ (*Activité*) ;
  le passer en panneau (règle C-0-22, neuf champs) changerait l'écran des codes de l'Epic 81 et ses tests et E2E
  (`vat-codes.spec.ts`), hors du sujet des activités. Le point est **tracé** : une issue à ouvrir par l'orchestrateur
  (« écran des codes TVA : formulaire en panneau, règle du 10.12 »), « À reprendre ailleurs » du rapport de validation
  P2 ; Q-2-6 le pose au mainteneur. Alternative : la conversion dans cette story (troisième dossier lourd touché).
  Réversible : oui.
- **C-2-20** — **Activité inactive : pas de proposition** (86-1b C-1b-4 et AC-7, reprise croisée). Le serveur rend
  `codes: []` pour une activité inactive (lecture de `…/code-proposal` et réponse du `POST /vat-activities`) et refuse sa
  confirmation (`400 VALIDATION_ERROR` nommant `activityId`). L'action *Proposer les codes* est donc **désactivée** sur
  une activité inactive, avec l'infobulle « Réactivez l'activité pour proposer ses codes. » (`vat-activities-proposal-inactive-hint`),
  portée par un `<span class="inline-flex" title=…>` qui enveloppe le bouton désactivé, et par le `title` du bouton (un
  bouton désactivé ne reçoit pas le survol : patron de `settings/fiscal-years/+page.svelte:551-557`) ;
  une proposition reçue **vide** (activité créée inactive par `POST` avec `active: false`, ou devenue inactive entre deux lectures) montre la phrase « Aucun code à
  proposer pour cette activité. » (`vat-activities-proposal-empty`), sans bouton de création (*Plus tard* seul, qui ferme le panneau) ; un refus de confirmation
  d'une activité devenue inactive montre le message du serveur dans le panneau (AC-9), qui reste ouvert. Alternative
  écartée : offrir l'action et laisser le serveur refuser (un écran qui propose ce qui est voué au refus). Réversible : oui.
- **C-2-19** — **Retiré à la validation P4, remplacé par C-0-24** (registre). Il prescrivait `tauxCourt` + un « % »
  porté par le gabarit, et l'alignement par 86-2 des trois gabarits existants du sélecteur : les deux sont contraires
  à C-0-24, et l'alignement est fait par 85-4b (AC-18 et C-4b-12 de 85-4b). Ce qui vaut désormais : **tout taux montré
  par cette story** (taux net de la liste et du panneau, taux légal du sélecteur, taux attendu d'un refus
  `VAT_NET_RATE_TECHNICAL_MISMATCH`) passe par **`formatSwissRate(rate, locale)`** (`amount-format.ts`, release) (aujourd'hui
  `features/products/product-helpers.ts:43`, sans locale, « 8.10% » : 85-4b l'adapte **et le déplace** dans
  `features/vat-codes/vat-code-select.ts`, près de `tauxCourt`, C-4b-12 — la story l'importe de là, relu à T0), locale lue par `i18nLocale()`
  comme `VatCodeSelect.svelte:94` ; les gabarits neufs reçoivent `{ $rate }` / `{ $expectedRate }` **déjà formatés,
  « % » compris** ; ni `tauxCourt` appelé par cette story, ni « % » dans une clé de catalogue, ni nouvelle fonction de
  format. L'API reste au point (`"7.80"`) : la valeur envoyée vient de `decimalOf`, jamais de la chaîne affichée. Le
  numéro n'est pas réattribué.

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
   *Proposer les codes* (C-2-6 ; désactivée si l'activité est inactive, C-2-20) ; *Ajouter un taux*, *Modifier* d'un taux et *Proposer les codes* ouvrent leur
   **panneau sous la ligne de l'activité** (C-2-17). Sous la liste, la zone réservée aux parts (C-2-13). Sous chaque ligne, le sous-tableau
   des taux (AC-5).

### Créer, modifier, désactiver, supprimer une activité

3. **AC-3 — Créer et modifier.** Fenêtre (`vat-activities-dialog` ; deux champs : C-2-17) : numéro (`vat-activities-number`) et libellé
   (`vat-activities-label`). Validation client avant envoi (`vat-activities.validate.ts`, fonction pure
   `validateActivityForm`) : numéro vide, ou ni cinq chiffres ni `T` suivi de quatre chiffres (`^\d{5}$|^T\d{4}$`,
   jugé sur le texte sans espaces de tête et de queue) ; libellé vide ou de plus de **128 caractères** (86-1a, AC-2 : `VARCHAR(128)` ; 86-1b AC-4 : « libellé 128 caractères » ; constante `ACTIVITY_LABEL_MAX_LEN`
   du module de validation, **miroir** de la borne du serveur, son test la nomme). Création : `POST /vat-activities` ; modification : `PUT /vat-activities/{id}` avec `version` (corps plein :
   `activityNumber`, `label`, `active`). Refus serveur (`VAT_ACTIVITY_INVALID` : message du serveur ; `409 VAT_ACTIVITY_DUPLICATE` : numéro déjà pris, champ
   numéro signalé ; `409 VAT_ACTIVITY_IN_USE` : le numéro d'une activité employée ne change pas, 86-1b Q-1-3 — le champ
   numéro est **en lecture seule** quand `inUse`, et le refus reste traduit si l'activité est devenue employée entre
   deux lectures ; `400 VAT_NET_RATE_TECHNICAL_MISMATCH` d'un `PUT` qui passe le numéro à un code technique alors qu'un
   taux existant diffère ; `404 VAT_ACTIVITY_NOT_FOUND`) affichés par `refusalText` des activités (AC-12) ; conflit de version ou activité disparue → message, liste
   relue, dialogue repris sur la ligne à jour ou fermé (patron `rafraichirDialogue`). Après une création réussie (`201 { activity, codeProposal }`), la
   fenêtre se ferme et le panneau de proposition s'ouvre sous la ligne de l'activité (AC-8) si `codeProposal.codes`
   n'est pas vide. **Chaque écriture réussie (création, modification) relit le magasin des activités** (`recharger()`,
   C-2-4). *Tests* : Vitest de
   `validateActivityForm` (libellé de 128 caractères ✓, 129 ✗ ; table : `12345` ✓, `T0001` ✓, `1234` ✗, `123456` ✗, `t0001` ✗, `T12345` ✗, `ABCDE` ✗,
   ` 12345 ` ✓ envoyé `12345`) ; Vitest de la fenêtre (corps envoyé, version au `PUT`, relecture du magasin après succès).
4. **AC-4 — Désactiver, réactiver, supprimer.** *Désactiver* / *Réactiver* : `PUT` plein des valeurs reçues avec
   `active` inversé et `version` ; la confirmation de désactivation dit que les codes restent actifs (C-2-12).
   *Supprimer* : confirmation, `DELETE /vat-activities/{id}` avec `{ version }` ; `409 VAT_ACTIVITY_IN_USE` → message
   traduit qui **propose la désactivation** (bouton *Désactiver plutôt* dans la même fenêtre de confirmation) ; le bouton
   *Supprimer* reste offert même si `inUse` (le serveur décide ; l'infobulle dit « employée : se désactive »). Chaque écriture réussie (désactivation, réactivation,
   suppression) relit le magasin des activités (`recharger()`, C-2-4). *Tests* :
   Vitest — désactivation envoie tous les champs reçus ; 409 `VAT_ACTIVITY_IN_USE` → texte et bouton de repli, qui
   envoie le `PUT` de désactivation ; magasin relu après chaque écriture réussie (*Mutation M9*).

### Les taux nets par année

5. **AC-5 — Lire, saisir, modifier, supprimer un taux.** Sous-tableau par activité (`vat-activities-rates-<id>`) :
   année, méthode (`vatMethodLabel`), taux (`formatSwissRate(rate, locale)` : « 7,8 % » en `fr-CH`, C-0-24),
   *taux propre* (Oui/Non), date de la décision (`formatSwissDate`), référence, avertissements (AC-7), actions
   *Modifier*, *Supprimer*. **Panneau** du taux (`vat-activities-rate-panel`, sous la ligne de l'activité ; six
   champs : C-2-17) : année (entier, figée en modification), méthode (C-2-9), taux, case *Taux propre de
   l'activité* (cochée par défaut, C-0-8) avec une phrase d'aide (« décochez si l'AFC applique à cette activité le
   taux d'une autre »), date de la décision (facultative), référence (facultative, **64 caractères** au plus, 86-1a AC-3, miroir `AFC_REFERENCE_MAX_LEN`). Année : entier de 1000 à 9999, jugé par le client avant l'envoi ; une année du chemin que le serveur refuse rend `400 VALIDATION_ERROR` qui nomme `year` (86-1b AC-4 et C-1b-3 : **aucune raison `year_invalid`** de `VAT_NET_RATE_INVALID`), dont l'écran montre le message du serveur.
   Validation client `validateNetRateInput` = `validateRateInput` (réemployé, **sans copie**) + « strictement positif »
   (`0` refusé). Envoi `PUT /vat-activities/{id}/net-rates/{year}` (corps `{ method, rate, ownRate, grantedOn,
   afcReference, version? }`, `version` en modification seulement, date et référence vides envoyées `null` ; réponse
   `201` à la création, `200` au remplacement, `{ netRate, warnings }`).
   Suppression : `DELETE …/net-rates/{year}` avec `{ version }`. Refus : `VAT_NET_RATE_INVALID` (message du serveur, C-2-15), `VAT_NET_RATE_TECHNICAL_MISMATCH` (« le code technique de
   cette activité impose le taux de la norme, { $expectedRate } » — `details.expectedRate` est une chaîne décimale en
   pour-cent, `"3.00"`, 86-1b AC-4 ; passée à la clé déjà formatée par `formatSwissRate`, « 3 % » en `fr-CH`, C-0-24). **`409
   VAT_NET_RATE_FROZEN` n'existe pas à cette story** (86-5a2 l'ajoute aux trois chemins d'écriture des taux de 86-1b,
   avec son libellé à la table et son test, AC-14 de 86-5a2) : jusque-là, un code de refus inconnu de la table montre
   le message du serveur.
   *Tests* : Vitest de `validateNetRateInput` (`0` ✗, `0.01` ✓, `100` ✓, `100.01` ✗, `6.234` ✗, vide ✗) ;
   Vitest du panneau (corps, `null` des facultatifs, version, taux envoyé `"7.8"` à point quelle que soit la locale) ;
   refus `VAT_NET_RATE_TECHNICAL_MISMATCH` affiché avec « 3 % » (fr-CH), panneau ouvert ; ligne de la liste affichée
   « 7,8 % » en `fr-CH`.
6. **AC-6 — Taux annuel, limite écrite.** Le panneau d'un taux porte la phrase « Un taux vaut pour toute l'année
   civile ; un changement décidé par l'AFC en cours d'année n'est pas pris en charge (voir le manuel). » Aucune date de
   début dans l'année n'est saisie (C-0-7).
7. **AC-7 — Avertissement de méthode.** Un taux dont la réponse porte `VAT_NET_RATE_METHOD_MISMATCH` (C-2-8) montre
   dans sa ligne une marque (`vat-activities-rate-warning`, `data-code`) et le texte traduit (« Année { $year } : ce
   taux est de la méthode { $method }, l'année est réglée en { $yearMethod }. », valeurs lues des `params` de
   l'avertissement, `{ year, method, yearMethod }`, 86-1b AC-4, méthodes libellées par `vatMethodLabel`, C-2-8) ; un
   enregistrement qui le fait apparaître passe le panneau du taux à une étape d'information (*Fermer*) au lieu de le
   fermer. **Jamais bloquant** : l'enregistrement est déjà fait. *Test* : Vitest — réponse `PUT` avec l'avertissement
   (`params` dont `yearMethod` diffère de la méthode de `years` du composant : le texte suit les `params`) → étape
   d'information, taux affiché dans la liste ; réponse sans avertissement → panneau fermé. *Mutation M5.*

### Les codes proposés

8. **AC-8 — Proposition, rien d'office.** Panneau de proposition (`vat-activities-proposal-panel`, sous la ligne de
   l'activité, C-2-6, C-2-17), alimenté
   par `codeProposal` de la réponse du `POST /vat-activities` ou par `GET …/{id}/code-proposal` : une ligne par code
   proposé (case `vat-activities-proposal-code`, **état initial = `selected` du serveur**, champs code court et libellé
   modifiables, catégorie et méthodes en lecture ; `codeTaken` → case décochée et grisée jusqu'au changement du code
   court) ; sous chaque code, ses équivalences (`equivalences`, `reverseEquivalences` : case
   `vat-activities-proposal-equivalence`, texte « <code> → <code> pour la méthode <méthode> », les codes nommés par
   leur identifiant résolu dans la liste des codes que le panneau lit à son ouverture — `listVatCodes({ includeInactive:
   true })`, lecture seule ; non résolu → « code n° <id> », C-2-6) ; `equivalenceCandidates` plusieurs → phrase de rattachement
   manuel ; `existingEquivalences` → « déjà rattaché ; inchangé ». **Aucun appel d'écriture** à l'ouverture ni à *Plus
   tard*. Proposition **vide** (`codes: []`, activité créée inactive ou devenue inactive) → phrase « Aucun code à proposer pour cette activité. », aucun bouton de création (C-2-20). Une équivalence dépendant d'un code décoché se décoche et se grise. *Tests* : Vitest — ouverture puis *Plus
   tard* : zéro appel d'écriture après la création de l'activité (espion du client ; *Mutation M3*) ; état initial lu
   de `selected` (normal cochée, les autres non) ; `codeTaken` décoché ; code décoché → ses équivalences grisées ; activité inactive → *Proposer les codes* désactivée avec son infobulle, proposition vide → phrase et aucun bouton de création.
9. **AC-9 — Acceptation.** *Créer les codes cochés* envoie **un seul** `POST /vat-activities/{id}/codes` (C-2-7), corps
   `{ codes: [{ code, label, rateCategory, equivalences, reverseEquivalences }] }` construit par la fonction pure
   `corpsDeConfirmation(proposition, etat)` de `vat-activities-proposal.ts` : seulement les codes cochés, avec leurs
   noms éventuellement modifiés, et seulement les équivalences cochées dont le code l'est aussi ; aucune case cochée →
   bouton désactivé (le serveur exige 1 à 3 codes). Succès (`201 { codes, updatedCodes }`, 86-1b AC-4, C-1-14) →
   compte rendu lu de la réponse (« N codes créés » = `codes.length` ; une ligne par équivalence de chaque code de `updatedCodes` dont `equivalentCodeId` est l'identifiant d'un code de
   `codes`, « <code> rattaché à <code créé> » : aucune lecture supplémentaire), la liste des codes du panneau jetée (les `version` de `updatedCodes` l'ont
   périmée, C-2-7), puis relecture du magasin des activités (`recharger()`) et de la section. Refus (`409
   VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR`) : message du serveur dans le panneau, qui reste
   ouvert avec les cases telles quelles ; **rien n'est créé** (tout ou rien, 86-1b AC-7). *Tests* : Vitest du module pur
   (`corpsDeConfirmation` : code décoché → absent et ses équivalences aussi ; nom modifié repris ; *Mutation M2* : une
   équivalence d'un code décoché est envoyée) ; Vitest du panneau : un seul appel, corps exact, refus affiché et
   panneau ouvert, succès → compte rendu tiré de `codes` et `updatedCodes` de la réponse (bouchon : deux codes créés,
   un code mis à jour → « 2 codes créés » et une ligne de rattachement).

### L'activité à l'écran des codes et au sélecteur

10. **AC-10 — Écran des codes.** `VatCodeResponse` reçoit `activityId: number | null` (aucun résumé : C-2-4) ; `VatCodePayload` reçoit `activityId: number | null` ; **`payloadOf` le recopie** (le `PUT` remplace tout, 86-1b AC-3 : sans lui,
    désactiver un code d'activité effacerait son activité) ; le corps du dialogue (`VatCodeDialog.svelte`,
    l. 248) l'envoie. La page `settings/vat-codes` ajoute la colonne *Activité* (`vat-codes-col-activity` ;
    « <numéro> <libellé> » lus du magasin des activités par `activityId` (C-2-4), « — » sans activité, marque si
    l'activité est inactive ;
    `data-testid="vat-codes-activity-<code>"`). Le dialogue ajoute le champ *Activité* (C-2-10 ;
    `data-testid="vat-codes-activity-select"`), alimenté par le magasin des activités (C-2-4).
    Validation client des règles d'un code d'activité (`validateVatCodeForm` étendu d'un champ `activityId` : méthode
    `effective` cochée, chiffre posé, catégorie absente → erreurs `activity-methods`, `activity-form-box`,
    `category-required` ; **et** une vente sans chiffre ni activité dont les méthodes comprennent `net_tax_rate` ou
    `flat_rate` → `activity-required`, règle de l'epic, 86-1b AC-2.3 — **seulement** pour un code de juridiction `CH`,
    et, en modification, seulement si le formulaire **ajoute** `net_tax_rate` ou `flat_rate` aux méthodes du code lu,
    C-2-10, 86-1b C-1-11 et C-1-16 : `validateVatCodeForm` reçoit aussi `jurisdiction` — `juridiction` du dialogue,
    `VatCodeDialog.svelte:172` — et `original`, `{ kind, formBox, activityId, methods }` du code lu, `null` à la création :
    la tolérance suppose un code lu **déjà** vente sans chiffre ni activité, ce que les seules méthodes ne disent pas) ; le refus serveur de
    ces règles est le refus
    existant **`400 VALIDATION_ERROR` nommant le champ** (86-1b, C-1-2 : `VAT_CODE_ACTIVITY_RULES` n'est pas créé) :
    le dialogue montre le message du serveur comme pour tout refus de règle, aucune table neuve. *Tests* : Vitest `payloadOf`
    (code d'activité → `activityId` recopié ; *Mutation M1*) ; Vitest du dialogue (activité choisie → genre `sale`,
    chiffre masqué, cases `effective` désactivées ; corps envoyé avec `activityId` ; vente sans activité cochée
    `net_tax_rate` → `activity-required` ; **code lu déjà vente sans activité valide en TDFN, libellé seul changé →
    aucune erreur** ; ce même code auquel on ajoute `flat_rate` → `activity-required` ; **code lu achat (méthodes dont `net_tax_rate`) dont on change le genre en vente, méthodes inchangées → `activity-required`** (la tolérance ne vaut que pour un code lu déjà vente sans activité) ; code de juridiction `DE` sans
    activité valide en TDFN → aucune erreur ; code employé → champ en lecture seule) ; test de la page (colonne).
11. **AC-11 — Sélecteur.** `libelleOption` (`vat-code-select.ts:179`, reçoit l'activité résolue par le magasin, C-2-4) : un code dont `activityId
    !== null` est libellé selon C-2-5 (clés littérales `vat-codes-select-option-activity` et `…-activity-no-rate` ; **activité
    non résolue** → libellé sans la partie activité, aucune erreur) ; un code
    d'activité **renommé** (code court quelconque) l'est aussi — **la reconnaissance passe par `activityId`, jamais par
    le nom** (*Mutation M4*). `libelleMarque` ajoute « (activité inactive) » (`vat-codes-select-activity-inactive-mark`)
    si `activity.active === false`. `correspond` (l. 243) trouve un code par le numéro (début) et le libellé
    (sous-chaîne) de son activité. Taux formaté par `formatSwissRate(rate, locale)` (`amount-format.ts`, release), comme les autres options du
    sélecteur après 85-4b (C-0-24) ; les gabarits neufs `vat-codes-select-option-activity` reçoivent `{ $rate }` déjà
    formaté, sans « % » ; **les gabarits existants du sélecteur et les tests qui figent leur libellé ne sont pas
    touchés par cette story** (convertis par 85-4b, AC-18 de 85-4b, qui en tient l'inventaire). Aucun autre comportement
    du sélecteur ne change. *Tests* : `vat-code-select.test.ts`
    — libellé avec et sans taux (« 8,1 % » en `fr-CH`, la sortie de `formatSwissRate`), code renommé `XYZ` d'activité,
    marque inactive, recherche « 123 » et « conseil » ; tests existants verts dans la forme posée par 85-4b. À T0, si
    85-4b n'est pas dans la branche, la story s'arrête sur ce point et le signale (C-0-24 : « la fiche concernée le
    recontrôle à son étape 0 ») — elle ne réécrit ni `formatSwissRate` ni les gabarits existants.

### Libellés, documentation, preuves

12. **AC-12 — Libellés et i18n.** `frontend/src/lib/features/vat-activities/vat-activities-labels.ts` : table
    `VAT_ACTIVITIES_REFUSAL_LABELS` (code → `[suffixe, repli]` : `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
    `VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_TECHNICAL_MISMATCH` — les deux `…_INVALID` montrent le message du serveur,
    C-2-15) et table `VAT_ACTIVITIES_WARNING_LABELS` (`VAT_NET_RATE_METHOD_MISMATCH` tel que le rend la route des taux nets ;
    86-3 y ajoute ses deux avertissements **annuels**, `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` et `VAT_NET_RATE_LAPSED`,
    AC-12 de 86-3 ; les avertissements **de saisie** `VAT_NET_RATE_MISSING` et le `VAT_NET_RATE_METHOD_MISMATCH` d'une
    écriture vont à `VAT_ENTRY_WARNING_LABELS` de 86-3, AC-13, non à cette table), **à la forme imposée de G28** (une entrée par ligne, clé littérale, aucun
    commentaire dans le bloc) ; `refusalText` et `warningText` au patron de `vat-settings-labels.ts`. Aucun libellé de
    refus de règle de code (refus existant, C-2-15). Toutes les clés neuves (`vat-activities-*`, `vat-codes-*`) dans les
    **quatre** catalogues, aux mêmes variables ; `lint-i18n-ownership` vert ; `sitesTotal` (`i18n-keys.test.ts:1666`)
    **recompté** depuis la source et la ligne de commentaire qui l'accompagne écrite (« Story 86-2 : <valeur lue à T0> → N », N
    mesuré ; la base 5173 est celle de `75f6a73c5`, l'Epic 85 la change). **Garde** : un test Vitest `vat-activities-labels.test.ts` fige les codes exacts des deux tables, leurs
    clés dans les quatre catalogues, aux mêmes variables, et le repli au message du serveur d'un code inconnu (exemple :
    un code fictif `VAT_UNKNOWN_FOR_TEST`, jamais un code réel de l'epic — `VAT_NET_RATE_FROZEN` entre à la table avec
    86-5a2, AC-14) ; **pas de garde Rust** (C-2-16, écrit au Change Log).
13. **AC-13 — Audit.** Chaque geste qui écrit passe par une route de 86-1b qui écrit son entrée (AC-7, AC-8) (`vat_activity.created`,
    `.updated`, `.deleted`, `vat_net_rate.set`, `.deleted` ; codes : `vat_code.created`, `.updated`) ; l'écran n'écrit
    rien à l'audit lui-même. L'E2E vérifie une entrée `vat_activity.created` et une `vat_net_rate.set` par
    `GET /api/v1/audit-log` (AC-15).
14. **AC-14 — RBAC et multi-société.** La section n'est rendue que dans la page réservée à l'Administrateur ; aucun
    identifiant de société n'est envoyé (la société vient de la session, 86-1b AC-9). L'E2E vérifie qu'un Comptable est
    redirigé hors de *Paramètres → TVA* (patron de `vat-settings.spec.ts`) et que le sélecteur d'une écriture lui montre
    l'activité d'un code (lecture de `vat-codes`, tous rôles).
15. **AC-15 — E2E du parcours** : spec neuve `frontend/tests/e2e/vat-activities.spec.ts`, sur l'**année de Zurich**,
    numéro d'activité **unique par passage** (cinq chiffres tirés de l'horloge, jamais un numéro en dur), base persistante nettoyée en tête et en fin (**dans l'ordre des clés** : équivalence ajoutée au code suisse retirée
    par `PUT` (code relu juste avant, pour partir de la `version` que la confirmation a incrémentée, 86-1b AC-7 ; sinon
    le code créé est « employé » et sa suppression refusée), puis codes créés supprimés, taux, activité,
    année et inscription supprimées ; la spec échoue si elle ne vide pas tout). Mise en place par
    l'API : jeu suisse (idempotent), inscription couvrant l'année, année réglée en TDFN **annuel** (`yearly`, avec motif) : c'est la seule périodicité admise à la fois en TDFN et en effective (`PERIODICITES_TDFN` = semestrielle, annuelle ; `PERIODICITES_EFFECTIVE` = mensuelle, trimestrielle, annuelle, `vat_settings.rs:209-218`) — un TDFN semestriel ne pourrait pas passer en effective à l'étape (3), `400 VAT_PERIODICITY_INCOMPATIBLE`. Parcours
    à l'écran : (1) créer l'activité (fenêtre) → panneau de proposition sous sa ligne → garder l'état proposé (code `normal` coché, les deux autres
    non), *Créer les codes cochés* → compte rendu « 1 code créé » ; le même panneau rouvert par *Proposer les codes* dit
    `codeTaken` et « déjà rattaché » ; (2) *Paramètres → Codes TVA* : la ligne du code montre l'activité ; désactiver puis réactiver le code →
    l'activité reste (preuve bout à bout de M1) ; (3) saisir un taux TDFN de l'année (taux propre) dans le panneau du taux, `7.8` saisi, la ligne affiche
    « 7,8 % » (`fr-CH`) ; puis régler
    l'année en méthode effective par l'API (motif fourni, **périodicité `yearly` conservée**), relire l'écran : la ligne du taux porte l'avertissement de
    méthode (AC-7), sans rien bloquer ; remettre l'année en TDFN annuel (par l'API) ; (4) tenter de supprimer
    l'activité employée → message et *Désactiver plutôt* ; (5) le sélecteur de code d'une écriture datée de l'année
    montre « act. <numéro> » (Comptable) ; (6) audit (AC-13). Captures à chaque état (AC-16).
16. **AC-16 — Captures** (thème clair, base de démonstration, `KESH_E2E_CAPTURES_DIR`, hors dépôt) : section vide ;
    liste avec une activité et deux taux ; fenêtre d'activité (création, refus de numéro) ; panneau de proposition
    (cochée, une équivalence « déjà rattachée ») ; compte rendu d'acceptation (et refus d'une acceptation, tout ou rien) ; panneau de taux (création, refus
    `VAT_NET_RATE_TECHNICAL_MISMATCH` obtenu par l'API sur une activité `T…`) ; étape d'avertissement de méthode ; confirmation de
    désactivation ; refus de suppression avec *Désactiver plutôt* ; écran des codes avec la colonne *Activité* ;
    *Proposer les codes* désactivée sur une activité inactive, avec son infobulle, et panneau d'une proposition vide (C-2-20) ;
    dialogue de code avec le champ *Activité* ; sélecteur ouvert sur un code d'activité. Jointes au Dev Agent Record
    et au prompt de la revue de code.
17. **AC-17 — Manuel et documentation.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (`.tex`
    seulement, **aucun PDF**) : sous `sec:parametres-tva`, un `\paragraph{Les activités et leurs taux nets.}`
    (`\label{sec:activites-tva}`) — numéro de l'AFC (cinq chiffres ou code technique), libellé, désactivation plutôt
    que suppression, taux par année et par méthode, taux propre ou non (et pourquoi Kesh ne déduit aucun taux),
    décision de l'AFC, avertissement de méthode, refus (code technique ; le taux figé par un décompte déposé viendra avec 86-5a2), **limite :
    taux annuel, changement en cours d'année non pris en charge (issue de 86-1b, numéro cité)**, codes proposés et leur
    confirmation (tout ou rien ; **les codes rattachés par la confirmation sont aussitôt employés** — ni supprimables ni changeables de genre, chiffre, catégorie, méthodes ou activité tant que l'équivalence existe —, **et un code employé ne change pas d'activité** ; une activité inactive n'a pas de proposition), emplacement des parts « à venir » non écrit (86-3 l'écrira) ; sous `sec:codes-tva`, la colonne et le
    champ *Activité* et les règles d'un code d'activité ; sous `sec:selecteur-code-tva`, le libellé d'un code
    d'activité (le taux montré est le taux légal affiché, non le taux net). Tout taux écrit au manuel l'est à la
    virgule, « 8,1~\% » (espace insécable, C-0-21), comme à l'écran. `docs/api-external.md` relu : aucune
    modification par cette story (contrat de 86-1b, AC-10) ; écrit au Dev Agent Record.
18. **AC-18 — Adresse de l'écran** (C-2-14, attente de 86-5b). `vat-activities.href.ts` exporte `VAT_ACTIVITIES_HREF` et
    `vatActivitiesHref(activityId?, year?)` ; la section porte `id="vat-activities"` ; `?activity=<id>&year=<année>` au
    chargement ouvre le panneau du taux de cette activité et de cette année (création si le taux n'existe pas,
    modification sinon), **sans rien écrire**, et se vide de l'adresse à la fermeture ; un identifiant inconnu n'ouvre
    rien. *Tests* : Vitest — la constante et la fonction (forme exacte : `vatActivitiesHref(7, 2026)` rend
    `/settings/vat?activity=7&year=2026#vat-activities`) ; section montée avec les deux paramètres → panneau ouvert,
    année pré-remplie ; activité inconnue → rien.

## Tâches

- [ ] **T0 — Étape 0** (AC tous) : relire au code les dépendances D-1 à D-4 (routes, formes, proposition et confirmation,
  `activityId` de `vat-codes`) contre ce que 86-1a et 86-1b ont **réellement livré** (leurs fiches ont été relues à la validation P2 ;
  le code peut s'en écarter) ; recontrôler les lignes citées par cette fiche à la tête du développement ; noter
  chaque écart et la décision prise au Change Log, ligne lue citée ; relever le numéro de l'issue de limite de 86-1b
  (manuel, AC-17).
- [ ] **T1 — Types et client** (AC-1, 3, 4, 5, 10) : `vat-activities.types.ts`, `vat-activities.api.ts` (`listVatActivities`,
  `createVatActivity`, `updateVatActivity`, `deleteVatActivity`, `listNetRates`, `putNetRate`, `deleteNetRate`, et
  `getVatActivity`, `getCodeProposal`, `confirmCodes`) ; `vat-activities-store.svelte.ts` (C-2-4) ;
  `vat-activities.href.ts` (C-2-14) ; `vat-codes.types.ts` (`activityId`), `payloadOf`. Tests d'abord.
- [ ] **T2 — Validation et proposition pures** (AC-3, 5, 9) : `vat-activities.validate.ts` (`validateActivityForm`,
  `validateNetRateInput` sur `validateRateInput`), `vat-activities-proposal.ts` (`corpsDeConfirmation`, état initial depuis `selected`). Tests d'abord, mutations M2, M6.
- [ ] **T3 — Libellés** (AC-12) : `vat-activities-labels.ts` ; clés `vat-codes-*` neuves dans `vat-code-select.ts` et
  `VatCodeDialog.svelte` (champ *Activité*, erreurs `activity-*`).
- [ ] **T4 — Section** (AC-1 à 9, 13 côté écran, 18) : `VatActivitiesSection.svelte` (liste, fenêtre d'activité, panneaux de taux
  et de proposition, compte rendu, confirmations ; C-2-17), montage dans `VatSettingsScreen.svelte` ; emplacement des parts (C-2-13).
- [ ] **T5 — Écran des codes et sélecteur** (AC-10, 11) : colonne, champ *Activité*, `validateVatCodeForm` étendu,
  `libelleOption`, `libelleMarque`, `correspond` ; tout taux par `formatSwissRate(rate, locale)` (`amount-format.ts`, release) (C-0-24).
- [ ] **T6 — i18n** (AC-12) : quatre catalogues, `lint-i18n-ownership`, `sitesTotal` recompté ; test Vitest des tables
  (pas de garde Rust, C-2-16).
- [ ] **T7 — E2E et captures** (AC-14, 15, 16).
- [ ] **T8 — Manuel** (AC-17) ; `docs/api-external.md` relu.
- [ ] **T9 — Gates** (ci-dessous) ; Dev Agent Record (décomptes recomptés depuis la source, périmètre déclaré).

## Dev Notes

### Ce que cette story ne fait pas

- Aucune route, aucune règle serveur, aucune migration (86-1a, 86-1b). Aucun calcul de part ni avertissement des 10 % ou de
  la caducité (86-3 : emplacement seulement). Aucune proposition de code à la saisie (86-3). Aucun refus `VAT_NET_RATE_FROZEN` (86-5a2). Aucun formulaire TDFN
  (86-5a1, 86-5b). Aucune écriture de transition (ex-86-8, transitions, Epic 87). Aucun passage en panneau du dialogue
  des codes (C-2-18). Aucun changement des réglages par année (Epic 81).

### Séquence de l'écran

1. `VatSettingsScreen` charge ses données comme aujourd'hui ; `VatActivitiesSection years={data.years}` se monte
   quand `data` est là.
2. La section charge les activités, puis `Promise.all` des taux par activité ; une erreur d'un taux marque l'activité
   (« taux non chargés », relire) sans masquer les autres.
3. Création d'une activité → réponse `{ activity, codeProposal }` → panneau de proposition (AC-8) → un seul
   `POST …/codes` (AC-9) → compte rendu tiré de `{ codes, updatedCodes }` → relecture des activités (magasin, section).
4. Taux : panneau → `PUT` → réponse `{ netRate, warnings }` → fermeture ou étape d'information (AC-7) → relecture des taux de
   l'activité seule.

### Pièges

- **`PUT` plein des codes** : tout champ neuf de `VatCodePayload` doit passer par `payloadOf` **et** par le corps du
  dialogue ; c'est l'objet de M1 et de l'étape (2) de l'E2E. L'acceptation des codes proposés n'en fait pas partie
  (route de 86-1b, C-2-7).
- **Aucun nom de code en dur** : ni `ACT`, ni `TVA`, ni `TVARED` dans le code de production de cette story ; le code suisse cible d'une équivalence vient de la proposition (identifiant du serveur), jamais d'une recherche par nom.
  Vérification : `grep -rnE "'ACT|\"ACT|'TVA(RED|HEB)?'" frontend/src/lib/features/vat-activities frontend/src/lib/features/vat-codes`
  attendu vide hors tests, au Dev Agent Record.
- **Taux décimal** : le taux part en **chaîne** (`decimalOf`, point décimal), jamais `parseFloat` ; affiché par
  `formatSwissRate(rate, locale)` (`amount-format.ts`, release) **seulement** — ni `tauxCourt` appelé directement, ni « % » dans un gabarit, ni
  second `Intl.NumberFormat` (C-0-24, C-0-21).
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
| `frontend/src/lib/features/vat-codes/vat-codes.types.ts`, `vat-codes.api.ts`, `VatCodeDialog.svelte`, `vat-codes.validate.ts`, `vat-code-select.ts`, `VatCodeSelect.svelte` (magasin, C-2-4) (+ tests : `vat-code-select.test.ts`, `VatCodeSelect.test.ts`, `VatCodeDialog.test.ts`, `vat-codes.api.test.ts`, `vat-codes.validate.test.ts`) | modifiés |
| `frontend/src/routes/(app)/settings/vat-codes/+page.svelte` (+ `vat-codes-page.test.ts`) | colonne, chargement des activités |
| `frontend/src/lib/shared/i18n-keys.test.ts` | `sitesTotal` recompté |
| `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` | clés neuves |
| `frontend/tests/e2e/vat-activities.spec.ts` | neuf |
| `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` | `.tex` seulement |

### Tests prescrits (tests d'abord : chacun rougit sans le code)

Vitest : `vat-activities.validate.test.ts`, `vat-activities-proposal.test.ts`, `vat-activities.api.test.ts` (URL,
verbes, corps, `version`), `vat-activities-labels.test.ts` (tables, repli au message serveur),
`VatActivitiesSection.test.ts` (états, fenêtre et panneaux — un seul panneau ouvert à la fois, focus —, refus,
avertissement, proposition, compte rendu),
`vat-codes.api.test.ts` (`payloadOf`), `VatCodeDialog.test.ts` (champ *Activité*), `vat-code-select.test.ts`,
`vat-codes-page.test.ts` (colonne), `VatSettingsScreen.test.ts` (montage), `vat-activities-store.test.ts` (un seul appel
partagé, relecture, activité introuvable), `VatCodeSelect.test.ts` (le magasin n'est appelé que si un code porte une
activité). E2E : `vat-activities.spec.ts`. Aucun test Rust (C-2-16).

### Mutations prescrites (règles critiques ; chacune doit rendre au moins un test rouge, relevé au Dev Agent Record)

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `payloadOf` ne recopie pas `activityId` | `vat-codes.api.test.ts` ; E2E étape (2) |
| M2 | `corpsDeConfirmation` envoie l'équivalence d'un code décoché (ou ignore `selected` du serveur) | `vat-activities-proposal.test.ts` |
| M3 | le panneau de proposition écrit à l'ouverture (ou à *Plus tard*) | `VatActivitiesSection.test.ts` |
| M4 | `libelleOption` reconnaît un code d'activité au préfixe `ACT` au lieu d'`activityId` | `vat-code-select.test.ts` (code renommé `XYZ`) |
| M5 | l'avertissement de méthode ferme le panneau du taux sans le montrer, ou l'enregistrement est bloqué par lui | `VatActivitiesSection.test.ts` |
| M6 | `validateNetRateInput` admet `0` (ou recopie `validateRateInput` au lieu de l'appeler — vérifié par lecture) | `vat-activities.validate.test.ts` |
| M7 | le corps du `VatCodeDialog` omet `activityId` | `VatCodeDialog.test.ts` |
| M8 | `activity-required` ignore la juridiction ou la tolérance de l'existant (refuse un code lu déjà sans activité dont seul le libellé change) | `vat-codes.validate.test.ts` |
| M9 | une écriture d'activité (création, modification, désactivation, suppression, confirmation des codes) ne relit pas le magasin | `VatActivitiesSection.test.ts` (le magasin espionné est relu), `vat-activities-store.test.ts` |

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

Fiches 86-1a (`86-1a-activites-taux-nets-domaine.md` : tables, règles pures, avertissement de méthode) et 86-1b
(`86-1b-activites-taux-nets-routes.md`, AC-3 à AC-10 : routes, formes JSON, proposition, confirmation, audit) relues
à la validation P2 — 86-1 a été découpée (C-0-16) ; les formes ci-dessous en sont recopiées ; à l'étape 0, les relire
**au code** livré par 86-1a et 86-1b.

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-1b (formes, routes), 86-1a (bornes, règles) | (a) **Routes** (86-1b AC-4) : `GET /api/v1/vat-activities?includeInactive=true` (tout rôle, clés comprises ; **sans le paramètre : les actives seulement**, d'où `includeInactive=true` partout dans cette story) → activités triées par numéro (octet), chacune avec `inUse` ; `GET /{id}` ; `POST` corps `{ activityNumber, label, active? }` → `201 { activity, codeProposal }` ; `PUT /{id}` corps `{ activityNumber, label, active, version }` → `200`, `activity` ; `DELETE /{id}` corps `{ version }` → `204` ou `409 VAT_ACTIVITY_IN_USE` ; `GET /{id}/net-rates` → taux par année décroissante, chacun avec `warnings` ; `PUT /{id}/net-rates/{year}` corps `{ method, rate, ownRate?, grantedOn?, afcReference?, version? }` → `201` (création, `version` omise) / `200` (remplacement, `version` exigée), `{ netRate, warnings }` ; `DELETE /{id}/net-rates/{year}` corps `{ version }` → `204` ; `GET /{id}/code-proposal` (tout rôle) ; `POST /{id}/codes`. Mutations : Administrateur seul, fermées aux clés ; lectures : tout rôle. **Noms JSON** (86-1b AC-4, « Formes JSON ») : `activity` = `{ id, activityNumber, label, active, inUse, version, createdAt, updatedAt }` ; `netRate` = `{ id, activityId, year, method, rate, ownRate, grantedOn, afcReference, version, createdAt, updatedAt }`, `rate` en **chaîne décimale à point** (`"7.80"`), `grantedOn` `AAAA-MM-JJ` ou `null`, `afcReference` `null` (le vide est refusé) ; `warnings` = `[{ code, params }]`. Longueurs : numéro 5, libellé **128** (86-1a AC-2, 86-1b AC-4), référence **64** (86-1a AC-3). (b) **Proposition** (86-1b AC-6) : `codeProposal.codes[]` : `{ code, label, kind, rateCategory, methods, activityId, selected, codeTaken, equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }], equivalenceCandidates: [id], existingEquivalences: [{ codeId, method }] }` ; **confirmation** (86-1b AC-7) : `POST /{id}/codes` corps `{ codes: [{ code, label, rateCategory, equivalences, reverseEquivalences }] }` (1 à 3 entrées), tout ou rien, `409 VAT_CODE_DUPLICATE`, `400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]` si l'équivalence existe déjà ; réponse **`201 { codes, updatedCodes }`** (86-1b C-1-14) — codes créés et codes de vente qui ont reçu une équivalence, à leur **nouvelle `version`**, chacun dans la forme de `GET /vat-codes`. (c) **`vat-codes`** (86-1b AC-3) : chaque code rend **`activityId`** (nombre ou `null`, toujours présent) ; **aucun résumé `activity`** (d'où C-2-4) ; `POST`/`PUT` acceptent `activityId` ; un `PUT` sans `activityId` l'efface (remplacement complet : M1 le protège) ; un code employé ne change pas d'activité (`409 VAT_CODE_IN_USE`). (d) **Refus** (86-1b AC-4) : `400 VAT_ACTIVITY_INVALID` (`details.field`, `details.reason` : `invalid_format`, `unknown_technical_id`, `label_required`, `label_too_long`, 86-1a AC-8), `409 VAT_ACTIVITY_DUPLICATE`, `404 VAT_ACTIVITY_NOT_FOUND`, `409 VAT_ACTIVITY_IN_USE` (suppression, et changement du numéro d'une activité employée), `400 VAT_NET_RATE_INVALID`, `400 VAT_NET_RATE_TECHNICAL_MISMATCH` (aussi au `PUT` d'activité ; `details: { activityNumber, expectedRate, rate }`, **chaînes décimales en pour-cent**, `"3.00"`) ; messages traduits côté serveur en quatre locales ; **`VAT_NET_RATE_FROZEN` : non** (86-5a2). Règles d'un code d'activité (86-1b AC-2) : refus existant `400 VALIDATION_ERROR` nommant le champ (`activityId`, `methods`) ; `VAT_CODE_ACTIVITY_RULES` n'existe pas (C-1-2) ; `ActivityRequired` ne vaut que pour un code `CH` (C-1-16) et tolère au `PUT` un code déjà dans ce cas qui n'élargit pas ses méthodes (C-1-11). Avertissement : `VAT_NET_RATE_METHOD_MISMATCH` (86-1a AC-10), `params` **`{ year, method, yearMethod }`** (86-1b AC-4). (e) Audit des cinq actions (86-1b AC-8) et des codes (AC-7). (f) L'issue de la limite du taux annuel, ouverte par 86-1b : son numéro, cité au manuel (T0). |
| **D-2** | 86-3 | **Ce que 86-2 laisse** : la zone vide `vat-activities-shares-slot` de `VatActivitiesSection`, **sans prop ni snippet** — 86-3 y monte lui-même `VatActivitySharesPanel` avec `years`, prop déjà reçue par la section (C-2-13) ; le magasin des activités (`vat-activities-store.svelte.ts`, `ActivitesDeLaSociete.parId(id)`, C-2-4), que 86-3 réemploie pour nommer l'activité d'un avertissement de saisie (AC-13 de 86-3) ; la table `VAT_ACTIVITIES_WARNING_LABELS` à compléter des deux avertissements **annuels** `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` et `VAT_NET_RATE_LAPSED` (et le test des tables à suivre) — **`VAT_NET_RATE_MISSING` n'y entre pas** : avertissement de saisie, il va à `VAT_ENTRY_WARNING_LABELS` de 86-3 (AC-13), comme le `VAT_NET_RATE_METHOD_MISMATCH` d'une écriture ; le `VAT_NET_RATE_METHOD_MISMATCH` de la route des taux nets reste à la table de 86-2 (AC-12) ; le client `vat-activities.api.ts` et ses types, où 86-3 ajoute `getVatActivityShares` ; le libellé d'un code d'activité au sélecteur (AC-11). 86-3 ne recrée ni client ni types des activités. |
| **D-3** | 86-5a2, 86-5b ; ex-86-6 (epic de suite), ex-86-8 (transitions, Epic 87) | 86-5b réemploie `VAT_ACTIVITIES_HREF` / `vatActivitiesHref` (C-2-14, AC-18) — l'adresse ouvre le **panneau** du taux (C-2-17), non une fenêtre ; 86-5a2 ajoute `409 VAT_NET_RATE_FROZEN` aux trois chemins d'écriture des taux de 86-1b **et** son libellé à `VAT_ACTIVITIES_REFUSAL_LABELS` (avec le test des tables ; AC-14 de 86-5a2) ; ex-86-6 (epic de suite) réemploiera `vat-activities.api.ts`, `.types.ts` et `-labels.ts` (aucun second client) et pourra compléter la méthode offerte au panneau d'un taux (la section ne reçoit que `years`) — aucune promesse de cette story ; ex-86-8 met son dialogue de transitions sur l'écran des réglages, hors de cette section. |
| **D-4** | Epics 81, 82, 85 | Inchangés depuis `75f6a73c5` sur les fichiers cités (`VatSettingsScreen.svelte`, `vat-codes/*`, `vat-code-select.ts`) ; à la reprise des têtes des Epics 84 et 85 (C-0-1), recontrôle des lignes citées. **Epic 85** : 85-7b emploie `VatCodeSelect` sans le modifier ; **85-4b le modifie** — `libelleOption` passe par `formatSwissRate(rate, locale)` et les gabarits `vat-codes-select-option`, `…-no-box`, `…-foreign` sont réduits à `{ $rate }` déjà formaté (AC-18 et C-4b-12 de 85-4b, relus à la validation P4, fiche `drafted` à cette date). **Cette story en dépend** (C-0-24) : elle appelle `formatSwissRate(rate, locale)` pour tout taux affiché et pose ses gabarits neufs dans la même forme ; elle ne convertit ni les gabarits existants ni les tests qui figent leur libellé. Le développement de l'Epic 86 vient après l'Epic 85 (consignes de l'epic) ; si 85-4b n'est pas dans la branche à T0, la story le signale et s'arrête sur ce point. Si l'Epic 85 modifie encore `VatCodeSelect` ou `payloadOf`, la fusion garde les deux intentions (l'activité de 86-2 et le formateur de 85-4b dans `libelleOption`). |

## Inventaire des sites non résolus (AC qui ferment une classe)

- **Champ `activityId` perdu par un `PUT` plein de code** (AC-10) : ensemble clos des sites du frontend qui
  construisent un corps de `PUT /vat-codes/{id}` ou de `POST /vat-codes` — relevé à la tête par
  `grep -rn "updateVatCode\|createVatCode" frontend/src --include=*.ts --include=*.svelte | grep -v test` :
  `settings/vat-codes/+page.svelte:146` (`payloadOf`) et `VatCodeDialog.svelte` (corps l. 248, appels l. 262-263) ;
  l'acceptation des codes proposés passe par la route de 86-1b (`POST …/codes`) et n'y entre pas. Chacun envoie
  `activityId` ; la liste est
  recomptée à l'étape 0 et au Dev Agent Record. Angle mort assumé : les clients externes de l'API (contrat de 86-1b,
  `docs/api-external.md`).
- **Code d'activité reconnu par son nom** (AC-11, principe 8) : sites du frontend qui décident du rendu d'un code —
  `libelleOption`, `libelleMarque`, `correspond`, `texteDeValeur` (`vat-code-select.ts`), colonne de la page des
  codes, dialogue des codes ; chacun lit `activityId` (et l'activité résolue par le magasin), aucun ne lit `code.code` pour en décider (grep de
  la section *Pièges*). Angle mort assumé : les libellés des codes du jeu (`codeLabel`), inchangés.

## Règle de splitting — aucune dérogation nécessaire

La règle (CLAUDE.md) compte les **modules distincts** : crates Rust, paquets npm **ou modules métier de premier
niveau** (`frontend/src/features/invoices` en est l'exemple) ; le décompte se fait par module métier, comme 86-1a et
86-4a l'ont repris. Cette story en touche **cinq** : (1) `frontend/src/lib/features/vat-activities/` (neuf),
(2) `frontend/src/lib/features/vat-settings/` (montage), (3) `frontend/src/lib/features/vat-codes/` (sélecteur,
dialogue, types, client), (4) la page `frontend/src/routes/(app)/settings/vat-codes/` (colonne), (5) `kesh-i18n`
(catalogues). La spec E2E, `shared/i18n-keys.test.ts` (compteur) et `docs/` ne sont pas des modules métier ; aucun test
Rust n'est écrit (C-2-16). **Cinq n'est pas plus de cinq** : ni dérogation ni découpage, mais la story est **à la
limite** — si le développement touche un sixième module (un appelant de `VatCodeSelect`, un écran d'une autre feature),
la section « Dérogation à la règle de splitting » s'écrit alors (motif C-0-15) et la story se développe en deux temps :
(A) client, types, magasin, validation, section des activités ; (B) écran des codes, sélecteur, manuel, captures. Story
déjà découpée au kickoff (serveur 86-1, elle-même découpée en 86-1a et 86-1b ; écran 86-2) : non redécoupée.

## Notes de version (à assembler à la release)

- **Activités et taux nets** : *Paramètres → TVA* a une section *Activités* — numéro de l'AFC (cinq chiffres, ou code
  technique), libellé, et pour chaque année le taux net ou forfaitaire que l'AFC applique (taux propre ou non, date et
  référence de la décision). Une activité employée se désactive au lieu de se supprimer. Un taux d'une autre méthode
  que celle de l'année est signalé, sans bloquer (un taux figé par un décompte déposé ne change plus : 86-5a2, même
  release). Le taux se saisit dans un panneau de la page et s'affiche à la virgule (« 7,8 % »). Limite : le taux
  vaut pour l'année civile entière.
- À la création d'une activité, Kesh **propose** son code TVA de vente et les équivalences avec le code de vente
  suisse ; rien n'est créé sans confirmation, et la confirmation est tout ou rien.
- L'écran des codes TVA montre l'activité de chaque code d'activité, et le sélecteur de code la nomme partout.

## Choix autonomes et questions produit

Choix : **C-2-1 à C-2-20** ci-dessus (à reporter au registre par l'orchestrateur ; **C-2-19 retiré** à la validation P4 au profit de C-0-24).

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
- **Q-2-6** — Règle d'interface du 10.12 (C-0-22) : (a) l'**activité** est-elle une « fiche à historique » qui
  demanderait sa page entière ? (b) le **dialogue des codes TVA** existant (neuf champs) doit-il passer en panneau dès
  cette story ? *Réponse retenue en attendant* : (a) non — ses taux par année se lisent sous sa ligne, dans la page, et
  ses panneaux s'y ouvrent (C-2-17) ; (b) non — conversion tracée par une issue, hors du sujet des activités (C-2-18).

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
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée (remédiation de la P1, axes imposés : décisions du
  mainteneur C-0-21 et C-0-22, alignement sur 86-1a et 86-1b, reprises croisées qui visent 86-2). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 7 MEDIUM, 5 LOW**. Origine des MEDIUM : un **recyclé** (né de la remédiation
  P1 : la règle client `activity-required` ignorait la juridiction `CH` et la tolérance de l'existant de 86-1b, et
  aurait bloqué un `PUT` que le serveur admet) ; deux nés de la remédiation P1 par dérive de 86-1 (validée en P2 depuis :
  réponse `201 { codes, updatedCodes }` de la confirmation et versions des codes de vente ; `params` de
  `VAT_NET_RATE_METHOD_MISMATCH` et unité d'`expectedRate` désormais fixés) ; quatre de la fiche d'origine ou de
  décisions postérieures (C-0-22 non appliquée ; C-0-21 non appliquée ; renvois « 86-1 », « 86-5a », « 86-6 », « 86-8 »
  non précisés après les découpages et sorties C-0-16 à C-0-18, dont une promesse faite à 86-6 sortie ; D-2 qui envoyait
  `VAT_NET_RATE_MISSING` à la table des activités et laissait la forme de `parts` ouverte). Lignes recontrôlées au code
  (`grep -nF`) : `tauxCourt` `vat-code-select.ts:168`, `juridiction` `VatCodeDialog.svelte:172`, `LetteringGroupPanel`
  `OpenItemsScreen.svelte:483`, gabarits `fr-CH` du sélecteur `messages.ftl:5242-5246` (espace ordinaire avant « % »),
  `validateRateInput` `vat-rates.validate.ts:25`. Remédié : **C-2-17** (classement de chaque formulaire et dialogue :
  activité en fenêtre, deux champs ; taux net et proposition en **panneaux de la page**, patron `LetteringGroupPanel` ;
  confirmations en fenêtre) avec AC-2, AC-3, AC-5 à AC-9, AC-15, AC-16, AC-18, T4, séquence, M3, M5 ; **C-2-18** (dialogue
  des codes inchangé, conversion tracée par une issue à ouvrir) ; **C-2-19** (taux par `tauxCourt` seul, « % » après une
  espace insécable en `fr-CH`, gabarits existants du sélecteur alignés ; manuel « 8,1~\% ») ; C-2-7, AC-9, D-1
  (réponse `{ codes, updatedCodes }`, compte rendu lu de la réponse, aucune version périmée gardée ; E2E qui relit le
  code avant de retirer l'équivalence) ; C-2-8, AC-7 (texte lu des `params` `{ year, method, yearMethod }`) ; AC-5
  (taux attendu affiché) ; C-2-10, AC-10, M8 (`activity-required` borné aux codes `CH` et à ce qui ajoute une méthode
  TDFN, avec ses tests) ; renvois précisés en 86-1a / 86-1b (numéros d'AC renumérotés), 86-5a1 / 86-5a2, ex-86-6, ex-86-8,
  C-2-9 sans promesse à ex-86-6 ; C-2-13 et D-2 (zone sans prop ni snippet, `VAT_NET_RATE_MISSING` à
  `VAT_ENTRY_WARNING_LABELS` de 86-3) ; LOW : exemple de repli fictif au lieu de `VAT_NET_RATE_FROZEN`, forme exacte de
  `vatActivitiesHref` (requête avant l'ancre), liste des codes lue par le panneau de proposition pour nommer les
  équivalences, notes de version (taux figé : 86-5a2), citation de 86-3 dans C-2-4. Choix ajoutés : C-2-17 à C-2-19 ;
  question Q-2-6. Signal de découpage : un défaut recyclé, sévérité en baisse (HIGH → MEDIUM), toujours deux modules —
  déclaré, aucun découpage. Statut : `drafted` (des MEDIUM ont été remédiés : une passe de plus est requise).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** — passe ciblée (remédiation de la P2 ; axes : exactitude des lignes
  citées au code, cohérence avec 86-1a, 86-1b, 86-3, 86-5a2, 86-5b, faisabilité de l'E2E, reprises croisées). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW**. Origine des MEDIUM : un **recyclé** (né de la remédiation
  P1, C-2-4 : le magasin des activités n'était relu qu'après la confirmation des codes, donc périmé au sélecteur et à la
  colonne après un renommage ou une désactivation) ; deux de la fiche d'origine (E2E : un TDFN semestriel ne passe pas en
  effective, `VAT_PERIODICITY_INCOMPATIBLE`, `vat_settings.rs:209-218` ; décompte des modules contradictoire — « trois »
  en tête, « deux » à la section — et fait hors des modules métier de CLAUDE.md). Lignes recontrôlées au code
  (`grep -nF`) : `tauxCourt` `vat-code-select.ts:168`, `LetteringGroupPanel` `OpenItemsScreen.svelte:483` (le patron n'a
  ni Échap ni focus), `VatCodeDialog.svelte:172, 248, 262-263`, `messages.ftl:5242-5247` (et ses équivalents des trois
  autres locales), `i18n-keys.test.ts:1666`, formes de 86-1b AC-2 à AC-7 relues. Remédié : **C-2-4** (invalidation du
  magasin : `recharger()` après toute écriture d'activité et au montage de la section et de la page des codes,
  `parId` rend l'activité entière, paramètre résolveur unique des fonctions pures), AC-3, AC-4, mutation **M9** ;
  AC-15 (TDFN annuel, périodicité conservée) ; section « Règle de splitting » et en-tête (cinq modules métier, à la
  limite, dérogation prévue si un sixième apparaît) ; LOW : patron `LetteringGroupPanel` mal attribué (C-2-17), `original`
  `{ kind, formBox, activityId, methods }` au lieu de `originalMethods` (AC-10, C-2-10, test du code lu achat), dérivation
  du compte rendu d'acceptation (AC-9), locale de `tauxCourt` (C-2-19), ensemble clos des tests et commentaires qui
  figent un libellé `fr-CH` à taux (AC-11, Fichiers), tableau des fichiers rompu. Aucun choix ni question neufs. Signal
  de découpage : aucun (MEDIUM 7 → 3, un seul recyclé), la story est à cinq modules. Statut : `drafted` (des MEDIUM ont
  été remédiés : une passe de plus est requise).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** — passe ciblée (remédiation de la P3 ; axe imposé C-0-24 : un
  seul formateur de taux, celui de 85-4b ; reprises croisées visant 86-2). Décompte avant remédiation : **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 2 LOW**. MEDIUM : (1) `tauxCourt` + « % » du gabarit prescrits à C-2-5, C-2-19, AC-5 (deux sites,
  dont le gabarit `{ $expectedRate } %`), AC-11 et Dev Notes, contraires à C-0-24 — **recyclé** (C-2-19 né de la
  remédiation P2, précisé en P3, rendu caduc par l'arbitrage C-0-24) ; (2) D-4 disait que 85-4b emploie `VatCodeSelect`
  sans le modifier, alors que 85-4b (AC-18, C-4b-12) change `libelleOption` et les trois gabarits du sélecteur :
  dépendance non déclarée — fiche d'origine (lecture P1) ; (3) l'ensemble clos d'AC-11 et la ligne
  `JournalEntryForm.vat.test.ts` des Fichiers, ajoutés en P3, faisaient réécrire par 86-2 des tests que 85-4b convertit
  et touchaient un sixième module (`journal-entries`) contre le décompte de cinq — **recyclé** (remédiation P3). LOW :
  base de `sitesTotal` (5173) changée par l'Epic 85 ; T5 ne nommait pas le formateur. Lignes recontrôlées :
  `product-helpers.ts:43` (`formatVatRate` sans locale, « 8.10% » aujourd'hui), `vat-code-select.ts:168` et `:179`,
  `messages.ftl:5242-5247` (fr-CH), 85-4b AC-18 et C-4b-12, registre C-0-24 ; remédiations P3 confirmées au code
  (`PERIODICITES_TDFN` = S, Y et `PERIODICITES_EFFECTIVE` = M, Q, Y, `vat_settings_tests.rs:88-93` ;
  `LetteringGroupPanel.svelte` sans Échap ni focus). Remédié : **C-2-19 retiré** au profit de C-0-24 (numéro non
  réattribué) ; C-2-5, AC-5, AC-11, Dev Notes « Taux décimal », T5 sur `formatVatRate(d, locale)`, gabarits neufs à
  `{ $rate }` / `{ $expectedRate }` déjà formatés ; ensemble clos d'AC-11 et ligne `JournalEntryForm.vat.test.ts`
  retirés (conversion des gabarits et tests existants : 85-4b) ; D-4 réécrit (dépendance à 85-4b, arrêt signalé à T0
  si absente) ; base de `sitesTotal` lue à T0. Valeurs grepées après patch : `tauxCourt`, `C-2-19`, `} %`,
  `insécable`, `JournalEntryForm.vat` — restent les entrées passées du Change Log (non réécrites) et le manuel
  « 8,1~\% » (LaTeX, C-0-21). Aucun choix ni question neufs. Signal de découpage : aucun (la story revient à cinq
  modules). Statut : `drafted` (des MEDIUM ont été remédiés : une passe de plus est requise).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** — passe ciblée (remédiation de la P4 ; reprises croisées visant
  86-2, dont celles de 86-1b P1 et P2 non encore appliquées). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 3 LOW**. Remédiations P4 relues et justes : C-2-19 retiré au profit de C-0-24 (registre l. 142-149), D-4
  (85-4b modifie bien `libelleOption` et réduit les gabarits à `{ $rate }`, AC-18 et C-4b-12 de 85-4b), ensemble clos et
  ligne `JournalEntryForm.vat.test.ts` retirés (cinq modules). MEDIUM : (1) AC-5 écrivait une raison `year_invalid` de
  `VAT_NET_RATE_INVALID` pour l'année, alors que 86-1b (AC-4, C-1b-3) rend `400 VALIDATION_ERROR` nommant `year` —
  fiche d'origine, reprise de 86-1b P1 non appliquée ; (2) *Proposer les codes* offerte « pour toute activité » (C-2-6,
  AC-2), alors que 86-1b (C-1b-4, AC-7) ne propose rien pour une activité inactive et refuse sa confirmation — fiche
  d'origine, reprise de 86-1b P2 non appliquée. LOW : reste « Story 86-2 : 5173 → N » à AC-12 (propagation incomplète
  de la P4, **recyclé**) ; C-2-19 ne disait pas que 85-4b **déplace** `formatVatRate` dans `vat-code-select.ts`, et
  `formatVatRate(rate, …)` / `(d, …)` coexistaient ; manuel d'AC-17 sans « codes rattachés aussitôt employés » ni « un
  code employé ne change pas d'activité » (reprise de 86-1b P1). Remédié : AC-5 ; **C-2-20** neuf (action désactivée
  sur une activité inactive, proposition vide, refus de confirmation affiché), AC-2, AC-8 et son test, C-2-6 ; AC-12 ;
  C-2-19 (déplacement) et paramètre `d` unifié (trois sites) ; AC-17 ; ligne « Choix » portée à C-2-20. Valeurs grepées
  après patch : `year_invalid`, `5173`, `formatVatRate(rate`, `toute activité`. Un choix neuf (C-2-20), aucune
  question. Signal de découpage : aucun (cinq modules). Statut : `drafted` (des MEDIUM ont été remédiés : une passe de
  plus est requise).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** — passe ciblée (remédiation de la P5 ; reprises croisées visant
  86-2). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, tous issus de la remédiation P5
  (recyclés, LOW). Remédiations P5 relues et justes au code et aux fiches : AC-5 (`annee_du_chemin`,
  `routes/vat_settings.rs:321-331`, 1000 à 9999, `400 VALIDATION_ERROR` nommant `year` ; 86-1b C-1b-3) ; C-2-20 et
  AC-2, AC-8 (86-1b l. 90, AC-6, AC-7 et C-1b-4 : `codes: []`, confirmation refusée nommant `activityId`) ; AC-12
  (base 5173 lue à T0) ; C-2-19 et `formatVatRate(d, locale)` (trois sites unifiés) ; AC-17 (phrase identique à 86-1b
  AC-7, l. 319-322). LOW : (1) AC-16 sans capture des deux états visibles neufs de C-2-20 ; (2) proposition vide
  attribuée à la seule activité « devenue inactive », alors que `POST` avec `active: false` rend aussi `codes: []`
  (86-1b AC-6) ; (3) infobulle portée par un bouton désactivé, qui ne reçoit pas le survol, et texte sans majuscule ;
  (4) C-2-6 disait l'action « pas offerte », C-2-20 « désactivée ». Remédié : AC-16 (capture de l'action désactivée et
  de la proposition vide) ; C-2-20 et AC-8 (activité créée inactive ou devenue inactive ; *Plus tard* seul) ; C-2-20
  (enveloppe `<span class="inline-flex" title=…>`, patron de `settings/fiscal-years/+page.svelte:551-557`, texte
  « Réactivez l'activité pour proposer ses codes. ») ; C-2-6 (« désactivée »). Valeurs grepées après patch :
  `pas offerte`, `réactivez`, `devenue inactive`. Aucun choix ni question neufs. Signal de découpage : aucun (cinq
  modules). Statut : **`ready-for-dev`** (aucun finding au-dessus de LOW).

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.
