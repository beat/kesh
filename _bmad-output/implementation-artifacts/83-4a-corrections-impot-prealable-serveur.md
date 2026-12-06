# Story 83-4a — Corrections de l'impôt préalable et part déductible : le calcul et l'API

Status: drafted

<!-- Fiche fille de 83-4 (`83-4-corrections-impot-prealable.md`, `split`), écrite par bmad-create-story le
2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 rédigée, en validation, non développée).
Les numéros de ligne cités sont ceux de ce commit ; les noms de 83-1 (`vat_form.rs`, `FormulaireTva`,
`calculer_formulaire`, `formulaire_tva`, route `…/form`) sont ceux de sa fiche : la section Dépendances dit ce que
cette story en attend, à recontrôler à la validation et à l'étape 0 du développement. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective**,
je veux **que le formulaire calculé par Kesh liste mes corrections de l'impôt préalable avec leur motif, me dise, code
par code, la part d'impôt préalable non déductible attendue et ce que j'ai déduit, et m'avertisse d'une déduction
au-delà de la part déductible**,
afin de **justifier mes corrections et de ne pas sur-déduire sans le voir** (art. 29 à 33 LTVA, #393).

- Fille **serveur** de 83-4 (fiche mère : contexte établi au code, choix C-4-1 à C-4-6, questions Q-4-1 à Q-4-4,
  limites, ce qui reste ouvert de #393). Écran et PDF : 83-3b (`83-3b-concordance-corrections-ecran.md`, ex-83-4b
  regroupée avec l'écran de la concordance, C-0-7).
- **Issue** : commits `refs #393` ; aucune fermeture (#393 reste ouverte, mère § « Ce qui reste ouvert »).
- **Aucune migration**, aucune route neuve, **aucun chiffre du formulaire ne change** : la story ajoute des champs
  d'information et deux avertissements non bloquants au `FormulaireTva` de 83-1.

## Ce que la conception demande (recopié, fait foi pour le développement)

- § 3.1, déductibilité : « la part non déductible d'un code d'achat (`deductible_pct` < 100) ne va pas sur le compte
  d'impôt préalable. À la saisie, Kesh scinde la ligne de TVA en une part déductible (compte de TVA) et une part non
  déductible, portée au compte de la charge. Les corrections globales (double affectation, art. 30 ; part privée,
  art. 31 ; subventions, art. 33 al. 2) passent par des écritures codées 410, 415 ou 420. »
- § 3.1, tableau : « 410, 415, 420 — lignes des codes `correction` (dégrèvement ultérieur, corrections,
  réductions), **avec le motif de l'écriture** ».
- § 0, principe 5 : « Kesh refuse l'impossible, avertit sur le discutable ».
- § 1.3 : « Kesh ne recalcule pas : la TVA déductible est celle qui a été facturée » — d'où : la part non déductible
  est une **information attendue**, jamais un chiffre recalculé (C-4-3).

## Critères d'acceptation

**AC-1 — La liste des corrections et leur motif.** `FormulaireTva` gagne `corrections: [{ box, entryId,
entryNumber, entryDate, vatCodeId, vatCode, reason, amount }]` : une entrée par **(écriture, chiffre, code)** dont au
moins une ligne contribue (AC-10 de 83-1) au chiffre 410, 415 ou 420 ; `amount` = somme des contributions de ces
lignes à ce chiffre (signée comme le chiffre) ; `reason` = le **libellé de l'écriture** (`description` de la ligne
de détail, AC-13 de 83-1), jamais vide (C-4-2 ; contrainte `chk_journal_entries_description_nonempty`,
`20260412000001_journal_entries.sql:31`). Ordre : chiffre, date, numéro d'écriture, `entryId`, code. La liste est
**dérivée des `lines` contributives** par une fonction pure unique de `kesh-core` (aucune seconde lecture, aucun
second calcul des chiffres). **Invariant** : pour chacun des chiffres 410, 415, 420, la somme des `amount` égale le
chiffre — test de propriété (générateur de 83-1, AC-8) et assertion dans chaque test e2e de la story. Un chiffre
sans ligne contributive n'a aucune entrée.

**AC-2 — Unités de comparaison (fonction pure, la même règle qu'à la saisie).** Pour la part non déductible et
l'avertissement de l'AC-4, les lignes `CH` comptées par 83-1 (jours inscrits, AC-13 bis de 83-1 : **le même
prédicat**, aucune copie) d'un code de genre `purchase` ou `acquisition` dont `deductible_pct` < 100 se regroupent par
**(écriture, `vat_group`)** — lecture du groupe pour l'information seulement, jamais pour un chiffre (consignes de
l'epic) — puis en **unités**, selon la règle de 81-4b (`avertissements_du_groupe`, `vat_lines.rs:534-647`) :
- chaque ligne `tax` qui porte `vat_base_amount` (pour une acquisition : seulement du côté de la TVA due, AC-9 de
  83-1 — sa base sert alors au côté de l'impôt préalable du groupe s'il n'y a pas de ligne de base) forme sa propre
  unité, de base = la base déclarée ;
- les autres lignes `tax` du groupe forment une unité avec les lignes `base`, de base = `|Σ (débit − crédit)|` des
  lignes `base` (fonction `montant`, `vat_lines.rs:392`) ;
- un groupe **sans ligne `tax`** (code à 0 % déductible, ou TVA oubliée) forme une unité de déduit nul.
Signe : chaque montant de l'unité est signé dans le sens d'un achat (débit positif) ; une unité dont les bases sont
au crédit (avoir fournisseur, contre-passation) est négative. Tests purs : un groupe 1 base / 1 `tax` ; 2 bases /
1 `tax` ; 1 `tax` à base déclarée sans base ; groupe sans `tax` ; contre-passation (négatif) ; acquisition à deux
lignes `tax` (seul le côté de l'impôt préalable est « déduit »).

**AC-3 — La part non déductible par code (information).** `FormulaireTva` gagne `nonDeductible: [{ vatCodeId,
vatCode, kind, box, category, rate, deductiblePct, base, expectedTax, expectedDeductible, expectedNonDeductible,
deductedTax }]`, une entrée par **(code, taux)**, dans l'ordre du code puis du taux décroissant, pour les seuls codes
de l'AC-2 ayant au moins une unité dans la période. Par unité : `taux` = taux de la catégorie à la date de l'écriture
(lecture historique de 83-1, AC-7) ; `attendu = tva_attendue(|base|, taux, None)` (`vat_lines.rs:732`) ;
`(déductible, non déductible) = scinder_tva(attendu, pct)` (`:724`) ; `déduit = Σ (débit − crédit)` des lignes `tax` de
l'unité du côté de l'impôt préalable (`est_cote_impot_prealable`, `vat_lines.rs:437`, rendue `pub` par 83-1) ;
chaque montant signé par l'unité (AC-2). L'entrée somme ses unités. `box` = le `form_box` du code (`purchase`) ou la
constante `CHIFFRE_PREALABLE_DES_ACQUISITIONS` de 83-1 (AC-9 de 83-1). Taux absent à la date → `rate`,
`expectedTax`, `expectedDeductible`, `expectedNonDeductible` à `null` pour l'unité, et l'entrée de ce taux porte ces
champs à `null` (aucun avertissement neuf : 83-1 et la saisie le signalent déjà). **Aucun chiffre ne dépend de cette
section** : test de propriété — le même jeu de lignes, avec `deductible_pct` tiré au hasard dans 0 à 100 pour chaque
code d'achat, rend des `figures`, `suppliesPerRate`, `acquisitions` et `totals` identiques. Test de parité avec la
saisie : une écriture construite comme le plan du bouton (`taxLineOffer`, `vat-lines.ts:435-496` : part déductible
`scinder_tva(line_vat_amount(base, taux), pct).0` sur `VatRecoverable`, reste sans code sur la charge), sur les
vecteurs de `scinder_tva_suit_les_vecteurs` (`vat_lines_tests.rs:347`), rend `deductedTax = expectedDeductible`
exactement, et `expectedNonDeductible` égal au montant de la ligne non codée.

**AC-4 — Avertissement : la part non déductible n'a pas été scindée.** Pour une unité d'un code à `deductible_pct`
< 100 dont le taux est connu, si `|déduit| > |attendu déductible| + tolérance`, le formulaire porte l'avertissement
`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`, **non bloquant** (`blocking: false`), avec `lineId` (première ligne `tax` de
l'unité du côté de l'impôt préalable), `expected` (part déductible attendue) et `found` (déduit), en chaînes.
**Tolérance** : celle de 81-4b, extraite dans `vat_lines.rs` en une fonction publique
`tolerance_de_comparaison(nombre_de_bases: usize) -> Decimal` (`0,01 × max(1, n)` ; `0,01` pour une unité à base
déclarée), appelée par `avertissements_du_groupe` (`:598`, `:641`, sans changement de comportement : les tests de
81-4b restent verts) **et** par le formulaire. Un défaut de déduction (déduit inférieur) n'est pas averti ici (C-4-4 :
c'est un écart de la concordance). Tests purs : 50 % non scindé (déduit = attendu entier) → averti ; scindé →
rien ; écart d'un centime sur une base → rien, de deux centimes → averti ; 0 % avec une ligne `tax` → averti ;
contre-passation d'un achat non scindé → averti (valeurs absolues) ; 100 % → jamais.

**AC-5 — Avertissement : chiffre de correction négatif.** Si le chiffre 410, 415 ou 420 de la période est
**négatif**, le formulaire porte `VAT_FORM_CORRECTION_NEGATIVE`, **non bloquant**, avec `box` et `lineId` (première
ligne, dans l'ordre des `lines`, dont la contribution à ce chiffre est négative). Le chiffre est rendu tel quel
(C-4-6, Q-4-3). Tests : une correction 415 de mars contre-passée en août → le T3 porte 415 négatif et l'avertissement,
le T1 non ; correction et contre-passation dans la même période → 415 = 0, aucun avertissement.

**AC-6 — Ni l'un ni l'autre ne bloque, et rien d'autre ne change.** Les deux codes neufs entrent dans la liste close
des codes d'avertissement du formulaire (celle de 83-1, AC-10 bis) avec `blocking: false` ; un test de la liste close
les nomme. 83-5b ne refuse donc pas le XML pour eux (Q-4-2). Tous les tests de 83-1 restent verts **sans
modification de leurs attentes**, hormis l'ajout des champs neufs dans les comparaisons de JSON entier (AC-5 de 83-1 :
la comparaison avec et sans lignes `DE` reste identique, les champs neufs compris — un code `DE` partiellement
déductible n'apparaît pas dans `nonDeductible` : test).

**AC-7 — La concordance ne voit pas d'écart dans une scission juste.** Dans la concordance (83-3), l'écart « groupe
dont la TVA s'écarte de base × taux » d'un code partiellement déductible se juge, côté impôt préalable, sur la
**part déductible** (`tva_attendue(base, taux, Some(pct))`) avec `tolerance_de_comparaison` — par la fonction
partagée qu'emploie 83-3 ; si 83-3 a écrit son attendu sans la part déductible, cette story le corrige **dans cette
fonction**, sans seconde règle. La part non déductible portée **sans code** au compte de la charge n'est ni sur un
compte de TVA ni codée : elle n'entre pas au mouvement comparé et n'est pas un écart. Tests e2e, dans le fichier de
tests de la concordance de 83-3 : code d'achat à 50 %, base 1000.00 au taux normal de la date, TVA scindée (part
déductible sur `VatRecoverable`, reste sans code sur la charge) → **aucun écart** ; même écriture non scindée (TVA
entière sur `VatRecoverable`) → **un écart**, d'attendu la part déductible ; et le formulaire de la même période porte
l'avertissement de l'AC-4 pour la seconde seulement.

**AC-8 — Tests e2e du formulaire.** Fichier neuf `crates/kesh-api/tests/vat_form_deductibilite_e2e.rs` (montage de
`vat_form_e2e.rs` de 83-1 réemployé, aucun helper recopié — le mettre en commun dans le module d'aide des tests s'il
n'y est pas) :
- codes créés par l'API ou retrouvés **par genre, chiffre, catégorie et juridiction** (jamais par nom : consignes
  de l'epic) ; un code d'achat 400 au taux normal à `deductiblePct` « 50 » créé par `POST /vat-codes` ;
- une correction de part privée : écriture de libellé « Part privée du véhicule, art. 31 LTVA », ligne `tax` d'un
  code de genre `correction` et de chiffre 415 au crédit de `VatRecoverable`, base déclarée, contrepartie sans code
  → 415 au formulaire, `corrections` porte l'écriture avec ce `reason` ;
- un dégrèvement ultérieur (genre `correction`, 410, au débit de `VatRecoverable`) et une réduction pour subventions
  (420, au crédit) → une entrée chacun, invariant de l'AC-1 ;
- l'achat à 50 % scindé et non scindé (AC-3, AC-4) ; la contre-passation de la correction (AC-5) ;
- un code d'achat `DE` à 50 % : absent de `nonDeductible` et de tout avertissement ;
- la clé d'API et le rôle Consultation lisent les champs neufs (route inchangée).

**AC-9 — Documentation de l'API.** `docs/api-external.md`, section de `GET /vat-periods/{year}/{period}/form` (écrite
par 83-1, AC-16) : les champs `corrections` et `nonDeductible` (sens, signe, « information sans effet sur les
chiffres »), les deux codes d'avertissement et leurs champs, la phrase « le motif d'une correction est le libellé de
l'écriture ». Gardes de textes (`textes_coherents.rs`) vertes.

## Tâches

- [ ] T0 — Étape 0 : relire au code de la tête (83-1, 83-3 développées) chaque attente de la section Dépendances ;
  écrire au Dev Agent Record les écarts et leur traitement, lignes lues citées.
- [ ] T1 — `kesh-core/src/accounting/vat_lines.rs` : `tolerance_de_comparaison` extraite et appelée par
  `avertissements_du_groupe` (AC-4) ; tests de 81-4b verts.
- [ ] T2 — `kesh-core/src/accounting/vat_form.rs` (ou sous-module `vat_form_deductibilite.rs` si le fichier dépasse
  une taille lisible, au choix du développement) : `corrections` (AC-1), unités (AC-2), `nonDeductible` (AC-3),
  avertissements (AC-4, AC-5, AC-6), tests purs et de propriété.
- [ ] T3 — Concordance (AC-7) : test et, au besoin, correction de la fonction d'attendu partagée.
- [ ] T4 — `kesh-db` **seulement si** la lecture des taux de 83-1 ne couvre pas les catégories des codes d'achat
  (Dépendances) : élargir `taux_des_lignes` ; tests du dépôt ; nextest complète obligatoire dans ce cas.
- [ ] T5 — Tests e2e (AC-8).
- [ ] T6 — `docs/api-external.md` (AC-9). Si l'écran de 83-2 tient une liste close des codes d'avertissement avec
  un test de parité, y ajouter les deux messages dans les quatre locales (aucun autre changement d'écran), et
  recompter `sitesTotal` depuis la source.
- [ ] T7 — Gates : nextest complète (touche `kesh-core`, et `kesh-db` au besoin), gate frontend (front.sh) si T6 touche
  le catalogue, pas d'E2E Playwright (aucun écran neuf).

## Dev Notes

### L'existant à réemployer (tête 7e80b426e)

- `scinder_tva` (`vat_lines.rs:724`), `tva_attendue` (`:732`), `montant` (`:392`, privée : la rendre `pub(crate)` si
  le formulaire l'appelle, ou réemployer la somme de 83-1), `est_cote_impot_prealable` (`:437`, `pub` par 83-1),
  `avertissements_du_groupe` (`:534`, règle des unités : base déclarée seule, autres lignes contre la somme des bases,
  côté par côté, groupe sans `tax` en effective).
- `CodeLu.deductible_pct` (`vat_lines.rs:132`) : 83-1 construit `CodeDuFormulaire` depuis `CodeLu` (AC-14 de 83-1),
  donc la part déductible est déjà dans l'entrée du calcul.
- Règle de la part déductible : 0 à 100, différente de 100 seulement pour `purchase` et `acquisition`
  (`vat_codes.rs:362-368`) — un code de vente, hors champ ou de correction est toujours à 100 : aucune entrée
  `nonDeductible` possible pour eux.
- Codes de correction du jeu suisse (`vat_codes.rs:631-668`) : ne pas les nommer dans le code de production ; les
  tests les retrouvent par genre et chiffre.

### Pièges

- **Aucune jointure qui multiplie** : les unités se forment par groupe pour l'**information**, chaque ligne `tax`
  n'appartient qu'à une unité ; les chiffres restent ceux de 83-1, ligne par ligne.
- **Ne pas recalculer la TVA d'un chiffre** : `nonDeductible` n'alimente ni 400/405, ni 500/510, ni le XML.
- **Double base d'une acquisition** : la base déclarée du côté de la TVA due sert d'unité ; la ligne de l'impôt
  préalable se compare à elle (pas de seconde base), comme 83-1 AC-9 ne compte qu'une base.
- **Taux** : la lecture historique de 83-1 (`find_for_category_at_date_historique`), jamais
  `find_for_category_at_date` (prédicat `active`).
- **Libellé** : `reason` est le libellé tel qu'en base (déjà épuré à la saisie, `routes/journal_entries.rs:743`) ;
  ne pas le tronquer côté serveur (500 caractères au plus, `:568`).

### Splitting préventif

Modules : `kesh-core`, `kesh-api` (tests seulement), `docs/`, et au besoin `kesh-db` et le catalogue du frontend
(T4, T6) — sous le seuil. Pas de découpage.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_lines.rs`) | `tolerance_de_comparaison` (1, 2, 0 base) ; tests de 81-4b inchangés |
| `kesh-core` (`vat_form`) | corrections : ordre, montant, invariant ; unités ×6 (AC-2) ; part non déductible : 50 %, 0 %, deux taux, taux absent, contre-passation, acquisition ; parité avec le plan du bouton (vecteurs) ; avertissements AC-4 ×6, AC-5 ×2 ; liste close ; **propriétés** : Σ corrections = 410/415/420, chiffres indépendants de `deductible_pct` |
| `kesh-api/tests/vat_form_deductibilite_e2e.rs` | AC-8 entier |
| tests de la concordance (83-3) | AC-7 (scindé : aucun écart ; non scindé : un écart) |

## Dépendances

| Story | Ce que la fiche en attend exactement | État |
|---|---|---|
| 83-1 | `kesh-core/src/accounting/vat_form.rs` : `calculer_formulaire(&EntreeFormulaire) -> FormulaireTva`, pur ; `FormulaireTva` sérialisable en `camelCase`, montants en chaînes, avec `figures` (410, 415, 420 compris), `lines` (chaque ligne codée `CH` avec `lineId`, `entryId`, `entryNumber`, `entryDate`, `description`, `vatCodeId`, `vatCode`, `vatRole`, `vatGroup`, `debit`, `credit`, `declaredBase`, `contributions`), `warnings` (`{ code, lineId, …, blocking }`, liste close de codes) ; sens 410 = débit − crédit, 415 et 420 = crédit − débit (C-1-15) ; `CodeDuFormulaire` porte `deductible_pct` (via `CodeLu`) ; le prédicat des jours inscrits (AC-13 bis) est une fonction réemployable ; `est_cote_impot_prealable` `pub` ; `CHIFFRE_PREALABLE_DES_ACQUISITIONS` ; la table des taux (`TauxParDate`, lecture historique) couvre la catégorie de **toute** ligne codée de la période, codes d'achat compris (sinon T4) ; le service `formulaire_tva` et la route `GET /api/v1/vat-periods/{year}/{period}/form` rendent le `FormulaireTva` tel quel (les champs neufs passent sans code de route). Si l'avertissement de 83-1 n'admet pas des champs `expected`, `found`, `box`, cette story les ajoute en optionnels. | fiche en validation |
| 83-3 | la concordance juge l'écart base × taux par une fonction partagée, à laquelle l'AC-7 impose la part déductible ; un fichier de tests e2e de la concordance où ajouter les deux cas | fiche à écrire |
| 83-2 | si l'écran tient une liste close des codes d'avertissement (test de parité), T6 y ajoute les messages | fiche à écrire |
| 83-5b | lit `figures` pour 410, 415, 420 ; **ignore** `corrections` et `nonDeductible` (information, absente du XML eCH-0217) ; ne refuse pas le XML pour les deux avertissements neufs (non bloquants) | backlog |
| 83-3b (ex-83-4b, C-0-7) | affiche `corrections`, `nonDeductible` et les deux avertissements (écran, PDF) | drafted |
| 81-4b, 81-5a | `scinder_tva`, `tva_attendue`, règle des unités et tolérance (`avertissements_du_groupe`) ; plan du bouton de scission | done, fusionnées |
| 81-1a, 81-1c | `deductible_pct` et sa règle ; codes de correction du jeu suisse | done, fusionnées |

## Notes de version

- **Ajouté** — Le formulaire de décompte de TVA liste les corrections de l'impôt préalable (chiffres 410, 415, 420)
  écriture par écriture, avec leur motif, le libellé de l'écriture (#393, en partie).
- **Ajouté** — Pour chaque code d'achat partiellement déductible, le formulaire montre, à titre d'information, la
  base, la part déductible et la part non déductible attendues, et l'impôt préalable effectivement déduit ; il
  avertit quand l'impôt préalable déduit dépasse la part déductible (part non déductible non scindée), et quand un
  chiffre de correction est négatif sur la période. Aucun chiffre du formulaire ne change.
- **À savoir** — Les factures fournisseur déduisent encore la TVA en entier jusqu'aux documents codés ; Kesh ne
  calcule pas les corrections de la double affectation, de la part privée ou des subventions : l'écriture codée 410,
  415 ou 420 se passe à la main, avec son motif en libellé.

## Choix autonomes et questions produit

Ceux de la mère (C-4-1 à C-4-6, Q-4-1 à Q-4-4), et :

- **C-4-7** — La liste des corrections est une entrée par (écriture, chiffre, code), dérivée des `lines`
  contributives, et non une ligne par ligne d'écriture : le motif est celui de l'écriture. Réversible.
- **C-4-8** — Les unités de comparaison reprennent la règle de 81-4b (base déclarée seule ; autres lignes contre la
  somme des bases ; groupe sans `tax`), pour que la saisie, le formulaire et la concordance disent la même chose ;
  la tolérance est **extraite** en une fonction publique unique (`tolerance_de_comparaison`), sans changer le
  comportement de 81-4b.
- **C-4-9** — Taux absent à la date : champs attendus à `null`, sans avertissement neuf (83-1 et la saisie le
  signalent déjà).
- **C-4-10** — Les deux avertissements neufs sont non bloquants (`blocking: false`).
- **Q-4-5** — `nonDeductible` doit-il aussi porter un total général (somme des parts non déductibles attendues) ?
  Suivi : non, l'écran peut le sommer (83-3b, ex-83-4b).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`), fille serveur de 83-4 : 9 AC, choix C-4-7 à C-4-10, question Q-4-5.
