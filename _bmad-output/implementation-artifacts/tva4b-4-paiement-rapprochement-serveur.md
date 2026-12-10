# Story tva4b-4 : Le paiement du décompte de TVA proposé au rapprochement bancaire, côté serveur

Status: drafted

*Epic TVA-4b (clés provisoires `tva4b-…`, numéro d'epic à attribuer ; issue #397). Fiche écrite le 2026-12-10 en mode
non interactif, en même temps que les fiches tva4b-1, tva4b-3 et tva4b-6, qui peuvent encore bouger : elle s'appuie
sur les **noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`) et
écrit à la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 86, 87 et 88, pour que la
validation le recontrôle. Story déjà découpée au kickoff (C-0-10) : elle ne se découpe pas davantage (voir
« Dérogation à la règle de splitting »). Aucune migration : la colonne `vat_returns.payment_entry_id` vient de
tva4b-1. Les choix sont sous « Choix autonomes et questions produit » (`C-4-k`, `Q-4-k`), à reporter au registre par
l'orchestrateur. Développement **après** la fusion de tva4b-1 et de tva4b-3 dans `epic/tva-4b-comptabiliser`.*

## Story

En tant que **comptable ou administrateur d'une société assujettie qui a déposé son décompte de TVA**,
je veux que **le rapprochement bancaire me propose, pour le débit qui paie l'AFC ou le crédit qui rembourse un
décompte, le décompte visé — reconnu par sa référence RF et son montant confirmés —, et qu'en l'acceptant Kesh passe
l'écriture banque ↔ compte de décompte et marque le décompte payé, ce que l'annulation du rapprochement défait**,
afin que **le paiement de la TVA suive le chemin ordinaire du rapprochement, sans route propre ni saisie à part, que
le décompte sache s'il est payé sans le déduire du solde du compte de décompte, et que rien ne soit jamais rapproché
d'office**.

## Contexte

- **Ligne du fichier d'epic** : « proposition `vat_liability` (référence RF dans la référence structurée ou le texte
  de la transaction, montant, sens : paiement ou remboursement) ; acceptation : écriture banque ↔ compte de décompte,
  `payment_entry_id` posé ; annulation du rapprochement qui le retire ; lots en `failed[]` ; audit ; cible générique
  pour les acomptes (Epic 87) ». Dépend de tva4b-1 (colonne, compte de décompte) et de tva4b-3 (référence RF et
  montant confirmés).
- **Conception** (§ 6.3) : « Le paiement passe par le rapprochement bancaire ordinaire, qui **propose** l'appariement
  par la référence RF et le montant. » Principe 6 (§ 0) : un appariement propose, il ne crée jamais. `CLAUDE.md`,
  § « Un appariement automatique propose, il ne crée jamais » : le faux rattachement est muet ; Kesh propose, jamais
  ne tranche seul.
- **Registre** : C-0-2 (la colonne `payment_entry_id`, symétrique de `vat_instalments.payment_entry_id` de l'Epic 87),
  C-0-9 (sorte de proposition générique `vat_liability`, pas de route propre), Q-0-2 (référence et montant d'un
  décompte payé gelés : `409 VAT_RETURN_PAID`, porté par tva4b-3), Q-0-3 (un seul décompte par paiement ; montant
  différent proposé avec un score plus bas et l'écart signalé ; complément par une écriture ordinaire).
- **Droit** (`droit-tva.md` § 6) : paiement dans les 60 jours (art. 86 al. 1 LTVA), intérêt moratoire sans sommation
  (art. 87), intérêt rémunératoire d'un remboursement dès le 61e jour (art. 88 al. 4). Cette story ne calcule ni
  échéance ni intérêt (Q-0-4 : affaire de l'écran tva4b-5 et de l'Epic 87) ; elle n'utilise la date que pour
  départager deux décomptes (C-4-6).
- **Ce qui existe et se réemploie (DRY)**, lu au code du worktree (branche `epic/tva-4b-comptabiliser`, tête
  `dcdc94494`) :
  - la note pure des propositions, `kesh_reconciliation::matching::propose_matches`
    (`crates/kesh-reconciliation/src/matching.rs:166`), le trait `MatchableDocument`, `MatchScore` (sous-scores
    `amountScore`, `referenceScore`, `contactScore`), la normalisation fournisseur `supplier_normalize` (ligne 115,
    blancs retirés, majuscules) et le seuil de désignation entière `SUPPLIER_DESIGNATION_MIN_ALNUM` (ligne 110) ;
  - la proposition `GET /api/v1/reconciliation/proposals` (`crates/kesh-api/src/routes/reconciliation.rs:1216`), qui
    charge par sens les documents candidats (`TxDocuments`, ligne 363 : un débit reçoit les factures fournisseur, un
    crédit les factures client) et ordonne les candidates par `order_candidates` (ligne 353 ; rang écrit
    `candidate_rank`, ligne 301, `match` exhaustif sans bras `_`) ;
  - l'acceptation par lot `POST /api/v1/reconciliation/accept` (`post_accept`, ligne 1945 ; `accept_batch`, ligne
    2397, un point de sauvegarde par proposition ; `accept_one`, ligne 2531, aiguillage exhaustif sur
    `AcceptProposalInput`, ligne 1028 ; liste `ACCEPT_PROPOSAL_TYPES`, ligne 1138) ;
  - la garde de sens commune `refuse_wrong_direction` (ligne 2818, `SettlementDirection::{Credit, Debit}`) ;
  - le chemin d'écriture ordinaire d'une acceptation sans pièce, celui de la règle d'affectation (`accept_one_rule`,
    ligne 4648) : compte du grand livre de la banque (`bank_accounts.journal_account_id`, actif), contrepartie ≠
    compte de banque (`is_bank_ledger`, `counterparty_is_bank_ledger_failed_proposal`), exercice ouvert
    (`fiscal_years::find_open_covering_date`), écriture par
    `kesh_reconciliation::build_journal_entry_for_counterparty` (`crates/kesh-reconciliation/src/manual.rs`) et
    `journal_entries::create_in_tx`, mappage de ses refus métier (`PERIOD_LOCKED`, `LATER_FISCAL_YEAR_CLOSED`,
    `ACCOUNT_FROZEN`, `VAT_PERIOD_FILED`/`VAT_RETURN_FROZEN`, refus en devise) en `FailedProposal`, lien par
    `reconciliation::mark_reconciled_in_tx` (`crates/kesh-db/src/repositories/reconciliation.rs`, avant les tests) ;
  - l'annulation d'un rapprochement `POST /api/v1/reconciliation/transactions/{id}/cancel`
    (`post_cancel_reconciliation`, `routes/reconciliation.rs:6825`) → `reconciliation_cancel::cancel_in_tx`
    (`crates/kesh-db/src/repositories/reconciliation_cancel.rs:739`), qui classe l'écriture liée
    (`ReconciliationKind`, ligne 79 ; `classify`, ligne 167) et, pour une écriture **propre** (`Entry`), la
    contre-passe par `journal_entries::reverse_in_tx` (ligne 970) ; sa lecture `GET
    /api/v1/reconciliation/transactions/{id}` (`get_view`, ligne 543 ; route ligne 6705) ;
  - le dépôt des décomptes (`crates/kesh-db/src/repositories/vat_returns.rs`) et son **ordre unique des verrous**
    (doc-comment de tête : sentinelle `companies` → `vat_years` → exercices → versions `vat_returns` → écritures ; « un
    geste saute les rangs qui ne le concernent pas, il ne les inverse jamais »), ses aides privées
    `sentinelle_et_localisation` et `verrouiller_rangs_2_a_4` (lignes 130 et 159), et son **inventaire clos des
    écritures** d'une ligne non brouillon (C-1-18, doc-comment de tête), qui réserve aux stories de cet epic les
    colonnes `rf_reference`, `amount_due`, `settlement_entry_id` (et `payment_entry_id`, ajoutée par tva4b-1).
- **Ce qui manque** : aucune sorte de proposition ne vise un décompte ; rien n'écrit `payment_entry_id` ; l'annulation
  d'un rapprochement ne sait pas qu'une écriture propre peut payer un décompte.

## Acceptance Criteria

### La cible générique (interface pour l'Epic 87)

**AC-1 — Une cible énumérée, un module.** Un module neuf `crates/kesh-db/src/repositories/vat_liabilities.rs` porte
l'interface de la dette ou de la créance envers l'AFC :

```rust
/// Ce qu'un paiement à l'AFC (ou un remboursement) peut solder. Epic 87 :
/// ajoute `Instalment { vat_instalment_id: i64 }` (table `vat_instalments`,
/// colonne `payment_entry_id`) — aucune route neuve, aucun autre site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatLiabilityTarget {
    Return { vat_return_id: i64 },
}
```

et cinq fonctions, chacune un `match` **exhaustif, sans bras `_`**, sur la cible (une variante ajoutée ne compile pas
sans être traitée à chaque site) :

| Fonction | Rôle |
|---|---|
| `find_payable(conn, company_id) -> Vec<PayableVatLiability>` | lecture ordinaire des cibles payables de la société (AC-3), bornée (C-4-9) |
| `lock_payable_in_tx(tx, company_id, target, payment_date) -> Result<Result<PayableVatLiability, VatLiabilityRefusal>, DbError>` | verrous dans l'ordre du dépôt des décomptes (AC-8), puis éligibilité |
| `mark_paid_in_tx(tx, company_id, target, payment_entry_id) -> Result<(), DbError>` | pose `payment_entry_id`, `version + 1` ; `UPDATE … WHERE payment_entry_id IS NULL` vérifié |
| `find_by_payment_entry(conn, company_id, entry_id, lecture: Lecture) -> Option<VatLiabilityTarget>` | la cible que paie une écriture (lecture ordinaire ou verrouillante, `Lecture` de `journal_entries.rs:2047`) |
| `clear_payment_in_tx(tx, company_id, target, payment_entry_id) -> Result<(), DbError>` | retire `payment_entry_id`, `version + 1` ; `UPDATE … WHERE payment_entry_id = ?` vérifié (sinon `DbError::Invariant`) |

`PayableVatLiability` porte la cible, `rf_reference: String` (normalisée, telle que tva4b-3 la stocke),
`amount_due: Decimal` (signé : dû positif, remboursement négatif), et les faits d'affichage d'un décompte (`year`,
`period`, `kind`, `revision`, `period_start`, `period_end`, `status`) sous une variante d'affichage propre à la cible
(`PayableFacts::Return { … }` ; l'Epic 87 ajoute la sienne). La cible porte aussi ses noms d'audit
(`entity_type()` → `"vat_return"`, `paid_action()` → `"vat_return.paid"`, `payment_cancelled_action()` →
`"vat_return.payment_cancelled"`), par `match` exhaustif.

**AC-2 — Le contrat JSON générique.** Côté API, la cible s'écrit `{ "kind": "vat_return", "id": <i64> }` — en entrée
(acceptation) comme en sortie (proposition, acceptation, vue d'annulation). L'Epic 87 n'ajoute qu'une valeur de
`kind` (`vat_instalment`). Une valeur de `kind` inconnue est un corps invalide (`400 VALIDATION_ERROR`, message de
l'extracteur `AcceptBodyExtractor`, comme un `type` inconnu).

### La proposition — `GET /api/v1/reconciliation/proposals`

**AC-3 — Les cibles payables.** Est payable un décompte de la société dont `status` ∈ {`filed`, `reopened`,
`superseded`} (un décompte **déposé**, quelle qu'en soit la suite ; C-4-1), `rf_reference` et `amount_due` non NULL,
`amount_due ≠ 0` et `payment_entry_id` NULL. Un brouillon, un décompte sans référence ou sans montant confirmé, un
décompte payé, un décompte d'une autre société ne sont **jamais** proposés. `find_payable` les lit **une fois par
requête** (une seule lecture, non une par transaction), au plus `VAT_PAYABLE_LIMIT` = 200 lignes par `period_end`
décroissant puis `id` décroissant (C-4-9).

**AC-4 — La note, pure.** Un module neuf `crates/kesh-reconciliation/src/vat_liability.rs` expose
`propose_vat_liabilities(tx: &BankTransaction, targets: &[PayableVatLiability]) -> Vec<VatLiabilityProposal>`
(zéro I/O), où `VatLiabilityProposal { bank_transaction_id, target, score: MatchScore, amount_gap: Option<Decimal>,
reference_matched: bool }` :

1. **Sens** (certitude) : une cible de `amount_due > 0` (paiement à l'AFC) n'est notée que contre un **débit**
   (`tx.amount < 0`) ; une cible de `amount_due < 0` (remboursement) que contre un **crédit** (`tx.amount > 0`) ; un
   montant nul ne reçoit rien. Comparaison **au zéro** (jamais `is_sign_negative`, C-28-6-12).
2. **Référence** (`referenceScore` ∈ {0, 1}, binaire, jamais de demi-score ni de préfixe) : chaque champ de la
   transaction — `reference`, `end_to_end_id`, `transaction_id`, `details` — est normalisé par **la** normalisation
   fournisseur (`supplier_normalize`, rendue `pub(crate)` et réemployée, non recopiée) ; la note vaut 1 si l'un des
   trois premiers **égale** la référence RF normalisée, ou si l'un des quatre la **contient** et que la référence
   compte au moins `VAT_RF_CONTAINMENT_MIN_LEN` = 9 caractères (C-4-3) ; 0 sinon.
3. **Montant** (`amountScore` ∈ {0, 1}) : 1 si `|tx.amount|` égale `|amount_due|` (`Decimal::normalize`, comme
   `amount_score`, `matching.rs:219`) ; sinon 0 et `amount_gap = Some(|tx.amount| − |amount_due|)` (signé : positif
   si la transaction dépasse le montant confirmé).
4. **Total** = `0.60 × referenceScore + 0.40 × amountScore` ; `contactScore` vaut toujours 0 (l'AFC n'est pas un
   contact ; C-4-2). Une cible de total nul n'est pas proposée. Résultat : référence et montant 1,00 ; référence
   seule (montant différent, Q-0-3) 0,60 ; montant seul 0,40.
5. **Tri** : total décroissant, puis `period_end` croissant, `revision` croissante, identifiant croissant (ordre
   total, déterministe ; C-4-6).

**AC-5 — La candidate `vat_liability`.** `CandidateType` (`routes/reconciliation.rs:211`) gagne `VatLiability`,
sérialisé `"vat_liability"`. Chaque proposition de l'AC-4 devient une `ReconciliationCandidate` de ce type, dont les
champs de facture et de règle sont `null`, `score` la note de l'AC-4, et un champ **additif** `vatLiability` (omis
pour les autres types, `skip_serializing_if`) :

```json
{ "target": { "kind": "vat_return", "id": 12 },
  "rfReference": "RF18539007547034",
  "amountDue": "1234.55",
  "amountGap": "-0.55",          // null si le montant égale
  "referenceMatched": true,
  "vatReturn": { "year": 2026, "period": 3, "kind": "initial", "revision": 1,
                 "status": "filed", "periodStart": "2026-07-01", "periodEnd": "2026-09-30" } }
```

Montants en chaînes au centime, `normalize`, comme `invoiceAmount`. Les candidates `vat_liability` s'ajoutent à
celles du sens de la transaction (factures fournisseur pour un débit, factures client pour un crédit) ; une
transaction non CHF, de montant nul, ou d'un compte de prestataire n'en reçoit aucune (gardes existantes de
`get_proposals`, inchangées).

**AC-6 — Rang et ordre.** `candidate_rank` classe `VatLiability` comme une facture (`invoice_rank` : rang 0 avec un
indice — montant égal ou référence —, toujours le cas d'une candidate proposée). `order_candidates` trie désormais par
**(rang, score total décroissant)**, tri **stable** : sur les listes que produisait `get_proposals` avant la story
(factures déjà triées par score décroissant par `propose_matches`, règle en dernier), l'ordre est **inchangé au bit
près** — test de non-régression prescrit (T-11). Une candidate `vat_liability` à 1,00 passe devant une facture
fournisseur au seul montant (0,50) ; une `vat_liability` au seul montant (0,40) passe derrière. La règle d'affectation
reste au rang 1, derrière ; **aucun masquage neuf** de la règle (la candidate passe devant par son rang : l'écran
affiche et accepte `candidates[0]`) — le rejeu du masquage à l'acceptation d'une règle (`load_rule_mask`) est
**inchangé** (C-4-5).

### L'acceptation — `POST /api/v1/reconciliation/accept`, `type: "vat_liability"`

**AC-7 — L'entrée.** `AcceptProposalInput` gagne la variante
`#[serde(rename = "vat_liability", rename_all = "camelCase")] VatLiability { bank_transaction_id: i64, target:
VatLiabilityTargetInput }` (`{ kind, id }`, AC-2). `bank_transaction_id()` la couvre ; `ACCEPT_PROPOSAL_TYPES` passe
à sept valeurs (`…, "vat_liability"`) et les tests qui lisent ce message suivent. Le pré-vol de `post_accept` refuse
en `400` un `target.id ≤ 0` (« target.id doit être strictement positif (type='vat_liability') »), comme
`invoiceId`. `accept_one` aiguille vers `accept_one_vat_liability`, écrite dans un module neuf
`crates/kesh-api/src/routes/reconciliation_vat.rs` (patron de `reconciliation_group.rs`).

**AC-8 — L'ordre du geste, et ses refus par proposition** (§ *Pattern batch* du `CLAUDE.md` : chaque refus en
`FailedProposal` dans `failed[]`, `200` ; jamais d'`AppError` de lot pour une cause propre à la proposition). Dans le
point de sauvegarde de la proposition, sous le verrou nommé du compte (`with_account_lock`, inchangé) :

1. la transaction relue (`find_pending_by_id_for_account`), introuvable → `BANK_TRANSACTION_NOT_FOUND`, non `pending`
   → `RECONCILIATION_ALREADY_RECONCILED` (formes d'`accept_one_supplier_invoice`, ligne 3981) ; devise ≠ CHF →
   `RECONCILIATION_CURRENCY_MISMATCH` (forme d'`accept_one_rule`) ;
2. le compte du grand livre de la banque, actif (`BANK_ACCOUNT_NOT_CONFIGURED` / `BANK_ACCOUNT_NOT_FOUND`, formes de
   la règle — **une** aide partagée avec `accept_one_rule`, extraite, non recopiée ; C-4-8) ;
3. **les verrous de la cible**, par `lock_payable_in_tx` à la date du paiement `payment_date(&tx)` (date de valeur, à
   défaut de comptabilisation, `reconciliation.rs:303`) — pour un décompte : sentinelle `companies`, `vat_years` de
   l'année, **exercice couvrant la date du paiement** (rang 3), puis versions de la période (rang 4), par une
   fonction neuve de `vat_returns.rs`, `lock_for_payment_in_tx(tx, company_id, id, payment_date)`, qui réemploie
   `sentinelle_et_localisation` et `verrouiller_rangs_2_a_4(…, exercices: Some((payment_date, payment_date)))` ;
   **toutes ses lectures sont verrouillantes** (le lot a déjà ouvert sa vue : une lecture ordinaire de
   `vat_returns` y lirait un état périmé). Puis l'éligibilité, sur la ligne verrouillée, dans cet ordre :
   - introuvable ou d'une autre société (indiscernables) → `VAT_RETURN_NOT_FOUND` (`details: null`) ;
   - `draft` → `VAT_RETURN_NOT_FILED` ;
   - `rf_reference` ou `amount_due` NULL → **`VAT_PAYMENT_NOT_CONFIRMED`** (code neuf, C-4-10) ;
   - `amount_due = 0` → **`VAT_RETURN_NOTHING_DUE`** (code neuf, C-4-10) ;
   - `payment_entry_id` posé → `VAT_RETURN_PAID` (`details: { vatReturnId, paymentEntryId }`) ;
4. le sens, par `refuse_wrong_direction` (`Debit` si `amount_due > 0`, `Credit` sinon) :
   `RECONCILIATION_TRANSACTION_NOT_DEBIT` / `…_NOT_CREDIT`, `details.reason` et `transactionAmount` inchangés ;
5. la note **recalculée** sous verrou par `propose_vat_liabilities` (la référence ou le montant confirmé ont pu
   changer depuis la proposition, tva4b-3) ; total nul → **`VAT_LIABILITY_NO_LONGER_MATCHES`** (code neuf,
   `details: { target, rfReference, amountDue }` ; patron de `RECONCILIATION_RULE_NO_LONGER_MATCHES`) — Kesh
   n'accepte que ce qu'il aurait proposé ;
6. le compte de rôle `VatSettlement`, par l'aide de tva4b-1 (Dépendances, D-1.3) : absent ou inutilisable →
   `VAT_SETTLEMENT_ACCOUNT_MISSING` ; égal au compte de banque → `counterparty_is_bank_ledger_failed_proposal` ;
7. l'exercice ouvert couvrant la date (`find_open_covering_date`, déjà tenu au rang 3) → sinon
   `RECONCILIATION_FISCAL_YEAR_CLOSED` (forme de la règle) ;
8. l'écriture : `build_journal_entry_for_counterparty(&tx, bank_ledger, settlement_account, description,
   payment_date, None)` — un débit crédite la banque et débite le compte de décompte (la dette diminue), un crédit
   l'inverse —, puis `journal_entries::create_in_tx(…, Acteur { user_id, api_key_id }, …, false)` ; ses refus
   métier passent par **le même mappage** que la règle (`PERIOD_LOCKED`, `LATER_FISCAL_YEAR_CLOSED`,
   `ACCOUNT_FROZEN`, `VAT_PERIOD_FILED`/`VAT_RETURN_FROZEN`, refus en devise), extrait en **une** fonction partagée
   avec `accept_one_rule` (C-4-8), jamais recopié ; aucune ligne n'est codée TVA (l'écriture ne porte que la banque
   et le compte de décompte : les gels d'un décompte déposé, qui ne visent que les lignes codées et les écritures
   comptées, ne la refusent pas — le dire au test T-21) ;
9. le lien, par `reconciliation::mark_reconciled_in_tx` (course → `RECONCILIATION_ALREADY_RECONCILED`,
   `details.reason = "race_during_update"`) ;
10. `mark_paid_in_tx` **dans la même transaction** (aucune écriture de `payment_entry_id` hors de ce point
    de sauvegarde) ;
11. l'audit (AC-11).

Une erreur de base (`DbError::Sqlx`) reste rendue de façon que le rejeu de `post_accept` sur interblocage (1213,
1305) fonctionne comme pour les autres types (`DATABASE_ERROR` dans `failed[]` pour le reste, forme existante).

**AC-9 — Montant différent : accepté, signalé.** Une transaction dont le montant diffère du montant confirmé mais dont
la référence correspond est acceptée (Q-0-3) : l'écriture porte le montant **de la transaction** ; l'élément
d'`accepted[]` porte un champ additif `vatLiability: { target, amountGap, referenceMatched }` (`amountGap` `null` si
égal) ; l'audit porte l'écart. De même, une acceptation au montant seul porte `referenceMatched: false`. Aucun champ
existant d'`AcceptedProposal` ne change (`invoiceId` vaut la sentinelle `0`, `supplierInvoiceId` `null`, `warnings`
omis — il reste réservé aux avertissements de TVA des lignes codées).

**AC-10 — Un décompte, un paiement accepté.** Deux propositions d'un même lot (ou deux lots concurrents, sur deux
comptes bancaires) visant le même décompte : la première l'emporte, la seconde rend `VAT_RETURN_PAID` sans rien
écrire (la ligne `vat_returns` est tenue `FOR UPDATE` au rang 4 ; `mark_paid_in_tx` le revérifie par son `WHERE`).
Un second paiement (complément) passe par le rapprochement ordinaire — manuel, ventilé ou règle — contre le compte de
décompte, sans proposition ni `payment_entry_id` (Q-0-3).

**AC-11 — Audit de l'acceptation.** Dans la transaction, sous l'acteur de la requête (clé d'API comprise) :
- `vat_return.paid`, `entity_type = "vat_return"`, `entity_id` = le décompte, `details` : `{ bankTransactionId,
  bankAccountId, paymentEntryId, direction: "payment" | "refund", transactionAmount, amountDue, amountGap,
  rfReference, referenceMatched, score }` ;
- `reconciliation.accepted`, `entity_type = "bank_transaction"`, `details` : `{ type: "vat_liability",
  bank_transaction_id, target: { kind, id }, journal_entry_id, score, batch_size, transaction_amount }` (clés en
  `snake_case` comme les autres types de cette trace) ;
- `journal_entry.created` de l'écriture, écrit par `create_in_tx` (inchangé).

### L'annulation du rapprochement — `POST /api/v1/reconciliation/transactions/{id}/cancel`

**AC-12 — Un genre neuf, `vat_liability`.** `ReconciliationKind` gagne `VatLiability { target: VatLiabilityTarget }`
(`Copy`), `code()` → `"vat_liability"`. Tous les `match` sur `ReconciliationKind` le traitent explicitement (pas de
`_`) : `entry_cancel_chain` (mêmes motifs qu'une écriture propre : `settlement_entry_cancel_blocker`, exemption
étroite du rang 3 inchangée), `cancel_in_tx` étape (6), `get_view`, `get_reconciliation_transaction`
(`routes/reconciliation.rs:6721`).

**AC-13 — Le classement, après le verrou de l'exercice.** `classify` (ligne 167) **ne lit pas** `vat_returns` : il
rend `Entry` pour l'écriture d'un paiement. La précision se fait par une aide unique
`refine_vat_liability(conn, company_id, entry_id, kind, lecture)` qui, pour `Entry` seulement, lit
`find_by_payment_entry` et rend `VatLiability { target }` s'il y a lieu :
- dans `cancel_in_tx`, **après l'étape (3)** (verrou de l'écriture et de son exercice) — lecture **verrouillante**
  (`FOR UPDATE` par l'index de `payment_entry_id`) : l'exercice est tenu avant la ligne `vat_returns`, dans l'ordre du
  dépôt des décomptes (rang 3 avant rang 4), jamais l'inverse ; et avant `cancel_blocker` (3 bis), qui doit voir le
  genre précisé ;
- dans `entry_cancel_outlook` et `get_view` — lecture **ordinaire** (instantané de la vue).

**AC-14 — L'annulation défait le paiement.** Pour `VatLiability`, hors retrait seul (`unlink_only`, inatteignable
pour une écriture banque ↔ compte de décompte, mais gardé) : étape (5) inchangée (le lien défait d'abord), étape (6)
la contre-passation par `journal_entries::reverse_in_tx(…, acteur, CancellationDating::OriginDate)` — **la même** que
pour `Entry` —, puis `clear_payment_in_tx` (6 ter, avant la revérification du compte clos 6 bis, qui reste la
dernière acquisition de verrou ; aucun verrou neuf : la ligne est déjà tenue), puis l'audit :
- `vat_return.payment_cancelled` (`entity_type = "vat_return"`) : `{ bankTransactionId, paymentEntryId,
  reversalJournalEntryId }` ;
- `reconciliation.cancelled` : `kind: "vat_liability"` et une clé additive `vatLiabilityTarget: { kind, id }`
  (`null` pour les autres genres) — les autres clés inchangées.

Tout refus existant (exercice clos, verrou de période, compte gelé, décompte déposé, compte bancaire clos,
`RECONCILIATION_CANCEL_CHANGED`) rend l'erreur actuelle **sans rien écrire** : `payment_entry_id` reste posé (le
rollback de l'appelant le garantit ; test T-27).

**AC-15 — Les réponses.** `GET /api/v1/reconciliation/transactions/{id}` et la réponse de `POST …/cancel` portent
`kind: "vat_liability"` et un champ additif `vatLiability: { target: { kind, id }, vatReturn: { year, period, kind,
revision } }` (`null` hors de ce genre). Le décompte relu après acceptation ou annulation (`GET
/api/v1/vat-returns/{id}`) expose `paymentEntryId` (Dépendances, D-1.4 : ajouté ici si tva4b-1 ou tva4b-3 ne l'a pas
fait — un seul site).

### Inventaires (fermer la classe « un paiement orphelin »)

**AC-16 — Invariant tenu : `payment_entry_id` posé ⇒ écriture rapprochée d'une transaction bancaire.** Inventaire
clos, par un test de lecture des sources (patron `crates/kesh-api/tests/bank_account_closed_inventory.rs`, lexique
`crates/kesh-db/tests/lexique/mod.rs`), diff dans les deux sens :
- (a) les écrivains de `payment_entry_id` (tout littéral `UPDATE vat_returns` qui nomme la colonne, hors tests) :
  exactement `vat_liabilities::mark_paid_in_tx` et `vat_liabilities::clear_payment_in_tx` (chacun avec sa raison) ;
- (b) les sites qui défont un lien de transaction rapprochée (littéraux `UPDATE bank_transactions` qui portent
  `matched_entry_id = NULL`, hors tests) : `reconciliation_cancel::cancel_in_tx` (deux littéraux — le lien et les
  lignes sœurs d'un paiement de prestataire ; statut « défait le paiement de TVA (AC-14) » pour le premier,
  « inatteignable : compte de prestataire, aucune proposition `vat_liability` (AC-5) » pour le second) et
  `grouped_settlements::unlink_group_transaction_in_tx` (statut « inatteignable : l'écriture d'un groupe porte des
  règlements, jamais un paiement de TVA (`classify` la classe `GroupedSettlement` avant toute précision) ») ; un site
  neuf rougit en se nommant.

Inventaire des sites non résolus (à recompter à l'étape 0, Dev Notes) : la suppression d'une écriture rapprochée
(`delete_in_tx`, refusée par `MatchedBankTransaction` avant la clé `RESTRICT` de `payment_entry_id`), sa
contre-passation directe (refusée par `MatchedBankTransaction`), la suppression d'un import (refusée s'il porte une
transaction rapprochée, `bank_imports::delete_unreconciled_in_tx`) sont **résolus par garde existante** ; la
restauration d'installation (`backup.rs`, noms de tables non littéraux) et la remise à zéro de la démo (`kesh-seed`)
sont des **angles morts assumés** (elles remplacent tout l'état par un état cohérent).

### Transverses

**AC-17 — Multi-société.** Toute lecture et toute écriture de cette story porte `company_id` ; une cible d'une autre
société est indiscernable d'une cible absente (`VAT_RETURN_NOT_FOUND` dans `failed[]`) ; `find_payable` ne lit que la
société de l'utilisateur. Test à deux sociétés (T-24).

**AC-18 — RBAC et clés.** Aucune route neuve : `GET …/proposals`, `POST …/accept` et `POST …/cancel` gardent leurs
droits (Comptable et Administrateur, `lib.rs:1235` ; clés `read-write` admises comme aujourd'hui). Un Lecteur reste
refusé en `403` sur l'acceptation (test de non-régression, une ligne). L'audit nomme la clé quand c'en est une (T-25).

**AC-19 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) :
- `audit-log-action-vat-return-paid`, `audit-log-action-vat-return-payment-cancelled` (dérivées par
  `audit_labels::message_key`), et les deux codes ajoutés à `ACTIONS` de `crates/kesh-api/src/audit_labels.rs`
  (après `vat_return.filed` / `vat_return.reopened`, liste triée) ;
- le libellé de l'écriture, dans la **langue comptable** de la société (patron `opening_entry_description`,
  `routes/bank_accounts.rs:1194`, marques BiDi retirées) : `reconciliation-vat-payment-entry-description = Paiement
  TVA { $start } – { $end }` et `reconciliation-vat-refund-entry-description = Remboursement TVA { $start } –
  { $end }` (dates suisses `JJ.MM.AAAA` ; une concordance annuelle porte l'année entière), tronqué à
  `ENTRY_DESCRIPTION_MAX_CHARS`. La langue est lue **une fois par requête**, seulement si le lot contient une
  proposition `vat_liability` (C-4-7).
- `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** si la garde compte ces clés.
- Les libellés des **codes neufs** de `failed[]` à l'écran (`failed-proposal-label.ts`) sont de tva4b-6
  (Dépendances, D-6.1).

**AC-20 — `docs/api-external.md`.** Une section « Payer un décompte de TVA par le rapprochement » sous « Accepter des
propositions de rapprochement » : la candidate `vat_liability` et son objet, la note (pondérations, sens, référence),
l'entrée `{ type: "vat_liability", bankTransactionId, target: { kind, id } }`, les refus et leur ordre (AC-8),
l'écart signalé (AC-9), `vatLiability` d'`accepted[]`, l'annulation (`kind: "vat_liability"`, `vatLiability` des
réponses, `vatLiabilityTarget` de la trace), la mention « *depuis la release de l'Epic TVA-4b* », et une phrase de
générique : la cible porte un `kind` qui s'étendra (acomptes). Le tableau des droits (ligne 247) n'a pas de route
neuve à ajouter. Le § « Annuler un rapprochement bancaire » cite le genre neuf.

**AC-21 — Manuel et captures.** Aucun contrôle visible : **ni capture, ni manuel utilisateur** dans cette story ;
le chapitre du manuel FR (« Payer le décompte ») et les captures sont de tva4b-6 (D-6.2). Le manuel d'administration
n'est pas touché (aucun réglage, aucune variable).

**AC-22 — Aucune migration, aucun changement de contrat existant.** Champs et valeurs **ajoutés** seulement
(`candidateType`, `vatLiability`, `type` d'acceptation, `kind` d'annulation, clé d'audit). ⚠️ Un client qui
énumérait exhaustivement `candidateType` ou `kind` rencontrera une valeur neuve : le dire à l'API externe (AC-20) et
aux notes de version.

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle, cité au Change Log)** : relire au code de la branche, fusionnées tva4b-1 et tva4b-3,
  les points D-1.1 à D-3.3 des Dépendances (colonne, index, aide du compte de décompte, inventaire C-1-18, référence
  normalisée, `VAT_RETURN_PAID`) ; recompter l'inventaire de l'AC-16 (`grep -rn "matched_entry_id = NULL"
  crates/kesh-db/src crates/kesh-api/src`, `grep -rn "payment_entry_id" crates/*/src`) ; relever les lignes citées ici
  si elles ont bougé. (AC-1, AC-16)
- [ ] **T1 — Tests d'abord** (section « Tests prescrits ») : écrire T-1 à T-30 ; constater qu'ils rougissent (ou ne
  compilent pas) sans le code. (tous)
- [ ] **T2 — kesh-db, la cible** (AC-1, AC-3, AC-8 rang 3-4, AC-13) :
  - [ ] `vat_returns::lock_for_payment_in_tx` (réemploi des deux aides privées ; doc de l'ordre des verrous) ;
    inscrire `vat_liabilities::mark_paid_in_tx` et `clear_payment_in_tx` à l'inventaire clos C-1-18 du doc-comment
    de `vat_returns.rs` ;
  - [ ] module `vat_liabilities.rs` (enum, `PayableVatLiability`, `PayableFacts`, `VatLiabilityRefusal`, cinq
    fonctions, noms d'audit), déclaré dans `repositories/mod.rs`.
- [ ] **T3 — kesh-reconciliation, la note** (AC-4) : module `vat_liability.rs`, `supplier_normalize` en `pub(crate)`
  réemployée, constantes nommées (`VAT_RF_CONTAINMENT_MIN_LEN`, poids), tests unitaires ; export dans `lib.rs` et
  doc de module.
- [ ] **T4 — kesh-api, la proposition** (AC-5, AC-6) : `CandidateType::VatLiability`, champ `vat_liability` de
  `ReconciliationCandidate`, lecture `find_payable` une fois avant la boucle, ajout des candidates dans les deux
  branches de sens, `candidate_rank` et `order_candidates` (rang, score).
- [ ] **T5 — kesh-api, l'acceptation** (AC-7 à AC-11) : variante d'entrée, pré-vol, module `reconciliation_vat.rs`
  (`accept_one_vat_liability`), aides extraites et partagées avec `accept_one_rule` (compte de banque ; mappage des
  refus de `create_in_tx`) sans changer un seul code ni `details` de la règle, libellé dans la langue comptable,
  `vatLiability` d'`AcceptedProposal`, audit ; raison du registre `mark_reconciled_in_tx` de
  `bank_account_closed_inventory.rs` complétée (nouvel appelant).
- [ ] **T6 — kesh-db, l'annulation** (AC-12 à AC-14) : variante `VatLiability`, `refine_vat_liability`, place après
  l'étape (3), étape 6 ter, audit, `ReconciliationCancellation` et `ReconciliationView` portent la cible.
- [ ] **T7 — kesh-api, les réponses** (AC-15) : `vatLiability` des deux réponses ; `paymentEntryId` du décompte si
  absent.
- [ ] **T8 — Inventaires** (AC-16) : test de lecture des sources.
- [ ] **T9 — i18n, audit, docs** (AC-19, AC-20) : quatre locales, `ACTIONS`, `sitesTotal` recompté,
  `docs/api-external.md`.
- [ ] **T10 — Mutations** (section « Mutations prescrites ») : chacune jouée, rougeur relevée au Change Log, code
  rétabli.
- [ ] **T11 — Gates** (au dernier commit de code, `CLAUDE.md` § *Test Locally First*) : `cargo fmt`, `clippy -D
  warnings`, nextest complet (la story touche des dépôts `kesh-db` : **gate complet même en cours de boucle**),
  Vitest (`i18n-keys`, `failed-proposal-label` inchangé ici), E2E Playwright partiel du rapprochement (aucun écran
  touché ; `gate-ci` et E2E complet à la fin de l'epic).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Unitaires, `crates/kesh-reconciliation/src/vat_liability.rs` (`mod tests`)**

- **T-1** débit de 1234.55, référence structurée `RF18 5390 0754 7034` (espacée, minuscules mêlées), cible dû 1234.55
  de référence `RF18539007547034` → total 1,00, `referenceMatched`, `amountGap` `None`.
- **T-2** même référence, débit de 1235.10 → 0,60, `amountGap = 0.55`.
- **T-3** sans référence, débit de 1234.55 → 0,40, `referenceMatched = false`.
- **T-4** **sens** : cible de remboursement (−300.00) contre un débit de 300.00 → aucune proposition ; contre un
  crédit de 300.00 → 1,00 avec la référence. Cible due contre un crédit → aucune. Montant nul → aucune ; `-0.00` →
  aucune.
- **T-5** référence trouvée dans `details` (texte libre « Paiement TVA RF18539007547034 T3 ») → 1 ; même texte avec
  une référence de 5 caractères (`RF181`, valide au contrôle `chk_vat_returns_rf_reference`) **contenue** → 0 ;
  égalité de `reference` avec `RF181` → 1 (C-4-3).
- **T-6** préfixe commun seulement (`RF185390075470` contre `RF18539007547034`) → référence 0 (jamais de demi-score).
- **T-7** tri : deux cibles au seul montant → `period_end` croissant, puis `revision`, puis `id` ; une cible à 0,60 et
  une à 0,40 → celle à 0,60 d'abord.
- **T-8** `contactScore` toujours 0 ; total jamais > 1.

**Dépôt, `crates/kesh-db/tests/vat_liabilities_repository.rs` (`#[sqlx::test]` sur le squash)**

- **T-9** `find_payable` : rend un `filed`, un `reopened`, un `superseded` confirmés et non payés ; n'inclut pas un
  brouillon, un décompte sans `rf_reference`, sans `amount_due`, à `amount_due = 0`, payé, ni ceux d'une autre
  société ; borne de 200 et ordre.
- **T-10** `mark_paid_in_tx` pose la colonne et incrémente `version` ; un second appel rend une erreur sans écrire ;
  `clear_payment_in_tx` la retire, `version + 1` ; avec un autre `payment_entry_id` → `DbError::Invariant`, rien
  d'écrit ; `find_by_payment_entry` (deux lectures) ; tout scopé par société.
- **T-12** `lock_for_payment_in_tx` : prend l'exercice de la date (une transaction concurrente qui tient cet exercice
  `FOR UPDATE` fait attendre le geste — patron `attendre_une_requete_en_cours`) ; `NotFound` pour une autre société.

**Route, `crates/kesh-api/src/routes/reconciliation.rs` (`candidate_order_tests`)**

- **T-11** non-régression : sur les listes des tests existants de `candidate_order_tests` (factures triées par
  `propose_matches`, règle en dernier), l'ordre après le nouveau `order_candidates` est identique ; une
  `vat_liability` à 1,00 passe devant une facture fournisseur à 0,50 ; une `vat_liability` à 0,40 derrière une facture
  à 0,50 ; la règle reste derrière toute `vat_liability`.

**API, `crates/kesh-api/tests/reconciliation_vat_liability_e2e.rs`** (décompte déposé, référence et montant posés
par `PUT …/payment` de tva4b-3 — ou, à défaut au moment du développement, par un appui de test documenté)

- **T-13** proposition : un débit au montant et à la référence d'un décompte payable reçoit `candidates[0]` de type
  `vat_liability` avec l'objet de l'AC-5 ; un crédit de remboursement aussi ; un brouillon et un décompte payé ne
  sont jamais proposés.
- **T-14** acceptation d'un paiement : `accepted[0].journalEntryId`, l'écriture (date de valeur, deux lignes : banque
  au crédit, compte `VatSettlement` au débit, montant de la transaction, libellé dans la langue comptable, journal
  Banque), transaction `reconciled`, `vat_returns.payment_entry_id` = l'écriture, `version + 1`, trois traces
  (AC-11) sous le même acteur.
- **T-15** acceptation d'un remboursement (crédit) : sens des lignes inversé ; `direction: "refund"`.
- **T-16** montant différent avec référence : accepté, `vatLiability.amountGap`, écriture au montant de la
  transaction, écart à l'audit.
- **T-17** refus, chacun dans `failed[]` en `200` avec son code exact, **rien d'écrit** (ni écriture, ni lien, ni
  colonne, ni trace) : `VAT_RETURN_NOT_FOUND` (id inconnu ; id d'une autre société — mêmes `details`),
  `VAT_RETURN_NOT_FILED`, `VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_RETURN_PAID`,
  `RECONCILIATION_TRANSACTION_NOT_DEBIT` (crédit pour un dû), `…_NOT_CREDIT`, `VAT_LIABILITY_NO_LONGER_MATCHES`
  (référence et montant changés entre-temps), `VAT_SETTLEMENT_ACCOUNT_MISSING` (rôle retiré), `PERIOD_LOCKED`
  (borne du verrou après la date de valeur), `ACCOUNT_FROZEN` (compte de décompte gelé à la date).
- **T-18** ordre des refus : un brouillon visé par un débit dans le mauvais sens rend `VAT_RETURN_NOT_FILED` (rang
  3 avant 4).
- **T-19** lot : deux propositions du même lot visent le même décompte → une acceptée, l'autre `VAT_RETURN_PAID` ; une
  troisième proposition `rule` du même lot est acceptée (succès partiel, `200`).
- **T-20** deux lots concurrents sur deux comptes bancaires, même décompte : un seul paiement, l'autre
  `VAT_RETURN_PAID` (entrelacement par `attendre_une_requete_en_cours`) ; aucun 500.
- **T-21** une date de valeur dans une période de TVA **déposée** : acceptée (aucune ligne codée) — l'écriture n'est
  ni refusée `VAT_PERIOD_FILED`, ni comptée.
- **T-22** annulation : `POST …/cancel` → `kind: "vat_liability"`, `reversalJournalEntryId`, `payment_entry_id` NULL,
  `version + 1`, traces `vat_return.payment_cancelled` et `reconciliation.cancelled` (`vatLiabilityTarget`) ; la vue
  `GET …/transactions/{id}` avant annulation porte `vatLiability`.
- **T-23** après annulation, la transaction revient en proposition avec le décompte ; nouvelle acceptation possible.
- **T-24** deux sociétés : la proposition de B ne voit jamais le décompte de A ; l'acceptation par B d'une cible de A
  rend `VAT_RETURN_NOT_FOUND`.
- **T-25** clé d'API `read-write` : acceptation et annulation, l'acteur des traces est la clé (`actor_type =
  'api_key'`) ; Lecteur → `403` sur l'acceptation.
- **T-26** décompte payé : `PUT /vat-returns/{id}/payment` → `409 VAT_RETURN_PAID` (tva4b-3) et `DELETE …/settlement`
  → `409 VAT_SETTLEMENT_PAID` (tva4b-1) ; après annulation du rapprochement, les deux redeviennent possibles.
- **T-27** annulation refusée (exercice de l'écriture de paiement clos ; ou verrou de période) : erreur actuelle,
  `payment_entry_id` **reste** posé, aucune trace.
- **T-28** corps : `target.kind` inconnu → `400` de tout le lot (message de l'extracteur) ; `target.id = 0` → `400`
  du pré-vol ; le message de `type` inconnu liste sept valeurs.

**Inventaire, `crates/kesh-api/tests/vat_payment_inventory.rs`** (lexique)

- **T-29** AC-16 (a) et (b), diff dans les deux sens ; un site neuf rougit en se nommant, une entrée sans site rougit.

**i18n**

- **T-30** `audit_label_registry` (existant) vert avec les deux actions neuves ; `i18n-keys.test.ts` recompté.

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | retirer la garde de sens de `propose_vat_liabilities` | T-4 |
| M2 | retirer `refuse_wrong_direction` de l'acceptation | T-17 (`…_NOT_DEBIT`) |
| M3 | abaisser `VAT_RF_CONTAINMENT_MIN_LEN` à 0 | T-5 |
| M4 | retirer le contrôle `payment_entry_id` posé (`VAT_RETURN_PAID`) **et** le `WHERE payment_entry_id IS NULL` | T-19, T-20 |
| M5 | lire la cible par une lecture ordinaire au lieu de `lock_for_payment_in_tx` | T-20 (ou T-17 `NO_LONGER_MATCHES` sous course) |
| M6 | traiter `VatLiability` comme `Entry` dans `cancel_in_tx` (pas de `clear_payment_in_tx`) | T-22, T-23 |
| M7 | faire la précision `refine_vat_liability` **avant** l'étape (3) | T-12 / un test d'ordre des verrous écrit pour elle (entrelacement avec un dépôt) |
| M8 | `order_candidates` par rang seul | T-11 |
| M9 | `find_payable` sans filtre `company_id` | T-24 |
| M10 | ne pas recalculer la note sous verrou (étape 5) | T-17 (`VAT_LIABILITY_NO_LONGER_MATCHES`) |
| M11 | supprimer `grouped_settlements::unlink_group_transaction_in_tx` du registre de l'inventaire | T-29 |

## Dev Notes

### État du code lu (worktree, tête `dcdc94494`)

- **Proposition** (`routes/reconciliation.rs:1216-1782`) : passe 1 transactions `pending` (`limit + 1`) ; passe 2 par
  transaction, selon le signe, `TxDocuments::Supplier` (débit) ou `::Client` (crédit) ; passe 3 contacts ; passe 4
  note et règle ; `order_candidates` en **dernier geste** sur `candidates`. Les candidates `vat_liability` se calculent
  en passe 4, depuis la liste lue **une fois** avant la boucle (après le contrôle du compte, `ba_check`), pour chaque
  transaction CHF non nulle. Ne pas lire `find_payable` pour une page sans transaction.
- **Acceptation** : `accept_once` ouvre une transaction, prend `with_account_lock`, appelle `accept_batch` (lecture du
  lot — vue ouverte —, puis une proposition par point de sauvegarde), puis `recheck_not_provider_locked_in_tx`. Le
  rejeu sur interblocage est dans `post_accept`. ⚠️ La vue du lot est ouverte avant toute proposition : **toute**
  lecture de `vat_returns` du geste est verrouillante (AC-8.3).
- **Règle** (`accept_one_rule`, 4648-5265) : les étapes 1, 1 bis (compte de banque) et le bloc de mappage des refus de
  `create_in_tx` (≈ 5040-5110) sont les deux aides à extraire (C-4-8). Leurs codes et `details` ne changent pas d'un
  octet : les tests de la règle (`reconciliation_rules_e2e.rs`, `reconciliation_e2e.rs`) en sont la preuve.
- **Annulation** (`reconciliation_cancel.rs`) : étapes (1) verrou de la transaction, (2) `classify` verrouillant,
  (3) écriture et exercice `FOR UPDATE` (ligne 793), `ensure_open_in_tx`, (3 bis) `cancel_blocker`, (3 ter)
  attente confirmée, (4) motifs, (5) lien défait (ligne 864), (5 bis) lignes sœurs de prestataire, (6) règlement ou
  contre-passation (ligne 920 ; `Entry` ligne 970), (6 bis) compte clos verrouillé (ligne 985), (7) audit (ligne
  1021). La précision `refine_vat_liability` se place entre (3) et (3 bis) ; `clear_payment_in_tx` entre (6) et
  (6 bis).
- **Ordre des verrous des décomptes** : `vat_returns.rs`, doc de tête. Acceptation : rangs 1, 2, 3 (exercice de la
  date du paiement), 4 ; l'écriture créée ensuite reprend l'exercice déjà tenu et lit `vat_returns` en partagé
  (lignes déjà tenues). Annulation : rangs 3 (étape 3) puis 4 (précision) ; rangs 1 et 2 sautés, jamais inversés.
  Cycles résiduels avec d'autres gestes du lot (une règle du même lot tient un exercice avant la sentinelle d'une
  proposition `vat_liability` suivante) : détectés par InnoDB (1213) et **rejoués** par `post_accept` — même
  traitement que le cycle déjà documenté de `validate_taggable_in_tx` (« Global Lock Order », Pattern 5).
- **Compte de décompte** : `company_invoice_settings::lock_usable_role_account` (`company_invoice_settings.rs:2098`,
  privée) sait lire un rôle imputable du bon type ; tva4b-1 en tire l'aide publique dont dépend l'étape 6 (D-1.3).
  Ne pas en écrire une seconde.

### Ce qui doit être préservé

- Tous les types d'acceptation existants, leurs codes, leurs `details`, l'ordre de `candidates` (AC-6, T-11), le
  masquage de la règle et son rejeu, le contrat de `warnings`.
- Le classement de l'annulation pour les quatre genres existants (codes `invoice_settlement`, `supplier_settlement`,
  `grouped_settlement`, `entry`) et leurs refus ; l'exemption étroite du rang 3 ; le retrait seul d'un virement.
- L'inventaire C-1-18 : aucune autre colonne d'un décompte non brouillon n'est écrite ; aucune ligne de
  `vat_return_lines`.
- `journal_frozen_inventory.rs` : aucun littéral SQL neuf n'écrit `journal_entries` / `journal_entry_lines` (le geste
  passe par `create_in_tx` et `reverse_in_tx`) — le registre ne change pas ; s'il rougit, c'est un écart de la
  story.

### Inventaire de l'AC-16 (relevé au code, à recompter à l'étape 0)

`grep -rn "matched_entry_id = NULL" crates/kesh-db/src crates/kesh-api/src` (hors tests) : trois littéraux —
`reconciliation_cancel.rs:867` (`cancel_in_tx`, étape 5), `reconciliation_cancel.rs:908` (`cancel_in_tx`, étape 5 bis),
`grouped_settlements.rs:2325` (`unlink_group_transaction_in_tx`). `DELETE FROM bank_transactions` : aucun site de
production (un seul, dans un test d'`invoices.rs:5109`) ; la suppression d'un import refuse une transaction
rapprochée (`bank_imports.rs:702`, `is_reconciled`). Clé `bank_transactions.matched_entry_id … ON DELETE SET NULL` :
la suppression de l'écriture est refusée avant (`MatchedBankTransaction`), et la clé `RESTRICT` de `payment_entry_id`
(tva4b-1) la refuserait de toute façon.

### Sécurité

- Multi-société partout (AC-17) ; aucune donnée d'une autre société ne transparaît par un code ou un `details`.
- « Propose, ne crée jamais » : aucune acceptation sans proposition équivalente (étape 5 de l'AC-8) ; aucune
  acceptation automatique ; aucun décompte créé ni modifié hors de `payment_entry_id` et `version`.
- Aucune route neuve, aucun droit neuf.

### Dérogation à la règle de splitting

Modules touchés : `kesh-db` (`vat_liabilities.rs` neuf, `vat_returns.rs` une fonction, `reconciliation_cancel.rs`),
`kesh-reconciliation` (`vat_liability.rs` neuf), `kesh-api` (`reconciliation.rs`, `reconciliation_vat.rs` neuf,
`audit_labels.rs`), `kesh-i18n` (catalogues), `docs/api-external.md` : quatre crates, **un seul domaine métier** (le
rapprochement bancaire, avec sa cible TVA). La story est déjà découpée au kickoff (serveur ici, écran en tva4b-6) et ne
se découpe pas davantage (consigne de l'orchestrateur). Risque accepté : une revue sur un périmètre de trois
dépôts ; atténuation : modules neufs pour l'essentiel, gestes existants appelés et non réécrits. **Découpage
proposé à l'orchestrateur, non appliqué** : tva4b-4a (cible, note et proposition, AC-1 à AC-6) et tva4b-4b
(acceptation, annulation, inventaires, AC-7 à AC-16).

### Dépendances (à recontrôler à la validation et à l'étape 0)

**tva4b-1 — L'écriture de décompte, côté serveur**
- D-1.1 La migration `20261214000001_vat_return_payment.sql` déclare `vat_returns.payment_entry_id BIGINT NULL`,
  clé étrangère vers `journal_entries(id)` `ON DELETE RESTRICT`, **avec un index** utilisable par
  `WHERE company_id = ? AND payment_entry_id = ?` (la clé crée un index sur la colonne ; un index composé
  `(company_id, payment_entry_id)` est préférable — à vérifier au plan, `EXPLAIN`, T-12).
- D-1.2 La migration trie la colonne au garde `journal_entries_modification.rs` (`REFERENCES_TRIEES`) comme possédée
  par la transaction bancaire (« `MatchedBankTransaction` — l'écriture de paiement appartient à sa transaction ;
  `payment_entry_id` la désigne ») et l'ajoute à l'inventaire C-1-18 du doc-comment de `vat_returns.rs` comme colonne
  réservée à tva4b-4 ; l'entité `VatReturnRecord` et `COLONNES` la lisent.
- D-1.3 Une aide **publique** unique qui rend le compte de rôle `VatSettlement` utilisable (actif, imputable, type
  attendu par `VAT_SETTING_ACCOUNT_TYPES`) ou le refus `VAT_SETTLEMENT_ACCOUNT_MISSING` ; tva4b-4 l'appelle, n'en
  écrit pas une seconde. Si son nom diffère, la fiche suit le nom de tva4b-1.
- D-1.4 `DELETE …/settlement` refuse un décompte dont `payment_entry_id` est posé (`409 VAT_SETTLEMENT_PAID`) ; la
  réponse de `GET /vat-returns/{id}` expose `paymentEntryId` (sinon tva4b-4 l'ajoute, AC-15).
- D-1.5 Le `.keshbackup` et l'import emportent la colonne (tables entières) ; une sauvegarde antérieure la laisse NULL.

**tva4b-3 — Référence RF et montant à payer, côté serveur**
- D-3.1 `rf_reference` est stockée **normalisée** (sans espaces, majuscules, contrôle ISO 11649 réussi) et
  `amount_due` signée (dû positif, remboursement négatif), au centime.
- D-3.2 `PUT …/payment` est admis sur un décompte non brouillon (au moins `filed` ; `reopened` et `superseded` selon
  sa fiche — la proposition ne voit que ce qui a été confirmé) et prend la ligne `vat_returns` `FOR UPDATE` dans
  l'ordre du dépôt (sentinelle, `vat_years`, versions) : l'acceptation et la confirmation se sérialisent sur elle.
- D-3.3 `PUT …/payment` refuse un décompte payé (`409 VAT_RETURN_PAID`, Q-0-2) et incrémente `version`.

**tva4b-6 — Le rapprochement et l'écriture de décompte à l'écran**
- D-6.1 Affiche la candidate `vat_liability` (libellé du décompte visé, référence, montant, écart, `referenceMatched`),
  l'accepte par `{ type: "vat_liability", bankTransactionId, target }`, libelle les **codes neufs** de `failed[]`
  (`VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_LIABILITY_NO_LONGER_MATCHES`, et ceux de l'epic :
  `VAT_RETURN_NOT_FOUND`, `VAT_RETURN_NOT_FILED`, `VAT_RETURN_PAID`, `VAT_SETTLEMENT_ACCOUNT_MISSING`) dans
  `failed-proposal-label.ts` et son test (décompte des codes recompté), et la confirmation d'annulation du genre
  `vat_liability`.
- D-6.2 Écrit le chapitre du manuel FR et prend les captures.

**tva4b-5** (écran du décompte) : lit `paymentEntryId` pour l'état « payé » ; aucune attente de tva4b-4 au-delà.

**Epic 84** (fait foi) : tables et statuts (84-1), ordre des verrous et inventaire C-1-18 (`vat_returns.rs`), gel
(84-2 : `VAT_PERIOD_FILED` ne vise que les lignes codées — à recontrôler au code, T-21), `404 VAT_RETURN_NOT_FOUND`
(C-0-10), rectificatif et concordance (84-4a, 84-5 : versions `superseded` et `annual`, période 0).

**Epic 83** : aucune interaction ; l'écriture de paiement ne touche aucun compte de TVA due ni d'impôt préalable (la
concordance ne la voit pas).

**Epic 86** (TDFN, forfait) : aucune ; le paiement ne dépend pas de la méthode (un décompte TDFN déposé et confirmé se
paie de même ; C-4-11).

**Epic 87** (acomptes) : ajoute `VatLiabilityTarget::Instalment { vat_instalment_id }`, la valeur JSON
`"vat_instalment"`, ses faits d'affichage (`PayableFacts::Instalment`), ses noms d'audit, et un bras dans chacune des
cinq fonctions de l'AC-1 (table `vat_instalments`, colonnes `rf_reference`, `amount`, `payment_entry_id`) ; son
inventaire d'écrivains s'ajoute à l'AC-16 (a). Aucune route, aucun type d'acceptation, aucun genre d'annulation neuf :
`VatLiability { target }` couvre l'acompte. Son verrou suit l'ordre que l'Epic 87 fixera pour `vat_instalments`
(`lock_payable_in_tx` le porte).

**Epic 88** (gels) : l'écriture passe par `create_in_tx`, sa contre-passation par `reverse_in_tx` — les deux
appliquent les gels (`edit_permission` et gardes du dépôt) ; aucun geste ne les contourne.

### Project Structure Notes

- Fichiers neufs : `crates/kesh-db/src/repositories/vat_liabilities.rs`,
  `crates/kesh-reconciliation/src/vat_liability.rs`, `crates/kesh-api/src/routes/reconciliation_vat.rs`,
  `crates/kesh-db/tests/vat_liabilities_repository.rs`, `crates/kesh-api/tests/reconciliation_vat_liability_e2e.rs`,
  `crates/kesh-api/tests/vat_payment_inventory.rs`.
- Fichiers modifiés : `crates/kesh-db/src/repositories/{mod.rs, vat_returns.rs, reconciliation_cancel.rs}`,
  `crates/kesh-reconciliation/src/{lib.rs, matching.rs}` (visibilité de `supplier_normalize`),
  `crates/kesh-api/src/routes/{mod.rs, reconciliation.rs}`, `crates/kesh-api/src/audit_labels.rs`,
  `crates/kesh-api/tests/bank_account_closed_inventory.rs` (raison d'une entrée),
  `crates/kesh-i18n/locales/*/messages.ftl`, `frontend/src/lib/shared/i18n-keys.test.ts` (compteur, si concerné),
  `docs/api-external.md`.
- Aucun fichier de migration, aucun PDF, pas de `CHANGELOG.md` (notes ci-dessous).

### References

- Conception : `conception-finale.md` § 0 (principes 5, 6), § 6.1, § 6.2, **§ 6.3**, § 7.2 ; `droit-tva.md` § 6.
- Fichier d'epic : noms partagés (routes, refus, audit, propriété), ligne tva4b-4, interfaces Epic 87.
- Registre : C-0-2, C-0-9, Q-0-2, Q-0-3, Q-0-4 ; registre de l'Epic 84 : C-0-3, C-0-9, C-0-10, C-0-11, C-1-18.
- Code : `crates/kesh-reconciliation/src/{matching.rs, manual.rs}` ; `crates/kesh-api/src/routes/reconciliation.rs`
  (lignes citées) ; `crates/kesh-db/src/repositories/{reconciliation.rs, reconciliation_cancel.rs, vat_returns.rs,
  company_invoice_settings.rs, grouped_settlements.rs, bank_imports.rs}` ; `crates/kesh-api/tests/
  {bank_account_closed_inventory.rs, journal_frozen_inventory.rs}` ; `crates/kesh-db/tests/
  journal_entries_modification.rs`.
- `CLAUDE.md` : § Pattern batch — FailedProposal per-proposal ; § Un appariement automatique propose, il ne crée
  jamais ; § Migration breaking policy (aucune migration ici) ; § Test Locally First (exception `kesh-db`) ;
  § Inventorier les sites non résolus.

## Notes de version

- **Payer le décompte de TVA par le rapprochement bancaire.** Le débit qui paie l'AFC — ou le crédit qui rembourse un
  décompte — est désormais **proposé** au rapprochement avec le décompte déposé qu'il vise, reconnu par la référence
  RF et le montant confirmés. L'accepter passe l'écriture banque ↔ compte de décompte TVA et marque le décompte payé ;
  annuler le rapprochement défait les deux. Un montant différent est proposé avec un score plus bas et l'écart est
  signalé ; rien n'est jamais rapproché d'office.
- **API** : candidate `candidateType: "vat_liability"` (objet `vatLiability`), proposition d'acceptation `type:
  "vat_liability"` avec `target: { kind: "vat_return", id }`, genre d'annulation `kind: "vat_liability"`, refus neufs
  dans `failed[]` (`VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_LIABILITY_NO_LONGER_MATCHES`, et ceux de
  l'epic). Valeurs ajoutées seulement ; un client qui énumérait ces champs rencontrera une valeur neuve. Audit
  `vat_return.paid` et `vat_return.payment_cancelled`.

## Choix autonomes et questions produit

### Choix

- **C-4-1** — **Statuts payables** : `filed`, `reopened` et `superseded` (tout décompte déposé), pourvu que la
  référence et le montant soient confirmés et le décompte non payé. Motif : le paiement d'une version peut arriver
  après sa réouverture ou après le dépôt de son rectificatif ; sa référence reste celle de l'AFC. Alternative :
  `filed` seul (un paiement tardif d'une version remplacée ne serait plus proposé). Réversible (un filtre). Voir Q-4-1.
- **C-4-2** — **Pondérations propres** : référence 0,60, montant 0,40, contact 0 (au lieu de 0,40 / 0,50 / 0,10 des
  factures). Motif : la référence RF désigne le décompte bien mieux que le montant, et Q-0-3 veut qu'un montant
  différent garde un score plus bas que la paire complète ; un montant seul doit peser moins qu'une référence seule.
  `MatchScore` réemployé tel quel (mêmes champs). Alternative : poids des factures (le montant seul 0,50 passerait
  devant la référence seule 0,40). Réversible (constantes nommées).
- **C-4-3** — **Référence binaire, contenance à partir de 9 caractères** : égalité normalisée sur les champs
  structurés ; contenance (dans ceux-ci et dans le texte) seulement pour une référence d'au moins 9 caractères. Motif :
  le texte libre peut contenir par hasard une référence très courte ; celles de l'AFC sont longues. Jamais de
  préfixe (comme C-30-1-12). Alternative : contenance sans seuil (faux rattachement possible), égalité seule (manque
  la référence écrite dans le texte). Réversible.
- **C-4-4** — **Montant seul proposé** (score 0,40, `referenceMatched: false`). Motif : un paiement saisi sans
  référence reste le plus souvent le paiement de la TVA ; l'utilisateur confirme. Alternative : exiger la référence
  (le paiement sans référence ne serait proposé nulle part). Réversible. Voir Q-4-2.
- **C-4-5** — **Aucun masquage neuf de la règle** : la candidate `vat_liability` passe devant la règle par son rang ;
  le rejeu du masquage à l'acceptation d'une règle reste inchangé. Motif : ne pas changer le contrat de l'acceptation
  d'une règle (une acceptation qui réussit aujourd'hui serait refusée). Alternative : masquer la règle comme une
  facture candidate (changement de contrat). Réversible.
- **C-4-6** — **Départage** : à score égal, `period_end` croissant, `revision`, identifiant — le décompte le plus
  ancien d'abord (patron de l'ordre d'imputation, art. 87 CO, sans en reprendre le fondement). Sans effet légal.
- **C-4-7** — **Libellé dans la langue comptable**, lue une fois par requête et seulement si le lot contient une
  proposition `vat_liability` (patron C-e341-11). Alternative : libellé français en dur comme celui de la règle.
- **C-4-8** — **Aides extraites de `accept_one_rule`** (compte de banque actif ; mappage des refus de
  `create_in_tx`), appelées par la règle et par le paiement de TVA, sans changer un code ni un `details` de la règle.
  Motif : DRY ; le bloc de mappage est déjà dupliqué à trois sites (doc des constructeurs). Alternative : recopier
  (deux copies divergent).
- **C-4-9** — **Borne de lecture** de `find_payable` : 200 cibles, les plus récentes. Angle mort : une cible plus
  ancienne au-delà de la borne n'est pas proposée (acceptation directe possible par l'API ; complément par écriture
  ordinaire). Réversible.
- **C-4-10** — **Trois codes neufs**, non prévus par le fichier d'epic, qui le permet en le disant :
  `VAT_PAYMENT_NOT_CONFIRMED` (référence ou montant non confirmés), `VAT_RETURN_NOTHING_DUE` (montant confirmé nul),
  `VAT_LIABILITY_NO_LONGER_MATCHES` (la note recalculée sous verrou est nulle). Codes de `failed[]` seulement (aucun
  refus HTTP neuf).
- **C-4-11** — **La méthode n'entre pas en jeu** : un décompte TDFN ou forfaitaire déposé et confirmé se paie comme un
  décompte effectif ; `VAT_SETTLEMENT_METHOD_NOT_SERVED` ne vise que l'écriture de décompte (tva4b-1).
- **C-4-12** — **Genre d'annulation neuf** `VatLiability { target }` plutôt qu'un drapeau sur `Entry` : le `match`
  exhaustif force chaque site à décider ; code `vat_liability` additif. Alternative : `Entry` et une lecture à part
  (un site oublié laisserait un paiement orphelin, en silence).
- **C-4-13** — **Précision du genre après le verrou de l'exercice** (AC-13), non dans `classify` : tient l'ordre des
  verrous des décomptes (exercice avant `vat_returns`). Coût : un verrou d'intervalle sur l'index de
  `payment_entry_id` lors de l'annulation d'une écriture propre récente.

### Questions produit

- **Q-4-1** — Un décompte **remplacé** (`superseded`) reste-t-il proposable au paiement ? Tranché **oui** (C-4-1) :
  Kesh propose, l'utilisateur confirme ; la suite (complément, remboursement) passe par les écritures ordinaires. À
  confirmer par le décideur TVA.
- **Q-4-2** — Le **montant seul**, sans référence, suffit-il à proposer ? Tranché **oui**, au score le plus bas et
  signalé `referenceMatched: false` (C-4-4).
- **Q-4-3** — **Paiement groupé** de plusieurs décomptes (ou d'un décompte et d'un acompte) par un seul débit : non
  proposé (Q-0-3) ; issue à ouvrir si le besoin se présente. L'interface générique (AC-1) ne l'interdit pas : un
  « groupe » de cibles serait une sorte de proposition à part, sur le patron `invoice_group`.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
