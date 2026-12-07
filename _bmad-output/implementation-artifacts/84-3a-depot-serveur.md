# Story 84-3a — Le dépôt, côté serveur : `…/vat-returns`

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-07, en autonomie, sur `epic/tva-4-depots` (tête 3d8c680f0 : Epics
81, 82, 88-gels et 83-1a, 83-1b, 83-2a, 83-4a, 83-5a fusionnés ; 83-5b en fiche `ready-for-dev`, non développée).
Lignes citées : ce commit. Les fiches sœurs 84-1 et 84-2 n'existaient pas à l'écriture : ce que cette story en attend
est à la section « Dépendances », et se recontrôle à l'étape 0 du développement (T0). -->

## Story

En tant qu'**assujetti à la TVA (ou son comptable) qui tient ses livres dans Kesh**,
je veux **figer le décompte d'une période dans un brouillon de dépôt, en télécharger le XML tiré de cet instantané,
puis dire à Kesh « j'ai déposé ce décompte »**,
afin que **ce que j'ai envoyé à l'AFC reste conservé tel quel, que Kesh me prévienne si le grand livre a changé entre
le brouillon et le dépôt, et que le dépôt gèle ce qu'il compte**.

- Epic **84** (« Les décomptes TVA déposés », TVA-4 de la conception), story **84-3a** du découpage du kickoff
  (C-0-6) : serveur seul ; l'écran est 84-3b. Fichier d'epic : `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`.
- **Modules touchés** (règle de splitting préventif) : `kesh-api` (routes, service, erreurs, registres, tests),
  `kesh-i18n` (quatre catalogues), `docs/` (`api-external.md`, manuel FR). `kesh-db` seulement si 84-1 ne livre pas une
  lecture attendue (D-1, alors nextest complète). `kesh-core`, `kesh-vat` et le frontend ne changent pas. **Trois
  modules, quatre au plus** : sous le seuil, sans dérogation.
- **Aucune migration** (celle de l'epic est 84-1). **Contrat de l'API** : routes neuves seulement (aucune route
  existante ne change de comportement dans cette story ; le gel, qui en change, est 84-2).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Aucun contrôle visible** : pas de capture d'écran (l'écran est 84-3b).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt) : § 0 (principes 5 et 6), § 4, § 5, **§ 6.1**, § 7.2, § 9.2,
§ 11 risque 5, § 12 TVA-4 ; fichier d'epic (noms partagés) ; fiche 83-5b (XML).

1. **`vat_returns` porte une ligne par dépôt, jamais réécrite après le dépôt** ; un instantané des réglages (méthode,
   périodicité, mode), `figures` par chiffre, `rounding_5ct`, `xml_sha256`, `amount_due`, `filed_at`, `filed_by` ;
   `vat_return_lines`, instantané **par valeur** des lignes comptées (§ 6.1).
2. **« J'ai déposé ce décompte »** gèle les écritures comptées et la période (84-2), et Kesh **propose** d'avancer
   `books_locked_through` à la fin de la période déposée, **sans l'imposer** (§ 6.1).
3. **Le XML** est celui d'eCH-0217 2.0.0 : `typeOfSubmission` 1 (premier dépôt), 2 (rectificatif, 84-4a), 3
   (concordance, 84-5) ; arrondi aux 5 centimes de 500/510 facultatif, « confirmé au dépôt » (§ 5).
4. **Kesh refuse l'impossible, avertit sur le discutable** (§ 0.5) ; **signaler, jamais bloquer, sauf certitude**
   (consignes de l'epic).
5. **Générique** : méthode effective servie ; TDFN et forfait refusés comme le formulaire jusqu'à l'Epic 86 ; toutes
   les périodicités ; aucun nom de code du jeu suisse en dur.
6. **Contrat** (§ 9.2) : routes neuves `/api/v1/vat-returns…` ; `docs/api-external.md` suit.
7. **Conservation** : un dépôt ne se supprime jamais (art. 70 LTVA) ; seul un brouillon se supprime.

## Contexte au code (relevé à la tête 3d8c680f0)

- **Le formulaire** : `crates/kesh-api/src/services/formulaire_tva.rs`.
  `formulaire_tva_et_entree_sur(conn, acces, aujourd_hui, year, period)` (`:112`) lit et calcule **sur une connexion
  donnée** — utilisable dans une transaction d'écriture (`&mut *tx`) ; ordre des refus : `year_not_set`
  (`reglage_et_inscriptions`, `:46`), `404 VAT_PERIOD_NOT_FOUND` (`periode_du_chemin`, `:91`), puis
  `motif_d_indisponibilite` (`kesh-core/src/accounting/vat_form.rs:398` : `method_not_served` pour TDFN/forfait,
  `consideration_not_served`, `not_registered`). `periodes_de_l_annee_tva` (`:216`) rend la liste des périodes
  (`PeriodesDeLAnnee`, `:201`). `inscriptions_suisses` (`:262`), `numero_tva_a_la_date` (`:277`).
  `cle_du_titre_d_avertissement` (`:291`).
- **Routes du formulaire** : `crates/kesh-api/src/routes/vat_periods.rs` (`get_vat_periods`, `get_vat_period_form`,
  `export_vat_period_form`) ; montées dans `authenticated_routes` (`crates/kesh-api/src/lib.rs:1449-1462`).
  `annee_du_chemin` (`routes/vat_settings.rs`) juge l'année (`400`).
- **Le formulaire calculé** : `FormulaireTva` (`vat_form.rs:810`, `Serialize` seul) — `period`
  (`PeriodeDuFormulaire`, `:734` : `calendar_from/till`, `from/till` assujetties, `provisional`), `consideration`,
  `round_payable_to_5ct`, `figures` (`MontantDuChiffre`), `supplies_per_rate`, `acquisitions` (`LigneParTaux`,
  `:758`), `totals` (`:771`), `lines` (`LigneDuFormulaire`, `:785`, avec `contributions`, `Contribution` `:525` :
  `chiffre`, `rate`, `part`, `amount`), `warnings` (`blocking`, `:697`). `est_provisoire(fin, aujourd_hui)` =
  `fin >= aujourd_hui` (`:319`).
- **La crate XML** : `kesh_vat::generate(&VatReturn, &Options) -> Result<Declaration, Rejection>`
  (`crates/kesh-vat/src/lib.rs:165`) ; `Declaration { xml: String, payable_tax: Amount, warnings }` (`:127`).
- **Exigences** : `EXIGENCES_FORMULAIRE_TVA` (`services/rapports.rs:173`, tous rôles, clés admises). Règles des
  services R1-R8 (`services/mod.rs`) : un service **lit** (`Lecture`) et trace (`Trace`), il n'écrit pas les livres ;
  les écritures se font au handler par transaction et dépôt `kesh-db` (patron : `routes/vat_settings.rs`, `:650` à
  `:900`, verrou optimiste `before.version != body.version` → `DbError::OptimisticLockConflict`, `:728`, audit
  `audit_log::insert_in_tx` dans la même transaction, `:468`).
- **RBAC** : `comptable_routes` (`lib.rs:671`, `require_comptable_role`, Admin hérite) ; `authenticated_routes`
  (`lib.rs:1358`, tous rôles). Clés d'API : une clé `read` n'atteint que les méthodes sûres
  (`middleware/auth.rs:188`, `is_safe_method`) ; une clé `read-write` atteint les `POST`/`DELETE` du rang de son
  créateur. Pas de `require_not_pat` (réservé aux routes d'administration).
- **Acteur d'audit** : `Acteur { user_id, api_key_id }` (`kesh-db/src/entities/audit_log.rs:173`) et
  `NewAuditLogEntry::for_actor(user_id, api_key_id, action, …)` (`:238`) — jamais `NewAuditLogEntry::user(` (garde
  `tests/audit_acteur_garde.rs`).
- **Verrou de période** : `companies.books_locked_through` (`entities/company.rs:190`) ; pose par
  `POST /api/v1/companies/current/books-lock` (`lib.rs:762`, Admin + Comptable, `routes/companies.rs:699`) ;
  `companies::lock_books` (`kesh-db/src/repositories/companies.rs:1204`) refuse une borne `>= aujourd'hui`
  (`BOOKS_LOCK_BOUND_NOT_PAST`, `:1216`) et une borne `<=` la borne actuelle (`:1238`).
- **Accroche déjà posée pour les dépôts** : `vat_settings::year_has_filed_period` (`kesh-db/src/repositories/vat_settings.rs:161`,
  rend `false`, marqueur `ACCROCHE-TVA-4`) — branchée par 84-1 ; `GelFacts.vat_returns_filed` et
  `Gel::VatReturnFiled` (`kesh-core/src/accounting/freezes.rs:190`, `journal_entries.rs:1913`, `:2190`,
  `project_reassignment.rs:412`) — alimentés par 84-2.
- **Registres** : `crates/kesh-api/tests/audit_route_registry.rs` (tuples `(méthode, handler, Status, Rejeu)`,
  `:600-630` ; compte `traced` asserté à **176**, `:1374`) ; `crates/kesh-api/src/audit_labels.rs` (`ENTITY_TYPES`,
  `:24` ; `ACTIONS`, `:76`) et ses clés `audit-log-entity-*` / `audit-log-action-*` (`messages.ftl`, ex. `:3979`,
  `:5103`) ; `tests/services_motif.rs` (`TABLE_DES_TRACES`, `:439`).
- **SHA-256** : `sha2 = "0.10"` (`crates/kesh-api/Cargo.toml:55`), patron `format!("{:x}", Sha256::digest(bytes))`
  (`document_storage.rs:433`).
- **Verrou de société** : `SELECT id FROM companies WHERE id = ? FOR UPDATE` (patron `verrouiller_societe`,
  `kesh-db/src/repositories/mcp_prompts.rs:315`).
- **Documentation** : `docs/api-external.md` § 7 (tableau des ressources, ligne « Décompte de TVA », `:246`) ;
  manuel `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` § `sec:decompte-tva` (`:521`) ;
  `docs/manual/fr/chapitres/administration/securite.tex` (rôles et actions d'audit, ex. `:122`).

## Décisions de la fiche (C-3a-k : à reporter au registre par l'orchestrateur)

- **C-3a-1 — Le brouillon fige tout ce qui fait le XML.** À sa création, Kesh calcule le formulaire (même calcul que
  `…/form`) **et** l'en-tête du XML (UID, nom de la société, instant de génération = instant de la création,
  `productVersion` du binaire, texte du chiffre 280), et les fige dans l'instantané (D-1). Le XML de l'instantané est
  donc **déterministe** : deux téléchargements, avant ou après le dépôt, rendent les mêmes octets, et le
  `xml_sha256` calculé au dépôt est celui du fichier que l'utilisateur a téléchargé. Alternatives : recalculer l'en-tête
  à chaque téléchargement (le `sha256` changerait à chaque fois avec `generationTime`) ; garder les octets en base
  (aucune colonne dans les noms partagés ; la pièce `xml_sent` de 84-6a garde, elle, le fichier réellement envoyé).
  Réversible.
- **C-3a-2 — Un brouillon ne naît que s'il produit un XML.** La création génère une fois le XML (sans le garder) et
  refuse comme 83-5b : `409 VAT_XML_FORM_NOT_FILEABLE` (avertissement bloquant du formulaire) et `422 VAT_XML_REJECTED`
  (refus de la conversion ou de la crate). Certitude : un tel décompte ne peut pas être déposé par fichier. Motif :
  `GET …/xml` d'un brouillon ne peut alors échouer que sur un invariant rompu. Alternative : brouillon admis, refus au
  téléchargement ; écartée (un brouillon sans XML ne sert à rien et gèlerait la période au dépôt).
- **C-3a-3 — Période non finie : refusée à la création** (`409 VAT_RETURN_PERIOD_NOT_ENDED`, code neuf, motivé :
  absent des noms partagés). Une période est finie quand `est_provisoire(fin assujettie, aujourd'hui)` est faux, c'est-à-dire
  quand le jour de Zurich est **postérieur** à son dernier jour assujetti. Certitude : le dépôt gèlerait la période
  (`VAT_PERIOD_FILED`, 84-2) alors que des opérations y sont encore à saisir ; le portail n'accepte pas un décompte
  d'une période en cours. Le formulaire et le XML de 83-5b restent servis pour une période provisoire (aperçu).
  Le contrôle est rejoué au dépôt (défense : il ne peut qu'être vrai, le temps avançant). Question Q-3a-1.
- **C-3a-4 — Un seul brouillon par période** : une seconde création pour une période qui a déjà un brouillon (tout
  `kind`) → `409 VAT_RETURN_DRAFT_EXISTS` (code neuf, motivé : absent des noms partagés), `details.existingId`. Pour
  recalculer, l'utilisateur supprime le brouillon et en crée un autre. Alternative : remplacer le brouillon en place ;
  écartée (deux utilisateurs se l'écraseraient en silence). Réversible.
- **C-3a-5 — `POST /` ne crée ici que `kind = initial`.** `kind` facultatif, défaut `initial` ; `correction` →
  `400 VALIDATION_ERROR` qui renvoie à `POST /{id}/corrections` (84-4a) ; `annual` → `400 VALIDATION_ERROR` (84-5
  élargit, avec la période `0`). Une période qui a une version déposée (statut `filed`, `reopened` ou `superseded`) →
  `409 VAT_RETURN_ALREADY_FILED`, `details: { existingId, status, revision }` (la correction passe par la réouverture,
  84-4a).
- **C-3a-6 — Brouillon périmé : accusé explicite, refus seulement sur certitude.** Au dépôt, Kesh recalcule le
  formulaire de la période **sur la connexion de la transaction**, après avoir verrouillé le brouillon, et le compare à
  l'instantané (chiffres, lignes par taux, ensemble des lignes comptées et de leurs valeurs) et à l'en-tête figé (UID,
  nom). Écart → `409 VAT_RETURN_STALE` (`acknowledgeable: true`, écarts listés) tant que la demande ne porte pas
  `acknowledgeStale: true` ; avec l'accusé, le dépôt se fait **sur l'instantané** (ce qui a été envoyé), l'audit écrit
  l'accusé et les écarts. **Certitude** (refus sans accusé possible, `acknowledgeable: false`) : le réglage de l'année
  a changé (méthode, périodicité ou mode de l'instantané différents du réglage actuel) ou le formulaire n'est plus
  servi (`VAT_FORM_UNAVAILABLE` au recalcul) — l'instantané ne décrit plus la période selon le réglage qui gouverne
  (§ 0.4). Alternative : refus systématique ; écartée par la consigne « signaler, jamais bloquer, sauf certitude ».
- **C-3a-7 — `filed_at` est l'instant du geste** (horloge de l'application, `maintenant()`), non une date saisie : le
  geste dit « j'ai déposé », la quittance du portail (pièce de 84-6a) dit quand. Alternative : date saisie ; écartée
  (aucune source, et rien ne la contrôle). Réversible (champ facultatif ajoutable).
- **C-3a-8 — `amount_due` = `payableTax` du XML** (500 positif, 510 négatif, au `rounding_5ct` du brouillon), fixé à
  la création : c'est le montant que l'AFC calcule depuis le fichier (C-5b-3). 84-6a le fait confirmer depuis le PDF
  du portail (`PUT …/payment`).
- **C-3a-9 — `rounding_5ct`** : champ facultatif `roundPayableTo5ct` de la création, défaut le réglage de l'année
  (`FormulaireTva.round_payable_to_5ct`) ; il gouverne le XML de l'instantané, sans paramètre au téléchargement.
- **C-3a-10 — `businessReferenceId` du XML d'un dépôt** : `kesh-<from>_<till>-<type>-<id>` (patron de C-5b-9 plus
  l'identifiant du dépôt, comme C-5b-9 le prévoit), ≤ 48 caractères ; calculé, non stocké (l'identifiant n'existe
  qu'après l'insertion). `typeOfSubmission` par `kind` : `initial` → 1, `correction` → 2, `annual` → 3 (contenu de
  delta servi par 84-5 ; jusque-là `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, inatteignable ici puisque `POST /` ne crée
  pas d'`annual`). `match` exhaustif, sans joker.
- **C-3a-11 — Sérialisation par un verrou de société** : la création et le dépôt prennent d'abord
  `SELECT id FROM companies WHERE id = ? FOR UPDATE` (patron `verrouiller_societe`), puis la ligne du décompte
  `FOR UPDATE` (dépôt, suppression). Deux créations concurrentes de la même période ne font donc pas deux brouillons,
  et deux dépôts concurrents pas deux versions déposées, sans contrainte unique partielle (que MariaDB n'a pas).
- **C-3a-12 — Lectures par un service, écritures au handler.** `services/depots_tva.rs` (neuf) porte les lectures
  (liste, détail, lignes, XML) avec leurs `Exigence`s, et les fonctions **pures** (instantané ↔ formulaire, écarts,
  type de dépôt). `routes/vat_returns.rs` (neuf) porte les trois écritures (transaction, dépôt 84-1, audit), comme
  `routes/vat_settings.rs`. Motif : règle R4 des services.
- **C-3a-13 — Le téléchargement du XML d'un dépôt est tracé** : `report.exported`, `details_json` `{ "report_type":
  "vat-return", "format": "xml", "vat_return_id", "year", "period", "kind", "revision", "status", "submission_type" }`,
  écrit après un rendu réussi, par la fonction de trace du XML de 83-5b (C-5b-16), élargie d'un paramètre de détails ou
  doublée d'une sœur dans `services/rapports.rs` (au choix de T0, écrit au Change Log). Ligne neuve à
  `TABLE_DES_TRACES`. Les lectures `GET /`, `GET /{id}`, `GET /{id}/lines` ne tracent pas (comme
  `GET /vat-periods/{year}`). Alternative : ne pas tracer ; écartée (tout export de Kesh se trace).
- **C-3a-14 — `year` obligatoire à `GET /`** (`400 VALIDATION_ERROR` sinon) : la réponse porte, pour chaque période
  de l'année, son statut de dépôt, ce qui n'a de sens que par année. Réversible (un appel sans année listerait tout).
- **C-3a-15 — Introuvable = `404 NOT_FOUND`** générique (`DbError::NotFound`), y compris pour le décompte d'une autre
  société : pas de code neuf, et aucune fuite d'existence.
- **C-3a-16 — La suppression d'un brouillon est physique** (ligne et ses lignes d'instantané) : un brouillon n'est
  pas un dépôt et n'a rien à conserver ; l'audit `vat_return.draft_deleted` garde l'essentiel (année, période, `kind`,
  `revision`, `amount_due`, chiffres 500/510). Verrou optimiste par corps `{ version }`.
- **C-3a-17 — Le XML d'un dépôt relu après une mise à jour du binaire** est régénéré depuis l'instantané (en-tête
  figé, `productVersion` compris) ; si l'écrivain de la crate a changé, les octets peuvent différer : le compte rendu
  du téléchargement porte `matchesFiledSha256` (vrai, faux, ou `null` pour un brouillon), et le manuel le dit. La pièce
  `xml_sent` (84-6a) reste la preuve. Question Q-3a-2.

## Critères d'acceptation

### Les routes et leurs rangs

**AC-1 — Sept routes, montées et rangées.** Dans `lib.rs` :
- `authenticated_routes` (tous rôles, clés `read` admises) : `GET /api/v1/vat-returns` (`?year=`),
  `GET /api/v1/vat-returns/{id}`, `GET /api/v1/vat-returns/{id}/lines`, `GET /api/v1/vat-returns/{id}/xml` ;
- `comptable_routes` (Comptable et Administrateur ; clés `read-write` du même rang ; une clé `read` arrêtée par
  `is_safe_method`) : `POST /api/v1/vat-returns`, `POST /api/v1/vat-returns/{id}/file`,
  `DELETE /api/v1/vat-returns/{id}`.
Chaque service exige sa constante (règle R3) : `EXIGENCE_LIRE_DEPOT` (`Role::Consultation`, `portee_mcp: None`) ;
`EXIGENCE_DEPOSER` (`Role::Comptable`, `portee_mcp: None`), contrôlée aussi par les handlers d'écriture avant toute
lecture. Société : `current_user.company_id`, jamais un paramètre ; un décompte d'une autre société → `404 NOT_FOUND`
(C-3a-15). Aucun outil MCP. Tests e2e (`crates/kesh-api/tests/vat_returns_e2e.rs`, neuf) : Consultation lit (200)
et reçoit `403` sur les trois écritures ; Comptable et Administrateur écrivent ; clé `read` : `GET` 200, `POST` 403 ;
clé `read-write` d'un Comptable : `POST` 201 ; société B ne voit ni ne dépose ni ne supprime un décompte de la
société A (404), et `GET /?year=` de B ne le liste pas.

### Créer le brouillon

**AC-2 — `POST /api/v1/vat-returns`.** Corps `{ year: i32, period: u32, kind?: "initial", roundPayableTo5ct?: bool }`
(extraction par un extracteur de validation du dépôt, `impl_validation_extractor!`, pour un `400 VALIDATION_ERROR`
au format de l'API). **Ordre des contrôles**, chacun testé :
1. forme du corps (`400`) ; `kind` ≠ `initial` → `400` qui nomme `kind` (C-3a-5) ;
2. transaction ; verrou de société (C-3a-11) ;
3. **exactement** les refus du formulaire, par `formulaire_tva_et_entree_sur(&mut *tx, …)` — `409
   VAT_FORM_UNAVAILABLE` (`year_not_set`, `not_registered`, `method_not_served` pour une année en TDFN ou en taux
   forfaitaire, avec `details.method`, `consideration_not_served`), `404 VAT_PERIOD_NOT_FOUND` ; aucun contrôle
   recopié ;
4. période non finie → `409 VAT_RETURN_PERIOD_NOT_ENDED` (`details: { year, period, till }`) (C-3a-3) ;
5. une version déposée de la période → `409 VAT_RETURN_ALREADY_FILED` ; un brouillon → `409 VAT_RETURN_DRAFT_EXISTS`
   (C-3a-4, C-3a-5) ;
6. avertissement bloquant → `409 VAT_XML_FORM_NOT_FILEABLE`, refus de conversion ou de crate → `422
   VAT_XML_REJECTED`, **mêmes corps** que 83-5b (même fonction, D-3) ;
7. insertion par le dépôt de 84-1 (brouillon `status = draft`, `kind = initial`, `revision = 1`, réglages de
   l'instantané, `figures`, lignes, `rounding_5ct`, `amount_due`), audit `vat_return.created`, commit ; `201`, corps =
   le décompte (AC-5), en-tête `Location`.
Aucun refus n'écrit de trace ni de ligne. Tests e2e : chaque refus, dans l'ordre (un corps fautif sur une année non
réglée rend `400`, non `409`) ; une année en TDFN → `409 VAT_FORM_UNAVAILABLE` `method_not_served` (même corps que
`GET …/form`, comparé) ; une période en cours (horloge arrêtée sur son dernier jour, `common::horloge::avec_horloge`)
→ `409 VAT_RETURN_PERIOD_NOT_ENDED`, le lendemain → `201` ; deux créations de la même période → `201` puis `409
VAT_RETURN_DRAFT_EXISTS` avec `existingId`.

**AC-3 — L'instantané est le formulaire de `…/form`, ligne pour ligne.** Après création, pour la même période et la
même horloge : `GET /{id}` porte les chiffres, lignes par taux, acquisitions et totaux **égaux** à ceux de
`GET /api/v1/vat-periods/{year}/{period}/form` ; `GET /{id}/lines` porte une ligne d'instantané par contribution des
lignes du formulaire (ou la forme que 84-1 livre, D-1), avec `journal_entry_id`, `journal_entry_line_id`,
`entry_date`, `account_number`, `vat_code`, `vat_role`, `amount`, `base_amount`, `form_box`, `rate` égaux aux valeurs
du formulaire. Test e2e : ventes à deux taux, achat, acquisition, diminution (235), une ligne `DE` ignorée (absente de
l'instantané). **Mutation prescrite** : faire lire au service le formulaire par `formulaire_tva_et_entree` (autre
connexion, hors transaction) au lieu de `…_sur(&mut *tx, …)` — le test de cohérence de l'AC-8 (écriture concurrente)
doit rougir.

**AC-4 — L'en-tête figé (C-3a-1).** L'instantané garde UID (inscription suisse qui couvre le dernier jour assujetti,
`numero_tva_a_la_date`, lue sur la connexion de la transaction par `vat_settings::load_for_company_on`), nom de la
société, instant de génération (= `created_at`, horloge de l'application, jamais `Utc::now()` — garde
`date_du_jour_garde.rs`), `productVersion` (`env!("CARGO_PKG_VERSION")`) et texte du 280 (C-5b-11, fonction de 83-5b).
Un `None` d'UID est un invariant rompu (`AppError::Internal`, comme C-5b-7). Test e2e : changer le nom de la société
après la création ne change pas un octet du XML du brouillon ; `generationTime` = instant de la création.

### Lire

**AC-5 — `GET /{id}` : le décompte.** JSON camelCase : `id, year, period, periodStart, periodEnd, kind, revision,
status, method, periodicity, consideration, roundPayableTo5ct` (celui du brouillon, `rounding_5ct`), `figures`
(`[{ box, amount }]` dans l'ordre de `CHIFFRES_DU_FORMULAIRE`), `suppliesPerRate`, `acquisitions`, `totals`,
`amountDue, xmlSha256, rfReference, filedAt, filedBy, supersedesId, settlementEntryId, reopenedAt, reopenedBy,
reopenReason, version, createdAt, createdBy, updatedAt` ; montants en chaînes (convention de Kesh). Les champs
d'autres stories (`rfReference`, `reopen*`, `settlementEntryId`) sont rendus tels que la base les porte (nuls ici).
Lecture sans trace. Test : chaque champ ; `404` pour un identifiant inconnu et pour une autre société.

**AC-6 — `GET /{id}/lines` : les lignes de l'instantané**, triées par `entry_date`, `journal_entry_id`,
`journal_entry_line_id`, `form_box` ; toutes rendues (pas de pagination : même volume que les `lines` du
formulaire). Lecture sans trace.

**AC-7 — `GET /?year=` : les décomptes de l'année et le statut de chaque période.** `year` obligatoire (`400`
sinon, C-3a-14), jugé par `annee_du_chemin`. Réponse `{ year, periods: [...], returns: [...] }` :
- `returns` : tous les décomptes de la société dont `year` est l'année (brouillons, déposés, rouverts, remplacés),
  forme courte (`id, period, kind, revision, status, amountDue, filedAt, createdAt, version`), triés par période puis
  révision ;
- `periods` : pour une année réglée, les périodes de `periodes_de_l_annee_tva` (83-1b, réemployée telle quelle : bornes,
  `provisional`, `available`, `unavailableReason`), chacune avec `filing: { status, currentReturnId, revision,
  filedAt, draftId }` où `status` ∈ `none | draft | filed | reopened` : `filed`/`reopened` d'après la version la plus
  haute non `superseded` ; `draft` si seul un brouillon existe ; `draftId` quand un brouillon existe (un rectificatif
  en préparation d'une période rouverte, 84-4a, donne `reopened` et `draftId`) ; `none` sinon. Année non réglée :
  `periods: []` et `returns` tels quels (pas de `409` : la liste d'un dépôt passé reste lisible si le réglage
  disparaissait). La règle de statut est **une fonction pure** (`statut_de_la_periode(&[VatReturnResume]) ->
  StatutDepot`), testée sans base sur chaque combinaison, dont `superseded` + `filed` (→ `filed`, révision 2).
Lecture sans trace. Test e2e : année trimestrielle avec T1 déposé, T2 en brouillon, T3 et T4 sans rien ; année
mensuelle (douze périodes) ; année en TDFN : `periods` aux `unavailableReason = method_not_served`.

### Le XML de l'instantané

**AC-8 — `GET /{id}/xml`.** Rend le XML **de l'instantané**, jamais du grand livre courant : le service reconstruit
le `FormulaireTva` de l'instantané (fonction pure `formulaire_de_l_instantane`, D-1) et l'`Entete` figé, puis appelle
la production pure de 83-5b (D-3) avec `typeOfSubmission` par `kind` (C-3a-10), `businessReferenceId` de C-3a-10,
l'arrondi `rounding_5ct`. Réponse comme 83-5b : `200`, `application/xml; charset=utf-8`, `Content-Disposition` au nom
de la fonction de 83-5b (bornes du fichier, suffixe `-rectificatif` pour `kind = correction`), en-tête
`Kesh-Vat-Xml-Report` (même codage, mêmes bornes 3 072 / 4 096 octets) augmenté de `vatReturnId`, `status`,
`matchesFiledSha256` (C-3a-17) ; la remarque `PORTAL_500_510_FALSE_DIFFERENCE` toujours présente. Trace
`report.exported` de C-3a-13 après le rendu. **Tests e2e** :
(a) après création, modifier puis supprimer une écriture comptée (avant tout dépôt, aucun gel) : le XML du brouillon
ne change pas d'un octet (comparaison à celui téléchargé avant) — le test qui rougit si l'XML était tiré du grand livre ;
(b) deux téléchargements à des instants différents (horloge avancée) rendent les mêmes octets ;
(c) après le dépôt, `sha256(corps) == xmlSha256` du décompte et `matchesFiledSha256: true` ;
(d) `typeOfSubmission` = 1 pour un `initial` ; un `correction` posé par SQL direct (84-4a non encore livrée) rend 2
et le suffixe `-rectificatif` ;
(e) trace `report.exported` aux détails de C-3a-13, `actor_type = 'api_key'` pour une clé, aucune trace sur `404`.
**Mutation prescrite** : remplacer, dans le service, la reconstruction depuis l'instantané par un appel à
`formulaire_tva_et_entree` → (a) rougit.

### Déposer

**AC-9 — `POST /{id}/file` : « J'ai déposé ce décompte ».** Corps `{ version: i32, acknowledgeStale?: bool }`.
Ordre, chacun testé :
1. forme (`400`) ;
2. transaction ; verrou de société, puis `SELECT … FROM vat_returns WHERE id = ? AND company_id = ? FOR UPDATE`
   (**avant** tout recalcul : D-2) ; absent → `404` ; `status ≠ draft` → `409 VAT_RETURN_ALREADY_FILED`
   (`details: { status }`) ; `version` ≠ → `409 OPTIMISTIC_LOCK_CONFLICT` ;
3. une autre version déposée de la période (statut `filed` ou `reopened` hors chaîne `supersedes_id` de ce
   brouillon) → `409 VAT_RETURN_ALREADY_FILED` (défense : C-3a-4/C-3a-5 l'empêchent à la création) ;
4. période non finie → `409 VAT_RETURN_PERIOD_NOT_ENDED` (défense) ;
5. recalcul et comparaison (AC-10) ; périmé sans accusé → `409 VAT_RETURN_STALE` ;
6. génération du XML de l'instantané (même fonction que l'AC-8), `xml_sha256` = SHA-256 hexadécimal minuscule de
   ses octets ;
7. dépôt 84-1 : `status = filed`, `filed_at` = instant de l'horloge (C-3a-7), `filed_by`, `xml_sha256`, `version`
   + 1 ; pour un `correction`, la version précédente passe `superseded` (transition livrée par 84-1, appelée ici sans
   autre logique ; règle propre à 84-4a) ; audit `vat_return.filed` ; commit.
Réponse `200` : `{ vatReturn: <AC-5>, staleAcknowledged: bool, booksLock: { current, proposedThrough, canAdvance } }`
(AC-11). Tests e2e : dépôt nominal ; double dépôt (`409 VAT_RETURN_ALREADY_FILED`) ; version périmée (`409
OPTIMISTIC_LOCK_CONFLICT`) ; clé `read-write` → `actor_type = 'api_key'` à l'audit.

**AC-10 — Brouillon périmé (C-3a-6).** La comparaison est une **fonction pure**
`ecarts(&instantane, &FormulaireTva recalculé, &EnteteActuel) -> Ecarts` (`services/depots_tva.rs`), qui rend :
`figures: [{ box, snapshot, ledger }]` (chiffres qui diffèrent, `CHIFFRES_DU_FORMULAIRE` entiers comparés, 500/510
compris par `totals`), `rates` (lignes par taux qui diffèrent), `linesAdded`, `linesRemoved`, `linesChanged` (comptes,
et au plus vingt identifiants de ligne chacun), `header: { uid, organisationName }` (booléens) ; `settingsChanged`
(méthode, périodicité ou mode de l'instantané ≠ réglage actuel). Refus `409 VAT_RETURN_STALE`, `details: { ...Ecarts,
acknowledgeable }`. `acknowledgeable: false` si `settingsChanged`, ou si le recalcul rend `409 VAT_FORM_UNAVAILABLE`
(alors `details.reason` reprend son motif, `figures` vide) — refus même avec `acknowledgeStale: true`. Sinon, avec
`acknowledgeStale: true`, le dépôt se fait sur l'instantané, `staleAcknowledged: true`, et l'audit porte
`stale_acknowledged: true` et les écarts. Aucun écart : `acknowledgeStale` est sans effet (`staleAcknowledged:
false`). La même fonction donne le delta par chiffre de 84-4a (`ecart_des_chiffres`, publique dans le module).
Tests unitaires (sans base) : chaque nature d'écart seule ; une ligne au même montant mais au code changé
(`linesChanged`) ; une ligne au montant changé de 0,0001 ; aucun écart ; plus de vingt lignes (troncature, comptes
exacts). Tests e2e : (i) écriture comptée modifiée après la création → `409 VAT_RETURN_STALE`
(`acknowledgeable: true`, `linesChanged: 1`, chiffre 200 listé) ; avec accusé → `200`, `xmlSha256` = celui de
l'instantané (non du grand livre), audit à `stale_acknowledged: true` ; (ii) écriture codée neuve datée de la période
→ `linesAdded: 1` ; (iii) réglage de l'année passé en TDFN après la création → `409 VAT_RETURN_STALE`
`acknowledgeable: false` même avec accusé ; (iv) nom de la société changé seul → `header.organisationName: true`,
accusé requis. **Mutation prescrite** : faire rendre `Ecarts` vide par la comparaison → (i) rougit ; ignorer
`settingsChanged` → (iii) rougit.

**AC-11 — Le verrou de période proposé, jamais posé.** `booksLock.current` = `books_locked_through` (lu dans la
transaction) ; `proposedThrough` = `period_end` du décompte si `current` est nul ou antérieur, **et** si
`period_end` < aujourd'hui (condition de `lock_books`, `BOOKS_LOCK_BOUND_NOT_PAST`) ; sinon `null` ; `canAdvance` =
`proposedThrough` non nul. Le dépôt **n'écrit pas** `books_locked_through` : l'avancer est le geste existant
`POST /api/v1/companies/current/books-lock` (même rang, déjà audité `books.locked`). Tests e2e : borne nulle →
proposée ; borne déjà au-delà de la fin → `null` ; après le dépôt, `books_locked_through` inchangé en base ; puis
l'appel à `books-lock` avec `proposedThrough` → `200`. **Mutation prescrite** : écrire la borne au dépôt → le test
« inchangé » rougit.

**AC-12 — Le dépôt gèle (avec 84-2).** Après le dépôt, un `PUT` d'une écriture comptée → `409 VAT_RETURN_FROZEN` et
la création d'une ligne codée datée de la période → `409 VAT_PERIOD_FILED` (codes de 84-2). Test e2e de bout en bout
dans `vat_returns_e2e.rs`, écrit dans cette story ; si 84-2 n'est pas encore fusionnée au moment du développement,
il est écrit et marqué `#[ignore = "84-2"]`, et l'orchestrateur le retire à l'intégration (écrit au Dev Agent Record).
**Verrou** (D-2) : test à deux connexions — la transaction de dépôt tient la ligne du décompte (`FOR UPDATE`, pas
encore commise) ; une seconde connexion à `innodb_lock_wait_timeout = 1` tente la garde d'écriture d'une ligne datée
de la période → elle attend puis échoue en 1205 (verrou), elle ne passe pas.

### Supprimer

**AC-13 — `DELETE /{id}`.** Corps `{ version: i32 }`. Brouillon seulement : `status ≠ draft` → `409
VAT_RETURN_IMMUTABLE` (`details: { status }`) ; `version` ≠ → `409 OPTIMISTIC_LOCK_CONFLICT` ; absent → `404`.
Suppression physique (C-3a-16) par le dépôt 84-1, audit `vat_return.draft_deleted`, `204`. Après suppression, une
nouvelle création de la période est admise. Tests e2e : chaque cas ; un dépôt déposé, rouvert ou remplacé (posés par
SQL direct pour les deux derniers) → `409 VAT_RETURN_IMMUTABLE`, la ligne et ses lignes d'instantané restent.
**Mutation prescrite** : retirer le contrôle de statut → le test du déposé rougit.

### Erreurs, audit, registres

**AC-14 — Erreurs.** Variantes neuves d'`AppError` (`errors.rs`), corps `coded_response` (patron
`VatFormUnavailable`, `errors.rs:4905`) : `VatReturnAlreadyFiled { existing_id, status, revision }` (409
`VAT_RETURN_ALREADY_FILED`), `VatReturnDraftExists { existing_id }` (409 `VAT_RETURN_DRAFT_EXISTS`),
`VatReturnPeriodNotEnded { year, period, till }` (409 `VAT_RETURN_PERIOD_NOT_ENDED`), `VatReturnStale(Ecarts)` (409
`VAT_RETURN_STALE`), `VatReturnImmutable { status }` (409 `VAT_RETURN_IMMUTABLE`). Si 84-1 ou 84-2 déclare déjà l'une
de ces variantes (`VAT_RETURN_IMMUTABLE` est partagé avec 84-6a), elle est réemployée, non doublée (T0). Messages
traduits (AC-16).

**AC-15 — Audit.** Trois actions, entité `vat_return`, `entity_id` = id du décompte, acteur par `for_actor`
(clé comprise), écrites **dans la transaction** de l'écriture :
- `vat_return.created` : `{ year, period, kind, revision, period_start, period_end, method, periodicity,
  consideration, rounding_5ct, amount_due, lines }` (nombre de lignes de l'instantané) ;
- `vat_return.filed` : `{ year, period, kind, revision, period_start, period_end, xml_sha256, amount_due,
  stale_acknowledged, stale }` (`stale` : les écarts de l'AC-10, ou `null`) ;
- `vat_return.draft_deleted` : `{ year, period, kind, revision, amount_due }`.
Snake_case ; aucune donnée personnelle. `audit_labels.rs` : `vat_return` à `ENTITY_TYPES` et les trois actions à
`ACTIONS` (ordre trié) ; clés `audit-log-entity-vat-return`, `audit-log-action-vat-return-created`, `-filed`,
`-draft-deleted` dans les quatre catalogues ; la garde `tests/audit_label_registry.rs` reste verte.
`audit_route_registry.rs` : trois tuples `("post", "vat_returns::create_vat_return", Traced,
SansEcritureAuJournal)`, `("post", "vat_returns::file_vat_return", …)`, `("delete", "vat_returns::delete_vat_return",
…)`, commentaire de story ; **compteurs recomptés à la source** (`traced`, partitions de
`the_registry_partition_is_what_the_story_declares` et `the_replay_partition_is_what_the_story_declares`, messages et
commentaires datés) — jamais additionnés de confiance (l'ordre de fusion avec l'Epic 83 et les autres stories de
l'epic décide des nombres). Rejeu : la classification (enveloppe `retry_app_on_deadlock` ou non) se décide au
patron de `routes/vat_settings.rs` et s'écrit au tuple. Tests e2e : une trace par geste réussi, aucune sur refus, la
trace d'un geste refusé après le verrou (stale, already filed) absente (rollback).

**AC-16 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, bloc `# Story 84-3a`) :
`error-vat-return-already-filed`, `error-vat-return-draft-exists`, `error-vat-return-period-not-ended` (variables
`$year`, `$period`, `$till` en date suisse), `error-vat-return-stale`, `error-vat-return-stale-not-acknowledgeable`,
`error-vat-return-immutable`, et les quatre clés d'audit de l'AC-15. Textes FR : phrases pour l'utilisateur, qui disent
quoi faire (« Supprimez le brouillon et recréez-le pour reprendre les chiffres du grand livre » ; « Un décompte déposé
ne se supprime pas ; pour le corriger, rouvrez-le »). Aucun nom de code du jeu suisse dans les textes. Garde des clés :
chaque clé neuve dans les quatre catalogues (garde existante de `textes_coherents.rs` ou celle des erreurs). Le
frontend n'est pas touché : `sitesTotal` d'`i18n-keys.test.ts` inchangé (vérifié par `front.sh`, le test le recompte).

### Documentation

**AC-17 — `docs/api-external.md`.** Section neuve « Les décomptes déposés — `/api/v1/vat-returns` » (après les routes
du décompte de 83-1b/83-5b) : les sept routes, leurs corps et réponses, rangs et clés, ordre des contrôles, refus et
codes, le brouillon figé, le XML de l'instantané (déterministe, `businessReferenceId`, `matchesFiledSha256`), le
brouillon périmé et l'accusé, le verrou proposé (et l'appel à `books-lock`), la trace d'un téléchargement ;
« (*depuis la release de l'Epic 84*) ». Ligne neuve au tableau des ressources (§ 7, à côté de `:246`). Gardes G25,
G26 (`textes_coherents.rs`) vertes.

**AC-18 — Manuel FR (section serveur minimale ; `.tex` seul, aucun PDF).**
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` : sous-section « Déposer un décompte » dans
`sec:decompte-tva`, **minimale** (ce qu'est un dépôt figé, le XML tiré de l'instantané, le brouillon périmé, le
verrou proposé, aucune suppression d'un dépôt ; l'écran viendra avec 84-3b, qui la complète). `securite.tex` :
les rangs (lecture tous rôles ; brouillon, dépôt, suppression : Comptable et Administrateur, clés `read-write`) et
les trois actions d'audit ; tout compteur d'actions ou de routes de ce fichier recompté à la source. Le prompt de la
revue de code nomme le manuel (règle du `CLAUDE.md`).

### Gardes de source

**AC-19 — Générique et horloge.** Garde (patron `source_assainie`, comme AC-7 de 83-5b) sur `services/depots_tva.rs`
et `routes/vat_returns.rs` : aucun littéral de nom de code du jeu suisse, aucun littéral de chiffre 3xx/38x, aucun
`Utc::now()`/`Local::now()` (horloge de l'application seulement), aucun `NewAuditLogEntry::user(` ; témoin rouge sur
un texte fautif. Les chiffres se nomment par les constantes de `vat_form.rs`.

## Tâches

- [ ] **T0 — Étape 0 : recontrôle des dépendances** (Change Log, ligne lue citée) : D-1 (forme de l'instantané, dépôt
      84-1, `year_has_filed_period` branchée), D-2 (lecture verrouillante de la garde 84-2, codes), D-3 (fonctions
      publiques de 83-5b) ; écarts écrits, signatures livrées suivies. Si 83-5b n'est pas fusionnée dans
      `epic/tva-4-depots` : **arrêt**, signalé à l'orchestrateur (ordre de l'epic : 84-6a passe avant).
- [ ] **T1 — Tests d'abord** : `vat_returns_e2e.rs` (AC-1 à AC-15), tests unitaires de `depots_tva.rs` (AC-7, AC-10,
      C-3a-10), garde de source (AC-19) ; tous rouges sans le code.
- [ ] **T2 — Service** `services/depots_tva.rs` : exigences, lectures (liste + statut des périodes, détail, lignes,
      XML tracé), fonctions pures (`formulaire_de_l_instantane` si 84-1 ne la livre pas, `ecarts`,
      `ecart_des_chiffres`, `statut_de_la_periode`, `type_de_depot`, `reference_metier`). (AC-5 à AC-8, AC-10)
- [ ] **T3 — Routes** `routes/vat_returns.rs` + montage `lib.rs` (AC-1, AC-2, AC-9, AC-11, AC-13).
- [ ] **T4 — Erreurs** (`errors.rs`) et **i18n** quatre locales (AC-14, AC-16).
- [ ] **T5 — Audit et registres** : `audit_labels.rs`, `audit_route_registry.rs`, `services_motif.rs`
      (`TABLE_DES_TRACES`), compteurs recomptés (AC-13 de trace, AC-15).
- [ ] **T6 — Documentation** : `api-external.md`, `rapports-comptables.tex`, `securite.tex` (AC-17, AC-18).
- [ ] **T7 — Mutations** de l'AC-3, AC-8, AC-10, AC-11, AC-13 jouées et consignées (rouge constaté, code rétabli).
- [ ] **T8 — Gates** au dernier commit de code : nextest complète (`place.sh 2 … nextest.sh 3a final`), `front.sh 3a
      final` (aucun fichier front touché, mais la garde i18n), aucun E2E Playwright (aucune spec touchée) ; chiffres
      déclarés tels qu'ils ont tourné. Notes de version reportées.

## Dev Notes

### Ce que cette story ne fait pas
- Pas d'écran (84-3b), pas de réouverture ni de rectificatif (84-4a : `POST /{id}/reopen`, `POST /{id}/corrections`),
  pas de concordance (84-5), pas de pièces ni de référence RF (84-6a), pas d'écriture de décompte (hors epic, C-0-3).
- Pas de gel : 84-2 le fait ; cette story ne touche ni `modification_guard` ni `freezes.rs`.
- `books_locked_through` jamais écrit (AC-11).

### Séquence de la création (transaction unique)
```text
tx = pool.begin()
verrou société FOR UPDATE                                   (C-3a-11)
(entree, form) = formulaire_tva_et_entree_sur(&mut *tx, acces, aujourd_hui, year, period_str)   (refus du formulaire)
période finie ?                                              (C-3a-3)
dépôts de la période (84-1, sur tx) → already_filed / draft_exists
entete = { uid (load_for_company_on + numero_tva_a_la_date), nom société, now (horloge), version, texte 280 }
produire le XML (83-5b, pur) → 409/422 ; amount_due = payable_tax
84-1 : inserer_brouillon(tx, …, instantané(form, entete), lignes(form))
audit vat_return.created (for_actor) ; commit
```
`period` du chemin est un `u32` dans le corps : il est passé à `formulaire_tva_et_entree_sur` en chaîne
(`period.to_string()`), pour réemployer `periode_du_chemin` sans second contrôle.

### Séquence du dépôt
Verrou de société, puis la ligne du décompte, **puis** le recalcul (D-2 : la lecture de la garde de 84-2 est
verrouillante et attend notre commit ; une écriture commise avant notre verrou est vue par notre recalcul, car la vue
de lecture de la transaction ne s'ouvre qu'à sa première lecture non verrouillante, qui suit le verrou). Le recalcul
se fait sur `&mut *tx`.

### Fichiers
- Neufs : `crates/kesh-api/src/services/depots_tva.rs`, `crates/kesh-api/src/routes/vat_returns.rs`,
  `crates/kesh-api/tests/vat_returns_e2e.rs`.
- Modifiés : `crates/kesh-api/src/lib.rs` (montage), `routes/mod.rs`, `services/mod.rs`, `errors.rs`,
  `audit_labels.rs`, `services/rapports.rs` (trace C-3a-13, si sœur), `tests/audit_route_registry.rs`,
  `tests/services_motif.rs`, `crates/kesh-i18n/locales/*/messages.ftl`, `docs/api-external.md`,
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `docs/manual/fr/chapitres/administration/securite.tex`.
- Éventuellement `crates/kesh-db/src/repositories/vat_returns.rs` (lecture manquante, D-1) → nextest complète.

### Pièges
- `FormulaireTva` n'est que `Serialize` : la reconstruction depuis l'instantané passe par la forme de 84-1 (D-1),
  jamais par une désérialisation ad hoc écrite ici en double.
- Le XML se produit **par la fonction de 83-5b** ; aucune seconde conversion formulaire → `VatReturn`.
- Montants : jamais `{:.2}` (garde `arrondi_centime_garde.rs`) ; `Decimal` comparé exactement dans `ecarts`.
- Une transaction qui rend un refus après le verrou fait `rollback` (aucune trace, aucune ligne).
- Ne pas confondre `revision` (version du décompte) et `version` (verrou optimiste) — C-0-4.
- `est_provisoire` se juge sur la fin **assujettie** (`period.till`), comme `periodes_de_l_annee_tva` (`:238`).

### Tests
- Bases de test : `#[sqlx::test]` sur le squash (84-1 l'a mis à jour) ; horloge arrêtée par
  `common::horloge::avec_horloge(state, instant)` ; jamais `KESH_TEST_INSTANT`.
- Fixtures : réglage d'année effectif trimestriel convenu, inscription suisse au numéro valide, codes du jeu suisse
  installés par la route d'installation (les noms de code ne s'écrivent pas dans le code de production ; dans les tests
  ils sont admis).

## Dépendances (à recontrôler à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 84-1 | (a) tables et colonnes des noms partagés, dont `figures` JSON, `rounding_5ct`, `amount_due`, `xml_sha256`, `filed_at`, `filed_by`, `revision`, `version`, `supersedes_id` ; un index `(company_id, year, period)` ; (b) un **instantané** dans `figures` qui permet de **reconstruire** un `FormulaireTva` (période avec bornes calendaires et assujetties, `consideration`, `round_payable_to_5ct`, `figures`, `supplies_per_rate`, `acquisitions`, `totals` ; `lines` et `warnings` vides) **et** l'en-tête figé du XML (UID, nom, instant de génération, `productVersion`, texte du 280) — par une fonction aller et une fonction retour **uniques** (`instantane_du_formulaire(&FormulaireTva, &EnteteFige) -> serde_json::Value` et `formulaire_de_l_instantane(&VatReturn) -> Result<(FormulaireTva, EnteteFige), DbError>`, noms au choix de 84-1) ; si 84-1 ne livre que le stockage, ces deux fonctions s'écrivent dans `services/depots_tva.rs`, une seule fois ; (c) les lignes d'instantané depuis `FormulaireTva.lines` (une par contribution, `form_box` = `Contribution.chiffre`) ; (d) dépôt sur transaction : `inserer_brouillon_in_tx`, `trouver_pour_maj_in_tx` (`FOR UPDATE`, société), `lister_de_la_periode_in_tx`, `lister_de_l_annee`, `trouver`, `lignes`, `deposer_in_tx` (draft → filed, `version` + 1, et `superseded` de la version précédente pour un `correction`), `supprimer_brouillon_in_tx` (refus hors `draft`) — transitions gardées au dépôt ; (e) `year_has_filed_period` branchée. Noms livrés font foi. |
| **D-2** | 84-2 | Codes `409 VAT_RETURN_FROZEN` et `409 VAT_PERIOD_FILED` sur `PUT`/`DELETE` et création de ligne codée ; la garde lit les dépôts de la période par une **lecture verrouillante partagée** (`LOCK IN SHARE MODE`, ou `FOR UPDATE`) sur `vat_returns`, de sorte qu'elle attende le commit d'un dépôt en cours (AC-12, verrou) ; seuls les statuts `filed` gèlent (un `draft` ne gèle rien). Si 84-2 choisit un autre mécanisme de sérialisation, T0 adapte la séquence du dépôt et le test du verrou. |
| **D-3** | 83-5b | Dans `crates/kesh-api/src/services/vat_xml.rs`, rendus `pub(crate)` : (a) `Entete` (UID, nom, instant, type, forme, application, référence, texte du 280) constructible ; (b) `vers_vat_return(&FormulaireTva, &Entete) -> Result<VatReturn, Vec<ConstatKesh>>` ; (c) le texte du 280 depuis le formulaire et son entrée (C-5b-11) ; (d) une production **pure** séparée de la lecture : `(FormulaireTva, Entete, Rounding) -> Result<(Declaration, CompteRendu), AppError>` rendant `409 VAT_XML_FORM_NOT_FILEABLE` / `422 VAT_XML_REJECTED` et le compte rendu (`ledgerPayable`, avertissements, remarque) ; si 83-5b l'a livrée fondue dans `xml_tva`, T0 l'en extrait **sans changer son comportement** (tests de 83-5b verts) ; (e) le codage de `Kesh-Vat-Xml-Report` (bornes C-5b-20) et la fonction de nom de fichier (suffixes, C-5b-22) ; (f) les variantes `AppError` `VatXmlFormNotFileable`, `VatXmlRejected`, `VatXmlSubmissionTypeNotServed` ; (g) la fonction de trace du XML (C-5b-16), à élargir pour C-3a-13 ; (h) les constantes `manufacturer`/`product` de `sendingApplication` (C-5b-8). |
| D-4 | 83-1b | `formulaire_tva_et_entree_sur` (`formulaire_tva.rs:112`) et `periodes_de_l_annee_tva` (`:216`) inchangées dans leur contrat (existantes). |
| D-5 | 84-4a, 84-5, 84-6a | 84-4a crée les `correction` (`POST /{id}/corrections`) et les dépose par `POST /{id}/file` de cette story (la transition `superseded` est au dépôt 84-1) ; elle réemploie `ecart_des_chiffres`. 84-5 élargit `POST /` à `annual` (période `0`) et sert le type 3. 84-6a réemploie `VAT_RETURN_IMMUTABLE` pour les pièces et peut garder le XML de l'instantané comme pièce `xml_sent` au dépôt (Q-3a-3). 84-3b consomme les réponses de l'AC-5, AC-7, AC-9 (dont `booksLock`), AC-10. |

## Inventaire des sites non résolus (AC qui ferment une classe)

- **XML tiré du grand livre** (AC-8) : les sites qui produisent un XML de dépôt sont clos à deux — `GET /{id}/xml` et
  l'étape 6 du dépôt — et passent tous deux par la même fonction de service (`xml_de_l_instantane`) ; aucun appel à
  `formulaire_tva_et_entree*` n'existe dans `depots_tva.rs` hors de la création et du recalcul de l'AC-10
  (`grep -n "formulaire_tva_et_entree" crates/kesh-api/src/services/depots_tva.rs crates/kesh-api/src/routes/vat_returns.rs`,
  attendu : deux sites, au Dev Agent Record).
- **Écriture de `vat_returns` hors de ces routes** : aucune dans cette story ; les sites d'écriture du dépôt 84-1 sont
  appelés par `create_vat_return`, `file_vat_return`, `delete_vat_return` seuls (84-4a et 84-6a en ajouteront, chacun
  inventorié par sa fiche). Angle mort assumé : la restauration d'un `.keshbackup` (84-1).

## Notes de version (à assembler à la release)

- **Déposer un décompte de TVA** (API) : `POST /api/v1/vat-returns` fige le décompte d'une période terminée dans un
  brouillon ; `GET …/{id}/xml` en rend le fichier eCH-0217, toujours le même ; `POST …/{id}/file` enregistre le dépôt,
  signale un brouillon devenu différent du grand livre (accusé explicite) et propose d'avancer le verrou de période ;
  un dépôt ne se supprime jamais (`409 VAT_RETURN_IMMUTABLE`). Lecture : tous rôles ; dépôt : Comptable et
  Administrateur, clés `read-write`. Trois actions d'audit neuves (`vat_return.created`, `.filed`, `.draft_deleted`).
- Limite : une année en TDFN ou en taux forfaitaire ne se dépose pas encore (Epic 86) ; le décompte d'une période en
  cours non plus.

## Choix autonomes et questions produit

Choix : C-3a-1 à C-3a-17 ci-dessus (à reporter au registre).

- **Q-3a-1** — Refuser le brouillon et le dépôt d'une période non terminée (C-3a-3), ou les admettre avec un
  avertissement ? Suivi : refus (certitude : le portail ne le prend pas, et le gel bloquerait la saisie de la fin de
  période).
- **Q-3a-2** — Le XML d'un dépôt régénéré après une mise à jour peut différer de l'empreinte enregistrée si l'écrivain
  a changé (C-3a-17). Suffit-il de le signaler (`matchesFiledSha256`), la pièce `xml_sent` faisant foi ? Suivi : oui.
- **Q-3a-3** — Garder automatiquement, au dépôt, le XML de l'instantané comme pièce `xml_sent` (84-6a), plutôt
  qu'attendre que l'utilisateur le joigne ? Suivi : laissé à 84-6a ; proposé.
- **Q-3a-4** — Un brouillon périmé se dépose sur l'instantané avec accusé (C-3a-6) ; un changement de réglage de
  l'année le refuse sans accusé. Convient-il ? Suivi : oui (conception § 0.4 et « signaler, jamais bloquer, sauf
  certitude »).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-07 — Fiche créée (`drafted`), en autonomie.
