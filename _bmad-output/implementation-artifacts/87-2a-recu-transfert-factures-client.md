# Story 87-2a : Reçu — transfert au règlement des factures client

Status: drafted

Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7, story 7.2 de la conception, côté client ; le côté
fournisseur est 87-2b, qui réemploie le module de calcul de cette fiche, C-0-5). Aucune issue. **Aucune migration.**
Dépend de 87-1a (pièces écrites en rôles différés) et de l'Epic 85 (85-1, 85-4a, 85-5 : voir § Dépendances — le
fichier d'epic cite « 85-4 » pour la ventilation des soldes par code ; dans l'Epic 85 tel qu'il est découpé, c'est
**85-5**).

## Story

En tant que **comptable d'une société qui décompte selon les contre-prestations reçues**,
je veux **que chaque encaissement d'une facture écrite en rôles différés transfère, dans son écriture même, la part
de TVA de chaque code du compte différé vers le compte de TVA due, au prorata du montant réglé, et que le dernier
règlement solde exactement le différé de la facture**,
afin que **le décompte de la période de l'encaissement compte la TVA née du paiement (art. 39 al. 2 LTVA), tirée du
seul grand livre, quel que soit le chemin par lequel la facture est réglée, soldée ou dé-réglée**.

## Contexte

### Ce que dit la source (recopié ; la fiche fait foi)

- Conception § 1.5 : « à chaque règlement, Kesh écrit, dans l'écriture même du règlement, un transfert du compte
  différé vers le compte de TVA, par code, **au prorata** du montant réglé. Ces lignes sont en rôle `tax`, avec
  `vat_base_amount`, et c'est elles que le formulaire compte. La même règle vaut pour les soldes (escompte, perte) et
  pour les factures fournisseur » ; « une écriture de caisse ou de banque (vente au comptant, import de prestataire)
  est datée du paiement : elle reste en rôles ordinaires » (hors de cette story : elle ne passe par aucun règlement de
  facture).
- Conception § 11, risque 6 : « les comptes différés et le prorata à chaque règlement touchent les chemins de
  règlement, de solde, de lot de paiement et d'annulation de rapprochement. L'arrondi du prorata se règle au dernier
  règlement : le solde du compte différé de la facture revient à zéro. »
- Droit (`droit-tva.md` § 2) : en reçu, « la TVA naît du règlement. Il faut donc **ventiler chaque encaissement par
  code TVA** ».
- Registre de l'epic : C-0-4 (code sans impôt : reclassement de la base réglée `base_deferred` → `base`, même compte,
  même code), C-0-5 (un seul module pur de `kesh-core`), C-0-6 (pas de transfert pour une pièce écrite en convenu).

### Ce qu'est le code aujourd'hui (lu au worktree, `061a2389e`)

**Les créateurs de règlement client — ensemble clos, tenu par un test lexical.** `crates/kesh-db/tests/
letterings_lexical.rs:361` (`invoice_settlement_writers_stay_in_their_module_and_sync`) impose que tout `INSERT` et
`DELETE` de `invoice_settlements` vive dans `invoice_settlements.rs` / `invoice_settlements_write.rs` (un `INSERT`,
`invoice_settlements.rs:560` ; deux `DELETE`, `invoice_settlements_write.rs:1039` et `:1214`), et nomme les **quatre**
fonctions qui appellent `invoice_settlements::create_in_tx(` (`:404-413`) :

| # | Fonction | Lignes de l'écriture | Création de l'écriture | Ligne `invoice_settlements` |
|---|---|---|---|---|
| S1 | `invoice_settlements_write::settle_invoice` (encaissement manuel, virement ou compte interne) | `invoice_settlements::settlement_journal_lines` (`invoice_settlements.rs:309`), appelée `invoice_settlements_write.rs:432` | `:421` | `:448` |
| S2 | `invoice_settlements_write::write_off_invoice` (solde du reste : escompte, frais, perte, arrondi) | `invoice_settlements::write_off_journal_lines` (`invoice_settlements.rs:396`), appelée `:816` ; parts de TVA `write_off_vat_shares` (`kesh-core/src/accounting/vat.rs:227`), `:736` | `:805` | `:833` |
| S3 | `routes/reconciliation.rs::accept_one_invoice` (rapprochement d'une transaction et d'une facture) | `settlement_journal_lines`, `reconciliation.rs:3408` | `:3447` | `:3475` |
| S4 | `grouped_settlements::settle_client_inner` (règlement groupé, `grouped_settlements.rs:626`) | construites sur place, `:817-868` (banque, une créance par facture, frais, arrondi, écart) | `create_group_entry`, `:869` | `:904` (une par facture) |

Le seul autre `INSERT INTO invoice_settlements` du dépôt est dans un `mod tests` (`invoices.rs:4915`).

**Les annulations — toutes par contre-passation.** `cancel_settlement_in_tx` (`invoice_settlements_write.rs:1090`,
contre-passation `reverse_owned_in_tx`, autorité `ClientSettlement`) sert la route d'annulation d'un règlement ou d'un
solde (`routes/invoices.rs:1659`) et le dé-rapprochement d'une facture seule (`reconciliation_cancel::cancel_in_tx`,
`reconciliation_cancel.rs:739`, appel `:936`) ; `grouped_settlements::cancel_in_tx` (`grouped_settlements.rs:1938`,
appelé `reconciliation_cancel.rs:764`) défait un groupe entier. La contre-passation **recopie les attributs TVA** de
chaque ligne (`journal_entries.rs:4637` `reverse_in_tx_inner` : lecture `vat_code_id, vat_role, vat_group,
vat_base_amount` ~l. 4752, recopie ~l. 4814-4834) et n'est pas contrôlée (C-4-10, `controle_tva_requis`,
`kesh-core/src/accounting/vat_lines.rs:438`).

**Ce que le grand livre sait déjà faire.**
- Rôles `base_deferred`, `tax_deferred` déclarés (`vat_lines.rs:52-81`) ; `vat_base_amount` admis sur `tax` **et**
  `tax_deferred` (`chk_jel_vat_base_amount`, `test-schema/0001_schema_squash.sql:1012`).
- **Rang 6 aujourd'hui** (`vat_lines.rs:~545-575`) : une ligne `tax`/`tax_deferred` d'un code `CH` n'est admise que
  sur `VatPayable`/`VatRecoverable` — « les comptes différés restant à TVA-7 ». **87-1a** l'élargit (`tax_deferred`
  sur `VatPayableDeferred`/`VatRecoverableDeferred`, `tax` hors comptes différés) ; cette fiche en dépend.
- Le formulaire ignore tout rôle différé (`vat_form.rs:974`, `:1207`, `:1534`) et compte une ligne `tax` à base
  déclarée, signée par son côté (`vat_form.rs:~1683-1686`, C-1-6 de l'Epic 83) : crédit → 200 et 3xx positifs.
- Les gels de la création d'écriture : une écriture **codée** datée d'une période de TVA déposée est refusée `409
  VAT_PERIOD_FILED` dans `journal_entries::create_in_tx` (étape 1-tva, `journal_entries.rs:~870-896`) ; le
  rapprochement le rend en `failed[]` (`routes/reconciliation.rs:709-722`), le groupe aussi
  (`grouped_settlements.rs:1353`, `routes/reconciliation_group.rs:541`).
- **Propriété des écritures** (`journal_entries::document_owners`, `:3680`) : l'écriture d'un règlement est possédée
  (`DocumentKind::Settlement`, ou `BankTransaction` si rapprochée) — ni `PUT`, ni suppression, ni lettrage manuel (R5),
  ni contre-passation hors des chemins d'annulation ; **ses attributs de TVA se recodent** (geste « attributs de
  ligne », `line_attributes.rs:35-40`, Epic 82).
- **Prorata existant (DRY)** : `write_off_vat_shares` (`vat.rs:227-258`) calcule `amount × part / total_ttc` arrondi
  au centime par `Money::round_to_centimes`. 85-5 le réécrit par code. Le module neuf réemploie la même formule
  (C-2a-6).
- **Lecteurs positionnels des écritures de règlement** : `grouped_settlements::difference_account_of`
  (`grouped_settlements.rs:1561-1615`) lit le compte d'écart **par sa place** (banque, créances, frais, arrondi,
  écart) ; l'attribution ligne → facture d'un groupe se fait par la position (`:886-899`). Toute ligne ajoutée vient
  **après** les lignes existantes (AC-9).

## Acceptance Criteria

### A. Le calcul pur (`kesh-core`, un seul module)

1. **AC-1 — Module `crates/kesh-core/src/accounting/vat_transfert.rs`** (tests dans `vat_transfert_tests.rs`, patron
   `vat_recoding_tests.rs`), sans I/O, réemployé par tous les chemins de règlement client (cette fiche), fournisseur
   (87-2b), et par la transition et la concordance (87-3a). Types (noms définitifs fixés par le développement, écrits
   au Change Log s'ils changent) :
   - `Cote { Vente, Achat }` — le sens des soldes : en vente, un reste différé est **créditeur** ; en achat,
     **débiteur**. Tous les montants du module sont exprimés **positifs dans le sens du côté**.
   - `ResteImpose { code_id, compte_differe_id, impot: Decimal, base: Decimal }` — pour un code qui porte de l'impôt
     différé dans la pièce : impôt restant sur le compte différé, base restante.
   - `ResteSansImpot { code_id, compte_id, base: Decimal }` — pour un code sans ligne `tax_deferred` dans la pièce
     (exonéré, exclu, hors champ, taux nul, et la TDFN combinée au reçu de l'Epic 86) : base `base_deferred` restante,
     par compte de base (C-0-4).
   - `Issue { Encaissee, Eteinte }` — `Encaissee` : la part devient de la TVA née (transfert vers le compte de TVA) ;
     `Eteinte` : la part ne naîtra jamais (escompte, perte sur débiteur : le différé s'éteint, rien n'est déclaré).
   - `EntreeTransfert { cote, imposes: Vec<ResteImpose>, sans_impot: Vec<ResteSansImpot>, regle: Decimal, du_avant:
     Decimal, issue }`, `Transfert { parts_imposees: Vec<PartImposee>, parts_sans_impot: Vec<PartSansImpot> }`,
     `PartImposee { code_id, compte_differe_id, impot, base }`, `PartSansImpot { code_id, compte_id, base }`.
   - `fn calculer_transfert(e: &EntreeTransfert) -> Result<Transfert, IncoherenceDiffere>`.
   Le module s'appelle **`vat_transfert`**, distinct du module `vat_received` de 87-1a (mode de l'année, rôles
   différés, choix du compte différé) : voir C-2a-10. Les fiches 87-2b et 87-3a suivent ce nom.
2. **AC-2 — Le prorata, sur le reste.** `dernier = (regle == du_avant)`. Pour chaque grandeur `R` (impôt et base d'un
   code imposé, base d'un code sans impôt) : si `dernier`, la part vaut **`R` exactement** ; sinon `part =
   arrondi_centime(R × regle / du_avant)`, **bornée à `R − 0.01`** (et à zéro si `R ≤ 0.01`) — un règlement qui n'est
   pas le dernier laisse toujours au moins un centime sur chaque grandeur non nulle, pour que le dernier ait de quoi
   écrire une ligne de TVA et sa base (C-2a-2). Pour un code imposé, si la part d'impôt **ou** la part de base arrondit
   à zéro avant le dernier règlement, les deux valent zéro (aucune ligne ; la part reste dans le différé). Une part
   nulle n'est pas rendue. Préconditions (sinon `IncoherenceDiffere::Entree`, que l'appelant traduit en
   `DbError::Invariant`) : `0 < regle ≤ du_avant`.
   *Motif* : le prorata « du montant réglé sur le montant de la pièce » de la conception est appliqué au **reste** —
   `R × réglé / reste dû`. En arithmétique exacte, c'est la même part que `différé initial × réglé / TTC` (le reste
   différé et le reste dû décroissent proportionnellement, annulation, transition de 87-3a ou règlement partiel
   compris) ; **à l'arrondi près, il diffère** : le prorata du reste corrige à chaque règlement l'arrondi du
   précédent (exemple chiffré à l'AC de test, M2), ne dépend que de l'état courant du grand livre, et le dernier
   règlement solde le différé par construction (risque 6). Choix C-2a-1.
3. **AC-3 — Issue.** `Encaissee` : parts imposées et parts sans impôt calculées par l'AC-2. `Eteinte` (toujours un
   dernier règlement : `regle == du_avant`, sinon `IncoherenceDiffere::Entree`) : parts imposées `= R` (impôt et base),
   **aucune** part sans impôt (une base exonérée jamais reçue ne se déclare pas ; elle reste en `base_deferred`, que le
   formulaire ignore).
4. **AC-4 — Incohérences du différé (refus de certitude).** `calculer_transfert` rend
   `IncoherenceDiffere::Reste { code_id, impot, base, motif }` quand il ne peut pas écrire un transfert juste :
   `impot < 0` ou `base < 0` (reste de sens contraire au côté) ; au **dernier** règlement d'un code imposé, `impot ≠ 0`
   et `base = 0`, ou `impot = 0` et `base ≠ 0`. Le dépôt la traduit en `409 VAT_DEFERRED_BALANCE_INCONSISTENT`
   (AC-12). Ces états ne naissent pas des chemins de Kesh ; ils naissent d'un recodage manuel des lignes différées
   (Epic 82) ou de données anciennes.
5. **AC-5 — DRY du prorata.** La formule `arrondi_centime(valeur × montant / total)` est extraite en **une** fonction
   (`vat::prorata_au_centime(valeur, montant, total) -> Decimal`, arrondi `Money::round_to_centimes`) que
   `write_off_vat_shares` (dans sa forme 85-5, par code) et `calculer_transfert` appellent. Test : mêmes résultats que
   l'ancienne formule sur les cas existants de `vat.rs:470-545`.

### B. Ce que Kesh lit au grand livre (`kesh-db`)

6. **AC-6 — Le reste différé d'une facture**, fonction `vat_transfert::restes_de_la_piece_in_tx(tx, company_id,
   PieceRef) -> RestesDifferes` (module neuf `crates/kesh-db/src/repositories/vat_transfert.rs` ; `PieceRef {
   Invoice(id), SupplierInvoice(id) }`, le second servi par 87-2b ; cette story n'en sert que le premier) : somme, **par
   code**, des lignes de rôle **différé** des seules écritures **que la facture possède** :
   - son écriture de vente (`invoices.journal_entry_id`) ;
   - l'écriture de son avoir émis (`credit_notes.journal_entry_id`, `status = 'issued'`) ;
   - les écritures de ses règlements **en cours** (`invoice_settlements.journal_entry_id` de la facture) — un
     règlement annulé a perdu sa ligne `invoice_settlements` : ni lui ni sa contre-passation ne comptent, ils
     s'annulent ;
   - les **sources supplémentaires** de 87-3a (écritures de transition de la pièce et leurs contre-passations),
     derrière un point d'entrée nommé `sources_de_transition(tx, company_id, PieceRef) -> Vec<i64>` que cette story
     crée et qui rend une liste vide (87-3a le remplit ; C-2a-4).
   Règles de somme (côté `Vente`, crédit positif) : impôt restant d'un code = `Σ (crédit − débit)` de ses lignes
   `tax_deferred` ; base restante d'un code imposé = `Σ (crédit − débit)` de ses lignes `base_deferred` `−` `Σ` des
   bases déclarées de ses lignes `tax_deferred` signées par leur côté (débit `+b`, crédit `−b`) ; un code **sans**
   aucune ligne `tax_deferred` dans ces écritures est « sans impôt » : base restante par compte `= Σ (crédit − débit)`
   de ses lignes `base_deferred`. Le compte différé d'un code imposé est celui de ses lignes `tax_deferred` ; **deux
   comptes différés pour un même code** → `VAT_DEFERRED_BALANCE_INCONSISTENT` (motif `several_deferred_accounts`).
   Toutes les lectures bornées par `je.company_id` (multi-société).
   ⛔ **Garde d'invariant** : une écriture de règlement de la facture qui porte **plusieurs** lignes
   `invoice_settlements` (règlement groupé) → `DbError::Invariant`. Elle est inatteignable : un groupe solde chacune
   de ses factures (`grouped_settlements.rs:925-933`), le reste d'une facture n'est donc jamais calculé après un
   groupe, et un groupe ne se défait qu'en entier (C-43-6), lignes retirées.
7. **AC-7 — Pièce en convenu (C-0-6).** Une facture dont ces écritures ne portent **aucune** ligne différée a des
   restes vides : aucun transfert, aucune lecture de plus (en particulier, ni compte de TVA due ni réglage TVA lus), et
   l'écriture du règlement est **identique** à celle d'avant la story (test de non-régression sur S1-S4 : mêmes lignes,
   même audit). Le mode de l'année du règlement n'est **pas** lu : c'est le grand livre de la pièce qui décide.

### C. Les lignes écrites, chemin par chemin

8. **AC-8 — Forme des lignes** (fonction de `kesh-db/src/repositories/vat_transfert.rs`,
   `lignes_de_transfert(transfert, cote, compte_tva_id, premier_groupe) -> (Vec<NewJournalEntryLine>, i16)`), en
   vente :
   - part imposée `Encaissee` : `D compte différé` (`tax_deferred`, code, groupe `g`, `baseAmount = part.base`) / `C
     compte de TVA due` (`tax`, même code, même groupe `g`, `baseAmount = part.base`), montants `part.impot` ;
   - part sans impôt (`Encaissee`) : `D compte de base` (`base_deferred`, code, groupe `g'`) / `C même compte` (`base`,
     même code, même groupe `g'`), montants `part.base` ;
   - part imposée `Eteinte` : `D compte différé` (`tax_deferred`, code, groupe, `baseAmount = part.base`) seule — sa
     contrepartie est le compte de la nature du solde (AC-11) ;
   - groupes numérotés à partir de `premier_groupe`, un par part, ≤ 999 (`chk_jel_vat_group`) ; au-delà →
     `DbError::Invariant` (inatteignable : 50 factures au plus par groupe, C-43-7, et quelques codes par facture —
     testé à 50 × 3) ; `project_id: None`, `foreign: None`.
   Ces lignes passent les contrôles de l'Epic 81 tels qu'élargis par 87-1a (rang 6 : `tax_deferred` sur le compte
   différé, `tax` sur le compte de TVA due ; rang 9 : un code par groupe ; rang 10 : chaque ligne `tax`/`tax_deferred`
   porte sa base déclarée ; rang 3 et 5 : voir les angles morts A-1 et A-2).
9. **AC-9 — Place des lignes** : les lignes de transfert sont **ajoutées à la fin** des lignes de l'écriture, après
   l'écart, l'arrondi et les frais — `difference_account_of` et l'attribution ligne → facture d'un groupe lisent par
   position (`grouped_settlements.rs:886-899`, `:1607-1614`) et ne doivent pas changer. Test : un groupe en reçu avec
   frais, arrondi et écart rend le bon compte d'écart.
10. **AC-10 — Le compte de TVA due** des lignes `Encaissee` est relu **au moment du règlement**, par un accesseur
    **que cette story fournit** : `company_invoice_settings::vat_account_for_transfer(conn, company_id, role:
    DesignatedRole)`, fonction **unique, paramétrée par le rôle désigné** (`DesignatedRole::VatPayable` ici,
    `DesignatedRole::VatRecoverable` pour 87-2b, qui l'emploie sans en écrire une seconde ; C-2a-11). ⚠️ L'accesseur
    d'aujourd'hui, `vat_payable_account_for_write` (`company_invoice_settings.rs:899`), est **supprimé par 85-1**
    (sa tâche T4 : le solde n'en a plus d'appelant) : l'étape 0 constate s'il existe encore ; s'il a disparu, la
    fonction se **réécrit** sur son modèle (mêmes refus, dans l'ordre : réglage vide, compte absent ou archivé →
    `ConfigurationRequired` ; type contraire à celui du réglage → `DesignatedAccountsWrongType` ; non imputable →
    `ConfigurationRequired`), sinon elle le **généralise**. **Verrou partagé** (`LOCK IN SHARE MODE`, comme la
    validation, 15-5d) et non `FOR UPDATE` : le règlement est un geste fréquent (S1, S3, S4), et `FOR UPDATE` sur le
    compte de TVA due sérialiserait tous les règlements de la société sur une même ligne. Lu **une fois** par écriture
    (pour S4, une fois pour tout le groupe), et seulement si une part `Encaissee` imposée existe ; égal à la créance →
    `refuse_if_claim_account`, rôle `VatPayable` (patron du solde, `invoice_settlements_write.rs:789-803` ; la variante
    `GapAccountRole::VatPayable` est à vérifier à l'étape 0, 85-1 pouvant en retirer l'appel). Le compte **différé**,
    lui, n'est jamais choisi : il est celui des lignes différées de la pièce (AC-6), comme la créance se lit sur
    l'écriture de vente (Story 15-6a) ; s'il a été archivé depuis, la création de l'écriture le refuse
    (`INACTIVE_OR_INVALID_ACCOUNTS`) — refus existant, écrit au manuel.
11. **AC-11 — Chemin par chemin** (le calcul est fait **dans la transaction**, sous le verrou de la facture que chaque
    chemin prend déjà, **avant** `journal_entries::create_in_tx`, sur `du_avant` lu sous ce verrou) :
    - **S1 `settle_invoice`** : `regle = settled_amount` (le montant porté au crédit de la créance — le reste brut
      quand le paiement solde avec un écart d'arrondi), `du_avant` = le reste dû lu à l'étape de contrôle du
      trop-perçu, `Issue::Encaissee` ; lignes ajoutées à `settlement_journal_lines` (paramètre neuf, ou concaténation
      par l'appelant — au choix du développement, une seule forme pour S1 et S3).
    - **S3 `accept_one_invoice`** : idem, `regle` = le montant réglé que rend `classify_payment`
      (`reconciliation.rs:~3267`), `du_avant` = `due_before` (`:~3245`) ; les refus deviennent des `FailedProposal`
      (AC-12).
    - **S4 `settle_client_inner`** : chaque membre est soldé en entier (`raw_due`) : `regle = du_avant = raw_due`,
      `Issue::Encaissee`, transfert = le reste exact de chaque facture ; groupes numérotés à la suite d'un membre à
      l'autre ; lignes après l'écart (AC-9). L'écart du groupe (moins ou trop reçu) ne corrige pas la TVA, comme en
      convenu (C-2a-5).
    - **S2 `write_off_invoice`** (toujours le dernier : il solde le reste exact) :
      - natures qui corrigent la TVA (`SettlementWriteOffNature::corrects_vat` — escompte, perte) : `Issue::Eteinte` ;
        l'écriture devient `D nature (montant − Σ impôt éteint)`, `D compte différé` par code (AC-8), `C créance`,
        fraction de centime comme aujourd'hui (`write_off_journal_lines`) ; **pas** de ligne sur le compte de TVA due,
        **pas** de lecture du compte de TVA due ; la ventilation figée `write_off_vat` (forme **additive** de 85-5 : le tableau
        d'avant, une clé facultative `vatCodeId` en plus, C-5-3 de 85-5 — pas d'objet versionné) porte, par code,
        l'impôt et la base éteints (`vatCodeId`, `ratePercent` = taux instantané de la ligne de facture du code,
        `baseHt`, `vatAmount`) ; ⛔ le chemin 85-5 (lignes `tax` sur le compte de TVA de la vente) n'est **pas** pris
        pour une pièce différée : son compte de TVA serait le compte différé, où une ligne `tax` est refusée (rang 6) ;
      - pièce **transitionnée reçu → convenu** (écriture de vente à lignes différées, reste nul) : escompte et perte
        corrigent la TVA sur le compte de TVA due des réglages — règle de choix écrite par 87-3a (AC-10), branchée dans
        ce même chemin S2 ;
      - natures qui ne corrigent pas la TVA (frais bancaires, reste d'arrondi) : `Issue::Encaissee` — la créance est
        réputée reçue en entier, comme en convenu la TVA n'est pas corrigée ; `write_off_vat` reste vide ; lignes de
        transfert ajoutées.
    - **Annulations** (`cancel_settlement_in_tx`, `grouped_settlements::cancel_in_tx`, dé-rapprochement) : **aucun
      code neuf** — la contre-passation recopie les lignes de transfert, codes, groupes et bases déclarées (transfert
      inversé), datée selon `CancellationDating` (l'écriture d'origine, `OriginDate`) ; une période déposée la refuse
      `VAT_PERIOD_FILED` comme toute contre-passation codée. Tests prescrits (AC-15) : chaque chemin d'annulation
      ramène le reste différé de la facture à sa valeur d'avant le règlement.
12. **AC-12 — Refus et leur forme.**
    - `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, `details { invoiceId, vatCodeId, vatCode, taxRemaining, baseRemaining, reason }`
      (`vatCode` : le code lisible, lu par le dépôt avec les lignes — le mappage de `errors.rs` n'a pas accès à la base,
      et le message de l'AC-18 le nomme)
      (`reason` ∈ `negative_remaining`, `tax_without_base`, `base_without_tax`, `several_deferred_accounts`) —
      variante `DbError::VatDeferredBalanceInconsistent` (`crates/kesh-db/src/errors.rs`), code stable dans le
      mappage de `kesh-api/src/errors.rs` ; aux routes S1 et S2 en erreur HTTP ; en S3, `FailedProposal` du lot
      (`error_code` constant, `details` ci-dessus, `200`), jamais une erreur de la requête (§ Pattern batch) ; en S4,
      variante `GroupRefusal::VatDeferredBalanceInconsistent { piece, … }` traduite comme les autres refus du groupe
      (`routes/reconciliation_group.rs`, table des rangs `:1136-1139` complétée).
    - **Refus existants désormais atteignables** pour une pièce différée, sans code neuf : `409 VAT_PERIOD_FILED`
      (règlement ou annulation datés d'une période déposée — ⚠️ en convenu, un règlement n'a pas de ligne codée et
      passe) ; `ConfigurationRequired` du compte de TVA due ; `400 VAT_CODE_NOT_REGISTERED` et `400
      VAT_TAX_LINE_NOT_ALLOWED` (angles morts A-1, A-2) ; `ACCOUNT_FROZEN` sur le compte différé ou de TVA.
    - Ordre : le calcul du transfert vient **après** tous les refus existants du chemin (statut, version, date,
      créance, contrepartie, trop-perçu, arrondi) et **avant** la création de l'écriture ; ses propres refus dans
      l'ordre : incohérence du différé, puis compte de TVA due (lecture), puis ceux de la création.
13. **AC-13 — Audit.** Les entrées existantes portent, **seulement quand un transfert est écrit**, une clé
    `vat_transfer` (snake_case, comme leurs autres clés) : tableau `[{ "vat_code_id", "kind": "transfer" |
    "reclass" | "extinguished", "deferred_account_id"?, "vat_account_id"?, "account_id"?, "tax"?, "base" }]` —
    `invoice.paid` / `invoice.partially_settled` (S1, `invoice_settlements_write.rs:~515-540`), `reconciliation.accepted` et
    `invoice.paid` / `invoice.partially_settled` (S3, `routes/reconciliation.rs:3654`, `:3674`), `reconciliation.accepted`
    et `invoice.paid` de chaque membre (S4,
    `grouped_settlements.rs:997`, `:1032`), `invoice.written_off` (S2, `:892` ; `vat_corrected` y vaut la somme
    éteinte en escompte et perte). **Une pièce en convenu garde un audit identique** (AC-7). Les annulations gardent
    leurs entrées (`invoice.settlement_cancelled`) : la contre-passation figure à `journal_entry.created` avec ses
    lignes codées.
14. **AC-14 — Avertissements de taux sur un transfert.** Un transfert reprend le taux **de la facture** (la TVA née
    au paiement est celle facturée ; art. 39 LTVA, la naissance ne change pas le taux de la prestation). Une facture
    de 2023 (7,7 %) réglée en 2024 :
    - le formulaire la compte au chiffre et au taux anciens, par la règle existante des groupes
      (`ventes_anciennes_des_groupes`, `vat_form.rs:1519`, qui compare sur la base déclarée quand le groupe n'a pas de
      ligne de base) — test d'intégration ;
    - **aucun** `RATE_OF_OTHER_PERIOD` au formulaire, ni `VAT_AMOUNT_DEVIATION` à la création de l'écriture (audit
      `journal_entry.created`) : un **groupe de transfert** (un groupe qui porte une ligne `tax_deferred` **à base
      déclarée** : transfert `D tax_deferred / C tax`, groupe d'extinction `D tax_deferred` seul de l'`Eteinte`, et, pour
      87-3a, la transition) est traité comme une contre-passation pour ces deux avertissements — dans
      `ventes_anciennes_des_groupes` (le marqueur `contre_passation` du groupe, `vat_form.rs:~1555`, devient vrai si le
      groupe porte une ligne différée ; la boucle saute aujourd'hui ces lignes, `:1534`, il faut lire leur présence
      avant de sauter ; le groupe d'une **vente** différée, dont la ligne `tax_deferred` n'a pas de base déclarée et dont
      la base est dans le groupe, reste comparé comme un groupe ordinaire) et dans `avertissements_du_groupe` (`vat_lines.rs:608`), qui rend une liste vide pour un tel
      groupe. Mutation M5.

### D. Inventaire clos des chemins (AC-15) et preuves

15. **AC-15 — Inventaire clos des sites de règlement client**, chacun **résolu** ou **angle mort écrit**, tenu par
    un test lexical (AC-16). Ensemble : les créateurs de `invoice_settlements` (S1-S4 de la table du Contexte), les
    écrivains `DELETE` (deux), les chemins qui contre-passent l'écriture d'un règlement, et les voies qui éteignent
    une créance de facture sans ligne `invoice_settlements`.

    | Site | Voie | Traitement |
    |---|---|---|
    | S1 `invoice_settlements_write.rs::settle_invoice` | encaissement manuel (virement, compte interne, frais de rappel, écart d'arrondi) | **résolu** — AC-11 |
    | S2 `invoice_settlements_write.rs::write_off_invoice` | solde : escompte, perte (`Eteinte`), frais bancaires, arrondi (`Encaissee`) | **résolu** — AC-11 |
    | S3 `routes/reconciliation.rs::accept_one_invoice` | rapprochement bancaire, proposition « facture » (partiel, exact, écart, frais) | **résolu** — AC-11 |
    | S4 `grouped_settlements.rs::settle_client_inner` | règlement groupé | **résolu** — AC-11 |
    | D1 `invoice_settlements_write.rs::cancel_settlement_in_tx` (`DELETE` `:1214`) | annulation d'un règlement ou d'un solde (route `routes/invoices.rs:1659`) ; dé-rapprochement d'une facture seule (`reconciliation_cancel.rs:936`) | **résolu** — contre-passation recopiant les lignes (transfert inversé), aucun code neuf ; test |
    | D2 `invoice_settlements_write.rs::delete_grouped_settlements_in_tx` (`DELETE` `:1039`) via `grouped_settlements::cancel_in_tx` | dé-rapprochement d'un groupe | **résolu** — idem ; test |
    | A `credit_notes::create_credit_note` | avoir « imputé » | **hors chemin de règlement** : l'avoir est total et refusé sur une facture qui porte un règlement (`credit_notes.rs:444-460`, garde 25-4-a) ; il contre-passe l'écriture de vente entière, lignes différées comprises (87-1a) — le reste différé tombe à zéro sans transfert, aucune TVA n'étant née. Le rang 1 hérité (`SettlementCancelBlocker::InvoiceCredited`, données antérieures à la 0.12.1) ne crée aucun règlement |
    | M `routes/reconciliation.rs::post_manual`, `accept_one_split`, `accept_one_rule`, `link_entry_in_tx`, saisie `POST /journal-entries` | écriture qui crédite le compte débiteurs **sans** règlement de facture | **angle mort A-3** : la facture reste ouverte (aucun `invoice_settlements`), donc aucun transfert ; c'est déjà le comportement en convenu (la créance n'est pas soldée pour Kesh) ; la concordance des comptes différés (87-3a) compare le différé aux factures ouvertes et ne voit pas d'écart, l'écart est sur les débiteurs. Écrit au manuel |
    | U `invoices::unvalidate` | dévalidation | refusée sur une facture réglée (`UnvalidationBlocker::Settled`) ; sans règlement, aucun transfert à défaire |
    | R restauration, import d'installation, rejeu P7 | données recopiées telles quelles | aucune écriture de règlement neuve ; rien à faire |
    | E recodage des attributs (`line_attributes`, `vat_recoding`) | modification des codes ou rôles des lignes de la pièce ou de ses règlements | **angle mort assumé A-4** (permis par l'Epic 82) : le reste est relu au grand livre à chaque règlement (AC-6), donc le dernier règlement solde ce qui y est ; une incohérence (AC-4) refuse au lieu d'écrire faux |

    Angles morts écrits (chacun au manuel et aux Dev Notes ; une issue s'ouvre pour A-1 et A-2 au développement,
    « on trace toujours ») :
    - **A-1 — Règlement après la fin de l'assujettissement** : la ligne `tax` d'un code imposable datée d'un jour non
      assujetti est refusée (`VAT_CODE_NOT_REGISTERED`, rang 3). Le droit veut que la TVA des créances ouvertes
      soit décomptée à la fin de l'assujettissement ; Kesh ne le propose pas encore : le règlement est refusé, rien
      n'est écrit faux.
    - **A-2 — Règlement d'une pièce différée dans une année en TDFN** sans transition de l'art. 107 OTVA (Epic 86,
      86-8) : ligne `tax` refusée (`VAT_TAX_LINE_NOT_ALLOWED`, rang 5). La transition de l'Epic 86 solde ces pièces.
    - **A-3** et **A-4** : table ci-dessus.
    - **A-5 — Classement d'un transfert tardif ou à plusieurs règlements** : le formulaire classe un groupe au chiffre
      et au taux anciens en comparant base × taux ancien et impôt à un centime près (`ventes_anciennes_des_groupes`,
      `tolerance_base_par_taux`). (i) Le **dernier** règlement écrit le reste exact, dans lequel s'accumulent les
      arrondis des règlements précédents (chacun ≤ 0,005 sur l'impôt) : après plusieurs règlements partiels, l'écart
      peut dépasser un centime, et le groupe est alors compté au taux du jour (somme d'impôt exacte, ventilation par
      taux faussée de quelques centimes). (ii) Une facture dont l'ancien chiffre n'est plus porté par la version du
      formulaire à la date du règlement (`porte_la_vente_ancienne`) retombe sur le chiffre du jour, comme toute vente
      ancienne de l'Epic 83. Limites **assumées et écrites au manuel** (aucun code neuf) ; testées (une facture à
      quatre règlements partiels, un règlement hors de la fenêtre du formulaire) pour que le comportement soit celui
      qu'on dit, et une issue s'ouvre au développement si l'écart d'impôt total apparaît (« on trace toujours »).
16. **AC-16 — Garde lexicale.** Le test `invoice_settlement_writers_stay_in_their_module_and_sync`
    (`letterings_lexical.rs:361`) gagne un volet : chacune des quatre fonctions créatrices appelle
    `vat_transfert::` (le calcul et les lignes) **avant** son `journal_entries::create_in_tx(` (ou
    `create_group_entry(`), dans son propre corps ; un créateur neuf qui n'y passe pas rougit en se nommant
    (anti-muet : quatre créateurs, comme aujourd'hui).

### E. Contrat, documentation, écrans

17. **AC-17 — `docs/api-external.md`** : section « Règlements d'une facture en contre-prestations reçues » (*depuis la
    release de l'Epic 87*) — ⚠️ changement de contrat **pour une facture écrite en rôles différés seulement** :
    l'écriture d'un règlement, d'un solde ou d'un rapprochement porte des lignes de transfert codées (forme AC-8) ;
    escompte et perte éteignent le différé sans TVA ; refus neuf `409 VAT_DEFERRED_BALANCE_INCONSISTENT` ; refus
    existants désormais possibles sur un règlement ou son annulation (`VAT_PERIOD_FILED`, compte de TVA due non
    configuré) ; `writeOffVat` d'un solde en reçu ; clé d'audit `vat_transfer`. Rien ne change pour une facture en
    convenu. Le paragraphe de `VAT_PERIOD_FILED` (`api-external.md:507`) nomme les règlements et leurs annulations.
18. **AC-18 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) :
    `invoices-settlement-vat-deferred-inconsistent` (dialogue de règlement, de solde : « Le différé de TVA de cette
    facture ne se solde pas (code { $code }) : … corrigez les lignes différées … ») et
    `reconciliation-failed-vat-deferred-inconsistent` (rapprochement et groupe) ; le premier est le message de la
    réponse HTTP `409` (S1, S2), le second celui du `failed[]` et du refus du groupe ; `{ $code }` reçoit
    `details.vatCode` (AC-12). Les dialogues de règlement, de solde et d'annulation de la fiche de facture affichent
    le message du serveur tel quel (`err.message`, patron de `confirmUnvalidate`, `invoices/[id]/+page.svelte`) :
    **aucun site frontend neuf**, donc `sitesTotal` de `i18n-keys.test.ts` **inchangé** — vérifié par le test, non
    supposé ; `VAT_PERIOD_FILED` y a déjà son message serveur (`journal-entries-vat-period-filed`,
    `reconciliation-failed-vat-period-filed`), relu à l'étape 0.
19. **AC-19 — Manuel FR** (`.tex`, sans PDF) : `docs/manual/fr/chapitres/utilisateur/facturation.tex` (règlement, solde,
    annulation d'une facture en contre-prestations reçues : le transfert, son prorata, le dernier règlement, escompte
    et perte, les refus, A-1 à A-3) et `rapports-comptables.tex` (décompte : la TVA d'une année en reçu naît des
    lignes de transfert ; une facture d'un ancien taux réglée plus tard compte à l'ancien taux). Contrôle du `.tex`
    seulement (les PDF se régénèrent à la release) ; la revue lit le `.tex` contre le code.
20. **AC-20 — Captures** (thème clair, base de démonstration) : la fiche ajoute un **état visible** — le message de
    refus `VAT_DEFERRED_BALANCE_INCONSISTENT` dans le dialogue de règlement, et la liste des lignes d'une écriture de
    règlement en reçu dans le détail de l'écriture (deux codes, un sans impôt). Hors du dépôt (`kesh-gate-logs/`).
21. **AC-21 — RBAC et multi-société** : aucune route neuve ; les routes S1-S4 et les annulations gardent leurs
    rôles. Toutes les lectures neuves sont bornées par `company_id` (`je.company_id` sur chaque écriture lue) ; test :
    `restes_de_la_piece_in_tx` appelée pour une société avec l'identifiant d'une facture d'une autre société rend
    `DbError::NotFound` (la lecture de la facture est bornée par `company_id`), et une écriture d'une autre société ne
    compte jamais dans les sommes.

## Tests prescrits (tests d'abord : chacun rougit sans le code)

Unitaires (`vat_transfert_tests.rs`) :
- deux règlements de 40 % puis 60 % d'une facture à deux codes (8,1 % et 2,6 %) : parts arrondies, puis reste exact ;
  somme des parts = différé initial, au centime, impôt et base ;
- la borne `R − 0.01` : impôt restant `0.02`, règlement des **trois quarts** du reste dû (`0.30` sur `0.40`) — la part
  brute arrondit à `0.02` (= R), la borne la ramène à `0.01` ; le dernier règlement écrit alors `0.01` d'impôt et une
  base non nulle (trois règlements d'un tiers sur `R = 0.03` ne l'exercent pas : `0.01` à chacun, sans borne) ;
- prorata du **reste** et non du différé initial : TTC `10.00`, impôt `0.74`, trois règlements de `3.33`, `3.33` puis
  `3.34` — le premier part `0.25` (reste `0.49`, reste dû `6.67`), le deuxième `0.24` (`0.49 × 3.33 / 6.67`), le
  dernier le reste exact `0.25` ; le prorata du différé initial rendrait `0.25` au deuxième (`0.74 × 3.33 / 10`) et
  `0.24` au dernier. Le total est exact dans les deux cas ; c'est la **répartition** (`0.25 / 0.24 / 0.25` contre
  `0.25 / 0.25 / 0.24`) que le test fixe ;
- très petit règlement (impôt arrondi à 0) : aucune part, reste intact ;
- code sans impôt : part de base au prorata, reste exact au dernier ; `Eteinte` → aucune part sans impôt ;
- `Eteinte` sans être le dernier → `Entree` ; `regle > du_avant`, `regle ≤ 0` → `Entree` ;
- incohérences du calcul pur : reste négatif, impôt sans base et base sans impôt au dernier (trois motifs ; le
  quatrième, `several_deferred_accounts`, est jugé par le dépôt, AC-6, et se teste à l'intégration) ;
- côté `Achat` : même calcul, montants positifs dans le sens du côté (les tests de 87-2b l'étendent) ;
- `prorata_au_centime` : parité avec la formule d'origine de `write_off_vat_shares`.

Intégration (`crates/kesh-db/tests/vat_transfert_client.rs`, `#[sqlx::test]` sur le squash ; les pièces différées se
montent par la validation de 87-1a) :
- S1 partiel puis S1 solde : lignes exactes (comptes, rôles, codes, groupes, bases déclarées) ; reste différé de la
  facture nul ; compte différé à zéro pour la facture ;
- S1 annulé (D1) au milieu : reste différé rétabli à sa valeur d'avant ; les règlements qui suivent l'annulation
  soldent le différé à zéro, au centime (le test ne distingue pas le prorata du reste de celui du différé initial :
  c'est l'affaire du test chiffré ci-dessus) ;
- S3 partiel, exact, avec écart d'arrondi, avec frais de rappel ;
- S4 : groupe de trois factures dont une partiellement réglée avant, une en convenu (aucune ligne pour elle), frais,
  écart ; AC-9 (`difference_account_of` inchangé) ; D2 ramène les trois restes ;
- S2 escompte et perte (`Eteinte`, aucune ligne sur la TVA due, nature = montant − impôt éteint, `write_off_vat`
  additive) ; S2 frais et arrondi (`Encaissee`) ; annulation du solde ;
- pièce en convenu : S1-S4 écrivent exactement les lignes et l'audit d'avant (AC-7) ;
- formulaire sur la période du règlement, par la **fonction pure** `calculer_formulaire` (Epic 83) alimentée des
  lignes lues au grand livre, **non par la route** : tant que 87-3a n'a pas levé `ConsiderationNotServed` (C-0-10, la
  route du formulaire refuse une année en reçu), le service ne sert pas ce test : 200 et 3xx = bases et impôts
  transférés ; rien de la période de la facture ; code exonéré : 200 et son chiffre par le reclassement ;
- facture 2023 à 7,7 % réglée en 2024 : chiffre et taux anciens, aucun avertissement de taux (AC-14) ;
- gel : règlement daté d'une période déposée → `409 VAT_PERIOD_FILED`, rien d'écrit ; annulation `OriginDate` d'un
  règlement d'une période déposée → refusée ; même règlement en convenu → admis (non-régression) ;
- incohérence : lignes différées recodées à la main (geste « attributs de ligne ») → `409
  VAT_DEFERRED_BALANCE_INCONSISTENT` en S1, `failed[]` en S3, refus du groupe en S4 ;
- multi-société (AC-21) ; garde d'invariant (AC-6) par un montage direct.

API (`crates/kesh-api/tests/…`, patron des tests de règlement existants) : forme du refus neuf (`details`), `failed[]`
en `200`, audit `vat_transfer` présent en reçu et absent en convenu.

**Mutations prescrites** (chacune doit faire rougir au moins un test, constat au Change Log) :
- M1 : retirer la borne `R − 0.01` → le test des trois quarts rougit (dernier sans ligne d'impôt) ;
- M2 : calculer la part sur le **différé initial** et le TTC au lieu du reste → le test chiffré du prorata du reste
  rougit (`0.25` au lieu de `0.24` au second règlement) ;
- M3 : écrire `tax` au lieu de `tax_deferred` sur la ligne du compte différé → le formulaire double l'impôt (test
  du formulaire) ou le rang 6 refuse ;
- M4 : traiter l'escompte en `Encaissee` → le test S2 escompte rougit (impôt déclaré à tort) ;
- M5 : retirer le traitement « groupe de transfert » de l'AC-14 → avertissement de taux présent ;
- M6 : placer les lignes de transfert avant l'écart dans S4 → test AC-9 rouge ;
- M7 : lire le mode de l'année du règlement au lieu du grand livre de la pièce → le test « pièce en convenu réglée
  dans une année en reçu » rougit (C-0-6).

## Tâches

- [ ] T0 — Étape 0 : recontrôler au code les interfaces attendues (§ Dépendances) — fonctions de 87-1a (rang 6
  élargi, écriture de vente différée, avoir différé), 85-5 (`write_off_vat_shares` par code, forme additive de `write_off_vat`,
  `write_off_journal_lines`), 85-1 (`sale_vat_lines` ; **suppression de `vat_payable_account_for_write`**, AC-10), 85-4a
  (compte de TVA due de la validation) ; lignes citées au Change
  Log ; réaligner les noms.
- [ ] T1 — Tests d'abord (unitaires, intégration, API) ; constater qu'ils rougissent.
- [ ] T2 — `kesh-core` : `vat_transfert.rs`, `vat::prorata_au_centime`, traitement « groupe de transfert » dans
  `vat_lines.rs` et `vat_form.rs` (AC-14).
- [ ] T3 — `kesh-db` : `repositories/vat_transfert.rs` (restes, lignes, point d'entrée `sources_de_transition`),
  erreur `VatDeferredBalanceInconsistent`, branchement S1, S2, S4 ; `GroupRefusal` neuf.
- [ ] T4 — `kesh-api` : branchement S3, mappage des erreurs, `FailedProposal`, refus du groupe.
- [ ] T5 — Garde lexicale (AC-16).
- [ ] T6 — i18n (quatre locales, `sitesTotal`), manuel FR, `docs/api-external.md`, captures.
- [ ] T7 — Mutations M1-M7 ; gate (backend complet : la story touche des dépôts `kesh-db`, exception du ciblage).

## Dev Notes

- **Modules touchés** : `kesh-core` (`accounting/vat_transfert.rs` neuf, `vat.rs`, `vat_lines.rs`, `vat_form.rs`,
  `accounting/mod.rs`) ; `kesh-db` (`repositories/vat_transfert.rs` neuf, `invoice_settlements.rs`,
  `invoice_settlements_write.rs`, `grouped_settlements.rs`, `errors.rs`, `repositories/mod.rs`, tests) ; `kesh-api`
  (`routes/reconciliation.rs`, `routes/reconciliation_group.rs`, `errors.rs`) ; `kesh-i18n` (quatre catalogues) ;
  frontend (message des dialogues, le cas échéant) ; `docs/`. **Plus de cinq modules** : dérogation ci-dessous.
- **Verrous** : le calcul lit les écritures de la facture déjà verrouillée (`invoices … FOR UPDATE` en tête de chaque
  chemin) ; lecture non verrouillante des lignes (une écriture possédée ne change pas de lignes ; seul un recodage
  d'attributs le pourrait, qui verrouille l'écriture — l'instantané de la transaction suffit, comme
  `sale_receivable_account`). Le compte de TVA due est pris **en verrou partagé** par son accesseur (AC-10),
  **après** le compte d'arrondi et **avant** l'exercice (ordre « arrondi, puis TVA due » des commentaires de `write_off_invoice`,
  `invoice_settlements_write.rs:745-760`) ; les routes S1, S2, S3, S4 (le règlement groupé passe par `accept_batch`, `reconciliation_group.rs:180`, donc par
  `post_accept`, prédicat `is_app_deadlock`) et l'annulation sont déjà rejouées sur interblocage.
- **Lecteurs des lignes d'une écriture de règlement** (étape 0, `grep` de `journal_entry_lines` joint à
  `invoice_settlements` ou lu par `line_order`) : les lecteurs connus filtrent par compte (`sale_receivable_account`,
  `invoice_settlements.rs:729` ; rattachement, `reconciliation_link.rs:152-157`, borné au compte de banque) ou lisent
  par position avant les lignes ajoutées (`difference_account_of`, `grouped_settlements.rs:1607`). Le lecteur
  **fournisseur** (`supplier_difference_account_of`, `:1639`) compte toutes les lignes et lit la dernière : 87-2b
  l'adapte. Tout lecteur qui sommerait toutes les lignes d'une écriture de règlement exclut les lignes codées (les
  lignes de transfert sont les seules lignes codées d'une écriture de règlement).
- **Côté et rôle du compte différé** : en client, les lignes différées sont sur un compte `VatPayableDeferred`
  (côté `Vente`) ; une ligne `tax_deferred` d'une facture client sur un compte `VatRecoverableDeferred` →
  `VAT_DEFERRED_BALANCE_INCONSISTENT` (`several_deferred_accounts`). 87-2b généralise : le côté de chaque reste se lit
  au rôle de son compte différé (`VatPayableDeferred` → `Vente`, cible TVA due ; `VatRecoverableDeferred` → `Achat`,
  cible impôt préalable), un appel de `calculer_transfert` par côté.
- **Ce qui ne change pas** : le reste dû (`amount_due`, sur `invoice_settlements`), `paid_at`, `version`, le lettrage
  `document` (lignes de créance seulement — les lignes de transfert sont sur des comptes de TVA), les frais de rappel.
- **Pas de lecture du réglage de l'année** pour décider du transfert (AC-7, C-0-6) ; le réglage n'est lu que par les
  contrôles de l'Epic 81 sur l'écriture créée, comme pour toute ligne codée.
- **Précédents à suivre** : « le compte se relit sur l'écriture de vente » (15-6a, `sale_receivable_account`,
  `invoice_settlements.rs:723`) ; `FailedProposal` (§ Pattern batch du `CLAUDE.md`) ; refus du groupe
  (`GroupRefusal`, `routes/reconciliation_group.rs:513-561`).

### Dérogation à la règle de splitting

La story touche `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et la documentation. Elle est déjà le découpage du
kickoff (client ici, fournisseur en 87-2b ; serveur seulement, l'écran n'ajoute qu'un message). Le cœur est un module
pur et un module de dépôt ; les quatre branchements sont mécaniques (même appel, même place). Les découper
séparerait le calcul de son seul usage de référence. Risque accepté ; si la revue P1 voit la règle se recycler,
l'orchestrateur sépare « S2 solde » en story propre (proposition, non appliquée).

## Dépendances (recontrôlées à l'étape 0)

- **87-1a** (même epic) : (a) rang 6 élargi : `tax_deferred` d'un code `CH` admis sur `VatPayableDeferred` /
  `VatRecoverableDeferred` et refusé ailleurs, `tax` refusé sur un compte différé ; (b) la validation d'une facture
  datée d'une année en reçu écrit, **par code**, `base_deferred` sur le compte de produit et `tax_deferred` sur le
  compte différé choisi (C-0-3), liées par `vat_group`, **sans** base déclarée sur la ligne `tax_deferred` (sa base est
  dans le groupe) ; un code sans impôt n'a **que** des lignes `base_deferred` ; (c) l'avoir d'une facture différée
  contre-passe ses lignes différées (pas de lignes `tax` sur le compte différé) ; (d) seuls les codes de juridiction
  `CH` sont différés. Si 87-1a pose une base déclarée sur la ligne `tax_deferred` de la vente, la règle de somme de
  l'AC-6 se corrige (la base déclarée d'une ligne qui a sa base dans le groupe ne se retranche pas).
- **87-2b** : réemploie `vat_transfert::calculer_transfert` (`Cote::Achat`), `lignes_de_transfert`, l'erreur
  `VatDeferredBalanceInconsistent` et le point d'entrée `sources_de_transition` ; aucun type propre au client dans le
  module pur.
- **87-3a** : remplit `sources_de_transition` (écritures de transition de la pièce et leurs contre-passations) ;
  réemploie `restes_de_la_piece_in_tx` pour proposer la transition reçu → convenu et pour la concordance des comptes
  différés ; une pièce transitionnée convenu → reçu a des restes non vides et se règle donc avec transfert par cette
  story, sans code de plus.
- **Epic 85** : **85-5** (le fichier d'epic dit 85-4) — `write_off_vat_shares` par code, forme **additive** de
  `write_off_vat` (clé facultative `vatCodeId`, C-5-3 de 85-5) et `write_off_journal_lines` à lignes `tax` à base
  déclarée : la branche `Eteinte` s'y insère pour une pièce différée (AC-11) ; **85-1** — `sale_vat_lines` n'est pas
  employé pour une pièce différée (le compte différé vient de l'AC-6), et **85-1 supprime** l'accesseur
  `vat_payable_account_for_write` (T4) que l'AC-10 fait revivre sous une forme paramétrée ; **85-4a** — le compte de
  TVA due écrit par la validation en convenu est celui des réglages (`default_vat_payable_account_id`, 85-4a l. 266) :
  le transfert écrit sur le même compte (AC-10).
- **Epic 83** : le formulaire compte une ligne `tax` à base déclarée signée par son côté et ignore les rôles
  différés (vérifié, `vat_form.rs:974`, `:1683`) ; `ventes_anciennes_des_groupes` modifié par l'AC-14.
- **Epic 84** : `VAT_PERIOD_FILED` à la création et à la contre-passation codées (vérifié, `journal_entries.rs:~870`).
- **Epic 86** : la TDFN combinée au reçu n'a pas de ligne `tax_deferred` → chemin « sans impôt » (reclassement) ;
  transition de l'art. 107 (86-8) pour l'angle mort A-2.
- **Epic TVA-4b** : aucune dépendance (le paiement de l'impôt au décompte n'est pas un règlement de facture).
- **Epic 88** : gels de compte (`ACCOUNT_FROZEN`) par `create_in_tx` ; aucun code neuf.

## Choix autonomes et questions produit

- **C-2a-1** — Prorata appliqué au **reste** (`R × réglé / reste dû`), non au différé initial et au TTC : même part en
  arithmétique exacte (annulation, transition et règlement partiel compris), mais l'arrondi de chaque règlement est
  corrigé par le suivant (exemple `0.25 / 0.24` contre `0.25 / 0.25`, AC de test) ; dernier règlement exact par
  construction (AC-2). Alternative écartée : prorata du différé initial plafonné au reste — juste elle aussi, mais
  qui reporte la dérive d'arrondi sur le dernier règlement. *(Validation P1 : le motif d'origine — « faux après
  annulation d'un règlement intermédiaire » — était inexact et la mutation M2 qui s'appuyait sur lui ne pouvait pas
  rougir ; corrigés.)*
- **C-2a-2** — Borne « un centime laissé » sur chaque grandeur avant le dernier règlement (AC-2) : garantit que le
  dernier règlement écrit une ligne de TVA et sa base (une ligne nulle est interdite, une ligne `tax` sans base est
  refusée).
- **C-2a-3** — Le reste se lit au **grand livre** de la pièce (écritures possédées), sans colonne ni table neuve (aucune
  migration), et le mode de l'année du règlement n'est pas lu (C-0-6 appliqué par le grand livre).
- **C-2a-4** — Point d'entrée `sources_de_transition` créé vide par cette story, rempli par 87-3a : pas de dépendance
  inverse au développement (87-2a se développe avant 87-3a).
- **C-2a-5** — L'écart d'un règlement (arrondi, moins ou trop reçu d'un groupe) et les natures « frais » et « arrondi »
  du solde ne corrigent pas la TVA, comme en convenu : la créance est réputée reçue en entier. Seuls escompte et perte
  éteignent le différé.
- **C-2a-6** — Formule du prorata extraite (`prorata_au_centime`) et partagée avec `write_off_vat_shares` (DRY).
- **C-2a-7** — Transfert et reclassement dans **un groupe par part** (les deux lignes du même code dans le même
  groupe), lignes ajoutées en fin d'écriture (AC-9).
- **C-2a-8** — Un groupe de transfert est traité comme une contre-passation pour les avertissements de taux (AC-14).
- **C-2a-9** — Le refus `409 VAT_DEFERRED_BALANCE_INCONSISTENT` : refus de certitude (Kesh ne peut pas écrire un
  transfert juste), non un avertissement.
- **C-2a-10** — Deux modules purs de `kesh-core`, au lieu d'un : `vat_received` (87-1a : mode de l'année, rôles
  différés, choix du compte différé, validation) et `vat_transfert` (cette fiche : calcul du transfert, restes,
  incohérences), que 87-2b et 87-3a réemploient sous ce nom. Motif : la fiche 87-1a place le calcul du transfert dans
  `vat_received` (AC-1, C-1a-1, Dépendances), les fiches 87-2b et 87-3a nomment `vat_transfert` ; deux fichiers aux
  responsabilités distinctes valent mieux qu'un module de deux objets, et le second peut appeler le premier
  (`role_differe`, `role_ordinaire`). 87-1a est à réaligner (« À reprendre ailleurs » du rapport de validation).
- **C-2a-11** — Accesseur unique du compte de TVA due ou d'impôt préalable d'un transfert, paramétré par
  `DesignatedRole` et lu **en verrou partagé** (AC-10), fourni par 87-2a et réemployé par 87-2b et 87-3a ; l'accesseur
  `vat_payable_account_for_write` que 85-1 supprime n'est pas la source. Alternative écartée : `FOR UPDATE` comme le
  solde (sérialise tous les règlements sur le compte de TVA).
- **Q-2a-1** — **Escompte et perte en reçu** : la conception dit « la même règle vaut pour les soldes ». Tranché : la
  part escomptée ou perdue n'est jamais reçue, sa TVA ne naît pas — le différé s'éteint sans rien déclarer (pas de 235
  en reçu) ; frais bancaires et reste d'arrondi sont réputés reçus (transfert). Le développement suit cette lecture en
  attendant le mainteneur.
- **Q-2a-2** — **Taux du transfert** : celui de la facture (TVA facturée), même si le taux légal a changé entre la
  facture et le paiement ; le formulaire le classe au chiffre ancien (AC-14). Tranché ainsi.
- **Q-2a-3** — **Fin d'assujettissement** avec créances ouvertes en reçu (A-1) : la TVA devrait être décomptée à la fin
  ; Kesh refuse le règlement au lieu de le proposer. Tranché : angle mort écrit, issue au développement ; une
  transition « fin d'assujettissement » relèverait d'un epic suivant.

## Notes de version

- ⚠️ **Contre-prestations reçues** : le règlement d'une facture écrite en rôles différés (année réglée en
  contre-prestations reçues) écrit, dans son écriture, le transfert de la TVA de chaque code du compte différé vers le
  compte de TVA due, au prorata du montant réglé ; le dernier règlement solde exactement le différé. Escompte et perte
  éteignent le différé sans déclarer de TVA. Les annulations contre-passent le transfert. ⚠️ Contrat de l'API (années
  en reçu seulement) : lignes codées dans les écritures de règlement, refus `409 VAT_DEFERRED_BALANCE_INCONSISTENT`,
  `VAT_PERIOD_FILED` possible sur un règlement et son annulation. Rien ne change en convenu.

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif). Statut `drafted`.
- 2026-12-10 — Cohérence avec 87-2b (même agent) : `restes_de_la_piece_in_tx(PieceRef)` au lieu d'une fonction propre aux factures client ; lecteurs des lignes de règlement et côté du compte différé aux Dev Notes.
- 2026-12-10 — Cohérence avec 87-3a (même agent) : solde d'une pièce transitionnée reçu → convenu renvoyé à l'AC-10 de 87-3a.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B). **0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW** avant remédiation ; aucun ne vient d'une remédiation (première passe : tous viennent de la fiche d'origine). MEDIUM remédiés : (1) **AC-10** — l'accesseur `vat_payable_account_for_write`, sur lequel la fiche et 87-2b, 87-3a s'appuyaient, est **supprimé par 85-1** (T4) ; la fonction paramétrée par rôle `vat_account_for_transfer` est fournie ici (C-2a-11), en **verrou partagé** et non `FOR UPDATE` (sérialisation de tous les règlements sur le compte de TVA) ; (2) **C-2a-1 et AC-2** — le motif « faux après annulation » était inexact (le prorata du reste et celui du différé initial sont égaux en arithmétique exacte, ils ne diffèrent qu'à l'arrondi) et la mutation M2 prescrite ne pouvait pas rougir : exemple chiffré `10.00 / 0.74 / 3.33 + 3.33 + 3.34` (`0.25 / 0.24 / 0.25` contre `0.25 / 0.25 / 0.24`), M2 et le test « annulé au milieu » réécrits ; (3) **M1** — le test des « trois tiers » n'exerce pas la borne `R − 0.01` (0,01 chaque fois, sans borne) : remplacé par le cas des trois quarts (`R = 0.02`, part brute `0.02` ramenée à `0.01`) ; (4) **forme « v2 » de `write_off_vat`** : 85-5 a retenu une forme **additive** (C-5-3), non un objet versionné ; T0, AC-11, tests, Dépendances alignés ; (5) **nom du module** : 87-1a loge le calcul du transfert dans `vat_received`, 87-2b et 87-3a nomment `vat_transfert` — C-2a-10 tranche (deux modules), 87-1a à réaligner ; (6) **AC-12 et AC-18** — le message `{ $code }` ne pouvait pas être construit (le mappage de `errors.rs` n'a pas accès à la base) : `details.vatCode` ajouté. LOW remédiés : citations périmées (`vat_lines.rs:299 → :438`, `:469 → :608`, création du groupe `:868 → :869`) ; test du formulaire par la fonction pure tant que `ConsiderationNotServed` n'est pas levé (C-0-10) ; définition du « groupe de transfert » étendue au groupe d'extinction (ligne `tax_deferred` à base déclarée) ; angle mort **A-5** (cumul d'arrondis au dernier règlement, fenêtre du formulaire pour l'ancien taux) ; actions d'audit de S3 nommées (`reconciliation.accepted`, `invoice.paid` / `invoice.partially_settled`) ; « quatre motifs » du calcul pur ramenés à trois (le quatrième est jugé par le dépôt) ; AC-18 (aucun site frontend neuf, `sitesTotal` inchangé, vérifié) ; AC-21 (test `NotFound` sur facture d'une autre société) ; rejeu sur interblocage de S4 vérifié (par `accept_batch`). Statut laissé `drafted` (MEDIUM rendus : une seconde passe, autre modèle, est requise). Le prompt de la passe est versionné : `87-2a-validation-prompt-p1.md`.
