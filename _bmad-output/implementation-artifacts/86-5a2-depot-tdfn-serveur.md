# Story 86-5a2 — Dépôts TDFN, brouillon périmé, rectificatif, concordance annuelle et gel du taux net, côté serveur

Status: ready-for-dev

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
| Instantané d'un dépôt, delta | `crates/kesh-core/src/accounting/vat_returns.rs:555` `InstantaneDecompte` (champs d'activités posés par 86-5a1), `:1183` `DeltaDecompte`, `:1192` `est_nul`, `:1262` `delta_entre_instantanes` (ordre des chiffres `:1273-1284`) | delta par activité (AC-3) |
| Brouillon périmé | `services/depots_tva.rs:452` `ecarts` (`:471-488`, `EcartParTaux` `:211-222`, `category: String`), `pour_audit_commun` `:332` | écarts par activité (AC-7) |
| Concordance annuelle | `crates/kesh-core/src/accounting/vat_annual.rs:412` `somme_des_instantanes` (itère `CHIFFRES_DU_FORMULAIRE` `:422`), `:346` `sommer_par_taux`, `:519` `chiffres_compares`, `:604` `instantane_de_la_concordance`, `:574` `par_taux_du_delta`, `:1077` `est_sans_difference` ; service `services/concordance_annuelle.rs:111` `instantane_de` (appelée `:168`), `:153` (motif), `:917` (JSON), `par_taux` `:720-735` | activités sommées et comparées ; chiffres par méthode (AC-1) |
| Dépôts, réouverture, rectificatif | `services/depots_tva.rs` (création par `formulaire_tva_et_entree_sur` puis `instantane_du_formulaire` ; XML par `produire_xml` ; XML d'essai refusé par `xml_de_l_instantane(None, …)?` de `enregistrer_brouillon_in_tx` `:1111` (doc `:1094-1102`) ; réglage changé → `settings_changed` `:1369-1382`) ; détail `:742`, `:868` | aucune règle neuve ; le détail rend les activités (AC-4, AC-6) |
| Gel des écritures | 84-2 : par `journal_entry_id` des lignes d'instantané (`409 VAT_RETURN_FROZEN`, `409 VAT_PERIOD_FILED`) | inchangé (AC-5) |
| Gel des taux légaux | `crates/kesh-db/src/repositories/vat_rates.rs:654` `refuser_si_ligne_comptee` ; `repositories/vat_returns.rs:1103` `counted_line_in_rate_range_in_tx` (statut `filed` seul, `LOCK IN SHARE MODE`, sentinelle de société) ; `DbError::VatRateFrozen` `kesh-db/src/errors.rs:2899`, code `:3534` ; `kesh-api/src/errors.rs:2870` `vat_freeze_details` (doc `:2865`), `:2958` message (`vat_freeze_message` `:2914`), `:8455` mappage `409` | symétrique `VAT_NET_RATE_FROZEN` (AC-8 à AC-11) ; un taux légal n'est plus gelé par une ligne d'activité (`rate_category = NULL`, 86-5a1 AC-19), test AC-5 |
| Lecture d'un décompte et de son instantané | `kesh-db/src/entities/vat_return.rs:108` `VatReturnRecord::instantane()` (relit `figures_json`, erreur → `DbError::Invariant`) ; `repositories/vat_returns.rs:726` `list_by_year_on` (tous les statuts, sans verrou) ; `DbError::Invariant` `errors.rs:3183` | AC-9 réemploie `instantane()` et `COLONNES` : aucune seconde lecture de `figures` |
| Variantes de `DbError` énumérées sans `_` | `kesh-db/src/repositories/vat_recoding.rs:1184-1208` `refus_d_element` (`match` exhaustif, « une variante neuve doit y être classée », `VatRateFrozen` `:1208`) ; `kesh-api/tests/textes_coherents.rs:967-974` (table des clés de message à un site, `vat-rate-frozen` et ses variables) | `VatNetRateFrozen` y est classée (AC-9) ; `vat-net-rate-frozen` y est inscrite (AC-13) |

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
`chiffres_de_la_methode(modele.method)` (non plus `CHIFFRES_DU_FORMULAIRE`) et **pose explicitement**
`supplies_per_activity: sommer_par_activite(parties)` (sans quoi le `..modele.clone()` de la fin de la fonction y
laisserait les activités de `modele`, `vat_annual.rs:457`) : somme par `(activity_id, rate normalisé)`, `rate` étant un `Option` (fonction
`sommer_par_activite`, patron de `sommer_par_taux` `:346` ; une activité sans taux se somme à part, `rate = None`,
base seule, `tax = None` ; numéro et libellé de la **première** partie qui porte la clé, `own_rate` de même ; tri
`ordonner_par_activite`, AC-3), les totaux par somme des totaux (en TDFN `input_tax = 0` : `payable = tax_due`, la
formule de la fonction vaut telle quelle, et 500/510 viennent de `chiffres_de_solde`) ; `chiffres_compares` (`:519`)
ne change que par l'ordre et la liste des chiffres, qu'il tient de `delta_entre_instantanes` (AC-3), et son
doc-comment (`:516`, « tous les chiffres du formulaire ») dit « les chiffres de la méthode » ; la réponse
(`concordance_annuelle.rs:917`) porte `suppliesPerActivity` (une fonction `par_activite` sur le patron de `par_taux`,
`:720-735` : `box`, `activityId`, `activityNumber`, `label`, `rate`, `filedBase`, `ledgerBase`, `deltaBase`,
`filedTax`, `ledgerTax`, `deltaTax` — `rate` et les trois impôts `null` quand le taux manque —, la clé **omise en
méthode effective, présente (éventuellement `[]`) dès que la méthode est simple**, C-5a2-2) ;
`instantane_de_la_concordance` (`:604`) pose les activités du delta par `par_activite_du_delta` (patron de
`par_taux_du_delta` `:574` : lignes nulles retirées, `own_rate = None` — le delta ne le porte pas, le XML ne le lit
pas) ; `est_sans_difference` (`:1077`) les lit (base et impôt, un impôt `None` valant zéro). Le XML type 3 d'une année
TDFN est `simpleTaxRateMethod` (86-5a1 AC-20). Test e2e : une année TDFN semestrielle, deux périodes déposées, une
correction datée dans la première, delta d'une activité.

**AC-2** (ex-AC-D1, ses tests e2e ; la partie pure — champs facultatifs de l'instantané et aller-retour — est 86-5a1
AC-18) — Une activité sans taux net à la concordance annuelle et au brouillon : e2e — une année TDFN dont une vente
d'activité n'a pas de taux net → `GET /vat-returns/annual-reconciliation?year=` (concordance annuelle) répond `200`
avec la ligne sans taux de `suppliesPerActivity` (`rate`, `filedTax`, `ledgerTax`, `deltaTax` à `null` — les champs
de AC-1 ; la réponse ne porte ni `ownRate` ni `tax`), jamais `500` ; `blocking` reste la liste close de l'Epic 84
(`Blocage::CODES`, `vat_annual.rs:171-177` ; `concordance_annuelle.rs:767-776`) : aucun avertissement du formulaire n'y
entre, et la période qui porte la vente sans taux, qui n'a donc aucun décompte déposé, y paraît en `period_not_filed`
(`periods` la nomme, comme toute période sans décompte déposé ; `ready: false`, `provisional: true`) ; la création du brouillon de cette période (`POST /vat-returns { year, period }`) est refusée
`409 VAT_XML_FORM_NOT_FILEABLE` (XML d'essai refusé par `VAT_NET_RATE_MISSING`, `depots_tva.rs:1111`). Aucun code de
blocage neuf (Q-5a2-1).

### B. Le delta, le dépôt, le rectificatif

**AC-3** (ex-AC-D3) — `DeltaDecompte` gagne `supplies_per_activity: Vec<DeltaParActivite>`
(`#[serde(skip_serializing_if = "Vec::is_empty")]` : le JSON d'un delta effectif ne change pas d'un octet, test) ; clé
`(activity_id, rate normalisé)` (`rate.normalize()` comme `delta_par_taux` `:1226` : `7.80` et `7.8` sont la même
clé), `rate: Option<Decimal>` ; champs `box`, `activityId`, `activityNumber`, `label`, `rate`, `previousBase`,
`currentBase`, `deltaBase`, `previousTax`, `currentTax`, `deltaTax` (les trois impôts `Option`, `None` si et seulement
si `rate` l'est, la clé portant le taux des deux côtés ; sinon `base × rate / 100` exact, comme au formulaire) ; numéro
et libellé de l'instantané courant, à défaut du précédent ; tri unique `ordonner_par_activite` (numéro d'activité à
l'octet, puis taux décroissant, sans taux en dernier, puis identifiant), réemployé par la somme de AC-1 — une seule
écriture de l'ordre. `delta_entre_instantanes` (`:1262`) le remplit ; `est_nul` (`:1192`) le lit (impôt `None` = 0).
Les chiffres du delta suivent l'ordre de `chiffres_de_la_methode(courant.method)` (`:1273-1284` : la liste et le
`rang` ne lisent plus `CHIFFRES_DU_FORMULAIRE` en dur ; les chiffres présents d'un côté seulement viennent ensuite,
croissants, comme aujourd'hui ; le doc-comment de la fonction (`:1254`, « dans l'ordre de `CHIFFRES_DU_FORMULAIRE` »)
est récrit de même, ainsi que sa ligne « `supplies_per_rate`, `acquisitions` : un élément par clé `(box, category,
rate)` » (`:1257-1258`, les activités s'y ajoutent) et le doc-comment d'`est_nul` (`:1191`) ; `courant` et `precedent` ont la même méthode, le réglage changé étant refusé avant,
`settings_changed`). Test : rectificatif TDFN dont une vente d'activité est corrigée → delta de l'activité et du 200 ;
delta TDFN sans aucun des chiffres propres à la méthode effective (205, 400, 405, 410, 420) ; une activité dont le
taux net change → deux lignes (l'ancien taux, le nouveau).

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
`suppliesPerActivity` rendu depuis `figures` (`f["suppliesPerActivity"]`, à défaut `[]` quand la méthode du décompte
est simple — l'instantané omet la clé vide —, omis quand elle est effective, C-5a2-2) ; `delta` du détail d'un
rectificatif porte `suppliesPerActivity` (AC-3) ; aucun autre changement de forme.

**AC-7** (ex-AC-D7) — **Brouillon périmé** (`409 VAT_RETURN_STALE`, `ecarts`, `depots_tva.rs:452`) : la boucle des
listes (`:471-488`) parcourt aussi `delta.supplies_per_activity`, sous `list: "suppliesPerActivity"` ; `EcartParTaux`
(`:213-222`) gagne `activity_id`, `activity_number`, `label` (`Option`, omis quand `None`), `category` devient
`Option<String>` (omis quand `None`) et `rate`, `snapshot_tax`, `ledger_tax` deviennent `Option<Decimal>` (`null`
quand le taux d'une activité manque, C-5a-26 ; toujours `Some` pour les deux listes existantes) : JSON effectif
inchangé à l'octet, test ; `pour_audit_commun` (`:332`) écrit les mêmes champs en snake_case (`rate`, `snapshot_tax`,
`ledger_tax` en chaîne ou `null` — l'appel `to_string()` de `:343-347` passe par l'`Option` —, les champs d'activité et
`category` omis quand `None` : l'audit d'un écart effectif inchangé, test). `est_vide` lit `rates` comme
avant. Test e2e : brouillon TDFN, vente d'activité ajoutée dans la période → `409 VAT_RETURN_STALE`, un élément
`rates[]` de `list: "suppliesPerActivity"` portant l'activité ; un taux net changé avant dépôt → un élément par taux ;
un taux net supprimé avant dépôt → **deux** éléments (clé `(activité, taux)`, AC-3) : l'ancien taux (`ledgerBase`
à 0, impôts présents des deux côtés) et le taux `null` (`snapshotBase` à 0, `snapshotTax` et `ledgerTax` `null` tous
deux).

### C. Le gel du taux net (`409 VAT_NET_RATE_FROZEN`)

**AC-8** (ex-AC-F1) — `kesh-core` : `pub fn decompte_qui_compte_l_activite(instantanes: &[(i64, NaiveDate, NaiveDate,
InstantaneDecompte)], activity_id: i64) -> Option<(i64, NaiveDate, NaiveDate)>` (dans `vat_returns.rs`) : le premier
décompte (plus petite `period_start`, puis plus petit identifiant) dont `supplies_per_activity` porte l'activité. Pur,
testé (aucun, un, deux décomptes ; activité absente ; concordance annuelle comprise).

**AC-9** (ex-AC-F2) — `kesh-db` : `vat_returns::filed_snapshots_of_year_in_tx(tx, company_id, year)` (statut `filed`
seul, dans le SQL ; `LOCK IN SHARE MODE` ; `company_id` filtré ; mêmes `COLONNES` que `list_by_year_on` `:726`, qu'il ne
réemploie pas parce qu'elle ne verrouille pas et ne filtre pas le statut) rend des `VatReturnRecord` dont
l'instantané se relit par `VatReturnRecord::instantane()` (`entities/vat_return.rs:108` ; erreur de lecture →
`DbError::Invariant`, aucune seconde lecture de `figures`) ; `vat_net_rates::refuser_si_taux_net_fige(tx, company_id,
activity_id, year)` → `DbError::VatNetRateFrozen { activity_id, year, vat_return_id, period_start, period_end }`
(variante neuve, `error_code` `"VAT_NET_RATE_FROZEN"`, classée dans `refus_d_element` de `vat_recoding.rs:1184-1208`
— `match` exhaustif sans `_`, un refus de taux net n'étant le refus d'aucun geste du recodage), appelée **dans**
`upsert_in_tx` (quand le `rate` ou la `method` d'une ligne existante **diffèrent** de ceux qu'elle porte — comparés
dans la transaction, sur la ligne déjà lue pour la version —, et à la création, par défense : un décompte déposé qui
compte l'activité porte son taux, donc sa ligne existe ; ce cas ne se teste qu'en base, par un instantané posé à la
main), `delete_in_tx` et `vat_activities::delete_in_tx` (avant la suppression des taux, **pour chaque année** dont l'activité
porte un taux, lue dans la même transaction ; défense, l'activité employée par un code étant déjà refusée
`409 VAT_ACTIVITY_IN_USE` par 86-1b) — les trois chemins
d'écriture de l'inventaire de 86-1a, et aucun autre (l'import d'installation de la sauvegarde remplace tout, hors
garde, comme pour les taux légaux : C-5a2-3).

**AC-10** (ex-AC-F3) — `kesh-api` : `409 VAT_NET_RATE_FROZEN`, rangé avec les trois refus de 84-2
(`errors.rs:8455`), `details` par `vat_freeze_details` (`:2870` ; `{ activityId, year, vatReturnId, periodStart,
periodEnd }`, ISO), message traduit (clé `vat-net-rate-frozen`, quatre locales, dates suisses, AC-13) par
`vat_freeze_message` (`:2914`) ; les doc-comments de `vat_freeze_details` (`:2865`, trois codes nommés) et de
`vat_freeze_message` (`:2909-2913`, « Trois clés ») en disent la quatrième variante ; le commentaire du mappage
(`:8449-8452`) de même.

**AC-11** (ex-AC-F4) — Tests `kesh-db` (`crates/kesh-db/tests/vat_return_freezes.rs`, fichier de 84-2 : un `mod`
neuf, helpers `depose`, `rouvrir`, `societe_b` réemployés) : les trois chemins refusés quand un décompte déposé de l'année compte l'activité ; admis quand il est `reopened`, `superseded`
(sa version `filed` remplaçante ne compte plus l'activité) ou `draft`, ou d'une autre année, ou d'une autre société ;
changement de `own_rate`, de `granted_on` ou d'`afc_reference` seul admis ; création refusée (instantané posé à la main,
AC-9) ; et e2e (`vat_return_freezes_e2e.rs`, fichier de 84-2 : un test neuf par cas) par HTTP sur `PUT` et `DELETE
/vat-activities/{id}/net-rates/{year}`, aucune trace d'audit écrite au refus.

### D. Le contrat, les textes, l'écran des activités

**AC-12** (ex-AC-G5, partie dépôts) — `docs/api-external.md` : les dépôts (lignes 2663-2700 dont `:2692`, `:2675`),
le brouillon périmé (`:2726-2728` : `rates[]` de `list: "suppliesPerActivity"`, `category`, `rate` et impôts
facultatifs), le delta d'un rectificatif (`:2843-2848` : `suppliesPerActivity`), la concordance annuelle (`:2874-2889` :
liste des motifs `:2877`, TDFN servie, `suppliesPerActivity`), le tableau des erreurs (ligne neuve `409
VAT_NET_RATE_FROZEN` à côté de `VAT_RATE_FROZEN`, ligne 3161) ; lignes recontrôlées à T0 par `grep -n
'method_not_served\|suppliesPerRate' docs/api-external.md` ; chaque changement marqué ⚠️ et « *depuis la release de l'Epic 86* » ; la partie dépôts, delta, brouillon périmé et
concordance annuelle s'écrit au temps 1 (T3, avec le code qu'elle décrit), la ligne de `VAT_NET_RATE_FROZEN` au temps 2
(T8). Le formulaire,
la concordance de période, le XML, `method_not_served` et les avertissements sont décrits par 86-5a1 AC-28.

**AC-13** (ex-AC-G6, partie gel) — Clé i18n `vat-net-rate-frozen` (quatre locales,
`crates/kesh-i18n/locales/*/messages.ftl`, bloc de la story ; variables `periodStart`, `periodEnd` (dates suisses) et `year` (passée en
chaîne, `year.to_string()`, sans séparateur de milliers), aucune
variable de taux : le texte ne cite pas de chiffre, C-0-21) ; inscrite à la table des clés de message à un site de
`crates/kesh-api/tests/textes_coherents.rs` (`:967-974`, à côté de `vat-rate-frozen` : clé, un site, variables Fluent
↔ variables Rust du repli de `vat_freeze_message`), que `les_replis_rust_suivent_le_catalogue` compare ;
`sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` recompté. Les trois titres d'avertissement sont à 86-5a1
AC-29.

**AC-14** (ex-AC-G7) — **Le refus du taux net figé à l'écran des activités** (attente D-3 de 86-2) : entrée
`VAT_NET_RATE_FROZEN` dans `VAT_ACTIVITIES_REFUSAL_LABELS` (`frontend/src/lib/features/vat-activities/`, table de 86-2,
forme `code → [suffixe, repli]`, **à la forme imposée de G28** : une entrée par ligne, clé littérale, aucun
commentaire dans le bloc ; nom de la clé sur le patron des entrées voisines, fixé à T0) et sa clé dans les quatre
catalogues (un texte sans chiffre :
« un décompte déposé compte une ligne de cette activité pour cette année ; rouvrez-le pour modifier le taux ») ; le
test des tables `vat-activities-labels.test.ts` fige le code et sa clé ; l'exemple de repli d'un code inconnu, qui
citait `VAT_NET_RATE_FROZEN`, passe à un autre code inconnu — **retiré par 86-2** (reprise croisée) : à T0, si
l'exemple cite encore ce code, cette story le remplace. Contrôle visible modifié (un avis du formulaire du taux net — quatre champs ou plus, donc un panneau de la page depuis
la règle d'interface du 10.12 (C-0-22) ; 86-2 reste écrite en dialogue à la préparation : à T0, relire sa forme et
poser l'avis dans celle qu'elle a livrée) :
**une capture** du formulaire montrant le refus, sur une base de démonstration (décompte TDFN déposé par l'API), au Dev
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
Deux temps ordonnés (C-5a2-1, dérogation C-0-15), chacun avec son commit, sa revue de code complète et son gate ; le
second ne s'ouvre qu'une fois le premier relu.

- **Temps 1 — Les dépôts en TDFN** (AC-1 à AC-7 ; `kesh-core/accounting`, `kesh-api/services`) :
  - [ ] **T1 — Tests d'abord** (rougissent sans le code) : AC-1 (somme, comparaison, delta, sans différence), AC-3.
  - [ ] **T2 — `kesh-core`** : AC-3, AC-1 (`vat_returns.rs`, `vat_annual.rs`).
  - [ ] **T3 — `kesh-api`** : AC-1, AC-4, AC-6, AC-7 (`depots_tva.rs`, `concordance_annuelle.rs`) ; AC-12, partie
    dépôts (`docs/api-external.md`).
  - [ ] **T4 — e2e** : montage du décompte TDFN déposé (C-5a-24, dans `tests/common/tdfn.rs` de 86-5a1) ; AC-1, AC-2,
    AC-4, AC-5, AC-7 ; mutations M8, M12, M15, M17 ; gate du temps 1 (nextest complète, E2E partiel sans objet : aucun
    écran) ; commit, revue.
- **Temps 2 — Le gel du taux net** (AC-8 à AC-15 ; `kesh-core`, `kesh-db`, `kesh-api/errors`, `kesh-i18n`, frontend) :
  - [ ] **T5 — Tests d'abord** : AC-8, AC-11.
  - [ ] **T6 — `kesh-core` et `kesh-db`** : AC-8, AC-9 (`vat_returns.rs`, `repositories/vat_returns.rs`,
    `vat_net_rates.rs`, `vat_activities.rs`, `errors.rs`, `vat_recoding.rs`) ; **gate complet** (règle `kesh-db`).
  - [ ] **T7 — `kesh-api`, e2e** : AC-10, AC-11 (`errors.rs`, `vat_return_freezes_e2e.rs`) ; mutation M7.
  - [ ] **T8 — textes et écran des activités** : AC-12 (ligne `VAT_NET_RATE_FROZEN`), AC-13 (dont `textes_coherents.rs`), AC-14 (libellé, test des
    tables, capture), AC-15 ; garde G33 verte.
  - [ ] **T9 — gates** (§ Dev Notes) ; Change Log, File List, notes de version.

## Dev Notes

### Ce que cette story ne fait pas

- Ni le calcul du formulaire TDFN, ni la concordance de période, ni le XML, ni l'instantané lui-même (86-5a1).
- Ni l'écran du formulaire TDFN, ni son PDF, ni son CSV (86-5b) ; ni le taux forfaitaire (non servi à la sortie de
  l'Epic 86 : ex-86-6, epic de suite) ; ni l'écriture de décompte (ex-86-7, epic « Comptabiliser et payer ») ; ni les
  transitions de méthode (ex-86-8, Epic 87).
- Ni migration, ni route neuve, ni action d'audit neuve.

### Pièges

- **`CHIFFRES_DU_FORMULAIRE` itéré en dur** : `somme_des_instantanes` (`vat_annual.rs:422`) rendrait dix-neuf chiffres
  pour une somme TDFN, et l'ordre du delta (`vat_returns.rs:1273-1284`) de même ; tous deux passent par
  `chiffres_de_la_methode` (86-5a1, inventaire classe 2).
- **JSON effectif du brouillon périmé** : `category`, `rate`, `snapshot_tax` et `ledger_tax` deviennent `Option`,
  toujours `Some` pour les listes existantes ; les champs neufs sont omis quand vides ; un test compare l'octet, de la
  réponse et de l'audit (AC-7).
- **Données jamais vues par l'Epic 84** (commun avec 86-5a1) : un instantané TDFN porte `rate_category = NULL` sur les
  lignes d'activité ; `counted_line_in_rate_range_in_tx` (`vat_returns.rs:1103`) filtre par égalité de catégorie et
  les ignore donc — voulu (AC-5).
- **Ordre des verrous** : la garde du taux net lit `vat_returns` sous la sentinelle de société que prennent déjà les
  routes de 86-1b et le dépôt (C-0-8 de l'Epic 84 : société → … → `vat_returns`) ; aucun verrou neuf.
- **Variante de `DbError` énumérée sans `_`** : `refus_d_element` (`vat_recoding.rs`) ne compile plus sans la
  variante neuve (AC-9) ; chercher les autres sites par `grep -rn 'VatRateFrozen' crates` (relevé à la validation P2, hors
  tests : trois dans `kesh-api/src/errors.rs` — `:2892` détails, `:2958` message, `:8455` mappage —, deux dans
  `kesh-db/src/errors.rs` — `:2899` variante, `:3534` code —, un dans `vat_recoding.rs:1208`, et le site qui lève,
  `vat_rates.rs:672`).
- **Delta et somme : l'ordre et la clé** : un seul tri `ordonner_par_activite` et une clé au taux **normalisé**
  (AC-3) ; deux écritures de l'ordre ou un taux non normalisé font rougir l'octet du JSON.
- **Instantané sans taux** : la concordance annuelle tire l'instantané du grand livre sans filtrer les avertissements
  bloquants ; les champs facultatifs (86-5a1 AC-18, C-5a-27) évitent le `500` (AC-2) ; un dépôt ne passe jamais
  l'instantané sans taux, si bien que le gel (AC-8) suppose les taux sans les lire.

### Tests prescrits

- **`kesh-core`** (`vat_returns_tests.rs`, `vat_annual_tests.rs`) : AC-1 (somme, comparaison, delta, sans
  différence), AC-3, AC-8.
- **`kesh-db`** : AC-11 (`crates/kesh-db/tests/vat_return_freezes.rs`, `mod` neuf dans le fichier de 84-2) ; le `match`
  exhaustif de `refus_d_element` (`vat_recoding.rs`) compile avec la variante.
- **`kesh-api`** : e2e `vat_returns_e2e.rs` et `vat_returns_corrections_e2e.rs` (AC-4, AC-6, XML type 2),
  `vat_annual_e2e.rs` (AC-1, AC-2), `vat_return_freezes_e2e.rs` (AC-5, AC-11), brouillon périmé (AC-2 brouillon
  refusé, AC-7 ; fichier des écarts de 84-3a recontrôlé à T0) ; garde G33 ; `textes_coherents.rs` (AC-13).
- **Frontend** (AC-14) : `vat-activities-labels.test.ts` ; `i18n-keys.test.ts` (AC-13).

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

Numéros d'origine gardés ; les autres sont à 86-5a1 ; M12 et M17 sont **communes** (le test de 86-5a1 et celui de
cette story rougissent tous deux).

| # | Mutation | Doit rougir |
|---|---|---|
| M7 | garde du taux net retirée de `upsert_in_tx` ; ou lit aussi `reopened` ; ou gèle aussi `own_rate` | AC-11 |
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
`vat_returns.rs:1273-1284` (ordre du delta) → idem (AC-3) ; les autres sites : 86-5a1.

**Classe 5 — un chemin d'écriture d'un taux net qui échappe au gel** : ensemble clos de l'inventaire de 86-1a —
`vat_net_rates::upsert_in_tx`, `vat_net_rates::delete_in_tx`, `vat_activities::delete_in_tx` ; chacun appelle
`refuser_si_taux_net_fige` (AC-9) ; inventaire recompté à T0 par `grep -rn 'vat_net_rates' crates/kesh-db/src` (toute
écriture hors de ces trois fonctions est un finding), **hors** l'import d'installation (`backup.rs`, remplacement
complet de la base, exempté et écrit comme tel, C-5a2-3) et le vidage des bases de test.

### Dérogation à la règle de splitting (C-0-15, C-0-18)

**Dérogation rétablie** (validation P1 : la version précédente comptait cinq modules par crate ; le décompte se fait
**par module métier**, § *Règle de splitting préventif*). La story touche : `kesh-core/accounting` (`vat_returns.rs`,
`vat_annual.rs`), `kesh-db/repositories` (`vat_returns.rs`, `vat_net_rates.rs`, `vat_activities.rs`, `vat_recoding.rs`
pour une ligne de classement), `kesh-db/errors.rs`, `kesh-api/services` (`depots_tva.rs`, `concordance_annuelle.rs`),
`kesh-api/errors.rs`, `kesh-i18n`, `frontend/src/lib/features/vat-activities` — **plus de cinq**. Motif : borne de dix
stories de l'epic (C-0-15), aucune story ne sortant plus (C-0-18). Contreparties : (1) développement en **deux temps
ordonnés** (T1–T4 puis T5–T9, § Tâches), chacun avec son commit, sa revue de code complète et son gate ; le temps 1
(dépôts en TDFN) ne touche ni `kesh-db` ni l'écran, le temps 2 (gel du taux net) ne touche ni les services de dépôt ni
la concordance annuelle ; (2) découpage rétabli si une passe voit un défaut **recyclé** (signal déclaré au Project
Lead). *Signal de la validation P1* : déclaré, non recyclé (défaut de la fiche d'origine) ; aucune story ne sort.

### Audit, RBAC, multi-société, captures

- **Audit** : aucune action neuve ; les audits des dépôts (`vat_return.*`) inchangés (`pour_audit_commun` écrit les
  champs neufs du brouillon périmé, AC-7) ; un refus `VAT_NET_RATE_FROZEN` n'écrit rien (transaction annulée, test
  AC-11).
- **RBAC** : aucune route neuve ; exigences existantes (`EXIGENCE_DEPOSER`, `EXIGENCE_LIRE_DEPOT`) ; écritures des
  taux nets : Administrateur (86-1b).
- **Multi-société** : instantanés lus pour `acces.company_id()` (et `company_id` filtré dans
  `filed_snapshots_of_year_in_tx`) ; test AC-11.
- **Captures** : une seule, le refus `VAT_NET_RATE_FROZEN` au formulaire du taux net (AC-14).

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
| D-11 | **86-2** | Table `VAT_ACTIVITIES_REFUSAL_LABELS` et son test `vat-activities-labels.test.ts` (sa D-3 attend de 86-5a — de cette story — le libellé de `VAT_NET_RATE_FROZEN`, AC-14) ; formulaire du taux net (dialogue ou panneau, selon la forme que 86-2 livre après C-0-22) qui affiche le refus. |

(Les références D-2, D-3, D-7 et D-9 de l'ex-86-5a sont des attentes de 86-5a1 ; les numéros d'origine sont gardés.)

## Choix autonomes et questions produit

Numéros d'origine gardés (ex-86-5a). Propres à cette story : C-5a-14, C-5a-15, C-5a2-1 à C-5a2-4 (validation P1) et Q-5a2-1 (validation P2), en fin de section. **Communs** avec 86-5a1 (recopiés,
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
  l'Epic 84 ne posent). Réversible avant développement. *(Précisé à la validation P2 de 86-5a2 : dans le delta et la
  réponse de la concordance annuelle, les champs facultatifs sont `rate` et les trois impôts — `previousTax`,
  `currentTax`, `deltaTax` ; `filedTax`, `ledgerTax`, `deltaTax` —, ni `ownRate` ni `tax`, AC-1, AC-3.)*

- **C-5a2-1** (validation P1) — **Dérogation de splitting rétablie**, deux temps ordonnés (T1–T4 : AC-1 à AC-7 ; T5–T9 :
  AC-8 à AC-15), motif C-0-15 ; le décompte par crate (cinq) était faux au regard de la règle par module métier.
  Alternative : découper maintenant (écartée par C-0-18). Réversible : oui.
- **C-5a2-2** (validation P1) — **Présence de `suppliesPerActivity`** : omise en méthode effective, présente (même `[]`)
  dès que la méthode est simple, pour le détail d'un dépôt et la concordance annuelle (la méthode est connue) ;
  omise quand vide dans l'instantané et dans `DeltaDecompte` (`skip_serializing_if`), le client lisant l'absence comme
  `[]` (86-5b la type facultative, AC-15). Motif : JSON effectif identique à l'octet (C-5a-26). Alternative : toujours
  présente (change le JSON effectif). Réversible avant développement.
- **C-5a2-3** (validation P1) — **L'import d'installation n'est pas un chemin gardé** de `vat_net_rates` : il remplace la
  base entière (comme pour les taux légaux de 84-2), l'inventaire de la classe 5 le nomme comme exemption. Alternative :
  refuser l'import — absurde. Réversible : oui.
- **C-5a2-4** (validation P1) — **Delta et somme par activité** : clé `(activity_id, rate normalisé)` ; impôts `Option`
  (`None` si et seulement si le taux l'est) ; `own_rate` absent du delta (`None` à la conversion en instantané) ; tri
  unique `ordonner_par_activite`. Alternative : clé sans taux (perdrait « un élément par taux » d'un taux net changé,
  AC-7). Réversible avant développement.
- **Q-5a2-1** (validation P2) — **La concordance annuelle ne bloque pas sur un avertissement du formulaire** : `blocking`
  reste la liste close de l'Epic 84 ; une activité sans taux net ne se voit à la lecture que par ses champs `null`
  (AC-2), et le refus vient à la création d'un brouillon (XML d'essai, `409 VAT_XML_FORM_NOT_FILEABLE`), comme un
  `BOX_UNRESOLVED` en méthode effective. Tranché comme la conception (« signaler, jamais bloquer », aucune règle neuve
  au dépôt) ; alternative : un code de blocage `net_rate_missing` (change le contrat de 84-5, écarté). Réversible avant
  développement.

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
- 2026-12-10 — **Validation P1** (passe complète ; première passe sur cette fiche). **0 CRITICAL, 0 HIGH, 5 MEDIUM,
  8 LOW** ; un MEDIUM **recyclé** (résidu de la remédiation P2 de l'ex-86-5a, C-5a-27 : `rate` facultatif non propagé
  aux écarts du brouillon périmé), les quatre autres de la fiche d'origine ou du découpage. Remédiés : (M1) dérogation de
  splitting rétablie, décompte par module métier, deux temps (C-5a2-1, tâches réécrites) ; (M2) `refus_d_element`
  (`vat_recoding.rs`, `match` exhaustif) à classer pour la variante `VatNetRateFrozen` (AC-9, Pièges) ; (M3)
  `EcartParTaux.rate`, `snapshot_tax`, `ledger_tax` en `Option` (AC-7, test du taux supprimé) ; (M4) clé
  `vat-net-rate-frozen` à inscrire à la table de `textes_coherents.rs` (AC-13), et non seulement la garde G33 ;
  (M5) AC-3 : méthode de l'ordre des chiffres, clé au taux normalisé, impôts facultatifs, `skip_serializing_if`
  (JSON effectif à l'octet), tri unique `ordonner_par_activite` (C-5a2-2, C-5a2-4). LOW remédiés : lignes citées
  (`depots_tva.rs:1111` au lieu de `:1094-1100`, `errors.rs:2870`, `vat_returns.rs:1273-1284`), lignes de
  `docs/api-external.md` oubliées (`:2726-2728`, `:2843-2848`, `:2874-2889`), `somme_des_instantanes` qui doit poser
  les activités (`..modele.clone()`), numéro/libellé/`own_rate` du delta et de la somme, AC-9 réemploie
  `VatReturnRecord::instantane()` (DRY), AC-11 (fichiers de 84-2 existants : `mod` neuf), AC-14 (forme G28, formulaire du
  taux net en panneau selon C-0-22), AC-2 (`ready: false`, `blocking`), exemption de l'import d'installation à la
  classe 5 (C-5a2-3). Reprises croisées de `reprises-croisees.md` visant 86-5a2 : libellé de `VAT_NET_RATE_FROZEN`
  (AC-14, déjà là), exemple de repli de 86-2 (déjà là) ; rien d'autre. Statut laissé `drafted` (MEDIUM rendus) ;
  prochaine étape : passe P2, ciblée sur cette remédiation.
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée : la remédiation de la validation P1). **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 9 LOW** avant remédiation ; deux MEDIUM **recyclés** de la P1, un de la fiche d'origine. Remédiés :
  (M1, recyclé du LOW « AC-2 `ready`, `blocking` » de la P1) AC-2 mettait `VAT_NET_RATE_MISSING` parmi `blocking`, liste
  close de l'Epic 84 (`vat_annual.rs:171-177`, `concordance_annuelle.rs:767-776`) où aucun avertissement du formulaire
  n'entre : `ready: false` vient de `period_not_filed`, le brouillon refusé est celui de la période (Q-5a2-1) ; (M2,
  origine, ligne pourtant reprise en P1) AC-2 attendait `ownRate` et `tax` dans la réponse de la concordance annuelle,
  qui porte `filedTax`, `ledgerTax`, `deltaTax` (AC-1) ; annotation de C-5a-27 ; (M3, recyclé de M3 et M5 de la P1)
  AC-7 : un taux net supprimé rend deux éléments, l'élément au taux `null` sans impôt des deux côtés (clé de AC-3).
  LOW remédiés : décompte des sites `VatRateFrozen` des Pièges (trois dans `kesh-api/src/errors.rs`, deux dans
  `kesh-db/src/errors.rs`, plus `vat_recoding.rs:1208` et `vat_rates.rs:672`) ; Pièges « JSON effectif » complétés
  (`rate`, impôts, audit) ; AC-1 « `..modele.clone()` » reformulé (`vat_annual.rs:457`) ; doc-comments de
  `chiffres_compares` (`:516`) et de `delta_entre_instantanes` (`:1254`) à récrire ; AC-10 : doc-comments de
  `vat_freeze_message` (`:2909-2913`) et du mappage (`:8449-8452`) ; AC-9 : la garde de la suppression d'une activité
  pour chaque année de ses taux ; AC-7 : forme de l'audit (`:343-347`) ; AC-13 : `year` en chaîne ; AC-12 réparti entre
  les deux temps (T3, T8). Reprises croisées visant 86-5a2 : rien de neuf. Statut laissé `drafted` (MEDIUM rendus) ;
  prochaine étape : passe P3, ciblée sur cette remédiation.
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée : la remédiation de la validation P2). **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation, aucun recyclé au-dessus de LOW. Les remédiations P2 sont justes au code
  (`Blocage::CODES` `vat_annual.rs:171-177`, `blocking` et `period_not_filed` `concordance_annuelle.rs:767-776`, `:903`,
  `CreateVatReturnBody` `{ year, period }`, sites de `VatRateFrozen`, doc-comments `:516`, `:1254`, `:2865`, `:2909-2913`,
  `:8449-8452`). LOW remédiés : `pour_audit_commun` est à `:332` et non `:331` (deux sites) ; AC-2 : `period_not_filed`
  nomme toute période sans décompte déposé, dit comme tel ; AC-3 : doc-comment de `delta_entre_instantanes` (`:1257-1258`)
  et d'`est_nul` (`:1191`) à compléter des activités. Reprises croisées visant 86-5a2 : rien de neuf. Statut passé à
  `ready-for-dev` (rien au-dessus de LOW).
