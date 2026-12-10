# Story 88-3a2 : Prix TVA comprise — validation, API, MCP et réglage

Status: ready-for-dev

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.3, côté serveur ;
plan des factures, points 12 à 14). **Issue du découpage de 88-3a** (C-0-15 du registre) ; **dépend de 88-3a1** (le
calcul pur : branche `gross` du pied). Écrans : 88-3b. **Aucune migration** : la colonne d'affichage est posée par
l'Epic 85 (C-0-12, 85-2 AC-1 ; présence recontrôlée à l'étape 0, AC-8). Story des **consommateurs** du pied : bases des
lignes codées à la validation, miroir SQL, totaux stockés, avoirs, API, serveur MCP et réglage d'affichage.

## Correspondance avec la fiche 88-3a

Chaque AC, test et mutation de 88-3a est dans exactement une des deux fiches (88-3a1 ou 88-3a2).

| 88-3a | 88-3a2 | Objet |
|---|---|---|
| AC-6 | AC-1 | bases des lignes codées, ancien générateur au net |
| AC-7 | AC-2 | miroir SQL |
| AC-8 | AC-3 | parité étendue |
| AC-9 | AC-4 | HT stocké (`total_amount`) |
| AC-10 | AC-5 | un seul calcul du montant dû (inventaire) |
| AC-11 | AC-6 | validation |
| AC-12 | AC-7 | avoirs |
| AC-13 | AC-8 | réglage d'affichage `priceDisplay` |
| AC-14 | AC-9 | `gross` accepté, levée de `PRICE_TYPE_NOT_SERVED` |
| AC-15 | AC-10 | bornes |
| AC-16 | AC-11 | non-régression des pièces HT |
| AC-17 | AC-12 | `docs/api-external.md` |
| AC-19 | AC-13 | changer le seul type est une modification (`is_no_op_change`) |
| AC-20 | AC-14 | serveur MCP (`typePrix`) et `lineTotal` |
| AC-18 (propriété Σ bases, parité, validation, avoir, non-régression, bornes, no-op, MCP, `productId`, Epic 83, réglage, multi-société) | AC-15 | tests prescrits côté serveur |
| M3, M4, M6, M8, M9, M10 | M3, M4, M6, M8, M9, M10 | mutations |
| M11 (seconde moitié : bases `per_line` agrégées par (compte, code)) | M11b | mutation des bases |
| AC-1 à AC-5, reste d'AC-18, M1, M2, M5, M7, M11 (première moitié) | — | **88-3a1** |

Choix portés ici : **C-3a-3, C-3a-5, C-3a-6, C-3a-7, C-3a-8, C-3a-9** (identifiants gardés, cités ailleurs), et
**C-3a2-1** (neuf, découpage), **C-3a2-2 à C-3a2-4** (neufs, validation P1), **C-3a2-5** (neuf, validation P2). Questions : **Q-3a-1, Q-3a-3**. Sections reprises entières de 88-3a : inventaire des
sites, notes de version.

## Story

En tant que **comptable d'une société qui vend à des particuliers à prix affichés TVA comprise**,
je veux **saisir un article ou une ligne de facture à son prix TVA comprise, et que Kesh comptabilise la base et la TVA
justes à la validation, partout avec le même montant dû**,
afin que **le prix TTC que j'ai fixé soit exactement celui que le client paie, que le pied montre net, TVA par taux et
brut (décision du 2026-12-06 ; les mentions de l'art. 26 LTVA, que le destinataire peut exiger, y figurent), et
qu'aucune facture aux prix HT ne change d'un centime**.

## Contexte

### Les décisions qui font foi

- **Décision du 2026-12-06** (plan des factures, points 12 à 14) et `droit-tva.md` § 1.2 : voir 88-3a1 § *Contexte*
  (mêmes décisions, recopiées là).
- Registre du reste (réaligné sur l'Epic 85, commit `5a341ac41`) : **C-0-3** (noms de l'Epic 85), **C-0-4** (type
  d'une ligne libre selon la convention de l'année), précisé par **C-0-9** (cette convention ne vaut qu'à l'écran ; à
  l'API, une ligne sans `priceType` reste `net`, ou prend le type de l'article de son `productId` : C-3a-3), **C-0-5**
  (arrondi de l'Epic 85 figé sur la pièce), **C-0-8** (affichage HT ou TTC de la société), **C-0-12** (colonne
  d'affichage posée par 85-2), **C-0-15** (découpage).

### Ce que pose l'Epic 85 (branche `epic/tva-5-documents`, fiches `drafted` au 2026-12-10, non développées)

| L'Epic 85 livre | Fiche | Ce que 88-3a2 en fait |
|---|---|---|
| `products.price_type`, `invoice_lines.price_type`, `credit_note_lines.price_type` (`net`, `gross`, `CHECK` à deux valeurs, défaut `net`) ; `invoices.vat_rounding`, `credit_notes.vat_rounding` (`per_line`, `per_rate`) ; `company_invoice_settings.default_product_price_type` | 85-2 AC-1, AC-8 | les lit ; aucune colonne neuve pour eux |
| miroir SQL branché sur `vat_rounding`, `gross` traité comme `net` avec un test qui documente l'extension due par 8.3 ; `footer` en lecture | 85-3 | étend le miroir, sert le `footer` des lignes `gross` |
| refus `400 PRICE_TYPE_NOT_SERVED` sur l'article, la ligne de facture, les réglages | 85-4a AC-1, AC-3, AC-13 (registre 85 C-0-7) | le lève |
| type de l'article copié sur la ligne par le `productId` transitoire (la ligne n'a **pas** de lien persisté à l'article, voir plus bas), un `priceType` envoyé l'emportant ; ligne libre `net` ; écriture de vente codée : base par (compte, code), une TVA par code (`par_code`) | 85-4a AC-3, AC-8 | reçoit les bases des lignes `gross` (AC-1, fonction de C-3a2-2) |
| ligne d'avoir héritant du code, du taux, du type et de la règle d'arrondi | 85-5 | rend juste l'avoir d'une ligne `gross` (AC-7) |
| PDF : pied net, TVA par taux, brut | 85-6 | le PDF lit le pied, rien à recalculer (88-3b montre l'affichage) |
| colonne d'affichage HT ou TTC `company_invoice_settings.price_display`, `PriceDisplay`, ajout à `is_no_op_change` et à l'instantané d'audit des réglages | 85-2 AC-1, AC-7, AC-8, AC-9, C-2-9 (**posée** par la fiche depuis sa validation P6, à recontrôler à l'étape 0) | la lit et l'écrit par l'API ; aucune migration ici (C-0-12) ; absente à l'étape 0 : écart au rapport (AC-8) |

Et de **88-3a1** : la branche `gross` de `pied` (TVA extraite selon la règle, taux mixte, `CodePied` avec la part
`gross` de la TVA d'un code), réemployée ici sans seconde formule.

### Le code de la branche aujourd'hui (`epic/tva-8-reste` = tête de `epic/tva-4-depots` + kickoff), lignes lues

- `crates/kesh-core/src/accounting/vat.rs` : `invoice_total_ttc` (l. 106) ; `invoice_rounding` (l. 125) ;
  `invoice_total_ttc_rounded` (l. 136) ; `vat_breakdown_by_rate` (l. 166) ; `write_off_vat_shares` (après l. 210) ;
  `MAX_LINE_TOTAL` exigé par `vat_from_gross` (l. 70-72). 85-3 remplace ces helpers par `pied` (son AC-8).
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
  `product_id` ; le formulaire copie `unitPrice` et `vatRate` de l'article
  (`frontend/src/lib/components/invoices/ProductPicker.svelte:113`). Le type de l'article passe sur la ligne par le
  **`productId` transitoire** de la ligne envoyée (85-4a AC-3, jamais persisté) : un `priceType` envoyé l'emporte ;
  absent, la ligne prend celui de l'article désigné par `productId` ; sans `productId`, `net`. L'écran envoie
  `productId` pour une ligne ajoutée depuis un article (88-3b).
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

### Les bases des lignes codées

1. **AC-1 — Bases des lignes codées.** **Une seule fonction pure** (C-3a2-2 ; `kesh-core`, à côté du pied, nom au
   développement, p. ex. `bases_nettes_des_lignes`) rend, pour une pièce, la **base nette** et la **part de TVA** de
   chaque ligne `gross`, selon la règle de la pièce ; elle est appelée par **tous** les sites qui écrivent un produit
   ou une contre-passation d'une pièce à lignes `gross` — l'assembleur codé de 85-4a, l'ancien générateur, le repli
   de l'avoir (AC-7) — et laissée à la reprise de 86-4a (`ventiler_tva_comprise`, branche `gross`, « À reprendre
   ailleurs »). Aucun site ne répartit une TVA de son côté. **La part `gross` d'un code** (`tva_gross(code)`,
   `brut_gross(code)`) se lit par la **fonction publique `pied_des_lignes_ttc`** appliquée aux seules lignes `gross`
   (88-3a1 C-3a1-2) ; la fusion par taux avec les lignes `net` est celle de `pied` (85-3, C-3a1-3) : cette fiche ne
   récrit ni l'une ni l'autre. **Règle `per_rate`** : dans chaque **(taux, code)** (un code dont le taux a dérivé
   entre brouillon et validation, C-4a-8, forme deux groupes), la part `gross` de la TVA du code (jamais la TVA des
   lignes `net` du même code) se répartit entre comptes **par la même fonction de plus fort reste**
   (`repartir_au_plus_fort_reste` de 85-3, clé = compte, départage par `account_id` croissant) et `base(compte, code) =
   brut_gross(compte, code) − tva_gross(compte, code)` ; la base d'un (compte, code) qui porte aussi des lignes `net`
   y ajoute leurs montants. Parts exactes fournies : `brut_gross(compte, code) × tva_gross(code) ÷ brut_gross(code)`
   (multiplier avant de diviser). **Pièce `per_line`** (brouillon antérieur à l'Epic 85 auquel on ajoute une ligne
   `gross`, la règle étant figée par pièce) : **une base par ligne chiffrée**, comme l'écrit 85-4a (AC-8, C-4a-25,
   triées par `(account_id, code_id, position)`), sans répartition ni agrégation : base d'une ligne `gross` = `montant
   − vat_from_gross(montant, taux)`, sa TVA = `vat_from_gross` ; agréger par (compte, code) ramènerait la tolérance
   des avertissements base × taux à un centime pour un écart qui croît avec le nombre de lignes
   (`VAT_AMOUNT_DEVIATION` sur une pièce juste, motif de C-4a-25). Test : brouillon `per_line` à vingt lignes `gross`
   d'un même code, aucun avertissement. Invariants testés : Σ bases + Σ TVA = `Pied.brut` ; Σ TVA du journal = Σ
   `TauxPied.tva` ; débit de créance = `Pied.total` ; écriture équilibrée et acceptée par `controler_tva_in_tx`.
   **Propriété base × taux par groupe de code** (C-3a2-5) : l'unité comparée par l'avertissement est le **groupe d'un
   code** (`vat_group`, un par code, 85-4a AC-8), non un (compte, code) : `unites_de_comparaison`
   (`vat_lines.rs:751-785`) compare la TVA du groupe à `line_vat_amount(Σ bases du groupe, taux)`, avec la tolérance
   `tolerance_base_par_taux(n)` (`vat_lines.rs:872`, 0,01 par ligne de base du groupe ; `n` = nombre de comptes du code
   en `per_rate`, de lignes chiffrées en `per_line`) ; la répartition entre comptes ne change donc pas l'écart, seule
   la TVA du code compte. **Bornes** : une ligne `gross` seule, au plus 0,01 (`vat.rs:56-68`) ; la part `gross` d'un
   code en `per_rate`, **au plus `0,015 × (1 + taux ÷ 100) + 0,005`** (soit 0,02 pour un taux d'au plus 30 %), borne prouvée par 88-3a1 (AC-5, validation P3 ; 0,01 seulement observé sur 300 000 tirages) ;
   un code **mixte** (`net` et `gross`, deux sous-groupes arrondis chacun, 88-3a1 AC-4) cumule l'écart de sa part `net`
   (85-3 AC-4, 0,01) et celui de sa part `gross` (formule ci-dessus) : **au plus la somme des deux, plus 0,005** (l'arrondi de la somme des bases, que
   chaque borne ne compte pas), soit 0,03 sur la grille du centime pour un taux d'au plus 30 % en théorie, borne à démontrer au Dev Agent Record par le même raisonnement que 88-3a1 AC-5. Ces bornes dépassent la tolérance d'un groupe à une seule ligne de base (0,01) :
   un `VAT_AMOUNT_DEVIATION` de deux centimes au plus (taux d'au plus 30 %) est **admis** sur une pièce juste (avertissement non bloquant,
   comme C-82-5-28 ; aucune tolérance de l'Epic 81 n'est changée, C-3a2-5). Test, sur le générateur pseudo-aléatoire
   d'AC-3, codes mixtes dans un même compte et plusieurs codes au même taux compris : l'écart de chaque groupe est
   **au plus sa borne** : pour la part `gross` d'un code en `per_rate`, la formule d'AC-1 (rouge au-delà) ; pour un code mixte, la somme de ses deux parts plus 0,005 ; pour une pièce `per_line`, **la tolérance de l'avertissement** elle-même (0,01 par ligne de base du groupe), l'écart d'un code en `per_line` croissant avec son nombre de lignes et ne se bornant donc pas à 0,02 ; l'écart
   maximal observé et la part des groupes qui avertissent s'écrivent au Dev Agent Record. **Tout ce que 85-4a ne code
   pas** — les verdicts de `service_documents_codes` (85-4a AC-8) qui ne sont pas « servi » à la date du
   développement, **lus au prédicat à l'étape 0, non recopiés ici** : aujourd'hui `NonServi(NetTaxRate)`,
   `NonServi(FlatRate)` et `NonServi(Received)` (registre 85 C-0-4), que 86-4a et 87-1a changent **dans cette seule
   fonction** à leur livraison (86-4a : TDFN et forfait convenus → variante `ServiAuTauxNet`, écrite par son générateur
   au taux net et sa branche `gross` ; TDFN et forfait en reçu → `NonServi(Received { au_taux_net: true })`, noms à
   l'étape 0 ; 87-1a : reçu en méthode effective → servi) — **et les dates non assujetties**
   (85-4a AC-9, `NonAssujetti`) : l'ancien générateur écrit le produit au **net** du pied, par compte, avec les bases
   de la fonction ci-dessus sommées sur les codes (donc la même répartition que l'écriture codée), et la TVA du pied ;
   jamais le brut au compte de produit, quelle que soit la raison pour laquelle la pièce n'est pas codée. Test sur
   **chaque raison encore non servie** à l'étape 0 (une par variante de `RaisonNonServi` que le prédicat rend alors,
   et par forme d'une variante qui en porte, p. ex. `Received { au_taux_net }`,
   `VAT_DOCUMENT_NOT_CODED`) et sur une date non assujettie : si 86-4a ou 87-1a est déjà dans la branche, le test
   énumère les variantes restantes sans réécrire la condition (mutation M11 de 85-4a) ; « trois raisons » n'est pas
   un contrat de cette fiche.

### Le miroir SQL et les totaux stockés (kesh-db)

2. **AC-2 — Miroir.** Le TTC SQL d'une ligne devient, dans la **source unique** `line_ttc_sql!` (et la forme
   `per_rate` de 85-3) : `CASE WHEN <p>price_type = 'gross' THEN <p>line_total ELSE <forme existante> END` (forme
   `per_line`) ; en `per_rate`, par (pièce, taux) : `Σ montants gross + Σ montants net + ROUND(Σ montants net × taux /
   100, 2)` — ⚠️ **l'ancrage « première ligne du taux » de la forme (c) de 85-3 (AC-6, `MIN(m.id)`) se restreint
   aux lignes `net`** (prédicat de type au point d'insertion unique de 85-3 AC-7) : ancré sur toutes les lignes, un
   taux dont la première ligne est `gross` perdrait la TVA de ses lignes `net`, ou la compterait sur une ligne
   `gross`. Les expressions des factures (`INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_TTC_DERIVED_JOIN_SQL`,
   `INVOICE_TTC_DERIVED_SQL`) et des avoirs (`INVOICE_CREDITED_SUBQUERY_SQL`, `credit_note_ttc_derived_sql!`,
   `credit_note_ttc_sql!`) passent toutes par cette source (aucune recopie de la formule — l'avertissement de
   `invoices.rs:226-228`, #455). Le test `debug_assert`/de documentation posé par 85-3 (son AC-7) est remplacé par la
   parité.
3. **AC-3 — Parité étendue.** `crates/kesh-db/tests/invoice_ttc_parity.rs` et `invoice_amount_due_parity.rs` couvrent
   les deux règles × trois compositions (tout `net`, tout `gross`, mixte au même taux), factures **et** avoirs, sur
   des lignes aléatoires (quantités à 3 décimales, prix à 4) : TTC SQL = `Pied.total` Rust. **L'ordre des lignes
   est tiré aussi** (une ligne `gross` en tête d'un taux qui porte des lignes `net` : l'ancrage d'AC-2) ; un cas
   fixe à ligne `gross` première complète le générateur (mutation M12).
4. **AC-4 — HT stocké.** `invoices.total_amount` (et `credit_notes.total_amount`) reste le **HT comptable** :
   `compute_total` (l. 518, appelé l. 793 et 1416) et son symétrique des avoirs posent `Pied.net` (règle de la pièce)
   au lieu de Σ `line_total`. Une pièce sans ligne `gross` garde exactement la valeur actuelle (Σ `line_total` =
   `Pied.net` quand tout est `net` — test). À la modification d'un brouillon (l. 1416), la règle `vat_rounding` est
   celle **stockée** sur la pièce (jamais recalculée), le type et le taux ceux des lignes reçues. Les lecteurs de
   `total_amount` (MCP `montant_ht`, `mcp/outils/factures.rs:287` ; exports CSV `exports/csv_tables.rs` ; tri
   `sortBy=TotalAmount`) n'ont rien à changer.

### Les consommateurs et la validation

5. **AC-5 — Un seul calcul du montant dû.** Inventaire clos (§ *Inventaire des sites*) : chaque site qui calcule un
   montant de facture ou d'avoir passe par `pied` ou par le miroir SQL ; aucun ne lit `line_total` comme un HT
   sans le type. En particulier : `subtotal_ht` du PDF (`invoice_pdf_service.rs:520`, `credit_notes.rs:358` de
   `kesh-api`, `email_test/specimen.rs:105`) = `Pied.net` ; `{amount}` (`invoice_email.rs:173`) et la QR = `Pied.total` ;
   prorata des soldes (`invoice_settlements_write.rs:725-736`, `write_off_vat_shares` ou son remplaçant de 85-3/85-5)
   calculé sur le pied, le type et la règle de la pièce lus (`SELECT line_total, vat_rate, price_type … AND line_type =
   'priced'`, et `invoices.vat_rounding`).
6. **AC-6 — Validation.** `validate_invoice` (arrondi aux 5 centimes l. 2323-2327, ou son remplaçant de 85-3 en
   `ArrondiPied::Calcule`) calcule l'arrondi sur `Pied.brut` de la pièce, lignes `gross` comprises ; refus existants
   inchangés (`invoiceTotalZero`, `InvoiceBelowMinimum` comparé au total arrondi). Le compte d'arrondi reste
   `default_rounding_account_id`. Taux d'une ligne `gross` : contrôlé à la date comme toute ligne (`ensure_rates_valid`,
   `VatRateBasis::DocumentDate`, et le taux recalculé depuis le code par 85-4a AC-5). Le type d'une ligne est **figé**
   à la validation (le `PUT` d'une pièce validée est déjà refusé `409 ILLEGAL_STATE_TRANSITION`).
7. **AC-7 — Avoirs.** Un avoir est **total** (Q-5-1 de 85-5 : aucun avoir partiel n'existe) et reprend le type de
   chaque ligne et la règle de sa facture (85-5 AC-2). **Écriture codée** (vente codée, 85-5 AC-3) : l'avoir est le
   miroir de l'écriture de vente, lue sur l'écriture ; une vente à lignes `gross` se contre-passe donc sans calcul de
   cette fiche. **Repli** (85-5 AC-4 : vente non codée, année non servie, date non assujettie, code inutilisable) :
   l'avoir garde le générateur actuel, qui lit `line_total` par compte (`credit_notes.rs:283-287`, crédit de
   créance `total_ht + total_vat`, l. 305) ; une ligne `gross` y serait débitée **au brut** et sa TVA comptée deux
   fois. Le générateur de repli prend donc ses débits de produit des **bases de la fonction d'AC-1** (C-3a2-2),
   sommées par compte, et sa TVA de l'`expected` de 85-1/85-3 (pied de la facture, règle de la facture ;
   `credit_note_vat_by_rate`, `credit_notes.rs:198-208`, est remplacé par 85-1, à recontrôler à l'étape 0) —
   jamais un second calcul. Test : l'avoir total d'une facture mixte annule **exactement** son écriture, compte par
   compte et code par code, **dans les deux chemins** (codé et repli ; patron du test D5 de la Story 16-1a cité à
   `invoices.rs:1943-1946`) ; `credit_notes.total_amount` = `Pied.net` (AC-4).

### L'API

8. **AC-8 — Réglage d'affichage (C-0-8).** `company_invoice_settings.price_display` (`net`, `gross`, défaut `net`) :
   `GET`/`PUT` des réglages de facturation (`priceDisplay` ; `PUT` Administrateur, route **fermée aux clés d'API**, `GET`
   ouvert à toute clé, audit de l'entrée existante des réglages avec le champ neuf). **Facultatif au `PUT`** : absent du
   corps, la valeur existante est **préservée** (patron #216 de `credit_note_number_format`, et 85-4a AC-13 pour
   `defaultProductPriceType`), sans quoi un onglet ouvert avant la mise à jour ou un client qui ne le connaît pas
   remettrait l'affichage à `net` en silence ; valeur hors liste : `400 VALIDATION_ERROR`. **Aucune migration ici**
   (C-0-12 : la colonne est posée par 85-2, `20261214000001`, AC-1 et C-2-9 ; à recontrôler à l'étape 0 par
   `grep -n price_display crates/kesh-db/migrations/20261214000001_vat_documents.sql`). Si elle manque à l'étape 0, c'est
   un **écart de dépendance** : au rapport, au Project Lead, non une migration ajoutée par 88-3a2 (C-0-12 : aucune
   migration dans ce reste). **Les sites de la colonne**, posés par 85-2 (AC-7 à AC-9) et recontrôlés à l'étape 0 sans
   être réécrits : entité `CompanyInvoiceSettings` et sa mise à jour, `is_no_op_change` des réglages
   (`company_invoice_settings.rs:406`, AC-13) et l'instantané d'audit `settings_snapshot_json` (`:188`), listes de
   colonnes et `INSERT`/`UPDATE` du dépôt (`get_or_create_default_in_tx` compris), export CSV de souveraineté
   (`serialize_company_invoice_settings_csv`, `csv_tables.rs:1474` : la garde
   `chaque_colonne_du_schema_est_exportee_ou_ecartee` rougit tant qu'un en-tête ne la porte pas ; colonne neuve **en fin
   de ligne**, ordre décrit à `docs/api-external.md`, tests d'en-tête et E2E d'export), fixtures (`test_fixtures.rs`) et
   `kesh-seed`, test d'import d'une sauvegarde sans la colonne. Le serveur **stocke et rend** le réglage ; il ne change
   aucun montant (affichage : 88-3b).
9. **AC-9 — `gross` accepté.** `POST`/`PUT /api/v1/products`, lignes de `POST`/`PUT /api/v1/invoices` et
   `defaultProductPriceType` des réglages acceptent `priceType = "gross"` ; le refus `PRICE_TYPE_NOT_SERVED` est
   **retiré**, site par site : variante d'`errors.rs` et son mappage, **message de `kesh-i18n/locales/*/messages.ftl`
   dans les quatre locales** (et la garde de textes `crates/kesh-api/tests/textes_coherents.rs` si elle lit le code),
   contrôles des routes d'articles, de lignes de facture et de réglages (85-4a AC-1, AC-3, AC-13), ligne de
   `docs/api-external.md` § 10 ; et `RefusPied::TypeNonServi` si 88-3a1 l'a gardée (C-3a1-1) — aucun chemin ne
   l'émet plus (`grep -rn "PRICE_TYPE_NOT_SERVED\|TypeNonServi" crates docs frontend/src` à zéro hors historique du
   guide ; messages frontaux : 88-3b). Une ligne sans
   `priceType` : celui de l'article désigné par son `productId`, sinon `net` (85-4a AC-3), voir C-3a-3 — jamais la
   convention de l'année. Les réponses rendent `priceType` par ligne et `footer` (85-3) avec le pied servi.
10. **AC-10 — Bornes.** Le montant d'une ligne `gross` est borné comme celui d'une ligne `net` (plafonds existants de
    `routes/limits.rs`, et `MAX_LINE_TOTAL` exigé par `vat_from_gross`, `vat.rs:70-72`) : aucune panique de `Decimal`
    possible depuis l'API (test au plafond).
11. **AC-11 — Non-régression des pièces HT.** Un jeu de factures et d'avoirs `per_line` et `per_rate`, tout `net`,
    créés **avant** le code de 88-3a1 et 88-3a2 (fixture versionnée en lignes SQL telles que les écrivait le code
    d'avant 88-3a1 — pièces, lignes, écriture —, insérées telles quelles puis relues par le code neuf ; les mêmes pièces
    recréées par l'API du code neuf comparées aux mêmes littéraux ; montants figés — `totalAmount`, `totalTtc`,
    `footer`, lignes de l'écriture, montant de la QR, reste dû, échéancier `GET /invoices/due-dates`), relu après :
    **identique au centime**. Test `prix_ht_inchanges_apres_prix_ttc`. **La fixture réemploie les « totaux d'or » de
    85-3** (son AC-14, `per_line`) et y ajoute les cas `per_rate` (deux taux, arrondi à 5 centimes, ligne à 0 %, avoir
    total) ; les valeurs attendues sont des **littéraux relevés sur le dernier commit avant 88-3a1** (référence écrite
    au Dev Agent Record), non recalculés par le code de ces deux stories (88-3a1 ne les affecte pas, aucune ligne
    `gross` n'y étant atteignable, C-3a1-1, mais la relève ne se fait pas sur un arbre qui porte déjà leur code).
12. **AC-12 — `docs/api-external.md`.** Section des factures : `priceType` `gross` accepté (ligne, article, réglage),
    calcul du pied d'une ligne TTC (règle de la pièce, taux mixte, code sans taux), `lineTotal` d'une ligne `gross` =
    son montant TTC alors que `totalAmount` reste le HT (`Pied.net`), `priceDisplay` (`PUT` fermé aux clés) ; le `PUT`
    d'un brouillon **remplace les lignes** (comme pour `vatCodeId`, D5) : une ligne renvoyée sans `priceType` ni
    `productId` redevient `net`, et son montant dû change — un client renvoie le `priceType` lu au `GET` ; § 10 : retrait
    de `PRICE_TYPE_NOT_SERVED` ; mention en tête de section (« depuis la release de l'Epic 88 (reste) »). Les exemples chiffrés du guide écrivent le taux « 8,1 % ». Aucun ⚠️ de
    rupture : une valeur jusque-là refusée devient acceptée (ajout).
13. **AC-13 — Changer le seul type d'une ligne est une modification.** `is_no_op_change` (`invoices.rs:1167`) compare
    aujourd'hui description, quantité, prix, taux, compte et type de ligne, **pas le `price_type`** : un `PUT` de
    brouillon qui ne change que le type d'une ligne (même prix, même taux) serait pris pour un no-op, rendu `200` **sans
    rien enregistrer**, et la facture resterait au mauvais type. **Pour les lignes de facture, la correction est celle
    de 85-4a** (AC-3, C-4a-21 : `is_no_op_change` y compare `price_type` et `vat_code_id`, sur les lignes telles
    qu'elles seraient écrites ; « une seule correction, ici ; 88-3a n'en garde que son test ») : l'étape 0 relit
    `invoices.rs:1167` et cite la ligne ; si le type n'y est pas, 88-3a2 l'ajoute (même défaut que celui corrigé par
    16-1a pour le compte et par 49-1a pour le type de ligne), sans second correctif. Le test d'AC-13 reste ici : il ne
    s'écrit qu'une fois `gross` accepté (AC-9), avant quoi aucun `PUT` ne peut changer le type. Test : `PUT` ne changeant
    que `priceType` (`net` → `gross`, puis retour) → version incrémentée, type relu, `total_amount` et pied changés. (Le
    même défaut pour `vat_code_id`, posé par 85-2 et écrit par 85-4a, est signalé à 85-4a — « À reprendre ailleurs ».)
    **Même défaut, deux autres comparateurs** (validation P2 de 88-3a) : `products::is_no_op_change`
    (`products.rs:292-298`) compare nom, description, prix, taux et compte, **pas le `price_type`** ; jusqu'à 88-3a2
    l'article n'admet que `net`, si bien que le trou est muet ; dès que `gross` est accepté (AC-9), un
    `PUT /api/v1/products` qui ne change que `priceType` serait rendu `200` sans rien écrire, sans audit, et l'article
    garderait l'ancien type — donc les lignes ajoutées depuis lui aussi. 88-3a2 y ajoute `price_type` si 85-2 ou 85-4a ne
    l'ont pas fait (étape 0, ligne lue citée). De même, `company_invoice_settings::is_no_op_change`
    (`company_invoice_settings.rs:406`) doit comparer `default_product_price_type` et `price_display` : 85-2 (AC-9, son
    test M5) les y ajoute ; recontrôlé à l'étape 0 ; s'il manque, 88-3a2 l'ajoute au comparateur (code, non migration).
    Tests : `PUT` d'article ne changeant que `priceType` (`net` → `gross`) → version incrémentée, audit écrit, type relu ;
    `PUT` des réglages ne changeant que `priceDisplay`, puis que `defaultProductPriceType` (`net` → `gross`) → de même.
14. **AC-14 — Lecture par le serveur MCP et `lineTotal`.** Le `total` d'une ligne `gross` est son montant **TTC** :
    l'API (`lineTotal` à côté de `priceType`, `docs/api-external.md`, AC-12) et le serveur MCP (`kesh_facture`,
    `LigneFacture`, `mcp/outils/factures.rs:237`) le disent. `LigneFacture` gagne le champ `type_prix`, **rendu
    `typePrix`** (`net` | `gross`) sur chaque ligne — la macro `sortie!` sérialise en camelCase
    (`mcp/sortie.rs:97-104`), comme `type_ligne` rendu `typeLigne` par la 49-1a (D14) ; le type du champ est l'enum
    `PriceType` de `kesh-core` (85-2 AC-8), admise par `champ_enum!` comme `LineType` (sans quoi `exige::<T>()` ne
    compile pas ; il lui faut un `Serialize` dérivé en minuscules, `net` | `gross` : recontrôlé à l'étape 0) —, sans quoi un
    lecteur qui rapproche `total` de `montant_ht` (le HT, `Pied.net`) lirait un TTC pour un HT. Un ajout de clé, sans
    effet sur un consommateur qui ignore les clés inconnues, **avec la même exception que la 49-1a**
    (`docs/api-external.md:869`) : la clé alourdit chaque ligne d'une vingtaine d'octets et la sortie reste plafonnée à
    24 576 octets (`MCP_ENVOI_OCTETS_MAX`, `services/envois_mcp.rs:55`), si bien qu'une très longue facture qui passait
    de justesse peut être refusée « trop volumineuse » ; écrit au guide avec la mesure (lignes minimales, avant et après)
    au Dev Agent Record, renvoi à #1347. Test du rendu de l'outil sur une facture mixte (clé `typePrix` présente sur
    chaque ligne, `total` d'une ligne `gross` = son montant TTC) ; les tests existants qui mesurent la sortie de
    `kesh_facture` (`crates/kesh-api/tests/mcp_outils_e2e.rs:2861-2935` : au moins 40 lignes servies, facture des
    pièges sous le plafond) sont recalés sur les deux clés.

### Tests prescrits (AC-15) — tests d'abord, chacun rouge sans le code

15. **AC-15 — Tests côté serveur.** (Vecteurs, exemples chiffrés et propriétés du pied : 88-3a1 AC-6.)

- Propriété de l'écriture : Σ bases + Σ TVA de l'écriture = `Pied.brut`, et écart base × taux de chaque groupe de code
  au plus sa borne (AC-1, C-3a2-5), sur le générateur pseudo-aléatoire d'AC-3, codes mixtes compris ; la fonction des bases (C-3a2-2) a ses vecteurs
  propres (plus fort reste entre comptes, part nulle, `per_line` une base par ligne, deux taux sous un code).
- Parité SQL (AC-3), validation (AC-6 : arrondi, écriture codée équilibrée, contrôlée), avoir total d'une facture
  mixte (AC-7), `total_amount` (AC-4), non-régression (AC-11), bornes (AC-10), changement du seul type d'une ligne, d'un
  article et des réglages (AC-13), rendu MCP (AC-14), ligne avec `productId` d'un article `gross` sans `priceType`
  (AC-9).
- Intégration avec le formulaire de l'Epic 83 : une facture TTC à deux taux validée dans une période → chiffres 200,
  303 et 313 (ou ceux de la version du formulaire à la date) justes, par `calculer_formulaire`.
- Réglage d'affichage : aller-retour, `gross` accepté, valeur hors liste `400`, Administrateur seul (`403` pour un
  Comptable), multi-société (une société ne lit ni n'écrit le réglage d'une autre).
- Multi-société : un article `gross` d'une autre société n'est ni lisible ni copiable (refus existants).
- **Mutations** (chacune doit rougir un test nommé au Dev Agent Record) : (M3) oublier le `CASE` du type dans
  `line_ttc_sql!` → parité ; (M4) poser Σ `line_total` dans `total_amount` → AC-4 ; (M6) écrire le brut d'une ligne
  `gross` au compte de produit d'une année non servie ou d'une date non assujettie → AC-1 ; (M8) retirer `price_type`
  de `is_no_op_change` → AC-13 ; (M9) traiter l'absence de `priceDisplay` au `PUT` comme `net` → AC-8 ; (M10) retirer
  `price_type` de `products::is_no_op_change` → AC-13 (`PUT` d'article à type seul) ; (M11b) agréger les bases d'une
  pièce `per_line` par (compte, code) → test des vingt lignes d'AC-1 ; (M12) ancrer le terme de TVA `per_rate` du
  miroir sur toutes les lignes et non sur les `net` → cas fixe à ligne `gross` première (AC-3) ; (M13) débiter le brut
  d'une ligne `gross` au compte de produit dans le repli de l'avoir → avoir total d'une facture mixte, chemin repli
  (AC-7) ; (M14) calculer `subtotal_ht` du PDF, de l'avoir ou de l'e-mail comme Σ `line_total` → test du pied servi
  (AC-5) ; (M15) retirer `type_prix` de la sortie de `kesh_facture` → test du rendu (AC-14).

## Tâches

- [ ] **T0 — Étape 0 : recontrôle des interfaces** (Change Log, ligne lue citée) : colonnes de 85-2 ; branche `gross`
      de 88-3a1 servie, `CodePied` avec la part `gross` d'un code, sort de `RefusPied::TypeNonServi` (C-3a1-1) ; forme
      du miroir `per_rate` ; assembleur de l'écriture codée de 85-4a ; reprise du type par l'avoir (85-5) ;
      `price_display` posé par 85-2 ou non (AC-8) ; noms réels de `write_off_vat_shares` et des consommateurs après
      85-3 ; verdicts non servis de `service_documents_codes` (AC-1) ; `PriceType` sérialisable en minuscules (AC-14) ;
      `credit_note_vat_by_rate` remplacé par 85-1 (AC-7) ; `products::is_no_op_change` (`products.rs:292`) : `price_type`
      comparé ? (AC-13). Tout écart s'écrit ici et au fichier d'epic.
- [ ] T1 — Tests d'abord (AC-15), fixture de non-régression (AC-11) **avant** tout code.
- [ ] T2 — Fonction pure des bases nettes (C-3a2-2), bases des lignes codées et écriture non codée au net (AC-1) ; avoirs, repli compris (AC-7).
- [ ] T3 — Miroir SQL, parité, `total_amount` (AC-2 à AC-4).
- [ ] T4 — Consommateurs, validation (AC-5, AC-6), inventaire clos au Dev Agent Record.
- [ ] T5 — API : levée du refus, réglage d'affichage (sites de la colonne recontrôlés, sans migration), bornes, no-op,
      MCP (AC-8 à AC-10, AC-13, AC-14).
- [ ] T6 — `docs/api-external.md` (AC-12) ; notes de version.

## Inventaire des sites qui calculent un montant de facture ou d'avoir (à clore au développement)

Relevé au code de la branche le 2026-12-10 (`grep -rnE
'invoice_total_ttc(_rounded)?\b|vat_breakdown_by_rate|write_off_vat_shares|invoice_rounding\b|line_vat_amount|vat_from_gross|INVOICE_TTC_[A-Z_]+|line_ttc_sql|subtotal_ht|compute_total\('
crates`, hors tests). 85-3 en convertit la plupart en appels de `pied` ; 88-3a2 vérifie que **chacun** lit le type
après cette conversion, et l'écrit site par site (résolu, ou angle mort assumé).

| # | Site | Calcule | Après 88-3a2 |
|---|---|---|---|
| 1 | `kesh-core/.../vat.rs:106, 125, 136, 166, ~229` | TTC, arrondi, TTC arrondi, récapitulatif par taux, prorata des soldes | remplacés par `pied` (85-3 AC-8), branche `gross` de 88-3a1 ; type lu |
| 2 | `kesh-db/.../invoices.rs:229-281, 287` | miroir SQL du TTC, TTC d'une facture | `CASE` du type (AC-2) |
| 3 | `kesh-db/.../invoices.rs:518, 793, 1416` | `total_amount` = Σ `line_total` | `Pied.net` (AC-4) |
| 4 | `kesh-db/.../invoices.rs:1959-2040` | écriture de vente (produit par compte, TVA par taux) | assembleur codé de 85-4a avec bases nettes ; ancien générateur des années non servies au net (AC-1) |
| 5 | `kesh-db/.../invoices.rs:2323-2327` | arrondi aux 5 centimes à la validation | sur `Pied.brut` (AC-6) |
| 6 | `kesh-db/.../credit_notes.rs:33-41, 199-208, 274, 396, 823-830, 860` | TTC des avoirs (SQL), TVA de l'avoir, contre-passation, lignes copiées | `pied`, type copié (AC-7) |
| 7 | `kesh-db/.../invoice_settlements.rs:~64-100, 141, 623, 630` | TTC crédité par avoir (SQL), reste dû | source unique `line_ttc_sql!` (AC-2) |
| 8 | `kesh-db/.../invoice_settlements_write.rs:725-736` | prorata de TVA d'un solde | sur le pied, type et règle lus (AC-5) |
| 9 | `kesh-db/.../reconciliation.rs:804`, `reconciliation_group_candidates.rs:216` | TTC des candidats au rapprochement | via `INVOICE_TTC_DERIVED_SQL` (AC-2) |
| 10 | `kesh-api/.../invoices.rs:329-334, 392-397` | arrondi d'un brouillon, TTC et récapitulatif de la réponse | `footer` (85-3) |
| 11 | `kesh-api/.../invoice_pdf_service.rs:69, 143-144, 470, 520` | récapitulatif, arrondi, TTC, `subtotal_ht` du PDF | `pied` ; `subtotal_ht = Pied.net` (AC-5) |
| 12 | `kesh-api/.../credit_notes.rs:109, 358` | TTC et `subtotal_ht` de l'avoir | `pied` (AC-5, AC-7) |
| 13 | `kesh-api/.../invoice_email.rs:173` | `{amount}` | `Pied.total` |
| 14 | `kesh-api/.../email_test/specimen.rs:105-107` | spécimen d'e-mail et de PDF | lignes `net` seules (spécimen fixe) : **angle mort assumé**, écrit au doc-comment |
| 15 | `kesh-api/.../reconciliation.rs:1678` | `invoiceTotalTtc` des propositions | lit `total_ttc` du dépôt (site 9) |
| 16 | `kesh-api/.../services/factures.rs` (`echeances`, l. 534) | échéancier `GET /invoices/due-dates` | via le miroir SQL (site 2) |
| 17 | `kesh-qrbill/src/types.rs:146-160`, `pdf.rs:2174` (ligne « sous-total » du PDF) | `subtotal_ht`, `vat_lines`, `total` reçus du service | aucun calcul : reçoit le pied (site 11) |
| 18 | `kesh-report/src/aged_receivables.rs` | balance âgée (SQL) | via `INVOICE_TTC_SUBQUERY_SQL` |
| 19 | `kesh-report/src/vat_report.rs:131-152, 408` | ancien rapport TVA tiré de `invoice_lines` (`/api/v1/reports/vat`, `lib.rs:1780`) | **retiré par 83-6** (partie A), déjà fusionnée sur `release/tva-81-83` (`kesh-report/src/lib.rs` n'y a plus `vat_report`, `lib.rs` plus la route) ; cette branche le reçoit à la reprise de la branche de release (C-0-1). Étape 0 : `grep -n vat_report crates/kesh-report/src/lib.rs` à zéro ; s'il est encore là, il lit `price_type` (base = `line_total − vat_from_gross` pour une ligne `gross`) |
| 20 | `kesh-api/.../mcp/outils/factures.rs:287`, `exports/csv_tables.rs` | `montant_ht`, colonnes `total_amount` | rien à changer (AC-4) |
| 21 | `kesh-core/.../purchase.rs:82-103` | factures fournisseur | hors périmètre (TVA facturée saisie, 85-7a ; 85-3 C-3-5) |
| 22 | frontend `InvoiceForm.svelte:1382` (« Total HT »), `invoices/[id]/+page.svelte:1676` (« Sous-total HT », lit `totalAmount`), `credit-notes/[id]/+page.svelte:219` | affichage | 88-3b (miroir frontal de 85-4b + branche `gross`) ; `totalAmount` servi = `Pied.net` (AC-4) |
| 23 | `kesh-db/.../invoices.rs:2313`, `credit_notes.rs:692` | `total_ht == 0` (« pièce à zéro »), Σ `line_total` lu comme un HT | **sans effet, vérifié** : `line_total ≥ 0` (CHECK), donc une somme nulle ⇔ toutes les lignes nulles, `gross` compris ; le refus du total nul suit `Pied.brut` (AC-6). ⚠️ Côté avoir, la même somme (`total_ht`, l. 692) est **réemployée** comme `credit_notes.total_amount` à l'`INSERT` (l. 823-830, commentaire « Déjà calculé en (6 bis) ») : la garde reste sur Σ `line_total`, mais `total_amount` prend `Pied.net` (AC-4, site 6) |
| 24 | `kesh-qrbill/examples/capture_qr_facture.rs:240-258` | `subtotal_ht`, TVA par ligne (formule recopiée) | **angle mort assumé** : exemple de capture, lignes `net` seules, hors production ; écrit au doc-comment |
| 25 | `kesh-api/.../mcp/outils/factures.rs:237-249, 497` | `total` d'une ligne, lu à côté de `montant_ht` | clé `typePrix` ajoutée (champ `type_prix`, AC-14) |

Chemins de création d'une facture ou d'un avoir à relire avec le type (`grep -rn "INSERT INTO invoice_lines\|INSERT INTO
credit_note_lines"`) : création et modification (l. 793, 1416), duplication, avoir (l. 860), seed `kesh-seed` (lignes
`net`). Chacun copie `price_type` ou prend `net`, écrit au Dev Agent Record.

## Dépendances

Ce que la fiche attend, à recontrôler par la validation et à l'étape 0 (T0) :

- **88-3a1** — **bloquant** : branche `gross` de `pied`, taux mixte, `CodePied` avec la part `gross` de la TVA d'un
  code (88-3a1 AC-5), sort de `RefusPied::TypeNonServi` (C-3a1-1).
- **Epic 85** — **bloquant** (88-3a2 se développe après la reprise de l'Epic 85 dans `epic/tva-8-reste`, C-0-1) :
  - **85-2** : colonnes `price_type` (articles, lignes de facture et d'avoir), `vat_rounding` (factures, avoirs),
    `default_product_price_type`. **Colonne d'affichage (C-0-8, C-0-12) posée par 85-2** :
    `company_invoice_settings.price_display` dans `20261214000001` (AC-1, C-2-9), ajoutée à `is_no_op_change` des
    réglages (AC-9) ; absente à l'étape 0, c'est un écart au rapport, non une migration ici.
  - **85-3** : miroir SQL `per_rate` ; `footer` ; conversion des consommateurs (inventaire).
  - **85-4a** : `priceType` lu et écrit, ligne libre `net`, refus `PRICE_TYPE_NOT_SERVED` (levé ici), assembleur
    codé de l'écriture de vente, années non servies, comparateur `is_no_op_change` des lignes (C-4a-21).
  - **85-5** : type et règle copiés sur l'avoir, contre-passation codée.
  - **85-6** : le PDF lit le pied ; aucune attente de calcul.
- **Epic 83** : `calculer_formulaire` (test d'intégration) — présent sur la branche.
- **Epic 84** : gel `VAT_PERIOD_FILED` sur la validation — présent (84-2).
- **Epic TVA-4b** : aucune interaction.
- **88-3b** attend : `priceType` `gross` accepté, `priceDisplay` lu et écrit, `footer` servi pour les lignes `gross`,
  le choix C-3a-3 (défaut d'une ligne libre appliqué par l'écran). (Les vecteurs `gross` viennent de 88-3a1.)
- **88-4** attend : la section `docs/api-external.md` d'AC-12 et le chapitre manuel de 88-3b, qu'elle relit.
- **88-5** : les LOW hors périmètre de cette story, s'il y en a.

## Dev Notes

- **Modules** : `kesh-db` (miroir SQL, `total_amount`, validation, avoirs, soldes), `kesh-api` (routes, refus retiré,
  réglage, PDF et e-mail via le pied, outil MCP `kesh_facture`), `kesh-report` (seulement si `vat_report.rs` n'est pas
  encore retiré par 83-6, site 19), `docs/`. `kesh-core` : la fonction pure des bases nettes (C-3a2-2, AC-1) et l'assembleur
  de 85-4a qu'elle nourrit, sans seconde formule ; `kesh-qrbill` ne change pas (il reçoit le pied).
- **DRY** : une seule source SQL (`line_ttc_sql!`) ; la répartition entre comptes passe par la fonction de plus fort
  reste de 85-3, comme celle des codes de 88-3a1 (C-3a-4).
- **Audit** : aucune action neuve ; les entrées existantes des articles, factures et réglages portent `priceType` /
  `priceDisplay` (85-4a AC-2, réglages).
- **RBAC** : inchangé (articles et factures : rôles existants ; réglages de facturation : Administrateur).
- **i18n** : aucune clé serveur neuve ; le retrait de `PRICE_TYPE_NOT_SERVED` retire son message serveur
  (`kesh-i18n/locales/*/messages.ftl`, quatre locales) ici (AC-9) et ses messages frontaux dans 88-3b (`sitesTotal`
  recompté là).
- **Manuel** : la phrase « les prix TTC viendront » de 85-4b (C-4b-3) est remplacée par le chapitre de 88-3b.
- **Captures** : aucun contrôle visible dans cette story (88-3b).
- **Gate** : la story touche `kesh-db` (repositories) — **gate complet même en cours de boucle** (CLAUDE.md, exception
  `kesh-db`).

### Découpage (C-0-15, C-3a2-1)

La fiche 88-3a portait une dérogation à la règle de splitting (quatre à cinq modules, un seul changement). Après quatre
passes sans convergence (MEDIUM nés des remédiations), la couture écrite à la fiche (C-0-13) a été appliquée. Celle-ci
garde tout ce qui rend une ligne `gross` **atteignable** (levée du refus, AC-9) avec **tous ses lecteurs** (miroir,
totaux, validation, avoirs, PDF, e-mail, MCP) : aucun montant faux entre 88-3a1 et 88-3a2 (C-3a1-1). Risque accepté :
quatre à cinq modules ; la revue relit chaque site de l'inventaire contre la parité. **Couture écrite si une passe de
validation rend encore un MEDIUM né d'une remédiation** : 88-3a2a (fonction des bases, miroir SQL, `total_amount`,
validation, avoirs : AC-1 à AC-7, AC-11) puis 88-3a2b (API, MCP, réglage, no-op, guide : AC-8 à AC-10, AC-12 à AC-14),
la levée du refus (AC-9) restant dans la seconde. Les tests d'AC-15 et les mutations suivent leur AC : M3, M4, M6,
M11b, M12, M13, M14 et la propriété de l'écriture dans 88-3a2a ; M8, M9, M10, M15, réglage d'affichage, `productId`,
multi-société et rendu MCP dans 88-3a2b ; l'intégration au formulaire de l'Epic 83 dans 88-3a2a (lignes `gross`
posées par le dépôt, la route les refusant encore).

## Choix autonomes et questions produit

- **C-3a-3** (porté par 88-3a2) — **Ligne libre sans `priceType` dans l'API : `net`** (comportement de 85-4a), non la
  convention de l'année ; l'écran (88-3b) préremplit le type d'une ligne libre depuis la convention de l'année (C-0-4) ;
  une ligne qui arrive avec un `productId` prend le type de son article (85-4a AC-3), un `priceType` envoyé l'emporte
  toujours. Motif : une intégration existante qui n'envoie pas le champ ne doit pas voir ses montants changer selon un
  réglage de l'année (« aucune facture HT ne change » ; aucun changement de contrat). Écart à la lettre de C-0-4,
  motivé : Q-3a-1.
- **C-3a-5** (porté par 88-3a2) — Le miroir SQL ne calcule que le TTC, où une ligne `gross` vaut son `line_total` :
  aucune division SQL, aucun risque de précision intermédiaire ; net et TVA restent en Rust.
- **C-3a-6** (porté par 88-3a2) — `total_amount` reste le HT comptable (`Pied.net`), pour tous ses lecteurs existants
  (MCP, exports, tri).
- **C-3a-7** (porté par 88-3a2) — Pièces que 85-4a ne code pas (années non servies : TDFN, taux forfaitaire, reçu ;
  dates non assujetties) : produit écrit au net du pied, jamais au brut ; la comptabilisation TVA comprise de la TDFN
  reste celle de l'Epic 86.
- **C-3a-8** (porté par 88-3a2) — Le spécimen d'e-mail (`email_test/specimen.rs`) reste en lignes `net` : angle mort
  assumé, écrit.
- **C-3a-9** (porté par 88-3a2) — `PRICE_TYPE_NOT_SERVED` est retiré (variante, mappage, guide), non gardé
  inaccessible : un code mort documenté tromperait un intégrateur.
- **C-3a2-1** (neuf, découpage) — 88-3a2 dépend de 88-3a1 et lève seule le refus de l'API : l'ordre de développement
  est 88-3a1 puis 88-3a2, dans la même branche d'epic ; aucune des deux ne se fusionne vers `main` sans l'autre (une
  release du reste porte les deux).
- **C-3a2-2** (neuf, validation P1) — **Une seule fonction pure des bases nettes** (AC-1), dans `kesh-core` : produit
  et contre-passation d'une pièce à lignes `gross` (assembleur codé, ancien générateur, repli de l'avoir) et, à sa
  reprise, la branche `gross` de 86-4a en dérivent ; la part `gross` d'un code vient de `pied_des_lignes_ttc` (C-3a1-2).
  Alternative écartée : répartir dans chaque générateur (trois copies, parité non gardée).
- **C-3a2-3** (neuf, validation P1) — **Fixture de non-régression** = totaux d'or de 85-3 complétés des cas `per_rate`,
  valeurs littérales relevées avant 88-3a1 (AC-11), non une seconde fixture.
- **C-3a2-4** (neuf, validation P1) — **Raisons « non servi » lues au prédicat** à l'étape 0, non figées à trois
  (AC-1) : 86-4a et 87-1a les retirent sans toucher cette fiche.
- **C-3a2-5** (neuf, validation P2 ; reprise de la validation P2 de 88-3a1) — **Écart base × taux d'une pièce TTC
  admis en avertissement** (AC-1) : l'unité est le groupe d'un code (`unites_de_comparaison`), bornes données par la formule `0,015 × (1 + taux ÷ 100) + 0,005` (part
  `gross` d'un code en `per_rate`, 88-3a1 AC-5) et la somme des deux parts plus 0,005 (code mixte, à démontrer ; `per_line` : la tolérance elle-même), au-delà de la tolérance d'un centime
  par ligne de base ; `VAT_AMOUNT_DEVIATION` n'étant qu'un avertissement, une pièce juste peut en porter un de deux
  centimes au plus (taux d'au plus 30 %). Alternatives écartées : élargir `tolerance_base_par_taux` (change les contrôles de l'Epic 81 pour
  toutes les écritures) ; écrire une base par ligne `gross` en `per_rate` (écritures plus longues, et l'écart du code,
  seul comparé, ne change pas) ; filtrer l'avertissement des seules pièces TTC (l'audit de l'écriture le garderait,
  motif de C-4a-25). Réversible : une tolérance dédiée pourrait venir plus tard, sur constat.
- **Q-3a-1** (portée par 88-3a2) — Faut-il que l'API applique, à une ligne libre sans `priceType`, la convention de
  l'année (`vat_years.prices_include_vat`) ? Tranché : **non** (C-3a-3) ; l'écran le fait. Changer ce défaut serait un
  changement de contrat, à traiter à part.
- **Q-3a-3** (portée par 88-3a2) — Le réglage d'affichage change-t-il un montant ? Tranché : **non**, il ne change que
  la présentation (88-3b) ; le pied montre toujours net, TVA par taux et brut (décision du 2026-12-06 ;
  `droit-tva.md` § 1.2 : les mentions de l'art. 26 LTVA ne sont dues que sur demande du destinataire).

## Notes de version

- **Prix saisis TVA comprise** : un article et une ligne de facture peuvent porter un prix TTC (`priceType =
  "gross"`) ; Kesh extrait la TVA au pied (par ligne pour les pièces d'avant l'Epic 85, par taux pour les neuves) et
  comptabilise la base nette. **Aucune facture ni aucun avoir aux prix HT ne change de montant.**
- API : `priceType = "gross"` accepté (articles, lignes, réglage du type par défaut) ; `400 PRICE_TYPE_NOT_SERVED`
  retiré ; réglage `priceDisplay` aux réglages de facturation. Ajouts, sans rupture.
- MCP : `kesh_facture` gagne `typePrix` sur chaque ligne (`net` | `gross`) ; le `total` d'une ligne TTC est son montant
  TTC, `montantHt` reste le HT. API : `lineTotal` d'une ligne TTC est son montant TTC, `totalAmount` reste le HT. Ajout
  de clé, avec la même exception de plafond de sortie que `typeLigne` (`docs/api-external.md`).
- Un `PUT` de brouillon, d'article ou de réglages qui ne change que le type de prix (ou l'affichage) est **enregistré**,
  audité, et le type relu : il n'est pas pris pour « sans changement ». (Aucun correctif visible : jusqu'ici seul `net`
  était admis, le défaut n'était pas atteignable.)
- Un `PUT` de brouillon **remplace les lignes** : une ligne renvoyée sans `priceType` ni `productId` redevient `net`
  (son montant dû change) ; un client renvoie le `priceType` lu au `GET` (`docs/api-external.md`).
- À la validation d'une facture à prix TTC, l'avertissement base × taux (`VAT_AMOUNT_DEVIATION`) peut signaler un écart
  de deux centimes au plus, pour un taux d'au plus 30 %, sur une pièce juste (TVA extraite puis répartie entre codes) ; il ne bloque rien (C-3a2-5).
- Aucune migration dans cette story (colonne d'affichage posée par l'Epic 85).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée par **découpage de 88-3a** (C-0-15 ; règle de splitting préventif, non-convergence réelle :
  MEDIUM nés des remédiations en P3 et P4). Contenu validé de 88-3a repris sans perte ni doublon (table de
  correspondance en tête) : AC-6 à AC-17, AC-19, AC-20 (renumérotés AC-1 à AC-14), la part « serveur » de l'AC-18
  (devenue AC-15), M3, M4, M6, M8, M9, M10 et la seconde moitié de M11 (M11b) ; inventaire des sites ; C-3a-3, C-3a-5 à
  C-3a-9, Q-3a-1, Q-3a-3 ; notes de version. Ajouts du découpage : dépendance à 88-3a1, phrase de l'AC-9 sur
  `RefusPied::TypeNonServi` (C-3a1-1), C-3a2-1, paragraphe « Découpage » qui remplace la dérogation. Statut `drafted` ;
  validation à reprendre sur cette fiche.
- Historique de 88-3a (résumé ; le détail reste au Change Log de 88-3a) — Validation P1 (complète) : 0/2/5/6 —
  répartition au plus fort reste (HIGH), `is_no_op_change` ne comparant pas `price_type` (HIGH, AC-19 neuf, ici AC-13),
  type par le `productId` transitoire, `priceDisplay` facultatif au `PUT` (M9), sites de la colonne, dates non
  assujetties à l'ancien générateur, `type_prix` au serveur MCP (AC-20 neuf, ici AC-14). P2 (ciblée) : 0/1/2/7 —
  `products::is_no_op_change` (HIGH, M10), forme de la répartition, clé `typePrix` et exception de plafond ; signal de
  découpage levé. P3 (ciblée) : 0/0/3/1 — demande à 85-3 retirée, migration conditionnelle de `price_display` retirée
  (C-0-12), notes de version (`typePrix`, `lineTotal`, `PUT` à type seul). P4 (ciblée) : 0/0/4/2 — `brut_gross` (M11),
  règle au paramètre de 85-3, base par ligne en `per_line` (AC-6 de 88-3a, ici AC-1), correction du comparateur des
  lignes laissée à 85-4a (test seul ici). Pour 88-3a2, les passes ont porté sur AC-6, AC-13, AC-14, AC-17, AC-19,
  AC-20 de 88-3a et sur les notes de version.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : 0 CRITICAL / 0 HIGH / 7 MEDIUM / 5 LOW avant
  remédiation, tous nés de la fiche d'origine (aucun recyclage : première passe sur cette fiche). Couture 88-3a /
  88-3a1 / 88-3a2 vérifiée contre la fiche d'avant le découpage : aucun AC, test ni mutation perdu ni doublé. Remédié :
  fonction pure unique des bases nettes (C-3a2-2) et part `gross` d'un code par `pied_des_lignes_ttc` (reprise de la
  validation P1 de 88-3a1), propriété base × taux par (compte, code) ; raisons « non servi » lues au prédicat
  (C-3a2-4) ; ancrage `net` du miroir `per_rate` et ordre des lignes à la parité (M12) ; avoir, chemin de repli
  (M13) ; retrait de `PRICE_TYPE_NOT_SERVED` site par site, messages serveur des quatre locales compris ; fixture
  réemployant les totaux d'or de 85-3 (C-3a2-3) ; mutations M14, M15 ; `PriceType` sérialisable, tests MCP existants
  recalés ; renvois 85-4a (AC-8), 85-2 (AC-8), numéros de lignes du frontend ; note de version sur le `PUT`
  remplaçant les lignes ; couture de découpage écrite. Statut `drafted` (MEDIUM > LOW).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, sur la remédiation de la P1) : 0 CRITICAL / 0 HIGH /
  1 MEDIUM / 3 LOW avant remédiation. MEDIUM, **recyclé** (né de la remédiation M7 de la P1) : la propriété base × taux
  comparait par (compte, code) avec la borne d'une ligne seule (`vat.rs:56-68`), alors que l'avertissement compare le
  groupe d'un code (`unites_de_comparaison`, `vat_lines.rs:751-785`, tolérance `vat_lines.rs:872`) et que la part
  `gross` d'un code en `per_rate` a une borne prouvée de 0,02 (88-3a1 AC-5, reprise de sa validation P2) ; remédié :
  unité par groupe, bornes 0,02 et 0,03 (code mixte), avertissement admis (C-3a2-5), test et note de version. LOW :
  variantes de 86-4a (`ServiAuTauxNet`, `Received { au_taux_net }`) nommées à AC-1 ; fixture d'AC-11 précisée (lignes
  SQL du code d'avant 88-3a1, relues, et pièces recréées) ; couture 88-3a2a/88-3a2b complétée des tests d'AC-15 et des
  mutations. Remédiations M1 à M6 de la P1 justes au code et aux fiches relues (85-1 C-1-8, 85-3 AC-6, AC-7 et tests
  d'AC-14, 85-4a AC-8, AC-9, AC-16, 85-5 AC-4, Q-5-1, 86-4a AC-2). Un seul MEDIUM recyclé : signal de découpage non
  déclenché. Statut `drafted` (MEDIUM > LOW : une passe de plus).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, sur la remédiation de la P2) : 0 CRITICAL / 0 HIGH /
  2 MEDIUM / 0 LOW avant remédiation, **tous deux recyclés** (nés de la remédiation P2 de cette fiche). M1 : la borne
  fixe « 0,02 » pour la part `gross` d'un code en `per_rate` est présentée comme « prouvée » par 88-3a1 AC-5, alors que
  la validation P3 de 88-3a1 (commit `4b6858bcc`) la remplace par la formule `0,015 × (1 + taux ÷ 100) + 0,005`, soit
  0,02 seulement jusqu'à 30 % ; le 0,03 du code mixte était une somme non démontrée. M2 : le test d'AC-15 « rouge au-delà
  de 0,02 pour un code `gross` seul » s'appliquait aussi aux pièces `per_line`, dont l'écart croît avec le nombre de
  lignes (AC-1) : bornes contradictoires avec la fiche elle-même. Remédié : AC-1 (formule, somme pour le code mixte,
  tolérance de l'avertissement pour `per_line`), AC-15 (bornes par règle), C-3a2-5 (formule, « un de deux centimes au
  plus »), note de version et renvoi à 88-3a1. Grep des valeurs `0,02`, `0,03`, « un ou deux centimes » sur la fiche :
  seules les occurrences de l'entrée P2 subsistent (historique). Lignes lues : `unites_de_comparaison`
  (`vat_lines.rs:751-785`), `tolerance_base_par_taux` (`vat_lines.rs:872`), `vat.rs:56-68`. Reprises croisées
  (`reprises-croisees.md`) : celles qui visent cette fiche sont appliquées ; celles de 88-4 et 88-3b restent à leurs
  fiches. Statut `drafted` (MEDIUM remédiés, passe de plus requise).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, sur la remédiation de la P3) : 0 CRITICAL / 0 HIGH /
  0 MEDIUM / 1 LOW avant remédiation. La formule `0,015 × (1 + taux ÷ 100) + 0,005`, la borne `per_line` égale à la
  tolérance de l'avertissement et la lecture « deux centimes au plus pour un taux d'au plus 30 % » sont justes au code
  (`vat.rs:56-68`, `vat_lines.rs:751-785`, `vat_lines.rs:872`) et à 88-3a1 AC-5 ; aucune copie de « 0,02 » ou de « un ou
  deux centimes » ne subsiste hors historique. LOW (né de la remédiation P3) : la borne du code mixte « somme des deux
  bornes » ne compte pas l'arrondi de la somme des bases comparée par l'avertissement (0,005) ; sans effet sur la grille
  du centime jusqu'à 30 % (0,03), mais fausse au-delà de 33 %. Remédié : « plus 0,005 » à AC-1 (bornes et test) et à
  C-3a2-5 ; la démonstration reste au Dev Agent Record. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
