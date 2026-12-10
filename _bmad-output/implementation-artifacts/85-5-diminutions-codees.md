# Story 85-5 : Diminutions codées — avoirs et soldes

Status: drafted

Epic 85 « Les documents codés » (TVA-5, stories 5.3 et 5.4 de la conception, réunies : registre C-0-3). **refs #391**
(fermée par l'Epic 83, registre C-0-10). Aucune migration (colonnes de 85-2).

## Story

En tant que **comptable d'une société assujettie**,
je veux **que l'avoir et le solde d'une facture (escompte, perte sur débiteur) écrivent des lignes codées qui héritent
du code et du taux de la vente**,
afin que **la diminution de contre-prestation entre dans le décompte de sa propre période, au bon chiffre (235 pour
une vente imposable, le chiffre de la vente pour une exportation), sans recodage**.

## Contexte

- Conception § 1.6 (« les diminutions de contre-prestation sont codées avec le code de la vente, au débit ; elles
  comptent au chiffre 235 et réduisent le 3xx de leur taux » ; « la ventilation figée des soldes passe d'une
  ventilation par taux à une ventilation par code »), § 4 (ajustement daté de la période où il est comptabilisé,
  art. 41 LTVA).
- Décisions : **une diminution hérite du code de la ligne diminuée** (une exportation diminuée réduit 200 et 220,
  jamais 235 ; le code de diminution est réservé aux ventes imposables — `codes-tva-final.md`, C-1a-15 de l'Epic 83) ;
  **une contre-passation reprend le taux et le code de l'écriture qu'elle annule** ; l'ancien chiffre du formulaire
  reste en usage tant qu'il existe (une diminution d'une vente d'une période ancienne va au chiffre et au taux anciens :
  le formulaire le tient, C-1a-14, Q-1-8 de l'Epic 83, `ventes_anciennes_des_groupes`, `kesh-core/…/vat_form.rs:1519`).
- Formulaire (Epic 83, `kesh-core/src/accounting/vat_form.rs:1453` `contributions_de_vente`) : base d'un code de vente
  au **débit** → 235 et réduction du 3xx ; base déclarée (`vat_base_amount`) d'une ligne `tax` signée par son côté
  (C-1-6, C-1-20 : seulement sans ligne de base dans le groupe ; lu à `vat_form.rs:1685` et `:1707-1721`).
- Avoir : `credit_notes::create_credit_note` (`credit_notes.rs:396`) contre-passe la facture **entière** ; reprend les
  taux des lignes, jugés à la date de la facture (`ensure_rates_valid`, `VatRateBasis::InvoiceDate`, `:499-504` ; choix
  C-2-2 de tva1-2a) ; générateur **`generate_credit_note_journal_lines`** (`:274`), `credit_note_vat_by_rate` (`:198`,
  TVA recalculée **par ligne**). L'écriture de l'avoir est créée par `journal_entries::create_in_tx(…, false)` **sans
  `reverses_entry_id`** : ce n'est pas une « contre-passation » au sens du journal, donc `controle_tva_requis(…,
  contre_passation = false)` (`kesh-core vat_lines.rs:438`, appel `journal_entries.rs:934-947`) lui **applique les
  contrôles de fond de l'Epic 81** dès qu'une ligne est codée (réglage TVA de la date, code actif, valide pour la
  méthode…), avec `codes_avant` vide. 85-1 y lit déjà la TVA sur l'écriture de vente (`sale_vat_lines`).
- Solde : `write_off_invoice` (`invoice_settlements_write.rs:618`), parts `write_off_vat_shares` (`vat.rs:227`, par
  taux, **seul appelant** de production : `invoice_settlements_write.rs:736`), lignes `write_off_journal_lines`
  (`invoice_settlements.rs:396` : débit nature = montant − TVA, fraction de centime au compte d'arrondi, débit TVA par
  part, crédit créance), JSON figé `write_off_vat_json` / `parse_write_off_vat` (`invoice_settlements.rs:489`, `:512`,
  clés `ratePercent`, `baseHt`, `vatAmount`). 85-1 y lit la TVA sur l'écriture de vente.
- **Où `write_off_vat` est lu** (inventaire à la source) : le rapport TVA historique (`kesh-report/src/vat_report.rs:317`,
  agrège par taux), l'export CSV `invoice_settlements` (`kesh-api/src/exports/csv_tables.rs:1975`, la colonne en JSON
  brut), la piste d'audit du solde (`invoice_settlements_write.rs:899`). **Aucune route ne l'expose** :
  `InvoiceSettlementResponse` (`kesh-api/src/routes/invoices.rs:1564`) ne porte ni la ventilation ni son champ, et
  `docs/api-external.md` n'en parle pas. L'annulation d'un solde ne le lit pas (elle contre-passe les lignes de
  l'écriture, `reverse_in_tx`, qui recopie code, rôle, groupe et base déclarée : `journal_entries.rs:4752-4820`).
- Contrôle de l'Epic 81 (`kesh-core vat_lines.rs:595`) : **un code de vente au débit d'une charge est refusé**
  (`VAT_SALE_CODE_ON_EXPENSE_DEBIT`). Le compte de la nature d'un solde (escompte, perte) peut être une charge.
  Rang 10 (`:822-840`) : une ligne de TVA sans base dans un groupe sans ligne de base est refusée **sauf** si elle porte
  une base déclarée.
- Écran existant : le dialogue de l'avoir est une simple confirmation sans lignes
  (`routes/(app)/invoices/[id]/+page.svelte:2281-2310`) ; les lignes d'un avoir se lisent à
  `routes/(app)/credit-notes/[id]/+page.svelte:183-200` ; `WriteOffDialog.svelte` et `InvoiceSettlements.svelte` ne
  montrent **aucune TVA** aujourd'hui (ni par taux ni par code).

## Définitions de la story

- **Écriture de vente codée** : au moins une ligne de l'écriture de la facture porte un attribut `vat` (base **ou**
  TVA). Ce n'est ni « validée après 85-4a » (une facture validée dans une année non servie est non codée, C-0-4), ni
  « porte une ligne de TVA » (une facture entièrement à 0 %, exportations seules, n'a aucune ligne de TVA mais des bases
  codées). Prédicat unique `ecriture_de_vente_codee(…)`, lu sur l'écriture, partagé par l'avoir et le solde ; 85-1 garde
  son propre critère pour ne lire que la TVA.
- **Repli sans code** : l'avoir ou le solde s'écrit comme aujourd'hui (lignes sans attribut `vat`).

## Acceptance Criteria

### Règle commune : coder ou replier, jamais refuser (avoir et solde)

1. **AC-1** — Fonction unique (nom au développement ; `kesh-db`, à côté de `vat_lines::controler_tva_in_tx`) qui décide
   du codage d'une diminution, **dans l'ordre**, à la **date de la diminution** (celle de l'avoir ou du solde) :
   1. écriture de vente non codée → repli ; si la société est assujettie en méthode effective à la date : avertissement
      `VAT_DOCUMENT_NOT_CODED`, `details.reason = "origin_not_coded"` (la diminution d'une vente non codée ne se compte
      pas au 235 : le recodage de l'Epic 82 traite l'origine et la diminution ensemble — C-5-2) ; sinon aucun
      avertissement ;
   2. date non assujettie → repli, **sans** avertissement (C-0-4) ;
   3. année en TDFN, taux forfaitaire ou contre-prestations reçues → repli + `VAT_DOCUMENT_NOT_CODED`, `reason`
      `net_tax_rate` \| `flat_rate` \| `received` (mêmes valeurs que 85-4a AC-8) ;
   4. sinon, les lignes codées sont construites et **jugées par les contrôles de l'Epic 81** (`controler_tva_in_tx`,
      sans écrire) : un refus de rang 2 à 8 (code désactivé depuis la vente, code non valide pour la méthode, compte
      de produit retypé en charge depuis…) → repli + `VAT_DOCUMENT_NOT_CODED`, `reason = "code_unusable"`,
      `details.refusal` = le code stable du refus ; un refus de rang 9 ou 10 est un défaut de construction →
      `DbError::Invariant` (500), jamais un repli.
   **Le gel n'est jamais contourné par le repli** : avant tout repli de l'étape 4, le gel de l'Epic 84
   (`vat_gel_facts` / la garde de `create_in_tx`) juge la version **codée** ; une période déposée → `409
   VAT_PERIOD_FILED`, la diminution n'est pas écrite sans code. Les étapes 1 à 3 sont décidées sur le statut de la date
   (aucune ligne codée n'est jugée, aucune TVA n'est déclarée).
   Les réponses de `POST /api/v1/credit-notes` et de `POST /api/v1/invoices/{id}/write-off` portent les avertissements
   (champ additif `vatWarnings: [{code, details}]`, même nom et même forme que les écritures : lire
   `routes/journal_entries.rs:541`) ; l'écran les montre après l'émission (AC-11).

### L'avoir

2. **AC-2** — Chaque ligne d'avoir (`credit_note_lines`) porte `vat_code_id`, `vat_rate`, `price_type` et le compte de
   produit de sa ligne de facture ; `credit_notes.vat_rounding` celle de la facture. **Ces recopies sont écrites par
   85-2** (AC-9, « copies d'identité », `create_credit_note`) : 85-5 n'y touche pas et bâtit **la règle et ses
   tests** (le taux reste jugé à la **date de la facture**, règle existante conforme à la décision : un avoir daté après
   un changement de taux garde le taux de la facture). Type de prix : seul `net` existe tant que la story 8.3 de
   l'Epic 88 n'est pas livrée (C-0-7) ; l'avoir **lit l'écriture de vente** (AC-3) et ne recalcule rien depuis le prix,
   si bien que l'avoir d'une ligne TTC n'exige **aucun** calcul de 8.3 (interface du fichier d'epic : « reprise du type
   par la diminution, déjà portée par 85-5 » — portée ici par la copie du type et par la lecture de l'écriture).
3. **AC-3** — **Écriture de vente codée, repli non décidé** : l'écriture de l'avoir, **datée de l'avoir**, est le
   **miroir ligne par ligne de l'écriture de vente** — lue sur l'écriture (gelée, comme la créance et l'arrondi,
   `sale_receivable_account`, `sale_rounding_account`), non recalculée depuis les lignes de la facture : chaque ligne de
   base au débit avec son compte, son code, son rôle et son groupe ; chaque ligne de TVA au débit sur son compte
   (`sale_vat_lines`, 85-1), son code, son groupe et sa base déclarée éventuelle ; créance au crédit (créance + arrondi
   recopié, comme aujourd'hui) ; arrondi inversé. Raison de la lecture : une facture `per_rate` (85-3) a une TVA qui
   n'est pas la somme des TVA par ligne que recalcule `credit_note_vat_by_rate` ; seul le miroir annule exactement.
   **Recoupement** : le total des bases au débit par compte égale le total des lignes de la facture par compte
   (D5 de la Story 16-1a) et le total au débit égale le total au crédit ; sinon `409 SALE_VAT_NOT_FOUND` (code de 85-1,
   son message vaut pour « la TVA ou les bases de la vente ») et rien n'est écrit. L'ensemble des comptes verrouillés
   en (3 ter) est celui des lignes lues (comptes de produit, de TVA, créance, arrondi) : `credit_note_emits_vat` ne sert
   plus à le décider pour une écriture codée.
   Le formulaire compte l'avoir dans la période de l'avoir : 235 et 3xx réduit pour une vente imposable, 200 et 220
   réduits pour une exportation (test d'intégration avec `calculer_formulaire`, deux cas). Test « s'annulent compte par
   compte **et code par code** » (étend le test existant de la Story 16-1a, D5). L'écriture n'est **pas** liée à
   l'écriture de vente par `reverses_entry_id` (comportement actuel, C-5-6) : le formulaire la lit comme une
   diminution ordinaire, ce que `ventes_anciennes_des_groupes` sait faire sans le drapeau.
4. **AC-4** — **Repli de l'avoir** (AC-1 : écriture de vente non codée — toutes les factures d'avant l'epic et celles
   des années non servies —, date non assujettie, année non servie à la date de l'avoir, code inutilisable) : l'avoir
   garde l'écriture actuelle (lignes sans code ; TVA sur le compte de la vente, 85-1 ; TVA recalculée par la règle
   existante), et porte, selon le cas, l'avertissement d'AC-1. Coder l'avoir seul d'une origine non codée compterait une
   diminution sans vente au décompte.

### Le solde

5. **AC-5** — `write_off_vat_shares` devient **une seule fonction** de ventilation par code (pas de seconde fonction à
   côté) : entrée, une liste `(code_id: Option<i64>, taux, base HT, TVA)` — le `par_code` du pied 85-3 pour une
   facture codée, la ventilation par taux actuelle (`code_id = None`) pour une facture non codée — au prorata du
   montant soldé sur le TTC figé ; chaque part porte `vat_code_id` (`Option`), le taux, la base et la TVA, arrondies au
   centime, les parts à TVA nulle omises, le reliquat laissé au compte de la nature (comportement actuel). Pour une
   facture codée, chaque part est **rapprochée de la ligne de TVA de la vente de son code** (`sale_vat_lines`, 85-1) :
   c'est elle qui donne le compte ; un code sans ligne, ou une somme qui ne se retrouve pas → `409
   SALE_VAT_NOT_FOUND`, rien d'écrit. `VatRateShare` reçoit `vat_code_id: Option<i64>`.
6. **AC-6** — **Lignes du solde d'une facture codée** (repli non décidé) : par part, une ligne de **TVA** au débit sur le
   compte de TVA de la vente (85-1), `vat_role = 'tax'`, code de la vente, `vat_group` = numéro du groupe de ce code
   **dans l'écriture du solde** (1, 2… dans l'ordre des codes de la vente ; les groupes d'une écriture sont propres à
   l'écriture), `vat_base_amount` = la **base de la part** (strictement positive, arrondie au centime ; contrainte
   `chk_jel_vat_base_amount`), **sans ligne de base codée** ; le compte de la nature reste une ligne ordinaire sans code
   (montant − TVA, comme aujourd'hui), de même que la fraction de centime. Motif (C-5-1) : le compte de la nature peut
   être une charge, où un code de vente au débit est refusé (`vat_lines.rs:595`) ; la base déclarée porte la
   diminution au formulaire (C-1-6, C-1-20 de l'Epic 83 : base déclarée sans ligne de base ; rang 10 satisfait par la
   base déclarée). Les contrôles de l'Epic 81 passent (test) : la comparaison base × taux de la part reste dans la
   tolérance d'un centime (`tolerance_base_par_taux(1)`) — la base et la TVA d'une même part sont arrondies chacune
   au centime. Facture non codée ou repli (AC-1) : lignes actuelles.
7. **AC-7** — **Parts sans TVA** (exportation, prestation à l'étranger, vente exonérée : code sans catégorie de taux, ou
   taux 0) : elles n'écrivent **aucune** ligne de TVA, donc rien ne porte leur base déclarée — la diminution de leur
   part n'atteint pas le formulaire (200, 220…). **Limite assumée** (C-5-4, Q-5-2), non silencieuse : le solde porte
   l'avertissement `VAT_DOCUMENT_NOT_CODED`, `reason = "untaxed_part"`, `details.codeIds`, et le manuel l'écrit ; une
   issue de suivi s'ouvre au développement (« on trace toujours »). L'avoir, lui, reprend les bases des exportations :
   il n'a pas cette limite. Aucune ligne à 0,00 n'est écrite.
8. **AC-8** — JSON figé `write_off_vat` : forme **inchangée, une clé facultative en plus** — le tableau
   `[{"ratePercent", "baseHt", "vatAmount", "vatCodeId"?}]` (`vatCodeId` en nombre, absent pour une part non codée) ;
   `parse_write_off_vat` lit l'ancienne forme (sans la clé) et la neuve et rend le type commun (`VatRateShare`) ; une
   forme inconnue (non-tableau, clé de montant absente) reste une erreur. Les lecteurs réels (rapport TVA historique
   `vat_report.rs:317`, qui agrège par taux et n'a rien à changer ; export CSV `csv_tables.rs:1975`, JSON brut ; audit
   `invoice_settlements_write.rs:899`) passent par ce parseur ou n'ont rien à changer ; **aucun ne casse** (C-5-3 :
   additif plutôt qu'un objet versionné — un lecteur de l'export CSV et un binaire antérieur lisent encore le tableau).
9. **AC-9** — Annulation d'un solde : contre-passe l'écriture du solde (codes, groupes et bases déclarées repris par
   `reverse_in_tx`, `journal_entries.rs:4752-4820`) ; tests sur un solde sans clé `vatCodeId` (forme d'avant) et sur
   un solde neuf, et sur un solde compté dans un décompte déposé (le gel existant refuse l'annulation, aucun
   contournement).

### Contrat, écran, manuel

10. **AC-10** — Contrat de l'API (`docs/api-external.md`, tout additif) : (a) `GET /api/v1/invoices/{id}/settlements`
    rend, pour un solde, `vatShares: [{ratePercent, baseHt, vatAmount, vatCodeId}]` (relu par le parseur d'AC-8 ;
    `[]` pour un règlement ; une ventilation illisible rend `[]` et se journalise, elle ne casse pas la liste) ; (b)
    `vatWarnings` sur les réponses de l'avoir et du solde (AC-1) ; (c) les lignes de `GET /api/v1/credit-notes/{id}`
    rendent `vatCodeId` et `priceType` (lecture seule, recopiés) ; (d) la colonne `write_off_vat` de l'export CSV
    porte la clé facultative `vatCodeId` des parts neuves. ⚠️ **Il n'existe pas de champ `writeOffVat`** : la
    formulation de l'epic « `writeOffVat` ventilé par code » se lit comme (a) et (d) (à reprendre au fichier d'epic).
    RBAC et société : routes et rôles inchangés (lecture : tout rôle authentifié, comme aujourd'hui) ; toute requête
    nouvelle est scopée par `company_id`.
11. **AC-11** — Écran. (a) Fiche de l'avoir (`credit-notes/[id]/+page.svelte`) : une colonne **Code TVA** en lecture
    seule par ligne (libellé du code lu par le sélecteur unique de l'Epic 81, composant de 85-4b), `—` pour une ligne
    sans code ; le dialogue de création de l'avoir (confirmation sans lignes) ajoute une phrase : l'avoir reprend les
    codes et les taux de la facture. (b) Détail d'un solde (`InvoiceSettlements.svelte`) : les parts de `vatShares`
    (libellé du code, taux, TVA corrigée) ; le dialogue de solde (`WriteOffDialog.svelte`) ne calcule **pas** de
    prévisualisation (elle dupliquerait le calcul de 85-3 : C-5-5) et dit en une phrase que la TVA est corrigée par
    code. (c) Les avertissements d'AC-1 et d'AC-7 s'affichent après l'émission (même mécanisme que 85-4b). i18n quatre
    locales, `sitesTotal` recompté. Captures (thème clair) : avoir d'une facture à deux codes ; solde par escompte d'une
    facture codée (détail) ; avertissement de repli. Recouvre 101-4 (#1990, dialogues de la fiche d'une facture) :
    le second arrivé résout, les deux intentions gardées.
12. **AC-12** — Manuel FR (`.tex` seulement, avoirs, solde du reste, chapitre TVA : diminutions) : le code hérité, la
    période de l'avoir, 235 ou le chiffre de la vente, le repli et ses avertissements, la limite des parts sans TVA.

### Tests prescrits (AC-13)

- Avoir d'une facture codée à deux codes (vente imposable, exportation) : contre-passation ligne par ligne ;
  formulaire de la période de l'avoir : 235 et 303 réduits, 200 et 220 réduits.
- Avoir d'une facture codée **entièrement à 0 %** (aucune ligne de TVA) : codé (prédicat des définitions), 200 et 220
  réduits.
- Avoir d'une facture codée en `per_rate` dont la TVA diffère d'un centime de la somme par ligne : s'annule exactement.
- Avoir d'une facture codée de 2023 (taux 7,7) daté de 2026 : taux 7,7 gardé ; formulaire : chiffre et taux anciens
  (Q-1-8).
- Avoir d'une facture non codée, société assujettie en effective : écriture actuelle + `origin_not_coded` ; société non
  assujettie à la date : écriture actuelle, aucun avertissement.
- Repli : année en TDFN, en taux forfaitaire, en reçu ; code désactivé depuis la vente ; compte de produit retypé en
  charge depuis la vente → avoir émis sans code + avertissement ; **jamais** un 400 de l'Epic 81.
- Gel : avoir et solde datés d'une période déposée → `409 VAT_PERIOD_FILED` (Epic 84), **y compris quand le code est
  inutilisable** (le repli ne l'esquive pas) ; datés d'une période ouverte → admis même si la facture est d'une période
  déposée (principe 2 de l'Epic 84).
- Écriture de vente retouchée (base ou TVA absente) : `409 SALE_VAT_NOT_FOUND`, rien d'écrit.
- Solde par escompte d'une facture codée, compte de nature de type charge : aucune ligne refusée ; formulaire : 235 et
  3xx réduit.
- Perte sur débiteur, deux codes : parts par code, somme juste, reliquat au compte de la nature, un groupe par code,
  base déclarée > 0, contrôles de l'Epic 81 passés.
- Solde d'une facture à un code taxé et une exportation : une seule ligne de TVA, avertissement `untaxed_part`.
- Solde d'une vente de 2023 datée de 2026 : chiffre et taux anciens au formulaire.
- `parse_write_off_vat` : ancienne forme, forme neuve avec `vatCodeId`, forme inconnue ; export CSV et rapport TVA
  historique sur un solde neuf.
- Annulation d'un solde ancien et neuf ; annulation d'un solde compté dans un décompte déposé.
- `GET …/settlements` : `vatShares` d'un solde neuf, d'un solde ancien, `[]` d'un règlement ; multi-société (une
  facture d'une autre société : 404).
- **Mutations** : (M1) coder la ligne de nature du solde → refus « charge » sur une nature de type charge ; (M2) dater
  la contre-passation de la facture → formulaire de la mauvaise période ; (M3) donner à l'avoir le taux à sa date ;
  (M4) lire « codée » sur la présence d'une ligne de TVA → l'avoir tout à 0 % rougit ; (M5) recalculer la TVA de
  l'avoir par ligne au lieu de lire l'écriture → le cas `per_rate` rougit ; (M6) retirer la base déclarée du solde →
  rang 10 ou formulaire sans 235 ; (M7) replier sans juger le gel → le cas « code inutilisable en période déposée »
  rougit.

## Tâches

Deux lots **indépendants**, livrables et revus dans cet ordre (la dérogation ci-dessous) ; chaque lot a sa passe de
revue, son prompt versionné et son gate ; l'écran et le manuel d'un lot se font dans le lot.

- **Lot A — l'avoir** (AC-2 à AC-4, AC-11 a, AC-12 partiel) : [ ] T1 tests d'abord ; [ ] T2 décision de codage commune
  (AC-1) ; [ ] T3 miroir de l'écriture de vente, recoupement, verrous ; [ ] T4 contrat (c), écran, i18n, manuel,
  captures.
- **Lot B — le solde** (AC-5 à AC-9, AC-11 b-c, AC-12 partiel) : [ ] T5 tests d'abord ; [ ] T6 fonction de ventilation
  unique, lignes de TVA à base déclarée ; [ ] T7 JSON additif, lecture, `vatShares`, annulation ; [ ] T8 écran, i18n,
  manuel, captures, `docs/api-external.md`.

## Dépendances

- **85-1** : `sale_vat_lines` (comptes, codes et groupes des lignes de TVA de la vente). ⚠️ **85-5 reprend la branche
  « écriture codée » de 85-1** (AC-3 et AC-6 de 85-1, qui y recopient code et groupe sur des lignes de TVA sans base) :
  tant que 85-5 n'est pas livrée, cette branche n'écrirait que des lignes de TVA sans base (rang 10) ; **85-1 ne code
  donc aucune ligne** et ne fait que lire (à reprendre à la fiche 85-1) ; 85-5 écrit tous les attributs.
  **85-2** : colonnes et copies d'identité. **85-3** : `pied` (`par_code`, règle de la facture). **85-4a** : écriture de
  vente codée (forme dont l'avoir est le miroir). **85-4b** : composant d'affichage du libellé d'un code et mécanisme
  d'avertissements de l'écran.
- Epic 81 : contrôles (`controler_tva_in_tx`) et sélecteur ; Epic 83 : règles du formulaire (235, ventes anciennes,
  base déclarée) ; Epic 84 : gel ; story 8.3 de l'Epic 88 : aucune dépendance (AC-2).

## Inventaire des chemins d'écriture touchés

`create_credit_note` (seul appelant de production : `routes/credit_notes.rs:224`), `write_off_invoice` (seul appelant
de `write_off_vat_shares` et de `write_off_journal_lines`), l'annulation d'un solde (`reverse_in_tx`, inchangée). Aucun
ne contourne `journal_entries::create_in_tx` (gels des Epics 88 et 84). À clore au Dev Agent Record par
`grep -rn "create_credit_note(\|write_off_journal_lines(\|write_off_vat_shares(" crates/`.

## Dev Notes

- Modules : `kesh-core` (`vat.rs` : parts par code), `kesh-db` (`credit_notes.rs`, `invoice_settlements.rs`,
  `invoice_settlements_write.rs`, `vat_lines.rs` : décision de codage), `kesh-report` (aucun changement attendu :
  lecteur par taux), `kesh-api` (routes de l'avoir et du solde, `vatShares`, `vatWarnings`, export CSV), frontend
  (avoir, solde), i18n, manuel. **Plus de cinq modules** : dérogation ci-dessous.
- Le recoupement des bases (AC-3) étend la doctrine de 15-6a : « mêmes comptes que l'origine, seule l'inactivité
  bloque ».

### Dérogation à la règle de splitting

L'avoir et le solde appliquent la même règle (une diminution hérite du code de la vente) sur les mêmes dépôts et la
même décision de codage (AC-1), et le registre C-0-3 les a réunis pour tenir la borne de dix stories de l'epic. Ce ne
sont **pas** pour autant le même mécanisme (miroir d'une écriture pour l'un, lignes de TVA à base déclarée et
ventilation figée pour l'autre) et la partie écran **n'est pas mince** (trois écrans, un champ d'API neuf). La
dérogation est donc maintenue **à condition** de la séparation en deux lots indépendants ci-dessus, chacun revu à part ;
**si la revue du lot A voit la règle se recycler, ou si le lot B dépasse la convergence** (sévérité égale ou
supérieure d'une passe à la suivante), l'orchestrateur découpe en 85-5a (avoir) et 85-5b (solde) — ce qui fait **onze**
stories et exige de retirer ou de fondre une autre story de l'epic (borne de dix). Risque accepté.

## Choix autonomes et questions produit

- **C-5-1** — Solde codé par **lignes de TVA à base déclarée**, sans ligne de base codée (AC-6) : le compte de la nature
  peut être une charge, et l'Epic 81 refuse un code de vente au débit d'une charge ; la base déclarée est la forme que
  la conception prévoit pour une TVA sans base dans l'écriture (§ 1.3). Alternative écartée : coder la ligne de nature
  seulement quand c'est un compte de produit (deux formes, un formulaire qui dépendrait du plan comptable).
- **C-5-2** — L'avoir d'une facture non codée n'est pas codé (AC-4), mais le repli **se signale** quand la société est
  assujettie en effective (`origin_not_coded`) : une diminution silencieusement absente du 235 est le défaut que la
  règle « signaler, jamais bloquer » interdit.
- **C-5-3** *(révisé à la validation P1)* — JSON **additif** (une clé `vatCodeId` facultative) plutôt qu'un objet
  versionné : l'export CSV, le rapport historique et un binaire antérieur lisent encore le tableau ; un objet v2 aurait
  changé la forme d'une colonne exportée sans nécessité. Alternative écartée : `{"version": 2, "shares": […]}`
  (rejetée : rupture de lecture, aucun gain — la présence de la clé suffit à distinguer les parts codées).
- **C-5-4** — Les parts **sans TVA** d'un solde (exportation, hors champ…) n'atteignent pas le formulaire : aucune ligne
  de TVA ne peut porter leur base déclarée, et une ligne de base codée au compte de la nature est refusée s'il s'agit
  d'une charge. Choix : limite signalée par avertissement, manuel et issue de suivi, plutôt qu'un codage à deux formes
  selon le plan comptable (cf. C-5-1). Réversible : un codage de la ligne de nature quand elle est un produit.
- **C-5-5** — Pas de prévisualisation de la TVA par code dans le dialogue de solde : l'écran dupliquerait le calcul du
  pied (85-3, un seul calcul) ; le détail du solde montre le résultat figé.
- **C-5-6** — L'écriture d'avoir reste **non liée** à l'écriture de vente (`reverses_entry_id` absent, comportement
  actuel) : la lier changerait le sens de l'annulation de facture, de la contre-passation du journal et du contrôle
  `controle_tva_requis`. Conséquence : les contrôles de l'Epic 81 s'appliquent à l'avoir codé, d'où AC-1.
- **C-5-7** — Un **rabais** (plan des factures, point 5 : « plus DIMCP pour les rabais ») est le solde de nature
  `discount` : il hérite du code de la vente (règle du 2026-12-06, 235 pour une vente imposable par le formulaire). Le
  code de diminution reste réservé aux écritures manuelles ; Kesh ne l'écrit pas.
- **Q-5-1** — Un avoir **partiel** n'existe pas aujourd'hui (l'avoir est total) ; le rabais partiel passe par le solde.
  Tranché : hors périmètre ; le jour où un avoir partiel existera, ses lignes hériteront de la même façon.
- **Q-5-2** — Faut-il que la diminution d'une part sans TVA (exportation soldée par escompte) atteigne 200 et 220 ?
  Tranché : oui en droit (art. 41 LTVA), **pas dans cette story** — la forme de l'écriture ne le permet pas sans une
  seconde forme (C-5-4) ; limite assumée, tracée, signalée.

## Notes de version

- Les avoirs et les soldes (escompte, perte) d'une facture codée écrivent des lignes codées qui héritent du code et du
  taux de la vente ; ils comptent dans le décompte de leur période (235, ou le chiffre de la vente pour une
  exportation). Quand le code ne peut plus être posé (année en TDFN, en taux forfaitaire ou en reçu, code désactivé,
  vente d'avant le codage), l'avoir ou le solde s'écrit comme avant et Kesh le signale.
- Contrat (additif) : `vatShares` sur la liste des règlements d'une facture, `vatWarnings` sur les réponses de l'avoir
  et du solde, `vatCodeId` et `priceType` sur les lignes d'un avoir, clé `vatCodeId` dans la colonne `write_off_vat` de
  l'export CSV des règlements.
- Limite : le solde d'une exportation ou d'une vente sans TVA ne réduit pas encore 200 et 220 (avertissement).

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 1 HIGH, 9 MEDIUM, 7 LOW avant remédiation.
  HIGH : l'avoir et le solde passent les contrôles de l'Epic 81 (écriture non liée, `codes_avant` vide) et la fiche ne
  repliait que les années non servies — date non assujettie, code désactivé, compte retypé refusaient une diminution :
  règle commune AC-1 (repli signalé, gel jugé avant le repli). MEDIUM : prédicat « codée » indéfini (définitions) ;
  repli silencieux d'une origine non codée (`origin_not_coded`) ; `writeOffVat` n'est exposé par aucune route et
  l'écran décrit ne montrait rien « par taux » (AC-10, AC-11 réécrits, `vatShares`) ; JSON v2 remplacé par une clé
  additive (C-5-3, lecteurs réels inventoriés) ; parts sans TVA du solde (AC-7, C-5-4, Q-5-2) ; interaction avec 85-1
  (branche codée reprise, Dépendances) ; dérogation au splitting étayée en deux lots ; source des lignes de l'avoir
  (miroir de l'écriture, AC-3) ; lignes du solde (groupe, base déclarée, fonction unique, AC-5, AC-6). LOW : nom
  `generate_credit_note_journal_lines`, copies d'identité de 85-2, interface 8.3, DIMCP et rabais (C-5-7), avoir non
  lié (C-5-6), tests et mutations, dépendance 85-4b et recoupement 101-4. Statut laissé `drafted` (un HIGH et des
  MEDIUM remédiés : passe suivante requise, § Review Iteration Rule).
