# Story 88-3a : Prix TVA comprise — le calcul et la validation, côté serveur

Status: drafted

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.3, côté serveur ;
plan des factures, points 12 à 14). Écrans : 88-3b. **Aucune migration** : la colonne d'affichage est posée par
l'Epic 85 (C-0-12, 85-2 AC-1 ; présence recontrôlée à l'étape 0, AC-13). Story de **calcul** : la branche `gross` du pied de l'Epic 85, son miroir SQL, ses
consommateurs, la validation et l'API.

## Story

En tant que **comptable d'une société qui vend à des particuliers à prix affichés TVA comprise**,
je veux **saisir un article ou une ligne de facture à son prix TVA comprise, et que Kesh en extraie la TVA au pied de
la facture, puis comptabilise la base et la TVA justes**,
afin que **le prix TTC que j'ai fixé soit exactement celui que le client paie, que le pied montre net, TVA par taux et
brut (décision du 2026-12-06 ; les mentions de l'art. 26 LTVA, que le destinataire peut exiger, y figurent), et qu'aucune facture aux prix HT ne change d'un centime**.

## Contexte

### Les décisions qui font foi

- **Décision du 2026-12-06** (plan des factures, points 12 à 14 ; principes 1 à 4 du fichier d'epic) : prix « HT » ou
  « TTC » **sur chaque article** — il décide seul qui supporte un changement de taux ; la ligne garde le prix tel
  qu'il est saisi ; TVA **ajoutée** au net pour une ligne HT, **extraite** du brut pour une ligne TTC
  (brut × taux ÷ (100 + taux)) ; pied : net, TVA par taux, brut ; arrondi au centime par taux, puis aux 5 centimes sur
  le total à payer. Listes de prix reportées (88-5).
- `droit-tva.md` § 1.2 : « prix TTC ou HT » n'est **pas un réglage légal**, c'est une convention de saisie ; la
  facture montre le taux légal, le net, la TVA par taux et le brut.
- Registre du reste (réaligné sur l'Epic 85, commit `5a341ac41`) : **C-0-3** (noms de l'Epic 85), **C-0-4** (type
  d'une ligne libre selon la convention de l'année), précisé par **C-0-9** (cette convention ne vaut qu'à l'écran ; à
  l'API, une ligne sans `priceType` reste `net`, ou prend le type de l'article de son `productId` : C-3a-3), **C-0-5** (arrondi de l'Epic 85 figé
  sur la pièce, branche `gross` de 85-3 implémentée ici), **C-0-8** (affichage HT ou TTC de la société), **Q-0-1**
  (répartition de la TVA extraite sur les bases : tranchée ici, C-3a-4), **Q-0-2** (code sans taux : brut = net).

### Ce que pose l'Epic 85 (branche `epic/tva-5-documents`, fiches `drafted` au 2026-12-10, non développées)

Lu dans `epic-85-documents-codes.md` (§ *Noms partagés*, § *Interface avec l'Epic 88, story 8.3*) et les fiches
85-2, 85-3, 85-4a, 85-4b, 85-5, 85-6 :

| L'Epic 85 livre | Fiche | Ce que 88-3a en fait |
|---|---|---|
| `products.price_type`, `invoice_lines.price_type`, `credit_note_lines.price_type` (`net`, `gross`, `CHECK` à deux valeurs, défaut `net`) ; `invoices.vat_rounding`, `credit_notes.vat_rounding` (`per_line`, `per_rate`) ; `company_invoice_settings.default_product_price_type` ; enums `PriceType`, `VatRounding` dans `kesh-core` | 85-2 AC-1, AC-8 | les lit ; aucune colonne neuve pour eux |
| fonction pure `pied(lignes, regle, arrondi_5ct) -> Result<Pied, RefusPied>` ; branche `pied_des_lignes_ttc(lignes, regle)` **déclarée**, rend `Err(RefusPied::TypeNonServi)` ; `repartir_au_plus_fort_reste(total, parts_exactes)` exposée (C-3-13) ; `par_code` (TVA du taux répartie par code, écart au code de plus grand net) ; miroir SQL branché sur `vat_rounding`, `gross` traité comme `net` avec un test qui documente l'extension due par 8.3 ; table de vecteurs `crates/kesh-core/tests/fixtures/pied-vecteurs.json` ; `footer` en lecture | 85-3 AC-1 à AC-11 | implémente la branche, étend le miroir, ajoute les vecteurs `gross` |
| refus `400 PRICE_TYPE_NOT_SERVED` sur l'article, la ligne de facture, les réglages | 85-4a AC-1, AC-3, AC-13 (registre 85 C-0-7) | le lève |
| type de l'article copié sur la ligne par le `productId` transitoire (la ligne n'a **pas** de lien persisté à l'article, voir plus bas), un `priceType` envoyé l'emportant ; ligne libre `net` ; écriture de vente codée : base par (compte, code), une TVA par code (`par_code`) | 85-4a AC-3, AC-7 | fournit les bases des lignes `gross` (AC-6) |
| ligne d'avoir héritant du code, du taux, du type et de la règle d'arrondi | 85-5 | rend juste l'avoir d'une ligne `gross` (AC-8) |
| PDF : pied net, TVA par taux, brut | 85-6 | le PDF lit le pied, rien à recalculer (88-3b montre l'affichage) |
| colonne d'affichage HT ou TTC `company_invoice_settings.price_display`, `PriceDisplay`, ajout à `is_no_op_change` et à l'instantané d'audit des réglages | 85-2 AC-1, AC-7, AC-9, C-2-9 (**posée** par la fiche depuis sa validation P6, à recontrôler à l'étape 0) | la lit et l'écrit par l'API ; aucune migration ici (C-0-12) ; absente à l'étape 0 : écart au rapport (AC-13) |

### Le code de la branche aujourd'hui (`epic/tva-8-reste` = tête de `epic/tva-4-depots` + kickoff), lignes lues

- `crates/kesh-core/src/accounting/vat.rs` : `line_vat_amount` (l. 40) ; **`vat_from_gross` (l. 83)** — « La TVA
  contenue dans un montant TVA comprise … `gross × rate / (100 + rate)`, arrondie au centime … Réemployée … par le
  codage des documents (story TVA-8.3, choix C-82-1-6) » (l. 46-54) ; la base absorbe l'arrondi, `base + tva = gross`
  exactement, écart au contrôle base × taux d'au plus un centime (l. 56-68) ; ⚠️ l'appelant borne l'entrée
  (`MAX_LINE_TOTAL`, l. 70-72) ; `invoice_total_ttc` (l. 106) ; `invoice_rounding` (l. 125) ;
  `invoice_total_ttc_rounded` (l. 136) ; `vat_breakdown_by_rate` (l. 166) ; `write_off_vat_shares` (après l. 210).
  85-3 remplace ces helpers par `pied` (son AC-8).
- **Le symétrique existe** (DRY) : `kesh-core/src/accounting/vat_lines.rs:1018` (`planifier_codage`, Epic 82 : `tva =
  vat_from_gross(montant, taux)`, base = montant − tva) et `vat_assistant.rs:332-333` (`ModeMontant::Net =>
  line_vat_amount`, `ModeMontant::Brut => vat_from_gross`). 88-3a réemploie `vat_from_gross` ; **aucune seconde
  formule d'extraction**.
- `crates/kesh-db/src/repositories/invoices.rs` : `compute_line_total` (l. 502, `quantity × unit_price` arrondi à
  4 décimales) ; `compute_total` (l. 518, Σ des `line_total`, posé dans `invoices.total_amount` aux l. 793 et 1416 —
  le **HT comptable**, `invoice_email.rs:163-164` : « `invoice.total_amount` est le HT comptable ») ; `line_ttc_sql!`
  (l. 229-240 : `line_total + ROUND(line_total * vat_rate / 100, 2)`) ; `INVOICE_TTC_SUBQUERY_SQL` (l. 257),
  `INVOICE_TTC_DERIVED_JOIN_SQL` (l. 270), `INVOICE_TTC_DERIVED_SQL` (l. 281), `total_ttc` (l. 287) ;
  `generate_invoice_journal_lines` (l. 1959, TVA par taux l. 2000) ; arrondi à la validation (l. 2323-2327).
- `crates/kesh-db/src/repositories/credit_notes.rs` : `credit_note_vat_by_rate` (l. 199-208, TVA de l'avoir par taux,
  `line_vat_amount`) ; `LIST_CREDIT_NOTES_SQL` (l. 33-41, `credit_note_ttc_sql!`) ;
  `generate_credit_note_journal_lines` (l. 274) ; `create_credit_note` (l. 396) ; insertion des lignes (l. 860).
- `crates/kesh-db/src/repositories/invoice_settlements.rs` : `INVOICE_CREDITED_SUBQUERY_SQL` (l. ~64-72,
  `line_ttc_sql!("cl.")`), `credit_note_ttc_derived_sql!` (l. 85-96), `credit_note_ttc_sql!` (l. 100), consommateurs
  l. 141, 623, 630.
- **Le prix de la ligne n'est relié à aucun article** : `InvoiceLine` (`entities/invoice.rs:78-107`) n'a pas de
  `product_id` ; le formulaire copie `unitPrice` et `vatRate` de l'article (`frontend/src/lib/components/invoices/ProductPicker.svelte:113`).
  Le type de l'article passe sur la ligne par le **`productId` transitoire** de la ligne envoyée (85-4a AC-3, jamais
  persisté) : un `priceType` envoyé l'emporte ; absent, la ligne prend celui de l'article désigné par `productId` ; sans
  `productId`, `net`. L'écran envoie `productId` pour une ligne ajoutée depuis un article (88-3b).
- Convention de l'année : `vat_years.prices_include_vat` (`20261203000003_vat_settings.sql:69`), lue par
  `repositories::vat_settings::load_for_company_on` (l. 67) / `status_at_on` (l. 107) ; type pur
  `ReglageAnnee.prices_include_vat` (`kesh-core/src/accounting/vat_settings.rs:336`).
- Réglages de facturation : `round_to_5_centimes` (`entities/company_invoice_settings.rs:54`),
  `default_rounding_account_id` (l. 50).

### L'observation qui simplifie le miroir SQL

Le TTC d'une ligne `gross` **est** son `line_total` : aucune division n'est nécessaire pour le montant dû. La division
(`× t ÷ (100 + t)`) ne sert qu'à séparer net et TVA, que les expressions SQL du TTC ne calculent pas. Le miroir SQL
n'a donc pas d'arrondi neuf à reproduire, et le risque de parité d'une division MariaDB (précision intermédiaire de
`div_precision_increment`) ne se pose pas pour le montant dû. Le net et la TVA restent calculés en Rust, seul.

## Acceptance Criteria

### La branche `gross` du pied (kesh-core)

1. **AC-1 — Signature.** La branche implémente la fonction déclarée par 85-3 : `pied_des_lignes_ttc(lignes:
   &[LignePied], regle: VatRounding) -> Result<Vec<TauxPied>, RefusPied>` — **la règle est déjà dans la signature de 85-3**
   (AC-1, C-3-12 : l'extraction en dépend, AC-2, AC-3) ; `pied(lignes, regle, arrondi_5ct)` la lui transmet. Recontrôlé à
   l'étape 0 (T0), ligne lue citée ; absent, c'est un écart de dépendance au rapport. `pied` fusionne, **par taux**, le
   `TauxPied` des lignes `net` et celui des lignes `gross` (AC-4). Après 88-3a, `RefusPied::TypeNonServi` n'a plus de
   producteur : la variante est retirée, `RefusPied` gardant `RepartitionIncoherente` (85-3 AC-4 ; `pied` reste un
   `Result`), et le test de 85-3 qui fixait le refus (son AC-5) est **réécrit** en test de la branche servie. Une
   `RepartitionIncoherente` est un défaut structurel (parts exactes incohérentes avec le total), jamais une erreur de
   donnée : elle remonte en `AppError::Internal` journalisée (§ *Pattern batch*), non en refus de l'utilisateur.
2. **AC-2 — Règle `per_line`.** Pour chaque ligne `gross` : `tva = vat_from_gross(montant, taux)`,
   `net = montant − tva`, `brut = montant`. Par taux : `net`, `tva`, `brut` = sommes des lignes ; on note **`B` = Σ des montants des
   lignes `gross` du taux** (= `brut`, pour les deux règles) et `tva_gross` leur TVA. Taux 0 (code sans
   taux, Q-0-2) : `tva = 0`, `net = brut = montant`, aucune ligne de TVA au récapitulatif (comme `net`).
3. **AC-3 — Règle `per_rate`.** Par taux : `tva_gross = vat_from_gross(B, taux)` ;
   `net = B − tva_gross` ; `brut = B`. Une seule extraction par taux, au centime.
4. **AC-4 — Taux mixte** (lignes `net` et `gross` au même taux, C-3a-2). Le `TauxPied` du taux est la somme de deux
   sous-groupes arrondis chacun au centime : `tva = tva_net + tva_gross`, où `tva_net` est celle de 85-3 (règle de la
   pièce, sur les seules lignes `net`) et `tva_gross` celle d'AC-2 (`per_line`) ou d'AC-3 (`per_rate`) ; `net = Σ montants net + (B − tva_gross)` ;
   `brut = Σ montants net + tva_net + B`. Invariant prouvé par test : `net + tva = brut` exactement, par taux et au
   total. Une pièce sans ligne `gross` donne **exactement** le pied de 85-3 (aucun appel de la branche, comme son
   AC-5 le fixe).
5. **AC-5 — Répartition par code** (`par_code`, Q-0-1, C-3a-4). Dans le sous-groupe `gross` d'un taux, la TVA se répartit
   entre codes **comme celle des lignes `net` de 85-3 (AC-4, C-3-1 révisé à sa validation)** : en `per_line`, la TVA d'un
   code est la **somme des TVA de ses lignes** (`vat_from_gross` ligne par ligne : aucun écart à répartir, comme 85-3 AC-4
   et 86-4) ; en `per_rate`, par la méthode du **plus fort reste**, **au prorata d'un total donné** : part exacte du code
   = `brut_gross(code) × tva_gross ÷ B` (`brut_gross(code)` = Σ des montants des **seules lignes `gross`** du code et du taux ; `B` = Σ des `brut_gross` du taux, d'où Σ parts exactes = `tva_gross`) (multiplier avant de diviser, en `Decimal` ; `tva_gross` = la TVA déjà arrondie du sous-groupe), tronquée au centime, puis les centimes qui manquent (`tva_gross − Σ parts tronquées`) vont un à un aux codes de plus
   grand reste, départage par `code_id` croissant, `None` en dernier. (La part exacte est **fournie par l'appelant**, C-3-13 de 85-3 : la fonction ne divise pas.) **Pas l'écart donné au plus grand brut** : cette règle
   rend une part négative (quatre codes de 0.05 TTC à 10 % : TVA du taux 0.02, parts arrondies 0.01 × 4, écart −0.02 au
   premier → −0.01, refusé par `chk_jel_*_nonneg` en 500) ; elle a été écartée par 85-3 pour ce motif, et ce cas entre aux
   vecteurs. **Une seule fonction de plus fort reste** pour toute la TVA des documents : `repartir_au_plus_fort_reste(total,
   parts_exactes)` de 85-3 (AC-4, C-3-13), **réemployée ici, jamais réécrite**, et réemployée par 86-4a (« au prorata du
   HT », 86-4a AC-5). L'appelant fournit la part exacte ; la fonction tronque au centime, répartit les centimes manquants
   (de 0 à n−1) aux plus grands restes, départage par clé croissante, `None` en dernier. Σ parts = `total` exactement,
   aucune part < 0. Pour AC-6, l'appelant fournit `brut_gross(compte, code) × tva_gross(code) ÷ brut_gross(code)`, où `tva_gross(code)` est la part `gross` de la TVA du code (celle de la fonction ci-dessus). **B nul** (sous-groupe dont
   tous les montants sont nuls) : aucune part, aucune division. Les parts exactes des lignes `net` restent celles de 85-3
   AC-4 (`net_code × taux ÷ 100`, fournies à la même fonction) ; aucune forme nouvelle n'est demandée à 85-3 (C-3a-10). Le
   `CodePied` d'un code qui a des lignes des deux types additionne ses
   deux parts. Invariants : Σ `tva` par code = `tva` du taux ; `net_code + tva_code = brut_code` exactement (`brut_code` = brut **total** du code, lignes des deux types) ; aucune part `gross` < 0 ni > `brut_gross(code)`.
6. **AC-6 — Bases des lignes codées.** L'assembleur pur de l'écriture de vente de 85-4a (base par (compte de produit,
   code), une TVA par code) reçoit, pour les lignes `gross`, des **bases nettes** : dans chaque code, la **part `gross` de la
   TVA du code** (AC-5 ; jamais la TVA des lignes `net` du même code) se répartit entre comptes **par la même fonction de plus fort reste** (clé = compte, départage par `account_id`
   croissant) en `per_rate`, et `base(compte, code) = brut_gross(compte, code) − tva_gross(compte, code)` ; la base d'un
   (compte, code) qui porte aussi des lignes `net` y ajoute leurs montants. **Pièce `per_line`** (brouillon antérieur à
   l'Epic 85 auquel on ajoute une ligne `gross`, le type et la règle étant figés par pièce) : **une base par ligne
   chiffrée**, comme l'écrit 85-4a (AC-8, C-4a-25, triées par `(account_id, code_id, position)`), sans répartition ni
   agrégation : base d'une ligne `gross` = `montant − vat_from_gross(montant, taux)`, sa TVA = `vat_from_gross` ; agréger par
   (compte, code) ramènerait la tolérance des avertissements base × taux à un centime pour un écart qui croît avec le
   nombre de lignes (`VAT_AMOUNT_DEVIATION` sur une pièce juste, motif de C-4a-25). Test : brouillon `per_line` à vingt lignes
   `gross` d'un même code, aucun avertissement. Invariants testés : Σ bases + Σ TVA = `Pied.brut` ; Σ TVA du journal = Σ `TauxPied.tva` ; débit de créance
   = `Pied.total` ; écriture équilibrée et acceptée par `controler_tva_in_tx` (avertissement base × taux d'au plus un
   centime, documenté par `vat.rs:56-68`). **Tout ce que 85-4a ne code pas** — années non servies (TDFN, taux forfaitaire,
   reçu : registre 85 C-0-4) **et dates non assujetties** (85-4a AC-9) : l'ancien générateur écrit le produit au **net** du
   pied (`TauxPied.net`, par (taux, compte) avec la même répartition) et la TVA du pied ; jamais le brut au compte de
   produit, quelle que soit la raison pour laquelle la pièce n'est pas codée (test sur chacune des trois raisons de
   `VAT_DOCUMENT_NOT_CODED` et sur une date non assujettie).

### Le miroir SQL et les totaux stockés (kesh-db)

7. **AC-7 — Miroir.** Le TTC SQL d'une ligne devient, dans la **source unique** `line_ttc_sql!` (et la forme
   `per_rate` de 85-3) : `CASE WHEN <p>price_type = 'gross' THEN <p>line_total ELSE <forme existante> END` (forme
   `per_line`) ; en `per_rate`, par (pièce, taux) : `Σ montants gross + Σ montants net + ROUND(Σ montants net × taux /
   100, 2)`. Les expressions des factures (`INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_TTC_DERIVED_JOIN_SQL`,
   `INVOICE_TTC_DERIVED_SQL`) et des avoirs (`INVOICE_CREDITED_SUBQUERY_SQL`, `credit_note_ttc_derived_sql!`,
   `credit_note_ttc_sql!`) passent toutes par cette source (aucune recopie de la formule — l'avertissement de
   `invoices.rs:226-228`, #455). Le test `debug_assert`/de documentation posé par 85-3 (son AC-7) est remplacé par la
   parité.
8. **AC-8 — Parité étendue.** `crates/kesh-db/tests/invoice_ttc_parity.rs` et `invoice_amount_due_parity.rs` couvrent
   les deux règles × trois compositions (tout `net`, tout `gross`, mixte au même taux), factures **et** avoirs, sur
   des lignes aléatoires (quantités à 3 décimales, prix à 4) : TTC SQL = `Pied.total` Rust.
9. **AC-9 — HT stocké.** `invoices.total_amount` (et `credit_notes.total_amount`) reste le **HT comptable** :
   `compute_total` (l. 518, appelé l. 793 et 1416) et son symétrique des avoirs posent `Pied.net` (règle de la pièce)
   au lieu de Σ `line_total`. Une pièce sans ligne `gross` garde exactement la valeur actuelle (Σ `line_total` =
   `Pied.net` quand tout est `net` — test). À la modification d'un brouillon (l. 1416), la règle `vat_rounding` est celle **stockée** sur la pièce (jamais recalculée), le type et le taux ceux des lignes reçues. Les lecteurs de `total_amount` (MCP `montant_ht`,
   `mcp/outils/factures.rs:287` ; exports CSV `exports/csv_tables.rs` ; tri `sortBy=TotalAmount`) n'ont rien à changer.

### Les consommateurs et la validation

10. **AC-10 — Un seul calcul du montant dû.** Inventaire clos (§ *Inventaire des sites*) : chaque site qui calcule un
    montant de facture ou d'avoir passe par `pied` ou par le miroir SQL ; aucun ne lit `line_total` comme un HT
    sans le type. En particulier : `subtotal_ht` du PDF (`invoice_pdf_service.rs:520`, `credit_notes.rs:358` de
    `kesh-api`, `email_test/specimen.rs:105`) = `Pied.net` ; `{amount}` (`invoice_email.rs:173`) et la QR = `Pied.total` ;
    prorata des soldes (`invoice_settlements_write.rs:725-736`, `write_off_vat_shares` ou son remplaçant de 85-3/85-5)
    calculé sur le pied, le type et la règle de la pièce lus (`SELECT line_total, vat_rate, price_type … AND line_type = 'priced'`, et `invoices.vat_rounding`).
11. **AC-11 — Validation.** `validate_invoice` (arrondi aux 5 centimes l. 2323-2327, ou son remplaçant de 85-3 en
    `ArrondiPied::Calcule`) calcule l'arrondi sur `Pied.brut` de la pièce, lignes `gross` comprises ; refus existants
    inchangés (`invoiceTotalZero`, `InvoiceBelowMinimum` comparé au total arrondi). Le compte d'arrondi reste
    `default_rounding_account_id`. Taux d'une ligne `gross` : contrôlé à la date comme toute ligne (`ensure_rates_valid`,
    `VatRateBasis::DocumentDate`, et le taux recalculé depuis le code par 85-4a AC-5). Le type d'une ligne est **figé**
    à la validation (le `PUT` d'une pièce validée est déjà refusé `409 ILLEGAL_STATE_TRANSITION`).
12. **AC-12 — Avoirs.** Un avoir reprend le type de chaque ligne et la règle de sa facture (85-5) ; sa TVA (aujourd'hui
    `credit_note_vat_by_rate`, `credit_notes.rs:199-208`) et sa contre-passation passent par `pied` : l'avoir total
    d'une facture mixte annule **exactement** son écriture, compte par compte et code par code (test, sur le patron du
    test D5 de la Story 16-1a cité à `invoices.rs:1943-1946`).

### L'API

13. **AC-13 — Réglage d'affichage (C-0-8).** `company_invoice_settings.price_display` (`net`, `gross`, défaut `net`) :
    `GET`/`PUT` des réglages de facturation (`priceDisplay` ; `PUT` Administrateur, route **fermée aux clés d'API**, `GET`
    ouvert à toute clé, audit de l'entrée existante des réglages avec le champ neuf). **Facultatif au `PUT`** : absent du
    corps, la valeur existante est **préservée** (patron #216 de `credit_note_number_format`, et 85-4a AC-13 pour
    `defaultProductPriceType`), sans quoi un onglet ouvert avant la mise à jour ou un client qui ne le connaît pas
    remettrait l'affichage à `net` en silence ; valeur hors liste : `400 VALIDATION_ERROR`. **Aucune migration ici** (C-0-12 : la colonne est posée par 85-2, `20261214000001`, AC-1 et C-2-9 ; à
    recontrôler à l'étape 0 par `grep -n price_display crates/kesh-db/migrations/20261214000001_vat_documents.sql`). Si
    elle manque à l'étape 0, c'est un **écart de dépendance** : au rapport, au Project Lead, non une migration ajoutée
    par 88-3a (C-0-12 : aucune migration dans ce reste). **Les sites de la
    colonne**, posés par 85-2 (AC-7 à AC-9) et recontrôlés à l'étape 0 sans être réécrits : entité `CompanyInvoiceSettings` et sa mise à jour, `is_no_op_change` des réglages
    (`company_invoice_settings.rs:406`, AC-19) et l'instantané d'audit `settings_snapshot_json` (`:188`), listes de colonnes et `INSERT`/`UPDATE` du dépôt
    (`get_or_create_default_in_tx` compris), export CSV de souveraineté (`serialize_company_invoice_settings_csv`,
    `csv_tables.rs:1474` : la garde `chaque_colonne_du_schema_est_exportee_ou_ecartee` rougit tant qu'un en-tête ne la porte
    pas ; colonne neuve **en fin de ligne**, ordre décrit à `docs/api-external.md`, tests d'en-tête et E2E d'export), fixtures
    (`test_fixtures.rs`) et `kesh-seed`, test d'import d'une sauvegarde sans la colonne. Le serveur **stocke et rend** le réglage ; il ne change aucun montant (affichage : 88-3b).
14. **AC-14 — `gross` accepté.** `POST`/`PUT /api/v1/products`, lignes de `POST`/`PUT /api/v1/invoices` et
    `defaultProductPriceType` des réglages acceptent `priceType = "gross"` ; le refus `PRICE_TYPE_NOT_SERVED` est
    **retiré** (variante d'`errors.rs`, mappage, ligne de `docs/api-external.md` § 10) — aucun chemin ne l'émet plus
    (grep à zéro hors historique du guide). Une ligne sans `priceType` : celui de l'article désigné par son `productId`, sinon `net` (85-4a AC-3), voir C-3a-3 — jamais la
    convention de l'année. Les réponses rendent `priceType` par ligne et `footer` (85-3) avec le pied servi.
15. **AC-15 — Bornes.** Le montant d'une ligne `gross` est borné comme celui d'une ligne `net` (plafonds existants de
    `routes/limits.rs`, et `MAX_LINE_TOTAL` exigé par `vat_from_gross`, `vat.rs:70-72`) : aucune panique de `Decimal`
    possible depuis l'API (test au plafond).
16. **AC-16 — Non-régression des pièces HT.** Un jeu de factures et d'avoirs `per_line` et `per_rate`, tout `net`,
    créés **avant** le code de 88-3a (fixture versionnée : montants figés — `totalAmount`, `totalTtc`, `footer`,
    lignes de l'écriture, montant de la QR, reste dû, échéancier `GET /invoices/due-dates`), relu après : **identique
    au centime**. Test `prix_ht_inchanges_apres_prix_ttc`.
17. **AC-17 — `docs/api-external.md`.** Section des factures : `priceType` `gross` accepté (ligne, article, réglage),
    calcul du pied d'une ligne TTC (règle de la pièce, taux mixte, code sans taux), `lineTotal` d'une ligne `gross` = son montant TTC alors que `totalAmount` reste le HT (`Pied.net`), `priceDisplay` (`PUT` fermé aux clés) ; le `PUT` d'un brouillon **remplace les lignes** (comme pour `vatCodeId`, D5) : une ligne renvoyée sans `priceType` ni `productId` redevient `net`, et son montant dû change — un client renvoie le `priceType` lu au `GET` ; § 10 : retrait de
    `PRICE_TYPE_NOT_SERVED` ; mention en tête de section (« depuis la release de l'Epic 88 (reste) »). Aucun ⚠️ de
    rupture : une valeur jusque-là refusée devient acceptée (ajout).

19. **AC-19 — Changer le seul type d'une ligne est une modification.** `is_no_op_change` (`invoices.rs:1167`) compare
    aujourd'hui description, quantité, prix, taux, compte et type de ligne, **pas le `price_type`** : un `PUT` de brouillon
    qui ne change que le type d'une ligne (même prix, même taux) serait pris pour un no-op, rendu `200` **sans rien
    enregistrer**, et la facture resterait au mauvais type. **Pour les lignes de facture, la correction est celle de 85-4a** (AC-3, C-4a-21 : `is_no_op_change` y compare `price_type` et
    `vat_code_id`, sur les lignes telles qu'elles seraient écrites ; « une seule correction, ici ; 88-3a n'en garde que son
    test ») : l'étape 0 relit `invoices.rs:1167` et cite la ligne ; si le type n'y est pas, 88-3a l'ajoute (même défaut que
    celui corrigé par 16-1a pour le compte et par 49-1a pour le type de ligne), sans second correctif. Le test d'AC-19 reste ici : il ne s'écrit qu'une fois
    `gross` accepté (AC-14), avant quoi aucun `PUT` ne peut changer le type. Test : `PUT` ne changeant que `priceType`
    (`net` → `gross`, puis retour) → version incrémentée, type relu, `total_amount` et pied changés. (Le même défaut pour
    `vat_code_id`, posé par 85-2 et écrit par 85-4a, est signalé à 85-4a — « À reprendre ailleurs ».)
    **Même défaut, deux autres comparateurs** (validation P2) : `products::is_no_op_change` (`products.rs:292-298`) compare
    nom, description, prix, taux et compte, **pas le `price_type`** ; jusqu'à 88-3a l'article n'admet que `net`, si bien
    que le trou est muet ; dès que `gross` est accepté (AC-14), un `PUT /api/v1/products` qui ne change que `priceType`
    serait rendu `200` sans rien écrire, sans audit, et l'article garderait l'ancien type — donc les lignes ajoutées
    depuis lui aussi. 88-3a y ajoute `price_type` si 85-2 ou 85-4a ne l'ont pas fait (étape 0, ligne lue citée). De même,
    `company_invoice_settings::is_no_op_change` (`company_invoice_settings.rs:406`) doit comparer
    `default_product_price_type` et `price_display` : 85-2 (AC-9, son test M5) les y ajoute ; recontrôlé à l'étape 0 ; s'il
    manque, 88-3a l'ajoute au comparateur (code, non migration). Tests : `PUT` d'article ne changeant que `priceType` (`net` → `gross`) →
    version incrémentée, audit écrit, type relu ; `PUT` des réglages ne changeant que `priceDisplay`, puis que
    `defaultProductPriceType` (`net` → `gross`) → de même.
20. **AC-20 — Lecture par le serveur MCP et `lineTotal`.** Le `total` d'une ligne `gross` est son montant **TTC** : l'API (`lineTotal`
    à côté de `priceType`, `docs/api-external.md`, AC-17) et le serveur MCP (`kesh_facture`, `LigneFacture`, `mcp/outils/factures.rs:237`)
    le disent. `LigneFacture` gagne le champ `type_prix`, **rendu `typePrix`** (`net` | `gross`) sur chaque ligne — la macro
    `sortie!` sérialise en camelCase (`mcp/sortie.rs:97-104`), comme `type_ligne` rendu `typeLigne` par la 49-1a (D14) ;
    le type du champ est l'enum `PriceType`, admise par `champ_enum!` comme `LineType` (sans quoi `exige::<T>()` ne compile
    pas) —, sans quoi un lecteur qui rapproche `total` de `montant_ht` (le HT, `Pied.net`) lirait un TTC pour un HT. Un
    ajout de clé, sans effet sur un consommateur qui ignore les clés inconnues, **avec la même exception que la 49-1a**
    (`docs/api-external.md:869`) : la clé alourdit chaque ligne d'une vingtaine d'octets et la sortie reste plafonnée à
    24 576 octets (`MCP_ENVOI_OCTETS_MAX`, `services/envois_mcp.rs:55`), si bien qu'une très longue facture qui passait de
    justesse peut être refusée « trop volumineuse » ; écrit au guide avec la mesure (lignes minimales, avant et après) au
    Dev Agent Record, renvoi à #1347. Test du rendu de l'outil sur une facture mixte (clé `typePrix` présente sur chaque
    ligne, `total` d'une ligne `gross` = son montant TTC).

### Tests prescrits (AC-18) — tests d'abord, chacun rouge sans le code

- **Vecteurs** : `pied-vecteurs.json` (85-3) reçoit au moins **quinze cas `gross`** : tout `gross` deux règles ; mixte
  au même taux ; trois taux ; deux codes au même taux ; **un code qui porte des lignes `net` et `gross`** (part exacte sur `brut_gross`) ; taux 0 ; arrondi aux 5 centimes positif et négatif ; une ligne
  de 0.01 ; quantité fractionnaire (`line_total` à 4 décimales) ; cas où `per_line` et `per_rate` diffèrent d'un
  centime. Le même fichier est lu par Vitest dans 88-3b (miroir frontal).
- Exemples chiffrés (dans le test, non recalculés) : une ligne TTC 108.10 à 8,1 % → net 100.00, TVA 8.10, brut
  108.10 ; trois lignes TTC de 10.00 à 8,1 % → `per_line` TVA 3 × 0.75 = 2.25, `per_rate` `vat_from_gross(30.00)` =
  2.25 — et un cas choisi où les deux diffèrent (à construire au test et à écrire au Dev Agent Record) ; **quatre codes de 0.05 TTC à 10 %** (la part négative d'AC-5) et un cas `per_line` à deux lignes d'un même code dont `vat_from_gross` de la somme diffère de la somme des `vat_from_gross`.
- Propriétés : `net + tva = brut` par taux et au total ; Σ `par_code.tva` = `tva` du taux ; Σ bases + Σ TVA de
  l'écriture = `Pied.brut` ; pièce sans `gross` = pied de 85-3 (aucun appel de la branche).
- Parité SQL (AC-8), validation (AC-11 : arrondi, écriture codée équilibrée, contrôlée), avoir total d'une facture
  mixte (AC-12), `total_amount` (AC-9), non-régression (AC-16), bornes (AC-15), changement du seul type d'une ligne, d'un article et des réglages (AC-19), rendu MCP (AC-20),
  ligne avec `productId` d'un article `gross` sans `priceType` (AC-14).
- Intégration avec le formulaire de l'Epic 83 : une facture TTC à deux taux validée dans une période → chiffres 200,
  303 et 313 (ou ceux de la version du formulaire à la date) justes, par `calculer_formulaire`.
- Réglage d'affichage : aller-retour, `gross` accepté, valeur hors liste `400`, Administrateur seul (`403` pour un
  Comptable), multi-société (une société ne lit ni n'écrit le réglage d'une autre).
- Multi-société : un article `gross` d'une autre société n'est ni lisible ni copiable (refus existants).
- **Mutations** (chacune doit rougir un test nommé au Dev Agent Record) : (M1) ajouter la TVA à une ligne `gross` au
  lieu de l'extraire → vecteurs ; (M2) extraire par ligne en `per_rate` → cas où les règles diffèrent ; (M3) oublier
  le `CASE` du type dans `line_ttc_sql!` → parité ; (M4) poser Σ `line_total` dans `total_amount` → AC-9 ; (M5) donner
  l'écart de répartition au plus grand brut (au lieu du plus fort reste) → le vecteur des quatre petits codes, et
  la `per_line` répartie par `vat_from_gross` de la somme d'une clé (au lieu de la somme des TVA de ligne) → AC-5 ; (M6) écrire le brut d'une
  ligne `gross` au compte de produit d'une année non servie ou d'une date non assujettie → AC-6 ; (M7) arrondir une seule
  fois le taux mixte → invariant `net + tva = brut` ; (M8) retirer `price_type` de `is_no_op_change` → AC-19 ; (M9)
  traiter l'absence de `priceDisplay` au `PUT` comme `net` → AC-13 ; (M11) prendre le brut **total** du code (lignes `net` comprises) pour part exacte de la TVA `gross` → vecteur mixte à deux codes (`RepartitionIncoherente` ou TVA fausse) ; agréger les bases d'une pièce `per_line` par (compte, code) → test des vingt lignes d'AC-6 ; (M10) retirer `price_type` de
  `products::is_no_op_change` → AC-19 (`PUT` d'article à type seul).

## Tâches

- [ ] **T0 — Étape 0 : recontrôle des interfaces** (Change Log, ligne lue citée) : colonnes et enums de 85-2 ; signature
      de `pied`, `pied_des_lignes_ttc`, `LignePied`, `TauxPied`, `CodePied` de 85-3 (paramètre `regle` présent ?) ;
      forme du miroir `per_rate` ; assembleur de l'écriture codée de 85-4a ; reprise du type par l'avoir (85-5) ;
      `price_display` posé par 85-2 ou non (AC-13) ; noms réels de `write_off_vat_shares` et des consommateurs après
      85-3. Tout écart s'écrit ici et au fichier d'epic.
- [ ] T1 — Tests d'abord (AC-18), vecteurs `gross`, fixture de non-régression (AC-16) **avant** tout code.
- [ ] T2 — Branche `gross`, fusion par taux, répartition au plus fort reste réemployée (AC-1 à AC-5).
- [ ] T3 — Bases des lignes codées et écriture non codée au net (AC-6) ; avoirs (AC-12).
- [ ] T4 — Miroir SQL, parité, `total_amount` (AC-7 à AC-9).
- [ ] T5 — Consommateurs, validation (AC-10, AC-11), inventaire clos au Dev Agent Record.
- [ ] T6 — API : levée du refus, réglage d'affichage (sites de la colonne recontrôlés, sans migration), bornes, no-op, MCP (AC-13 à AC-15, AC-19, AC-20).
- [ ] T7 — `docs/api-external.md` (AC-17) ; notes de version.

## Inventaire des sites qui calculent un montant de facture ou d'avoir (à clore au développement)

Relevé au code de la branche le 2026-12-10 (`grep -rnE
'invoice_total_ttc(_rounded)?\b|vat_breakdown_by_rate|write_off_vat_shares|invoice_rounding\b|line_vat_amount|vat_from_gross|INVOICE_TTC_[A-Z_]+|line_ttc_sql|subtotal_ht|compute_total\('
crates`, hors tests). 85-3 en convertit la plupart en appels de `pied` ; 88-3a vérifie que **chacun** lit le type
après cette conversion, et l'écrit site par site (résolu, ou angle mort assumé).

| # | Site | Calcule | Après 88-3a |
|---|---|---|---|
| 1 | `kesh-core/.../vat.rs:106, 125, 136, 166, ~229` | TTC, arrondi, TTC arrondi, récapitulatif par taux, prorata des soldes | remplacés par `pied` (85-3 AC-8) ; type lu |
| 2 | `kesh-db/.../invoices.rs:229-281, 287` | miroir SQL du TTC, TTC d'une facture | `CASE` du type (AC-7) |
| 3 | `kesh-db/.../invoices.rs:518, 793, 1416` | `total_amount` = Σ `line_total` | `Pied.net` (AC-9) |
| 4 | `kesh-db/.../invoices.rs:1959-2040` | écriture de vente (produit par compte, TVA par taux) | assembleur codé de 85-4a avec bases nettes ; ancien générateur des années non servies au net (AC-6) |
| 5 | `kesh-db/.../invoices.rs:2323-2327` | arrondi aux 5 centimes à la validation | sur `Pied.brut` (AC-11) |
| 6 | `kesh-db/.../credit_notes.rs:33-41, 199-208, 274, 396, 823-830, 860` | TTC des avoirs (SQL), TVA de l'avoir, contre-passation, lignes copiées | `pied`, type copié (AC-12) |
| 7 | `kesh-db/.../invoice_settlements.rs:~64-100, 141, 623, 630` | TTC crédité par avoir (SQL), reste dû | source unique `line_ttc_sql!` (AC-7) |
| 8 | `kesh-db/.../invoice_settlements_write.rs:725-736` | prorata de TVA d'un solde | sur le pied, type et règle lus (AC-10) |
| 9 | `kesh-db/.../reconciliation.rs:804`, `reconciliation_group_candidates.rs:216` | TTC des candidats au rapprochement | via `INVOICE_TTC_DERIVED_SQL` (AC-7) |
| 10 | `kesh-api/.../invoices.rs:329-334, 392-397` | arrondi d'un brouillon, TTC et récapitulatif de la réponse | `footer` (85-3) |
| 11 | `kesh-api/.../invoice_pdf_service.rs:69, 143-144, 470, 520` | récapitulatif, arrondi, TTC, `subtotal_ht` du PDF | `pied` ; `subtotal_ht = Pied.net` (AC-10) |
| 12 | `kesh-api/.../credit_notes.rs:109, 358` | TTC et `subtotal_ht` de l'avoir | `pied` (AC-10, AC-12) |
| 13 | `kesh-api/.../invoice_email.rs:173` | `{amount}` | `Pied.total` |
| 14 | `kesh-api/.../email_test/specimen.rs:105-107` | spécimen d'e-mail et de PDF | lignes `net` seules (spécimen fixe) : **angle mort assumé**, écrit au doc-comment |
| 15 | `kesh-api/.../reconciliation.rs:1678` | `invoiceTotalTtc` des propositions | lit `total_ttc` du dépôt (site 9) |
| 16 | `kesh-api/.../services/factures.rs` (`echeances`, l. 534) | échéancier `GET /invoices/due-dates` | via le miroir SQL (site 2) |
| 17 | `kesh-qrbill/src/types.rs:146-160`, `pdf.rs:2174` (ligne « sous-total » du PDF) | `subtotal_ht`, `vat_lines`, `total` reçus du service | aucun calcul : reçoit le pied (site 11) |
| 18 | `kesh-report/src/aged_receivables.rs` | balance âgée (SQL) | via `INVOICE_TTC_SUBQUERY_SQL` |
| 19 | `kesh-report/src/vat_report.rs:131-152, 408` | ancien rapport TVA tiré de `invoice_lines` (`/api/v1/reports/vat`, `lib.rs:1780`) | **retiré par 83-6** (partie A), déjà fusionnée sur `release/tva-81-83` (`kesh-report/src/lib.rs` n'y a plus `vat_report`, `lib.rs` plus la route) ; cette branche le reçoit à la reprise de la branche de release (C-0-1). Étape 0 : `grep -n vat_report crates/kesh-report/src/lib.rs` à zéro ; s'il est encore là, il lit `price_type` (base = `line_total − vat_from_gross` pour une ligne `gross`) |
| 20 | `kesh-api/.../mcp/outils/factures.rs:287`, `exports/csv_tables.rs` | `montant_ht`, colonnes `total_amount` | rien à changer (AC-9) |
| 21 | `kesh-core/.../purchase.rs:82-103` | factures fournisseur | hors périmètre (TVA facturée saisie, 85-7a ; 85-3 C-3-5) |
| 22 | frontend `InvoiceForm.svelte:1382` (« Total HT »), `invoices/[id]/+page.svelte:1678` (« Sous-total HT », lit `totalAmount`), `credit-notes/[id]/+page.svelte:221` | affichage | 88-3b (miroir frontal de 85-4b + branche `gross`) ; `totalAmount` servi = `Pied.net` (AC-9) |
| 23 | `kesh-db/.../invoices.rs:2313`, `credit_notes.rs:692` | `total_ht == 0` (« pièce à zéro »), Σ `line_total` lu comme un HT | **sans effet, vérifié** : `line_total ≥ 0` (CHECK), donc une somme nulle ⇔ toutes les lignes nulles, `gross` compris ; le refus du total nul suit `Pied.brut` (AC-11). ⚠️ Côté avoir, la même somme (`total_ht`, l. 692) est **réemployée** comme `credit_notes.total_amount` à l'`INSERT` (l. 823-830, commentaire « Déjà calculé en (6 bis) ») : la garde reste sur Σ `line_total`, mais `total_amount` prend `Pied.net` (AC-9, site 6) |
| 24 | `kesh-qrbill/examples/capture_qr_facture.rs:240-258` | `subtotal_ht`, TVA par ligne (formule recopiée) | **angle mort assumé** : exemple de capture, lignes `net` seules, hors production ; écrit au doc-comment |
| 25 | `kesh-api/.../mcp/outils/factures.rs:237-249, 497` | `total` d'une ligne, lu à côté de `montant_ht` | clé `typePrix` ajoutée (champ `type_prix`, AC-20) |

Chemins de création d'une facture ou d'un avoir à relire avec le type (`grep -rn "INSERT INTO invoice_lines\|INSERT INTO credit_note_lines"`) : création et modification (l. 793, 1416), duplication, avoir (l. 860), seed `kesh-seed` (lignes `net`). Chacun copie `price_type` ou prend `net`, écrit au Dev Agent Record.

## Dépendances

Ce que la fiche attend, à recontrôler par la validation et à l'étape 0 (T0) :

- **Epic 85** — **bloquant** (88-3a se développe après la reprise de l'Epic 85 dans `epic/tva-8-reste`, C-0-1) :
  - **85-2** : colonnes `price_type` (articles, lignes de facture et d'avoir), `vat_rounding` (factures, avoirs),
    `default_product_price_type`, enums `PriceType`/`VatRounding` dans `kesh-core`. **Colonne d'affichage (C-0-8, C-0-12) posée par 85-2** :
    `company_invoice_settings.price_display` dans `20261214000001` (AC-1, C-2-9), ajoutée à `is_no_op_change` des réglages
    (AC-9) ; absente à l'étape 0, c'est un écart au rapport, non une migration ici.
  - **85-3** : `pied`, `LignePied`, `TauxPied`, `CodePied`, `Pied`, `ArrondiPied` ; `pied_des_lignes_ttc` déclarée
    — `regle: VatRounding` déjà au paramètre de `pied_des_lignes_ttc` (AC-1, C-3-12, recontrôlé à l'étape 0), la fusion par
    taux dans `pied` des sous-groupes `net` et `gross`, et `repartir_au_plus_fort_reste` (AC-4, C-3-13) ; miroir SQL `per_rate` ; `pied-vecteurs.json` ; `footer` ; conversion des consommateurs
    (inventaire).
  - **85-4a** : `priceType` lu et écrit, ligne libre `net`, refus `PRICE_TYPE_NOT_SERVED` (levé ici), assembleur
    codé de l'écriture de vente, années non servies.
  - **85-5** : type et règle copiés sur l'avoir, contre-passation codée.
  - **85-6** : le PDF lit le pied ; aucune attente de calcul.
- **Epic 83** : `calculer_formulaire` (test d'intégration) — présent sur la branche.
- **Epic 84** : gel `VAT_PERIOD_FILED` sur la validation — présent (84-2).
- **Epic 86** (86-4, `ventiler_tva_comprise`) : sa branche `gross` « reprend le brut que 8.3 calcule » ; 88-3a lui
  fournit `TauxPied.brut` et `CodePied` des lignes `gross` (Σ = `footer.gross`) ; aucune attente inverse.
- **Epic 87** (reçu, 87-1a) : le transfert au règlement se fait par code sur le pied ; 88-3a ne change que la
  composition du pied ; aucune attente.
- **Epic TVA-4b** : aucune interaction.
- **88-3b** attend : `priceType` `gross` accepté, `priceDisplay` lu et écrit, `footer` servi pour les lignes `gross`,
  vecteurs `gross` dans `pied-vecteurs.json`, le choix C-3a-3 (défaut d'une ligne libre appliqué par l'écran).
- **88-4** attend : la section `docs/api-external.md` d'AC-17 et le chapitre manuel de 88-3b, qu'elle relit.
- **88-5** : les LOW hors périmètre de cette story, s'il y en a.

## Dev Notes

- **Modules** : `kesh-core` (branche, répartition), `kesh-db` (miroir SQL, `total_amount`, validation, avoirs,
  soldes), `kesh-api` (routes, refus retiré, réglage, PDF et e-mail via le pied, outil MCP `kesh_facture`),
  `kesh-report` (seulement si `vat_report.rs` n'est pas encore retiré par 83-6, site 19), `docs/`. `kesh-qrbill` ne change pas (il reçoit le pied).
- **DRY** : `vat_from_gross` est la seule extraction (déjà employée par l'assistant et le plan de codage) ; une seule
  répartition au plus fort reste (celle de 85-3, réemployée telle quelle, C-3-13 de 85-3) pour les codes et les comptes ; une seule source SQL (`line_ttc_sql!`).
- **Arrondi** : `MidpointAwayFromZero` (`Money::round_to_centimes`), comme `line_vat_amount` et `ROUND` de MariaDB
  (85-3 C-3-4).
- **Aucun nom de code** du jeu suisse en dur ; un code sans taux se reconnaît à son taux nul (catégorie absente).
- Le doc-comment du module `vat.rs` (l. 1, « Calcul de la TVA par ligne (FR55) ») et l'interdit DC7 (l. 102-105) sont
  réécrits par 85-3 ; 88-3a y ajoute la branche TTC (« TVA extraite par ligne en `per_line`, par taux en `per_rate` ;
  la base absorbe l'arrondi »), sans laisser une phrase contraire au code.
- **Audit** : aucune action neuve ; les entrées existantes des articles, factures et réglages portent `priceType` /
  `priceDisplay` (85-4a AC-2, réglages).
- **RBAC** : inchangé (articles et factures : rôles existants ; réglages de facturation : Administrateur).
- **i18n** : aucune clé serveur neuve ; le retrait de `PRICE_TYPE_NOT_SERVED` retire ses messages frontaux des quatre
  locales dans 88-3b (`sitesTotal` recompté là).
- **Manuel** : la phrase « les prix TTC viendront » de 85-4b (C-4b-3) est remplacée par le chapitre de 88-3b.
- **Captures** : aucun contrôle visible dans cette story (88-3b).
- **Gate** : la story touche `kesh-db` (repositories) — **gate complet même en cours de
  boucle** (CLAUDE.md, exception `kesh-db`).

### Dérogation à la règle de splitting

Quatre à cinq modules (`kesh-core`, `kesh-db`, `kesh-api`, `docs`, et `kesh-report` si 83-6 n'est pas encore reprise), mais un seul changement : le type d'une
ligne entre dans la définition unique du montant dû. Scinder laisserait, entre deux stories, un pied qui accepte
`gross` et des lecteurs (PDF, QR, reste dû, écriture) qui l'ignorent : des montants faux. La story est déjà découpée
serveur / écran au kickoff. Risque accepté ; la revue relit chaque site
de l'inventaire contre la parité.

## Choix autonomes et questions produit

- **C-3a-1** — `pied_des_lignes_ttc` reçoit la règle (`VatRounding`) : l'extraction dépend de la règle ; paramètre posé par
  85-3 (C-3-12, à la demande de cette fiche), recontrôlé à l'étape 0 (AC-1).
- **C-3a-2** — **Taux mixte** : deux sous-groupes par taux (`net`, `gross`), chacun arrondi au centime, puis sommés ;
  net et brut exacts, et une pièce tout `net` donne exactement le pied de 85-3. Alternative écartée : un seul arrondi
  du taux (`round(Σ net × t/100 + Σ brut × t/(100+t))`), qui ne permet pas d'écrire un brut au centime pour la part HT.
- **C-3a-3** — **Ligne libre sans `priceType` dans l'API : `net`** (comportement de 85-4a), non la convention de
  l'année ; l'écran (88-3b) préremplit le type d'une ligne libre depuis la convention de l'année (C-0-4) ; une ligne qui arrive avec un `productId` prend le type de son
  article (85-4a AC-3), un `priceType` envoyé l'emporte toujours. Motif : une
  intégration existante qui n'envoie pas le champ ne doit pas voir ses montants changer selon un réglage de l'année
  (« aucune facture HT ne change » ; aucun changement de contrat). Écart à la lettre de C-0-4, motivé : Q-3a-1.
- **C-3a-4** — **Répartition de la TVA extraite** (Q-0-1) : la fonction **unique** de plus fort reste de 85-3 (AC-4, C-3-1 révisé), réemployée telle quelle, parts fournies par l'appelant (C-3-13 de 85-3, C-3a-10) ; en `per_line`, somme des TVA de ligne ; **révisé à la validation P1** : le premier choix, écart à la clé de plus grand brut,
  départage par clé croissante, donnait une part négative pour quatre petits codes (AC-5) et divergeait de 85-3, qui l'avait déjà
  écarté (C-3-1) ; une seule règle pour les codes et les comptes, `net` et `gross`, 85-3, 86-4 et 88-3a.
- **C-3a-10** — **Aucune forme nouvelle de la répartition** (validation P3, qui retire la demande de la P2) : la fonction
  `repartir_au_plus_fort_reste(total, parts_exactes)` de 85-3 (AC-4, C-3-13) prend déjà la part exacte de l'appelant ; son
  contrat nomme 88-3a (`brut_code × tva_gross ÷ B`) et 86-4a (prorata du HT). 88-3a fournit donc les parts `gross`
  (AC-5, AC-6) et ne demande aucun changement à 85-3. La part est celle des **seules lignes `gross`** (`brut_gross`),
  non le brut total du code : le libellé « `brut_code` » de 85-3 (AC-4) s'entend ainsi pour 88-3a.
- **C-3a-5** — Le miroir SQL ne calcule que le TTC, où une ligne `gross` vaut son `line_total` : aucune division SQL,
  aucun risque de précision intermédiaire ; net et TVA restent en Rust.
- **C-3a-6** — `total_amount` reste le HT comptable (`Pied.net`), pour tous ses lecteurs existants (MCP, exports, tri).
- **C-3a-7** — Pièces que 85-4a ne code pas (années non servies : TDFN, taux forfaitaire, reçu ; dates non assujetties) : produit écrit au net du pied, jamais au brut ; la
  comptabilisation TVA comprise de la TDFN reste celle de l'Epic 86.
- **C-3a-8** — Le spécimen d'e-mail (`email_test/specimen.rs`) reste en lignes `net` : angle mort assumé, écrit.
- **C-3a-9** — `PRICE_TYPE_NOT_SERVED` est retiré (variante, mappage, guide), non gardé inaccessible : un code mort
  documenté tromperait un intégrateur.
- **Q-3a-1** — Faut-il que l'API applique, à une ligne libre sans `priceType`, la convention de l'année
  (`vat_years.prices_include_vat`) ? Tranché : **non** (C-3a-3) ; l'écran le fait. Changer ce défaut serait un
  changement de contrat, à traiter à part.
- **Q-3a-2** — Taux mixte : arrondi par sous-groupe (C-3a-2) plutôt qu'un seul arrondi du taux. Tranché ainsi ; la
  décision « au centime par taux » est tenue (le montant de chaque taux est au centime).
- **Q-3a-3** — Le réglage d'affichage change-t-il un montant ? Tranché : **non**, il ne change que la présentation
  (88-3b) ; le pied montre toujours net, TVA par taux et brut (décision du 2026-12-06 ; `droit-tva.md` § 1.2 : les mentions de l'art. 26 LTVA ne sont dues que sur demande du destinataire).

## Notes de version

- **Prix saisis TVA comprise** : un article et une ligne de facture peuvent porter un prix TTC (`priceType =
  "gross"`) ; Kesh extrait la TVA au pied (par ligne pour les pièces d'avant l'Epic 85, par taux pour les neuves) et
  comptabilise la base nette. **Aucune facture ni aucun avoir aux prix HT ne change de montant.**
- API : `priceType = "gross"` accepté (articles, lignes, réglage du type par défaut) ; `400 PRICE_TYPE_NOT_SERVED`
  retiré ; réglage `priceDisplay` aux réglages de facturation. Ajouts, sans rupture.
- MCP : `kesh_facture` gagne `typePrix` sur chaque ligne (`net` | `gross`) ; le `total` d'une ligne TTC est son montant
  TTC, `montantHt` reste le HT. API : `lineTotal` d'une ligne TTC est son montant TTC, `totalAmount` reste le HT. Ajout de clé, avec la même exception de plafond de sortie que `typeLigne` (`docs/api-external.md`).
- Un `PUT` de brouillon, d'article ou de réglages qui ne change que le type de prix (ou l'affichage) est **enregistré**,
  audité, et le type relu : il n'est pas pris pour « sans changement ». (Aucun correctif visible : jusqu'ici seul `net` était
  admis, le défaut n'était pas atteignable.)
- Aucune migration dans cette story (colonne d'affichage posée par l'Epic 85).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif), après le réalignement du reste sur l'Epic 85
  (`5a341ac41`). Statut `drafted`.
- 2026-12-10 — Site 19 de l'inventaire : `vat_report.rs` est retiré par 83-6, présente sur `release/tva-81-83` mais pas
  encore sur cette branche (constat fait en écrivant 88-4) ; la mention « absent de l'inventaire de 85-3 » est retirée.
- 2026-12-10 — Validation P1 : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW avant remédiation ; passe complète (P1), modèle B.
  Remédié dans la fiche : AC-5 et AC-6 — répartition de la TVA extraite au **plus fort reste** (fonction unique de 85-3,
  réemployée) et, en `per_line`, somme des TVA de ligne, au lieu de « l'écart au plus grand brut » qui rendait une part
  négative et divergeait de 85-3/86-4 (HIGH ; C-3a-4 révisé) ; AC-19 (neuf) — `is_no_op_change` ne comparait pas le
  `price_type` : un `PUT` ne changeant que le type était rendu `200` sans rien enregistrer (HIGH ; M8) ; Contexte, AC-14 et
  C-3a-3 — le type passe aussi par le `productId` transitoire de 85-4a AC-3, la fiche disait « par le client » (MEDIUM) ;
  AC-13 — `priceDisplay` facultatif et préservé au `PUT`, route fermée aux clés (MEDIUM ; M9), sites de la colonne
  (entité, dépôt, export CSV de souveraineté et sa garde, fixtures, seed) et horodatage de la migration postérieur aux
  autres epics (MEDIUM, LOW) ; AC-6 et C-3a-7 — l'ancien générateur sert aussi les dates non assujetties (MEDIUM) ;
  AC-20 (neuf) — `type_prix` sur les lignes de l'outil MCP, `lineTotal` d'une ligne `gross` documenté (MEDIUM, AC-17).
  LOW : `B` défini pour les deux règles (AC-2, AC-4), règle et filtre `priced` du prorata des soldes (AC-10), règle
  stockée à la modification (AC-9), inventaire complété (sites 23 à 25, `pdf.rs:2174`, `credit_notes.rs:823`, pages de
  détail), art. 26 LTVA (« sur demande du destinataire », `droit-tva.md` § 1.2). Les AC-1 à AC-18 gardent leur numéro
  (88-3b, 88-4 et 88-5 citent AC-1, AC-13). Statut `drafted` (deux HIGH et des MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P2 : 0 CRITICAL, 1 HIGH, 2 MEDIUM, 7 LOW avant remédiation ; passe ciblée (P2), modèle A,
  braquée sur la remédiation de la P1. Remédié dans la fiche : AC-19 étendu — `products::is_no_op_change`
  (`products.rs:292-298`) ne compare pas `price_type`, muet tant que l'article n'admet que `net`, ouvert dès qu'AC-14
  accepte `gross` ; les réglages (`default_product_price_type`, `price_display`) recontrôlés à l'étape 0 et posés dans
  la branche migration d'AC-13 (HIGH, résidu de la remédiation P1 de HIGH-2 : le symptôme n'avait pas été grepé dans les
  autres comparateurs ; M10) ; AC-5 et C-3a-10 (neuf) — la fonction unique de plus fort reste prend la forme générique
  « au prorata d'un total donné », la part tirée du taux de 85-3 AC-4 ne servant ni `gross` ni la répartition entre
  comptes (MEDIUM, issu de la remédiation P1 de HIGH-1) ; AC-20 — clé rendue `typePrix` (camelCase de `sortie!`),
  `champ_enum!` pour `PriceType`, exception du plafond de 24 576 octets à écrire au guide comme pour la 49-1a (MEDIUM,
  issu de la remédiation P1 de MEDIUM-7). LOW : taux en « 8,1 % » (C-0-10) ; renvois à 85-4a AC-13 (non AC-12) ;
  `invoices.rs:1167` ; AC-6 — seule la part `gross` de la TVA d'un code se répartit entre comptes ; AC-17 — une ligne
  renvoyée sans `priceType` au `PUT` redevient `net` ; site 23 — `total_ht` de l'avoir réemployé comme `total_amount` ;
  Contexte et Dépendances — `price_display` désormais posé par 85-2 (C-2-9), C-0-9 cité. Signal de découpage levé
  (HIGH → HIGH, dont un résidu de remédiation) : scinder en 88-3a1 (kesh-core) et 88-3a2 (db, api, MCP, réglage) est
  proposé au Project Lead. Statut `drafted` (un HIGH et deux MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P3 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 1 LOW avant remédiation ; passe ciblée (P3), modèle C,
  braquée sur la remédiation de la P2. Vérifications de la P2 justes au code (`grep -nF` et lectures) : `products.rs:292-298`,
  `company_invoice_settings.rs:406`, `invoices.rs:1167`, `sortie!` en camelCase (`mcp/sortie.rs`), `LineType` admis par
  `champ_enum!`, `MCP_ENVOI_OCTETS_MAX` (`envois_mcp.rs:55`), `docs/api-external.md:869`, `settings_snapshot_json` (`:188`),
  `serialize_company_invoice_settings_csv` (`csv_tables.rs:1474`), 85-2 (M5, C-2-9, AC-1 `price_display`) ; aucun résidu de
  « 8.1 % », « 1164 », « 85-4a AC-12 » ni « non posée ». Remédié dans la fiche : (MEDIUM, né de la remédiation P2 de
  MEDIUM-1) AC-5, C-3a-4, C-3a-10 et Dev Notes — la P2 demandait à 85-3 une forme qui divise en interne ; or 85-3 AC-4 et
  C-3-13 fixent `repartir_au_plus_fort_reste(total, parts_exactes)`, l'appelant fournissant la part exacte, et nomment 88-3a
  (`brut_code × tva_gross ÷ B`) : la demande est retirée, la part `gross` est fournie par l'appelant, et B nul est traité
  (LOW) ; (MEDIUM, fiche d'origine) AC-13, Contexte, Dépendances, T6, Dev Notes et gate — la migration conditionnelle de
  `price_display` est retirée, conformément à C-0-12 et aux reprises croisées (« aucune migration conditionnelle dans
  88-3a ») ; son absence à l'étape 0 devient un écart au rapport ; les sites de la colonne sont dits posés par 85-2 et
  recontrôlés ; AC-19 — le comparateur des réglages est recontrôlé, ajouté au code s'il manque (non une migration) ;
  (MEDIUM, reprise non appliquée) Notes de version — `typePrix` et sens de `lineTotal` (AC-20), correction du `PUT` qui ne
  changeait que le type de prix (AC-19), reprise croisée de 88-3a. Signal de découpage (C-0-13) : un MEDIUM né d'une
  remédiation reste ; la couture 88-3a1 / 88-3a2 est proposée au Project Lead, à arbitrer. Statut `drafted` (trois MEDIUM :
  une passe de plus est requise).
- 2026-12-10 — Validation P4 : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 2 LOW avant remédiation ; passe ciblée (P4), modèle B,
  braquée sur la remédiation de la P3. Lue au code et aux fiches 85-2, 85-3 (C-3-12, C-3-13, AC-4), 85-4a (AC-8, C-4a-21,
  C-4a-25) : `repartir_au_plus_fort_reste(total, parts_exactes)`, `pied(lignes, regle, arrondi_5ct)`, `RepartitionIncoherente`,
  `price_display` (85-2 AC-1, C-2-9) justes ; plus aucune migration conditionnelle ni « 8.1 % ». Remédié : (MEDIUM, né de la
  remédiation P3) AC-5, C-3a-10, AC-18 (M11) — `brut_code` désignait deux grandeurs, la part exacte de la TVA `gross` devant
  porter sur les seules lignes `gross` (`brut_gross`) faute de quoi Σ parts exactes ≠ `tva_gross` pour un code mixte ;
  (MEDIUM, fiche d'origine périmée par 85-3 P5) AC-1, C-3a-1, Dépendances, table du Contexte — la règle est déjà au paramètre
  de 85-3, `RefusPied` garde `RepartitionIncoherente` (enum non vide, `pied` reste un `Result`) ; (MEDIUM, reprise de 85-4a)
  AC-6 — pièce `per_line` : une base par ligne chiffrée (C-4a-25), non agrégée, sinon `VAT_AMOUNT_DEVIATION` sur une pièce
  juste ; (MEDIUM, né de la remédiation P3) AC-19 — la correction du comparateur des lignes de facture est celle de 85-4a, 88-3a
  n'en garde que le test ; Notes de version — « Corrigé » retiré (défaut inatteignable tant que seul `net` était admis) et clé
  MCP `total`/`montantHt` distinguée de `lineTotal`/`totalAmount` (LOW). Signal de découpage : levé de nouveau (deux
  MEDIUM nés de remédiations) ; la couture 88-3a1 / 88-3a2 reste proposée au Project Lead. Statut `drafted` (quatre MEDIUM :
  une passe de plus est requise).
