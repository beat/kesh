# Story 81-5a : Ligne d'écriture codée, côté saisie — formulaire et fiche de l'écriture

Status: drafted

<!-- Fille de `81-5-ligne-codee-saisie` (mère `split`, 2026-12-05 : recyclage constaté à la validation P2, déclencheur
     C-5-14 appliqué, choix C-5-21). Les lignes citées valent à `b293a4a8c` (branche `story/tva1-5-ligne-codee-saisie`,
     partie de `epic/tva-1-codes` : main v0.24.0, 81-1a, 81-2a, 81-3), sans le code de 81-1b, 81-2b, 81-4a ni 81-4b.
     Fiche écrite sur la branche `story/tva1-5a-ligne-codee-formulaire`. -->

**Epic** : 81 — Codes TVA, réglages par année, ligne codée (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md` ;
conception § 12, ligne 1.5). **Branche** : `story/tva1-5a-ligne-codee-formulaire`, partie de `epic/tva-1-codes`,
**après la fusion de 81-4a et 81-4b** dans la branche de l'epic. **Issue** : refs #396 (aucune fermeture : #396 se
ferme en TVA-5.5 ; commits et PR en `refs #396`). **Migration** : aucune.

**Dépend de** (inchangé de la mère) :
- **81-4a** (colonnes et transport) : objet `vat` des lignes (`VatLineRequest` / réponse `{ codeId, role, group,
  baseAmount? }`, omis sans TVA) et **C-4a-p3-2** : un `PUT` dont une ligne omet `vat` l'écrit sans code ;
- **81-4b** (contrôles) : route `GET /api/v1/vat-codes/proposal?accountId=&date=` (`{ vatCodeId, source, method }`,
  C-4-13, source unique de la proposition), dix refus de fond en `400` avec `details.line` (et `details.group`,
  `details.reason`), `warnings` de la réponse du `POST` / `PUT` (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`),
  `scinder_tva` et sa table de vecteurs de test partagée (AC-5 de 81-4b : « à recopier dans le test TypeScript de
  tva1-5 ») ;
- **81-1b** (écran des codes) : feature `frontend/src/lib/features/vat-codes/` (types, client de `GET /vat-codes`) —
  cette story l'**emploie** et ne la recopie pas ; si 81-1b n'est pas fusionnée au démarrage, T0 ;
- **81-2b** (taux à la date) : chargeur daté `frontend/src/lib/features/vat-rates/vat-rates-at-date.svelte.ts` ;
- **81-3** (réglages par année) : `GET /api/v1/vat-settings/status?date=` et son client `getVatStatus(date)`
  (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:34`, type `VatStatusResponse`,
  `vat-settings.types.ts:58-64`).
**Ne dépend pas de 81-5b** (écran des comptes, rapports), qui est indépendante : le défaut d'un compte se pose, pour
l'E2E, par l'API des comptes. Les deux filles se fusionnent dans l'ordre où elles sont prêtes ; la seconde reprend la
première et **recompte** les compteurs de `i18n-keys.test.ts` (AC-11).

**Modules touchés (règle de splitting, choix C-0-2 : crates Rust et paquets npm seuls) : deux** — `frontend`
(formulaire, fiche de l'écriture, tests) et `kesh-i18n` (textes, quatre locales). Hors modules :
`docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`. Ni `kesh-report` ni `kesh-api` ne sont touchés.

⚠️ **Taille** : découpée de la mère 81-5 le 2026-12-05 (C-5-14, C-5-21) ; la complexité tout entière du formulaire (AC-1
à AC-10) est ici, les comptes et les rapports sont à 81-5b.

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA**,
je veux **choisir le code TVA de chaque ligne de mon écriture, voir Kesh me proposer celui du compte, ajouter d'un clic
la ligne de TVA liée à sa base (scindée si la TVA n'est que partiellement déductible) et être averti d'un écart**, puis
**retrouver ce code sur la fiche de l'écriture**,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1), sans que
la saisie d'une société sans TVA ne change.

## Contexte

Conception finale de la TVA opposable (hors dépôt, citée « conception ») :

- **§ 1.3** — la ligne porte `vat_code_id`, `vat_role` (`base`, `tax`, …), `vat_group` (« deux bases au même code
  partagent une ligne de TVA, deux codes en ont deux »), `vat_base_amount` (base déclarée d'une ligne de TVA sans base
  dans l'écriture). **Ordre de proposition** : code saisi, code de l'article (documents, hors périmètre), défaut du
  compte, son équivalent pour la méthode à la date ; à défaut, aucun. Avertissement quand la TVA s'écarte de base ×
  taux de plus d'un centime par ligne de base ; **Kesh ne recalcule pas** la TVA facturée (art. 28 al. 1 LTVA, #396 c).
- **§ 1.4, dernier point** — en TDFN et en taux forfaitaire, la ligne de vente porte un code d'activité, en rôle
  `base`, pour le montant **TVA comprise**, et **aucune ligne de TVA** (refus `VAT_TAX_LINE_NOT_ALLOWED` de 81-4b).
- **§ 3.1, déductibilité** (#393) — la part non déductible d'un code d'achat ne va pas au compte d'impôt préalable :
  « À la saisie, Kesh scinde la ligne de TVA en une part déductible (compte de TVA) et une part non déductible, portée
  au compte de la charge » ; ligne ordinaire sans code (C-4-18).
- **§ 12, ligne 1.5** — formulaire d'écriture : colonne de code, proposition, ligne de TVA générée et liée, écart
  d'arrondi averti ; code affiché au grand livre et au journal (81-5b). **TVA-2.1** passera l'assistant d'achat au serveur
  (« le calcul frontal retiré ») : cette story ne le refait pas, mais ne le casse pas.

Principe d'ensemble : **une société sans code TVA actif, ou qui n'est pas inscrite à la TVA à la date de l'écriture,
voit exactement le formulaire d'aujourd'hui** (pas de colonne, pas d'avis, aucune proposition demandée ; les pages
chargent seulement la liste des codes, AC-1, et le formulaire lit le statut TVA de la date dès qu'un code est actif,
AC-2), comme la colonne analytique n'apparaît que s'il y a des comptes analytiques (`JournalEntryForm.svelte:193-196`).
⚠️ *(Validation P3, H-1)* « Sans code actif » ne suffit pas à tenir ce principe : le jeu suisse est installé, **actif**,
à toute société neuve et à la société de démonstration (81-1a AC-9) ; une société qui n'est pas assujettie aurait vu la
colonne, l'avis de l'AC-2 et des appels de proposition sur chaque écriture. Le serveur reste juge (81-4b) : l'écran
propose, calcule la ligne de TVA sur demande et avertit, il ne refuse rien que le serveur admettrait.

**La ligne de TVA s'ajoute sur un bouton, jamais d'office** *(validation P6, décision de l'orchestrateur, choix C-0-5 ;
Q-5-1 tranchée)* : la conception dit seulement « ligne de TVA générée et liée » (§ 12, ligne 1.5). La génération
automatique — éligibilité par geste, réévaluation à chaque arrivée asynchrone, recalcul tant que non retouchée, marques
des lignes générées — a recyclé des défauts de la P1 à la P5 ; elle est remplacée par le plus simple : un bouton
« Ajouter la ligne de TVA » par groupe, qui calcule la ligne une fois, l'insère, et ne la recalcule plus jamais (AC-4).

Note du mainteneur : les réglages TVA iront dans l'onglet TVA de *Paramètres* (`/settings/vat`), préparé par un epic
interne — sans effet ici, sinon que les renvois du manuel et des messages nomment *Paramètres → TVA* et
*Paramètres → Codes TVA* tels qu'ils existent au développement (relus à T0).

## Acceptance Criteria

### Formulaire d'écriture

**AC-1 — Colonne « Code TVA », sans effet pour une société sans code ni pour une société non inscrite.**
`JournalEntryForm.svelte` reçoit une prop
`vatCodes: VatCodeResponse[]` (défaut `[]`, type de la feature `vat-codes` de 81-1b), chargée par les deux pages qui
montent le formulaire (`routes/(app)/journal-entries/+page.svelte:421`, `routes/(app)/journal-entries/[id]/+page.svelte:610`)
comme les comptes analytiques (`projects`). **Colonne affichée** *(validation P3, H-1, C-5-22)* si une ligne porte un
code, **ou** si `vatCodes` compte au moins un code actif **et** que le statut TVA de la date de l'écriture (AC-2) est
`subject = true` ou `reason = 'year_not_set'` (société inscrite dont l'année n'est pas réglée : l'avis de l'AC-2 lui
dit quoi faire) — **jamais** pour `reason = 'not_registered'` sans ligne codée. Au montage, tant que le premier statut
n'est pas arrivé : pas de colonne (elle apparaît à son arrivée, elle ne s'affiche pas pour disparaître aussitôt) ;
pendant la lecture du statut d'une **nouvelle** date, la colonne garde l'état de la date précédente, puis suit le
statut reçu ; statut illisible : colonne affichée, avec l'avis de l'AC-2 (une
société assujettie ne perd pas sa saisie codée sur un échec passager). **Un seul prédicat, partagé avec l'écran des
comptes de 81-5b** *(validation P4, M-3, C-5-27)* : `showVatCodeField({ carriesCode, hasActiveCode, registration })`,
fonction pure d'un fichier neuf `frontend/src/lib/features/vat-codes/vat-code-visibility.ts` (feature `vat-codes` de
81-1b ; la première des deux filles qui en a besoin l'ajoute avec son test, l'autre l'importe, règle de C-5-26),
vraie si `carriesCode`, ou si `hasActiveCode` et `registration` vaut `'registered'` ou `'unknown'` ; `registration`
parmi `'registered' | 'not_registered' | 'unknown' | 'pending'`. Ici : `carriesCode` = une ligne porte un code,
`hasActiveCode` = `vatCodes` compte un code actif, `registration` se tire du statut de la date — `subject` ou
`year_not_set` → `'registered'`, `not_registered` → `'not_registered'`, échec → `'unknown'`, premier statut non arrivé
→ `'pending'` (statut d'une nouvelle date en vol : la valeur de la date précédente). 81-5b alimente le **même**
prédicat par l'inscription non datée (`registrations` non vide) et y ajoute sa propre condition « liste des codes
chargée » ; la différence des deux écrans est dans la source de `registration`, non dans la règle. Patron
`showProjectColumn` (`:193-196` ; `tableColCount` suit, `:196`). La cellule offre une
liste des codes **actifs** (code court et libellé résolu — clé `vat-code-std-…` du jeu ou texte libre — par **la
fonction de la feature `vat-codes` de 81-1b**, `codeLabel` (`vat-codes-labels.ts:85` sur la branche de 81-1b, relue à
T0 ; à défaut, une fonction neuve de cette feature), unique site
`i18nMsg(label, label)` que l'AC-1, l'AC-10 et l'AC-1 de 81-5b emploient : trois sites recopiés seraient trois sites non
résolus de plus, validation P2, L-6), plus *Aucun* — tous les codes actifs, sans filtre par la méthode à la date : un
code non valide pour la méthode est refusé par le serveur (rang 4) sous sa ligne, AC-8 (limite écrite, validation P4,
L-12) ; un code inactif
déjà porté par une ligne relue s'affiche et reste choisi (patron du compte analytique absent, `:1134-1138` ; le serveur
l'admet au `PUT`, C-4-15). `tableColCount` (`:196`, aujourd'hui 4 ou 5) se déduit de **toutes** les colonnes
optionnelles (4, 5 ou 6) : chaque `colspan` du tableau le lit. **Le formulaire** ne fait, **sans code actif ni ligne
codée**, **aucun** appel neuf (ni statut, ni taux, ni proposition) ; avec un code actif, **le statut seul** (AC-2) tant
que la colonne n'est pas affichée, les taux et les propositions seulement colonne affichée — test : les tests
existants du formulaire (`JournalEntryForm.*.test.ts`), qui ne passent pas `vatCodes`, restent verts sans modification
de leurs mocks, et des tests neufs constatent l'absence d'appel sans code, **et** (société non inscrite, jeu installé :
statut `not_registered`) ni colonne, ni avis, ni taux, ni proposition ; `year_not_set` : colonne et avis ; `subject` :
colonne ; statut illisible : colonne et avis ; ligne relue codée sous `not_registered` : colonne. **Les pages**, elles,
chargent la liste : `GET /vat-codes?includeInactive=true` (le libellé d'un code inactif
porté par une ligne, AC-10, en dépend), par le client de 81-1b (`listVatCodes()`, `vat-codes.api.ts:26` sur sa
branche, qui pose déjà `includeInactive=true` ; relu à T0 — validation P8, L-5), **dans leur lot tolérant** (`Promise.allSettled`,
patron de `listProjects` : `+page.svelte:141-168`, `[id]/+page.svelte:261-280`) ; un échec rend `[]` (formulaire sans
colonne, sauf pour une ligne qui porte un code, ci-dessus, et sans effet sur l'AC-7). La fiche `[id]` charge **une
seule fois** (au lot de `:261`) et sert aussi le formulaire de modification (`:610`, dont `editProjects` se charge à
part, `:416` : `vatCodes` n'y est pas rechargé). C'est le seul appel neuf pour une société sans code (réponse `[]`) :
les tests de pages (`journal-entries-list-page.test.ts`, `journal-entry-page.test.ts`) moquent le client des codes —
leurs mocks gagnent cette ligne, seule modification de tests existants de cet AC.

**AC-2 — Réglage de la date et taux à la date.** Dès que `vatCodes` compte un code actif (au montage, ou à l'arrivée
tardive de la prop) **ou** qu'une ligne porte un code *(validation P3, H-1 : le statut décide de la colonne, AC-1, il
ne peut donc pas attendre qu'elle s'affiche)*, le formulaire lit le statut TVA de la
date de l'écriture par `getVatStatus(entryDate)` (81-3), une fois par date valide (même rebond que les cours,
`refreshOnDate`, `:306-318`, et même garde de date, `lookupDateValid`, `:249`), réponse périmée ignorée ; **colonne
affichée**, il charge aussi les taux
à cette date par le chargeur daté de 81-2b (une instance par formulaire). `méthode` = `setting.method` si `subject`,
sinon aucune. Échec du statut : le bouton « Ajouter la ligne de TVA » n'est pas offert (AC-4), un avis discret
« Réglage TVA illisible : la ligne de TVA ne peut pas être calculée » ; la saisie reste possible (le serveur juge). **Premier chargement au montage** : l'effet de date
existant (`:306-318`) ne programme aucune recherche au montage (`lastDate` part de la date initiale) et ne court plus
hors des états de saisie (`canWriteEntry`) ; il ne suffit donc pas — le statut et les taux se chargent aussi **au
montage** (création : date du jour ; modification : date de l'écriture), par un appel explicite, puis à chaque
changement de date valide. **Société non assujettie à la date** (`subject = false`, colonne affichée : `year_not_set`, ou `not_registered` avec
une ligne codée) : un avis discret sous le tableau
dit pourquoi aucune ligne de TVA n'est offerte et que les codes imposables seront refusés, **selon `reason`** —
« société non assujettie à cette date » (`not_registered`) ou « année non réglée dans *Paramètres → TVA* »
(`year_not_set`) : une société inscrite qui n'a pas réglé son année ne doit pas lire qu'elle n'est pas assujettie
(C-4b-v1-2) ; le motif est celui du statut, jamais recomposé. **Asynchronie** : le statut, les taux et les propositions
(AC-3) rejoignent `inflight` (`:246`) — l'envoi les attend, comme les cours, et ne part jamais sur une proposition en
vol —, et n'écrivent la saisie qu'aux états où `canWriteEntry(phase)` l'admet (J1, J2a, J7 : jamais après la
formation du corps gardé, J2b et suivants). Le rebond du changement de date est **vidé à l'envoi**, comme
`refreshOnDate.flush()` (`:695`) : sans quoi une date changée juste avant *Valider* partirait avec le statut et les
codes proposés de l'ancienne date (validation P2, L-7). Test : une proposition en vol à l'envoi est attendue, la ligne
part avec son code — l'arrivée d'une proposition n'ajoute jamais de ligne (AC-4 : la ligne de TVA ne s'ajoute que sur le
bouton) ; une date changée puis envoyée aussitôt part après le statut de la nouvelle date.

**AC-3 — Proposition du code.** Au choix d'un compte sur une ligne (`selectAccount`, `:321`), si la colonne est
affichée et que la ligne n'a pas de code **choisi par l'utilisateur**, le formulaire appelle
`GET /vat-codes/proposal?accountId=&date=` (81-4b, client neuf `proposeVatCode` dans la feature `vat-codes`) et pose
`vatCodeId` s'il n'est pas `null`, avec la provenance (`account` ou `equivalence`) rendue lisible : « proposé par le
compte » / « équivalent pour la méthode ». Choisir un code, ou *Aucun*, marque la ligne « choisie » : aucune
proposition ne la touche plus. Au changement de date, les lignes dont le code vient d'une proposition sont reproposées
(la méthode a pu changer) ; une réponse périmée (compte ou date changés depuis) est ignorée (compteur de séquence
**par `uid` de ligne**, AC-7, jamais par rang — une ligne insérée ou retirée entre-temps ne déplace pas la
réponse —, patron `reloadSeq`). **Aucun rattrapage** *(validation P6, C-0-5 : le rattrapage des P3 à P5 — registre des
demandes différées — est supprimé)* : un compte choisi pendant que la demande ne peut pas partir — date illisible ou
hors bornes (`lookupDateValid` faux), ou colonne encore masquée (premier statut non arrivé, date d'une période non
inscrite) — ne reçoit pas de proposition plus tard ; sa cellule de code reste vide, **visible** dès que la colonne
s'affiche, et l'utilisateur choisit le code ou rechoisit le compte (limite écrite : la proposition manque, elle ne
rattache rien à tort). Seules les lignes dont le code vient d'une proposition sont reproposées au changement de date
(ci-dessus) ; **une ligne relue n'est jamais proposée** tant que son compte n'est pas rechoisi (ouvrir une écriture pour
en changer le libellé ne code aucune ligne, et le `PUT` n'envoie aucun `vat` qu'elle n'avait pas). Un compte de rôle de TVA (`isVatAccountRole`, `vat-lines.ts`, AC-4 :
`VatPayable`, `VatRecoverable` ou une variante différée) n'est jamais
proposé (aucun défaut, C-4a) : le formulaire ne fait pas l'appel. Un code **choisi ou relu** reste sur la ligne quand
le compte change (le code est visible dans la colonne, le serveur juge aux rangs 6 à 8) : seul un code **proposé** suit
son compte *(validation P3, L-4 : limite écrite)*. Échec de la proposition : aucun code posé, sans
message bloquant. **Un code proposé suit le compte et la date qui l'ont proposé** *(validation P2, M-5 : sans cette
règle, corriger un compte choisi par erreur laissait le code de l'ancien compte sur la ligne — un faux rattachement
que le serveur n'a aucune raison de refuser, p. ex. un code de vente sur une ligne de banque)* : quand la ligne porte un
code **proposé** (non choisi, non relu) et que la nouvelle proposition rend `null`, échoue, ou n'est pas demandée
(compte vidé, compte de TVA), ce code est **retiré** (la ligne repasse sans code ; si c'était la dernière base de son
groupe, une ligne de TVA déjà ajoutée reste, sans base : AC-4, « Base déclarée ») ; un code choisi ou relu n'est jamais
retiré par une proposition. **Deux voies dans `selectAccount`** (`:321-338`) : la voie mono-devise (`if (!multiCurrency)`, qui
pose le compte et sort) et la voie multi-devises (`applyAccountChange`) ; la proposition se branche **après les deux**,
sur le compte effectivement posé — la sortie anticipée « même compte » (`:324`) ne propose rien. Le texte de
provenance se choisit par deux appels littéraux (`account` / `equivalence`), non par une clé fabriquée (AC-11).
Tests : proposition posée, `null`, réponse périmée ignorée, ligne choisie non touchée, reproposition au changement de
date, les deux voies de `selectAccount`, un compte de TVA qui ne fait aucun appel ; **aucun rattrapage** : compte
choisi avant l'arrivée du premier statut, puis statut `subject` → aucune proposition, cellule vide ; **écriture relue,
ligne sans code sur un compte à défaut, statut `subject` arrivé après le montage → aucune proposition, aucun `vat` au
`PUT`** ; **code proposé retiré** quand le
compte passe à un compte sans défaut (réponse `null`), à un compte de TVA, ou quand la proposition échoue, et quand la
reproposition d'un changement de date rend `null` ; code choisi gardé dans les mêmes cas.

**AC-4 — Rôle, groupe, ligne de TVA ajoutée sur un bouton et liée.** Fonctions pures dans un module neuf
`frontend/src/lib/features/journal-entries/vat-lines.ts` (testé seul), appelées par le formulaire :
- **rôle dérivé du compte** (C-5-11) : une ligne codée sur un compte de rôle `VatPayable` ou `VatRecoverable` est
  `tax`, toute autre ligne codée est `base` (les rôles différés ne sont pas offerts, `VAT_ROLE_DEFERRED_NOT_SUPPORTED`
  jusqu'à TVA-7 : sur un compte de rôle `VatPayableDeferred` ou `VatRecoverableDeferred`, la cellule du code est
  désactivée, aucun code n'est posé ni proposé — **sauf si la ligne porte déjà un code** (choisi ou relu, gardé au
  changement de compte, AC-3) : la cellule n'offre alors que *Aucun*, pour que le refus du serveur
  (`VAT_BASE_LINE_ON_VAT_ACCOUNT`, AC-8) ait un remède à l'écran ; validation P8, L-3). **Un seul prédicat de rôle** *(validation P3, M-3)* :
  `isVatAccountRole(role: string | null)`, `vat-lines.ts`, vrai pour les **quatre** rôles de TVA, `isVatTaxRole` pour les
  deux rôles `tax` — **paramètre élargi à `string | null`**, parce que le type `AccountRole` du frontend
  (`accounts.types.ts:10-20`) ne gagne les deux rôles différés qu'à 81-5b (choix C-5-24) : 81-5a ne touche pas
  `accounts.types.ts`, et ses tests passent les rôles en chaînes ;
- **groupe par code** (C-5-3) : les lignes `base` d'un même code partagent un groupe ; un code neuf prend le plus petit
  numéro libre (1-999) ; une ligne relue garde son groupe **tant que son code ne change pas** (une écriture posée par
  l'API peut porter deux groupes au même code). **Une ligne dont le code change** *(validation P4, M-2 : « une ligne
  relue garde son groupe », lu à la lettre, laissait une base passée du code A au code B dans le groupe de A —
  `VAT_GROUP_MIXED_CODES`, rang 9, que l'utilisateur ne peut pas lever, l'écran n'ayant pas de sélecteur de groupe)*
  quitte son groupe et prend celui des autres lignes `base` du nouveau code — le **plus petit** numéro s'il y en a
  plusieurs (écriture relue à deux groupes du même code) —, sinon le plus petit numéro libre — **libre = porté par aucune ligne du tableau, ligne `tax` et
  part non déductible comprises, quel que soit son code** *(validation P5, M-3 : la ligne `tax` du groupe quitté y reste ;
  un numéro « libre » compté sur les seules bases rendait à la base passée au code B le numéro de la ligne de TVA du
  code A, soit `VAT_GROUP_MIXED_CODES` — le défaut même que la règle vient lever)* ; *Aucun* lui retire tout groupe. Une ligne neuve codée suit la même règle. La ligne `tax` d'un groupe que ses bases ont quitté reste dans son
  groupe, quelle que soit son origine (relue, saisie, ajoutée par le bouton) : elle n'est jamais retirée d'office, et la
  « Base déclarée » s'affiche (ci-dessous). Fonction pure `groupFor(lines, uid, codeId)` de `vat-lines.ts`, appelée à
  la **seule pose d'un code** (jamais au changement de compte, qui ne re-dérive que le rôle : AC-7 ; validation P8,
  M-1), et qui rend le groupe actuel de la ligne quand `codeId` est son code actuel ; testée : changement de code
  d'une base relue, deux groupes relus au même code, **compte changé sur une base du second groupe relu : groupe
  gardé**, *Aucun*, **base relue passée du code A au code B dont la ligne
  `tax` du code A est gardée : le groupe de B n'est pas celui de la ligne `tax` de A** ;
- **ligne de TVA sur bouton** *(validation P6, C-0-5 : remplace la génération automatique des P1 à P5 — éligibilité
  par geste, marque « touchée », réévaluation des arrivées asynchrones, recalcul tant que non retouchée, retrait
  d'office, marque « TVA retirée », `vatMark`)* : chaque groupe **sans ligne `tax`** dont le code est de genre `sale` ou
  `purchase` **avec** une catégorie de taux offre, sous la dernière ligne de base du groupe (dans la cellule du code),
  un bouton **« Ajouter la ligne de TVA »**. Une fonction pure de `vat-lines.ts`, `taxLineOffer(lines, group, ctx)`,
  décide s'il est offert ou rend le motif de son absence (`ctx` : méthode, statut, taux à la date, comptes) ; **offert, elle
  rend aussi le plan d'insertion** (la ligne `tax`, et la part non déductible de l'AC-5, avec leurs montants), que le clic
  insère tel quel : le montant se calcule **une seule fois**, dans cette fonction, non une seconde fois au clic
  (validation P7, L-2, DRY) ; elle est testée seule. Le bouton est offert seulement si **tout** tient : statut **de la date courante** reçu, `subject`,
  méthode `effective` ; taux de la catégorie du code en vigueur à cette date (chargeur daté de 81-2b, taux de la date
  courante seulement) ; compte du rôle voulu présent, **actif et imputable** — `VatPayable` (vente) ou `VatRecoverable`
  (achat), rôles singletons (`crates/kesh-core/src/chart_of_accounts/mod.rs:121-135`), trouvés dans `accounts` ; filtre
  `a.active && a.postable`, celui de la liste du sélecteur de compte (`AccountAutocomplete.svelte:229-237`), non une
  règle récrite — ; bases lisibles (`readJournalAmount` : « 1.234 » ambigu n'offre rien ; une base en devise dont le CHF
  n'est pas encore dérivé non plus), base nette non nulle, montant calculé non nul ; et l'écriture ne porte **aucune
  ligne sans code** sur le compte de TVA voulu. Sinon le bouton n'est pas offert, et le motif s'affiche en avis discret
  sous le tableau quand il appelle un geste : TDFN ou taux forfaitaire (§ 1.4 : « la base se saisit TVA comprise », une
  phrase sous le tableau, **affichée dès que la colonne l'est et que la méthode à la date est l'une des deux**,
  sans condition sur les lignes — validation P7, L-3), aucun taux à la date (avis « aucun taux en vigueur au … » de 81-2b,
  `common-vat-rates-none-at-date`), compte de TVA absent (avis nommant le rôle et *Plan comptable*), statut illisible
  (AC-2), ligne sans code sur le compte voulu — « Une ligne de TVA est déjà saisie sur le compte n : codez-la pour la
  lier à sa base » ; c'est alors le code que l'utilisateur pose sur cette ligne qui en fait la ligne `tax` du groupe de
  ce code (rôle dérivé du compte, groupe : celui des bases du même code, sinon le plus petit numéro libre). Société non
  assujettie, code `acquisition`, `outside` ou `correction`, code sans catégorie, base illisible ou nulle : bouton
  absent, sans avis propre (l'avis de l'AC-2 ou le refus de `canSubmit` suffisent). Une ligne **codée** sur le compte de
  TVA est la ligne `tax` de **son** groupe : elle n'ôte pas le bouton d'un **autre** groupe (C-5-19 a) ;
- **au clic** — un geste de l'utilisateur, aux seuls états où `canWriteEntry(phase)` l'admet (le bouton est désactivé
  hors saisie, comme les autres contrôles) ; synchrone, aucun appel au serveur : le formulaire **insère le plan rendu
  par `taxLineOffer`**, sans rien recalculer (validation P7, L-2 ; validation P8, L-2 : cette puce disait encore « le
  formulaire calcule ») — plan où `B` = somme nette des bases du groupe en valeur absolue, sur le CHF de chaque ligne
  (`debit` / `credit`, jamais le montant en devise), le montant `lineVatAmount(B, taux)` (`vat-purchase.ts:40`, parité
  avec `line_vat_amount` du serveur ; DRY : aucune seconde fonction d'arrondi), soit une ligne `tax` du même code et du même groupe, **du même côté** que la base
  (crédit pour une vente au crédit, débit pour un achat au débit ; sens net de la somme des bases), sur le compte du rôle
  voulu, insérée **juste après la dernière ligne de base** du groupe (une ligne vide du brouillon n'est jamais écrasée, une
  ligne vide de fin de tableau reste), **par une fonction unique d'insertion** qui décale `lineRefusals` et `rateNotAfc`
  par une fonction neuve `shiftAfterInsertion`, symétrique de `shiftAfterRemoval` (`JournalEntryForm.svelte:668`) —
  comme `removeLine` (`:678`) décale par celle-ci au retrait (validation P3, M-1) ; code partiellement déductible : la
  paire de l'AC-5 ;
- **ensuite, une ligne ordinaire** : la ligne ajoutée ne se recalcule **jamais** — ni quand une base, le code, la date,
  le statut, les taux ou un cours changent — et ne se retire jamais d'office ; l'utilisateur la retouche ou la supprime
  comme toute ligne (`removeLine`, deux lignes au moins, `:679`), et l'écart éventuel s'avertit (AC-6), comme pour une
  ligne relue ou retouchée (Kesh ne recalcule pas la TVA facturée, art. 28 al. 1 LTVA, conception § 1.3). Supprimée, le
  groupe se retrouve sans ligne `tax` et le bouton revient. Une date qui amène une méthode TDFN ou taux forfaitaire
  laisse la ligne en place : le serveur la refuse sous la ligne (`VAT_TAX_LINE_NOT_ALLOWED`, AC-8) ;
- **ligne `tax` sans base** : une ligne codée sur un compte de TVA dont le groupe n'a aucune base montre un champ
  « Base déclarée » (`baseAmount`, montant positif, même lecture que les montants, `readJournalAmount` ; **affiché aussi
  dès qu'une ligne relue en porte un, même si son groupe a des bases** : le `PUT` le renvoie, rien ne se perd en
  silence — validation P7, L-5) ; vide, la ligne
  sera refusée par le serveur (`VAT_TAX_LINE_WITHOUT_BASE`) : le formulaire le signale sous la ligne avant l'envoi,
  sans bloquer (le serveur juge).
Tests (`vat-lines.test.ts`) : `taxLineOffer` — offert (vente, achat), et chacun des motifs d'absence (TDFN, taux
forfaitaire, non assujettie, statut illisible, statut ou taux d'une autre date, aucun taux, compte du rôle absent ou
archivé ou non imputable, code sans catégorie, code `acquisition`, base ambiguë, base en devise sans CHF, montant nul,
base nette nulle, ligne sans code sur le compte voulu, groupe qui a déjà sa ligne `tax`) ; ligne codée d'un groupe A qui
n'ôte pas le bouton du groupe B ; calcul de la ligne au clic : vente et achat (côté, compte, montant), deux bases au
même code (une ligne, somme), base en devise (CHF), insertion après la dernière base ; numéro de groupe libre, groupe
relu gardé, rôle dérivé du compte. Formulaire (`JournalEntryForm.vat.test.ts`) : **aucune ligne sans clic** — nouvelle
écriture, compte choisi, code proposé, montant saisi : aucune ligne ajoutée tant que le bouton n'est pas cliqué ;
écriture relue sans ligne de TVA codée ouverte puis libellé changé : aucune ligne ; clic → ligne insérée après la
dernière base, refus de ligne décalé ; **jamais recalculée** : base modifiée après le clic, ou date changée, ou taux
arrivés pour une nouvelle date → montant inchangé, écart averti (AC-6) ; ligne supprimée → bouton revenu ; ligne de TVA
déjà saisie **sans code** sur le compte voulu : pas de bouton, avis, puis codage de cette ligne ; écriture relue codée à
un code A (base et TVA), base ajoutée au code B : bouton du groupe B offert, sans avis ; bouton désactivé hors des états
de saisie.

**AC-5 — Scission déductible / non déductible.** Pour un code d'achat dont `deductiblePct` < 100 (comparaison
**décimale** de la chaîne `"50.00"`, jamais une comparaison de chaînes ; une seule fonction `isPartlyDeductible(code)`
de `vat-lines.ts`, que l'AC-5, l'AC-6 et l'AC-9 emploient — validation P4, L-7), le clic sur « Ajouter la ligne de
TVA » (AC-4) insère **deux** lignes : la ligne `tax`, qui porte la **part déductible**, puis, juste après elle, une ligne
**ordinaire, sans code** (C-4-18), au compte de la première base du groupe, même côté, qui porte la part non déductible
— par la même fonction d'insertion. **Calculées une fois, au clic, puis deux lignes ordinaires** *(validation P6,
C-0-5 : la paire, ses marques et son cycle de vie — recalcul commun, retouche qui marque les deux, « TVA retirée » —
sont supprimés)* : aucune ne se recalcule ni ne se retire d'office ; la ligne non déductible n'a ni `vat` ni marque, rien
ne la rattache à la ligne `tax` ; supprimer l'une ne touche pas l'autre ; l'écart éventuel s'avertit (AC-6). À
`deductiblePct` = 0, la part déductible est nulle : le bouton n'est pas offert (montant calculé nul, AC-4) et la TVA non
déductible se saisit dans la charge (limite écrite). Fonction pure
`scinderTva(montant, pct)` dans `vat-lines.ts`, qui réemploie `lineVatAmount` pour la part déductible (non
déductible = montant − déductible, somme exacte), testée sur la **table de vecteurs de 81-4b, lue ou recopiée
telle quelle** (T0 : lue si 81-4b l'a posée dans un fichier du dépôt, recopiée avec sa source citée sinon ; 100, 0, 50,
33,33, demi-centimes). Test : achat 1000.00 à 8,1 % déductible à 50 %, clic → 40.50 sur l'impôt préalable (`tax`),
40.50 sur la charge (sans code), dans cet ordre après la dernière base ; à 33,33 % → somme exacte ; base modifiée après
le clic → les deux montants inchangés, écart averti ; ligne `tax` supprimée → part non déductible gardée, bouton
revenu ; part non déductible supprimée → ligne `tax` gardée, pas de bouton ; la part non déductible part sans clé
`vat`. Limite écrite : supprimer la seule ligne `tax` puis cliquer de nouveau ajoute une seconde part non déductible —
geste explicite, les deux lignes sont visibles côte à côte.

**AC-6 — Écart averti, à l'écran et après l'envoi.** (a) **À l'écran** : pour chaque groupe dont le code a une
catégorie, le formulaire calcule l'attendu **selon la règle de 81-4b AC-5, telle qu'elle y est écrite et non
paraphrasée** — une ligne `tax` qui porte `baseAmount` se compare **seule**, à sa propre base (tolérance 0,01) ; les
autres lignes `tax` du groupe (sans `baseAmount`) se comparent **ensemble**, par la **somme** de leurs montants, à
`line_vat_amount` de la somme des bases du groupe (valeur absolue, sens ignoré), tolérance 0,01 × max(1, nombre de
lignes `base`), l'écart se portant sur la première d'entre elles ; part déductible pour un compte `VatRecoverable`
d'un code dont `deductiblePct` < 100 — et, au-delà de la tolérance, affiche sous la ligne « TVA attendue X, saisie Y (écart Z) » — avertissement, jamais blocage ; un groupe
imposable sans ligne `tax` en méthode effective (ligne pas encore ajoutée, ou supprimée) montre « TVA attendue X,
aucune ligne de TVA », à côté du bouton de l'AC-4 quand il est offert — **seulement si l'attendu** (part déductible
comprise pour un code d'achat) **n'est pas nul**, comme le serveur (81-4b AC-5, « dont l'attendu … n'est pas nul ») :
un code d'achat à `deductiblePct` = 0 (AC-5, la TVA se saisit dans la charge) ou une catégorie à taux nul n'affiche
aucun avis *(validation P7, M-1)*.
La règle de comparaison est **une** fonction pure de `vat-lines.ts`, testée sur les cas de 81-4b AC-5 (exacte, un
centime, deux centimes, deux bases, `baseAmount`, déductible 50 %, deux lignes `tax`) **et sur l'attendu nul** (`deductiblePct`
= 0, taux nul : aucun avis « aucune ligne de TVA »). (b) **Après l'envoi** : les
`warnings` de la réponse du `POST` / `PUT` (81-4b) s'affichent en avis non bloquant (toast d'avertissement, une ligne
par avertissement, rang de ligne du formulaire par `formIndexOfServerLine`, `fx-lines.ts`, montants au format suisse) :
`VAT_AMOUNT_DEVIATION` (« Ligne n : TVA attendue X, saisie Y ») et `VAT_RATE_MISSING_AT_DATE` (« Ligne n : aucun taux
de la catégorie … à cette date ») ; un code d'avertissement inconnu s'affiche par son code. **Forme imposée par les
gardes i18n** (AC-11) : une **table littérale** code → `[suffixe de clé, repli français]`, un seul objet, une entrée
par ligne, dans un fichier neuf `vat-entry-warnings.ts`, résolue par **un seul** site de gabarit
(`i18nMsg` sur le gabarit `journal-entries-vat-warning-${entry[0]}`, repli `entry[1]`, variables de l'avertissement) — exactement le patron de `vat-settings-labels.ts`
(`:51-57`, `:77-78`), qui **est** un gabarit et que trois tables de `i18n-keys.test.ts` déclarent (AC-11) —, exportée
pour la garde de cardinalité (`CARDINALITES`) ; « Ligne n » est le rang **du formulaire** (`formIndexOfServerLine`,
+ 1), non le rang serveur, quand une ligne vide a été sautée. L'écriture est enregistrée :
`onSuccess` est appelé comme aujourd'hui. Types : `JournalEntryResponse` (`journal-entries.types.ts:62`) gagne
`warnings?: VatEntryWarning[]`.

**AC-7 — Envoi : `vat` de chaque ligne, au `POST` comme au `PUT`.** `LineDraft` (`form-helpers.ts:14-34`) gagne
`vat?: LineVatDraft` (`codeId`, `role`, `group`, `baseAmount`, plus l'état d'écran du **code** : provenance,
« choisie » ; **le rôle se dérive du compte (AC-4) à la pose du code et à chaque changement de compte, et le groupe
suit `groupFor` à la seule pose d'un code (code neuf ou changé, ou *Aucun*) — jamais au changement de compte ni au
renvoi : une ligne relue dont le code ne change pas garde son groupe relu, même si son compte change, et une ligne
relue dont ni le code ni le compte ne changent part au `PUT` avec son rôle et son groupe relus, à l'identique**
*(validation P7, L-1 ; validation P8, M-1 : « le groupe suit `groupFor` aux mêmes moments », changement de compte
compris, regroupait une base du second groupe relu d'un même code dans le premier — la ligne `tax` du second restait
sans base, `VAT_TAX_LINE_WITHOUT_BASE` ou écart, sur une simple correction de compte, contre la règle de l'AC-4
« une ligne relue garde son groupe tant que son code ne change pas »)*) ; **aucune autre marque** *(validation P6, C-0-5 : `vatMark` — `group`, `part`, `touched` — et l'état
« TVA retirée » du module, posés en P3, n'ont plus d'objet, la ligne ajoutée par le bouton n'étant jamais recalculée ni
retirée : supprimés)*. **Identité de ligne**
*(validation P3, M-1)* : `LineDraft.uid?: number`, attribué par le module (compteur propre au formulaire) au premier
geste qui en a besoin, jamais envoyé, optionnel pour que les autres constructeurs de `LineDraft` (assistant,
`opening-balances`, tests) ne changent pas ; les séquences de proposition (AC-3) et le
codage des lignes de l'assistant (AC-9) s'adressent par `uid`, **jamais par rang** ; toute substitution de `lines`
(`applyAssistant`, `:578`) remet à zéro les séquences du module. Test : une proposition
en vol pour une ligne devant laquelle on insère une ligne de TVA, ou que l'on retire, atteint la bonne ligne ou est
ignorée ; un refus de ligne suit l'insertion. `CreateJournalEntryLineRequest` (`journal-entries.types.ts:158`) gagne
`vat?: { codeId: number; role: VatLineRole; group: number; baseAmount?: string }` — `VatLineRole` aux **quatre**
valeurs de l'API, puisqu'une ligne relue renvoie son rôle tel quel (le formulaire ne pose lui-même que `base` et `tax` ;
un rôle différé est refusé par le serveur, `VAT_ROLE_DEFERRED_NOT_SUPPORTED`, AC-8 ; validation P4, L-13) — ; les
entrées de la conversion (`CreateConversionRequest.entries`, `journal-entries.types.ts:175`, que le serveur refuse
porteuses de `vat`, C-4a-v1-1) n'en héritent pas : leurs lignes sont typées sans `vat` (`Omit`), constaté par un
`@ts-expect-error` dans `journal-entries.types.test.ts`, patron de 53-1a (validation P4, L-9) ; et
`JournalEntryLineResponse` (`:11`) `vat?: { codeId; role; group; baseAmount? }`. Les **deux** chemins de construction
du corps le portent : `lineToPayload` (`fx-lines.ts:189-214`, lignes en devise et société multi-devises) et la
construction CHF de `handleSubmit` (`JournalEntryForm.svelte:716-725`) — une fonction unique `vatToPayload(line)`
(DRY) ; une ligne sans code n'envoie **pas** de clé `vat` (corps identique à aujourd'hui, test d'égalité sur un corps
de référence). **Modification** : `lineResponseToDraft` (`form-helpers.ts:55-68`) relit `vat` (provenance « relue » :
aucune proposition ne retire ni ne remplace ce code, AC-3), si bien que le
`PUT` **renvoie** le `vat` de chaque ligne — exigence de C-4a-p3-2 (sinon le `PUT` retire les codes). **Ce renvoi ne
dépend ni de la colonne affichée, ni de la liste des codes chargée, ni du statut** : il se fait depuis le brouillon, que
la colonne soit masquée par un échec de chargement ou non ; et aucune ligne n'est ajoutée sans clic (AC-4). Test (fiche
d'abord, rouge) : une écriture codée relue, dont on ne change que le libellé, part au `PUT` avec ses quatre attributs
par ligne, à l'identique — y compris quand `vatCodes` est `[]` et quand le statut échoue. Le type de réponse du rôle
accepte les quatre valeurs de l'API (`base`, `tax`, `base_deferred`, `tax_deferred`) : une écriture relue peut en
porter d'autres que celles que le formulaire pose, et les renvoie telles quelles. Le corps gardé du doublon (`kept`,
`:567`) porte `vat` sans traitement propre. **Inventaire clos des `PUT` d'une écriture côté frontal** (validation P4,
L-11) : `updateJournalEntry` (`journal-entries.api.ts:92`) n'a qu'un appelant, le formulaire
(`JournalEntryForm.svelte:781`) — aucun autre écran ne réécrit une écriture et ne risque d'en retirer les codes ;
T0 le regreppe. Le lien « ligne en devise » : `vat` et `foreign` coexistent (81-4a AC-5).

**AC-8 — Refus du serveur, sous la ligne.** Les dix codes de 81-4b (`VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`,
`VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_TAX_LINE_NOT_ALLOWED`,
`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`,
`VAT_GROUP_MIXED_CODES`, `VAT_TAX_LINE_WITHOUT_BASE`), `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (81-4a) et le
`VALIDATION_ERROR` nommant `lines[].vat.codeId` (1452, sans `details.line`) s'affichent : sous la ligne de
`details.line` (traduite par `formIndexOfServerLine`, rang 1-based, patron du traitement des refus de devise,
`JournalEntryForm.svelte:843-858`) avec le **message du serveur** (déjà traduit), sinon en refus de formulaire
(`formRefusal`). Une table `isVatRefusalCode` dans un module neuf `vat-refusals.ts` (patron `fx-refusals.ts`), testée
contre la liste des codes. **Garde, par l'inventaire du complément** (D4-ter : on n'énumère pas les formes qui
marchent) : un test Vitest lit `docs/api-external.md` (précédent : `i18n-keys.test.ts` lit les catalogues par
`../crates/…`) et relève **toutes** les lignes du tableau des codes d'erreur de la § 10 (entre son titre `## 10.` et le titre `## `
suivant), de forme `` | `<statut à trois chiffres>` | `VAT_…` | `` — **quel que soit le statut** *(validation P2, M-2 :
la forme « `` | `409` | `` » écrite en P1 excluait les `400`, statut des onze codes de ligne ; appliquée à la lettre, la
garde ne relevait que quatre codes `409` et ne gardait rien)* —, dont le code commence par `VAT_` ; une ligne d'un autre
tableau (p. ex. le tableau des refus de l'avoir, `api-external.md:820`, de forme `` | texte | `VAT_…` | `400` … ``) ou
le tableau des **avertissements** de 81-4b (sans colonne de statut) n'est pas relevée — T0 le constate, et si la forme
les capture, leurs codes vont à `AUTRES_CODES_VAT` ; l'ensemble relevé doit égaler exactement l'union de deux ensembles clos — les codes
de ligne de `vat-refusals.ts`, et une liste **en dur** `AUTRES_CODES_VAT` des codes `VAT_*` du tableau qui ne sont pas
des refus de ligne (`VAT_CODE_DUPLICATE`, `VAT_CODE_IN_USE`, `VAT_RATE_NOT_VALID_AT_DATE`, les cinq clés de
`VAT_SETTINGS_REFUSAL_LABELS` de 81-3 — `VAT_PERIODICITY_INCOMPATIBLE`, `VAT_FLAT_RATE_NOT_ALLOWED`,
`VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`, `VAT_SETTINGS_REASON_REQUIRED` —, `VAT_DEFAULT_ON_VAT_ACCOUNT`, et ce que
81-1b et 81-2b auraient ajouté, relu à T0) : un code du tableau qu'aucun des deux ne nomme
(un code `VAT_*` neuf, à classer), ou un code d'une liste absent du tableau, rougit. Sonde : une liste à laquelle on
retire un code rougit. (Le sous-ensemble « codes de ligne » ne se discerne pas dans le tableau : c'est pourquoi le test
inventorie le reste.) Les onze codes de l'AC-8 et `VAT_DEFAULT_ON_VAT_ACCOUNT` sont portés au tableau de la § 10 par
les fiches amont : 81-4b le complète de ses dix codes (AC-6 de 81-4b), 81-4a de ses deux (fiche 81-4a, AC-8 : « (§ 10) :
les deux codes de cette story » ; constaté sur sa branche, `docs/api-external.md:1851-1852` à `23a8ebebb`)
*(validation P8, L-1 : la remédiation de la P7, M-2, posait le contraire pour 81-4a, sur une prémisse fausse)*. La
garde exigeant l'égalité exacte, T0 relit néanmoins les lignes du tableau après les fusions ; **pour tout code de
`vat-refusals.ts` ou de `AUTRES_CODES_VAT` qui n'y figurerait pas, cette story ajoute sa ligne au tableau de
`docs/api-external.md`** (statut, route, `details`, « depuis la release de l'Epic 81 » ; document,
hors modules ; G25 de `textes_coherents.rs` relue), au lieu d'affaiblir la garde. La saisie reste modifiable (J1), comme pour les autres refus.

**AC-9 — Assistant TVA achat : inchangé dans son calcul, ses lignes codées par le formulaire.** `VatPurchaseAssistant`
et `vat-purchase.ts` ne changent pas de calcul (TVA-2.1 les remplacera). À l'insertion (`applyAssistant`,
`JournalEntryForm.svelte:578-596`), si la colonne est affichée (AC-1), le formulaire demande la proposition pour la
ligne de charge (AC-3) ; si elle rend un code d'achat et que la méthode à la date est `effective`, la ligne de charge
devient `base` de ce code et la ligne d'impôt préalable de l'assistant devient la ligne `tax` du même groupe (la ligne
de TVA de l'assistant **est** celle du groupe : le groupe a sa ligne `tax`, le bouton de l'AC-4 n'est pas offert, pas
de doublon) ; sinon les lignes restent sans code. ⚠️ L'assistant désigne le compte d'impôt préalable par le réglage de
facturation (`defaultVatRecoverableAccountId`, `journal-entries/+page.svelte:205`), le serveur juge la ligne `tax` par
le **rôle** du compte (C-4-17) : si ce compte n'a pas le rôle `VatRecoverable`, **aucune** des deux lignes n'est codée
— ni l'impôt préalable (sinon `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`), ni la charge *(validation P6, M-2 : coder la charge
seule, comme l'écrivait la fiche depuis la P2, contredisait Q-5-5 — « non codées si le compte désigné n'a pas le rôle
`VatRecoverable` » — et, avec le bouton, laissait un groupe sans ligne `tax` dont le bouton offrait une seconde ligne
d'impôt préalable sur le compte du rôle : la TVA doublée d'un clic que l'avis « aucune ligne de TVA » invitait à
faire)* ; le manuel le dit. ⚠️ **L'assistant ne sait ni scinder ni lire le taux du code** *(validation P1)* :
il pose la TVA entière au taux que l'utilisateur lui a fait choisir. Il ne **code donc pas** — charge et impôt
préalable restent sans code — quand le code proposé a `deductiblePct` < 100 (la ligne `tax` déclarée entière serait
avertie à tort « TVA attendue 40.50, saisie 81.00 » : l'achat à déduction partielle se saisit au formulaire, qui scinde,
AC-5) ; quand le **taux choisi** à l'assistant diffère de celui de la catégorie du code à la date, il code et
laisse le serveur avertir (l'écart de taux est une vraie information). La proposition de l'insertion est un appel
asynchrone : elle suit l'AC-2 (`inflight`, `canWriteEntry`) ; l'insertion ne l'attend pas pour s'afficher, et le
codage arrive ensuite sur les lignes que l'assistant vient de poser (repérées par leur `uid`, AC-7, non par leur rang) ;
**il suit les règles de l'AC-3** : réponse ignorée si la date, le compte de la ligne de charge **ou celui de la ligne
d'impôt préalable** ont changé depuis (validation P8, L-4), ou si l'une des deux lignes a été codée par l'utilisateur, et **aucune des deux lignes n'est codée si l'une a disparu** (« ensemble ou pas du tout »,
validation P7, L-4).
Tests : `JournalEntryForm.assistant.test.ts` reste vert sans modification ; tests neufs : insertion codée (effective,
code d'achat proposé), insertion non codée (pas de proposition ; TDFN ; compte désigné sans rôle ; code à
`deductiblePct` < 100). E2E `vat-purchase-assistant.spec.ts` vert.

**AC-10 — Fiche de l'écriture.** La fiche (`routes/(app)/journal-entries/[id]/+page.svelte:728-780`) montre une colonne
« Code TVA » si une ligne en porte un : le code court (et son libellé en bulle), le rôle « TVA » pour une ligne `tax`,
la base déclarée si posée. Le code se lit par la liste des codes (`GET /vat-codes`, inactifs compris, via la feature de
81-1b) ; un identifiant absent de la liste s'affiche `#id`. Test de page.

### Textes, manuel, recette

**AC-11 — i18n, quatre locales, gardes** *(AC-13 de la mère, part du formulaire)*. Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), dans un **bloc propre** à la story : colonne,
provenances, bouton « Ajouter la ligne de TVA », avis (statut illisible, rôle de TVA absent, TDFN TVA comprise, ligne
sans code sur le compte de TVA, base déclarée manquante), écart (avec
`$expected`, `$found`, `$diff`), avertissements après envoi (`$line`, `$expected`, `$found`, `$category`), part non
déductible, fiche de l'écriture. **Préfixes conformes au lint de propriété** *(validation P1, qui corrige la fiche
mère : `journal-entry-vat-*` n'est PAS conforme)* : pour un dossier de `features` dont le nom compte un tiret,
`keyBelongsToFeature` exige le préfixe `<dossier>-` (`lint-i18n-ownership.js`), soit **`journal-entries-vat-*`**
(pluriel, comme `journal-entries-edit-conflict`) dans `features/journal-entries` — le préfixe `journal-entry-` est
celui de la dette #30, dont la liste `KNOWN_VIOLATIONS` ne s'allonge pas —, `vat-codes-*` pour tout texte de la feature
`vat-codes` ; les textes des pages de `routes/` (fiche) sous `journal-entries-vat-*` — `npm run lint-i18n-ownership`
vert, sans entrée neuve à `KNOWN_VIOLATIONS`. **Gardes de `i18n-keys.test.ts`** *(validation P2, M-1, qui corrige la
P1 : le patron `vat-settings-labels.ts` n'est pas « sans gabarit », il en est un, `:78`)* : **un seul** gabarit neuf,
celui de la table des avertissements après envoi (AC-6), déclaré comme ceux de tva1-3 — une ligne
`'lib/features/journal-entries/vat-entry-warnings.ts  journal-entries-vat-warning-'` à `SITES_GABARIT_ATTENDUS`, le
préfixe et ses deux valeurs **en dur** à `MOTIFS_DYNAMIQUES` (`amount-deviation`, `rate-missing-at-date`), le préfixe
à `CARDINALITES` lu depuis la production (`Object.keys(VAT_ENTRY_WARNING_LABELS).length`, la table importée en tête
du fichier), `sitesGabarit` **14 → 15** et les commentaires « Les 12 préfixes dynamiques » (12 → 13, juste) / « Les 12 sites de
gabarit » (déjà périmé à `b293a4a8c` : la liste en compte 14, tva1-3 ne l'a pas relevé ; il devient **15**) recomptés,
ainsi que le titre du test `:1912` (« les 12 préfixes dynamiques sont déclarés, et leurs 14 sites confrontés » :
**13** et **15** ; validation P4, L-3) — les jetons `12` et `14` se greppent, et la fusion de 81-1b, qui ajoute son
propre gabarit (`vat-codes-box-`), les décale encore : recomptés par le second arrivé ; aucun autre gabarit, aucun ternaire dans le premier argument — la
provenance (AC-3) et tous les autres textes passent par des appels `i18nMsg` littéraux. `clesDepuisTsMin` n'est pas
une garde de cardinalité (borne basse des clés lues dans les `.ts`) : il ne bouge que si la garde le dit. ⚠️ Le lien de
la table au serveur (les codes de `AvertissementTva` de 81-4b, `kesh-core`) n'a pas de garde Rust à l'image de G28 :
la cardinalité en dur de `MOTIFS_DYNAMIQUES` et l'affichage par son code d'un avertissement inconnu (AC-6) en tiennent
lieu — limite écrite (C-5-20). `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts:1458` (4317 à `b293a4a8c`)
**recompté** depuis la source après le code, et de nouveau par le second arrivé après les fusions de 81-1b, 81-2b et
de 81-5b — avec `sitesGabarit` (14 à `b293a4a8c`, +1 par la table de l'AC-6), `sitesNonResolus` (31), `relais` (6) et
`clesDepuisTsMin`, relevés par la garde dans le même passage et inscrits seulement s'ils bougent, chacun avec sa cause
(les deux filles touchent le même fichier de compteurs : se recomptent, ne se fusionnent pas).
`i18n-entrees-a-variables.test.ts` (mêmes variables dans les quatre locales) vert. **`i18n-libelle-en-dur.test.ts`**
*(validation P4, L-2 ; même règle que l'AC-3 de 81-5b)* : toute déclaration neuve à suffixe `Label`, `Text` ou `Display`
dans les fichiers de la story (p. ex. un libellé de provenance ou d'avertissement) change `CANDIDATES_ATTENDUES` (195 à
`b293a4a8c`, `:561`) et la partition (`conforme` 174, `:1078`) — à relever par la garde, nommer en commentaire comme les
entrées précédentes, et recompter par le second arrivé avec les compteurs de `i18n-keys.test.ts`. Gardes du serveur sur les
catalogues (`parity_between_locales`, `textes_coherents.rs` G9, G29 pour les chapitres du manuel) vertes ; G24 et G28
ne lisent pas ces fichiers (relu à T0). Tout repli Svelte égale la valeur `fr-CH` de sa clé.

**AC-12 — Manuel utilisateur FR** *(AC-14 de la mère, part du formulaire)*. Sans PDF (consignes communes). G29 : aucun
`\section` neuf, sous-sections dans les chapitres existants (liste de `docs/manual/chapitres.txt` inchangée).
`chapitres/utilisateur/ecritures-comptables.tex` (`\subsection{Saisie d'une écriture en partie double}`, `:4-47`) :
une `\subsection` neuve *Code TVA des lignes*, placée juste après *Exemple de saisie* (`:49`) — et non une
sous-section de la `\subsection` de `:4`, qui serait une `\subsubsection` (validation P2, L-5) — la colonne (qui
n'apparaît que pour une société inscrite à la TVA à la date de l'écriture, ou dont une ligne porte un code), la
proposition par le compte (et l'équivalent), le bouton « Ajouter la ligne de TVA » et la ligne liée qu'il calcule une
fois (jamais recalculée ensuite : une base changée après le clic se lit à l'écart averti), la scission
déductible, l'écart averti (à l'écran et après l'enregistrement), la TDFN et le taux forfaitaire (base TVA comprise,
aucune ligne de TVA), la base déclarée, ce que fait l'assistant TVA achat (`:47`) quand la colonne est là, la
modification qui garde les codes, les refus courants et leur remède ; trois `\keshscreenshot` (colonne, bouton et ligne de TVA
ajoutée ; achat scindé ; écart sous une ligne), dont les PNG (`tva-saisie-*.png`, issus des captures de l'AC-13)
**entrent au dépôt** dans `docs/manual/fr/screenshots/` (précédent : 37-x, `md-*.png` ; sans fichier, la macro retombe
sur `_placeholder.png`, qui ne fait pas échouer la compilation) ; **les autres captures de l'AC-13 restent hors
dépôt**. Les chapitres du plan comptable et des rapports sont à 81-5b. Le manuel d'administration ne change pas.

**AC-13 — Tests, E2E et captures** *(AC-15 de la mère, part du formulaire)*.
- Vitest : `vat-lines.test.ts` (AC-4 à AC-6), `vat-refusals.test.ts` (AC-8), `vat-code-visibility.test.ts` (AC-1 :
  chacune des quatre valeurs de `registration`, avec et sans ligne codée, avec et sans code actif ; s'il n'est pas déjà
  posé par 81-5b), tests du formulaire
  (`JournalEntryForm.vat.test.ts` neuf : colonne, proposition, bouton et ligne ajoutée, scission, écart, envoi,
  modification, refus, assistant, **aucune ligne sans clic** — écriture neuve comme écriture relue —, proposition en vol
  à l'envoi),
  `vat-entry.svelte.ts`, `vat-entry-warnings.ts` (table close, garde de cardinalité), fiche, client `proposeVatCode`,
  mocks de tests de pages (AC-1).
- E2E neuve `frontend/tests/e2e/journal-entry-vat-codes.spec.ts` (préréglage `with-company` ; montage par l'API :
  jeu suisse installé, `POST /vat-codes/swiss-set`, **inscription** couvrant la date des écritures
  (`POST /vat-settings/registrations`) **et** année réglée en méthode effective (`PUT /vat-settings/years/{year}`) par
  l'API de 81-3 — sans l'inscription, le statut rend `subject = false`, `reason = not_registered` (validation P2, L-3) —,
  rôles `VatPayable` / `VatRecoverable` présents au plan livré — relu à T0 ; **le défaut du compte de produit se pose
  par l'API des comptes** (`defaultVatCodeId`, 81-4a), son écran étant à 81-5b) : nouvelle écriture sur ce compte → code
  proposé, clic sur « Ajouter la ligne de TVA » → ligne de TVA sur le compte de TVA due, contrepartie saisie,
  enregistrée ; fiche : code affiché ;
  modifier le seul libellé → codes gardés (relus par l'API, `vat` présent, **et aucune ligne de TVA ajoutée à la
  modification**) ; achat à 50 % déductible, clic → scission ; TVA retouchée d'un franc → avertissement affiché après
  l'enregistrement ; **société non inscrite, jeu suisse installé** *(validation P3, H-1 ; test joué avant
  l'inscription)* : le formulaire de nouvelle écriture n'a ni colonne ni avis. Specs existantes vertes : `journal-entries.spec.ts`, `journal-entry-unknown-outcome.spec.ts`,
  `vat-purchase-assistant.spec.ts` (relues à T0).
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/tva15a/captures/`) : formulaire sans colonne (société sans
  code, et société non inscrite avec le jeu installé) ; colonne avec code proposé et sa provenance ; bouton « Ajouter la ligne de TVA » offert, puis ligne de TVA ajoutée (vente) ; achat scindé ; écart affiché sous
  une ligne ; avertissement après l'enregistrement ; refus sous une ligne ; TDFN (phrase « TVA comprise », sans ligne de
  TVA) ; assistant TVA achat inséré et codé ; fiche de l'écriture.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [ ] **T0 — Étape 0** : 81-4a, 81-4b, 81-1b, 81-2b fusionnées dans la branche de l'epic (sinon : s'arrêter et le
  dire ; aucune copie provisoire de leurs clients) ; relire au code chaque ligne citée (valables à `b293a4a8c`),
  écarts au Change Log, ligne lue citée ; relire la forme exacte de `GET /vat-codes/proposal`, des `warnings`, de la
  table de vecteurs de `scinder_tva` (où 81-4b l'a posée : si c'est un fichier du dépôt, le test TypeScript **le lit**
  au lieu de la recopier — une seule source, DRY ; sinon il la recopie et cite le fichier source), du chargeur daté et
  du client des codes (nom et paramètre `includeInactive`) ; les rôles `VatPayable` / `VatRecoverable` du plan livré
  (`assets/charts/*.json`) ; `sitesTotal`, `sitesGabarit`, `sitesNonResolus`, `relais`, `CANDIDATES_ATTENDUES` et la
  partition de `i18n-libelle-en-dur.test.ts` relus ; `vat-code-visibility.ts` (posé ou non par 81-5b) et `codeLabel`
  de 81-1b relus ; appelants de `updateJournalEntry` regreppés (AC-7) ; lignes
  `` | `<statut>` | `VAT_…` | `` du tableau de la § 10 de `docs/api-external.md`, tous statuts (AC-8) ; **points de la
  validation P8 à recontrôler** (dernière passe permise : liste au Change Log, entrée « Validation P8 »).
- [ ] **T1 — Logique pure** (AC-4, AC-5, AC-6 a, AC-8) : `vat-lines.test.ts`, `vat-refusals.test.ts` (rouges), puis
  `vat-lines.ts`, `vat-refusals.ts`.
- [ ] **T2 — Types et clients** (AC-3, AC-6 b, AC-7) : types des écritures ; `proposeVatCode` (test du client).
- [ ] **T3 — Formulaire** (AC-1 à AC-9) : `JournalEntryForm.vat.test.ts` (rouge), puis formulaire, `form-helpers.ts`,
  `fx-lines.ts` (`vatToPayload`), pages qui chargent `vatCodes` (et leurs tests de pages, AC-1). **Le formulaire
  compte 1549 lignes** : l'orchestration neuve (statut, taux, propositions, séquences, `inflight` ; le calcul du bouton est une
  fonction pure de `vat-lines.ts`) se
  range dans un module à runes `vat-entry.svelte.ts` (patron de `vat-rates-at-date.svelte.ts`, une instance par
  formulaire), non dans le composant, qui ne garde que le câblage.
- [ ] **T4 — Fiche** (AC-10) : test de page (rouge), puis la fiche.
- [ ] **T5 — Textes et manuel** (AC-11, AC-12) : clés ×4, `sitesTotal` recompté, manuel FR.
- [ ] **T6 — E2E et captures** (AC-13).
- [ ] **T7 — Gates** (consignes communes, au dernier commit de code) : `cargo fmt`, `clippy` ; nextest **complète** ;
  gate frontend (`front.sh`) ; E2E partiel des specs touchées et neuves (AC-13) ; ne déclarer que ce qui a tourné,
  avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`b293a4a8c`)

- **Formulaire** `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` (1549 lignes) : props `:89-152`
  (`accounts`, `projects`, `initialEntry`, `recoverableAccountId`, `multiCurrency`…) ; état des lignes `:178-185`
  (`LineDraft[]`, deux lignes vides) ; colonne analytique conditionnelle `:193-196` ; rebond des cours sur la date
  `:294-318` ; `selectAccount` `:321-338` (applique `applyAccountChange` de `fx-lines.ts`) ; refus par ligne
  `lineRefusals` `:449`, `formRefusal` `:455` ; assistant : `applyAssistant` `:578-596`, confirmation de remplacement
  `:598-622`, montage de `VatPurchaseAssistant` en création seulement `:993-1003` ; équilibre `computeBalance` `:625` ;
  envoi `handleSubmit` `:688-750` — deux constructions de ligne : `lineToPayload` (multi-devises ou ligne en devise) et
  littéral CHF `:716-725` ; `transmit` `:773-905`, refus de devise traduits vers la ligne par
  `formIndexOfServerLine` `:843-858` ; tableau `:1005-1300`.
- **États de saisie** `entry-submit-state.ts` (J1…J7, doublon, résultat inconnu) : `vat` voyage dans le corps gardé
  sans traitement propre.
- **Brouillon** `form-helpers.ts` : `LineDraft` `:14-34`, `lineResponseToDraft` `:55-68`,
  `fromJournalEntryResponse` `:73`.
- **Types** `journal-entries.types.ts` : `JournalEntryLineResponse` `:11`, `JournalEntryResponse` `:62`,
  `CreateJournalEntryLineRequest` `:158`, `CreateJournalEntryRequest` `:190`, `UpdateJournalEntryRequest` `:213`.
- **Assistant d'achat** `vat-purchase.ts` : `lineVatAmount` `:40` (arrondi demi supérieur, parité avec
  `line_vat_amount` ; à réemployer, DRY), `buildPurchaseVatLines` `:77`, `isDraftLineNonEmpty` `:253` ;
  `VatPurchaseAssistant.svelte` lit les taux par `getVatRates` `:9`, `:72-79` (81-2b le passe au chargeur daté) ;
  compte d'impôt préalable = réglage de facturation (`journal-entries/+page.svelte:65`, `:205`), non le rôle.
- **Pages** : `routes/(app)/journal-entries/+page.svelte` (monte le formulaire `:421`) ; fiche `[id]/+page.svelte`
  (formulaire en modification `:610`, tableau des lignes `:728-780`, libellé analytique `:292-299`).
- **Réglage TVA** (81-3) : `getVatStatus(date)` `vat-settings.api.ts:34`, `VatStatusResponse` `vat-settings.types.ts:58-64`
  (`subject`, `reason`, `setting`).
- **Codes** (81-1a) : `GET /api/v1/vat-codes` (`crates/kesh-api/src/lib.rs:1356`), `VatCodeResponse`
  `routes/vat_codes.rs:85-102` (`code`, `label`, `kind`, `rateCategory`, `methods`, `deductiblePct` en chaîne,
  `active`) ; pas encore de client frontal (81-1b).
- **Manuel** : chapitres `docs/manual/fr/chapitres/utilisateur/` (77-0) ; `ecritures-comptables.tex:4-47` ; l'assistant en devise :
  `comptabilite-multi-devises.tex:241`.

### Pièges

- **Le `PUT` retire les codes qu'il n'envoie pas** (C-4a-p3-2) : toute ligne relue doit repartir avec son `vat` ;
  aucune ligne ne se recalcule d'office. C'est le test rouge de T3.
- **Pas de doublon de ligne de TVA** *(validation P1, H-1)* : « un groupe sans ligne `tax` » ne suffit pas — une
  écriture relue, ou saisie à la main, peut porter sa TVA **sans code** sur le compte de TVA, et le groupe de ses bases
  n'a alors aucune ligne `tax` au sens du rôle. La ligne de TVA ne s'ajoute que **sur le bouton** (C-0-5), jamais au
  chargement ni à l'arrivée d'une réponse, et le bouton n'est pas offert quand l'écriture porte déjà une ligne **sans
  code** sur le compte de TVA voulu (AC-4 ; une ligne codée y est la ligne `tax` de son propre groupe, C-5-19) ; les
  lignes de l'assistant sont codées ensemble ou pas du tout (AC-9).
- **L'équilibre** : la ligne ajoutée déséquilibre l'écriture tant que la contrepartie n'est pas ajustée ; c'est voulu
  (saisie HT, conception), l'écran l'affiche par le bandeau d'équilibre existant. La saisie TTC est TVA-2.1.
- **Lignes en devise** : la ligne `tax` est en CHF ; une base en devise donne une ligne de TVA sur le CHF dérivé ;
  multi-devises : rien de neuf côté cours (la TVA n'a pas de devise propre). Tester une base en devise.
- **Arrondi** : `lineVatAmount` arrondit demi supérieur sur des montants positifs (≡ demi loin de zéro) ; ne pas
  écrire de second arrondi ; la garde `arrondi_centime_garde.rs` (Rust) ne concerne que `kesh-report` si l'on y
  formatait un montant (ici, une chaîne de code seulement).
- **Société sans TVA** : sans code actif, le formulaire ne fait aucun appel et n'a aucune colonne (AC-1) — c'est ce
  qui garde verts les tests existants du formulaire ; les pages, elles, chargent la liste des codes (`[]`) et leurs
  mocks de tests le disent. **Avec le jeu suisse installé** (toute société neuve), un code est actif sans que la société
  soit assujettie : seul le statut (AC-2) décide de la colonne, et une société `not_registered` ne la voit pas. La
  règle est **un** prédicat, `showVatCodeField` (AC-1, C-5-27), que l'écran des comptes de 81-5b emploie aussi : ne
  pas l'écrire une seconde fois dans le composant.
- **Les lignes n'ont pas d'identité, et le formulaire les adresse par leur rang** *(validation P3, M-1)* :
  `lines` est un tableau (`:178-185`), `removeLine` (`:678`) décale `lineRefusals` et `rateNotAfc` par
  `shiftAfterRemoval` (`:668`), `applyAssistant` (`:578`) remplace tout le tableau. La ligne de TVA insérée au milieu
  (AC-4) et toute réponse tardive (AC-3) ne se tiennent pas sur un rang : voir l'identité de ligne de l'AC-7.
- **Une réponse tardive n'écrit pas la saisie** : proposition, statut et taux arrivent après un clic de l'utilisateur,
  parfois après l'envoi ; `canWriteEntry` et `inflight` en décident (AC-2), comme pour les cours. **Une réponse tardive
  n'ajoute jamais de ligne** (validation P6, C-0-5) : le code proposé pose un code, rien de plus ; la ligne de TVA
  attend le clic, et la colonne qui apparaît ne fait proposer aucun compte déjà posé (AC-3, aucun rattrapage).


### Notes de version (à reprendre au CHANGELOG à la release)

- **Ajouté** — Saisie d'une écriture : colonne « Code TVA » (sociétés ayant des codes TVA), code proposé par le compte,
  ligne de TVA ajoutée d'un clic et liée à sa base, scission de la TVA partiellement déductible, écart signalé à l'écran et après
  l'enregistrement ; en TDFN et taux forfaitaire, la base TVA comprise sans ligne de TVA. Code TVA affiché sur la fiche
  de l'écriture.
- **Inchangé** — Société sans code TVA actif, ou non inscrite à la TVA à la date de l'écriture : formulaire identique.
  Assistant TVA achat : même calcul ; ses lignes sont
  codées quand un code d'achat est proposé et que le compte d'impôt préalable désigné porte le rôle de TVA.

### Questions produit (registre, par union)

Q-5-1 à Q-5-8 au registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` ; choix C-5-1 à C-5-24,
C-5-27 (validation P4 : prédicat d'affichage partagé avec 81-5b, groupe d'une ligne dont le code change ; sa part (c),
génération par groupe éligible, est remplacée par C-0-5), C-5-29 (validation P5 : numéro de groupe libre sur toutes
les lignes ; ses parts (a) et (b), marque d'éligibilité et rattrapage, sont remplacées par C-0-5), **C-0-5**
(validation P6, décision de l'orchestrateur : ligne de TVA sur bouton, aucun rattrapage ; remplace C-5-4, C-5-15,
C-5-19 c, la part « marques » de C-5-23, C-5-27 c, C-5-29 a et b ; tranche Q-5-1), C-5-30 (validation P8 : groupe
recalculé à la seule pose d'un code ; *Aucun* offert sur un compte de rôle différé qui porte un code).
Validation P3 : colonne conditionnée au statut TVA (Q-5-8, C-5-22), identité de ligne (C-5-23 ; ses marques sont
retirées par C-0-5), prédicat de rôle élargi à `string | null` (C-5-24).
Concernent cette fiche : ligne de TVA sur bouton (Q-5-1, **tranchée** en P6 par C-0-5) ; ligne de TVA au compte par
rôle (Q-5-2) ; part non déductible
au compte de la première base (Q-5-3) ; lignes de l'assistant codées seulement si le compte désigné porte le rôle
(Q-5-5) ; découpe, tranchée **en faveur du découpage** (Q-5-6 puis Q-5-7, C-5-14, C-5-21). Choix C-5-1 à C-5-6 (colonne),
C-5-9 à C-5-12, C-5-16, C-5-18 (assistant), C-5-19 a et b, C-5-20, C-0-5. Q-5-4 (exports sans code), C-5-7, C-5-8, C-5-17 et
la part « comptes » de C-5-16 et de C-5-18 sont à 81-5b.

### Références

- Conception (hors dépôt) § 1.2, § 1.3, § 1.4, § 3.1, § 12 ligne 1.5.
- Fiche mère `81-5-ligne-codee-saisie.md` (statut `split`) : historique de validation, choix C-5-1 à C-5-20, Q-5-1 à Q-5-6.
- Fiches `81-4a-ligne-codee-schema.md`, `81-4b-ligne-codee-controles.md`, `81-1b-codes-tva-ecran.md`,
  `81-2b-taux-a-la-date-ecrans.md`, `81-3-reglages-tva-par-annee.md`.
- `CLAUDE.md` § *Recette visuelle*, § *Test Locally First*, § *Travailler à plusieurs développeurs* (fichiers communs :
  catalogues par bloc, `sitesTotal` recompté, pas de PDF).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

*(Historique de validation de la fiche mère `81-5-ligne-codee-saisie.md`, reporté tel quel : les renvois « AC-n » y désignent la numérotation de la mère.)*

- 2026-12-05 — fiche écrite (bmad-create-story) : 15 AC, choix C-5-1 à C-5-13, questions Q-5-1 à Q-5-6 ; trois modules ;
  signal de taille, découpe 5a / 5b proposée et non appliquée ; validation à lancer.
- 2026-12-05 — **Validation P1** (revue adversariale de fiche, contexte frais ; rapport hors dépôt) : **0 CRITICAL,
  1 HIGH, 11 MEDIUM, 8 LOW** avant remédiation. HIGH — **H-1** : la génération « groupe sans ligne `tax` » doublait la
  TVA sans bruit sur une écriture relue, ou saisie à la main, qui porte sa TVA non codée sur le compte de TVA (AC-4,
  C-5-15). MEDIUM remédiés — M-1 préfixe `journal-entry-vat-*` non conforme à `lint-i18n-ownership` (dossier pluriel :
  `journal-entries-vat-*`, AC-13, C-5-16) ; M-2 gardes de `i18n-keys.test.ts` (table littérale des avertissements,
  provenance par appels littéraux, compteurs `sitesGabarit`/`sitesNonResolus`, AC-6, AC-13) ; M-3 jointure des rapports
  sans prédicat de société, et sites exacts (`COLONNES_DES_LIGNES`, `LIGNES_DU_COMPTE`, `RawLine`, `RawJoinedRow`,
  AC-12, C-5-17) ; M-4 clé `defaultVatCodeId` envoyée pour une société sans code (AC-11) ; M-5 assistant TVA achat
  sans scission, à `deductiblePct` < 100 (AC-9, C-5-18) ; M-6 propositions, statut et taux hors `inflight` et chargement
  au montage absent (AC-2) ; M-7 société non assujettie sans avis ni distinction de `reason` (AC-2) ; M-8 cycle de vie
  de la ligne générée incomplet — insertion, retrait, méthode changée, montant nul, base ambiguë, compte archivé,
  ligne `tax` manuelle (AC-4) ; M-9 « aucun appel neuf » contredit par le chargement des codes des pages, `includeInactive`,
  double point de chargement de la fiche `[id]`, tests de pages (AC-1) ; M-10 règle d'écart paraphrasée à côté de
  81-4b AC-5 (somme des lignes `tax`, `baseAmount` seule, AC-6) ; M-11 garde de l'AC-8 sous-définie (tableau de
  `docs/api-external.md` : inventaire du complément, AC-8). LOW remédiés — L-1 deux tests de `accounts.test.ts` et
  commentaire « 10 rôles » (AC-11) ; L-2 deux voies de `selectAccount` (AC-3) ; L-3 `tableColCount` 4 à 6 et colonne du
  grand livre par la mécanique « Justificatifs » (AC-1, AC-12) ; L-4 PNG du manuel et captures hors dépôt (AC-14) ;
  L-5 vecteurs lus plutôt que recopiés, module `vat-entry.svelte.ts` (T0, T3) ; L-6 rôle de réponse à quatre valeurs
  (AC-7) ; L-7 « Ligne n » au rang du formulaire (AC-6). L-8 **non remédié** (hors périmètre de la passe) : la ligne
  `81-5-ligne-codee-saisie` de `sprint-status.yaml` dit encore « découpe 5a/5b proposée, validation à lancer ». Taille :
  **non découpée** (C-5-14, déclencheur écrit). Valeurs grepées après chaque patch : `journal-entry-vat`, `5a`/`5b`,
  `aucun appel neuf`, `10 rôles`, `recopiée`. Statut inchangé (`drafted`) ; une passe P2 (autre modèle, contexte frais)
  est due.
- 2026-12-05 — **Validation P2** (passe P2, modèle B, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH,
  5 MEDIUM, 12 LOW** avant remédiation, tous remédiés sauf L-9. MEDIUM — **M-1** (recyclage de la M-2 de P1) : la fiche
  disait « aucune clé fabriquée par gabarit » en citant pour patron `vat-settings-labels.ts`, qui en est un (`:78`) et
  que trois tables de `i18n-keys.test.ts` déclarent, et nommait `clesDepuisTsMin` comme garde de cardinalité : un
  gabarit unique `journal-entries-vat-warning-`, déclaré à `SITES_GABARIT_ATTENDUS`, `MOTIFS_DYNAMIQUES`,
  `CARDINALITES`, `sitesGabarit` 14 → 15 (AC-6, AC-13, C-5-20) ; **M-2** (recyclage de la M-11) : la garde de l'AC-8 ne
  relevait que les lignes `` | `409` | `` du tableau, alors que les onze codes de ligne sont des `400` — tous statuts,
  tableau de la § 10 seul, liste `AUTRES_CODES_VAT` explicitée (AC-8, T0) ; **M-3** (recyclage de la H-1) : « une ligne
  sur le compte de TVA, codée ou non » bloquait la génération du second code d'une écriture dont la première ligne de
  TVA était relue, de l'assistant ou retouchée — seule une ligne **sans code** bloque (AC-4, Pièges, C-5-19 a) ;
  **M-4** (en partie recyclage de la M-8) : la paire de la scission sans cycle de vie (retouche, suppression, insertion
  de l'une des deux lignes) (AC-5, C-5-19 c) ; **M-5** (défaut d'origine) : un code proposé restait sur la ligne quand le
  compte changeait pour un compte sans défaut, un compte de TVA ou une proposition en échec — faux rattachement muet
  (AC-3, C-5-19 b). LOW remédiés — L-1 ordre des rôles différés (fin de `ACCOUNT_ROLES`, ordre de `AccountRole::ALL`,
  sans quoi le miroir ment) ; L-2 `FAMILLES_RESOLUES['account-role-']` en dur ; L-3 inscription au montage de l'E2E ;
  L-4 deux colonnes facultatives au grand livre, `colspan="3"` en dur du journal (`JournalReportView.svelte:112`) ;
  L-5 `\subsection` du manuel ; L-6 libellé d'un code par une seule fonction de la feature `vat-codes` ; L-7 rebond du
  statut vidé à l'envoi ; L-8 avertissement « aucune ligne de TVA » du serveur = `VAT_AMOUNT_DEVIATION`, `found`
  `0.00` (AC-9) ; L-10 mocks de `accounts-page.test.ts` ; L-11 recalcul sur un CHF changé sans geste ; L-12 outil MCP du
  grand livre inchangé. L-9 **non remédié** (écriture hors du périmètre permis de la passe) : la ligne de
  `sprint-status.yaml` (L-8 de P1). **Déclencheur de découpe (C-5-14)** : la sévérité **baisse** (P1 : HIGH ; P2 :
  MEDIUM), le signal « égale ou supérieure » n'est donc pas levé, et la story n'est pas découpée ; mais **quatre des cinq
  MEDIUM viennent des remédiations de P1** (M-1, M-2, M-3, en partie M-4), toutes dans la part 5a (AC-3 à AC-8, AC-13)
  — recyclage déclaré au Project Lead : si P3 rend un MEDIUM né des remédiations de P2, le déclencheur est atteint
  (sévérité égale, recyclage) et la découpe 5a / 5b se fait. Valeurs grepées après chaque patch : `codée ou non`,
  `409`, `gabarit`, `fabriqu`, `clesDepuisTsMin`, `après \`VatPayable\``, `i18nMsg(label`, `aucune ligne de TVA »`,
  `:113`/`:694` (citations corrigées en `:112`/`:695`). Statut inchangé (`drafted`) ; une passe P3 (autre modèle,
  contexte frais) est due.
- 2026-12-05 — **Découpage** (décision de l'orchestrateur, C-5-21, déclencheur écrit C-5-14) : la mère passe `split` ; cette fille reprend AC-1 à AC-10 de la mère (formulaire et fiche) et la part du formulaire de ses AC-13 à AC-15 ; 81-5b reprend AC-11 et AC-12. Choix C-5-21 et question Q-5-7 au registre. Statut `drafted` ; la boucle de validation de la fille reprend à sa passe P1 (autre modèle, contexte frais).
- 2026-12-05 — **Validation P3** (passe P3, contexte frais ; la numérotation des passes continue celle de la mère —
  P1 et P2 ci-dessus —, malgré la phrase « reprend à sa passe P1 » de l'entrée précédente ; rapport hors dépôt) :
  **0 CRITICAL, 1 HIGH, 2 MEDIUM, 6 LOW** avant remédiation, tous remédiés. HIGH — **H-1** (défaut d'origine, non vu en P1 ni en P2) : la colonne et
  l'avis de l'AC-2 se décidaient sur « un code actif », or le jeu suisse est installé actif à toute société neuve
  (81-1a AC-9) : une société non assujettie aurait vu le formulaire changer (colonne, avis, appels de proposition),
  contre le principe de la fiche — colonne conditionnée au statut TVA de la date, statut lu dès qu'un code est actif
  (AC-1, AC-2, AC-13, Pièges, C-5-22, Q-5-8). MEDIUM — **M-1** (en partie né de la remédiation P1 M-8, l'insertion de
  la ligne de TVA au milieu du tableau) : le formulaire adresse ses lignes par leur rang (`removeLine` décale
  `lineRefusals` et `rateNotAfc`, `applyAssistant` remplace le tableau), si bien que l'insertion de la ligne générée et
  les réponses tardives des propositions visaient la mauvaise ligne : identité de ligne `uid`, `shiftAfterInsertion`
  (AC-3, AC-4, AC-7, C-5-23) ; **M-2** (né de la remédiation P2 M-4, la paire de la scission) : la part non déductible
  est une ligne sans code, donc sans `vat`, et l'AC-7 logeait les marques « générée » et « retouchée » dans `vat` :
  `vatMark` à part (AC-5, AC-7) ; **M-3** (découpage, non remédiation) : 81-5a testait des rôles `VatPayableDeferred`
  que le type `AccountRole` du frontend ne connaît qu'à 81-5b : prédicat `isVatAccountRole(string | null)` (AC-4,
  C-5-24). LOW — L-1 filtre « actif et imputable » = celui de la liste déroulante ; L-2 commentaires « Les 12 sites de
  gabarit » déjà périmé (14 lignes), à porter à 15 ; L-3 numérotation des passes (cette entrée) ; L-4 code choisi ou
  relu qui reste sur un compte changé : limite écrite ; L-5 proposition non partie sur une date illisible, reprise au
  retour d'une date valide ; L-6 retouche constatée aux gestionnaires de saisie, non par comparaison après écriture
  programmatique. **Recyclage** : deux MEDIUM sur trois viennent des remédiations de P1 et de P2 (M-1 en partie, M-2),
  et la sévérité remonte (P2 : MEDIUM, P3 : HIGH) — signal du déclencheur de découpe **déclaré au Project Lead** ; 81-5a
  est déjà une fille, et l'HIGH est un défaut d'origine. Valeurs grepées après chaque patch : `un code actif`, `Quand la
  colonne est affichée`, `par leur marque`, `séquence par ligne`, `C-5-1 à C-5-21`, `Q-5-1 à Q-5-7`, `Les 12`.
  Statut inchangé (`drafted`) ; une passe P4 (autre modèle, contexte frais) est due.
- 2026-12-05 — **Validation P4** (passe P4, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 3 MEDIUM,
  13 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1** (né des remédiations P1 H-1, la règle du geste, et P3
  H-1, la colonne conditionnée au statut) : les arrivées asynchrones restaient sans règle — un code posé par la
  proposition après le choix du compte (parcours nominal de l'E2E), des taux ou un statut arrivés après la saisie d'une
  base ne faisaient rien générer, et un compte posé colonne masquée (premier statut en vol, date d'une période non
  inscrite) n'était jamais proposé : groupe « éligible » par geste, génération évaluée à chaque changement de ses
  entrées, rattrapage des propositions à l'apparition de la colonne (AC-3, AC-4, Pièges, C-5-27 c) ; **M-2** (défaut
  d'origine, C-5-3) : « une ligne relue garde son groupe » laissait une base dont le code change dans le groupe de
  l'ancien code — `VAT_GROUP_MIXED_CODES` sans remède à l'écran : regroupement au changement de code, `groupFor`
  (AC-4, C-5-27 b) ; **M-3** (alignement demandé par l'orchestrateur avec C-5-25 de 81-5b) : deux règles d'affichage
  écrites chacune dans son écran, la valeur « statut en vol » dite d'un seul côté : prédicat unique
  `showVatCodeField` dans la feature `vat-codes`, partagé avec 81-5b, qui **doit s'aligner** (AC-1, AC-13, T0, Pièges,
  C-5-27 a). LOW — L-1 sortie « même compte » à `:324` (et non `:323`) ; L-2 garde comptée `i18n-libelle-en-dur.test.ts`
  nommée à l'AC-11 ; L-3 titre du test `:1912` de `i18n-keys.test.ts` (12 et 14) ; L-4 `codeLabel` de 81-1b nommé ;
  L-5 « elle apparaît, elle ne disparaît pas » précisé (premier statut, nouvelle date) ; L-6 `shiftAfterInsertion`
  « qu'elle réemploie » et « les marques s'adressent par `uid` » reformulés ; L-7 `deductiblePct` comparé en décimal,
  `isPartlyDeductible` ; L-8 retrait d'une ligne générée sans descendre sous deux lignes ; L-9 lignes de la conversion
  sans `vat` au type ; L-10 compte de la part non déductible qui suit la première base ; L-11 inventaire clos des `PUT`
  (un seul appelant de `updateJournalEntry`) ; L-12 liste des codes non filtrée par la méthode, limite écrite ; L-13 type
  du rôle de la requête aux quatre valeurs. **Recyclage** : un MEDIUM sur trois (M-1) vient des remédiations de P1 et de
  P3 ; la sévérité baisse (P3 : HIGH, P4 : MEDIUM) ; M-2 est d'origine, M-3 un alignement entre fiches sœurs. Valeurs
  grepées après chaque patch : `:323`, `qu'elle réemploie`, `les marques, la paire`, `role: 'base' | 'tax'`,
  `garde son groupe`, `elle ne disparaît pas`, `12 préfixes`, `C-5-1 à C-5-24`. Statut inchangé (`drafted`) ; une passe
  P5 (autre modèle, contexte frais) est due, et **81-5b doit nommer `showVatCodeField`** à son AC-1.
- 2026-12-05 — **Validation P5** (passe P5, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 3 MEDIUM,
  3 LOW** avant remédiation, tous remédiés. Les trois MEDIUM naissent des remédiations de P4 (M-1 et M-2), refaites à
  la main sur les trois parcours asynchrones. MEDIUM — **M-1** (né de la remédiation P4 M-1) : « un geste marque son
  groupe éligible » ne pouvait rien marquer dans le parcours nominal, la ligne n'ayant pas de code, donc pas de groupe,
  au moment du choix du compte : marque portée par la ligne (`uid`), groupe « gardé » défini par la provenance relue,
  le changement de date ne rend rien éligible (AC-4, C-5-29 a) ; **M-2** (né de la remédiation P4 M-1, rattrapage) :
  lu à la lettre, « compte posé sans que la demande parte » visait chaque ligne sans code d'une écriture ouverte en
  modification (comptes posés au montage, statut arrivé ensuite), qui aurait été codée puis enregistrée au `PUT` :
  rattrapage borné aux comptes choisis dans la session, registre des demandes différées (AC-3, Pièges, C-5-29 b) ;
  **M-3** (né de la remédiation P4 M-2, `groupFor`) : « plus petit numéro libre » compté sur les bases rendait à la
  base passée du code A au code B le numéro de la ligne de TVA gardée du code A, soit `VAT_GROUP_MIXED_CODES` : libre =
  porté par aucune ligne (AC-4, C-5-29 c). LOW — L-1 évaluation de génération idempotente (sans quoi un effet qui lit
  et écrit `lines` boucle) ; L-2 statut et taux datés, aucun recalcul sur ceux de l'ancienne date pendant la lecture
  d'une nouvelle (AC-4) ; L-3 issue d'une proposition en vol à l'envoi qui génère une ligne (écriture déséquilibrée,
  envoi interrompu en `J1`) (AC-2). Vérifiés sans écart : prédicat `showVatCodeField` et valeur `pending` (alignés avec
  81-5b), citations de lignes du formulaire, compteurs de `i18n-keys.test.ts` et de `i18n-libelle-en-dur.test.ts`.
  Valeurs grepées après chaque patch : `éligible`, `groupe relu`, `marque son`, `numéro libre`, `rattrap`, `C-5-27`.
  Statut inchangé (`drafted`) ; une passe P6 est due (clôture seulement sur une passe sans finding au-dessus de LOW).
- 2026-12-05 — **Validation P6** (passe P6, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 2 MEDIUM,
  2 LOW** avant remédiation, tous remédiés, et la **décision de l'orchestrateur C-0-5** appliquée (Q-5-1 tranchée) : la
  génération automatique de la ligne de TVA est remplacée par un bouton « Ajouter la ligne de TVA » par groupe, qui
  calcule la ligne une fois (et la part non déductible), l'insère, et ne la recalcule ni ne la retire jamais d'office ;
  supprimés : éligibilité par geste, marque « touchée », réévaluation des arrivées asynchrones, recalcul tant que non
  retouchée, retrait d'office, « TVA retirée », `vatMark`, cycle de vie de la paire, et le **rattrapage** des
  propositions (décidé : supprimé, la cellule de code reste vide et visible — limite écrite) ; gardés : proposition
  automatique au choix du compte, `groupFor` et le numéro libre (P5 M-3), `uid`, `showVatCodeField`,
  `isVatAccountRole` ; fonction pure neuve `taxLineOffer` (bouton offert, ou motif de son absence). MEDIUM — **M-1**
  (né des remédiations P1 H-1, P4 M-1 et P5 M-1) : la règle du geste se contredisait — le changement de date figurait
  parmi les gestes qui rendent un groupe éligible, puis « ne rend aucun groupe éligible » quelques lignes plus bas —,
  dernier signe du recyclage que C-0-5 clôt (AC-4) ; **M-2** (défaut d'origine de la P2, L-8, aggravé par le bouton) :
  l'AC-9 codait la charge seule quand le compte d'impôt préalable désigné n'a pas le rôle `VatRecoverable`, contre Q-5-5
  (« non codées »), et le groupe sans ligne `tax` aurait offert le bouton — seconde ligne d'impôt préalable, TVA doublée
  d'un clic : aucune des deux lignes n'est codée (AC-9). LOW — L-1 le filtre « actif et imputable » est celui de
  `AccountAutocomplete.svelte:229-237`, non du formulaire (AC-4) ; L-2 `deductiblePct` = 0 sans règle : bouton non offert
  (part déductible nulle), limite écrite (AC-5). Revus sans écart : citations du formulaire (`:193-196`, `:246`, `:249`,
  `:321`, `:578`, `:668`, `:678`, `:695`, `:781`), `lineVatAmount` `:40`, `formIndexOfServerLine` `:502`,
  `vat-settings-labels.ts:51-57`/`:77-78`, `sitesTotal` 4317, titre `:1912` (12 et 14), routes de l'E2E, rôles
  singletons. 81-5b ne cite la génération que dans l'historique reporté de la mère : inchangée. Valeurs grepées après
  chaque patch : `génér`, `vatMark`, `éligib`, `touchée`, `recalcul`, `rattrap`, `TVA retirée`, `différées`, `paire`,
  `retouch`, `Q-5-1`, `C-5-29`. Statut inchangé (`drafted`) ; une passe P7 est due (clôture sur une passe sans finding
  au-dessus de LOW ; deux passes restent au plus).

- 2026-12-05 — **Validation P7** (passe P7, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 2 MEDIUM,
  5 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1** (défaut d'origine, rendu visible par le bouton de la P6) :
  l'avis « TVA attendue X, aucune ligne de TVA » de l'AC-6 n'avait pas la condition « attendu non nul » du serveur (81-4b
  AC-5) : un code d'achat à `deductiblePct` = 0 (AC-5 : bouton non offert, TVA dans la charge) ou une catégorie à taux nul
  affichait un avis faux en permanence (AC-6) ; **M-2** (défaut d'origine) : la garde de l'AC-8 posait que 81-4a et 81-4b
  portent les onze codes au tableau de la § 10, or 81-4b ajoute dix codes et 81-4a n'écrit
  `VAT_ROLE_DEFERRED_NOT_SUPPORTED` et `VAT_DEFAULT_ON_VAT_ACCOUNT` qu'aux sections de l'écriture et des comptes : la garde
  à égalité exacte aurait rougi à la fusion — T0 relit, et la story ajoute au tableau les lignes manquantes (AC-8). LOW —
  L-1 rôle et groupe d'une ligne relue : dérivés à la pose du code ou au changement de compte, jamais au renvoi (AC-7) ;
  L-2 `taxLineOffer` rend le plan d'insertion, le clic ne recalcule pas (AC-4, DRY) ; L-3 déclencheur de la phrase
  TDFN « TVA comprise » (AC-4) ; L-4 codage tardif de l'assistant soumis aux règles de réponse périmée de l'AC-3, deux
  lignes ou aucune (AC-9) ; L-5 `baseAmount` relu affiché et renvoyé même si le groupe a des bases (AC-4). Relus sans
  écart : aucune mention résiduelle des mécanismes supprimés par C-0-5 hors des renvois historiques datés (AC-3 « aucun
  rattrapage », AC-4, AC-5, AC-7, Pièges, tests, E2E, captures, notes de version) ; citations de lignes du formulaire
  (`:193-196`, `:246`, `:249`, `:306-318`, `:321`, `:567`, `:578`, `:668`, `:678`, `:695`, `:781`, `:716-725`), des
  pages (`:141`, `:205`, `:261`, `:416`, `:421`, `:610`), de `fx-lines.ts` (`:189`, `:502`), de `vat-settings-labels.ts`
  (`:67`, `:78`), de `i18n-keys.test.ts` (`:1458`, `:1470`, 14 sites, 12 préfixes, titre `:1912`) et de
  `i18n-libelle-en-dur.test.ts` (195, 174) ; kinds de code, `includeInactive`, rôles des routes de codes (tous rôles).
  Valeurs grepées après chaque patch : `aucune ligne de TVA`, `attendu`, `onze codes`, `tableau`, `recalcul`, `TDFN`,
  `ensemble ou pas du tout`, `baseAmount`. Statut inchangé (`drafted`) ; une passe P8, la dernière permise, est due.

- 2026-12-05 — **Validation P8** (passe P8, dernière permise, contexte frais ; rapport hors dépôt) : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 5 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1** (né de la remédiation P7, L-1) : l'AC-7
  faisait suivre `groupFor` au groupe « à la pose du code et à chaque changement de compte », contre la règle de l'AC-4
  (« une ligne relue garde son groupe tant que son code ne change pas ») : une correction de compte sur une base du
  second groupe relu d'un même code l'aurait passée au premier, la ligne de TVA du second restant sans base
  (`VAT_TAX_LINE_WITHOUT_BASE`, ou écart) — le groupe ne suit `groupFor` qu'à la pose d'un code, le changement de compte
  ne re-dérive que le rôle, `groupFor` rend le groupe actuel d'une ligne dont le code ne change pas (AC-4, AC-7,
  C-5-30 a). LOW — L-1 la remédiation P7 M-2 posait à tort que 81-4a ne porte pas ses deux codes au tableau de la § 10 :
  sa fiche le dit (AC-8 de 81-4a, « (§ 10) : les deux codes de cette story ») et sa branche le fait
  (`docs/api-external.md:1851-1852` à `23a8ebebb`) ; prémisse corrigée, repli conditionnel gardé (AC-8) ; L-2 la puce
  « au clic » de l'AC-4 disait encore « le formulaire calcule », résidu de la P7 L-2 : le clic insère le plan de
  `taxLineOffer` ; L-3 ligne codée passée à un compte de rôle différé : cellule désactivée, code gardé, refus sans
  remède — la cellule offre *Aucun* (AC-4, C-5-30 b) ; L-4 codage tardif de l'assistant : « le compte » précisé (charge
  **et** impôt préalable), une ligne codée par l'utilisateur (l'une ou l'autre) arrête le codage (AC-9) ; L-5 client
  `listVatCodes()` de 81-1b nommé (AC-1). Relus sans écart : citations du formulaire (`:193-196`, `:246`, `:249`,
  `:306-307`, `:321-325`, `:668`, `:678-680`, `:695`, `:716-718`, `:781`, `:843-845`, `:1134-1138`), `vat-purchase.ts:40`,
  `form-helpers.ts:14`, `:55`, `:73`, `journal-entries.types.ts:11`, `:62`, `:158`, `:175`, `:190`, `:213`,
  `AccountAutocomplete.svelte:229-237`, `chart_of_accounts/mod.rs:121-135`, `vat-settings.api.ts:34`,
  `vat-settings.types.ts:58-64`, `i18n-keys.test.ts:1458` (4317) et `:1912` (12 et 14), `i18n-libelle-en-dur.test.ts`
  (195, 174), appelant unique de `updateJournalEntry` (`:781`), `codeLabel` (`vat-codes-labels.ts:85`, branche de 81-1b),
  règle d'écart, attendu non nul, rangs 3 à 10 et scission de 81-4b (AC-4, AC-5 de sa fiche), § 10 de
  `docs/api-external.md` (huit lignes `VAT_*` ici, plus deux sur la branche de 81-4a). Valeurs grepées après chaque
  patch : `aux mêmes moments`, `pas tous`, `sans dire qu'elle`, `le formulaire calcule`, `compte ou la date`,
  `désactivée`, `groupFor`, `changement de compte`. **À recontrôler au T0** (dernière passe : ces remédiations ne sont
  relues par aucune passe) : (1) AC-7, « le groupe suit `groupFor` à la seule pose d'un code », et AC-4, « appelée à la
  seule pose d'un code … rend le groupe actuel » — prémisse : aucun autre geste que la pose d'un code ne doit changer le
  groupe ; vérifier que le rôle re-dérivé au changement de compte (base ↔ `tax`) ne laisse pas une ligne `tax` hors du
  groupe de son code, et que le test « compte changé sur une base du second groupe relu : groupe gardé » est écrit ;
  (2) AC-4, cellule d'un compte de rôle différé qui n'offre que *Aucun* quand la ligne porte un code — prémisse : 81-4a
  admet des comptes de rôle différé au plan (rôles déclarés, `VAT_DEFAULT_ON_VAT_ACCOUNT` les cite) et 81-4b les refuse
  en base au rang 7 ; (3) AC-8, prémisse « 81-4a et 81-4b portent leurs codes au tableau de la § 10 » — relire les
  lignes du tableau après les fusions ; (4) AC-9, codage tardif de l'assistant arrêté si l'un des deux comptes ou la
  date a changé, ou si l'une des deux lignes a été codée par l'utilisateur ; (5) AC-1, `listVatCodes()`
  (`vat-codes.api.ts:26` sur la branche de 81-1b). Statut inchangé (`drafted`) : la boucle se clôt au plafond de huit
  passes sur un MEDIUM corrigé sans passe de plus, aux deux conditions du `CLAUDE.md` (recontrôle au T0 ci-dessus,
  déclaré au Change Log du développement, ligne lue citée).

## Correspondance avec la fiche mère

| Cette fiche | Fiche mère |
|---|---|
| AC-1 | AC-1 |
| AC-2 | AC-2 |
| AC-3 | AC-3 |
| AC-4 | AC-4 |
| AC-5 | AC-5 |
| AC-6 | AC-6 |
| AC-7 | AC-7 |
| AC-8 | AC-8 |
| AC-9 | AC-9 |
| AC-10 | AC-10 |
| AC-11 (textes) | AC-13, part du formulaire |
| AC-12 (manuel) | AC-14, chapitre des écritures |
| AC-13 (tests, E2E, captures) | AC-15, part du formulaire |
| — (à 81-5b) | AC-11, AC-12 ; parts des écrans des comptes et des rapports des AC-13 à AC-15 |

Les renvois « AC-n » du corps de cette fiche suivent la numérotation de **cette** fiche (validation P1 et P2 de la mère : ses rapports citent la numérotation de la mère).
