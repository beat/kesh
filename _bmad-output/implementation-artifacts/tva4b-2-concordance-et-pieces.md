# Story tva4b-2 — L'écriture de décompte dans la concordance et comme pièce

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en mode non interactif, sur `epic/tva-4b-comptabiliser`
(tête 61cf2ecb7, kickoff ; le code de `crates/`, `frontend/` et `docs/` y est celui de 75f6a73c5 : Epics 81, 82,
88-gels, une partie de l'Epic 83, stories 84-1 à 84-5 de l'Epic 84 ; 84-6a, 84-6b, 84-7 non développées). Fiches sœurs
tva4b-1 et tva4b-6 écrites en même temps, non lues (elles n'existaient pas) : ce que cette story attend d'elles est à
la section « Dépendances » et se recontrôle à la validation et à l'étape 0 (T0). Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti à la TVA qui comptabilise ses décomptes dans Kesh**,
je veux que la **concordance** de la période ne prenne pas l'écriture de décompte pour un écart, mais me signale une
écriture de décompte **datée d'une autre période**, et que l'écriture de décompte montre comme **justificatifs** les
pièces du dépôt (le PDF du portail, le XML envoyé),
afin de garder une concordance qui ne crie qu'à bon escient après chaque comptabilisation, et de retrouver la pièce
légale de chaque écriture de décompte depuis le journal et le grand livre.

- Epic **TVA-4b** (« Comptabiliser et payer le décompte de TVA », #397 ; numéro d'epic à attribuer, clés provisoires
  `tva4b-…`), story **tva4b-2** du découpage du kickoff. Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`, ligne tva4b-2.
- **Serveur seulement** ; l'écran (libellés, lien, captures) est tva4b-6. Deux touches d'écran **mécaniques**, imposées
  par des gardes existantes (G33 (g) et `i18n-keys.test.ts`) : une ligne de table de libellés et sa liste de garde
  (AC-6). Voir « Dérogation à la règle de splitting ».
- **Aucune migration.** Aucune route neuve ; deux routes existantes gagnent des **ajouts** de contrat (un genre d'écart,
  un champ, un genre de justificatif, deux champs facultatifs).
- Issue : `refs #397` (commits) ; aucune issue fermée par cette story.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 3.2** : « La concordance compare, pour une période, l'impôt du formulaire au **mouvement complet** des
  comptes de TVA due et d'impôt préalable. […] Chaque écart se liste ligne à ligne : […] **une écriture de décompte
  d'une autre période (§ 6.3)** ; […] ».
- **Conception § 6.3** : « L'action “Comptabiliser” propose **une** écriture, datée de la fin de la période : en
  effective, le mouvement de la période sur la TVA due et sur l'impôt préalable passe au compte de décompte (rôle
  `VatSettlement`) ; […] pour un rectificatif ou une concordance, seul le delta se comptabilise. **Le PDF du portail est
  le justificatif de cette écriture.** »
- **Conception § 6.2** : les pièces (`xml_sent`, `portal_pdf`, `other`) « sont emportées par le `.keshbackup`. Elles
  s'affichent comme **justificatifs de l'écriture de décompte** (`GET /api/v1/journal-entries/:id/documents`). »
  Conservation 10 ans, 20 ans pour les immeubles (art. 70 al. 2-3, 42 al. 6 LTVA).
- **Principe 5** (§ 0) : refuser l'impossible, avertir sur le discutable. **Consignes de l'epic** : signaler, jamais
  bloquer, sauf certitude ; générique (toutes périodicités, les trois sortes de dépôt) ; aucun code du jeu suisse en dur.
- **Registre de l'epic** : C-0-3 (lignes tirées de l'instantané), C-0-4 (delta d'un rectificatif ou d'une
  concordance), C-0-5 (annulation par contre-passation, `settlement_entry_id` redevient `NULL`), C-0-8 (date proposée :
  fin de la période, autre date admise avec avertissement).

## Contexte au code (relevé à 61cf2ecb7)

### La concordance de la période (83-3a)

- **Calcul pur** — `crates/kesh-core/src/accounting/vat_concordance.rs` :
  - `LigneDeConcordance` (`:76-95`) : une ligne du grand livre (écriture, date, compte, rôle, débit, crédit, `vat`) ;
    construite par le dépôt (`kesh-db/src/repositories/vat_concordance.rs:142`) et par trois aides de tests
    (`vat_concordance_tests.rs:158`, `:886`, `:945`) — ajouter un champ touche ces quatre sites.
  - `GenreEcartConcordance (5)` (`:178-192`), liste fermée écrite par la macro `liste_fermee!` (`:136-176`) :
    `UNCODED_LINE_ON_VAT_ACCOUNT`, `CODED_LINE_NOT_COUNTED`, `TAX_LINE_OFF_VAT_ACCOUNT`, `TAX_LINE_ON_OTHER_SIDE`,
    `TAX_AMOUNT_DEVIATION`.
  - `CoteTva::du_role` (`:235-241`) : seuls `VatPayable` et `VatRecoverable` comptent ; **le compte de décompte
    (`VatSettlement`) n'est pas lu**.
  - `EcartConcordance` (`:281-317`), `MembreGrandLivre` (`:272-277`), `ConcordanceTva` (`:330-338`),
    `InvariantConcordance` (`:342-358`).
  - `mouvement` (`:414-420`), `classer` (`:461-510` : sur un compte de TVA, une ligne sans code → `LigneSansCode`,
    `:480-482`), `concorder` (`:607-756`) : la boucle `for l in &e.grand_livre` (`:661-698`) ajoute le mouvement de
    **chaque** ligne au membre « grand livre » (`:663-664`) et à `CompteLu` (`:665-678`), puis compare à l'effet au
    formulaire et classe ; l'invariant `difference = Σ effets` (`:707-726`).
  - Garde : la propriété tirée au hasard exige que le tirage atteigne **chaque** genre
    (`vat_concordance_tests.rs:1046-1049`, `GenreEcartConcordance::ALL`) ; aller-retour des listes fermées (`:733-738`).
- **Lecture** — `crates/kesh-db/src/repositories/vat_concordance.rs` : `lignes_de_concordance` (`:48-90`), une requête
  propre (clause (i) : toutes les lignes des comptes `VatPayable`/`VatRecoverable` ; clause (ii) : lignes codées
  suisses `base`/`tax` sur tout autre compte), aucune jointure aux documents ni aux décomptes.
- **Service** — `crates/kesh-api/src/services/concordance_tva.rs:35-79` : un `ReadSnapshot`, le formulaire et son
  entrée (`formulaire_tva_et_entree_sur`), `lignes_de_concordance`, `comptes_designes_et_roles`, puis `concorder` ;
  invariant rompu → `tracing::error!` + `AppError::Internal`. Version tracée : `services/rapports.rs:1038`
  (`report.generated`, `vat-concordance`) ; route `routes/vat_periods.rs:99`.
- **Constat** : aucune occurrence de l'écriture de décompte dans ces trois fichiers (vérifié : `grep -n settlement` ne
  rend rien). Les lignes de l'écriture de décompte sur les comptes de TVA sont **sans code** (D-1.2) : sans cette
  story, elles paraissent en `UNCODED_LINE_ON_VAT_ACCOUNT`, avec pour effet tout le mouvement de la période — le faux
  écart que la conception interdit.
- **La période** : `services/formulaire_tva.rs:92` `periode_du_chemin` refuse le numéro `0` : la concordance de 83-3a ne
  porte que sur une période de l'année (mois, trimestre, semestre, année entière en périodicité annuelle), jamais sur la
  concordance annuelle (`period = 0`).
- **Libellés à l'écran** : `frontend/src/lib/features/vat-form/vat-concordance-labels.ts:17-23`
  (`CONCORDANCE_KIND_LABELS`, une entrée par ligne), lue par la garde G33 (g) de
  `crates/kesh-api/tests/textes_coherents.rs` (en-tête `:38`, test `:5610-5700`) qui exige l'égalité, **dans les deux
  sens**, avec `GenreEcartConcordance::ALL` et la clé `vat-form-concordance-kind-<valeur>` dans les quatre catalogues ;
  liste attendue de `frontend/src/lib/shared/i18n-keys.test.ts:1883-1886` ; un genre inconnu s'affiche par son code brut
  (`vat-concordance-labels.ts:42-46`). Catalogues : `crates/kesh-i18n/locales/fr-CH/messages.ftl:5903` et suivantes
  (de-CH `:5806`, en-CH `:5812`, it-CH `:5807`).

### La concordance annuelle (84-5)

- `crates/kesh-api/src/services/concordance_annuelle.rs` lit le grand livre de l'année par
  `formulaire_tva::entree_de_la_periode_sur` → `kesh_db::repositories::vat_form::lignes_codees_suisses`, dont la requête
  **joint `vat_codes`** (`vat_form.rs`, `JOIN vat_codes c ON c.id = l.vat_code_id`) : elle ne lit **que des lignes
  codées**, compare des **chiffres** (instantanés contre formulaires), jamais le mouvement des comptes de TVA. Les lignes
  sans code de l'écriture de décompte n'y entrent pas : **rien à changer**, un test de non-régression (AC-4).

### Les justificatifs d'une écriture (55-3a)

- `crates/kesh-report/src/documents.rs` : **une** union de rattachements écrite une fois
  (`union_des_rattachements`, `:163-220`, cinq branches, `BRANCHES = 5`, `:224`, liées par `lier`, `:228-243`), lue par
  `entries_with_documents` (`:249-266` : `hasDocuments` du journal, `journal_report.rs:208`, et du grand livre,
  `general_ledger.rs:957`) et par `documents_of_entry` (`:273-305` : `GET /journal-entries/{id}/documents`). Le même
  constructeur garantit « `hasDocuments` vrai **si et seulement si** la liste est non vide » (en-tête `:16-17`).
  `EntryDocumentKind` (`:55-81` : `Invoice`, `CreditNote`, `SupplierDocument`, codes 0-2, ordre d'affichage),
  `EntryDocument` (`:105-121`), filtre de société sur **chaque** table de chaque branche (KF-002, `:38-41`), gardes
  `l_union_a_autant_de_parametres_que_lier_en_pose`, `chaque_table_porte_le_filtre_de_societe`,
  `genres_dans_l_ordre_d_affichage` (`:317-347`).
- Service : `crates/kesh-api/src/services/ecritures.rs:295-308` (`justificatifs` : `EXIGENCE_JUSTIFICATIFS`, société,
  écriture `404` hors société, puis `documents_of_entry`) ; route `routes/journal_entries.rs:745-757`, montée
  `lib.rs:1421-1422`. Tests : `crates/kesh-report/tests/documents.rs` (matrice des branches) et
  `crates/kesh-api/tests/journal_entry_documents_e2e.rs` (route, rôles, `404`).
- **DRY** : la branche « pièces du décompte → écriture de décompte » est une **sixième branche de la même union** —
  ni requête à part, ni second chemin : `hasDocuments` suit alors par construction. La fiche 84-6a l'a laissée
  expressément à « Comptabiliser et payer » (84-6a, Dev Notes, « Justificatifs d'une écriture »).
- Écran : `frontend/src/lib/features/reports/entry-documents.ts:39-48` (`readerOf`, `switch` sans défaut) et
  `reports.types.ts:571` (`EntryDocumentKind`) ne connaissent pas un quatrième genre : **tva4b-6** (D-6.2).

### Les pièces (84-6a, non développée) et la sauvegarde

- Table `vat_return_documents` (migration `20261211000001_vat_returns.sql:173-200`) : `vat_return_id`, `company_id`,
  `kind` (`xml_sent`, `portal_pdf`, `other`), `storage_path`, `original_filename`, `mime_type`, `size_bytes`, `sha256`,
  `uploaded_at`, `uploaded_by` ; FK `vat_return_id` (index de la FK). `vat_returns.settlement_entry_id` (`:75`, FK
  `fk_vat_returns_settlement_entry`, `:94-95`, index de même nom au squash) ; **pas d'unicité** sur cette colonne.
- 84-6a (fiche `ready-for-dev`) sert `GET /api/v1/vat-returns/{id}/documents` et `GET …/documents/{docId}` (tout rôle
  authentifié, toute clé ; `404 VAT_RETURN_DOCUMENT_NOT_FOUND`, `410 VAT_RETURN_DOCUMENT_GONE`).
- **`.keshbackup`** (`crates/kesh-db/src/backup.rs`) : les trois tables de l'Epic 84 sont à `TABLES_TO_TRUNCATE`
  (`:67-69`) et aux absences admises (`:289-302`) ; `read_referenced_files` (`:626-…`) lit déjà
  `vat_return_documents.storage_path`/`sha256` (troisième requête, `:651`), et l'import aussi
  (`admin_backup/import.rs:119-121`) ; garde `colonnes_storage_path_inventaire_clos` (`backup.rs:2839`). La sauvegarde
  emporte les tables entières, colonnes comprises : `settlement_entry_id` y est déjà. **Cette story n'ajoute ni table,
  ni colonne, ni fichier référencé** (AC-8).

### Les autres lecteurs du mouvement des comptes de TVA (inventaire, AC-9)

`grep -rn "VatPayable\|VatRecoverable" crates/*/src` (hors tests et plan comptable) : la concordance (traitée ici),
l'ancien rapport `GET /reports/vat` (`kesh-report/src/vat_report.rs:12-21` : l'impôt préalable y est le **solde du
compte désigné** sur la période — l'écriture de décompte le fausserait ; retiré par 83-6), le recodage
(`kesh-db/src/repositories/vat_recoding.rs`, Story 82-3b : liste les écritures qui ont une ligne **sans code** sur les
comptes choisis — l'écriture de décompte y paraîtrait), le bilan (`balance_sheet.rs:505-513`, classement des rôles,
sans effet), l'assistant et la contrepartie de TVA (`routes/journal_entries.rs:1513`, `routes/contrepartie_tva.rs`,
`vat_tax_account.rs`, saisie, sans effet), les réglages (`company_invoice_settings.rs`, sans effet).

## Le modèle (décisions structurantes)

```
Écritures de décompte d'une société (ensemble D) :
  - toute écriture E désignée par vat_returns.settlement_entry_id, quelle que soit la version (initial, correction,
    annual) et son statut (filed, reopened, superseded) ;
  - toute écriture de décompte ANNULÉE, si tva4b-1 en garde la trace (D-1.4, Q-2-1) ;
  - toute contre-passation R d'une écriture de E ∈ D (journal_entries.reverses_entry_id = E).
  Chacune porte son décompte : vat_return_id, period_start, period_end, et `reversal` (vrai pour R).

« À sa place » : entry_date ∈ [period_start, period_end] du décompte qu'elle porte (bornes incluses).

Concordance de la période P, ligne l du grand livre :
  - l sans code ET son écriture ∈ D, à sa place  → exclue : ni au membre « grand livre » (totaux, comptes lus), ni aux
                                                     écarts ; son écriture est listée dans `settlementEntries` ;
  - l sans code ET son écriture ∈ D, hors place  → comptée au grand livre ; écart de genre
                                                     VAT_SETTLEMENT_ENTRY_OTHER_PERIOD (effet : son mouvement entier),
                                                     avec le décompte qu'elle porte ;
  - l codée (quelle que soit son écriture)        → chemin ordinaire de 83-3a (la marque est ignorée, C-2-4).
```

- **Pourquoi « à sa place » plutôt que « décompte de la période P »** (C-2-1) : l'écriture d'une concordance annuelle
  (`period = 0`, période = l'année) est datée du 31 décembre (C-0-8), donc dans la dernière période de l'année. Avec la
  règle « décompte de P », elle y paraîtrait en écart alors qu'elle est à sa date. Avec « à sa place », elle est exclue
  de la concordance de cette période comme celle du trimestre. Pour un décompte périodique, les deux règles coïncident
  (une écriture à sa place dans le décompte de P est dans P ; une écriture d'un autre décompte datée dans P est hors de
  sa place).
- **Pourquoi exclure plutôt que lister** : la concordance compare le mouvement au formulaire ; l'écriture de décompte
  n'est pas une opération imposable, elle solde. La lister ferait un écart de tout le mouvement de la période à chaque
  comptabilisation. L'exclusion reste **visible** : `settlementEntries` nomme chaque écriture écartée et son effet, si
  bien que rien n'est retranché en silence.
- **L'invariant tient** : une ligne exclue n'entre ni dans `ledger` ni dans les écarts ; une ligne hors place entre dans
  `ledger` et dans les écarts avec effet = mouvement − 0 (elle n'a aucune contribution au formulaire). `difference =
  ledger − form = Σ effets` reste exact.
- **Contre-passation d'une écriture de décompte** (annulation C-0-5) : la contre-passation datée dans la période de son
  décompte s'exclut comme l'original (la paire s'annule de toute façon) ; datée d'une période ultérieure (période
  déposée et verrouillée, par exemple), elle paraît dans la concordance de cette période comme « écriture de décompte
  d'une autre période » — ce qu'elle est.

## Acceptance Criteria

### Concordance de la période — `GET /api/v1/vat-periods/{year}/{period}/concordance`

1. **AC-1 — L'ensemble des écritures de décompte, lu une fois.** Une fonction de lecture
   `vat_concordance::ecritures_de_decompte(executor, company_id, du, au) -> HashMap<i64, EcritureDeDecompte>`
   (`kesh-db`) rend, pour les écritures de la société **datées de `du` à `au`** (bornes incluses), celles de l'ensemble
   D du modèle et, pour chacune, `EcritureDeDecompte { vat_return_id, period_start, period_end, reversal }` (type de
   `kesh-core`). Filtre de société sur **chaque** table jointe (`journal_entries`, `vat_returns`, et la trace de D-1.4).
   Toutes les versions et tous les statuts comptent. Une écriture désignée par deux décomptes (le schéma ne l'interdit
   pas) est un `DbError::Invariant` nommant l'écriture et les deux décomptes, jamais un choix silencieux. Elle se lit sur
   la connexion du `ReadSnapshot` du service (`concordance_tva.rs:44`, `ReadSnapshot::begin`), après `lignes_de_concordance` : un seul
   instantané.
2. **AC-2 — Exclusion de l'écriture de décompte à sa place.** `LigneDeConcordance` gagne
   `decompte: Option<EcritureDeDecompte>` ; le service le pose depuis l'AC-1 (le dépôt rend `None`). Dans `concorder`,
   une ligne **sans code** dont l'écriture est à sa place (`period_start <= entry_date <= period_end`, décidé dans
   `kesh-core`) n'est ajoutée ni à `ledger.tax_due`/`ledger.input_tax`, ni à `ledger.accounts`, ni aux écarts. Le
   résultat gagne `settlement_entries: Vec<EcritureDeDecompteExclue>` (JSON `settlementEntries`), une entrée par
   **écriture** exclue, dans l'ordre de la lecture : `{ entryId, entryNumber, entryDate, vatReturnId, periodStart,
   periodEnd, reversal, effectTaxDue, effectInputTax }` (effets : la somme des mouvements de ses lignes exclues, mêmes
   signes que `mouvement`). Cas éprouvés : une période dont le décompte est comptabilisé à la fin de la période rend
   `status = balanced`, `ledger = form`, une entrée dans `settlementEntries` dont les effets égalent l'opposé des
   totaux du formulaire ; **la même période avant la comptabilisation rend exactement le même `ledger` et les mêmes
   écarts** (la comptabilisation ne change rien à la concordance de sa période).
3. **AC-3 — Écart « écriture de décompte d'une autre période ».** `GenreEcartConcordance` gagne
   `EcritureDeDecompteHorsPeriode => "VAT_SETTLEMENT_ENTRY_OTHER_PERIOD"` (liste fermée portée à 6, ajoutée **en
   dernier** pour ne pas déplacer les autres valeurs). Une ligne **sans code** sur un compte de TVA dont l'écriture est
   dans D **hors de sa place** est comptée au grand livre et rend un écart de ce genre (au lieu de
   `UNCODED_LINE_ON_VAT_ACCOUNT`), effet = son mouvement entier, avec `settlement: { vatReturnId, periodStart,
   periodEnd, reversal }` (champ facultatif de `EcartConcordance`, absent pour tout autre genre). La décision précède
   celle de `classer`. Cas éprouvés : (a) l'écriture d'un décompte du trimestre 3 datée du 15 octobre (date choisie,
   C-0-8) paraît dans la concordance du trimestre 4 (statut `discrepancies`) et est exclue de celle du trimestre 3 (qui
   ne la lit pas : hors de ses dates) ; (b) l'écriture de la concordance annuelle datée du 31 décembre est exclue de la
   concordance de la dernière période (« à sa place ») ; (c) bornes : écriture datée du premier et du dernier jour de la
   période de son décompte → exclue ; du lendemain → écart ; (d) contre-passation d'une écriture de décompte datée
   d'une période ultérieure → écart dans celle-ci, `reversal: true` (si D-1.4 est livrée ; sinon voir Q-2-1).
4. **AC-4 — Concordance annuelle inchangée.** `GET /api/v1/vat-returns/annual-reconciliation?year=` rend la même
   réponse avant et après la comptabilisation d'un décompte de l'année (test de non-régression ; aucun code de 84-5
   touché).
5. **AC-5 — Ce qui ne change pas.** Les lignes de l'écriture de décompte sur le compte de décompte (`VatSettlement`) et
   sur le compte d'arrondi ne sont lues par aucune clause (test : `ledger.accounts` ne les nomme pas) ; l'écriture de
   paiement (banque ↔ compte de décompte, tva4b-4) non plus. Les refus, l'audit (`report.generated`, `vat-concordance`)
   et l'ordre des écarts restent ceux de 83-3a. Une ligne **codée** d'une écriture de D suit le chemin ordinaire
   (C-2-4) : test qui pose une telle ligne en SQL direct et constate le genre ordinaire et l'invariant tenu.
6. **AC-6 — Libellés et gardes.** `CONCORDANCE_KIND_LABELS` (`vat-concordance-labels.ts`) gagne
   `VAT_SETTLEMENT_ENTRY_OTHER_PERIOD: ['vat-settlement-entry-other-period', 'Écriture de décompte d’une autre période']`
   (une ligne, en dernier) ; la liste attendue de `i18n-keys.test.ts:1883-1886` gagne
   `'vat-settlement-entry-other-period'` ; la clé `vat-form-concordance-kind-vat-settlement-entry-other-period` est dans
   les **quatre** catalogues (§ i18n). G33 (g) verte ; `sitesTotal` **recompté** (la famille est déjà un site : il ne
   devrait pas bouger, le dire au Change Log avec la valeur relue). Rien d'autre à l'écran (tva4b-6).

### Justificatifs — `GET /api/v1/journal-entries/{id}/documents` et `hasDocuments`

7. **AC-7 — Les pièces du dépôt, justificatifs de l'écriture de décompte.** `union_des_rattachements` gagne une
   **sixième branche** : les pièces (`vat_return_documents`) du décompte dont `settlement_entry_id` est l'écriture
   (`JOIN vat_returns vr ON vr.settlement_entry_id = je.id`, `JOIN vat_return_documents vrd ON vrd.vat_return_id =
   vr.id`), filtre de société sur `vr` **et** `vrd` (`vr.company_id = je.company_id`, `vrd.company_id =
   je.company_id`), **tous les genres** de pièce (C-2-5), tout statut du décompte. `BRANCHES = 6`. Deux colonnes
   s'ajoutent à **chaque** branche (`NULL` hors de la sixième) : `parent_id` (le décompte) et `piece_kind` (genre de la
   pièce). `EntryDocumentKind` gagne `VatReturnDocument` (JSON `vatReturnDocument`, code 3, **dernier** dans l'ordre
   d'affichage) ; `EntryDocument` gagne `vat_return_id: Option<i64>` (JSON `vatReturnId`) et
   `vat_document_kind: Option<String>` (JSON `vatDocumentKind` : `xml_sent` | `portal_pdf` | `other`), absents
   (`skip_serializing_if`) hors de ce genre ; `id` est celui de la **pièce**, `number` vaut `null`, `fileName` le nom
   d'origine. Lecture de la pièce : `GET /api/v1/vat-returns/{vatReturnId}/documents/{id}` (84-6a). Tri inchangé (genre,
   puis identifiant), dédoublonnage inchangé.
   - **Quelle version** : l'écriture de décompte d'une version montre **les pièces de cette version seulement** (C-2-6).
     Une version antérieure de la période (`superseded`) garde ses pièces, lisibles par
     `GET /vat-returns/{id}/documents` ; si elle a eu sa propre écriture de décompte (encore désignée par son
     `settlement_entry_id`), ce sont les justificatifs de **cette** écriture. L'écriture du rectificatif ne montre pas
     les pièces de la version qu'il remplace.
   - **Écriture annulée et contre-passation** : une écriture de décompte annulée (lien remis à `NULL`, C-0-5) et sa
     contre-passation n'ont **pas** de pièce du dépôt pour justificatif (C-2-7).
   - **`hasDocuments`** : vrai sur l'écriture de décompte au journal et au grand livre dès qu'une pièce existe, absent
     sinon (même union : test aux deux rapports).
   Cas éprouvés (`crates/kesh-report/tests/documents.rs`) : écriture de décompte avec PDF du portail et XML envoyé →
   deux entrées `vatReturnDocument` triées par identifiant ; sans pièce → liste vide et pas de `hasDocuments` ; pièce
   d'une **autre société** pointant le même décompte (posée en SQL direct) → non rendue ; décompte d'une autre société
   pointant l'écriture → non rendu ; version `superseded` avec son écriture → ses pièces seulement ; écriture ordinaire
   → aucune entrée de ce genre ; facture + écriture de décompte inchangées dans leurs propres branches.
8. **AC-8 — `.keshbackup` : rien de neuf à emporter, écrit et éprouvé.** Aucune modification de
   `crates/kesh-db/src/backup.rs` ni de `admin_backup/` par cette story : elle n'ajoute aucune table, aucune colonne,
   aucune colonne `*storage_path*` (la garde `colonnes_storage_path_inventaire_clos` le tient). Un test d'aller-retour
   (export puis import d'installation sur une base neuve) d'une société dont un décompte est comptabilisé et porte un PDF
   du portail rend, après l'import : la même concordance de la période (`settlementEntries` compris), la même liste de
   justificatifs de l'écriture de décompte, et la pièce téléchargeable (`200`, octets identiques). Ce qui reste à
   tva4b-1 : l'absence admise de sa colonne `payment_entry_id` et, s'il la crée, de la trace de D-1.4 (D-1.5).
9. **AC-9 — Inventaire des lecteurs du mouvement des comptes de TVA** (ensemble clos, Dev Notes) : chaque site du
   relevé est soit traité ici, soit attribué à sa story, soit écrit comme sans effet ; la table est recomptée au code à
   l'étape 0 (`grep -rn "VatPayable\|VatRecoverable" crates/*/src`) et tout site neuf y entre avant le code.

### Transverses

10. **AC-10 — Contrat et documentation.** `docs/api-external.md` : (a) § concordance (`:2577-2633`) — le genre
    `VAT_SETTLEMENT_ENTRY_OTHER_PERIOD`, le champ `settlement` d'un écart, le champ `settlementEntries` et la règle
    d'exclusion (`ledger` et `ledger.accounts` hors écritures de décompte à leur place ; l'invariant inchangé) ; (b) §
    « Les justificatifs d'une écriture » (`:1676-1690`) — le genre `vatReturnDocument`, ses champs, sa lecture, la règle
    de version ; (c) le paragraphe `hasDocuments` des rapports (`:330`) — l'écriture de décompte. Tous les ajouts sont
    marqués *depuis la release de l'epic TVA-4b*. Aucun changement de comportement existant : les ajouts sont des
    valeurs de listes fermées et des champs neufs (à dire dans les notes de version : un client qui traite une liste
    fermée strictement rencontre une valeur nouvelle).
11. **AC-11 — Manuel FR** (`.tex`, sans PDF). `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` :
    (a) § Concordance (`sec:decompte-tva-concordance`, `:559-579`) — « Les cinq genres » devient « Les six genres »,
    l'item *Écriture de décompte d'une autre période* (une écriture de décompte datée hors de la période de son
    décompte ; son mouvement entier ; comment la corriger : la contre-passer et la repasser à sa date, ou laisser
    l'écart expliqué), et un paragraphe *L'écriture de décompte* (elle n'entre pas dans la comparaison quand elle est
    datée dans la période de son décompte — y compris celle de la concordance annuelle au 31 décembre —, et la section
    la nomme sous le résumé) ; (b) § Justificatifs (`sec:journal-justificatifs`, `:486`) — l'écriture de décompte montre
    les pièces de son décompte (PDF du portail, XML envoyé, autre pièce). Phrases de comportement seulement ; l'écran et
    les captures sont tva4b-6. `grep -n "cinq genres"` sur le dépôt avant et après (§ Propagation).
12. **AC-12 — RBAC, multi-société, audit.** Aucune route neuve, aucun rang changé : la concordance reste
    `EXIGENCES_FORMULAIRE_TVA.affichage`, les justificatifs `EXIGENCE_JUSTIFICATIFS` (tout rôle authentifié, toute clé),
    ce qui ouvre la **liste** des pièces au même public que `GET /vat-returns/{id}/documents` (84-6a, AC-14) : aucun
    élargissement. Chaque requête neuve filtre la société ; tests : un décompte d'une autre société qui désigne une
    écriture de la société (SQL direct) ne l'exclut pas de la concordance ni ne lui donne de justificatif. Aucune
    écriture en base, aucune entrée d'audit neuve.

## Tasks / Subtasks

- [ ] **T0 — Recontrôle (étape 0)** : relire au code les fiches et livraisons de tva4b-1, 84-6a, 83-6 ; cocher chaque
  point de « Dépendances » au Change Log, ligne lue citée ; recompter l'inventaire de l'AC-9 ; trancher Q-2-1 selon ce
  que tva4b-1 a livré.
- [ ] **T1 — Tests d'abord** (§ Tests prescrits) : écrire les tests de `kesh-core`, `kesh-db`, `kesh-report`,
  `kesh-api` ; les voir rougir (AC-2, AC-3, AC-7) avant le code.
- [ ] **T2 — `kesh-core`** (AC-2, AC-3, AC-5) : `EcritureDeDecompte`, `EcritureDeDecompteExclue`, champ
  `LigneDeConcordance::decompte`, genre neuf, champ `EcartConcordance::settlement`, `ConcordanceTva::settlement_entries`,
  fonction pure `est_a_sa_place(&EcritureDeDecompte, NaiveDate) -> bool`, branche dans `concorder` avant `classer` ;
  doc-comments du module (en-tête `:1-31` : la lecture et l'exclusion) ; générateur de la propriété étendu pour
  atteindre le genre neuf (`vat_concordance_tests.rs:1046`).
- [ ] **T3 — `kesh-db`** (AC-1) : `ecritures_de_decompte` dans `repositories/vat_concordance.rs`, doc-comment (ensemble
  D, toutes versions, invariant de l'unicité, filtres) ; les rôles et la juridiction ne s'y écrivent pas.
- [ ] **T4 — `kesh-api` service** (AC-1, AC-2) : `concordance_tva.rs` lit l'ensemble sur l'instantané et pose
  `decompte` ligne par ligne (fonction de `kesh-core` `marquer_les_ecritures_de_decompte(&mut [LigneDeConcordance],
  &HashMap<i64, EcritureDeDecompte>)`, une seule écriture de la règle de jointure).
- [ ] **T5 — `kesh-report`** (AC-7) : sixième branche, `BRANCHES = 6`, colonnes `parent_id` et `piece_kind`,
  `EntryDocumentKind::VatReturnDocument`, champs de `EntryDocument`, doc-comment de l'en-tête (table des règles de
  rattachement, « cinq colonnes » → six) ; gardes de construction mises à jour (filtres `vr.`, `vrd.`).
- [ ] **T6 — i18n et écran mécanique** (AC-6) : quatre catalogues, `vat-concordance-labels.ts`, `i18n-keys.test.ts`,
  `sitesTotal` relu.
- [ ] **T7 — Documentation** (AC-10, AC-11) : `docs/api-external.md`, manuel FR ; propagation (`grep`).
- [ ] **T8 — Gates** : ciblés pendant l'itération ; complet au dernier commit de code (règle du dépôt), E2E complet
  compris (une story qui touche une route et un fichier d'écran).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**`kesh-core` — `vat_concordance_tests.rs`**

1. `ecriture_de_decompte_a_sa_place_exclue` : formulaire d'un trimestre (une vente, un achat), grand livre = ces lignes
   + une écriture de décompte sans code datée du dernier jour (TVA due au débit, impôt préalable au crédit) marquée
   « à sa place » → `balanced`, `ledger == form`, `ledger.accounts` sans ses montants, une entrée `settlement_entries`
   aux effets opposés aux totaux. **Rougit sans le code** (`UNCODED_LINE_ON_VAT_ACCOUNT` × 2).
2. `meme_concordance_avant_et_apres_la_comptabilisation` : `concorder(sans l'écriture)` et `concorder(avec)` rendent
   le même `ledger`, les mêmes `discrepancies`, le même `status`.
3. `ecriture_de_decompte_hors_place_en_ecart` : la même écriture marquée d'un décompte d'une autre période → deux écarts
   `VAT_SETTLEMENT_ENTRY_OTHER_PERIOD`, `settlement` renseigné, effets = mouvements ; invariant tenu.
4. `a_sa_place_bornes_incluses` : `est_a_sa_place` vrai au premier et au dernier jour, faux la veille et le lendemain.
5. `ecriture_annuelle_au_31_decembre_a_sa_place` : décompte de période `1.1–31.12` (concordance annuelle), écriture du
   31 décembre, concordance du dernier trimestre → exclue.
6. `contre_passation_hors_place_reversal` : marque `reversal: true` hors place → écart, `settlement.reversal == true`.
7. `ligne_codee_d_une_ecriture_de_decompte_suit_le_chemin_ordinaire` : une ligne codée suisse `tax` marquée → même
   résultat que sans marque (genre ordinaire, invariant tenu, pas d'`InvariantConcordance`).
8. Aller-retour de la liste fermée portée à 6 (`:733-738`) ; propriété (`:1046`) atteignant le genre neuf.

**`kesh-db` — `tests/vat_concordance_repository.rs`**

9. `ecritures_de_decompte_toutes_versions` : deux versions d'une période (v1 `superseded` avec son écriture, v2
   `filed` avec la sienne) et une concordance annuelle avec la sienne → trois entrées, chacune son décompte et ses
   bornes ; une écriture ordinaire de la période absente ; bornes `du`/`au` incluses, écriture hors dates absente.
10. `ecritures_de_decompte_filtre_de_societe` : décompte d'une autre société désignant une écriture de la société (SQL
    direct) → absente ; écriture d'une autre société → absente.
11. `ecriture_designee_par_deux_decomptes_est_un_invariant` : `DbError::Invariant`.
12. (si D-1.4) `ecriture_annulee_et_sa_contre_passation` : écriture désignée par la trace, sa contre-passation →
    deux entrées, `reversal` faux puis vrai.

**`kesh-report` — `tests/documents.rs`** : les cas de l'AC-7 (13 à 18), plus `entries_with_documents` qui rend
l'écriture de décompte ssi elle a une pièce (19). Gardes de `documents.rs` (`BRANCHES * 3`, `* 2`, `UNION ALL`,
filtres `vr.company_id = je.company_id` et `vrd.company_id = je.company_id`, ordre d'affichage avec le code 3).

**`kesh-api` — de bout en bout** (données écrites par l'application : dépôt 84-3a, comptabilisation tva4b-1, pièce
84-6a)

20. `vat_concordance_e2e.rs` : `la_comptabilisation_ne_change_pas_la_concordance_de_sa_periode` (avant/après,
    `settlementEntries` d'une entrée) ; `ecriture_de_decompte_datee_de_la_periode_suivante` (date choisie au
    `POST …/settlement` → écart dans la période suivante) ; `annulation_puis_nouvelle_comptabilisation` (selon Q-2-1) ;
    concordance annuelle inchangée (AC-4), dans le fichier de 84-5 ou ici.
21. `journal_entry_documents_e2e.rs` : `ecriture_de_decompte_montre_les_pieces_du_depot` (PDF du portail joint par
    `POST /vat-returns/{id}/documents` → `GET /journal-entries/{E}/documents` rend `vatReturnDocument`, `vatReturnId`,
    `vatDocumentKind = portal_pdf` ; la pièce se lit par la route de 84-6a ; rôle Consultation et clé `read` → `200`) ;
    `hasDocuments` au journal (`GET /reports/journals`) sur l'écriture de décompte.
22. Aller-retour de sauvegarde (AC-8), dans `admin_full_import_e2e.rs` (son harnais) : concordance, justificatifs et
    téléchargement identiques après l'import.

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

| # | Mutation | Test qui rougit |
|---|---|---|
| M1 | retirer l'exclusion (ligne à sa place comptée comme une autre) | 1, 2, 20 |
| M2 | ranger la ligne hors place en `UNCODED_LINE_ON_VAT_ACCOUNT` | 3, 6, 20 |
| M3 | bornes exclusives dans `est_a_sa_place` (`<` au lieu de `<=`) | 4, 5 |
| M4 | exclure de `ledger.tax_due` mais pas de `ledger.accounts` | 1 |
| M5 | marque honorée sur une ligne codée | 7 (invariant rompu) |
| M6 | retirer `vr.company_id = je.company_id` ou `vrd.company_id = je.company_id` | 10, 15/16, gardes de construction |
| M7 | ne lire que les versions `filed` (oublier `superseded`) | 9, 17 |
| M8 | sixième branche ajoutée à `documents_of_entry` seul, non à l'union (deux chemins) | 19 (`hasDocuments`) |
| M9 | rendre les pièces de toutes les versions de la période | 17 |

## Dev Notes

### Ce qui doit être préservé

- 83-3a : l'ordre des écarts, les genres et motifs existants, `designatedAccountMismatches`, les refus, la trace
  `report.generated` ; une concordance sans écriture de décompte rend **exactement** la réponse d'avant, à `settlementEntries: []`
  près (champ neuf, tableau vide).
- 55-3a : les cinq branches, leurs règles et l'équivalence `hasDocuments` ⇔ liste non vide ; le tri et le
  dédoublonnage ; les exports CSV/PDF du journal et du grand livre (inchangés, ils ne portent pas les justificatifs) ;
  l'outil MCP du grand livre (ne porte pas le champ).
- La sauvegarde : aucun changement de format.

### Le service, précisément

```rust
// concordance_tva.rs, après lignes_de_concordance (même instantané)
let decomptes = vat_concordance::ecritures_de_decompte(instantane.conn(), company_id,
                                                      entree.periode.du, entree.periode.au).await?;
marquer_les_ecritures_de_decompte(&mut grand_livre, &decomptes);
```

La requête de l'AC-1 : réunion de branches **d'identifiants** (aucun texte comparé : l'avertissement « jamais
d'`UNION` » de `backup.rs:610-616` porte sur des chaînes en collation insensible, il ne s'applique pas ici), chacune
jointe à `journal_entries je` bornée par `je.company_id = ? AND je.entry_date BETWEEN ? AND ?` :
(1) `vat_returns vr ON vr.settlement_entry_id = je.id AND vr.company_id = je.company_id`, `reversal = 0` ;
(2) la trace de D-1.4, `reversal = 0` ; (3) `journal_entries o ON o.id = je.reverses_entry_id AND o.company_id =
je.company_id`, puis `o` désigné par (1) ou (2), `reversal = 1`. Index : `fk_vat_returns_settlement_entry`,
`uq_journal_entries_reverses`, `idx_journal_entries_company_date`.

### Inventaire de l'AC-9 (à recompter à l'étape 0)

| Site | Lit | Sort |
|---|---|---|
| concordance de la période (83-3a) | mouvement complet des comptes de TVA | **traité ici** (AC-1 à AC-3) |
| concordance annuelle (84-5) | lignes codées seulement | sans effet, test AC-4 |
| ancien rapport `GET /reports/vat` (`vat_report.rs:12-21`) | solde du compte d'impôt préalable désigné | **faussé** par l'écriture de décompte ; retiré par **83-6** (Epic 83), qui entre dans `main` avant cet epic (D-83.2). Si 83-6 n'est pas livrée au développement de cette story : issue à ouvrir, P2 |
| recodage (82-3b) et appariement (82-4), `vat_recoding.rs` | écritures à ligne sans code sur les comptes choisis | l'écriture de décompte y paraît ; la recoder la ferait entrer au formulaire. **Attendu de tva4b-1** : le geste « attributs de TVA » refusé sur une écriture possédée par un décompte (D-1.6). Sinon : issue à ouvrir, P2 |
| bilan (`balance_sheet.rs:505-513`) | classement des rôles | sans effet |
| saisie : assistant, contrepartie, compte de TVA (`journal_entries.rs:1513`, `contrepartie_tva.rs`, `vat_tax_account.rs`) | rôle d'un compte à la saisie | sans effet |
| réglages (`company_invoice_settings.rs`), erreurs | désignation, messages | sans effet |

### Sécurité

- Aucun chemin, aucun `storage_path` rendu par les justificatifs (la lecture de la pièce reste celle de 84-6a, qui
  vérifie l'empreinte).
- Filtre de société sur chaque table de chaque requête neuve (KF-002) ; un décompte d'une autre société ne peut ni
  exclure une ligne ni rattacher une pièce (AC-12).

### Propagation (avant chaque passe et au code)

`grep -rn "cinq genres\|GenreEcartConcordance (5)\|BRANCHES: usize = 5\|cinq colonnes\|cinq branches" crates frontend
docs` ; `grep -rn "UNCODED_LINE_ON_VAT_ACCOUNT" docs crates/kesh-api/tests frontend/src` (chaque liste des genres
gagne le sixième) ; `grep -rn "supplierDocument" docs/api-external.md` (chaque liste des genres de justificatif).

### Modules et taille — Dérogation à la règle de splitting

Modules touchés : `kesh-core` (concordance), `kesh-db` (une lecture), `kesh-api` (service, tests), `kesh-report`
(union), `kesh-i18n` (quatre clés), `frontend` (une ligne de table et une liste de garde) — **six** au sens de la règle,
pour plus de cinq. **Dérogation motivée** : la touche `frontend` est mécanique et imposée par deux gardes qui rougissent
sans elle (G33 (g) et `i18n-keys.test.ts`) ; elle n'a aucune logique. Les deux volets (concordance, justificatifs) sont
indépendants et petits ; le découpage du kickoff les a réunis (« l'écriture de décompte vue par les lecteurs ») et
l'orchestrateur a interdit de redécouper. Risque accepté : si la validation trouve un défaut qui recycle entre les deux
volets, proposer au rapport le découpage tva4b-2a (concordance) / tva4b-2b (justificatifs), sans l'appliquer.

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **tva4b-1** (écriture de décompte, serveur) :
  - **D-1.1** `vat_returns.settlement_entry_id` posé à la comptabilisation (une écriture par décompte et par version ;
    jamais deux décomptes sur la même écriture — l'AC-1 en fait un invariant), remis à `NULL` à l'annulation (C-0-5).
  - **D-1.2** les lignes de l'écriture de décompte sont **sans code TVA** (`vat_code_id IS NULL`) sur les comptes de
    TVA (et sur le compte de décompte et d'arrondi). Une ligne codée entrerait au formulaire.
  - **D-1.3** l'annulation contre-passe (`journal_entries.reverses_entry_id`) ; la date de la contre-passation (même
    date ou période ouverte) est de tva4b-1 ; cette story traite les deux cas.
  - **D-1.4** (Q-2-1) une **trace durable** de toute écriture de décompte passée, annulée comprise, lisible par
    `(company_id, entry_id) → vat_return_id` ; sans elle, une écriture annulée et sa contre-passation redeviennent des
    lignes ordinaires sans code.
  - **D-1.5** sa colonne `payment_entry_id` (et la trace de D-1.4 si c'est une table) inscrite à la liste close des
    absences admises de `kesh-db::backup` et, pour une table, à `TABLES_TO_TRUNCATE` (garde
    `absences_admises_epic_37_sont_gardees`).
  - **D-1.6** le geste « attributs de TVA » (recodage, appariement, `PATCH …/line-attributes`) refusé sur une écriture
    possédée par un décompte (`DocumentKind::VatReturn`, via `edit_permission`).
  - Routes `POST`/`DELETE /vat-returns/{id}/settlement` (`{ version, date?, roundingAccountId? }`) pour les tests de
    bout en bout ; date libre (C-0-8).
- **tva4b-6** (écran) : **D-6.1** le libellé du genre neuf à l'écran de concordance (le texte vient de l'AC-6), le
  bloc `settlementEntries` (ou sa mention), le lien vers le décompte ; **D-6.2** le genre `vatReturnDocument` dans
  `reports.types.ts` et `entry-documents.ts` (lecteur : `GET /vat-returns/{vatReturnId}/documents/{id}`, nom :
  `fileName`, libellé de genre par `vatDocumentKind`) — **avant la release** : entre tva4b-2 et tva4b-6, un clic sur ce
  justificatif dans la visionneuse échoue (`readerOf` sans branche), défaut interne à la branche d'epic ; captures et
  E2E d'écran ; manuel de l'écran.
- **Epic 84** : **84-1** (tables, colonnes, entités, sauvegarde des pièces : livré) ; **84-6a** (pièces : table remplie,
  `POST` et `GET …/documents/{docId}`, à fusionner dans `epic/tva-4-depots` puis reprise ici avant le développement,
  C-0-1) ; **84-5** (concordance annuelle : livrée, non touchée) ; **84-4a** (versions `superseded` qui gardent leur
  `settlement_entry_id`).
- **Epic 83** : **D-83.1** 83-3a (concordance, livrée) ; **D-83.2** 83-6 (retrait de `GET /reports/vat`, avant la
  release de cet epic) ; 83-3b (écran de concordance, livré : rend un genre inconnu par son code brut).
- **Epic 86** (TDFN, taux forfaitaire) : la concordance n'est pas servie dans ces méthodes (`motif_d_indisponibilite`) ;
  la règle est générique (aucune méthode lue) et vaudra si l'Epic 86 la sert.
- **Epic 87** (reçu, acomptes) : les acomptes se paient contre le compte de décompte (non lu) ; si l'Epic 87 sert la
  concordance en reçu, la règle s'applique telle quelle (rôles différés hors des totaux, 83-3a).

### Project Structure Notes

- Modifiés : `crates/kesh-core/src/accounting/vat_concordance.rs`, `vat_concordance_tests.rs` ;
  `crates/kesh-db/src/repositories/vat_concordance.rs`, `tests/vat_concordance_repository.rs` ;
  `crates/kesh-api/src/services/concordance_tva.rs`, `tests/vat_concordance_e2e.rs`,
  `tests/journal_entry_documents_e2e.rs`, `tests/admin_full_import_e2e.rs` ; `crates/kesh-report/src/documents.rs`,
  `tests/documents.rs` ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
  `frontend/src/lib/features/vat-form/vat-concordance-labels.ts`, `frontend/src/lib/shared/i18n-keys.test.ts` ;
  `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`.
- Aucun fichier neuf de production ; aucune migration ; aucun PDF de manuel ; aucun `CHANGELOG.md`.

### References

- Conception finale § 0 (principe 5), § 3.2, § 6.2, § 6.3, § 12 TVA-4 (lignes 4.2, 4.3) ; `droit-tva.md` § 8
  (conservation).
- Fichier d'epic (noms partagés, ligne tva4b-2, fichiers communs : `kesh-core/src/accounting/`,
  `kesh-report/src/documents.rs`) ; registre `epic-tva4b-choix-autonomes.md` (C-0-3, C-0-4, C-0-5, C-0-8).
- Fiches 83-3a (concordance), 84-5 (concordance annuelle), 84-6a (pièces, Dev Notes « Justificatifs d'une écriture »),
  55-3a (justificatifs) ; entrée 8 des issues à ouvrir de l'Epic 84 (propriété de `settlement_entry_id`, tva4b-1).
- `CLAUDE.md` § Review Iteration Rule (inventaire des sites non résolus, propagation), § Migration breaking policy (aucune
  migration ici), § Règle de splitting préventif (dérogation ci-dessus).

## i18n (quatre locales)

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `vat-form-concordance-kind-vat-settlement-entry-other-period` | Écriture de décompte d’une autre période | Abrechnungsbuchung einer anderen Periode | Registrazione di rendiconto di un altro periodo | Settlement entry of another period |

Placées à la suite des clés `vat-form-concordance-kind-` de chaque catalogue. Aucun message serveur neuf (aucun code
d'erreur neuf).

## Captures d'écran

Aucun contrôle visible ajouté par cette story (la touche d'écran est un libellé de repli déjà rendu par l'écran de
83-3b) : captures à tva4b-6. Si la validation estime le libellé visible, une capture de l'écart à l'écran de concordance
(thème clair) sur une base de démonstration, jointe au Dev Agent Record.

## Notes de version

- **Ajouté** — La concordance de la TVA d'une période ne compte plus l'écriture de décompte datée dans la période de son
  décompte (celle de la concordance annuelle au 31 décembre comprise) : elle la nomme à part
  (`settlementEntries`) ; une écriture de décompte datée d'une autre période y paraît comme écart de genre
  `VAT_SETTLEMENT_ENTRY_OTHER_PERIOD`, avec le décompte qu'elle porte.
- **Ajouté** — L'écriture de décompte montre comme justificatifs les pièces de son décompte (PDF du portail, XML
  envoyé, autre pièce) : genre `vatReturnDocument` de `GET /api/v1/journal-entries/{id}/documents`, avec
  `vatReturnId` et `vatDocumentKind` ; `hasDocuments` au journal et au grand livre.
- **Contrat** : ajouts seulement — une valeur de plus dans deux listes fermées (genre d'écart, genre de justificatif),
  des champs neufs. Un client qui rejette une valeur inconnue doit les accepter.

## Choix autonomes et questions produit

### Choix

- **C-2-1** — **« À sa place »** (date de l'écriture dans la période de son décompte) décide l'exclusion, et non
  l'égalité de la période du décompte avec celle de la concordance. Motif : l'écriture de la concordance annuelle
  (période = l'année) est datée dans la dernière période ; elle n'est pas « d'une autre période ». Pour un décompte
  périodique, les deux règles coïncident. Alternative : égalité des périodes (faux écart chaque année au dernier
  trimestre). Réversible : une fonction pure.
- **C-2-2** — **Exclure** l'écriture à sa place du membre « grand livre » (totaux **et** comptes lus) et la **nommer**
  dans un champ neuf `settlementEntries`, plutôt que la garder au grand livre avec un écart « neutre ». Motif :
  l'invariant `difference = Σ effets` reste exact et le statut `balanced` reste juste ; rien n'est retranché en silence.
  Alternative : un genre d'écart « attendu » (statut à redéfinir, invariant à scinder). Réversible avant la release.
- **C-2-3** — Le genre neuf s'ajoute **en dernier** de la liste fermée (6e), sa décision précède `classer`. Motif : ne
  déplacer aucune valeur existante (tables de l'écran, G33). Alternative : en tête « dans l'ordre de décision »
  (déplace l'ordre de la garde).
- **C-2-4** — Une ligne **codée** d'une écriture de décompte ignore la marque et suit le chemin ordinaire. Motif :
  l'exclure romprait l'invariant (sa contribution au formulaire n'aurait plus de ligne) ; tva4b-1 n'écrit que des lignes
  sans code (D-1.2), le cas n'arrive que par une donnée posée hors de Kesh ; signaler (genre ordinaire) plutôt que
  bloquer (`500`). Alternative : invariant rompu (`500`).
- **C-2-5** — **Tous les genres** de pièce (`xml_sent`, `portal_pdf`, `other`) sont justificatifs de l'écriture de
  décompte, non le seul PDF du portail. Motif : conception § 6.2 (« Elles s'affichent comme justificatifs ») ; le genre
  est rendu (`vatDocumentKind`) pour que l'écran les distingue. Alternative : `portal_pdf` seul (principe 5 du fichier
  d'epic, plus étroit).
- **C-2-6** — L'écriture de décompte d'une version ne montre que **les pièces de cette version**. Motif : chaque
  version a son dépôt, son PDF et, s'il y a lieu, sa propre écriture ; le rectificatif porte la période entière, son PDF
  la justifie. Les pièces des versions antérieures restent lisibles par leur décompte. Alternative : toutes les pièces de
  la période (mêlerait le PDF remplacé au justificatif du delta).
- **C-2-7** — Une écriture de décompte **annulée** et sa contre-passation n'ont pas de pièce du dépôt pour
  justificatif ; la branche suit le seul lien vivant `settlement_entry_id`. Motif : simplicité (la trace de D-1.4 sert
  la concordance, non les justificatifs) ; la pièce reste lisible par le décompte. Alternative : suivre aussi la trace.
- **C-2-8** — L'ensemble D se lit par **une requête séparée** de `lignes_de_concordance`, sur le même instantané, et la
  marque se pose par une fonction de `kesh-core`. Motif : la requête de 83-3a reste « propre » (C-3-2 de 83-3a) et sans
  doublon de ligne (aucune unicité sur `settlement_entry_id`) ; la règle de jointure s'écrit une fois. Alternative : une
  jointure dans la requête des lignes.
- **C-2-9** — Le justificatif rend `number: null` et l'identifiant de la **pièce** dans `id`, avec `vatReturnId` pour
  la route de lecture. Motif : la pièce n'a pas de numéro ; l'écran (tva4b-6) compose son libellé. Alternative : un
  numéro fabriqué (année, période, version) côté serveur.
- **C-2-10** — Aucune modification de la sauvegarde ; un test d'aller-retour l'éprouve (AC-8). Motif : rien de neuf à
  emporter ; le test ferme le doute sur la restauration des liens et des pièces.
- **C-2-11** — Dérogation à la règle de splitting pour une touche `frontend` mécanique (une ligne et une liste de garde)
  plutôt que de laisser rougir G33 jusqu'à tva4b-6. Alternative : déplacer le genre neuf à tva4b-6 (la concordance
  resterait fausse entre les deux).

### Questions produit (tranchées comme le dirait la conception ; le développement suit la proposition)

- **Q-2-1** — **La trace des écritures de décompte annulées.** C-0-5 remet `settlement_entry_id` à `NULL` à
  l'annulation : l'écriture annulée et sa contre-passation ne sont alors plus reconnues, et une écriture annulée datée
  de sa période, contre-passée dans une période ultérieure, ferait dans la concordance de sa période un faux écart
  `UNCODED_LINE_ON_VAT_ACCOUNT` de tout le mouvement, dès qu'une nouvelle écriture est passée. **Proposition** : tva4b-1
  garde une trace durable (D-1.4) — de préférence une table d'historique dans sa migration unique (une ligne par
  écriture de décompte passée : société, décompte, écriture, jamais effacée), plutôt qu'une colonne sur
  `journal_entries` (clé étrangère circulaire avec `vat_returns.settlement_entry_id`, ordre de restauration). C'est un
  écart aux noms partagés (« une seule colonne ») que tva4b-1 doit dire et motiver, avec l'accord de l'orchestrateur.
  **Repli si tva4b-1 ne la livre pas** : l'ensemble D ne comprend que les liens vivants et leurs contre-passations ;
  l'écriture annulée et sa contre-passation restent des lignes sans code, signalées en `UNCODED_LINE_ON_VAT_ACCOUNT`
  (visibles, jamais cachées), le manuel le dit, et une issue s'ouvre (P2, `bug` : faux écart de concordance).
- **Q-2-2** — **Le libellé et la conduite à tenir** pour une écriture de décompte d'une autre période : la conception ne
  dit que « listée ». **Proposition** : écart ordinaire (statut `discrepancies`), sans refus ni correction proposée ; le
  manuel indique de la contre-passer et de la repasser à sa date, ou de laisser l'écart s'il est voulu (exercice clos,
  C-0-8).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif ; choix C-2-1 à C-2-11, questions Q-2-1 et Q-2-2, à
  reporter au registre par l'orchestrateur.
