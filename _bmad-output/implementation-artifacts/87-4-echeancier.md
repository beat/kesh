# Story 87-4 : L'échéancier de la TVA

Status: drafted

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception). Fiche écrite le 2026-12-10 en
mode non interactif, en même temps que les fiches 87-5a et 87-5b, qui peuvent encore bouger : elle s'appuie sur les
**noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à
la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 85, 86 et TVA-4b, pour que la validation
le recontrôle. Story découpée au kickoff (serveur et écran dans une seule story, déclaré au kickoff) : elle ne se
découpe pas davantage (voir « Dérogation à la règle de splitting »). **Aucune migration.** Les choix sont sous « Choix
autonomes et questions produit » (`C-4-k`, `Q-4-k`), à reporter au registre par l'orchestrateur. 87-4 ne dépend que
de l'Epic 84 : elle peut se développer la première (C-0-1), avant la reprise des Epics 85 et TVA-4b.*

## Story

En tant qu'**utilisateur d'une société assujettie à la TVA (tout rôle, Lecteur compris)**,
je veux **voir, pour une année, chaque échéance de la TVA — remise et paiement de chaque période, décompte annuel,
date limite des corrections de l'exercice et finalisation, acomptes — avec son statut (déposé, en brouillon, à faire,
en retard ; payé quand Kesh le sait), la date de départ de l'intérêt moratoire d'une échéance manquée, et un
avertissement quand le chiffre d'affaires franchit le seuil de libération**,
afin de **ne manquer aucun délai de l'AFC sans tenir de calendrier à part, en sachant que Kesh signale et ne calcule
ni l'intérêt ni l'assujettissement à ma place**.

## Contexte

- **Ligne du fichier d'epic** : « route et écran : remise et paiement de chaque période (60 jours, art. 71 et 86),
  décompte annuel (fin février), corrections de l'exercice (période du 180e jour, finalisation au 240e, art. 72),
  acomptes (art. 86a) ; intérêt moratoire signalé avec sa date de départ ; seuil de libération averti (art. 10) ;
  manuel ; captures ». Dépend de TVA-4 (84-3a). Principe 6 du fichier d'epic : « L'échéancier signale, il ne calcule
  pas l'intérêt moratoire (l'AFC le facture) ; le seuil de libération est averti, jamais imposé. »
- **Conception** § 3.3 (l'échéancier), § 6.3 (acomptes : 30 mai, 30 août, 30 novembre ; 30 août en TDFN), § 0
  principe 5 (refuser l'impossible, avertir sur le discutable), § 2.2 dernière ligne (avertir quand le chiffre
  d'affaires de l'année franchit le seuil de libération).
- **Droit** (`droit-tva.md`) : § 6 — remise (art. 71 LTVA) et paiement (art. 86 al. 1) dans les 60 jours qui suivent
  la fin de la période ; exemple T3 2026 dû le 29.11.2026, « l'usage 30.11 est à confirmer » ; intérêt moratoire
  « dû sans sommation » (art. 87 al. 1) ; intérêt rémunératoire d'un remboursement dès le 61e jour (art. 88 al. 4) ;
  taux et seuil de 100 CHF à confirmer (§ 11.6). § 3.2 — décompte annuel « avant la fin février de l'année
  suivante » ; acomptes (art. 86a) : un quart aux 30 mai, 30 août et 30 novembre en effective et au taux forfaitaire
  (minimum 500 CHF), une moitié au 30 août en TDFN (minimum 1 000 CHF) ; retard d'acompte : intérêt moratoire (art. 87
  al. 1bis). § 7.1 et § 7.3 — corrections : période qui contient le 180e jour après la fin de l'**exercice
  commercial** (art. 72 al. 1), finalisation au 240e jour. § 5 — libération sous 100 000 CHF de chiffre d'affaires
  (art. 10 al. 2 let. a), compté sur les contre-prestations **convenues**, hors TVA, prestations non exclues
  (al. 2bis) ; fin de la libération quand le seuil est atteint (art. 14 al. 3) ; une baisse s'annonce (al. 5).
- **Registre** : C-0-8 (échéancier calculé à la lecture, sans table ; « 60 jours » calculé, constante nommée ;
  l'usage d'une date arrondie reste à confirmer), Q-0-3 (seuil de libération averti dans les deux sens, jamais de
  refus, calcul approché depuis les codes de vente, approximation écrite), Q-0-5 (intérêt moratoire signalé avec sa
  date de départ, le lendemain de l'échéance, sans calcul ni taux).

### Ce qui existe et se réemploie (DRY), lu au code du worktree (branche `epic/tva-7-recu`, tête `061a2389e`)

- **Les délais de l'art. 71 et de l'art. 72 sont déjà calculés** par la concordance annuelle (84-5),
  `crates/kesh-core/src/accounting/vat_annual.rs` :
  - `JOURS_DE_CORRECTION = 180` (`:48`), `JOURS_DE_FINALISATION = 240` (`:51`), `JOURS_DE_REMISE = 60` (`:55`) ;
  - `echeance_de_remise(p, periodicite)` (`:865-873`) : fin + 60 jours, dernier jour de février de l'année suivante
    pour la périodicité annuelle — **la** règle de l'échéance, que tva4b-5 (C-5-4) annonce que 87-4 lira aussi ;
  - `delais_de_correction(exercices, year, periodicite_suivante, periodicite_de_l_annee, aujourd_hui)`
    (`:982-1020`) → `Vec<DelaiDeCorrection>` (`:899-913` : exercice, `correction_day`, `deadline_period`,
    `filing_due`, `finalized_on`, `finalized`, `deadline_passed`, `status`), un par exercice qui chevauche l'année, ou
    un seul supposé sur le 31 décembre ; `statut_du_delai` (`:917`) ;
  - `ExerciceResume` (`:65-71`).
  87-4 **n'écrit aucun** de ces calculs une seconde fois : elle les appelle.
- **Les périodes et leur statut de dépôt sont déjà servis** par `GET /api/v1/vat-returns?year=` (84-3a) :
  `crates/kesh-api/src/services/depots_tva.rs`, `depots_de_l_annee(acces, lecture, year, period)` (`:661-724`) →
  `DepotsDeLAnnee { year, periodicity, periods: Vec<PeriodeEtDepot>, returns: Vec<ResumeDuDepot> }` (`:605-613`) ;
  `PeriodeEtDepot` (`:569-575`) aplatit `PeriodeDeLaListe` (`services/formulaire_tva.rs:212`, bornes calendaires et
  assujetties, `provisional`, `available`, `unavailableReason`) et porte `filing: StatutDepot` (`:147-157` : `none`,
  `draft`, `filed`, `reopened`, `currentReturnId`, `draftId`, `revision`, `filedAt`), calculé par la règle pure
  `statut_de_la_periode` (`:160-187`) ; `ResumeDuDepot` (`:578-602`) porte `amount_due` (montant confirmé, posé par
  tva4b-3) et `computed_amount_due`. Une année non réglée rend `periods: []`, `periodicity: null`, sans `409`
  (`:656-660`). **87-4 part de cette fonction** (une seule lecture des décomptes, une seule règle du statut de dépôt).
- **Les exercices et la périodicité de l'année suivante** se lisent déjà pour les délais :
  `crates/kesh-api/src/services/concordance_annuelle.rs`, `exercices_sur` (`:279-302`, privée) et le début de
  `notices_de_la_concordance` (`:408-430` : exercices, `vat_settings::load_for_company_on`, périodicité de `year + 1`,
  appel de `delais_de_correction`). 87-4 extrait ce bloc en **une** fonction `pub(crate) async fn
  delais_de_l_annee_sur(conn, company_id, year, periodicite, aujourd_hui) -> Result<Vec<DelaiDeCorrection>,
  AppError>`, appelée par la concordance (comportement inchangé, ses tests restent verts) et par l'échéancier.
- **Le paramètre `year` unique** est jugé à la main, à l'identique, dans deux handlers : `list_vat_returns`
  (`routes/vat_returns.rs:227-244`) et `get_annual_reconciliation` (`:476-493`). 87-4 serait la troisième copie :
  elle extrait `pub(crate) fn annee_unique(paires: &[(String, String)]) -> Result<i32, AppError>` (mêmes messages,
  `annee_du_chemin` de `routes/vat_settings.rs:321` au bout) et l'emploie aux trois sites (C-4-9).
- **Les lignes codées et leurs codes** se lisent par `kesh_db::repositories::vat_form::lignes_codees_suisses`
  (`crates/kesh-db/src/repositories/vat_form.rs:59`) et `codes_des_lignes` (`:171`), comme le fait
  `entree_de_la_periode_sur` (`services/formulaire_tva.rs:146-167`) ; `LigneCodeeLue` (`vat_form.rs` de kesh-core,
  `:436-440` : `vat_code_id`, `vat_role`, `debit`, `credit`) ; `CodeLu { kind, …, form_box }`
  (`crates/kesh-core/src/accounting/vat_lines.rs:121-136`) ; `VatCodeKind::Sale` (`vat_codes.rs:31-43`) ;
  `VatLineRole::{Base, Tax, BaseDeferred, TaxDeferred}` (`vat_lines.rs:46-55`) ; `CHIFFRE_EXCLUES = 230`
  (`vat_form.rs:72`).
- **Le réglage de l'année** : `ReglageAnnee { year, method, periodicity, consideration, … }`
  (`vat_settings.rs:326-339`), `VatMethod::{Effective, NetTaxRate, FlatRate}` (`vat_codes.rs:120-127`),
  `VatPeriodicity` (`vat_settings.rs:46-55`) ; les inscriptions (`Inscription`, `bornes_assujetties`,
  `vat_form.rs:300`) ; `vat_settings::load_for_company_on`.
- **La forme d'un avertissement servi** : `Notice { code, params, message }` et `notice()` / `cle_de_la_notice`
  (`services/depots_tva.rs:1458-1490`), patron des notices de la concordance (`notice_traduite`,
  `concordance_annuelle.rs:304`).
- **L'horloge** : `Lecture::aujourd_hui()` (`services/poignees.rs:62`), date du jour de Zurich, injectable en test
  (`KESH_TEST_INSTANT`, Epic 35) ; côté écran, `todayInZurich` (`frontend/src/lib/shared/utils/local-date.ts:37`)
  n'est **pas** employé : la date du jour est celle que sert le serveur (`today`), pour que statut et date affichés
  ne divergent jamais (C-4-6).
- **L'écran voisin** : *Mensuel → Décompte TVA* (`frontend/src/routes/(app)/vat/+page.svelte`, entrée de menu
  `routes/(app)/+layout.svelte:151`, `nav-vat-form`), `VatFormScreen.svelte` (état dans l'adresse, `vat-form-url.ts`,
  `buildVatFormSearch`), la vue d'ensemble des dépôts `lib/features/vat-returns/VatFilingYearOverview.svelte`
  (statut par repère **et** texte, lien vers la période), libellés `vatFormPeriodLabel`
  (`lib/features/vat-form/vat-form-labels.ts`), `vatReturnStatusLabel` (`lib/features/vat-returns/vat-returns-labels.ts`),
  dates `formatSwissDate` (`lib/shared/utils/swiss-date.ts:67`), montants `formatReportAmount`.
- **Le manuel** : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `\subsection{Décompte TVA}`
  (`sec:decompte-tva`, `:521`), `\subsubsection{La concordance annuelle}` (`sec:concordance-tva`, `:679`),
  `\subsection{Codes TVA}` (`:701`).
- **L'API externe** : `docs/api-external.md`, tableau des droits (`:246-247`, lignes « Décompte de TVA » et
  « Décomptes de TVA déposés »), section « Les décomptes déposés » (`:2639`).

### Ce qui manque

Aucune vue ne réunit les échéances : la date de remise n'est calculée que pour la période de dépôt d'une correction
(84-5), l'échéance de paiement n'est servie nulle part sur cette branche (tva4b-5 l'attend de TVA-4b, D-2 (c)), les
acomptes et le seuil de libération n'existent pas.

## Acceptance Criteria

### Le calcul, pur — `crates/kesh-core/src/accounting/vat_calendar.rs` (neuf, tests dans `vat_calendar_tests.rs`)

**AC-1 — Un module pur, sans I/O ni horloge.** La date du jour est un argument. Le module réemploie
`echeance_de_remise`, `delais_de_correction`, `periodes_de_l_annee` (`vat_form.rs:280`) sans les recopier, et
n'écrit aucun nom de code du jeu suisse (les chiffres se nomment par les constantes de `vat_form`, les genres par
`VatCodeKind`). Constantes nommées et documentées (source à l'article) :

| Constante | Valeur | Source |
|---|---|---|
| `SEUIL_DE_LIBERATION` | `Decimal` 100 000 | art. 10 al. 2 let. a LTVA |
| `ACOMPTES_EFFECTIVE` | `[(1, 5, 30), (2, 8, 30), (3, 11, 30)]` (séquence, mois, jour) | art. 86a LTVA ; `droit-tva.md` § 3.2 |
| `ACOMPTES_TDFN` | `[(1, 8, 30)]` | idem |
| `PART_D_ACOMPTE_EFFECTIVE`, `PART_D_ACOMPTE_TDFN` | 1/4, 1/2 | idem |
| `MINIMUM_D_ACOMPTE_EFFECTIVE`, `MINIMUM_D_ACOMPTE_TDFN` | 500, 1 000 | idem (réemployés par 87-5a) |
| `JOURS_AVANT_L_INTERET` | 1 (l'intérêt court dès le lendemain de l'échéance) | art. 87 al. 1 LTVA ; Q-0-5 |

**AC-2 — L'échéance de paiement est celle de la remise.** `echeance_de_paiement(p, periodicite) -> NaiveDate`
appelle `echeance_de_remise` (art. 71 et 86 al. 1 : les deux délais sont de 60 jours, et le décompte annuel se remet
et se paie avant fin février). Une seule règle : si elle change (usage d'une date arrondie, C-0-8), elle change aux
deux. Exemples testés (T-1) : T1 2027 → 30.05.2027 ; T3 2026 → 29.11.2026 (l'exemple du droit) ; janvier 2027 en
mensuel → 01.04.2027 ; janvier 2028 → 31.03.2028 (année bissextile) ; S2 2027 → 29.02.2028 (fin + 60 jours,
recompté à la main : 31 jours de janvier, 29 de février) ; année 2027 en annuel → 29.02.2028 (dernier jour de
février, non fin + 60) ; année 2026 en annuel → 28.02.2027.

**AC-3 — Le statut d'échéance d'une période.** `statut_d_echeance(depot: &StatutDeDepot, fin_de_periode, echeance,
aujourd_hui) -> StatutDEcheance`, énumération fermée sérialisée en `snake_case` :

| Statut | Condition (dans cet ordre) |
|---|---|
| `filed` | une version courante déposée (`filing.status = "filed"`) |
| `reopened` | la version courante est rouverte (un rectificatif est à déposer ; `draftId` dit s'il est commencé) |
| `overdue` | aucune version courante déposée et `aujourd_hui > echeance` (un brouillon n'y change rien : `draftId` reste servi) |
| `draft` | un brouillon existe, échéance non passée |
| `to_file` | période terminée (`fin_de_periode < aujourd_hui`), rien de commencé, échéance non passée |
| `upcoming` | période en cours ou à venir (`fin_de_periode >= aujourd_hui`, règle de `est_provisoire`, `vat_form.rs:319`) |

`StatutDeDepot` est l'entrée minimale de la fonction (`status`, `draft_id` ; le service la remplit depuis
`StatutDepot`, `depots_tva.rs:147`) : `kesh-core` ne dépend pas de `kesh-api`. Le jour de l'échéance lui-même n'est
pas en retard (`>` strict ; mutation M-1).

**AC-4 — Le statut de paiement, quand Kesh le sait.** `statut_de_paiement(faits: Option<FaitsDePaiement>, echeance:
Option<NaiveDate>, aujourd_hui) -> Option<Paiement>` :
- `faits = None` → `None` (Kesh ne sait pas : avant la reprise de l'Epic TVA-4b, ou période sans version déposée) ;
- `FaitsDePaiement { amount_due: Option<Decimal>, paid: bool }` → `Paiement { status, direction, amount_due,
  interest_from }`, `status` ∈ `not_set` (montant non confirmé), `nothing_due` (montant nul), `paid`, `overdue`
  (`aujourd_hui > echeance`, non payé), `open` ; `direction` ∈ `payment` (montant > 0), `refund` (< 0), `null` sinon ;
  `interest_from = echeance + JOURS_AVANT_L_INTERET` pour `overdue` seulement (pour un remboursement, la date dès
  laquelle l'AFC doit l'intérêt rémunératoire, art. 88 al. 4 — même champ, sens donné par `direction`, Q-4-2) ;
  `echeance = None` (concordance annuelle : l'AFC fixe l'échéance du solde dans sa facture, Q-5-1 de tva4b-5) →
  jamais `overdue`.
Les valeurs `open`, `paid`, `overdue` sont celles de `paymentStatus` qu'attend tva4b-5 (D-2 (c)) : **une** fonction
pour l'échéancier et pour le décompte (Dépendances, D-4b).

**AC-5 — Les acomptes attendus.** `acomptes_attendus(reglage: &ReglageAnnee) -> Vec<AcompteAttendu { sequence,
due_date, share }>` : vide si la périodicité n'est pas `yearly` (art. 86a ne vise que le décompte annuel) ; trois
(30 mai, 30 août, 30 novembre de l'année, part 1/4) en `effective` et en `flat_rate` ; un (30 août, part 1/2) en
`net_tax_rate`. `statut_d_acompte(due_date, paid: Option<bool>, aujourd_hui) -> StatutDAcompte` : `expected`
(acompte légal, non saisi : `paid = None`, jamais « en retard » — Kesh ne sait pas si l'AFC l'a facturé), `open`,
`overdue` (+ `interest_from`, art. 87 al. 1bis), `paid`. 87-5a y branche les acomptes saisis (Dépendances, D-5a).

**AC-6 — Le chiffre d'affaires du seuil, approché.** Deux fonctions pures, et l'approximation écrite dans leur
doc-comment, au manuel et à l'API :
- `chiffre_d_affaires_par_codes(lignes: &[LigneCodeeLue], codes: &BTreeMap<i64, CodeDuFormulaire>) -> Decimal` :
  somme, crédit − débit, des lignes de rôle `Base` **et** `BaseDeferred` dont le code est de genre `Sale` et dont le
  chiffre posé n'est pas `CHIFFRE_EXCLUES` (230, prestations exclues) — hors TVA par construction (les lignes `Tax`
  ne comptent pas), diminutions nettées (une base au débit diminue). Les deux rôles de base comptent ensemble : en
  reçu, la validation écrit la base en `BaseDeferred` (87-1a) et le reclassement d'un code sans impôt la déplace de
  `BaseDeferred` vers `Base` (C-0-4) — la somme des deux la compte **une** fois, au moment convenu, comme le veut
  l'al. 2bis (T-14) ;
- `chiffre_d_affaires_par_produits(mouvement_des_produits: Decimal) -> Decimal` : l'identité documentée — le
  mouvement net (crédit − débit) des comptes de type `Revenue` de l'année, pour une année **sans** réglage ni
  inscription, dont les ventes ne portent pas de code (approximation : y entrent les produits financiers et
  exceptionnels, et la TVA si les produits sont comptabilisés TVA comprise).

**AC-7 — Les notices de l'échéancier, liste close.** `notices(f: &FaitsDeLEcheancier) -> Vec<NoticeEcheancier { code,
params }>` (message traduit par l'API), dans cet ordre, constante `NOTICE_CODES` :

| Code | Quand | `params` |
|---|---|---|
| `VAT_CALENDAR_THRESHOLD_REACHED` | aucune inscription ne couvre un jour de l'année, et le chiffre d'affaires approché ≥ `SEUIL_DE_LIBERATION` (Q-0-3 (i) ; art. 14 al. 3 : la libération prend fin, l'inscription s'annonce dans les 30 jours, art. 66) | `{ year, turnover, threshold, basis }` |
| `VAT_CALENDAR_BELOW_THRESHOLD` | une inscription couvre l'année, l'année est **terminée** (`31.12 < aujourd_hui`) et le chiffre d'affaires approché < seuil (Q-0-3 (ii) ; art. 14 al. 5 : une baisse s'annonce, faute de quoi la libération est réputée renoncée) | `{ year, turnover, threshold, basis }` |
| `VAT_CALENDAR_YEAR_NOT_SET` | une inscription couvre un jour de l'année mais l'année n'a pas de réglage `vat_years` (périodes inconnues) | `{ year }` |
| `VAT_CALENDAR_PERIODICITY_ASSUMED` | un délai de correction porte `periodicity_assumed` (84-5) | `{ year, fiscalYearName }` |
| `VAT_CALENDAR_DUE_DATE_UNCONFIRMED` | toujours, quand au moins une période infra-annuelle est listée (C-0-8 : « 60 jours » calculé, l'usage d'une date arrondie restant à confirmer) | `{}` |

`basis` ∈ `vat_codes`, `revenue_accounts`. Le seuil se compare à `>=` (« atteint », art. 14 al. 3 ; mutation M-4).
Jamais de refus, jamais de blocage : signaler (principe 6).

### La route — `GET /api/v1/vat-calendar?year=`

**AC-8 — Lecture, tous rôles.** Route inscrite aux routes authentifiées de lecture
(`crates/kesh-api/src/lib.rs`, bloc des routes TVA de lecture `:1465-1530`, après `vat-returns/{id}/xml`, avec son
commentaire « Story 87-4 ») ; handler `crates/kesh-api/src/routes/vat_calendar.rs` (neuf) ; service
`crates/kesh-api/src/services/echeancier_tva.rs` (neuf). Tout rôle authentifié (Lecteur compris), clés d'API `read`
comprises, comme `GET /vat-returns` ; exigences `EXIGENCES_FORMULAIRE_TVA.affichage` et `EXIGENCE_LIRE_DEPOT`
(celles des deux lectures réemployées). **Lecture sans trace** (comme `GET /vat-periods/{year}` et
`GET /vat-returns?year=`) : aucune entrée d'audit, aucune inscription à `audit_route_registry.rs` (qui ne liste que
les écritures). Aucun outil MCP (C-4-10).

**AC-9 — Paramètres.** `year` requis, une seule fois, borné par `annee_du_chemin` (AC « année unique » extraite,
Contexte) : absent → `400 VALIDATION_ERROR` « year : paramètre requis » ; répété → « year : le paramètre ne peut être
donné qu'une fois » ; hors bornes ou non numérique → le refus de `annee_du_chemin`. Aucun autre paramètre lu (un
paramètre inconnu est ignoré, comme sur `GET /vat-returns`).

**AC-10 — La réponse.** `200`, `camelCase`, montants en chaînes au centime (`normalize`), dates `AAAA-MM-JJ` :

```json
{
  "year": 2027,
  "today": "2028-03-02",
  "setting": { "method": "effective", "periodicity": "quarterly", "consideration": "agreed" },
  "registered": true,
  "periods": [
    { "number": 1, "calendarFrom": "2027-01-01", "calendarTill": "2027-03-31",
      "from": "2027-01-01", "till": "2027-03-31", "available": true, "unavailableReason": null,
      "filingDue": "2027-05-30", "paymentDue": "2027-05-30",
      "filing": { "status": "filed", "currentReturnId": 41, "draftId": null, "revision": 1, "filedAt": "…" },
      "deadlineStatus": "filed",
      "payment": { "status": "paid", "direction": "payment", "amountDue": "1234.55", "interestFrom": null } }
  ],
  "correctionDeadlines": [ /* DelaiDeCorrection de 84-5, tel quel */ ],
  "instalments": { "source": "legal",
                   "items": [ { "sequence": 1, "dueDate": "2027-05-30", "share": "0.25", "amount": null,
                                "instalmentId": null, "status": "expected", "interestFrom": null } ] },
  "turnover": { "amount": "84500.00", "basis": "vat_codes", "threshold": "100000.00" },
  "notices": [ { "code": "VAT_CALENDAR_DUE_DATE_UNCONFIRMED", "params": {}, "message": "…" } ]
}
```

- `setting` : `null` pour une année sans réglage ; `periods` : `[]` alors (comme `depots_de_l_annee`), mais
  `correctionDeadlines`, `turnover` et `notices` restent servis ;
- `periods` : une entrée par période de `depots_de_l_annee` (même ordre, mêmes champs aplatis, `filing` tel quel),
  augmentée de `filingDue`, `paymentDue` (AC-2), `deadlineStatus` (AC-3), `payment` (AC-4 ; `null` tant que Kesh ne
  le sait pas, Dépendances D-4b) ; une période **indisponible** (hors inscription, `available: false`) garde ses dates
  mais `deadlineStatus: "not_registered"` (septième valeur, ajoutée à l'énumération de l'AC-3 et testée : aucune
  échéance pour une période non assujettie) ;
- le **décompte annuel** est la période unique d'une année `yearly` (échéance fin février, AC-2) ; la concordance
  annuelle (`kind = annual`) n'est pas une échéance de remise : ses délais sont `correctionDeadlines` ;
- `instalments` : `null` si la périodicité n'est pas `yearly` ; sinon `source: "legal"` et les acomptes de l'AC-5
  (`amount`, `instalmentId` à `null`). **87-5a** passe `source` à `"recorded"` quand l'année porte des acomptes saisis
  (Dépendances, D-5a) ; le champ `source` et les champs `amount`, `instalmentId` existent dès 87-4 pour que le contrat
  ne change pas ;
- `turnover` : le chiffre d'affaires approché de l'AC-6 et sa base ; `null` si l'année n'a aucune ligne (ni code ni
  produit) ;
- `notices` : AC-7, message traduit dans la langue de l'utilisateur par `notice()` (patron 84-4a), clés
  `vat-calendar-notice-<code en minuscules à tirets>`.

**AC-11 — D'où viennent les faits (le service).** `echeancier_tva::echeancier(acces, lecture, year)`, sur **une**
connexion de lecture (`lecture.pool().acquire()`), sans transaction d'écriture :
1. `depots_tva::depots_de_l_annee(acces, lecture, year, None)` — périodes, statuts de dépôt, versions ;
2. le réglage et les inscriptions par `vat_settings::load_for_company_on` (le réglage est `None` sans ligne
   `vat_years` ; **pas** de `409 year_not_set` : l'échéancier d'une année non réglée se lit) ;
3. `delais_de_l_annee_sur` (extraite de la concordance, Contexte) avec la périodicité de l'année, ou, sans réglage,
   `VatPeriodicity::Quarterly` supposée (`periodicity_assumed: true`, C-4-4) ;
4. le chiffre d'affaires : année couverte par une inscription → `lignes_codees_suisses` + `codes_des_lignes` sur
   1.1–31.12 et `chiffre_d_affaires_par_codes` ; sinon → `account_balances::revenue_movement(conn, company_id, du,
   au)` (fonction neuve, kesh-db, AC-12) et `chiffre_d_affaires_par_produits` ;
5. les faits de paiement d'une période : de la **version courante** (`currentReturnId`) — `amount_due` de
   `ResumeDuDepot` et `paid = payment_entry_id.is_some()` **si** la colonne `vat_returns.payment_entry_id` (Epic
   TVA-4b, tva4b-1) existe au code au moment du développement ; sinon `payment: null` partout (D-4b) ;
6. assemblage par les fonctions pures des AC-2 à AC-7.
`company_id` vient de `acces` à chaque lecture (multi-société, AC-15).

**AC-12 — Le mouvement des produits (kesh-db).** `crates/kesh-db/src/repositories/account_balances.rs`, à côté de
`balances_as_of` (`:109`) : `pub async fn revenue_movement(conn: &mut MySqlConnection, company_id: i64, from:
NaiveDate, to: NaiveDate) -> Result<Decimal, DbError>` — `SUM(credit) − SUM(debit)` des lignes des écritures de la
société datées de l'intervalle, sur les comptes de la société de type `Revenue` (`AccountType::Revenue.as_str()` lié,
jamais un littéral), montants en monnaie principale (colonnes `debit`/`credit` des lignes), `0` si aucune ligne.
Lecture ordinaire, non verrouillante. Test en base (T-20) : deux sociétés, un compte de produit, un compte d'actif,
une écriture hors intervalle → seule la bonne somme. **Étape 0** : chercher d'abord une lecture existante de la même
somme (rapports, `kesh-report/src/income_statement.rs` lit par exercice, `ReportPeriod.fiscal_year_id` ; ne convient
pas à l'année civile) ; si une fonction équivalente existe sur l'intervalle de dates, la réemployer et le dire au
Change Log.

### L'écran — *Mensuel → Échéancier TVA*

**AC-13 — La page.** `frontend/src/routes/(app)/vat/calendar/+page.svelte` (titre « Échéancier TVA — Kesh »,
`<svelte:head>` : l'inventaire `titres-d-onglet.test.ts` le contrôle) et `+page.ts` (`ssr = false`, patron de
`vat/+page.ts`) ; entrée de menu `{ i18nKey: 'nav-vat-calendar', fallback: 'Échéancier TVA', href: '/vat/calendar' }`
juste après `nav-vat-form` (`+layout.svelte:151`), tous rôles. Dossier `frontend/src/lib/features/vat-calendar/` :
`vat-calendar.types.ts`, `vat-calendar.api.ts` (`fetchVatCalendar(year)`), `vat-calendar-labels.ts`,
`VatCalendarScreen.svelte`, et leurs tests Vitest.

**AC-14 — Ce que l'écran montre.**
1. **L'année** dans l'adresse (`?year=`, entrée d'historique poussée au choix, patron `vat-form-url.ts`) ; sans
   `year`, l'année courante de `today` servi ; le sélecteur propose les années réglées (`GET /vat-settings`) et
   l'année courante. Le jour de référence est `today` servi (C-4-6), affiché « au JJ.MM.AAAA ».
2. **Le réglage** de l'année en une ligne (méthode, périodicité, mode : libellés existants `vat-method-label.ts`
   et ceux des réglages) ou, sans réglage, l'avis `VAT_CALENDAR_YEAR_NOT_SET` avec, pour l'Administrateur, le lien
   vers *Paramètres → TVA* (patron de l'état vide de `VatFormScreen`).
3. **Le tableau des périodes** (`data-testid="vat-calendar-periods"`), une ligne par période
   (`data-testid="vat-calendar-period"`, `data-period`, `data-deadline-status`, `data-payment-status`) : libellé de
   la période (`vatFormPeriodLabel`), échéance de remise et de paiement (`formatSwissDate`), statut d'échéance (badge
   à repère visuel **et** texte, jamais la couleur seule — patron `VatFilingYearOverview`), statut de paiement et
   montant (« 1'234.55 à payer à l'AFC » / « à recevoir de l'AFC », réemploi de `vatReturnPayablePhrase`), ou « — »
   quand `payment` est `null`. Pour `overdue` (dépôt ou paiement) : « Un intérêt moratoire court depuis le
   JJ.MM.AAAA (art. 87 LTVA) ; Kesh ne le calcule pas, l'AFC le facture. » ; pour un remboursement en retard, la
   phrase de l'intérêt rémunératoire (Q-4-2). Le libellé de la période mène à `/vat?year=…&period=…`
   (`buildVatFormSearch`) ; une version courante, à `/vat?returnId=…` (lien de 84-4b).
4. **Les corrections de l'exercice** (`data-testid="vat-calendar-corrections"`) : pour chaque délai, l'exercice (ou
   « fin d'exercice supposée au 31.12 »), la période de dépôt, son échéance (`filingDue`), la finalisation
   (`finalizedOn`) et le statut (`open`, `finalized`, `deadline_passed`) ; lien vers la concordance annuelle
   (`sec` existante de l'écran du décompte, adresse de 84-5).
5. **Les acomptes** (`data-testid="vat-calendar-instalments"`, année `yearly` seulement) : séquence, échéance,
   part (« un quart de l'impôt attendu »), montant ou « facturé par l'AFC », statut ; avec `source = "legal"`, la
   phrase « Échéances légales : saisissez les acomptes facturés par l'AFC pour suivre leur paiement. » (le lien vers
   la saisie arrive avec 87-5b, Dépendances D-5b ; 87-4 n'affiche aucun lien mort).
6. **Le seuil** : le chiffre d'affaires approché et sa base (« d'après les ventes codées » / « d'après les comptes
   de produits »), et les notices servies (`notices[].message`, avis `border-warning` pour les deux notices de seuil,
   avis d'information pour les autres) ; une phrase fixe : « Chiffre approché, hors TVA, prestations exclues non
   comptées : il ne remplace pas votre propre calcul (art. 10 LTVA). »
7. **Aucun calcul de date ni de statut côté client** : tout vient du serveur (mutation M-7). États de chargement,
   d'erreur (`errorMessageOf`) et de réponse tardive (jeton de requête, patron `VatFormScreen`).

### Transverses

**AC-15 — Multi-société.** Toute lecture porte `company_id` ; deux sociétés aux réglages et décomptes différents
rendent chacune les leurs (T-22) ; aucune donnée d'une autre société n'entre dans `turnover`.

**AC-16 — RBAC.** Lecteur, Comptable, Administrateur : `200` ; non authentifié : `401` ; clé `read` : `200`. Aucune
route d'écriture. L'écran n'offre aucun geste.

**AC-17 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), un bloc
`# Story 87-4` : `nav-vat-calendar`, les libellés de l'écran (`vat-calendar-*` : titre, colonnes, sept statuts
d'échéance, cinq statuts de paiement, quatre statuts d'acompte, phrases d'intérêt, phrase du seuil, phrase des
échéances légales, bases du chiffre d'affaires), les cinq messages de notices (`vat-calendar-notice-*`). Traductions
réelles dans les quatre langues (pas de copie française). `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1666`) **recompté** depuis la source après l'ajout. Garde des notices :
chaque code de `NOTICE_CODES` a sa clé dans les quatre catalogues (test Rust, patron
`chaque_notice_a_sa_phrase_et_l_inconnue_une_phrase_neutre`, `concordance_annuelle.rs:939`).

**AC-18 — `docs/api-external.md`.** Ligne « Échéancier de la TVA » au tableau des droits (`GET /vat-calendar?year=`,
lecture, *depuis la release de l'Epic 87*) et une section « L'échéancier de la TVA — `GET /api/v1/vat-calendar` » :
paramètres, forme de la réponse, statuts (énumérations fermées), règle des 60 jours et de fin février, approximation
du chiffre d'affaires, notices, ce que la route ne fait pas (aucun calcul d'intérêt, aucun refus), `payment` à `null`
tant que le paiement n'est pas suivi, `instalments.source` (`legal` ; `recorded` depuis 87-5a).

**AC-19 — Manuel FR.** `rapports-comptables.tex`, après `sec:concordance-tva` : `\subsubsection{L'échéancier}`
(`\label{sec:echeancier-tva}`) — ce que l'écran montre, la règle des 60 jours (art. 71 et 86 LTVA) et de fin février,
l'usage d'une date arrondie à confirmer, les statuts, l'intérêt moratoire **signalé** (art. 87), les corrections de
l'exercice (art. 72 : renvoi à `sec:concordance-tva`), les acomptes légaux (art. 86a), le seuil de libération
(art. 10, 14 ; chiffre approché, jamais un refus). Renvoi depuis `sec:decompte-tva`. Une figure (capture de
l'AC-20 retenue) dans `docs/manual/fr/screenshots/`. **`.tex` seulement, aucun PDF.** Manuel d'administration non
touché.

**AC-20 — Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`, jointes au Dev Agent
Record et au prompt de revue) : (a) année trimestrielle, une période déposée, une en retard, une à venir ;
(b) année annuelle avec ses trois acomptes légaux ; (c) année non réglée avec l'avis du seuil atteint ; (d) une
période en retard de paiement avec la phrase de l'intérêt (si D-4b est branché ; sinon la colonne « — », écrit).

**AC-21 — Aucune migration, aucun changement de contrat existant.** Route neuve seulement ; l'extraction de
`annee_unique` et de `delais_de_l_annee_sur` ne change aucun message ni aucune réponse des routes existantes (leurs
tests restent verts sans modification).

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle, cité au Change Log, lignes relues)** : (a) les lignes citées au Contexte
  (`vat_annual.rs:865`, `:982`, `depots_tva.rs:569-724`, `concordance_annuelle.rs:279`, `:408`, `vat_returns.rs:227`,
  `:476`) ; (b) `lignes_codees_suisses` lit-elle les rôles `BaseDeferred` (sinon, AC-6 le dit et la lecture se
  complète sans dupliquer la requête) ; (c) l'Epic TVA-4b est-il repris dans la branche (`grep -rn payment_entry_id
  crates/kesh-db/src`) — décide de l'AC-11 étape 5 ; (d) une fonction de statut de paiement existe-t-elle déjà
  (tva4b-3 ou tva4b-1, `vat_payment.rs`) — si oui, l'AC-4 la réemploie et s'y aligne (D-4b) ; (e) une lecture du
  mouvement des produits sur un intervalle existe-t-elle (AC-12). (AC-2, AC-4, AC-6, AC-11, AC-12)
- [ ] **T1 — Tests d'abord** (section « Tests prescrits ») : écrits, constatés rouges (ou ne compilant pas) sans le
  code. (tous)
- [ ] **T2 — kesh-core** : module `vat_calendar.rs` et `vat_calendar_tests.rs`, déclarés dans `accounting/mod.rs` ;
  constantes, fonctions des AC-1 à AC-7. (AC-1–AC-7)
- [ ] **T3 — kesh-db** : `account_balances::revenue_movement` et son test en base. (AC-12)
- [ ] **T4 — kesh-api** : `annee_unique` extraite (trois sites) ; `delais_de_l_annee_sur` extraite (concordance
  inchangée) ; service `echeancier_tva.rs`, route `vat_calendar.rs`, déclarations dans `routes/mod.rs` et
  `services/mod.rs`, route dans `lib.rs` ; traduction des notices. (AC-8–AC-11, AC-15, AC-16, AC-21)
- [ ] **T5 — Frontend** : page, menu, dossier `vat-calendar`, Vitest. (AC-13, AC-14)
- [ ] **T6 — i18n** : quatre locales, `sitesTotal` recompté. (AC-17)
- [ ] **T7 — Docs** : `docs/api-external.md`, manuel FR (`.tex`), figure. (AC-18, AC-19)
- [ ] **T8 — Captures** (AC-20).
- [ ] **T9 — Mutations** (section « Mutations prescrites ») : chacune jouée, rougeur relevée au Change Log, code
  rétabli. (AC-2–AC-7, AC-14)
- [ ] **T10 — Gates** au dernier commit de code (`CLAUDE.md` § *Test Locally First* ; la story touche un dépôt
  `kesh-db` : gate complet même en cours de boucle) : `cargo fmt`, `clippy -D warnings`, nextest, Vitest,
  `npm run check`, `lint-i18n-ownership`, `build`, E2E partiel (`vat-calendar.spec.ts` et les specs TVA voisines) ;
  `gate-ci` et E2E complet à la fin de l'epic.

## Dev Notes

### Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Unitaires, `crates/kesh-core/src/accounting/vat_calendar_tests.rs`**

- **T-1** échéances (AC-2) : les sept exemples de l'AC-2, valeurs écrites en dur (recomptées à la main au test, non
  recalculées par la fonction testée) ; `echeance_de_paiement == echeance_de_remise` pour toutes les périodes des
  quatre périodicités de 2027 et 2028.
- **T-2** statut d'échéance (AC-3), table : chacune des sept valeurs, et les bornes — le jour de l'échéance (pas en
  retard), le lendemain (en retard) ; un brouillon après l'échéance → `overdue` avec `draftId` servi ; une période
  rouverte après l'échéance → `reopened` (le rectificatif n'a pas d'échéance propre, Q-4-3) ; la fin de période
  égale au jour → `upcoming`.
- **T-3** statut de paiement (AC-4) : `None` ; montant non confirmé ; nul ; payé avant et après l'échéance (`paid`) ;
  ouvert ; en retard (`interest_from = échéance + 1`) ; remboursement en retard (`direction: refund`) ; échéance
  `None` → jamais `overdue`.
- **T-4** acomptes (AC-5) : `effective` et `flat_rate` → trois dates et part 1/4 ; `net_tax_rate` → 30 août et 1/2 ;
  `quarterly`, `monthly`, `half_yearly` → vide ; `statut_d_acompte` : `expected` jamais en retard, même le
  1er décembre.
- **T-5** notices (AC-7) : ordre de `NOTICE_CODES` ; seuil atteint à exactement 100 000.00 (non inscrit) ; 99 999.99
  → aucune ; inscrit, année terminée, 99 999.99 → `BELOW_THRESHOLD` ; inscrit, année en cours → aucune ; inscription
  sans réglage → `YEAR_NOT_SET` ; `DUE_DATE_UNCONFIRMED` absente pour une année `yearly` seule.
- **T-6** `delais` : pour une année et des exercices donnés, l'échéancier rend exactement `delais_de_correction(…)`
  (aucune seconde écriture du calcul).
- **T-13** chiffre d'affaires par codes (AC-6) : une vente imposable (crédit 1 000), une diminution (débit 100), une
  vente exclue au chiffre 230 (crédit 500, ignorée), une ligne `Tax` (ignorée), un achat (ignoré) → 900.
- **T-14** reçu : validation `BaseDeferred` crédit 1 000 ; reclassement `BaseDeferred` débit 400 et `Base` crédit
  400 → 1 000 (compté une fois).

**Base de données, `crates/kesh-db/tests/account_balances_repository.rs`** (fichier existant ou neuf, patron des
tests `#[sqlx::test(migrations = "./test-schema")]`)

- **T-20** `revenue_movement` (AC-12) : deux sociétés, produit et actif, écriture hors intervalle, débit sur un produit
  (diminue) → la somme exacte ; société sans ligne → `0`.

**API, `crates/kesh-api/tests/vat_calendar_e2e.rs`** (neuf ; horloge fixée par `KESH_TEST_INSTANT`, patron des tests
de l'Epic 35)

- **T-21** forme (AC-10) : année trimestrielle réglée, inscription, un décompte déposé en T1 (montage par les routes de
  84-3a), un brouillon en T2, aujourd'hui le 2027-09-01 → T1 `filed`, T2 `overdue` (échéance 30.08 passée) avec
  `draftId`, T3 `upcoming`, T4 `upcoming` ; `filingDue` et `paymentDue` égaux ; `instalments: null` ;
  `DUE_DATE_UNCONFIRMED` présente.
- **T-22** multi-société (AC-15) : la même année dans deux sociétés, réglages différents (trimestriel / annuel) → chacune
  les siens, et le `turnover` de chacune ne compte que ses lignes.
- **T-23** année non réglée : `setting: null`, `periods: []`, `correctionDeadlines` servis (fin supposée au 31.12),
  société non inscrite au chiffre de produits ≥ 100 000 → `VAT_CALENDAR_THRESHOLD_REACHED`, `basis:
  "revenue_accounts"`.
- **T-24** année annuelle `net_tax_rate` → une période, échéance le dernier jour de février suivant, un acompte légal
  au 30 août, `source: "legal"`.
- **T-25** paramètres (AC-9) : sans `year`, `year` répété, `year=abc`, `year=99999` → `400` et leurs messages
  (identiques à `GET /vat-returns`, assertion sur le même texte).
- **T-26** RBAC (AC-16) : Lecteur `200`, sans session `401`, clé `read` `200`.
- **T-27** non-régression des extractions (AC-21) : `GET /vat-returns` et `GET /vat-returns/annual-reconciliation`
  rendent les mêmes refus de `year` qu'avant (tests existants verts, cités au Change Log) et la concordance les mêmes
  délais.
- **T-28** (si D-4b branché à l'étape 0) : un décompte déposé, montant confirmé, non payé, échéance passée →
  `payment.status = "overdue"`, `interestFrom` = échéance + 1 ; payé → `paid`.
- **T-29** notices traduites : le `message` de chaque notice est la phrase de la locale de l'utilisateur (`de-CH`
  testée) ; garde Rust : chaque code a sa clé dans les quatre catalogues.

**Vitest, `frontend/src/lib/features/vat-calendar/`**

- **T-30** `VatCalendarScreen.test.ts` : rendu des sept statuts d'échéance (texte et `data-deadline-status`), de
  `payment: null` (« — »), de la phrase d'intérêt avec la date **servie** (fixture dont `interestFrom` n'est pas
  `paymentDue + 1` → l'écran affiche la valeur servie : mutation M-7), des acomptes légaux et de leur phrase, des
  notices ; liens de période et de version ; état sans réglage avec et sans le lien Administrateur.
- **T-31** `vat-calendar.api.test.ts` : URL `/api/v1/vat-calendar?year=2027`, réponse typée.
- **T-32** `vat-calendar-labels.test.ts` : chaque valeur des énumérations a un libellé ; une valeur inconnue est rendue
  brute (patron `vatReturnStatusLabel`).

**E2E, `frontend/tests/e2e/vat-calendar.spec.ts`** (neuf ; montage par l'API, patron `vat-returns.spec.ts`)

- **T-40** l'entrée de menu mène à la page ; année trimestrielle avec un décompte déposé : la ligne T1 dit « Déposé » ;
  le lien de la période ouvre le décompte ; changement d'année par le sélecteur (adresse mise à jour) ; année annuelle :
  trois acomptes légaux affichés.

### Mutations prescrites (chacune jouée, rougeur relevée au Change Log, code rétabli)

- **M-1** `aujourd_hui > echeance` → `>=` dans `statut_d_echeance` → T-2.
- **M-2** `echeance_de_paiement` recalculée par `p.au + Days::new(60)` au lieu d'appeler `echeance_de_remise` → T-1
  (périodicité annuelle) et T-24.
- **M-3** `ACOMPTES_TDFN` remplacée par `ACOMPTES_EFFECTIVE` → T-4, T-24.
- **M-4** seuil `>=` → `>` → T-5 (100 000.00 exact).
- **M-5** filtre du chiffre 230 retiré → T-13.
- **M-6** rôle `BaseDeferred` retiré de la somme → T-14.
- **M-7** l'écran calcule `interestFrom` (date d'échéance + 1) au lieu de lire la valeur servie → T-30.
- **M-8** `company_id` retiré de la requête de `revenue_movement` → T-20, T-22.

### Inventaire

L'AC ne ferme pas de classe de défauts d'écriture : la story **n'écrit rien** (aucun `INSERT`, `UPDATE`, `DELETE`).
L'inventaire utile est celui des **calculs de délai** : après la story, `grep -rn "Days::new(JOURS_DE_REMISE)\|+ 60\|Days::new(60)" crates/`
ne doit rendre que `echeance_de_remise` (`vat_annual.rs:871`) ; tout autre site est soit l'appel de cette fonction,
soit nommé au Change Log avec sa raison (relevé à l'étape 0, recompté à la fin).

### Fichiers

- Neufs : `crates/kesh-core/src/accounting/{vat_calendar.rs, vat_calendar_tests.rs}`,
  `crates/kesh-api/src/routes/vat_calendar.rs`, `crates/kesh-api/src/services/echeancier_tva.rs`,
  `crates/kesh-api/tests/vat_calendar_e2e.rs`, `frontend/src/routes/(app)/vat/calendar/{+page.svelte, +page.ts}`,
  `frontend/src/lib/features/vat-calendar/*`, `frontend/tests/e2e/vat-calendar.spec.ts`, une figure sous
  `docs/manual/fr/screenshots/`.
- Modifiés : `crates/kesh-core/src/accounting/mod.rs`, `crates/kesh-db/src/repositories/account_balances.rs` (+ son
  test), `crates/kesh-api/src/{lib.rs, routes/mod.rs, services/mod.rs, routes/vat_returns.rs, services/concordance_annuelle.rs}`,
  `crates/kesh-i18n/locales/*/messages.ftl`, `frontend/src/routes/(app)/+layout.svelte`,
  `frontend/src/lib/shared/i18n-keys.test.ts`, `docs/api-external.md`,
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`.
- Aucun fichier de migration, aucun PDF, pas de `CHANGELOG.md`.

### Dérogation à la règle de splitting

La story touche six modules (kesh-core, kesh-db, kesh-api, frontend, catalogues i18n, documentation) — au-delà de la
borne de cinq de la règle de splitting préventif. **Dérogation** : serveur et écran ont été réunis au kickoff (ligne
du fichier d'epic) ; kesh-db ne porte qu'**une** lecture de dix lignes (AC-12) ; i18n et documentation sont les
accompagnements obligatoires de tout contrôle visible ; le calcul est pur et réemploie trois fonctions existantes.
Découpage possible si la validation le juge nécessaire (proposé, **non appliqué**) : 87-4a (calcul pur, lecture,
route, API externe) puis 87-4b (écran, manuel, captures, E2E). Risque accepté : une revue de code sur deux couches.

### Project Structure Notes

- Le module pur suit le nommage `vat_*.rs` de `kesh-core/src/accounting` et le patron « tests à côté »
  (`vat_annual_tests.rs`).
- Le service suit les noms français de `services/` (`concordance_annuelle.rs`, `depots_tva.rs`).
- La page s'ajoute sous `routes/(app)/vat/` ; un `+page.svelte` neuf impose son `<title>` (inventaire 71-2a).

### References

- Conception : `conception-finale.md` § 0 (principes 5, 6), § 2.2, **§ 3.3**, § 6.3 ; `droit-tva.md` § 3.2, § 5,
  **§ 6**, § 7.1, § 7.3, § 11.6.
- Fichier d'epic : principes 6 et 8, noms partagés (route), ligne 87-4, interfaces (Epic 84 : « dates limites de la
  concordance annuelle (84-5), réemployées par l'échéancier »).
- Registre : C-0-1, C-0-8, Q-0-3, Q-0-5.
- Code : lignes citées au Contexte.
- `CLAUDE.md` : § Test Locally First (exception `kesh-db`), § Recette visuelle, § Le prompt d'une passe doit nommer le
  manuel, § Inventorier les sites non résolus, § Règle de splitting préventif.

## Dépendances (ce que la fiche attend, à recontrôler par la validation et à l'étape 0)

- **D-84 — Epic 84 (fait foi, sur la branche)** : `echeance_de_remise`, `delais_de_correction`, `DelaiDeCorrection`
  (84-5) ; `depots_de_l_annee`, `StatutDepot`, `statut_de_la_periode`, `ResumeDuDepot.amount_due` (84-3a) ; lien
  `/vat?returnId=` (84-4b). Rien à attendre de plus.
- **D-83 — Epic 83** : `lignes_codees_suisses`, `codes_des_lignes`, `periodes_de_l_annee`, `est_provisoire`,
  `vat-form-url.ts` (83-1a, 83-1b, 83-2b) — sur la branche.
- **D-4b — Epic TVA-4b** (préparé sur `epic/tva-4b-comptabiliser`, lu en lecture seule) :
  (a) `vat_returns.payment_entry_id` (tva4b-1, migration `20261214000001_vat_return_payment.sql`) et son champ dans
  `VatReturnRecord` — l'échéancier en tire `paid` ; (b) `amount_due` confirmé par `PUT …/payment` (tva4b-3) ;
  (c) **une seule fonction du statut de paiement** : tva4b-5 (C-5-4, D-2 (c)) attend que `GET /vat-returns/{id}` serve
  `paymentDueDate`, `paymentStatus` (`open` | `paid` | `overdue`) et `interestFrom`, « calculés en `kesh-core` depuis
  `echeance_de_remise` » ; 87-4 les écrit dans `vat_calendar` (`echeance_de_paiement`, `statut_de_paiement`). **À la
  reprise de TVA-4b dans cette branche**, s'il existe deux fonctions, la revue du code d'intégration les réunit en une
  (le nom de TVA-4b gardé si elle est fusionnée la première dans `main`, `CLAUDE.md` § *Fusions*), et les valeurs
  `not_set`, `nothing_due` de 87-4 restent des valeurs ajoutées ; (d) si TVA-4b n'est pas repris au développement de
  87-4, `payment: null` partout, et **87-5a** branche les faits de paiement (D-5a (c)).
- **D-5a — 87-5a (fiche sœur)** : (a) la table `vat_instalments` ; (b) l'échéancier passe `instalments.source` à
  `"recorded"` quand l'année porte au moins un acompte saisi, et rend alors les acomptes saisis (`instalmentId`,
  `amount`, `dueDate`, `status` par `statut_d_acompte` avec `paid` = `payment_entry_id` posé) **à la place** des
  acomptes légaux, par une fonction pure de `vat_calendar` ou de son module, sans route neuve ; (c) si D-4b (d),
  les faits de paiement des périodes ; (d) réemploie `ACOMPTES_*`, `PART_D_ACOMPTE_*`, `MINIMUM_D_ACOMPTE_*`
  (aucune seconde définition des dates ni des minimums).
- **D-5b — 87-5b (fiche sœur)** : le lien de la section des acomptes vers l'écran de saisie (`/vat/instalments?year=`)
  et, par ligne d'acompte saisi, vers l'acompte ; la phrase des échéances légales y gagne son lien. 87-4 ne pose
  aucun lien vers une page qui n'existe pas encore.
- **D-85 — Epic 85** : aucune attente (les documents codés écrivent des lignes codées que l'AC-6 lit comme les
  autres).
- **D-86 — Epic 86 (TDFN)** : la méthode `net_tax_rate` existe dès l'Epic 81 (acomptes de l'AC-5) ; aucune attente.
  Angle mort écrit : en TDFN, si les bases de vente sont saisies TVA comprise, le chiffre d'affaires approché les
  compte TVA comprise (l'al. 2bis veut hors TVA).
- **D-87 — 87-1a, 87-3a** : les rôles différés existent (Epic 81) ; AC-6 les compte dès 87-4 (T-14 par lignes
  construites). Le mode (convenu, reçu) ne change aucune date.

## Notes de version

- **Échéancier de la TVA** (*Mensuel → Échéancier TVA*) : pour chaque année, les échéances de remise et de paiement
  de chaque période (60 jours après sa fin ; fin février pour le décompte annuel), la date limite des corrections de
  l'exercice et la finalisation, les acomptes légaux du décompte annuel, avec leur statut (déposé, brouillon, à
  faire, en retard ; payé quand Kesh suit le paiement). Une échéance manquée dit depuis quand l'intérêt moratoire
  court — Kesh ne le calcule pas, l'AFC le facture. Kesh avertit quand le chiffre d'affaires de l'année franchit le
  seuil de libération de 100 000 CHF (chiffre approché, jamais un refus).
- **API** : route neuve `GET /api/v1/vat-calendar?year=` (lecture, tous rôles et clés `read`). Aucun changement d'un
  comportement existant.

## Choix autonomes et questions produit

### Choix

- **C-4-1** — **Le calcul vit dans `kesh-core/src/accounting/vat_calendar.rs`**, et réemploie `vat_annual` (délais) et
  `depots_de_l_annee` (statuts de dépôt) au lieu de les recalculer. Alternative : tout calculer dans le service
  (doublon de la règle du statut de dépôt).
- **C-4-2** — **Échéance de paiement = échéance de remise** (même fonction) : art. 71 et 86 al. 1 donnent le même délai.
  Si l'usage « date arrondie » se confirme (C-0-8), un seul site change.
- **C-4-3** — **Statut `overdue` avant `draft`** : un brouillon commencé ne rend pas un délai passé moins passé ;
  `draftId` reste servi pour le lien. Alternative : `draft` prioritaire (masquerait le retard).
- **C-4-4** — **Année sans réglage** : `200` et non `409` (comme `GET /vat-returns`) ; délais de correction calculés en
  périodicité trimestrielle supposée et marqués `periodicity_assumed`. Motif : l'échéancier sert aussi à voir qu'une
  année n'est pas réglée, et à l'avertissement du seuil d'une société non inscrite.
- **C-4-5** — **Chiffre d'affaires du seuil** : par les codes de vente (rôles `Base` et `BaseDeferred`, hors chiffre
  230) pour une année couverte par une inscription ; par le mouvement des comptes de produits sinon. Approximation
  écrite partout (al. 2bis : prestations non exclues, hors TVA, convenu). Alternative : comptes de produits partout
  (ignorerait les codes que l'Epic 81 a posés pour cela).
- **C-4-6** — **La date du jour est celle du serveur** (`today` servi), l'écran ne la calcule pas : statut et date
  affichés ne divergent jamais (fuseau, horloge du poste).
- **C-4-7** — **Acompte légal jamais « en retard »** : Kesh ne sait pas si l'AFC l'a facturé ; seul un acompte saisi
  (87-5a) peut l'être.
- **C-4-8** — **Page à part** (*Mensuel → Échéancier TVA*, `/vat/calendar`) plutôt qu'une section de l'écran du
  décompte : l'échéancier couvre l'année entière, les corrections d'exercice et les acomptes, et doit se lire même
  sans réglage. Alternative : onglet de *Décompte TVA* (écran déjà chargé).
- **C-4-9** — **`annee_unique` extraite** (troisième copie évitée) et **`delais_de_l_annee_sur` extraite** de la
  concordance, comportements inchangés.
- **C-4-10** — **Aucun outil MCP** pour l'échéancier (comme les décomptes déposés, Epic 84) ; à rouvrir avec la
  question 11 de la conception.
- **C-4-11** — **Notice `VAT_CALENDAR_DUE_DATE_UNCONFIRMED`** servie tant que l'usage d'une date arrondie n'est pas
  confirmé (C-0-8) ; elle disparaît en retirant une ligne de `notices`.
- **C-4-12** — **Statut `not_registered`** pour une période hors inscription (aucune échéance n'y court), plutôt que de
  l'omettre : la liste des périodes reste celle de `GET /vat-returns`.

### Questions produit

- **Q-4-1** — **Date arrondie** (« 30.11 » plutôt que 29.11 pour le T3) : tranché « fin + 60 jours » (la loi), signalé
  par une notice (C-4-11), comme le dit C-0-8. À confirmer par le décideur TVA.
- **Q-4-2** — **Remboursement en retard** : `interestFrom` dit alors depuis quand l'AFC doit l'intérêt rémunératoire
  (art. 88 al. 4 : dès le 61e jour, soit le lendemain de l'échéance de 60 jours), phrase propre à l'écran ; aligné sur
  Q-5-3 de tva4b-5. À confirmer.
- **Q-4-3** — **Échéance d'un rectificatif** : l'échéancier ne lui donne pas d'échéance propre ; la période rouverte
  affiche `reopened` (Q-5-2 de tva4b-5 tranche l'échéance de son paiement à l'écran du décompte).
- **Q-4-4** — **Seuil sur une année en cours** : « atteint » se signale dès qu'il l'est (art. 14 al. 3 : la libération
  prend fin quand le seuil est atteint ou prévisible) ; « sous le seuil » seulement pour une année terminée. La
  prévision à douze mois n'est pas calculée (angle mort écrit).
- **Q-4-5** — **Annonce de l'assujettissement** (30 jours, art. 66) : la notice du seuil la rappelle en une phrase, sans
  date calculée (Kesh ne sait pas quand l'activité a commencé).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
