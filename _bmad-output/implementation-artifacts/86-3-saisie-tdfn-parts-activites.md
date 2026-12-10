# Story 86-3 — Saisie en TDFN et parts des activités

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête 403b05fe3 ; le code de `crates/`, `frontend/` et `docs/` y est celui de 75f6a73c5 : Epics 81, 82, la partie
« gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b, l'Epic 84 de 84-1 à 84-5). Fiches sœurs lues : aucune (86-1, 86-2,
86-4, 86-5a, 86-5b, 86-6, 86-7, 86-8 n'existaient pas à l'écriture) ; ce que cette story attend de chacune est à la
section « Dépendances », qui se recontrôle à la validation et à l'étape 0 (T0). Epic 85 lu en lecture seule : fiche
d'epic `epic-85-documents-codes.md` et fiches 85-1 à 85-4a. Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti qui décompte au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire**,
je veux que Kesh me **propose le code d'activité** quand je saisis une vente d'une année réglée dans ces méthodes,
m'**avertisse** quand l'activité de la ligne n'a pas de taux net pour l'année, et me montre la **part de chaque
activité** dans mon chiffre d'affaires imposable de l'année avec les avertissements des **10 %** et de la
**caducité** d'un taux propre,
afin de saisir mes ventes TVA comprise sans ligne de TVA, sans oublier un taux, et de savoir à temps quand demander
un taux propre à l'AFC ou quand le mien devient caduc (art. 86 al. 1 et 4 OTVA).

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-3** du découpage du kickoff
  (C-0-5). Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, ligne 86-3.
- **Serveur et écran** dans la même story (petite story, découpage du kickoff) ; modules : § « Modules et taille ».
- **Aucune migration** (celle de l'epic est 86-1).
- **Contrat de l'API** : **ajouts seulement** — une route de lecture (`GET /api/v1/vat-activities/shares?year=`),
  deux codes d'avertissement neufs dans `warnings` / `vatWarnings` des écritures (`VAT_NET_RATE_MISSING`,
  `VAT_NET_RATE_METHOD_MISMATCH`), deux codes d'avertissement neufs dans la réponse de la route neuve
  (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`). Aucun refus neuf, aucun refus retiré.
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 1.3** (ordre de proposition) : « d'abord le code saisi, puis le code de l'article (documents), puis
  le défaut du compte. Si ce défaut n'est pas valide pour la méthode en vigueur à la date de la ligne, Kesh propose son
  équivalent pour cette méthode. À défaut, aucun code n'est proposé. » Contrôles qui **refusent** : « un code inactif,
  ou non valide pour la méthode en vigueur ; … en TDFN ou en taux forfaitaire, toute ligne de TVA (§ 1.4) ; … ».
- **Conception § 1.1** : « Au passage de l'effective à la TDFN, “vente au taux normal” a pour équivalent “vente,
  activité 1”. La proposition d'un code (§ 1.3) traverse ainsi un changement de méthode sans dater les défauts des
  comptes. » `activity_id` : « en TDFN et en taux forfaitaire, l'activité dont le taux net s'applique ».
- **Conception § 1.4** : « Un taux propre est exigé pour toute activité qui dépasse 10 % du chiffre d'affaires
  imposable (art. 86 al. 1 OTVA). Un taux devient caduc au début de la quatrième période sous ce seuil (art. 86 al. 4
  OTVA). Kesh calcule la part de chaque activité et **avertit** dans ces deux cas. » « À la saisie : la ligne de vente
  porte un code d'activité, en rôle `base`, pour le montant **TVA comprise**. Elle n'a **aucune ligne de TVA**. »
- **Conception § 0, principe 5** : « Kesh refuse l'impossible, avertit sur le discutable, et écrit l'avertissement à
  l'audit. » Principe 6 : « Un appariement propose, il ne crée jamais. »
- **Conception § 8, point 2** : le recodage liste les lignes sans code et le code proposé « en tenant compte des
  équivalences de méthode ».
- **Conception § 3.1** (« En TDFN et en taux forfaitaire ») : 200 = chiffre d'affaires **TVA comprise** ; chiffres par
  activité = base TVA comprise × taux net de l'année (calcul de 86-5a, non de cette story).
- **Addendum du 2026-12-05** : « en TDFN, filtre `CH` ».
- **Droit** (`droit-tva.md` § 1.1) : « un taux propre est exigé pour chaque activité qui dépasse **10 %** du chiffre
  d'affaires imposable (art. 86 al. 1 OTVA) ; un taux reste valable trois périodes sous ce seuil, puis il “devient
  caduque au début de la quatrième période fiscale” (art. 86 al. 4 OTVA). » § 3.1 : la période fiscale est l'année
  civile. § 11 : l'état 2026 de l'OTVA est **à confirmer** — d'où les constantes nommées de `kesh_vat::droit` (C-0-6).
- **Fichier d'epic, principes 2 à 4** et **noms partagés** : avertissements `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`
  (part de l'année au-delà du seuil, taux non propre), `VAT_NET_RATE_LAPSED` (taux propre sous le seuil trois périodes
  de suite), `VAT_NET_RATE_MISSING` (ligne d'activité sans taux net pour son année ; bloquant au formulaire — 86-5a —,
  avertissement à la saisie), `VAT_NET_RATE_METHOD_MISMATCH` (taux net d'une autre méthode que celle de l'année) ;
  route `GET /api/v1/vat-activities/shares?year=` ; constantes `SEUIL_PART_ACTIVITE_PCT` (10) et
  `PERIODES_AVANT_CADUCITE` (3). **C-0-8** : `own_rate` dit si le taux de l'année est le taux propre de l'activité.
- **Q-0-2** : une diminution de la contre-prestation en TDFN se code avec le code d'activité de la vente, au débit, et
  réduit le chiffre de l'activité.

## Contexte au code (relevé à 403b05fe3)

### État du code lu — ce qui existe déjà et que la story **ne refait pas**

| Besoin de la story | Où c'est déjà fait | Ce que la story fait |
|---|---|---|
| (a) Proposition : saisi → (article) → défaut du compte → équivalent pour la méthode de l'année | `crates/kesh-core/src/accounting/vat_lines.rs:247` `proposer_code` (rang « équivalence » : l. 276-288, `SourceProposition::Equivalence`, l. 172) ; lecture `crates/kesh-db/src/repositories/vat_lines.rs:249` `proposer_code_du_defaut` ; route `GET /api/v1/vat-codes/proposal` (`crates/kesh-api/src/routes/vat_codes.rs:556`), `source = "equivalence"` ; tests `vat_lines_tests.rs:237-251` (équivalent en TDFN) | **rien de neuf au calcul** (DRY) ; un test garde le cas d'un **code d'activité** équivalent (AC-1) |
| (a) Proposition visible à l'écran | `frontend/src/lib/features/vat-codes/vat-code-select.ts:296` : « Selon compte, équivalent pour la méthode : <libellé> » (clé `vat-codes-select-by-equivalence`) | un test Vitest et l'E2E gardent le cas d'un code d'activité (AC-2) |
| (b) Aucune ligne de TVA d'un code `CH` en TDFN / forfaitaire | `vat_lines.rs:552-559`, rang 5, `CodeRefusTva::TaxLineNotAllowed` (`VAT_TAX_LINE_NOT_ALLOWED`) | **rien** ; un test e2e le garde avec un code d'activité (AC-3) |
| (b) Code d'activité dans une année en effective | `vat_lines.rs:548-549`, rang 4, `NotValidForMethod` (`VAT_CODE_NOT_VALID_FOR_METHOD`) : un code d'activité n'est valide que pour `net_tax_rate` / `flat_rate` (règle `valider_code` de 86-1) | **rien** ; un test e2e le garde (AC-3) |
| (b) Rôle `base` | rôles différés refusés à la forme (`crates/kesh-api/src/routes/journal_entries.rs:998`, `VatRoleDeferredNotSupported`) jusqu'à TVA-7 ; aucun refus d'une ligne `base` seule | **rien** |
| (b) Montant TVA comprise | non contrôlable (la ligne `base` porte le montant saisi) ; l'assistant le pose déjà : `vat_assistant.rs`, règle 2 ; `planifier_codage` → `BaseSeule` hors effective (`vat_lines.rs:1004-1010`) ; manuel `ecritures-comptables.tex:191-194` | **rien** (C-3-14) |
| (b) Acquisitions et corrections 415 en rôle `base` en TDFN | jeu suisse : `APSETRM*`, `APSETRI*`, `COR`, `CORRED` valides pour les trois méthodes (`crates/kesh-core/src/accounting/vat_codes.rs:556-590`, `662-679`) ; leur ligne `base` seule passe les rangs 1 à 10 (la ligne `tax` est refusée au rang 5) ; aucun avertissement base × taux hors effective sans ligne de TVA (`vat_lines.rs:629-636`) | **rien au contrôle** ; un test e2e garde l'admission (AC-3) ; le comptage est à 86-5a (Q-3-2) |
| (b) Avertissements d'une écriture : forme JSON, audit | `vat_lines.rs:395-431` (`CodeAvertissementTva`, `AvertissementTva`) ; `kesh-db/src/repositories/vat_lines.rs:306-332` (`avertissement_json`) ; audit `vatWarnings` à la racine (`kesh-db/src/repositories/journal_entries.rs:1133-1149`, `with_vat_warnings`) ; écran `frontend/src/lib/features/journal-entries/vat-entry-warnings.ts:20-23` | **deux variantes neuves**, partout où les deux existantes passent (AC-4 à AC-7) |
| (d) Recodage en TDFN par l'équivalence | `kesh-db/src/repositories/vat_recoding.rs:286-307` (équivalences lues), `:773`, `:1025` (`core_vat_lines::proposer_code`) ; e2e `crates/kesh-api/tests/vat_recoding_e2e.rs:841` `proposition_par_equivalence_en_tdfn` (code TDFN « ordinaire ») ; une écriture qui porte une ligne sur un compte de TVA en TDFN est retenue (`vat_recoding.rs:186`, `NetRateVatLine`) | **rien de neuf** ; un test e2e garde le cas d'un **code d'activité** (AC-8) |
| (c) Lecture des lignes codées suisses d'un intervalle | `kesh-db/src/repositories/vat_form.rs:59` `lignes_codees_suisses` (rôles `base`, `tax`, filtre `CH`, codes inactifs compris) ; `:171` `codes_des_lignes` | **réemployées** par la lecture des parts (AC-10) |
| (c) Période « provisoire » | `crates/kesh-core/src/accounting/vat_form.rs:319` `est_provisoire(fin, aujourd_hui)` ; jour de Zurich par `lecture.aujourd_hui()` (`crates/kesh-api/src/services/formulaire_tva.rs:250`) | **réemployés** (AC-11) |
| (c) Année d'un paramètre | `crates/kesh-api/src/routes/vat_settings.rs:321` `annee_du_chemin` (1000 à 9999, `400 VALIDATION_ERROR` nommant `year`) | **réemployée** pour `?year=` (AC-11) |
| (c) Constantes de droit | module `kesh_vat::droit` : **posé par 86-1** (C-0-6) ; `kesh-core` dépend déjà de `kesh-vat` (`crates/kesh-core/Cargo.toml:16`) | lues, **sans second littéral** (AC-9) |

### Ce qui manque (le travail de la story)

1. Les avertissements de **saisie** `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` (aucun taux net n'est lu
   aujourd'hui à la saisie : `controler_tva_in_tx`, `kesh-db/src/repositories/vat_lines.rs:176-212`, lit le réglage,
   les codes et les taux légaux, rien d'autre).
2. Le **calcul pur des parts** et des deux avertissements annuels (aucun module ne le fait ; `grep -rn "SHARE\|part_activ"
   crates/` ne rend rien).
3. La **route** `GET /api/v1/vat-activities/shares?year=`, et son **panneau** à l'écran des activités (86-2).
4. Les **textes** (quatre locales), le **manuel**, `docs/api-external.md`, et les tests de garde des cas existants.

### Appelants de `controler_lignes` (inventaire, `grep -rn "controler_tva_in_tx\|vat_lines::controler_lignes" crates`)

| Site | Passe par `controler_tva_in_tx` ? | Reçoit les avertissements neufs ? |
|---|---|---|
| `kesh-db/src/repositories/journal_entries.rs:938` (création, via `vat_lines::controler_lignes`) | oui | **oui** (AC-5) |
| `kesh-db/src/repositories/journal_entries.rs:2916` (modification) | oui | **oui** (AC-5) |
| `kesh-db/src/repositories/line_attributes.rs:711` (geste « attributs de ligne ») | oui | **oui** (AC-5) |
| `crates/kesh-api/src/routes/journal_entries.rs:1626` (assistant de TVA, cœur appelé directement) | non | **oui**, par un appel explicite (AC-6) |
| `kesh-db/src/repositories/vat_recoding.rs:811`, `:1134` (recodage, `check` et application, cœur appelé directement) | non | **non** (C-3-2 : angle mort assumé, écrit au manuel) |

Les documents (factures, avoirs, soldes, factures fournisseur ; 86-4) écrivent leurs écritures par la création de
`journal_entries` : ils reçoivent les avertissements neufs dans leur audit sans geste de cette story.

## Critères d'acceptation

### A. Proposition et contrôles de la ligne d'activité (garde de l'existant)

**AC-1 — La proposition par équivalence rend le code d'activité.** Société assujettie, année réglée en
`net_tax_rate` (puis en `flat_rate`, société `Association`) ; un compte de produit dont le défaut est un code de vente
`effective` seulement (genre `sale`, catégorie `normal`) portant l'équivalence `net_tax_rate` (resp. `flat_rate`) vers
un code d'activité actif : `GET /api/v1/vat-codes/proposal?accountId=…&date=<date de l'année>` rend `200`
`{ vatCodeId: <code d'activité>, source: "equivalence", method: "net_tax_rate" }`. Même compte, date d'une année en
`effective` : `{ vatCodeId: <défaut>, source: "account", method: "effective" }`. Équivalent désactivé : `vatCodeId:
null`. **Aucun changement de code de production** ; test e2e neuf dans `crates/kesh-api/tests/journal_entries_vat_e2e.rs`
(`proposition_code_d_activite_par_equivalence`), qui crée le code d'activité et l'équivalence **par les routes de
86-1**.

**AC-2 — La proposition se voit au formulaire d'écriture.** Le champ de code d'une ligne au compte ci-dessus, date
en TDFN, affiche « Selon compte, équivalent pour la méthode : <libellé du code d'activité> » (`texteDeValeur`,
`vat-code-select.ts:276`). Test Vitest neuf dans `vat-code-select.test.ts` (code d'activité, méthode `net_tax_rate`) ;
l'E2E de l'AC-17 le constate à l'écran. Aucun changement de code de production attendu ; si le code d'activité est
marqué « (hors méthode) » à tort par `etatDuCode`, c'est un défaut à corriger ici.

**AC-3 — Les contrôles existants tiennent avec un code d'activité.** Tests e2e neufs (`journal_entries_vat_e2e.rs`),
chacun avec un code d'activité créé par 86-1 :

1. année en TDFN, ligne `base` au crédit d'un produit, code d'activité, aucune ligne de TVA : `201` ;
2. même écriture avec une ligne `tax` du même code sur le compte de TVA due : `400 VAT_TAX_LINE_NOT_ALLOWED` ;
3. code d'activité sur une ligne d'une année en `effective` : `400 VAT_CODE_NOT_VALID_FOR_METHOD` ;
4. année en TDFN, ligne `base` d'un code `acquisition` (jeu suisse, valide pour les trois méthodes) au débit d'une
   charge, sans ligne de TVA : `201` ; puis la même avec une ligne `tax` : `400 VAT_TAX_LINE_NOT_ALLOWED` ;
5. année en TDFN, ligne `base` d'un code `correction` à chiffre 415 sans ligne de TVA : `201` ;
6. diminution (Q-0-2) : code d'activité **au débit** d'un compte de produit : `201` (le rang 8 ne vise qu'un compte de
   charge, `vat_lines.rs:596`).

### B. Les avertissements de saisie

**AC-4 — Règle pure (`kesh-core`).** Une fonction pure neuve dans `crates/kesh-core/src/accounting/vat_lines.rs`
(après `controler_lignes`) :

```rust
/// Le taux net d'une activité pour une année, tel que la saisie le lit (`vat_net_rates`, 86-1).
pub struct TauxNetLu { pub method: VatMethod, pub own_rate: bool }

/// Story 86-3 (AC-4) — les avertissements de taux net d'une écriture codée.
pub fn avertissements_taux_net(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    activite_du_code: &HashMap<i64, i64>,           // code_id → activity_id (codes d'activité seulement)
    taux_nets: &HashMap<i64, TauxNetLu>,            // activity_id → taux net de l'année de la date
) -> Vec<AvertissementTva>
```

- Rien si le statut n'est pas `Assujetti` ou si la méthode de l'année n'est ni `NetTaxRate` ni `FlatRate`.
- Sinon, **par groupe** (numéro croissant) dont le code est un code d'activité et qui porte au moins une ligne de rôle
  `base` : si `taux_nets` n'a pas l'activité → `VAT_NET_RATE_MISSING` ; si elle y est avec une `method` différente de
  celle de l'année → `VAT_NET_RATE_METHOD_MISMATCH`. Un avertissement par groupe, rang = **première ligne `base`** du
  groupe (C-3-3).
- Variantes neuves de `CodeAvertissementTva` : `NetRateMissing` (`"VAT_NET_RATE_MISSING"`), `NetRateMethodMismatch`
  (`"VAT_NET_RATE_METHOD_MISMATCH"`). Champs neufs de `AvertissementTva` : `activite: Option<i64>` (l'activité),
  `annee: Option<i32>` (l'année de la date), `methode_du_taux: Option<VatMethod>` (pour le second). Les sites qui
  construisent `AvertissementTva` aujourd'hui posent `None` (inventaire au Change Log, par
  `grep -rn "AvertissementTva {" crates`).
- La fonction ne lit **aucun nom de code** : seulement `activite_du_code` et la méthode (règle « générique »).
- Si 86-1 a ajouté `activity_id` à `CodeLu`, `activite_du_code` se construit depuis `CodeLu` et le paramètre reste
  (C-3-1).

Tests unitaires (dans `vat_lines_tests.rs`, tests d'abord) : TDFN sans taux → un `MISSING` au rang de la première base ;
taux `flat_rate` en année TDFN → `METHOD_MISMATCH` ; taux présent, bonne méthode → rien ; méthode effective → rien
(même avec un taux absent) ; non assujetti → rien ; code non d'activité → rien ; deux bases du même groupe → un seul
avertissement ; deux groupes de deux activités sans taux → deux avertissements, dans l'ordre des groupes ; groupe de la
seule ligne `tax` d'un code étranger (admise en TDFN, `vat_lines.rs:552-556`) → rien (pas de ligne `base` d'activité).

**AC-5 — Dans la transaction de l'écriture (`kesh-db`).** `controler_tva_in_tx`
(`kesh-db/src/repositories/vat_lines.rs:176`) : après `core_vat_lines::controler_lignes` **réussi**, si le statut est
assujetti en `net_tax_rate` ou `flat_rate`, lire l'activité des codes lus (`VatCode.activity_id`, 86-1) et, s'il y a
au moins un code d'activité, les taux nets de ces activités pour **l'année civile de la date**, par la fonction de
dépôt de 86-1 (lecture non verrouillante, dans la transaction) ; puis ajouter `avertissements_taux_net(…)` **après**
les avertissements base × taux. **Aucune lecture neuve** hors de ce cas (une écriture d'une année en effective ne lit
rien de plus : test qui le garde par le compte des requêtes n'est pas exigé ; la condition est écrite et une mutation
la vise, § Mutations). Effets, sans autre geste :

- `POST` et `PUT /api/v1/journal-entries` rendent les avertissements neufs dans `warnings` ;
- l'audit de l'écriture porte `vatWarnings` (principe 5 ; `with_vat_warnings` inchangé) ;
- le geste « attributs de ligne » (`line_attributes.rs:711`) les rend de même.

Tests e2e (`journal_entries_vat_e2e.rs`) : écriture TDFN, code d'activité, aucun taux net → `201` avec
`warnings: [{ code: "VAT_NET_RATE_MISSING", line: 1, group: 1, activityId, year }]` et l'entrée d'audit
`journal_entry.created` porte la même clé `vatWarnings` ; après `PUT /vat-activities/{id}/net-rates/{year}` (86-1),
la même écriture modifiée → aucun avertissement ; taux posé en `flat_rate` sur une année TDFN (si 86-1 l'admet ; sinon
le test se fait au niveau `kesh-db` par insertion directe) → `VAT_NET_RATE_METHOD_MISMATCH` avec `rateMethod`.

**AC-6 — À l'assistant de TVA.** `POST /api/v1/journal-entries/vat-assistant`
(`crates/kesh-api/src/routes/journal_entries.rs:1626`) : en TDFN ou au taux forfaitaire, les lignes proposées par
l'assistant reçoivent les mêmes avertissements (`warnings`), par une **seule** fonction de dépôt partagée avec l'AC-5
(par exemple `vat_lines::avertissements_taux_net_in_tx(tx, company_id, date, &statut, &lignes, &codes_vat)`) — jamais
une seconde lecture des taux nets écrite à côté. Test e2e dans `journal_entries_vat_assistant_e2e.rs`.

**AC-7 — Forme JSON.** `avertissement_json` (`kesh-db/src/repositories/vat_lines.rs:306`) :

- `{ "code": "VAT_NET_RATE_MISSING", "line", "group", "activityId", "year" }` ;
- `{ "code": "VAT_NET_RATE_METHOD_MISMATCH", "line", "group", "activityId", "year", "rateMethod" }`
  (`rateMethod` = `net_tax_rate` ou `flat_rate`).

Le `match` reste **exhaustif** (pas de bras `_`), pour qu'une variante future force sa forme. Test unitaire de la
forme exacte.

### C. Les parts des activités

**AC-8 — Le recodage en TDFN propose le code d'activité.** Test e2e neuf dans `crates/kesh-api/tests/vat_recoding_e2e.rs`
(`recodage_propose_le_code_d_activite_en_tdfn`), sur le modèle de `proposition_par_equivalence_en_tdfn` (`:841`) mais
avec un code d'activité créé par 86-1 : la liste rend `{ vatCodeId: <code d'activité>, source: "equivalence" }` et
l'application pose le code en rôle `base`, sans ligne de TVA. Aucun changement de code de production.

**AC-9 — Calcul pur (`kesh-core`).** Module neuf `crates/kesh-core/src/accounting/vat_activity_shares.rs` (déclaré dans
`accounting/mod.rs`), sans I/O :

```rust
pub struct LigneDActivite { pub activity_id: i64, pub annee: i32, pub debit: Decimal, pub credit: Decimal }
pub struct AnneeDActivites { pub annee: i32, pub methode: Option<VatMethod> }      // None = année non réglée
pub struct TauxDeLAnnee { pub activity_id: i64, pub method: VatMethod, pub own_rate: bool }

pub struct PartDActivite {
    pub activity_id: i64,
    pub chiffre: Decimal,              // Σ (crédit − débit), TVA comprise, année demandée
    pub part_pct: Option<Decimal>,     // arrondie à deux décimales pour l'affichage ; None si total ≤ 0
    pub taux: Option<TauxDeLAnnee>,
}
pub enum AvertissementDePart {
    AuDelaDuSeuil { activity_id: i64 },                          // VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD
    TauxCaduc { activity_id: i64, caduc_des: i32 },              // VAT_NET_RATE_LAPSED
}
pub struct PartsDeLAnnee { pub annee: i32, pub total: Decimal, pub parts: Vec<PartDActivite>,
                           pub avertissements: Vec<AvertissementDePart> }

pub fn calculer_parts(
    annee: i32,
    annees: &[AnneeDActivites],        // l'année demandée et les PERIODES_AVANT_CADUCITE années qui la précèdent
    lignes: &[LigneDActivite],         // lignes `base` des codes d'activité de ces années
    taux: &[TauxDeLAnnee],             // taux nets de l'année demandée
    activites: &[i64],                 // activités à lister même sans chiffre (actives, ou portant un taux de l'année)
) -> PartsDeLAnnee
```

Règles (chacune testée) :

1. **Chiffre d'une activité, d'une année** = Σ (crédit − débit) de ses lignes `base` de l'année : une diminution au
   débit le réduit (Q-0-2) ; une contre-passation l'annule (ses lignes sont comptées comme les autres). **Total** = Σ
   des chiffres de toutes les activités de l'année (C-3-4, Q-3-1).
2. **Part** = chiffre / total ; **comparaisons sur les valeurs exactes**, jamais sur la part arrondie :
   « au-delà du seuil » ⇔ `chiffre × 100 > seuil × total` (strict, « dépasse », art. 86 al. 1) ; « sous le seuil » ⇔
   la négation (`≤`) (C-3-5). Total ≤ 0 : `part_pct = None`, aucune activité n'est au-delà ni sous le seuil pour
   cette année.
3. **`AuDelaDuSeuil`** : année demandée en `NetTaxRate` ou `FlatRate`, activité au-delà du seuil, et son taux de
   l'année absent **ou** `own_rate = false` (C-0-8, Q-3-4).
4. **`TauxCaduc`** (art. 86 al. 4 ; C-3-6), avec `N = PERIODES_AVANT_CADUCITE`, seulement si le taux de l'année
   demandée `Y` existe avec `own_rate = true` :
   - **caduc depuis `Y`** (`caduc_des = Y`) si les `N` années `Y−N … Y−1` sont **toutes** « sous le seuil » pour
     l'activité ;
   - sinon **caduc au début de `Y+1`** (`caduc_des = Y+1`) si les `N` années `Y−N+1 … Y` le sont toutes.
   - Une année **compte** dans la chaîne seulement si sa méthode est `NetTaxRate` ou `FlatRate` et son total est
     positif ; une année hors de ces méthodes, non réglée ou sans chiffre **rompt** la chaîne (aucun avertissement).
     Une activité sans ligne dans une année qui compte y est à 0 %, donc sous le seuil.
5. **Seuil et `N` lus de `kesh_vat::droit`** (`SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE`), par une
   conversion unique dans le module (si 86-1 tient le seuil en centièmes de pour-cent, `Decimal::new(v, 2)`) ; **aucun
   littéral `10` ni `3`** de ces sens dans le module ni dans ses appelants. Un test vérifie l'égalité de la
   conversion avec la constante, non avec un littéral.
6. **Ordre** : parts par numéro d'activité croissant (l'appelant passe l'ordre ; le calcul le conserve) ;
   avertissements par activité, puis `AuDelaDuSeuil` avant `TauxCaduc`.
7. Règle **générique** : ni nom de code, ni numéro d'activité, ni méthode écrits en dur hors des deux variantes
   `NetTaxRate` / `FlatRate`.

Tests (tests d'abord, fichier `vat_activity_shares_tests.rs` par `#[path]`, comme `vat_lines_tests.rs`) : deux
activités 95/5 → parts, aucun avertissement si la seconde a un taux non propre ; 89/11 avec taux non propre → au-delà
du seuil ; **exactement 10,00 %** → pas au-delà (borne) ; 10,004 % (part arrondie 10,00) → au-delà (comparaison
exacte) ; taux absent au-delà du seuil → avertissement ; année en effective → aucun avertissement ; diminution qui
fait passer sous le seuil ; total nul ou négatif → `None`, rien ; caducité : trois années précédentes sous le seuil →
`caduc_des = Y` ; deux précédentes et l'année demandée → `Y+1` ; une année effective au milieu → rien ; une année
au-dessus au milieu → rien ; taux non propre → jamais `TauxCaduc` ; activité inactive avec chiffre → listée.

**AC-10 — Lecture (`kesh-db`).** Une fonction de dépôt neuve, dans le dépôt des activités de 86-1 (ou, s'il n'y en a
pas, `crates/kesh-db/src/repositories/vat_activity_shares.rs`) : `lire_parts(conn, company_id, annee, aujourd_hui)`
qui lit **sur une seule connexion d'instantané** (comme `formulaire_tva`, `services/formulaire_tva.rs:15-23`) :

- les réglages des années `Y−N … Y` (`vat_settings::load_for_company` ou l'accès par année existant) ;
- les lignes par **`vat_form::lignes_codees_suisses`** du 1.1.`Y−N` au 31.12.`Y` (filtre `CH` déjà dans la requête)
  et leurs codes par **`vat_form::codes_des_lignes`** ; ne retenir que les lignes de rôle `base` dont le code porte une
  `activity_id` — **aucune requête neuve sur `journal_entry_lines`** ;
- les taux nets de l'année `Y` de la société et les activités de la société (dépôt de 86-1) ;

puis appelle `calculer_parts`. Test d'intégration `kesh-db` (`crates/kesh-db/tests/vat_activity_shares_repository.rs`)
sur une base éphémère : lignes de deux sociétés (l'autre société n'entre pas), une ligne d'un code non d'activité
(n'entre pas), une ligne datée de `Y−N−1` (n'entre pas), une contre-passation (s'annule).

**AC-11 — Route `GET /api/v1/vat-activities/shares?year=AAAA`** (`crates/kesh-api/src/routes/`, fichier de 86-1
`vat_activities.rs` ou fichier neuf `vat_activity_shares.rs`) :

- **Tout rôle authentifié, clés d'API comprises, lecture seule**, montée avec les lectures de TVA
  (`crates/kesh-api/src/lib.rs:1455-1500`) ; **aucun outil MCP** (la liste des routes exposées au serveur MCP ne
  change pas ; vérifié à l'étape 0) ; société de l'appelant seulement (`current_user.company_id`).
- `year` **requis** : absent, vide ou hors 1000 à 9999 → `400 VALIDATION_ERROR` nommant `year`, par
  `annee_du_chemin` (`vat_settings.rs:321`) ; aucun autre paramètre lu.
- **Coexistence avec `/api/v1/vat-activities/{id}`** (86-1) : le segment statique `shares` ne doit jamais être lu
  comme un identifiant ; un test e2e appelle les deux.
- Réponse `200` pour **toute** année (C-3-9) :

```json
{
  "year": 2026,
  "method": "net_tax_rate",          // effective | net_tax_rate | flat_rate | null (année non réglée)
  "provisional": true,                // est_provisoire(31.12.year, jour de Zurich)
  "thresholdPct": "10.00",
  "periodsBeforeLapse": 3,
  "total": "125000.00",
  "activities": [
    { "activityId": 7, "activityNumber": "12345", "label": "…", "active": true,
      "turnover": "112500.00", "sharePct": "90.00",
      "netRate": { "rate": "6.20", "method": "net_tax_rate", "ownRate": true } }
  ],
  "warnings": [
    { "code": "VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD", "activityId": 8 },
    { "code": "VAT_NET_RATE_LAPSED", "activityId": 9, "lapsedFrom": 2027 }
  ]
}
```

  Montants et parts en chaînes à deux décimales (`format_two_decimals`), `sharePct: null` quand le total n'est pas
  positif, `netRate: null` sans taux de l'année. En effective, `activities` ne liste que les activités demandées par la
  règle 9 de l'AC-9 (sans chiffre, un code d'activité y étant refusé) et `warnings` est vide.
- **Aucune écriture, aucune entrée d'audit** (lecture ; C-3-12).
- Tests e2e (`crates/kesh-api/tests/vat_activity_shares_e2e.rs`) : forme exacte ; `year` manquant, `abc`, `999`,
  `10000` → `400` nommant `year` ; société B ne voit rien de A ; rôle Consultation → `200` ; clé d'API → `200` ;
  sans authentification → `401` ; année en effective → `200`, `warnings: []` ; parts 89/11 avec taux non propre →
  avertissement ; caducité depuis l'année demandée.

**AC-12 — Panneau à l'écran des activités.** Sur l'écran *Paramètres → TVA → Activités* de 86-2, à l'emplacement que
86-2 réserve (§ Dépendances), un panneau **« Parts du chiffre d'affaires »** :

- sélecteur d'année (années réglées de la société, par défaut l'année du jour de Zurich si réglée, sinon la plus
  récente) ; badge « provisoire » quand `provisional` ;
- tableau : numéro, libellé (marque « (inactive) »), chiffre d'affaires TVA comprise (format suisse), part (`—` si
  `null`), taux net de l'année et « propre » / « autre activité » / « aucun taux » ;
- les avertissements au-dessus du tableau, **un par ligne**, texte qui nomme l'activité (numéro et libellé) et la règle
  (« dépasse 10 % sans taux propre : un taux propre est exigé (art. 86 al. 1 OTVA) » ; « sous le seuil trois périodes
  de suite : taux propre caduc au début de 2027 (art. 86 al. 4 OTVA) » ; « … caduc depuis le début de 2026 »), le seuil
  et le nombre de périodes **lus de la réponse** (`thresholdPct`, `periodsBeforeLapse`), jamais écrits en dur ;
- année en effective ou non réglée : une phrase « Les parts ne se calculent qu'en TDFN ou au taux forfaitaire. »,
  pas de tableau vide ;
- erreur de chargement : message et bouton *Réessayer* (patron des écrans de TVA).

Composant neuf `frontend/src/lib/features/vat-activities/VatActivitySharesPanel.svelte` (répertoire de 86-2), client
`getVatActivityShares(year)` dans `vat-activities.api.ts`, types dans `vat-activities.types.ts`, textes des
avertissements par une **table littérale code → [suffixe, repli]** sur le patron de `vat-entry-warnings.ts:11-23`
(garde de cardinalité de `i18n-keys.test.ts`).

**AC-13 — Avertissements de saisie à l'écran.** `VAT_ENTRY_WARNING_LABELS` (`vat-entry-warnings.ts:20`) reçoit deux
entrées (`net-rate-missing`, `net-rate-method-mismatch`) ; le texte nomme la ligne du formulaire et l'activité (par
`activityId` résolu dans la liste des activités chargée par 86-2 ; à défaut « activité #<id> ») et l'année :
« Ligne 1 : l'activité 12345 n'a pas de taux net pour 2026 » ; « Ligne 1 : le taux net de l'activité 12345 pour 2026
est un taux forfaitaire, l'année est en TDFN ». Type `VatEntryWarning` (`journal-entries.types.ts`) élargi des champs
facultatifs `activityId`, `year`, `rateMethod`. Tests Vitest dans `vat-entry-warnings.test.ts`.

**AC-14 — Les parts ne s'affichent pas au formulaire d'écriture** (C-3-8) : seul l'avertissement de ligne de l'AC-13 y
paraît. Un lien « Voir les parts des activités » sous l'avertissement `VAT_NET_RATE_MISSING` mène à l'écran des
activités (navigation seulement).

### D. Textes, documentation, captures

**AC-15 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), **un bloc
« Story 86-3 »** dans chaque catalogue : deux clés `journal-entries-vat-warning-…`, les clés du panneau (titre,
colonnes, états, avertissements, phrase hors TDFN, lien), la clé du lien de l'AC-14. `sitesTotal` de
`frontend/src/lib/i18n-keys.test.ts` (ou son emplacement actuel) **recompté** depuis la source après l'ajout, jamais
incrémenté de confiance. Aucun nom de personne, d'entreprise ni de logiciel tiers dans les textes.

**AC-16 — Manuel FR** (`.tex` seulement, **aucun PDF** — § *Travailler à plusieurs développeurs*) :

- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, § « Code TVA des lignes »
  (`sec:code-tva-lignes`, l. 111) et paragraphe TDFN (l. 191-194) : le code d'activité proposé par l'équivalent du
  défaut du compte ; l'avertissement « pas de taux net pour l'année » (la saisie passe ; le formulaire de la période ne
  se calculera pas tant que le taux manque — 86-5a) ; les acquisitions et les corrections en TDFN saisies en ligne de
  base, sans ligne de TVA ;
- § « Recoder la TVA » (`sec:recodage-tva`, l. 494) : en TDFN, le code proposé est l'équivalent ; le recodage
  n'avertit pas d'un taux net manquant (C-3-2) ;
- la section des activités écrite par 86-2 : le panneau des parts, la règle des 10 % et de la caducité, le caractère
  **à confirmer** des deux constantes (art. 86 OTVA, état 2025), « Kesh avertit, il ne bloque pas », la chaîne
  rompue par une année en effective, la mention « provisoire » ;
- deux captures (AC-18) par `\keshscreenshot`.

Le prompt de chaque passe de revue de code nomme le manuel et exige la vérification contre le code (§ *Le prompt d'une
passe doit NOMMER le manuel*).

**AC-17 — E2E Playwright** : spec neuve `frontend/tests/e2e/vat-tdfn-saisie.spec.ts`, montage par l'API (année en
TDFN comme `journal-entry-vat-codes.spec.ts:389`, activité, code d'activité et équivalence acceptés par les routes de
86-1, défaut du compte de produit) :

1. formulaire d'écriture, date de l'année : le champ de code affiche l'équivalent (AC-2) ; enregistrement sans taux net
   → l'avertissement `VAT_NET_RATE_MISSING` s'affiche, l'écriture est enregistrée ; le lien mène à l'écran des
   activités ;
2. taux net posé (non propre), deux activités 89/11 posées par l'API → le panneau affiche les parts et
   l'avertissement des 10 % ;
3. année en effective sélectionnée → la phrase « ne se calculent qu'en TDFN… ».

**AC-18 — Captures** (thème clair, base de démonstration, sous `kesh-gate-logs/`, jointes au Dev Agent Record et au
prompt de revue) : le champ de code « équivalent pour la méthode » avec un code d'activité ; l'avertissement de taux
manquant après enregistrement ; le panneau des parts avec un avertissement des 10 % ; le panneau avec un avertissement
de caducité ; le panneau d'une année en effective ; le panneau « provisoire ».

**AC-19 — `docs/api-external.md`** : la route neuve (section « Les activités et les taux nets » de 86-1, ou section
neuve), forme, rôles, refus, « ajout » au contrat ; les deux avertissements de saisie au § « Lignes codées TVA »
(l. 546-547) et au tableau des avertissements (l. 3227-3228) ; la phrase du § « Recoder » sur le code d'activité
proposé. Mention « *depuis la release de l'Epic 86* ».

## Tâches

- [ ] **T0 — Étape 0** : relire chaque ligne citée à la tête de branche du développement (C-0-1 : branche reprise des
  Epics 84 et 85) ; vérifier ce que 86-1 et 86-2 ont réellement livré contre la section « Dépendances » ; écrire les
  écarts au Change Log, ligne lue citée.
- [ ] **T1 — Tests de garde de l'existant** (AC-1, AC-2, AC-3, AC-8) : écrire les tests ; ils passent sans code neuf
  (sinon : défaut à corriger, écrit au Change Log).
- [ ] **T2 — Règle pure de saisie** (AC-4) : tests d'abord, puis `avertissements_taux_net`, variantes et champs.
- [ ] **T3 — Dépôt** (AC-5, AC-6, AC-7) : lecture des taux nets dans `controler_tva_in_tx`, fonction partagée avec
  l'assistant, forme JSON ; tests e2e.
- [ ] **T4 — Calcul des parts** (AC-9) : tests d'abord, module `vat_activity_shares.rs`.
- [ ] **T5 — Lecture des parts et route** (AC-10, AC-11) ; tests d'intégration et e2e.
- [ ] **T6 — Écran** (AC-12, AC-13, AC-14) ; Vitest.
- [ ] **T7 — Textes et documentation** (AC-15, AC-16, AC-19) ; `sitesTotal` recompté.
- [ ] **T8 — E2E et captures** (AC-17, AC-18).
- [ ] **T9 — Gates** (§ Gates) et Dev Agent Record (décomptes recomptés, périmètre déclaré).

## Dev Notes

### Ce que cette story ne fait pas

- Le **formulaire** TDFN, le blocage `VAT_NET_RATE_MISSING` au formulaire, `VAT_NET_RATE_FROZEN` : 86-5a.
- Les **documents** en TDFN : 86-4 (ils reçoivent les avertissements de saisie sans geste, § Contexte).
- La création des activités, des taux nets, des codes d'activité et des équivalences proposés : 86-1, 86-2.
- Tout changement de `proposer_code` (l'Epic 85 y branche l'article : zone partagée, ne pas y toucher).
- L'avertissement de taux net au **recodage** (C-3-2).

### Séquence de `controler_tva_in_tx` après la story

1. statut de la date (inchangé) ; 2. codes lus (inchangé ; garder les `VatCode` pour leur `activity_id`) ; 3. taux
légaux (inchangé) ; 4. `core::controler_lignes` → refus ou avertissements (inchangé) ; 5. **neuf** : si
`Assujetti` en `NetTaxRate`/`FlatRate` et au moins un code d'activité, lire les taux nets `(activités, année de la
date)` et ajouter `avertissements_taux_net`. Un refus au point 4 ne lit jamais les taux nets.

### Pièges

- **Ne pas ajouter de champ à `CodeLu`** sans nécessité : 32 constructions (`grep -rn "CodeLu {" crates` : dix
  fichiers, dont `vat_defaults.rs`, `vat_form_generateur.rs`, `contrepartie_tva_tests.rs`) changeraient (C-3-1).
- `AvertissementTva` gagne trois champs : chaque construction existante (`vat_lines.rs`, `vat_concordance.rs`
  éventuellement, tests) pose `None` ; un `..Default::default()` n'existe pas sur la structure — ne pas en introduire
  un qui masquerait un oubli.
- `avertissement_json` : `match` exhaustif ; la concordance (`vat_concordance.rs`) et le recodage (`check`) réemploient
  peut-être la forme : vérifier (`grep -rn "avertissement_json\|avertissements_json" crates`) qu'aucun consommateur ne
  suppose deux codes seulement (liste close d'un test ?).
- L'**année** d'un taux net est l'année **civile** de la date de l'écriture (`vat_net_rates.year`, comme `vat_years`),
  jamais l'exercice comptable.
- Route `shares` : le paramètre est `?year=` (query), lu en chaîne puis par `annee_du_chemin` ; ne pas utiliser
  `Query<i32>` (le refus ne nommerait pas le champ).
- Comparaison du seuil : produit croisé exact (`chiffre * 100 > seuil * total`), jamais sur la part arrondie.
- Le panneau ne recalcule rien : il affiche la réponse.

### Tests prescrits (récapitulatif)

| Niveau | Fichier | AC |
|---|---|---|
| unitaire `kesh-core` | `vat_lines_tests.rs` (avertissements de taux net) ; `vat_activity_shares_tests.rs` (neuf) | 4, 9 |
| unitaire `kesh-db` | `repositories/vat_lines.rs` (forme JSON) | 7 |
| intégration `kesh-db` | `crates/kesh-db/tests/vat_activity_shares_repository.rs` (neuf) | 10 |
| e2e `kesh-api` | `journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `vat_recoding_e2e.rs`, `vat_activity_shares_e2e.rs` (neuf) | 1, 3, 5, 6, 8, 11 |
| Vitest | `vat-code-select.test.ts`, `vat-entry-warnings.test.ts`, `VatActivitySharesPanel.test.ts` (neuf), `vat-activities.api.test.ts` | 2, 12, 13, 14 |
| Playwright | `frontend/tests/e2e/vat-tdfn-saisie.spec.ts` (neuf) | 17 |

Chaque test neuf de règle **rougit sans le code** (écrit avant ; le Change Log nomme le rouge constaté).

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

1. `>` → `>=` dans la comparaison au seuil (borne 10,00 % de l'AC-9).
2. Comparaison sur la part **arrondie** au lieu du produit exact (cas 10,004 %).
3. Retrait de la condition `own_rate = false` de `AuDelaDuSeuil` (taux propre au-delà du seuil → avertirait).
4. Une année en effective **ne rompt plus** la chaîne de caducité.
5. Le débit n'est plus soustrait (diminution, Q-0-2).
6. `avertissements_taux_net` ne teste plus la méthode (avertirait en effective) — et, au dépôt, les taux nets lus
   hors TDFN (le test « effective → aucun avertissement » doit rougir au niveau e2e aussi).
7. Rang de l'avertissement pris sur la première ligne du groupe au lieu de la première ligne `base`.
8. Seuil écrit en littéral `10` dans `vat_activity_shares.rs` au lieu de la constante : la garde (test d'égalité avec
   `kesh_vat::droit`) ne rougit pas d'elle-même — d'où un `grep` de contrôle au Change Log
   (`grep -nE "\b(10|3)\b" crates/kesh-core/src/accounting/vat_activity_shares.rs`, occurrences triées à la main).

### Inventaire des sites non résolus (classe : « où une ligne d'activité est jugée sans lire son taux net »)

| Site | Lit le taux net ? | Statut |
|---|---|---|
| création / modification d'écriture (`journal_entries.rs:938`, `:2916`) | oui (AC-5) | résolu |
| geste « attributs de ligne » (`line_attributes.rs:711`) | oui (AC-5) | résolu |
| assistant de TVA (`routes/journal_entries.rs:1626`) | oui (AC-6) | résolu |
| recodage, `check` et application (`vat_recoding.rs:811`, `:1134`) | non | **angle mort assumé** (C-3-2), écrit au manuel |
| contrepartie de rapprochement (`routes/contrepartie_tva.rs`, Story 82-5a) | à vérifier à T0 : passe-t-elle par la création d'écriture ? | si oui résolu ; sinon angle mort écrit au Change Log |
| imports de prestataires (Epics 38 à 40, `provider-vat-review`) | à vérifier à T0 (même question) | idem |
| documents (86-4) | par la création d'écriture | résolu sans geste |
| contre-passation | non (C-4-10 : recopie sans contrôle) | voulu, inchangé |

### Modules et taille (règle de splitting)

`kesh-core` (deux modules), `kesh-db` (deux dépôts), `kesh-api` (une route, un appel à l'assistant), `frontend`
(un composant, deux fichiers de textes), `kesh-i18n` (catalogues), documentation.

### Dérogation à la règle de splitting

La story touche plus de cinq modules au sens de la règle. Elle est **déjà découpée au kickoff** (C-0-5 : « 86-3,
86-6 et 86-8, petites, portent serveur et écran ») et chaque couche est mince : une fonction pure et un module pur,
deux lectures qui **réemploient** l'existant (`lignes_codees_suisses`, `codes_des_lignes`), une route de lecture, un
panneau. Les tests de garde (AC-1, AC-2, AC-3, AC-8) n'écrivent pas de production. Découpage possible si la validation
le juge nécessaire, **non appliqué** : 86-3a (AC-1 à AC-11, serveur) et 86-3b (AC-12 à AC-19, écran). Risque accepté :
une passe de revue couvre serveur et écran ; la revue se mène par couche.

### Gates (au dernier commit de code de la story)

- La story touche `crates/kesh-db/` (dépôts) : **nextest complète, sans ciblage** (§ *Test Locally First*,
  exception `kesh-db`), précédée de `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D
  warnings` ; base de gate remise à zéro avant.
- **Gate frontend** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`.
- **E2E partiel** : `vat-tdfn-saisie.spec.ts` (neuf), `journal-entry-vat-codes.spec.ts`, `vat-assistant.spec.ts`,
  `vat-recoding*.spec.ts`, la spec de l'écran des activités de 86-2.
- `scripts/gate-ci.sh` et E2E complet : **fin d'epic** (consignes de l'epic).
- Le Dev Agent Record n'affirme que ce qui a tourné, périmètre de chaque décompte déclaré.

### Références

- Conception : § 0, § 1.1, § 1.3, § 1.4, § 3.1, § 8, addendum du 2026-12-05 ; droit : `droit-tva.md` § 1.1, § 3.1,
  § 11.
- Fichier d'epic : noms partagés, ligne 86-3 ; registre : C-0-5, C-0-6, C-0-8, Q-0-2.
- Code : lignes citées au § Contexte.

## Dépendances (à recontrôler à la validation et à l'étape 0)

**86-1 — Activités et taux nets, côté serveur** (fiche non écrite à cette date) — cette story attend :

1. `VatCode.activity_id: Option<i64>` lu par `vat_codes::find_by_id_for_company` et `find_by_ids_for_company`
   (sinon, la story l'ajoute à l'entité et aux deux `SELECT`, et le dit au Change Log).
2. Une fonction de dépôt qui lit, **dans une transaction ou sur une connexion**, les taux nets d'une société pour une
   année et un ensemble d'activités (`activity_id`, `method`, `rate`, `own_rate`), non verrouillante ; et la liste des
   activités de la société (`id`, `activity_number`, `label`, `active`).
3. `kesh_vat::droit::SEUIL_PART_ACTIVITE_PCT` et `PERIODES_AVANT_CADUCITE`, avec leur unité documentée.
4. Les routes `POST /api/v1/vat-activities`, `PUT /api/v1/vat-activities/{id}/net-rates/{year}`, la création d'un code
   d'activité (`activityId` sur `vat-codes`) et de son équivalence (`equivalences` existant) — pour les tests et l'E2E.
5. `GET /api/v1/vat-activities/{id}` monté de sorte que `/api/v1/vat-activities/shares` reste atteignable (même
   routeur de lecture, segment statique prioritaire).
6. La règle `valider_code` : un code d'activité n'est valide que pour `net_tax_rate` / `flat_rate` (fondement de
   l'AC-3.3) ; si 86-1 admet `VAT_NET_RATE_METHOD_MISMATCH` à l'enregistrement d'un taux (refus ou avertissement), le
   test de l'AC-5 qui pose un taux d'une autre méthode s'adapte (insertion directe au niveau `kesh-db`).

**86-2 — Activités et taux nets, l'écran** — cette story attend : l'écran *Paramètres → TVA → Activités*, son
répertoire `frontend/src/lib/features/vat-activities/` (client, types), un **emplacement réservé** au panneau des parts
(sous la liste, ou onglet « Parts »), la liste des activités chargée (pour nommer l'activité d'un avertissement de
saisie, AC-13) et sa spec E2E. Si 86-2 n'a pas réservé d'emplacement, le panneau se place sous la liste des
activités.

**86-4 — Documents en TDFN** — n'attend rien de 86-3 hors l'effet décrit (avertissements de saisie reçus par
l'écriture d'un document) ; 86-4 dit si ses réponses de validation les exposent.

**86-5a — Formulaire TDFN, serveur** — peut réemployer `avertissements_taux_net` / la lecture des taux nets de l'AC-5
et le calcul des parts (pour ses avertissements au formulaire) ; 86-3 n'attend rien de 86-5a.

**86-5b, 86-6, 86-7, 86-8** — aucune attente. 86-6 (taux forfaitaires) : la story traite déjà `FlatRate` comme
`NetTaxRate` partout ; si 86-6 change la règle des parts au taux forfaitaire (le droit des 10 % vise la TDFN — Q-3-5),
il modifie `calculer_parts`.

**Epic 85** — touche `vat_lines.rs` (article dans `proposer_code`) : 86-3 n'y modifie pas `proposer_code` ; ses
ajouts (fonction neuve, variantes) se placent après `controler_lignes` pour limiter les conflits. Rien d'autre attendu.

**Epic 84** — aucune attente (lecture seule ; aucun gel concerné : la story n'écrit rien).

## Choix autonomes et questions produit

- **C-3-1** — Les avertissements de taux net se calculent par une **fonction pure séparée**
  (`avertissements_taux_net`), qui reçoit `code → activité` et `activité → taux net`, plutôt que par un champ
  `activity_id` ajouté à `CodeLu` et un passage dans `controler_lignes`. Motif : 32 constructions de `CodeLu` dans
  dix fichiers ; `controler_lignes` reste inchangé pour l'Epic 85. Alternative : champ sur `CodeLu`. Réversible.
- **C-3-2** — Les avertissements de saisie passent par `controler_tva_in_tx` (création, modification, geste
  « attributs de ligne ») et par l'assistant ; **pas** par le recodage ni l'appariement, qui appellent le cœur
  directement. Motif : le recodage pose des codes en lot sur des écritures passées ; le formulaire (86-5a) bloquera la
  période et la concordance le montrera. Angle mort écrit au manuel. Alternative : l'ajouter au `check` du recodage
  (une lecture de taux par écriture du lot).
- **C-3-3** — Un avertissement **par groupe**, au rang de sa première ligne `base`, comme `VAT_RATE_MISSING_AT_DATE`
  (un par groupe). Alternative : un par ligne.
- **C-3-4** — Le total de l'année est la somme des chiffres **des activités** (lignes `base` des codes d'activité,
  crédit moins débit, contre-passations et codes inactifs compris, juridiction `CH`). Voir Q-3-1.
- **C-3-5** — « Au-delà du seuil » est strict (`>`, « dépasse », art. 86 al. 1) ; « sous le seuil » en est la
  négation (`≤`). Comparaisons sur valeurs exactes.
- **C-3-6** — Caducité en deux variantes (caduc depuis l'année demandée ; caduc au début de la suivante, l'année
  demandée comprise, éventuellement provisoire) ; la chaîne se rompt sur une année hors TDFN / forfaitaire, non réglée
  ou sans chiffre. Alternative : une seule variante (on manquerait le taux déjà caduc quand l'année courante remonte
  au-dessus du seuil).
- **C-3-7** — Module neuf `vat_activity_shares.rs` dans `kesh-core`, distinct du module des règles d'activité de 86-1,
  pour que les deux fiches ne se marchent pas dessus. Réversible.
- **C-3-8** — Les parts ne s'affichent pas au formulaire d'écriture (le tableau des stories de l'epic dit « affichage
  à l'écran des activités et au formulaire d'écriture ») : elles sont annuelles, et une saisie ne les change qu'à la
  marge ; le formulaire montre l'avertissement de ligne et un lien vers les parts. Alternative : un encadré des parts
  au formulaire (une lecture de plus à chaque date saisie).
- **C-3-9** — `GET …/shares` rend `200` pour toute année, avec la méthode ; pas de `409` hors TDFN (rien n'y est
  impossible, il n'y a simplement rien à calculer).
- **C-3-10** — `provisional` par `est_provisoire(31.12.year, jour de Zurich)` (réemploi de 83-1a).
- **C-3-11** — Total nul ou négatif : parts `null`, aucun avertissement pour l'année (et l'année rompt la chaîne de
  caducité).
- **C-3-12** — Les avertissements des parts **ne s'écrivent pas à l'audit** : la route est une lecture, aucun geste
  n'écrit (principe 5 : l'avertissement s'écrit à l'audit du geste qui écrit ; les avertissements de saisie, eux, y
  vont par `vatWarnings`).
- **C-3-13** — Le recodage (82-3) propose déjà l'équivalence en TDFN (`vat_recoding.rs:773`, `:1025`) : un test le
  garde avec un code d'activité, sans code neuf.
- **C-3-14** — « Montant TVA comprise » ne se contrôle pas (la ligne porte le montant saisi) : il est assuré par
  l'assistant et le formulaire (`planifier_codage` → `BaseSeule`, avis sous le tableau) et dit au manuel ; aucun
  avertissement neuf.
- **C-3-15** — Rôle des routes : lecture pour tout rôle authentifié et clés d'API, comme les autres lectures de TVA
  (`lib.rs:1455-1500`) ; aucun outil MCP.

- **Q-3-1** — Le **chiffre d'affaires imposable** des 10 % : seules les activités entrent au total. Une vente imposable
  codée autrement en TDFN (code à option `OPTION`, chiffre 205, valide pour les trois méthodes) n'y entre pas ; les
  exportations et prestations exclues (220, 230) non plus. *Réponse retenue en attendant* : total = activités
  seulement ; une vente imposable en TDFN doit porter un code d'activité. À confirmer avec le décideur TVA.
- **Q-3-2** — **Acquisitions en TDFN** : saisies en ligne `base` d'un code `acquisition`, sans ligne de TVA (les
  contrôles l'admettent, la ligne `tax` est refusée au rang 5) ; l'impôt au taux légal est compté par 86-5a. *Réponse
  retenue* : oui ; 86-5a recontrôle ce comptage.
- **Q-3-3** — **« Trois périodes »** de l'art. 86 al. 4 : trois **années civiles** consécutives en TDFN / forfaitaire
  (la période fiscale est l'année civile, `droit-tva.md` § 3.1). *Réponse retenue* : oui, constante
  `PERIODES_AVANT_CADUCITE`, à confirmer.
- **Q-3-4** — Une activité **sans aucun taux** pour l'année et au-delà du seuil : avertie des 10 % en plus du
  `VAT_NET_RATE_MISSING` de ses lignes. *Réponse retenue* : oui (un taux absent n'est pas un taux propre).
- **Q-3-5** — Les 10 % et la caducité (art. 86 OTVA) visent les **taux de la dette fiscale nette** ; s'appliquent-ils
  aux **taux forfaitaires** (art. 97-100 OTVA) ? *Réponse retenue en attendant* : la story les calcule aussi au taux
  forfaitaire (même mécanique, conception § 1.4) ; 86-6 tranche et, au besoin, restreint `calculer_parts` à
  `NetTaxRate`.

## Notes de version (à assembler à la release)

- **Saisie en TDFN et au taux forfaitaire** : le code d'activité est proposé par l'équivalent du code par défaut du
  compte ; une ligne d'activité sans taux net pour son année est **avertie** (`VAT_NET_RATE_MISSING`), ou dont le taux
  est d'une autre méthode (`VAT_NET_RATE_METHOD_MISMATCH`) — l'écriture est enregistrée, l'avertissement va à l'audit.
- **Parts des activités** : *Paramètres → TVA → Activités* montre la part de chaque activité dans le chiffre
  d'affaires TVA comprise de l'année, et avertit quand une activité dépasse 10 % sans taux propre ou quand un taux
  propre devient caduc après trois années sous le seuil (art. 86 OTVA ; seuils à confirmer).
- **API** (ajouts) : `GET /api/v1/vat-activities/shares?year=` ; deux codes d'avertissement neufs dans `warnings` des
  écritures et de l'assistant.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`.
