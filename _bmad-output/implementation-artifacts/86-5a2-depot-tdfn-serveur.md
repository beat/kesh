# Story 86-5a2 — Dépôts TDFN, brouillon périmé, rectificatif, concordance annuelle et gel du taux net, côté serveur

Status: drafted

<!-- Fiche née le 2026-12-10 du découpage de la fiche 86-5a (`86-5a-formulaire-tdfn-serveur.md`, statut `split`),
sur l'arbitrage C-0-18 du registre : 86-5a1 (calcul du formulaire TDFN, concordance de période, XML, instantané et sa
conversion) puis 86-5a2 (dépôts, brouillon périmé, rectificatif, concordance annuelle, gel du taux net). La fiche
d'origine avait été écrite par bmad-create-story le 2026-12-10, en autonomie, sur `epic/tva-6-tdfn` (tête e839c4990 ;
le code de `crates/`, `frontend/` et `docs/` y est celui de 75f6a73c5 : Epics 81, 82, la partie « gels » de l'Epic 88,
l'Epic 83 jusqu'à 83-5b, l'Epic 84 de 84-1 à 84-5). Les renvois visent la partie qui livre (86-1a/86-1b, 86-4a/86-4b ;
ex-86-6, ex-86-7, ex-86-8 sortis de l'epic — C-0-16, C-0-17, C-0-18). Ce que cette story attend est à la section
« Dépendances » et se recontrôle à la validation et à l'étape 0 (T0). Lignes citées : e839c4990. Les numéros d'AC
sont renumérotés (table de correspondance ci-dessous) ; les choix `C-5a-n` et les questions `Q-5a-n` gardent leur
numéro d'origine. -->

## Story

En tant qu'**assujetti qui décompte selon la méthode des taux de la dette fiscale nette (TDFN)**,
je veux que Kesh fasse **déposer, rouvrir, rectifier et concorder sur l'année** un décompte TDFN comme en méthode
effective, qu'il me dise par activité ce qui a changé depuis un brouillon, et qu'il **gèle le taux net** d'une année
déjà déclarée,
afin que mes décomptes déposés se reproduisent depuis mes livres et que le taux net d'une année déjà déclarée ne
change plus en silence.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-5a2**, seconde partie de l'ex-86-5a
  (C-0-5, découpée par C-0-18). Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`,
  ligne 86-5a.
- **Dépend de 86-5a1** (calcul du formulaire TDFN, `chiffres_de_la_methode`, `variante_simple`, `LigneParActivite`,
  `totaux_simples`, instantané `supplies_per_activity` et ses lignes, XML `simpleTaxRateMethod`, montages TDFN).
- **Serveur seul**, plus le libellé d'un refus à l'écran des activités (AC-14) ; l'écran du formulaire TDFN est la
  86-5b.
- **Aucune migration** (celle de l'epic est 86-1a ; `vat_returns.method` admet déjà `net_tax_rate`, Epic 84).
- **Contrat de l'API** : ⚠️ `409 VAT_NET_RATE_FROZEN` sur les écritures des taux nets ; la concordance annuelle et le
  détail d'un dépôt portent `suppliesPerActivity` ; les `details` de `409 VAT_RETURN_STALE` portent des écarts `rates[]`
  de `list: "suppliesPerActivity"`. (Le service des dépôts et de la concordance annuelle pour une année TDFN — `200`
  au lieu de `method_not_served` — s'ouvre avec le motif levé par 86-5a1 ; cette story y fait entrer les activités.)
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

### Correspondance des critères (ex-86-5a → 86-5a2)

| Ancien AC (86-5a) | Nouvel AC (86-5a2) |
|---|---|
| AC-C5 | AC-1 |
| AC-D1 (ses deux tests e2e : concordance annuelle sans taux, brouillon refusé ; la partie pure est 86-5a1 AC-18) | AC-2 |
| AC-D3 | AC-3 |
| AC-D4 | AC-4 (y compris le XML type 2 d'un rectificatif, ex-AC-E4) |
| AC-D5 | AC-5 |
| AC-D6 | AC-6 |
| AC-D7 | AC-7 |
| AC-F1 à AC-F4 | AC-8 à AC-11 |
| AC-G5 (dépôts, concordance annuelle, brouillon périmé, `VAT_NET_RATE_FROZEN`) | AC-12 |
| AC-G6 (clé `vat-net-rate-frozen`) | AC-13 |
| AC-G7 | AC-14 |
| AC-H1 (`:641` et la conformité légale) | AC-15 |
| AC-A1, AC-B1 à AC-B12, AC-C1 à AC-C4, AC-D2, AC-E1 à AC-E4, AC-G1 à AC-G4 | → 86-5a1 (AC-1 à AC-17, AC-19 à AC-27) |

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 4** : rectificatif (`typeOfSubmission = 2`) et concordance annuelle (`= 3`, seul le delta) ; « ce qui
  distingue un ajustement d'une erreur, c'est la date de l'écriture ».
- **Conception § 6.1** : un décompte déposé fige ses lignes ; « les taux dont la validité couvre une ligne comptée ne
  se modifient plus » — en TDFN, le taux net de l'année (`409 VAT_NET_RATE_FROZEN`, noms partagés).
- **Conception § 1.4** : `vat_net_rates` donne « le taux net de l'année, tel que l'AFC l'a accordé ».
- **Conception § 3.1 et § 5** (formulaire, XML) : appliqués par 86-5a1 ; le XML d'un dépôt se tire de son
  instantané.
- **Registre de l'epic** : C-0-1 (l'epic n'entre dans `main` que terminé), C-0-8 de l'Epic 84 (ordre des verrous),
  C-0-11 (TDFN + reçu reste `consideration_not_served`), **C-0-18** (le taux forfaitaire reste non servi à la sortie
  de l'Epic 86 ; écriture générique — la garde du taux net vaut pour toute méthode de taux).
- **Consignes de l'epic** : ne pas refaire les Epics 81 à 84 (dépôt, gel, rectificatif, concordance annuelle : s'y
  brancher) ; signaler, jamais bloquer, sauf certitude (le gel est une certitude posée par la conception § 6.1) ;
  multi-société, audit de chaque geste qui écrit.

## Contexte au code (relevé à e839c4990)

### État du code lu — ce qui existe et que la story **ne refait pas**

| Besoin | Où c'est fait (lignes lues) | Ce que la story fait |
|---|---|---|
| Instantané d'un dépôt, delta | `crates/kesh-core/src/accounting/vat_returns.rs:555` `InstantaneDecompte` (champs d'activités posés par 86-5a1), `:1183` `DeltaDecompte`, `:1192` `est_nul`, `:1262` `delta_entre_instantanes` (ordre des chiffres `:1274-1279`) | delta par activité (AC-3) |
| Brouillon périmé | `services/depots_tva.rs:452` `ecarts` (`:471-488`, `EcartParTaux` `:211-222`, `category: String`), `pour_audit_commun` `:331` | écarts par activité (AC-7) |
| Concordance annuelle | `crates/kesh-core/src/accounting/vat_annual.rs:412` `somme_des_instantanes` (itère `CHIFFRES_DU_FORMULAIRE` `:422`), `:346` `sommer_par_taux`, `:519` `chiffres_compares`, `:604` `instantane_de_la_concordance`, `:574` `par_taux_du_delta`, `:1077` `est_sans_difference` ; service `services/concordance_annuelle.rs:111` `instantane_de` (appelée `:168`), `:153` (motif), `:917` (JSON), `par_taux` `:720-735` | activités sommées et comparées ; chiffres par méthode (AC-1) |
| Dépôts, réouverture, rectificatif | `services/depots_tva.rs` (création par `formulaire_tva_et_entree_sur` puis `instantane_du_formulaire` ; XML par `produire_xml` ; XML d'essai refusé `:1094-1100` ; réglage changé → `settings_changed` `:1369-1382`) ; détail `:742`, `:868` | aucune règle neuve ; le détail rend les activités (AC-4, AC-6) |
| Gel des écritures | 84-2 : par `journal_entry_id` des lignes d'instantané (`409 VAT_RETURN_FROZEN`, `409 VAT_PERIOD_FILED`) | inchangé (AC-5) |
| Gel des taux légaux | `crates/kesh-db/src/repositories/vat_rates.rs:654` `refuser_si_ligne_comptee` ; `repositories/vat_returns.rs:1103` `counted_line_in_rate_range_in_tx` (statut `filed` seul, `LOCK IN SHARE MODE`, sentinelle de société) ; `DbError::VatRateFrozen` `kesh-db/src/errors.rs:2899`, code `:3534` ; `kesh-api/src/errors.rs:2865` `vat_freeze_details`, `:2958` message, `:8455` mappage `409` | symétrique `VAT_NET_RATE_FROZEN` (AC-8 à AC-11) ; un taux légal n'est plus gelé par une ligne d'activité (`rate_category = NULL`, 86-5a1 AC-19), test AC-5 |

### Ce que les fiches sœurs posent (noms à recontrôler à T0)

- **86-5a1** : `chiffres_de_la_methode`, `variante_simple`, `CHIFFRE_PAR_ACTIVITE`, `LigneParActivite`,
  `FormulaireTva::supplies_per_activity`, `totaux_simples` ; `InstantaneDecompte::supplies_per_activity:
  Vec<ParActiviteInstantane>` (`rate`, `ownRate`, `tax` facultatifs, C-5a-27) ; lignes d'instantané d'activité
  `form_box = CHIFFRE_PAR_ACTIVITE`, `amount = 0`, `rate_category = None` ; `AvertissementInstantane::activity_id` ;
  XML `simpleTaxRateMethod` par `vers_vat_return` ; montages `crates/kesh-api/tests/common/tdfn.rs`.
- **86-1a** (domaine, dépôts) : `vat_net_rates::upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx`, sous la
  sentinelle de société — les trois chemins d'écriture où la garde AC-9 s'insère ; `VatNetRate` (`activity_id`,
  `year`, `method()`, `rate`, `own_rate`).
- **86-1b** (routes) : `PUT`/`DELETE /vat-activities/{id}/net-rates/{year}`, `DELETE /vat-activities/{id}`, que les e2e
  d'AC-11 appellent ; mappeur d'erreurs où `409 VAT_NET_RATE_FROZEN` s'ajoute (AC-10).
- **86-2** : table `VAT_ACTIVITIES_REFUSAL_LABELS` et son test `vat-activities-labels.test.ts` (AC-14).

## Le modèle (décisions structurantes)

Le formulaire, sa concordance de période, l'instantané et le XML sont ceux de 86-5a1 (§ « Le modèle », points 1 à 7
de sa fiche). Cette story y ajoute :

1. **Les dépôts TDFN sans règle neuve** : création par le formulaire courant, XML de l'instantané, recalcul au dépôt
   par `delta_entre_instantanes`, qui compare aussi les activités ; brouillon périmé listé par activité.
2. **La concordance annuelle TDFN** somme les chiffres de la méthode (`chiffres_de_la_methode`) et les activités par
   `(activity_id, rate)`, `rate` facultatif (C-5a-27).
3. **Le gel du taux net** (`409 VAT_NET_RATE_FROZEN`) : changer le `rate` ou la `method` d'un taux net, ou le
   supprimer, est refusé si un décompte **déposé** (`filed`) de la société pour cette année compte une ligne de
   l'activité — lu **par valeur** dans les `suppliesPerActivity` des instantanés déposés de l'année, sans relire
   `vat_codes` ni ajouter de colonne. `own_rate`, `granted_on`, `afc_reference` restent libres. Symétrique de
   `VAT_RATE_FROZEN` (84-2) : même statut gelant, même sentinelle, même forme de `details`. La garde est générique
   (taux de toute méthode, `flat_rate` compris : l'epic de suite des taux forfaitaires, ex-86-6, la réemploiera).

## Critères d'acceptation

### A. La concordance annuelle

**AC-1** (ex-AC-C5) — Concordance annuelle (84-5) en TDFN : `somme_des_instantanes` (`vat_annual.rs:412`) itère
`chiffres_de_la_methode(modele.method)` (non plus `CHIFFRES_DU_FORMULAIRE`) et somme `supplies_per_activity` par
`(activity_id, rate)`, `rate` étant un `Option` (fonction `sommer_par_activite`, patron de `sommer_par_taux` `:346` ;
une activité sans taux se somme à part, `rate = None`, base seule), les totaux par `totaux_simples`-compatibles (somme
des totaux) ; `chiffres_compares` et la réponse (`concordance_annuelle.rs:917`) portent `suppliesPerActivity` (une
fonction `par_activite` sur le patron de `par_taux`, `:720-735` : `box`, `activityId`, `activityNumber`, `label`,
`rate`, `filedBase`, `ledgerBase`, `deltaBase`, `filedTax`, `ledgerTax`, `deltaTax`, omis en effective) ;
`instantane_de_la_concordance` (`:604`) pose les activités du delta ; `est_sans_difference` (`:1077`) les lit. Le XML
type 3 d'une année TDFN est `simpleTaxRateMethod` (86-5a1 AC-20). Test e2e : une année TDFN semestrielle, deux périodes
déposées, une correction datée dans la première, delta d'une activité.

**AC-2** (ex-AC-D1, ses tests e2e ; la partie pure — champs facultatifs de l'instantané et aller-retour — est 86-5a1
AC-18) — Une activité sans taux net à la concordance annuelle et au brouillon : e2e — une année TDFN dont une vente
d'activité n'a pas de taux net → `GET /vat-returns/annual-reconciliation?year=` (concordance annuelle) répond `200`
avec la ligne sans taux (`rate`, `ownRate`, `tax` à `null`), jamais `500`, et la création d'un brouillon est refusée
`409 VAT_XML_FORM_NOT_FILEABLE` (XML d'essai refusé par `VAT_NET_RATE_MISSING`, `depots_tva.rs:1094-1100`).

### B. Le delta, le dépôt, le rectificatif

**AC-3** (ex-AC-D3) — `DeltaDecompte` gagne `supplies_per_activity: Vec<DeltaParActivite>` (clé `(activity_id, rate)`,
`rate: Option<Decimal>` ; champs `box`, `activityId`, `activityNumber`, `label`, `rate`, `previousBase`, `currentBase`,
`deltaBase`, `previousTax`, `currentTax`, `deltaTax` (`tax` : `Option` si le taux manque) ; numéro et libellé de
l'instantané courant, à défaut du précédent) ; `delta_entre_instantanes` (`:1262`) le remplit ; `est_nul` (`:1192`) le
lit. Les chiffres du delta suivent l'ordre de `chiffres_de_la_methode` (`:1274-1279`). Test : rectificatif TDFN dont
une vente d'activité est corrigée → delta de l'activité et du 200.

**AC-4** (ex-AC-D4) — Dépôt (84-3a), dépôt effectif (« J'ai déposé »), réouverture et rectificatif (84-4a) d'une
période TDFN : servis **sans règle neuve** — création par le formulaire courant, XML de l'instantané
(`simpleTaxRateMethod`, type 1 ou 2), `settings_changed` inchangé (`depots_tva.rs:1369-1382`), recalcul au dépôt par
`delta_entre_instantanes`. Test e2e : créer, déposer, rouvrir, rectifier une période TDFN ; l'instantané porte
`method: "net_tax_rate"` ; le XML du rectificatif est de type 2 en `simpleTaxRateMethod` (la route `…/xml` de 86-5a1
AC-23, type 2).

**AC-5** (ex-AC-D5) — **Gel des écritures** (84-2) inchangé : les écritures des lignes d'activité, d'acquisition et de
415 d'un décompte TDFN déposé sont figées (`409 VAT_RETURN_FROZEN`), la période close pour la TVA (`409
VAT_PERIOD_FILED`) — par `journal_entry_id` des lignes d'instantané, sans changement. Test e2e : `PUT` d'une écriture
de vente d'activité d'une période TDFN déposée → `409 VAT_RETURN_FROZEN`. Un taux légal changé à une date d'une ligne
d'activité comptée n'est **plus** refusé (`rate_category = NULL`, 86-5a1 AC-19) ; il l'est toujours pour une
acquisition TDFN comptée (test des deux).

**AC-6** (ex-AC-D6) — Détail d'un dépôt (`depots_tva.rs:742`, `:868`) et lignes de l'instantané :
`suppliesPerActivity` rendu depuis `figures` ; aucun autre changement de forme.

**AC-7** (ex-AC-D7) — **Brouillon périmé** (`409 VAT_RETURN_STALE`, `ecarts`, `depots_tva.rs:452`) : la boucle des
listes (`:471-488`) parcourt aussi `delta.supplies_per_activity`, sous `list: "suppliesPerActivity"` ; `EcartParTaux`
(`:211-222`) gagne `activity_id`, `activity_number`, `label` (`Option`, omis quand `None`) et `category` devient
`Option<String>` (omis quand `None`, toujours `Some` pour les deux listes existantes : JSON effectif inchangé à
l'octet, test) ; `pour_audit_commun` (`:331`) écrit les mêmes champs en snake_case. `est_vide` lit `rates` comme
avant. Test e2e : brouillon TDFN, vente d'activité ajoutée dans la période → `409 VAT_RETURN_STALE`, un élément
`rates[]` de `list: "suppliesPerActivity"` portant l'activité ; un taux net changé avant dépôt → un élément par taux.

### C. Le gel du taux net (`409 VAT_NET_RATE_FROZEN`)

**AC-8** (ex-AC-F1) — `kesh-core` : `pub fn decompte_qui_compte_l_activite(instantanes: &[(i64, NaiveDate, NaiveDate,
InstantaneDecompte)], activity_id: i64) -> Option<(i64, NaiveDate, NaiveDate)>` (dans `vat_returns.rs`) : le premier
décompte (plus petite `period_start`, puis plus petit identifiant) dont `supplies_per_activity` porte l'activité. Pur,
testé (aucun, un, deux décomptes ; activité absente ; concordance annuelle comprise).

**AC-9** (ex-AC-F2) — `kesh-db` : `vat_returns::filed_snapshots_of_year_in_tx(tx, company_id, year)` (statut `filed`
seul, dans le SQL ; `LOCK IN SHARE MODE` ; `company_id` filtré) rend `(id, period_start, period_end, figures)` relus
par `InstantaneDecompte::depuis_json` (erreur de lecture → `DbError::Invariant`) ;
`vat_net_rates::refuser_si_taux_net_fige(tx, company_id, activity_id, year)` → `DbError::VatNetRateFrozen {
activity_id, year, vat_return_id, period_start, period_end }`, appelée **dans** `upsert_in_tx` (quand `rate` ou
`method` changent, ou à la création), `delete_in_tx` et `vat_activities::delete_in_tx` (avant la suppression des
taux) — les trois chemins de l'inventaire de 86-1a, et aucun autre. Code `"VAT_NET_RATE_FROZEN"` (`error_code`).

**AC-10** (ex-AC-F3) — `kesh-api` : `409 VAT_NET_RATE_FROZEN`, rangé avec les trois refus de 84-2
(`errors.rs:8455`), `details` par `vat_freeze_details` (`{ activityId, year, vatReturnId, periodStart, periodEnd }`,
ISO), message traduit (clé `vat-net-rate-frozen`, quatre locales, dates suisses, AC-13) par `vat_freeze_message`.

**AC-11** (ex-AC-F4) — Tests `kesh-db` (`crates/kesh-db/tests/vat_return_freezes.rs`, module neuf) : les trois
chemins refusés quand un décompte déposé de l'année compte l'activité ; admis quand il est `reopened`, `superseded`
(sa version `filed` remplaçante ne compte plus l'activité) ou `draft`, ou d'une autre année, ou d'une autre société ;
changement de `own_rate` seul admis ; et e2e (`vat_return_freezes_e2e.rs`) par HTTP sur `PUT` et `DELETE
/vat-activities/{id}/net-rates/{year}`, aucune trace d'audit écrite au refus.

### D. Le contrat, les textes, l'écran des activités

**AC-12** (ex-AC-G5, partie dépôts) — `docs/api-external.md` : les dépôts et la concordance annuelle (lignes
2663-2700 et la liste des motifs de la ligne 2877 : TDFN servie, `suppliesPerActivity` ; brouillon périmé : `rates[]`
de `list: "suppliesPerActivity"`), le tableau des erreurs (ligne neuve `409 VAT_NET_RATE_FROZEN` à côté de
`VAT_RATE_FROZEN`, ligne 3161) ; chaque changement marqué ⚠️ et « *depuis la release de l'Epic 86* ». Le formulaire,
la concordance de période, le XML, `method_not_served` et les avertissements sont décrits par 86-5a1 AC-28.

**AC-13** (ex-AC-G6, partie gel) — Clé i18n `vat-net-rate-frozen` (quatre locales,
`crates/kesh-i18n/locales/*/messages.ftl`, bloc de la story ; variables `periodStart`, `periodEnd`, `year`) ;
`sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` recompté. Les trois titres d'avertissement sont à 86-5a1
AC-29.

**AC-14** (ex-AC-G7) — **Le refus du taux net figé à l'écran des activités** (attente D-3 de 86-2) : entrée
`VAT_NET_RATE_FROZEN` dans `VAT_ACTIVITIES_REFUSAL_LABELS` (`frontend/src/lib/features/vat-activities/`, table de 86-2,
forme `code → [suffixe, repli]`, clé recontrôlée à T0) et sa clé dans les quatre catalogues (un texte sans chiffre :
« un décompte déposé compte une ligne de cette activité pour cette année ; rouvrez-le pour modifier le taux ») ; le
test des tables `vat-activities-labels.test.ts` fige le code et sa clé ; l'exemple de repli d'un code inconnu, qui
citait `VAT_NET_RATE_FROZEN`, passe à un autre code inconnu — **retiré par 86-2** (reprise croisée) : à T0, si
l'exemple cite encore ce code, cette story le remplace. Contrôle visible modifié (un avis du dialogue d'un taux) :
**une capture** du dialogue montrant le refus, sur une base de démonstration (décompte TDFN déposé par l'API), au Dev
Agent Record et au prompt de revue.

### E. Le manuel (FR, `.tex` seulement)

**AC-15** (ex-AC-H1, partie dépôts) — `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:641` (une année
TDFN se dépose ; le taux net d'une année déposée est figé, `VAT_NET_RATE_FROZEN` ; avant 2025, le fichier n'est pas
produit, Q-5a-6 ; en TDFN, la ligne de base d'une correction porte le **montant** de la correction, compté au 415, à
confirmer — Q-5a-1 — et ne se compte plus si l'année repasse en méthode effective, Q-5a-8).
`docs/manual/fr/chapitres/administration/conformite-legale-suisse.tex:57` (« la méthode effective est seule
supportée » → TDFN servie depuis l'Epic 86 ; le taux forfaitaire n'est pas servi, il viendra d'un epic de suite,
ex-86-6). Les lignes `:529` et `:561` sont à 86-5a1 AC-30 ; la description de l'écran du formulaire TDFN est la
86-5b. PDF non régénéré.

## Tâches

- [ ] **T0 — Étape 0** : recontrôler chaque ligne citée ; lire les fiches 86-5a1 (dans son dernier état, et le code
  qu'elle a livré), 86-1a, 86-1b, 86-2, 86-5b (et, statut `moved`, ex-86-6, ex-86-7 et ex-86-8) et la tête des
  Epics 84 et 85 reprise par la branche (C-0-1) ; vérifier les noms de la section « Dépendances » ; écrire au Change
  Log les écarts et leur traitement.
- [ ] **T1 — Tests d'abord** (rougissent sans le code) : AC-1 (somme, comparaison, delta, sans différence), AC-3,
  AC-8.
- [ ] **T2 — `kesh-core`, delta, annuelle, gel** : AC-3, AC-1, AC-8 (`vat_returns.rs`, `vat_annual.rs`).
- [ ] **T3 — `kesh-db`** : AC-9 (`repositories/vat_returns.rs`, `vat_net_rates.rs`, `vat_activities.rs`,
  `errors.rs`) ; **gate complet** (règle `kesh-db`).
- [ ] **T4 — `kesh-api`** : AC-10, AC-1, AC-4, AC-6, AC-7 (`depots_tva.rs`, `concordance_annuelle.rs`, `errors.rs`).
- [ ] **T5 — tests e2e** : montage du décompte TDFN déposé (C-5a-24, dans `tests/common/tdfn.rs` de 86-5a1) ; e2e
  AC-1, AC-2, AC-4, AC-5, AC-7, AC-11.
- [ ] **T6 — textes et écran des activités** : AC-12, AC-13, AC-14 (libellé, test des tables, capture), AC-15 ;
  garde G33 verte.
- [ ] **T7 — mutations** (§ Dev Notes), chacune nommée au Change Log avec le test qui rougit.
- [ ] **T8 — gates** (§ Dev Notes) ; Change Log, File List, notes de version.

## Dev Notes

### Ce que cette story ne fait pas

- Ni le calcul du formulaire TDFN, ni la concordance de période, ni le XML, ni l'instantané lui-même (86-5a1).
- Ni l'écran du formulaire TDFN, ni son PDF, ni son CSV (86-5b) ; ni le taux forfaitaire (non servi à la sortie de
  l'Epic 86 : ex-86-6, epic de suite) ; ni l'écriture de décompte (ex-86-7, epic « Comptabiliser et payer ») ; ni les
  transitions de méthode (ex-86-8, Epic 87).
- Ni migration, ni route neuve, ni action d'audit neuve.

### Pièges

- **`CHIFFRES_DU_FORMULAIRE` itéré en dur** : `somme_des_instantanes` (`vat_annual.rs:422`) rendrait dix-neuf chiffres
  pour une somme TDFN, et l'ordre du delta (`vat_returns.rs:1274-1279`) de même ; tous deux passent par
  `chiffres_de_la_methode` (86-5a1, inventaire classe 2).
- **JSON effectif du brouillon périmé** : `category` devient `Option`, toujours `Some` pour les listes existantes ;
  les champs neufs sont omis quand vides ; un test compare l'octet (AC-7).
- **Données jamais vues par l'Epic 84** (commun avec 86-5a1) : un instantané TDFN porte `rate_category = NULL` sur les
  lignes d'activité ; `counted_line_in_rate_range_in_tx` (`vat_returns.rs:1103`) filtre par égalité de catégorie et
  les ignore donc — voulu (AC-5).
- **Ordre des verrous** : la garde du taux net lit `vat_returns` sous la sentinelle de société que prennent déjà les
  routes de 86-1b et le dépôt (C-0-8 de l'Epic 84 : société → … → `vat_returns`) ; aucun verrou neuf.
- **Instantané sans taux** : la concordance annuelle tire l'instantané du grand livre sans filtrer les avertissements
  bloquants ; les champs facultatifs (86-5a1 AC-18, C-5a-27) évitent le `500` (AC-2) ; un dépôt ne passe jamais
  l'instantané sans taux, si bien que le gel (AC-8) suppose les taux sans les lire.

### Tests prescrits

- **`kesh-core`** (`vat_returns_tests.rs`, `vat_annual_tests.rs`) : AC-1 (somme, comparaison, delta, sans
  différence), AC-3, AC-8.
- **`kesh-db`** : AC-11 (`crates/kesh-db/tests/vat_return_freezes.rs`, module neuf).
- **`kesh-api`** : e2e `vat_returns_e2e.rs` et `vat_returns_corrections_e2e.rs` (AC-4, AC-6, XML type 2),
  `vat_annual_e2e.rs` (AC-1, AC-2), `vat_return_freezes_e2e.rs` (AC-5, AC-11), brouillon périmé (AC-2 brouillon
  refusé, AC-7 ; fichier des écarts de 84-3a recontrôlé à T0) ; garde G33.
- **Frontend** (AC-14) : `vat-activities-labels.test.ts` ; `i18n-keys.test.ts` (AC-13).

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

Numéros d'origine gardés ; les autres sont à 86-5a1 ; M12 et M17 sont **communes** (le test de 86-5a1 et celui de
cette story rougissent tous deux).

| # | Mutation | Doit rougir |
|---|---|---|
| M7 | garde du taux net retirée de `upsert_in_tx` ; ou lit aussi `reopened` | AC-11 |
| M8 | `somme_des_instantanes` ignore les activités | AC-1 |
| M12 | `rate_category` gardé sur les lignes d'activité de l'instantané (commune) | AC-5 ; et 86-5a1 AC-19 |
| M15 | `ecarts` ignore `delta.supplies_per_activity` | AC-7 |
| M17 | `instantane_du_formulaire` rejette une activité sans taux (taux obligatoire) (commune) | AC-2 (e2e de la concordance annuelle, `200`, non `500`) ; et 86-5a1 AC-18 |

### Inventaire des sites non résolus

**Classe 1 — un site qui traite les lignes par taux (`supplies_per_rate`) et oublie les activités** (inventaire
complet et clos à la fiche 86-5a1, 26 sites à e839c4990, `grep -rn 'supplies_per_rate' crates --include=*.rs` hors
tests). Sites résolus par cette story :

| Site | Résolution |
|---|---|
| `vat_returns.rs:1185, :1196, :1257, :1304` (delta) | AC-3 |
| `vat_annual.rs:352, :443, :662, :1080` | AC-1 |
| `depots_tva.rs:472` (brouillon périmé, `ecarts`) | AC-7 |
| `depots_tva.rs:742, :868` (détail) | AC-6 |
| `concordance_annuelle.rs:917` | AC-1 |

Les autres sites sont résolus par 86-5a1 ou y sont des angles morts assumés (86-5b).

**Classe 2 — un site qui itère `CHIFFRES_DU_FORMULAIRE`** : `vat_annual.rs:422` → `chiffres_de_la_methode` (AC-1) ;
`vat_returns.rs:1274-1279` (ordre du delta) → idem (AC-3) ; les autres sites : 86-5a1.

**Classe 5 — un chemin d'écriture d'un taux net qui échappe au gel** : ensemble clos de l'inventaire de 86-1a —
`vat_net_rates::upsert_in_tx`, `vat_net_rates::delete_in_tx`, `vat_activities::delete_in_tx` ; chacun appelle
`refuser_si_taux_net_fige` (AC-9) ; inventaire recompté à T0 par `grep -rn 'vat_net_rates' crates/kesh-db/src` (toute
écriture hors de ces trois fonctions est un finding).

### Dérogation à la règle de splitting

Retirée : la story touche **cinq modules** (décompte selon la règle de la fiche d'origine, crates et frontend, la
documentation à part) — `kesh-core` (delta, concordance annuelle, fonction du gel), `kesh-db` (trois dépôts, une
erreur), `kesh-api` (deux services, les erreurs), `kesh-i18n` (une clé) et le frontend (table des refus de l'écran des
activités) — soit cinq ou moins : la règle de splitting préventif ne s'applique pas. Si une passe voit un défaut
recyclé, le signal se déclare au Project Lead (C-0-18) ; aucune story ne sort plus.

### Audit, RBAC, multi-société, captures

- **Audit** : aucune action neuve ; les audits des dépôts (`vat_return.*`) inchangés (`pour_audit_commun` écrit les
  champs neufs du brouillon périmé, AC-7) ; un refus `VAT_NET_RATE_FROZEN` n'écrit rien (transaction annulée, test
  AC-11).
- **RBAC** : aucune route neuve ; exigences existantes (`EXIGENCE_DEPOSER`, `EXIGENCE_LIRE_DEPOT`) ; écritures des
  taux nets : Administrateur (86-1b).
- **Multi-société** : instantanés lus pour `acces.company_id()` (et `company_id` filtré dans
  `filed_snapshots_of_year_in_tx`) ; test AC-11.
- **Captures** : une seule, le refus `VAT_NET_RATE_FROZEN` au dialogue d'un taux net (AC-14).

### Gates prescrits (au développement, non lancés à la préparation)

- La story touche `crates/kesh-db/` (dépôts) : **nextest complète, sans ciblage**, au dernier commit de code (et
  pendant la boucle dès qu'un patch touche un dépôt) ; base de gate remise à zéro avant.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`).
- **E2E partiel** : la spec de l'écran des activités de 86-2 si AC-14 la touche.
- `scripts/gate-ci.sh` et E2E complet : fin d'epic.

### Références

- Conception : § 1.4, § 4, § 6.1, § 12 *TVA-6*. Registre : C-0-1, C-0-5, C-0-11, C-0-15, C-0-18, C-0-19.
- Fiches : `84-1` (instantané, C-1-1, C-1-5), `84-2` (AC-9, `VAT_RATE_FROZEN`), `84-3a`, `84-4a`, `84-5` ; 86-1a,
  86-1b, 86-2, 86-5a1, 86-5b ; ex-86-6, ex-86-7 et ex-86-8 (sorties de l'epic, C-0-16, C-0-17, C-0-18).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| D-0 | **86-5a1** | Tout ce qu'elle livre : motif levé pour la TDFN ; `chiffres_de_la_methode`, `variante_simple`, `CHIFFRE_PAR_ACTIVITE`, `LigneParActivite`, `totaux_simples` ; instantané `supplies_per_activity` (`rate`, `ownRate`, `tax` facultatifs) et ses lignes (`amount = 0`, `rate_category = None`) ; XML `simpleTaxRateMethod` depuis l'instantané ; titres des avertissements ; montages `tests/common/tdfn.rs` ; conversions des tests `method_not_served` des dépôts et de la concordance annuelle (service seul). |
| D-1 | **86-1a** (domaine, dépôts) et **86-1b** (routes) | De 86-1a : `VatNetRate` (`activity_id`, `year`, `method()`, `rate`, `own_rate`) ; écritures `vat_net_rates::upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx` sous la sentinelle de société, où la garde AC-9 s'insère. De **86-1b** : les routes `PUT`/`DELETE …/net-rates/{year}` et `DELETE /vat-activities/{id}` que les e2e d'AC-11 appellent (la garde est aux dépôts de 86-1a, le mappage `409` à cette story). |
| D-4 | **86-5b** | Ce qu'elle attend des dépôts et de la concordance annuelle : `suppliesPerActivity` de la concordance annuelle et du delta (`box`, `label`, C-5a-26), écarts du brouillon périmé sous `list: "suppliesPerActivity"` (AC-7). Écarts de forme signalés à l'orchestrateur à la validation P1 de l'ex-86-5a. |
| D-5 | **ex-86-6** (epic de suite des taux forfaitaires, fiche `moved`) | La garde du taux net vaut pour toute méthode de taux, `flat_rate` compris : l'epic de suite la réemploiera sans reprise. |
| D-6 | **ex-86-7** (epic « Comptabiliser et payer », fiche `moved`) | Montages TDFN réutilisables, dont le décompte déposé (C-5a-24, commun avec 86-5a1). |
| D-8 | **Epic 84** | 84-6a, 84-6b, 84-7 terminées quand la branche reprend la tête de l'Epic 84 : lignes citées recontrôlées (dépôts, pièces, concordance annuelle) ; aucune attente neuve. |
| D-10 | **Epic 87** | TDFN + reçu reste `consideration_not_served` (C-0-11) ; Q-5a-8 signalée à ex-86-8. |
| D-11 | **86-2** | Table `VAT_ACTIVITIES_REFUSAL_LABELS` et son test `vat-activities-labels.test.ts` (sa D-3 attend de 86-5a — de cette story — le libellé de `VAT_NET_RATE_FROZEN`, AC-14) ; dialogue d'un taux net qui affiche le refus. |

(Les références D-2, D-3, D-7 et D-9 de l'ex-86-5a sont des attentes de 86-5a1 ; les numéros d'origine sont gardés.)

## Choix autonomes et questions produit

Numéros d'origine gardés (ex-86-5a). Propres à cette story : C-5a-14, C-5a-15. **Communs** avec 86-5a1 (recopiés,
dit ici et là) : C-5a-13, C-5a-24, C-5a-26, C-5a-27. Les autres choix et toutes les questions (Q-5a-1 à Q-5a-8) sont
dans 86-5a1 ; cette story en écrit l'effet au manuel (Q-5a-1, Q-5a-6, Q-5a-8 : AC-15).

- **C-5a-13** (commun avec 86-5a1) — `rate_category = NULL` sur les lignes d'instantané d'un code d'activité :
  `VAT_RATE_FROZEN` ne gèle pas un taux légal qui ne fait aucun chiffre TDFN (acquisitions TDFN gelées comme avant).
  Posé par 86-5a1 (AC-19), son effet sur le gel est testé ici (AC-5). Alternative : sur-gel accepté (contraire à
  « refuser seulement l'impossible »).
- **C-5a-14** — `VAT_NET_RATE_FROZEN` lu par valeur dans les instantanés déposés de l'année (aucune migration, aucune
  relecture de `vat_codes`, C-1-1 de l'Epic 84) ; gèlent `rate` et `method`, et la suppression ; `own_rate`,
  `granted_on`, `afc_reference` restent libres.
- **C-5a-15** — Aucun champ `edit_permission` ni « figé » sur les taux nets : non pertinent (ce ne sont pas des
  écritures ; le `409` suffit). Son libellé à l'écran des activités est ajouté ici (AC-14), comme 86-2 l'attend (D-3
  de 86-2). *(Amendé à la validation P1 de l'ex-86-5a : la fiche renvoyait au traitement générique de 86-2.)*
- **C-5a-24** (commun avec 86-5a1) — Montages TDFN réutilisables par l'epic de suite des taux forfaitaires (ex-86-6)
  et par l'epic « Comptabiliser et payer » (ex-86-7) : `crates/kesh-api/tests/common/tdfn.rs` (année TDFN, activités,
  taux nets, ventes d'activité — 86-5a1 ; décompte déposé — ici), déclaré dans `tests/common/mod.rs`.
- **C-5a-26** (validation P1 ; commun avec 86-5a1) — Formes alignées sur ce que 86-5b attend quand c'est sans coût :
  `box` sur les lignes par activité du formulaire, de l'instantané (86-5a1), du delta et de la concordance annuelle
  (ici) ; `label` sur le delta ; `rate`, `ownRate`, `tax` à `null` quand le taux manque ; écarts du brouillon périmé
  sous `list: "suppliesPerActivity"` (AC-7). Non repris : le numéro et le libellé de l'activité recopiés sur chaque
  avertissement, les noms `year`/`rateMethod` ; `suppliesPerActivity` et `activityId` omis plutôt que `null`/vides en
  effective (JSON effectif identique à l'octet). Réversible avant développement.
- **C-5a-27** (validation P2 ; commun avec 86-5a1) — Dans l'instantané (86-5a1 AC-18), le delta (AC-3) et la
  concordance annuelle (AC-1), `rate`, `ownRate` et `tax` d'une activité sont **facultatifs** (`null` quand aucun taux
  net de l'année n'est de la méthode), comme au formulaire : l'instantané se tire aussi du grand livre par la
  concordance annuelle, qui ne filtre aucun avertissement bloquant ; un taux obligatoire y aurait rendu un `500` sur
  une lecture (test AC-2). Le dépôt, lui, ne passe jamais l'instantané sans taux (XML d'essai refusé). Alternative :
  refuser la concordance annuelle d'une année dont une activité n'a pas de taux (refus que ni la conception ni
  l'Epic 84 ne posent). Réversible avant développement.

## Notes de version (à assembler à la release)

- **Ajouté** — Les dépôts d'une année décomptée selon la **méthode des taux de la dette fiscale nette** (TDFN) :
  premier dépôt, réouverture, rectificatif et concordance annuelle, avec leurs chiffres par activité.
- ⚠️ **Changé (contrat de l'API)** — La concordance annuelle et `vat-returns` servent une année en TDFN, avec
  `suppliesPerActivity` ; les `details` de `409 VAT_RETURN_STALE` portent des écarts `rates[]` de `list:
  "suppliesPerActivity"`.
- ⚠️ **Changé (contrat de l'API)** — `409 VAT_NET_RATE_FROZEN` : le taux net d'une année dont un décompte déposé compte
  une ligne de l'activité ne se modifie plus et ne se supprime plus.
- **Changé** — Un taux légal n'est plus figé par une ligne de vente d'activité comptée en TDFN. Le brouillon périmé
  d'un décompte TDFN liste ses écarts par activité.
- **Limites** — voir 86-5a1 (chiffres de 2025 et sens du 415 à confirmer, pas de fichier XML avant 2025, correction
  TDFN non comptée si l'année repasse en méthode effective) ; le manuel les dit (AC-15).

## Dev Agent Record

### Agent Model Used

(à remplir au développement)

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — **Découpage (C-0-18)**. Historique de l'ex-86-5a (`86-5a-formulaire-tdfn-serveur.md`, dont le Change
  Log fait foi) : fiche créée le 2026-12-10 (`bmad-create-story`, mode non interactif) ; **validation P1** (passe
  complète) : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 11 LOW, tous de la fiche d'origine, remédiés ; **validation P2** (ciblée
  sur la P1) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW, dont un MEDIUM **recyclé** (instantané à taux obligatoire, né de
  la remédiation P1), remédiés — ce défaut recyclé a fait appliquer C-0-15, d'où l'arbitrage C-0-18. Cette fiche
  reçoit les dépôts, le brouillon périmé, le rectificatif, la concordance annuelle et le gel du taux net (ex-AC-C5,
  les tests e2e d'AC-D1, AC-D3 à AC-D7, AC-F1 à AC-F4, AC-G7, et AC-G5, AC-G6, AC-H1 en partie), **15 AC** renumérotés
  (table de correspondance en tête) ; dépend de 86-5a1. Choix propres C-5a-14 et C-5a-15 ; communs C-5a-13, C-5a-24,
  C-5a-26, C-5a-27 ; mutations M7, M8, M15, et M12, M17 communes. Promesses « en 86-6 » retirées (ex-86-6, epic de
  suite ; la garde du taux net reste générique). Classe 5 de l'inventaire ajoutée (chemins d'écriture d'un taux net,
  repris de l'AC sur les trois chemins de 86-1a). Dérogation retirée : cinq modules. Statut `drafted` ; prochaine
  étape : une passe de validation complète.
