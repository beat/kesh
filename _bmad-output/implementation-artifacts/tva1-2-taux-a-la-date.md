# Story tva1-2 : Taux contrôlé à la date

Status: drafted

<!-- Fiche écrite le 2026-12-03 par l'agent de fiche (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-tva-1-codes.md`). **Branche** : `story/tva1-2-taux-a-la-date`, partie de
`epic/tva-1-codes` **après la fusion de tva1-1a dans la branche de l'epic** (le développement repart de la branche de
l'epic à ce moment : la fiche est écrite sur `fb291efc2`, sans le code de tva1-1a). **Issue** : #395, fermée par la PR
de l'epic (`closes #395` dans le corps de la PR, jamais dans un commit ; commits en `refs #395`). **Migration** : non.
**Dépend de** : tva1-1a (taux 2018-2023 du jeu suisse, `GET /vat-rates?date=`, filtre par défaut sans taux échu).
**Ne dépend pas** de tva1-1b ni de tva1-3 (fichiers communs : catalogues i18n, `docs/api-external.md`, manuel FR —
un bloc propre par story, union à la fusion). **Bloque** : la publication de tva1-1 (*tva1-1a ne doit pas être publiée
sans tva1-2* : sans elle, la validation d'une facture accepterait 7,7 % en 2026, et les formulaires de documents datés
d'avant 2024 perdraient leur taux de la liste, cf. ci-dessous).

**Modules touchés (signal de splitting)** : seuls les crates Rust et paquets npm comptent (choix C-0-2 de
l'orchestrateur) — `kesh-db` (accès daté, contrôles dans les transactions de validation de facture et de création
d'avoir), `kesh-api` (routes, erreur), `kesh-i18n` (messages, quatre locales), `frontend` : **quatre**, sous la borne
de cinq ; pas de découpe. Hors modules : `docs/api-external.md`, `docs/manual/fr/user-manual.tex`. ⚠️ La story est
toutefois **large en volume** (serveur et cinq formulaires) : une découpe serveur / écrans reste possible à la
validation si une passe relève une non-convergence (signal au rapport de fiche, non appliqué).

**Ce que reprend cette fiche de tva1-1a** (recopié de la fiche `tva1-1a-codes-tva-serveur.md`, AC-12, et du registre,
C-1-16, C-1-17, Q-1-3) :

1. **C-1-17 — passage des formulaires à `?date=`** : tva1-1a exclut les taux échus de `GET /vat-rates` sans
   paramètre et ajoute `?date=AAAA-MM-JJ` (taux actifs valides à cette date, prédicat de `find_for_category_at_date`).
   Un document daté d'avant le 2024-01-01 ne trouve donc plus son taux dans la liste par défaut, et l'écran de facture
   refuse même un brouillon qui le porte (« taux désactivé », `InvoiceForm.svelte:265-274`, `:710-720`). **Les
   formulaires de facture, d'avoir, de facture fournisseur et l'assistant d'achat demandent les taux à la date du
   document** : c'est l'objet des AC-9 à AC-12. Les articles, sans date, gardent la liste par défaut.
2. **« tva1-1a ne doit pas être publiée sans tva1-2 »** : la validation d'une facture à 7,7 % datée de 2026 reste
   acceptée par `verify_vat_rates_against_db` (`routes/vat.rs:79`, sans date) jusqu'à cette story ; les deux partent
   dans la même release (Notes de version).
3. **C-1-16** : le jeu suisse installe aussi `exempt` 0.00 du 2018-01-01 au 2024-01-01 ; sans lui, le contrôle à la
   date refuserait tout document à 0 % daté de 2018 à 2023. Cette story s'appuie dessus (tests de l'AC-16) ; une
   société **sans le jeu** (installation antérieure qui ne l'a pas installé) verra ses documents de 2018-2023 refusés
   tant qu'elle ne l'installe pas — à dire dans le message (AC-2) et au manuel (AC-15).

## Story

En tant que **comptable d'une société suisse**,
je veux que **Kesh refuse un taux de TVA qui n'est pas en vigueur à la date du document** — une facture de 2026 à
7,7 %, une facture de 2023 à 8,1 % — et que **les listes de taux de mes formulaires me proposent ceux de la date du
document**,
afin que **le taux d'une pièce soit celui que la loi applique à sa date** (#395) : le mécanisme de datation des taux
existe depuis la Story 11-1, le contrôle qui l'utilise n'existait pas.

**Ce que cette story ne fait pas** : aucun contrôle serveur du taux des **factures fournisseur** ni de l'assistant
d'achat (conception § 9.2 : TVA-5.5, #396 a) — leurs **listes** passent à la date (AC-10), leur enregistrement reste
inchangé ; aucun code TVA sur les documents (TVA-5) ; aucune migration ; aucune réécriture des pièces existantes.

## Contexte

**Conception** (§ 1.1, *Les taux*) : `vat_rates` reste la définition datée par catégorie, et
`find_for_category_at_date` devient son **seul accès** (#395). **§ 9.2, ligne TVA-1** : ⚠️ factures, articles, avoirs :
un taux non valide **à la date du document** est refusé (400, auparavant accepté) — correction d'un comportement,
release `b`. **§ 12, ligne 1.2** : `find_for_category_at_date` comme seul accès ; contrôles des factures, articles et
avoirs à la date du document ; `find_active_by_rate` retiré ; closes #395.

**#395** (relevé des issues TVA) : `find_for_category_at_date` (`vat_rates.rs:89`) n'est appelé nulle part en
production ; la validation branchée sur la facturation (`find_active_by_rate`, `vat_rates.rs:65-72`, `WHERE
company_id = ? AND rate = ? AND active = TRUE`) ignore la date. Rien n'empêche une facture datée de 2023 à 8,1 %, ni
une facture de 2025 à 7,7 % si l'administrateur a saisi ce taux historique.

**Lecture de « seul accès »** (choix C-2-1) : jusqu'à TVA-5, un document porte un **taux** (`vat_rate DECIMAL(5,2)`)
et non une catégorie ; le contrôle ne peut donc pas passer par la catégorie. Ce qui devient unique, c'est le
**prédicat daté** — `active = TRUE AND valid_from <= :date AND (valid_to IS NULL OR :date < valid_to)` —, écrit une
seule fois dans `repositories/vat_rates.rs` et employé par `find_for_category_at_date`, par la liste datée de tva1-1a
(`?date=`) et par le contrôle de cette story. Tout accès **non daté** qui sert à choisir ou à contrôler un taux est
retiré.

## Acceptance Criteria

### Accès aux taux (serveur)

**AC-1 — Un prédicat daté, un contrôle.** Dans `crates/kesh-db/src/repositories/vat_rates.rs` :
- le prédicat daté est une **constante** (ou une fonction qui rend le fragment SQL) employée par
  `find_for_category_at_date` (`:89-108`), par la fonction de liste datée que tva1-1a ajoute pour `?date=` (nom lu au
  code à l'étape 0) et par le contrôle ci-dessous ; le filtre par défaut de tva1-1a (« non échu au jour », `valid_to IS
  NULL OR :aujourd_hui < valid_to`) en est la seconde forme, écrite au même endroit ;
- une fonction de contrôle **unique**, générique sur l'exécuteur (pool ou transaction, patron des fonctions
  `…_in_tx` du dépôt), reçoit la société, la **portée** (`ALaDate(date)` pour un document, `NonEchuAu(date)` pour un
  article, AC-6) et la liste des taux ; elle déduplique (`BTreeSet`, scale-invariant comme aujourd'hui, `vat.rs:71-77`),
  émet **une** requête `SELECT DISTINCT rate … WHERE company_id = ? AND <prédicat> AND rate IN (…)` et rend les taux
  **refusés** (vide = accepté), dans l'ordre croissant ; liste vide en entrée → acceptée sans requête ;
- `find_active_by_rate` (`:63-79`) est **retirée**, ses tests (`crates/kesh-db/tests/vat_rates_repository.rs:102-165`)
  réécrits sur la fonction de contrôle (cas : taux connu à la date, veille du `valid_from` refusée, jour du `valid_from`
  admis, jour du `valid_to` refusé — borne exclusive —, taux désactivé refusé à toute date, autre société refusée,
  `8.1` / `8.10` / `8.100` équivalents) ;
- `list_active_for_company` (`:49-60`) : remplacée par la liste datée de tva1-1a si celle-ci ne l'a pas déjà fait ;
  aucune autre fonction **non datée** du dépôt ne sert à choisir ou contrôler un taux (inventaire de l'AC-17).

**AC-2 — Le refus : `400 VAT_RATE_NOT_VALID_AT_DATE`.** Une variante neuve de `DbError` (par exemple
`VatRatesNotValidAtDate { date, rates, basis }`) porte le refus ; `crates/kesh-api/src/errors.rs` la rend en
**`400`**, code **`VAT_RATE_NOT_VALID_AT_DATE`**, `details` = `{ "date": "AAAA-MM-JJ", "rates": ["7.70"], "basis":
"documentDate" | "invoiceDate" | "today" }` (les taux en chaîne à deux décimales, comme la réponse de `/vat-rates`) et
un `message` traduit (catalogues serveur `crates/kesh-i18n/locales/*/messages.ftl`, fonction `t_args` avec littéral
de repli écrit en entier pour la garde G9, patron `designated_account_wrong_type_response`, `errors.rs:2600-2640`) :
- `documentDate` / `invoiceDate` : « Taux de TVA hors vigueur au { $date } : { $rates } %. Choisissez un taux valide à
  cette date ; pour une date d'avant 2024, l'administrateur installe le jeu suisse (Paramètres → Codes TVA) ; sinon il
  saisit le taux daté (Paramètres → Taux de TVA), sous une catégorie que ce taux ne chevauche pas. » (phrase **sans
  accord en nombre** : `{ $rates }` porte un ou plusieurs taux, et aucun sélecteur de pluriel n'est employé, précédent
  `designated_account_wrong_type_response` ; date au format suisse `JJ.MM.AAAA`, `kesh_i18n::formatting::format_date`) ;
- `today` (article) : « Taux de TVA échu : { $rates } %. Un article ne peut porter qu'un taux valide aujourd'hui ou
  plus tard ; choisissez un taux en vigueur. »
Ce code remplace **tout** refus de taux de ces routes, y compris celui d'un taux inconnu de la société, rendu jusqu'ici
en `400 VALIDATION_ERROR` « Taux TVA non autorisé pour cette entreprise. » (`VAT_REJECTED_MSG`, `vat.rs:50`, retirée).
⚠️ Changement de contrat (AC-14). Le refus survient **avant toute écriture** : ni brouillon, ni numéro, ni écriture
comptable, ni version, ni audit.

**AC-3 — Retrait des accès non datés de `kesh-api`.** `crates/kesh-api/src/routes/vat.rs` : `validate_vat_rate`
(`:52-66`, aucun appelant), `verify_vat_rates_against_db` (`:68-110`, SQL non daté écrit hors du dépôt) et
`VAT_REJECTED_MSG` sont retirés ; les appelants (`invoices.rs:791`, `:894`, `products.rs:388`, `:416`) passent à la
fonction de l'AC-1 ; le doc-comment de tête du module (`:1-15`) est réécrit (il décrit le patron *shape-check sync /
VAT-check async*, qui reste, et `find_active_by_rate`, qui part). Les tests directs de
`crates/kesh-api/tests/vat_rates_e2e.rs:306-390` et le commentaire de `idor_multi_tenant_e2e.rs:208` suivent ; les
commentaires qui nomment `verify_vat_rates_against_db` dans `routes/invoices.rs` (`:599`, `:641`, `:2045`, `:2092`) et
`routes/products.rs` (`:537`) sont réécrits (le grep de T5 les attrape). Les tests de `list_active_for_company`
(`vat_rates_repository.rs:49-85`, `:178-264`, `:299` ; `vat_rates_e2e.rs:636`, `:666`) suivent le sort de cette
fonction (AC-1) : repris sur la liste datée de tva1-1a si elle la remplace.

### Documents contrôlés

**AC-4 — Facture : création et modification du brouillon.** `create_invoice` (`invoices.rs:779`) et `update_invoice`
(`:879`) contrôlent les taux des **seules lignes chiffrées** (`taux_des_lignes_chiffrees`, `:640-655`, inchangé : un
commentaire ne porte pas de taux appliqué) **à la date reçue** `req.date` (déjà bornée par `borner`, `:784`), portée
`ALaDate`, `basis = "documentDate"`. Un `PUT` qui change la date d'un brouillon est jugé à la **nouvelle** date. Les
devises étrangères (Epic 37) suivent la même règle.

**AC-5 — Facture : validation.** `invoices::validate_invoice` (`crates/kesh-db/src/repositories/invoices.rs:2197`)
contrôle, **dans sa transaction**, après le verrou de la facture et le contrôle du statut `draft`, et **avant** toute
consommation de numéro ou écriture — à côté de la re-validation au posting des comptes de produit (« (2 ter) »,
`:2346`) —, les taux des lignes chiffrées à `invoice.date` (choix C-2-4). Refus → `DbError` de l'AC-2, `basis =
"documentDate"`, rien d'écrit (transaction annulée : séquence de numéros, écriture, statut et version inchangés). C'est
ce qui refuse un **brouillon existant** saisi avant la mise à jour à un taux hors date (Question produit Q-2-2) et un
taux désactivé entre l'enregistrement et la validation. Le contrôle PDF du handler (`validate_invoice_handler`,
`:976-993`) reste avant ; l'ordre des refus est donc : capacité du PDF, puis (dans la transaction) statut, projet,
taux, comptes. Le doc-comment de `validate_invoice` (liste des `DbError`, `:2185-2196`) gagne la variante neuve, à sa
place dans cet ordre. La lecture de `vat_rates` est **sans verrou** (lecture simple dans la transaction, comme le projet
`(1 bis)`) : aucun verrou neuf, donc aucune inversion d'ordre ; une désactivation de taux commitée entre la lecture et
le commit de la validation peut passer (fenêtre de la milliseconde, même dette acceptée que le projet archivé, 19-4) —
dit au Change Log du développement, sans issue tant que rien ne la rend observable.

**AC-6 — Articles.** `create_product` (`products.rs:380`) et `update_product` (`:408`) contrôlent le taux de l'article
par la portée **`NonEchuAu(aujourd'hui)`**, aujourd'hui étant le jour de Zurich (`state.horloge.aujourd_hui()`) :
actif, et `valid_to` absente ou postérieure à aujourd'hui — **le même prédicat que la liste par défaut de tva1-1a**,
donc ce que l'écran des articles propose est exactement ce que le serveur accepte ; un taux **futur** (entrée en
vigueur annoncée) est admis (choix C-2-3). `basis = "today"`. Le contrôle s'applique à **chaque** modification, comme
aujourd'hui (un article à un taux échu ne s'enregistre plus, même pour un changement de nom, tant que son taux n'est pas
remplacé ; choix C-2-7). La lecture et la liste des articles ne changent pas ; un article à un taux échu ajouté à une
facture y apporte son taux, que la facture juge à sa date (AC-4).

**AC-7 — Avoirs.** `credit_notes::create_credit_note` (`crates/kesh-db/src/repositories/credit_notes.rs:366`)
contrôle, **dans sa transaction**, après le verrou et les contrôles de la facture d'origine et avant la numérotation,
les taux des lignes chiffrées recopiées de la facture **à la date de la facture créditée** (`invoice.date`), portée
`ALaDate`, `basis = "invoiceDate"` (choix C-2-2) : un avoir réduit la contre-prestation d'une prestation passée, au
taux de cette prestation (conception § 1.6 : les diminutions de contre-prestation sont codées *avec le code de la
vente* ; ⚠️ l'art. 41 LTVA, que `droit-tva.md` § 7.2 résume, fixe la **période** où l'ajustement se déclare, non son taux :
il ne fonde pas ce choix) — un avoir daté de 2024 sur une facture de 2023 à 7,7 % est **accepté**. Un
avoir sur une facture dont un taux n'est pas valide à sa propre date (facture validée avant cette story) est **refusé**
(Question produit Q-2-1), le message disant la date de la facture.

**AC-8 — Factures fournisseur et assistant d'achat : inchangés côté serveur.** Aucun contrôle de taux n'est ajouté à
`routes/supplier_invoices.rs` (bornes 0-100, `:412-416` du dépôt, inchangées), à `imported_supplier_invoices.rs` ni aux
écritures ; un test de non-régression le constate (une facture fournisseur à 7,7 % datée de 2026 s'enregistre et se
valide), et le doc-comment du test renvoie à TVA-5.5 (#396 a).

### Écrans

**AC-9 — API cliente et cache des taux par date.** `frontend/src/lib/features/vat-rates/vat-rates.api.ts` :
`listVatRates` accepte une date (`?date=AAAA-MM-JJ`), en plus de `history` ; `vat-rates.store.svelte.ts` met en cache
**par clé** (`'default'` ou la date), avec le même patron *inflight + génération* (une promesse en vol par clé ; un
`resetVatRatesCache()` neutralise toutes les clés). `getVatRates()` sans argument garde son sens (liste par défaut). Le
cache par date est **borné** (32 clés, la plus anciennement lue évincée) : une date change à chaque frappe valide, et la
liste d'une date est de quelques lignes mais l'état d'une session longue ne doit pas croître sans fin.

**AC-10 — Formulaire de facture.** `frontend/src/lib/components/invoices/InvoiceForm.svelte` (`:71-95`, `:255-270`,
`:700-720`) charge les taux **à la date de la facture** et les recharge quand la date change et devient une date
valide (pas pendant la frappe d'une date incomplète) ; un chargement plus ancien qui revient après un plus récent est
ignoré (compteur de séquence, patron `reloadSeq`). Une ligne chiffrée dont le taux n'est pas dans la liste de la date
**garde son taux** (jamais changé en silence, leçon de #882, C-v0172b-27) : le `<select>` le propose suivi de « (non
valide au JJ.MM.AAAA) », qui remplace « (désactivé) », et `validateClient` refuse l'enregistrement par
« Ligne { $line } : le taux de TVA { $rate } % n'est pas en vigueur au { $date }. Choisissez un taux valide à cette
date. » Seules les lignes `_vatPlaceholder` (créées avant le premier chargement) sont repointées sur le premier taux de
la liste, comme aujourd'hui. Un refus serveur `VAT_RATE_NOT_VALID_AT_DATE` (création, modification, validation sur la
page de la facture `invoices/[id]/+page.svelte`) s'affiche par son `message` ; sur la page de la facture, le refus de la **validation** est ajouté à la liste des codes
qui ferment le dialogue (`invoices/[id]/+page.svelte:517-522`, à côté de `DESIGNATED_ACCOUNT_WRONG_TYPE` et
`NUMBER_FORMAT_UNRENDERABLE`) : rejouer la validation rend le même refus tant que le brouillon n'est pas corrigé, et la
page de modification est l'endroit où le corriger.

**AC-11 — Factures fournisseur et assistant d'achat (C-1-17).** ⚠️ **Qui charge, et quand** (validation P1, M-3) :
`SupplierInvoiceForm.svelte` possède la date (`fInvoiceDate`, `:274`) et ses deux pages parentes
(`supplier-invoices/new/+page.svelte:116`, `[id]/edit/+page.svelte:84`) possèdent la liste (`vatRates`, passée en prop,
`:129`) : une liste chargée par la page ne peut pas suivre une date que la page ne voit pas. Choix (registre C-2-9) : **la
page charge la liste de la date initiale** (aujourd'hui pour une facture neuve, la date de la facture pour une
modification, la date lue du document pour une pièce importée) **et la prop devient la liste initiale** ; **le formulaire
la tient ensuite dans un état local**, qu'il recharge par `getVatRates(date)` (store, AC-9) quand `fInvoiceDate` change et
devient une date valide (même règle qu'à l'AC-10 : jamais pendant la frappe, compteur de séquence contre les réponses
périmées). `formLineFromResponse(l, vatRates)` (`supplier-invoice-form.ts:289-296`) reçoit la liste de la date
initiale : un taux de ligne absent de la liste est gardé tel quel (comportement existant, `:296`). Les taux des lignes
absents de la liste restent proposés (`extraRates`, `:264-270`, comportement gardé, étiquetés « (non valide au …) »),
**sans refus côté écran** (le serveur n'en a pas, AC-8). `VatPurchaseAssistant.svelte` charge les taux **à la date de
l'écriture** : la prop est **`entryDate`** (`:41` en est le commentaire de la prop, `entryDate?: string` ; **non** `date`),
que `JournalEntryForm.svelte:977-984` lui passe ; son chargement paresseux (`ensureRates`, `:70-79`, drapeau
`ratesLoaded` qui interdit tout second chargement) est **refait** : la liste se recharge si `entryDate` change et devient
une date valide, et `ratesLoaded` se ré-arme avec la date. Sans `entryDate` (écriture sans date saisie), la liste par défaut.
Le parcours d'import (`supplier-invoices/import/+page.svelte`) ne charge aucun taux (relevé : aucune occurrence) ; il mène
à la page `new`, qui applique la règle ci-dessus.

**AC-12 — Articles et avoirs à l'écran.** `products/+page.svelte` (`:60`) garde la liste par défaut (non échue,
AC-6) et affiche le refus serveur par son `message` ; ⚠️ **un article dont le taux est échu n'est plus remplacé en
silence** (validation P1, M-4) : à l'ouverture en modification, `:317-319` repointe aujourd'hui tout taux absent de la
liste sur `vatOptions[0]` — pour un article au taux échu, le comptable enregistrerait, en changeant un nom, **un autre
taux que celui de l'article**, sans l'avoir vu (la fuite même de #882, ici sur les articles, rendue courante par
l'exclusion des taux échus de tva1-1a). L'écran **garde le taux de l'article** dans le `<select>`, suivi de « (échu) »
(clé neuve `product-vat-rate-expired-option`, AC-13), et refuse l'enregistrement tant qu'il n'est pas remplacé
(`validate` client : « Le taux de TVA { $rate } % est échu. Choisissez un taux en vigueur. », clé
`product-vat-rate-expired-error`) ; l'ouverture en *création* garde `vatOptions[0]` ; la création d'avoir (`invoices/[id]/+page.svelte:117-125`,
`creditNoteError`) affiche le refus `VAT_RATE_NOT_VALID_AT_DATE` par son `message` (aucune liste de taux : l'avoir
recopie les lignes).

### Textes, documentation, tests

**AC-13 — Messages, quatre locales.** Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc propre à la story) : les deux messages
serveur de l'AC-2 (`error-vat-rate-not-valid-at-date`, `error-vat-rate-not-valid-today`), le refus de ligne et le
suffixe d'option de l'AC-10 (`invoice-line-vat-rate-not-valid-at-date-error`, `vat-rate-option-not-valid-at-date`), et
les deux textes de l'article échu de l'AC-12 (`product-vat-rate-expired-option`, `product-vat-rate-expired-error`).
`invoice-line-vat-rate-disabled-error` (`fr-CH:3144` et ses trois traductions) et
`invoice-line-vat-rate-disabled-option` (« (désactivé) », `InvoiceForm.svelte:1191`) sont retirées si plus rien ne les
emploie (un taux désactivé n'est valide à aucune date) ; `inactiveRates` (`:262-272`) est repris sur la même règle. Graphie des taux et des dates de chaque locale suivie (taux et date
reçus en argument, déjà formatés). `npm run lint-i18n-ownership` vert ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1376`, 4114 à `fb291efc2`) **recompté** depuis la source.

**AC-14 — Contrat de l'API.** `docs/api-external.md` : ⚠️ factures (`POST`/`PUT /invoices`, validation), avoirs
(`POST /credit-notes`) et articles (`POST`/`PUT /products`) — un taux non valide à la date du document (de la facture
créditée pour un avoir ; non échu au jour pour un article) est refusé en `400 VAT_RATE_NOT_VALID_AT_DATE`, détails
`date`, `rates`, `basis`, là où un taux actif à une autre date était accepté et où un taux inconnu rendait `400
VALIDATION_ERROR` ; ligne du code au tableau du § 10 (`:1645`) ; la ligne *Taux de TVA* (`:241`) renvoie à `?date=` de
tva1-1a. Même texte, ⚠️ en tête, aux Notes de version.

**AC-15 — Manuel utilisateur FR.** `docs/manual/fr/user-manual.tex` : le passage des lignes de facture (`:1735`,
« Une ligne dont le taux de TVA a été désactivé… ») dit la règle à la date (liste des taux de la date de la facture,
taux hors date gardé et marqué, refus à l'enregistrement et à la validation, brouillons anciens) ; le *Catalogue
produits* (`:1690`) dit qu'un article porte un taux non échu ; *Avoirs et notes de crédit* (`:2218`) dit que l'avoir
garde les taux de la facture, jugés à sa date ; une phrase pour les sociétés sans les taux d'avant 2024 (installer le
jeu suisse). Seul le `.tex` change (PDF à la release). Les gardes des manuels (`crates/kesh-api/tests/textes_coherents.rs`)
restent vertes.

**AC-16 — Tests.**
- **`kesh-db`** (AC-1, AC-5, AC-7) : fonction de contrôle (cas de l'AC-1) ; validation d'un brouillon hors date
  refusée sans rien écrire (séquence de numéros, `journal_entries`, statut, version relus) ; avoir daté de 2024 sur
  facture de 2023 à 7,7 % accepté ; avoir sur facture dont le taux n'est pas valide à sa date refusé sans rien écrire.
  Les taux 2018-2023 s'obtiennent par l'installation du jeu (`vat_codes::install_swiss_set_in_tx`, tva1-1a) ou par un
  `INSERT` de test : la fixture `seed_accounting_company` ne les porte pas (C-1-18).
- **`kesh-api`** (tests d'intégration, fichier neuf `crates/kesh-api/tests/vat_rate_at_date_e2e.rs`, patron
  `vat_rates_e2e.rs`) : facture datée 2023-06-30 à 7,70 acceptée, à 8,10 refusée ; datée 2026 à 7,70 refusée (code,
  `details`, message) ; `PUT` qui déplace la date d'un brouillon jugé à la nouvelle ; facture faite de commentaires
  non contrôlée ; validation d'un brouillon inséré hors date refusée ; article 8,10 accepté, 7,70 refusé (`basis
  "today"`), taux futur accepté, mise à jour d'un article à taux échu refusée ; avoir (cas de l'AC-7) ; facture
  fournisseur à 7,70 en 2026 acceptée (AC-8) ; multi-société : un taux d'une autre société n'est valide pour personne.
  Horloge injectée (`KESH_TEST_INSTANT` / horloge de test) pour « aujourd'hui ».
- **Vitest** : store par date (deux dates, deux appels ; même date, un appel ; reset en vol) ; `InvoiceForm`
  (rechargement à la date, taux hors date gardé et marqué, refus nommant la ligne, réponse périmée ignorée) ;
  `SupplierInvoiceForm` / pages (liste initiale à la date de la page, rechargement au changement de `fInvoiceDate`,
  réponse périmée ignorée) et `VatPurchaseAssistant` (appel avec `?date=` de `entryDate`, rechargement au changement
  de date) ; page des articles (taux échu gardé, marqué « (échu) », enregistrement refusé, création sur `vatOptions[0]`) ;
  garde frontend de l'AC-17 ; cache borné (AC-9).
- **E2E** : spec neuve `frontend/tests/e2e/vat-rate-at-date.spec.ts` (jeu suisse installé par l'API d'abord) —
  facture datée 2023 : 7,70 proposé, brouillon enregistré ; date passée en 2026 : ligne marquée « non valide au… »,
  enregistrement refusé, message ; taux changé, enregistrement et validation acceptés. Specs existantes rejouées :
  `invoices`, `invoice-edit-guard`, `invoice-comment-lines`, `credit-notes`, `products`, `product-revenue-account`,
  `supplier-invoices`, `supplier-invoice-draft-cycle`, `vat-purchase-assistant`, `vat-rates`, `vat-rates-form`.
- **Captures** (recette visuelle, thème clair, hors dépôt sous `kesh-gate-logs/epic-tva/tva1/tva12/`) : ligne de
  facture marquée « (non valide au …) », refus à l'enregistrement, refus d'un article, refus d'un avoir.

**AC-17 — Inventaire des sites non résolus.** Une garde (test de `kesh-api` ou de `kesh-db`, lecture des sources)
établit que **aucune lecture SQL de `vat_rates`** n'existe dans `crates/*/src` hors de `repositories/vat_rates.rs`, sauf
une liste close **justifiée** (à `fb291efc2` : `test_fixtures.rs:971`, compte de test). Le motif est **large** (règle P7 :
chercher large) : `vat_rates` précédé de `FROM`, `JOIN` ou `UPDATE`/`DELETE` (écrits sur une ligne ou séparés d'une
continuation `\` + retour à la ligne : le texte est **normalisé** — continuations et espaces blancs repliés — avant la
recherche), commentaires et littéraux de test exclus par la même lecture que `tests/dates_recues_garde.rs`. ⚠️ **La
liste close se recalcule à T0, après la fusion de tva1-1a** : l'installation du jeu suisse et le CRUD des codes
(`vat_codes.rs`, tva1-1a) peuvent lire `vat_rates` hors du dépôt `vat_rates.rs` ; chaque site neuf est soit déplacé
dans `vat_rates.rs`, soit inscrit à la liste avec son motif — jamais toléré par un motif assoupli. Côté **frontend**,
un test Vitest (lecture des sources) tient la liste close des fichiers qui appellent `listVatRates(` / `getVatRates(`
(à `fb291efc2` : `InvoiceForm`, `products/+page`, `VatPurchaseAssistant`, les deux pages de facture fournisseur,
`settings/vat-rates/+page` ; l'AC-9 y ajoute le store) : un appel neuf, qui choisirait un taux sans date, rougit ; et que `find_active_by_rate`, `verify_vat_rates_against_db`, `validate_vat_rate` n'apparaissent plus
dans `crates/`. Dans `vat_rates.rs`, les fonctions de lecture non datées restantes sont listées au doc-comment du
module avec leur motif : `list_all_by_company` (vue historique, export, sauvegarde), `find_by_id_for_company` et
`has_overlap_in_category` (CRUD admin). La garde rougit sur un site neuf.

**AC-18 — #395.** La PR de l'epic porte `closes #395` ; le commentaire de clôture dit la limite : les factures
fournisseur et l'assistant d'achat ne sont pas encore contrôlés côté serveur (TVA-5.5, #396 a) ; leurs listes sont
datées.

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [ ] **T0 — Étape 0** : partir de `epic/tva-1-codes` après la fusion de tva1-1a ; relire au code chaque ligne citée
  (elles valent à `fb291efc2`, sans tva1-1a) et le nom de la liste datée de tva1-1a ; écart déclaré au Change Log, ligne
  lue citée.
- [ ] **T1 — Dépôt** (AC-1, AC-17) : tests de la fonction de contrôle et réécriture de
  `vat_rates_repository.rs:102-165` (rouges), puis prédicat unique, fonction de contrôle, retrait de
  `find_active_by_rate`, garde d'inventaire.
- [ ] **T2 — Erreur** (AC-2, AC-13 serveur) : test de la réponse (code, `details`, message en fr-CH et repli) d'abord,
  puis variante `DbError`, rendu dans `errors.rs`, clés serveur ×4.
- [ ] **T3 — Factures** (AC-4, AC-5) : tests d'intégration (rouges), puis routes et contrôle dans
  `validate_invoice`.
- [ ] **T4 — Articles et avoirs** (AC-6, AC-7, AC-8) : tests (rouges), puis routes et contrôle dans
  `create_credit_note` ; non-régression fournisseur.
- [ ] **T5 — Retrait de `kesh-api`** (AC-3) : `vat.rs` nettoyé, tests directs et commentaires suivis ; `grep -rn
  "find_active_by_rate\|verify_vat_rates_against_db\|validate_vat_rate\|VAT_REJECTED_MSG" crates/ frontend/ docs/` vide
  (hors historique daté des fiches).
- [ ] **T6 — Écrans** (AC-9 à AC-12, AC-13 écran) : Vitest (rouges), puis API cliente et store, `InvoiceForm`,
  formulaires fournisseur, assistant, affichage des refus ; clés ×4, `sitesTotal` recompté.
- [ ] **T7 — Documentation** (AC-14, AC-15, AC-18) : `docs/api-external.md`, manuel FR ; `cargo nextest run -E
  'binary(textes_coherents)'`.
- [ ] **T8 — E2E et captures** (AC-16) : spec neuve, specs existantes adaptées, captures.
- [ ] **T9 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-db`), gate frontend
  (`front.sh`), E2E partiel des specs de l'AC-16 ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

**Appelants des accès aux taux** (`grep -rn "find_active_by_rate\|verify_vat_rates_against_db\|find_for_category_at_date\|list_active_for_company\|validate_vat_rate" crates/ --include=*.rs`) :

| Site | Ce qu'il fait | Devient |
|---|---|---|
| `kesh-db/src/repositories/vat_rates.rs:49` `list_active_for_company` | actifs, sans date | liste datée / par défaut de tva1-1a |
| `vat_rates.rs:65` `find_active_by_rate` | actif par valeur, sans date | **retirée** (AC-1) |
| `vat_rates.rs:89` `find_for_category_at_date` | daté, appelé en tests seulement | prédicat partagé (AC-1) |
| `kesh-api/src/routes/vat.rs:59` `validate_vat_rate` | aucun appelant | **retirée** |
| `vat.rs:79-110` `verify_vat_rates_against_db` | SQL non daté écrit dans la route | **retirée** (AC-3) |
| `vat.rs:177` `list_vat_rates` | `GET /vat-rates` | tva1-1a (`?date=`, filtre par défaut) |
| `routes/invoices.rs:791` (création), `:894` (modification) | contrôle non daté | AC-4 |
| `routes/products.rs:388` (création), `:416` (modification) | contrôle non daté | AC-6 |
| `repositories/invoices.rs:2197` `validate_invoice` | **aucun** contrôle de taux | AC-5 |
| `repositories/credit_notes.rs:366` `create_credit_note` | **aucun** contrôle de taux (lignes recopiées) | AC-7 |
| `routes/supplier_invoices.rs`, `imported_supplier_invoices.rs` | bornes 0-100 seulement | inchangés (AC-8, TVA-5.5) |
| tests : `kesh-db/tests/vat_rates_repository.rs:49-520`, `kesh-api/tests/vat_rates_e2e.rs:306-390`, `:636`, `:666`, `idor_multi_tenant_e2e.rs:208` | | suivis (AC-1, AC-3) |

Lectures SQL de `vat_rates` hors du dépôt : `vat.rs:96` (retirée), `test_fixtures.rs:971` (compte de test). Les
`INSERT` de `test_fixtures.rs:203`, `:357` et `post_restore.rs:1650` sont des écritures, hors de la garde de l'AC-17.

**Autres écrivains de documents** (`grep -rn "invoices::create(\|invoices::validate_invoice(\|credit_notes::create_credit_note(" crates`) :
`kesh-seed/src/pieges.rs:569-590` (fixture MCP : facture à 0 % datée du jour, validée — passe le contrôle de l'AC-5
puisque `exempt` 0.00 est valide dès 2024) ; `kesh-db/src/backup.rs:2528` (test, facture datée 2026-04-14, brouillon).

**Écrans qui chargent `/vat-rates`** (`grep -rln "listVatRates\|getVatRates" frontend/src`) : `InvoiceForm.svelte:47,83`
(store), `products/+page.svelte:60` (store), `VatPurchaseAssistant.svelte:75` (store), `supplier-invoices/new/+page.svelte:116`
et `[id]/edit/+page.svelte:84` (API directe, passées en prop à `SupplierInvoiceForm.svelte:129`), `settings/vat-rates/+page.svelte:87`
(`history=true`, inchangé). Le store (`vat-rates.store.svelte.ts`) est vidé au logout (`auth.svelte.ts:17`).

**E2E concernés** : `vat-rates.spec.ts`, `vat-rates-form.spec.ts`, `invoices.spec.ts`, `invoice-*.spec.ts`,
`credit-notes.spec.ts`, `products.spec.ts`, `product-revenue-account.spec.ts`, `supplier-invoice*.spec.ts`,
`vat-purchase-assistant.spec.ts`. Specs portant des dates d'avant 2024 (`grep -lE "20(1[0-9]|2[0-3])-[01][0-9]-"`) :
`date-filtre-frappe`, `error-messages`, `fx-entries`, `stripe-import`, `wise-import`, `fiscal-years`, `paypal-import`
— à relire : celles qui créent des factures ou des articles à ces dates rougiront sans les taux 2018-2023.

### Pièges

- **Tests à dates anciennes** : la fixture `seed_accounting_company` n'a que les taux de 2024 (C-1-18). Tout test
  existant qui crée, modifie ou valide une facture (ou crée un avoir) **datée d'avant 2024** rougira. Onze fichiers de
  `crates/*/tests` et `crates/*/src` portent une date d'avant 2024 et parlent de facture, d'avoir ou d'article
  (`grep -rlE "from_ymd_opt\(20(1[0-9]|2[0-3])" crates/*/tests crates/*/src | xargs grep -l "invoice\|credit_note\|product"`) :
  les inventorier à T0 ; corriger par une date de 2024 ou plus quand la date n'est pas l'objet du test, par
  l'installation des taux 2018-2023 sinon. Jamais en affaiblissant le contrôle.
- **Tests existants à un taux hors de la fixture, daté d'aujourd'hui** (validation P1, M-1) : le piège ne tient pas
  qu'aux dates anciennes ; il tient à la **paire taux × date** contre les taux de 2024 de la fixture (8,10, 3,80, 2,60,
  0,00). Quatre sites créent puis **valident au dépôt** (`invoices::validate_invoice`, sans passer par la route) une
  facture **datée de 2026 à 7,70** — taux échu depuis 2024 — et rougiront à l'AC-5 : `pdf_avant_apres_e2e.rs:253-262`
  (pièce A, multi-taux 7,70 et 2,60, `:269-272`, puis avoir `:289`), `company_address_e2e.rs:214-232`,
  `invoice_pdf_e2e.rs:189-217` et `:276-285`. Le premier est un test de **non-régression de PDF** (avant/après) : y
  changer le taux change le contenu comparé, la correction est de reprendre les deux pièces à 8,10 et de **relire** ce
  que le test compare, non de fixer le taux par un `INSERT` de test qui rendrait 7,70 valide en 2026. Inventaire à
  T0, au-delà des dates : `grep -rnE "dec!\(7\.70\)|vat_rate: dec!\((19|20|5)" crates/*/tests` croisé avec les appelants de
  `validate_invoice` / `create_credit_note` (une quarantaine de fichiers, `grep -rlE "validate_invoice|create_credit_note"
  crates/*/tests crates/*/src`) ; les tests qui ne valident pas (fixtures `INSERT INTO invoice_lines`, `qrbill`) ne sont
  pas touchés.
- **Le contrôle dans la transaction** (AC-5, AC-7) se fait avec l'exécuteur de la transaction (`&mut *tx`), pas avec
  le pool : sous REPEATABLE READ, une lecture hors transaction ne voit pas le même état.
- **Ne jamais changer un taux de ligne en silence** (#882) : ni au changement de date, ni au rechargement.
- **Le message dit la date du jugement** : pour un avoir, la date de la **facture**, non celle de l'avoir.
- **Ordre des refus de la validation** : le contrôle de capacité du PDF reste avant la transaction ; un test fixe
  l'ordre relatif PDF / taux.
- **`Decimal` scale-invariant** : `8.1`, `8.10`, `8.100` sont un seul taux (MariaDB `DECIMAL(5,2)` et
  `BTreeSet<Decimal>`) ; les taux refusés s'écrivent à deux décimales dans `details`.
- **Chemins de création** (validation P1, relevé fait) : factures et avoirs ne naissent que des routes
  `POST /invoices`, `PUT /invoices/{id}`, la validation et `POST /credit-notes` (API externe comprise : mêmes routes) et
  de la fixture `kesh-seed/pieges.rs` ; le serveur MCP n'écrit aucune pièce ; aucune facture récurrente ni duplication
  n'existe (`grep -rniE "recurr|duplicat" crates/*/src/routes/invoices.rs` vide) ; l'import de pièces ne crée que des
  factures fournisseur (AC-8). Un chemin neuf devrait passer par la fonction de contrôle de l'AC-1.
- **Fichiers communs** avec tva1-1a (`vat_rates.rs`, `routes/vat.rs`) : la story part après sa fusion ; avec tva1-3
  (catalogues, manuel, `docs/api-external.md`) : bloc propre, union à la fusion ; `sitesTotal` recompté.

### Décisions de conception propres à la story

Registre `_bmad-output/implementation-artifacts/epic-tva-1-choix-autonomes.md`, entrées **C-2-1 à C-2-9** :
prédicat daté unique et lecture de « seul accès » (C-2-1) ; avoir à la date de la facture créditée (C-2-2) ; article
« non échu au jour de Zurich » (C-2-3) ; contrôle de la validation et de l'avoir dans la transaction (C-2-4) ; code
d'erreur unique (C-2-5) ; cache des taux par date et taux de ligne jamais changé (C-2-6) ; article contrôlé à chaque
modification (C-2-7) ; aucune garde serveur côté fournisseur (C-2-8) ; la page charge la liste initiale, le formulaire
fournisseur la recharge au changement de date (C-2-9).

### Cohérence avec tva1-3

tva1-3 règle l'assujettissement et la méthode par année ; cette story n'en lit rien : un taux se juge à la date, quel
que soit le réglage (une société non assujettie peut facturer à 0 % ; le refus d'un taux non nul hors assujettissement
n'appartient pas à TVA-1). Aucun fichier de code commun hors catalogues et manuel.

### Project Structure Notes

Fichiers neufs : `crates/kesh-api/tests/vat_rate_at_date_e2e.rs`, `frontend/tests/e2e/vat-rate-at-date.spec.ts`, la
garde de l'AC-17 (fichier de test neuf ou ajout à un test de garde existant). Modifiés : ceux de la table ci-dessus,
`crates/kesh-db/src/errors.rs`, `crates/kesh-api/src/errors.rs`, catalogues ×4, `vat-rates.api.ts`,
`vat-rates.store.svelte.ts`, `InvoiceForm.svelte`, `SupplierInvoiceForm.svelte` et ses deux pages,
`VatPurchaseAssistant.svelte`, `products/+page.svelte`, `invoices/[id]/+page.svelte`, `docs/api-external.md`,
`docs/manual/fr/user-manual.tex`.

### References

- Conception finale de la TVA opposable (hors dépôt) : § 1.1 *Les taux*, § 1.6, § 9.2 (ligne TVA-1), § 12 (ligne 1.2).
- Issue #395 (relevé des issues TVA, hors dépôt) ; #396 a (TVA-5.5) ; #882 (taux de ligne jamais changé en silence).
- Fiche `tva1-1a-codes-tva-serveur.md` (AC-7, AC-12) et registre (C-1-16, C-1-17, C-1-18, Q-1-3).
- `CLAUDE.md` : *Review Iteration Rule* (inventaire des sites non résolus), *Test Locally First*, recette visuelle.

## Notes de version

- ⚠️ **API — taux de TVA contrôlé à la date** : la création et la modification d'une facture, sa validation, la
  création d'un avoir et l'enregistrement d'un article refusent un taux de TVA qui n'est pas en vigueur à la date du
  document (à la date de la facture créditée pour un avoir ; aujourd'hui ou plus tard pour un article) :
  `400 VAT_RATE_NOT_VALID_AT_DATE`, détails `date`, `rates`, `basis`. Un taux actif à une autre date était accepté ;
  un taux inconnu rendait `400 VALIDATION_ERROR`, il rend désormais ce code (#395).
- **Brouillons anciens** : un brouillon de facture enregistré avant la mise à jour à un taux hors de sa date se rouvre
  avec ce taux marqué « non valide au … » et ne se valide qu'une fois le taux corrigé.
- **Listes de taux datées** : les formulaires de facture, de facture fournisseur et l'assistant TVA achat proposent
  les taux en vigueur à la date du document ; une facture de 2023 propose 7,7 %. Une société qui n'a pas les taux
  d'avant 2024 les obtient en installant le jeu suisse (*Paramètres → Codes TVA*).
- Limite : les factures fournisseur ne sont pas encore contrôlées côté serveur (à venir avec les documents codés).

## Questions produit

Reportées au registre ; le développement suit la proposition en attendant.

- **Q-2-1** — Avoir : la conception dit « à la date du document » ; la fiche juge les taux à la date de la **facture
  créditée** (conception § 1.6 : l'avoir se code avec le code de la vente, donc au taux de la vente ; l'art. 41 LTVA ne
  fixe que la période, `droit-tva.md` § 7.2) et **refuse** l'avoir d'une facture dont un taux n'est pas valide à sa
  propre date. *Proposition suivie* : date de la facture, refus. ⚠️ **Le remède annoncé est étroit** (validation P1,
  M-2) : « l'administrateur saisit le taux daté » se heurte à l'invariant de non-chevauchement par catégorie
  (`has_overlap_in_category`) quand la catégorie du taux courant couvre déjà la date (un 7,70 daté de 2025 dans la
  catégorie `normal` chevauche le 8,10 ouvert) ; il faut une autre catégorie, ce qui laisse une facture à un taux hors
  loi sans issue propre, et la dévalidation n'est permise qu'à certaines conditions. **Recommandation de la passe
  P1** : accepter l'avoir sans contrôle de taux (il copie les lignes d'une facture déjà validée et annule exactement
  ce qui a été comptabilisé), avec une trace à l'audit — au mainteneur de trancher ; la fiche garde la proposition de la
  conception tant qu'il ne l'a pas fait, et le message de refus nomme le remède réel (installer le jeu suisse pour une date
  d'avant 2024 ; sinon saisir le taux daté sous une autre catégorie que celle qui couvre la date).
- **Q-2-2** — Les brouillons existants à un taux hors date sont refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, la note de version le dit.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-03 — Fiche écrite (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-03 — **Validation P1** (modèle A, passe complète) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW**. Remédiés dans la
  fiche : M-1 (tests existants à 7,70 daté de 2026 validés au dépôt : quatre sites, pas seulement les dates d'avant 2024,
  Pièges) ; M-2 (art. 41 LTVA cité à tort pour un taux : il fixe la période ; remède du refus d'avoir étroit par le
  non-chevauchement ; Q-2-1 reformulée avec la recommandation d'accepter sans contrôle, AC-7, AC-2) ; M-3 (AC-11 : la page
  charge, le formulaire possède la date — le rechargement n'avait pas de propriétaire ; prop de l'assistant `entryDate`
  et non `date`, `ratesLoaded` à refaire ; C-2-9) ; M-4 (AC-12 : un article au taux échu n'est plus remplacé en
  silence par `vatOptions[0]`, `products/+page.svelte:317-319`) ; M-5 (AC-17 : motif large et normalisé, liste close
  recalculée après tva1-1a, garde frontend). LOW remédiés : message sans accord en nombre (AC-2), cache par date borné
  (AC-9), codes du dialogue de validation (AC-10), doc-comment et lecture sans verrou de `validate_invoice` (AC-5),
  tests de `list_active_for_company` et commentaires à suivre (AC-3), chemins de création relevés (Dev Notes), clés
  `invoice-line-vat-rate-disabled-option` et articles ajoutées à l'AC-13. Rapport : `tva1-2-validate-p1.md` (hors dépôt).
