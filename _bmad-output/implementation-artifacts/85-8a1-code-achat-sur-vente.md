# Story 85-8a1 : Un code d'achat sur une vente ne passe plus inaperçu, et ne se recopie plus

Status: drafted

*Epic 85 « Les documents codés » (TVA-5). Story **née du découpage de 85-8a** (décision du coordinateur du
2026-12-17 : 85-8a → 85-8a1 + 85-8a2). Elle reprend la **partie C** de 85-8a (avertissement `VAT_PURCHASE_CODE_ON_REVENUE`
sur chaque chemin) et y ajoute le **correctif de l'avoir et du solde qui recopient un code d'achat** (« SANSIP hérité »,
relevé par la validation P1 de 85-8b, finding M1). **Priorité de l'epic** : défaut comptable, avant 85-8a2 (rappel et
règle de méthode, sans écran) et 85-8b (solde, qui ne garde que les tests de l'avoir et du solde). La dérogation à la
règle de splitting de 85-8a disparaît.*

## Story

En tant que **comptable qui tient les livres d'une société assujettie et dépose son décompte**,
je veux **être averti, à la saisie et au décompte, quand une vente est codée d'un code d'achat — elle ne serait pas
comptée au chiffre 200 —, et que ni un avoir ni un solde ne recopient jamais un code d'achat**,
afin que **le chiffre d'affaires déclaré ne perde pas une vente sans que je le sache, et qu'une diminution ne propage
pas l'erreur**.

## Contexte

Un point de départ vérifié au code (relevé de 85-8a, partie C, tête `669a40528`), et un défaut ajouté :

1. **« Un achat déclaré au chiffre d'une vente » n'est pas avéré.** Une ligne de base codée d'un code `purchase` (ou
   `correction`) n'a **aucune** contribution au formulaire (`SANS_CONTRIBUTION_ADMISE`,
   `crates/kesh-core/src/accounting/vat_form.rs:726-729` ; branche `VatCodeKind::Purchase | VatCodeKind::Correction`,
   `est_base` → `Vec::new()`, l. 1754-1757).
2. **Ce qui est avéré** : aucun des contrôles de fond (`controler_lignes`, rangs 1 à 10,
   `kesh-core/src/accounting/vat_lines.rs:375-420` et l. 600-648) ne regarde un code d'achat ou d'acquisition sur une
   ligne de **base d'un compte de produit** (le seul contrôle de genre par compte est le rang 8, code de **vente** au
   débit d'une **charge**, l. 646-648) ; une vente ainsi codée **sort du chiffre 200 sans aucun signal**. Chemins qui
   l'écrivent : l'écriture manuelle (`POST`/`PUT /journal-entries`), l'assistant (code saisi), le **recodage** de
   l'Epic 82 (code choisi par ligne, `routes/vat_recoding.rs:380`, `:412`, contrôlé par `controler_lignes`,
   `repositories/vat_recoding.rs:811`, `:1135`). La facture validée par Kesh ne peut pas porter un tel code
   (`VAT_SALE_CODE_EXPECTED`, 85-4a ; `code_de_vente_admis`, `kesh-core/src/accounting/vat_lines_documents.rs:114`),
   et le recodage ne touche que les lignes **sans** code (`vat_recoding.rs:765`) : une écriture de facture codée par
   Kesh n'y est pas exposée.
3. **Le défaut ajouté (SANSIP hérité)** : l'avoir et le solde d'une facture dont l'écriture de vente a été
   retouchée (recodage, écriture manuelle) d'un code d'achat **recopient** ce code : `controler_sans_ecrire`
   (`crates/kesh-db/src/repositories/diminutions_tva.rs:303-330`) ne connaît que les rangs de l'Epic 81, aucun rang
   n'écarte un code de genre `purchase` sur une ligne de base à crédit d'un produit, le code sans impôt préalable est
   valide pour toutes les méthodes (`vat_codes.rs:738-745`) : il rend `None` et `decider_codage_diminution`
   rend `Coder(lignes)` (l. 258-297). L'avoir et le solde propagent ainsi la ligne hors du chiffre 200. Constaté par la
   validation P1 de 85-8b (finding M1) ; décision du coordinateur du 2026-12-17 : **correctif en priorité, ici**,
   quelle que soit sa taille ; 85-8b ne garde que ses tests (T-2, T-3), qui doivent passer **verts sans `#[ignore]`**.

**Décision Q-8a-3 (coordinateur, 2026-12-17), reportée ici comme Q-8a1-1 : avertir, ne pas refuser** (principe 8 de
l'epic : signaler, ne bloquer que sur une certitude). Pour **suffire au chiffre 200**, l'avertissement doit : (a)
s'afficher **à la saisie, à l'écran**, être retenu à l'audit et repris dans la **liste des avertissements du décompte**
(AC-4, AC-5, AC-7) ; (b) **dire l'effet en clair** — « cette vente ne sera pas comptée au chiffre 200 » —, en quatre
locales (AC-8) ; (c) le **décompte** en signale la présence sur sa période, pour qu'on le voie avant de déposer
(AC-6). Chaque condition est un critère testable ci-dessous.

**Ce que la story ne fait pas** : aucune migration ; aucun refus (jamais un rang de plus : Q-8a1-1) ; la concordance
des bases (M-2) — renvoi seulement (AC-12) ; aucun changement de la règle de proposition (85-8a2) ; rien de ce que
porte 85-8b hors ses tests de l'avoir et du solde.

## Critères d'acceptation

### Partie 1 — l'avoir et le solde ne recopient jamais un code d'achat (priorité)

1. **AC-1 — Le repli de l'avoir et du solde.** La décision de codage d'une diminution (`decider_codage_diminution`,
   `repositories/diminutions_tva.rs`, point unique de l'avoir et du solde) **ne rend jamais `Coder`** pour une version
   codée dont une ligne porte un code de genre `purchase` ou `acquisition` (lu par le **genre**, jamais par un nom) :
   elle **replie** (écriture non codée, comme pour un code devenu inutilisable) avec un **avertissement signalé**
   (`ReplierSignale`, forme de `code_unusable` ou motif nommé par le développement, `details` stable). Le prédicat est
   **partagé** avec l'avertissement de l'AC-4 (une seule fonction pure dans `kesh-core`, `est_code_d_achat` ou
   équivalent : DRY), appliqué à la version codée avant `controler_sans_ecrire`, sans nouveau rang de refus
   (`refus_repliable` reste exhaustif ; si le développement ajoute une variante de `CodeRefusTva`, tous ses `match`
   exhaustifs sont relevés à l'étape 0 et listés au Change Log). Le correctif vaut pour l'**avoir** (miroir de la
   vente) et pour le **solde** (escompte, perte, `vatShares` de `write_off_vat` comprises) : aucune ligne d'écriture,
   de miroir, de ligne d'avoir ou de part ne porte un code d'achat. Une vente **non** retouchée (codes de vente)
   garde le comportement actuel, octet pour octet (empreintes de 85-5 inchangées).
2. **AC-2 — Les tests de l'avoir et du solde de 85-8b passent verts, sans `#[ignore]`.** Les tests T-2
   (`sansip_jamais_herite_par_un_avoir`) et T-3 (`sansip_jamais_herite_par_un_solde`) de 85-8b (`diminutions_codees_e2e.rs`,
   montage de 85-8b AC-1 b et c) sont **la preuve de bout en bout** ; 85-8a1 ne les duplique pas. Elle écrit les tests
   qui lui sont propres : (a) **purs** dans `kesh-core` (le prédicat partagé : table genre {`sale`, `outside`,
   `purchase`, `acquisition`, `correction`} × diminution ou non) ; (b) **du dépôt** (`diminutions_tva`, module `tests`
   ou fichier du dépôt relevé à l'étape 0) : `decider_codage_diminution` rend `ReplierSignale` pour une version codée
   d'un code d'achat, `Coder` pour une version codée d'un code de vente ; (c) **un test HTTP minimal** sur l'avoir
   (montage de la facture à deux codes de 85-8b, une ligne retouchée à un code d'achat) qui rend l'avoir créé sans
   code d'achat, **rouge sans le correctif** — si 85-8b est déjà fusionnée, il est inutile : le Change Log écrit alors
   la commande qui rejoue T-2 et T-3 et leur résultat. **Dès que le correctif est fusionné, 85-8b retire tout
   `#[ignore]` de ces deux tests** (écrit au Change Log ; l'epic ne passe pas `ready-for-release` autrement).
3. **AC-3 — Ce que la décision ne change pas.** Les autres replis (date non assujettie, année non servie, vente non
   codée), l'ordre des étapes, le jugement du gel (`juger_gel_version_codee`, appelé comme avant) et les audits de
   l'avoir et du solde sont inchangés ; la ligne d'audit porte le motif du repli comme `code_unusable` aujourd'hui.

### Partie 2 — l'avertissement d'un code d'achat sur un compte de produit (kesh-core, kesh-db, kesh-api, écran)

4. **AC-4 — Avertissement neuf, au seul contrôle commun** (C-8a1-2). `CodeAvertissementTva`
   (`kesh-core/src/accounting/vat_lines.rs:452-466`, liste fermée) reçoit une troisième valeur,
   `PurchaseCodeOnRevenue` → `"VAT_PURCHASE_CODE_ON_REVENUE"`, émise par **`controler_lignes`** (le contrôle de fond
   unique, que lisent l'écriture manuelle, l'assistant, le recodage, l'appariement, la validation des documents et
   les diminutions) pour toute ligne codée de rôle **non `tax`** (base ou base différée) passée sur un compte de type
   `Revenue`, dont le code est de genre `purchase` ou `acquisition` (prédicat de l'AC-1, lu par le genre, jamais par un
   nom), **au débit comme au crédit** ; forme JSON `{ code, line, group }` par `avertissement_json`
   (`repositories/vat_lines.rs:559`, même fonction). **Jamais un refus** : l'écriture se passe, la réponse le porte dans
   `warnings` et l'audit dans `vatWarnings`, comme `VAT_AMOUNT_DEVIATION`.
5. **AC-5 — À la saisie, à l'écran** (condition (a) de Q-8a1-1). L'avertissement est **visible sans quitter l'écran de
   saisie** : écriture manuelle (`JournalEntryForm`, liste `vat-entry-warnings.ts`), assistant TVA, recodage
   (`vat-recoding.ts`), et, pour les documents, `invoice-warnings.ts`. Les trois tables d'avertissements de l'écran qui
   nomment `VAT_AMOUNT_DEVIATION` (`frontend/src/lib/features/journal-entries/vat-entry-warnings.ts`,
   `vat-recoding/vat-recoding.ts`, `invoices/invoice-warnings.ts`) reçoivent la valeur neuve, avec **une clé par table**
   dans les quatre locales de `crates/kesh-i18n/locales/*/messages.ftl`. L'étape 0 relève **quand** l'écran de saisie
   affiche ses avertissements (à l'enregistrement, ou par un aperçu pendant la saisie — l'assistant appelle
   `controler_lignes`, `routes/journal_entries.rs:1626`) : si un aperçu existe, l'avertissement y figure ; sinon il
   s'affiche à l'enregistrement, dans la page même (jamais seulement à l'audit ou dans une liste lue ailleurs), et le
   Change Log l'écrit. Vitest des trois tables (libellé de la valeur neuve) ; E2E partiel (saisie d'une écriture dont
   une ligne de produit porte un code d'achat : l'avertissement paraît) ; captures (AC-10).
6. **AC-6 — Le décompte en signale la présence sur sa période** (condition (c) de Q-8a1-1). La liste des
   avertissements du formulaire (`warnings` de `VatForm`, `kesh-core/src/accounting/vat_form.rs:826`, construite l.
   966-1131 par `AvertissementFormulaire::de_ligne`, codes de `CodeAvertissementFormulaire`, l. 557-585 ; miroirs
   `vat-form-labels.ts`, garde G33 de `textes_coherents.rs`, `docs/api-external.md`) reçoit
   `CodeAvertissementFormulaire::PurchaseCodeOnRevenue` → `"VAT_FORM_PURCHASE_CODE_ON_REVENUE"` : une **ligne de base**
   de la période, d'un code de genre `purchase` ou `acquisition` (prédicat de l'AC-1) sur un compte de type `Revenue`,
   en porte un, **par ligne** (`de_ligne`), non bloquant. L'étape 0 relève si la lecture des lignes du formulaire
   (`LigneLue`, repository du décompte) porte déjà le **type du compte** : sinon, elle le lit (une jointure sur
   `accounts`, sans autre lecture). Tests : **pur** (`vat_form_tests.rs` : la ligne signalée, la même ligne sur un compte
   de charge non signalée, un code de vente non signalé), **HTTP** (le formulaire d'une période portant une telle ligne
   la signale ; sa liste d'avertissements est celle qu'affichent l'écran, l'export et le dépôt — tous les consommateurs
   de `CodeAvertissementFormulaire` listés à l'étape 0, dont le PDF et le XML s'il en font un `match`), **Vitest**
   (`vat-form-labels.test.ts`, `VatFormWarnings.test.ts`). Le décompte **n'est pas bloqué** (`blocking` faux) ; la ligne
   ne compte toujours à aucun chiffre (`SANS_CONTRIBUTION_ADMISE`, inchangé).
7. **AC-7 — Un test par chemin** (rouge sans le correctif ; codes retrouvés par genre ; compte de produit de type
   `Revenue`) :
   - (a) **écriture manuelle** `POST /journal-entries` : vente au crédit d'un produit, ligne de base codée d'un code
     d'impôt préalable → `201`, `warnings` porte `VAT_PURCHASE_CODE_ON_REVENUE` avec `line` ; même écriture codée d'un
     code de vente → aucun avertissement ; `PUT` idem (une ligne) ; **l'audit** de l'écriture porte `vatWarnings`
     (`journal_entries_vat_e2e.rs`) ;
   - (b) **assistant** `POST /journal-entries/vat-assistant` avec `vatCodeId` d'achat sur un compte de produit :
     `warnings` le porte (`journal_entries_vat_assistant_e2e.rs`) ;
   - (c) **recodage** (application d'un code d'achat choisi sur une ligne de produit sans code) : l'avertissement est
     rendu par la vérification à blanc et par l'application, et retenu à l'audit (`vat_recoding_e2e.rs`, à côté du test
     du rang 8, l. 1263 / 1436) ;
   - (d) **avoir et solde** : **aucun** avertissement n'est hérité, aucun code d'achat n'est recopié — la preuve est
     celle de l'AC-1 et de 85-8b (T-2, T-3) ; le repli est signalé dans la réponse et à l'audit ;
   - (e) **pur** (`vat_lines_tests.rs`) : table genre {`sale`, `outside`, `purchase`, `acquisition`, `correction`} ×
     type de compte {`Revenue`, `Expense`, `Asset`} × côté {débit, crédit} × rôle {base, tax} : l'avertissement
     seulement pour (`purchase` | `acquisition`, `Revenue`, base, les deux côtés) ; `correction` exclu (C-8a1-4).
8. **AC-8 — Le texte dit l'effet, en clair** (condition (b) de Q-8a1-1). Texte (fr) de la ligne d'écran : « Ligne
   { $line } : un code d'achat sur un compte de produit — cette vente ne sera pas comptée au chiffre 200 du décompte.
   Vérifiez le code. » ; texte du décompte (fr) : « Une ligne de produit porte un code d'achat : cette vente n'est pas
   comptée au chiffre 200. Vérifiez le code avant de déposer. » ; équivalents en de-CH, it-CH, en-CH (quatre clés
   par locale : trois tables d'écran et le formulaire). « 200 » est le chiffre d'affaires total du formulaire : si une
   garde interdit un chiffre en dur dans un texte (LOW de l'intégration 85-5), suivre la convention relevée à l'étape 0
   (paramètre `{ $box }` posé depuis la constante du formulaire) ; `sitesTotal` recompté par la garde ; parité des
   quatre catalogues contrôlée.
9. **AC-9 — Les chemins d'écriture : inventaire des sites non résolus** (classe « une ligne de base d'un compte de
   produit codée d'un code d'achat, sans signal »). Le seul point de passage est `controler_lignes` : au développement,
   `grep -rn "controler_lignes(" crates --include=*.rs` (hors tests) est **recompté**, chaque appelant listé au Change
   Log avec ce qu'il fait des avertissements (rendus, audités, jetés). Relevé à la rédaction (tête `669a40528`) : cœur
   `core_vat_lines::controler_lignes` appelé par `kesh-db/src/repositories/vat_lines.rs:213` (lui-même appelé par
   `journal_entries.rs:938` et `:2952` — création et modification d'écriture, donc tout document passant par
   `create_in_tx` — et par `diminutions_tva.rs:321`), `vat_recoding.rs:811` et `:1135` (recodage, appariement),
   `kesh-api/src/routes/journal_entries.rs:1626` (assistant). `journal_entry_fx::controler_lignes`
   (`journal_entries.rs:910`, `:2877`) est un homonyme des écritures en devise, hors TVA : à confirmer à l'étape 0.
   Comme la ligne de type `LigneACoder` porte déjà `account_type` (`vat_concordance.rs:582-589` le pose), aucun
   appelant n'a de lecture neuve à faire. Un appelant qui **jette** les avertissements est un site non résolu, sauf
   motif écrit : `controler_sans_ecrire` (diminutions) jette ceux de base × taux (C-5-8) **et** ce nouvel avertissement,
   **parce que** la version codée d'une diminution n'est jamais codée d'achat (AC-1) — motif écrit, test (AC-2 b).

### Documentation, contrat

10. **AC-10 — Captures d'écran** (thème clair, base de démonstration) : l'avertissement sur l'écriture manuelle, sur le
    recodage, et l'avertissement du décompte ; images sous `kesh-gate-logs/epic-tva/epic-85/e858a1/captures/`, jointes
    au Change Log et au prompt de revue.
11. **AC-11 — Documentation.** `docs/api-external.md` : la liste des avertissements des écritures (près de la table
    des rangs, l. 540), celle des avertissements du formulaire, et la section des changements de l'Epic 85
    (« ⚠️ avertissement neuf ») ; manuel FR : `rapports-comptables.tex` (chapitre de la saisie codée, à côté de la
    règle du rang 8) une phrase sur l'avertissement et son effet au chiffre 200, et la phrase du **décompte** (chapitre
    du formulaire) ; **l'avoir et le solde** : une phrase (« Kesh ne recopie jamais un code d'achat sur une
    diminution : le repli est signalé »). Pas de PDF.
12. **AC-12 — M-2 : renvoi seulement** (décision du coordinateur du 2026-12-17 ; C-8a1-1). La concordance des bases
    (`kesh-core/src/accounting/vat_concordance.rs:607`, `concorder`) ne relève pas une ligne de base codée manquante :
    elle ne tient pas dans cette story. **Issue P2 `bug` avec la liste des cas légitimes** (texte de
    `issues-a-ouvrir.md` l. 85, avec l'exemple de l'exportation 1000.00 / escompte 20.00 et la liste des mouvements non
    codés légitimes d'un compte de produit : reclassement entre comptes de produit, ligne en devise jamais codée
    (C-82-5-9), écriture d'une année non servie (C-0-4), écriture de clôture, mode reçu), déjà au registre des issues,
    ouverte **par l'orchestrateur** à la PR de l'epic. **Rien d'autre dans la fiche** : la story n'ouvre rien, ses
    commits ne portent aucun `refs`.
13. **AC-13 — Ni audit neuf, ni RBAC, ni multi-société neufs.** Aucune route ni action d'audit ajoutée ; l'avertissement
    neuf entre dans `vatWarnings` des entrées d'audit existantes (écriture, recodage), testé sur une au moins ; les
    routes touchées gardent leur RBAC et leur filtre de société (aucune lecture neuve hors du type de compte du
    décompte, AC-6, lu avec le filtre de société de la lecture existante).

## Tâches

- [ ] **T0 — Étape 0** : relire au code chaque ligne citée (`vat_lines.rs` l. 375-420, 452-466, 600-648 ;
  `diminutions_tva.rs` l. 87, 197-210, 258-330 ; `vat_form.rs` l. 557-585, 726-729, 826, 966-1131, 1745-1760 ;
  `vat_lines_documents.rs` l. 114 ; `vat-entry-warnings.ts`, `vat-recoding.ts`, `invoice-warnings.ts`,
  `vat-form-labels.ts`) ; recompter l'AC-9 ; relever le **moment** où l'écran de saisie affiche ses avertissements
  (AC-5) ; relever si `LigneLue` du formulaire porte le type de compte (AC-6) et **tous** les consommateurs de
  `CodeAvertissementFormulaire` ; relever la convention de la garde sur un chiffre en dur (AC-8) ; relever où vit le
  test du recodage ; relever si 85-8b est fusionnée (AC-2 c) ; relever la liste des `match` exhaustifs sur
  `CodeAvertissementTva`, `CodeAvertissementFormulaire` (et `CodeRefusTva` si une variante s'ajoute).
- [ ] **T1 — Tests d'abord, partie 1** (AC-1, AC-2) : tests purs, du dépôt et HTTP minimal, rouges sur la tête.
- [ ] **T2 — Le prédicat partagé et le repli** (AC-1, AC-3) : `kesh-core` (prédicat), `diminutions_tva.rs`
  (repli signalé), audit.
- [ ] **T3 — Tests d'abord, partie 2** (AC-4, AC-6, AC-7) : (a) à (e), tests du décompte, rouges.
- [ ] **T4 — L'avertissement** : valeur neuve de `CodeAvertissementTva` et émission dans `controler_lignes` ;
  `CodeAvertissementFormulaire` et sa lecture au décompte ; trois tables d'écran, formulaire, clés quatre locales,
  Vitest ; inventaire de l'AC-9 au Change Log.
- [ ] **T5 — Mutations** (section *Mutations*), journal sous `e858a1/`.
- [ ] **T6 — Documentation** : `docs/api-external.md`, manuel (AC-11) ; M-2 renvoyé (AC-12, rien d'autre).
- [ ] **T7 — Captures** (AC-10).
- [ ] **T8 — Gates** (consignes communes) : `cargo fmt --check` ; clippy par `lourd.sh` ; nextest complète par
  `place.sh` + `nextest.sh 8a1 …` ; `front.sh 8a1 …` ; E2E partiel (`e2e.sh`, specs de la saisie codée, du recodage et
  du décompte : `journal-entry-vat*`, `vat-recoding*`, `vat-form*` — noms relevés à l'étape 0) au dernier commit de
  code.
- [ ] **T9 — Notes de version** (section ci-dessous) et Change Log.

## Tests prescrits (écrits avant le code ; chacun rouge sans lui)

- **kesh-core** (`vat_lines_tests.rs`, `vat_lines_documents_tests.rs`, `vat_form_tests.rs`) : AC-7 (e), le prédicat
  partagé (AC-2 a), la ligne du décompte (AC-6) ; fixtures fictives (`CodeLu` construits par attributs), aucun nom du
  jeu suisse.
- **kesh-db** : AC-2 (b), `decider_codage_diminution` (repli pour un code d'achat, `Coder` pour un code de vente).
- **kesh-api** (par HTTP, montage `common::tva_contrepartie` ou celui des fichiers cités) : AC-7 (a), (b), (c), AC-2
  (c), le formulaire (AC-6) ; les tests de 85-8b T-2 et T-3 sont **rejoués** après le correctif (AC-2).
- **frontend** (Vitest) : les trois tables d'avertissements, `vat-form-labels` ; E2E partiel d'une saisie (AC-5).

## Mutations (jouées au développement, rouges puis rétablies, journal `e858a1/mut-*.log`)

- **M-S1** (= M3 de 85-8b) : `decider_codage_diminution` rend de nouveau `Coder` pour une version codée d'un code
  d'achat (le repli de l'AC-1 retiré) → les tests de dépôt (AC-2 b), le test HTTP minimal (AC-2 c) et T-2, T-3 de 85-8b
  rouges.
- **M-C1** : l'avertissement restreint au crédit → la ligne « débit » de AC-7 (e) rouge.
- **M-C2** : l'avertissement étendu au genre `correction` → la ligne `correction` de AC-7 (e) rouge.
- **M-C3** : le prédicat partagé rendu faux pour `acquisition` → AC-7 (e) et le test pur du prédicat rouges.
- **M-C4** : l'avertissement du décompte retiré (la ligne signalée n'entre plus dans `warnings`) → AC-6 (pur et HTTP)
  rouge.
- **M-C5** : la clé d'écran d'une table retirée → le Vitest de cette table rouge (parité des catalogues rouge).

## Dev Notes

- **Un seul prédicat** (`est_code_d_achat`, nom au choix) dans `kesh-core`, lu par `controler_lignes` (avertissement),
  le décompte (avertissement du formulaire) et `decider_codage_diminution` (repli) : trois sites, une définition,
  aucun nom de code (genre `purchase` ou `acquisition`). `correction` exclu (C-8a1-4).
- **Pourquoi replier plutôt qu'hériter, pour l'avoir et le solde** (C-8a1-3, qui remplace le choix de 85-8a « l'avoir
  hérite et transmet l'avertissement ») : la règle « une diminution hérite du code de la ligne diminuée » vaut pour un
  code de vente ; recopier un code d'achat reproduirait la vente hors du chiffre 200 dans l'avoir, à un moment où
  l'utilisateur n'a rien saisi du code. Le repli (écriture non codée, signalée) est le geste déjà employé pour un code
  devenu inutilisable ; il est réversible (une ligne : le prédicat de l'étape 4).
- **Ordre dans `decider_codage_diminution`** : le prédicat se lit sur la version codée, **avant**
  `controler_sans_ecrire` (qui ne voit que des rangs) et le gel est jugé comme aujourd'hui sur la version codée
  d'abord construite ; relever à l'étape 0 si le gel doit être jugé sur la version **repliée** (écriture actuelle) :
  c'est ce que fait déjà l'issue `Replier { juger_le_gel }`.
- **Où se lit le type de compte** : `LigneACoder` le porte déjà (`vat_concordance.rs:582-589`) ; le décompte lit les
  lignes par `LigneLue`.
- **Le texte du décompte** est celui d'un avertissement non bloquant : il ne change aucun chiffre.

### Fichiers touchés (prévision)

| Fichier | Nature |
|---|---|
| `crates/kesh-core/src/accounting/vat_lines.rs` (`CodeAvertissementTva`, `controler_lignes`, prédicat) + tests | code + tests |
| `crates/kesh-core/src/accounting/vat_form.rs` (`CodeAvertissementFormulaire`, construction des avertissements) + `vat_form_tests.rs` | code + tests |
| `crates/kesh-db/src/repositories/diminutions_tva.rs` (repli) ; lecture des lignes du décompte (type de compte) | code |
| `crates/kesh-db/src/repositories/vat_lines.rs` (`avertissement_json`) | code |
| `crates/kesh-api/tests/journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `vat_recoding_e2e.rs`, `diminutions_codees_e2e.rs` (rejeu), tests du formulaire | tests |
| `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` | textes |
| `frontend/src/lib/features/{journal-entries/vat-entry-warnings.ts,vat-recoding/vat-recoding.ts,invoices/invoice-warnings.ts,vat-form/vat-form-labels.ts}` + tests, `i18n-keys.test.ts` (`sitesTotal`) | écran |
| `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` | contrat, manuel |

**Modules** (règle des cinq au plus) : `kesh-core`, `kesh-db`, `kesh-api` (tests), `kesh-i18n`, `frontend` — **cinq**.
⚠️ **Un sixième se pourrait** : si un consommateur de `CodeAvertissementFormulaire` hors de ces cinq (`kesh-report`,
PDF et XML du décompte, `crates/kesh-report/src/pdf/vat_form/tests.rs`, `crates/kesh-api/src/services/vat_xml_tests.rs`)
fait un `match` exhaustif ou une table à compléter, **l'étape 0 le dit et le Change Log l'écrit** ; la fiche ne se
redécoupe pas (décision du coordinateur : le dire au rapport).

### Recoupements

- **85-8a2** (sœur, passe après) : touche `proposer_code` dans le même `kesh-core/src/accounting/vat_lines.rs` (fonction
  distincte), `docs/api-external.md` et `rapports-comptables.tex` (passages distincts) ; le second arrivé garde les
  deux intentions.
- **85-8b** : ses tests T-2 et T-3 (AC-2) ; ses notes de version reprennent celles de cette fiche.
- **Epic 88 (gels)** : le gel est jugé comme avant (AC-3) ; aucun chemin d'écriture contourné.

### Références

- `REPRISE.md` (§ « Découpage de 85-8 ») ; `issues-a-ouvrir.md` l. 85 (M-2) ; fiche mère `85-8a-correctifs-code.md`
  (statut `split`, partie C, C-8a-6 à C-8a-9, Q-8a-2, Q-8a-3) ; rapport de validation P1 de 85-8b (M1) ; fiche
  `85-8b-solde.md` (AC-1, T-2, T-3, M3).
- Fiche 85-5 : C-5-8 (avertissements base × taux jetés), C-5-21 ; fiche 85-4a : `code_de_vente_admis`, `VAT_SALE_CODE_EXPECTED`.
- Conception : principe 3 (une diminution hérite du code d'un code de vente), principe 8 (signaler ce dont on est sûr).

## Dépendances (à recontrôler par la validation)

- **85-4a, 85-5** (fusionnées) : `code_de_vente_admis`, `decider_codage_diminution`, `controler_sans_ecrire`, forme des
  avertissements de l'avoir et du solde ; **85-7a** : `est_sans_impot_prealable` (le code qui motive le défaut).
- **Epic 82** (recodage, assistant), **Epic 83** (formulaire `vat_form.rs`, miroirs de l'écran) : fusionnés.
- **85-8b** : ses tests T-2, T-3 (AC-2) ; elle n'écrit rien de ce qui est à cette fiche.
- **85-8a2** : aucune attente.

## i18n, audit, RBAC, multi-société, écran

- **i18n** : quatre clés par locale (trois tables d'écran, le formulaire), `sitesTotal` recompté par la garde (AC-8).
- **Audit** : aucune action neuve ; l'avertissement neuf entre dans `vatWarnings` des entrées d'audit existantes ; le
  repli de l'avoir et du solde porte son motif à l'audit comme `code_unusable` (AC-3).
- **RBAC, multi-société** : aucune route neuve ; voir AC-13.
- **Écran** : les trois tables d'avertissements et le formulaire ; charte d'interface : aucun composant neuf
  (avertissements déjà rendus par leurs composants) ; captures (AC-10).

## Notes de version (à assembler par 85-8b)

- **TVA, avoir et solde** : un avoir ou un solde ne recopie plus un code d'achat ou d'acquisition porté par la vente :
  l'écriture est alors non codée, et le repli est signalé (il s'agissait d'une vente retouchée d'un tel code).
- **TVA, code d'achat sur un compte de produit** : une écriture (saisie, assistant, recodage) dont une ligne de produit
  porte un code d'achat ou d'acquisition est désormais **signalée** à la saisie, à l'audit et au décompte : cette vente
  n'est pas comptée au chiffre 200. Jamais refusée. ⚠️ API : avertissement neuf `VAT_PURCHASE_CODE_ON_REVENUE` dans
  `warnings` (et `vatWarnings` à l'audit) ; avertissement neuf `VAT_FORM_PURCHASE_CODE_ON_REVENUE` dans la liste des
  avertissements du formulaire.

## Choix autonomes et questions produit

- **C-8a1-1** — *M-2 (la concordance des bases) ne tient pas dans la story.* Décision du coordinateur du 2026-12-17 :
  issue P2 avec la liste des cas légitimes (déjà au registre des issues), ouverte par l'orchestrateur ; rien dans les
  fiches au-delà du renvoi (AC-12). (Ex-C-8a-6.)
- **C-8a1-2** — *Code d'achat sur un compte de produit : avertir, non refuser.* Contexte : vérification demandée par
  le coordinateur ; « achat au chiffre d'une vente » non avéré (aucune contribution d'une base d'achat), « vente
  absente du chiffre 200 sans signal » avéré. Retenu : avertissement émis par le contrôle commun, sur tous les chemins.
  Alternative écartée : un rang de refus symétrique du rang 8 — il bloquerait des écritures légitimes dont Kesh n'est
  pas sûr qu'elles soient fautives (une diminution d'achat — escompte ou rabais obtenu — que le plan comptable d'une
  société range dans un compte de type produit) ; principe 8. Réversible : passer de l'avertissement au refus est un
  rang de plus (Q-8a1-1). (Ex-C-8a-7.)
- **C-8a1-3** — *L'avoir et le solde ne recopient pas un code d'achat : repli signalé* (décision du coordinateur du
  2026-12-17 ; correctif SANSIP, priorité). **Remplace** C-8a-8 de 85-8a (« l'avoir et le solde héritent du code et
  transmettent l'avertissement »), jamais livré : la propagation d'un code d'achat dans une diminution reproduisait le
  défaut. Alternatives écartées : héritage avec avertissement (C-8a-8 : le défaut comptable demeurait) ; refus de
  l'avoir (bloquerait une opération légitime sur une vente déjà passée). Réversible : une ligne (le prédicat de
  l'étape 4).
- **C-8a1-4** — *Genre `correction` exclu de l'avertissement et du repli* : un code de correction de l'impôt préalable
  (chiffres 410, 415, 420, `vat_codes.rs:89`) peut légitimement s'appuyer sur un produit (réduction de la déduction
  liée à des fonds reçus et comptabilisés en produit) ; sa ligne de base n'a, comme celle d'un achat, aucune
  contribution (`SANS_CONTRIBUTION_ADMISE`). Seuls `purchase` et `acquisition`. À revoir avec Q-8a1-1. (Ex-C-8a-9.)
- **C-8a1-5** — *Découpage de 85-8a* (décision du coordinateur, 2026-12-17) : cette fiche (C et SANSIP, priorité),
  85-8a2 (rappel et règle de méthode, sans écran), puis 85-8b ; la dérogation à la règle de splitting disparaît ; si le
  correctif ou la partie C pousse la fiche au-delà de cinq modules, on le dit au rapport sans redécouper.
- **C-8a1-6** — *Le décompte signale, par ligne, sans bloquer* : même niveau que les avertissements existants du
  formulaire (`blocking` faux) ; la ligne ne compte toujours à aucun chiffre. Alternative écartée : un total d'écart
  (il supposerait la règle de concordance, M-2). Réversible.
- **Q-8a1-1** (ex-Q-8a-3) — *Refuser plutôt qu'avertir un code d'achat sur une ligne de base d'un compte de produit ?*
  **Tranchée par le coordinateur (2026-12-17) : avertir, ne pas refuser** (principe 8 : signaler, ne bloquer que sur
  une certitude), à trois conditions, chacune un critère de cette fiche : (a) affichage à la saisie à l'écran, retenue à
  l'audit, reprise dans la liste des avertissements du décompte (AC-4, AC-5, AC-6, AC-7) ; (b) effet dit en clair
  « cette vente ne sera pas comptée au chiffre 200 », quatre locales (AC-8) ; (c) le décompte en signale la présence
  sur sa période (AC-6). Si un refus était un jour voulu : rang 8 bis `VAT_PURCHASE_CODE_ON_REVENUE` repliable par les
  diminutions, sans changer les tests de chemin.
- **Q-8a1-2** (ex-Q-8a-2) — *Faut-il, dans l'issue M-2, trancher la liste des mouvements légitimes d'un compte de
  produit codé ?* **Tranchée** : non dans cette story — la liste est jointe à l'issue comme question au décideur TVA
  (AC-12).

*Questions restantes : aucune.* (Q-8a-1, le rappel, est dans 85-8a2.)

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-17 — Création par découpage de 85-8a (partie C et correctif SANSIP de l'avoir et du solde ; décisions du
  coordinateur : Q-8a-3 tranchée « avertir » avec trois conditions, SANSIP en priorité, M-2 renvoyé à l'issue).
  Concordance avec la fiche mère : AC-13 → AC-4, AC-14 → AC-7, AC-15 → remplacé par AC-1 et AC-3 (l'avoir et le solde
  ne transmettent plus, ils replient), AC-16 → AC-5 et AC-8, AC-17 → AC-11, AC-18 → AC-9, AC-9 → AC-12 ; neufs : AC-1 à
  AC-3, AC-6, AC-10, AC-13. Statut `drafted`.
