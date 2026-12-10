# Story 88-3a : Prix TVA comprise — le calcul et la validation, côté serveur

Status: split

**Découpée le 2026-12-10** (C-0-15 du registre ; règle de splitting préventif, non-convergence réelle : validation
P1 2 HIGH + 5 MEDIUM, P2 1 HIGH + 2 MEDIUM, P3 3 MEDIUM, P4 4 MEDIUM, avec des MEDIUM nés des remédiations), selon la
couture écrite à la fiche (C-0-13). Le contenu validé de cette fiche est réparti, sans perte ni doublon, entre :

- **88-3a1 — Prix TVA comprise : le calcul pur** (`88-3a1-prix-ttc-calcul-pur.md`, `kesh-core`) ;
- **88-3a2 — Prix TVA comprise : validation, API, MCP et réglage** (`88-3a2-prix-ttc-validation-api.md`, `kesh-db`,
  `kesh-api`, MCP, `docs/`), qui dépend de 88-3a1.

Les renvois « 88-3a AC-n » écrits ailleurs se lisent par la table ci-dessous. Les choix C-3a-* gardent leur identifiant.

## Table de correspondance

| 88-3a | Fiche | Nouveau numéro |
|---|---|---|
| AC-1 à AC-5 (branche `gross`, `per_line`, `per_rate`, taux mixte, répartition par code) | 88-3a1 | AC-1 à AC-5 |
| AC-6 (bases des lignes codées) | 88-3a2 | AC-1 |
| AC-7 (miroir SQL) | 88-3a2 | AC-2 |
| AC-8 (parité étendue) | 88-3a2 | AC-3 |
| AC-9 (HT stocké) | 88-3a2 | AC-4 |
| AC-10 (un seul calcul du montant dû) | 88-3a2 | AC-5 |
| AC-11 (validation) | 88-3a2 | AC-6 |
| AC-12 (avoirs) | 88-3a2 | AC-7 |
| AC-13 (réglage d'affichage `priceDisplay`) | 88-3a2 | AC-8 |
| AC-14 (`gross` accepté, levée de `PRICE_TYPE_NOT_SERVED`) | 88-3a2 | AC-9 |
| AC-15 (bornes) | 88-3a2 | AC-10 |
| AC-16 (non-régression des pièces HT) | 88-3a2 | AC-11 |
| AC-17 (`docs/api-external.md`) | 88-3a2 | AC-12 |
| AC-18 — vecteurs, exemples chiffrés, propriétés du pied | 88-3a1 | AC-6 |
| AC-18 — propriété Σ bases, parité, validation, avoir, non-régression, bornes, no-op, MCP, `productId`, Epic 83, réglage, multi-société | 88-3a2 | AC-15 |
| AC-19 (changer le seul type est une modification) | 88-3a2 | AC-13 |
| AC-20 (serveur MCP `typePrix`, `lineTotal`) | 88-3a2 | AC-14 |
| Mutations M1, M2, M5, M7 ; M11, première moitié (part exacte sur le brut total du code) | 88-3a1 | M1, M2, M5, M7, M11a |
| Mutations M3, M4, M6, M8, M9, M10 ; M11, seconde moitié (bases `per_line` agrégées) | 88-3a2 | M3, M4, M6, M8, M9, M10, M11b |
| Inventaire des sites, chemins de création, notes de version | 88-3a2 | — |
| C-3a-1, C-3a-2, C-3a-4, C-3a-10 ; Q-3a-2 | 88-3a1 | identifiants gardés |
| C-3a-3, C-3a-5, C-3a-6, C-3a-7, C-3a-8, C-3a-9 ; Q-3a-1, Q-3a-3 | 88-3a2 | identifiants gardés |
| Dérogation à la règle de splitting | — | remplacée par le paragraphe « Découpage » des deux fiches (C-3a1-1, C-3a2-1) |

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
- 2026-12-10 — **Découpée** en 88-3a1 (calcul pur) et 88-3a2 (validation, API, MCP et réglage), sur décision de
  l'orchestrateur (C-0-15). Statut `split` ; corps remplacé par le renvoi et la table de correspondance ; Change Log
  gardé.
