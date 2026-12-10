# Story 88-3a1 : Prix TVA comprise — le calcul pur

Status: drafted

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.3, calcul pur ;
plan des factures, points 12 à 14). **Issue du découpage de 88-3a** (C-0-15 du registre), avec 88-3a2 (validation, API,
MCP et réglage), qui dépend de celle-ci ; écrans : 88-3b. **Aucune migration**. Story de **calcul** dans `kesh-core`
seul : la branche `gross` du pied de l'Epic 85 (85-3), sa fusion par taux et la répartition de la TVA extraite par code.

## Correspondance avec la fiche 88-3a

Chaque AC, test et mutation de 88-3a est dans exactement une des deux fiches (88-3a1 ou 88-3a2).

| 88-3a | 88-3a1 | Objet |
|---|---|---|
| AC-1 | AC-1 | signature de `pied_des_lignes_ttc`, retrait de `RefusPied::TypeNonServi` |
| AC-2 | AC-2 | règle `per_line` |
| AC-3 | AC-3 | règle `per_rate` |
| AC-4 | AC-4 | taux mixte (sous-groupes HT et TTC) |
| AC-5 | AC-5 | répartition par code (`par_code`) au plus fort reste |
| AC-18 (vecteurs, exemples chiffrés, propriétés du pied) | AC-6 | tests prescrits du calcul pur |
| M1, M2, M5, M7 | M1, M2, M5, M7 | mutations du calcul |
| M11 (première moitié : brut total du code pris pour part exacte) | M11a | mutation de la part exacte |
| AC-6 à AC-17, AC-19, AC-20, reste d'AC-18, M3, M4, M6, M8, M9, M10, M11 (seconde moitié) | — | **88-3a2** |

Choix portés ici : **C-3a-1, C-3a-2, C-3a-4, C-3a-10** (identifiants gardés, cités ailleurs), et **C-3a1-1** (neuf,
découpage). Question : **Q-3a-2**.

## Story

En tant que **comptable d'une société qui vend à des particuliers à prix affichés TVA comprise**,
je veux **que Kesh sache extraire la TVA d'un prix TVA comprise au pied d'une facture, par ligne ou par taux selon la
règle de la pièce, et la répartir par code sans part négative**,
afin que **le prix TTC que j'ai fixé soit exactement celui que le client paie, que le pied montre net, TVA par taux et
brut (décision du 2026-12-06), et qu'aucune facture aux prix HT ne change d'un centime** (la validation, l'API et les
lecteurs du pied suivent dans 88-3a2).

## Contexte

### Les décisions qui font foi

- **Décision du 2026-12-06** (plan des factures, points 12 à 14 ; principes 1 à 4 du fichier d'epic) : prix « HT » ou
  « TTC » **sur chaque article** — il décide seul qui supporte un changement de taux ; la ligne garde le prix tel
  qu'il est saisi ; TVA **ajoutée** au net pour une ligne HT, **extraite** du brut pour une ligne TTC
  (brut × taux ÷ (100 + taux)) ; pied : net, TVA par taux, brut ; arrondi au centime par taux, puis aux 5 centimes sur
  le total à payer. Listes de prix reportées (88-5).
- `droit-tva.md` § 1.2 : « prix TTC ou HT » n'est **pas un réglage légal**, c'est une convention de saisie ; la
  facture montre le taux légal, le net, la TVA par taux et le brut.
- Registre du reste : **C-0-5** (arrondi de l'Epic 85 figé sur la pièce, branche `gross` de 85-3 implémentée ici),
  **C-0-12** (85-3 déclare `pied_des_lignes_ttc(lignes, regle)`, les sous-groupes HT et TTC d'un taux arrondis chacun,
  et `repartir_au_plus_fort_reste` générique), **Q-0-1** (répartition de la TVA extraite sur les bases : tranchée ici,
  C-3a-4), **Q-0-2** (code sans taux : brut = net), **C-0-15** (découpage).

### Ce que pose l'Epic 85 (branche `epic/tva-5-documents`, fiches `drafted` au 2026-12-10, non développées)

| L'Epic 85 livre | Fiche | Ce que 88-3a1 en fait |
|---|---|---|
| enums `PriceType`, `VatRounding` dans `kesh-core` | 85-2 AC-1, AC-8 | les lit |
| fonction pure `pied(lignes, regle, arrondi_5ct) -> Result<Pied, RefusPied>` ; branche `pied_des_lignes_ttc(lignes, regle)` **déclarée**, rend `Err(RefusPied::TypeNonServi)` ; `repartir_au_plus_fort_reste(total, parts_exactes)` exposée (C-3-13) ; `par_code` (TVA du taux répartie par code) ; table de vecteurs `crates/kesh-core/tests/fixtures/pied-vecteurs.json` | 85-3 AC-1 à AC-11 | implémente la branche, ajoute les vecteurs `gross` |

### Le code de la branche aujourd'hui (`epic/tva-8-reste`), lignes lues

- `crates/kesh-core/src/accounting/vat.rs` : `line_vat_amount` (l. 40) ; **`vat_from_gross` (l. 83)** — « La TVA
  contenue dans un montant TVA comprise … `gross × rate / (100 + rate)`, arrondie au centime … Réemployée … par le
  codage des documents (story TVA-8.3, choix C-82-1-6) » (l. 46-54) ; la base absorbe l'arrondi, `base + tva = gross`
  exactement, écart au contrôle base × taux d'au plus un centime (l. 56-68) ; ⚠️ l'appelant borne l'entrée
  (`MAX_LINE_TOTAL`, l. 70-72 ; bornes de l'API : 88-3a2 AC-10). 85-3 remplace les helpers du montant dû par `pied` (son
  AC-8).
- **Le symétrique existe** (DRY) : `kesh-core/src/accounting/vat_lines.rs:1018` (`planifier_codage`, Epic 82 : `tva =
  vat_from_gross(montant, taux)`, base = montant − tva) et `vat_assistant.rs:332-333` (`ModeMontant::Net =>
  line_vat_amount`, `ModeMontant::Brut => vat_from_gross`). 88-3a1 réemploie `vat_from_gross` ; **aucune seconde
  formule d'extraction**.

## Acceptance Criteria

### La branche `gross` du pied (kesh-core)

1. **AC-1 — Signature.** La branche implémente la fonction déclarée par 85-3 : `pied_des_lignes_ttc(lignes:
   &[LignePied], regle: VatRounding) -> Result<Vec<TauxPied>, RefusPied>` — **la règle est déjà dans la signature de 85-3**
   (AC-1, C-3-12 : l'extraction en dépend, AC-2, AC-3) ; `pied(lignes, regle, arrondi_5ct)` la lui transmet. Recontrôlé à
   l'étape 0 (T0), ligne lue citée ; absent, c'est un écart de dépendance au rapport. `pied` fusionne, **par taux**, le
   `TauxPied` des lignes `net` et celui des lignes `gross` (AC-4). Après 88-3a1, `RefusPied::TypeNonServi` n'a plus de
   producteur : la variante est retirée, `RefusPied` gardant `RepartitionIncoherente` (85-3 AC-4 ; `pied` reste un
   `Result`), et le test de 85-3 qui fixait le refus (son AC-5) est **réécrit** en test de la branche servie (sous
   réserve de C-3a1-1). Une `RepartitionIncoherente` est un défaut structurel (parts exactes incohérentes avec le total),
   jamais une erreur de donnée : elle remonte en `AppError::Internal` journalisée (§ *Pattern batch*), non en refus de
   l'utilisateur.
2. **AC-2 — Règle `per_line`.** Pour chaque ligne `gross` : `tva = vat_from_gross(montant, taux)`,
   `net = montant − tva`, `brut = montant`. Par taux : `net`, `tva`, `brut` = sommes des lignes ; on note **`B` = Σ des
   montants des lignes `gross` du taux** (= `brut`, pour les deux règles) et `tva_gross` leur TVA. Taux 0 (code sans
   taux, Q-0-2) : `tva = 0`, `net = brut = montant`, aucune ligne de TVA au récapitulatif (comme `net`).
3. **AC-3 — Règle `per_rate`.** Par taux : `tva_gross = vat_from_gross(B, taux)` ;
   `net = B − tva_gross` ; `brut = B`. Une seule extraction par taux, au centime.
4. **AC-4 — Taux mixte** (lignes `net` et `gross` au même taux, C-3a-2). Le `TauxPied` du taux est la somme de deux
   sous-groupes arrondis chacun au centime : `tva = tva_net + tva_gross`, où `tva_net` est celle de 85-3 (règle de la
   pièce, sur les seules lignes `net`) et `tva_gross` celle d'AC-2 (`per_line`) ou d'AC-3 (`per_rate`) ;
   `net = Σ montants net + (B − tva_gross)` ; `brut = Σ montants net + tva_net + B`. Invariant prouvé par test :
   `net + tva = brut` exactement, par taux et au total. Une pièce sans ligne `gross` donne **exactement** le pied de 85-3
   (aucun appel de la branche, comme son AC-5 le fixe).
5. **AC-5 — Répartition par code** (`par_code`, Q-0-1, C-3a-4). Dans le sous-groupe `gross` d'un taux, la TVA se répartit
   entre codes **comme celle des lignes `net` de 85-3 (AC-4, C-3-1 révisé à sa validation)** : en `per_line`, la TVA d'un
   code est la **somme des TVA de ses lignes** (`vat_from_gross` ligne par ligne : aucun écart à répartir, comme 85-3 AC-4
   et 86-4) ; en `per_rate`, par la méthode du **plus fort reste**, **au prorata d'un total donné** : part exacte du code
   = `brut_gross(code) × tva_gross ÷ B` (`brut_gross(code)` = Σ des montants des **seules lignes `gross`** du code et du
   taux ; `B` = Σ des `brut_gross` du taux, d'où Σ parts exactes = `tva_gross`) (multiplier avant de diviser, en
   `Decimal` ; `tva_gross` = la TVA déjà arrondie du sous-groupe), tronquée au centime, puis les centimes qui manquent
   (`tva_gross − Σ parts tronquées`) vont un à un aux codes de plus grand reste, départage par `code_id` croissant, `None`
   en dernier. (La part exacte est **fournie par l'appelant**, C-3-13 de 85-3 : la fonction ne divise pas.) **Pas l'écart
   donné au plus grand brut** : cette règle rend une part négative (quatre codes de 0.05 TTC à 10 % : TVA du taux 0.02,
   parts arrondies 0.01 × 4, écart −0.02 au premier → −0.01, refusé par `chk_jel_*_nonneg` en 500) ; elle a été écartée
   par 85-3 pour ce motif, et ce cas entre aux vecteurs. **Une seule fonction de plus fort reste** pour toute la TVA des
   documents : `repartir_au_plus_fort_reste(total, parts_exactes)` de 85-3 (AC-4, C-3-13), **réemployée ici, jamais
   réécrite**, et réemployée par 86-4a (« au prorata du HT », 86-4a AC-5) et par 88-3a2 (répartition entre comptes, son
   AC-1). L'appelant fournit la part exacte ; la fonction tronque au centime, répartit les centimes manquants (de 0 à
   n−1) aux plus grands restes, départage par clé croissante, `None` en dernier. Σ parts = `total` exactement, aucune
   part < 0. **B nul** (sous-groupe dont tous les montants sont nuls) : aucune part, aucune division. Les parts exactes
   des lignes `net` restent celles de 85-3 AC-4 (`net_code × taux ÷ 100`, fournies à la même fonction) ; aucune forme
   nouvelle n'est demandée à 85-3 (C-3a-10). Le `CodePied` d'un code qui a des lignes des deux types additionne ses deux
   parts ; il expose aussi, pour 88-3a2 (AC-1, répartition entre comptes), la **part `gross` de la TVA du code**
   (`tva_gross(code)`) et `brut_gross(code)`, ou les rend calculables par l'appelant sans seconde formule — la forme
   (champ du `CodePied` ou fonction pure voisine) se choisit au développement et s'écrit au Dev Agent Record.
   Invariants : Σ `tva` par code = `tva` du taux ; `net_code + tva_code = brut_code` exactement (`brut_code` = brut
   **total** du code, lignes des deux types) ; aucune part `gross` < 0 ni > `brut_gross(code)`.

### Tests prescrits (AC-6) — tests d'abord, chacun rouge sans le code

6. **AC-6 — Tests du calcul pur.**

- **Vecteurs** : `pied-vecteurs.json` (85-3) reçoit au moins **quinze cas `gross`** : tout `gross` deux règles ; mixte
  au même taux ; trois taux ; deux codes au même taux ; **un code qui porte des lignes `net` et `gross`** (part exacte
  sur `brut_gross`) ; taux 0 ; arrondi aux 5 centimes positif et négatif ; une ligne de 0.01 ; quantité fractionnaire
  (`line_total` à 4 décimales) ; cas où `per_line` et `per_rate` diffèrent d'un centime. Le même fichier est lu par
  Vitest dans 88-3b (miroir frontal).
- Exemples chiffrés (dans le test, non recalculés) : une ligne TTC 108.10 à 8,1 % → net 100.00, TVA 8.10, brut
  108.10 ; trois lignes TTC de 10.00 à 8,1 % → `per_line` TVA 3 × 0.75 = 2.25, `per_rate` `vat_from_gross(30.00)` =
  2.25 — et un cas choisi où les deux diffèrent (à construire au test et à écrire au Dev Agent Record) ; **quatre codes
  de 0.05 TTC à 10 %** (la part négative d'AC-5) et un cas `per_line` à deux lignes d'un même code dont `vat_from_gross`
  de la somme diffère de la somme des `vat_from_gross`.
- Propriétés : `net + tva = brut` par taux et au total ; Σ `par_code.tva` = `tva` du taux ; pièce sans `gross` = pied
  de 85-3 (aucun appel de la branche).
- **Mutations** (chacune doit rougir un test nommé au Dev Agent Record) : (M1) ajouter la TVA à une ligne `gross` au
  lieu de l'extraire → vecteurs ; (M2) extraire par ligne en `per_rate` → cas où les règles diffèrent ; (M5) donner
  l'écart de répartition au plus grand brut (au lieu du plus fort reste) → le vecteur des quatre petits codes, et la
  `per_line` répartie par `vat_from_gross` de la somme d'une clé (au lieu de la somme des TVA de ligne) → AC-5 ; (M7)
  arrondir une seule fois le taux mixte → invariant `net + tva = brut` ; (M11a) prendre le brut **total** du code
  (lignes `net` comprises) pour part exacte de la TVA `gross` → vecteur mixte à deux codes (`RepartitionIncoherente` ou
  TVA fausse).

## Tâches

- [ ] **T0 — Étape 0 : recontrôle des interfaces** (Change Log, ligne lue citée) : enums de 85-2 ; signature de `pied`,
      `pied_des_lignes_ttc`, `LignePied`, `TauxPied`, `CodePied` de 85-3 (paramètre `regle` présent ?) ;
      `repartir_au_plus_fort_reste` ; producteur(s) de `RefusPied::TypeNonServi` et de `PRICE_TYPE_NOT_SERVED`
      (C-3a1-1). Tout écart s'écrit ici et au fichier d'epic.
- [ ] T1 — Tests d'abord (AC-6), vecteurs `gross` **avant** tout code.
- [ ] T2 — Branche `gross`, fusion par taux, répartition au plus fort reste réemployée (AC-1 à AC-5).

## Dépendances

Ce que la fiche attend, à recontrôler par la validation et à l'étape 0 (T0) :

- **Epic 85** — **bloquant** (88-3a1 se développe après la reprise de l'Epic 85 dans `epic/tva-8-reste`, C-0-1) :
  - **85-2** : enums `PriceType`/`VatRounding` dans `kesh-core`.
  - **85-3** : `pied`, `LignePied`, `TauxPied`, `CodePied`, `Pied`, `ArrondiPied` ; `pied_des_lignes_ttc` déclarée
    — `regle: VatRounding` déjà au paramètre (AC-1, C-3-12, recontrôlé à l'étape 0), la fusion par taux dans `pied` des
    sous-groupes `net` et `gross`, et `repartir_au_plus_fort_reste` (AC-4, C-3-13) ; `pied-vecteurs.json`.
- **Epic 86** (86-4, `ventiler_tva_comprise`) : sa branche `gross` « reprend le brut que 8.3 calcule » ; 88-3a1 lui
  fournit `TauxPied.brut` et `CodePied` des lignes `gross` (Σ = `footer.gross`) ; aucune attente inverse.
- **Epic 87** (reçu, 87-1a) : le transfert au règlement se fait par code sur le pied ; 88-3a1 ne change que la
  composition du pied ; aucune attente.
- **Epic TVA-4b** : aucune interaction.
- **88-3a2** attend : la branche `gross` servie par `pied`, `CodePied` avec la part `gross` de la TVA d'un code
  (AC-5), le retrait de `RefusPied::TypeNonServi` (ou son report, C-3a1-1).
- **88-3b** attend : les vecteurs `gross` dans `pied-vecteurs.json` (miroir frontal).
- **88-5** : les LOW hors périmètre de cette story, s'il y en a.

## Dev Notes

- **Module** : `kesh-core` seul (branche du pied, répartition). Aucun accès à la base, aucune route.
- **DRY** : `vat_from_gross` est la seule extraction (déjà employée par l'assistant et le plan de codage) ; une seule
  répartition au plus fort reste (celle de 85-3, réemployée telle quelle, C-3-13 de 85-3) pour les codes, et pour les
  comptes dans 88-3a2.
- **Arrondi** : `MidpointAwayFromZero` (`Money::round_to_centimes`), comme `line_vat_amount` et `ROUND` de MariaDB
  (85-3 C-3-4).
- **Aucun nom de code** du jeu suisse en dur ; un code sans taux se reconnaît à son taux nul (catégorie absente).
- Le doc-comment du module `vat.rs` (l. 1, « Calcul de la TVA par ligne (FR55) ») et l'interdit DC7 (l. 102-105) sont
  réécrits par 85-3 ; 88-3a1 y ajoute la branche TTC (« TVA extraite par ligne en `per_line`, par taux en `per_rate` ;
  la base absorbe l'arrondi »), sans laisser une phrase contraire au code.
- **Captures** : aucun contrôle visible.
- **Gate** : `kesh-core` seul, sans `kesh-db` : gate ciblé entre les passes, gate complet au push et au dernier commit
  de code (CLAUDE.md).

### Découpage (C-0-15) — pourquoi la couture ne laisse pas de montant faux

La fiche 88-3a portait une dérogation à la règle de splitting : scinder laisserait « un pied qui accepte `gross` et des
lecteurs qui l'ignorent ». La couture retenue l'évite : après 88-3a1, **aucune ligne `gross` ne peut exister** — l'API la
refuse toujours (`400 PRICE_TYPE_NOT_SERVED`, 85-4a, levé seulement par 88-3a2) et le miroir SQL de 85-3 n'a donc rien à
lire de neuf. La branche est servie et testée par vecteurs, sans être atteignable depuis l'API (C-3a1-1).

## Choix autonomes et questions produit

- **C-3a-1** (porté par 88-3a1) — `pied_des_lignes_ttc` reçoit la règle (`VatRounding`) : l'extraction dépend de la
  règle ; paramètre posé par 85-3 (C-3-12, à la demande de la fiche 88-3a), recontrôlé à l'étape 0 (AC-1).
- **C-3a-2** (porté par 88-3a1) — **Taux mixte** : deux sous-groupes par taux (`net`, `gross`), chacun arrondi au
  centime, puis sommés ; net et brut exacts, et une pièce tout `net` donne exactement le pied de 85-3. Alternative
  écartée : un seul arrondi du taux (`round(Σ net × t/100 + Σ brut × t/(100+t))`), qui ne permet pas d'écrire un brut
  au centime pour la part HT.
- **C-3a-4** (porté par 88-3a1) — **Répartition de la TVA extraite** (Q-0-1) : la fonction **unique** de plus fort
  reste de 85-3 (AC-4, C-3-1 révisé), réemployée telle quelle, parts fournies par l'appelant (C-3-13 de 85-3, C-3a-10) ;
  en `per_line`, somme des TVA de ligne ; **révisé à la validation P1 de 88-3a** : le premier choix, écart à la clé de
  plus grand brut, départage par clé croissante, donnait une part négative pour quatre petits codes (AC-5) et divergeait
  de 85-3, qui l'avait déjà écarté (C-3-1) ; une seule règle pour les codes et les comptes, `net` et `gross`, 85-3, 86-4,
  88-3a1 et 88-3a2.
- **C-3a-10** (porté par 88-3a1) — **Aucune forme nouvelle de la répartition** (validation P3 de 88-3a, qui retire la
  demande de la P2) : la fonction `repartir_au_plus_fort_reste(total, parts_exactes)` de 85-3 (AC-4, C-3-13) prend déjà
  la part exacte de l'appelant ; son contrat nomme 88-3a (`brut_code × tva_gross ÷ B`) et 86-4a (prorata du HT).
  88-3a1 fournit donc les parts `gross` (AC-5) — 88-3a2 celles des comptes (son AC-1) — et ne demande aucun changement à
  85-3. La part est celle des **seules lignes `gross`** (`brut_gross`), non le brut total du code : le libellé
  « `brut_code` » de 85-3 (AC-4) s'entend ainsi pour 88-3a1.
- **C-3a1-1** (neuf, découpage) — **Le refus de l'API reste en place jusqu'à 88-3a2.** 88-3a1 retire
  `RefusPied::TypeNonServi` (plus de producteur) ; si l'étape 0 montre que `400 PRICE_TYPE_NOT_SERVED` est produit
  **à partir de** cette variante (et non par le contrôle des routes de 85-4a), la variante est gardée et son retrait
  passe à 88-3a2 (AC-9), avec le retrait du refus : aucune ligne `gross` ne doit devenir acceptable avant que ses
  lecteurs (88-3a2) ne la servent. Écrit au Change Log de l'étape 0.
- **Q-3a-2** (portée par 88-3a1) — Taux mixte : arrondi par sous-groupe (C-3a-2) plutôt qu'un seul arrondi du taux.
  Tranché ainsi ; la décision « au centime par taux » est tenue (le montant de chaque taux est au centime).

## Notes de version

Aucune note propre : le calcul n'est pas atteignable avant 88-3a2, dont les notes de version portent la fonctionnalité.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée par **découpage de 88-3a** (C-0-15 ; règle de splitting préventif, non-convergence réelle :
  MEDIUM nés des remédiations en P3 et P4). Contenu validé de 88-3a repris sans perte ni doublon (table de
  correspondance en tête) : AC-1 à AC-5, la part « calcul pur » de l'AC-18 (devenue AC-6), M1, M2, M5, M7 et la première
  moitié de M11 (M11a) ; C-3a-1, C-3a-2, C-3a-4, C-3a-10, Q-3a-2. Ajouts du découpage : C-3a1-1 (refus de l'API maintenu
  jusqu'à 88-3a2), la phrase d'AC-5 sur l'exposition de la part `gross` d'un code pour 88-3a2, le paragraphe « Découpage »
  qui remplace la dérogation de 88-3a. Statut `drafted` ; validation à reprendre sur cette fiche.
- Historique de 88-3a (résumé ; le détail reste au Change Log de 88-3a) — Validation P1 (complète) : 0/2/5/6 —
  répartition au plus fort reste au lieu de l'écart au plus grand brut (HIGH, AC-5, C-3a-4 révisé), `is_no_op_change`
  (HIGH, AC-19 neuf), `productId`, `priceDisplay`, dates non assujetties, `typePrix`. P2 (ciblée) : 0/1/2/7 —
  `products::is_no_op_change` (HIGH), forme de la répartition (MEDIUM), clé MCP `typePrix` (MEDIUM) ; signal de
  découpage levé. P3 (ciblée) : 0/0/3/1 — demande à 85-3 retirée (C-3a-10), migration conditionnelle de `price_display`
  retirée (C-0-12), notes de version. P4 (ciblée) : 0/0/4/2 — `brut_gross` distingué de `brut_code` (M11), règle déjà au
  paramètre de 85-3 (AC-1, C-3a-1), base par ligne en `per_line` (AC-6 de 88-3a), test seul du comparateur des lignes
  (AC-19 de 88-3a). Pour 88-3a1, les passes ont porté sur AC-1, AC-5, C-3a-1, C-3a-4, C-3a-10 et M11.
