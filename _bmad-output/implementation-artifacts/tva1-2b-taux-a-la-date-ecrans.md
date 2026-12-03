# Story tva1-2b : Taux contrôlé à la date, côté écrans

Status: drafted

<!-- Fiche fille de tva1-2 (statut `split`), écrite le 2026-12-03 par découpage de la fiche mère
     `tva1-2-taux-a-la-date.md`, validée en quatre passes. Autonome : se lit sans la mère. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-tva-1-codes.md`). **Branche** : `story/tva1-2b-taux-a-la-date-ecrans`, partie de
`epic/tva-1-codes` **après la fusion de tva1-2a** (et de tva1-1a) dans la branche de l'epic : la fiche est écrite sur
`fb291efc2`, sans le code de tva1-1a ni de tva1-2a. **Issue** : #395, fermée par la PR de l'epic (`closes #395` dans le
corps de la PR, jamais dans un commit ; commits en `refs #395`). **Migration** : non.
**Dépend de** : tva1-2a (code `VAT_RATE_NOT_VALID_AT_DATE` et son `message`, contrôles serveur) et tva1-1a (`GET
/vat-rates?date=`, filtre par défaut sans taux échu). **Ne dépend pas** de tva1-1b ni de tva1-3 (fichiers communs :
catalogues i18n, manuel FR — un bloc propre par story, union à la fusion). ⚠️ **2a et 2b sont publiées ensemble**, avec
tva1-1a : tva1-1a exclut les taux échus de la liste sans date ; les formulaires de documents datés d'avant 2024
perdraient leur taux de la liste, et l'écran de facture refuserait même un brouillon qui le porte (« taux désactivé »,
`InvoiceForm.svelte:265-274`, `:710-720`). Aucune des deux ne se publie seule.

**Modules touchés (signal de splitting)** : seuls les crates Rust et paquets npm comptent (choix C-0-2 de
l'orchestrateur) — `frontend` (formulaires, store, tests Vitest et E2E) et `kesh-i18n` (clés d'écran, quatre locales) :
**deux**, sous la borne de cinq. Hors modules : `docs/manual/fr/user-manual.tex`.

**Découpage** : fille écrans de tva1-2 (formulaires facture, avoir, articles, facture fournisseur, assistant d'achat ;
store et cache des taux ; états de chargement ; suffixes et clés i18n de l'écran ; garde Vitest ; E2E ; manuel FR ;
captures). Le versant serveur est dans `tva1-2a-taux-a-la-date-serveur.md`. Correspondance des AC avec la mère :
AC-9 = AC-1 ; AC-10 = AC-2 ; AC-11 = AC-3 ; AC-12 = AC-4 ; AC-13 (partie écran) = AC-5 ; AC-15 = AC-6 ; AC-16 (partie
écran : Vitest, E2E, captures) = AC-7 ; AC-17 (partie frontend) = AC-8. Les AC-1 à AC-8 de la mère (serveur), la partie
serveur des AC-13, AC-14, AC-16, AC-17 et l'AC-18 sont dans tva1-2a. Les renvois « tva1-2a, AC-n » ci-dessous
désignent les critères de la fille serveur (AC-2 : refus et messages ; AC-6 : articles ; AC-8 : factures fournisseur
inchangées côté serveur).

**Ce que reprend cette fiche de tva1-1a** (recopié de la fiche `tva1-1a-codes-tva-serveur.md`, AC-12, et du registre,
C-1-17, Q-1-3) :

1. **C-1-17 — passage des formulaires à `?date=`** : tva1-1a exclut les taux échus de `GET /vat-rates` sans
   paramètre et ajoute `?date=AAAA-MM-JJ` (taux actifs valides à cette date, prédicat de `find_for_category_at_date`).
   Un document daté d'avant le 2024-01-01 ne trouve donc plus son taux dans la liste par défaut. **Les formulaires de
   facture, d'avoir, de facture fournisseur et l'assistant d'achat demandent les taux à la date du document** : c'est
   l'objet des AC-2 à AC-4. Les articles, sans date, gardent la liste par défaut.
2. **C-1-16** : le jeu suisse installe aussi `exempt` 0.00 du 2018-01-01 au 2024-01-01 ; une société **sans le jeu**
   verra ses documents de 2018-2023 refusés tant qu'elle ne l'installe pas — dit dans le message serveur (tva1-2a, AC-2)
   et au manuel (AC-6).

## Story

En tant que **comptable d'une société suisse**,
je veux que **les listes de taux de mes formulaires me proposent ceux de la date du document**, que **le taux d'une
ligne ne change jamais en silence** et que **les refus du serveur s'affichent clairement**,
afin que **le taux d'une pièce soit celui que la loi applique à sa date** (#395).

**Ce que cette story ne fait pas** : aucun contrôle serveur (tva1-2a) ; aucun contrôle de taux côté écran des factures
fournisseur ni de l'assistant d'achat (le serveur n'en a pas, TVA-5.5, #396 a) ; aucune migration.

## Contexte

Voir la fiche tva1-2a, § Contexte (conception § 1.1, § 9.2 ligne TVA-1, § 12 ligne 1.2 ; #395). Côté écrans :
`GET /vat-rates` sans date ne rend plus les taux échus (tva1-1a) ; les formulaires de documents datés chargent la liste
**à la date du document** par `?date=`, la mettent en cache par date, et gardent et marquent le taux d'une ligne qui
n'y figure pas (leçon de #882).

## Acceptance Criteria

### Écrans

**AC-1 — API cliente et cache des taux par date.** `frontend/src/lib/features/vat-rates/vat-rates.api.ts` :
`listVatRates(history = false, date?: string)` accepte une date (`?date=AAAA-MM-JJ`) en second argument (signature positionnelle conservée : `settings/vat-rates/+page.svelte:87` appelle `listVatRates(true)`, choix C-2-12) ; `getVatRates(date?: string)` ; `vat-rates.store.svelte.ts` met en cache
**par clé** (`'default'` ou la date), avec le même patron *inflight + génération* (une promesse en vol par clé ; un
`resetVatRatesCache()` neutralise toutes les clés). `getVatRates()` sans argument garde son sens (liste par défaut). Le
cache par date est **borné** (32 clés, la plus anciennement lue évincée) : une date change à chaque frappe valide, et la
liste d'une date est de quelques lignes mais l'état d'une session longue ne doit pas croître sans fin.
⚠️ **Invalidation après une mutation** (validation P2, M-4) : le store n'est vidé aujourd'hui qu'au logout
(`auth.svelte.ts:240`, `:270`) ; or le remède que dit le refus (installer le jeu suisse, saisir un taux daté) n'a d'effet
dans les formulaires que si leurs listes se rechargent. `resetVatRatesCache()` est donc appelé après **chaque
tentative** de création, modification ou désactivation de `settings/vat-rates/+page.svelte` (`createVatRate`,
`updateVatRate`, `deactivateVatRate`, bascule comprise), **quelle qu'en soit l'issue** (dans un `finally`) — validation
P4, M-1 : la bascule (`submitChange`, `:187-218`) enchaîne un `PUT` qui clôt l'ancien taux puis un `POST` ; si le
second échoue, ou si l'issue est inconnue (`isUnknownOutcome`, `:214`), l'état des taux **a changé** alors que l'action
a échoué, et un vidage réservé au succès laisserait dans les formulaires l'ancien taux, clos, jusqu'à la reconnexion ;
vider sur un échec ne coûte qu'un rechargement — et après l'installation du jeu suisse de l'écran des codes
(tva1-1b : l'appel s'ajoute à son action d'installation si tva1-1b est fusionnée au T0, sinon il est écrit au registre
pour l'union à la fusion, C-2-11). Vitest : une mutation réussie vide le cache, **une bascule dont le `POST` échoue
après le `PUT` le vide aussi**. Une mutation faite hors de cet écran (clé d'API, autre navigateur) n'invalide pas le
cache d'une session ouverte : le refus serveur reste l'arbitre (limite admise, dite ici).

**AC-2 — Formulaire de facture.** `frontend/src/lib/components/invoices/InvoiceForm.svelte` (`:71-95`, `:255-270`,
`:700-720`) charge les taux **à la date de la facture** et les recharge quand la date change et devient une date
valide (pas pendant la frappe d'une date incomplète) ; un chargement plus ancien qui revient après un plus récent est
ignoré (compteur de séquence, patron `reloadSeq` de `routes/(app)/bank-accounts/+page.svelte:311-325`). « Date valide » (validation P3, L-6) = `AAAA-MM-JJ` d'une date réelle dans la plage que le serveur accepte (années 1000 à 9999, `dates_recues::date_opt`) : une autre ne lance aucun chargement (le serveur la refuserait en `400`). Le test est **`estDateStockable`** (`frontend/src/lib/shared/utils/date-filtre.ts:19`, qui dit exactement cette règle), employé par les trois formulaires datés (AC-2, AC-3) — aucune copie locale (validation P4, L-4 : `JournalEntryForm.svelte:247`, `premier-exercice.ts:25` et `manual-statement.ts:102` en portent déjà trois variantes). **Pendant un rechargement**, la liste précédente reste affichée et jugée (ni liste vide, ni `<select>` désactivé) : le serveur reste l'arbitre à l'enregistrement. ⚠️ **Liste
vide à une date valide** (validation P2, M-7) : aujourd'hui `vatOptions` vide veut dire « en chargement ou en échec »
(`<select>` désactivé, `inactiveRates` vide, `validateClient` sans contrôle de taux, `:262-272`, `:710`) ; à une date où
la société n'a **aucun** taux valide (société sans le jeu suisse et facture de 2023 — le cas même que la story
documente —, ou date d'avant 2018), la ligne afficherait un `<select>` vide qui cache son taux. Le formulaire distingue
donc trois états (chargement, échec, liste chargée **éventuellement vide**) : une liste chargée vide garde et marque le
taux de chaque ligne chiffrée comme ci-dessous, et `validateClient` refuse par le message de ligne. Une ligne chiffrée dont le taux n'est pas dans la liste de la date
**garde son taux** (jamais changé en silence, leçon de #882, C-v0172b-27) : le `<select>` le propose suivi de « (non
valide au JJ.MM.AAAA) », qui remplace « (désactivé) », et `validateClient` refuse l'enregistrement par
« Ligne { $line } : le taux de TVA { $rate } % n'est pas en vigueur au { $date }. Choisissez un taux valide à cette
date. » La date du suffixe et du refus est celle de la **liste affichée** (celle qu'on a chargée), non celle du champ :
pendant un rechargement, la liste précédente est jugée à sa propre date (validation P4, L-5). Seules les lignes
`_vatPlaceholder` (créées avant le premier chargement) sont repointées, comme aujourd'hui, sur 8,10 s'il est dans la
liste, sinon sur son premier taux (`InvoiceForm.svelte:111-121`). ⚠️ Le drapeau se pose aujourd'hui sur
`vatOptions.length === 0` (`:150`, `:500`) : avec les trois états, il se pose sur « **aucune liste encore chargée** »
(chargement initial ou échec), **non** sur une liste chargée vide — sans quoi une ligne ajoutée à une date sans taux
serait repointée en silence au changement de date suivant (validation P4, L-3). Un refus serveur `VAT_RATE_NOT_VALID_AT_DATE` (création, modification, validation sur la
page de la facture `invoices/[id]/+page.svelte`) s'affiche par son `message` ; sur la page de la facture, le refus de la **validation** est ajouté à la liste des codes
qui ferment le dialogue (`invoices/[id]/+page.svelte:517-522`, à côté de `DESIGNATED_ACCOUNT_WRONG_TYPE` et
`NUMBER_FORMAT_UNRENDERABLE`) : rejouer la validation rend le même refus tant que le brouillon n'est pas corrigé, et la
page de modification est l'endroit où le corriger.

**AC-3 — Factures fournisseur et assistant d'achat (C-1-17).** ⚠️ **Qui charge, et quand** (validation P1, M-3) :
`SupplierInvoiceForm.svelte` possède la date (`fInvoiceDate`, `:274`) et ses deux pages parentes
(`supplier-invoices/new/+page.svelte:116`, `[id]/edit/+page.svelte:84`) possèdent la liste (`vatRates`, passée en prop,
`:129`) : une liste chargée par la page ne peut pas suivre une date que la page ne voit pas. Choix (registre C-2-9) : **la
page charge la liste de la date initiale, par `getVatRates(date)` du store et non plus par `listVatRates()` en direct** (validation P3, L-5 : la liste passe ainsi par le cache vidé après une mutation des taux, AC-1, et l'effet de montage du formulaire la trouve en cache ; C-2-12) (aujourd'hui, `todayLocal()`, pour une facture neuve, **pièce importée comprise** — validation P4, L-2 : une pièce
importée ne porte aucune date, `ImportedSupplierInvoice` n'en a pas, et le formulaire part de la date du jour, marquée
« à vérifier », `SupplierInvoiceForm.svelte:218-233` ; la date de la facture pour une modification — validation P4,
L-1 : `[id]/edit/+page.svelte:80-86` lit aujourd'hui la facture **et** les taux dans le même `Promise.all`, la date
n'est donc pas connue au moment du chargement des taux ; le taux se charge **après** la facture, par une promesse
enchaînée dans ce `Promise.all`, `getSupplierInvoice(id).then((inv) => getVatRates(inv.invoiceDate))`, les autres
lectures restant parallèles) **et la prop devient la liste initiale** ; **le formulaire
la tient ensuite dans un état local**, qu'il recharge par `getVatRates(date)` (store, AC-1) quand `fInvoiceDate` change et
devient une date valide (même règle qu'à l'AC-2 : jamais pendant la frappe, compteur de séquence contre les réponses
périmées). `formLineFromResponse(l, vatRates)` (`supplier-invoice-form.ts:289-296`) reçoit la liste de la date
initiale : un taux de ligne absent de la liste est gardé tel quel (comportement existant, `:296`). L'effet de
rechargement du formulaire s'exécute **aussi au montage**, sur sa propre date initiale (servie par le cache) : une page
qui aurait chargé la liste d'une autre date ne laisse pas de décalage (validation P2, L-7). Un rechargement qui
**échoue** garde la liste courante (validation P4, L-9). Les taux des lignes absents de la liste restent proposés, étiquetés « (non valide au
…) », **sans refus côté écran** (le serveur n'en a pas, tva1-2a, AC-8) ; ⚠️ **`extraRates` (`:267-270`) devient dérivé**
(validation P2, M-2) : il est calculé **une fois**, depuis `start.lines` et la prop `vatRates` ; après un rechargement
à une autre date, une ligne dont le taux était dans la liste initiale mais n'est plus dans la nouvelle (8,10 quand la
date passe en 2023), ou une ligne saisie depuis, afficherait un `<select>` **vide** — le défaut même que `extraRates`
corrigeait (revue P1 E-7). Il se dérive donc (`$derived`) des lignes **courantes** et de la liste **courante**.
`VatPurchaseAssistant.svelte` charge les taux **à la date de
l'écriture** : la prop est **`entryDate`** (`:41` en est le commentaire de la prop, `entryDate?: string` ; **non** `date`),
que `JournalEntryForm.svelte:977-984` lui passe ; son chargement paresseux (`ensureRates`, `:70-79`, drapeau
`ratesLoaded` qui interdit tout second chargement) est **refait** : la liste se recharge si `entryDate` change et devient
une date valide, et `ratesLoaded` se ré-arme avec la date. Sans `entryDate` (écriture sans date saisie), la liste par défaut.
⚠️ **Le taux choisi dans l'assistant** (validation P2, M-3) : `ratePercent` (`:65`) survit au rechargement ; s'il
n'est plus dans la nouvelle liste, `selectedRate` (`:100`) vaut `null`, le déclencheur affiche « Choisir un taux »
(`:339-343`) alors que `canInsert` (`:189-201`) ne teste que `ratePercent !== null` — l'assistant insérerait un taux
**que l'écran ne montre plus**. Le taux choisi est donc gardé **et montré** : le déclencheur et la liste le portent,
suivi de « (non valide au …) » (même clé que les autres formulaires, AC-5) ; il n'est jamais changé ni vidé en
silence ; l'insertion reste permise (aucune garde serveur, tva1-2a, AC-8).
⚠️ **Liste vide à la date** (validation P3, M-1) : `noRates` (`VatPurchaseAssistant.svelte:89`) vaut aujourd'hui « aucun taux configuré » ; il entre dans `canInsert` (`:191`) et dans le message (`:266`, `vat-purchase-no-rates` : « voir Paramètres → Taux de TVA »). À une date où la société n'a aucun taux valide (écriture de 2023, société sans le jeu suisse), ce message serait faux (des taux existent, hors de cette date) et, un taux déjà choisi étant gardé et montré, l'insertion promise ci-dessus serait bloquée. ⚠️ **Échec de chargement** (validation P4, M-2) : aujourd'hui `ensureRates` rabat l'échec sur une liste vide (`catch { rates = [] }` puis `ratesLoaded = true`, `:76-79`) ; repris tel quel, un échec réseau **avec** une `entryDate` valide deviendrait une « liste chargée vide » et afficherait la phrase datée ci-dessous — qui dit au comptable qu'aucun taux n'est en vigueur et lui fait installer le jeu suisse, ce qui est faux. L'assistant tient donc un état d'**échec** distinct (drapeau propre, non `rates.length === 0`) : un échec, avec ou sans date, garde le comportement d'aujourd'hui (`vat-purchase-no-rates`) ; seule une liste **datée** reçue vide affiche la phrase datée. `noRates` ne s'applique donc qu'à la liste par défaut vide (**sans `entryDate`**) et à l'échec de chargement (avec ou sans date) ; `canInsert` n'en dépend plus (`ratePercent !== null` suffit : sans liste ni taux choisi, rien ne s'insère) ; avec une `entryDate` valide, une liste chargée vide affiche une phrase propre, clé **`common-vat-rates-none-at-date`** (espace `common-` : une clé `vat-purchase-…` neuve exigerait une entrée de `KNOWN_VIOLATIONS` du lint, C-2-10) : « Aucun taux de TVA en vigueur au { $date }. Pour une date de 2018 à 2023, l'administrateur installe le jeu suisse (Paramètres → Codes TVA) ; sinon il saisit le taux daté (Paramètres → Taux de TVA). » (date au format suisse, reçue formatée).
Le parcours d'import (`supplier-invoices/import/+page.svelte`) ne charge aucun taux (relevé : aucune occurrence) ; il mène
à la page `new`, qui applique la règle ci-dessus.

**AC-4 — Articles et avoirs à l'écran.** `products/+page.svelte` (`:60`) garde la liste par défaut (non échue,
tva1-2a, AC-6) et affiche le refus serveur par son `message` ; ⚠️ **un article dont le taux est échu n'est plus remplacé en
silence** (validation P1, M-4) : à l'ouverture en modification, `:317-319` repointe aujourd'hui tout taux absent de la
liste sur `vatOptions[0]` — pour un article au taux échu, le comptable enregistrerait, en changeant un nom, **un autre
taux que celui de l'article**, sans l'avoir vu (la fuite même de #882, ici sur les articles, rendue courante par
l'exclusion des taux échus de tva1-1a). L'écran **garde le taux de l'article** dans le `<select>`, suivi de « (hors
vigueur) » (clé neuve `product-vat-rate-expired-option`, AC-5 ; ni « échu » ni « désactivé » seuls : un taux absent
de la liste par défaut peut être échu **ou** désactivé, et l'écran ne sait pas lequel — validation P2, L-2), et refuse
l'enregistrement tant qu'il n'est pas remplacé (`validate` client : « Le taux de TVA { $rate } % n'est plus en vigueur.
Choisissez un taux en vigueur. », clé `product-vat-rate-expired-error`) ; l'ouverture en *création* garde `vatOptions[0]` ; la création d'avoir (`invoices/[id]/+page.svelte:117-125`,
`creditNoteError`) affiche le refus `VAT_RATE_NOT_VALID_AT_DATE` par son `message` (aucune liste de taux : l'avoir
recopie les lignes).

### Textes, documentation, tests

**AC-5 — Messages d'écran, quatre locales.** Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc propre à la story) : le refus de ligne de
l'AC-2 (`invoice-line-vat-rate-not-valid-at-date-error`), le suffixe d'option **commun** aux trois formulaires datés
(`common-vat-rate-option-not-valid-at-date`, AC-2, AC-3), la phrase de l'assistant sans taux à la date
(`common-vat-rates-none-at-date`, AC-3, validation P3, M-1), et les deux textes de l'article de l'AC-4
(`product-vat-rate-expired-option`, `product-vat-rate-expired-error`). Les trois messages serveur
(`error-vat-rate-not-valid-at-date`, `…-at-invoice-date`, `…-today`) sont à tva1-2a, AC-9.
⚠️ **Espace de noms du suffixe** (validation P2, L-1) : `frontend/scripts/lint-i18n-ownership.js` n'admet, dans un fichier de
`src/lib/features/<f>/`, que les clés de `<f>` ou d'un espace global (`common`, `error`, …) ; une clé `vat-rate-…`
employée par `features/supplier-invoices/SupplierInvoiceForm.svelte` et `features/journal-entries/VatPurchaseAssistant.svelte`
rougirait le lint. Le suffixe est donc **une** clé `common-` (DRY, choix C-2-10), employée aussi par `InvoiceForm`
(`lib/components/`, hors du lint). `invoice-line-vat-rate-disabled-error` (`fr-CH:3144` et ses trois traductions) et
`invoice-line-vat-rate-disabled-option` (« (désactivé) », `InvoiceForm.svelte:1191`) sont retirées si plus rien ne les
emploie (un taux désactivé n'est valide à aucune date) ; `inactiveRates` (`:262-272`) est repris sur la même règle.
Les clés orphelines `product-error-vat-invalid` et `invoice-error-vat-invalid` (`fr-CH:620`, `:729` et leurs
traductions ; aucun emploi dans `frontend/src` ni `crates/*/src`, et la seconde écrit en dur « Valeurs acceptées :
0.00%, 2.60%, 3.80%, 8.10% », faux dès qu'un taux se juge à la date) sont **retirées** des quatre catalogues
(validation P2, L-5). Graphie : le taux suivi de « % » selon l'usage de chaque catalogue (les clés voisines écrivent
`{ $rate }%`, sans espace ; la fiche écrit « { $rates } % » par commodité, le catalogue tranche, une seule graphie par
locale) ; taux et date reçus en argument, déjà formatés. `npm run lint-i18n-ownership` vert ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1376`, 4114 à `fb291efc2`) **recompté** depuis la source.

**AC-6 — Manuel utilisateur FR.** `docs/manual/fr/user-manual.tex` : le passage des lignes de facture (`:1735`,
« Une ligne dont le taux de TVA a été désactivé… ») dit la règle à la date (liste des taux de la date de la facture,
taux hors date gardé et marqué, refus à l'enregistrement et à la validation, brouillons anciens) ; le *Catalogue
produits* (`:1690`) dit qu'un article porte un taux non échu ; *Avoirs et notes de crédit* (`:2218`) dit que l'avoir
garde les taux de la facture, jugés à sa date, et qu'il est refusé si l'un d'eux n'y était pas en vigueur ou a été
**désactivé** depuis — avec le remède (réactivation par l'API, l'écran ne la proposant pas) ; la phrase existante
« L'écran *Taux de TVA* ne propose pas de réactiver un taux désactivé » (`:1735`) gagne la conséquence : désactiver un
taux employé par des factures validées empêche leurs avoirs (validation P2, M-1) ; une phrase pour les sociétés sans
les taux de 2018 à 2023 (installer le jeu suisse ; avant 2018, aucun taux n'est fourni : l'administrateur saisit des taux datés) ; une **limite** : une prestation effectuée avant un changement de taux
et facturée après se voit refuser l'ancien taux (Question produit Q-2-3, validation P2, M-6). Seul le `.tex` change (PDF à la release). Les gardes des manuels (`crates/kesh-api/tests/textes_coherents.rs`)
restent vertes.

**AC-7 — Tests Vitest, E2E et captures** (mère : partie écran de l'AC-16 ; les tests Rust sont à tva1-2a, AC-11). Tests
d'abord, rouge constaté, puis vert.
- **Vitest** : store par date (deux dates, deux appels ; même date, un appel ; reset en vol) ; ⚠️ le store est un
  cache **de module** : les tests de pages qui gardent le vrai store et ne moquent que `vat-rates.api`
  (`new-page.test.ts:61`, `edit-page.test.ts:68`, `import-page.test.ts:45`) appellent `resetVatRatesCache()` en
  `beforeEach`, et `SupplierInvoiceForm.test.ts`, qui ne passe aujourd'hui que la prop `vatRates` (`:134`), moque le
  store, que le formulaire appelle désormais au montage (validation P4, L-9) ; cache vidé après une
  mutation des taux, réussie ou non, bascule à moitié faite comprise (AC-1, validation P4, M-1) ; `InvoiceForm` (rechargement à la date, taux hors date gardé
  et marqué, refus nommant la ligne, réponse périmée ignorée, **liste vide à la date** : taux de ligne gardé et marqué,
  enregistrement refusé) ; `SupplierInvoiceForm` / pages (liste initiale à la date de la page, rechargement au
  changement de `fInvoiceDate` et au montage, réponse périmée ignorée, **ligne à 8,10 gardée et marquée quand la date
  passe en 2023** — `extraRates` dérivé) et `VatPurchaseAssistant` (appel avec `?date=` de `entryDate`, rechargement
  au changement de date, **liste vide à la date** (phrase `common-vat-rates-none-at-date`, non « aucun taux configuré » ; insertion permise avec un taux choisi gardé), **échec de chargement avec une date** (`vat-purchase-no-rates`, jamais la phrase datée — validation P4, M-2), **taux choisi absent de la nouvelle liste montré et marqué**, jamais un déclencheur
  « Choisir un taux » avec une insertion permise) ; page des articles (taux hors vigueur gardé, marqué « (hors
  vigueur) », enregistrement refusé, création sur `vatOptions[0]`) ; garde frontend de l'AC-8 ; cache borné (AC-1).
  **Tests existants à reprendre** (validation P2, M-5) : le bloc #882 d'`InvoiceForm.test.ts` (`:741-850`, il attend
  « 7.70% (désactivé) » et le message `invoice-line-vat-rate-disabled-error`, `:755`) passe à la règle à la date ;
  les mocks sans argument (`InvoiceForm.test.ts:46`, `products-page.test.ts:61-63`, `VatPurchaseAssistant.fx.test.ts:18`,
  `new-page.test.ts:61`, `edit-page.test.ts:68`) vérifient désormais l'argument de date là où il est attendu.
- **E2E** : spec neuve `frontend/tests/e2e/vat-rate-at-date.spec.ts` (jeu suisse installé par l'API d'abord) —
  facture datée 2023 : 7,70 proposé, brouillon enregistré ; date passée en 2026 : ligne marquée « non valide au… »,
  enregistrement refusé, message ; taux changé, enregistrement et validation acceptés. Specs existantes rejouées :
  `invoices`, `invoice-edit-guard`, `invoice-comment-lines`, `credit-notes`, `products`, `product-revenue-account`,
  `supplier-invoices`, `supplier-invoice-draft-cycle`, `vat-purchase-assistant`, `vat-rates`, `vat-rates-form`,
  **`fiscal-years`** (validation P2, M-5 : `fiscal-years.spec.ts:289` crée par l'API un brouillon daté du **1900-01-01**
  à 8,10 pour éprouver le refus « pas d'exercice » à la validation ; la création est désormais refusée par le taux, et
  aucun taux n'est valide en 1900, jeu suisse compris. Le scénario se reprend à une date où 8,10 est valide **hors** de
  l'exercice seedé « Exercice CI » 2020-2030 et de tout exercice qu'une autre spec crée, par exemple `2099-01-15`
(relu au T0 : à `fb291efc2`, l'exercice le plus lointain qu'une spec crée est 2031, `fiscal-years.spec.ts:72-73`, dans
le même fichier ; les autres specs créent des exercices de l'année du jour ou de la précédente — validation P4, L-7), sans quoi il ne prouve plus le refus d'exercice).
  ⚠️ L'installation du jeu suisse par la spec neuve est **persistante** dans la base E2E partagée (validation P2, L-6) :
  elle est idempotente (tva1-1a, AC-8), et la spec le dit en tête ; une spec de tva1-1b qui supposerait une société
  sans jeu installé dépendrait de l'ordre — signalé au registre (C-2-11) pour l'union.
- **Captures** (recette visuelle, thème clair, hors dépôt sous `kesh-gate-logs/epic-tva/tva1/tva12/`) : ligne de
  facture marquée « (non valide au …) », refus à l'enregistrement, refus d'un article, refus d'un avoir.

**AC-8 — Inventaire des sites non résolus (frontend, mère AC-17 partie frontend).** Côté **frontend**, un test Vitest (lecture des sources) tient la liste close des fichiers qui appellent `listVatRates(` / `getVatRates(`
(à `fb291efc2` : `InvoiceForm`, `products/+page`, `VatPurchaseAssistant`, les deux pages de facture fournisseur,
`settings/vat-rates/+page`, et le store `vat-rates.store.svelte.ts:38`, qui appelle déjà `listVatRates()` — validation
P4, L-10 ; l'AC-3 y ajoute `SupplierInvoiceForm`, qui appelle désormais `getVatRates(date)` ; les fichiers de test
`*.test.ts` sont hors de la liste) : un fichier neuf rougit ; et, dans les fichiers des **documents datés** (`InvoiceForm`,
`SupplierInvoiceForm`, les deux pages de facture fournisseur, `VatPurchaseAssistant`), **chaque** appel porte un
argument de date — un `getVatRates()` / `listVatRates()` sans argument y rougit (l'assistant sans `entryDate` passe
une valeur absente, `getVatRates(dateValide ?? undefined)`, non un appel vide), faute de quoi un formulaire listé
pourrait revenir à la liste non datée sans que la liste de fichiers le voie (validation P2, L-3).

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [ ] **T0 — Étape 0** : partir de `epic/tva-1-codes` après la fusion de tva1-2a et de tva1-1a ; relire au code chaque
  ligne citée (elles valent à `fb291efc2`) ; écart déclaré au Change Log, ligne lue citée. Recensement des tests
  Vitest et E2E qui rougiront (Pièges, *Recensement exécutable*, volets Vitest et E2E).
- [ ] **T1 — API cliente et store** (AC-1) : Vitest du store par date, du cache borné et du vidage après mutation
  (rouges), puis `vat-rates.api.ts`, `vat-rates.store.svelte.ts`, `settings/vat-rates/+page.svelte`.
- [ ] **T2 — Facture** (AC-2) : Vitest d'`InvoiceForm` (rouges), puis le formulaire et le dialogue de validation de
  `invoices/[id]/+page.svelte`.
- [ ] **T3 — Fournisseur et assistant** (AC-3) : Vitest (rouges), puis `SupplierInvoiceForm`, ses deux pages,
  `VatPurchaseAssistant`.
- [ ] **T4 — Articles et avoirs** (AC-4) : Vitest (rouges), puis `products/+page.svelte` et l'affichage du refus d'avoir.
- [ ] **T5 — Clés i18n** (AC-5) : clés ×4, retraits, `lint-i18n-ownership`, `sitesTotal` recompté ; garde frontend
  (AC-8).
- [ ] **T6 — Manuel** (AC-6) : `user-manual.tex` ; `cargo nextest run -E 'binary(textes_coherents)'`.
- [ ] **T7 — E2E et captures** (AC-7) : spec neuve, specs existantes adaptées (`fiscal-years.spec.ts:289` comprise),
  captures. Relevé dynamique des tests Vitest (`front.sh`, T6) et E2E rouges.
- [ ] **T8 — Gates** (consignes communes) : gate frontend (`front.sh`), E2E partiel des specs de l'AC-7, nextest
  complète si le code Rust a bougé (la story ne touche que les catalogues du crate `kesh-i18n` côté Rust) ; ne déclarer
  que ce qui a tourné, avec ses chiffres. 2b est publiée avec 2a : la nextest complète de 2a vaut pour le serveur.

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

**Écrans qui chargent `/vat-rates`** (`grep -rln "listVatRates\|getVatRates" frontend/src`) : `InvoiceForm.svelte:47,83`
(store), `products/+page.svelte:60` (store), `VatPurchaseAssistant.svelte:75` (store), `supplier-invoices/new/+page.svelte:116`
et `[id]/edit/+page.svelte:84` (API directe, passées en prop à `SupplierInvoiceForm.svelte:129`), `settings/vat-rates/+page.svelte:87`
(`history=true`, inchangé). Le store (`vat-rates.store.svelte.ts`) est vidé au logout et à l'effacement de session seulement
(`auth.svelte.ts:240`, `:270` ; `:17` en est l'import) — jamais après une mutation des taux (AC-1).

**E2E concernés** : `vat-rates.spec.ts`, `vat-rates-form.spec.ts`, `invoices.spec.ts`, `invoice-*.spec.ts`,
`credit-notes.spec.ts`, `products.spec.ts`, `product-revenue-account.spec.ts`, `supplier-invoice*.spec.ts`,
`vat-purchase-assistant.spec.ts`. Specs portant des dates d'avant 2024 (`grep -lE "20(1[0-9]|2[0-3])-[01][0-9]-"`) :
`date-filtre-frappe`, `error-messages`, `fx-entries`, `stripe-import`, `wise-import`, `fiscal-years`, `paypal-import`
— à relire : celles qui créent des factures ou des articles à ces dates rougiront sans les taux 2018-2023.

### Pièges

- **Recensement exécutable des tests qui rougiront** (volets Vitest et E2E ; le volet Rust est à tva1-2a, Pièges ;
  validation P2, M-5) : E2E : `grep -rlE` des dates d'avant 2024 sur `frontend/tests/e2e/*.ts` croisé avec
  `invoices|credit-notes|products` (trois fichiers à `fb291efc2` : `audit-log`, `date-filtre-frappe`, `fiscal-years` —
  seul le dernier crée une facture datée, au **1900-01-01**, `fiscal-years.spec.ts:289`) ; Vitest :
  `grep -rln "getVatRates\|listVatRates\|désactivé)" frontend/src --include=*.test.ts` (le bloc #882 d'`InvoiceForm.test.ts`
  et les mocks sans argument, AC-7). Le résultat trié va au Change Log, fichier par fichier. Relevé **dynamique,
  exhaustif** : Vitest (`front.sh`) au T6 de la fiche, E2E partiel au T7 ; tout test rouge absent du relevé statique
  est écrit au Change Log.
- **Ne jamais changer un taux de ligne en silence** (#882) : ni au changement de date, ni au rechargement.
- **Le message dit la date du jugement** : le refus d'un avoir affiche le `message` du serveur, qui nomme la date de la
  **facture**, non celle de l'avoir.
- **`Decimal` côté écran** : `8.1`, `8.10`, `8.100` sont un seul taux ; comparer les taux de ligne et ceux de la
  liste après normalisation, comme le fait déjà le formulaire.
- **Fichiers communs** avec tva1-1b et tva1-3 (catalogues, manuel) : bloc propre, union à la fusion ; `sitesTotal`
  recompté. Avec tva1-2a : catalogues (blocs distincts).

### Décisions de conception propres à la story

Registre `_bmad-output/implementation-artifacts/epic-tva-1-choix-autonomes.md`, entrées **C-2-6, C-2-9 à C-2-13** :
cache des taux par date et taux de ligne jamais changé (C-2-6) ; la page charge la liste initiale, le formulaire
fournisseur la recharge au changement de date (C-2-9) ; suffixe « (non valide au …) » en clé `common-` unique
(C-2-10) ; cache des taux vidé après toute mutation des taux et l'installation du jeu suisse (C-2-11) ; signature des
accès clients aux taux et pages fournisseur par le store (C-2-12) ; assistant d'achat sans taux à la date (C-2-13).
Le registre porte aussi C-2-14 (le découpage). Les choix serveur (C-2-1 à C-2-5, C-2-7, C-2-8) sont à tva1-2a.

### Cohérence avec tva1-3

tva1-3 règle l'assujettissement et la méthode par année ; cette story n'en lit rien. Aucun fichier de code commun hors
catalogues et manuel.

### Project Structure Notes

Fichiers neufs : `frontend/tests/e2e/vat-rate-at-date.spec.ts`, la garde frontend de l'AC-8 (Vitest). Modifiés :
`vat-rates.api.ts`, `vat-rates.store.svelte.ts`, `InvoiceForm.svelte`, `SupplierInvoiceForm.svelte` et ses deux pages,
`VatPurchaseAssistant.svelte`, `products/+page.svelte`, `invoices/[id]/+page.svelte`, `settings/vat-rates/+page.svelte`
(vidage du cache, AC-1), catalogues ×4, les tests Vitest et la spec `fiscal-years.spec.ts` repris (AC-7),
`docs/manual/fr/user-manual.tex`.

### References

- Fiche tva1-2a (contrat de l'erreur, AC-2 ; articles, AC-6 ; fournisseur, AC-8) et fiche mère `tva1-2-taux-a-la-date.md`
  (statut `split`).
- Issue #395 (relevé des issues TVA, hors dépôt) ; #396 a (TVA-5.5) ; #882 (taux de ligne jamais changé en silence).
- Fiche `tva1-1a-codes-tva-serveur.md` (AC-8, AC-12) et registre (C-1-16, C-1-17, C-1-18, Q-1-3).
- `CLAUDE.md` : *Review Iteration Rule* (inventaire des sites non résolus), *Test Locally First*, recette visuelle.

## Notes de version

- **Listes de taux datées** : les formulaires de facture, de facture fournisseur et l'assistant TVA achat proposent
  les taux en vigueur à la date du document ; une facture de 2023 propose 7,7 %. Une société qui n'a pas les taux
  d'avant 2024 les obtient, pour 2018 à 2023, en installant le jeu suisse (*Paramètres → Codes TVA*) ; avant 2018, elle
  saisit des taux datés (*Paramètres → Taux de TVA*).
- **Brouillons anciens** : un brouillon de facture enregistré avant la mise à jour à un taux hors de sa date se rouvre
  avec ce taux marqué « non valide au … » et ne se valide qu'une fois le taux corrigé.
- Limite : le taux se juge à la **date de la facture** ; une prestation effectuée avant un changement de taux et
  facturée après ne peut pas porter l'ancien taux (Q-2-3).
- Le changement de contrat de l'API (`400 VAT_RATE_NOT_VALID_AT_DATE`) et les avoirs sont aux notes de tva1-2a ; les
  deux stories se publient ensemble.

## Questions produit

Reportées au registre ; le développement suit la proposition en attendant.

- **Q-2-3** (validation P2, M-6) — **Prestation antérieure à un changement de taux, facturée après.** La conception
  juge le taux « à la date du document » (§ 9.2, § 12), et la fiche suit : une facture datée du 2024-01-10 pour une
  prestation de décembre 2023 à 7,7 % est **refusée**. Or le taux applicable est celui du **moment de la prestation**,
  non de la facture, aux changements de taux (régime transitoire, art. 115 LTVA, et l'Info TVA de l'AFC sur le
  relèvement des taux au 1er janvier 2024 ; ⚠️ **à confirmer**, `droit-tva.md` ne traite pas ce point et ne le cite
  pas). Kesh n'a pas de date de prestation sur ses factures ; le seul contournement serait d'antidater la facture.
  *Proposition suivie* : celle de la conception (refus à la date de la facture), la limite écrite au manuel (AC-6) et
  aux notes de version. Alternatives au mainteneur : un champ « date de la prestation » qui jugerait le taux (TVA-5,
  documents codés) ; ou un avertissement, et non un refus, pour un taux valide dans les douze mois qui précèdent la
  date (principe 0.5 de la conception : « avertit sur le discutable »), écrit à l'audit.
- **Q-2-2** — Les brouillons existants à un taux hors date sont refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, la note de version le dit.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-03 — **Historique de validation : passes P1 à P4 sur la fiche mère** `tva1-2-taux-a-la-date.md`, quatre
  passes, rapports `tva1-2-validate-p1.md` à `-p4.md` (hors dépôt) : P1 (modèle A) 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW ;
  P2 (modèle B) 0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW ; P3 (modèle A) 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW ; P4 (modèle B)
  0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW (décomptes avant remédiation). Tous les findings sont remédiés dans la fiche
  mère ; ceux qui concernent les écrans (M-3 et M-4 de la P1 sur la page qui charge et le taux d'article remplacé en
  silence, M-2, M-3, M-4 et M-7 de la P2 sur `extraRates`, le taux choisi de l'assistant, l'invalidation du cache et la
  liste vide à la date, M-1 de la P3 sur `noRates`, M-1 et M-2 de la P4 sur le cache après une bascule à moitié faite et
  l'échec de chargement de l'assistant, L-1 à L-6 de la P3 et L-1 à L-5, L-9, L-10 de la P4) sont repris ici. **Les
  MEDIUM des passes P3 et P4 sont nés des remédiations précédentes, tous de ce côté (recyclage)** : P3 M-1 prolonge M-3
  et M-7 de la P2, P4 M-1 prolonge M-4 de la P2 et P4 M-2 prolonge M-1 de la P3.
- 2026-12-03 — **Découpage (2026-12-03)** de la fiche mère `tva1-2` (statut `split`) en tva1-2a (serveur) et tva1-2b
  (écrans), décision de l'orchestrateur (registre C-2-14 ; règle de splitting préventif du `CLAUDE.md` : non-convergence
  de sévérité aux P3 et P4, MEDIUM → MEDIUM, défauts nés des remédiations, côté écrans). Cette fille reprend les AC-9 à
  AC-12 de la mère (devenus AC-1 à AC-4), la partie écran de l'AC-13 (AC-5), l'AC-15 (AC-6), la partie écran de l'AC-16
  (AC-7) et la partie frontend de l'AC-17 (AC-8) ; correspondance en tête. **2 modules** (`frontend`, `kesh-i18n`).
  Statut `drafted`, la validation de la fille repart à zéro (passe P1 sur cette fiche : modèle différent de P4, à
  définir par l'orchestrateur). Dépend de tva1-2a.
