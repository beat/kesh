# Story 82-1a : Assistant de TVA côté serveur — la route

Status: drafted

<!-- Fille de `82-1-assistant-tva-serveur.md` (mère `split`, découpée à sa création le 2026-12-05, choix C-82-1-8).
     Les dépendances, le contexte, les choix C-82-1-1 à C-82-1-7 et les questions Q-82-1-1 à Q-82-1-3 sont dans la
     mère ; cette fiche les applique. Lignes citées vérifiées au `grep -nF` sur `epic/82-saisie-recodage` à
     `4b904e8f6`, sauf mention (code de 81-4a lu sur sa branche à `d8b50bd2a`, par `git show`). -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Branche** : `story/82-1a-assistant-tva-route`, partie de `epic/82-saisie-recodage` **après la fusion, dans la branche
de l'epic, de l'Epic 81 jusqu'à 81-4b** (81-4a et 81-4b, en plus de 81-1a, 81-2a et 81-3 déjà présentes).
**Issue** : refs #396 (b ; c pour la saisie manuelle) — aucun mot-clé de fermeture. **Migration** : aucune (une
migration serait un défaut de cette fiche). **Bloque** : 82-1b.

**Modules touchés : trois** — `kesh-core` (module neuf `accounting/vat_assistant.rs`, fonction `vat_from_gross` dans
`accounting/vat.rs`), `kesh-api` (route, refus, registres), `kesh-i18n` (messages des refus neufs). `kesh-db` n'est
**pas** touché si 81-4b a livré ce qu'elle promet (lectures génériques sur l'exécuteur, AC-3 et AC-5 de sa fiche) ; si
T0 constate un manque, l'ajout est une lecture, et la story passe à quatre modules (sous la borne). Le frontend n'est
pas touché (82-1b).

## Dépendances

| Story | Ce que cette fiche en attend | État au 2026-12-05 |
|---|---|---|
| 81-1a | `VatCode` (`kind()`, `methods()`, `rate_category`, `deductible_pct`, `active` — `crates/kesh-db/src/entities/vat_code.rs:22-56`) ; `vat_codes::find_by_id_for_company`, `equivalences_of_in_tx` (`repositories/vat_codes.rs:108`, `:124`, sur une `Transaction`) | fusionnée |
| 81-2a | `vat_rates::find_for_category_at_date` (`repositories/vat_rates.rs:226`, prédicat daté `PorteeTaux::ALaDate`) | fusionnée |
| 81-3 | `vat_settings::status_at_on(&mut *tx, company_id, date)` (`repositories/vat_settings.rs:82`) → `StatutTva` (`kesh-core/src/accounting/vat_settings.rs:456-465`), `ReglageAnnee.method`, `.prices_include_vat` (`:256`, `:264`), `MotifNonAssujetti::as_str` | fusionnée |
| 81-4a | `LineVat`, `VatLineRole` (`kesh-core/src/accounting/vat_lines.rs`, branche de 81-4a : `:22`, `:77`) ; forme de la ligne du `POST` (`CreateJournalEntryLineRequest`, `VatLineRequest` `{ codeId, role, group, baseAmount? }`, `routes/journal_entries.rs:72-128` sur sa branche) que la réponse de cette route **reprend** pour être postable telle quelle ; rôles de compte `VatPayable`, `VatRecoverable` | en revue, non fusionnée |
| 81-4b | `vat_lines::proposer_code` et `Proposition`/`SourceProposition` (AC-2) ; `vat_lines::controler_lignes`, `LigneACoder`, `CodeLu`, `RefusTva`, `AvertissementTva` (AC-2, AC-4, AC-5) ; `vat_lines::scinder_tva` (AC-2) ; `find_for_category_at_date` générique sur l'exécuteur (AC-5) ; `accounts::find_by_id_in_company` générique (AC-3) ; `DbError::VatLineRefused(RefusTva)` et la table `vat_line_db_refusal` d'`AppError::into_response` (AC-4, *Transport*) ; route `GET /api/v1/vat-codes/proposal` (AC-3), dont cette route reprend la lecture du compte, du code et des équivalences | fiche drafted, non développée |
| Epic 88 | rien : la route n'écrit rien (C-82-1-1) | — |

## Story

En tant qu'**utilisateur (ou intégrateur par l'API) qui saisit un achat ou une vente d'une société assujettie**,
je veux **une route qui, depuis le montant de la pièce, sa TVA facturée et le compte, me propose les lignes codées de
l'écriture** selon le réglage TVA de la date (méthode, convention de prix, déductibilité),
afin que **la logique de TVA de la saisie manuelle vive au serveur** (#396 b) et que **la TVA déductible soit celle de
la pièce** (#396 c).

## Acceptance Criteria

**AC-1 — `vat_from_gross` (`kesh-core`).** `crates/kesh-core/src/accounting/vat.rs` gagne
`pub fn vat_from_gross(gross: Decimal, rate_percent: Decimal) -> Decimal` = `gross × rate / (100 + rate)` arrondi par
`Money::new(…).round_to_centimes().amount()` (même arrondi que `line_vat_amount`, `vat.rs:40-44` : aucun second
arrondi écrit), ré-exportée à côté de `line_vat_amount` (`accounting/mod.rs:35`). Doctest et tests : 108.10 à 8,1 →
8.10 ; 100 à 8,1 → 7.49 ; 0 % → 0.00 ; demi-centime (cas construit) ; un TTC à 7,7 % (2023). Doc-comment : C-82-1-6
(la story TVA-8.3 la réemploie).

**AC-2 — Fonction pure `proposer_lignes` (`kesh-core`).** Module neuf `crates/kesh-core/src/accounting/vat_assistant.rs`
(déclaré et ré-exporté dans `accounting/mod.rs`, doc de module citant la conception § 1.3, § 1.4, § 3.1 et #396).
Entrée `EntreeAssistant` : `genre` (`GenreAssistant::{Achat, Vente}`), `statut: &StatutTva`, `code: Option<(i64,
&CodeLu)>` (le code retenu, AC-3), `taux: Option<Decimal>` (taux de la catégorie du code à la date, `None` si le code n'a
pas de catégorie ou si aucun taux n'existe à la date), `montant: Decimal`, `tva_facturee: Option<Decimal>`,
`compte_principal`, `contrepartie`, `compte_tva: Option<i64>` (ids). Sortie `Result<Brouillon, RefusAssistant>`,
`Brouillon { mode: Option<ModeMontant>, source_tva: Option<SourceTva>, lignes: Vec<LigneProposee> }`,
`ModeMontant::{Net, Brut}`, `SourceTva::{Facturee, Calculee}`, `LigneProposee { compte, debit, credit, vat:
Option<LineVat>, part: Part }`, `Part::{Base, Tva, NonDeductible, Contrepartie}`. Les montants sont arrondis au centime
avant le calcul (AC-4). Règles, **dans cet ordre** :

1. **Non assujettie** (`NonAssujetti`) : `tva_facturee` posée → refus `NoTaxLine { reason: not_registered |
   year_not_set }` ; sinon **deux** lignes au montant saisi (principale, contrepartie), `mode` `None`, la ligne
   principale codée seulement si le code est admis hors assujettissement (rang 3 de 81-4b : genre `outside`, ou `sale`
   sans catégorie), en rôle `base`, groupe 1.
2. **Assujettie, TDFN ou taux forfaitaire** (`reglage.method` ≠ `effective`, conception § 1.4) : `mode` = `Brut` quelle
   que soit `prices_include_vat` ; aucune ligne de TVA ; `tva_facturee` posée → refus `NoTaxLine { reason: method }` ;
   deux lignes au montant TVA comprise ; la ligne principale codée en `base`, groupe 1, si un code est retenu (sinon
   sans code).
3. **Assujettie, méthode effective** : un code est **requis** (refus `CodeRequired` sinon) et son genre doit
   correspondre (`Achat` → `purchase` ; `Vente` → `sale` ; refus `CodeKindMismatch { expected }` sinon — un code
   `acquisition`, `outside` ou `correction` ne passe pas par l'assistant). `mode` = `Brut` si `prices_include_vat`,
   `Net` sinon.
   - Le code n'a pas de catégorie de taux (vente exonérée ou exportée, chiffres 220, 230…) : `tva_facturee` posée →
     refus `NoTaxLine { reason: no_rate_category }` ; deux lignes, la principale codée en `base`.
   - Sinon : `tva_facturee` posée → TVA = `tva_facturee`, `source_tva` = `Facturee` ; absente → taux requis (refus
     `RateMissing { category }` si `taux` est `None`), TVA = `line_vat_amount(montant, taux)` en `Net`,
     `vat_from_gross(montant, taux)` en `Brut`, `source_tva` = `Calculee`. En `Net` : base = montant, TTC = base + TVA ;
     en `Brut` : TTC = montant, base = TTC − TVA, refus `VatNotBelowGross` si TVA ≥ TTC.
   - TVA > 0 → `compte_tva` requis (refus `TaxAccountMissing`, voir AC-3 pour `reason`).
   - **Achat** : `(ded, non_ded) = scinder_tva(TVA, deductible_pct)` (81-4b) ; lignes, dans cet ordre : débit
     principal = base (`base`, groupe 1) ; débit `compte_tva` = `ded` (`tax`, groupe 1) si `ded` > 0 ; débit principal
     = `non_ded`, **ligne ordinaire sans `vat`** (C-4-18 de 81-4b) si `non_ded` > 0 ; crédit contrepartie = TTC.
   - **Vente** : débit contrepartie = TTC ; crédit principal = base (`base`, groupe 1) ; crédit `compte_tva` = TVA
     (`tax`, groupe 1) si TVA > 0. (`deductible_pct` ne s'applique pas à une vente.)
   - TVA = 0 (taux 0, ou TVA facturée 0.00) : aucune ligne de TVA ; la base reste codée.

L'écriture rendue est **équilibrée par construction** (Σ débits = Σ crédits, au centime) : test de propriété sur une
table de cas (les deux genres, les deux modes, 100 / 50 / 0 % déductibles, TVA facturée et calculée). Aucune ligne à
0.00 n'est rendue (`chk_jel_debit_credit_exclusive`). Tests unitaires : chaque règle et chaque refus ; le cas #396 c
(TTC 108.15, TVA facturée 8.15 au taux 8,1 : la ligne de TVA vaut **8.15**, non 8.10).

**AC-3 — La route `POST /api/v1/journal-entries/vat-assistant`.** Handler `journal_entries::vat_assistant`
(`crates/kesh-api/src/routes/journal_entries.rs`), monté dans `comptable_routes` à côté de `/journal-entries/conversions`
(`crates/kesh-api/src/lib.rs:704-707` : Administrateur et Comptable ; Consultation `403` comme tout `POST` ; clés d'API
`read-write` admises comme la création d'une écriture, `docs/api-external.md:238`). Corps (camelCase, champs en
**chaînes** pour les montants, patron `ForeignLineRequest` — un mauvais type rend `400`, non `422`) :

```json
{ "kind": "purchase" | "sale", "date": "AAAA-MM-JJ", "accountId": 12, "counterpartyAccountId": 34,
  "vatCodeId": 5,            // facultatif : sinon proposé par le compte
  "amount": "108.15",        // TTC ou HT selon la convention de l'année (réponse : amountMode)
  "invoicedVat": "8.15" }    // facultatif : la TVA de la pièce
```

`date` porte `#[serde(deserialize_with = "crate::dates_recues::date")]` (`crates/kesh-api/src/dates_recues.rs:43`),
exigé par la garde `crates/kesh-api/tests/dates_recues_garde.rs`. Lectures, dans **une transaction de lecture** ouverte
par la route (patron de la route de proposition de 81-4b, AC-3) : le statut (`status_at_on(&mut *tx, …)`), les deux
comptes (`accounts::find_by_id_in_company`, générique par 81-4b ; d'une autre société → `404`), le code saisi
(`vat_codes::find_by_id_for_company` ; inconnu ou d'une autre société → `400 VAT_CODE_NOT_FOUND`, le code de 81-4b) ou,
sans code saisi, la proposition par `vat_lines::proposer_code` sur le défaut du compte principal et ses équivalences
(**la même lecture que `GET /vat-codes/proposal`**, extraite en une fonction de la route partagée par les deux handlers :
DRY, aucune seconde copie de l'ordre de proposition), le taux de la catégorie du code à la date
(`find_for_category_at_date`, dans la transaction), et le compte de TVA désigné par les réglages de facturation
(`company_invoice_settings::get_or_create_default_in_tx`, `repositories/company_invoice_settings.rs:250` — création
paresseuse idempotente, la même que la lecture des réglages ; C-82-1-4) : `default_vat_recoverable_account_id` à
l'achat, `default_vat_payable_account_id` à la vente (`entities/company_invoice_settings.rs:27`, `:29`).
`TaxAccountMissing` porte `reason` : `not_configured` (non désigné) ou `wrong_role` (rôle ni `VatRecoverable` à l'achat
ni `VatPayable` à la vente). La route appelle `proposer_lignes` (AC-2), puis **`vat_lines::controler_lignes`** (81-4b)
sur les lignes proposées (`codes_avant` vide, taux par catégorie lus ci-dessus) : un refus rend l'erreur de 81-4b par
le même chemin (`DbError::VatLineRefused` → bras de `AppError::into_response`, `details.line` = rang 1-based dans
`lines` de la réponse) ; les avertissements (`VAT_AMOUNT_DEVIATION` si la TVA facturée s'écarte de base × taux de plus
d'un centime, `VAT_RATE_MISSING_AT_DATE`) vont dans `warnings`. **Rien n'est écrit** : aucune ligne, aucune entrée
d'audit ; la transaction se termine par `rollback` (ou par sa chute) — la création paresseuse des réglages exceptée, si
elle a lieu, qui se valide comme à la lecture des réglages (T0 tranche : `commit` si elle a inséré, sinon `rollback`).

Réponse `200` :

```json
{ "kind": "purchase", "date": "2026-03-10", "subject": true, "reason": null,
  "method": "effective", "amountMode": "gross", "pricesIncludeVat": true,
  "vatCodeId": 5, "codeSource": "account", "rate": "8.10", "vatSource": "invoiced",
  "lines": [
    { "accountId": 12, "debit": "100.00", "credit": "0.00", "vat": { "codeId": 5, "role": "base", "group": 1 }, "part": "base" },
    { "accountId": 1170, "debit": "8.15", "credit": "0.00", "vat": { "codeId": 5, "role": "tax", "group": 1 }, "part": "tax" },
    { "accountId": 34, "debit": "0.00", "credit": "108.15", "part": "counterparty" } ],
  "warnings": [ { "code": "VAT_AMOUNT_DEVIATION", "line": 2, "group": 1, "expected": "8.10", "found": "8.15" } ] }
```

`subject` / `reason` : le statut de la date (`reason` ∈ `not_registered`, `year_not_set`, `null`) ; `method` `null`
hors assujettissement ; `amountMode` `"net" | "gross" | null` ; `codeSource` ∈ `entered`, `account`, `equivalence`,
`null` ; `rate` `null` sans taux ; `vatSource` ∈ `invoiced`, `computed`, `null` ; `lines[]` reprend **la forme de la ligne
du `POST /journal-entries`** (`accountId`, `debit`, `credit`, `vat` omis sur une ligne sans TVA) plus `part`, que le
`POST` ignore — un client peut poster `lines` tel quel (test : la réponse, postée telle quelle avec une date et un
libellé, est enregistrée sans refus et sans avertissement quand la TVA est calculée). `warnings` est **omis** quand il est
vide (comme au `POST` de 81-4b). Montants par `kesh_core::types::format_two_decimals` (garde
`arrondi_centime_garde.rs`), jamais `{:.2}`.

**AC-4 — Refus.** Tous en `400`, rien n'est écrit, messages i18n (AC-6) :

| Code | Condition | `details` |
|---|---|---|
| `VALIDATION_ERROR` | `kind` hors liste, `date` absente ou mal formée (`dates_recues::borner`, années 1000-9999), `accountId` ou `counterpartyAccountId` absent, les deux comptes égaux, l'un des deux comptes est le compte de TVA désigné, `amount` absent, non décimal, plus de quatre décimales (`MAX_DECIMAL_SCALE`, `routes/limits.rs:28`) ou ≤ 0 **une fois arrondi au centime**, `invoicedVat` négatif ou mal formé | le champ nommé (patron des refus de forme existants) |
| `VAT_CODE_NOT_FOUND` | `vatCodeId` inconnu ou d'une autre société | (81-4b) |
| `VAT_ASSISTANT_CODE_REQUIRED` | méthode effective, aucun code saisi ni proposé | — |
| `VAT_ASSISTANT_CODE_KIND_MISMATCH` | genre du code incompatible avec `kind` (AC-2, règle 3) | `{ "expected": "purchase" \| "sale" }` |
| `VAT_ASSISTANT_NO_TAX_LINE` | `invoicedVat` posé alors qu'aucune ligne de TVA n'est possible | `{ "reason": "not_registered" \| "year_not_set" \| "method" \| "no_rate_category" }` |
| `VAT_ASSISTANT_RATE_MISSING` | TVA à calculer, aucun taux de la catégorie du code à la date | `{ "category": "…" }` |
| `VAT_ASSISTANT_VAT_NOT_BELOW_GROSS` | mode brut, TVA ≥ TTC | — |
| `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` | ligne de TVA à poser, compte de TVA non désigné ou de mauvais rôle | `{ "reason": "not_configured" \| "wrong_role" }` |
| refus de 81-4b (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`…) | rendus par `controler_lignes` sur les lignes proposées | ceux de 81-4b |

Le refus `RefusAssistant` de `kesh-core` devient `AppError` dans la route par **une** fonction à table (patron
`fx_db_refusal` / `vat_line_db_refusal`), sans variante `DbError` (la route n'est pas un dépôt). Un compte archivé ou
non imputable n'est **pas** refusé ici (lecture : c'est le `POST` qui le refusera, comme la proposition de 81-4b, AC-3).
Tests e2e (`crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs`, fichier neuf) : un test par code, isolation
entre deux sociétés (compte et code d'une autre société), Consultation `403`, clé d'API `read-write` admise.

**AC-5 — Comportement par réglage (tests e2e).** Montage par les dépôts de 81-1a (jeu suisse) et de 81-3 (inscription,
année) : achat effective **HT** (`prices_include_vat` faux) TVA calculée ; achat effective **TTC** TVA facturée égale
au calcul (aucun avertissement) et à un écart de 5 centimes (avertissement, ligne de TVA au montant facturé) ; achat à
50 % déductible (trois lignes de débit, la non déductible sans `vat`) ; vente effective HT et TTC ; vente exonérée (code
sans catégorie, deux lignes) ; TDFN (deux lignes, base TVA comprise, aucune ligne de TVA) ; non assujettie hors
inscription et année non réglée (`reason` distincts) ; une date de 2023 (taux 7,7) et de 2024 (8,1) ; code proposé par
**équivalence** (année TDFN, défaut effectif du compte) ; compte de TVA désigné de mauvais rôle. Chaque réponse
équilibrée, et postée telle quelle par `POST /api/v1/journal-entries` (sauf les refus) : enregistrée, contrôles de 81-4b
verts.

**AC-6 — Documentation, i18n, registres.**
- `docs/api-external.md` : la route dans le tableau des écritures (`:238`, colonne des écritures permises aux clés), un
  paragraphe « Assistant de TVA — `POST /journal-entries/vat-assistant` » à côté de « Saisir une écriture » (`:419`) :
  n'écrit rien, corps, réponse, `amountMode` selon la convention de l'année, TVA facturée prise telle quelle et
  avertie, scission, TDFN sans ligne de TVA, refus (tableau de l'AC-4), devises (montants abstraits, C-82-1-5) ;
  tableau des codes d'erreur complété des six codes `VAT_ASSISTANT_*` ; « *depuis la release de l'Epic 82* ». La
  phrase « l'assistant d'achat [n'est] pas contrôlé côté serveur » (`docs/api-external.md:685`) est corrigée (les
  factures fournisseur restent non contrôlées, TVA-5.5).
- Catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : un **bloc propre** à la story, clés
  `error-vat-assistant-code-required`, `-code-kind-mismatch`, `-no-tax-line-not-registered`, `-no-tax-line-year-not-set`,
  `-no-tax-line-method`, `-no-tax-line-no-rate-category`, `-rate-missing` (`$category`), `-vat-not-below-gross`,
  `-tax-account-not-configured`, `-tax-account-wrong-role` (dix clés par catalogue). Gardes : parité des quatre
  catalogues (`kesh-i18n/src/loader.rs`), G9 de `crates/kesh-api/tests/textes_coherents.rs` (repli Rust = valeur
  `fr-CH`), maillon 2 de `frontend/src/lib/shared/i18n-entrees-a-variables.test.ts` (mêmes variables dans les quatre
  locales) ; aucun site `i18nMsg` du frontend : `sitesTotal` ne bouge pas.
- Registres : `crates/kesh-api/tests/audit_route_registry.rs`, `LIB_ROUTES` (`:498`) gagne `("post",
  "journal_entries::vat_assistant", NoMatter("calcule une proposition de lignes sans persistance — aucune mutation (la
  création paresseuse des réglages de facturation exceptée, idempotente)"), SansEcritureAuJournal)` (patron `:705`) ;
  `admin_pat_denied_e2e.rs` : route hors du bloc admin, rien à ajouter (T0 le constate) ; `dates_recues_garde.rs` :
  `date` borné (AC-3) ; inventaire des écrivains de `journal_entry_lines` de l'Epic 88 (`journal_frozen_inventory.rs`,
  s'il est fusionné) : **non** concerné (aucune écriture), le dire au Dev Agent Record.
- Serveur MCP : la route **n'est pas** exposée (le serveur MCP ne passe aucune écriture ; une proposition d'écriture
  n'y a pas d'usage). Manuel : rien dans cette fille (82-1b documente l'écran ; le manuel d'administration ne change pas).

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [ ] **T0 — Relire au code les dépendances** : fusions de 81-4a et 81-4b dans la branche de l'epic constatées ; noms et
  signatures réels de `proposer_code`, `controler_lignes`, `scinder_tva`, `CodeLu`, `LigneACoder`, `RefusTva`,
  `AvertissementTva`, `vat_line_db_refusal`, du handler de `GET /vat-codes/proposal` et de sa lecture (à factoriser,
  AC-3) ; `find_for_category_at_date` et `accounts::find_by_id_in_company` génériques (sinon : l'ajout est à cette story,
  `kesh-db` touché, Change Log) ; `status_at_on` ; `get_or_create_default_in_tx` (et son effet sur la transaction) ;
  registres (`audit_route_registry.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs`). Écarts au Change Log, lignes
  lues citées.
- [ ] **T1 — `vat_from_gross`** (AC-1) : tests rouges, puis la fonction.
- [ ] **T2 — `proposer_lignes`** (AC-2) : tests unitaires et de propriété rouges, puis le module.
- [ ] **T3 — La route** (AC-3, AC-4, AC-5) : tests e2e rouges, puis le handler, la factorisation de la proposition, la
  table des refus, le montage dans `lib.rs`, les registres.
- [ ] **T4 — Documentation et i18n** (AC-6).
- [ ] **T5 — Gates** (consignes de la story) : `cargo fmt --check`, `clippy -D warnings` workspace ; nextest **complète**
  si T0 a touché `kesh-db`, sinon nextest des binaires touchés (`kesh-core`, `kesh-api`, i18n) ; gate frontend
  (non-régression, aucun fichier touché) ; E2E partiel `vat-purchase-assistant.spec.ts` et
  `journal-entries.spec.ts` au dernier commit de code. Ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code

- Montage : `/api/v1/journal-entries` `POST` et `/journal-entries/conversions` dans `comptable_routes`
  (`crates/kesh-api/src/lib.rs:697-707`) ; un `POST` d'aperçu qui n'écrit rien :
  `/fiscal-years/{id}/fx-revaluation/preview` (`lib.rs:1009-1011`), inscrit `NoMatter` au registre d'audit
  (`audit_route_registry.rs:705`) — patron de cette route.
- Arrondi : `line_vat_amount` (`crates/kesh-core/src/accounting/vat.rs:40-44`, `Money::round_to_centimes`, demi loin de
  zéro) ; l'écran l'imite en `vat-purchase.ts:40-45` (half-up sur des montants positifs ≡) — c'est ce calcul frontal que
  82-1b retire.
- Statut : `StatutTva` (`kesh-core/src/accounting/vat_settings.rs:456`), `statut_a_la_date` (`:469`),
  `ReglageAnnee.prices_include_vat` (`:264`) ; jusqu'ici, `prices_include_vat` « est enregistré mais ne gouverne encore
  aucun » calcul (fiche 81-3, ligne 55) : **cette story est la première à le lire** ; le manuel de 81-3 le décrit
  comme « prix saisis TVA comprise ».
- Dates reçues : `dates_recues::date` (`:43`), `borner` (`:55`).
- Réglages de facturation : `CompanyInvoiceSettings` (`entities/company_invoice_settings.rs:20-32`),
  `get_or_create_default_in_tx` (`repositories/company_invoice_settings.rs:250`).
- Décimales : `MAX_DECIMAL_SCALE` = 4 (`routes/limits.rs:28`).

### Pièges

- **Ne pas recalculer la TVA facturée** (#396 c, conception § 1.3, risque 9) : posée, elle est prise telle quelle ;
  l'écart s'avertit par `controler_lignes`, jamais ne se corrige.
- **Le genre du compte n'est pas contrôlé ici** au-delà de 81-4b (un code de vente au débit d'une charge est le rang 8
  de 81-4b, rendu par `controler_lignes`) : ne pas dupliquer ses contrôles dans `proposer_lignes`.
- **Une seule source de l'ordre de proposition** : `proposer_code` (81-4b) ; la route n'en écrit pas une seconde.
- **Le jour** : la date du corps, jamais `state.horloge` (`date_du_jour_garde.rs`).
- **Compte de TVA par le rôle**, jamais par le numéro (1170/1171 et 2200/2201 : l'impôt anticipé n'est pas la TVA,
  Story 18-1 ; 81-4b, Pièges).
- **Propagation** : après tout correctif de revue, greper le symptôme (`VAT_ASSISTANT_`, `vat_assistant`,
  `vat-assistant`, `amountMode`) sur code, fiche, `docs/api-external.md` et les quatre catalogues.

### Project Structure Notes

Neufs : `crates/kesh-core/src/accounting/vat_assistant.rs`, `crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs`.
Modifiés : `kesh-core/src/accounting/{vat.rs,mod.rs}`, `kesh-api/src/routes/journal_entries.rs` (handler, et
factorisation de la proposition avec `routes/vat_codes.rs`), `kesh-api/src/lib.rs`, `kesh-api/src/errors.rs` (table des
refus), `kesh-api/tests/audit_route_registry.rs`, les quatre `messages.ftl`, `docs/api-external.md`. Aucune migration,
aucun fichier du frontend, aucun PDF.

### References

- Conception (hors dépôt) § 0 (principes 4, 6), § 1.3, § 1.4, § 3.1, § 9.2 (TVA-2), § 11 (risque 9), § 12 (TVA-2.1).
- Fiches : mère `82-1-assistant-tva-serveur.md` ; `81-4b-ligne-codee-controles.md` (AC-2 à AC-5) ;
  `81-4a-ligne-codee-schema.md` ; `81-3-reglages-tva-par-annee.md` (AC-9).
- `CLAUDE.md` : *Review Iteration Rule*, *Règle de splitting préventif*, *Migration breaking policy* (aucune migration),
  *Recompter ses propres comptes rendus*.

### Multi-société, RBAC, audit

Tout se lit par `company_id` de la session ou de la clé (comptes, code, taux, réglages) ; compte ou code d'une autre
société : `404` / `400 VAT_CODE_NOT_FOUND`. Administrateur et Comptable (Consultation `403`). Aucun audit (rien
n'est écrit ; l'écriture enregistrée ensuite est auditée par le `POST`).

## Notes de version

- **API** : `POST /api/v1/journal-entries/vat-assistant` propose, sans rien enregistrer, les lignes codées d'un achat ou
  d'une vente (base, TVA facturée ou calculée, part non déductible, contrepartie) selon le réglage TVA de la date ;
  `lines` se poste telle quelle par `POST /api/v1/journal-entries`. Ajout, sans rupture.

## Choix autonomes et questions produit

Ceux de la mère (C-82-1-1 à C-82-1-7, Q-82-1-1 à Q-82-1-3). Propres à cette fille :

- **C-82-1a-1 — La proposition sans code saisi se factorise avec `GET /vat-codes/proposal`.** *Retenu* : une fonction
  de route partagée (lecture compte, défaut, équivalences, statut ; appel `proposer_code`). *Alternative* : appeler la
  route de lecture depuis l'écran puis passer `vatCodeId` (deux allers-retours, et un client d'API devrait le savoir).
  *Réversible* : oui.
- **C-82-1a-2 — `part` dans les lignes rendues.** *Retenu* : un champ informatif (`base`, `tax`, `nonDeductible`,
  `counterparty`) que le `POST` ignore ; l'écran en tire la conversion en devise (la ligne `tax` reste en CHF) et le
  libellé. *Alternative* : le déduire de `vat.role` et de l'ordre (fragile pour la part non déductible, sans `vat`).
  *Réversible* : oui.
- **C-82-1a-3 — Montants arrondis au centime à l'entrée.** *Retenu* : `amount` et `invoicedVat` admis à quatre
  décimales (comme les lignes) et arrondis au centime avant le calcul (comportement de l'assistant d'aujourd'hui,
  `vat-purchase.ts:48-50`, `:86`) ; refus si `amount` s'arrondit à 0. *Alternative* : refuser plus de deux décimales
  (contrat plus strict que le formulaire). *Réversible* : oui.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (`bmad-create-story`, non interactif), fille de 82-1 (découpée à sa création, C-82-1-8).
  Trois modules (quatre si T0 constate une lecture manquante dans `kesh-db`). Dépend de 81-4a et 81-4b, non fusionnées
  au 2026-12-05 : T0 relit leurs noms réels. Choix C-82-1a-1 à C-82-1a-3.
