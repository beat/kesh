# Story 82-5a : Prestataires et règles de rapprochement codés — serveur

Status: drafted

<!-- Fille de `82-5-prestataires-regles-codes.md` (mère `split`, 2026-12-05, choix C-82-5-1). Les lignes citées valent
     à `4b904e8f6` (branche `epic/82-saisie-recodage` : Epic 81 avec 81-1a, 81-2a, 81-3 fusionnées ; sans le code de
     81-4a, 81-4b, 81-5a). Ce qui n'existe pas encore se cite par la fiche qui le promet. -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md` ;
conception § 12, ligne TVA-2.5). **Branche** : `story/82-5a-prestataires-regles-codes-serveur`, partie de
`epic/82-saisie-recodage` **après la fusion, dans la branche de l'epic, de 81-4a et de 81-4b** (voir Dépendances).
**Issue** : refs #1605 (aucune fermeture ; commits et PR en `refs #1605`). **Migration** : aucune — aucune colonne,
aucune table ; une fiche qui en exigerait une serait un défaut. **Bloque** : 82-5b (écrans).

**Modules touchés : trois** — `kesh-core` (fonctions pures : TVA comprise, plan de codage ; déplacement de
`double_option`), `kesh-reconciliation` (champ de proposition et de revue), `kesh-api` (acceptation, écriture, revue,
propositions de rapprochement, audit). `kesh-db` : **aucune modification attendue** (les lectures sont celles de
81-3, 81-4a et 81-4b, et `accounts::find_singleton_role_in_tx`) ; si T0 constate qu'une lecture manque, elle s'ajoute
et le compte passe à quatre, sous la borne. `kesh-i18n` et le frontend : non (82-5b).

## Dépendances

| Story | État au 2026-12-05 | Ce que cette fiche en attend |
|---|---|---|
| **81-3** — réglages par année | **fusionnée** sur la branche (`b293a4a8c`) | `vat_settings::status_at_on(&mut **tx, company_id, date)` (`crates/kesh-db/src/repositories/vat_settings.rs:82`) ; `StatutTva::{NonAssujetti { motif }, Assujetti { inscription, reglage }}` (`crates/kesh-core/src/accounting/vat_settings.rs:456-465`), `reglage.method` (`ReglageAnnee`, `:254`) |
| **81-1a** — codes TVA | **fusionnée** | `vat_codes::find_by_id_for_company` (`repositories/vat_codes.rs:108`), `equivalences_of_in_tx` (`:124`) ; `VatCode::kind()` (`entities/vat_code*.rs:42`), `rate_category`, `deductible_pct` |
| **81-2a** — taux à la date | **fusionnée** | prédicat daté unique de `vat_rates.rs` ; `find_for_category_at_date` (`repositories/vat_rates.rs:226`, aujourd'hui sur `&MySqlPool`) |
| **81-4a** — ligne codée, schéma | code en **review** sur `story/tva1-4a-ligne-codee-schema` (fiche `81-4a-ligne-codee-schema.md`, statut `review`) | `NewJournalEntryLine.vat: Option<LineVat>` sans `Default` (AC-3 de sa fiche ; `entities/journal_entry.rs:291` de sa branche) ; `LineVat { code_id, role: VatLineRole, group: i16, base_amount }` (`kesh-core/src/accounting/vat_lines.rs:77-88` de sa branche) ; `vat: None` posé par elle aux sites de `provider_accept.rs`, `wise.rs`, `reconciliation.rs` (inventaire de son AC-6, ligne « prestataires (`provider_accept.rs:1616`), Wise (`wise.rs:1159`) », « rapprochements (`routes/reconciliation.rs:…:4555…`) ») ; rôles de compte `VatPayable`, `VatRecoverable` ; `defaultVatCodeId` des comptes (AC-4) |
| **81-4b** — contrôles et proposition | fiche **ouverte** (`81-4b-ligne-codee-controles.md`, statut `drafted`), non développée | `vat_lines::proposer_code(EntreeProposition) -> Proposition { code_id, source }` (AC-2 : saisi, article, défaut du compte s'il est actif et valide pour la méthode, son équivalent, sinon rien ; non assujettie : défaut seulement s'il est `outside` ou `sale` sans catégorie) ; `scinder_tva(montant, pct)` (AC-2) ; `CodeLu` ; `find_for_category_at_date` **rendu générique sur l'exécuteur** (AC-5) ; `accounts::find_by_id_in_company` générique (AC-3) ; la séquence de lecture de la route `GET /api/v1/vat-codes/proposal` (AC-3) ; **le contrôle `vat_lines::controler_lignes` dans `create_in_tx_inner`** pour toute écriture dont une ligne porte `vat`, hors contre-passation (AC-4 : « les autres chemins de `create_in_tx_inner` passent `vat: None` et ne lisent rien ») ; `DbError::VatLineRefused(RefusTva)` et **la table `vat_line_db_refusal(&DbError)`**, « une seule table pour la réponse HTTP et pour un futur `FailedProposal` » (AC-4) ; `JournalEntryWithLines.vat_warnings` (AC-5) |
| 81-5a — formulaire | fiche ouverte (`drafted`) | rien côté serveur ; 82-5b reprend ses présentations (code, ligne de TVA, scission) |
| 82-1 — assistant de TVA serveur | fiche en écriture (parallèle) | **rien d'obligatoire** : si 82-1 a déjà écrit la fonction pure « TVA comprise » quand cette story démarre, cette story la **réutilise** (DRY) au lieu de l'écrire (C-82-5-4) |
| 88-1b — refus `ACCOUNT_FROZEN` | **done** sur `epic/tva-8-gels` (non fusionnée ici) | rien : fichier commun. Elle ajoute un bras `DbError::AccountFrozen` à `provider_accept.rs::entry_refusal` et à l'`if let` d'`accept_one_rule` ; cette story y ajoute le sien. Le second arrivé garde les deux |

## Story

En tant qu'**utilisateur assujetti qui accepte les propositions de ses comptes PayPal, Stripe ou Wise, ou applique une
règle de rapprochement** (et d'intégrateur qui passe ces acceptations par l'API),
je veux que l'écriture passée **porte le code TVA proposé par le compte de contrepartie** et, en méthode effective,
**la ligne de TVA tirée du montant TVA comprise**, que la revue me **montre** ce code avant d'accepter et que je
puisse en **donner un autre ou aucun**,
afin que ces opérations entrent dans le décompte tiré des lignes codées (TVA-3) sans recodage.

## Contexte

- Aujourd'hui l'écriture d'un prestataire a **deux lignes sans TVA** : « Journal Banque, date de la transaction, deux
  lignes : compte du plan du compte de prestataire et contrepartie … Aucun code TVA. »
  (`crates/kesh-api/src/routes/provider_accept.rs:58-65`, construites `:1578-1604`, écrites `:1616`) ; celle d'une
  règle de rapprochement bancaire aussi (`build_journal_entry_for_counterparty`, `crates/kesh-reconciliation/src/manual.rs:68`,
  appelée `crates/kesh-api/src/routes/reconciliation.rs:4741`, écrite `:4750`) ; le paiement par carte groupé de Wise
  écrit ses lignes lui-même (`crates/kesh-api/src/routes/wise.rs:843-856`, `:1139-1159`).
- **Le montant d'une transaction de prestataire ou de banque est un montant payé, donc TVA comprise**, quelle que soit
  la convention de saisie de l'année (`prices_include_vat`, qui ne règle que les documents ; C-82-5-3).
- **Les écritures de paiement sont en rôles ordinaires**, même en mode « reçu » (conception § 1.5, dernier point).
- **Principe** : une transaction dont la contrepartie **n'a pas de code par défaut** s'écrit **exactement comme
  avant** (deux lignes, `vat: None`, même JSON, même audit). Aucun compte n'a de défaut avant 81-4a : le comportement
  ne change pour un client d'API existant que lorsque l'utilisateur pose un défaut (C-82-5-10). Le serveur suit en
  cela l'epic (« des lignes codées là où le compte de contrepartie porte un défaut ») ; 81-4b C-4-14 (« le serveur ne
  recopie jamais d'office le défaut sur une ligne reçue sans `vat` ») vise la saisie d'écriture, où le client envoie
  ses lignes : ici, c'est le serveur qui compose l'écriture.

## Acceptance Criteria

**AC-1 — Fonctions pures (`kesh-core`).**
- `kesh_core::accounting::vat::tva_comprise(montant: Decimal, taux_pct: Decimal) -> (Decimal, Decimal)` rend
  `(base, tva)` d'un montant **TVA comprise** positif : `tva = Money::new(montant × taux ÷ (100 + taux)).round_to_centimes()`
  (demi loin de zéro, `crates/kesh-core/src/types/money.rs:66-71` ; aucun second arrondi), `base = montant − tva` :
  **la base absorbe l'arrondi** et `base + tva = montant` exactement. Doc-comment : l'écart au contrôle de 81-4b
  (`line_vat_amount(base, taux)`, `accounting/vat.rs:40`) est **au plus d'un centime** — soit `x = m·t/(100+t)`,
  `tva = x + e` avec `|e| ≤ 0,005`, alors `base·t/100 = x − e·t/100`, donc `|line_vat_amount(base) − tva| ≤ 0,01` —, ce
  qui est sous la tolérance de l'avertissement `VAT_AMOUNT_DEVIATION` (> 0,01) : **aucun avertissement par
  construction**. Tests (vecteurs) : 108,10 à 8,1 → (100,00 ; 8,10) ; 10,00 à 8,1 → (9,25 ; 0,75) ; 1,00 à 2,6 →
  (0,97 ; 0,03) ; 0,01 à 8,1 → (0,01 ; 0,00) ; 1000,00 à 7,7 → (928,51 ; 71,49) ; taux 0 → (montant ; 0) ; et une
  boucle de propriété sur 1 à 100 000 centimes à 8,1 / 2,6 / 3,8 / 7,7 / 2,5 / 3,7 : somme exacte et
  `|line_vat_amount(base, t) − tva| ≤ 0,01`.
- `kesh_core::accounting::vat_lines::planifier_codage(entree: EntreePlan) -> Result<PlanCodage, RefusPlan>` :
  `EntreePlan` = montant CHF de la contrepartie (positif), code retenu (`Option<CodeLu>` avec son `id`), statut de la
  date (`&StatutTva`), taux du code à la date (`Option<Decimal>`). Règles, dans l'ordre :
  1. aucun code → `PlanCodage::SansCode` ;
  2. genre `acquisition` ou `correction` → `RefusPlan::GenreNonAutomatise` (C-82-5-8) ;
  3. genre `outside`, ou `sale` / `purchase` sans `rate_category`, ou société non assujettie à la date, ou méthode
     `net_tax_rate` / `flat_rate` → `PlanCodage::BaseSeule { code_id, montant }` (le montant entier, TVA comprise —
     conception § 1.4 ; aucune ligne de TVA) ;
  4. méthode effective, `sale` ou `purchase` avec `rate_category` : taux absent → `RefusPlan::TauxAbsent { categorie }` ;
     sinon `(base, tva) = tva_comprise(montant, taux)` et, pour un `purchase` dont `deductible_pct < 100`,
     `(deductible, non_deductible) = scinder_tva(tva, pct)` (81-4b) ; `PlanCodage::BaseEtTva { code_id, base, tva:
     deductible_ou_tva, non_deductible, compte_tva: RoleCompteTva::{Due, Prealable} }` (`Due` pour `sale`, `Prealable`
     pour `purchase`). Une `tva` nulle (montant d'un centime) donne `BaseSeule` (aucune ligne à zéro).
  Tests : chaque branche ; effective / TDFN / taux forfaitaire / non assujettie (deux motifs) ; `sale` à 8,1 ;
  `purchase` à 8,1 déductible 100 et 50 ; code d'exportation (`sale` sans catégorie) ; `outside` ; `acquisition` ;
  taux absent ; montant d'un centime.
- `double_option` (`crates/kesh-api/src/helpers.rs:135`) **se déplace** dans `kesh-core` (module public neuf
  `kesh_core::serde_option`) pour servir `kesh-reconciliation` ; `helpers.rs` le ré-exporte (`pub(crate) use`) : ses
  appelants (`routes/reconciliation_rules.rs:162` et les réglages de facturation) ne changent pas (DRY, C-82-5-15).

**AC-2 — La proposition, résolue dans la transaction.** Un module neuf `crates/kesh-api/src/routes/contrepartie_tva.rs`
(nom libre, doc-comment de module) porte
`resoudre_codage_in_tx(tx, company_id, compte_contrepartie, date, choix: ChoixTva) -> Result<Codage, RefusCodage>` :
- `ChoixTva` = `Proposition` (champ absent du corps), `SansCode` (`null`), `Code(id)` (nombre) — AC-5 ;
- lecture du statut (`status_at_on`), puis, pour `Proposition`, du compte (défaut, `active`, `methods` de son code), de
  ses équivalences et du code équivalent, puis `proposer_code` (81-4b) : **la séquence est celle de la route `GET
  /api/v1/vat-codes/proposal` de 81-4b** ; DRY : si 81-4b l'a écrite en une fonction, on l'appelle ; sinon elle
  s'**extrait** de la route dans ce module et la route l'appelle (même réponse, test de la route inchangé) ;
- pour `Code(id)`, lecture du code (`find_by_id_for_company`) : inconnu ou d'une autre société → `RefusCodage`
  `VAT_CODE_NOT_FOUND` ; sinon le code tel quel — **son inactivité ou sa méthode ne se jugent pas ici** : ce sont les
  refus de 81-4b à l'écriture (AC-6) ;
- taux à la date par `find_for_category_at_date` (générique, 81-4b AC-5) quand le code a une catégorie ;
- `planifier_codage` (AC-1) ;
- pour `BaseEtTva`, le compte de TVA par **rôle** : `accounts::find_singleton_role_in_tx(tx, company_id,
  AccountRole::VatPayable | VatRecoverable, RoleLookupLock::None)` (`crates/kesh-db/src/repositories/accounts.rs:669`),
  puis relu par `provider_review::counterparty_account` (`crates/kesh-db/src/repositories/provider_review.rs:478`) :
  absent, archivé ou non imputable → `RefusCodage` `CONFIGURATION_REQUIRED`, `details: { "role": "VatPayable" |
  "VatRecoverable" }` (C-82-5-5 : le rôle est ce que le rang 6 de 81-4b exige) ;
- `Codage` rend le plan, le compte de TVA, et la **provenance** : `account`, `equivalence` (de `proposer_code`),
  `override` (code choisi), ou `none`.
Toutes ces lectures sont **ordinaires** (non verrouillantes), dans la transaction de l'acceptation, après ses verrous
de compte ; aucune n'est faite quand la contrepartie n'a pas de défaut et que le corps ne porte pas de code (le
chemin « sans TVA » ne lit rien de neuf — fonction d'entrée nommée, testée sur ses branches, patron de 81-4b AC-4).

**AC-3 — L'écriture codée.** Une fonction `appliquer_codage(lignes: &mut Vec<NewJournalEntryLine>, indice: usize,
codage: &Codage, groupe: i16)` remplace la ligne de contrepartie d'indice `indice` (montant `m` CHF, côté `c`) par :
- `SansCode` → la ligne inchangée, `vat: None` ;
- `BaseSeule` → la ligne inchangée, `vat: Some(LineVat { code_id, role: Base, group, base_amount: None })` ;
- `BaseEtTva` → la ligne de base (même compte, côté `c`, montant `base`, `vat` rôle `Base`), la **ligne de TVA** (compte
  de TVA, côté `c`, montant `tva`, `vat` rôle `Tax`, même code, même groupe, `base_amount: None`), et, si
  `non_deductible > 0`, une ligne **ordinaire sans attribut** sur le compte de contrepartie, côté `c` (81-4b Q-4-1 :
  « la part non déductible se porte au compte de la charge par une ligne ordinaire ») ; la somme des lignes égale `m`,
  l'équilibre de l'écriture ne change pas.
Le côté suit celui de la contrepartie : vente encaissée (crédit), achat payé (débit), remboursement d'une vente
(débit, code de vente : diminution, comptée au 235 par TVA-3) ou d'un achat (crédit). `project_id` et `foreign` de la
ligne d'origine se recopient sur la ligne de base ; les lignes de TVA et non déductible portent `project_id` de la
ligne d'origine, `foreign: None`. **Une contrepartie en devise** (sa ligne porte `foreign`) **n'est pas codée** :
`Codage` y est forcé à `SansCode`, provenance `foreign_counterparty` (C-82-5-9).
Branchements :
- **prestataires** : `ProviderEntry` (`provider_accept.rs:1484-1512`) gagne `codage: Option<Codage>` ; `write_provider_entry`
  (`:1513`) l'applique à la ligne de contrepartie (indice 1 du `vec!` de `:1595-1602`), groupe 1. `accept_fee` (`:1807`)
  et `accept_rule` (`:1856`) résolvent le codage après `check_counterparty` (date = `payment_date(t)`) ;
  `accept_withdrawal` (`:1985`), le versement Stripe (`routes/stripe.rs:377`, `:466`) et la conversion passent
  `codage: None` (C-82-5-2) ;
- **Wise, paiement par carte groupé** (`wise.rs:875`) : la ligne de charge (contrepartie de la règle) est codée par
  le choix du corps (groupe 1) ; chaque ligne de frais, par la **proposition** de son compte de frais (groupes 2, 3…
  dans l'ordre des lignes, sans choix au corps — C-82-5-12) ; la ligne d'écart de change ne l'est jamais ;
- **règle du rapprochement bancaire** (`reconciliation.rs:4418`) : après `build_journal_entry_for_counterparty`
  (signature stable, `manual.rs:9-11`, **inchangée**) au step 12 (`:4740-4748`), `appliquer_codage` sur la ligne 2
  (contrepartie), groupe 1 ; la résolution se place après le step 11bis (projet), avant `create_in_tx`.
Le contrôle de 81-4b (`controler_lignes` dans `create_in_tx_inner`) juge l'écriture codée comme toute autre ; T0
vérifie qu'il y court pour `create_in_tx` (s'il n'était branché qu'à `create_with_policy`, cette story l'y étend,
même fonction d'entrée).

**AC-4 — Méthodes et statuts.** Tests d'intégration, une société par cas, contrepartie de produit (règle, encaissement
de 108,10) et de charge (frais ou règle, débit de 54,05) :
- **effective, convenu** : base 100,00 crédit 3xxx code de vente à 8,1, TVA 8,10 crédit du compte `VatPayable`,
  même groupe ; achat : base 50,00 + TVA 4,05 au débit du compte `VatRecoverable` ;
- **effective, reçu** : mêmes lignes, rôles `base` / `tax` (jamais différés) ;
- **effective, achat déductible à 50 %** : base 50,00, TVA déductible 2,03 (`scinder_tva(4,05 ; 50)`), ligne
  ordinaire 2,02 sur la charge ;
- **TDFN** et **taux forfaitaire** : une ligne de base au code d'activité (son équivalent pour la méthode), 108,10,
  **aucune ligne de TVA** ;
- **non assujettie** (hors inscription, et année non réglée) : défaut imposable → **aucun code** (`proposer_code` ne
  le propose pas) ; défaut hors champ → base seule ;
- **défaut absent** : écriture, réponse JSON et `details_json` d'audit **identiques** à ceux d'une acceptation de
  référence (non-régression, par prestataire et pour la règle bancaire) ;
- **contrepartie en devise** (règle de prestataire, compte en EUR) : deux lignes, sans code.
Chaque cas relit les lignes écrites (`vat_code_id`, `vat_role`, `vat_group`) et vérifie qu'aucun avertissement
(`vat_warnings`) n'est produit.

**AC-5 — Proposer, ne jamais imposer : le choix du corps.** Les corps d'acceptation gagnent un champ facultatif
`vatCodeId`, **à trois états** (`#[serde(default, deserialize_with = "kesh_core::serde_option::double_option")]`,
`Option<Option<i64>>`) : **absent** = la proposition du serveur à l'acceptation ; **`null`** = sans code (écriture
d'avant) ; **nombre** = ce code, qui l'emporte (rang « code saisi » de `proposer_code`). Corps touchés :
`Proposal::Fee` et `Proposal::Rule` (`crates/kesh-reconciliation/src/provider_review.rs:321-330`),
`CardGroupProposal::CardGroup` (`crates/kesh-reconciliation/src/wise.rs:342-346`), `AcceptProposalInput::Rule`
(`crates/kesh-api/src/routes/reconciliation.rs:962-966`). Le champ n'existe que sur ces genres : envoyé sur un autre (`link_entry`, `conversion`, `withdrawal`, `payout`,
facture…), il est **ignoré** comme tout champ inconnu aujourd'hui (aucun `deny_unknown_fields` dans ces corps ; le
refuser changerait le contrat pour tout champ inconnu). Un nombre non positif est refusé par `check_shape`
(`provider_accept.rs:719`) et par le pré-vol du rapprochement, en `400 VALIDATION_ERROR` global nommant `vatCodeId`
(forme du corps, exception « 400 body » du *Pattern batch*). Un code choisi d'un genre `acquisition` ou `correction` → `failed[]`
`VAT_CODE_KIND_NOT_AUTOMATED` (`details: { "vatCodeId", "kind" }`). Tests : les trois états sur `rule` (prestataire et
bancaire), `fee`, `card_group` ; un code choisi inactif → refus de 81-4b (AC-6) ; « sans code » sur une contrepartie à
défaut → deux lignes sans code.

**AC-6 — Refus par proposition (*Pattern batch*).** Aucun refus de TVA n'escalade en erreur globale ; chacun va dans
`failed[]` avec l'identifiant de la transaction (la principale d'un `card_group`), HTTP 200 :
| Code | Cause | `details` |
|---|---|---|
| `VAT_RATE_MISSING_AT_DATE` | code à catégorie, méthode effective, aucun taux à la date (C-82-5-7) | `vatCodeId`, `category`, `date` |
| `CONFIGURATION_REQUIRED` | compte de TVA du rôle absent, archivé ou non imputable | `role` |
| `VAT_CODE_NOT_FOUND` | code choisi inconnu ou d'une autre société | `vatCodeId` |
| `VAT_CODE_KIND_NOT_AUTOMATED` | code choisi `acquisition` ou `correction` | `vatCodeId`, `kind` |
| les dix codes de 81-4b (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_VALID_FOR_METHOD`, …) | contrôle de l'écriture | ceux de 81-4b (`line`, `group`, `reason`) |
Les refus de 81-4b remontent de `create_in_tx` en `DbError::VatLineRefused` ; **un bras** s'ajoute à
`provider_accept.rs::entry_refusal` (`:1389`) et à l'`if let` d'erreur d'`accept_one_rule` (`reconciliation.rs:4764-4808`),
qui appellent la table `vat_line_db_refusal` de 81-4b (aucune seconde table) — sans quoi ils tomberaient en
`DATABASE_ERROR` (`provider_accept.rs:1425-1428`, `reconciliation.rs:4804`). Un interblocage reste `Refusal::Abort` (test d'ordre : `is_deadlock_error` avant
le bras, patron de `:1390`). Rien n'est écrit pour la proposition refusée (point de sauvegarde du lot) ; les autres
propositions du lot passent. Tests : un par code, dans un lot de deux propositions dont l'autre est acceptée.

**AC-7 — La revue et les propositions montrent le code.** Champ additif, omis quand il n'y a rien à dire :
- `ReviewProposal` (`provider_review.rs:478-490`) gagne `vat: Option<VatProposalView>` (`skip_serializing_if`),
  rempli par la route de revue (`provider_accept.rs:523`, après `build_review`) pour `fee`, `rule` et `card_group` ;
- `ReconciliationCandidate` (`reconciliation.rs:207-246`) gagne `vat: Option<VatProposalView>` pour les candidats de
  type règle (construits `:1597`), `null` pour les factures.
`VatProposalView` (dans `kesh-reconciliation`, `serde` camelCase) : `status` (`coded` |
`foreign_counterparty` | `rate_missing` | `vat_account_missing` | `kind_not_automated`), `vatCodeId`, `code`, `label`,
`source` (`account` | `equivalence`), `method`, `taxLine` (`{ "accountId", "amount" }` ou absent),
`nonDeductibleAmount` (absent si nul), `baseAmount`. **Aucun code proposé** (contrepartie sans défaut, ou
défaut non proposable à la date) : `vat` est **omis** — d'où une revue identique à l'octet quand aucun compte n'a de
défaut. Calcul : **la même** `resoudre_codage_in_tx` (choix
`Proposition`) dans la transaction de lecture de la revue, mémoïsée par (compte, date) ; montants par
`format_two_decimals` (garde `arrondi_centime_garde.rs`). Une proposition dont le statut est `rate_missing` ou
`vat_account_missing` reste proposée (l'utilisateur peut choisir « sans code ») ; l'écran le dit (82-5b). La
proposition affichée et celle de l'acceptation peuvent différer si un réglage change entre-temps : l'écran envoie
**toujours** `vatCodeId` explicitement (82-5b, C-82-5-11), un client d'API qui l'omet reçoit la proposition du moment
de l'acceptation. Tests : forme JSON par statut ; revue d'une société sans aucun défaut **identique** à l'octet à la
référence ; performance : une revue de 500 propositions sur 3 comptes de contrepartie ne lit le compte qu'une fois
par (compte, date) (compteur de lectures en test).

**AC-8 — Réponse et audit.**
- `ProviderAccepted` (`provider_accept.rs:598-609`) et `AcceptedProposal` (`reconciliation.rs:581-597`) gagnent
  `warnings` (omis si vide) : les `vat_warnings` de l'écriture (81-4b AC-5), vides par construction (AC-1) — filet
  d'un code choisi dont l'attendu diffère.
- Audit : les détails de `provider.proposal_accepted` (`audit_accepted`, `provider_accept.rs:1091-1115`) et de
  `reconciliation_rule.applied` (`record_rule_applied`, `:1941-1980` ; et la trace de la règle bancaire) gagnent, **à
  leur racine et seulement quand une ligne est codée**, `"vat": { "vatCodeId": n, "source": "account" | "equivalence"
  | "override", "taxLine": true | false }` (C-82-5-14) ; un choix `null` contre une proposition s'écrit `"vat": {
  "source": "override_none", "proposedVatCodeId": n }`. Absent sinon : octets inchangés. Les lignes elles-mêmes sont
  dans `journal_entry.created` (instantané de 81-4a). Aucune action d'audit neuve : `audit_label_registry.rs`
  inchangé.

**AC-9 — `docs/api-external.md`.** Sections « Accepter des propositions de rapprochement » (`:890`), « Rapprocher un
compte PayPal — revue et acceptation » (`:918`), « Le rapprochement d'un compte Wise » (`:1285`) et Stripe : le champ
`vat` de la revue et des candidats, `vatCodeId` à trois états, les lignes écrites selon la méthode (tableau), le
montant pris TVA comprise et l'arrondi (base absorbe), les refus du tableau de l'AC-6 au § 10, `warnings` ; « *depuis
la release de l'Epic 82* ». Limites écrites : genres `acquisition` / `correction` non automatisés ; contrepartie en
devise non codée ; rapprochement manuel et éclatement non codés (C-82-5-2).

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [ ] **T0 — Relire au code les dépendances avant de commencer** : fusion de 81-4a et 81-4b dans
  `epic/82-saisie-recodage` constatée (sinon : arrêt, la story attend) ; relire et citer au Change Log : la forme de
  `LineVat` et de `NewJournalEntryLine.vat`, `proposer_code` / `EntreeProposition` / `CodeLu` / `scinder_tva`, la
  route `GET /vat-codes/proposal` et sa séquence de lecture (fonction réutilisable ou à extraire), l'endroit du
  contrôle (`create_in_tx_inner` ou `create_with_policy`), `vat_line_db_refusal`, `vat_warnings`,
  `find_for_category_at_date` générique ; si 82-1 a écrit une fonction « TVA comprise », la réutiliser ; si 88 a été
  fusionné, relire les bras `AccountFrozen` voisins. Tout écart à cette fiche : Change Log, ligne lue citée.
- [ ] **T1 — Fonctions pures** (AC-1) : `tva_comprise`, `planifier_codage`, vecteurs et propriété ; déplacement de
  `double_option` et ré-export.
- [ ] **T2 — Résolution et application** (AC-2, AC-3) : module `contrepartie_tva.rs`, `resoudre_codage_in_tx`,
  `appliquer_codage` ; tests unitaires d'`appliquer_codage` (côtés, somme, non déductible, devise).
- [ ] **T3 — Branchements** (AC-3, AC-4) : `write_provider_entry`, `accept_fee`, `accept_rule`, `accept_card_group`,
  `accept_one_rule` ; tests d'intégration de l'AC-4 dans `paypal_reconciliation_e2e.rs`, `wise_reconciliation_e2e.rs`,
  `stripe_reconciliation_e2e.rs` (frais), `reconciliation_rules_e2e.rs`.
- [ ] **T4 — Corps et refus** (AC-5, AC-6) : champs `vatCodeId`, `check_shape`, bras d'erreur ; tests.
- [ ] **T5 — Revue et candidats** (AC-7) ; **T6 — réponse et audit** (AC-8).
- [ ] **T7 — Documentation** (AC-9).
- [ ] **T8 — Gates** : par story (consignes de l'epic) : fmt, clippy, nextest complet (la story touche le chemin
  d'écriture de `journal_entry_lines` : pas de gate ciblé seul), `npm run test:unit` non requis (aucun fichier du
  frontend) ; `gate-ci` et E2E complet à la fin de l'epic.

## Dev Notes

- **Inventaire clos des chemins** (CLAUDE.md, « inventorier les sites non résolus ») : les sites de construction de
  lignes dans `kesh-api` sont `provider_accept.rs:1578`, `wise.rs:848`, `reconciliation.rs` (via
  `build_journal_entry_for_counterparty` `:4741`, `:5648` et `build_split_journal_entry` `:4263`, `:6140`),
  `journal_entries.rs:730`, `opening_balances.rs:491` (grep `NewJournalEntryLine {` et `build_` au 2026-12-05). Cette
  story code `provider_accept.rs:1578` (frais, règle), `wise.rs:848` (groupe) et `:4741` (règle bancaire) ; laisse
  `:5648` (`post_manual`) et `:4263` / `:6140` (éclatement) **sans code**, limite écrite (C-82-5-2) ; les autres ne
  sont pas des acceptations. Le Dev Agent Record recompte ce tableau au `grep`.
- **Verrous** : les lectures neuves sont ordinaires. Le compte de TVA ajouté à l'écriture entre dans le
  `LOCK IN SHARE MODE` des comptes de `create_in_tx_inner` (81-4b, `validate_lines_accounts_in_tx`) : un verrou partagé
  de plus, sur une ligne de compte que lisent déjà les factures ; le rejeu sur interblocage des prestataires
  (`retry_app_on_deadlock`) et de `post_accept` (`retry_with`) reste le filet. Aucun `FOR UPDATE` ajouté.
- **Fichiers communs** : `provider_accept.rs`, `reconciliation.rs` (Epic 88 : 88-1b, `AccountFrozen` aux mêmes
  fonctions ; Epic 74 : corrections des prestataires), `wise.rs`. Le second arrivé garde les deux bras.
- **Registres** : aucune route neuve ⇒ `audit_route_registry.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs`
  inchangés ; RBAC inchangé (mêmes routes, mêmes rôles : comptable et administrateur pour l'acceptation, clés
  d'API à la portée existante) ; multi-société : toutes les lectures portent `company_id` (test : code d'une autre
  société choisi → `VAT_CODE_NOT_FOUND`).
- **Garde `arrondi_centime_garde.rs`** : aucun `{:.2}` ; `format_two_decimals` pour les montants de la revue.
- **i18n** : aucun message serveur neuf (les refus par proposition n'ont pas de message serveur ; leurs libellés sont
  ceux de l'écran, 82-5b).

## Notes de version

- PayPal, Stripe, Wise et règles de rapprochement : à l'acceptation, la ligne de contrepartie reçoit le **code TVA
  par défaut de son compte** (ou son équivalent pour la méthode de l'année) ; en méthode effective, Kesh écrit la
  **ligne de TVA** tirée du montant TVA comprise (la base absorbe l'arrondi au centime) ; en TDFN ou au taux
  forfaitaire, la ligne porte le code, TVA comprise, sans ligne de TVA. Un compte sans code par défaut s'écrit comme
  avant. L'API accepte `vatCodeId` (code, ou `null` pour sans code) et la revue montre la proposition (`vat`). Sans
  migration.

## Choix autonomes et questions produit

Communs (C-82-5-1, C-82-5-2, Q-82-5-1, Q-82-5-2) : fiche mère. Propres au serveur :
- **C-82-5-3** — Montant pris **TVA comprise**, `prices_include_vat` ignoré (un montant payé comprend la TVA).
  Réversible : aucun.
- **C-82-5-4** — Arrondi : TVA = arrondi au centime (demi loin de zéro) de `m·t/(100+t)`, **la base absorbe l'écart** ;
  preuve de l'écart ≤ 0,01 au contrôle de 81-4b (AC-1). Alternative : arrondir la base et déduire la TVA (écart possible
  de deux centimes au contrôle, avertissement). Fonction écrite ici ou reprise de 82-1, la première arrivée.
- **C-82-5-5** — Comptes de TVA lus **par rôle** (`VatPayable`, `VatRecoverable`), non par les comptes désignés des
  réglages de facturation : c'est le rôle que juge le rang 6 de 81-4b ; refus `CONFIGURATION_REQUIRED` + `role`.
- **C-82-5-6** — Un avertissement de 81-4b (`vat_warnings`) n'empêche pas l'acceptation : il remonte dans `warnings` de
  la proposition acceptée (champ additif, omis vide) et à l'audit de l'écriture, comme pour une saisie. Alternative
  écartée : refuser en `failed[]` (Kesh avertit, il ne refuse pas le discutable, conception § 0 principe 5).
- **C-82-5-7** — Taux absent à la date : **refus** de la proposition (une écriture qui prendrait le TTC pour la base
  fausserait le décompte, P1) plutôt qu'un avertissement ; « sans code » reste possible.
- **C-82-5-8** — Genres `acquisition` et `correction` : non automatisés (proposition `kind_not_automated`, ligne sans
  code ; choix explicite refusé). Q-82-5-1.
- **C-82-5-9** — Contrepartie en devise : non codée (le partage d'un montant en devise entre base et TVA n'est pas
  défini par 81-4a). Issue à ouvrir si le besoin se présente.
- **C-82-5-10** — Codage par défaut à l'acceptation sans `vatCodeId` (proposition) : conforme à l'epic ; aucun client
  existant n'est touché tant qu'aucun défaut n'est posé.
- **C-82-5-11** — L'écran envoie toujours `vatCodeId` explicitement : ce qui est écrit est ce qui a été montré.
- **C-82-5-12** — Paiement par carte groupé : un seul choix au corps (la charge) ; les frais suivent la proposition de
  leur compte. Alternative : un choix par ligne de frais (corps plus lourd pour un cas rare).
- **C-82-5-13** — Part non déductible : ligne ordinaire sur la contrepartie (suit 81-4b Q-4-1).
- **C-82-5-14** — Audit : objet `vat` à la racine des traces existantes, absent sans codage.
- **C-82-5-15** — `double_option` déplacé dans `kesh-core`, ré-exporté (une seule définition).
- **C-82-5-16** — Les lectures de la proposition forment une fonction partagée avec la route de 81-4b (pas de seconde
  séquence).

Questions : aucune propre au serveur au-delà de la mère.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (fille 82-5a de la mère découpée), contexte établi au code de `4b904e8f6` et dans les
  fiches 81-3, 81-4a, 81-4b, 81-5a, 88-1b. Statut `drafted`.
