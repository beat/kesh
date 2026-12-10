# Story 86-4b : Les documents en TDFN et au taux forfaitaire — écran

Status: ready-for-dev

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception, story 6.2, partie écran). Fiche issue du **découpage de
la story 86-4** (registre, **C-0-17**, 2026-12-10), après sa validation P2 ciblée qui a relevé trois défauts recyclés
(contrepartie (2) de C-0-15). Elle porte ce que l'utilisateur voit des documents en TDFN et au taux forfaitaire : avis
des formulaires, sélecteur de code, dialogues d'avoir et de solde, avertissements, i18n de l'écran, manuel, captures,
E2E. **Elle dépend de 86-4a** (serveur : écritures, refus, avertissements, champs `saleForm` et
`saleHasActivityCode`, PDF, API) et ne commence qu'après la clôture de sa revue de code. L'historique des passes de
86-4 reste dans sa fiche (`86-4-documents-tdfn.md`, statut `split`). Les choix gardent leur numéro d'origine (C-4-k,
Q-4-k), à reporter au registre par l'orchestrateur. **Elle se développe après la fin de l'Epic 85** : ses lignes « au
code » décrivent la branche d'aujourd'hui ; l'étape 0 les recontrôle.*

## Story

En tant que **Comptable ou Administrateur** d'une société dont l'année est réglée au **taux de la dette fiscale
nette** (TDFN) ou au **taux forfaitaire**,
je veux **que les formulaires de facture, d'avoir, de solde et de facture fournisseur me disent que l'année se
comptabilise TVA comprise, sans ligne de TVA ni impôt préalable, et me proposent le code d'activité**,
afin que **l'absence de ligne de TVA ne me paraisse pas une erreur et que chaque vente compte à son activité au
décompte TDFN**.

## Contexte

- Ce que le serveur écrit, refuse et avertit est fixé par **86-4a** (règle « au taux net », AC-2 ; écritures,
  AC-3 à AC-18 ; forme de la vente, AC-13 ; champs `saleForm` et `saleHasActivityCode`, AC-22). 86-4b ne change
  aucune écriture : elle les montre.
- **Conception § 1.4** : la facture affiche le taux légal et se comptabilise TVA comprise, sans ligne de TVA ; le
  taux forfaitaire suit la même mécanique. **Droit** (`droit-tva.md` § 1, 1.2) : aucun impôt préalable en TDFN.
- **Registre** : **Q-0-1** (le taux affiché vient de la catégorie du code), **C-0-11** (reçu non servi jusqu'à
  l'Epic 87 : aucun avis en reçu), **C-0-15** et **C-0-17** (découpage de 86-4), **C-0-18** (fin de la cascade :
  signal de découpage déclaré, deux temps), **C-0-21** (taux « 8,1 % ») et **C-0-22** (règle d'interface du 10.12).
- **Ce que l'écran a déjà** (lu au code) : un avis de méthode existe à l'écran d'écriture
  (`journal-entries-vat-notice-net-tax-rate`, `JournalEntryForm.svelte:1856`, prédicat `JournalEntryForm.svelte:553`),
  sans la condition « contre-prestation convenue » ; `VatMethodNotice` est un composant distinct, pour les documents, qui
  tient la condition de 86-4a AC-2. La reprise de l'écran d'écriture sur un prédicat de méthode commun est **faite par
  86-3** (AC-14b : `methodeAuTauxNet`, `net-rate-method.ts`) : 86-4b s'y branche.
- **Epic 85** (lecture seule ; fiches `85-4b-articles-factures-codes-ecran.md`, `85-5-diminutions-codees.md`,
  `85-7b-factures-fournisseur-codees-ecran.md`) : sélecteur de code sur la ligne de facture et d'article (85-4b AC-1 à
  AC-5), **mécanisme des avertissements de l'écran** (85-4b AC-8 : table `invoice-warnings.ts`, retenue par pièce,
  bandeau `InvoiceWarnings.svelte`), refus `VAT_CODE_REQUIRED` en dialogue (85-4b AC-9), dialogue d'avoir = simple
  confirmation sans champ (`credit-notes` : `createCreditNote({ invoiceId, date: todayLocal() })`) et dialogue de
  solde `WriteOffDialog.svelte` sans prévisualisation de TVA (85-5 AC-11, C-5-5), formulaire de facture fournisseur
  codé et ses totaux (85-7b AC-2 à AC-6) ; l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 reste le message des
  années non servies (reçu).
- **Sœurs** : **86-2** (écran des activités : le sélecteur montre les codes d'activité ; section du manuel où renvoyer).

## Correspondance des critères (86-4 → 86-4b)

| Ancien AC (86-4) | Nouvel AC (86-4b) | Remarque |
|---|---|---|
| AC-22 (a) | AC-1 | avis des formulaires |
| AC-22 (b) | AC-2 | sélecteur (la règle de proposition est à 86-4a AC-9) |
| AC-22 (c), part écran | AC-3 | dialogue du solde (les champs servis sont à 86-4a AC-22) |
| AC-22 (d) | AC-4 | avertissements affichés (rendus par 86-4a AC-11, AC-13, AC-14) |
| AC-24, part écran | AC-5 | clés de l'avis et du dialogue (messages serveur : 86-4a AC-24) |
| AC-25 | AC-6 | manuel FR |
| (neuf, validation P1) | AC-7 | facture fournisseur en année au taux net : totaux et lignes sans partage déductible (86-4a AC-16 à AC-18) |
| AC-1 à AC-21, AC-23, AC-26 | — | 86-4a (AC-26 devenu 86-4a AC-25) |

## Acceptance Criteria

1. **AC-1 — Avis de la méthode** (ancien AC-22 (a)). **Prédicat unique côté écran** : une fonction pure
   `auTauxNet(status)` (`frontend/src/lib/features/vat-settings/net-rate-method.ts`, **fichier posé par 86-3** — AC-14b,
   C-3-26 : il porte `methodeAuTauxNet(method)`, que 86-4b **appelle** et ne recopie pas ; 86-4b y **ajoute** `auTauxNet`
   et étend `net-rate-method.test.ts`) rend `true` si et seulement si la société est assujettie à la date
   (`status.subject`), que l'année est réglée (`status.setting` non nul), que sa méthode passe `methodeAuTauxNet`
   (`net_tax_rate` ou `flat_rate`) **et** que sa contre-prestation est `agreed` — le miroir de 86-4a AC-2 (limite écrite : prédicat recopié du serveur, comme `registrationAt`,
   `vat-code-visibility.ts:61` ; l'E2E (AC-1, test (e)) tient les deux d'accord). **Reçu** (`consideration =
   'received'`), effective, non assujetti, année non réglée, lecture du statut en vol ou en échec : `false`, donc
   aucun avis (l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 y reste, AC-4). Le composant
   `VatMethodNotice.svelte` (`features/vat-settings/`) est **présentatif** : props `status` (`VatStatusResponse |
   null`) et `kind` ; il ne lit rien seul. **Une seule lecture du statut par écran** : le formulaire de facture lui
   passe le statut que le mécanisme de 85-4b AC-3 (`getVatStatus(date)`, `vat-settings.api.ts:34`, tenu par `VatEntry`
   ou ce que l'étape 0 en a extrait) a déjà lu, le formulaire de facture fournisseur celui que 85-7b tient ; aucun
   second appel pour la même date. Les dialogues d'avoir et de solde (qui n'en tiennent pas) le lisent par un petit
   helper à séquence (`vat-status-at.svelte.ts`, une réponse périmée est ignorée) — un seul helper pour les deux
   dialogues et, si 85-7b n'en tient pas, pour le formulaire fournisseur. **`data-testid`** de l'avis :
   `vat-method-notice-{kind}` (`vat-method-notice-sale`, `-purchase`, `-credit-note`), absent du DOM quand `auTauxNet` est
   faux — c'est ce que lisent les tests et les sondes négatives. **Textes** (une clé par `kind`, la méthode
   nommée par `vatMethodLabel`, `lib/shared/utils/vat-method-label.ts:31`, jamais recopiée ; **aucun taux chiffré dans
   l'avis**, C-0-21) : `sale` (formulaire de facture) « Année au { $method } : la facture affiche le taux légal ;
   elle se comptabilise TVA comprise, sans ligne de TVA dans l'écriture. » ; `purchase` (facture fournisseur)
   « Année au { $method } : aucun impôt préalable ; la TVA facturée entre dans la charge. » ; `credit-note` (dialogue
   d'avoir) « Année au { $method } : l'avoir reprend la vente TVA comprise, sans ligne de TVA. » — ce dernier **seulement
   si** `auTauxNet` est vrai à la date de l'avoir (celle qu'envoie le dialogue, `todayLocal()`) **et** que la fiche de la
   facture porte `saleForm === "net_rate"` (86-4a AC-22, cas (a) de AC-13) : pour un cas (b) ou (c) (vente d'une autre
   forme que la date), l'écriture n'est pas celle que dirait l'avis — aucun avis, et l'avertissement
   `sale_method_differs` suit la création (AC-4). L'avis d'avoir **s'ajoute** à la phrase que 85-5 AC-11 (a) pose dans
   ce dialogue (« l'avoir reprend les codes et les taux de la facture »), sans la remplacer : au cas (a) les deux sont
   vraies (codes recopiés, TVA comprise). **Le dialogue de solde n'a pas d'avis** : son texte est celui de
   l'AC-3. Date lue : `invoices.date` du formulaire (réactive à son changement), `invoice_date` du formulaire
   fournisseur.
2. **AC-2 — Sélecteur** (ancien AC-22 (b)). Le sélecteur de code de la ligne (composant unique de l'Epic 81/82, ligne
   de facture et d'article de 85-4b, qui ne le modifie pas au-delà de ses extensions) **offre** les codes d'activité à
   une date au taux net (le filtre de méthode est celui du sélecteur, `offerts` de `optionsDuSelecteur`,
   `vat-code-select.ts:126-133` ; le libellé d'un code d'activité est celui de 86-2 AC-11) et **place** la proposition
   du serveur (86-4a AC-9 : équivalence de méthode aux rangs « article » et « compte ») avec la provenance que le
   serveur rend (`source = "article"` pour le rang « article » traduit, 86-4a AC-9 et son test 6 ; texte « Selon l'article : { $label } »
   de 85-4b, inchangé : le libellé nommé est celui du code d'activité). **Aucune seconde règle de proposition côté
   écran**, aucune équivalence lue côté écran. La condition de placement de 85-4b AC-4 (taux du code à la date égal au
   taux de la ligne) joue sans changement : le code d'activité porte la catégorie de taux — donc le taux légal — du code
   de vente dont il est l'équivalent (86-4a AC-6). Tests (Vitest, réponse de proposition simulée) : date au taux net,
   proposition `source = "article"` portant un code d'activité → placé, libellé de 86-2 visible ; date effective →
   aucun code d'activité offert dans les groupes ni dans « Autres codes… ». Tout test qui fige un libellé fr-CH du
   sélecteur portant un taux écrit l'espace insécable (reprise croisée, C-0-21 et C-0-24).
3. **AC-3 — Dialogue du solde** (ancien AC-22 (c), part écran ; C-4-13). `WriteOffDialog.svelte`
   (`features/invoices/`) gagne deux props facultatives, `saleForm` (`"net_rate" | "separate_vat" | null`) et
   `saleHasActivityCode` (`boolean | null`), que la fiche de la facture (`routes/(app)/invoices/[id]/+page.svelte`) lui
   passe depuis la réponse de la facture validée (86-4a AC-22). **La phrase unique que 85-5 AC-11 (b) pose dans le
   dialogue** (« la TVA est corrigée par code » — 85-5 ne calcule aucune ventilation à l'écran, C-5-5) est **remplacée**,
   à la même place, sous le même `data-testid` et aux **mêmes conditions d'affichage** que celle de 85-5 (l'étape 0 les
   relit : 85-5 AC-1 (portée) limite la correction aux natures qui corrigent la TVA, `corrects_vat`, et 86-4a AC-14 ne ventile que
   celles-là), par « Aucune ligne de TVA : la vente a été comptabilisée TVA comprise, le solde l'est de même. »
   **quand `saleForm === "net_rate"` et `saleHasActivityCode === true`** (cas (a) et (c) de 86-4a AC-13 et AC-15) ;
   sinon (vente à TVA séparée, vente au taux net sans code d'activité, champs absents — ancien serveur ou brouillon) la
   phrase de 85-5, inchangée. Le `data-testid` de cette phrase est celui que 85-5 lui donne ; faute de nom à l'étape 0,
   86-4b le pose : `invoices-write-off-vat-note`. La phrase ne dit **pas** « aucune correction de TVA » : au cas (a), le
   solde est une diminution de la contre-prestation (art. 41 LTVA, `droit-tva.md` § 7.2) que 86-4a AC-14 code à l'activité
   de la vente et que le décompte TDFN compte ; seul le cas (c) ne l'y compte pas, et l'avertissement `sale_method_differs`
   le dit après le geste (C-4b-8). **L'écran ne déduit jamais la forme de la date de la facture ni de celle du solde** et
   ne relit pas l'écriture. Le dialogue ne calcule aucune TVA.
4. **AC-4 — Avertissements et refus** (ancien AC-22 (d)). Les avertissements rendus par 86-4a et 86-3
   (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`, `VAT_DOCUMENT_NOT_CODED`) passent par **le mécanisme de
   85-4b AC-8** (`features/invoices/invoice-warnings.ts` : table `code → clé + gabarit`, un code inconnu s'affiche par
   son code et ses `details` ; `invoice-warnings.svelte.ts` : retenue par clé de pièce `invoice:<id>`,
   `credit-note:<id>`, rétention de la réponse de la validation avant la relecture ; bandeau `InvoiceWarnings.svelte`) —
   **aucun mécanisme, aucun composant d'affichage neuf**. Entrées **neuves de la table** : (i) `VAT_NET_RATE_MISSING` et
   `VAT_NET_RATE_METHOD_MISMATCH` : le texte vient de `vatWarningText` (`vat-entry-warnings.ts`, 86-3 AC-13 : un
   seul site de texte, **aucun second libellé**) ; si la forme de l'avertissement d'un document (`details`) ne
   convient pas à ses paramètres (rang de ligne, `activityId`), l'adaptateur de la table les traduit et c'est tout
   (l'étape 0 lit la forme rendue par 86-4a AC-11). **Rang de ligne** (C-4b-7) : 86-4a relit ces avertissements de
   l'écriture (86-4a AC-11), dont le `line` est le rang d'une ligne **d'écriture** (créance et arrondi compris) et qui est
   **un par groupe** (86-3 C-3-3) ; or une ligne de base d'écriture réunit **toutes** les lignes du document de même
   (compte, code) (86-4a AC-4) : le rang d'écriture ne désigne aucune ligne du document, et « la ligne du document » n'est
   pas définie quand plusieurs lignes partagent le code. **C'est 86-4a qui convertit** (86-4a AC-11, C-4a-8) : le `line`
   qu'elle rend n'est plus le rang d'écriture mais la **position de document** — facture : règle de 85-4a AC-6 (la plus
   petite position des lignes chiffrées de la facture dont le code est celui du groupe, donc la première) ; avoir : la
   même règle sur les lignes de l'avoir. L'adaptateur de la table recopie ce `line` **tel quel** dans le
   `VatEntryWarning` qu'il passe à `vatWarningText(w, [], parId)` (`parId` : le résolveur de 86-3 AC-13 quand le magasin
   des activités est chargé, omis sinon) : `sentIndexes` vide, donc la branche `index === null` de
   `vat-entry-warnings.ts:40-46` affiche la position telle quelle ; l'écran ne décale, ne retraduit ni ne recalcule aucun
   rang, et ne reconstruit aucune correspondance. **Solde** (aucune ligne propre) : la ligne nommée est la position de la
   **facture soldée** (même règle de 85-4a AC-6, sur les lignes de la facture), sur la fiche de laquelle le geste se fait ;
   le registre l'a arbitré (**C-0-25**) : 86-4a rend `line` pour le solde (AC-11, sa fiche suit l'arbitrage) et l'écran le
   recopie comme pour la facture. Garde d'étape 0 : si l'avertissement de taux net d'un solde arrive pourtant sans `line`
   (86-4a non alignée), son entrée attend (dépendance bloquante pour le solde seul, § Dépendances), à dire au Change Log ;
   aucun texte sans ligne n'est inventé (un second libellé est exclu). L'activité est
   nommée par le résolveur de 86-3 AC-13 quand le magasin des activités est chargé ; sur la fiche de la facture, où
   aucun sélecteur ne l'a chargé, le repli « l'activité de ce code » vaut, sans chargement neuf ; (ii) les **deux raisons neuves** de `VAT_DOCUMENT_NOT_CODED`
   rendues **par l'écran** à partir de `details.reason`, une phrase chacune, comme 85-4b AC-8 le fait pour ses
   raisons : `sale_method_differs` (« La vente d'origine n'a pas la forme de l'année de ce document : l'écriture la
   contre-passe sans code, et cette diminution n'est pas comptée au décompte de sa date. », avec `details.saleForm`
   pour nommer la forme) et `expense_nature_account` (« Le compte de nature est un compte de charge : la ligne de
   nature s'écrit sans code et la diminution n'est pas comptée au décompte. ») ; les phrases des raisons de l'Epic 85
   (`net_tax_rate`, `flat_rate`, `received`) **restent telles quelles** (elles valent toujours pour le reçu, 86-4a
   AC-2 ; l'étape 0 relit lesquelles 86-4a émet encore). Le refus `VAT_CODE_REQUIRED` d'une ligne de vente sans code
   à une date au taux net (86-4a, C-4-4) se rend par le dialogue existant de 85-4b AC-9 (lignes nommées, code proposé,
   « Modifier la facture ») : aucun écran neuf, le code proposé nommé est le code d'activité.
5. **AC-5 — i18n de l'écran** (ancien AC-24, part écran). Quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`),
   bloc propre à la story (86-4b), **préfixes imposés par `lint-i18n-ownership`** (le premier segment = le dossier) : les
   trois textes de l'avis `vat-settings-method-notice-{sale,purchase,credit-note}` (`features/vat-settings/`) ; la phrase du
   dialogue de solde `invoices-write-off-…` (`features/invoices/`) ; les phrases des deux raisons et les entrées de la
   table des avertissements `invoices-warning-…` (`features/invoices/`, préfixe de 85-4b à relire à l'étape 0) ; les textes
   de l'AC-7 `supplier-invoices-…` (`features/supplier-invoices/`). **Décidé : les raisons sont rendues par l'écran** (AC-4
   (ii)), les clés sont donc de cette fiche (les messages serveur des mêmes raisons sont à 86-4a AC-24). `sitesTotal`
   de `i18n-keys.test.ts` **recompté** depuis la source ; `npm run lint-i18n-ownership` vert ; cardinalité des tables
   littérales (`VAT_METHOD_LABELS` n'est pas modifié).
6. **AC-6 — Manuel FR** (ancien AC-25 ; `.tex` seul, aucun PDF) : `chapitres/utilisateur/facturation.tex`,
   sous-section neuve `\subsection{Facturer en TDFN ou au taux forfaitaire}\label{sec:facturer-tdfn}` après « Valider
   une facture » (`:230`) : taux légal affiché, écriture TVA comprise sans ligne de TVA, code d'activité proposé,
   ligne sans code refusée, avoir et solde (diminutions au débit, code de la vente), avoir ou solde dont la vente est
   d'une autre forme (contre-passation sans code, avertissement, règle à confirmer, Q-4-2), documents déjà validés
   inchangés ; `factures-fournisseurs-et-paiements.tex`, « Saisir une facture fournisseur » (`:10`) : aucun impôt
   préalable, TVA facturée dans la charge, TVA d'importation en charge, acquisition sans écriture de TVA (Q-4-5) ;
   renvoi au chapitre TVA (`rapports-comptables.tex`, `\ref{sec:activites-tva}`, section des activités écrite par
   86-2 AC-17). **Taux écrits « 8,1 % »** (virgule, espace insécable : `8,1~\%`, la forme déjà employée au manuel FR et par 86-2, 86-3, 86-5b), jamais « 8.1 % » (C-0-21). Tout
   compteur de ces fichiers recompté. Le manuel décrit ce que 86-4a écrit (vérifié contre son code et ses tests, non
   contre cette fiche seule). Aucune figure commitée n'est exigée (captures hors dépôt) ; si l'étape 0 produit des
   figures de l'E2E comme 85-4b AC-15 (`KESH_E2E_CAPTURES_DIR`), elles sont référencées sans PDF.
7. **AC-7 — Facture fournisseur en année au taux net** (neuf, validation P1 ; 86-4a AC-16 à AC-18). 86-4a écrit toute la
   pièce en charge au montant brut, **sans impôt préalable ni part non déductible scindée** ; le formulaire de 85-7b,
   lui, montre la part déductible, la part portée à la charge, et pour une acquisition « impôt dû sur l'acquisition et
   déduit » (85-7b AC-3, AC-4) : sans règle ici, l'écran dirait le contraire de l'écriture. À une date où `auTauxNet`
   est vrai (AC-1), `SupplierInvoiceTotal.svelte` et les lignes **n'affichent plus** la part déductible ni la part
   non déductible : ils montrent le net, la **TVA facturée, marquée « informative »**, et le **brut, libellé « Charge
   (brut) »** — les valeurs sont celles que le miroir de 85-7b rend déjà (`net`, `tva`, `brut`), **aucun calcul neuf**,
   la table de vecteurs commune n'est pas touchée ; l'explication d'une ligne d'acquisition devient « Acquisition à
   l'étranger : aucune écriture de TVA dans cette méthode (traitement au décompte à confirmer) » ; une ligne de TVA
   d'importation (85-7b AC-5) dit « La TVA d'importation payée entre dans la charge ». Une ligne sans code est admise
   (86-4a AC-17) : aucune colonne *Code* obligatoire n'est signalée. Hors `auTauxNet`, le formulaire est celui de
   85-7b, inchangé. Tests Vitest : mêmes entrées, date effective et date au taux net → les lignes déductible /
   non déductible présentes, puis absentes ; le brut identique dans les deux cas.

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle)** : 86-4a est fusionnée dans la branche de l'epic et sa revue de code est close ;
  lire ce qu'ont livré 86-4a (champs `saleForm`, `saleHasActivityCode`, enveloppe des avertissements, textes des
  refus), 85-4b (sélecteur, affichage des avertissements), 85-5 (dialogues d'avoir et de solde, composants extraits ou
  non de `routes/(app)/invoices/[id]/+page.svelte`), 85-7b (formulaire de facture fournisseur), 86-2 (sélecteur et
  codes d'activité, section du manuel) ; citer au Change Log les lignes lues.
- [ ] **T1 — Frontend, tests d'abord** (AC-1 à AC-5, AC-7) : `net-rate-method.ts` (`auTauxNet` ajouté au fichier de 86-3, qui appelle `methodeAuTauxNet`) et `net-rate-method.test.ts` (étendu) ;
  `VatMethodNotice.svelte` et son test Vitest ; helper `vat-status-at.svelte.ts` pour les dialogues ; branchement dans
  `components/invoices/InvoiceForm.svelte` (statut déjà tenu par 85-4b), le dialogue d'avoir et de solde
  (`routes/(app)/invoices/[id]/+page.svelte`, ou les composants que 85-5 en extrait ; `WriteOffDialog.svelte` : props
  `saleForm`, `saleHasActivityCode`), `features/supplier-invoices/SupplierInvoiceForm.svelte` et
  `SupplierInvoiceTotal.svelte` (AC-7) ; entrées de la table `invoice-warnings.ts` (AC-4). Catalogues quatre locales,
  `sitesTotal` recompté. **Deux temps (dérogation, § Règle de splitting)** : temps A = `auTauxNet`, avis des formulaires de
  facture et fournisseur, sélecteur, AC-7, avertissements ; temps B = dialogues d'avoir et de solde, manuel, captures ;
  chaque temps a son commit et sa revue de code complète.
- [ ] **T2 — E2E** (Tests prescrits, Playwright) : `invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts`.
- [ ] **T3 — Manuel et captures** (AC-6, Captures) : `.tex` seuls ; captures hors dépôt (`kesh-gate-logs/`), thème
  clair.
- [ ] **T4 — Gates** au dernier commit de code (Gates).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Vitest** : `net-rate-method.test.ts` (étendu : les cas de `methodeAuTauxNet` sont ceux de 86-3 ; ici `auTauxNet` — TDFN et taux forfaitaire convenus → vrai ; effective, reçu, non assujetti, année
non réglée, statut absent, statut en échec → faux : chaque faux sa ligne) ; `VatMethodNotice.test.ts` (les trois `kind`,
méthode nommée par `vatMethodLabel`, aucun chiffre de taux dans le texte, aucun avis hors `auTauxNet`, aucune requête
propre quand `status` est fourni) ; dialogue d'avoir (avis seulement si `auTauxNet` **et** `saleForm = "net_rate"` ;
vente `separate_vat` ou `saleForm` absent → aucun avis) ; `WriteOffDialog.test.ts` étendu (`saleForm = "net_rate"` et
`saleHasActivityCode = true` → « Aucune ligne de TVA… » à la place de la phrase de 85-5, même `data-testid`, mêmes
natures ; le texte ne contient pas « aucune correction » ;
`separate_vat`, ou `net_rate` sans code d'activité, ou props absentes → phrase de 85-5 ; la date du solde ne change
jamais le texte) ; table des avertissements (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH` par `vatWarningText`, la ligne
nommée par le `line` reçu, tel quel — avertissement de facture de trois lignes rendu avec `line = 1` → « Ligne 1 »,
avec et sans résolveur ; avertissement de solde sans `line` → entrée en attente, aucun « Ligne » vide (la conversion
elle-même est testée par 86-4a, test 14) —, deux raisons neuves, raisons de l'Epic 85 inchangées, code inconnu par son code) ; proposition (AC-2) ; facture
fournisseur (AC-7 : lignes déductible / non déductible présentes en effective, absentes au taux net, brut identique) ;
refus `VAT_CODE_REQUIRED` d'une vente sans code : dialogue de 85-4b, ligne nommée.

**E2E Playwright** (montage de `invoice-vat-codes.spec.ts` de 85-4b et helpers `vat-form-fixtures.ts`, `vat-settings.ts`) :
- `invoice-tdfn.spec.ts` : (a) année TDFN convenue et activité posées par l'API (86-1b) → article au code de vente suisse
  → la ligne de facture propose le code d'activité (visible, provenance « Selon l'article ») ; avis `sale` visible ;
  (b) **ligne sans code** (compte sans équivalent) → validation refusée, ligne nommée (`VAT_CODE_REQUIRED`) ; (c)
  activité sans taux net pour l'année → validation, bandeau `VAT_NET_RATE_MISSING` ; (d) validation → `GET` de
  l'écriture : aucune ligne de TVA, base TVA comprise → PDF téléchargé → avoir (avis `credit-note` visible) → solde
  d'escompte d'une seconde facture (« Aucune ligne de TVA… ») ; (e) **sondes négatives** : même formulaire dans une
  année effective, puis dans une année TDFN en `received`, puis société non assujettie à la date → **aucun avis** ; chaque
  réglage posé par l'API, l'avis lu au DOM — c'est ce qui tient `auTauxNet` d'accord avec 86-4a AC-2 ;
- `supplier-invoice-tdfn.spec.ts` : avis `purchase` visible, totaux sans part déductible (AC-7), validation, écriture
  sans impôt préalable ; même pièce en année effective : part déductible visible, aucun avis (sonde négative).

*(Tests kesh-core, kesh-db, kesh-api et garde de l'AC-19 : 86-4a.)*

## Mutations prescrites

Une mutation par règle d'écran (chacune doit faire rougir le test nommé) :

| N° | Mutation | Test qui rougit |
|---|---|---|
| M1 | `auTauxNet` ignore `consideration` (avis en reçu) | `net-rate-method.test.ts` ; sonde négative « reçu » de l'E2E |
| M2 | l'avis d'avoir ne lit pas `saleForm` | test du dialogue d'avoir (vente `separate_vat`) |
| M3 | le dialogue de solde déduit la forme de la date du solde au lieu de `saleForm` | `WriteOffDialog.test.ts` (date au taux net, vente `separate_vat`) |
| M4 | `VatMethodNotice` appelle `getVatStatus` quand `status` est fourni | `VatMethodNotice.test.ts` (aucune requête propre) |
| M5 | la table des avertissements oublie une raison neuve | test de la table (la raison s'affiche par son code) |
| M6 | `SupplierInvoiceTotal` garde la part déductible au taux net | test AC-7 |
| M7 | l'adaptateur décale ou retraduit le `line` reçu (`line + 1`, rangs du formulaire) au lieu de le recopier | test de la table (« Ligne 1 » pour `line = 1`) |

## Dev Notes

### État du code lu (worktree `e86-epic`, branche `epic/tva-6-tdfn`, relu à la validation P1, tête `8c7e02042` ; lignes recontrôlées à la validation P2, tête `688ea255d`, aucun fichier
de `frontend/` changé entre les deux)

⚠️ **Ni l'Epic 85 ni 86-4a ne sont dans la branche** : l'étape 0 relit leurs composants.

- **Écran** : `GET /api/v1/vat-settings/status?date=` (`getVatStatus`, `frontend/src/lib/features/vat-settings/vat-settings.api.ts:34`,
  réponse `VatStatusResponse` : `subject`, `reason`, `setting` avec `method` et `consideration`,
  `vat-settings.types.ts:58`) ; `vatMethodLabel` (`lib/shared/utils/vat-method-label.ts:31`) ; `vatWarningText`
  (`features/journal-entries/vat-entry-warnings.ts:40`, signature `vatWarningText(w, sentIndexes)` aujourd'hui, étendue par 86-3 AC-13) ; `tauxCourt(rate, locale)` (`vat-codes/vat-code-select.ts:168`,
  le formatage existant du taux dans le sélecteur) ; `formatVatRate` (`features/products/product-helpers.ts:43`, « 8.10% »
  aujourd'hui, que 85-4b adapte en formateur unique) ; formulaires `frontend/src/lib/components/invoices/InvoiceForm.svelte`,
  `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`, `SupplierInvoiceTotal.svelte` ; dialogue de
  solde `frontend/src/lib/features/invoices/WriteOffDialog.svelte` (`Dialog.Root` l. 118 ; deux champs saisis, la nature
  et la date, plus le montant en lecture) ; dialogue d'avoir dans `routes/(app)/invoices/[id]/+page.svelte` (état
  `creditNoteOpen`, l. 106 ; confirmation, `createCreditNote({ invoiceId, date: todayLocal() })`, l. 154) ; E2E voisins
  `invoices.spec.ts`, `credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`,
  `supplier-invoices.spec.ts`.
- **Le prédicat de méthode existe déjà deux fois** à l'écran (`JournalEntryForm.svelte:553-557`,
  `LineAttributesDialog.svelte:178`, `net_tax_rate || flat_rate`) : 86-3 (AC-14b, C-3-26) les reprend sur
  `methodeAuTauxNet` (`vat-settings/net-rate-method.ts`, fichier qu'elle crée) ; `auTauxNet` de 86-4b **l'appelle** et y
  ajoute assujettissement, année réglée et contre-prestation, sans quatrième copie de la comparaison littérale. Si 86-3 n'est pas
  fusionnée à l'étape 0 : 86-4b crée le fichier avec `methodeAuTauxNet` à la forme de 86-3 AC-14b (même signature, même
  test), pour que 86-3 n'ait qu'à s'y brancher.

### Ce qui doit être préservé

- Effective, non assujetti, reçu : aucun avis, écrans de l'Epic 85 inchangés (specs voisines vertes sans
  modification).
- Le dialogue de solde garde la phrase de 85-5 pour une vente à TVA séparée, ou au taux net sans code d'activité
  (85-5 ne montre aucune ventilation).
- Le formulaire de facture fournisseur garde ses lignes déductible / non déductible hors `auTauxNet` (AC-7).

### Règle de splitting — décompte après le découpage, et dérogation (signal déclaré)

Modules touchés au décompte de l'epic (packages, catalogues i18n, `docs/`) : `frontend`, catalogues, `docs/` — trois.
Au décompte par module métier de CLAUDE.md : `features/vat-settings`, `components/invoices`, `routes/(app)/invoices`,
`features/invoices` (dialogue de solde, table des avertissements), `features/supplier-invoices`, plus catalogues et
manuel — **six ou sept** : au-dessus du seuil de cinq. **Signal déclaré** (validation P1, fiche née d'un découpage :
la P1 de la fiche d'origine avait compté cinq sans `features/invoices`) ; **C-0-18 : aucune story ne sort**, la
dérogation (motif C-0-15, borne de dix stories) prend ses **deux contreparties** — développement en **deux temps
ordonnés** (T1 : temps A puis temps B, § Tâches), chacun avec son commit et sa **revue de code complète** ;
découpage rétabli si un défaut recyclé apparaît. Les six modules sont de l'écran seul (aucune route, aucune règle, aucune
migration) : risque borné. Choix C-4-10 (mis à jour).

### Classement des formulaires et dialogues (C-0-22, règle d'interface du 10.12)

| Surface | Champs saisis | Classe | Décision |
|---|---|---|---|
| Formulaire de facture (page existante) | plus de quatre | page entière, existante | inchangé ; l'avis y est un élément de lecture |
| Formulaire de facture fournisseur (page existante) | plus de quatre | page entière, existante | inchangé ; AC-7 n'ajoute aucun champ |
| Dialogue d'avoir | aucun (la date est posée par l'écran) | confirmation | reste un dialogue ; l'avis s'y lit |
| Dialogue de solde (`WriteOffDialog`) | deux : nature, date (le montant est en lecture) | création rapide, champs indispensables | reste un dialogue ; seule la phrase change (AC-3) |
| Dialogue de validation de la fiche (85-4b AC-9) | aucun | confirmation | inchangé ; sert aussi le refus `VAT_CODE_REQUIRED` |

86-4b **ne crée aucun formulaire ni dialogue** : aucun passage en panneau n'est à faire ici ; si 85-5 ou 85-7b en
ajoutent un de quatre champs ou plus, la règle les concerne, non cette fiche. **Taux (C-0-21)** : l'avis ne porte aucun
taux, et **86-4b n'écrit aucun taux elle-même** ; ceux qu'elle montre (libellé du sélecteur, taux d'une ligne)
passent par ce que l'Epic 85 et 86-2 posent — le **seul formateur de taux de l'écran**, `formatSwissRate(rate, locale)` (`amount-format.ts`, release)
(C-4b-12 **de 85-4b**, qui réemploie `tauxCourt` ; arbitrage C-0-24 du registre) : « % » et espace insécable sont dans la
fonction, les gabarits de catalogue reçoivent `{ $rate }` déjà formaté. Aucune clé de catalogue ne porte le « % », aucun
`tauxCourt` + « % » écrit ici, aucun formateur neuf. `formatVatRate` dans sa forme d'aujourd'hui (`product-helpers.ts:43`,
un seul paramètre, « 8.10% ») ne convient pas et n'est employé qu'adapté par 85-4b. Le manuel, les captures et l'E2E lisent
« 8,1 % ».

### Sécurité

Aucune route, aucun rôle, aucun champ d'entrée neuf ; l'écran lit le statut TVA et la fiche de facture déjà filtrés
par la société (86-4a AC-25).

### Dépendances (à recontrôler à l'étape 0)

| Story | Ce que 86-4b attend | Si absent à l'étape 0 |
|---|---|---|
| **86-4a** | écritures, refus et avertissements rendus (enveloppe de l'Epic 85) ; champs `saleForm` et `saleHasActivityCode` de la fiche d'une facture validée (86-4a AC-22) ; proposition du code d'activité (86-4a AC-9) ; `line` converti en position de document dans les avertissements de taux net (86-4a AC-11, C-4a-8 : facture et avoir) et, pour le solde, position de la facture soldée (C-0-25 du registre ; à relire à l'étape 0) | bloquant (AC-4 (i) ; pour le solde seul si `line` y manque encore) |
| 85-2 | colonnes de code des lignes (lues par les formulaires) | bloquant |
| 85-4b | sélecteur de code sur la ligne de facture et d'article, filtré par la méthode de la date du document ; statut TVA à la date tenu par `VatEntry` (AC-3) ; table, retenue et bandeau des avertissements (AC-8), dialogue `VAT_CODE_REQUIRED` (AC-9) | AC-2 emploie le filtre sans l'étendre ; AC-1 et AC-4 réemploient le statut et le mécanisme |
| 85-5 | dialogues d'avoir (confirmation) et de solde (`WriteOffDialog`, phrase unique sans prévisualisation, C-5-5), mécanisme de retenue `credit-note:<id>` | AC-1 (avoir) et AC-3 s'y posent ; composants extraits ou non : étape 0 |
| 85-7b | formulaire de facture fournisseur codé, ses totaux et sa part déductible (AC-2 à AC-6) | AC-1 y pose l'avis ; AC-7 y masque la part déductible |
| 86-1b | routes qui posent activité, codes et équivalences (montage E2E) | E2E à monter autrement, à dire au Change Log |
| 86-2 | le libellé d'un code d'activité au sélecteur (AC-11) ; section du manuel `sec:activites-tva` (AC-17) | renvoi du manuel à l'endroit livré |
| 86-3 | avertissements de taux net (codes, `details`), `vatWarningText` (AC-13) ; `methodeAuTauxNet` dans `vat-settings/net-rate-method.ts` (AC-14b) | AC-4 sans ces deux codes, à dire ; sans le fichier : AC-1 le crée à la forme de 86-3 (Dev Notes) |

**Ex-86-7** (epic « Comptabiliser et payer ») et **ex-86-8** (transitions de méthode, Epic 87) : aucune attente.

### Project Structure Notes

- Fichiers touchés : `frontend/src/lib/features/vat-settings/VatMethodNotice.svelte` (neuf) et son test,
  `vat-settings/net-rate-method.ts` et son test (posés par 86-3, étendus),
  formulaires et dialogues ; `crates/kesh-i18n/locales/*/messages.ftl` (clés de l'écran) ;
  `frontend/tests/e2e/{invoice-tdfn,supplier-invoice-tdfn}.spec.ts` (neufs) ;
  `docs/manual/fr/chapitres/utilisateur/{facturation,factures-fournisseurs-et-paiements}.tex`.
- Fichiers communs du kickoff : formulaires des documents (**85**, 88), catalogues i18n et `sitesTotal`, manuel.

### Captures d'écran (thème clair, base de démonstration, hors dépôt)

Formulaire de facture en TDFN (avis, code d'activité proposé sur la ligne) ; même formulaire en effective (aucun
avis) ; fiche de la facture validée et son écriture (aucune ligne de TVA) ; PDF (taux légal) ; dialogue d'avoir en
TDFN, et avec `VAT_DOCUMENT_NOT_CODED` (`sale_method_differs`) ; dialogue de solde sur un compte de nature de charge
(`expense_nature_account`) ; dialogue de solde « Aucune ligne de TVA » ; formulaire de facture fournisseur en TDFN
(avis) ; avertissement `VAT_NET_RATE_MISSING` à la validation ; formulaire de facture fournisseur en année effective (part
déductible) et en année au taux net (« Charge (brut) », sans part déductible) ; dialogue d'avoir avec son avis ; société
en `received` (aucun avis). Taux lus « 8,1 % ». Jointes au Dev Agent Record et au prompt de la revue de
code.

### Gates (pour le développement, au dernier commit de code)

`cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` (les catalogues sont dans
`crates/kesh-i18n`), gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), **E2E partiel** :
`invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts` et les specs touchées (`invoices.spec.ts`,
`credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`, specs fournisseur de l'Epic 85).
Pas de nextest complète (aucun fichier de `crates/kesh-db/`) ; si l'étape 0 en fait toucher un, elle redevient
obligatoire. `scripts/gate-ci.sh` et l'E2E complet : fin d'epic. Ne déclarer que ce qui a tourné.

### References

- Conception (hors dépôt) § 1.4, § 1.6, § 12 TVA-6 ; `droit-tva.md` § 1, 1.2.
- `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` ;
  `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` (C-0-11, C-0-15, C-0-17, Q-0-1).
- Fiche d'origine : `86-4-documents-tdfn.md` (statut `split`) ; fiche serveur : `86-4a-documents-tdfn-serveur.md`.
- Epic 85 (lecture seule) : `epic-85-documents-codes.md`.

## Notes de version

- Les formulaires de facture et de facture fournisseur d'une année au taux de la dette fiscale nette ou au taux
  forfaitaire, **contre-prestation convenue**, affichent un avis : la facture se comptabilise TVA comprise, sans ligne de
  TVA dans l'écriture (ou : aucun impôt préalable, la TVA facturée entre dans la charge) ; le dialogue d'avoir en dit
  autant quand la vente d'origine est de la même forme ; la ligne de facture propose le code d'activité.
- Le formulaire de facture fournisseur d'une telle année ne montre plus de part déductible ni de part non déductible :
  la pièce entière est une charge, la TVA facturée est informative.
- Le dialogue de solde d'une facture au taux net à code d'activité dit qu'aucune ligne de TVA n'est écrite, la vente
  et le solde étant comptabilisés TVA comprise.
- Les avertissements de taux net absent ou de méthode du taux différente, et les deux raisons neuves d'une diminution
  non codée (vente d'une autre forme, compte de charge), s'affichent comme les autres avertissements de document.
- Le manuel utilisateur décrit la facturation en TDFN ou au taux forfaitaire.

*(Les notes du contrat de l'API — écritures, refus, avertissements, champs — sont à 86-4a.)*

## Choix autonomes et questions produit

*(Les choix `C-4b-k` de cette fiche sont ceux de l'Epic 86 ; les `C-4b-k` de la fiche 85-4b (Epic 85) sont d'autres
choix et se citent « C-4b-k de 85-4b ». Numéros d'origine de 86-4. Ici : C-4-9 ; communs avec 86-4a : C-4-10 (mis à jour) et C-4-13 (part écran). Les
autres choix et les questions Q-4-1 à Q-4-5 sont à 86-4a ; Q-4-2 est citée par le manuel, AC-6.)*

### Choix

- **C-4-9** — **Avis informatif unique** `VatMethodNotice.svelte` sur les formulaires et le dialogue d'avoir (AC-1) :
  sans lui, l'absence de ligne de TVA paraît une erreur. Aucun mot TDFN sur le document remis au client.
- **C-4-10** — **Règle de splitting** (mise à jour au découpage, C-0-17 ; commun avec 86-4a). *Texte d'origine* :
  dérogation, motif **C-0-15** du registre (borne de dix stories) ; deux contreparties : développement en deux temps
  ordonnés (serveur, puis écran, E2E et manuel), chacun avec son commit et sa revue ; découpage rétabli si un défaut
  recyclé apparaît. *Après le découpage* : 86-4b est le second temps, qui commence après la revue de 86-4a ; trois
  modules (Dev Notes) : la dérogation est levée ici. *Annoté à la validation P1 de 86-4b* : au décompte par module
  métier de CLAUDE.md l'écran touche six ou sept modules ; **signal déclaré, dérogation reprise** ici (motif C-0-15,
  C-0-18 : aucune sortie), en deux temps (§ Règle de splitting) ; la levée vaut pour 86-4a seule.
- **C-4-13** — **Forme de la vente exposée à l'écran** (commun avec 86-4a, qui sert les champs, AC-22) : le dialogue
  de solde lit `saleForm` et `saleHasActivityCode` de la fiche de facture (AC-3) au lieu de relire l'écriture côté
  écran ou de déduire la forme de la méthode de la date de la facture (fausse pour une facture validée avant 86-4a) ;
  le dialogue d'avoir lit `saleForm` pour son avis (AC-1). Réversible : oui.
- **C-4b-1** — **Prédicat d'écran unique `auTauxNet(status)`** (AC-1) : sujet, année réglée, méthode `net_tax_rate` ou
  `flat_rate`, contre-prestation `agreed` ; un avis en reçu dirait ce que l'écriture ne fait pas (C-0-11). Miroir de
  86-4a AC-2, limite écrite ; l'E2E (sondes négatives) le tient d'accord. Alternative : un champ « branche » rendu par
  `GET /vat-settings/status` (écarté : changement de contrat de l'API pour un texte ; reprenable si le prédicat dérive).
  Réversible : oui.
- **C-4b-2** — **Avis présentatif, statut lu une fois** : `VatMethodNotice` ne lit rien seul ; les formulaires lui
  passent le statut que 85-4b / 85-7b tiennent déjà, les dialogues un helper à séquence. Motif : DRY, une requête par
  date. Réversible : oui.
- **C-4b-3** — **Avis d'avoir seulement si la vente est au taux net** (AC-1) : pour les cas (b) et (c) de 86-4a AC-13
  l'écriture n'est pas « TVA comprise, sans ligne de TVA » ; un avis faux vaudrait moins que le seul avertissement qui
  suit la création (« signaler » : l'avertissement est la voie du conseil). Réversible : oui.
- **C-4b-4** — **Les deux raisons neuves de `VAT_DOCUMENT_NOT_CODED` sont rendues par l'écran** (AC-4, AC-5), comme 85-4b
  rend les siennes, et les clés sont de cette fiche (la fiche d'origine disait « s'ils sont rendus côté écran »).
  Réversible : oui.
- **C-4b-5** — **Facture fournisseur au taux net : l'écran masque le partage déductible, ne le recalcule pas** (AC-7) :
  86-4a AC-16 écrit tout en charge ; les valeurs (`net`, `tva`, `brut`) sont celles du miroir de 85-7b, aucune table de
  vecteurs nouvelle. Alternative : un second miroir au taux net (écarté : deuxième calcul). Réversible : oui.
- **C-4b-6** — **Aucun formulaire ni dialogue neuf, classement C-0-22** (Dev Notes) : le dialogue de solde (deux champs)
  reste une fenêtre de création rapide, le dialogue d'avoir une confirmation. Réversible : oui.
- **C-4b-7** — **Rang de ligne d'un avertissement de document** (AC-4 (i), validation P2, **précisé à la P3, aligné à
  la P4**) : la ligne nommée est la position de la **première** ligne du document source dont le code est celui du
  groupe, rendue par 86-4a ; *annoté à la P4* : 86-4a (P2, C-4a-8) la rend dans `line` même, converti par la règle de
  85-4a AC-6, et non dans un champ `documentLine` (nom de la P3, retiré) ; l'écran la recopie ; l'écran ne traduit pas un rang d'écriture (il n'a pas la correspondance, et un rang faux nommerait la
  mauvaise ligne sans rien signaler). *Pourquoi « première ligne du groupe »* : l'avertissement est par groupe et une ligne
  d'écriture réunit plusieurs lignes du document (86-4a AC-4), si bien que « la position de la ligne » (formulation de la
  P2) n'était pas définie. *Solde* : sans lignes propres, il nomme la ligne de la facture soldée (page où se fait le
  geste) ; 86-4a C-4a-8 retirait `line` du solde : divergence **arbitrée par C-0-25** (le serveur rend `line` du solde, la
  même règle de 85-4a AC-6 appliquée aux lignes de la facture soldée, que le serveur a et que l'écran n'a pas sous la
  forme du groupe) ; l'entrée du solde n'attend que si l'étape 0 trouve `line` encore absent (AC-4 (i)). Alternatives : texte sans rang de ligne (écartée : `vatWarningText` nomme toujours la ligne, et un second
  libellé est exclu) ; toutes les positions du groupe (écartée : un second format de texte). Réversible : oui.
- **C-4b-8** — **Phrase du solde au taux net** (AC-3, validation P2) : « Aucune ligne de TVA : la vente a été
  comptabilisée TVA comprise, le solde l'est de même. » au lieu de « Aucune correction de TVA » — un escompte ou une
  perte au taux net diminue la contre-prestation, que le décompte TDFN compte à l'activité (cas (a)) ; la phrase vraie
  aux cas (a) et (c), le cas (c) étant dit par l'avertissement qui suit. Réversible : oui (texte).

### Questions produit

Aucune propre à l'écran (Q-4-1 à Q-4-5 : 86-4a).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — **Découpage (C-0-17)** — fiche née du découpage de la story 86-4 (`86-4-documents-tdfn.md`, dont le
  Change Log garde l'historique entier, non réécrit ici). Historique résumé de 86-4 : fiche créée (mode non
  interactif) ; **validation P1** (passe complète) : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW, remédiés ; **validation P2
  ciblée** sur la remédiation de la P1 : 0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW, remédiés, **trois MEDIUM recyclés**
  (nés des remédiations H1 et M4 de la P1) — contrepartie (2) de C-0-15, découpage décidé par l'orchestrateur
  (C-0-17). Cette fiche reçoit la partie écran : ancien AC-22 (a), (b), (c) part écran, (d), AC-24 part écran, AC-25
  (table « Correspondance des critères » : 6 AC), Vitest, E2E Playwright, captures, choix C-4-9, et C-4-10, C-4-13
  (communs avec 86-4a). Aucune mutation (toutes à 86-4a). Dépend de 86-4a. Renvois précisés : 86-1 → 86-1b (montage
  E2E) ; ex-86-7 et ex-86-8 dits. Section « Dérogation » retirée (trois modules, C-4-10). Aucune passe de validation
  propre à 86-4b encore. Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète) : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 6 LOW (décompte avant remédiation),
  **tous remédiés**, aucun recyclé (la fiche n'avait pas encore de passe propre). HIGH : l'écran de la facture
  fournisseur aurait montré la part déductible et l'impôt dû d'une acquisition quand 86-4a écrit toute la pièce en
  charge → **AC-7 neuf**. MEDIUM : prémisse fausse de l'AC-3 (aucune « ventilation » au dialogue de solde, 85-5
  C-5-5 : la phrase de 85-5 est remplacée) ; avis d'avoir et de solde formulés pour une facture et faux hors du cas
  (a) (AC-1, C-4b-3) ; prédicat de l'avis sans la contre-prestation convenue, statut lu une seconde fois, troisième
  copie de `net_tax_rate || flat_rate` (`auTauxNet`, C-4b-1, C-4b-2) ; AC-4 sans le mécanisme de 85-4b AC-8 et
  AC-5 indécis sur les raisons neuves (C-4b-4) ; E2E sans sondes négatives, sans refus d'une ligne sans code, sans
  `VAT_NET_RATE_MISSING`, et aucune mutation prescrite (tableau M1 à M6) ; décisions C-0-21 et C-0-22 non appliquées
  (classement des formulaires et dialogues, C-4b-6 ; taux sans chiffre dans l'avis). LOW : tête et lignes citées
  périmées (`:35` → `:34`), AC-2 sans test de proposition, préfixes i18n non nommés, étiquette du manuel, avis de
  l'écran d'écriture non cité, « sans ligne de TVA » ambigu avec le pied. **Signal de splitting** déclaré (six ou sept
  modules métier), dérogation C-0-15 / C-0-18 reprise en deux temps (§ Règle de splitting, C-4-10 annoté). Symptômes
  grepés dans la fiche : « ventilation », `:35`, `403b05fe3`, « trois modules », « aucun avis » (les occurrences
  restantes sont l'historique du Change Log ou voulues). Mode : passe complète. Statut laissé `drafted` (MEDIUM+
  trouvés : une passe de plus).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée : la remédiation du commit `6a41db571`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 5 LOW (décompte avant remédiation), **tous remédiés**. MEDIUM, **deux recyclés** (nés de la
  remédiation P1) et un de la fiche d'origine reformulé par la P1 : (1) la phrase du solde « Aucune correction de TVA »
  (origine « sans correction de TVA », précisée par la remédiation M1) est fausse au cas (a) — l'escompte ou la perte
  diminue la contre-prestation (art. 41 LTVA), que 86-4a AC-14 code à l'activité et que le décompte compte → phrase
  « Aucune ligne de TVA : la vente a été comptabilisée TVA comprise, le solde l'est de même. », mêmes conditions
  d'affichage que la phrase de 85-5 (AC-3, tests, E2E, captures, notes de version, C-4b-8) ; (2) **recyclé (M6 de la
  P1)** : « les taux de l'écran passent par `tauxCourt` » contredit le formateur unique `formatVatRate(d, locale)` de
  85-4b (C-4b-12 de 85-4b) et la reprise croisée (« % » dans la clé de catalogue par locale) → Dev Notes réécrites,
  86-4b n'écrit aucun taux ; (3) **recyclé (M4 de la P1)** : le réemploi de `vatWarningText` laissait le rang de ligne
  à « l'adaptateur les traduit », alors que l'avertissement relu de l'écriture porte un rang **d'écriture** que
  l'écran ne sait pas traduire (la mauvaise ligne aurait été nommée) → position de la ligne du document rendue par
  86-4a, dépendance bloquante sinon (AC-4 (i), Dépendances, test, mutation M7, C-4b-7). LOW : lignes citées périmées
  introduites par la P1 (`vat-method-label.ts:34` → `:31`, `vat-code-visibility.ts:57` → `:61`,
  `JournalEntryForm.svelte:1855` → `:1856`) ; manuel `8{,}1~\%` → `8,1~\%` (forme du manuel et des fiches sœurs) ;
  conditions d'affichage de la phrase du solde non dites ; coexistence de l'avis d'avoir avec la phrase de 85-5 AC-11
  (a) non dite ; homonymie des `C-4b-k` avec ceux de 85-4b (note en tête des choix). Reprises croisées appliquées :
  format des taux (C-0-21, « % » de catalogue). Lignes recontrôlées à la tête `688ea255d` (aucun fichier de
  `frontend/` changé depuis `8c7e02042`). Valeurs grepées dans la fiche : « correction de TVA », `tauxCourt`, `:34`,
  `:57`, `:1855`, `8{,}` — restes voulus (texte écarté cité dans AC-3 et C-4b-8, historique du Change Log).
  **Signal de splitting** déclaré : deux MEDIUM recyclés ; C-0-18, aucune sortie, la dérogation en deux temps tient
  (§ Règle de splitting). Statut laissé `drafted` (MEDIUM trouvés : une passe de plus).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée : la remédiation du commit `be4ddbdad`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 4 LOW (décompte avant remédiation), **tous remédiés**. MEDIUM : (1) **recyclé (remédiation M3 de la
  P2)** : « la position de la ligne du document » rendue par 86-4a n'est pas définie — l'avertissement est par groupe
  (86-3 C-3-3), une ligne de base d'écriture réunit toutes les lignes du document de même (compte, code) (86-4a AC-4), et
  un solde n'a pas de lignes → champ `documentLine` = première ligne du document source du groupe (facture soldée pour un
  solde), appel `vatWarningText({ ...w, line: w.documentLine }, [])` (AC-4 (i), Dépendances, test, M7, C-4b-7 précisé) ;
  (2) **recyclé (remédiation M2 de la P2)** : le formateur de taux offrait encore « un gabarit de catalogue dont le % est
  écrit dans la clé de chaque locale », ce que l'arbitrage C-0-24 interdit → `formatVatRate(d, locale)` seul (Dev Notes) ;
  (3) **reprise croisée de 86-3 P7 non appliquée (fiche d'origine)** : 86-4b déclarait `net-rate-method.ts` « neuf » alors
  que 86-3 (AC-14b, C-3-26) le crée avec `methodeAuTauxNet` → 86-4b y ajoute `auTauxNet` qui l'appelle, test étendu,
  Contexte, Dev Notes, T1, Dépendances, fichiers touchés. LOW : `data-testid` de l'avis non nommé
  (`vat-method-notice-{kind}`) ; `data-testid` et condition de nature de la phrase du solde non cités à 85-5 (relus à l'étape
  0, nom de repli `invoices-write-off-vat-note`, 85-5 AC-1) ; AC-3 réécrit lisiblement (phrase soudée) ; citation de la
  provenance `Article` renvoyée au test 6 de 86-4a. Lignes citées de la P2 relues au code (`vat-method-label.ts:31`,
  `vat-code-visibility.ts:61`, `JournalEntryForm.svelte:1856` et `:553`, `vat-entry-warnings.ts:40`, `product-helpers.ts:43`,
  `vat-code-select.ts:126-133` et `:168`, `vat-settings.api.ts:34`, `vat-settings.types.ts:58`, `WriteOffDialog.svelte:118`,
  `+page.svelte:106` et `:154`, `facturation.tex:230`) : justes. Valeurs grepées dans la fiche : « position de la ligne du
  document », `tauxCourt`, « catalogue dont », « neuf, testé », `net-rate-method` — restes voulus (historique, texte écarté
  cité). **Signal de splitting** : deux MEDIUM recyclés ; C-0-18, aucune sortie, dérogation en deux temps maintenue.
  Statut laissé `drafted` (MEDIUM trouvés : une passe de plus).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée : la remédiation du commit `f119fb46b`) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 1 LOW (décompte avant remédiation), **tous remédiés**. MEDIUM : (1) **recyclé (remédiation M1 de la
  P3)** : AC-4 (i), Dépendances, test et M7 attendaient de 86-4a un champ `documentLine`, et rendaient AC-4 (i)
  bloquante sans lui ; or 86-4a (validation P2, `cc6eede52`, AC-11 l. 233-238, C-4a-8) convertit `line` lui-même en
  position de document par la règle de 85-4a AC-6 (`85-4a-articles-factures-codes-serveur.md:242`) et ne rend aucun
  `documentLine` → l'écran recopie `line` tel quel, `vatWarningText(w, [], parId)` ; test et M7 réécrits (« Ligne 1 » pour
  `line = 1`, la conversion testée par 86-4a test 14) ; C-4b-7 annoté (nom `documentLine` retiré). (2) **recyclé
  (remédiation M1 de la P3)** : pour le solde, 86-4b nomme la ligne de la facture soldée, 86-4a C-4a-8 retire `line` →
  divergence déclarée, reprise demandée à 86-4a ; l'entrée du solde attend tant que `line` manque (aucun texte sans ligne,
  pas de second libellé) ; Dépendances et C-4b-7. LOW : l'appel prescrit omettait le résolveur `parId` de 86-3 AC-13
  (signature `vatWarningText(w, rangs, parId?)`, 86-3 l. 454) que la phrase suivante exige → ajouté. Vérifiés justes :
  `vat-entry-warnings.ts:40-46` et `fx-lines.ts:506-509` (`[]` → `null` → `w.line`), 86-3 AC-14b (l. 478-487,
  `methodeAuTauxNet(method: VatMethod | null | undefined)`), C-0-24 (registre l. 142-146), `product-helpers.ts:43`,
  `JournalEntryForm.svelte:1856` et `:553-557`, 85-5 AC-1 (l. 80, `corrects_vat`) et AC-11. Valeur grepée dans la fiche :
  `documentLine` — restes voulus (C-4b-7 annoté, historique du Change Log P3). **Signal de splitting** : deux MEDIUM
  recyclés (croisement avec la P2 de 86-4a) ; C-0-18, aucune sortie, dérogation en deux temps maintenue. Statut laissé
  `drafted` (MEDIUM trouvés : une passe de plus).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée : la remédiation du commit `4f6b94a5d`) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW (décompte avant remédiation), **tous remédiés**. LOW : (1) l'arbitrage **C-0-25** du registre
  (`10abb44ae`, écrit le même jour que la P4) tranche la divergence du solde que la P4 avait seulement « demandée » à
  86-4a : 86-4a rend `line` pour le solde ; AC-4 (i), Dépendances et C-4b-7 disaient encore « reprise demandée » et
  « l'entrée attend » → réécrits : l'écran recopie `line` aussi pour le solde, l'attente ne reste qu'une garde d'étape 0
  si `line` est encore absent. (2) reprise croisée (« tests qui figent un libellé fr-CH du sélecteur avec taux suivent
  l'espace insécable ») non encore appliquée à 86-4b → ajoutée aux tests de l'AC-2. Remédiation de la P4 vérifiée juste
  au code : `vat-entry-warnings.ts:40-46` (`sentIndexes` vide → `formIndexOfServerLine` rend `null` → `w.line` tel quel),
  `fx-lines.ts:506-509`, `JournalEntryForm.svelte:553` et `:1856`, `product-helpers.ts:43` (un paramètre, « 8.10% »), et aux
  fiches : 86-3 AC-13 (l. 454, `vatWarningText(w, rangs, parId?)`) et AC-14b, 85-4a AC-6 (l. 240-242, plus petite position
  des lignes chiffrées du code du groupe), 85-5 AC-1 (l. 80, `corrects_vat`), registre C-0-24 et C-0-25. Valeur grepée dans
  la fiche : `documentLine` (restes voulus : C-4b-7 annoté, Change Log P3 et P4), « reprise demandée » (restes voulus :
  historique P4). Aucun recyclage : les deux LOW viennent d'un arbitrage et d'une reprise postérieurs à la P4, non de sa
  remédiation. **Signal de splitting** : aucun nouveau ; C-0-18, aucune sortie, dérogation en deux temps maintenue. Aucun
  finding au-dessus de LOW : statut passé à `ready-for-dev`.

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.
