# Story 87-2b : Reçu — transfert au paiement des factures fournisseur

Status: ready-for-dev

Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7, story 7.2 de la conception, côté fournisseur).
Aucune issue. **Aucune migration.** Même mécanique que 87-2a, **même module de calcul** (C-0-5) : cette fiche
n'ajoute aucun calcul, elle branche les chemins de paiement fournisseur sur `vat_transfert` (87-2a). Dépend de 87-2a,
de 87-1a (factures fournisseur écrites en rôles différés) et de l'Epic 85 (**85-7a** : codes, part non déductible,
acquisitions — le fichier d'epic cite « 85-5 » pour `deductible_pct` ; dans l'Epic 85 tel qu'il est découpé, c'est
**85-7a**).

## Story

En tant que **comptable d'une société qui décompte selon les contre-prestations reçues**,
je veux **que le paiement d'une facture fournisseur écrite en rôles différés transfère, dans son écriture même,
l'impôt préalable de chaque code du compte différé vers le compte d'impôt préalable, part non déductible exclue, et
que toute annulation le défasse**,
afin que **l'impôt préalable ne soit déduit que dans la période du paiement (conception § 1.5), tiré du seul grand
livre, par quelque chemin que la facture soit payée ou dé-payée**.

## Contexte

### Ce que dit la source (recopié ; la fiche fait foi)

- Conception § 1.5 : le transfert « par code, au prorata du montant réglé […] vaut pour les soldes (escompte, perte) et
  pour les factures fournisseur » ; rôles différés et compte `VatRecoverableDeferred` (« impôt préalable sur dettes
  ouvertes ») ; pour l'impôt préalable, art. 40 LTVA (*non relu dans `droit-tva.md`*).
- Conception § 3.1 : la part non déductible d'un code d'achat (`deductible_pct` < 100) ne va pas sur le compte d'impôt
  préalable, elle va à la charge (#393).
- Conception § 11, risque 6 : chemins de lot de paiement et d'annulation de rapprochement compris ; le différé de la
  pièce revient à zéro.
- Registre : C-0-3 (compte différé `VatRecoverableDeferred`), C-0-4 (reclassement de la base d'un code sans impôt, ici
  « l'inverse pour un achat »), C-0-5, C-0-6.

### Ce qu'est le code aujourd'hui (lu au worktree, `f55d592fb`)

**Une facture fournisseur se paie en une fois, pour son TTC.** `supplier_invoices::pay_in_tx_as`
(`supplier_invoices.rs:2516`) lit le compte créanciers **et** le montant sur la ligne de crédit de l'écriture d'achat
(`purchase_payable_line`, `:2432`, étape (2) `:~2575`), écrit `D créanciers TTC / C contrepartie TTC` (`:~2690-2707`,
création `:2719`) et pose `settlement_journal_entry_id` (`:2747`). Aucun paiement partiel n'existe : chaque paiement
est **le dernier** (`regle = du_avant = TTC`), et le prorata de 87-2a y rend le reste exact.

**Les écrivains du règlement fournisseur — ensemble clos, tenu par un test lexical.** `crates/kesh-db/tests/
letterings_lexical.rs:620` (`supplier_settlement_writers_sync_or_dissolve`) nomme les **cinq** fonctions qui écrivent
`settlement_journal_entry_id` (`:645-654`) :

| # | Fonction | Rôle | Appelée par |
|---|---|---|---|
| P1 | `supplier_invoices.rs::pay_in_tx_as` (`:2516`) | paiement | la fiche (`pay`, `:2454` → `routes/supplier_invoices.rs:999`), la confirmation d'un lot pain.001 (`pay_in_tx`, `:2481` ← `payment_batches::confirm_batch`, `payment_batches.rs:733`, appel `:799`), le rapprochement (`routes/reconciliation.rs::accept_one_supplier_invoice`, `:3981`, appel `:4101`) |
| P2 | `grouped_settlements.rs::pay_supplier_inner` (`:2518`) | paiement groupé | `pay_supplier_invoices_in_tx` (`:2474`) ← `routes/reconciliation_group.rs:209` |
| C1 | `supplier_invoices.rs::cancel_settlement_in_tx` (`:3458`, contre-passation `:3550`) | annulation du paiement | la fiche (`cancel_settlement`, `:3653`), le dé-rapprochement (`reconciliation_cancel.rs:954`) |
| C2 | `grouped_settlements.rs::supplier_cancel_in_tx` (`:2140`, contre-passation `:2217`) | dé-rapprochement d'un groupe | `grouped_settlements::cancel_in_tx` (`:1938`) |
| C3 | `supplier_invoices.rs::cancel_in_tx` (`:3136`, contre-passation de l'**achat** `:3226`) | annulation de la facture, ouverte **ou payée** : payée, le paiement **reste au grand livre, détaché** (`:3090-3096`, colonnes `settlement_*` vidées `:3243-3256`) | `cancel` (`:3316`) |

**Le lecteur positionnel fournisseur.** `grouped_settlements::supplier_difference_account_of`
(`grouped_settlements.rs:1639-1700`) lit **toutes** les lignes de l'écriture groupée par `line_order`, exige
`lines.len() == n + 1 + tail` (« lignes d'arrondi et d'écart inattendues ») et rend `lines.last()` comme compte
d'écart. Des lignes de transfert ajoutées en fin d'écriture le casseraient (AC-6).

**La part non déductible** (85-7a, AC-7 et AC-8 de sa fiche) : une **ligne ordinaire sans attribut `vat`** au débit de
la charge ; seule la part **déductible** va sur le compte d'impôt préalable (en reçu : différé, 87-1a). Le transfert,
qui lit le seul différé, la respecte par construction.

**Les acquisitions** (85-7a, AC-8) : par code, deux lignes `tax` dans un groupe — crédit TVA due (`due`), débit impôt
préalable (part déductible). Si 87-1a les diffère, elles portent deux lignes `tax_deferred`, l'une sur
`VatPayableDeferred`, l'autre sur `VatRecoverableDeferred`.

**Lots pain.001** (`payment_batches.rs`) : création, annulation d'un lot `generated` (`cancel_batch`, `:987`),
libération d'une facture (`release_items`, `:1081`), téléchargement (`download_pain001`, `:1339`) ne passent aucune
écriture ; seule la confirmation (`confirm_batch`) paie, par P1. Le « retour » du lot — la transaction du relevé —
se **rattache** au paiement déjà passé (`reconciliation_link::link_in_tx`, `reconciliation_link.rs:366`, et
`find_open_supplier_invoice_in_account_batch`, `reconciliation.rs:937`) : aucune écriture neuve.

## Acceptance Criteria

### A. Le calcul (réemploi de 87-2a, rien de neuf)

1. **AC-1 — Un seul module.** Les paiements fournisseur appellent `kesh_core::accounting::vat_transfert::
   calculer_transfert` et `kesh_db::repositories::vat_transfert::{restes_de_la_piece_in_tx, lignes_de_transfert}`
   (87-2a). Cette story sert `PieceRef::SupplierInvoice(id)` dans `restes_de_la_piece_in_tx` ; **aucune** fonction de
   calcul propre au fournisseur (garde : `grep -rn "fn .*prorata\|round_to_centimes" crates/kesh-db/src/repositories/
   supplier_invoices.rs grouped_settlements.rs payment_batches.rs` ne rend rien de neuf ; DRY vérifié en revue).
2. **AC-2 — Le reste d'une facture fournisseur** (sources, AC-6 de 87-2a appliqué) : l'écriture d'achat
   (`purchase_journal_entry_id`) ; les écritures de transition de la pièce et leurs contre-passations
   (`sources_de_transition`, 87-3a) ; **aucun paiement** (une facture `open` n'en porte pas ; un paiement annulé a
   vidé `settlement_journal_entry_id`, lui et sa contre-passation sortent ensemble des sources). ⚠️ **Écart assumé à
   la règle de 87-2a**, qui compte les règlements en cours de la facture client : pour `PieceRef::SupplierInvoice`,
   le paiement n'est **jamais** une source, même la facture `paid` — l'écriture d'un paiement groupé est partagée
   entre ses membres, et ses lignes de transfert ne portent pas la facture : les sommer par code mêlerait les
   transferts des autres membres (C-2b-9). Pour une facture payée, la fonction rend donc le différé **d'avant le
   paiement**, c'est-à-dire ce que le paiement a transféré (AC-3) — ce que lit l'AC-9. Le « différé de la pièce »
   **après** paiement que les tests constatent n'est pas cette fonction : c'est le solde, par code et compte
   différé, des lignes différées de l'achat, des transitions **et** de l'écriture de paiement en cours et de sa
   contre-passation (paiement seul : celles de la facture, nul après paiement et égal à son reste d'avant
   paiement après contre-passation ; groupe : le total des membres, nul après paiement, égal à la somme de leurs restes
   après contre-passation C2). La fonction prend une `&mut MySqlConnection` (lecture seule, sans verrou propre) : la
   vue des motifs de l'AC-9 l'appelle hors transaction. Côté de chaque reste
   **lu au rôle de son compte différé** : `VatRecoverableDeferred` → `Cote::Achat` (débit positif, cible : compte
   d'impôt préalable) ; `VatPayableDeferred` (acquisition différée) → `Cote::Vente` (crédit positif, cible : compte de
   TVA due) ; un appel de `calculer_transfert` par côté. Base déclarée d'une ligne `tax_deferred` (TVA d'importation,
   « ligne de TVA seule » de 85-7a) : comptée **dans le sens du côté** (`+b` du côté du solde différé, `−b` de
   l'autre) — la règle de 87-2a, énoncée pour les deux côtés.
   **Acquisition (un code, deux comptes différés).** Le reste se lit par **(code, côté)**, le côté étant celui du
   rôle du compte différé de la ligne `tax_deferred` : la règle `several_deferred_accounts` de 87-2a (AC-6) ne vise
   que deux comptes différés **d'un même côté**, jamais l'acquisition (C-2b-7 ; 87-2a le reprend). La ligne
   `base_deferred` d'une acquisition est **une seule** (le débit de la charge : le groupe porte la base, 85-7a AC-8,
   aucune base déclarée sur ses deux lignes de TVA) : **les deux côtés lisent cette même base `B`** (valeur absolue
   de `Σ (débit − crédit)` de ses lignes `base_deferred`), chacun l'écrivant en `baseAmount` de sa ligne de
   transfert ; lue au sens du seul côté `Vente` (crédit positif), elle serait négative et refuserait à tort
   (`negative_remaining`). Chaque côté déclare la même base sur sa propre ligne ; que le formulaire ne la compte
   qu'une fois (38x, ligne de TVA due ; 400/405 comptent l'impôt de la ligne de déduction) se **vérifie à l'étape 0**
   dans `vat_form.rs` et se prouve par le test d'acquisition.
   **Le reste est celui du grand livre** : la part déductible et la part non déductible ne se recalculent jamais au
   paiement (un `deductible_pct` du code modifié entre la validation et le paiement est sans effet).
3. **AC-3 — Toujours le dernier.** `regle = du_avant` = le TTC lu par `purchase_payable_line` (P1) ou la contribution
   de la facture au groupe (P2) ; `Issue::Encaissee`. Le transfert est donc le reste exact de chaque code : le
   différé de la facture tombe à zéro au paiement. Aucun escompte ni perte n'existe côté fournisseur (pas de solde) :
   `Issue::Eteinte` n'est jamais employée ici.
4. **AC-4 — Pièce en convenu (C-0-6).** Restes nuls (aucun reste non nul, y compris une pièce transitionnée reçu →
   convenu dont les lignes différées se compensent) → aucun transfert écrit et aucune lecture d'un compte de TVA
   (AC-7 ne lit un compte que si une part **imposée** existe de son côté ; la lecture des restes, elle, a lieu pour
   tout paiement, AC-8) ; écriture et audit **identiques** à ceux d'avant la story (non-régression P1, P2).

### B. Les lignes, chemin par chemin

5. **AC-5 — Forme** (`lignes_de_transfert` de 87-2a, côté `Achat`) : part imposée : `D compte d'impôt préalable`
   (`tax`, code, groupe `g`, `baseAmount = part.base`) / `C compte différé` (`tax_deferred`, même code, même groupe,
   `baseAmount = part.base`) ; part sans impôt : `D compte de charge` (`base`, code, groupe `g'`) / `C même compte`
   (`base_deferred`, même code, même groupe) ; acquisition différée : en plus, côté `Vente`, `D compte différé TVA
   due` (`tax_deferred`) / `C compte de TVA due` (`tax`), base déclarée = base de l'acquisition. Lignes ajoutées **en
   fin d'écriture** ; groupes numérotés à la suite d'une facture à l'autre dans un groupe (≤ 999).
6. **AC-6 — Lecteur positionnel fournisseur** : `supplier_difference_account_of` lit les lignes **non codées**
   (`AND jel.vat_role IS NULL` à sa requête, `grouped_settlements.rs:1654-1656`) — les lignes de transfert sont les
   seules lignes codées d'une écriture de paiement ; `difference_account_of` (client, fonction `:1561`, requête `:1582-1584`) reçoit le même filtre
   par symétrie (87-2a le laisse inchangé, sa lecture par position s'arrêtant avant les lignes ajoutées ; le filtre
   le rend robuste). Test : groupe fournisseur en reçu avec arrondi et écart → bon compte d'écart ; sans le filtre,
   `Invariant` (mutation M3). Étape 0 : `grep` des autres lecteurs des lignes d'une écriture de paiement fournisseur
   (`settlement_journal_entry_id` joint à `journal_entry_lines`, lectures par `line_order`) ; chacun filtre par compte
   ou par `vat_role IS NULL`, liste citée au Change Log.
7. **AC-7 — Les comptes de TVA du transfert** : le compte d'impôt préalable (cible `Achat`) est relu au paiement par l'accesseur **de 87-2a** :
   `company_invoice_settings::vat_account_for_transfer(conn, company_id, DesignatedRole::VatRecoverable)` — une seule
   fonction paramétrée par le rôle désigné (AC-10 de 87-2a, C-2a-11), que cette story **emploie sans en écrire une
   seconde** ; jamais un `vat_recoverable_account_for_write` (l'ancien `vat_payable_account_for_write`,
   `company_invoice_settings.rs:899`, est supprimé par 85-1 : l'étape 0 constate ce qui existe). Mêmes refus, dans
   l'ordre : réglage vide, compte absent ou archivé → `ConfigurationRequired("default_vat_recoverable_account_id")` ;
   type contraire → `DesignatedAccountsWrongType` ; non imputable → `ConfigurationRequired`. **Verrou partagé**
   (`LOCK IN SHARE MODE`, comme la validation, 15-5d), non `FOR UPDATE` : le paiement est un geste fréquent, et un
   verrou exclusif sur le compte d'impôt préalable le sérialiserait avec toute validation de facture fournisseur
   (cycle connu avec la confirmation d'un lot, `routes/supplier_invoices.rs:923`). Lu **une fois** par écriture,
   seulement si une part **imposée** (impôt non nul) du côté `Achat` existe : une facture dont tous les codes sont
   sans impôt (reclassement `base_deferred` → `base` seul) ne lit **aucun** compte de TVA et se paie même sans compte
   d'impôt préalable désigné (87-2a de même : `compte_tva_id` vaut `None` sans part imposée `Encaissee`, son AC-8).
   **Acquisition différée : un second compte.** Sa part `Vente` (AC-5) écrit au compte de TVA due ; il est relu par le
   **même** accesseur, `vat_account_for_transfer(conn, company_id, DesignatedRole::VatPayable)`, aux mêmes refus et
   au même verrou partagé, une fois par écriture, seulement si une part imposée `Vente` existe (C-2b-10) ; les deux
   comptes se lisent dans l'ordre compte d'impôt préalable puis compte de TVA due, après la contrepartie et avant
   l'exercice. **Il a sa garde du compte soldé** (C-2b-11) : un compte de TVA due égal au compte créanciers passe le
   contrôle de type (les deux sont des passifs) ; la part `Vente` le créditerait dans l'écriture même qui débite les
   créanciers du TTC — un `D X / C X` que seule la comparaison d'identifiants ferme (doc de
   `ensure_not_claim_account`, `invoice_settlements.rs:~877-880`), et la TVA due de l'acquisition se mêlerait à la
   dette fournisseur. Sujet : `ClaimSubject::Designated(GapAccountRole::AcquisitionVatPayable)` (variante neuve :
   `role()` → `SettlementAccountRole::VatPayable`, exposé `vat_payable` ; `claim()` → `ClaimSide::Payable`) — la
   variante `GapAccountRole::VatPayable` du côté client garde `Receivable`. Le `match (role, claim)` des textes
   (`kesh-api/src/errors.rs:9330`, aujourd'hui `(SettlementAccountRole::VatPayable, _)`) se scinde : `(VatPayable,
   Receivable)` garde son texte, `(VatPayable, Payable)` est neuf (clé `error-settlement-vat-payable-account-is-payable`,
   « Le compte { $account }, désigné dans les réglages comme compte de TVA due, est le compte créanciers de cette
   facture : un administrateur doit désigner un autre compte dans Administration → Facturation. », quatre locales).
   **Garde du compte soldé** du compte d'impôt préalable : égal au compte créanciers →
   `refuse_if_claim_account` avec `ClaimSubject::Designated(GapAccountRole::VatRecoverable)` ; ⚠️ le code d'aujourd'hui
   ne sait pas l'exprimer : `ClaimSubject::claim()` rend **toujours** `ClaimSide::Receivable` pour un compte désigné
   (`invoice_settlements.rs:~850`, et sa doc : « dette fournisseur + compte désigné est irreprésentable », 15-6b F5).
   La story **lève cette limite** : `GapAccountRole::VatRecoverable` et `GapAccountRole::AcquisitionVatPayable`
   (neufs, C-2b-11), `claim()` rend le côté **par rôle** (`VatRecoverable` et `AcquisitionVatPayable` →
   `ClaimSide::Payable`, les autres rôles → `Receivable` ; `role()` de `AcquisitionVatPayable` →
   `SettlementAccountRole::VatPayable`), `SettlementAccountRole::VatRecoverable`
   (neuf, `as_str` = **`vat_recoverable`**, en snake_case comme `vat_payable` et la convention documentée de
   `details.role`, `docs/api-external.md:1001`). **Sites qui branchent sur le rôle** (liste close, `grep -rn
   "SettlementAccountRole::VatPayable\|GapAccountRole::VatPayable"`, relue à l'étape 0) : `ClaimSubject::role()`
   (`invoice_settlements.rs:859`) et son test (`:1408`), l'enum `SettlementAccountRole` (`kesh-db/src/errors.rs:3310`) et son `as_str` (`:3332`)
   et ses tests (`:3700`, `:3743`), le `match (role, claim)` des textes (`kesh-api/src/errors.rs:~9290`, arm neuf
   `(VatRecoverable, _)` : « désigné comme compte d'impôt préalable, est le compte créanciers de cette facture » ;
   l'arm `(VatPayable, _)` de `:9330` scindé en `(VatPayable, Receivable)` et `(VatPayable, Payable)`, ci-dessus) et
   sa liste de test (`:~10875`), quatre locales ; les docs de `GapAccountRole` et `ClaimSubject` (« toujours comparé
   à une créance client », « irreprésentable ») sont réécrites. Sites construits sans être lus, rien à y changer :
   `invoice_settlements_write.rs:794` et le test `invoice_write_off.rs:1472`. `claim_account_failed_proposal` et
   l'interception de `confirm_batch` transmettent le rôle à `claim_account_refusal_details` (`invoice_settlements.rs:956`),
   qui écrit `role.as_str()` : le nouveau variant y entre sans code de plus. **Atteignabilité** : l'accesseur juge le
   **type** avant la garde (AC-10 de 87-2a) et attend un **actif** pour `VatRecoverable` (`expected_type`,
   `company_invoice_settings.rs:1030`, `VAT_SETTING_ACCOUNT_TYPES.recoverable = Asset`) ; un compte créanciers de
   type passif, désigné comme impôt préalable, sort donc `DESIGNATED_ACCOUNT_WRONG_TYPE`. La garde n'est atteinte
   que si le compte créanciers de l'écriture d'achat a été **retypé en actif** après la validation (patron du côté
   client : « compte débiteurs changé de type depuis, puis désigné », `docs/api-external.md:1001`). Pour `AcquisitionVatPayable`, aucun retypage n'est requis : le compte de TVA due est un passif (`VAT_SETTING_ACCOUNT_TYPES.payable`, `company_invoice_settings.rs:2000`) comme le compte créanciers ; le contrôle de type passe, et la garde refuse seule la désignation du compte créanciers comme compte de TVA due d'une acquisition (test de l'acquisition, § Tests). Tests :
   (a) compte créanciers passif désigné comme impôt préalable → `DESIGNATED_ACCOUNT_WRONG_TYPE` ; (b) compte
   créanciers retypé en actif après la validation, puis désigné → `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`
   (`claim: payable`, `role: vat_recoverable`) sur la fiche, `failed[]` au rapprochement, lot refusé. Le compte
   **différé**, lui, n'est jamais choisi : il est celui de l'écriture d'achat (AC-2).
8. **AC-8 — Chemins** (calcul dans la transaction, sous le verrou de la facture déjà pris, après les refus existants,
   avant `journal_entries::create_in_tx`) :
   - **Une seule fonction d'orchestration**, celle de 87-2a (C-2a-13) : `vat_transfert::transfert_du_reglement_in_tx`
     (kesh-db, `piece: PieceRef::SupplierInvoice(id)`, `regle = du_avant` = le TTC, `Issue::Encaissee`) lit les restes,
     appelle `calculer_transfert`, lit les comptes de TVA (AC-7) et rend lignes, groupe suivant et audit. Les cinq
     chemins fournisseur vivent dans `kesh-db` : aucun appel direct de `kesh-api`, et `DesignatedRole`
     (`pub(in crate::repositories)`) reste invisible de la route. **Les bras « fournisseur » que 87-2a laisse en
     `DbError::Invariant` sont remplacés ici** (reprise de 87-2a P5) : le `match (pièce, côté)` de la garde du compte soldé
     de l'orchestration (AC-11 de 87-2a) reçoit ses deux sujets — `(SupplierInvoice, Achat)` →
     `GapAccountRole::VatRecoverable`, `(SupplierInvoice, Vente)` → `GapAccountRole::AcquisitionVatPayable` (AC-7) —, et
     `restes_de_la_piece_in_tx(PieceRef::SupplierInvoice)` (AC-6 de 87-2a) lit les restes par (code, côté) ; aucun
     appel fournisseur ne rend plus `Invariant` : ni les quatre voies de paiement (fiche, lot, rapprochement, groupe —
     P1 et P2), ni la lecture du motif AC-9 (`supplier_invoice_cancel_blocker`) ; C1 et C2 n'appellent pas 87-2a (tests
     d'intégration de ces voies, § Tests : aucun `Invariant`).
   - **P1 `pay_in_tx_as`** : un seul branchement sert la fiche, le lot pain.001 et le rapprochement. Dans
     `confirm_batch`, un refus du transfert d'une facture annule le lot entier, comme tout refus de `pay_in_tx`
     aujourd'hui (le lot est atomique, `payment_batches.rs:~790-830`) ; la facture est **nommée par les `details`
     du refus** (`supplierInvoiceId`, AC-10) — la seule interception du lot (`:~807-830`) ne reconstruit que le refus
     « contrepartie = dette » avec son lot. Place dans `pay_in_tx_as` : le reste est lu après (3 ter) et le compte
     d'impôt préalable relu à la place de la TVA due du solde client (après la contrepartie, avant l'exercice (4)).
   - **P2 `pay_supplier_inner`** : par membre, reste exact ; lignes après l'écart (AC-6). L'écart du groupe ne
     corrige pas l'impôt préalable, comme en convenu (C-2a-5 de 87-2a). Les comptes de TVA (AC-7) sont lus **une
     fois** pour le groupe, après les verrous de toutes les factures et du compte bancaire (étapes 4 et 5) et avant
     `create_group_entry` ; les refus du transfert deviennent des `GroupRefusal` (AC-10), non des `DbError` de la
     requête (§ Pattern batch).
   - **C1, C2** : aucun code neuf — la contre-passation recopie les lignes de transfert (codes, groupes, bases
     déclarées ; `journal_entries.rs:4637`), datée `OriginDate` (date du paiement) ; `VAT_PERIOD_FILED` si la période
     est déposée. Tests : le différé de la pièce (solde des lignes différées, AC-2, paiement et contre-passation
     compris) revient à sa valeur d'avant le paiement.
   - **C3 `cancel_in_tx` d'une facture payée écrite en rôles différés** : **refusé** (AC-9).
   - **C3 d'une facture ouverte** : la contre-passation de l'achat, datée de l'achat, défait ses lignes différées ;
     aucun transfert n'existe ; rien de neuf.
     Facture ouverte **transitionnée** (87-3a) : refusée par 87-3a (`409 VAT_TRANSITION_POSTED_FOR_PIECE`, AC-11 de
     87-3a), de même que son repassage en brouillon.
9. **AC-9 — Refus neuf : annuler une facture payée dont le paiement a transféré l'impôt préalable.** Aujourd'hui
   l'annulation d'une facture payée contre-passe l'achat **à la date de l'achat** et laisse le paiement détaché à sa
   date. En reçu, le paiement porte le transfert (impôt préalable déduit à la date du paiement) : la contre-passation
   de l'achat rendrait le compte différé négatif et laisserait l'impôt préalable déduit pour une prestation annulée.
   Kesh refuse donc, **refus de certitude** : `SettlementCancelBlocker::SupplierInvoicePaidWithVatTransfer`, code
   `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` (`409`, `DbError::SupplierInvoiceNotCancellable`, `details` des autres
   motifs de ce refus), rendu par `supplier_invoice_cancel_blocker` (`supplier_invoices.rs:3028`, une seule fonction
   pour lire et pour refuser : la fiche masque le bouton). **Le critère se lit par facture, sur le reste différé de
   la pièce, non sur l'écriture de paiement** : la facture est `paid` **et** `restes_de_la_piece_in_tx(
   SupplierInvoice(id))` porte **au moins un reste non nul** (impôt ou base d'un code ; les sources excluent le
   paiement, AC-2 : ce reste est exactement ce que le paiement a transféré, AC-3). « Non nul », et non « non vide » :
   une facture transitionnée reçu → convenu (87-3a) porte des lignes différées de somme nulle — son paiement n'a rien
   transféré, ce n'est pas ce refus qui la garde mais celui de 87-3a (`VAT_TRANSITION_POSTED_FOR_PIECE`, AC-11 et
   AC-12 de 87-3a). Le refus `several_deferred_accounts` de la lecture (AC-6 de 87-2a, seule incohérence que la
   lecture elle-même rend ; les motifs du calcul pur, AC-4 de 87-2a, ne sont pas évalués ici) compte comme « non
   nul » — la lecture du motif ne refuse jamais pour une autre raison, elle annonce le blocage (C-2b-6). Motif : « une ligne
   `tax_deferred` dans l'écriture de paiement » (critère de la première rédaction) manquait la facture dont tous les
   codes sont sans impôt (le transfert n'est alors que le reclassement `base_deferred` → `base`, sans `tax_deferred`)
   et refusait **à tort** le membre en convenu d'un groupe mixte, dont l'écriture de paiement partagée porte les
   lignes de transfert d'un autre membre. Place : après les rangs « brouillon » et « annulée », avant la queue de
   l'achat. **Ce que touche l'ajout du motif** (liste close, chacun cité à l'étape 0) : la **liste fermée** de
   `cancel_in_tx` (`supplier_invoices.rs:~3190-3197`, où seuls les motifs listés sont refusés par le geste — sans
   elle, la fiche masque le bouton mais `POST …/cancel` annule), `SettlementCancelBlocker::code()`
   (`kesh-db/src/errors.rs:~1115`), les trois `match` exhaustifs de `kesh-api/src/errors.rs` (`:~8155`, `:~9031`,
   `supplier_invoice_cancel_blocked_text` `:~9087`) et le motif du frontend. Le chemin : annuler d'abord le
   paiement — par l'annulation du règlement (C1) s'il n'est pas rapproché, par le **dé-rapprochement** (C1 ou C2)
   s'il l'est, par celui du groupe entier pour un membre d'un paiement groupé —, puis la facture : le message le dit
   (AC-15). Le même refus vaut pour un membre d'un groupe (même fonction) : un membre différé payé ne se détache
   jamais — d'où l'absence de lignes de transfert « détachées » dans une écriture groupée (AC-6 reste juste). La
   garde de repassage en brouillon (`SupplierUnvalidationBlocker::Paid`, `PaidReconciled`, `DetachedPayment`,
   `supplier_invoices.rs:1670-1690`, `errors.rs:851-877`) est inchangée : une facture payée ne repasse déjà pas en
   brouillon.
10. **AC-10 — Refus existants désormais atteignables** pour une facture différée, sans code neuf :
    `VAT_DEFERRED_BALANCE_INCONSISTENT` (87-2a), `VAT_PERIOD_FILED`, compte d'impôt préalable non configuré ou retypé,
    `ACCOUNT_FROZEN`, angles morts A-1 et A-2 de 87-2a (fin d'assujettissement, TDFN sans transition). ⚠️ En
    convenu, un paiement n'a pas de ligne codée et passe dans une période déposée ; en reçu, il est refusé : la
    période doit être rouverte, ou le paiement daté dans une période ouverte. **Leur traduction, site par site**
    (inventaire clos des traducteurs d'un refus du paiement fournisseur ; sans elle, un refus sort sous un faux
    nom) :

    | Site | Traduction |
    |---|---|
    | fiche (`POST …/pay`) et `confirm_batch` (`routes/supplier_invoices.rs`, `routes/payment_batches.rs`) | erreur HTTP du refus (`409 VAT_DEFERRED_BALANCE_INCONSISTENT`, `409 VAT_PERIOD_FILED`, `400 CONFIGURATION_REQUIRED`, `400 DESIGNATED_ACCOUNT_WRONG_TYPE`, `409 ACCOUNT_FROZEN`) ; le lot entier est refusé |
    | rapprochement P1 : `supplier_payment_error_to_failed_proposal` (`routes/reconciliation.rs:3800`) | ⚠️ `DbError::ConfigurationRequired(_)` y est traduit **sans distinction** en `BANK_ACCOUNT_NOT_CONFIGURED` (`:3892`) : un compte d'impôt préalable non désigné sortirait « compte bancaire non configuré ». Le bras distingue le champ : `default_vat_recoverable_account_id` et `default_vat_payable_account_id` (acquisition) → `CONFIGURATION_REQUIRED` par la **fonction partagée de 87-2a** `vat_transfer_account_failed_proposal` (`details { role: "VatRecoverable" | "VatPayable", context: "vat_transfer" }`, sans seconde fonction) ; les autres champs gardent leur code. `VatDeferredBalanceInconsistent` → `VAT_DEFERRED_BALANCE_INCONSISTENT` (`details` de l'AC-12 de 87-2a, `supplierInvoiceId`), `DesignatedAccountsWrongType` → `DESIGNATED_ACCOUNT_WRONG_TYPE` par la même fonction partagée (`details { rejected: [{ accountId, accountNumber, setting, expectedType, actualType }] }`, AC-12 de 87-2a) : sans bras, ils tombent dans `DATABASE_ERROR` (`:3915`) |
    | paiement groupé P2 (`GroupRefusal`, `routes/reconciliation_group.rs`) | `GroupRefusal::VatDeferredBalanceInconsistent` (87-2a), et les deux variantes **créées par 87-2a et partagées** : `GroupRefusal::VatAccountNotConfigured { role }` (compte de TVA désigné absent, archivé ou non imputable) et `GroupRefusal::VatAccountWrongType { … }` (retypé), pour les deux rôles ; le motif `wrong_side` de 87-2a (C-2a-12) est réservé aux factures client, jamais levé ici (un reste `Vente` d'une acquisition est légitime) ; un refus de l'accesseur n'est jamais une `DbError` qui annule la requête (§ Pattern batch). Le refus de la garde du compte soldé (AC-7 : compte d'impôt préalable ou compte de TVA due égal au compte créanciers) est `GroupRefusal::ClaimAccount { claim: payable, role: vat_recoverable | vat_payable, piece: Some(la facture du membre), … }`, construit par la fonction existante `claim_refusal_on` (`grouped_settlements.rs:1117`) : `pay_supplier_inner` intercepte la `DbError::SettlementCounterpartyIsClaimAccount` que lève l'orchestration (un refus métier, la transaction reste utilisable, comme l'interception de `payment_batches.rs:~815`) et la convertit avec son `account_id`, son `claim` et son `role`, sans la laisser remonter ; le groupe entier est refusé (C-2b-11) |

    Le message de la fiche fournisseur et du lot reprend celui du serveur (`err.message`), qui vient d'une clé de
    `messages.ftl` : AC-15.
11. **AC-11 — Audit.** `supplier_invoice.paid` (`supplier_invoices.rs:~2790`, camelCase) porte, **seulement quand
    un transfert est écrit**, `vatTransfer` : `[{ vatCodeId, kind: "transfer" | "reclass", deferredAccountId?,
    vatAccountId?, accountId?, tax?, base }]`. En paiement groupé, **chaque** `supplier_invoice.paid` de membre porte
    **le sien** (le transfert est celui de la facture, non du groupe) ; l'entrée `reconciliation.accepted` du groupe
    (`grouped_settlements.rs:2841`, clés en snake_case : `proposal_type`, `paid_amount`…) porte, dans la même forme
    et seulement s'il y en a, la clé `vat_transfer` (snake_case, comme 87-2a) : le **total** des transferts du groupe,
    par code. Pièce en convenu : audit identique. Le refus AC-9 n'écrit rien.

### C. Inventaire clos des chemins de paiement fournisseur (AC-12)

12. **AC-12 — Inventaire**, chacun résolu ou angle mort écrit :

    | Site | Voie | Traitement |
    |---|---|---|
    | P1 `pay_in_tx_as` — fiche | paiement marqué (virement, compte interne) | **résolu** — AC-8 |
    | P1 — `confirm_batch` | lot pain.001 confirmé | **résolu** — AC-8 (lot atomique) |
    | P1 — `accept_one_supplier_invoice` | rapprochement d'une transaction et d'une facture | **résolu** — AC-8, `FailedProposal` |
    | P2 `pay_supplier_inner` | paiement groupé | **résolu** — AC-6, AC-8 |
    | C1 `cancel_settlement_in_tx` | annulation du paiement ; dé-rapprochement d'une facture seule | **résolu** — contre-passation recopiant les lignes |
    | C2 `supplier_cancel_in_tx` | dé-rapprochement d'un groupe | **résolu** — idem |
    | C3 `cancel_in_tx` | annulation de la facture, payée | **résolu par un refus** — AC-9 ; ouverte : rien à faire |
    | U `unvalidate_in_tx_with_policy` | repasser en brouillon | payée → refusée (inchangé) ; ouverte → l'achat se supprime, aucun transfert ; annulée → aucun paiement différé détaché (AC-9) |
    | B `payment_batches` (création, annulation, libération, téléchargement) | lot non confirmé | aucune écriture : rien à faire |
    | L `reconciliation_link::link_in_tx` | « retour » du lot : la transaction rattachée au paiement passé | aucune écriture neuve : le transfert est dans le paiement, à sa date |
    | I `imported_supplier_invoices` | complétion d'une pièce importée | validation seulement (87-1a), aucun paiement |
    | M saisie manuelle, `post_manual`, ventilation, règle | écriture qui débite les créanciers sans paiement de facture | **angle mort A-3** (comme en client) : la facture reste ouverte, aucun transfert |
    | E recodage des attributs | lignes différées modifiées | **angle mort A-4** : reste relu au grand livre ; incohérence → refus |

13. **AC-13 — Garde lexicale.** `supplier_settlement_writers_sync_or_dissolve` (`letterings_lexical.rs:620`) gagne un
    volet : les deux écrivains « paiement » (`pay_in_tx_as`, `pay_supplier_inner`) appellent `vat_transfert::`
    **avant** leur `journal_entries::create_in_tx(` / `create_group_entry(` ; `cancel_in_tx` appelle
    `supplier_invoice_cancel_blocker` (déjà le cas) ; un écrivain neuf rougit en se nommant.

### D. Contrat, documentation, écrans

14. **AC-14 — `docs/api-external.md`** : section de 87-2a complétée pour les factures fournisseur — ⚠️ changement de
    contrat **pour une facture écrite en rôles différés seulement** : le paiement (fiche, lot, rapprochement, groupe)
    porte des lignes de transfert codées ; refus neuf `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` à l'annulation
    d'une facture payée (`POST /supplier-invoices/{id}/cancel`) et dans la vue de ses motifs ; refus possibles sur le
    paiement et son annulation (`VAT_PERIOD_FILED`, compte d'impôt préalable non configuré,
    `VAT_DEFERRED_BALANCE_INCONSISTENT`) ; confirmation d'un lot refusée en entier si une facture l'est ; valeur neuve
    `vat_recoverable` de `details.role` du refus `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`claim: payable`), et
    combinaison neuve `role: vat_payable, claim: payable` (compte de TVA due d'une acquisition, C-2b-11) ; audit
    `vatTransfer`. Rien ne change en convenu.
15. **AC-15 — i18n, quatre locales** (`messages.ftl`, le repli de `errors.rs` **mot pour mot** le FTL fr-CH, et le
    message de la fiche fournisseur, `frontend/src/lib/features/supplier-invoices/invoice-cancel.ts`, type des codes
    `:23-38`, `switch` `:~45-100`) : `supplier-invoices-cancel-blocked-paid-with-vat-transfer` (nom de la famille
    `supplier-invoices-cancel-blocked-*`) : « Le paiement de cette facture a déduit l'impôt préalable : annulez
    d'abord ce paiement — ou, s'il est rapproché d'une transaction bancaire, ce rapprochement, et celui du paiement
    groupé en entier pour un paiement groupé — puis la facture. » ; le code `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`
    ajouté au type `SupplierInvoiceCancelCode` et à son test (le `never` du `switch` rougit sinon) ; **deux messages
    du refus `VAT_DEFERRED_BALANCE_INCONSISTENT` côté fournisseur** (la fiche et le lot : `supplier-invoices-pay-vat-
    deferred-inconsistent`, « Le différé de TVA de cette facture fournisseur ne se solde pas (code { $code }) : … »,
    le rapprochement et le groupe réemployant `reconciliation-failed-vat-deferred-inconsistent` de 87-2a) et, pour
    `CONFIGURATION_REQUIRED` du compte d'impôt préalable, le message existant `error-configuration-required` ;
    pour le `failed[]` du rapprochement et les refus du groupe, le libellé de 87-2a
    `reconciliation-failed-vat-transfer-account-recoverable` (compte d'impôt préalable non désigné, branche
    `details.context === 'vat_transfer'` de `failed-proposal-label.ts`) et son pendant `-payable` pour la TVA due d'une
    acquisition — clés créées par 87-2a, réemployées ici ;
    `sitesTotal` recompté.
16. **AC-16 — Manuel FR** (`.tex`) : `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`
    (paiement d'une facture en contre-prestations reçues : l'impôt préalable déduit au paiement, part non déductible,
    lot de paiement, annulation dans l'ordre : paiement puis facture ; refus) ; `rapports-comptables.tex` (400/405 en
    reçu : par les lignes de transfert ; le formulaire d'une année en reçu n'est servi qu'à partir de 87-3a, C-0-10 :
    la phrase s'écrit avec cette réserve ou à la livraison de 87-3a).
17. **AC-17 — Captures** (thème clair) : fiche d'une facture fournisseur payée en reçu — bouton d'annulation de la
    facture masqué et motif affiché ; détail de l'écriture de paiement avec ses lignes de transfert.
18. **AC-18 — RBAC et multi-société** : aucune route neuve ; lectures bornées par `company_id` ; test d'une écriture
    d'une autre société non comptée.

## Tests prescrits (tests d'abord)

Intégration (`crates/kesh-db/tests/vat_transfert_fournisseur.rs`, pièces montées par la validation de 87-1a) :
- P1 par la fiche : facture à deux codes (8,1 % et 2,6 %), dont un à `deductible_pct` 50 % : lignes exactes ; seul le
  déductible transféré ; différé de la pièce (solde des lignes différées, paiement compris, AC-2) nul ;
  `restes_de_la_piece_in_tx` de la facture payée inchangé (il exclut le paiement, C-2b-9) ;
- P1 par `confirm_batch` : lot de deux factures (une en reçu, une en convenu) ; une incohérence sur la seconde
  facture différée → lot entier refusé, rien d'écrit ;
- P1 par le rapprochement ; P2 groupe de trois (dont une en convenu), arrondi et écart ; AC-6 ;
- TVA d'importation (ligne de TVA seule, base déclarée) : base transférée = base déclarée ;
- facture dont **tous les codes sont sans impôt** (exonérée) : payée, le reclassement `base_deferred` → `base` est
  écrit, pas de ligne `tax` ; son annulation est refusée (`SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`) ;
- **groupe mixte** (un membre en reçu, un en convenu) : l'annulation du membre en convenu reste admise (paiement
  détaché, comme avant), celle du membre en reçu refusée ; le dé-rapprochement du groupe rétablit les deux ;
- accesseur : compte d'impôt préalable absent / archivé → `CONFIGURATION_REQUIRED` (fiche), **`CONFIGURATION_REQUIRED`
  et non `BANK_ACCOUNT_NOT_CONFIGURED`** (rapprochement), `GroupRefusal` (groupe), lot refusé ; retypé →
  `DESIGNATED_ACCOUNT_WRONG_TYPE` ; égal au compte créanciers : passif → `DESIGNATED_ACCOUNT_WRONG_TYPE`, retypé en
  actif après la validation → refus `claim: payable, role: vat_recoverable` (AC-7), `failed[]` au rapprochement, `GroupRefusal::ClaimAccount` au groupe (`piece` = la facture du membre, groupe entier refusé, rien d'écrit), lot refusé ;
- acquisition différée (si 87-1a les diffère ; sinon test marqué « sans objet » au Change Log) : deux transferts
  (un par côté, C-2b-7), **même base `B` sur chacun**, jamais `negative_remaining` ni `several_deferred_accounts` ;
  compte de TVA due non désigné → `CONFIGURATION_REQUIRED` (fiche), `failed[]` (rapprochement), `GroupRefusal`
  (groupe), lot refusé ; ordre de lecture (C-2b-10) observé : les deux comptes non désignés → le refus nomme le compte
  d'impôt préalable (`default_vat_recoverable_account_id`, `details.role: "VatRecoverable"`) ; compte de TVA due égal
  au compte créanciers → `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`claim: payable`, `role: vat_payable`, texte
  `error-settlement-vat-payable-account-is-payable`) sur la fiche, `failed[]` au rapprochement, `GroupRefusal::ClaimAccount` au groupe (`piece` = la facture du membre), lot refusé (C-2b-11) ;
  38x et 400 dans la période du paiement (formulaire par la fonction pure) ;
- C1 et C2 : différé de la pièce rétabli (AC-8) ; C3 payée → `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`, rien d'écrit ; C1 puis C3 →
  admis, compte différé et impôt préalable à zéro ; C3 ouverte → contre-passation de l'achat seule ;
- pièce en convenu : P1, P2, C3 payée identiques à avant (non-régression, détachement compris) ;
- facture transitionnée reçu → convenu puis payée (restes de somme nulle) : le motif AC-9 n'est **pas** rendu
  (c'est celui de 87-3a qui garde l'annulation) — mutation M9 ; **aucun transfert écrit**, audit sans `vatTransfer`, et
  paiement admis **sans compte d'impôt préalable désigné** (AC-4) ;
- facture dont tous les codes sont sans impôt, compte d'impôt préalable non désigné : paiement admis (reclassement
  seul, aucun compte lu, AC-7) ;
- formulaire de la période du paiement, **par la fonction pure `calculer_formulaire`** alimentée des lignes lues au
  grand livre (la route refuse encore une année en reçu, `ConsiderationNotServed`, jusqu'à 87-3a, C-0-10) : 400/405
  = impôt transféré ; rien dans la période de l'achat ;
- gel : paiement daté d'une période déposée → `409 VAT_PERIOD_FILED` (fiche), `failed[]` (rapprochement), lot refusé ;
- multi-société.

API : le motif AC-9 dans la vue des motifs d'annulation de la fiche (`GET`, champ des motifs existant) **et** refus
HTTP du `POST …/cancel` ; `failed[]` en `200` au rapprochement (les trois refus de l'AC-10) ; `409` du lot nommant la
facture (`details.supplierInvoiceId`).

Frontend (Vitest) : `supplierInvoiceCancelMessage('SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER', …)`.

**Mutations prescrites** :
- M1 : transférer le TTC de TVA de la facture (avec la part non déductible) au lieu du reste différé → test
  `deductible_pct` rouge ;
- M2 : retirer le refus AC-9 → test C3 payée rouge (compte différé négatif constaté) ;
- M3 : retirer le filtre `vat_role IS NULL` de `supplier_difference_account_of` → test du groupe rouge (`Invariant`) ;
- M4 : lire le côté au genre du code au lieu du rôle du compte différé → test d'acquisition (ou, à défaut, test
  unitaire des côtés) rouge ;
- M5 : ne brancher le transfert que dans `pay` (fiche) → tests lot et rapprochement rouges (la garde lexicale aussi) ;
- M6 : critère du refus AC-9 lu sur « une ligne `tax_deferred` dans l'écriture de paiement » → tests de la facture
  exonérée et du groupe mixte rouges ;
- M7 : motif absent de la liste fermée de `cancel_in_tx` → test « `POST …/cancel` refusé » rouge (la lecture seule
  restant verte) ;
- M8 : bras `ConfigurationRequired(_)` du rapprochement laissé tel quel → test du compte non désigné rouge
  (`BANK_ACCOUNT_NOT_CONFIGURED` rendu) ;
- M9 : critère AC-9 lu « restes non vides » au lieu de « au moins un reste non nul » → test de la facture
  transitionnée reçu → convenu rouge (motif AC-9 rendu à tort) ;
- M10 : garde du compte soldé omise pour le compte de TVA due d'une acquisition → test « compte de TVA due égal au
  compte créanciers » rouge (paiement admis, `D X / C X`) (C-2b-11).

## Tâches

- [ ] T0 — Étape 0 : recontrôler 87-2a livré (noms), 87-1a (écriture d'achat différée, acquisitions, TVA seule),
  85-7a (part non déductible, accesseur éventuel du compte d'impôt préalable) ; lecteurs des lignes de paiement
  (AC-6) ; lignes citées au Change Log.
- [ ] T1 — Tests d'abord.
- [ ] T2 — `PieceRef::SupplierInvoice` dans `restes_de_la_piece_in_tx` (le bras `Invariant` de 87-2a remplacé), côté par rôle du compte différé.
- [ ] T3 — Accesseur de 87-2a (`vat_account_for_transfer`, rôle `VatRecoverable`) ; garde du compte soldé par rôle
  (`GapAccountRole::VatRecoverable`, `GapAccountRole::AcquisitionVatPayable`, `claim()`,
  `SettlementAccountRole::VatRecoverable` = `vat_recoverable`, texte `(VatPayable, Payable)`, sites de l'AC-7) ; branchement P1, P2 ; bras `(SupplierInvoice, _)` `Invariant` de l'orchestration de 87-2a remplacés par les deux sujets (AC-8) ; filtre AC-6 ; traducteurs de l'AC-10 (dont la conversion de la `DbError` de la garde en `GroupRefusal::ClaimAccount`).
- [ ] T4 — Refus AC-9 (motif, code, critère par facture — au moins un reste non nul —, liste fermée de `cancel_in_tx`, trois `match` de `errors.rs`,
  vue des motifs).
- [ ] T5 — Garde lexicale (AC-13).
- [ ] T6 — i18n, frontend (message), manuel FR, `docs/api-external.md`, captures.
- [ ] T7 — Mutations ; gate complet (dépôts `kesh-db`).

## Dev Notes

- **Modules touchés** : `kesh-db` (`supplier_invoices.rs`, `grouped_settlements.rs`, `repositories/vat_transfert.rs`,
  `company_invoice_settings.rs`, `invoice_settlements.rs` pour `GapAccountRole`, `ClaimSubject`, `errors.rs`, tests) ;
  `kesh-api` (`routes/reconciliation.rs` : `supplier_payment_error_to_failed_proposal`,
  `claim_account_failed_proposal` ; `routes/reconciliation_group.rs` ; `errors.rs`) ; `kesh-i18n` ; frontend
  (`features/supplier-invoices/invoice-cancel.ts`, fiche) ; `docs/`. `kesh-core` n'est pas touché (le calcul est
  celui de 87-2a). **Cinq modules** : dans la borne, sans dérogation.
- **Verrous** : la facture est `FOR UPDATE` en tête de P1 ; P2 tient chaque membre ; l'accesseur du compte d'impôt
  préalable prend le compte en **verrou partagé** après la contrepartie et avant l'exercice (AC-7 ; même place que la
  TVA due dans le solde client) ; les routes sont rejouées sur interblocage (`retry_on_deadlock`, `routes/supplier_invoices.rs:998`).
- **Lot atomique** : `confirm_batch` appelle `pay_in_tx` N fois dans une transaction ; le transfert ne change pas
  cette règle.
- **Ce qui ne change pas** : le lettrage `document` (créanciers seulement), `paid_at`, `version`, le détachement d'un
  paiement d'une facture en convenu.

## Dépendances (recontrôlées à l'étape 0)

- **87-2a** : `calculer_transfert`, `Cote`, `Issue`, `lignes_de_transfert`, `restes_de_la_piece_in_tx(PieceRef) -> RestesDifferes` (AC-6 de 87-2a : vide ≠ reste nul, lu ici par l'AC-9),
  `sources_de_transition`, `DbError::VatDeferredBalanceInconsistent` et sa forme, `GroupRefusal` neuf, traitement
  « groupe de transfert » des avertissements de taux (valable pour les achats).
- **87-1a** : la validation d'une facture fournisseur d'une année en reçu écrit, par code, la charge en
  `base_deferred` et la part **déductible** en `tax_deferred` sur le compte `VatRecoverableDeferred` (C-0-3), la part
  non déductible en ligne ordinaire ; la ligne de TVA seule en `tax_deferred` avec base déclarée ; les acquisitions —
  différées (deux `tax_deferred`) ou non : 87-1a tranche, cette story suit ; rang 6 élargi.
- **87-3a** : remplit `sources_de_transition` pour les factures fournisseur ; une facture transitionnée convenu → reçu
  se paie avec transfert, reçu → convenu sans (reste nul) — sans code de plus ici.
- **87-2a** (orchestration) : `transfert_du_reglement_in_tx` rend les lignes des **deux côtés** d'une acquisition et
  mémorise **un compte par rôle** (`comptes_tva: &mut ComptesTva`, AC-11 de 87-2a, repris depuis la P4 de cette
  fiche) ; sa garde du compte soldé prend le sujet **par (pièce, rôle)** : `GapAccountRole::VatPayable` pour une
  facture client, `GapAccountRole::VatRecoverable` et `GapAccountRole::AcquisitionVatPayable` pour une facture
  fournisseur (C-2b-11) — à reprendre dans 87-2a.
- **87-2a** (en plus de ce qui précède) : l'accesseur `vat_account_for_transfer(conn, company_id, DesignatedRole)` ;
  `DbError::VatDeferredBalanceInconsistent` qui **porte la pièce** (`PieceRef`, d'où `invoiceId` ou
  `supplierInvoiceId` dans `details`) ; un `restes_de_la_piece_in_tx` qui lit par **(code, côté)** (acquisition, C-2b-7) ;
  les variantes de `GroupRefusal` pour le compte de TVA absent ou retypé, et le bras `CONFIGURATION_REQUIRED` du
  rapprochement fournisseur (AC-10) — à reprendre dans 87-2a si elles n'y sont pas.
- **Epic 85, 85-7a** (le « 85-5 » du fichier d'epic) : part non déductible en ligne ordinaire, acquisitions, ligne de
  TVA seule, compte d'impôt préalable désigné (`default_vat_recoverable_account_id`, `supplier_invoices.rs:2273`),
  créanciers en **première** ligne au crédit (85-7a AC-16, dont dépend `purchase_payable_line`).
- **Epic 83** : 400/405 comptent une ligne `tax` d'un code d'achat à base déclarée ; 38x l'impôt sur les acquisitions.
- **Epic 84** : `VAT_PERIOD_FILED`. **Epic 88** : `ACCOUNT_FROZEN`. **Epic TVA-4b** : aucune dépendance.

## Choix autonomes et questions produit

- **C-2b-1** — Aucun calcul propre au fournisseur : réemploi intégral de 87-2a (C-0-5) ; « toujours le dernier »
  (paiement en une fois) rend le reste exact par la même fonction.
- **C-2b-2** — Côté de chaque reste lu au **rôle du compte différé**, non au genre du code : couvre l'acquisition
  différée (deux côtés) sans code du jeu suisse en dur.
- **C-2b-3** — Accesseur du compte d'impôt préalable : celui de 87-2a, paramétré par le rôle (DRY, verrou partagé) ;
  aucune seconde fonction.
- **C-2b-4** — Filtre `vat_role IS NULL` des lecteurs positionnels des écritures groupées (client et fournisseur).
- **C-2b-5** — Refus de l'annulation d'une facture payée dont le paiement porte un transfert (AC-9) plutôt qu'une
  écriture de correction automatique : la correction aurait demandé une date (achat, paiement ou jour) que la loi
  ne tranche pas pour Kesh ; l'ordre « paiement, puis facture » donne un grand livre exact par les gestes existants.
- **C-2b-6** — Refus AC-9 jugé **par facture** sur le reste différé de la pièce, non sur les lignes de l'écriture de
  paiement : l'écriture d'un paiement groupé est partagée, et un code sans impôt n'écrit aucune ligne `tax_deferred`.
- **C-2b-7** — Un code d'acquisition a deux comptes différés (un par côté) : le reste se lit par (code, côté) et les
  deux côtés déclarent la même base `B`, celle de l'unique ligne `base_deferred` de la charge.
- **C-2b-8** — La garde du compte soldé gagne un côté par rôle (`ClaimSubject::claim()`), pour qu'un compte d'impôt
  préalable égal aux créanciers soit refusé comme une créance égale au compte de TVA due l'est côté client.
- **C-2b-9** — `restes_de_la_piece_in_tx(SupplierInvoice)` ne compte **jamais** le paiement, à l'inverse de la
  facture client (87-2a, règlements en cours) : l'écriture d'un paiement groupé fournisseur est partagée et ses
  lignes de transfert ne portent pas la facture ; une facture payée rend donc le différé d'avant le paiement (ce
  qu'il a transféré), ce que lit l'AC-9. Le différé après paiement se constate au solde des lignes (AC-2).
- **C-2b-10** — Une acquisition différée écrit deux transferts, donc lit **deux** comptes de TVA : l'accesseur de
  87-2a (`vat_account_for_transfer`) est appelé avec `VatRecoverable` puis `VatPayable`, chacun seulement si une part
  imposée de son côté existe (une facture sans impôt ne lit rien). *(Phrase de la P4 sur l'absence de garde du compte
  de TVA due : remplacée par C-2b-11, validation P5.)*
- **C-2b-11** — Le compte de TVA due d'une acquisition a **sa** garde du compte soldé : égal au compte créanciers, il
  écrirait `D créanciers` (paiement) et `C créanciers` (part `Vente`) dans la même écriture. Le côté soldé étant la
  dette fournisseur, le sujet est une variante neuve `GapAccountRole::AcquisitionVatPayable` (`claim()` → `Payable`,
  `role()` → `VatPayable`), plutôt qu'un côté porté par `ClaimSubject` : `claim()` reste « par rôle » (C-2b-8) et
  `GapAccountRole::VatPayable` du côté client ne change pas.
- **Q-2b-1** — **Annuler une facture fournisseur déjà payée, en reçu** : tranché par le refus AC-9 (annuler d'abord
  le paiement). Si le mainteneur préfère que Kesh propose la correction de l'impôt préalable (art. 41 LTVA — *article non relu
  dans `droit-tva.md`, à confirmer* —, datée de l'annulation), elle viendra dans une story suivante.
- **Q-2b-2** — **Date du transfert d'un lot pain.001** : la date de paiement fournie à la **confirmation** du lot
  (`confirm_batch(payment_date)`, date de l'écriture de paiement), non la date de débit du relevé, que Kesh ne
  connaît qu'au rattachement. Tranché ainsi ;
  un écart d'un jour à cheval sur deux périodes se corrige en annulant et repassant le paiement à la bonne date.

## Notes de version

- ⚠️ **Contre-prestations reçues** : le paiement d'une facture fournisseur écrite en rôles différés (fiche, lot de
  paiement, rapprochement, paiement groupé) transfère dans son écriture l'impôt préalable déductible de chaque code du
  compte différé vers le compte d'impôt préalable ; l'annulation du paiement le défait. L'annulation d'une facture
  payée en reçu se fait après celle de son paiement (refus `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`). Rien ne
  change en convenu.

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif ; même agent que 87-2a, fiches tenues cohérentes).
  Statut `drafted`.
- 2026-12-10 — Cohérence avec 87-3a (même agent) : facture ouverte transitionnée, refus de 87-3a cité.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B). **0 CRITICAL, 0 HIGH, 6 MEDIUM, 5 LOW** avant
  remédiation (rapport `87-2b-validate-p1`, hors dépôt) ; aucun MEDIUM ne vient d'une remédiation (première passe :
  tous viennent de la fiche d'origine). Code relu au worktree `f6412a5d0` (`grep -nF` ligne citée). MEDIUM remédiés :
  (1) **AC-7, C-2b-3, T3, Dev Notes** — l'accesseur du compte d'impôt préalable était écrit comme une généralisation
  de `vat_payable_account_for_write` (supprimé par 85-1) sous un nom propre, en `FOR UPDATE` : 87-2a (AC-10) fournit
  `vat_account_for_transfer(…, DesignatedRole)` en verrou partagé, que cette story emploie (un verrou exclusif
  sérialiserait le paiement avec toute validation) ; (2) **AC-7** — la garde « égal aux créanciers » était
  inexprimable : `ClaimSubject::claim()` rend toujours `Receivable` pour un compte désigné (« dette fournisseur +
  compte désigné irreprésentable », 15-6b F5) ; la story lève la limite (côté par rôle, `SettlementAccountRole`, textes)
  — C-2b-8 ; (3) **AC-10** — traducteurs des refus : `supplier_payment_error_to_failed_proposal` rend
  `ConfigurationRequired(_)` en `BANK_ACCOUNT_NOT_CONFIGURED` et le reste en `DATABASE_ERROR`, le groupe n'avait pas de
  `GroupRefusal` pour l'accesseur ; table site par site, `supplierInvoiceId`, messages (AC-15), tests, mutation M8 ;
  (4) **AC-9** — critère « une ligne `tax_deferred` dans l'écriture de paiement » faux dans deux cas : facture à codes
  tous sans impôt (reclassement seul) et membre en convenu d'un groupe mixte (écriture partagée) ; critère par facture
  sur le reste différé de la pièce (C-2b-6), tests et mutation M6 ; (5) **AC-9, T4** — le motif doit entrer dans la
  liste fermée de `cancel_in_tx` (`:~3190-3197`), sinon la fiche masque le bouton et `POST …/cancel` annule ; trois
  `match` de `errors.rs` ; clé renommée dans la famille `supplier-invoices-cancel-blocked-*` ; message du paiement
  rapproché ou groupé ; mutation M7 ; (6) **AC-2** — l'acquisition : un code à deux comptes différés refuse chez 87-2a
  (`several_deferred_accounts`) et sa base, lue au sens du seul côté `Vente`, serait négative ; lecture par (code,
  côté), base `B` commune aux deux côtés (C-2b-7). LOW remédiés : audit du groupe (`vat_transfer` snake_case dans
  `reconciliation.accepted`, `vatTransfer` par membre dans `supplier_invoice.paid`) ; formulaire testé par la
  fonction pure (C-0-10) et réserve au manuel ; Q-2b-2 (date fournie à la confirmation du lot) ; citations de
  `grouped_settlements.rs` ; art. 41 LTVA marqué à confirmer. Statut laissé à `drafted` (MEDIUM présents).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A), lentille unique : la remédiation de la P1
  (`c76e0d434`). **0 CRITICAL, 0 HIGH, 4 MEDIUM, 4 LOW** avant remédiation (rapport `87-2b-validate-p2`, hors dépôt) ;
  trois MEDIUM viennent de la remédiation de la P1 (recyclage : 1, 3, 4), un de la fiche d'origine rendu porteur par
  C-2b-6 (2). Code relu (`grep -nF`, lignes citées au rapport). Reprises croisées : l'entrée « 87-2b AC-7 »
  (`vat_account_for_transfer`, verrou partagé) vérifiée appliquée ; décisions du 2026-12-10 : taux déjà en « 8,1 % »,
  aucun formulaire ni dialogue neuf (règle d'interface sans objet). MEDIUM remédiés : (1) **AC-9** — « restes non
  vides » refusait à tort la facture transitionnée reçu → convenu (lignes différées de somme nulle, 87-3a AC-12) :
  critère « au moins un reste non nul », test et mutation M9 ; (2) **AC-2, AC-8, tests** — la fonction exclut le
  paiement (écart à la règle client de 87-2a, non écrit) : les tests « différé de la pièce nul » et « reste rétabli »
  étaient vides par construction ; écart écrit et motivé (C-2b-9), mesure des tests définie (solde des lignes
  différées, paiement compris) ; (3) **AC-7, AC-14, tests** — `role: vatRecoverable` contredisait la convention
  snake_case de `details.role` (`vat_payable`) : `vat_recoverable`, ajouté au contrat ; (4) **AC-7, tests** — la
  garde « impôt préalable = créanciers » était inatteignable telle que testée : l'accesseur juge le type d'abord et
  attend un actif ; deux tests (passif → type, retypé en actif → garde). LOW remédiés : liste des sites qui branchent
  sur le rôle corrigée (`claim_account_failed_proposal` et `validate_invoice_for_batch` n'en sont pas ;
  `GapAccountRole::VatRecoverable` nommé, docs réécrites) ; renvoi « AC-4 de 87-2a » corrigé (AC-6, seule
  incohérence de la lecture) ; signature de la lecture (`&mut MySqlConnection`, vue des motifs hors transaction) ;
  T3, T4 alignés. Statut laissé à `drafted` (MEDIUM présents). Prompt versionné : `87-2b-validation-prompt-p2.md`.
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), lentille unique : la remédiation de la P2
  (`b9e0a9b4c`). **0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW** avant remédiation (rapport `87-2b-validate-p3`, hors dépôt).
  Les deux MEDIUM viennent de la remédiation de la P2 (recyclage) : (1) AC-4 gardait « restes vides », copie du
  symptôme corrigé en AC-9 par M9, que la P2 n'a pas grepé ; (2) AC-2, mesure du groupe : « comparé à la somme des
  restes de ses membres » n'est vrai qu'après contre-passation C2 — après paiement, le total des membres vaut zéro.
  MEDIUM remédiés : AC-4 réécrite (restes nuls ; aucune lecture du compte d'impôt préalable, AC-7 ; lecture des restes
  pour tout paiement, AC-8) ; AC-2, mesure fixée par instant, paiement seul et groupe. LOW remédié : liste des sites
  de AC-7 complétée (enum et `as_str` à `:3332`, deux sites construits sans être lus, `claim_account_refusal_details`
  qui écrit `role.as_str()`). Vérifié au code : la garde existante de la contrepartie (`pay_in_tx_as`, appel
  `refuse_if_claim_account` avec `ClaimSide::Payable`) est atteignable au paiement, donc le test (b) de AC-7 l'est
  aussi ; le paiement ne revalide pas le type du compte créanciers. Grep des valeurs (« vides », « non vide »,
  « comparé à la somme ») : aucun résidu hors historique. Reprise croisée en attente, côté 87-2a : la signature
  `restes_de_la_piece_in_tx` y reste `(tx, company_id, PieceRef)` dans sa version de travail. Statut laissé à
  `drafted` (MEDIUM présents avant remédiation). Prompt versionné : `87-2b-validation-prompt-p3.md`.
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), lentille unique : la remédiation de la P3
  (`4c45149af`). **0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW** avant remédiation (rapport `87-2b-validate-p4`, hors dépôt).
  La remédiation de la P3 est juste au code (sites de l'AC-7 relus : `errors.rs:3310`/`:3332`,
  `invoice_settlements_write.rs:794`, `invoice_write_off.rs:1472`, `invoice_settlements.rs:956`, `:859` ; AC-2 mesure par
  instant cohérente avec AC-8 et les tests) ; l'AC-4 réécrite a toutefois **repris** « part `Achat` » de l'AC-7 d'origine
  (MEDIUM 1, recyclage partiel). MEDIUM remédiés : (1) **AC-4, AC-7, tests** — le compte d'impôt préalable n'est lu que
  si une part **imposée** existe (87-2a : « part imposée ») : une facture sans impôt (reclassement seul) ou en convenu ne
  lit rien et se paie sans compte désigné ; tests ; (2) **AC-7, AC-8, C-2b-10, Dépendances** — l'acquisition différée
  écrit une part `Vente` au compte de TVA due que la fiche ne lisait jamais : second appel de l'accesseur
  (`VatPayable`), mêmes refus, pas de garde du compte soldé (écrit), orchestration de 87-2a à deux comptes (reprise).
  LOW remédiés : reprises croisées « 87-2b (depuis 87-2a P2) » appliquées (`transfert_du_reglement_in_tx` nommée,
  `GroupRefusal::VatAccountNotConfigured` / `VatAccountWrongType` nommées, `wrong_side` réservé au côté client, clé
  `reconciliation-failed-vat-transfer-account-recoverable` ajoutée à l'AC-15) ; `details { setting }` du rapprochement
  aligné sur `vat_transfer_account_failed_proposal` (`role`, `context`). Taux « 8,1 % » conformes, aucun formulaire ni
  dialogue neuf. Statut laissé à `drafted` (MEDIUM présents avant remédiation). Prompt versionné :
  `87-2b-validation-prompt-p4.md`.
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A), lentille unique : la remédiation de la P4
  (`a5f2a5912`). **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW** avant remédiation (rapport `87-2b-validate-p5`, hors dépôt).
  Vérifiés justes au code et contre 87-2a : lecture d'un compte de TVA seulement pour une part imposée (AC-4, AC-7 ;
  `lignes_de_transfert(…, compte_tva_id: Option<i64>, …)`, AC-8 de 87-2a), second appel `VatPayable` de l'accesseur
  (C-2b-10, `ComptesTva` de 87-2a), `details { role, context: "vat_transfer" }` de `vat_transfer_account_failed_proposal`,
  `GroupRefusal::VatAccountNotConfigured` / `VatAccountWrongType`, clés `-recoverable` / `-payable` (87-2a AC-18).
  MEDIUM remédié (recyclage de la P4) : (M-1) **garde du compte soldé du compte de TVA due d'une acquisition** — la P4
  l'écartait au motif qu'aucune ligne `D X / C X` n'en naîtrait ; faux : un compte de TVA due égal au compte créanciers
  passe le contrôle de type (deux passifs) et l'écriture de paiement porterait `D créanciers` (TTC) et `C créanciers`
  (part `Vente`), cas que seule la comparaison d'identifiants ferme (`invoice_settlements.rs:879`). Garde ajoutée,
  sujet `GapAccountRole::AcquisitionVatPayable` (`claim()` → `Payable`, `role()` → `VatPayable`), texte
  `(VatPayable, Payable)` neuf (`errors.rs:9330` scindé), C-2b-11, AC-7, AC-14, T3, test, mutation M10, Dépendances
  (reprise 87-2a : sujet de la garde par pièce et rôle). LOW remédiés : Dépendances « `compte_tva: &mut Option<i64>` »
  périmée (87-2a porte `ComptesTva`) ; citation entre guillemets attribuée à 87-2a qui n'y figure pas (AC-7) ; test
  « lu avant » rendu observable (les deux comptes non désignés → refus nommant l'impôt préalable) ;
  `DESIGNATED_ACCOUNT_WRONG_TYPE` du rapprochement aligné sur la fonction partagée (`details.rejected[]`). Reprises
  croisées visant 87-2b : toutes appliquées (vérifiées). Taux « 8,1 % » conformes ; aucun formulaire ni dialogue
  neuf. Statut laissé à `drafted` (MEDIUM présent avant remédiation). Prompt versionné :
  `87-2b-validation-prompt-p5.md`.
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C), lentille unique : la remédiation de la P5 (`5cfb77681`).
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation (rapport `87-2b-validate-p6`, hors dépôt). Vérifiés justes
  au code (`grep -nF`, lignes lues) : `GapAccountRole::AcquisitionVatPayable` → `claim()` `Payable` et `role()`
  `VatPayable` (`invoice_settlements.rs:859`, `:851`) ; `errors.rs:9330` `(SettlementAccountRole::VatPayable, _)` scindé
  en `(VatPayable, Receivable)` et `(VatPayable, Payable)` ; `invoice_settlements.rs:879` (« `D X / C X` s'équilibre :
  rien, au grand livre, ne la refuse ») ; `VAT_SETTING_ACCOUNT_TYPES.payable = Liability` (`company_invoice_settings.rs:2000`),
  donc un compte créanciers égal au compte de TVA due passe le contrôle de type, comme le dit M-1 ; clé
  `error-settlement-vat-payable-account-is-payable` absente des quatre locales (à créer, AC-15) ; reprises 87-2a
  (`ComptesTva`, AC-8, AC-11, AC-12, AC-18) présentes au fichier de 87-2a. **MEDIUM** (M-1, en partie recyclage de la P5) :
  la garde du compte soldé du compte de TVA due d'une acquisition, comme celle du compte d'impôt préalable (fiche
  d'origine), n'avait aucun refus **de groupe** spécifié ; une `DbError` annulerait la requête, contre le § Pattern batch.
  La variante existe (`GroupRefusal::ClaimAccount`, `grouped_settlements.rs:207`, construite par `claim_refusal_on`,
  `:1117`) ; remédié : AC-10 (ligne du groupe), test de l'accesseur (les deux rôles), test de l'acquisition.
  **LOW** : (L-1, fiche d'origine, reprise de 87-2a P3 non appliquée — la validation P5 l'avait dite appliquée) :
  `restes_de_la_piece_in_tx` nommé sans son type `RestesDifferes` (vide ≠ reste nul) dans Dépendances ; remédié. (L-2,
  recyclage de la P5) : le paragraphe « Atteignabilité » ne traite que `VatRecoverable` ; la garde de l'acquisition n'exige
  aucun retypage (passif contre passif) : ajouté, remédié. (L-3, recyclage de la P5) : `87-6-solde.md` (l. 172, 216)
  liste les valeurs neuves de `details.role` sans la combinaison `vat_payable` / `payable` ; **à reprendre ailleurs**,
  non édité. Signal de splitting : aucun (M-1 est un oubli de spécification, non une dispersion). Statut laissé à `drafted`
  (MEDIUM présent avant remédiation). Prompt versionné : `87-2b-validation-prompt-p6.md`.
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B), lentille unique : la remédiation de la P6 (`c3e8c6b16`).
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** avant remédiation (rapport `87-2b-validate-p7`, hors dépôt). Remédiation de la
  P6 vérifiée juste au code (`grep -nF`, lignes lues) : `GroupRefusal::ClaimAccount` (`grouped_settlements.rs:207`, champs
  `claim`, `role`, `account_id`, `account_number`, `bank_account_id`, `piece`), `claim_refusal_on` (`:1117`),
  `group_refusal_to_failed_proposal` (`reconciliation_group.rs:436`, générique en `role`), `VAT_SETTING_ACCOUNT_TYPES`
  (`company_invoice_settings.rs:1999-2003`, passif pour `payable`, actif pour `recoverable`), `RestesDifferes` (87-2a AC-6) ;
  aucun résidu de la valeur corrigée. **MEDIUM** (M-1, reprise croisée de 87-2a P5, non appliquée alors que la P6 la disait
  vérifiée ; fiche d'origine, non recyclage) : la fiche ne disait nulle part qu'elle remplace les bras
  `(SupplierInvoice, _)` en `DbError::Invariant` de l'orchestration et de `restes_de_la_piece_in_tx` de 87-2a ; remédié
  (AC-8, T2, T3, test sans `Invariant`). **LOW** : (L-1, recyclage de la P6) la ligne « paiement groupé » de l'AC-10 ne
  disait pas comment la `DbError` de la garde devient `GroupRefusal::ClaimAccount` (interception dans `pay_supplier_inner`),
  ni la `piece` ; « le lot entier » y devenait « le groupe entier » ; remédié. (L-2, autre fiche) 87-2a ne nomme pas
  `GroupRefusal::ClaimAccount` pour la garde de la TVA due côté client (S4) : à reprendre ailleurs. Signal de splitting :
  aucun. Statut laissé à `drafted` (MEDIUM présent avant remédiation). Prompt versionné : `87-2b-validation-prompt-p7.md`.
- 2026-12-10 — **Validation P8** (passe ciblée (P8), modèle A), lentille unique : la remédiation de la P7 (`0746ec342`).
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation (rapport `87-2b-validate-p8`, hors dépôt), tous trois nés de la
  remédiation de la P7 (recyclage, sévérité basse). Remédiation de la P7 vérifiée juste au code (`grep -nF`, lignes lues) :
  `pay_supplier_inner` rend `Result<Result<GroupedSettlement, GroupRefusal>, DbError>` (`grouped_settlements.rs:2518-2527`)
  et l'enveloppe revient au point de sauvegarde sur un refus (`:2492-2511`, « le groupe entier est refusé » juste) ;
  `DbError::SettlementCounterpartyIsClaimAccount { account_id, account_number, claim, role, batch }` (`errors.rs:2732`) ;
  `claim_refusal_on(tx, company_id, claim, role, account_id, bank_account_id, piece)` (`grouped_settlements.rs:1117`) relit
  le numéro ; `GroupedDocument::SupplierInvoice` (`:77`) ; patron d'interception « la transaction reste utilisable »
  (`payment_batches.rs:812-821`) ; bras `(SupplierInvoice, _)` et `restes_de_la_piece_in_tx(SupplierInvoice)` en
  `Invariant` dans 87-2a (AC-6, AC-11, l. 144 et 242). **LOW** remédiés : (L-1) « payée par les cinq chemins » : C1, C2,
  C3 ne paient pas (les cinq sont les écrivains du test lexical) ; remplacé par les quatre voies de paiement et la
  lecture du motif AC-9, seuls appelants de 87-2a ; (L-2) correspondance `(pièce, côté)` → sujet écrite :
  `(SupplierInvoice, Achat)` → `VatRecoverable`, `(SupplierInvoice, Vente)` → `AcquisitionVatPayable` ; (L-3) tests du
  groupe : `piece` = la facture du membre, groupe entier refusé. Grep des valeurs (`cinq chemins`, `ClaimAccount`,
  `Invariant`, `(SupplierInvoice`) : aucun résidu. Reprises croisées visant 87-2b : toutes appliquées (vérifiées). Taux
  « 8,1 % » conformes ; aucun formulaire ni dialogue neuf. Signal de splitting : aucun. **Aucun finding au-dessus de LOW :
  statut passé à `ready-for-dev`.** Prompt versionné : `87-2b-validation-prompt-p8.md`.
