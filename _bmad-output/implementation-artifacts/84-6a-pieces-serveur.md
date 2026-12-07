# Story 84-6a : Les pièces du dépôt, côté serveur

Status: drafted

*Epic 84 « Les décomptes TVA déposés » (TVA-4 de la conception). Fiche écrite le 2026-12-07 en mode non
interactif ; les choix sont écrits sous « Choix autonomes et questions produit » (C-6a-k, Q-6a-k), à reporter au
registre par l'orchestrateur. Story déjà découpée au kickoff (C-0-6) : l'écran est 84-6b.*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie,
je veux **joindre à un décompte TVA déposé le XML envoyé, le PDF rendu par le portail de l'AFC et toute autre pièce
reçue, et confirmer la référence RF et le montant du paiement que Kesh me propose en lisant ce PDF**,
afin que **chaque dépôt soit conservé avec ses pièces pendant le délai légal (art. 70 al. 2-3 LTVA), restauré avec
elles par la sauvegarde complète, et prêt pour le paiement par la référence RF**.

## Contexte

- **Conception § 6.2** : chaque dépôt garde à part le XML envoyé, le PDF du portail (un seul PDF de trois pages :
  données, partie paiement avec l'IBAN de l'AFC et la référence SCOR « RF… », formulaire) et toute autre pièce. Kesh
  demande la référence RF et le montant, que l'utilisateur confirme ; il peut les préremplir si la lecture du texte
  du PDF les trouve — **une proposition**. Pièces emportées par le `.keshbackup`. Aucune suppression (conservation
  10 ans, 20 ans pour les immeubles : art. 70 al. 2-3 et 42 al. 6 LTVA ; `droit-tva.md` § 8).
- **Registre** : C-0-5 et Q-0-1 (table propre `vat_return_documents`, l'Epic 41 n'étant pas livré ; #1609 en
  référence du modèle des pièces) ; C-0-2 (la table naît dans la migration unique de 84-1) ; C-0-3 (comptabiliser et
  payer hors de l'epic : les pièces ne deviennent pas encore justificatifs d'une écriture).
- **Noms partagés** (fichier d'epic) : table `vat_return_documents` (`vat_return_id`, `company_id`, `kind`
  `xml_sent|portal_pdf|other`, `storage_path`, `original_filename`, `mime_type`, `size_bytes`, `sha256`,
  `uploaded_at`, `uploaded_by`) ; colonnes `vat_returns.rf_reference`, `amount_due` (signé : dû positif,
  remboursement négatif), `xml_sha256`, `settlement_entry_id`, `version` ; routes `GET|POST /{id}/documents`,
  `GET /{id}/documents/{docId}`, `PUT /{id}/payment` ; audit `vat_return.document_added`,
  `vat_return.payment_set` ; code `VAT_RETURN_IMMUTABLE` (suppression d'un dépôt ou d'une pièce).
- **Écarts aux noms partagés, motivés** : codes de refus neufs propres à cette story (`VAT_RETURN_NOT_FILED`,
  `VAT_DOCUMENT_INVALID_TYPE`, `VAT_DOCUMENT_TOO_LARGE`, `VAT_RETURN_DOCUMENT_NOT_FOUND`,
  `VAT_RETURN_DOCUMENT_GONE`, `VAT_RF_REFERENCE_INVALID`, `VAT_RETURN_PAYMENT_LOCKED`) — le fichier d'epic ne liste
  que les refus du gel et du dépôt ; et **aucune route de suppression de pièce** au lieu d'un
  `409 VAT_RETURN_IMMUTABLE` (C-6a-4).

## Acceptance Criteria

### Dépôt d'une pièce — `POST /api/v1/vat-returns/{id}/documents`

1. **AC-1 — Forme.** Requête `multipart/form-data` à deux champs : `kind` (texte : `xml_sent`, `portal_pdf` ou
   `other`) et `file` (le fichier, avec son nom d'origine). Un champ manquant, un `kind` hors liste, un champ inconnu
   ou un second `file` → `400 VALIDATION_ERROR`, message qui nomme le champ. Fichier vide → `400 VALIDATION_ERROR`.
2. **AC-2 — Taille bornée.** Au-delà de `VAT_DOCUMENT_MAX_BYTES` (10 Mio, constante nommée) → `413
   VAT_DOCUMENT_TOO_LARGE`, que le dépassement soit vu par la couche `DefaultBodyLimit` de la route (borne +
   64 Kio d'enveloppe multipart) ou par le contrôle du handler sur les octets reçus. Rien n'est écrit (ni fichier ni
   ligne).
3. **AC-3 — Type contrôlé par le contenu, jamais par le nom ni par le `Content-Type` du client.**
   - `xml_sent` : XML **bien formé** en UTF-8 (BOM toléré), un seul élément racine, aucune déclaration `DOCTYPE` ;
     enregistré `application/xml`, extension `xml`.
   - `portal_pdf` : commence par `%PDF-` ; `application/pdf`, `pdf`.
   - `other` : PDF, PNG ou JPEG reconnus aux octets de tête (règle partagée, AC-17), ou XML bien formé selon la règle
     ci-dessus ; le type enregistré est celui **détecté**.
   - Sinon → `400 VAT_DOCUMENT_INVALID_TYPE`, `details: { kind, detected }` (`detected` : `pdf`, `png`, `jpeg`, `xml`
     ou `unknown`). Un fichier nommé `x.pdf` contenant du XML, envoyé en `portal_pdf`, est refusé ; le même envoyé en
     `other` est accepté comme `application/xml`.
4. **AC-4 — Statut du décompte.** Une pièce se joint à un décompte `filed`, `reopened` ou `superseded`. Un brouillon
   (`draft`) → `409 VAT_RETURN_NOT_FILED` (C-6a-3). Décompte inconnu ou d'une autre société → `404
   VAT_RETURN_NOT_FOUND` (C-0-10 : Kesh a des codes d'introuvable dédiés, `VAT_PERIOD_NOT_FOUND`,
   `VAT_CODE_NOT_FOUND`, `errors.rs:2287` ; la variante est celle de 84-3a, réemployée, non doublée). Le statut se lit
   **sous verrou** dans la transaction qui insère la pièce, dans l'ordre unique de C-0-8 : 1) sentinelle de la société
   (`SELECT … FROM companies WHERE id = ? FOR UPDATE`, patron `companies.rs:1223`), 2) — (aucune ligne `vat_years` :
   le geste ne change aucun statut), 3) la ligne `vat_returns` (`SELECT … FOR UPDATE`). La sentinelle est
   **nécessaire** et non de forme : l'`INSERT` dans `vat_return_documents` pose un verrou partagé de clé étrangère sur
   la ligne `companies` ; pris après la ligne `vat_returns`, il croiserait le dépôt et la réouverture (société puis
   décompte) et rendrait un interblocage. La transaction est enveloppée de `retry_on_deadlock`
   (`kesh-db/src/retry.rs:152`) par défense.
5. **AC-5 — Stockage.** Le fichier est écrit dans le dossier des documents (`KESH_DOCUMENTS_DIR`) par
   `document_storage::store_document`, sous le nom **`{sha256}.{ext}`** (C-6a-1) : jamais le nom d'origine dans un
   chemin, jamais le chemin dans une réponse. La ligne porte `storage_path`, `original_filename` (borné à 255 octets
   par `truncate_bytes`, caractères de contrôle retirés), `mime_type` détecté, `size_bytes`, `sha256` (hex minuscule,
   64 caractères), `uploaded_by` = l'utilisateur de la session (`CurrentUser.user_id`, `middleware/auth.rs:39` ; pour
   une clé d'API, l'utilisateur qui la porte — la trace d'audit, elle, nomme la clé), `company_id` = la société de la
   session.
6. **AC-6 — Pièce identique.** La base porte `UNIQUE (vat_return_id, sha256)` (84-1, AC-4, C-1-11), **sans** `kind`.
   Si le décompte porte déjà une pièce de même `sha256`, **quel que soit son `kind`**, la requête rend cette pièce
   existante (avec **son** `kind`, qui peut différer de celui demandé) avec `200` et `duplicate: true`, sans nouvelle
   ligne ni nouvelle trace d'audit ; si le `kind` demandé diffère, la réponse porte en plus l'avertissement
   `{ code: "VAT_DOCUMENT_ALREADY_ATTACHED", message }` (`details: { existingKind, requestedKind }`), signalé, non
   refusé. Sinon `201` et `duplicate: false`. (Rejouer un envoi dont la réponse s'est perdue ne crée pas de doublon ;
   le verrou de l'AC-4 ferme la course de deux envois simultanés ; une `UniqueConstraintViolation` qui surviendrait
   malgré tout est relue et rendue comme doublon, jamais en `500`.)
7. **AC-7 — XML envoyé ≠ instantané : signalé, jamais refusé.** Pour `xml_sent`, la réponse porte
   `xmlMatchesSnapshot` : `true` si `sha256` = `vat_returns.xml_sha256`, `false` sinon, `null` si le décompte n'a pas
   de `xml_sha256`. À `false`, la réponse porte l'avertissement `{ code: "VAT_XML_SENT_DIFFERS", message }` et la
   trace d'audit `matches_snapshot: false`. La pièce est enregistrée dans tous les cas.
8. **AC-8 — Proposition de paiement (`portal_pdf` seulement).** La réponse porte `paymentProposal :
   { status, rfReference, amount }` :
   - le texte du PDF est extrait par pdfium (C-6a-6), au plus 5 pages, hors de l'exécuteur asynchrone
     (`spawn_blocking`), sous le verrou process de pdfium ;
   - `status` : `found` (référence et montant trouvés), `partial` (l'un des deux), `not_found` (texte lu, rien
     trouvé), `unreadable` (pdfium absent ou PDF illisible) ;
   - `rfReference` : la seule référence ISO 11649 **valide** (AC-12) distincte du texte, normalisée sans espaces ;
     plusieurs références valides distinctes → `null` ;
   - `amount` : chaîne décimale à deux décimales, choisie par la règle pure de l'AC-14 ;
   - **rien n'est écrit** par la proposition : ni `rf_reference`, ni `amount_due`, ni trace d'audit autre que
     `document_added`. Un échec de lecture ne fait jamais échouer le dépôt de la pièce.
   - Sur le chemin `duplicate: true` (AC-6), la proposition est recalculée et rendue de même.
9. **AC-9 — Ordre et atomicité.** Ordre : contrôle de forme, taille et type (aucune I/O) → **lecture préalable sans
   verrou** du décompte (société de la session ; `404 VAT_RETURN_NOT_FOUND`, `409 VAT_RETURN_NOT_FILED` dès ici, pour
   qu'un identifiant inconnu ou un brouillon n'écrive aucun fichier) → écriture du fichier (idempotente, nom par
   contenu) → transaction : sentinelle de la société puis verrou du décompte (AC-4, C-0-8), contrôle du statut
   (relu), recherche du doublon, insertion, audit `vat_return.document_added` → commit → proposition (hors
   transaction). Seul un statut changé entre la lecture préalable et le verrou (impossible aujourd'hui : aucune
   transition ne ramène à `draft`) laisserait un fichier sans ligne, angle mort écrit (C-6a-8). L'audit porte `details :
   { document_id, kind, original_filename, sha256, size_bytes, mime_type, matches_snapshot? }`, entité `vat_return`,
   identifiant du décompte, auteur = utilisateur ou clé d'API (`NewAuditLogEntry::from_current_user`).

### Lecture — `GET /api/v1/vat-returns/{id}/documents` et `GET …/documents/{docId}`

10. **AC-10 — Liste.** Rend les pièces du décompte, triées par `uploaded_at` puis `id` croissants : `id`, `kind`,
    `originalFilename`, `mimeType`, `sizeBytes`, `sha256`, `uploadedAt`, `uploadedBy` (identifiant et nom
    d'utilisateur), et pour `xml_sent` `xmlMatchesSnapshot` recalculé. Ni `storage_path` ni chemin. Décompte inconnu
    ou d'une autre société → `404 VAT_RETURN_NOT_FOUND`. Tout statut, brouillon compris (liste vide).
    **Lectures par un service** (règles R1 à R3 de `services/mod.rs` ; C-3a-12 de 84-3a : « lectures par un service,
    écritures au handler ») : la liste et la lecture de la pièce à télécharger passent par des fonctions du service
    des décomptes de 84-3a (`services/depots_tva.rs`), première instruction `acces.exiger(EXIGENCE_LIRE_DEPOT)?`
    (constante de 84-3a, réemployée : même rang que `GET /{id}`), patron `services::pieces::lire_entiere`
    (`routes/imported_supplier_invoices.rs:112`) ; le handler ne garde que la présentation (en-têtes, octets).
11. **AC-11 — Téléchargement.** Rend les octets avec `Content-Type` = `mime_type` enregistré,
    `Content-Disposition: attachment` (nom d'origine en repli ASCII et en `filename*=UTF-8''…`, la fonction de
    `imported_supplier_invoices.rs` extraite et partagée, AC-17), `X-Content-Type-Options: nosniff`. Pièce inconnue,
    d'un autre décompte ou d'une autre société → `404 VAT_RETURN_DOCUMENT_NOT_FOUND` (la requête filtre
    `company_id`, `vat_return_id` **et** `id`). Ligne présente, fichier absent → `410 VAT_RETURN_DOCUMENT_GONE`,
    jamais `500` ; fichier présent mais d'empreinte différente → `410 VAT_RETURN_DOCUMENT_GONE` aussi (le fichier
    n'est plus la pièce conservée ; la vérification se fait à la lecture).

### Aucune suppression

- **AC-11b — Pas de route de suppression.** `DELETE /api/v1/vat-returns/{id}/documents/{docId}` n'est pas monté
    (`405`, la ligne et le fichier restent : test). Aucune fonction de production n'écrit `DELETE FROM
    vat_return_documents` ni ne supprime un fichier du dossier des documents ; inventaire de l'AC-21.

### Référence RF et montant — `PUT /api/v1/vat-returns/{id}/payment`

12. **AC-12 — Référence ISO 11649.** Fonction pure `CreditorReference::parse` (kesh-core) : espaces retirés,
    majuscules ; forme `RF` + deux chiffres de contrôle + 1 à 21 caractères `[A-Z0-9]` (5 à 25 au total) ; clé
    contrôlée par le reste modulo 97 = 1 après déplacement des quatre premiers caractères en fin et conversion des
    lettres (A = 10 … Z = 35), **même calcul que l'IBAN** (ISO 7064 mod 97-10), factorisé (AC-17). Erreurs typées
    `Format` et `Checksum`. Affichage groupé par quatre (`formatted()`), comme l'IBAN.
13. **AC-13 — Corps et effet.** Corps JSON `{ rfReference: string | null, amount: string, version: integer }`.
    `amount` : décimal signé, au plus deux décimales, `|amount| ≤ 999 999 999.99`, sinon `400 VALIDATION_ERROR`.
    `rfReference` invalide → `400 VAT_RF_REFERENCE_INVALID`, `details: { reason: "format" | "checksum" }`.
    `rfReference: null` est admis (remboursement, ou paiement sans RF) : avec `amount > 0`, avertissement
    `VAT_PAYMENT_RF_MISSING` (signalé, non refusé). Effet : `rf_reference` (normalisée) et `amount_due` écrits,
    `version` + 1, `updated_at` ; **aucune autre colonne** du décompte, de ses lignes ou de ses pièces ne change.
14. **AC-14 — Montant attendu, comparé et proposé.** Le montant attendu du décompte est le solde **de son
    instantané** (signé : dû positif — chiffre 500 —, remboursement négatif — chiffre 510), celui que porte son XML en
    `payableTax` : lu par `VatReturnRecord::instantane()` (84-1, AC-6) dans `totals.payableRounded` si
    `roundPayableTo5ct`, sinon `totals.payable` (84-1, AC-5.4 ; une seule fonction pure `montant_attendu`,
    testée sur les deux cas). **Jamais** `vat_returns.amount_due`, qui reste `NULL` jusqu'à la première confirmation
    (C-0-9) et n'est pas une donnée de Kesh mais de l'utilisateur. Un instantané illisible (`DbError::Invariant`)
    rend `500` comme toute lecture du décompte ; il n'y a pas de cas « attendu inconnu » à servir. Si
    `amount` ≠ attendu, la réponse porte `VAT_PAYMENT_AMOUNT_DIFFERS` (`details: { expected, confirmed }`) et la
    trace `amount_differs_from_snapshot: true` ; jamais un refus (l'AFC peut avoir corrigé, Kesh l'ignore). Règle
    pure de proposition du montant (kesh-core) : parmi les montants du texte, (a) celui égal en valeur absolue à
    l'attendu s'il existe ; sinon (b) l'unique montant distinct qui suit une étiquette de montant (« Montant »,
    « Betrag », « Importo », « Amount », « Total », « à payer », « zu bezahlen ») ; sinon `null`. Signe : celui de
    l'attendu (un attendu nul donne un montant positif). Formes lues : `1234.50`, `1'234.50`, `1’234.50`, `1 234.50`
    (espace, insécable ou fine), précédées ou non de `CHF`.
15. **AC-15 — Statuts.** Admis sur `filed`, `reopened`, `superseded`. `draft` → `409 VAT_RETURN_NOT_FILED`.
    Écriture de décompte déjà passée (`settlement_entry_id IS NOT NULL`) → `409 VAT_RETURN_PAYMENT_LOCKED`.
    `version` périmée → `409 OPTIMISTIC_LOCK_CONFLICT` (code existant). Inconnu ou autre société → `404
    VAT_RETURN_NOT_FOUND`. Transaction : sentinelle de la société (C-0-8, rang 1 ; rien d'autre n'est verrouillé
    avant), puis l'`UPDATE` de la ligne `vat_returns` (rang 3) ; le contrôle se fait dans le `WHERE` de l'`UPDATE`
    (statut, `settlement_entry_id IS NULL`, `version`) puis, à zéro ligne touchée, par relecture pour choisir le
    code ; enveloppe `retry_on_deadlock`. Réponse : le détail du décompte (forme de `GET /{id}`, 84-3a) et `warnings: [...]`.
16. **AC-16 — Audit.** `vat_return.payment_set`, entité `vat_return`, `details : { before: { rf_reference,
    amount_due }, after: { … }, expected_amount, amount_differs_from_snapshot, warnings }`, dans la transaction.
    Une confirmation identique à l'état présent (mêmes valeurs) incrémente quand même `version` et s'audite
    (geste de l'utilisateur, C-6a-11).

### Transverses

17. **AC-17 — DRY.** (a) Détection du type par les octets de tête : une fonction partagée
    `document_storage::detect_content_kind(&[u8]) -> ContentKind` remplace `magic_matches` de
    `inbox_import.rs:898` (comportement de l'import inchangé, ses tests verts) ; `mime_for_ext` gagne `xml`.
    (b) `content_disposition` et `rfc5987_encode` (`imported_supplier_invoices.rs:802`, `:822`) déplacés dans
    `document_storage.rs` (ou un module `http_download.rs`), appelés par les deux routes. (c) Le calcul mod 97-10 de
    `Iban::validate_mod97` (`kesh-core/src/types/iban.rs:238`) devient une fonction `pub(crate)` partagée par `Iban`
    et `CreditorReference`. (d) Le verrou et le chargement de pdfium de `qr_decode.rs:28`, `:343-356` servent
    l'extraction de texte (aucun second verrou). La troisième copie du mod 97 (`kesh-qrbill/src/validation.rs:99`)
    est hors périmètre : écrite au Change Log, non touchée.
18. **AC-18 — `.keshbackup`.** Les pièces sont emportées et restaurées : la colonne
    `vat_return_documents.storage_path`/`sha256` est lue (a) à l'export par `read_referenced_files`
    (`kesh-db/src/backup.rs:603`, troisième requête séparée, jamais d'`UNION`) et (b) à l'import par
    `ParsedBackup::referenced_files` (`kesh-api/src/admin_backup/import.rs:116`, troisième triplet) ; le test
    `colonnes_storage_path_inventaire_clos` (`backup.rs:2736`) liste la troisième colonne. Les sauvegardes
    automatique et d'avant mise à jour suivent (même `build_keshbackup`). À la restauration, l'empreinte de chaque
    pièce est vérifiée par `restore_document` (existant) et une pièce manquante est comptée au bilan. Si 84-1 a déjà
    fait (a), (b) et le test, cette story n'ajoute que les tests de bout en bout de l'AC-19 (Dépendances).
19. **AC-19 — Multi-société et RBAC.** `POST …/documents` : Comptable et Administrateur, Consultation `403`, clé
    `read-write` admise, clé `read` `403 API_KEY_READ_ONLY`. `PUT …/payment` : Comptable et Administrateur,
    **fermée à toute clé d'API** (`403 API_KEY_OPERATION_FORBIDDEN`, C-6a-5). `GET` liste et téléchargement : tout
    rôle authentifié de la société, toute clé (comme le formulaire de décompte et les justificatifs d'une
    écriture, C-6a-10). Chaque requête filtre la société de la session ; un identifiant d'une autre société rend
    `404` (`VAT_RETURN_NOT_FOUND` pour le décompte, `VAT_RETURN_DOCUMENT_NOT_FOUND` pour la pièce), jamais `403`.
20. **AC-20 — Contrat et documentation.** `docs/api-external.md` décrit les quatre routes (forme, codes, rôles,
    clés, idempotence de l'AC-6, avertissements, absence de suppression) dans la section des décomptes déposés de
    84-3a ; les deux routes mutantes sont inscrites au registre `tests/audit_route_registry.rs` (audit : tracée ;
    rejeu : `SansEcritureAuJournal`) et les compteurs de ses assertions **recomptés** ; les codes neufs (refus et
    avertissements : `VAT_XML_SENT_DIFFERS`, `VAT_DOCUMENT_ALREADY_ATTACHED`, `VAT_PAYMENT_AMOUNT_DIFFERS`,
    `VAT_PAYMENT_RF_MISSING`) ont leur message dans les quatre locales ; les deux actions d'audit sont dans `audit_labels::ACTIONS` avec leurs
    libellés dans les quatre locales (`audit-log-action-vat-return-document-added`,
    `audit-log-action-vat-return-payment-set`).
21. **AC-21 — Inventaire des sites qui écrivent un décompte déposé ou ses pièces** (ensemble clos, Dev Notes) : tout
    `UPDATE vat_returns`, `DELETE FROM vat_returns`, `DELETE FROM vat_return_documents`, `UPDATE
    vat_return_documents` du code de production de `crates/` est soit dans la liste écrite (et gardé), soit un angle
    mort assumé ; un test de garde (`tests/vat_returns_ecritures_closes.rs`, lecture des sources) rougit sur un site
    neuf. Pour cette story : `set_payment_in_tx` n'écrit que `rf_reference`, `amount_due`, `version`, `updated_at`
    (test qui compare la ligne entière avant/après), et il n'existe aucun `UPDATE`/`DELETE` sur
    `vat_return_documents` hors de la restauration (`TABLES_TO_TRUNCATE`).
22. **AC-22 — Manuel.** Administration (`chapitres/administration/sauvegarde-et-restauration.tex`, ligne 17 et
    section `.keshbackup`) : le dossier des documents porte aussi les pièces des décomptes TVA déposés, emportées et
    vérifiées par la sauvegarde complète. Utilisateur (chapitre du décompte TVA, `rapports-comptables.tex`
    § `sec:decompte-tva` ou la section des décomptes déposés de 84-3a/84-3b) : ce qu'on peut joindre, la règle de
    type, l'absence de suppression et son motif légal, la proposition de la référence RF et du montant à confirmer,
    l'avertissement d'un XML envoyé différent. Sécurité (`chapitres/administration/securite.tex`, à la suite de ce
    qu'écrit 84-3a) : les rangs des quatre routes (lecture tous rôles et toute clé ; pièce : Comptable et
    Administrateur, clé `read-write` ; paiement : Comptable et Administrateur, aucune clé) et les deux actions
    d'audit ; tout compteur d'actions ou de routes de ce fichier **recompté** à la source. `docs/api-external.md` :
    gardes G25 et G26 de `textes_coherents.rs` vertes. `.tex` seul, aucun PDF ; l'écran et ses captures sont 84-6b.

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle)** : lire ce qu'ont livré 84-1 et 84-3a (Dépendances) ; citer au Change Log les
  lignes lues (entité `VatReturnDocument`, accesseur du montant attendu, code de décompte introuvable, forme du
  détail, AC-18 déjà fait ou non). `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` sans objet (aucune
  migration).
- [ ] **T1 — kesh-core, tests d'abord** (AC-12, AC-14, AC-17c)
  - [ ] `types/mod97.rs` (ou fonction `pub(crate)` dans `types/mod.rs`) extraite de `Iban::validate_mod97` ; tests
    de l'IBAN inchangés et verts.
  - [ ] `types/creditor_reference.rs` : `CreditorReference` (`parse`, `as_str`, `formatted`, `Display`,
    `FromStr`), erreurs `Format`/`Checksum` ; vecteurs : `RF18539007547034` (valide, déjà présent comme exemple au
    dépôt, `imported_supplier_invoice.rs:568`), `RF18 5390 0754 7034`, minuscules, `RF00…`, une clé fausse,
    longueur 4 et 26, caractère non ASCII (aucune panique).
  - [ ] `accounting/vat_payment_proposal.rs` : `montant_attendu(&InstantaneDecompte) -> Decimal` (AC-14, cas arrondi
    et non arrondi) et `propose_payment(text: &str, expected: Decimal) ->
    PaymentProposal { rf_reference: Option<CreditorReference>, amount: Option<Decimal> }` et `status()` ; textes
    synthétiques en FR/DE/IT/EN (aucun texte copié d'une pièce réelle), une RF coupée par des espaces, deux RF
    valides distinctes (→ `None`), une RF invalide ignorée, montant à apostrophe, insécable, `CHF` devant/derrière,
    attendu présent dans le texte, attendu absent du texte avec une seule étiquette, deux étiquettes à deux montants
    (→ `None`), remboursement (signe négatif de l'attendu), attendu nul (montant positif).
- [ ] **T2 — kesh-db** (AC-4, AC-6, AC-10, AC-13, AC-15, AC-18, AC-21 ; **nextest complète obligatoire**)
  - [ ] Dépôt `repositories/vat_return_documents.rs` si 84-1 ne l'a pas écrit : `insert_in_tx`,
    `find_same_in_tx(company, return, sha)` (sans `kind` : clé unique de 84-1, AC-6), `list_by_return(company, return)`,
    `find_scoped(company, return, doc)`. Aucune fonction de suppression ni de mise à jour.
  - [ ] Sentinelle de société (fonction existante si elle existe, sinon le `SELECT … FOR UPDATE` de
    `companies.rs:1223` réemployé) ; `vat_returns::lock_for_update_in_tx(company, id)` (si 84-1/84-3a ne livrent pas
    l'équivalent — `trouver_pour_maj_in_tx` attendu par 84-3a, D-1 : réemployer le nom livré) et `vat_returns::set_payment_in_tx(company,
    id, version, rf, amount) -> Result<SetPaymentOutcome, DbError>` (`Updated(VatReturn)`, `NotFound`, `Draft`,
    `Locked`, `Stale`).
  - [ ] `backup.rs` : troisième requête de `read_referenced_files` ; test `colonnes_storage_path_inventaire_clos`
    mis à jour ; test d'export qui voit la pièce (sur le modèle de `backup.rs:2700-2726`).
- [ ] **T3 — kesh-api, primitives** (AC-3, AC-5, AC-11, AC-17)
  - [ ] `document_storage.rs` : `ContentKind`, `detect_content_kind`, `mime_for_ext("xml")`,
    `content_disposition` partagé ; `inbox_import.rs` appelle `detect_content_kind`. La garde
    `appelants_de_store_document_inventaire_clos` (`document_storage.rs:588`) gagne
    `kesh-api/src/routes/vat_return_documents.rs` (écrivain neuf du dossier des documents, dont la sauvegarde lit la
    colonne : AC-18).
  - [ ] Contrôle XML bien formé (`quick-xml = "0.42"`, déjà au `Cargo.lock` par `kesh-import` : seule l'arête
    `kesh-api → quick-xml` s'ajoute) : racine unique, pas de `DOCTYPE`, UTF-8.
  - [ ] `pdf_text.rs` : `extract_text(bytes, max_pages) -> Result<String, DecodeError>` par pdfium
    (`page.text()?.all()`), sous `PDFIUM_LOCK` rendu `pub(crate)` ; test `#[ignore]` local avec `libpdfium.so`
    (PDF synthétique produit par `printpdf`, déjà en dépendance de test).
- [ ] **T4 — kesh-api, routes** (AC-1 à AC-11, AC-13 à AC-16, AC-19)
  - [ ] `routes/vat_return_documents.rs` (fichier propre, pour ne pas croiser `routes/vat_returns.rs` de 84-3a) :
    `post_document`, `list_documents`, `get_document`, `put_payment` ; les deux lectures appellent des fonctions de
    `services/depots_tva.rs` (84-3a) sous `EXIGENCE_LIRE_DEPOT` (AC-10) ; les écritures restent au handler
    (C-3a-12), après le contrôle du rôle.
  - [ ] `lib.rs` : POST et PUT dans `comptable_routes` (POST avec `DefaultBodyLimit::max(VAT_DOCUMENT_MAX_BYTES +
    64 Kio)`), GET dans `authenticated_routes`. Aucune route `DELETE` sur les pièces.
  - [ ] `errors.rs` : variantes et réponses des sept codes (motif `SourceDocumentGone`, `errors.rs:6167`) ;
    `map_multipart_err` local qui rend `VAT_DOCUMENT_TOO_LARGE` (motif `bank_imports.rs:891`).
  - [ ] Avertissements `{ code, message }` (messages i18n côté serveur).
- [ ] **T5 — Sauvegarde, côté import** (AC-18) : `admin_backup/import.rs:116` troisième triplet ; tests.
- [ ] **T6 — Audit, registres, i18n** (AC-9, AC-16, AC-20) : `audit_labels::ACTIONS`, libellés quatre locales,
  `audit_route_registry.rs` (deux entrées, compteurs recomptés), messages d'erreur quatre locales
  (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/`), `sitesTotal` de `i18n-keys.test.ts` recompté si une clé
  frontend est touchée (aucune attendue : l'écran est 84-6b).
- [ ] **T7 — Garde de l'AC-21** : `tests/vat_returns_ecritures_closes.rs`.
- [ ] **T8 — Documentation** (AC-20, AC-22) : `docs/api-external.md`, manuel administration et utilisateur (`.tex`).
- [ ] **T9 — Gates** au dernier commit de code : `cargo fmt`, clippy workspace, **nextest complète** (place 2),
  `front.sh` (aucun fichier frontend attendu, mais `lint-i18n-ownership` lit les catalogues), aucun E2E Playwright
  (aucun écran) ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**kesh-core (unitaires)** — T1 ci-dessus ; plus : `CreditorReference::parse` ne panique sur aucune chaîne d'une boucle
déterministe de 0 à 30 caractères ASCII et non ASCII (aucune dépendance neuve).

**kesh-db** (`#[sqlx::test(migrations = "./test-schema")]`) :
- `set_payment_ne_touche_que_ses_quatre_colonnes` : ligne entière lue avant/après (toutes colonnes, `figures`,
  `xml_sha256`, `status`, `filed_at`…), seules `rf_reference`, `amount_due`, `version`, `updated_at` diffèrent ;
  lignes et pièces inchangées.
- `set_payment_refuse_brouillon`, `…_refuse_si_ecriture_de_decompte` (colonne posée en SQL),
  `…_refuse_version_perimee`, `…_autre_societe_introuvable`.
- `pieces_listees_par_societe_et_decompte` (deux sociétés, deux décomptes).
- `colonnes_storage_path_inventaire_clos` (mis à jour) ; `read_referenced_files_lit_les_pieces_tva`.

**kesh-api, intégration** (`tests/vat_return_documents_e2e.rs`, `KESH_DOCUMENTS_DIR` temporaire) :
1. dépôt `portal_pdf` sur un décompte `filed` → `201`, fichier `{sha}.pdf` présent, octets identiques, ligne
   conforme, audit `vat_return.document_added` avec ses détails, `paymentProposal.status` = `unreadable` sur un hôte
   sans pdfium (le dépôt réussit quand même) ;
2. même fichier rejoué → `200`, `duplicate: true`, une seule ligne, une seule trace ; les mêmes octets XML envoyés
   en `xml_sent` puis en `other` → `200`, `duplicate: true`, `kind` = `xml_sent`, avertissement
   `VAT_DOCUMENT_ALREADY_ATTACHED`, une seule ligne (jamais `500`) ; décompte inconnu → `404 VAT_RETURN_NOT_FOUND`
   et **aucun fichier** écrit dans le dossier (AC-9) ;
3. `xml_sent` identique à l'instantané → `xmlMatchesSnapshot: true`, aucun avertissement ; un octet changé →
   `false`, `VAT_XML_SENT_DIFFERS`, pièce enregistrée, audit `matches_snapshot: false` ;
4. types : PDF en `xml_sent`, XML en `portal_pdf`, texte brut en `other`, XML mal formé, XML avec `DOCTYPE` → `400
   VAT_DOCUMENT_INVALID_TYPE` et `details.detected` ; `x.pdf` contenant du PNG en `other` → `201`, `image/png` ;
5. taille : `VAT_DOCUMENT_MAX_BYTES + 1` → `413 VAT_DOCUMENT_TOO_LARGE`, aucun fichier ni ligne ; exactement la borne
   → `201` ;
6. brouillon → `409 VAT_RETURN_NOT_FILED` ; `reopened` et `superseded` → `201` ;
7. multipart : sans `kind`, `kind` inconnu, deux `file`, fichier vide → `400` ;
8. liste triée, sans chemin ; téléchargement : en-têtes (`Content-Type`, `attachment`, `filename*`, `nosniff`), nom
   accentué ; fichier supprimé du disque → `410 VAT_RETURN_DOCUMENT_GONE` ; fichier altéré → `410` ;
9. multi-société : décompte et pièce d'une société B vus depuis A → `404 VAT_RETURN_NOT_FOUND` sur les quatre routes
   (et aucun fichier écrit par le POST) ; `docId` d'un autre décompte de A → `404 VAT_RETURN_DOCUMENT_NOT_FOUND` ;
10. RBAC : Consultation → `403` sur POST et PUT, `200` sur les GET ; clé `read` → `403` POST ; clé `read-write` →
    POST `201` (audit `actor_type = api_key`), PUT `403 API_KEY_OPERATION_FORBIDDEN` ;
11. `DELETE …/documents/{docId}` → `405`, ligne et fichier présents ;
12. `PUT payment` : RF valide avec espaces → stockée normalisée, `version` + 1, audit avant/après ; RF à clé fausse →
    `400 VAT_RF_REFERENCE_INVALID` `reason: checksum` ; forme → `format` ; montant à trois décimales → `400` ;
    montant ≠ attendu → `200` et `VAT_PAYMENT_AMOUNT_DIFFERS` ; `rfReference: null` avec montant positif →
    `VAT_PAYMENT_RF_MISSING` ; brouillon → `409 VAT_RETURN_NOT_FILED` ; `settlement_entry_id` posé →
    `409 VAT_RETURN_PAYMENT_LOCKED` ; version périmée → `409 OPTIMISTIC_LOCK_CONFLICT` ;
13. sauvegarde : export `.keshbackup` d'une base qui porte une pièce TVA → l'archive contient `files/{sha}.pdf` ;
    import dans une installation neuve (dossier vide) → fichier restauré, empreinte vérifiée, téléchargement `200` ;
    archive dont la pièce TVA est altérée → refus de l'import existant (même chemin que pour un document
    fournisseur), la pièce nommée.

**Garde** `tests/vat_returns_ecritures_closes.rs` (AC-21) et registre d'audit (AC-20).

**pdfium** (`#[ignore]`, local) : extraction d'un PDF synthétique de trois pages portant « RF18 5390 0754 7034 » et
« CHF 1'234.50 » → `found`.

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

1. `set_payment_in_tx` écrit aussi `figures` (ou `status`) → `set_payment_ne_touche_que_ses_quatre_colonnes`.
2. Retirer `status <> 'draft'` du `WHERE` → test 12 (brouillon).
3. Retirer `settlement_entry_id IS NULL` → test 12 (`PAYMENT_LOCKED`).
4. Détection par extension au lieu du contenu → test 4.
5. Retirer le filtre `vat_return_id` de `find_scoped` → test 9 (`docId` d'un autre décompte).
6. Retirer le filtre `company_id` de la liste → test 9.
7. Rendre `xmlMatchesSnapshot` toujours `true` → test 3.
8. Faire refuser (`409`) un XML différent → test 3.
9. Écrire `rf_reference` à la proposition → test 1 (colonne relue `NULL`).
10. Retirer la troisième requête de `read_referenced_files` → test 13 et `read_referenced_files_lit_les_pieces_tva`.
11. Mod 97 qui accepte un reste de 0 → vecteurs de clé fausse (IBAN et RF).
12. Omettre le verrou `FOR UPDATE` du décompte : non détectable par un test déterministe — angle mort écrit,
    contrôlé en revue. Omettre la sentinelle de société : test de montage par `sonde_verrou_nowait`
    (`test_fixtures.rs:730`) — pendant l'insertion d'une pièce retenue avant son commit, la ligne `companies` est
    tenue (la sonde échoue) ; sans la sentinelle, la sonde passe.

## Dev Notes

### État du code lu (worktree, branche `epic/tva-4-depots`)

- **Stockage des documents** : `crates/kesh-api/src/document_storage.rs` — `store_document` (`:90-133`) écrit
  `{sha256}.{ext}` de façon atomique (`write_atomically`, `:166-187`), refuse un contenu vide et une extension non
  sûre ; `read_document` (`:141-158`) distingue absent / chemin invalide / I/O ; `open_document`, `sha256_of`,
  `document_is_intact` (`:198-238`), `restore_document` (`:286-…`). `mime_for_ext` (`:54-61`) : pdf, png, jpg
  seulement. Le nom par contenu est **exigé par la sauvegarde** : `classer_les_pieces`
  (`admin_backup/export.rs:182-230`) met en anomalie tout chemin dont le préfixe n'est pas l'empreinte déclarée,
  et `NOM_DE_PIECE` = `^[0-9a-f]{64}\.[a-z0-9]{1,8}$` (`export.rs:176`). Un nom aléatoire casserait l'export.
- **Lecture servie** : `imported_supplier_invoices.rs:768-790` (`serve_document` : `410` sur fichier absent),
  `:802-820` (`content_disposition`), `:822-…` (`rfc5987_encode`) — privées, à partager (AC-17b).
- **Multipart existant** : `routes/bank_imports.rs:467-640` (`parse_multipart`, champs nommés), `:891-904`
  (`map_multipart_err` : `PAYLOAD_TOO_LARGE` → `BankImportTooLarge`) ; limite par route : `lib.rs:1096-1107`
  (`DefaultBodyLimit::max`). Contrôle de type par octets de tête : `inbox_import.rs:572-588`, `:898-905`.
- **Sauvegarde format 2** : export `kesh-db/src/backup.rs:569-627` (`ReferencedFile`, `read_referenced_files`, deux
  requêtes, dédoublonnage Rust, **jamais d'`UNION`** : collation insensible à la casse) ; garde
  `colonnes_storage_path_inventaire_clos` (`:2736-2759`) ; import `admin_backup/import.rs:108-145`
  (`referenced_files`), restauration `:502-560`, contrôle des manquantes `:563-580`. ⚠️ La migration de 84-1 crée
  `vat_return_documents.storage_path` : la garde `colonnes_storage_path_inventaire_clos` rougit dès 84-1 ; c'est
  pourquoi l'AC-18 accepte que 84-1 ait déjà fait les deux lectures.
- **Justificatifs d'une écriture** : `kesh-report/src/documents.rs` (cinq rattachements, aucune table de pièces
  jointes ; `GET /api/v1/journal-entries/{id}/documents`, `lib.rs:1393`). La branche « pièces d'un décompte →
  écriture de décompte » appartient à la story *Comptabiliser et payer* (C-0-3) : **ne pas** l'ajouter ici.
- **Lecture de texte de PDF** : en production, seul pdfium est présent (`kesh-api/Cargo.toml:63`,
  `qr_decode.rs:28` `PDFIUM_LOCK`, `:343-356` chargement). `kesh-report/src/texte_pdf.rs` est un **soutien de
  tests** qui ne lit que les PDF non compressés de printpdf : inutilisable pour un PDF du portail. `lopdf 0.31` est
  au `Cargo.lock` (kesh-report, `pom_parser`) : écarté (C-6a-6).
- **Référence RF** : aucun contrôle ISO 11649 au dépôt (`kesh-qrbill` lit `SCOR` sans le contrôler,
  `parser.rs:54-60`, `types.rs:93`). Mod 97 : `kesh-core/src/types/iban.rs:238-260` (privé),
  `kesh-qrbill/src/validation.rs:99-121` (privé, copie hors périmètre).
- **Rôles** : `comptable_routes` (`lib.rs:671`), `authenticated_routes` (`lib.rs:1358`) ; le formulaire de décompte
  est lu par tout rôle (`lib.rs:1449-1460`). Refus d'une clé : `API_KEY_READ_ONLY` (middleware, méthodes
  mutantes), `API_KEY_OPERATION_FORBIDDEN` posé par le handler (`routes/accounts.rs:732`).
- **Audit** : `audit_labels.rs` (`ENTITY_TYPES`, `ACTIONS` triées, `message_key` `:281`) ; registre des routes
  mutantes `tests/audit_route_registry.rs` (`:984`, `:1283`).
- **Noms de fichiers** : `routes/provider_imports.rs:868` `FILENAME_MAX_BYTES`, `:883` `truncate_bytes`.

### Ce qui doit être préservé

- L'import de la boîte de réception (même refus, mêmes codes) après l'extraction de `detect_content_kind`.
- Le téléchargement des documents fournisseur (mêmes en-têtes) après l'extraction de `content_disposition`.
- La sauvegarde : aucun changement de format (le manifeste format 2 compte déjà les fichiers ; une pièce TVA est un
  fichier de plus) ; une sauvegarde antérieure à la migration (sans la table) reste refusée par l'inventaire, comme
  aujourd'hui.

### Inventaire de l'AC-21 (à recompter au code de la branche à l'étape 0)

| Site | Écrit | Garde |
|---|---|---|
| dépôt 84-1/84-3a (« J'ai déposé ») | statut `draft → filed`, instantané | 84-1 (transition gardée) |
| réouverture et version rectificative 84-4a | `filed → reopened`, `reopened → superseded`, motif | 84-4a |
| suppression d'un brouillon 84-3a | `DELETE FROM vat_returns` | `status = 'draft'` (84-3a) ; pièces impossibles sur un brouillon (AC-4) |
| `set_payment_in_tx` (cette story) | `rf_reference`, `amount_due`, `version`, `updated_at` | statut, `settlement_entry_id IS NULL`, `version` |
| *Comptabiliser et payer* (hors epic) | `settlement_entry_id` | à sa story |
| restauration (`TABLES_TO_TRUNCATE`, import d'installation) | tout | geste d'installation, hors gel (angle mort assumé de la conception § 11, risque 5) |

Aucun `UPDATE` ni `DELETE` sur `vat_return_documents` hors de la dernière ligne.

### Sécurité

- Jamais de chemin construit depuis le nom d'origine ; jamais de `storage_path` dans une réponse.
- XML : `quick-xml` ne résout aucune entité externe ; le refus du `DOCTYPE` ferme en plus les bombes d'entités.
- Téléchargement en `attachment` + `nosniff` : un XML ou un PDF n'est pas rendu dans l'origine de Kesh.
- pdfium : bornes de pages (5), `spawn_blocking`, verrou process ; un échec rend `unreadable`. **Angle mort
  assumé** : pdfium n'offre pas de délai ; un PDF hostile qui le ferait tourner longtemps tiendrait le verrou process
  et retarderait la lecture des QR des documents fournisseur. Bornes : la lecture n'a lieu que pour `portal_pdf`,
  par un Comptable ou une clé `read-write` de la société, et après la taille bornée.
- Taille bornée deux fois (couche et handler).

### Dérogation à la règle de splitting

La story touche quatre crates (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`) et la documentation ; en modules de
premier niveau, on compte `kesh-core/types`, `kesh-core/accounting`, `kesh-db/repositories`, `kesh-db/backup`,
`kesh-api/routes`, `kesh-api/admin_backup`, les locales : plus de cinq. Elle est gardée entière : le découpage est
fait au kickoff (C-0-6, aucune fiche ne se découpe sans l'orchestrateur), les sites de la sauvegarde tiennent en deux
requêtes et une garde, et le contrôle de la RF et la proposition sont des fonctions pures sans couplage. Découpage
proposé à l'orchestrateur, **non appliqué** : 84-6a-i (pièces et sauvegarde) et 84-6a-ii (référence RF, montant,
proposition).

⚠️ *Validation P1* : aucune des conditions d'exception du `CLAUDE.md` (cycle de dépendances Cargo, fusion
intermédiaire impossible à tester) n'est réunie ; la dérogation repose sur la seule décision de kickoff (C-0-6, dix
stories, « aucune fiche ne se découpe sans accord de l'orchestrateur »). **Signal de découpage déclaré à
l'orchestrateur**, qui tranche. Le découpage proposé ci-dessus est sans cycle : 84-6a-ii ne dépend de 84-6a-i que par
la lecture du texte d'un `portal_pdf` déjà déposé.

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **84-1** (schéma) : table `vat_return_documents` avec les colonnes des noms partagés, `sha256 CHAR(64)`,
  `kind` en `CHECK` des trois valeurs, `size_bytes BIGINT` avec `CHECK (size_bytes >= 0)` (84-1, AC-4 : le refus du
  fichier vide est donc de cette story, AC-1), `UNIQUE (vat_return_id, sha256)` sans `kind` (C-1-11 : d'où l'AC-6),
  FK `vat_return_id → vat_returns(id)` `ON DELETE RESTRICT`, FK `uploaded_by → users`, index de la FK sur
  `vat_return_id` (aucun index `(company_id, vat_return_id)` : la liste filtre la société sur les lignes d'un seul
  décompte, l'index de la FK suffit) ; colonnes `vat_returns.rf_reference VARCHAR(25) NULL` (`CHECK` de forme,
  `^RF[0-9]{2}[0-9A-Z]{1,21}$`, le chiffre de contrôle étant de cette story), `amount_due DECIMAL(19,4) NULL`,
  `xml_sha256 CHAR(64) NULL`, `settlement_entry_id NULL`, `version`. Entités `VatReturnRecord`,
  `VatReturnDocumentRecord` (suffixe `Record`, C-1-7) avec `instantane()` ; la table à l'inventaire du
  `.keshbackup` ; **si possible** la lecture des pièces dans `read_referenced_files` et `referenced_files` et la garde
  `colonnes_storage_path_inventaire_clos` (sinon 84-6a, AC-18). `amount_due` reste `NULL` jusqu'à la confirmation
  (C-0-9, C-1-8) : seul `PUT …/payment` l'écrit.
- **84-3a** (routes du dépôt) : `routes/vat_returns.rs` et la forme du détail `GET /{id}` (avec `rfReference`,
  `amountDue`, `version`) réutilisée par la réponse du `PUT` ; code `404 VAT_RETURN_NOT_FOUND` (C-0-10, qui remplace
  le `404 NOT_FOUND` de C-3a-15) ; `amount_due` laissé `NULL` à la création et au dépôt (C-0-9, qui remplace
  C-3a-8) ; `xml_sha256` écrit au dépôt = empreinte des octets exacts du XML servi par `GET /{id}/xml` (C-3a-1 ; sinon
  l'AC-7 signale à tort) ; le service `services/depots_tva.rs` et sa constante `EXIGENCE_LIRE_DEPOT` (C-3a-12, AC-10
  ici) ; entité d'audit `vat_return` dans `ENTITY_TYPES` (premier écrit : `vat_return.created`) ; section « décomptes
  déposés » de `docs/api-external.md` et paragraphe de `securite.tex`. Le montant attendu ne vient pas de 84-3a mais
  de l'instantané de 84-1 (AC-14).
- **84-2** (gel) : le gel porte sur les lignes d'écriture ; il ne doit pas refuser l'écriture de `rf_reference` et
  `amount_due` (aucun chemin de `modification_guard` n'y passe) ; la clé d'audit de ses refus n'est pas réutilisée.
- **84-4a** : les statuts `reopened` et `superseded` (pièces et paiement admis, AC-4, AC-15).
- **84-6b** (écran) : consomme `paymentProposal`, `warnings`, `duplicate`, `xmlMatchesSnapshot` ; textes des
  avertissements à l'écran (les messages serveur servent l'API) ; captures.
- **Epic 83** : 83-5b (XML servi, `kesh-vat` en dépendance normale de `kesh-api`) pour l'empreinte de l'AC-7 ; aucune
  autre attente.

### Project Structure Notes

- Neuf : `crates/kesh-core/src/types/creditor_reference.rs`, `crates/kesh-core/src/accounting/vat_payment_proposal.rs`,
  `crates/kesh-api/src/pdf_text.rs`, `crates/kesh-api/src/routes/vat_return_documents.rs`,
  `crates/kesh-api/tests/vat_return_documents_e2e.rs`, `crates/kesh-api/tests/vat_returns_ecritures_closes.rs`,
  éventuellement `crates/kesh-db/src/repositories/vat_return_documents.rs`.
- Modifiés : `kesh-core/src/types/{iban.rs,mod.rs}`, `kesh-core/src/accounting/mod.rs`,
  `kesh-db/src/repositories/vat_returns.rs`, `kesh-db/src/backup.rs`, `kesh-api/src/{document_storage.rs,
  inbox_import.rs, qr_decode.rs, errors.rs, lib.rs, audit_labels.rs}`, `kesh-api/src/routes/{mod.rs,
  imported_supplier_invoices.rs}`, `kesh-api/src/admin_backup/import.rs`, `kesh-api/Cargo.toml` (`quick-xml`),
  `kesh-api/src/services/depots_tva.rs` (deux lectures), `kesh-api/tests/audit_route_registry.rs`, locales
  `kesh-i18n` (quatre), `docs/api-external.md`, trois chapitres du manuel FR (`sauvegarde-et-restauration.tex`,
  `securite.tex`, chapitre du décompte TVA).
- Aucune migration ; aucun fichier frontend ; aucun `CHANGELOG.md` ; aucun PDF de manuel.

### References

- Conception finale § 0 (principes 5, 6), § 6.1, § 6.2, § 9.2, § 11 (risque 5), § 12 TVA-4.2 ; `droit-tva.md` § 6
  et § 8 (paiement par référence SCOR, conservation).
- Fichier d'epic `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md` (noms partagés, ligne 84-6a) ;
  registre `epic-84-choix-autonomes.md` (C-0-2, C-0-3, C-0-5, Q-0-1).
- `CLAUDE.md` § « Un appariement automatique propose, il ne crée jamais », § Review Iteration Rule (inventaire des
  sites non résolus), § Issue Tracking Rule.
- Stories antérieures : 12-5b/12-5c (stockage par contenu, `410`), 31-1a (sauvegarde format 2), 30-2c, 55-3a.

## Notes de version

- **Ajouté** — Les pièces d'un décompte TVA déposé : le XML envoyé, le PDF rendu par le portail de l'AFC et toute
  autre pièce se joignent au décompte (`POST /api/v1/vat-returns/{id}/documents`), se listent et se téléchargent ;
  leur type est contrôlé par leur contenu ; elles ne se suppriment pas (conservation légale) et sont emportées et
  vérifiées par la sauvegarde complète. Un XML envoyé qui n'est pas celui du dépôt est signalé.
- **Ajouté** — La référence RF (contrôlée selon ISO 11649) et le montant du paiement se confirment
  (`PUT /api/v1/vat-returns/{id}/payment`) ; Kesh les propose en lisant le PDF du portail, sans jamais les écrire
  seul.
- Aucun changement de contrat d'une route existante.

## Choix autonomes et questions produit

### Choix

- **C-6a-1** — Nom de fichier **par contenu** `{sha256}.{ext}` (primitive existante `store_document`) plutôt qu'un
  nom aléatoire. Motif : la sauvegarde exige que le préfixe soit l'empreinte (`classer_les_pieces`) ; le nom n'est
  devinable que par qui possède déjà le fichier, et aucun chemin ne sort par l'API. Alternative : nom aléatoire et
  évolution du format de sauvegarde. Réversible : non sans migration de fichiers.
- **C-6a-2** — `DefaultBodyLimit` et borne de **10 Mio** (constante, comme l'import bancaire par défaut), sans
  variable d'environnement neuve. Réversible.
- **C-6a-3** — Pièces et paiement **refusés sur un brouillon** (`409 VAT_RETURN_NOT_FILED`, code neuf) : un brouillon
  se supprime (84-3a) et une pièce ne se supprime pas ; un PDF du portail n'existe qu'après l'envoi. Admis sur
  `filed`, `reopened`, `superseded` (une lettre de l'AFC peut viser une version remplacée).
- **C-6a-4** — **Aucune route de suppression** de pièce (`405`) plutôt qu'un `DELETE` qui rendrait toujours `409
  VAT_RETURN_IMMUTABLE` : aucun chemin de code à garder, un registre de routes mutantes plus court ; le refus de
  suppression d'un dépôt reste `VAT_RETURN_IMMUTABLE` (84-3a). Réversible (ajout d'une route).
- **C-6a-5** — `PUT …/payment` **fermé aux clés d'API** : c'est la confirmation humaine d'une proposition
  (principe 6) ; `POST …/documents` ouvert à une clé `read-write` (ajout de pièce, rien ne sort). Réversible.
- **C-6a-6** — Texte du PDF lu par **pdfium**, déjà en production et embarqué dans l'image (lecture du QR des
  documents fournisseur), plutôt que `lopdf` (mauvais sur les polices composites et la compression d'un PDF de
  portail) ; la règle de proposition est une fonction pure testée en CI, l'extraction un test `#[ignore]` local.
  Sans pdfium : `status: unreadable`, le dépôt réussit.
- **C-6a-7** — `CreditorReference` dans `kesh-core/src/types/` (à côté de `Iban`, mod 97 partagé) ; la proposition
  dans `kesh-core/src/accounting/` (pure). `kesh-vat` reste sans dépendance (fiche tva3-5a, D1).
- **C-6a-8** — Fichier écrit **avant** la transaction : un refus tardif (statut changé entre-temps) laisse un fichier
  sans ligne, inoffensif (nom par contenu, aucune fuite, sauvegarde qui ne l'emporte pas) — même angle mort que
  l'import de la boîte de réception. Alternative : écrire après le commit (fichier manquant possible : pire).
- **C-6a-9** — Pièce identique (même décompte et même `sha256` ; le `kind` n'entre pas dans l'identité, C-6a-15) : réponse idempotente `200 duplicate: true` plutôt
  qu'un refus, pour qu'un envoi rejoué ne crée ni doublon ni erreur.
- **C-6a-10** — Lecture des pièces ouverte à **tout rôle authentifié** et à toute clé, comme le formulaire de
  décompte et les justificatifs d'une écriture ; écriture réservée à Comptable et Administrateur. À aligner sur le
  rôle de `GET /vat-returns/{id}` de 84-3a.
- **C-6a-11** — Une confirmation de paiement identique s'audite et incrémente `version` (c'est un geste) ; pas de
  « no-op » silencieux.
- **C-6a-12** — Avertissements portés par la réponse (`warnings: [{code, message}]`) et par l'audit, jamais en
  refus : XML envoyé différent, montant différent de l'attendu, RF absente pour un montant dû, pièce déjà jointe sous
  un autre genre (C-6a-15).
- **C-6a-13** — Fichier altéré au téléchargement : `410` comme un fichier absent (la pièce conservée n'est plus là),
  plutôt que servir des octets qui ne sont plus la pièce.
- **C-6a-14** (validation P1) — **Pas de pièce `xml_sent` posée d'office au dépôt** (réponse à Q-3a-3 de 84-3a) : la
  pièce `xml_sent` est le fichier **réellement envoyé**, que seul l'utilisateur détient ; le XML de l'instantané se
  régénère à volonté (`GET /{id}/xml`) et son empreinte est déjà gardée (`xml_sha256`). Le poser d'office ferait
  passer l'instantané pour la preuve de l'envoi et rendrait l'AC-7 vide. Alternative : le poser d'office en
  `other`. Réversible.
- **C-6a-15** (validation P1) — Doublon reconnu sur `(décompte, sha256)` quel que soit le `kind` (clé unique de 84-1,
  C-1-11) : la pièce existante est rendue avec son `kind` et un avertissement si le `kind` demandé diffère, plutôt
  qu'un refus ou une seconde ligne (que la base interdit). Réversible seulement par migration (clé unique).
- **C-6a-16** (validation P1) — Sentinelle de société en tête des deux transactions d'écriture (C-0-8, rang 1) : le
  verrou de clé étrangère que pose l'`INSERT` d'une pièce sur `companies` impose de la prendre en premier ; le
  `PUT …/payment`, qui n'en a pas besoin à la lettre, la prend aussi pour un ordre unique. Coût : la sérialisation des
  gestes d'écriture d'une même société, déjà la règle du dépôt.

### Questions produit

- **Q-6a-1** — Le texte réel du PDF du portail (étiquettes, forme du montant, place de la RF) n'est pas connu du
  dépôt : la règle de proposition est écrite sur la description de la conception et des textes synthétiques. À
  éprouver par le mainteneur sur un PDF réel, hors dépôt (aucune pièce réelle copiée). Suivi : règle de l'AC-14.
- **Q-6a-2** — Faut-il permettre à une clé d'API `read-write` de confirmer le paiement (agent qui lit le PDF) ?
  Suivi : non (C-6a-5).
- **Q-6a-3** — Les **fichiers** des pièces d'un décompte entrent-ils dans l'export de souveraineté (ZIP global) ?
  La **table** `vat_return_documents` y entre déjà par 84-1 (`vat_return_documents.csv`, C-1-15) ; le ZIP global
  n'emporte aujourd'hui aucun fichier, et les fichiers restent dans la seule sauvegarde complète (C-1-15). Suivi : non
  pour les fichiers dans cette story.
- **Q-6a-4** — Taille maximale de 10 Mio : suffisante pour un scan joint en `other` ? Suivi : oui.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-07 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 8 LOW, tous issus de la
  fiche d'origine (aucun recyclage : première passe). Remédié dans la fiche : (M1) doublon reconnu sur
  `(décompte, sha256)` sans `kind`, aligné sur `UNIQUE (vat_return_id, sha256)` de 84-1, avertissement
  `VAT_DOCUMENT_ALREADY_ATTACHED`, jamais `500` (AC-6, C-6a-15, test 2) ; (M2) ordre des verrous C-0-8 : sentinelle
  de société avant la ligne `vat_returns` (le verrou de clé étrangère de l'`INSERT` sur `companies` aurait croisé le
  dépôt), `retry_on_deadlock` (AC-4, AC-15, C-6a-16, mutation 12) ; (M3) `404 VAT_RETURN_NOT_FOUND` explicite
  partout (C-0-10, codes dédiés vérifiés à `errors.rs:2287`) ; (M4) montant attendu tiré de l'instantané de 84-1
  (`totals.payableRounded`/`payable`), jamais `amount_due` (C-0-9), plus de cas conditionnel « à défaut » (AC-14,
  T1, Dépendances) ; (M5) lectures par le service de 84-3a sous `EXIGENCE_LIRE_DEPOT` (règles R1-R3, C-3a-12 ;
  AC-10, T4) ; (M6) `securite.tex` (rangs, deux actions d'audit, compteurs recomptés) et gardes G25/G26 (AC-22).
  LOW remédiés : garde `appelants_de_store_document_inventaire_clos` nommée (T3) ; Dépendances 84-1 corrigées
  (`size_bytes >= 0`, pas d'index `(company_id, vat_return_id)`, `DECIMAL(19,4)`, entités `…Record`) ; Q-3a-3
  tranchée (C-6a-14) ; Q-6a-3 alignée sur C-1-15 ; lecture préalable sans verrou pour qu'un identifiant inconnu
  n'écrive aucun fichier (AC-9) ; `uploaded_by` d'une clé d'API précisé (AC-5) ; angle mort pdfium sans délai écrit
  (Sécurité) ; signal de découpage déclaré à l'orchestrateur (Dérogation). Statut laissé `drafted`.
