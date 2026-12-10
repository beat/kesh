# Story 87-2b : Reçu — transfert au paiement des factures fournisseur

Status: drafted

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
   vidé `settlement_journal_entry_id`, lui et sa contre-passation sortent ensemble des sources). Côté de chaque reste
   **lu au rôle de son compte différé** : `VatRecoverableDeferred` → `Cote::Achat` (débit positif, cible : compte
   d'impôt préalable) ; `VatPayableDeferred` (acquisition différée) → `Cote::Vente` (crédit positif, cible : compte de
   TVA due) ; un appel de `calculer_transfert` par côté. Base déclarée d'une ligne `tax_deferred` (TVA d'importation,
   « ligne de TVA seule » de 85-7a) : comptée **dans le sens du côté** (`+b` du côté du solde différé, `−b` de
   l'autre) — la règle de 87-2a, énoncée pour les deux côtés.
3. **AC-3 — Toujours le dernier.** `regle = du_avant` = le TTC lu par `purchase_payable_line` (P1) ou la contribution
   de la facture au groupe (P2) ; `Issue::Encaissee`. Le transfert est donc le reste exact de chaque code : le
   différé de la facture tombe à zéro au paiement. Aucun escompte ni perte n'existe côté fournisseur (pas de solde) :
   `Issue::Eteinte` n'est jamais employée ici.
4. **AC-4 — Pièce en convenu (C-0-6).** Restes vides → aucune lecture de plus, écriture et audit **identiques** à
   ceux d'avant la story (non-régression P1, P2).

### B. Les lignes, chemin par chemin

5. **AC-5 — Forme** (`lignes_de_transfert` de 87-2a, côté `Achat`) : part imposée : `D compte d'impôt préalable`
   (`tax`, code, groupe `g`, `baseAmount = part.base`) / `C compte différé` (`tax_deferred`, même code, même groupe,
   `baseAmount = part.base`) ; part sans impôt : `D compte de charge` (`base`, code, groupe `g'`) / `C même compte`
   (`base_deferred`, même code, même groupe) ; acquisition différée : en plus, côté `Vente`, `D compte différé TVA
   due` (`tax_deferred`) / `C compte de TVA due` (`tax`), base déclarée = base de l'acquisition. Lignes ajoutées **en
   fin d'écriture** ; groupes numérotés à la suite d'une facture à l'autre dans un groupe (≤ 999).
6. **AC-6 — Lecteur positionnel fournisseur** : `supplier_difference_account_of` lit les lignes **non codées**
   (`AND jel.vat_role IS NULL` à sa requête, `grouped_settlements.rs:1653-1657`) — les lignes de transfert sont les
   seules lignes codées d'une écriture de paiement ; `difference_account_of` (client, `:1582`) reçoit le même filtre
   par symétrie (87-2a le laisse inchangé, sa lecture par position s'arrêtant avant les lignes ajoutées ; le filtre
   le rend robuste). Test : groupe fournisseur en reçu avec arrondi et écart → bon compte d'écart ; sans le filtre,
   `Invariant` (mutation M3). Étape 0 : `grep` des autres lecteurs des lignes d'une écriture de paiement fournisseur
   (`settlement_journal_entry_id` joint à `journal_entry_lines`, lectures par `line_order`) ; chacun filtre par compte
   ou par `vat_role IS NULL`, liste citée au Change Log.
7. **AC-7 — Le compte d'impôt préalable** (cible `Achat`) est relu au paiement par un accesseur
   `company_invoice_settings::vat_recoverable_account_for_write`, **généralisation** de `vat_payable_account_for_write`
   (`company_invoice_settings.rs:899`) par le rôle désigné (`DesignatedRole::VatRecoverable` ; une seule fonction
   paramétrée, DRY), sauf si 85-7a ou 87-1a en livre déjà un (étape 0) : absent ou archivé → `ConfigurationRequired
   ("default_vat_recoverable_account_id")` ; type contraire → `DesignatedAccountsWrongType` ; égal au compte
   créanciers → `refuse_if_claim_account` (`ClaimSubject::Designated`, rôle `VatRecoverable` à ajouter à
   `GapAccountRole`). Lu une fois par écriture, seulement si une part `Achat` existe. Le compte différé n'est jamais
   choisi : il est celui de l'écriture d'achat (AC-2).
8. **AC-8 — Chemins** (calcul dans la transaction, sous le verrou de la facture déjà pris, après les refus existants,
   avant `journal_entries::create_in_tx`) :
   - **P1 `pay_in_tx_as`** : un seul branchement sert la fiche, le lot pain.001 et le rapprochement. Dans
     `confirm_batch`, un refus du transfert d'une facture annule le lot entier, comme tout refus de `pay_in_tx`
     aujourd'hui (le lot est atomique, `payment_batches.rs:~790-830`) ; le refus est contextualisé comme les autres
     (`DbError` porté, facture nommée).
   - **P2 `pay_supplier_inner`** : par membre, reste exact ; lignes après l'écart (AC-6). L'écart du groupe ne
     corrige pas l'impôt préalable, comme en convenu (C-2a-5 de 87-2a).
   - **C1, C2** : aucun code neuf — la contre-passation recopie les lignes de transfert (codes, groupes, bases
     déclarées ; `journal_entries.rs:4637`), datée `OriginDate` (date du paiement) ; `VAT_PERIOD_FILED` si la période
     est déposée. Tests : le reste de la facture revient à sa valeur d'avant le paiement.
   - **C3 `cancel_in_tx` d'une facture payée écrite en rôles différés** : **refusé** (AC-9).
   - **C3 d'une facture ouverte** : la contre-passation de l'achat, datée de l'achat, défait ses lignes différées ;
     aucun transfert n'existe ; rien de neuf.
     Facture ouverte **transitionnée** (87-3a) : refusée par 87-3a (`409 VAT_TRANSITION_POSTED_FOR_PIECE`, AC-11 de
     87-3a), de même que son repassage en brouillon.
9. **AC-9 — Refus neuf : annuler une facture payée dont le paiement porte un transfert.** Aujourd'hui l'annulation
   d'une facture payée contre-passe l'achat **à la date de l'achat** et laisse le paiement détaché à sa date. En reçu,
   le paiement porte le transfert (impôt préalable déduit à la date du paiement) : la contre-passation de l'achat
   rendrait le compte différé négatif et laisserait l'impôt préalable déduit pour une prestation annulée. Kesh refuse
   donc, **refus de certitude** : `SettlementCancelBlocker::SupplierInvoicePaidWithVatTransfer`, code
   `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` (`409`, `DbError::SupplierInvoiceNotCancellable`, `details` des autres
   motifs de ce refus), rendu par `supplier_invoice_cancel_blocker` (`supplier_invoices.rs:3028`, une seule fonction
   pour lire et pour refuser : la fiche masque le bouton) quand la facture est `paid` **et** que son écriture de
   paiement porte au moins une ligne `tax_deferred`. Place : après les rangs « brouillon » et « annulée », avant la
   queue de l'achat. Le chemin : annuler d'abord le paiement (C1, ou le dé-rapprochement), puis la facture. Le même
   refus vaut pour un membre d'un groupe (même fonction) : un membre différé payé ne se détache jamais — d'où
   l'absence de lignes de transfert « détachées » dans une écriture groupée (AC-6 reste juste). La garde de
   repassage en brouillon (`SupplierUnvalidationBlocker::Paid`, `PaidReconciled`, `DetachedPayment`,
   `supplier_invoices.rs:1670-1690`, `errors.rs:851-877`) est inchangée : une facture payée ne repasse déjà pas en
   brouillon.
10. **AC-10 — Refus existants désormais atteignables** pour une facture différée, sans code neuf :
    `VAT_DEFERRED_BALANCE_INCONSISTENT` (87-2a ; en P1 depuis le rapprochement → `FailedProposal`, depuis le lot → le
    lot entier refusé, depuis la fiche → HTTP ; en P2 → `GroupRefusal` de 87-2a), `VAT_PERIOD_FILED`, compte d'impôt
    préalable non configuré, `ACCOUNT_FROZEN`, angles morts A-1 et A-2 de 87-2a (fin d'assujettissement, TDFN sans
    transition). ⚠️ En convenu, un paiement n'a pas de ligne codée et passe dans une période déposée ; en reçu, il est
    refusé : la période doit être rouverte, ou le paiement daté dans une période ouverte.
11. **AC-11 — Audit.** `supplier_invoice.paid` (`supplier_invoices.rs:~2790`) et l'entrée du groupe
    (`reconciliation.accepted`, `grouped_settlements.rs:2841`) portent, **seulement quand un transfert est écrit**,
    `vatTransfer` (camelCase, comme les autres clés de `supplier_invoice.paid`) : `[{ vatCodeId, kind: "transfer" |
    "reclass", deferredAccountId?, vatAccountId?, accountId?, tax?, base }]`. Pièce en convenu : audit identique.
    Le refus AC-9 n'écrit rien.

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
    `VAT_DEFERRED_BALANCE_INCONSISTENT`) ; confirmation d'un lot refusée en entier si une facture l'est ; audit
    `vatTransfer`. Rien ne change en convenu.
15. **AC-15 — i18n, quatre locales** (`messages.ftl` et le message de la fiche fournisseur,
    `frontend/src/lib/features/supplier-invoices/invoice-cancel.ts:38`, `:98`) :
    `supplier-invoices-cancel-paid-with-vat-transfer` (« Le paiement de cette facture a déduit l'impôt préalable :
    annulez d'abord le paiement, puis la facture. ») ; le code ajouté au type des codes de `invoice-cancel.ts` et à son
    test ; `sitesTotal` recompté.
16. **AC-16 — Manuel FR** (`.tex`) : `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`
    (paiement d'une facture en contre-prestations reçues : l'impôt préalable déduit au paiement, part non déductible,
    lot de paiement, annulation dans l'ordre : paiement puis facture ; refus) ; `rapports-comptables.tex` (400/405 en
    reçu : par les lignes de transfert).
17. **AC-17 — Captures** (thème clair) : fiche d'une facture fournisseur payée en reçu — bouton d'annulation de la
    facture masqué et motif affiché ; détail de l'écriture de paiement avec ses lignes de transfert.
18. **AC-18 — RBAC et multi-société** : aucune route neuve ; lectures bornées par `company_id` ; test d'une écriture
    d'une autre société non comptée.

## Tests prescrits (tests d'abord)

Intégration (`crates/kesh-db/tests/vat_transfert_fournisseur.rs`, pièces montées par la validation de 87-1a) :
- P1 par la fiche : facture à deux codes (8,1 % et 2,6 %), dont un à `deductible_pct` 50 % : lignes exactes ; seul le
  déductible transféré ; différé de la pièce nul ;
- P1 par `confirm_batch` : lot de deux factures (une en reçu, une en convenu) ; une incohérence sur la seconde
  facture différée → lot entier refusé, rien d'écrit ;
- P1 par le rapprochement ; P2 groupe de trois (dont une en convenu), arrondi et écart ; AC-6 ;
- TVA d'importation (ligne de TVA seule, base déclarée) : base transférée = base déclarée ;
- acquisition différée (si 87-1a les diffère ; sinon test marqué « sans objet » au Change Log) : deux transferts,
  38x et 400 dans la période du paiement ;
- C1 et C2 : reste rétabli ; C3 payée → `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`, rien d'écrit ; C1 puis C3 →
  admis, compte différé et impôt préalable à zéro ; C3 ouverte → contre-passation de l'achat seule ;
- pièce en convenu : P1, P2, C3 payée identiques à avant (non-régression, détachement compris) ;
- formulaire de la période du paiement : 400/405 = impôt transféré ; rien dans la période de l'achat ;
- gel : paiement daté d'une période déposée → `409 VAT_PERIOD_FILED` (fiche), `failed[]` (rapprochement), lot refusé ;
- multi-société.

API : le motif AC-9 dans la vue des motifs d'annulation de la fiche (`GET`, champ des motifs existant) ; refus HTTP ;
`failed[]` en `200` au rapprochement.

Frontend (Vitest) : `supplierInvoiceCancelMessage('SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER', …)`.

**Mutations prescrites** :
- M1 : transférer le TTC de TVA de la facture (avec la part non déductible) au lieu du reste différé → test
  `deductible_pct` rouge ;
- M2 : retirer le refus AC-9 → test C3 payée rouge (compte différé négatif constaté) ;
- M3 : retirer le filtre `vat_role IS NULL` de `supplier_difference_account_of` → test du groupe rouge (`Invariant`) ;
- M4 : lire le côté au genre du code au lieu du rôle du compte différé → test d'acquisition (ou, à défaut, test
  unitaire des côtés) rouge ;
- M5 : ne brancher le transfert que dans `pay` (fiche) → tests lot et rapprochement rouges (la garde lexicale aussi).

## Tâches

- [ ] T0 — Étape 0 : recontrôler 87-2a livré (noms), 87-1a (écriture d'achat différée, acquisitions, TVA seule),
  85-7a (part non déductible, accesseur éventuel du compte d'impôt préalable) ; lecteurs des lignes de paiement
  (AC-6) ; lignes citées au Change Log.
- [ ] T1 — Tests d'abord.
- [ ] T2 — `PieceRef::SupplierInvoice` dans `restes_de_la_piece_in_tx`, côté par rôle du compte différé.
- [ ] T3 — Accesseur du compte d'impôt préalable (généralisation), branchement P1, P2 ; filtre AC-6.
- [ ] T4 — Refus AC-9 (motif, code, mappage, vue des motifs).
- [ ] T5 — Garde lexicale (AC-13).
- [ ] T6 — i18n, frontend (message), manuel FR, `docs/api-external.md`, captures.
- [ ] T7 — Mutations ; gate complet (dépôts `kesh-db`).

## Dev Notes

- **Modules touchés** : `kesh-db` (`supplier_invoices.rs`, `grouped_settlements.rs`, `repositories/vat_transfert.rs`,
  `company_invoice_settings.rs`, `invoice_settlements.rs` pour `GapAccountRole`, `errors.rs`, tests) ; `kesh-api`
  (`routes/reconciliation.rs` si le mappage du refus s'y fait, `errors.rs`) ; `kesh-i18n` ; frontend
  (`features/supplier-invoices/invoice-cancel.ts`, fiche) ; `docs/`. `kesh-core` n'est pas touché (le calcul est
  celui de 87-2a). **Cinq modules** : dans la borne, sans dérogation.
- **Verrous** : la facture est `FOR UPDATE` en tête de P1 ; P2 tient chaque membre ; l'accesseur du compte d'impôt
  préalable prend le compte `FOR UPDATE` après la contrepartie et avant l'exercice (même place que la TVA due dans le
  solde client) ; les routes sont rejouées sur interblocage (`retry_on_deadlock`, `routes/supplier_invoices.rs:998`).
- **Lot atomique** : `confirm_batch` appelle `pay_in_tx` N fois dans une transaction ; le transfert ne change pas
  cette règle.
- **Ce qui ne change pas** : le lettrage `document` (créanciers seulement), `paid_at`, `version`, le détachement d'un
  paiement d'une facture en convenu.

## Dépendances (recontrôlées à l'étape 0)

- **87-2a** : `calculer_transfert`, `Cote`, `Issue`, `lignes_de_transfert`, `restes_de_la_piece_in_tx(PieceRef)`,
  `sources_de_transition`, `DbError::VatDeferredBalanceInconsistent` et sa forme, `GroupRefusal` neuf, traitement
  « groupe de transfert » des avertissements de taux (valable pour les achats).
- **87-1a** : la validation d'une facture fournisseur d'une année en reçu écrit, par code, la charge en
  `base_deferred` et la part **déductible** en `tax_deferred` sur le compte `VatRecoverableDeferred` (C-0-3), la part
  non déductible en ligne ordinaire ; la ligne de TVA seule en `tax_deferred` avec base déclarée ; les acquisitions —
  différées (deux `tax_deferred`) ou non : 87-1a tranche, cette story suit ; rang 6 élargi.
- **87-3a** : remplit `sources_de_transition` pour les factures fournisseur ; une facture transitionnée convenu → reçu
  se paie avec transfert, reçu → convenu sans (reste nul) — sans code de plus ici.
- **Epic 85, 85-7a** (le « 85-5 » du fichier d'epic) : part non déductible en ligne ordinaire, acquisitions, ligne de
  TVA seule, compte d'impôt préalable désigné (`default_vat_recoverable_account_id`, `supplier_invoices.rs:2273`).
- **Epic 83** : 400/405 comptent une ligne `tax` d'un code d'achat à base déclarée ; 38x l'impôt sur les acquisitions.
- **Epic 84** : `VAT_PERIOD_FILED`. **Epic 88** : `ACCOUNT_FROZEN`. **Epic TVA-4b** : aucune dépendance.

## Choix autonomes et questions produit

- **C-2b-1** — Aucun calcul propre au fournisseur : réemploi intégral de 87-2a (C-0-5) ; « toujours le dernier »
  (paiement en une fois) rend le reste exact par la même fonction.
- **C-2b-2** — Côté de chaque reste lu au **rôle du compte différé**, non au genre du code : couvre l'acquisition
  différée (deux côtés) sans code du jeu suisse en dur.
- **C-2b-3** — Accesseur du compte d'impôt préalable par généralisation de celui de la TVA due (DRY).
- **C-2b-4** — Filtre `vat_role IS NULL` des lecteurs positionnels des écritures groupées (client et fournisseur).
- **C-2b-5** — Refus de l'annulation d'une facture payée dont le paiement porte un transfert (AC-9) plutôt qu'une
  écriture de correction automatique : la correction aurait demandé une date (achat, paiement ou jour) que la loi
  ne tranche pas pour Kesh ; l'ordre « paiement, puis facture » donne un grand livre exact par les gestes existants.
- **Q-2b-1** — **Annuler une facture fournisseur déjà payée, en reçu** : tranché par le refus AC-9 (annuler d'abord
  le paiement). Si le mainteneur préfère que Kesh propose la correction de l'impôt préalable (art. 41 LTVA, datée de
  l'annulation), elle viendra dans une story suivante.
- **Q-2b-2** — **Date du transfert d'un lot pain.001** : la date de paiement du lot (date de l'écriture de paiement,
  date d'exécution demandée), non la date de débit du relevé, que Kesh ne connaît qu'au rattachement. Tranché ainsi ;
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
