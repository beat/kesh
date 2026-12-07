# Story 84-6b : Les pièces du dépôt, l'écran

Status: drafted

*Epic 84 « Les décomptes TVA déposés » (TVA-4 de la conception). Fiche écrite le 2026-12-07 en mode non
interactif ; les choix sont écrits sous « Choix autonomes et questions produit » (C-6b-k, Q-6b-k), à reporter au
registre par l'orchestrateur. Story déjà découpée au kickoff (C-0-6) : le serveur est 84-6a, cette story est
l'écran seul. Les attentes envers les fiches sœurs sont à la section « Dépendances » et se recontrôlent à l'étape 0
(T0).*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie,
je veux **joindre au décompte TVA que je viens de déposer le XML envoyé et le PDF rendu par le portail de l'AFC,
voir et télécharger les pièces conservées, et confirmer la référence RF et le montant que Kesh me propose en lisant
ce PDF**,
afin que **chaque dépôt garde ses preuves dans Kesh pendant le délai légal, et que le paiement de la TVA parte avec
la bonne référence et le bon montant, confirmés par moi et non devinés par le logiciel**.

En tant qu'utilisateur en **Consultation**, je veux voir les pièces d'un dépôt et les télécharger, sans pouvoir en
ajouter ni confirmer un paiement.

## Contexte

- **Conception § 6.2** : chaque dépôt garde à part le XML envoyé, le PDF du portail (trois pages : données, partie
  paiement avec l'IBAN de l'AFC et la référence SCOR « RF… », formulaire) et toute autre pièce. Kesh **demande** la
  référence RF et le montant, que l'utilisateur confirme ; il peut les préremplir depuis le texte du PDF — **une
  proposition**. Aucune suppression (art. 70 al. 2-3 et 42 al. 6 LTVA : 10 ans, 20 ans pour les immeubles).
- **Principe de l'epic n° 5** et `CLAUDE.md` § « Un appariement automatique propose, il ne crée jamais » : ce que
  Kesh lit dans le PDF s'affiche **marqué « proposé »** et ne s'enregistre qu'au clic de confirmation.
- **Serveur (84-6a, fiche `84-6a-pieces-serveur.md`)** : `POST /api/v1/vat-returns/{id}/documents` (multipart
  `kind` + `file`, réponse `201`/`200 duplicate`, `xmlMatchesSnapshot`, `paymentProposal { status, rfReference,
  amount }`, `warnings`), `GET …/documents` (liste), `GET …/documents/{docId}` (octets, `Content-Disposition`, `410`
  si le fichier n'est plus la pièce), `PUT …/payment` (`{ rfReference, amount, version }`, réponse = détail du
  décompte + `warnings`). Pièces et paiement admis sur `filed`, `reopened`, `superseded` ; brouillon refusé
  (`409 VAT_RETURN_NOT_FILED`). Pas de route de suppression (C-6a-4). `PUT …/payment` fermé aux clés d'API, les
  rôles : écriture Comptable et Administrateur, lecture tout rôle.
- **Écran du dépôt (84-3b, sœur, pas encore écrite à la rédaction)** : le détail d'un décompte déposé, en lecture
  seule, dans la page `/vat` de 83-2b. Cette story **y ajoute deux panneaux** (pièces ; référence RF et montant) et
  ne crée aucune page.
- **Registre** : C-0-3 (comptabiliser et payer hors de l'epic : les pièces ne sont pas encore les justificatifs d'une
  écriture), C-0-5 (table propre), C-0-9 (`amount_due` reste `NULL` jusqu'à la confirmation : l'écran montre à part
  le montant calculé par Kesh, chiffres 500/510 de l'instantané).
- **Contrat de l'API** : inchangé par cette story (elle consomme 84-6a). `docs/api-external.md` n'est pas modifié ;
  T0 vérifie que la section de 84-6a décrit bien les champs que l'écran lit (Dépendances).

## Acceptance Criteria

### Place et état

1. **AC-1 — Deux panneaux sur le détail d'un décompte non brouillon.** Sur le détail d'un décompte (vue de 84-3b),
   quand `status` ∈ {`filed`, `reopened`, `superseded`}, la vue rend, sous le formulaire figé, le panneau
   **Pièces du dépôt** (`VatReturnDocumentsPanel.svelte`, `data-testid="vat-return-documents"`) puis le panneau
   **Paiement** (`VatReturnPaymentPanel.svelte`, `data-testid="vat-return-payment"`). Pour un brouillon (`draft`),
   aucun des deux : une phrase `vat-returns-documents-after-filing` (« Les pièces et la référence de paiement se
   joignent une fois le décompte déposé. »). Le même composant sert la lecture d'une version remplacée (84-4b) sans
   autre code. Vitest : rendus pour les quatre statuts.
2. **AC-2 — Lecture à l'ouverture, sans course.** Le panneau des pièces lit `GET …/documents` au montage et après
   chaque ajout réussi ; une réponse arrivée pour un décompte précédent (l'utilisateur a changé de période ou de
   version en vol) est ignorée (numéro de lecture, patron `openSeq` de `reports/EntryDocuments.svelte:50-66`).
   États : chargement (`role="status"`), erreur (`role="alert"`, `errorMessageOf`), liste vide
   (`vat-returns-documents-none`, « Aucune pièce jointe pour ce dépôt. »), liste. Vitest : les quatre états et la
   réponse périmée ignorée.

### La liste des pièces

3. **AC-3 — Colonnes.** Un tableau (`$lib/components/ui/table`), une ligne par pièce dans l'ordre de la réponse
   (`uploadedAt` puis `id`, tri du serveur, non retrié) : **genre** (libellé de `VAT_RETURN_DOCUMENT_KIND_LABELS` :
   « XML envoyé », « PDF du portail », « Autre pièce »), **nom** (`originalFilename`, texte échappé, aucun `@html`),
   **taille** (`formatBackupSize`, `admin-backup/backup-format.ts:13`, locale de l'interface), **date**
   (`formatInstant(…, 'dateHeure', locale)`, `reports/reports.api.ts:288`, heure de Zurich), **auteur**
   (`uploadedBy.username`), **empreinte** abrégée aux **12 premiers caractères** suivis de « … », l'empreinte
   entière en `title` et dans le libellé accessible, et le bouton **Télécharger**. Vitest : chaque colonne, nom
   accentué et nom contenant `<b>` rendus en texte.
4. **AC-4 — Le XML envoyé qui n'est pas celui de l'instantané.** Pour une pièce `xml_sent` dont
   `xmlMatchesSnapshot === false`, la ligne porte un avertissement visible (icône et texte
   `vat-returns-documents-xml-differs`, « Ce XML n'est pas celui que Kesh a figé au dépôt : vérifiez que c'est bien
   le fichier envoyé. »), avec la couleur d'avertissement de Kesh (jeton existant, pas de couleur en dur) ;
   `true` : une mention discrète `vat-returns-documents-xml-matches` (« Identique au XML du dépôt ») ; `null` :
   rien. Ce n'est **jamais** un refus ni un blocage. Vitest : les trois valeurs.
5. **AC-5 — Aucune suppression, et pourquoi.** Aucun bouton, menu ni geste de suppression d'une pièce (Vitest :
   aucun élément dont le nom accessible ou le `data-testid` contient « supprimer », `delete`, `remove` dans le
   panneau). Sous la liste, une note permanente `vat-returns-documents-retention` : « Les pièces d'un dépôt ne se
   suppriment pas : la loi impose de les conserver dix ans (vingt pour les immeubles, art. 70 LTVA). Une pièce jointe
   par erreur reste ; joignez la bonne à côté. »
6. **AC-6 — Téléchargement.** Le bouton lit `GET …/documents/{docId}` par `apiClient.getBlob`
   (`shared/utils/api-client.ts:655`, jeton et renouvellement compris), puis `triggerDownload` avec le nom de
   `parseContentDispositionFilename` et, à défaut, `originalFilename` (`shared/utils/download.ts:26`, `:65` — aucune
   huitième copie). Pendant la lecture, le bouton est inactif. Refus : `410 VAT_RETURN_DOCUMENT_GONE` → message
   `vat-returns-documents-gone` (« Le fichier de cette pièce n'est plus celui qui a été conservé : restaurez la
   sauvegarde complète ou prévenez l'administrateur. »), toute autre erreur par `errorMessageOf`, affichés par
   `notifyError`. Vitest : nom tiré de l'en-tête, repli sur le nom d'origine, `410`, bouton inactif pendant la
   lecture.

### Ajouter une pièce

7. **AC-7 — Le formulaire d'ajout (Comptable et Administrateur).** Un choix du **genre** (trois boutons radio,
   `xml_sent`, `portal_pdf`, `other`, libellés de l'AC-3, aucun présélectionné tant qu'aucune pièce n'existe ; puis
   présélection du premier genre que le décompte n'a pas encore, dans l'ordre `xml_sent`, `portal_pdf`, `other`),
   une zone de dépôt ou de choix de fichier (patron `bank-import/BankImportUpload.svelte:403-437` : zone cliquable,
   touche Entrée ou Espace, glisser-déposer, `<input type="file" class="hidden">`,
   `data-testid="vat-return-documents-file-input"`), et le bouton **Joindre**, inactif tant qu'un genre et un
   fichier ne sont pas choisis ou qu'un envoi est en cours. `accept` suit le genre (`.xml,application/xml,text/xml` ;
   `.pdf,application/pdf` ; `.pdf,.png,.jpg,.jpeg,.xml`) : une aide, non un contrôle (C-6b-3).
8. **AC-8 — Contrôle de taille et de vide côté écran.** Avant tout envoi : un fichier de **0 octet** →
   `vat-returns-documents-empty-file` ; un fichier de plus de `VAT_DOCUMENT_MAX_BYTES` (10 Mio = 10 × 1 048 576
   octets, constante exportée de `vat-return-documents.ts`) → `vat-returns-documents-too-large` (« Ce fichier
   dépasse { $max } : Kesh n'accepte pas de pièce plus grande. », `$max` = `formatBackupSize(VAT_DOCUMENT_MAX_BYTES)`) ;
   aucun appel réseau dans les deux cas. **Exactement** la borne : envoyé. Une garde Vitest lit la constante du
   serveur dans la source Rust de 84-6a (chemin recontrôlé à T0) et exige l'égalité (une borne qui dérive d'un côté
   rougit). Vitest : 0 octet, borne, borne + 1 (aucun `fetch`).
9. **AC-9 — L'envoi.** `apiClient.postFormData` (`api-client.ts:682`) sur `/api/v1/vat-returns/{id}/documents`,
   `FormData` à deux champs `kind` et `file` (nom d'origine conservé), rien d'autre. Réponse :
   - `201` → notification `vat-returns-documents-added` (« Pièce jointe. »), liste relue, formulaire remis à zéro
     (fichier vidé, `input.value = ''` pour pouvoir rejoindre le même fichier) ;
   - `200` avec `duplicate: true` → notification d'information `vat-returns-documents-duplicate` (« Cette pièce est
     déjà jointe à ce dépôt. »), liste relue, aucune erreur ;
   - `xmlMatchesSnapshot === false` (genre `xml_sent`) → en plus, l'avertissement de l'AC-4 en notification
     (`notifyWarning`) ;
   - `paymentProposal` présent (genre `portal_pdf`) → transmis au panneau Paiement (AC-12).
   Vitest : forme exacte du `FormData`, les deux réponses, l'avertissement, la transmission de la proposition.
10. **AC-10 — Les refus du serveur, traduits et placés.** Le texte affiché est celui du serveur
    (`errorMessageOf`, déjà traduit dans la locale), **placé sous le formulaire d'ajout** (`role="alert"`) et non en
    simple notification ; le formulaire garde le genre et le fichier choisis. Codes connus et comportement :
    `413 VAT_DOCUMENT_TOO_LARGE` et `400 VAT_DOCUMENT_INVALID_TYPE` (le fichier ne correspond pas au genre — le
    message du serveur le dit, et l'écran ajoute `vat-returns-documents-invalid-type-hint` : « Vérifiez le genre
    choisi : un PDF du portail doit être un PDF, un XML envoyé un fichier XML. ») ; `409 VAT_RETURN_NOT_FILED`
    (le décompte a changé entre-temps) → le détail du décompte est relu (rappel `onStale` de la vue, Dépendances
    84-3b) ; `400 VALIDATION_ERROR`, `404`, réseau → message tel quel. Vitest : chaque code, formulaire conservé,
    `onStale` appelé pour `VAT_RETURN_NOT_FILED`.

### Référence RF et montant

11. **AC-11 — Ce que le panneau montre.** Le panneau Paiement affiche :
    - le **montant calculé par Kesh** (lecture : le montant attendu de l'instantané, chiffre 500 positif ou 510
      négatif, lu par l'accesseur que 84-3a/84-6a exposent — Dépendances), libellé
      `vat-returns-payment-expected` (« Montant du décompte calculé par Kesh ») et son sens (« à payer à l'AFC » /
      « remboursement de l'AFC ») ;
    - l'**état confirmé** : `rfReference` affichée groupée par quatre (`RF18 5390 0754 7034`) et `amountDue` en
      montant suisse avec son sens, ou `vat-returns-payment-not-confirmed` (« Référence et montant pas encore
      confirmés. ») quand les deux sont nuls ;
    - pour Comptable et Administrateur, le formulaire de l'AC-13 ; pour Consultation, rien d'autre.
    Si `settlementEntryId` n'est pas nul, le formulaire est remplacé par `vat-returns-payment-locked` (« L'écriture de
    décompte est passée : la référence et le montant ne se modifient plus. »).
12. **AC-12 — La proposition, marquée et jamais enregistrée seule.** Quand l'ajout d'un `portal_pdf` rend
    `paymentProposal` :
    - `status` → un message d'état : `found` (« Kesh a lu une référence et un montant dans le PDF : vérifiez-les puis
      confirmez. »), `partial` (« Kesh n'a lu qu'une partie : complétez puis confirmez. »), `not_found` (« Kesh n'a
      trouvé ni référence ni montant dans ce PDF : saisissez-les. »), `unreadable` (« Kesh n'a pas pu lire le texte
      de ce PDF : saisissez la référence et le montant. ») — clés `vat-returns-payment-proposal-<status>` (table
      exportée `VAT_PAYMENT_PROPOSAL_LABELS`) ;
    - chaque valeur proposée (`rfReference`, `amount`) **préremplit** son champ seulement si le champ est vide et non
      touché par l'utilisateur ; sinon, elle s'affiche à côté du champ (« Proposé : … ») avec un bouton **Reprendre**
      (C-6b-5) ;
    - un champ prérempli porte le badge **« proposé »** (`vat-returns-payment-proposed`, `data-testid`
      `vat-return-payment-rf-proposed` et `…-amount-proposed`) **tant que l'utilisateur ne l'a ni modifié ni
      confirmé** ; modifier la valeur retire le badge ;
    - **aucune requête** n'est envoyée par la proposition : seul le bouton **Confirmer** écrit (Vitest : après la
      proposition, aucun appel `PUT` ; mutation 1).
    La proposition vit dans l'état du panneau : quitter la vue l'oublie (C-6b-6) ; le PDF reste joint et la saisie
    se fait à la main.
13. **AC-13 — Saisir, corriger, confirmer.** Champs : **référence RF** (texte, facultative) et **montant** (texte,
    obligatoire) avec un **sens** (deux boutons radio « À payer à l'AFC » / « Remboursement de l'AFC », présélection
    du sens du montant attendu, ou de `amountDue` s'il est confirmé). Préremplissage initial depuis l'état confirmé.
    - Référence : blancs retirés (`stripPaymentBlanks`, `shared/utils/iban.ts:38`), majuscules ; contrôle **côté
      écran** de la forme et de la clé ISO 11649 (fonction pure `checkCreditorReference` de
      `vat-return-payment.ts`, même calcul que le serveur : `RF` + deux chiffres + 1 à 21 `[A-Z0-9]`, mod 97 = 1)
      → `vat-returns-payment-rf-format` ou `vat-returns-payment-rf-checksum` sous le champ, bouton Confirmer
      inactif ; le serveur reste l'autorité (`400 VAT_RF_REFERENCE_INVALID` affiché sous le champ s'il arrive).
    - Montant : lu par `readCentimesEntry` (`journal-entries/amount-entry-centimes.ts:31` : « 1'234.50 » clair,
      « 1.234 » ambigu, au plus deux décimales), sans signe saisi ; le signe vient du sens (remboursement → négatif) ;
      ambigu ou illisible → message de `centimesEntryProblem` sous le champ, Confirmer inactif.
    - **Confirmer** envoie `PUT …/payment` `{ rfReference: string | null, amount: "<signé, 2 décimales>", version }`
      (`version` du décompte affiché). Succès → le détail rendu remplace celui de la vue (rappel `onUpdated`,
      Dépendances 84-3b), badges « proposé » retirés, notification `vat-returns-payment-confirmed`.
    - Avertissements de la réponse (`warnings`), affichés **dans le panneau** (non bloquants), textes de l'écran
      (table exportée `VAT_PAYMENT_WARNING_LABELS`, repli sur le `message` du serveur pour un code inconnu) :
      `VAT_PAYMENT_AMOUNT_DIFFERS` (« Le montant confirmé ({ $confirmed }) diffère du montant calculé par Kesh
      ({ $expected }). C'est permis si l'AFC l'a corrigé. ») ; `VAT_PAYMENT_RF_MISSING` (« Aucune référence RF pour un
      montant à payer : le paiement devra la porter. »).
    - Refus : `409 OPTIMISTIC_LOCK_CONFLICT` → `vat-returns-payment-stale` (« Ce décompte a été modifié entre-temps :
      il vient d'être relu. ») et `onStale` ; `409 VAT_RETURN_PAYMENT_LOCKED` → message du serveur et `onStale` ;
      `409 VAT_RETURN_NOT_FILED`, `400` → message du serveur sous le formulaire ; saisie conservée.
    Vitest : corps exact (signe, deux décimales, `null` pour une RF vide, `version`), chaque refus, chaque
    avertissement avec ses variables, Confirmer inactif sur RF ou montant invalides.

### Transverses

14. **AC-14 — RBAC à l'écran.** `canWriteVatReturnDocuments(role)` = `Admin` ou `Comptable` (réemployer la fonction
    d'accès de 84-3b si elle existe ; sinon une seule fonction dans `vat-return-documents.ts`, aucune neuvième copie
    en ligne). Consultation : liste et téléchargement seulement, ni formulaire d'ajout ni formulaire de paiement ni
    bouton « Reprendre ». Le serveur reste l'autorité (`403` affiché par `errorMessageOf` s'il arrive). Vitest :
    trois rôles. E2E : un utilisateur Consultation ne voit pas le formulaire d'ajout (test 4).
15. **AC-15 — Multi-société.** Aucun identifiant de société dans les appels : la société est celle de la session.
    Après un changement de société, la vue de 84-3b est relue et les panneaux avec elle (aucun cache propre). Un
    `404` (décompte d'une autre société, URL recopiée) → message d'erreur du panneau, sans plantage.
16. **AC-16 — i18n, quatre locales.** Toutes les clés neuves `vat-returns-documents-*` et `vat-returns-payment-*`
    (préfixe du dossier `vat-returns/`, règle `frontend/scripts/lint-i18n-ownership.js:157-176`) dans
    `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, bloc `# Story 84-6b` ; les trois tables exportées
    (`VAT_RETURN_DOCUMENT_KIND_LABELS`, `VAT_PAYMENT_PROPOSAL_LABELS`, `VAT_PAYMENT_WARNING_LABELS`) inscrites à
    `MOTIFS_DYNAMIQUES` de `frontend/src/lib/shared/i18n-keys.test.ts` (`:1689`, patron
    `imported-supplier-invoices/error-label.ts`) ; `sitesTotal` (`:1606`) **recompté par la garde** et annoté.
    Allemand, italien, anglais : traductions réelles, non des copies françaises (garde existante).
17. **AC-17 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** Dans la section des décomptes déposés de 84-3b (sous
    `sec:decompte-tva`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:521`, ou la section que 84-3b
    aura créée), une sous-section **« Conserver les pièces du dépôt »** (label `sec:pieces-depot-tva`) : quoi joindre
    après le dépôt sur le portail (le XML envoyé, le PDF du portail, toute autre pièce), comment (genre, fichier,
    Joindre ; taille maximale ; type contrôlé par le contenu), l'avertissement d'un XML différent, le
    téléchargement, l'absence de suppression et son motif légal ; et **« La référence RF et le montant »** : ce que
    Kesh propose en lisant le PDF, le badge « proposé », la confirmation obligatoire, le sens (paiement ou
    remboursement), les avertissements, le verrou après l'écriture de décompte (story à venir). Fusionner avec le
    texte serveur de 84-6a AC-22 (aucun doublon : une seule description, l'écran la complète). Le PDF est contrôlé
    à la release, non ici.
18. **AC-18 — Captures (thème clair), hors dépôt**, sous `kesh-gate-logs/epic-tva/epic-84/e846b/captures/`, sur une
    base de démonstration jetable : (a) brouillon (phrase de l'AC-1) ; (b) déposé sans pièce (liste vide, formulaire
    d'ajout, paiement non confirmé) ; (c) genre choisi, fichier sélectionné ; (d) refus de taille côté écran ; (e)
    refus de type du serveur ; (f) liste avec un XML identique et un XML différent (avertissement) et un PDF ;
    (g) proposition `found` (badges « proposé ») ; (h) proposition `unreadable` (saisie manuelle) ; (i) valeur
    proposée à côté d'un champ déjà rempli (« Reprendre ») ; (j) RF à clé fausse ; (k) confirmé avec
    l'avertissement de montant différent ; (l) paiement verrouillé (`settlementEntryId` posé en base de
    démonstration) ; (m) Consultation. Jointes au Dev Agent Record et au prompt de revue.

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle des Dépendances)**, lignes lues citées au Change Log : forme livrée des réponses
  de 84-6a (`VatReturnDocument`, `paymentProposal`, `warnings`, `duplicate`, codes), chemin et nom de la constante
  `VAT_DOCUMENT_MAX_BYTES`, accesseur du montant attendu, dossier et composants de 84-3b (vue du détail, rappels
  `onUpdated`/`onStale`, fonction d'accès, helper E2E), section du manuel de 84-3b, section `api-external.md` de
  84-6a. Toute divergence : adapter cette fiche au Change Log, sans toucher au serveur.
- [ ] **T1 — Tests d'abord** (Vitest, rouges sans le code) : `vat-return-documents.test.ts`,
  `vat-return-payment.test.ts`, `VatReturnDocumentsPanel.test.ts`, `VatReturnPaymentPanel.test.ts` (AC-1 à AC-16).
- [ ] **T2 — Types et appels** (`vat-returns/vat-return-documents.types.ts`, `vat-return-documents.api.ts`) :
  `listVatReturnDocuments`, `addVatReturnDocument`, `downloadVatReturnDocument`, `confirmVatReturnPayment` ; types
  `VatReturnDocument`, `VatReturnDocumentKind`, `PaymentProposal`, `PaymentProposalStatus`, `VatReturnWarning`.
  (AC-6, AC-9, AC-13)
- [ ] **T3 — Règles pures** : `vat-return-documents.ts` (constante, `checkDocumentFile`, `shortHash`,
  `defaultKind`, `acceptFor`, tables de libellés, `canWriteVatReturnDocuments` si 84-3b n'en a pas) ;
  `vat-return-payment.ts` (`checkCreditorReference`, `formatCreditorReference`, `paymentAmountForServer(reading,
  sense)`, `senseOf(amount)`, `applyProposal(form, proposal)`, tables). (AC-8, AC-12, AC-13)
- [ ] **T4 — Composants** `VatReturnDocumentsPanel.svelte`, `VatReturnPaymentPanel.svelte` ; insertion dans la vue
  du détail de 84-3b (une ligne par panneau, props `vatReturn`, `onUpdated`, `onStale`, `onProposal`/`proposal`).
  (AC-1 à AC-15)
- [ ] **T5 — i18n** quatre locales, `MOTIFS_DYNAMIQUES`, `sitesTotal` recompté (AC-16).
- [ ] **T6 — E2E** `frontend/tests/e2e/vat-return-documents.spec.ts` (ci-dessous).
- [ ] **T7 — Manuel** (AC-17).
- [ ] **T8 — Captures** (AC-18).
- [ ] **T9 — Mutations** jouées et consignées (rouge constaté, code rétabli).
- [ ] **T10 — Gates** au dernier commit de code : `front.sh 6b final` (check, lint-i18n-ownership, test:unit,
  build) et `place.sh 2 e2e.sh 6b final <port> vat-return-documents.spec.ts` (port du backend E2E de la place, consignes) (+ les specs de 84-3b touchées par
  l'insertion). Aucun fichier Rust : la nextest n'est pas exigée par cette story ; la déclarer « non lancée ». Ne
  déclarer que ce qui a tourné, avec ses chiffres.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Vitest — règles pures**
- `checkDocumentFile` : 0 octet → `empty` ; `VAT_DOCUMENT_MAX_BYTES` → `ok` ; `+1` → `tooLarge`.
- garde de borne : lit la source Rust de la constante serveur (chemin de T0) et compare à
  `VAT_DOCUMENT_MAX_BYTES`.
- `shortHash` : 64 caractères → 12 + « … » ; chaîne plus courte rendue telle quelle.
- `defaultKind` : aucune pièce → `null` ; XML présent → `portal_pdf` ; XML et PDF → `other`.
- `checkCreditorReference` : `RF18539007547034` valide ; `RF18 5390 0754 7034` et minuscules valides après
  normalisation ; clé fausse `RF19539007547034` → `checksum` ; `RF1`, 26 caractères, `XX18…`, caractère non ASCII →
  `format` ; vide → `empty` (admis : RF facultative).
- `formatCreditorReference` : groupes de quatre.
- `paymentAmountForServer` : « 1'234.5 », paiement → `"1234.50"` ; remboursement → `"-1234.50"` ; « 0 » →
  `"0.00"` (sens indifférent).
- `applyProposal` : champ vide non touché → prérempli et marqué proposé ; champ touché → valeur proposée à côté,
  champ inchangé ; proposition `null` → rien ; montant négatif proposé → sens remboursement.

**Vitest — composants** (`@testing-library/svelte`, `fetch` simulé)
- AC-1 quatre statuts ; AC-2 états et réponse périmée ; AC-3 colonnes et échappement ; AC-4 trois valeurs ;
  AC-5 aucune action de suppression ; AC-6 téléchargement (nom, repli, `410`) ; AC-7 bouton inactif ; AC-8 aucun
  appel au-dessus de la borne ; AC-9 `FormData` exact et réponses ; AC-10 refus placés, `onStale` ; AC-11 état
  confirmé, verrou ; AC-12 badges, aucun `PUT` après proposition, « Reprendre » ; AC-13 corps exact, refus,
  avertissements ; AC-14 trois rôles.

**E2E Playwright** (`vat-return-documents.spec.ts`, neuf ; décompte déposé préparé par l'API — helper de 84-3b,
sinon `helpers/vat-returns.ts` neuf : année réglée, une écriture codée dans une période passée, `POST
/api/v1/vat-returns`, `POST …/file`)
1. **Ajouter le PDF du portail** : sur le détail du décompte déposé, choisir « PDF du portail », `setInputFiles` d'un
   PDF synthétique produit dans le test (octets `%PDF-1.4…`, aucune pièce réelle), Joindre → la ligne apparaît (genre,
   nom, taille, auteur, empreinte abrégée) ; relu par l'API `GET …/documents` : une pièce, même `sha256` que le
   tampon.
2. **Confirmer la référence proposée** : la réponse du `POST` est **réelle** (pièce écrite) et seule sa
   `paymentProposal` est remplacée par `route.fetch()` + `route.fulfill` (patron
   `credit-note-unknown-outcome.spec.ts:62-78`) par `{ status: "found", rfReference: "RF18539007547034", amount:
   <montant attendu> }` : l'hôte E2E n'a pas pdfium (C-6b-7). Badges « proposé » visibles ; **aucun** `PUT` émis
   avant le clic (écoute des requêtes) ; Confirmer → `GET /api/v1/vat-returns/{id}` rend `rfReference` =
   `RF18539007547034` et `amountDue` égal ; badges retirés. Puis le même parcours sans remplacement : `status`
   réel (`unreadable` sans pdfium) → message de saisie manuelle.
3. **Télécharger** : `page.waitForEvent('download')` sur le bouton de la pièce ; nom suggéré = nom d'origine ;
   octets = tampon envoyé.
4. **Consultation** (`createUser(page, 'Consultation')`) : la liste et Télécharger visibles, ni formulaire d'ajout
   ni Confirmer.
5. **XML différent** : télécharger par l'API le XML de l'instantané (`GET …/xml`), le joindre en « XML envoyé » →
   mention « identique » ; le même avec un octet changé → avertissement visible sur la ligne.

## Mutations prescrites (chacune doit faire rougir au moins un test, relevé au Change Log)

1. Le panneau envoie `PUT …/payment` dès qu'une proposition `found` arrive → Vitest AC-12 et E2E 2.
2. Le badge « proposé » reste après une modification du champ → Vitest AC-12.
3. La proposition écrase un champ déjà saisi → Vitest `applyProposal` et AC-12.
4. Contrôle de taille en `>=` au lieu de `>` → Vitest borne exacte.
5. Le signe du montant ignore le sens « remboursement » → Vitest `paymentAmountForServer` et corps du `PUT`.
6. `xmlMatchesSnapshot === false` non signalé → Vitest AC-4 et E2E 5.
7. Le formulaire d'ajout visible pour Consultation → Vitest AC-14 et E2E 4.
8. Un bouton de suppression ajouté → Vitest AC-5.
9. Réponse périmée non ignorée → Vitest AC-2.
10. `checkCreditorReference` qui accepte un reste 0 → vecteur de clé fausse.

## Dev Notes

### État du code lu (worktree, branche `epic/tva-4-depots`, tête `680a8a9b3`)

- **Aucun écran de TVA déposée n'existe encore** : `frontend/src/routes/(app)/` n'a pas de `vat/` (83-2b le crée),
  aucun fichier ne cite `vat-returns`. Cette story s'insère dans la vue de 84-3b.
- **Envoi de fichier** : `shared/utils/api-client.ts:682` `postFormData` (le navigateur pose le `Content-Type`
  multipart, `:276-280`) ; `bank-import/bank-import.api.ts:60-79` (construction du `FormData`) ;
  `bank-import/BankImportUpload.svelte:403-437` (zone de dépôt accessible, input caché) ; contrôle de taille côté
  écran : `supplier-invoices/SupplierInvoiceForm.svelte:467` (15 Mo, notification) — ici le refus s'affiche sous le
  formulaire (AC-10), pas en simple notification.
- **Téléchargement** : `shared/utils/download.ts:26` `parseContentDispositionFilename`, `:65` `triggerDownload` —
  l'en-tête du fichier interdit une huitième copie ; `apiClient.getBlob` `api-client.ts:655` ; patron
  `payment-batches/payment-batches.api.ts:72-76`.
- **Justificatifs d'une écriture (Epic 55)** : `reports/EntryDocuments.svelte` (dialogue, numéro d'ouverture
  `openSeq` `:50-66` contre les réponses périmées, états chargement/erreur/vide) et `EntryDocumentsViewer.svelte`.
  Cette story n'affiche pas d'aperçu intégré (C-6b-4) et ne branche pas les pièces sur les justificatifs d'une
  écriture (C-0-3).
- **Erreurs** : `shared/utils/error-message.ts:59` `errorMessageOf` (message serveur traduit, repli générique) ;
  `shared/utils/notify.ts:33-58` ; carte de codes exportée et gardée : `imported-supplier-invoices/error-label.ts`.
- **Formats** : `admin-backup/backup-format.ts:13` `formatBackupSize` ; `reports/reports.api.ts:288`
  `formatInstant` (Zurich) ; montant au centime `journal-entries/amount-entry-centimes.ts:31-46` (non signé : le
  sens fournit le signe) ; blancs de paiement `shared/utils/iban.ts:38` `stripPaymentBlanks`.
- **Rôles** : `authState.currentUser?.role` (`app/stores/auth.svelte.ts:127`) ; la règle « Admin ou Comptable » est
  déjà copiée huit fois (`line-attributes-offer.ts:73`, `exchange-rates-access.ts:16`, `accounts/freeze.ts:31`…) :
  ne pas en ajouter une neuvième en ligne (AC-14).
- **i18n** : catalogues partagés front et serveur `crates/kesh-i18n/locales/*/messages.ftl` ; propriété des clés
  par préfixe de dossier (`lint-i18n-ownership.js:157`, `:176`) ; `i18n-keys.test.ts:1606` `sitesTotal` = 4798 à la
  tête lue, `:1689` `MOTIFS_DYNAMIQUES`.
- **E2E** : `helpers/test-state.ts:174` `authedApiContext`, `helpers/api-fixtures.ts:37` `createUser` ;
  `setInputFiles` avec tampon `backup-restore-new-install.spec.ts:329-333` ; `route.fetch` puis `fulfill`
  `credit-note-unknown-outcome.spec.ts:62-78` ; nettoyage TVA `helpers/vat-settings.ts:8` `retirerInscriptions`.
  ⚠️ Un décompte déposé gèle ses écritures et ne se supprime pas : la spec travaille sur une année passée qui lui
  est propre et ne compte pas pouvoir nettoyer le dépôt (`retirerInscriptions` échouera si un dépôt bloque la
  suppression de l'année : choisir une année que les autres specs n'emploient pas, et l'écrire en tête de spec).
- **Manuel** : `rapports-comptables.tex:521` `sec:decompte-tva` (texte d'avant l'Epic 83, récrit par 83-6 et
  84-3b).

### Ce qui doit être préservé

- La vue du détail de 84-3b et ses tests : l'insertion ne change ni ses données ni ses rappels.
- `download.ts`, `api-client.ts`, `amount-entry-centimes.ts` inchangés (consommés, non modifiés).
- Les gardes i18n (`lint-i18n-ownership`, `i18n-keys.test.ts`) vertes après recompte.

### Inventaire des sites qui écrivent (classe : « l'écran n'écrit le paiement qu'au clic »)

Ensemble clos des appels mutants de `frontend/src/lib/features/vat-returns/` posés par cette story :
`addVatReturnDocument` (bouton Joindre) et `confirmVatReturnPayment` (bouton Confirmer). Aucun autre `post`, `put`,
`patch`, `delete` vers `…/documents` ou `…/payment`. Garde Vitest : lit les sources du dossier et compte les appels
à `confirmVatReturnPayment` (un seul site d'appel, dans le gestionnaire du bouton) et l'absence de tout
`apiClient.delete` vers `/documents`. Angle mort assumé : un appel construit dynamiquement (chaîne calculée) ; contrôlé
en revue.

### Sécurité

- Noms de fichiers et valeurs lues du PDF rendus en texte (aucun `@html` : `grep -rn '@html'
  frontend/src/lib/features/vat-returns` vide au Dev Agent Record).
- Téléchargement en fichier (jamais ouvert dans l'origine de Kesh) ; aucune URL objet conservée.
- La proposition n'est jamais crue : confirmation explicite, contrôle de la RF côté écran et côté serveur.

### Pas de dérogation à la règle de splitting

Modules touchés : `frontend/src/lib/features/vat-returns/` (neuf ou de 84-3b), une ligne dans la vue de 84-3b,
les catalogues `kesh-i18n` (quatre), `i18n-keys.test.ts`, une spec E2E et son helper, un chapitre du manuel : cinq
au plus, aucun crate Rust. Pas de découpage.

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **84-6a** (serveur) — attendu exactement :
  - `POST /api/v1/vat-returns/{id}/documents` multipart `kind` (`xml_sent|portal_pdf|other`) + `file` ; réponse
    `201` ou `200` : `{ document: VatReturnDocument, duplicate: boolean, xmlMatchesSnapshot?: boolean | null,
    paymentProposal?: { status: "found"|"partial"|"not_found"|"unreadable", rfReference: string | null, amount:
    string | null }, warnings: [{ code, message }] }` (si la pièce est à plat dans la réponse plutôt que sous
    `document`, T0 adapte les types) ;
  - `GET …/documents` : tableau (ou `{ items }`) de `{ id, kind, originalFilename, mimeType, sizeBytes, sha256,
    uploadedAt, uploadedBy: { id, username }, xmlMatchesSnapshot? }` trié par le serveur ;
  - `GET …/documents/{docId}` : octets, `Content-Disposition` avec `filename*`, `410 VAT_RETURN_DOCUMENT_GONE` ;
  - `PUT …/payment` `{ rfReference, amount, version }` → `{ …détail du décompte (forme de GET /{id}),
    warnings }` ; codes `VAT_RF_REFERENCE_INVALID` (`details.reason`), `VAT_RETURN_NOT_FILED`,
    `VAT_RETURN_PAYMENT_LOCKED`, `OPTIMISTIC_LOCK_CONFLICT` ; avertissements `VAT_PAYMENT_AMOUNT_DIFFERS`
    (`details: { expected, confirmed }`, chaînes décimales signées) et `VAT_PAYMENT_RF_MISSING` ; si
    `VAT_PAYMENT_AMOUNT_DIFFERS` n'expose pas `details` dans `warnings`, l'écran prend `expected` de l'AC-11 et
    `confirmed` du corps envoyé ;
  - codes `VAT_DOCUMENT_TOO_LARGE` (`413`), `VAT_DOCUMENT_INVALID_TYPE` (`400`, `details.detected`) ;
  - constante `VAT_DOCUMENT_MAX_BYTES` = 10 Mio dans une source Rust lisible par la garde (AC-8) ;
  - messages d'erreur serveur dans les quatre locales (l'écran les affiche tels quels).
- **84-3a / 84-1** — le détail `GET /api/v1/vat-returns/{id}` porte `status`, `rfReference`, `amountDue`,
  `settlementEntryId`, `version`, `figures` ; un **montant attendu** lisible par l'écran : soit un champ du détail
  (`expectedAmount`, recommandé, calculé par l'accesseur que 84-6a AC-14 attend), soit les chiffres 500/510 de
  `figures` lus par le code de chiffre exporté par 83-2b (`vat-form-labels.ts`, constantes nommées, jamais un
  numéro en dur dans la vue). `amountDue` est `null` tant que rien n'est confirmé (C-0-9).
- **84-3b** (écran du dépôt) — la vue du détail d'un décompte (dossier attendu `frontend/src/lib/features/
  vat-returns/`, sinon celui de 84-3b et le préfixe de clés suit) qui expose un emplacement pour les deux panneaux et
  deux rappels : `onUpdated(vatReturn)` (remplace le décompte affiché) et `onStale()` (relit le détail) ; une
  fonction d'accès « peut écrire » réemployable ; un helper E2E qui prépare un décompte déposé (sinon T6 l'écrit) ;
  la section du manuel des décomptes déposés.
- **84-4a / 84-4b** — statuts `reopened` et `superseded` ; 84-4b réemploie les panneaux pour une version passée sans
  les modifier.
- **Epic 83** — 83-2b (page `/vat`, `vat-form-labels.ts` et ses constantes de chiffres) ; 83-5b (le XML de
  l'instantané servi, pour l'E2E 5 via `GET …/xml` de 84-3a). Aucune autre attente.

### Project Structure Notes

- Neufs : `frontend/src/lib/features/vat-returns/{VatReturnDocumentsPanel.svelte, VatReturnPaymentPanel.svelte,
  vat-return-documents.ts, vat-return-documents.types.ts, vat-return-documents.api.ts, vat-return-payment.ts}` et
  leurs `.test.ts` ; `frontend/tests/e2e/vat-return-documents.spec.ts` ; éventuellement
  `frontend/tests/e2e/helpers/vat-returns.ts`.
- Modifiés : la vue du détail de 84-3b (insertion), `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`,
  `frontend/src/lib/shared/i18n-keys.test.ts`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (ou le
  fichier de la section de 84-3b).
- Aucun fichier Rust, aucune migration, aucun `CHANGELOG.md`, aucun PDF, `docs/api-external.md` inchangé.

### References

- Conception finale § 0 (principes), § 6.2, § 12 TVA-4.2 ; `droit-tva.md` § 6 et § 8.
- Fichier d'epic (noms partagés, ligne 84-6b) ; registre (C-0-3, C-0-5, C-0-9, C-0-10).
- Fiche `84-6a-pieces-serveur.md` (AC-1 à AC-22, C-6a-1 à C-6a-13).
- `CLAUDE.md` § « Un appariement automatique propose, il ne crée jamais », § Recette visuelle, § E2E.

## Notes de version

- **Ajouté** — Sur un décompte TVA déposé, la liste de ses pièces (genre, nom, taille, date, auteur, empreinte) :
  joindre le XML envoyé, le PDF rendu par le portail de l'AFC ou une autre pièce, et les télécharger. Un XML envoyé
  qui n'est pas celui que Kesh a figé au dépôt est signalé. Les pièces ne se suppriment pas (conservation légale).
- **Ajouté** — La référence RF et le montant du paiement se confirment à l'écran ; à l'ajout du PDF du portail, Kesh
  propose ce qu'il y a lu, marqué « proposé », et n'enregistre rien sans confirmation.

## Choix autonomes et questions produit

### Choix

- **C-6b-1** — Deux **panneaux** insérés dans la vue du détail de 84-3b, plutôt qu'une page ou un onglet propres :
  les pièces et le paiement se lisent avec le décompte qu'ils concernent. Réversible.
- **C-6b-2** — Les **refus du serveur** s'affichent par le message déjà traduit du serveur (`errorMessageOf`), sous
  le formulaire ; seuls les avertissements et les états propres à l'écran ont des textes d'écran (tables exportées,
  gardées). Motif : une seule traduction par refus. Réversible.
- **C-6b-3** — L'écran **ne contrôle pas le type** (le serveur le juge au contenu, 84-6a AC-3) : il ne contrôle que
  le vide et la taille ; `accept` n'est qu'une aide. Motif : une règle de type en double divergerait.
- **C-6b-4** — **Pas d'aperçu intégré** du PDF (téléchargement seul) : le besoin est la conservation ; l'aperçu de
  `EntryDocumentsViewer` viendra quand les pièces seront les justificatifs de l'écriture de décompte (C-0-3).
  Réversible.
- **C-6b-5** — Une valeur proposée **ne remplace jamais** une valeur saisie ou confirmée : elle préremplit un champ
  vide et non touché, sinon elle s'affiche à côté avec « Reprendre ». Motif : principe « Kesh propose ».
- **C-6b-6** — La proposition **n'est pas conservée** : elle vit dans l'état du panneau (le serveur ne la stocke pas,
  84-6a AC-8) ; après un rechargement, la saisie se fait à la main ou en rejoignant le même PDF (réponse
  `duplicate` qui recalcule la proposition). Réversible (Q-6b-1).
- **C-6b-7** — L'E2E de la proposition remplace la seule `paymentProposal` d'une réponse réelle (`route.fetch`),
  l'hôte E2E local n'ayant pas pdfium ; la lecture réelle du PDF reste couverte par le test `#[ignore]` de 84-6a.
- **C-6b-8** — Le montant se saisit **sans signe**, avec un **sens** (paiement / remboursement) : la grammaire des
  montants de Kesh (`readJournalAmount`) refuse le signe, et un « − » saisi est une source d'erreur. Le signe part
  au serveur selon la convention des noms partagés (dû positif, remboursement négatif).
- **C-6b-9** — Contrôle ISO 11649 **aussi côté écran** (fonction pure, mêmes vecteurs que le serveur) pour signaler
  avant l'envoi ; le serveur reste l'autorité. Alternative : se fier au refus `400`. Réversible.
- **C-6b-10** — Empreinte abrégée à **12 caractères**, entière en infobulle et en libellé accessible.
- **C-6b-11** — Genre présélectionné : le premier que le décompte n'a pas encore (XML, puis PDF, puis autre).

### Questions produit

- **Q-6b-1** — Faut-il conserver la dernière proposition lue (colonnes ou trace) pour la retrouver après un
  rechargement ? Suivi : non (C-6b-6), la confirmation suit en général l'ajout.
- **Q-6b-2** — Faut-il un aperçu du PDF du portail dans Kesh ? Suivi : non pour cet epic (C-6b-4).
- **Q-6b-3** — L'écran doit-il rappeler, à côté du montant confirmé, le délai de paiement (60 jours après la fin
  de la période) ? Suivi : non ici ; l'échéancier (conception § 3.3) le porte.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-07 — Fiche créée (mode non interactif), statut `drafted`.
