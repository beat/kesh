# Story 88-3a1 : Prix TVA comprise — le calcul pur

Status: ready-for-dev

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.3, calcul pur ;
plan des factures, points 12 à 14). **Issue du découpage de 88-3a** (C-0-15 du registre), avec 88-3a2 (validation, API,
MCP et réglage), qui dépend de celle-ci ; écrans : 88-3b. **Aucune migration**. Story de **calcul** dans `kesh-core` :
la branche `gross` du pied de l'Epic 85 (`pied_des_lignes_ttc`, 85-3) et la répartition de la TVA extraite par code ; la
fusion par taux des sous-groupes `net` et `gross` est celle que 85-3 écrit dans `pied` (C-3-10, C-3-12), éprouvée ici sur
des lignes `gross` (C-3a1-3). Hors de `kesh-core`, seuls les bras qui nomment `RefusPied::TypeNonServi`, s'il y en a
(AC-1), et les vecteurs de `pied-vecteurs.json`, que lit aussi le test Vitest de 85-4b (AC-6).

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

Choix portés ici : **C-3a-1, C-3a-2, C-3a-4, C-3a-10** (identifiants gardés, cités ailleurs), **C-3a1-1** (neuf,
découpage), **C-3a1-2** et **C-3a1-3** (neufs, validation P1). Question : **Q-3a-2**.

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
   `TauxPied` des lignes `net` et celui des lignes `gross` (AC-4) : cette fusion est **écrite par 85-3** (AC-1, C-3-10,
   C-3-12 : somme de `net`, `tva`, `brut`, fusion des `par_code` par `code_id`), recontrôlée à l'étape 0 et éprouvée ici
   par les vecteurs `gross` ; 88-3a1 ne la récrit pas (C-3a1-3) — absente ou incomplète à l'étape 0, elle se complète
   **dans `pied`**, à ce seul endroit, et l'écart s'écrit au rapport. Après 88-3a1, `RefusPied::TypeNonServi` n'a plus de
   producteur : la variante est retirée, `RefusPied` gardant `RepartitionIncoherente` (85-3 AC-4 ; `pied` reste un
   `Result`), et le test de 85-3 qui fixait le refus (son AC-5) est **réécrit** en test de la branche servie, qui garde la vérification que la règle de la pièce lui est transmise (sous
   réserve de C-3a1-1). **Inventaire clos des sites qui nomment la variante** : `grep -rnF TypeNonServi crates/` à
   l'étape 0, chaque site écrit au Change Log (ligne citée) ; un bras de `match` d'un consommateur de 85-4a, 85-5 ou 85-6
   (`kesh-db`, `kesh-api`) qui la nomme est retiré avec elle (retrait mécanique, sans autre changement de ces fichiers) ;
   après le retrait, le même grep ne rend plus rien, hors historique des fiches. Une `RepartitionIncoherente` est un défaut structurel (parts exactes incohérentes avec le total),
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
   parts. La **part `gross` de la TVA du code** (`tva_gross(code)`) et `brut_gross(code)` sont rendues disponibles à
   88-3a2 (son AC-1, répartition entre comptes), sans seconde formule — la forme se choisit au développement et s'écrit au Dev Agent Record ; **par défaut**, aucune structure neuve : la fonction
   publique `pied_des_lignes_ttc(lignes_gross, regle)` rend déjà, dans le `par_code` de chaque `TauxPied`, la part
   `gross` d'un code (`tva` = `tva_gross(code)`, `net + tva` = `brut_gross(code)`), si bien que 88-3a2 l'appelle sur les
   mêmes lignes `gross` au lieu d'une seconde formule (C-3a1-2). Une forme qui ajouterait un champ à `CodePied` ou à
   `TauxPied` ne doit changer ni le format de `pied-vecteurs.json` ni la forme de `footer` (85-3), lus par 85-4b.
   **Le `net` d'un code** : pour sa part `gross`, `brut_gross(code) − tva_gross(code)` (la base absorbe l'arrondi, comme
   `vat_from_gross`, `vat.rs:56-68`) ; pour un code qui a des lignes des deux types, la somme de ses deux parts `net`
   (fusion de 85-3, C-3-10).
   Invariants : Σ `tva` par code = `tva` du taux ; `net_code + tva_code = brut_code` exactement (`brut_code` = brut
   **total** du code, lignes des deux types) ; aucune part `gross` < 0 ni > `brut_gross(code)`. **Écart d'un code à son
   attendu base × taux** (le symétrique de 85-3 AC-4 pour la part `gross`, pour que la validation de 88-3a2 ne fasse pas
   naître `VAT_AMOUNT_DEVIATION` sur un pied juste) : en `per_rate`, `|tva_gross(code) − line_vat_amount(brut_gross(code)
   − tva_gross(code), taux)|` est **au plus la borne `0,015 × (1 + taux ÷ 100) + 0,005`**, prouvée pour tout taux `≥ 0` : soit `X = brut_gross(code) × taux ÷ (100 + taux)` ;
   la part tronquée ou relevée d'un centime est à moins de 0,01 de la part exacte, celle-ci à au plus 0,005 de `X` (la
   TVA du sous-groupe est arrondie, et `brut_gross(code) ≤ B` : montants de lignes `≥ 0`, hypothèse déjà celle de « aucune part < 0 »), donc `|tva_gross(code) − X| < 0,015` ; l'attendu vaut `round(X + (X − tva_gross(code))
   × taux ÷ 100)` (la base est `brut_gross − tva_gross`), d'où un écart `< 0,015 × (1 + taux ÷ 100) + 0,005` : soit `0,0215` à 10 %, `0,0245` à 30 %, et, sur la grille du
   centime, **0,02 au plus pour un taux d'au plus 30 %** (l'inégalité est stricte et les deux montants sont sur la grille du
   centime : 0,02 tient en fait tant que la formule reste sous 0,03, soit un taux sous 66,7 % ; la fiche s'en tient à 30 %,
   qui couvre tout taux du jeu suisse) ; au-delà, c'est la formule, non 0,02, que la fiche donne pour borne. La borne de 0,01 de 85-3 AC-4 pour la part `net`, qui n'a pas le facteur
   `1 + taux ÷ 100`, ne se transpose pas. **La propriété testée est « écart ≤ la formule » sur le générateur de 85-3**
   (la formule, non un chiffre arrondi). Le relevé hors dépôt de la validation P1 de 88-3a1 (300 000 tirages de deux à
   douze codes, montants au centime et à quatre décimales, taux 2,6 %, 3,8 %, 8,1 % et 10 % : écart maximal 0,01) est une
   **observation** : il s'écrit au Dev Agent Record, il n'est pas l'assertion, et un relevé n'est pas une preuve. Un écart
   de 0,02 apparu au développement, pour un taux d'au plus 30 %, est dans la borne : il ne fait pas rougir le test, il
   s'écrit au Dev Agent Record et à 88-3a2, dont la tolérance est celle de son C-3a2-5 (`VAT_AMOUNT_DEVIATION` n'est qu'un
   avertissement) ; un écart au-delà de la formule fait rougir le test. En
   `per_line`, chaque ligne vérifie la borne de `vat.rs:56-68`, la somme d'un code peut s'en écarter davantage (motif des
   bases par ligne de 88-3a2 AC-1).

### Tests prescrits (AC-6) — tests d'abord, chacun rouge sans le code

6. **AC-6 — Tests du calcul pur.**

- **Vecteurs** : `pied-vecteurs.json` (85-3) reçoit au moins **quinze cas `gross`** : tout `gross` deux règles ; mixte
  au même taux, dont **un cas où un seul arrondi du taux (`round(Σ net × t/100 + B × t/(100+t))`) diffère d'un centime
  de la somme des deux sous-groupes arrondis** (cible de M7) ; trois taux ; deux codes au même taux ; **deux codes au
  même taux dont l'un porte des lignes `net` et `gross`** (part exacte sur `brut_gross`, cible de M11a) ; taux 0 ;
  arrondi aux 5 centimes positif et négatif ; une ligne de 0.01 ; quantité fractionnaire (`line_total` à 4 décimales) ;
  cas où `per_line` et `per_rate` diffèrent d'un centime. Les vecteurs s'écrivent **au format existant** (chaque ligne
  porte `type_prix` et `compte_id`, 85-3), sans clé neuve. ⚠️ **Le fichier est déjà lu par le test Vitest du miroir
  frontal de 85-4b** (son AC-7 : il compare les vecteurs `net`, et vérifie le refus de la branche `gross` « par les
  vecteurs `gross` de la table s'il y en a ») : l'étape 0 relit ce chargeur (ligne citée) ; ajouter des vecteurs `gross`
  ne doit pas le faire rougir (il y attend un refus, que le miroir frontal rend jusqu'à 88-3b) ; **un vecteur qui porte au moins une ligne `gross` — les vecteurs mixtes compris — est un vecteur `gross` pour ce chargeur** (85-3 AC-14 : « vecteurs `gross` et mixtes ») : l'étape 0 vérifie qu'il ne le compare pas comme un vecteur `net` ; s'il les comparait
  comme des vecteurs `net`, l'écart s'écrit au rapport et le filtre se pose dans ce chargeur, sans changer le format.
  88-3b réécrit ce cas de refus en comparaison (miroir frontal de la branche `gross`).
- Exemples chiffrés (dans le test, non recalculés) : une ligne TTC 108.10 à 8,1 % → net 100.00, TVA 8.10, brut
  108.10 ; trois lignes TTC de 10.00 à 8,1 % → `per_line` TVA 3 × 0.75 = 2.25, `per_rate` `vat_from_gross(30.00)` =
  2.25 — et un cas choisi où les deux diffèrent (à construire au test et à écrire au Dev Agent Record) ; **quatre codes
  de 0.05 TTC à 10 %** (la part négative d'AC-5) et un cas `per_line` à deux lignes d'un même code dont `vat_from_gross`
  de la somme diffère de la somme des `vat_from_gross`.
- Propriétés : `net + tva = brut` par taux et au total ; Σ `par_code.tva` = `tva` du taux ; pièce sans `gross` = pied
  de 85-3 (aucun appel de la branche) ; écart d'un code `gross` à son attendu base × taux en `per_rate` (AC-5 : écart ≤ la formule de AC-5 sur le générateur, rouge au-delà ; le 0,01 relevé n'est qu'une observation) ; part
  `gross` d'un code lue par `pied_des_lignes_ttc` égale à celle que porte le pied fusionné, pour un code sans ligne
  `net` (C-3a1-2).
- **Mutations** (chacune doit rougir un test nommé au Dev Agent Record) : (M1) ajouter la TVA à une ligne `gross` au
  lieu de l'extraire → vecteurs ; (M2) extraire par ligne en `per_rate` → cas où les règles diffèrent ; (M5) donner
  l'écart de répartition au plus grand brut (au lieu du plus fort reste) → le vecteur des quatre petits codes, et la
  `per_line` répartie par `vat_from_gross` de la somme d'une clé (au lieu de la somme des TVA de ligne) → AC-5 ; (M7)
  arrondir une seule fois le taux mixte → le vecteur mixte où les deux arrondis diffèrent (l'invariant `net + tva =
  brut` seul peut rester vert si le mutant dérive le brut de la TVA) ; (M11a) prendre le brut **total** du code
  (lignes `net` comprises) pour part exacte de la TVA `gross` → vecteur mixte à deux codes (`RepartitionIncoherente` ou
  TVA fausse).

## Tâches

- [ ] **T0 — Étape 0 : recontrôle des interfaces** (Change Log, ligne lue citée) : enums de 85-2 ; signature de `pied`,
      `pied_des_lignes_ttc`, `LignePied`, `TauxPied`, `CodePied` de 85-3 (paramètre `regle` présent ?) ;
      `repartir_au_plus_fort_reste` ; fusion par taux dans `pied` (C-3a1-3) ; producteur(s) de `RefusPied::TypeNonServi`
      et de `PRICE_TYPE_NOT_SERVED` (C-3a1-1), et **tous** les sites qui nomment la variante (`grep -rnF TypeNonServi
      crates/`, AC-1) ; format de `pied-vecteurs.json` et chargeur Vitest de 85-4b (AC-6). Tout écart s'écrit ici et au
      fichier d'epic.
- [ ] T1 — Tests d'abord (AC-6), vecteurs `gross` **avant** tout code.
- [ ] T2 — Branche `gross` (`pied_des_lignes_ttc`), répartition au plus fort reste réemployée, fusion de 85-3 éprouvée
      (complétée dans `pied` seulement si l'étape 0 la trouve absente), retrait de `TypeNonServi` et de ses bras
      (AC-1 à AC-5).

## Dépendances

Ce que la fiche attend, à recontrôler par la validation et à l'étape 0 (T0) :

- **Epic 85** — **bloquant** (88-3a1 se développe après la reprise de l'Epic 85 dans `epic/tva-8-reste`, C-0-1) :
  - **85-2** : enums `PriceType`/`VatRounding` dans `kesh-core`.
  - **85-3** : `pied`, `LignePied`, `TauxPied`, `CodePied`, `Pied`, `ArrondiPied` ; `pied_des_lignes_ttc` déclarée
    — `regle: VatRounding` déjà au paramètre (AC-1, C-3-12, recontrôlé à l'étape 0), la fusion par taux dans `pied` des
    sous-groupes `net` et `gross` (C-3-10, C-3-12 ; C-3a1-3), et `repartir_au_plus_fort_reste` (AC-4, C-3-13) ;
    `pied-vecteurs.json` (format : `type_prix` et `compte_id` par ligne, 85-3 § Tests).
  - **85-4b** : le chargeur Vitest de `pied-vecteurs.json` (son AC-7), qui vérifie le refus `gross` du miroir frontal
    sur les vecteurs `gross` de la table : il doit rester vert après l'ajout des vecteurs (AC-6).
  - **85-4a, 85-5, 85-6** : consommateurs de `pied` ; un bras qui nomme `RefusPied::TypeNonServi` se retire avec la
    variante (AC-1).
- **Epic 86** (86-4a AC-5, `ventiler_tva_comprise`) : sa branche `gross` « reprend le brut que 8.3 calcule » ; 88-3a1
  lui fournit `TauxPied.brut` et, par code, `CodePied.net` et `CodePied.tva` (AC-5 : `net + tva` = brut du code ; Σ des
  `TauxPied.brut` = `Pied.brut`, servi en `footer.gross`) ; aucune attente inverse.
- **Epic 87** (reçu, 87-1a) : le transfert au règlement se fait par code sur le pied ; 88-3a1 ne change que la
  composition du pied ; aucune attente.
- **Epic TVA-4b** : aucune interaction.
- **88-3a2** attend : la branche `gross` servie par `pied`, la part `gross` de la TVA d'un code et `brut_gross(code)`
  (AC-5, C-3a1-2 : par `pied_des_lignes_ttc` sur les lignes `gross`), le retrait de `RefusPied::TypeNonServi` (ou son report, C-3a1-1).
- **88-3b** attend : les vecteurs `gross` dans `pied-vecteurs.json` (miroir frontal).
- **88-5** : les LOW hors périmètre de cette story, s'il y en a.

## Dev Notes

- **Module** : `kesh-core` (branche du pied, répartition, `pied-vecteurs.json`). Aucun accès à la base, aucune route.
  Hors de `kesh-core`, seuls les bras de `match` qui nomment `RefusPied::TypeNonServi` (AC-1), retirés sans autre
  changement, et, si l'étape 0 le demande, le filtre du chargeur Vitest de 85-4b (AC-6).
- **DRY** : `vat_from_gross` est la seule extraction (déjà employée par l'assistant et le plan de codage) ; une seule
  répartition au plus fort reste (celle de 85-3, réemployée telle quelle, C-3-13 de 85-3) pour les codes, et pour les
  comptes dans 88-3a2.
- **Arrondi** : `MidpointAwayFromZero` (`Money::round_to_centimes`), comme `line_vat_amount` et `ROUND` de MariaDB
  (85-3 C-3-4).
- **Aucun nom de code** du jeu suisse en dur ; un code sans taux se reconnaît à son taux nul (catégorie absente).
- Le doc-comment du module `vat.rs` (l. 1, « Calcul de la TVA par ligne (FR55) ») et l'interdit DC7 (l. 102-105) sont
  réécrits par 85-3 ; 88-3a1 y ajoute la branche TTC (« TVA extraite par ligne en `per_line`, par taux en `per_rate` ;
  la base absorbe l'arrondi »), sans laisser une phrase contraire au code. Le doc-comment de `pied_des_lignes_ttc`
  (`pied.rs`, 85-3 AC-1 : « déclarée ici, implémentée par la story 8.3 ») est réécrit en celui de la branche servie, et
  celui de `RefusPied` perd la variante retirée.
- **Captures** : aucun contrôle visible.
- **Gate** : sans `kesh-db` (aucun dépôt, aucune migration) : gate ciblé entre les passes (`fmt` et `clippy` du
  workspace — un bras retiré dans `kesh-db` ou `kesh-api` s'y voit —, binaires de test de `kesh-core` et de chaque
  crate dont un bras est retiré) **et le test Vitest du miroir frontal de 85-4b** (il lit `pied-vecteurs.json`) ; gate
  complet, front compris, au push et au dernier commit de code (CLAUDE.md).

### Découpage (C-0-15) — pourquoi la couture ne laisse pas de montant faux

La fiche 88-3a portait une dérogation à la règle de splitting : scinder laisserait « un pied qui accepte `gross` et des
lecteurs qui l'ignorent ». La couture retenue l'évite : après 88-3a1, **aucune ligne `gross` ne peut exister** — l'API la
refuse toujours (`400 PRICE_TYPE_NOT_SERVED`, 85-4a, levé seulement par 88-3a2) et le miroir SQL de 85-3 n'a donc rien à
lire de neuf. La branche est servie et testée par vecteurs, sans être atteignable depuis l'API (C-3a1-1). Le
`CHECK` de 85-2 admet `gross` en base : aucune version publiée ne l'écrit pour autant, parce que 88-3a1 et 88-3a2 ne se
fusionnent vers `main` qu'ensemble (C-3a2-1) — une sauvegarde portant une ligne `gross` ne peut venir que d'une
version qui sert déjà ses lecteurs.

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
- **C-3a1-2** (neuf, validation P1) — **La part `gross` d'un code s'obtient par la fonction publique
  `pied_des_lignes_ttc`** appliquée aux seules lignes `gross` (son `par_code` porte `tva_gross(code)` et
  `net + tva = brut_gross(code)`), plutôt que par un champ neuf de `CodePied` : aucune structure ni format de vecteurs
  changés, aucune seconde formule pour 88-3a2 (AC-1 de 88-3a2). Une autre forme reste possible au développement, aux
  conditions d'AC-5, écrite au Dev Agent Record.
- **C-3a1-3** (neuf, validation P1) — **La fusion par taux reste celle de 85-3** (`pied`, C-3-10, C-3-12), non une
  seconde écriture : 88-3a1 implémente la seule branche `gross` et éprouve la fusion par ses vecteurs ; si l'étape 0 la
  trouve absente, elle se complète dans `pied`, à ce seul endroit, et l'écart s'écrit au rapport.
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
- 2026-12-10 — Validation P1 : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 6 LOW avant remédiation ; passe complète (P1), modèle A.
  Correspondance avec 88-3a vérifiée contre la fiche d'avant le découpage (`51b960dea^`) : aucun AC, test ni mutation
  perdu ni doublé (la phrase « Pour AC-6, l'appelant fournit… » de l'ancien AC-5 est à 88-3a2 AC-1, la propriété Σ bases
  à 88-3a2 AC-15). Remédié : AC-1, T0, T2, Dev Notes — inventaire clos des sites qui nomment `RefusPied::TypeNonServi`
  (bras des consommateurs de 85-4a, 85-5, 85-6 hors de `kesh-core`, que « `kesh-core` seul » ignorait) (MEDIUM, né du
  découpage) ; AC-6, Dépendances, Dev Notes (gate) — `pied-vecteurs.json` est déjà lu par le test Vitest de 85-4b, qui
  attend un refus sur les vecteurs `gross` : format inchangé, chargeur recontrôlé, Vitest au gate (MEDIUM, né du
  découpage ; la fiche disait « lu par Vitest dans 88-3b ») ; intro, AC-1, T2, C-3a1-3 — la fusion par taux est écrite
  par 85-3 (C-3-10, C-3-12), la fiche la faisait aussi écrire ici (MEDIUM, fiche d'origine) ; AC-6 — M7 visait le seul
  invariant `net + tva = brut`, vert par construction pour un mutant qui dérive le brut : vecteur mixte où les deux
  arrondis diffèrent (MEDIUM, fiche d'origine). LOW : forme par défaut de la part `gross` d'un code
  (`pied_des_lignes_ttc` publique, C-3a1-2) ; `net` d'un code défini, ligne de l'Epic 86 précisée (`CodePied` n'a pas de
  brut) ; propriété d'écart base × taux d'un code `gross` (symétrique de 85-3 AC-4) ; paragraphe « Découpage » adossé à
  C-3a2-1 (le `CHECK` admet `gross`) ; doc-comments de `pied.rs` ; vecteur de M11a aligné (deux codes, l'un mixte).
  Statut `drafted` (MEDIUM rendus : passe suivante requise).
- 2026-12-10 — Validation P2 : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW avant remédiation ; passe ciblée (P2), modèle B, sur la
  remédiation de la P1 (vérifiée contre `vat.rs:40`, `:83`, `:56-68`, `vat_lines.rs:1018`, `vat_assistant.rs:332-333` et
  les fiches 85-3 AC-1, AC-4, AC-5, AC-14 et 85-4b AC-7, 85-4a de la branche de l'Epic 85 : inventaire de
  `TypeNonServi`, fusion par taux, chargeur Vitest, C-3a1-2 et C-3a1-3 justes ; reprises croisées de `reprises-croisees.md`
  qui concernent cette fiche appliquées : signature `pied_des_lignes_ttc(lignes, regle)`, sous-groupes arrondis chacun,
  `repartir_au_plus_fort_reste`, aucune migration). Remédié : AC-5, AC-6 — la propriété d'écart d'un code `gross` à son
  attendu base × taux, ajoutée en P1 à `≤ 0,01` sur un relevé, n'est pas un théorème : la base `brut_gross − tva_gross`
  ajoute le facteur `1 + taux ÷ 100` que la part `net` de 85-3 n'a pas, la borne prouvée est 0,02 ; la propriété testée
  reste `≤ 0,01` sur le générateur et rougit au delà de 0,02 (MEDIUM, né de la remédiation de P1) ; AC-6 — un vecteur
  mixte est un vecteur `gross` pour le chargeur Vitest de 85-4b (LOW) ; AC-1 — le test réécrit de 85-3 AC-5 garde la
  vérification de la transmission de la règle (LOW). Statut `drafted` (MEDIUM rendu : passe suivante requise).
- 2026-12-10 — Validation P3 : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW avant remédiation ; passe ciblée (P3), modèle C, sur la
  remédiation de la P2 (commit `967b6d43d` : AC-5, AC-6). Vérifié contre `vat.rs:40`, `:56-68`, `:60` (borne du centime
  « pour tout taux `≤ 100` »), `:65` (avertissement `VAT_AMOUNT_DEVIATION`), `:83-84`, `vat_lines.rs:412`, et la fiche 85-3
  de la branche de l'Epic 85 (AC-4 : `per_rate`, net, `≤ 0,01` ; AC-5 : refus `gross` fixé, transmission de la règle
  testée ; AC-14 : vecteurs `gross` et mixtes) ; `grep -rnF TypeNonServi crates/` vide sur la branche. Reprises de
  `reprises-croisees.md` qui concernent cette fiche : appliquées (signature `pied_des_lignes_ttc(lignes, regle)`,
  sous-groupes arrondis chacun, `repartir_au_plus_fort_reste`, aucune migration). Remédié : AC-5 — la borne `0,02` que la P2
  donnait pour tout taux est fausse au-delà de 33,3 % (la formule `0,015 × (1 + taux ÷ 100) + 0,005` atteint 0,025) ; la
  fiche prouve la formule, et 0,02 pour un taux d'au plus 30 % (MEDIUM, né de la remédiation de P2) ; AC-5 et AC-6 — la
  propriété « ≤ 0,01, rouge au-delà de 0,02 » se contredisait : l'assertion est « écart ≤ la formule », le 0,01 du relevé
  n'est qu'une observation (MEDIUM, né de la remédiation de P2). LOW non remédié : notation décimale mêlée (`0.05`,
  `108.10` dans les exemples, `0,015` en prose) — convention de la fiche, sans effet sur le calcul. Reste à reprendre
  ailleurs : la tolérance de 88-3a2 doit être la formule, non `0,02` (P2, reconduit) ; AC-5 renvoie désormais cette
  tolérance à C-3a2-5 de 88-3a2 (note de l'orchestrateur, LOW remédié). Statut `drafted` (MEDIUM rendus :
  passe suivante requise).
- 2026-12-10 — Validation P4 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW avant remédiation ; passe ciblée (P4), modèle B, sur la
  remédiation de la P3 (commit `4b6858bcc` : AC-5, AC-6). Dérivation de la borne refaite : avec `X = brut_gross(code) ×
  taux ÷ (100 + taux)`, `|tva_gross(code) − X| < 0,015`, base `= brut_gross − tva_gross`, attendu `= round(X + d × taux ÷ 100)`
  avec `d = X − tva_gross(code)`, d'où `|tva_gross(code) − attendu| < 0,015 × (1 + taux ÷ 100) + 0,005` : juste, et
  conforme au calcul de `vat.rs:56-68` (`−e × (1 + t ÷ 100)`) ; assertion « écart ≤ formule » à AC-5 et AC-6 cohérente,
  0,01 donné comme observation, renvoi à C-3a2-5 de 88-3a2 (ligne 480) juste ; aucune copie restante de « ≤ 0,01, rouge au
  delà de 0,02 » hors historique (grep des valeurs `0,02`, `0,01`, `0,025`, `33,3`, `0,015` dans la fiche, l'epic et le
  registre). Reprises de `reprises-croisees.md` qui concernent cette fiche : appliquées. Aucune interface d'écran. Remédié
  (LOW) : AC-5 — la borne de 0,02 tient sur la grille du centime tant que la formule reste sous 0,03 (inégalité stricte), non
  seulement jusqu'à 33,3 % ; la fiche s'en tient à 30 % et le dit ; hypothèse `brut_gross(code) ≤ B` (montants `≥ 0`)
  écrite dans la preuve. Reste à reprendre ailleurs : 88-3a2 (AC-1, C-3a2-5) écrit « au plus 0,02 » sans condition de taux,
  à aligner sur « 0,02 pour un taux d'au plus 30 %, sinon la formule ». Validation terminée : aucun finding au-dessus de
  LOW ; statut `ready-for-dev`.
