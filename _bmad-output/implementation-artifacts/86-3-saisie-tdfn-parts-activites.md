# Story 86-3 — Saisie en TDFN et parts des activités

Status: ready-for-dev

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
activité** dans mon chiffre d'affaires imposable de l'année avec, en TDFN, les avertissements des **10 %** et de la
**caducité** d'un taux propre,
afin de saisir mes ventes TVA comprise sans ligne de TVA, sans oublier un taux, et de savoir à temps quand demander
un taux propre à l'AFC ou quand le mien devient caduc (art. 86 al. 1 et 4 OTVA).

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-3** du découpage du kickoff
  (C-0-5). Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, ligne 86-3.
- **Serveur et écran** dans la même story (petite story, découpage du kickoff) ; modules : § « Modules et taille ».
- **Aucune migration** (celle de l'epic est 86-1a).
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
  activité = base TVA comprise × taux net de l'année (calcul de 86-5a1, non de cette story).
- **Addendum du 2026-12-05** : « en TDFN, filtre `CH` ».
- **Droit** (`droit-tva.md` § 1.1) : « un taux propre est exigé pour chaque activité qui dépasse **10 %** du chiffre
  d'affaires imposable (art. 86 al. 1 OTVA) ; un taux reste valable trois périodes sous ce seuil, puis il “devient
  caduque au début de la quatrième période fiscale” (art. 86 al. 4 OTVA). » § 3.1 : la période fiscale est l'année
  civile. § 11 : l'état 2026 de l'OTVA est **à confirmer** — d'où les constantes nommées de `kesh_vat::droit` (C-0-6).
- **Fichier d'epic, principes 2 à 4** et **noms partagés** : avertissements `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`
  (part de l'année au-delà du seuil, taux non propre), `VAT_NET_RATE_LAPSED` (taux propre sous le seuil trois périodes
  de suite), `VAT_NET_RATE_MISSING` (ligne d'activité sans taux net pour son année ; bloquant au formulaire — 86-5a1 —,
  avertissement à la saisie), `VAT_NET_RATE_METHOD_MISMATCH` (taux net d'une autre méthode que celle de l'année) ;
  route `GET /api/v1/vat-activities/shares?year=` ; constantes `SEUIL_PART_ACTIVITE_PCT` (10) et
  `PERIODES_AVANT_CADUCITE` (3). **C-0-8** : `own_rate` dit si le taux de l'année est le taux propre de l'activité.
- **C-0-13** (arbitrage de l'orchestrateur, après les fiches ; ex-86-6 (epic de suite) Q-6-2, AC-17, D-4) : les avertissements des 10 % et
  de la caducité (art. 86 al. 1 et 4 OTVA) sont une règle de la **TDFN** ; ils **ne valent pas pour le taux forfaitaire**
  (art. 97-100 OTVA, non relus sur ce point). Les **parts** se calculent et s'affichent dans les deux méthodes ;
  `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` valent pour les deux.
- **Q-0-2** : une diminution de la contre-prestation en TDFN se code avec le code d'activité de la vente, au débit, et
  réduit le chiffre de l'activité.

## Contexte au code (relevé à 403b05fe3)

### État du code lu — ce qui existe déjà et que la story **ne refait pas**

| Besoin de la story | Où c'est déjà fait | Ce que la story fait |
|---|---|---|
| (a) Proposition : saisi → (article) → défaut du compte → équivalent pour la méthode de l'année | `crates/kesh-core/src/accounting/vat_lines.rs:247` `proposer_code` (rang « équivalence » : l. 276-288, `SourceProposition::Equivalence`, l. 173) ; lecture `crates/kesh-db/src/repositories/vat_lines.rs:249` `proposer_code_du_defaut` ; route `GET /api/v1/vat-codes/proposal` (`crates/kesh-api/src/routes/vat_codes.rs:556`), `source = "equivalence"` ; tests `vat_lines_tests.rs:237-251` (équivalent en TDFN) | **rien de neuf au calcul** (DRY) ; un test garde le cas d'un **code d'activité** équivalent (AC-1) |
| (a) Proposition visible à l'écran | `frontend/src/lib/features/vat-codes/vat-code-select.ts:297` : « Selon compte, équivalent pour la méthode : <libellé> » (clé `vat-codes-select-by-equivalence`) | un test Vitest et l'E2E gardent le cas d'un code d'activité (AC-2) |
| (b) Aucune ligne de TVA d'un code `CH` en TDFN / forfaitaire | `vat_lines.rs:552-559`, rang 5, `CodeRefusTva::TaxLineNotAllowed` (`VAT_TAX_LINE_NOT_ALLOWED`) | **rien** ; un test e2e le garde avec un code d'activité (AC-3) |
| (b) Code d'activité dans une année en effective | `vat_lines.rs:548-549`, rang 4, `NotValidForMethod` (`VAT_CODE_NOT_VALID_FOR_METHOD`) : un code d'activité n'est valide que pour `net_tax_rate` / `flat_rate` (règle `valider_code` de 86-1b, AC-2) | **rien** ; un test e2e le garde (AC-3) |
| (b) Rôle `base` | rôles différés refusés à la forme (`crates/kesh-api/src/routes/journal_entries.rs:998`, `VatRoleDeferredNotSupported`) jusqu'à TVA-7 ; aucun refus d'une ligne `base` seule | **rien** |
| (b) Montant TVA comprise | non contrôlable (la ligne `base` porte le montant saisi) ; l'assistant le pose déjà : `vat_assistant.rs`, règle 2 ; `planifier_codage` → `BaseSeule` hors effective (`vat_lines.rs:1004-1010`) ; manuel `ecritures-comptables.tex:191-194` | **rien** (C-3-14) |
| (b) Acquisitions et corrections 415 en rôle `base` en TDFN | jeu suisse : `APSETRM*`, `APSETRI*`, `COR`, `CORRED` valides pour les trois méthodes (`crates/kesh-core/src/accounting/vat_codes.rs:556-590`, `662-679`) ; leur ligne `base` seule passe les rangs 1 à 10 (la ligne `tax` est refusée au rang 5) ; aucun avertissement base × taux hors effective sans ligne de TVA (`vat_lines.rs:629-636`) | **rien au contrôle** ; un test e2e garde l'admission (AC-3) ; le comptage est à 86-5a (Q-3-2) |
| (b) Avertissements d'une écriture : forme JSON, audit | `vat_lines.rs:395-431` (`CodeAvertissementTva`, `AvertissementTva`) ; `kesh-db/src/repositories/vat_lines.rs:306-332` (`avertissement_json`) ; audit `vatWarnings` à la racine (`kesh-db/src/repositories/journal_entries.rs:1133-1149`, `with_vat_warnings`) ; écran `frontend/src/lib/features/journal-entries/vat-entry-warnings.ts:20-23` | **deux variantes neuves**, partout où les deux existantes passent (AC-4 à AC-7) |
| (d) Recodage en TDFN par l'équivalence | `kesh-db/src/repositories/vat_recoding.rs:286-307` (équivalences lues), `:773`, `:1025` (`core_vat_lines::proposer_code`) ; e2e `crates/kesh-api/tests/vat_recoding_e2e.rs:841` `proposition_par_equivalence_en_tdfn` (code TDFN « ordinaire ») ; une écriture qui porte une ligne sur un compte de TVA en TDFN est retenue (`crates/kesh-core/src/accounting/vat_recoding.rs:186`, `NetRateVatLine`) | **rien de neuf** ; un test e2e garde le cas d'un **code d'activité** (AC-8) |
| (c) Lecture des lignes codées suisses d'un intervalle | `kesh-db/src/repositories/vat_form.rs:59` `lignes_codees_suisses` (rôles `base`, `tax`, filtre `CH`, codes inactifs compris) ; `:171` `codes_des_lignes` | `lignes_codees_suisses` **réemployée** par la lecture des parts (AC-10) ; `codes_des_lignes` **non** : elle rend des `CodeDuFormulaire`, qui n'ont pas d'`activity_id` (`crates/kesh-core/src/accounting/vat_form.rs:458-466`) — les codes se lisent par `vat_codes::find_by_ids_for_company` (`vat_codes.rs:203`) |
| (c) Période « provisoire » | `crates/kesh-core/src/accounting/vat_form.rs:319` `est_provisoire(fin, aujourd_hui)` ; jour de Zurich par `lecture.aujourd_hui()` (`crates/kesh-api/src/services/formulaire_tva.rs:250`) | **réemployés** (AC-11) |
| (c) Année d'un paramètre | `crates/kesh-api/src/routes/vat_settings.rs:321` `annee_du_chemin` (1000 à 9999, `400 VALIDATION_ERROR` nommant `year`) | **réemployée** pour `?year=` (AC-11) |
| (c) Constantes de droit | module `kesh_vat::droit` : **posé par 86-1a** (AC-6, C-0-6) ; `kesh-core` dépend déjà de `kesh-vat` (`crates/kesh-core/Cargo.toml:16`) | lues, **sans second littéral** (AC-9) |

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
| `crates/kesh-api/src/routes/journal_entries.rs:1626` (assistant de TVA, cœur appelé directement ; sa transaction est **déjà annulée** à la ligne 1575) | non | **oui**, par la lecture des taux nets faite **avant** ce `rollback` et la fonction pure après les contrôles (AC-6) |
| `kesh-db/src/repositories/vat_recoding.rs:811`, `:1134` (recodage, `check` et application, cœur appelé directement) | non | **non** (C-3-2 : angle mort assumé, écrit au manuel) |

Les documents (factures, avoirs, soldes, factures fournisseur ; 86-4a) écrivent leurs écritures par la création de
`journal_entries` : ils reçoivent les avertissements neufs dans leur audit sans geste de cette story (86-4a, AC-11, les
relit de l'écriture). De même les acceptations des imports de prestataires et des propositions du rapprochement
(Story 82-5b : `provider_accept.rs:1892-1896` écrit par `journal_entries::create_in_tx` et relaie ses `vat_warnings`).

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
86-1b** (AC-3, AC-4).

**AC-2 — La proposition se voit au formulaire d'écriture.** Le champ de code d'une ligne au compte ci-dessus, date
en TDFN, affiche « Selon compte, équivalent pour la méthode : <libellé du code d'activité> » (`texteDeValeur`,
`vat-code-select.ts:283`). Test Vitest neuf dans `vat-code-select.test.ts` (code d'activité, méthode `net_tax_rate`) ;
l'E2E de l'AC-17 le constate à l'écran. Un libellé `fr-CH` figé par ces tests et portant un taux suit l'espace insécable
avant « % » des gabarits du sélecteur alignés par 86-2 (C-2-19) : assertion sur la chaîne exacte, U+00A0 compris. Aucun changement de code de production attendu ; si le code d'activité est
marqué « (hors méthode) » à tort par `etatDuCode`, c'est un défaut à corriger ici.

**AC-3 — Les contrôles existants tiennent avec un code d'activité.** Tests e2e neufs (`journal_entries_vat_e2e.rs`),
chacun avec un code d'activité créé par les routes de 86-1b :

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
/// Le taux net d'une activité pour une année, tel que la saisie le lit (`vat_net_rates`, 86-1a).
pub struct TauxNetLu { pub method: VatMethod, pub own_rate: bool }

/// Story 86-3 (AC-4) — les avertissements de taux net d'une écriture codée.
pub fn avertissements_taux_net_des_lignes(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    activite_du_code: &HashMap<i64, i64>,           // code_id → activity_id (codes d'activité seulement)
    taux_nets: &HashMap<i64, TauxNetLu>,            // activity_id → taux net de l'année de la date
) -> Vec<AvertissementTva>
```

- Rien si le statut n'est pas `Assujetti` ou si la méthode de l'année n'est ni `NetTaxRate` ni `FlatRate` — test écrit
  par le prédicat `VatMethod::impot_au_decompte` (C-3-23), jamais par un `matches!` de plus. L'année des
  avertissements est `reglage.year` du statut (`StatutTva::Assujetti { reglage, .. }`, `ReglageAnnee.year`,
  `crates/kesh-core/src/accounting/vat_settings.rs:326-328`) : aucun paramètre d'année de plus.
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
- `CodeLu` ne reçoit **pas** d'`activity_id` : ni 86-1a ni 86-1b ne l'ajoutent, et cette story non plus (C-3-1) ;
  `activite_du_code` se construit depuis les `VatCode` lus (`VatCode.activity_id`, 86-1a AC-11).
- **Le désaccord de méthode se juge par la fonction de 86-1a** : `vat_activities::avertissements_taux_net(method,
  Some(méthode de l'année))` (86-1a, AC-10 : le taux est d'une autre méthode que l'année) est appelée telle quelle, et la
  fonction de cette story pose `VAT_NET_RATE_METHOD_MISMATCH` quand elle rend un avertissement — aucune seconde
  comparaison de méthodes (C-3-21). **Nom** : `avertissements_taux_net_des_lignes`, distinct de celui de 86-1a (même
  crate, même répertoire `accounting/`, autre signature : un seul nom pour deux fonctions ferait confondre leurs
  appelants).

Tests unitaires (dans `vat_lines_tests.rs`, tests d'abord) : TDFN sans taux → un `MISSING` au rang de la première base ;
taux `flat_rate` en année TDFN → `METHOD_MISMATCH` ; taux présent, bonne méthode → rien ; méthode effective → rien
(même avec un taux absent) ; non assujetti → rien ; code non d'activité → rien ; deux bases du même groupe → un seul
avertissement ; deux groupes de deux activités sans taux → deux avertissements, dans l'ordre des groupes ; groupe de la
seule ligne `tax` d'un code étranger (admise en TDFN, `vat_lines.rs:552-556`) → rien (pas de ligne `base` d'activité).

**AC-5 — Dans la transaction de l'écriture (`kesh-db`).** `controler_tva_in_tx`
(`kesh-db/src/repositories/vat_lines.rs:176`) : après `core_vat_lines::controler_lignes` **réussi**, si le statut est
assujetti en `net_tax_rate` ou `flat_rate` (`impot_au_decompte`, C-3-23), lire l'activité des codes lus (`VatCode.activity_id`, 86-1a AC-11) et, s'il y a
au moins un code d'activité, les taux nets de ces activités pour **l'année civile de la date**, par la fonction de dépôt
`vat_lines::lire_taux_nets_in_tx(conn, company_id, annee, &activites) -> Result<HashMap<i64, TauxNetLu>, DbError>`
(**seule** lecture des taux nets de la saisie : un appel à `vat_net_rates::list_for_company_year`, 86-1a AC-13, une
requête, non verrouillante, dans la transaction, filtrée sur ces activités ; la méthode se lit par `VatNetRate::method()`,
une valeur illisible est un `DbError::Invariant`) ; puis ajouter `avertissements_taux_net_des_lignes(…)` **après**
les avertissements base × taux. **Aucune lecture neuve** hors de ce cas (une écriture d'une année en effective ne lit
rien de plus : test qui le garde par le compte des requêtes n'est pas exigé ; la condition est écrite et une mutation
la vise, § Mutations). Effets, sans autre geste :

- `POST` et `PUT /api/v1/journal-entries` rendent les avertissements neufs dans `warnings` ;
- l'audit de l'écriture porte `vatWarnings` (principe 5 ; `with_vat_warnings` inchangé) ;
- le geste « attributs de ligne » (`line_attributes.rs:711`) les rend de même.

Tests e2e (`journal_entries_vat_e2e.rs`) : écriture TDFN, code d'activité, aucun taux net → `201` avec
`warnings: [{ code: "VAT_NET_RATE_MISSING", line: 1, group: 1, activityId, year }]` et l'entrée d'audit
`journal_entry.created` porte la même clé `vatWarnings` ; après `PUT /vat-activities/{id}/net-rates/{year}` (86-1b, AC-4),
la même écriture modifiée → aucun avertissement ; taux posé en `flat_rate` sur une année TDFN (86-1a et 86-1b l'admettent et l'avertissent : C-1-10) → `VAT_NET_RATE_METHOD_MISMATCH` avec `rateMethod`.

**AC-6 — À l'assistant de TVA.** `POST /api/v1/journal-entries/vat-assistant`
(`crates/kesh-api/src/routes/journal_entries.rs:1626`) : en TDFN ou au taux forfaitaire, les lignes proposées par
l'assistant reçoivent les mêmes avertissements (`warnings`), par **les deux mêmes fonctions** que l'AC-5
(`vat_lines::lire_taux_nets_in_tx`, puis `avertissements_taux_net_des_lignes`) — jamais une seconde lecture des taux
nets écrite à côté.

⚠️ **Le handler a déjà fermé sa transaction** : `tx.rollback()` (`journal_entries.rs:1575`) précède l'appel du cœur
(`:1626`), et `code_lu(&c)` (`:1543`, `:1555`) jette l'`activity_id` du `VatCode`. Une fonction de dépôt prenant `tx`
à ce point est donc inécrivable. Le geste : à l'étape 2 du handler (le code et le taux légal se lisent dans la
transaction ouverte), garder `activity_id` du code retenu à côté de `(id, CodeLu)`, et — si le statut est assujetti en
`NetTaxRate` ou `FlatRate` (`impot_au_decompte`) et que le code porte une activité — appeler `lire_taux_nets_in_tx(&mut *tx, company_id,
année de la date, &[activité])` **avant** le `rollback` ; après `controler_lignes`, appeler la fonction pure avec ce
résultat. Aucune lecture ne se fait hors de ce cas (méthode effective, société non assujettie, code sans activité).
Tests e2e dans `journal_entries_vat_assistant_e2e.rs` : TDFN sans taux → `warnings` porte `VAT_NET_RATE_MISSING` ;
avec taux → aucun ; année en effective → aucun.

**AC-7 — Forme JSON.** `avertissement_json` (`kesh-db/src/repositories/vat_lines.rs:306`) :

- `{ "code": "VAT_NET_RATE_MISSING", "line", "group", "activityId", "year" }` ;
- `{ "code": "VAT_NET_RATE_METHOD_MISMATCH", "line", "group", "activityId", "year", "rateMethod" }`
  (`rateMethod` = `net_tax_rate` ou `flat_rate`).

Le `match` reste **exhaustif** (pas de bras `_`), pour qu'une variante future force sa forme. Test unitaire de la
forme exacte.

### C. Les parts des activités

**AC-8 — Le recodage en TDFN propose le code d'activité.** Test e2e neuf dans `crates/kesh-api/tests/vat_recoding_e2e.rs`
(`recodage_propose_le_code_d_activite_en_tdfn`), sur le modèle de `proposition_par_equivalence_en_tdfn` (`:841`) mais
avec un code d'activité créé par les routes de 86-1b : la liste rend `{ vatCodeId: <code d'activité>, source: "equivalence" }` et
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
3. **`AuDelaDuSeuil`** : année demandée en `NetTaxRate` **seulement** (l'art. 86 al. 1 OTVA est une règle de la TDFN :
   C-0-13, Q-3-5 ; en `FlatRate` et en `Effective`, jamais), activité au-delà du seuil, et son taux de l'année **absent**, **de méthode autre que `net_tax_rate`**,
   **ou** `own_rate = false` (C-0-8, Q-3-4 ; un taux propre d'une autre méthode n'est pas celui de la TDFN, et son désaccord est déjà averti à la saisie, AC-4).
4. **`TauxCaduc`** (art. 86 al. 4 ; C-3-6), avec `N = PERIODES_AVANT_CADUCITE`, seulement si l'année demandée `Y` est en
   `NetTaxRate` **et** son taux existe, de méthode `net_tax_rate`, avec `own_rate = true` (jamais en `FlatRate`, C-0-13) :
   - **caduc depuis `Y`** (`caduc_des = Y`) si les `N` années `Y−N … Y−1` sont **toutes** « sous le seuil » pour
     l'activité ;
   - sinon **caduc au début de `Y+1`** (`caduc_des = Y+1`) si les `N` années `Y−N+1 … Y` le sont toutes.
   - Une année **compte** dans la chaîne seulement si sa méthode est `NetTaxRate` et son total est positif ; une
     année en `FlatRate` ou en `Effective`, non réglée ou sans chiffre **rompt** la chaîne (aucun avertissement).
     Une activité sans ligne dans une année qui compte y est à 0 %, donc sous le seuil.
5. **Seuil et `N` lus de `kesh_vat::droit`** (`SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE`), par une
   conversion unique dans le module (`Decimal::from(SEUIL_PART_ACTIVITE_PCT)` : 86-1a, AC-6, les déclare en `u32` — `10`
   pour-cent entiers et `3` années —, sans centièmes) ; **aucun
   littéral `10` ni `3`** de ces sens dans le module ni dans ses appelants. Un test vérifie l'égalité de la
   conversion avec la constante, non avec un littéral.
6. **Ordre** : parts par numéro d'activité croissant (l'appelant passe l'ordre ; le calcul le conserve) ;
   avertissements par activité, puis `AuDelaDuSeuil` avant `TauxCaduc`.
7. Règle **générique** : ni nom de code, ni numéro d'activité, ni méthode écrits en dur hors de la variante
   `NetTaxRate` (avertissements annuels) et du prédicat `VatMethod::impot_au_decompte` (calcul des parts, C-3-23).

Tests (tests d'abord, fichier `vat_activity_shares_tests.rs` par `#[path]`, comme `vat_lines_tests.rs`) : deux
activités 95/5 → parts, aucun avertissement si la seconde a un taux non propre ; 89/11 avec taux non propre → au-delà
du seuil ; **exactement 10,00 %** → pas au-delà (borne) ; 10,004 % (part arrondie 10,00) → au-delà (comparaison
exacte) ; taux absent au-delà du seuil → avertissement ; année en effective → aucun avertissement ; diminution qui
fait passer sous le seuil ; total nul ou négatif → `None`, rien ; caducité : trois années précédentes sous le seuil →
`caduc_des = Y` ; deux précédentes et l'année demandée → `Y+1` ; une année effective au milieu → rien ; une année
au-dessus au milieu → rien ; taux non propre → jamais `TauxCaduc` ; **taux `flat_rate` propre** (`own_rate = true`) en année TDFN, activité à 89/11 → `AuDelaDuSeuil` (un taux d'une autre méthode n'est pas le taux TDFN) ; activité inactive avec chiffre → listée ;
**année `FlatRate`** : une activité à 30 % sans taux propre → parts rendues, **aucun** avertissement, et la même en
`NetTaxRate` → `AuDelaDuSeuil` (sonde positive) ; une année `FlatRate` au milieu de la chaîne de caducité → rien
(rompt).

**AC-10 — Lecture (`kesh-db`).** Une fonction de dépôt neuve, dans le dépôt des activités de 86-1a (AC-12 ; ou, s'il n'y en a
pas, `crates/kesh-db/src/repositories/vat_activity_shares.rs`) : `lire_parts(conn, company_id, annee)` (le jour de
Zurich n'y entre pas : `provisional` se pose au service, AC-11) qui lit **sur une seule connexion d'instantané**
(`kesh_db::snapshot::ReadSnapshot`, comme `formulaire_tva`, `services/formulaire_tva.rs:15-23`) :

- les réglages des années `Y−N … Y` (`vat_settings::load_for_company_on`, `vat_settings.rs:67`) ;
- les lignes par **`vat_form::lignes_codees_suisses`** du 1.1.`Y−N` au 31.12.`Y` (filtre `CH` déjà dans la requête),
  puis leurs codes par **`vat_codes::find_by_ids_for_company`** (`vat_codes.rs:203` ; `VatCode.activity_id`, 86-1a
  AC-11) — **non** par `vat_form::codes_des_lignes`, qui rend des `CodeDuFormulaire` sans `activity_id` ; ne retenir
  que les lignes de rôle `base` dont le code porte une `activity_id` — **aucune requête neuve sur
  `journal_entry_lines`** ;
- les taux nets de l'année `Y` (`vat_net_rates::list_for_company_year`, 86-1a AC-13) et les activités de la société
  (`vat_activities::list_by_company`, générique en `Executor` — 86-1a AC-12 —, donc lisible sur l'instantané ;
  recontrôlé à T0) ;

puis appelle `calculer_parts`. Test d'intégration `kesh-db` (`crates/kesh-db/tests/vat_activity_shares_repository.rs`)
sur une base éphémère : lignes de deux sociétés (l'autre société n'entre pas), une ligne d'un code non d'activité
(n'entre pas), une ligne datée de `Y−N−1` (n'entre pas), une contre-passation (s'annule).

**AC-11 — Route `GET /api/v1/vat-activities/shares?year=AAAA`** (`crates/kesh-api/src/routes/vat_activities.rs`, fichier
de 86-1b, où 86-1b attend cette route — 86-1b, Dépendances) :

- **Tout rôle authentifié, clés d'API comprises, lecture seule**, montée avec les lectures de TVA
  (`crates/kesh-api/src/lib.rs:1455-1500`) ; **aucun outil MCP** (la liste des routes exposées au serveur MCP ne
  change pas ; vérifié à l'étape 0) ; société de l'appelant seulement (`current_user.company_id`).
- **Par le motif des services** (`crates/kesh-api/src/services/mod.rs`, R1 à R8 : la route lit les lignes des livres) :
  service neuf `crates/kesh-api/src/services/parts_activites.rs` — `acces.exiger(EXIGENCE_PARTS_ACTIVITES)?` en
  **première** instruction (constante nommée à côté du service, `Exigence { role_api: Role::Consultation, portee_mcp:
  None }` : le rôle de la route, et « jamais servi au MCP », ce que dit « aucun outil MCP »), lecture par la `Lecture`
  sur un `ReadSnapshot`, jour de Zurich par `lecture.aujourd_hui()`, aucune écriture (R4) ; le handler de `routes/`
  ne garde que `annee_du_chemin` et la présentation. R7 : un test de refus (canal MCP, avant toute lecture) et un contrôle
  positif exécuté sur une `Lecture` en lecture seule ; `tests/services_motif.rs` relu à T0 (la route ne trace pas :
  hors table des traces) (C-3-17).
- `year` **requis** : absent, vide ou hors 1000 à 9999 → `400 VALIDATION_ERROR` nommant `year`, par
  `annee_du_chemin` (`vat_settings.rs:321`) ; aucun autre paramètre lu.
- **Coexistence avec `/api/v1/vat-activities/{id}`** (86-1b, AC-4) : le segment statique `shares` ne doit jamais être lu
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
  positif, `netRate: null` sans taux de l'année. En effective, `activities` ne liste que les activités demandées par le
  paramètre `activites` de l'AC-9 (sans chiffre, un code d'activité y étant refusé) et `warnings` est vide. **En
  `flat_rate`**, `activities` porte les parts et les taux et `warnings` est vide (C-0-13 ; ex-86-6, AC-17).
- **Aucune écriture, aucune entrée d'audit** (lecture ; C-3-12).
- Tests e2e (`crates/kesh-api/tests/vat_activity_shares_e2e.rs`) : forme exacte ; `year` manquant, `abc`, `999`,
  `10000` → `400` nommant `year` ; société B ne voit rien de A ; rôle Consultation → `200` ; clé d'API → `200` ;
  sans authentification → `401` ; année en effective → `200`, `warnings: []` ; année en `flat_rate`, activité à 30 % sans taux propre → `200`, parts,
  `warnings: []` (et la même en `net_tax_rate` → avertissement : sonde positive) ; parts 89/11 avec taux non propre →
  avertissement ; caducité depuis l'année demandée.

**AC-12 — Parts à l'écran des activités.** Sur l'écran *Paramètres → TVA → Activités* de 86-2 (page réservée à
l'Administrateur, `frontend/src/routes/(app)/settings/vat/+page.ts`), **dans la zone que 86-2 a réservée** (86-2,
C-2-13 et D-2 : la zone vide `<div data-testid="vat-activities-shares-slot">` de `VatActivitiesSection`, sous la liste,
**sans prop ni `{#snippet}`** ; 86-3 y monte lui-même `<VatActivitySharesPanel {years} />`, `years` étant déjà une prop de
la section) — **aucune cellule ajoutée aux lignes de la liste de 86-2** (C-2-13 : le
panneau est un tableau à lui ; une cellule par ligne serait du balisage mort), aucune mise en page déplacée ; le montage
dans la zone se relit au code à T0 :

- composant `frontend/src/lib/features/vat-activities/VatActivitySharesPanel.svelte` (répertoire de 86-2), monté dans
  la zone : il porte le **sélecteur d'année** (années réglées de la société, reçues de 86-2 par `years` ; par défaut
  l'année de `todayLocal()` — `$lib/shared/utils/local-date`, comme `features/vat-settings/VatSettingsScreen.svelte:93` — si elle est
  réglée, sinon la plus récente), le badge « provisoire » quand `provisional`, le chargement de `GET …/shares` et ses
  états ;
- **son propre tableau**, une ligne par activité de la réponse (`activities`, dans l'ordre de la réponse),
  `data-testid="vat-activity-shares-row-<activityId>"` : numéro et libellé (`activityNumber`, `label`, **lus de la
  réponse**, aucune seconde lecture des activités), marque « inactive » si `active: false`, chiffre d'affaires TVA
  comprise (`formatSwissAmount(new Big(v))`, `journal-entries/balance.ts:244`, comme `vat-recoding.ts:540`), part
  (`—` si `null`) et taux net de l'année, l'une et l'autre **en forme française à virgule** (C-3-24 : « 8,1 % », espace
  insécable avant « % » ; le nombre par `tauxCourt(valeur, locale)`, `vat-codes/vat-code-select.ts:168`, réemployée,
  puis le « % » **par la clé de catalogue `vat-activities-shares-percent = { $value } %`**, écrite selon l'usage de
  chaque locale — en `fr-CH`, espace insécable (U+00A0) **écrite dans le catalogue** ; les autres locales suivent leur
  usage —, **jamais un « % » ni une espace écrits dans le code**. Les catalogues de la branche ne servent pas de modèle
  pour l'espace : au commit de cette fiche, `vat-codes-select-option`, `…-no-box` et `…-foreign` portent `{ $rate } %` avec
  une espace ordinaire en `fr-CH` et en `de-CH` (`{ $rate }%` en `it-CH` et en `en-CH`) ; 86-2, qui précède, passe les trois
  gabarits `fr-CH` à l'espace insécable (86-2 C-2-19), le `de-CH` gardant sa forme ; jamais `formatVatRate`, qui rend « 8.10% », ni une seconde mise en forme), et « propre » / « autre activité »
  / « aucun taux » ;
- sous le tableau, les avertissements, **un par ligne**, texte qui nomme l'activité (numéro et libellé lus de la
  réponse par `activityId` : toute activité d'un avertissement y figure — au-delà du seuil elle a un chiffre, caduque
  elle a un taux de l'année, AC-9) et la règle (« dépasse 10 % sans taux propre : un taux propre est exigé (art. 86
  al. 1 OTVA) » ; « sous le seuil trois périodes de suite : taux propre caduc au début de 2027 (art. 86 al. 4
  OTVA) » ; « … caduc depuis le début de 2026 »), le seuil et le nombre de périodes **lus de la réponse**
  (`thresholdPct`, `periodsBeforeLapse`, `lapsedFrom`), jamais écrits en dur — ni dans le code, ni dans les catalogues :
  les textes portent les variables `{ $threshold }` (rendue par `tauxCourt`, « 10 », le « % » étant écrit dans le texte du catalogue selon la locale : « 10 % »),
  `{ $periods }` et `{ $year }` (année passée **en chaîne**, jamais groupée : « 2027 », non « 2 027 »), les exemples
  ci-dessus n'étant que le rendu ;
- **le texte d'un avertissement annuel se construit hors du composant** (reprise 86-5b P1) : une fonction pure
  exportée `vatActivityWarningText(w, activite, reponse, locale)` de `vat-activities-labels.ts` (à côté de la table et
  de `warningText` de 86-2), qui prend l'avertissement (`lapsedFrom` compris), l'activité de la réponse
  (`activityNumber`, `label`), `year`, `thresholdPct` et `periodsBeforeLapse` de la réponse (`year` comparé à
  `lapsedFrom` choisit « caduc au début de » ou « caduc depuis le début de »), et rend la phrase ; le panneau l'appelle sans rien écrire de
  plus, et le formulaire de la période (86-5b, AC-9 (b)) l'appelle avec la même réponse, sans second libellé. Test
  Vitest dans `vat-activities-labels.test.ts` (les deux codes, avec activité résolue, seuil « 10 » et « 10,5 » rendus
  « 10 % » et « 10,5 % » en `fr-CH`, l'espace attendue étant l'insécable U+00A0, non une espace ordinaire ; les deux
  variantes de la caducité) ; `getVatActivityShares` est exporté de `vat-activities.api.ts` pour le même
  réemploi ;
- année en effective ou non réglée : une phrase « Les parts ne se calculent qu'en TDFN ou au taux forfaitaire. »,
  aucun tableau ; année **au taux forfaitaire** : le tableau des parts, avec la phrase « Les avertissements des 10 % et
  de la caducité (art. 86 OTVA) ne valent que pour la TDFN. » (C-0-13) ;
- erreur de chargement : message et bouton *Réessayer* (patron des écrans de TVA).

**Règle d'interface du 10.12 (C-0-22), classement de ce que la story prescrit à l'écran** (C-3-25) : le panneau des
parts est une **section de la page** *Paramètres → TVA → Activités*, non une fenêtre ; il porte **un seul champ**
(le sélecteur d'année) et n'est pas un formulaire d'écriture ; **aucun dialogue, aucune fenêtre de création ni de
confirmation** n'est prescrit par la story (les avertissements de saisie sont des notifications, AC-14 ; les avertissements
annuels, des lignes de texte du panneau). Aucune fiche à historique : pas de page entière à prévoir. Rien à corriger,
et un dialogue ajouté plus tard à la story se classerait avant d'être écrit.

Client `getVatActivityShares(year)` dans `vat-activities.api.ts` et types dans `vat-activities.types.ts` (fichiers de
86-2, aucun second client). Textes des avertissements annuels : **les deux entrées neuves**
(`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`) s'ajoutent à la table `VAT_ACTIVITIES_WARNING_LABELS` de
86-2 (`vat-activities-labels.ts`, forme G28 : une entrée par ligne, clé littérale, aucun commentaire dans le bloc) —
**pas une seconde table** ; `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH`, avertissements de **saisie**,
vont à `VAT_ENTRY_WARNING_LABELS` (AC-13).

**AC-13 — Avertissements de saisie à l'écran.** `VAT_ENTRY_WARNING_LABELS` (`vat-entry-warnings.ts:21`) reçoit deux
entrées (`net-rate-missing`, `net-rate-method-mismatch`) ; le texte nomme la ligne du formulaire, l'année et
l'activité **quand elle est connue** (C-3-16). `vatWarningText(w, rangs, parId?)` reçoit, en troisième paramètre
facultatif, la résolution d'un `activityId` par le **magasin des activités de 86-2** (`ActivitesDeLaSociete.parId(id)`, rendant `{ activityNumber, label }` ou `undefined`,
`vat-activities/vat-activities-store.svelte.ts`, 86-2 C-2-4 et D-2 ; `GET /vat-activities` est ouvert à tout rôle,
86-1b AC-4) ; la fonction reste pure et ne charge rien. Activité résolue : « Ligne 1 : l'activité 12345 Conseil n'a
pas de taux net pour 2026 (à saisir sous Paramètres → TVA → Activités) » ; « Ligne 1 : le taux net 2026 de l'activité
12345 Conseil est de la méthode Taux forfaitaire, qui n'est pas celle de l'année » (`rateMethod` par
`vatMethodLabel`, `$lib/shared/utils/vat-method-label.ts:31`). Non résolue (magasin non chargé, en erreur, activité
absente, ou site sans résolveur) : « l'activité de ce code » à la place du numéro et du libellé, sans erreur. Type
`VatEntryWarning` (`journal-entries.types.ts:67`) élargi des champs facultatifs `activityId`, `year`, `rateMethod`.
**Un seul site de texte** : `vatWarningText`, par lequel passent **tous** les affichages
(`grep -rn "vatWarningText" frontend/src`) — avec le résolveur : les notifications de `JournalEntryForm.svelte:1175`
et de `routes/(app)/journal-entries/[id]/+page.svelte:508`, la liste de l'assistant (`journal-entries/vat-assistant.ts:423`,
`journal-entries/VatAssistant.svelte:708`), où le magasin est déjà chargé par `VatCodeSelect` dès qu'un code d'activité figure dans
ses options (86-2 C-2-4 ; aucun chargement neuf) ; sans résolveur (repli) : le compte rendu d'acceptation des
prestataires et du rapprochement (`provider/VatAcceptWarnings.svelte:27`, Story 82-5b, qui reçoit les deux codes
neufs : § Contexte) et le recodage (`vat-recoding.ts:575`, qui ne les reçoit pas : C-3-2). Tests Vitest dans
`vat-entry-warnings.test.ts` (avec et sans résolveur, activité introuvable).

**AC-14 — Les parts ne s'affichent pas au formulaire d'écriture, et l'avertissement n'y porte pas de lien** (C-3-8,
C-3-16) : seul l'avertissement de ligne de l'AC-13 y paraît, comme les deux existants — une notification
(`toast.warning(texte)`) ou une ligne de texte, qui ne portent pas de lien — ; l'écran des activités est réservé à
l'Administrateur, un lien serait mort pour tout autre rôle. C'est le **texte** qui dit où saisir le taux. Test Vitest :
le texte de `net-rate-missing` nomme « Paramètres → TVA → Activités ».

**AC-14b — Un prédicat de méthode commun à l'écran d'écriture** (reprise 86-4b P1 ; C-3-26, Q-3-6). L'écran écrit deux fois
« TDFN ou taux forfaitaire » : `JournalEntryForm.svelte:553-557` (`flatMethod`, qui commande l'avis
`journal-entries-vat-notice-net-tax-rate`, l. 1855) et `LineAttributesDialog.svelte:178`
(`vatMethod === 'net_tax_rate' || vatMethod === 'flat_rate'`, l. 504). La story pose **une** fonction pure
`methodeAuTauxNet(method: VatMethod | null | undefined): boolean` (`VatMethod` de `./vat-settings.types`, même
répertoire ; `undefined` admis parce que `JournalEntryForm.svelte:556` lit `statusNow.setting?.method`) dans `frontend/src/lib/features/vat-settings/net-rate-method.ts` (fichier
**neuf** à cet instant : 86-4b y ajoute `auTauxNet`, qui l'appelle et y joint assujettissement, année réglée et contre-prestation
`agreed`), miroir de `VatMethod::impot_au_decompte` (C-3-23), et les deux sites l'appellent : **aucun comportement ne
change** (ni l'avis ni la condition des cellules ; la condition de contre-prestation de 86-4b n'est **pas** ajoutée à l'écran
d'écriture, Q-3-6). Test Vitest (`net-rate-method.test.ts`, neuf) : les trois méthodes, `null` et `undefined` ; les tests existants des deux
composants passent inchangés (`grep -rn "net_tax_rate\|flat_rate" frontend/src/lib/features/journal-entries` : plus de
comparaison littérale de ces deux méthodes dans `JournalEntryForm.svelte` ni `LineAttributesDialog.svelte` ; le type de
`journal-entries.types.ts:109` reste tel quel).

### D. Textes, documentation, captures

**AC-15 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), **un bloc
« Story 86-3 »** dans chaque catalogue : deux clés `journal-entries-vat-warning-…`, les clés du panneau (titre,
colonnes du tableau, états, avertissements annuels, phrases hors TDFN et taux forfaitaire), sans clé de lien (AC-14) ; les textes des avertissements annuels portent `{ $threshold }`, `{ $periods }` et `{ $year }` (AC-12), **aucun `10` ni `3` littéral** de ces sens ; le « % » suit l'usage de chaque locale, en français avec une espace insécable avant lui (C-3-24), dans ces textes comme dans la clé `vat-activities-shares-percent` des cellules du tableau (AC-12). `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la source après l'ajout, jamais
incrémenté de confiance. Aucun nom de personne, d'entreprise ni de logiciel tiers dans les textes.

**AC-16 — Manuel FR** (`.tex` seulement, **aucun PDF** — § *Travailler à plusieurs développeurs*) :

- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, § « Code TVA des lignes »
  (`sec:code-tva-lignes`, l. 111) et paragraphe TDFN (l. 191-194) : le code d'activité proposé par l'équivalent du
  défaut du compte ; l'avertissement « pas de taux net pour l'année » (la saisie passe ; le formulaire de la période ne
  se calculera pas tant que le taux manque — 86-5a1) ; les acquisitions et les corrections en TDFN saisies en ligne de
  base, sans ligne de TVA, la ligne de correction (chiffre 415) portant **le montant de la correction** (86-5a1, C-5a-4, Q-5a-1,
  Q-5a-1) ;
- § « Recoder la TVA » (`sec:recodage-tva`, l. 494) : en TDFN, le code proposé est l'équivalent ; le recodage
  n'avertit pas d'un taux net manquant (C-3-2) ;
- la section des activités écrite par 86-2 (`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  § « Paramètres TVA ») : les parts affichées dans les deux méthodes, la règle des 10 % et de la caducité **pour la TDFN
  seulement**, les taux et les parts écrits à la française (« 8,1 % », espace insécable : `8,1~\%` au `.tex`), le caractère **à confirmer** des deux constantes (art. 86 OTVA, état 2025), « Kesh avertit, il ne bloque
  pas », la chaîne rompue par une année en effective ou au taux forfaitaire, la mention « provisoire », les parts
  calculées sur la date des écritures quelle que soit la façon de décompter (contre-prestations reçues : Epic 87,
  C-3-18), l'écran réservé à l'Administrateur alors que la route se lit à tout rôle ;
- **aucune figure neuve** (86-2, C-2-11 : les captures vont aux journaux de la story ; une figure peut s'ajouter à 86-9).

Le prompt de chaque passe de revue de code nomme le manuel et exige la vérification contre le code (§ *Le prompt d'une
passe doit NOMMER le manuel*).

**AC-17 — E2E Playwright** : spec neuve `frontend/tests/e2e/vat-tdfn-saisie.spec.ts`, montage par l'API (année en
TDFN comme `journal-entry-vat-codes.spec.ts:389`, activité, code d'activité et équivalence acceptés par les routes de
86-1b, défaut du compte de produit) :

1. formulaire d'écriture, date de l'année : le champ de code affiche l'équivalent (AC-2) ; enregistrement sans taux net
   → l'avertissement `VAT_NET_RATE_MISSING` s'affiche (texte nommant l'activité et *Paramètres → TVA → Activités*),
   l'écriture est enregistrée ;
2. taux net posé (non propre), deux activités 89/11 posées par l'API → le panneau affiche les parts et
   l'avertissement des 10 % ; le texte de l'avertissement et la colonne du taux portent le **séparateur français** (« 6,2 % »,
   « 10 % », non « 6.20 », « 10.00 »), contrôlé par `textContent()` de l'élément et une assertion sur la chaîne exacte (`toContain` avec U+00A0 avant « % ») :
   `toHaveText` et `toContainText` peuvent normaliser les espaces et ne pas distinguer U+00A0 d'une espace ordinaire
   (à vérifier à l'écriture du test) ;
3. année en effective sélectionnée → la phrase « ne se calculent qu'en TDFN… ».

**AC-18 — Captures** (thème clair, base de démonstration, sous `kesh-gate-logs/`, jointes au Dev Agent Record et au
prompt de revue) : le champ de code « équivalent pour la méthode » avec un code d'activité ; l'avertissement de taux
manquant après enregistrement ; le panneau des parts avec un avertissement des 10 % ; le panneau avec un avertissement
de caducité ; le panneau d'une année en effective ; le panneau « provisoire » ; le panneau d'une année au taux forfaitaire (parts, sans avertissement des 10 %) ; les captures montrent les taux et les parts en forme française à virgule (C-3-24).

**AC-19 — `docs/api-external.md`** : la route neuve (section « Activités et taux nets » de 86-1b, AC-10), forme, rôles, refus, « ajout » au contrat ; les deux avertissements de saisie au § « Lignes codées TVA »
(l. 546-547 ; la phrase « Deux codes (tableau au § 10) », l. 544, devient « Quatre codes ») et au tableau des avertissements (l. 3227-3228) ; la phrase du § « Recoder » sur le code d'activité
proposé. Mention « *depuis la release de l'Epic 86* ». Les chaînes décimales de la réponse (`"10.00"`, `"6.20"`) gardent le point : l'API ne formate pas (C-3-24).

## Tâches

- [ ] **T0 — Étape 0** : relire chaque ligne citée à la tête de branche du développement (C-0-1 : branche reprise des
  Epics 84 et 85) ; vérifier ce que 86-1a, 86-1b et 86-2 ont réellement livré contre la section « Dépendances » ; écrire les
  écarts au Change Log, ligne lue citée. **Recontrôle de la clôture au plafond** (validation P8) : le montage dans la zone
  `vat-activities-shares-slot` de `VatActivitiesSection.svelte` (sans prop ni snippet, 86-2 C-2-13) et l'espace insécable
  des trois gabarits `fr-CH` du sélecteur à taux (86-2 C-2-19), chacun cité au Change Log par la ligne lue.
- [ ] **T1 — Tests de garde de l'existant** (AC-1, AC-3, AC-8) : écrire les tests ; ils passent sans code neuf
  (sinon : défaut à corriger, écrit au Change Log).
- [ ] **T2 — Règle pure de saisie** (AC-4) : tests d'abord, puis `avertissements_taux_net_des_lignes`, variantes et champs.
- [ ] **T3 — Dépôt** (AC-5, AC-6, AC-7) : `lire_taux_nets_in_tx` appelée par `controler_tva_in_tx` **et** par l'assistant
  (avant son `rollback`, AC-6), fonction pure après les contrôles, forme JSON ; tests e2e.
- [ ] **T4 — Calcul des parts** (AC-9) : tests d'abord, module `vat_activity_shares.rs`.
- [ ] **T5 — Lecture des parts, service et route** (AC-10, AC-11) : `lire_parts`, `services/parts_activites.rs` (motif des
  services, R1 à R8), handler ; tests d'intégration, de service (refus MCP, `Lecture`) et e2e.
- [ ] **T6 — Écran** (AC-2, AC-12, AC-13, AC-14, AC-14b) ; Vitest.
- [ ] **T7 — Textes et documentation** (AC-15, AC-16, AC-19) ; `sitesTotal` recompté.
- [ ] **T8 — E2E et captures** (AC-17, AC-18).
- [ ] **T9 — Gates** (§ Gates) et Dev Agent Record (décomptes recomptés, périmètre déclaré).

## Dev Notes

### Ce que cette story ne fait pas

- Le **formulaire** TDFN et son blocage `VAT_NET_RATE_MISSING` : 86-5a1 ; `VAT_NET_RATE_FROZEN` : 86-5a2.
- Les **documents** en TDFN : 86-4a et 86-4b (ils reçoivent les avertissements de saisie sans geste, § Contexte).
- La création des activités, des taux nets, des codes d'activité et des équivalences proposés : 86-1a, 86-1b, 86-2.
- Tout changement de `proposer_code` (l'Epic 85 y branche l'article et 86-4a, AC-9, étend ce rang à l'équivalence :
  zone partagée, ne pas y toucher).
- L'écriture de décompte TDFN (ex-86-7, epic « Comptabiliser et payer ») et les écritures de transition de méthode
  (ex-86-8, Epic 87).
- L'avertissement de taux net au **recodage** (C-3-2).

### Séquence de `controler_tva_in_tx` après la story

1. statut de la date (inchangé) ; 2. codes lus (inchangé ; garder les `VatCode` pour leur `activity_id`) ; 3. taux
légaux (inchangé) ; 4. `core::controler_lignes` → refus ou avertissements (inchangé) ; 5. **neuf** : si
`Assujetti` en `NetTaxRate`/`FlatRate` (`impot_au_decompte`, C-3-23) et au moins un code d'activité, lire les taux nets `(activités, année de la
date)` et ajouter `avertissements_taux_net_des_lignes`. Un refus au point 4 ne lit jamais les taux nets.

### Pièges

- **L'assistant ferme sa transaction avant les contrôles** (`journal_entries.rs:1575`, avant `:1626`) : la lecture des
  taux nets s'y fait avant le `rollback` (AC-6).
- **`codes_des_lignes` n'a pas d'`activity_id`** (`CodeDuFormulaire`) : lire les codes par `find_by_ids_for_company`
  (AC-10).
- **Un seul prédicat de méthode** : « `NetTaxRate` ou `FlatRate` » s'écrit `VatMethod::impot_au_decompte` (C-3-23),
  jamais un `matches!` de plus.
- **Un seul nom par fonction** : `avertissements_taux_net` est déjà celui de 86-1a (AC-10) ; ici
  `avertissements_taux_net_des_lignes`.
- **Les avertissements de saisie sont des notifications** (`toast.warning(texte)`) : pas de lien, le texte dit l'écran
  (AC-14).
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
| unitaire `kesh-core` | `vat_lines_tests.rs` (avertissements de taux net) ; `vat_activity_shares_tests.rs` (neuf) ; `impot_au_decompte` (test à côté de `VatMethod`, C-3-23) | 4, 9 |
| unitaire `kesh-db` | `repositories/vat_lines.rs` (forme JSON) | 7 |
| intégration `kesh-db` | `crates/kesh-db/tests/vat_activity_shares_repository.rs` (neuf) | 10 |
| e2e `kesh-api` | `journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `vat_recoding_e2e.rs`, `vat_activity_shares_e2e.rs` (neuf) | 1, 3, 5, 6, 8, 11 |
| service `kesh-api` | refus du canal MCP avant toute lecture, contrôle positif sur une `Lecture` (R7 ; fichier de tests du service, ou `services_motif.rs` si la garde l'impose, T0) | 11 |
| Vitest | `vat-code-select.test.ts`, `net-rate-method.test.ts` (neuf), `vat-entry-warnings.test.ts`, `VatActivitySharesPanel.test.ts` (neuf), `vat-activities.api.test.ts`, `vat-activities-labels.test.ts` (table de 86-2 complétée, `vatActivityWarningText`) | 2, 12, 13, 14, 14b |
| Playwright | `frontend/tests/e2e/vat-tdfn-saisie.spec.ts` (neuf) | 17 |

Chaque test neuf de règle **rougit sans le code** (écrit avant ; le Change Log nomme le rouge constaté).

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

1. `>` → `>=` dans la comparaison au seuil (borne 10,00 % de l'AC-9).
2. Comparaison sur la part **arrondie** au lieu du produit exact (cas 10,004 %).
3. Retrait de la condition `own_rate = false` de `AuDelaDuSeuil` (taux propre au-delà du seuil → avertirait).
4. Une année en effective **ne rompt plus** la chaîne de caducité.
5. Le débit n'est plus soustrait (diminution, Q-0-2).
6. `avertissements_taux_net_des_lignes` ne teste plus la méthode (avertirait en effective) — et, au dépôt, les taux nets lus
   hors TDFN (le test « effective → aucun avertissement » doit rougir au niveau e2e aussi).
7. Rang de l'avertissement pris sur la première ligne du groupe au lieu de la première ligne `base`.
8. Seuil écrit en littéral `10` dans `vat_activity_shares.rs` au lieu de la constante : la garde (test d'égalité avec
   `kesh_vat::droit`) ne rougit pas d'elle-même — d'où un `grep` de contrôle au Change Log
   (`grep -nE "\b(10|3)\b" crates/kesh-core/src/accounting/vat_activity_shares.rs`, occurrences triées à la main).
9. Le filtre de méthode des avertissements annuels retiré (`FlatRate` avertit des 10 % comme `NetTaxRate`) : le test
   « année `FlatRate`, 30 % sans taux propre » et l'e2e de l'AC-11 rougissent (C-0-13).
10. Le filtre de méthode du taux retiré de `AuDelaDuSeuil` (un taux `flat_rate` propre en TDFN n'avertirait pas) : le test « taux `flat_rate` propre » de l'AC-9 rougit.

### Inventaire des sites non résolus (classe : « où une ligne d'activité est jugée sans lire son taux net »)

| Site | Lit le taux net ? | Statut |
|---|---|---|
| création / modification d'écriture (`journal_entries.rs:938`, `:2916`) | oui (AC-5) | résolu |
| geste « attributs de ligne » (`line_attributes.rs:711`) | oui (AC-5) | résolu |
| assistant de TVA (`routes/journal_entries.rs:1626`) | oui (AC-6) | résolu |
| recodage, `check` et application (`vat_recoding.rs:811`, `:1134`) | non | **angle mort assumé** (C-3-2), écrit au manuel |
| contrepartie de rapprochement (`routes/contrepartie_tva.rs`, Story 82-5a) | n'écrit pas : proposition et plan seulement (`proposer_code_du_defaut`, `:281`, `:350`) ; l'écriture est créée par `routes/reconciliation.rs` via `journal_entries::create` | résolu (relu à T0) |
| imports de prestataires et propositions du rapprochement (acceptation, 82-5b) | oui : `provider_accept.rs:1892` écrit par `journal_entries::create_in_tx`, `:1896` relaie `vat_warnings` | résolu sans geste |
| documents (86-4a) | par la création d'écriture | résolu sans geste |
| contre-passation | non (C-4-10 : recopie sans contrôle) | voulu, inchangé |

### Modules et taille (règle de splitting)

`kesh-core` (deux modules), `kesh-db` (deux dépôts), `kesh-api` (un service, une route, un appel à l'assistant),
`frontend` (un composant, deux tables de textes), `kesh-i18n` (catalogues), documentation — six modules au sens de la
règle.

### Dérogation à la règle de splitting

**Motif : l'arbitrage C-0-15 du registre** (borne de dix stories fixée au kickoff), repris par **C-0-18** (fin de la cascade), non un argument sur les modules :
la story touche six modules au sens de la règle (§ précédent). Deux contreparties, tenues par cette fiche :

1. **Développement en deux temps stricts**, chacun avec son commit et sa revue de code complète : **(i) serveur** — AC-1, AC-3 à
   AC-11, T0, T2 à T5 (T1 pour AC-1, AC-3, AC-8 ; tests `kesh-core`, `kesh-db`, `kesh-api`) ; **(ii) écran, textes, documentation, E2E** — AC-2 (test Vitest de la proposition, numéroté tôt mais sans test serveur), AC-12 à
   AC-19, T6 à T8 et les captures. Les gates (T9) valent pour chaque temps : nextest complète au temps (i) (dépôts
   `kesh-db`) ; gate frontend et E2E partiel au temps (ii).
2. **Aucun découpage, quel que soit le signal.** La borne de dix stories est atteinte (C-0-18). Un signal (défaut recyclé ou dispersion) se déclare au Project Lead, sans sortie de story ni renommage en 86-3a ou 86-3b ; la fiche sépare ses deux temps, chacun avec sa revue de code complète. *(Rédaction P3 : remplace le point 2 de la P2, qui prévoyait un découpage en 86-3a et 86-3b, contraire à C-0-18.)*

*(Validation P2 : **trois défauts recyclés relevés** — M1 à M3 de son entrée au Change Log, nés des remédiations M2, M3
et de la réécriture de la dépendance 86-4 de la P1. La contrepartie (2) est remplie ; *(annoté en P3 : C-0-18 a tranché, aucun découpage)* ; le découpage était à décider par
l'orchestrateur, qui ne peut plus retirer 86-7 ni 86-8, déjà sorties de l'epic — C-0-16, C-0-17.)*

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

**86-1a — Activités et taux nets : droit, règles, migration, dépôts** (fiche `86-1a-activites-taux-nets-domaine.md`,
née du découpage de 86-1, C-0-16 ; recontrôlée à la validation P2 contre ses AC-6, AC-10 à AC-13 et C-1-10, à
recontrôler au code à l'étape 0) — cette story attend :

1. `VatCode.activity_id: Option<i64>` lu par `vat_codes::find_by_id_for_company` et `find_by_ids_for_company`
   (86-1a, AC-11 ; sinon, la story l'ajoute à l'entité et aux deux `SELECT`, et le dit au Change Log) ; `VatNetRate`
   et `fn method() -> Option<VatMethod>` (AC-11). **Aucun `activity_id` dans `CodeLu`** (C-3-1).
2. `vat_net_rates::list_for_company_year(executor, company_id, year)` (86-1a, AC-13, **seule** lecture des taux nets
   de cette story ; `find_for_activity_year` n'y est pas appelée, 86-1a C-1-20 ; générique en `Executor`, non verrouillante ; colonnes `activity_id`, `method`, `rate`, `own_rate`) ; et
   `vat_activities::list_by_company(executor, company_id, include_inactive)` (`id`, `activity_number`, `label`,
   `active`), **générique en `Executor`** (86-1a, AC-12), lisible sur l'instantané.
3. `kesh_vat::droit::SEUIL_PART_ACTIVITE_PCT` (`u32`, `10`, pour-cent entiers) et `PERIODES_AVANT_CADUCITE` (`u32`,
   `3`, années) — 86-1a, AC-6 — et leur entrée au registre `CONSTANTES_A_CONFIRMER`.
4. `vat_activities::avertissements_taux_net(method, methode_de_l_annee)` (86-1a, AC-10, publique), appelée par
   `avertissements_taux_net_des_lignes` (AC-4) : le prédicat « le taux est d'une autre méthode que l'année » n'est écrit
   qu'une fois.

**86-1b — Activités et taux nets : routes, codes d'activité, proposition** (fiche `86-1b-activites-taux-nets-routes.md`,
C-0-16 ; dépend de 86-1a) — cette story attend :

1. Les routes `POST /api/v1/vat-activities`, `PUT /api/v1/vat-activities/{id}/net-rates/{year}` (86-1b, AC-4), la
   création d'un code d'activité (`activityId` sur `vat-codes`, AC-3) et de son équivalence (`equivalences` existant) —
   pour les tests et l'E2E.
2. Le fichier `crates/kesh-api/src/routes/vat_activities.rs`, où entre la route `…/shares` (86-1b, Dépendances), et
   `GET /api/v1/vat-activities/{id}` monté de sorte que `/api/v1/vat-activities/shares` reste atteignable (même
   routeur de lecture, segment statique prioritaire).
3. La règle `valider_code` : un code d'activité n'est valide que pour `net_tax_rate` / `flat_rate` (86-1b, AC-2 ;
   fondement de l'AC-3.3) ; un taux d'une autre méthode que l'année est admis et **averti** (C-1-10 ; 86-1a AC-10,
   86-1b AC-4), ce que l'AC-5 exerce.
4. `VAT_NET_RATE_METHOD_MISMATCH` existe déjà à la route des taux nets sous la forme `{ code, params: { year, method,
   yearMethod } }` (86-1b, AC-4) ; la forme des avertissements d'une écriture est celle de l'AC-7 (C-3-22).

**86-2 — Activités et taux nets, l'écran** — cette story attend : l'écran *Paramètres → TVA → Activités*, son
répertoire `frontend/src/lib/features/vat-activities/` (client, types), la **zone réservée** aux parts
(86-2, C-2-13 et D-2 : zone vide `vat-activities-shares-slot` de `VatActivitiesSection`, sans prop ni snippet, où 86-3
monte `VatActivitySharesPanel` avec `years` ; aucune cellule par ligne), la
table `VAT_ACTIVITIES_WARNING_LABELS` (forme G28) que cette story complète, son client et ses types, le **magasin des
activités** (`vat-activities-store.svelte.ts`, C-2-4, chargé par `VatCodeSelect`), réemployé pour nommer l'activité
d'un avertissement **de saisie** (AC-13), et sa spec E2E. Le panneau nomme l'activité d'un avertissement **annuel** par
la réponse de la route (AC-12), sans le magasin.
`VAT_NET_RATE_MISSING`, avertissement de saisie, va à `VAT_ENTRY_WARNING_LABELS` (AC-13), non à la table des
activités : 86-2 (D-2) le dit désormais. 86-2 aligne aussi sur l'espace insécable les trois gabarits `fr-CH` existants du
sélecteur qui portent un taux (C-2-19) : le libellé d'un code d'activité au sélecteur, que l'AC-2 et l'AC-17 constatent,
porte donc U+00A0 avant « % » en `fr-CH`.

**86-4a — Documents en TDFN, serveur** (fiche `86-4a-documents-tdfn-serveur.md`, née du découpage de 86-4, C-0-17) —
attend de 86-3 (86-4a, AC-11 et Dépendances) que `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` soient
calculés **dans** `journal_entries::create_in_tx` (AC-5 : `controler_tva_in_tx` appelle `vat_lines::lire_taux_nets_in_tx`
puis `avertissements_taux_net_des_lignes`) et rendus par `JournalEntryWithLines.vat_warnings`, sous la forme de l'AC-7
(`activityId`, `year`, `group`, et `rateMethod` pour le second) : 86-4a **les relit** de l'écriture écrite, sans
appeler ces fonctions ni relire un taux net. Ce sont des avertissements, aucun refus. 86-4a pose le prédicat
`VatMethod::impot_au_decompte` (AC-1) et le réemploie s'il existe : c'est cette story qui le pose la première (C-3-23).
**86-4b** (écran des documents) affiche ces deux codes comme les avertissements de document de l'Epic 85 (86-4b,
AC-4) ; leurs textes sont ceux de l'AC-13 (`VAT_ENTRY_WARNING_LABELS`, `vatWarningText`), à réemployer sans second
libellé (signalé à 86-4b). 86-3 pose aussi `methodeAuTauxNet` (`vat-settings/net-rate-method.ts`, AC-14b, C-3-26) : 86-4b l'appelle dans `auTauxNet` au lieu de créer le fichier.

**86-5a1 (et 86-5a2) — Formulaire TDFN, calcul** — peut réemployer `avertissements_taux_net_des_lignes` / la lecture des taux nets de l'AC-5
et `calculer_parts` pour les avertissements de sa réponse, sans recopier les parts à l'écran (C-0-19) ; 86-3 n'attend rien de 86-5a1 ni de 86-5a2.

**86-5b**, **ex-86-7** (écriture de décompte TDFN, epic « Comptabiliser et payer », C-0-16), **ex-86-8**
(transitions de méthode, Epic 87, C-0-17) — aucune attente. **ex-86-6 (taux forfaitaires, epic de suite, C-0-18)** — la story traite `FlatRate` comme `NetTaxRate`
pour la proposition du code (méthode de l'année, D-4 de ex-86-6), les avertissements de saisie et le calcul des parts, **mais
non** pour les avertissements des 10 % et de la caducité (C-0-13, Q-6-2, AC-17 de ex-86-6) ; ex-86-6 n'a donc rien à
modifier dans `calculer_parts`.

**Epic 85** — touche `vat_lines.rs` (article dans `proposer_code`) : 86-3 n'y modifie pas `proposer_code` ; ses
ajouts (fonction neuve, variantes) se placent après `controler_lignes` pour limiter les conflits. Rien d'autre attendu.

**Epic 84** — aucune attente (lecture seule ; aucun gel concerné : la story n'écrit rien).

## Choix autonomes et questions produit

- **C-3-1** — Les avertissements de taux net se calculent par une **fonction pure séparée**
  (`avertissements_taux_net_des_lignes`), qui reçoit `code → activité` et `activité → taux net`, plutôt que par un champ
  `activity_id` ajouté à `CodeLu` et un passage dans `controler_lignes`. Motif : 32 constructions de `CodeLu` dans
  dix fichiers ; `controler_lignes` reste inchangé pour l'Epic 85. Alternative : champ sur `CodeLu`. Réversible.
- **C-3-2** — Les avertissements de saisie passent par `controler_tva_in_tx` (création, modification, geste
  « attributs de ligne ») et par l'assistant ; **pas** par le recodage ni l'appariement, qui appellent le cœur
  directement. Motif : le recodage pose des codes en lot sur des écritures passées ; le formulaire (86-5a1) bloquera la
  période et la concordance le montrera. Angle mort écrit au manuel. Alternative : l'ajouter au `check` du recodage
  (une lecture de taux par écriture du lot).
- **C-3-3** — Un avertissement **par groupe**, au rang de sa première ligne `base`, comme `VAT_RATE_MISSING_AT_DATE`
  (un par groupe). Alternative : un par ligne.
- **C-3-4** — Le total de l'année est la somme des chiffres **des activités** (lignes `base` des codes d'activité,
  crédit moins débit, contre-passations et codes inactifs compris, juridiction `CH`). Voir Q-3-1.
- **C-3-5** — « Au-delà du seuil » est strict (`>`, « dépasse », art. 86 al. 1) ; « sous le seuil » en est la
  négation (`≤`). Comparaisons sur valeurs exactes.
- **C-3-6** — Caducité en deux variantes (caduc depuis l'année demandée ; caduc au début de la suivante, l'année
  demandée comprise, éventuellement provisoire) ; la chaîne se rompt sur une année hors TDFN (effective, taux forfaitaire), non réglée
  ou sans chiffre. Alternative : une seule variante (on manquerait le taux déjà caduc quand l'année courante remonte
  au-dessus du seuil).
- **C-3-7** — Module neuf `vat_activity_shares.rs` dans `kesh-core`, distinct du module des règles d'activité de 86-1a,
  pour que les deux fiches ne se marchent pas dessus. Réversible.
- **C-3-8** — Les parts ne s'affichent pas au formulaire d'écriture (le tableau des stories de l'epic dit « affichage
  à l'écran des activités et au formulaire d'écriture ») : elles sont annuelles, et une saisie ne les change qu'à la
  marge ; le formulaire montre l'avertissement de ligne, dont le texte dit où saisir le taux (C-3-16). Alternative : un encadré des parts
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
  contrôles l'admettent, la ligne `tax` est refusée au rang 5) ; l'impôt au taux légal est compté par 86-5a1. *Réponse
  retenue* : oui ; 86-5a1 recontrôle ce comptage.
- **Q-3-3** — **« Trois périodes »** de l'art. 86 al. 4 : trois **années civiles** consécutives en TDFN
  (la période fiscale est l'année civile, `droit-tva.md` § 3.1). *Réponse retenue* : oui, constante
  `PERIODES_AVANT_CADUCITE`, à confirmer.
- **Q-3-4** — Une activité **sans aucun taux** pour l'année et au-delà du seuil : avertie des 10 % en plus du
  `VAT_NET_RATE_MISSING` de ses lignes. *Réponse retenue* : oui (un taux absent n'est pas un taux propre).
- **Q-3-5** — Les 10 % et la caducité (art. 86 OTVA) visent les **taux de la dette fiscale nette** ; s'appliquent-ils
  aux **taux forfaitaires** (art. 97-100 OTVA) ? *Réponse retenue (arbitrage de l'orchestrateur, C-0-13, dans le sens de
  ex-86-6 Q-6-2)* : **non** — la règle lue est celle de la TDFN ; les parts restent calculées et affichées au taux
  forfaitaire, sans avertissement des 10 % ni de caducité. Réversible par le filtre de méthode de `calculer_parts`
  (règles 3 et 4 de l'AC-9). *(Réponse d'origine de la fiche : « oui, même mécanique », remplacée à la validation P1.)*
- **Q-3-6** — La **condition de contre-prestation** (`agreed`) de 86-4b s'applique-t-elle aussi à l'avis de méthode de
  l'écran d'écriture ? *Réponse retenue* : **non** — l'écriture se date et se saisit de la même façon que la
  contre-prestation soit convenue ou reçue (C-3-18), l'avis n'est pas celui des documents ; seul le prédicat de méthode est
  commun (AC-14b, C-3-26). À confirmer avec le décideur ; réversible.

- **C-3-16** — **Aucun lien dans l'avertissement de saisie ; l'activité nommée par le magasin de 86-2 quand il est
  chargé.** Les avertissements d'une écriture s'affichent en notifications (`toast.warning(texte)`,
  `JournalEntryForm.svelte:1175`, `[id]/+page.svelte:508`) et en lignes de texte (assistant, compte rendu
  d'acceptation) : aucun ne porte de lien, et l'écran des activités est réservé à l'Administrateur. Le texte nomme la
  ligne, l'année, l'écran où saisir le taux, et l'activité résolue par le magasin des activités de 86-2 (C-2-4 : chargé
  par `VatCodeSelect`, lecture ouverte à tout rôle), sinon « l'activité de ce code » ; l'API rend `activityId`.
  Alternative : un bouton d'action de la notification ; un chargement des activités par chaque site d'affichage.
  Réversible : oui. *(Rédaction de la validation P1 : « il ne nomme pas l'activité », sur la prémisse fausse que le
  formulaire et l'assistant ne chargent pas la liste des activités, « réservée à l'écran de l'Administrateur » —
  rectifiée en P2 : 86-1b AC-4 ouvre `GET /vat-activities` à tout rôle, 86-2 C-2-4 la charge au sélecteur.)*
- **C-3-17** — **La route des parts suit le motif des services** (`services/mod.rs`, R1 à R8) : elle lit les lignes des
  livres ; `Exigence { Consultation, portee_mcp: None }`. Alternative : handler seul (écartée : le motif est la règle
  des lectures des livres, gardée par `tests/services_motif.rs`). Réversible : oui.
- **C-3-18** — **Contre-prestations reçues** : les parts se calculent sur la date des écritures (le convenu), quelle que
  soit la façon de décompter de l'année ; en reçu, l'année n'est pas servie au formulaire jusqu'à l'Epic 87 (C-0-11) et
  les parts de l'année le seront alors à ses règles. Limite écrite au manuel ; aucun refus. Réversible : oui.
- **C-3-19** — **Aucune figure au manuel** (alignement sur 86-2, C-2-11) : les captures de l'AC-18 vont aux journaux de
  la story ; une figure peut s'ajouter à 86-9. Réversible : oui.
- **C-3-20** — **Coût de la lecture des parts** : la route lit toutes les lignes `base` et `tax` codées `CH` de `N+1`
  années (le dépôt partagé, sans requête neuve) puis filtre en mémoire. Accepté (une société a quelques milliers de
  lignes codées par an ; lecture à l'ouverture du panneau et au changement d'année) ; si elle pèse, une requête de somme
  par code et par année se pose à son tour. Réversible : oui.
- **C-3-21** — **Un seul prédicat de désaccord de méthode** : celui de 86-1a (AC-10) ; la saisie l'appelle et pose son
  avertissement de ligne. La lecture des taux nets de la saisie est **une** fonction (`lire_taux_nets_in_tx`), appelée
  par `controler_tva_in_tx` et par l'assistant. Réversible : oui.
- **C-3-22** — **Deux formes pour `VAT_NET_RATE_METHOD_MISMATCH`** : à la route des taux nets (86-1b, AC-4),
  `{ code, params: { year, method, yearMethod } }` ; dans les avertissements d'une écriture (AC-7), la forme plate de
  `avertissement_json` (`{ code, line, group, activityId, year, rateMethod }`), comme les deux codes existants. Motif :
  chaque surface garde sa forme et sa table de libellés (`VAT_ACTIVITIES_WARNING_LABELS`, `VAT_ENTRY_WARNING_LABELS`) ;
  la méthode de l'année d'une écriture se lit de sa date. Alternative : `params` dans `avertissement_json` (rompt la
  forme des avertissements d'écriture, lue par l'audit et quatre sites d'affichage). Réversible : oui.
- **C-3-23** — **Le prédicat « TDFN ou taux forfaitaire » est `VatMethod::impot_au_decompte`, nom de 86-4a (AC-1)**,
  posé par cette story, développée avant 86-4a (ordre de l'epic) : définition et test à côté de `VatMethod`
  (`crates/kesh-core/src/accounting/vat_codes.rs`), appelé par AC-4, AC-5, AC-6 et `calculer_parts` (parts : les deux
  méthodes) ; les avertissements annuels restent sur `NetTaxRate` seul (C-0-13). Les deux `matches!` existants
  (`crates/kesh-core/src/accounting/vat_lines.rs:556`, `crates/kesh-core/src/accounting/vat_recoding.rs:186`) restent à 86-4a, qui les convertit et réemploie le prédicat (86-4a AC-1 :
  « si 86-3 a déjà posé un prédicat équivalent, 86-4a le réemploie »). Alternative : trois `matches!` de plus, que
  86-4a ne connaîtrait pas. Réversible : oui.
- **C-3-24** — **Taux et parts à l'écran à la française** (décision du mainteneur C-0-21) : « 8,1 % » en `fr-CH`, espace
  insécable avant « % », jamais « 8.1 % » ; les autres locales suivent leur usage, par le formatage existant
  (`tauxCourt(valeur, locale)` pour le nombre des taux et des parts, la clé `vat-activities-shares-percent` pour le
  « % » selon la locale — aucun « % » dans le code —, `formatSwissAmount` pour les montants), sans second formateur ; l'API garde ses chaînes à point (`"6.20"`). Le seuil et le nombre de périodes des textes viennent de la réponse
  (variables des catalogues, aucun littéral). Motif : décision du mainteneur ; alternative : `formatVatRate` (« 8.10% »,
  point, écarté par la décision). Réversible : oui.
- **C-3-25** — **Classement de l'écran selon la règle d'interface du 10.12** (C-0-22) : le panneau des parts est une section
  de page à un champ (sélecteur d'année) ; la story ne prescrit ni formulaire de quatre champs ou plus, ni dialogue, ni fiche
  à historique ; aucun changement de forme. Réversible : oui.
- **C-3-26** — **Un prédicat de méthode côté écran, posé par 86-3** (reprise 86-4b P1) : `methodeAuTauxNet`
  (`vat-settings/net-rate-method.ts`, AC-14b), appelée par `JournalEntryForm.svelte` et `LineAttributesDialog.svelte`.
  Motif : 86-3 précède 86-4b (ordre de l'epic) et la reprise attribue à 86-3 les fichiers de l'écran d'écriture ; 86-4b
  réemploie la fonction dans `auTauxNet`. Alternative : laisser les deux comparaisons littérales et en faire un troisième à
  86-4b (écartée par la reprise). Réversible : oui.

## Notes de version (à assembler à la release)

- **Saisie en TDFN et au taux forfaitaire** : le code d'activité est proposé par l'équivalent du code par défaut du
  compte ; une ligne d'activité sans taux net pour son année est **avertie** (`VAT_NET_RATE_MISSING`), ou dont le taux
  est d'une autre méthode (`VAT_NET_RATE_METHOD_MISMATCH`) — l'écriture est enregistrée, l'avertissement va à l'audit.
  Le texte de l'avertissement dit où saisir le taux (*Paramètres → TVA → Activités*).
- **Parts des activités** : *Paramètres → TVA → Activités* montre la part de chaque activité dans le chiffre
  d'affaires TVA comprise de l'année (TDFN et taux forfaitaire), et, **en TDFN seulement**, avertit quand une activité
  dépasse 10 % sans taux propre ou quand un taux propre devient caduc après trois années sous le seuil (art. 86 OTVA ;
  seuils à confirmer).
- **API** (ajouts) : `GET /api/v1/vat-activities/shares?year=` ; deux codes d'avertissement neufs dans `warnings` des
  écritures et de l'assistant.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète ; 1 HIGH, 6 MEDIUM, 7 LOW avant remédiation ; tous les MEDIUM et plus
  viennent de la fiche d'origine, aucun d'une remédiation). Remédié : (1) HIGH — les avertissements des 10 % et de la
  caducité ne valent plus au taux forfaitaire (C-0-13 ; AC-9 règles 3, 4, 7 et tests, AC-11, AC-12, Q-3-5, mutation 9,
  notes de version) ; (2) MEDIUM — l'assistant ferme sa transaction avant les contrôles : lecture des taux nets scindée
  (`lire_taux_nets_in_tx`) et faite avant le `rollback` (AC-5, AC-6) ; (3) MEDIUM — le lien de l'AC-14 était
  impossible (notifications, page réservée à l'Administrateur) : texte qui nomme l'écran, texte sans activité (AC-13,
  AC-14, AC-17, C-3-16) ; (4) MEDIUM — le panneau remplit les emplacements de 86-2 (C-2-13) et complète sa table de
  libellés au lieu d'un second tableau (AC-12) ; (5) MEDIUM — nom `avertissements_taux_net` déjà pris par 86-1 et
  prédicat de méthode écrit deux fois : renommée `avertissements_taux_net_des_lignes`, prédicat de 86-1 appelé (AC-4,
  C-3-21) ; (6) MEDIUM — `codes_des_lignes` ne porte pas l'`activity_id`, `list_by_company` prend un pool : lecture par
  `find_by_ids_for_company`, `Executor` demandé (AC-10, Dépendances) ; (7) MEDIUM — la route lit les livres : motif des
  services (AC-11, C-3-17, T5). LOW : constantes en `u32` (règle 5), `aujourd_hui` retiré de `lire_parts`, règle 9
  inexistante, `list_for_company_year` nommée, reçu (C-3-18), figure du manuel (C-3-19, AC-16), coût (C-3-20),
  chemin de `i18n-keys.test.ts`, contrepartie de rapprochement résolue, « Deux codes » → « Quatre codes » (AC-19).
  Statut : `drafted` (findings au-dessus de LOW).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW avant
  remédiation). MEDIUM : (M1, **recyclé**, né du M3 de la P1) le panneau remplissait une cellule par ligne de la liste
  de 86-2, que 86-2 C-2-13 a retirée → tableau propre au panneau dans la zone `vat-activities-shares-slot`, activités
  nommées par la réponse (AC-12, Dépendances 86-2 ; reprise 86-2 P1) ; (M2, **recyclé**, né du M2 de la P1) C-3-16
  reposait sur une prémisse fausse (« le formulaire ne charge pas la liste des activités, réservée à
  l'Administrateur ») : `GET /vat-activities` est ouvert à tout rôle (86-1b AC-4) et le magasin de 86-2 (C-2-4) est
  chargé par `VatCodeSelect` → `vatWarningText` reçoit un résolveur facultatif, l'activité est nommée quand elle est
  connue, repli sinon (AC-13, AC-17, C-3-16) ; (M3, **recyclé**, né de la réécriture de la dépendance 86-4 en P1) la
  dépendance 86-4 disait que 86-4 appelle les deux fonctions et parlait des `details` d'un refus : 86-4a AC-11 relit
  `vat_warnings` de l'écriture, sans appel ni refus → réécrite (Dépendances 86-4a, 86-4b) ; (M4, fiche d'origine)
  dérogation de splitting non alignée sur C-0-15 (reprise) → motif C-0-15 et deux contreparties ; (M5, fiche d'origine,
  vue par 86-4a AC-1) le prédicat « TDFN ou taux forfaitaire » aurait été écrit en `matches!` dans trois sites neufs
  avant que 86-4a ne pose `VatMethod::impot_au_decompte` → cette story le pose sous ce nom (C-3-23, AC-4, AC-5, AC-6,
  AC-9 règle 7, Pièges, tests). LOW : renvois « 86-1 », « 86-4 », « 86-7 », « 86-8 » précisés après C-0-16 et C-0-17
  (86-1a, 86-1b, 86-4a, 86-4b, ex-86-7, ex-86-8 ; fichier de route de 86-1b ; `list_by_company` déjà générique en
  86-1a AC-12) ; `CodeLu` sans `activity_id` dit sans condition (AC-4) ; affichages `VatAcceptWarnings.svelte` et
  `vat-recoding.ts` inventoriés, ligne « imports de prestataires » de l'inventaire résolue (`provider_accept.rs:1892-1896`) ;
  année de l'avertissement lue de `reglage.year` (AC-4) ; manuel : la ligne 415 porte le montant de la correction
  (reprise 86-5a D-2) ; deux formes de `VAT_NET_RATE_METHOD_MISMATCH` motivées (C-3-22). Reprises croisées appliquées :
  86-2 P1 (magasin, zone sans cellule), 86-1 P1/P2 (nom `avertissements_taux_net` inchangé ; `CodeLu`), 86-6 P1 (test
  « année `FlatRate`, 30 % » présent : AC-9, AC-11), C-0-15, C-0-16, C-0-17. **Signal de splitting** : trois défauts
  recyclés, contrepartie (2) de C-0-15 remplie — découpage 86-3a / 86-3b à décider par l'orchestrateur (§ Dérogation).
  Statut : `drafted` (findings au-dessus de LOW).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW avant
  remédiation). MEDIUM : (M1, **recyclé**, né de la remédiation P2 du M4) la Dérogation ouvrait un découpage en 86-3a /
  86-3b sur défaut recyclé, contraire à C-0-18 (borne de dix stories atteinte : signal déclaré au Project Lead, aucune
  sortie ni découpage) → point 2 réécrit ; (M2, **recyclé**, même origine) le temps (i) « AC-1 à AC-11 » englobait le
  test Vitest de l'AC-2 → AC-2 au temps (ii), T1 et T6 corrigés ; (M3, fiche d'origine, C-0-18) renvois « 86-6 » non
  passés en « ex-86-6 (epic de suite) » (C-0-13, Dérogation, AC-9, AC-11, Dépendances, Q-3-5) ; (M4, fiche d'origine)
  un taux propre d'une autre méthode (`flat_rate`, `own_rate = true`) en année TDFN faisait taire `AuDelaDuSeuil` et
  `TauxCaduc` → règles 3 et 4 de l'AC-9 exigent la méthode `net_tax_rate`, test et mutation 10 ajoutés ; (M5, fiche
  d'origine, C-0-18) renvois « 86-5a » précisés en 86-5a1 (calcul, blocage du formulaire, 415) et 86-5a2
  (`VAT_NET_RATE_FROZEN`) dans le Contexte, la Séquence, les Dépendances, les Pièges, Q-3-2 et le manuel (AC-16).
  LOW remédiés : `vat-code-select.ts` `:276` → `:283` (`texteDeValeur`) et `:296` → `:297` ; `vat_lines.rs` `:172` →
  `:173` (`SourceProposition::Equivalence`) ; chemins complets de `vat_recoding.rs:186` et `vat_lines.rs:556`
  (`crates/kesh-core/src/accounting/`) ; chemins `journal-entries/` (assistant) et `vat-settings/` (`VatSettingsScreen`) ;
  « Deux codes » est à la l. 544 (AC-19) ; signature `vatWarningText(w, rangs, parId?)` (AC-13) ; Dépendances 86-5a :
  `calculer_parts` réemployé pour les seuls avertissements de la réponse, parts jamais recopiées (C-0-19). Grep de la
  valeur après chaque patch (`86-6`, `86-5a`, `vat-code-select.ts:`, `vat_recoding.rs:186`, `own_rate = true`) ; restent
  l'historique (ligne 8, entrées des passes passées). Reprises croisées de 86-3 : toutes lues ; la reprise « AC-1 à 11,
  puis AC-12 à 19 » est tenue, à une précision près (AC-2 au temps (ii)). Statut : `drafted` (findings MEDIUM remédiés,
  non recontrôlés par une passe suivante).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 3 MEDIUM, 2 LOW avant
  remédiation). MEDIUM : (M1, fiche d'origine, décision C-0-21) l'affichage des taux, des parts et du seuil n'était pas
  dit à la française (« 8,1 % ») ni rattaché au formatage existant (`formatVatRate` rend « 8.10% ») → AC-12 (`tauxCourt`,
  `formatSwissAmount`, variables `$threshold`, `$periods`, `$year` sans littéral), AC-15, AC-16, AC-17, AC-18, AC-19, C-3-24 ;
  (M2, fiche d'origine, décision C-0-22) aucun classement des formulaires et dialogues de l'écran → bloc « Règle d'interface
  du 10.12 » de l'AC-12 et C-3-25 (panneau de page à un champ, aucun dialogue) ; (M3, fiche d'origine, reprise croisée
  « Depuis 86-5b P1 » non appliquée) le texte d'un avertissement annuel n'était pas exporté hors du panneau alors que 86-5b
  l'appelle → fonction pure `vatActivityWarningText` de `vat-activities-labels.ts` et `getVatActivityShares` exporté (AC-12,
  test Vitest). LOW remédiés : année des textes passée en chaîne (jamais groupée) ; chaînes décimales de l'API à point
  dites au `docs/api-external.md`. Les remédiations de la P3 (M1 à M5 et LOW) relues au code : aucune ne porte de défaut,
  aucun recyclage. Grep de la valeur après patch (`10 %`, `8.1`, `formatVatRate`, `thresholdPct`, `texte`). Statut : `drafted`
  (trois MEDIUM remédiés, non recontrôlés par une passe suivante).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW avant
  remédiation). MEDIUM : (M1, **recyclage** : vient de la remédiation M1 de la P4) l'AC-12 prescrivait pour les cellules
  du tableau « `tauxCourt` puis « % » » avec espace insécable, sans dire d'où vient le « % » : écrit dans le code, il
  imposait l'usage français aux quatre locales, contre l'AC-15 (« le « % » suit l'usage de chaque locale ») et contre les
  catalogues existants (`vat-codes-select-option-foreign` : `{ $rate } %` en `fr-CH`/`de-CH`, `{ $rate }%` en
  `it-CH`/`en-CH`) → clé `vat-activities-shares-percent = { $value } %` par locale, aucun « % » ni espace dans le code
  (AC-12, AC-15, C-3-24) ; la part et le taux portent tous deux la forme. LOW remédiés : signature de
  `vatActivityWarningText` (elle lit aussi `year` et `lapsedFrom`, qui choisissent la variante de la caducité ; test des
  deux variantes) ; espace insécable U+00A0 attendue par le Vitest et l'E2E (AC-12, AC-17) ; nom du fichier de test
  `vat-activities-labels.test.ts` au tableau des tests ; C-3-24 et C-3-25 replacées après C-3-23. Remédiations de la P4
  relues au code : `tauxCourt` (`vat-code-select.ts:168`, `maximumFractionDigits: 4`, `useGrouping: false` : « 10.00 » →
  « 10 »), `formatSwissAmount` (`balance.ts:244`), `formatVatRate` (`products/product-helpers.ts:43`), réponse de l'AC-11
  (`thresholdPct`, `periodsBeforeLapse`, `lapsedFrom`), manuel (`8,1~\%` déjà employé au manuel FR), classement C-3-25
  juste. Grep de la valeur après patch (`puis « % »`, `8.10%`, `vat-activities-shares-percent`, `U+00A0`, `C-3-24`).
  Statut : `drafted` (un MEDIUM remédié, non recontrôlé par une passe suivante).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant
  remédiation). MEDIUM : (M1, **recyclage** : vient de la remédiation M1 de la P5) l'AC-12 justifiait l'espace insécable
  de `fr-CH` par « comme les catalogues existants ailleurs » : faux, `vat-codes-select-option-foreign` porte une espace
  ordinaire en `fr-CH` (`fr-CH/messages.ftl` l. 5246) et en `de-CH` (l. 5158), `{ $rate }%` en `it-CH` et `en-CH`. Réécrit :
  l'espace insécable (U+00A0) est écrite dans le catalogue de la clé neuve `vat-activities-shares-percent` en `fr-CH`, les
  autres locales suivent leur usage, et les catalogues existants ne servent pas de modèle pour l'espace (AC-12 ; C-3-24
  inchangé). LOW remédié : (L1) l'E2E d'AC-17 contrôle le U+00A0 par `textContent()` et une assertion sur la chaîne exacte,
  non par `toHaveText` ni `toContainText`, qui peuvent normaliser les espaces (AC-17 ; à vérifier au test). Reprises
  croisées visant 86-3 relues : toutes tenues par la fiche (magasin et zone de 86-2, panneau, test de la caducité FlatRate,
  `vatActivityWarningText` lit `year` et `lapsedFrom`, `avertissements_taux_net` appelée sans renommage, `impot_au_decompte`
  C-3-23, renvois « 86-4 » passés en 86-4a/86-4b). Remédiations de la P5 relues au code : `tauxCourt` (`vat-code-select.ts:168`),
  `formatSwissAmount` (`balance.ts:244`), `formatVatRate` (`product-helpers.ts:43`), C-3-24 et C-3-25 après C-3-23 : justes
  hors M1. Grep de la valeur après patch (`espace insécable`, `comme les catalogues`, `U+00A0`, `toHaveText`,
  `vat-activities-shares-percent`, `puis « % »`) : aucune copie restante. Statut : `drafted` (un MEDIUM remédié, non
  recontrôlé par une passe suivante). Signal de découpage : aucun nouveau (C-0-18).
- 2026-12-10 — **Validation P7 (ciblée sur la P6)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant
  remédiation). Remédiations de la P6 relues au code, justes : `fr-CH/messages.ftl:5246` et `de-CH/messages.ftl:5158`
  portent une espace ordinaire (`od -c`), `it-CH:5159` et `en-CH:5164` `{ $rate }%` ; aucune clé de `fr-CH` n'a « U+00A0 % »
  pour une clé de taux ; `tauxCourt` (`vat-code-select.ts:168`) ne rend pas de « % » ; la phrase d'AC-12 ne cite plus les
  catalogues comme modèle ; l'E2E par `textContent()` est juste (`toHaveText` normalise les blancs). MEDIUM : (M1, **fiche
  d'origine**, non recyclé ; la P6 l'avait déclarée « tenue » à tort) la reprise « Depuis 86-4b P1 » (86-3) n'était pas
  appliquée : le prédicat « TDFN ou taux forfaitaire » écrit deux fois à l'écran d'écriture (`JournalEntryForm.svelte:553`,
  `LineAttributesDialog.svelte:178`), que 86-4b (AC-1, Contexte) attribue à 86-3 → AC-14b, C-3-26, Q-3-6, T6, tableau des tests
  (fonction `methodeAuTauxNet`, aucun changement de comportement ; 86-4b réemploie). LOW remédié : (L1) `vat-entry-warnings.ts:20`
  est le commentaire, la table est à la l. 21 (AC-13). Grep de la valeur après patch (`vat-entry-warnings.ts:`, `flatMethod`,
  `net-rate-method`, `553`) : aucune copie restante. Reprises croisées visant 86-3 relues : toutes appliquées désormais.
  Statut : `drafted` (un MEDIUM remédié, non recontrôlé par une passe suivante).
- 2026-12-10 — **Validation P8 (ciblée sur la P7)** (passe ciblée, dernière passe permise ; 0 CRITICAL, 0 HIGH, 2 MEDIUM,
  3 LOW avant remédiation). Remédiations de la P7 relues au code, justes : `JournalEntryForm.svelte:553-557` (`flatMethod`,
  méthode lue à la l. 556), avis `journal-entries-vat-notice-net-tax-rate` aux l. 1855-1856, `LineAttributesDialog.svelte:178`
  (`vatMethod === 'net_tax_rate' || vatMethod === 'flat_rate'`), avis à la l. 504 ; `vat-settings/net-rate-method.ts`
  n'existe pas (neuf) ; 86-4b nomme `auTauxNet(status)` dans ce fichier (86-4b AC-1, l. 65) ; `VAT_ENTRY_WARNING_LABELS` à
  `vat-entry-warnings.ts:21`. Q-3-6 s'écarte de la reprise « Depuis 86-4b P1 » (qui joignait la contre-prestation convenue) :
  écart motivé, gardé. MEDIUM, tous deux **de la fiche d'origine** (reprises « Depuis 86-2 P2 » non appliquées, que la P7
  avait déclarées toutes appliquées ; non recyclés d'une remédiation de la P7) : (M1) l'AC-12 et les Dépendances 86-2
  décrivaient encore une prop ou un `{#snippet}` `parts` que 86-2 C-2-13 et D-2 ont retirés → zone vide où 86-3 monte
  `<VatActivitySharesPanel {years} />` ; (M2) l'AC-12 donnait les gabarits `fr-CH` du sélecteur comme à espace ordinaire,
  alors que 86-2 (qui précède) les aligne sur l'espace insécable (C-2-19), et les tests de l'AC-2 et de l'AC-17 figent ce
  libellé → constat daté au commit de la fiche, alignement de 86-2 nommé, assertion sur la chaîne exacte (U+00A0) à l'AC-2,
  Dépendances 86-2 complétées. LOW remédiés : (L1) Dépendances 86-1a citaient `find_for_activity_year` comme attendue
  (reprise « Depuis 86-1a P3 », 86-1a C-1-20) → retirée ; (L2) « écart à reprendre par 86-2 » (`VAT_NET_RATE_MISSING`)
  périmé, 86-2 D-2 le porte → réécrit ; (L3) AC-14b : `VatMethod` existe deux fois (`vat-settings.types.ts:9`,
  `vat-codes.types.ts:12`) et `JournalEntryForm.svelte:556` lit `setting?.method` (`undefined` possible) → import de
  `./vat-settings.types`, paramètre `VatMethod | null | undefined`, test de `undefined` ; mention hors sujet de
  `vat-method-label` retirée. Grep de la valeur après patch (`snippet`, `prop ou`, `espace ordinaire`, `ne fixent pas`,
  `find_for_activity_year`, `écart à reprendre`, `vat-method-label`, `VatMethod | null`) : aucune copie restante hors
  entrées passées du Change Log. Reprises croisées visant 86-3 relues une à une : appliquées. **Clôture au plafond de huit
  passes** (CLAUDE.md, § Review Iteration Rule, décision du 2026-10-24) : les deux MEDIUM, remédiés sans passe de plus, se
  **recontrôlent à l'étape 0 du développement (T0)**, ligne lue citée au Change Log : le montage de la zone
  `vat-activities-shares-slot` dans `VatActivitiesSection.svelte` (livrée par 86-2) et les trois gabarits `fr-CH`
  `vat-codes-select-option`, `…-no-box`, `…-foreign` de `crates/kesh-i18n/locales/fr-CH/messages.ftl` (U+00A0 avant « % »,
  `od -c`). Statut : `ready-for-dev` (clôture au plafond, recontrôle à T0). Signal de découpage : aucun nouveau (C-0-18).

### Renvoi au développement (orchestrateur, après la P8) — C-0-24

Arbitrage postérieur à la clôture au plafond : **un seul formateur de taux**, `formatVatRate(d, locale)` de 85-4b à
l'écran (le « % » et l'espace insécable vivent dans la fonction), le formateur de 85-4a au serveur (registre C-0-24).
Il prime sur ce que cette fiche écrit du format : la clé `vat-activities-shares-percent`, `tauxCourt` suivi d'un « % »,
et l'alignement des gabarits du sélecteur attribué à 86-2 C-2-19 (retiré, fait par 85-4b). Aucune remédiation de
l'orchestrateur après la sixième passe (CLAUDE.md) : **l'étape 0 du développement** applique C-0-24 à l'AC-12, l'AC-15,
l'AC-17, l'AC-2 et à C-3-24, ligne lue citée au Change Log, et ses tests figent la chaîne que rend `formatVatRate`.

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.
