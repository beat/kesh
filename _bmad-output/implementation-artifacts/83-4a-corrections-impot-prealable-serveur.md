# Story 83-4a — Corrections de l'impôt préalable et part déductible : le calcul et l'API

Status: ready-for-dev

<!-- Fiche fille de 83-4 (`83-4-corrections-impot-prealable.md`, `split`), écrite par bmad-create-story le
2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 rédigée, en validation, non développée).
Les numéros de ligne cités sont ceux de ce commit. Depuis, 83-1 a été découpée (C-0-6) en **83-1a** (calcul pur,
`kesh-core` : `83-1a-formulaire-effectif-calcul-pur.md`) et **83-1b** (lecture, service, routes, documentation :
`83-1b-formulaire-effectif-lecture-routes.md`) ; la validation P1 de cette fiche (2026-12-06) a reporté toutes les
références vers les filles, avec leurs numéros d'AC (les numéros de la mère ne valent plus). La section Dépendances
dit ce que cette story en attend, à recontrôler à l'étape 0 du développement. -->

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
  d'information et deux avertissements non bloquants au `FormulaireTva` de 83-1a.
- **Méthodes et modes** : le formulaire n'est servi qu'en méthode effective, contre-prestations convenues, sur une
  période couverte par une inscription (83-1a AC-2, 83-1b AC-2 : `409 VAT_FORM_UNAVAILABLE`, motifs
  `method_not_served` pour la TDFN et le taux forfaitaire, `consideration_not_served` pour le mode reçu,
  `not_registered`, `year_not_set`). Les champs et avertissements de cette story n'existent donc qu'en effective
  convenue ; en TDFN, le 415 relève de l'Epic 86 (conception § 3.1, « Viennent ensuite 415 ») ; les rôles différés ne
  sont jamais lus (83-1a AC-4).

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
moins une ligne porte une contribution (`contributions` de `lines`, 83-1a AC-12) au chiffre
`CHIFFRE_DEGREVEMENT_ULTERIEUR`, `CHIFFRE_CORRECTION_PREALABLE` ou `CHIFFRE_REDUCTION_DEDUCTION` (constantes publiques
de `vat_form.rs`, 83-1a AC-8 : **aucun littéral 410, 415 ou 420** dans le code de production de la story ; la garde
mécanique de 83-1a AC-5 ne vise que les 3xx, celle-ci se vérifie à la revue et au `grep -nE "\b4(10|15|20)\b"` du
code ajouté, sortie au Dev Agent Record) ; `amount` = somme des contributions de ces lignes à ce chiffre (signée
comme le chiffre) ; `reason` = le **libellé de l'écriture** (`description` de la ligne de détail, 83-1a AC-12),
jamais vide (C-4-2 ; contrainte `chk_journal_entries_description_nonempty`,
`20260412000001_journal_entries.sql:31`). Ordre : chiffre, date, numéro d'écriture, `entryId`, code. La liste est
**dérivée des `lines` contributives** par une fonction pure unique de `kesh-core` (aucune seconde lecture, aucun
second calcul des chiffres). **Invariant** : pour chacun des trois chiffres, la somme des `amount` égale le chiffre —
test de propriété (générateur de 83-1a AC-6) et assertion dans chaque test e2e de la story. Un chiffre sans ligne
contributive n'a aucune entrée ; une ligne hors des jours inscrits ou non résolue n'a pas de contribution, donc pas
d'entrée. `corrections` et `nonDeductible` (AC-3) sont **toujours sérialisés**, listes vides comprises.

**AC-2 — Unités de comparaison : une seule règle, celle de la saisie, extraite.** La formation des unités de 81-4b
s'**extrait** de `avertissements_du_groupe` (`vat_lines.rs:534-647`) en **une** fonction publique de `vat_lines.rs`
(`unites_de_comparaison`, nom au choix du développement), qu'appellent `avertissements_du_groupe` — **sans
changement de comportement** : les tests de 81-4b, et ceux de 83-3a qui la réemploie, restent verts sans
modification — **et** le formulaire ; aucune seconde écriture de la règle dans `vat_form` (C-4-14). Ses entrées sont,
par ligne du groupe, le débit, le crédit, le rôle du compte, le rôle de ligne et la base déclarée (vue minimale que
chaque appelant construit, depuis `LigneACoder` ou `LigneCodeeLue`) ; elle rend chaque unité avec son **côté**
(`est_cote_impot_prealable`, `vat_lines.rs:437`, rendue `pub` par 83-1a AC-7), ses lignes `tax`, sa **base**, et sa
**tolérance** (`tolerance_de_comparaison`, AC-4). La règle, inchangée :
- chaque ligne `tax` qui porte `vat_base_amount` forme sa propre unité, de base = la base déclarée ;
- les autres lignes `tax` forment **une unité par côté** avec les lignes `base`, de base = `|Σ (débit − crédit)|`
  des lignes `base` (fonction `montant`, `vat_lines.rs:392`).

Le formulaire l'applique **dans `calculer_formulaire`**, sur `EntreeFormulaire.lignes` et `.codes` (le `lines` du
résultat ne porte ni le rôle du compte ni la part déductible), aux lignes `CH` de rôle `base` ou `tax`, datées d'un
jour inscrit (`inscription_a_la_date`, 83-1a AC-13 : **le même prédicat**, aucune copie), d'un code présent dans
`codes`, de genre `purchase` ou `acquisition` et de `deductible_pct` < 100, regroupées par **(écriture, `vat_group`)**
— lecture du groupe pour l'information seulement, jamais pour un chiffre (consignes de l'epic). Il **ne garde que les
unités du côté de l'impôt préalable** : une unité du côté de la TVA due (acquisition) n'entre ni à la base, ni à
l'attendu, ni au déduit — sans quoi une acquisition saisie avec sa ligne de base, sa ligne de TVA due à base déclarée
et sa ligne d'impôt préalable compterait deux fois sa base (cas admis par 83-1a AC-4, `VAT_FORM_DECLARED_BASE_IGNORED`).
Un groupe **sans unité du côté de l'impôt préalable** (aucune ligne `tax` : code à 0 % ou TVA oubliée ; acquisition
sans ligne d'impôt préalable) forme **une** unité de **déduit nul**, de base `montant` des lignes `base`, ou, si le
groupe n'en a pas, la somme des bases déclarées de ses lignes `tax` du côté de la TVA due.
**Signe** : chaque montant d'une unité est signé dans le sens d'un achat — le signe est celui de `Σ (débit − crédit)`
des lignes `base` du groupe ; à défaut, celui des lignes `tax` de l'unité (côté de l'impôt préalable, débit positif) ;
à défaut (unité de déduit nul d'une acquisition sans base), celui de `Σ (crédit − débit)` des lignes de TVA due. Une
unité dont les bases sont au crédit (avoir fournisseur, contre-passation) est négative. Tests purs : un groupe 1 base /
1 `tax` ; 2 bases / 1 `tax` ; 1 `tax` à base déclarée sans base ; groupe sans `tax` ; contre-passation (négatif) ;
acquisition à deux lignes `tax` sans ligne de base (seul le côté de l'impôt préalable est « déduit ») ; acquisition à
ligne de base, ligne due à base déclarée et ligne d'impôt préalable (base comptée **une** fois) ; acquisition sans
ligne d'impôt préalable (unité de déduit nul, base déclarée de la ligne due) ; `avertissements_du_groupe` rend les
mêmes avertissements avant et après l'extraction (tests de 81-4b inchangés).

**AC-3 — La part non déductible par code (information).** `FormulaireTva` gagne `nonDeductible: [{ vatCodeId,
vatCode, kind, box, category, rate, deductiblePct, base, expectedTax, expectedDeductible, expectedNonDeductible,
deductedTax }]`, une entrée par **(code, taux)**, triées par code court (`vatCode`), puis `vatCodeId`, puis taux
décroissant, l'entrée de taux `null` en dernier, pour les seuls codes de l'AC-2 ayant au moins une unité dans la
période. Par unité : `taux` = taux de la catégorie du code à la date de l'écriture, lu dans `EntreeFormulaire.taux`
(`TauxParDate`, 83-1a AC-14), que la lecture historique de 83-1b remplit **pour toute ligne dont le code porte
une catégorie, tous genres** (83-1b AC-5, AC-6, D-1b-4 : les codes d'achat y sont déjà ; cette story ne touche pas
`kesh-db`, C-4-15 annoté) ; `attendu = tva_attendue(|base|, taux, None)` (`vat_lines.rs:732`) ;
`(déductible, non déductible) = scinder_tva(attendu, pct)` (`:724`) ; `déduit = Σ (débit − crédit)` des lignes `tax` de
l'unité (côté de l'impôt préalable) ; base et attendus signés par l'unité (AC-2). L'entrée somme ses unités. `box` = le
`form_box` du code (`purchase` : toujours posé, `categorie_exigee`, `vat_codes.rs:302-310`) ou la constante
`CHIFFRE_PREALABLE_DES_ACQUISITIONS` (83-1a AC-7) ; montants, taux et parts sérialisés en **chaînes** comme le reste du
résultat (83-1a AC-14), et tout champ `box` s'appelle `chiffre` en Rust avec `#[serde(rename = "box")]` (83-1a, C-1a-10),
dans `corrections` comme dans `nonDeductible` ; `deductiblePct`
= la part du code **aujourd'hui** (`CodeDuFormulaire.deductible_pct`, C-4-13). Taux absent à la date → `rate`,
`expectedTax`, `expectedDeductible`, `expectedNonDeductible` à `null` pour l'unité, et l'entrée de ce taux porte ces
champs à `null` ; aucun avertissement neuf : l'entrée à `null` est elle-même le signal, que l'écran affiche (83-3b)
(C-4-9, annoté). **Aucun chiffre ne dépend de cette section** : test de propriété — le même jeu de lignes, avec
`deductible_pct` tiré au hasard dans 0 à 100 pour chaque code d'achat, rend des `figures`, `suppliesPerRate`,
`acquisitions` et `totals` identiques. Test de parité avec la saisie : une écriture construite comme le plan du bouton
(`taxLineOffer`, `frontend/src/lib/features/journal-entries/vat-lines.ts:435-496` : part déductible `scinder_tva(line_vat_amount(base, taux), pct).0` sur
`VatRecoverable`, reste sans code sur la charge), sur les vecteurs de `scinder_tva_suit_les_vecteurs`
(`vat_lines_tests.rs:347`), rend `deductedTax = expectedDeductible` exactement, et `expectedNonDeductible` égal au
montant de la ligne non codée.

**AC-4 — Avertissement : la part non déductible n'a pas été scindée.** Pour une unité gardée par l'AC-2 dont le taux
est connu, si `|déduit| > |attendu déductible| + tolérance de l'unité`, le formulaire porte l'avertissement
`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`, **non bloquant**, avec `lineId` (première ligne `tax` de l'unité), `expected`
(part déductible attendue) et `found` (déduit), en chaînes. Une unité de déduit nul ne l'émet jamais.
**Tolérance** : celle de 81-4b, extraite dans `vat_lines.rs` en une fonction publique
`tolerance_de_comparaison(nombre_de_bases: usize) -> Decimal` (`0,01 × max(1, n)` ; une unité à base déclarée
l'appelle avec 1), appelée par `avertissements_du_groupe` (`:598`, `:641`, sans changement de comportement : les tests
de 81-4b restent verts) et rendue par `unites_de_comparaison` (AC-2) au formulaire. Un défaut de déduction (déduit
inférieur) n'est pas averti ici (C-4-4 : c'est un écart de la concordance). Tests purs : 50 % non scindé (déduit =
attendu entier) → averti ; scindé → rien ; écart d'un centime sur une base → rien, de deux centimes → averti ; 0 % avec
une ligne `tax` → averti ; contre-passation d'un achat non scindé → averti (valeurs absolues) ; 100 % → jamais (code
hors de l'AC-2).

**AC-5 — Avertissement : chiffre de correction négatif.** Si l'un des trois chiffres de correction (constantes de
l'AC-1) est **négatif** sur la période, le formulaire porte `VAT_FORM_CORRECTION_NEGATIVE`, **non bloquant**, avec
`box` et `lineId` (première ligne, dans l'ordre des `lines`, dont la contribution à ce chiffre est négative). Le
chiffre est rendu tel quel (C-4-6, Q-4-3). Tests : une correction 415 de mars contre-passée en août → le 3e trimestre
porte 415 négatif et l'avertissement, le 1er non ; correction et contre-passation dans la même période → 415 = 0, aucun
avertissement.

**AC-6 — Ni l'un ni l'autre ne bloque, et rien d'autre ne change.** Les deux codes neufs s'ajoutent à la liste fermée
de 83-1a AC-9 — `CodeAvertissementFormulaire` (`ALL`, `as_str`, réciproque) —, et `est_bloquant()`, **le seul endroit
où le caractère bloquant s'écrit**, rend `false` pour eux (aucune seconde liste, aucun `blocking: false` écrit
ailleurs). 83-5b ne refuse donc pas le XML pour eux (Q-4-2). Le test de 83-1a qui énumère les valeurs de
`est_bloquant()` passe de six à huit codes : c'est, avec l'ajout des champs neufs aux comparaisons de JSON entier, la
**seule** attente de 83-1a ou de 83-1b qui change ; tous les autres tests de 83-1a et 83-1b restent verts sans
modification (les constructions littérales de `FormulaireTva` des tests reçoivent seulement les deux champs neufs,
listes vides). Aucune ligne hors des jours inscrits n'entre en `corrections` ni en `nonDeductible` : tests purs — une
correction 415 et un achat à 50 % datés avant l'inscription (le prédicat de 83-1a AC-13) → aucune entrée, aucun
avertissement de cette story (celui de 83-1a, `VAT_FORM_LINE_OUTSIDE_REGISTRATION`, reste émis seul, une fois par ligne `tax`). La comparaison avec et sans lignes `DE` (83-1b AC-4) reste identique, les champs neufs compris — un code
`DE` partiellement déductible n'apparaît pas dans `nonDeductible` : test.

**AC-7 — La concordance ne voit pas d'écart dans une scission juste.** 83-3a (AC-6) juge l'écart base × taux par
`avertissements_du_groupe` elle-même, rendue publique, qui applique déjà la part déductible du côté de l'impôt
préalable (`tva_attendue(…, Some(pct))`, `vat_lines.rs:583`) ; cette story n'y ajoute aucune règle (C-4-5), et
l'extraction des AC-2 et AC-4 ne change pas son comportement. À l'étape 0 : si 83-3a, au développement, a écrit son
attendu autrement, la correction se fait **dans** `avertissements_du_groupe`, sans seconde règle. La part non déductible
portée **sans code** au compte de la charge n'est ni sur un compte de TVA ni codée : elle n'entre pas au mouvement
comparé et n'est pas un écart (83-3a teste déjà la scission juste à 60 %). Test e2e neuf, dans
`crates/kesh-api/tests/vat_concordance_e2e.rs` (83-3a) : code d'achat à 50 %, base 1000.00 au taux normal de la date,
TVA **non scindée** (TVA entière sur `VatRecoverable`) → **un** écart `TAX_AMOUNT_DEVIATION`, d'`expected` la part
déductible ; la même écriture scindée → aucun écart ; et le formulaire de la même période porte l'avertissement de
l'AC-4 pour la première seulement.

**AC-8 — Tests e2e du formulaire.** Fichier neuf `crates/kesh-api/tests/vat_form_deductibilite_e2e.rs` (montage de
`vat_form_e2e.rs` de 83-1b réemployé, aucun helper recopié — le mettre en commun dans le module d'aide des tests,
`crates/kesh-api/tests/common/`, s'il n'y est pas) :
- codes créés par l'API ou retrouvés **par genre, chiffre, catégorie et juridiction** (jamais par nom : consignes
  de l'epic) ; un code d'achat 400 au taux normal à `deductiblePct` « 50 » créé par `POST /vat-codes` (genre `purchase`,
  catégorie `normal`, `deductiblePct` en chaîne), dont le taux de la date figure à `nonDeductible[].rate` (le taux d'un
  code d'achat est lu, D-1b-4) ;
- une correction de part privée : écriture de libellé « Part privée du véhicule, art. 31 LTVA », ligne `tax` d'un
  code de genre `correction` et de chiffre 415 au crédit de `VatRecoverable`, base déclarée, contrepartie sans code
  → 415 au formulaire, `corrections` porte l'écriture avec ce `reason` ;
- un dégrèvement ultérieur (genre `correction`, 410, au débit de `VatRecoverable`) et une réduction pour subventions
  (420, au crédit) → une entrée chacun, invariant de l'AC-1 ;
- l'achat à 50 % scindé et non scindé (AC-3, AC-4) ; la contre-passation de la correction (AC-5) ;
- un code d'achat `DE` à 50 %, posé en fixture par SQL direct (l'API ne pose pas la juridiction ; patron de
  `vat_codes_e2e.rs:1005` et de 83-1b AC-4) : absent de `nonDeductible` et de tout avertissement ;
- la part déductible du code passée de 50 à 80 % par `PUT /vat-codes/{id}` après la passation : `nonDeductible` de la
  période suit la part d'aujourd'hui, aucun chiffre ne change (limite C-4-13, test qui la fixe) ;
- la clé d'API et le rôle Consultation lisent les champs neufs (route inchangée).

**AC-9 — Documentation de l'API.** `docs/api-external.md`, section de `GET /vat-periods/{year}/{period}/form` (écrite
par 83-1b, AC-8) : les champs `corrections` et `nonDeductible` (sens, signe, « information sans effet sur les
chiffres », taux `null` quand aucun taux n'existe à la date, part déductible **du code aujourd'hui**), les deux codes
d'avertissement et leurs champs, la phrase « le motif d'une correction est le libellé de l'écriture ». Gardes de
textes (`textes_coherents.rs`) vertes.

**AC-10 — Les titres des deux avertissements.** 83-2a (AC-7, C-2-21) veut, pour **chaque** code de
`CodeAvertissementFormulaire::ALL`, un **titre sans variable** `vat-form-warning-<suffixe>` dans les quatre
catalogues de `kesh-i18n` (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), où le suffixe est le code sans
son préfixe `VAT_FORM_`, en minuscules, `_` → `-`, rendu par `cle_du_titre_d_avertissement` (écrite par 83-2a, AC-7, dans `services/formulaire_tva.rs` de 83-1b) ; sa garde
G33 (c) et (d) l'exige dans les deux sens, et dit que **83-4a** ajoute ses deux codes à `ALL` et leurs titres. L'ordre
de l'epic (83-2 avant 83-4) fait que 83-2a est fusionnée quand cette story se développe ; cette story pose donc, dans
un bloc `# Story 83-4a` des quatre catalogues, **deux** clés exactes : `vat-form-warning-non-deductible-not-split` et
`vat-form-warning-correction-negative`, **sans variable**. Texte français : « Impôt préalable déduit au-delà de la part
déductible » et « Chiffre de correction de l'impôt préalable négatif » ; les trois autres langues au glossaire
(`docs/i18n-glossaire.md`). Les messages détaillés à variables (`{found}`, `{expected}`, `{box}`) de 83-3b AC-9 sont
d'**autres** clés, que 83-3b pose (C-2-21) : cette story ne les pose pas. Test : G33 (c) et (d) verts ; si 83-2a n'est
pas fusionnée (ordre rompu), les deux clés se posent quand même ici et 83-2a les trouve (C-4-16).

## Tâches

- [ ] T0 — Étape 0 : relire au code de la tête (83-1a, 83-1b, 83-2a, 83-3a développées) chaque attente
  de la section Dépendances ; écrire au Dev Agent Record les écarts et leur traitement, lignes lues citées.
- [ ] T1 — `kesh-core/src/accounting/vat_lines.rs` : `tolerance_de_comparaison` (AC-4) et `unites_de_comparaison`
  (AC-2) extraites, appelées par `avertissements_du_groupe` ; tests de 81-4b et de 83-3a verts sans modification.
- [ ] T2 — `kesh-core/src/accounting/vat_form.rs` (ou sous-module `vat_form_deductibilite.rs` si le fichier dépasse
  une taille lisible, au choix du développement ; tests dans `vat_form_tests.rs`, patron de 83-1a) : `corrections`
  (AC-1), unités du formulaire (AC-2), `nonDeductible` (AC-3), avertissements et liste fermée (AC-4, AC-5, AC-6), tests
  purs et de propriété.
- [ ] T3 — Concordance (AC-7) : test e2e ; correction dans `avertissements_du_groupe` seulement si l'étape 0 en
  montre le besoin.
- [ ] T4 — *(Sans objet, validation P2.)* Aucun code `kesh-db` : `taux_des_lignes` de 83-1b lit déjà le taux de toute
  ligne à catégorie, tous genres (83-1b AC-6, D-1b-4). À l'étape 0 (T0), relire cette lecture ; si elle ne rend pas le
  taux d'un code d'achat (contrat de 83-1b rompu), le dire au Dev Agent Record et corriger **dans** 83-1b, sans seconde
  lecture ici ; l'e2e de l'AC-8 (`nonDeductible[].rate` non nul) en est la sonde.
- [ ] T5 — Tests e2e (AC-8).
- [ ] T6 — `docs/api-external.md` (AC-9) ; catalogues `kesh-i18n`, deux titres (AC-10).
- [ ] T7 — Gates au dernier commit de code : `cargo fmt`, clippy du workspace, nextest **complète** (`kesh-core`,
  dont dépend tout le workspace), gate frontend (`front.sh` : les tests du frontend lisent les catalogues de
  `kesh-i18n`, que T6 touche), pas d'E2E Playwright (aucun écran neuf) ;
  `grep -nE "\b4(10|15|20)\b"` du code de production ajouté au Dev Agent Record (AC-1).

## Dev Notes

### L'existant à réemployer (tête 7e80b426e)

- `scinder_tva` (`vat_lines.rs:724`), `tva_attendue` (`:732`), `montant` (`:392`, privée : employée par
  `unites_de_comparaison`, qui vit dans le même fichier), `est_cote_impot_prealable` (`:437`, `pub` par 83-1a AC-7),
  `avertissements_du_groupe` (`:534`, règle des unités : base déclarée seule, autres lignes contre la somme des bases,
  côté par côté, groupe sans `tax` en effective ; rendue publique par 83-3a AC-6).
- `CodeLu.deductible_pct` (`vat_lines.rs:132`) : 83-1a construit `CodeDuFormulaire` depuis `CodeLu` (83-1a AC-14,
  contrat : « `deductible_pct`, lu par 83-4a »), donc la part déductible est déjà dans l'entrée du calcul.
- Règle de la part déductible : 0 à 100, différente de 100 seulement pour `purchase` et `acquisition`
  (`vat_codes.rs:362-368`) — un code de vente, hors champ ou de correction est toujours à 100 : aucune entrée
  `nonDeductible` possible pour eux. Un code `purchase` porte toujours une catégorie (`categorie_exigee`,
  `vat_codes.rs:302`).
- La part déductible d'un code **employé** se modifie (`update_vat_code`, `routes/vat_codes.rs:741-744` : seuls le
  genre, le chiffre, la catégorie et les méthodes sont figés) : d'où C-4-13 et Q-4-6.
- Codes de correction du jeu suisse (`vat_codes.rs:631-668`) : ne pas les nommer dans le code de production ; les
  tests les retrouvent par genre et chiffre.

### Pièges

- **Aucune jointure qui multiplie** : les unités se forment par groupe pour l'**information**, chaque ligne `tax`
  n'appartient qu'à une unité ; les chiffres restent ceux de 83-1a, ligne par ligne.
- **Ne pas recalculer la TVA d'un chiffre** : `nonDeductible` n'alimente ni 400/405, ni 500/510, ni le XML.
- **Double base d'une acquisition** : seules les unités du côté de l'impôt préalable comptent (AC-2) ; l'unité de la
  ligne due à base déclarée n'en est pas une, comme 83-1a AC-7 ne compte qu'une base.
- **Taux** : la lecture historique de 83-1b (`find_for_category_at_date_historique`, 83-1b AC-5), jamais
  `find_for_category_at_date` (prédicat `active`).
- **Libellé** : `reason` est le libellé tel qu'en base (déjà épuré à la saisie, `routes/journal_entries.rs:743`) ;
  ne pas le tronquer côté serveur (500 caractères au plus, `:568`).
- **Côté lu au rôle du compte** : le côté d'une ligne `tax` (impôt préalable ou TVA due) se lit au rôle de son compte,
  comme à la saisie (AC-2). Un compte dont le rôle de TVA a été retiré après la passation range la ligne du côté de la
  TVA due : elle n'entre pas dans le « déduit » alors que 83-1a la compte au 400 par le genre de son code ; limite
  assumée de l'information (aucun chiffre n'en dépend), l'unité est alors de déduit nul.
- **Part déductible d'aujourd'hui** : la changer après coup change `nonDeductible` et l'AC-4 des périodes passées
  (C-4-13) ; ne pas la dater par un autre moyen (aucune migration dans l'epic).

### Splitting préventif

Modules : `kesh-core`, `kesh-api` (tests seulement), `kesh-i18n` (catalogues, AC-10), `docs/` — quatre, sous le seuil de
la règle (« plus de cinq ») depuis que T4 (`kesh-db`) est sans objet (validation P2, D-1b-4). Pas de découpage.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_lines.rs`) | `tolerance_de_comparaison` (1, 2, 0 base) ; `unites_de_comparaison` (cas de l'AC-2) ; tests de 81-4b inchangés |
| `kesh-core` (`vat_form_tests.rs`) | corrections : ordre, montant, invariant ; unités du formulaire (AC-2, dont les trois cas d'acquisition) ; part non déductible : 50 %, 0 %, deux taux, taux absent, contre-passation, acquisition ; parité avec le plan du bouton (vecteurs) ; avertissements AC-4 ×6, AC-5 ×2 ; lignes hors des jours inscrits (AC-6) ; liste fermée (huit codes, `est_bloquant`) ; **propriétés** : Σ corrections = 410/415/420, chiffres indépendants de `deductible_pct` |
| `kesh-api/tests/vat_form_deductibilite_e2e.rs` | AC-8 entier |
| `kesh-api/tests/vat_concordance_e2e.rs` (83-3a) | AC-7 (non scindé : un écart ; scindé : aucun) |

## Dépendances

| Story | Ce que la fiche en attend exactement | État |
|---|---|---|
| 83-1a | `kesh-core/src/accounting/vat_form.rs` : `calculer_formulaire(&EntreeFormulaire) -> FormulaireTva`, pur (AC-14) ; `EntreeFormulaire` (`lignes: Vec<LigneCodeeLue>` avec `account_role`, `codes: HashMap<i64, CodeDuFormulaire>` portant `deductible_pct`, `taux: TauxParDate`, `inscriptions`) ; `FormulaireTva` sérialisable en `camelCase`, montants en chaînes, avec `figures`, `lines` (AC-12 : `lineId`, `entryId`, `entryNumber`, `entryDate`, `description`, `vatCodeId`, `vatCode`, `vatRole`, `vatGroup`, `debit`, `credit`, `declaredBase`, `contributions`), `warnings` (`AvertissementFormulaire` à `lineId?`, `box?`, `expected?`, `found?` facultatifs, AC-14) ; sens 410 = débit − crédit, 415 et 420 = crédit − débit (AC-8, C-1-15) ; constantes `CHIFFRE_DEGREVEMENT_ULTERIEUR`, `CHIFFRE_CORRECTION_PREALABLE`, `CHIFFRE_REDUCTION_DEDUCTION`, `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (AC-7, AC-8) ; `CodeAvertissementFormulaire::ALL` et `est_bloquant()` (AC-9) ; `inscription_a_la_date` (AC-13) ; `est_cote_impot_prealable` `pub` (AC-7) ; générateur des propriétés (AC-6) | drafted, en validation |
| 83-1b | `taux_des_lignes(executor, company_id, &lignes, &codes) -> TauxParDate` par `find_for_category_at_date_historique` (AC-5, AC-6), lu pour toute ligne à catégorie, tous genres (D-1b-4), sans que cette story y touche ; le service `formulaire_tva` et la route `GET /api/v1/vat-periods/{year}/{period}/form` rendent le `FormulaireTva` tel quel (les champs neufs passent sans code de route) ; montage de `vat_form_e2e.rs` ; section de `docs/api-external.md` (AC-8) | drafted, en validation |
| 83-3a | `avertissements_du_groupe` publique, réemployée par la concordance (AC-6), dont la part déductible est celle de la saisie ; `vat_concordance_e2e.rs` et l'écart `TAX_AMOUNT_DEVIATION` | drafted |
| 83-2a | la garde G33 (c) et (d) : un titre sans variable `vat-form-warning-<suffixe>` par code de `ALL`, quatre catalogues `kesh-i18n` (AC-7, C-2-21) ; elle compte « six codes » dans son texte, huit après cette story : AC-10 | drafted |
| 83-5b | lit `figures` pour 410, 415, 420 ; **ignore** `corrections` et `nonDeductible` (information, absente du XML eCH-0217) ; ne refuse pas le XML pour les deux avertissements neufs (non bloquants) | backlog |
| 83-3b (ex-83-4b, C-0-7) | affiche `corrections`, `nonDeductible` (taux `null` compris) et les deux avertissements (écran, PDF) ; ne pose pas les deux titres sans variable (posés ici, AC-10) ; pose elle-même les messages détaillés à variables, sous d'autres clés (C-2-21, C-3b-4) | drafted |
| 81-4b, 81-5a | `scinder_tva`, `tva_attendue`, règle des unités et tolérance (`avertissements_du_groupe`) ; plan du bouton de scission | done, fusionnées |
| 81-1a, 81-1c | `deductible_pct` et sa règle ; codes de correction du jeu suisse | done, fusionnées |

## Notes de version

- **Ajouté** — Le formulaire de décompte de TVA liste les corrections de l'impôt préalable (chiffres 410, 415, 420)
  écriture par écriture, avec leur motif, le libellé de l'écriture (#393, en partie).
- **Ajouté** — Pour chaque code d'achat partiellement déductible, le formulaire montre, à titre d'information, la
  base, la part déductible et la part non déductible attendues, et l'impôt préalable effectivement déduit ; il
  avertit quand l'impôt préalable déduit dépasse la part déductible (part non déductible non scindée), et quand un
  chiffre de correction est négatif sur la période. Aucun chiffre du formulaire ne change.
- **À savoir** — La part déductible lue est celle du code aujourd'hui : la changer modifie cette information pour les
  périodes passées, jamais leurs chiffres. Les factures fournisseur déduisent encore la TVA en entier jusqu'aux
  documents codés ; Kesh ne calcule pas les corrections de la double affectation, de la part privée ou des
  subventions : l'écriture codée 410, 415 ou 420 se passe à la main, avec son motif en libellé.

## Choix autonomes et questions produit

Ceux de la mère (C-4-1 à C-4-6, Q-4-1 à Q-4-4), et :

- **C-4-7** — La liste des corrections est une entrée par (écriture, chiffre, code), dérivée des `lines`
  contributives, et non une ligne par ligne d'écriture : le motif est celui de l'écriture. Réversible.
- **C-4-8** — Les unités de comparaison reprennent la règle de 81-4b (base déclarée seule ; autres lignes contre la
  somme des bases ; groupe sans `tax`), pour que la saisie, le formulaire et la concordance disent la même chose ;
  la tolérance est **extraite** en une fonction publique unique (`tolerance_de_comparaison`), sans changer le
  comportement de 81-4b. *(Annoté en validation P1 : la formation des unités elle-même s'extrait aussi, C-4-14.)*
- **C-4-9** — Taux absent à la date : champs attendus à `null`, sans avertissement neuf. *(Annoté en validation P1 :
  le motif d'origine, « 83-1 et la saisie le signalent déjà », était faux pour les codes d'achat — 83-1a AC-5 ne lit
  aucun taux pour eux et n'émet jamais `VAT_RATE_MISSING_AT_DATE`, et l'avertissement de la saisie n'est pas conservé ;
  le choix reste, sur un autre motif : l'entrée à `null` est elle-même le signal, documenté et affiché par 83-3b.)*
- **C-4-10** — Les deux avertissements neufs sont non bloquants (`est_bloquant() == false`).
- **C-4-13** (validation P1) — La part déductible lue par le formulaire est celle **du code aujourd'hui**
  (`vat_codes.deductible_pct`), comme à la saisie et à la concordance (Q-3-2, renvoyée à 83-4 par 83-3a) : la dater
  exigerait une colonne, donc une migration, exclue de l'epic. Effet : changer la part d'un code employé change
  `nonDeductible` et l'avertissement de l'AC-4 des périodes passées, jamais un chiffre. Documenté (AC-9, notes de
  version) et fixé par un test (AC-8). Réversible (Q-4-6).
- **C-4-14** (validation P1) — La formation des unités s'extrait de `avertissements_du_groupe` en une fonction
  publique unique de `vat_lines.rs`, appelée par la saisie, la concordance (par `avertissements_du_groupe`) et le
  formulaire ; le formulaire n'en garde que les unités du côté de l'impôt préalable et ajoute une unité de déduit nul
  pour un groupe qui n'en a pas. Alternative écartée : une seconde écriture de la règle dans `vat_form` (dérive
  possible, et double comptage de la base d'une acquisition). Sans effet sur le comportement de la saisie.
- **C-4-15** (validation P1) — `taux_des_lignes` (83-1b) lit aussi le taux des codes `purchase` de `deductible_pct` <
  100 (seuls à en avoir besoin pour l'AC-3) ; la fonction pure ne le consulte que pour `nonDeductible` et l'AC-4,
  jamais pour un chiffre (83-1a AC-5 inchangé : un taux absent ne retire pas l'impôt préalable). Alternative :
  demander à 83-1b de lire tous les codes `purchase` (lectures inutiles à 100 %). Réversible. *(Annoté en validation P2 :
  **sans objet** — 83-1b, validation P4, D-1b-4, lit déjà le taux de toute ligne dont le code porte une catégorie, tous
  genres ; T4 et le module `kesh-db` sont retirés, la fiche ne touche plus `kesh-db`.)*
- **C-4-16** (validation P1) — Les messages des deux avertissements vont aux catalogues de `kesh-i18n` avec les codes,
  par la story qui fusionne la seconde (83-4a si 83-2a est déjà là, sinon 83-2a), pour que le test de parité de 83-2a
  ne rougisse jamais ; 83-3b ne les repose pas. *(Annoté en validation P2 : ce que 83-2a exige est un **titre sans
  variable** par code (`vat-form-warning-<suffixe>`, C-2-21), non le message détaillé ; l'ordre de l'epic mettant
  83-2a avant 83-4a, c'est 83-4a qui pose les deux titres (AC-10) ; les messages à variables de 83-3b sont d'autres
  clés, posées par 83-3b.)*
- **Q-4-5** — `nonDeductible` doit-il aussi porter un total général (somme des parts non déductibles attendues) ?
  Suivi : non, l'écran peut le sommer (83-3b, ex-83-4b).
- **Q-4-6** (validation P1) — Faut-il dater la part déductible d'un code (colonne datée, Epic 84 au plus tôt) ou
  refuser son changement sur un code employé, comme le genre ou le chiffre (`409 VAT_CODE_IN_USE`) ? Suivi : part du
  code aujourd'hui (C-4-13).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`), fille serveur de 83-4 : 9 AC, choix C-4-7 à C-4-10, question Q-4-5.
- 2026-12-06 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW, tous de la
  rédaction d'origine (première passe, aucun recyclage). Remédiés dans la fiche : références à la mère 83-1 (`split`)
  reportées vers 83-1a et 83-1b avec leurs numéros d'AC (M1) ; taux des codes d'achat absent de `taux_des_lignes` de
  83-1b → T4 rendu inconditionnel, C-4-15 (M2) ; motif faux de C-4-9 annoté (M3) ; règle des unités : extraction
  unique `unites_de_comparaison` et côté de l'impôt préalable seul, double base d'une acquisition fermée, unité de
  déduit nul précisée, signe défini, C-4-14 (M4) ; part déductible d'aujourd'hui (Q-3-2 renvoyée à 83-4) traitée :
  C-4-13, Q-4-6, test et documentation (M5) ; liste fermée par `CodeAvertissementFormulaire`/`est_bloquant()`, test des
  valeurs `blocking` de 83-1a qui passe à huit, messages aux catalogues `kesh-i18n` (AC-10 neuf, C-4-16) au lieu de
  l'« écran de 83-2 » et de `sitesTotal` (M6) ; constantes `CHIFFRE_*` de 83-1a au lieu des littéraux 410, 415, 420
  (M7). LOW remédiés : AC-7 aligné sur 83-3a AC-6 (fichier, code d'écart, cas neuf seul) ; méthodes et modes non servis
  écrits ; fixture `DE` par SQL ; entrée du calcul (`EntreeFormulaire`, non `lines`) ; ordre de `nonDeductible` et
  listes toujours sérialisées ; champs facultatifs des avertissements déjà livrés par 83-1a ; splitting recompté (cinq
  modules, au seuil). Choix neufs C-4-13 à C-4-16, question Q-4-6 (à reporter au registre par l'orchestrateur).
  10 AC. Statut `drafted` (passe suivante requise : MEDIUM rendus).
- 2026-12-06 — **Validation P2** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW avant remédiation.
  Les deux MEDIUM viennent de remédiations de la P1 devenues fausses ou inexactes (recyclage, et non de la conception
  d'origine) ; les LOW de la rédaction. Remédiés : (M1) T4 et C-4-15 sans objet — 83-1b (P4, D-1b-4) lit déjà le taux de
  toute ligne à catégorie, tous genres : T4, le module `kesh-db` et la nextest « imposée par `kesh-db` » retirés, quatre
  modules ; (M2) AC-10 : le titre exigé par 83-2a est sans variable (`vat-form-warning-<suffixe>`, C-2-21), non le message
  de 83-3b ; les deux clés nommées (`…-non-deductible-not-split`, `…-correction-negative`), posées ici dans l'ordre de
  l'epic (83-2a avant 83-4a), branche « sinon 83-2a les pose » retirée ; (L) lignes hors des jours inscrits : test
  prescrit ; `box`→`chiffre` serde et montants en chaînes dans `corrections` et `nonDeductible` ; « T3/T1 » de l'AC-5
  en trimestres ; constructions littérales de `FormulaireTva` des tests ; compte de rôle de compte retiré (Pièges) ;
  citations (`categorie_exigee` `:302`, chemin de `taxLineOffer`). Aucun nouveau choix ni question. Statut `drafted`
  (MEDIUM rendus : passe suivante requise).
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit de la validation P2, relues au code de la tête et contre 83-1a, 83-1b — `ready-for-dev` —, 83-2a et 83-3b) :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** avant remédiation, tous remédiés. Justes au code et cohérentes : T4 sans objet
  (83-1b AC-6 « de tout genre », D-1b-4) ; titres sans variable `vat-form-warning-non-deductible-not-split` et
  `-correction-negative` (83-2a AC-7, AC-8 G33 (c)/(d), C-2-21 ; suffixe des deux codes `VAT_FORM_…`) ; `form_box` toujours
  posé d'un code `purchase` (`categorie_exigee`, `vat_codes.rs:302-310`, `(_, None) => None`) ; `deductiblePct` reçu en
  chaîne (`routes/vat_codes.rs:205`) ; `chiffre`/`serde(rename = "box")` (83-1a C-1a-10) ; côté lu au rôle du compte
  (`est_cote_impot_prealable`, `vat_lines.rs:437-446`, rôle absent → TVA due). LOW (résidus du symptôme de la P2, valeur
  grepée) : ligne 83-3b des Dépendances qui disait encore « ne repose pas les messages si cette story les a posés »
  (titres posés ici, messages détaillés par 83-3b) ; T7 « si T6 touche les catalogues », condition toujours vraie
  (le frontend lit les catalogues de `kesh-i18n`, `i18n-keys.test.ts:51`) ; AC-6 : `VAT_FORM_LINE_OUTSIDE_REGISTRATION`
  émis une fois par ligne `tax` ; AC-10 : `cle_du_titre_d_avertissement` écrite par 83-2a dans le fichier de 83-1b.
  Aucun choix neuf. À reporter hors de cette fiche : 83-3b dit encore « posés par 83-4a ou 83-2a » / « sinon 83-2a »
  (l. 159, 210, 335, 352, 360) ; 83-2a « six codes » (l. 238). Statut `ready-for-dev` (aucun finding au-dessus de LOW ;
  remédiation sans code de production).
