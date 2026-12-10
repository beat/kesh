# Story 87-4 : L'échéancier de la TVA

Status: ready-for-dev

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
  l'usage d'une date arrondie reste à confirmer), **C-0-12** (un seul calcul de l'échéance et du statut de paiement
  d'un décompte : celui de tva4b-3, `vat_payment::echeance_du_paiement` et `statut_du_paiement` ; 87-4 les réemploie, n'en
  écrit pas de second), Q-0-3 (seuil de libération averti dans les deux sens, jamais de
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
  `:421` : entre autres `vat_code_id`, `vat_role`, `debit`, `credit`) ; `CodeLu { kind, …, form_box }`
  (`crates/kesh-core/src/accounting/vat_lines.rs:121-136`) ; `VatCodeKind::Sale` (`vat_codes.rs:31-43`) ;
  `VatLineRole::{Base, Tax, BaseDeferred, TaxDeferred}` (`vat_lines.rs:46-55`) ; `CHIFFRE_EXCLUES = 230`
  (`vat_form.rs:72`). ⚠️ **`lignes_codees_suisses` ne lit que les rôles `Base` et `Tax`** (`WHERE … l.vat_role IN (?, ?)`
  liés à `VatLineRole::Base` et `Tax`, `vat_form.rs` de kesh-db, vers `:84-96`) : elle ne rend **aucune** ligne
  différée, ce que le formulaire exige (il ne compte jamais un rôle différé). L'échéancier doit donc la compléter (AC-6),
  sans changer ce qu'elle rend au formulaire. `codes_des_lignes` rend une `HashMap<i64, CodeDuFormulaire>` (`:171`) et
  `CodeDuFormulaire.lu` porte `kind` et `form_box`.
- **Le réglage de l'année** : `ReglageAnnee { year, method, periodicity, consideration, … }`
  (`vat_settings.rs:326-339`), `VatMethod::{Effective, NetTaxRate, FlatRate}` (`vat_codes.rs:120-127`),
  `VatPeriodicity` (`vat_settings.rs:46-55`) ; les inscriptions (`Inscription`, `bornes_assujetties`,
  `vat_form.rs:300`) ; `vat_settings::load_for_company_on`.
- **La forme d'un avertissement servi** : `Notice { code, params, message }` et `notice()` / `cle_de_la_notice`
  (`services/depots_tva.rs:1458-1490`), patron des notices de la concordance (`notice_traduite`,
  `concordance_annuelle.rs:304`).
- **L'horloge** : `Lecture::aujourd_hui()` (`services/poignees.rs:62`), date du jour de Zurich, injectable en test
  (`KESH_TEST_INSTANT`, Epic 35) ; côté écran, `todayInZurich` (`frontend/src/lib/shared/utils/local-date.ts:37`)
  ne sert qu'à **choisir l'année à lire** quand l'adresse n'en porte pas (la route exige `year`, AC-9) ; la date du jour
  affichée et tout statut sont ceux que sert le serveur (`today`), pour qu'ils ne divergent jamais (C-4-6).
- **Le seuil de libération existe déjà** : `SEUIL_LIBERATION` (`crates/kesh-core/src/accounting/vat_settings.rs:272`,
  100 000, art. 10 al. 2 let. a, tenu par un test de 81-3). 87-4 le réemploie ; elle ne définit pas de second seuil.
- **L'échéance et le statut du paiement d'un décompte** (Epic TVA-4b, tva4b-3 AC-21 et AC-22, C-0-12 ; **absents de
  cette branche**, `vat_payment.rs` n'existe pas) : `vat_payment::echeance_du_paiement(kind, periode: &PeriodeCalendaire,
  periodicite: VatPeriodicity, montant: Decimal, depose_le: NaiveDate) -> Option<NaiveDate>` (annuel/concordance et montant
  nul → `None` ; montant positif → `echeance_de_remise` ; remboursement → `depose_le` + `JOURS_DE_REMISE`, l'intérêt
  rémunératoire courant dès le 61e jour suivant la réception du décompte, art. 88 al. 4) et `vat_payment::statut_du_paiement(
  rapproche: bool, montant: Decimal, echeance: Option<NaiveDate>, aujourd_hui: NaiveDate) -> StatutDuPaiement { status ∈
  open | paid | overdue | nothing_due, interest_from }` (tva4b-3 AC-22 : `paid` prime ; sinon un `montant` nul → `nothing_due`,
  sans intérêt ; sinon `overdue` si `aujourd_hui > echeance`, `interest_from = echeance + 1 jour`).
  Ce sont **les** règles ; 87-4 les appelle (AC-2, AC-4, AC-5).
- **Le contrat des services de lecture** (`crates/kesh-api/src/services/mod.rs`, règles R1 à R8) : `(&ContexteAcces,
  &Lecture, demande)`, `acces.exiger(EXIGENCE)` en première instruction, une `Exigence` nommée par opération (patron
  `EXIGENCE_LIRE_DEPOT`, `depots_tva.rs:71`, `portee_mcp: None`), refus et contrôle positif sur une `Lecture` en lecture
  seule (R7), handler inscrit à `HANDLERS_MIGRES` de `crates/kesh-api/tests/services_motif.rs` (R8, `:2843`).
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
`echeance_de_remise`, `delais_de_correction`, `periodes_de_l_annee` (`vat_form.rs:280`), `est_provisoire`,
`SEUIL_LIBERATION` (`vat_settings.rs:272`) et, de l'Epic TVA-4b, `vat_payment::{echeance_du_paiement,
statut_du_paiement}` (C-0-12) sans les recopier, et n'écrit aucun nom de code du jeu suisse (les chiffres se nomment par
les constantes de `vat_form`, les genres par `VatCodeKind`). Constantes **propres à ce module**, nommées et documentées
(source à l'article) :

| Constante | Valeur | Source |
|---|---|---|
| `ACOMPTES_EFFECTIVE` | `[(1, 5, 30), (2, 8, 30), (3, 11, 30)]` (séquence, mois, jour) | art. 86a LTVA ; `droit-tva.md` § 3.2 |
| `ACOMPTES_TDFN` | `[(1, 8, 30)]` | idem |
| `PART_D_ACOMPTE_EFFECTIVE`, `PART_D_ACOMPTE_TDFN` | 1/4, 1/2 | idem |
| `MINIMUM_D_ACOMPTE_EFFECTIVE`, `MINIMUM_D_ACOMPTE_TDFN` | 500, 1 000 | idem (réemployés par 87-5a) |
| `MONTANT_SUPPOSE_DU` | 1 | montant **positif de convention** passé à `statut_du_paiement` pour la seule remise non faite (`filingInterestFrom`, AC-10), dont Kesh ne connaît pas le montant : seul son signe y compte (C-4-20) ; un acompte saisi passe son propre montant (AC-5), un acompte légal n'appelle pas `statut_du_paiement` |

**Ne sont pas définis ici** (un seul site chacun) : le seuil de libération (`SEUIL_LIBERATION`, existant) et le délai
avant l'intérêt (« dès le lendemain de l'échéance » est dans `statut_du_paiement`, que `statut_d_acompte` appelle).
**Si TVA-4b n'est pas reprise au développement de 87-4**, 87-4 pose `kesh-core/src/accounting/vat_payment.rs` avec les
deux fonctions **aux signatures et aux règles de tva4b-3 AC-21 et AC-22, copiées à l'identique** (C-0-12), et leurs
tests (table du T19 de tva4b-3) ; tva4b-3 le reprend. Le calcul de la remise et des délais de correction reste celui de
`vat_annual` ; le module n'ajoute aucun `Days::new(60)`.

**AC-2 — Les échéances de remise et de paiement.**
- **Remise** : `filingDue` = `echeance_de_remise(p, periodicite)` (art. 71 : fin + 60 jours ; dernier jour de février de
  l'année suivante en périodicité annuelle). Exemples testés (T-1, valeurs recomptées à la main) : T1 2027 → 30.05.2027 ;
  T3 2026 → 29.11.2026 (l'exemple du droit) ; janvier 2027 en mensuel → 01.04.2027 ; janvier 2028 → 31.03.2028 (année
  bissextile) ; S2 2027 → 29.02.2028 (31 jours de janvier, 29 de février) ; T2 2027 → 29.08.2027 ; année 2027 en annuel →
  29.02.2028 (dernier jour de février, non fin + 60) ; année 2026 en annuel → 28.02.2027.
- **Paiement d'un décompte déposé** : `paymentDue` = `vat_payment::echeance_du_paiement(kind, &periode, periodicite,
  montant, depose_le)` appelée avec la **version courante** de la période (`currentReturnId`) : `kind` celui de la version
  (`ResumeDuDepot.kind`), `periode` et `periodicite` ceux de l'enregistrement de la version (`VatReturnRecord`, `period`,
  `period_start`, `period_end`, `periodicity`, comme tva4b-3 AC-21 ; non le réglage du jour), `montant` = `amount_due` confirmé s'il est posé, sinon `computed_amount_due` (C-3-16 de tva4b-3) — **tel que `ResumeDuDepot` le sert** : une fois 87-5a livrée, c'est, pour la version
  initiale d'une année `yearly`, le **reste à payer** (l'impôt calculé moins les acomptes payés, 87-5a AC-10 ; négatif :
  l'AFC rembourse le trop-versé), et l'échéance et le statut se jugent sur ce reste ; 87-4 ne le recalcule jamais (C-4-21),
  `depose_le` = jour de Zurich de `filed_at` (`kesh_core::horloge::jour_suisse`). Résultat : montant positif → l'échéance de
  remise ; **remboursement → `depose_le` + 60 jours** (l'intérêt rémunératoire court dès le 61e jour suivant la réception
  du décompte, art. 88 al. 4, et non dès celui qui suit la fin de la période) ; montant nul → `None` (rien à payer :
  `paymentDue: null`, `payment.status = "nothing_due"`). Le champ `due` de `Paiement` (AC-4) **est** `paymentDue` : il est
  servi une fois, au niveau de la période, et non répété dans `payment`.
  87-4 n'écrit **aucune** fonction `echeance_de_paiement` (C-0-12).
- **Période sans version déposée** (rien à payer encore, signe inconnu) : `paymentDue` = `filingDue` (l'échéance légale
  d'un impôt dû, art. 86 al. 1) ; `payment` est `null`.
- Le décompte annuel de la concordance (`kind = annual`) n'est pas une période de la liste : ses délais sont
  `correctionDeadlines`, son échéance de paiement est fixée par l'AFC (Q-5-1 de tva4b-5, `None`).

**AC-3 — Le statut d'échéance d'une période.** `statut_d_echeance(depot: &StatutDeDepot, inscrite: bool, fin_de_periode,
echeance, aujourd_hui) -> StatutDEcheance`, énumération fermée de **sept** valeurs sérialisée en `snake_case` :

| Statut | Condition (dans cet ordre) |
|---|---|
| `not_registered` | `inscrite = false` : aucun jour de la période n'est couvert par une inscription, soit les bornes assujetties **absentes** (`from = null`, `PeriodeDeLaListe.from`, `services/formulaire_tva.rs:217`, `bornes_assujetties` à `None`) **quel que soit `unavailableReason`** : aucune échéance n'y court. ⚠️ Le motif ne suffit pas : `motif_d_indisponibilite` (`vat_form.rs:398-412`) juge la méthode, puis le mode, **avant** l'inscription, si bien qu'une période sans inscription d'une année TDFN ou en reçu porte `method_not_served` ou `consideration_not_served`, jamais `not_registered`. Une période **inscrite** indisponible pour la méthode ou le mode (TDFN, reçu, tant que 87-3a et l'Epic 86 ne servent pas leur formulaire) se lit normalement, car ses échéances courent (C-4-12) |
| `filed` | une version courante déposée (`filing.status = "filed"`) |
| `reopened` | la version courante est rouverte (un rectificatif est à déposer ; `draftId` dit s'il est commencé) |
| `overdue` | aucune version courante déposée et `aujourd_hui > echeance` (un brouillon n'y change rien : `draftId` reste servi) |
| `draft` | un brouillon existe, échéance non passée |
| `to_file` | période terminée (`fin_de_periode < aujourd_hui`), rien de commencé, échéance non passée |
| `upcoming` | période en cours ou à venir (`fin_de_periode >= aujourd_hui`, règle de `est_provisoire`, `vat_form.rs:319` : le champ servi `provisional` de la période, calculé sur sa fin assujettie) |

`StatutDeDepot` est l'entrée minimale de la fonction (`status`, `draft_id` ; le service la remplit depuis
`StatutDepot`, `depots_tva.rs:147`), et `inscrite` = `from.is_some()` de la période servie : `kesh-core` ne dépend pas de `kesh-api`. Le jour de l'échéance lui-même n'est
pas en retard (`>` strict ; mutation M-1).

**AC-4 — Le statut de paiement, quand Kesh le sait (C-0-12).** `paiement_de_la_periode(faits: FaitsDePaiement { kind,
periode, periodicite, amount_due: Option<Decimal>, computed_amount_due: Decimal, depose_le, rapproche: bool },
aujourd_hui) -> Paiement { status, direction, amount_due, computed_amount_due, interest_from, due }` : composition **pure**
de `vat_payment::echeance_du_paiement` (AC-2) et `vat_payment::statut_du_paiement`, sans règle propre :
- `status` ∈ `open`, `paid`, `overdue`, `nothing_due` : **ceux de `statut_du_paiement`, tels quels** (tva4b-3 AC-22 ; ce sont
  les valeurs de `paymentStatus` qu'attend tva4b-5) ; la fonction reçoit le **montant utilisé** (confirmé sinon calculé) et rend
  elle-même `nothing_due` pour un montant nul non rapproché : 87-4 n'ajoute **aucun** statut et n'écrit pas de seconde règle du
  montant nul ; `direction` est la seule valeur que `paiement_de_la_periode` ajoute ;
- `rapproche` = `vat_returns.payment_entry_id` posé par tva4b-4 (`paid` prime, `interest_from = null`, C-3-17) ;
- `direction` ∈ `payment` (montant > 0), `refund` (< 0), `null` (nul), d'après le montant **utilisé pour l'échéance**
  (confirmé sinon calculé) ; pour un remboursement en `overdue`, `interestFrom` est la date dès laquelle l'AFC doit
  l'intérêt rémunératoire (même champ, sens donné par `direction`, Q-4-2) ;
- `amountDue` = le montant **confirmé** (`null` tant qu'il ne l'est pas : l'écran le dit) et `computedAmountDue` le montant
  calculé **tel que servi par `ResumeDuDepot`** (le reste à payer de l'initiale `yearly` après 87-5a, l'impôt calculé sinon : l'écran
  l'étiquette « à payer » et non « impôt de la période » dès qu'`instalments` porte des acomptes payés) ; il n'y a **pas** de statut « montant non confirmé » : le retard se juge sur le montant utilisé, comme tva4b-3
  (un décompte déposé et non payé est en retard que son montant soit confirmé ou non) ;
- `interestFrom` vient de `statut_du_paiement` (échéance + 1 jour, `overdue` seulement) ; **aucun montant d'intérêt** n'est
  calculé, ni taux, ni seuil de 100 CHF (l'AFC les applique).
- Pas de version courante, ou faits non branchés (D-4b) → `payment = null` (Kesh ne sait pas).

**AC-5 — Les acomptes attendus.** `acomptes_attendus(reglage: &ReglageAnnee) -> Vec<AcompteAttendu { sequence,
due_date, share }>` : vide si la périodicité n'est pas `yearly` (art. 86a ne vise que le décompte annuel) ; trois
(30 mai, 30 août, 30 novembre de l'année, part 1/4) en `effective` et en `flat_rate` ; un (30 août, part 1/2) en
`net_tax_rate`. `statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>, aujourd_hui) -> StatutDAcompte { status,
interest_from }` : `saisi = None` → `expected` (acompte légal, non saisi, jamais « en retard » : Kesh ne sait pas si l'AFC
l'a facturé) ; `saisi = Some((rapproche, montant))` (acompte saisi par 87-5a : `rapproche` = `payment_entry_id` posé,
`montant` = son `amount`) → `vat_payment::statut_du_paiement(rapproche, montant, Some(due_date), aujourd_hui)` (un acompte
saisi est toujours positif, `chk_vat_instalments_amount` de 87-5a AC-1 : jamais `nothing_due`) : `open`, `paid`
ou `overdue` avec `interest_from` (art. 87 al. 1bis) — **aucune seconde règle du retard**. 87-5a y branche les acomptes
saisis (Dépendances, D-5a).

**AC-6 — Le chiffre d'affaires du seuil, approché.** Trois fonctions pures, et l'approximation écrite dans leur
doc-comment, au manuel et à l'API :
- `chiffre_d_affaires_par_codes(lignes: &[LigneCodeeLue], codes: &HashMap<i64, CodeDuFormulaire>) -> Decimal` (le type de
  `codes_des_lignes`) : somme, crédit − débit, des lignes de rôle `Base` **et** `BaseDeferred` dont le code est de genre
  `Sale` (`codes[id].lu.kind`) et dont le chiffre posé (`lu.form_box`) n'est pas `CHIFFRE_EXCLUES` (230, prestations
  exclues) — hors TVA par construction (les lignes `Tax` ne comptent pas ; les genres `Outside` — subventions, dons — non
  plus), diminutions nettées (une base au débit diminue). Les deux rôles de base comptent ensemble : en reçu, la validation
  écrit la base en `BaseDeferred` (87-1a), le règlement d'un code imposable ne la déplace pas (il écrit une ligne `tax`
  avec `vat_base_amount`) et celui d'un code sans impôt la déplace de `BaseDeferred` vers `Base` (C-0-4) : la somme des
  deux la compte **une** fois, au moment convenu, comme le veut l'al. 2bis (T-14, T-14b) ;
- `a_des_ventes_codees(lignes, codes) -> bool` : au moins une ligne `Base` ou `BaseDeferred` de genre `Sale` dans
  l'intervalle (quel qu'en soit le chiffre) ;
- `chiffre_d_affaires_par_produits(mouvement_des_produits: Decimal) -> Decimal` : l'identité documentée — le mouvement net
  (crédit − débit) des comptes de type `Revenue` de l'année (approximation : y entrent les produits financiers et
  exceptionnels, et la TVA si les produits sont comptabilisés TVA comprise).

**Le choix de la base — une seule règle**, `choisir_le_chiffre(par_codes: Decimal, a_des_ventes_codees: bool,
mouvement_des_produits: Decimal) -> Option<Chiffre { amount, basis }>` : `basis = vat_codes` dès qu'une vente codée existe
dans l'année ; sinon `revenue_accounts` si le mouvement des produits n'est pas nul ; sinon `None`. (Une année dont les ventes
ne portent pas de code — avant l'Epic 81, ou d'une société qui ne les code pas — ne se lit pas comme un chiffre nul.)

**Lecture** : `lignes_codees_suisses` ne rend que `Base` et `Tax` (Contexte) ; 87-4 en **extrait** la requête dans
`lignes_codees_des_roles(executor, company_id, du, au, roles: [VatLineRole; 2])` (kesh-db, `vat_form.rs` ; la requête et
`LigneBrute::lue` communes), que `lignes_codees_suisses` appelle avec `[Base, Tax]` (ce qu'elle rend au formulaire est
**inchangé** : le formulaire ne lit jamais un rôle différé) et que l'échéancier appelle avec `[Base, BaseDeferred]`.

**AC-7 — Les notices de l'échéancier, liste close.** `notices(f: &FaitsDeLEcheancier) -> Vec<NoticeEcheancier { code,
params }>` (message traduit par l'API), dans cet ordre, constante `NOTICE_CODES` ; `FaitsDeLEcheancier { year,
aujourd_hui, inscrit, reglage_present, chiffre: Option<Chiffre>, mouvement_des_produits, delais: &[DelaiDeCorrection],
periodes_infra_annuelles: bool }`, où `inscrit` = au moins un jour de l'année civile est couvert par une inscription
(`bornes_assujetties` de l'année civile) :

| Code | Quand | `params` |
|---|---|---|
| `VAT_CALENDAR_THRESHOLD_REACHED` | `inscrit = false` et `chiffre.amount >= SEUIL_LIBERATION` (Q-0-3 (i) ; art. 14 al. 3 : la libération prend fin, l'inscription s'annonce dans les 30 jours, art. 66) | `{ year, turnover, threshold, basis }` |
| `VAT_CALENDAR_BELOW_THRESHOLD` | `inscrit = true`, l'année est **terminée** (`31.12 < aujourd_hui`), `chiffre.amount < SEUIL_LIBERATION` **et** `mouvement_des_produits < SEUIL_LIBERATION` (Q-0-3 (ii) ; art. 14 al. 5 : une baisse s'annonce, faute de quoi la libération est réputée renoncée ; la seconde condition évite d'annoncer une baisse sur des ventes non codées, que le chiffre par les codes ne voit pas) | `{ year, turnover, threshold, basis }` |
| `VAT_CALENDAR_YEAR_NOT_SET` | `inscrit = true` et `reglage_present = false` (périodes inconnues) | `{ year }` |
| `VAT_CALENDAR_PERIODICITY_ASSUMED` | un délai de correction porte `periodicity_assumed` (84-5 ; **forcé** pour une année sans réglage quand la période de dépôt tombe dans cette année, AC-11 étape 3) | `{ year, fiscalYearName }` |
| `VAT_CALENDAR_DUE_DATE_UNCONFIRMED` | `periodes_infra_annuelles` (au moins une période infra-annuelle listée ; C-0-8 : « 60 jours » calculé, l'usage d'une date arrondie restant à confirmer) | `{}` |

`basis` ∈ `vat_codes`, `revenue_accounts`. Le seuil se compare à `>=` (« atteint », art. 14 al. 3 ; mutation M-4). Jamais de
refus, jamais de blocage : signaler (principe 6). **Angles morts écrits** (manuel, API, doc-comment) : le seuil de
100 000 CHF est celui des entreprises ; celui des organisations sans but lucratif (autre lettre du même alinéa) n'est pas
relu dans `droit-tva.md` et n'est pas servi (comme en 81-3) ; la prévision à douze mois n'est pas calculée ; un code de
genre `Sale` au chiffre 280 (autres déductions) compte au chiffre approché.

### La route — `GET /api/v1/vat-calendar?year=`

**AC-8 — Lecture, tous rôles.** Route inscrite aux routes authentifiées de lecture
(`crates/kesh-api/src/lib.rs`, bloc des routes TVA de lecture `:1465-1530`, après `vat-returns/{id}/xml`, avec son
commentaire « Story 87-4 ») ; handler `crates/kesh-api/src/routes/vat_calendar.rs` (neuf) ; service
`crates/kesh-api/src/services/echeancier_tva.rs` (neuf). Tout rôle authentifié (Lecteur compris), clés d'API `read`
comprises, comme `GET /vat-returns` ; exigences `EXIGENCES_FORMULAIRE_TVA.affichage` et `EXIGENCE_LIRE_DEPOT`
(celles des deux lectures réemployées). **Lecture sans trace** (comme `GET /vat-periods/{year}` et
`GET /vat-returns?year=`) : aucune entrée d'audit, aucune inscription à `audit_route_registry.rs` (qui ne liste que
les écritures). Aucun outil MCP (C-4-10). **Contrat des services (R1 à R8)** : le service
`echeancier_tva::echeancier(acces, lecture, paires: &[(String, String)])` (les paramètres de requête bruts, passés tels
quels par le handler) n'a ni `AppState` ni type d'Axum, **commence par**
`acces.exiger(EXIGENCE_LIRE_ECHEANCIER)` (constante nommée à côté du service : `role_api: Role::Consultation`, `portee_mcp:
None`, patron `EXIGENCE_LIRE_DEPOT`) — avant la validation de l'année (`annee_unique(paires)`, qui finit par `annee_du_chemin`, **dans
le service** : R6, « la validation de la demande vit dans le service ») et avant toute lecture (R7 : refus avant la
validation et avant la lecture) ; le handler
`get_vat_calendar` est inscrit à `HANDLERS_MIGRES` de `crates/kesh-api/tests/services_motif.rs` ; le test de refus (canal
MCP, quelles que soient les portées, `Forbidden` avant toute lecture, société inexistante comprise) et le contrôle positif
(API, sur une `Lecture` en lecture seule) sont écrits (T-26).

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
      "deadlineStatus": "filed", "filingInterestFrom": null,
      "payment": { "status": "paid", "direction": "payment", "amountDue": "1234.55",
                   "computedAmountDue": "1234.55", "interestFrom": null } }
  ],
  "correctionDeadlines": [ /* DelaiDeCorrection de 84-5, tel quel */ ],
  "instalments": null,  /* année trimestrielle sans acompte saisi (règle ci-dessous) */
  "turnover": { "amount": "84500.00", "basis": "vat_codes", "threshold": "100000.00" },
  "notices": [ { "code": "VAT_CALENDAR_DUE_DATE_UNCONFIRMED", "params": {}, "message": "…" } ]
}
```

- `registered` : `true` si au moins un jour de l'année civile est couvert par une inscription (l'`inscrit` de l'AC-7) ;
- `setting` : `null` pour une année sans réglage ; `periods` : `[]` alors (comme `depots_de_l_annee`), mais
  `correctionDeadlines`, `turnover` et `notices` restent servis ;
- `periods` : une entrée par période de `depots_de_l_annee` (même ordre, mêmes champs aplatis, `filing` tel quel),
  augmentée de `filingDue`, `paymentDue` (AC-2), `deadlineStatus` (AC-3), `filingInterestFrom`, `payment` (AC-4 ; `null`
  sans version courante ou tant que Kesh ne le sait pas, Dépendances D-4b) ; `filingInterestFrom` : pour
  `deadlineStatus = overdue` (rien de déposé), `vat_payment::statut_du_paiement(false, MONTANT_SUPPOSE_DU, Some(filingDue),
  today).interest_from` (le lendemain de l'échéance, **servi** pour que l'écran ne calcule aucune date), sinon `null` ; une
  période **sans inscription** (`from: null`, quel que soit `unavailableReason`) garde ses dates mais `deadlineStatus:
  "not_registered"` ; une période **inscrite** indisponible pour un autre motif (`method_not_served`,
  `consideration_not_served`) garde son statut d'échéance ordinaire (AC-3, C-4-12) ;
- le **décompte annuel** est la période unique d'une année `yearly` (échéance fin février, AC-2) ; la concordance
  annuelle (`kind = annual`) n'est pas une échéance de remise : ses délais sont `correctionDeadlines` ;
- `instalments` : `null` si la périodicité n'est pas `yearly` **et** qu'aucun acompte n'est saisi pour l'année ; sinon, pour une
  année `yearly`, `source: "legal"` et les acomptes de l'AC-5 (`amount`, `instalmentId` à `null`), par exemple, en `effective` :
  `{ "source": "legal", "items": [ { "sequence": 1, "dueDate": "2027-05-30", "share": "0.25", "amount": null,
  "instalmentId": null, "status": "expected", "interestFrom": null }, … ] }`. **87-5a** passe `source` à
  `"recorded"` dès qu'un acompte est saisi pour l'année — **même hors `yearly`**, ou sans réglage (87-5a AC-15, Q-5a-4 : un
  acompte admis ne disparaît pas de l'échéancier ; alors les seuls acomptes saisis, aucun légal) (Dépendances, D-5a) ; le champ `source` et les champs `amount`, `instalmentId` existent dès 87-4 pour que le contrat
  ne change pas ;
- `turnover` : le chiffre d'affaires approché de l'AC-6 (`choisir_le_chiffre`) et sa base ; `null` si l'année n'a ni vente
  codée ni mouvement des produits ;
- `notices` : AC-7, message traduit dans la **langue de l'installation** (la locale globale d'`errors::t_args`,
  `errors.rs:94` ; C-4a-17 de 84-4a : il n'y a pas de langue par utilisateur côté serveur) par `depots_tva::notice()` (patron 84-4a, **réemployée telle
  quelle**) : sa clé est `cle_de_la_notice(code)`, soit `vat-return-notice-<code en minuscules à tirets>` (ici
  `vat-return-notice-vat-calendar-threshold-reached`, etc.) ; aucune seconde fabrique de clés.

**AC-11 — D'où viennent les faits (le service).** `echeancier_tva::echeancier(acces, lecture, paires)` (AC-8 : `paires` brutes, l'année est validée dans le service après l'exigence), **lecture seule**,
sans transaction d'écriture (`depots_de_l_annee` prend sa propre connexion de lecture ; les autres lectures partagent une
connexion de `lecture.pool().acquire()`) : première instruction `acces.exiger(EXIGENCE_LIRE_ECHEANCIER)` (AC-8), puis `year = annee_unique(paires)?` (AC-9 ; elle finit par `annee_du_chemin`) et
1. `depots_tva::depots_de_l_annee(acces, lecture, year, None)` — périodes, statuts de dépôt, versions (`returns`) ;
2. le réglage et les inscriptions par `vat_settings::load_for_company_on` (le réglage est `None` sans ligne
   `vat_years` ; **pas** de `409 year_not_set` : l'échéancier d'une année non réglée se lit) ;
3. `delais_de_l_annee_sur` (extraite de la concordance, Contexte) avec la périodicité de l'année, ou, sans réglage,
   `VatPeriodicity::Quarterly` supposée : **le service force `deadline_period.periodicity_assumed = true` sur les délais
   d'une année sans réglage dont la période de dépôt tombe dans cette année** (`deadline_period.year == year`). Motif, lu
   à `delai_de` (`vat_annual.rs:927-945`) : un jour de correction de l'année même prend la périodicité de l'année
   (`false`, alors qu'elle est ici supposée) ; un jour de l'année suivante prend la périodicité **réglée** de l'année
   suivante (`false`, à juste titre : elle n'est pas supposée) ou, sans réglage, la marque déjà (`true`) ; au-delà, déjà
   `true`. Forcer tous les délais signalerait comme supposée une périodicité réglée (C-4-4, C-4-15) ;
4. le chiffre d'affaires, **toujours les deux lectures** : `lignes_codees_des_roles(…, [Base, BaseDeferred])` sur 1.1–31.12
   + `codes_des_lignes` + `chiffre_d_affaires_par_codes` + `a_des_ventes_codees`, et `account_balances::revenue_movement(
   conn, company_id, du, au)` (AC-12) ; puis `choisir_le_chiffre` (AC-6) ;
5. les faits de paiement d'une période, de la **version courante** (`currentReturnId`, retrouvée dans `returns`) :
   `kind`, `amount_due`, `computed_amount_due`, `filed_at` de `ResumeDuDepot`, et, de l'enregistrement `VatReturnRecord` de
   la même version (`vat_returns::list_by_year_on(conn, company_id, year)`, `vat_returns.rs:726`, une lecture pour
   l'année, retrouvé par `id`), `period_start`, `period_end`, `periodicity` (`String` dans l'entité, lu comme `VatPeriodicity` ; AC-2) et `rapproche =
   payment_entry_id.is_some()` — `ResumeDuDepot` ne porte ni la périodicité ni `payment_entry_id`, et **n'est pas
   modifié** (la réponse de `GET /vat-returns` reste la même, AC-21) — **si** la colonne `vat_returns.payment_entry_id` (Epic TVA-4b, tva4b-1) existe au code au moment du développement ;
   sinon `payment: null` partout (D-4b) ;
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
   `year`, l'année de `todayInZurich()` (elle ne sert qu'à choisir l'année à lire, comme 87-5b C-5b-8 : aucun statut ni aucune
   date n'en dérive) ; le sélecteur propose les années réglées (`GET /vat-settings`) et
   l'année courante. Le jour de référence affiché est `today` servi par la réponse (C-4-6), « au JJ.MM.AAAA ».
2. **Le réglage** de l'année en une ligne (méthode, périodicité, mode : libellés existants `vat-method-label.ts`
   et ceux des réglages) ou, sans réglage, l'avis `VAT_CALENDAR_YEAR_NOT_SET` avec, pour l'Administrateur, le lien
   vers *Paramètres → TVA* (patron de l'état vide de `VatFormScreen`).
3. **Le tableau des périodes** (`data-testid="vat-calendar-periods"`), une ligne par période
   (`data-testid="vat-calendar-period"`, `data-period`, `data-deadline-status`, `data-payment-status`) : libellé de
   la période (`vatFormPeriodLabel`), échéance de remise et de paiement (`formatSwissDate`), statut d'échéance (badge
   à repère visuel **et** texte, jamais la couleur seule — patron `VatFilingYearOverview`), statut de paiement et
   montant (« 1'234.55 à payer à l'AFC » / « à recevoir de l'AFC », réemploi de `vatReturnPayablePhrase`), ou « — »
   quand `payment` est `null`. Pour `deadlineStatus = overdue` (rien de déposé) : « Si un impôt est dû, l'intérêt moratoire court depuis le
   JJ.MM.AAAA (art. 87 LTVA) ; Kesh ne le calcule pas, l'AFC le facture. » (`filingInterestFrom` servi) ; pour
   `payment.status = overdue` : « Un intérêt moratoire court depuis le JJ.MM.AAAA… » (`payment.interestFrom` servi) ; pour
   un remboursement (`direction = refund`), la phrase de l'intérêt rémunératoire (Q-4-2). Montant non confirmé
   (`amountDue: null`) : « montant à confirmer » et le montant calculé en regard. Le libellé de la période mène à `/vat?year=…&period=…`
   (`buildVatFormSearch`) ; une version courante, à `/vat?returnId=…` (lien de 84-4b).
4. **Les corrections de l'exercice** (`data-testid="vat-calendar-corrections"`) : pour chaque délai, l'exercice (ou
   « fin d'exercice supposée au 31.12 »), la période de dépôt, son échéance (`filingDue`), la finalisation
   (`finalizedOn`) et le statut (`open`, `finalized`, `deadline_passed`) ; lien vers la concordance annuelle
   (`sec` existante de l'écran du décompte, adresse de 84-5).
5. **Les acomptes** (`data-testid="vat-calendar-instalments"`, affichés quand `instalments` n'est pas `null` : année `yearly`, ou
   acompte saisi, 87-5a) : séquence, échéance,
   part (« un quart de l'impôt attendu »), montant ou « facturé par l'AFC », statut ; avec `source = "legal"`, la
   phrase « Échéances légales : saisissez les acomptes facturés par l'AFC pour suivre leur paiement. » (le lien vers
   la saisie arrive avec 87-5b, Dépendances D-5b ; 87-4 n'affiche aucun lien mort).
6. **Le seuil** : le chiffre d'affaires approché et sa base (« d'après les ventes codées » / « d'après les comptes
   de produits »), et les notices servies (`notices[].message`, avis `border-warning` pour les deux notices de seuil,
   avis d'information pour les autres) ; une phrase fixe : « Chiffre approché, hors TVA, prestations exclues non
   comptées : il ne remplace pas votre propre calcul (art. 10 LTVA). »
7. **Règle d'interface** (décision du 2026-12-10) : l'écran est en **lecture seule** et n'ouvre **aucun formulaire ni
   dialogue** — ni panneau, ni fenêtre de création : seul le sélecteur d'année est un champ ; les saisies d'acomptes sont
   celles de 87-5b (panneau de la page, hors de cette fiche).
8. **Aucun calcul de date ni de statut côté client** : tout vient du serveur (mutation M-7). États de chargement,
   d'erreur (`errorMessageOf`) et de réponse tardive (jeton de requête, patron `VatFormScreen`).

### Transverses

**AC-15 — Multi-société.** Toute lecture porte `company_id` ; deux sociétés aux réglages et décomptes différents
rendent chacune les leurs (T-22) ; aucune donnée d'une autre société n'entre dans `turnover`.

**AC-16 — RBAC.** Lecteur, Comptable, Administrateur : `200` ; non authentifié : `401` ; clé `read` : `200`. Aucune
route d'écriture. L'écran n'offre aucun geste.

**AC-17 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), un bloc
`# Story 87-4` : `nav-vat-calendar`, les libellés de l'écran (`vat-calendar-*` : titre, colonnes, sept statuts
d'échéance, quatre statuts de paiement (`open`, `paid`, `overdue`, `nothing_due`), quatre statuts d'acompte, phrases
d'intérêt, phrase du seuil, phrase des échéances légales, bases du chiffre d'affaires), les cinq messages de notices
(`vat-return-notice-vat-calendar-*`, la fabrique de clés de 84-4a). Traductions
réelles dans les quatre langues (pas de copie française). `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1666`) **recompté** depuis la source après l'ajout. Garde des notices :
chaque code de `NOTICE_CODES` a sa clé `cle_de_la_notice(code)` dans les quatre catalogues (test Rust, patron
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
  `:476`, `vat_settings.rs:272`) ; (b) `lignes_codees_suisses` lit **`Base` et `Tax` seulement** (relevé à la validation) :
  relire la requête, extraire `lignes_codees_des_roles` (AC-6) ; le formulaire ne doit rien lire de différé ; (c) l'Epic
  TVA-4b est-il repris dans la branche (`grep -rn payment_entry_id crates/kesh-db/src`) — décide de l'AC-11 étape 5 ; (d)
  `vat_payment.rs` existe-t-il (tva4b-3) : **oui** → AC-2 et AC-4 l'appellent et s'alignent sur ses signatures réelles
  (les relire) ; **non** → 87-4 le pose (AC-1, C-0-12) ; (e) une lecture du mouvement des produits sur un intervalle
  existe-t-elle (AC-12) ; (f) les règles R1 à R8 de `services/mod.rs` et `HANDLERS_MIGRES` de `services_motif.rs` (AC-8).
  (AC-2, AC-4, AC-6, AC-8, AC-11, AC-12)
- [ ] **T1 — Tests d'abord** (section « Tests prescrits ») : écrits, constatés rouges (ou ne compilant pas) sans le
  code. (tous)
- [ ] **T2 — kesh-core** : module `vat_calendar.rs` et `vat_calendar_tests.rs`, déclarés dans `accounting/mod.rs` ;
  constantes, fonctions des AC-1 à AC-7. (AC-1–AC-7)
- [ ] **T3 — kesh-db** : `account_balances::revenue_movement` et son test en base ; `vat_form::lignes_codees_des_roles`
  (extraction, `lignes_codees_suisses` inchangée) et son test. (AC-6, AC-12)
- [ ] **T4 — kesh-api** : `annee_unique` extraite (trois sites) ; `delais_de_l_annee_sur` extraite (concordance
  inchangée) ; service `echeancier_tva.rs` (`EXIGENCE_LIRE_ECHEANCIER`, R1 à R8), route `vat_calendar.rs`, déclarations dans
  `routes/mod.rs` et `services/mod.rs`, route dans `lib.rs`, handler inscrit à `HANDLERS_MIGRES` ; traduction des notices
  par `depots_tva::notice()`. (AC-8–AC-11, AC-15, AC-16, AC-21)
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

- **T-1** échéances (AC-2) : les huit exemples de remise de l'AC-2, valeurs écrites en dur (recomptées à la main au test,
  non recalculées par la fonction testée) ; `paymentDue` d'une période sans version = `filingDue` pour toutes les périodes des
  quatre périodicités de 2027 et 2028. Si 87-4 pose `vat_payment` (AC-1) : la table du T19 de tva4b-3 (remboursement déposé
  le 15.10.2026 → 14.12.2026, `annual` → `None`, montant nul → `None`, rectificatif).
- **T-2** statut d'échéance (AC-3), table : chacune des sept valeurs, et les bornes — le jour de l'échéance (pas en
  retard), le lendemain (en retard) ; un brouillon après l'échéance → `overdue` avec `draftId` servi ; une période
  rouverte après l'échéance → `reopened` (le rectificatif n'a pas d'échéance propre, Q-4-3) ; la fin de période
  égale au jour → `upcoming` ; `not_registered` pour `from = null` quel que soit le motif (AC-3) — une période `consideration_not_served`
  et une période `method_not_served` **inscrites** gardent `upcoming`, `to_file` ou `overdue` selon leurs dates ; une
  période **sans inscription** d'une année `net_tax_rate` (motif servi `method_not_served`, `from = null`) →
  `not_registered` (mutation M-12).
- **T-3** paiement de la période (AC-4), table : `payment = null` sans version courante ; montant confirmé et montant
  calculé seul (`amountDue: null`, statut sur le calculé) ; nul → `nothing_due` ; payé avant et après l'échéance (`paid`,
  `interestFrom` nul) ; ouvert ; en retard (`interest_from = échéance + 1`) ; **remboursement déposé le 15.10.2026, au
  16.12.2026 → `overdue`, `direction: refund`, `interestFrom` = 15.12.2026** (61e jour après le dépôt) ; au 14.12.2026 →
  `open` ; le même remboursement n'est **pas** jugé sur la fin de période.
- **T-4** acomptes (AC-5) : `effective` et `flat_rate` → trois dates et part 1/4 ; `net_tax_rate` → 30 août et 1/2 ;
  `quarterly`, `monthly`, `half_yearly` → vide ; `statut_d_acompte` : `expected` jamais en retard, même le 1er décembre ;
  `Some((false, 1500))` après l'échéance → `overdue` et `interest_from` = échéance + 1 ; le jour de l'échéance → `open` ;
  `Some((true, 1500))` → `paid`.
- **T-5** notices (AC-7) : ordre de `NOTICE_CODES` ; non inscrit à exactement 100 000.00 → atteint ; 99 999.99 → aucune ;
  inscrit, année terminée, chiffre par les codes 99 999.99 **et** produits 99 999.99 → `BELOW_THRESHOLD` ; inscrit, année
  terminée, chiffre par les codes 0 sur des ventes non codées et produits 250 000 → **aucune** (la garde des produits) ;
  inscrit, année en cours → aucune ; inscrit sans réglage → `YEAR_NOT_SET` ; `DUE_DATE_UNCONFIRMED` absente pour une année
  `yearly` seule.
- **T-6** `delais` : pour une année et des exercices donnés, l'échéancier rend exactement `delais_de_correction(…)`
  (aucune seconde écriture du calcul).
- **T-13** chiffre d'affaires par codes (AC-6) : une vente imposable (crédit 1 000), une diminution (débit 100), une
  vente exclue au chiffre 230 (crédit 500, ignorée), une ligne `Tax` (ignorée), un achat (ignoré) → 900.
- **T-14** reçu, code sans impôt : validation `BaseDeferred` crédit 1 000 ; reclassement `BaseDeferred` débit 400 et `Base`
  crédit 400 → 1 000 (compté une fois).
- **T-14b** reçu, code imposable : validation `BaseDeferred` crédit 1 000, règlement partiel (une ligne `tax` avec
  `vat_base_amount`, aucune ligne de base) → 1 000 ; `a_des_ventes_codees` vrai pour une seule ligne `BaseDeferred`.
- **T-15** `choisir_le_chiffre` (AC-6) : ventes codées → `vat_codes` même si le chiffre est nul ; aucune vente codée et
  mouvement des produits non nul → `revenue_accounts` ; ni l'un ni l'autre → `None`.

**Base de données, `crates/kesh-db/tests/account_balances_repository.rs`** (fichier existant ou neuf, patron des
tests `#[sqlx::test(migrations = "./test-schema")]`)

- **T-20** `revenue_movement` (AC-12) : deux sociétés, produit et actif, écriture hors intervalle, débit sur un produit
  (diminue) → la somme exacte ; société sans ligne → `0`.
- **T-20b** `lignes_codees_des_roles` (AC-6) : une écriture portant des lignes `base`, `tax`, `base_deferred`,
  `tax_deferred` : `[Base, BaseDeferred]` rend les deux bases, `lignes_codees_suisses` rend **exactement** ce qu'elle rendait
  (`base` et `tax`, aucun rôle différé) ; une autre société et un code d'une autre juridiction n'y sont pas.

**API, `crates/kesh-api/tests/vat_calendar_e2e.rs`** (neuf ; horloge fixée par `KESH_TEST_INSTANT`, patron des tests
de l'Epic 35)

- **T-21** forme (AC-10) : année trimestrielle réglée, inscription, un décompte déposé en T1 (montage par les routes de
  84-3a), un brouillon en T2, aujourd'hui le 2027-09-01 → T1 `filed`, T2 `overdue` (échéance 29.08 passée, `filingInterestFrom` = 30.08.2027) avec
  `draftId`, T3 `upcoming`, T4 `upcoming` ; `filingDue` et `paymentDue` égaux ; `instalments: null` ;
  `DUE_DATE_UNCONFIRMED` présente.
- **T-22** multi-société (AC-15) : la même année dans deux sociétés, réglages différents (trimestriel / annuel) → chacune
  les siens, et le `turnover` de chacune ne compte que ses lignes.
- **T-23** année non réglée : `setting: null`, `periods: []`, `correctionDeadlines` servis (fin supposée au 31.12),
  société non inscrite au chiffre de produits ≥ 100 000 → `VAT_CALENDAR_THRESHOLD_REACHED`, `basis:
  "revenue_accounts"` ; l'année suivante non réglée non plus : chaque délai porte `periodicity_assumed: true` (et la notice
  `VAT_CALENDAR_PERIODICITY_ASSUMED`). **T-23b** : année non réglée, exercice clos au 30.06 (jour de correction le 27.12 de
  la même année) → `periodicity_assumed: true` (forcé) ; exercice au 31.12 et année suivante réglée en mensuel → le délai
  garde `periodicity_assumed: false` et la période de dépôt mensuelle de l'année suivante (rien n'est forcé ; mutation
  M-13).
- **T-24** année annuelle `net_tax_rate` → une période, échéance le dernier jour de février suivant, un acompte légal
  au 30 août, `source: "legal"`.
- **T-25** paramètres (AC-9) : sans `year`, `year` répété, `year=abc`, `year=99999` → `400` et leurs messages
  (identiques à `GET /vat-returns`, assertion sur le même texte).
- **T-26** RBAC (AC-16) : Lecteur `200`, sans session `401`, clé `read` `200` ; **R7** (AC-8) : canal MCP, aucune portée
  puis toutes les portées, `Forbidden` **avant** la validation de `year` (absent ou non numérique : sans l'exigence, `400`
  le trahirait) et **avant** toute lecture (société inexistante : sans l'exigence, `409` ou `200` le trahirait) ; contrôle positif sur une `Lecture` en lecture seule (patron `formulaire_tva_services_publics_motif`,
  `services_motif.rs`).
- **T-27** non-régression des extractions (AC-21) : `GET /vat-returns` et `GET /vat-returns/annual-reconciliation`
  rendent les mêmes refus de `year` qu'avant (tests existants verts, cités au Change Log) et la concordance les mêmes
  délais.
- **T-28** (si D-4b branché à l'étape 0) : un décompte déposé, montant confirmé, non payé, échéance passée →
  `payment.status = "overdue"`, `interestFrom` = échéance + 1 ; payé → `paid` ; un remboursement déposé → `paymentDue` =
  jour de dépôt + 60 ; montant non confirmé → `amountDue: null`, statut sur le montant calculé ; **montant utilisé nul** (confirmé à
  zéro, ou calculé nul sans confirmation) → `paymentDue: null`, `payment.status = "nothing_due"`, `interestFrom: null`, même
  échéance de remise passée (mutation M-14). Ajouté à T-28 **par 87-5a** quand elle le met à jour (87-5a AC-15 ; D-5a bis),
  non joué par 87-4 seule : une initiale `yearly` dont les acomptes payés couvrent l'impôt → reste nul → `nothing_due`, et dont
  ils excèdent l'impôt → reste négatif → `direction: refund`.
- **T-29** notices traduites : le `message` de chaque notice est la phrase de la locale **de l'installation** (une
  installation montée en `de-CH` ; patron de `crates/kesh-api/tests/i18n_e2e.rs` (32-1d) : le message égale le rendu
  `de-CH` de la clé et diffère du `fr-CH`) ; garde Rust : chaque code a sa clé `vat-return-notice-vat-calendar-*` dans les quatre catalogues.

**Vitest, `frontend/src/lib/features/vat-calendar/`**

- **T-30** `VatCalendarScreen.test.ts` : rendu des sept statuts d'échéance (texte et `data-deadline-status`), de
  `payment: null` (« — »), des quatre statuts de paiement, de la phrase d'intérêt avec la date **servie** (fixtures dont
  `interestFrom` et `filingInterestFrom` ne sont pas `paymentDue + 1` → l'écran affiche la valeur servie : mutation M-7 ;
  remboursement : phrase de l'intérêt rémunératoire), des acomptes légaux et de leur phrase, des acomptes saisis (fixture
  `source: "recorded"` d'une année `quarterly` : la section s'affiche, montants, aucune phrase des échéances légales ;
  AC-14 (5)), des notices ; liens de période et de version ; état sans réglage avec et sans le lien Administrateur ;
  **année par défaut** (AC-14 (1), C-4-6) : page sans `?year=`, horloge du test fixée au 2027-12-31 23:30 UTC (déjà le
  1er janvier 2028 à Zurich) → l'appel porte `year=2028` ; la réponse servie porte `today: "2028-03-02"` → l'écran affiche
  « au 02.03.2028 », non la date du poste (mutation M-16). Ce cas **impose `TZ=UTC`** (un fuseau où le 2027-12-31 à
  23:30 UTC est encore en 2027 : sous `Europe/Zurich`, l'année locale et celle de Zurich coïncident et la moitié « année » de M-16
  survit, quoi qu'on fasse) ; le moyen (fichier de test à part joué en processus séparés, ou affectation de `process.env.TZ` avant
  tout usage de `Date` — un worker à fils ne la prend pas en compte ; le pool par défaut de Vitest 4, `forks`, que
  `frontend/vite.config.ts` ne change pas, la prend en compte) se choisit et s'écrit au Change Log à l'étape 0, et le test
  vérifie sa propre condition pour ne pas passer à vide : sous l'horloge fixée, `new Date().getFullYear() === 2027` (condition
  exacte pour que la moitié « année » rougisse ; `getTimezoneOffset() === 0` en est une forme suffisante).
- **T-31** `vat-calendar.api.test.ts` : URL `/api/v1/vat-calendar?year=2027`, réponse typée.
- **T-32** `vat-calendar-labels.test.ts` : chaque valeur des énumérations a un libellé ; une valeur inconnue est rendue
  brute (patron `vatReturnStatusLabel`).

**E2E, `frontend/tests/e2e/vat-calendar.spec.ts`** (neuf ; montage par l'API, patron `vat-returns.spec.ts`)

- **T-40** l'entrée de menu mène à la page ; année trimestrielle avec un décompte déposé : la ligne T1 dit « Déposé » ;
  le lien de la période ouvre le décompte ; changement d'année par le sélecteur (adresse mise à jour) ; année annuelle :
  trois acomptes légaux affichés.

### Mutations prescrites (chacune jouée, rougeur relevée au Change Log, code rétabli)

- **M-1** `aujourd_hui > echeance` → `>=` dans `statut_d_echeance` → T-2.
- **M-2** `paymentDue` d'une période sans version recalculée par `p.au + Days::new(60)` au lieu de `filingDue`
  (`echeance_de_remise`) → T-1 (périodicité annuelle) et T-24.
- **M-9** l'échéancier juge un remboursement sur `filingDue` au lieu de `echeance_du_paiement` (dépôt + 60) → T-3.
- **M-10** `lignes_codees_suisses` rend aussi les rôles différés (le formulaire les compterait) → T-20b.
- **M-11** `choisir_le_chiffre` ignore `a_des_ventes_codees` (chiffre nul sur des ventes non codées) → T-15, T-5.
- **M-3** `ACOMPTES_TDFN` remplacée par `ACOMPTES_EFFECTIVE` → T-4, T-24.
- **M-4** seuil `>=` → `>` → T-5 (100 000.00 exact).
- **M-5** filtre du chiffre 230 retiré → T-13.
- **M-6** rôle `BaseDeferred` retiré de la somme → T-14.
- **M-7** l'écran calcule `interestFrom` ou `filingInterestFrom` (date d'échéance + 1) au lieu de lire la valeur servie → T-30.
- **M-8** `company_id` retiré de la requête de `revenue_movement` → T-20, T-22.
- **M-12** `not_registered` jugé sur `unavailableReason = "not_registered"` au lieu de `from = null` → T-2.
- **M-14** le montant utilisé n'est pas passé à `statut_du_paiement` (ou `nothing_due` retiré) : un décompte à payer nul reste
  `open` puis `overdue` → T-28, T-3.
- **M-13** le service force `periodicity_assumed` sur **tous** les délais d'une année sans réglage → T-23b.
- **M-15** `MONTANT_SUPPOSE_DU` mis à 0 : `statut_du_paiement` rend `nothing_due` et `filingInterestFrom` tombe à `null` → T-21.
- **M-16** l'écran tire l'année par défaut de `new Date().getFullYear()` (horloge du poste, non Zurich) ou affiche sa propre
  date du jour au lieu de `today` servi → T-30. Deux moitiés : la moitié « date du jour »
  (`today` servi non affiché) rougit sous tout fuseau ; la moitié « année » (`getFullYear()`) ne rougit que sous `TZ=UTC`, que T-30
  impose (sous `Europe/Zurich` elle survit par construction : l'exiger rouge serait inatteignable) ; le moyen retenu s'écrit au
  Change Log.

### Inventaire

L'AC ne ferme pas de classe de défauts d'écriture : la story **n'écrit rien** (aucun `INSERT`, `UPDATE`, `DELETE`).
L'inventaire utile est celui des **calculs de délai** : après la story, `grep -rn "Days::new(JOURS_DE_REMISE)\|+ 60\|Days::new(60)" crates/`
ne doit rendre que `echeance_de_remise` (`vat_annual.rs:870`) et, si TVA-4b est reprise, la branche « remboursement » de
`vat_payment::echeance_du_paiement` (`depose_le` + `JOURS_DE_REMISE`, tva4b-3 AC-21 : le seul second site, écrit) ; tout autre
site est soit l'appel d'une de ces fonctions, soit nommé au Change Log avec sa raison (relevé à l'étape 0, recompté à la fin).

### Fichiers

- Neufs : `crates/kesh-core/src/accounting/{vat_calendar.rs, vat_calendar_tests.rs}`,
  `crates/kesh-api/src/routes/vat_calendar.rs`, `crates/kesh-api/src/services/echeancier_tva.rs`,
  `crates/kesh-api/tests/vat_calendar_e2e.rs`, `frontend/src/routes/(app)/vat/calendar/{+page.svelte, +page.ts}`,
  `frontend/src/lib/features/vat-calendar/*`, `frontend/tests/e2e/vat-calendar.spec.ts`, une figure sous
  `docs/manual/fr/screenshots/`.
- Neuf seulement si TVA-4b n'est pas reprise : `crates/kesh-core/src/accounting/{vat_payment.rs, vat_payment_tests.rs}`
  (AC-1, C-0-12).
- Modifiés : `crates/kesh-core/src/accounting/mod.rs`, `crates/kesh-db/src/repositories/account_balances.rs` (+ son
  test), `crates/kesh-db/src/repositories/vat_form.rs` (+ son test), `crates/kesh-api/tests/services_motif.rs`, `crates/kesh-api/src/{lib.rs, routes/mod.rs, services/mod.rs, routes/vat_returns.rs, services/concordance_annuelle.rs}`,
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
- **D-4b — Epic TVA-4b** (préparé sur `epic/tva-4b-comptabiliser`, lu en lecture seule ; C-0-12) :
  (a) `vat_returns.payment_entry_id` (tva4b-1, migration `20261215000001_vat_return_payment.sql`) et son champ dans
  `VatReturnRecord` — l'échéancier en tire `rapproche` ; (b) `amount_due` confirmé par `PUT …/payment` (tva4b-3) ;
  (c) **une seule règle de l'échéance et du statut du paiement** : `vat_payment::echeance_du_paiement` et
  `vat_payment::statut_du_paiement` de tva4b-3 (AC-21, AC-22), dont les valeurs `open`, `paid`, `overdue`,
  `interestFrom` sont celles de `paymentStatus` qu'attend tva4b-5 (D-2 (c)). 87-4 les **appelle**, n'en définit aucune ;
  `direction` est la seule valeur ajoutée (dans `paiement_de_la_periode`, AC-4) ; `nothing_due` vient de `statut_du_paiement`
  (tva4b-3 AC-22, qui prend le montant en paramètre, C-3-19). Si 87-4 est développée
  avant tva4b-3, elle les pose **telles que tva4b-3 les spécifie** (AC-1) et tva4b-3 les reprend ; la revue du code
  d'intégration contrôle qu'il n'en existe qu'une ; (d) si TVA-4b n'est pas repris au développement de 87-4, `payment: null`
  partout, et **87-5a** branche les faits de paiement (D-5a (c)).
- **D-5a — 87-5a (fiche sœur)** : (a) la table `vat_instalments` ; (b) l'échéancier passe `instalments.source` à
  `"recorded"` quand l'année porte au moins un acompte saisi — **même hors `yearly`** ou sans réglage (87-5a AC-15) —, et
  rend alors les acomptes saisis (`instalmentId`, `amount`, `dueDate`, `status` par `statut_d_acompte` avec `saisi =
  Some((payment_entry_id posé, amount))`, AC-5) **à la place** des
  acomptes légaux, par une fonction pure de `vat_calendar` ou de son module, sans route neuve ; (c) si D-4b (d),
  les faits de paiement des périodes ; (d) réemploie `ACOMPTES_*`, `PART_D_ACOMPTE_*`, `MINIMUM_D_ACOMPTE_*`
  (aucune seconde définition des dates ni des minimums).
- **D-5a bis — 87-5a AC-10** : `ResumeDuDepot.computed_amount_due` devient le reste à payer de la version initiale `yearly`
  (acomptes payés imputés) ; 87-4 lit ce champ tel quel pour l'échéance, le statut et `computedAmountDue` (AC-2, AC-4, C-4-21) ;
  si 87-5a n'est pas livrée, c'est l'impôt calculé entier et rien ne change à 87-4.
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
- **C-4-2** — **Échéance de remise : `echeance_de_remise` ; échéance de paiement d'un décompte déposé :
  `vat_payment::echeance_du_paiement`** (C-0-12, tva4b-3) : art. 71 et 86 al. 1 donnent le même délai pour un impôt dû, mais
  un remboursement court depuis le dépôt. Aucune fonction de paiement propre à 87-4. Si l'usage « date arrondie » se
  confirme (C-0-8), un seul site change (`echeance_de_remise`). *(Revue P1 : la rédaction d'origine écrivait une seconde
  `echeance_de_paiement`.)*
- **C-4-3** — **Statut `overdue` avant `draft`** : un brouillon commencé ne rend pas un délai passé moins passé ;
  `draftId` reste servi pour le lien. Alternative : `draft` prioritaire (masquerait le retard).
- **C-4-4** — **Année sans réglage** : `200` et non `409` (comme `GET /vat-returns`) ; délais de correction calculés en
  périodicité trimestrielle supposée et marqués `periodicity_assumed` quand la périodicité de leur période de dépôt est
  supposée (C-4-15). Motif : l'échéancier sert aussi à voir qu'une
  année n'est pas réglée, et à l'avertissement du seuil d'une société non inscrite.
- **C-4-5** — **Chiffre d'affaires du seuil** : par les codes de vente (rôles `Base` et `BaseDeferred`, hors chiffre
  230) **dès qu'une vente codée existe dans l'année** ; par le mouvement des comptes de produits sinon (AC-6, C-4-13). Approximation
  écrite partout (al. 2bis : prestations non exclues, hors TVA, convenu). Alternative : comptes de produits partout
  (ignorerait les codes que l'Epic 81 a posés pour cela).
- **C-4-6** — **La date du jour est celle du serveur** (`today` servi), l'écran ne la calcule pas : statut et date
  affichés ne divergent jamais (fuseau, horloge du poste). Seule l'**année par défaut** de l'écran, quand l'adresse n'en porte
  pas, vient de `todayInZurich()` (la route exige `year`, AC-9 ; une lecture de plus pour la connaître n'apporterait rien :
  seul le 31 décembre ou le 1er janvier peut la décaler, et le sélecteur la corrige) — *reprise de 87-5b P1*.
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
- **C-4-12** — **Statut `not_registered`** pour une période sans aucun jour inscrit (bornes assujetties absentes,
  `from = null`, quel que soit le motif servi — le motif `not_registered` ne paraît qu'en méthode effective et convenu ;
  aucune échéance n'y court), plutôt que de l'omettre : la liste des périodes reste celle de
  `GET /vat-returns`. Les périodes indisponibles pour un autre motif (méthode ou mode non encore servis) gardent leurs
  échéances.
- **C-4-13** — **Base du chiffre d'affaires** : `vat_codes` dès qu'une vente codée existe dans l'année, `revenue_accounts`
  sinon (et non selon l'inscription) ; le message « sous le seuil » exige en plus que le mouvement des produits soit lui
  aussi sous le seuil. Motif : des livres d'avant le codage ne doivent pas annoncer une baisse sur un chiffre nul.
- **C-4-14** — **Lecture des bases différées** : `lignes_codees_suisses` reste ce qu'elle est (le formulaire ne lit aucun
  rôle différé) ; la requête s'extrait dans `lignes_codees_des_roles`, que l'échéancier appelle avec `[Base, BaseDeferred]`.
- **C-4-15** — **Périodicité supposée** : le service marque `periodicity_assumed` sur les délais d'une année sans réglage
  dont la période de dépôt tombe dans cette année, que le calcul de 84-5 ne marque pas ; un délai dont la période de dépôt
  est dans une année suivante réglée garde `false` (sa périodicité est connue). *(Revue P2 : la P1 forçait tous les délais.)*
- **C-4-19** — **Faits de paiement lus sur l'enregistrement** (`VatReturnRecord` par `list_by_year_on`) : périodicité,
  bornes et `payment_entry_id` de la version courante, sans ajouter de champ à `ResumeDuDepot` (contrat de
  `GET /vat-returns` inchangé). Alternative : ajouter `paymentEntryId` à la liste (changement de contrat hors périmètre).
- **C-4-16** — **Contrat des services** : exigence nommée `EXIGENCE_LIRE_ECHEANCIER` (`Consultation`, `portee_mcp: None`),
  handler au registre `HANDLERS_MIGRES`, tests de refus et de contrôle positif (R1 à R8). La validation de `year` vit dans
  le service, après l'exigence (R6, R7) : le service reçoit les paramètres bruts (*revue P3 : la P2 l'avait laissée au handler*).
- **C-4-20** — **`MONTANT_SUPPOSE_DU`** (1, constante nommée de `vat_calendar`) : `statut_du_paiement` prend un montant
  (tva4b-3 AC-22) ; pour une remise manquée, Kesh n'a pas de montant à lui donner, et seul le signe y compte. Une constante
  nommée plutôt qu'un `1` à l'appel de `filingInterestFrom` ; aucune seconde règle du retard. Alternative : calculer le
  lendemain de l'échéance dans l'échéancier (second site de la règle). *(Revue P4 : la signature de la P1 omettait le montant.)*
  Un **acompte saisi**, lui, passe son propre montant (`statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>, …)`, AC-5),
  comme l'attend 87-5a (AC-7, AC-15, D-4 (a) : « le montant de l'acompte ») ; un acompte légal n'appelle pas
  `statut_du_paiement` (`expected`). *(Revue P5 : la P4 passait la constante pour l'acompte aussi, contre 87-5a.)*
- **C-4-21** — **`computedAmountDue` servi tel quel** : après 87-5a, `ResumeDuDepot.computed_amount_due` est le reste à payer de
  l'initiale `yearly` ; l'échéancier y juge l'échéance et le statut sans recalcul (un seul site du reste, 87-5a AC-10).
  *(Reprise croisée de 87-5a P1.)*
- **C-4-17** — **Date de départ de l'intérêt d'une remise manquée** servie par le serveur (`filingInterestFrom`) : l'écran
  ne calcule aucune date.
- **C-4-18** — **Seuil réemployé** : `SEUIL_LIBERATION` de 81-3, aucun second seuil ; les seuils des organisations sans but
  lucratif ne sont pas servis (angle mort écrit).

### Questions produit

- **Q-4-1** — **Date arrondie** (« 30.11 » plutôt que 29.11 pour le T3) : tranché « fin + 60 jours » (la loi), signalé
  par une notice (C-4-11), comme le dit C-0-8. À confirmer par le décideur TVA.
- **Q-4-2** — **Remboursement en retard** : `interestFrom` dit alors depuis quand l'AFC doit l'intérêt rémunératoire
  (art. 88 al. 4 : dès le 61e jour **suivant la réception du décompte**, soit le lendemain de `depose_le` + 60 jours, et non
  de la fin de période + 60), phrase propre à l'écran ; aligné sur Q-3-5 de tva4b-3 et Q-5-3 de tva4b-5. À confirmer.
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
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : 0 CRITICAL, 1 HIGH, 7 MEDIUM, 8 LOW avant remédiation ;
  tous issus de la fiche d'origine (aucun recyclage : première passe). Statut laissé `drafted` (findings au-dessus de LOW).
  Remédié : **H1** C-0-12 appliqué — AC-1, AC-2, AC-4, AC-5, Contexte, D-4b, C-4-2, Q-4-2 : plus de seconde
  `echeance_de_paiement` ni `statut_de_paiement`, appel de `vat_payment::{echeance_du_paiement, statut_du_paiement}`
  (tva4b-3), échéance d'un remboursement = dépôt + 60 jours (et non fin de période + 60), statut `not_set` retiré,
  `nothing_due` et `direction` ajoutés par une composition pure, `JOURS_AVANT_L_INTERET` retiré ; **M1** `SEUIL_DE_LIBERATION`
  → `SEUIL_LIBERATION` existant (`vat_settings.rs:272`, C-4-18) ; **M2** `lignes_codees_suisses` ne lit que `Base` et `Tax` :
  extraction de `lignes_codees_des_roles`, AC-6, AC-11, T-14b, T-20b, M-10 (C-4-14) ; **M3** `not_registered` réservé au seul
  motif `not_registered` (méthode et mode non servis gardent leurs échéances), AC-3, AC-10, T-2 (C-4-12) ; **M4**
  `periodicity_assumed` forcé pour une année sans réglage (AC-11 étape 3, T-23, C-4-15) ; **M5** contrat des services R1 à R8 :
  `EXIGENCE_LIRE_ECHEANCIER`, `HANDLERS_MIGRES`, test de refus MCP (AC-8, T-26, C-4-16) ; **M6** base du chiffre d'affaires
  (`choisir_le_chiffre`, garde des produits de `BELOW_THRESHOLD`, `registered` défini, AC-6, AC-7, T-5, T-15, C-4-13) ; **M7**
  `filingInterestFrom` servi pour une remise manquée (AC-10, AC-14, T-30, C-4-17). LOW : clés des notices
  `vat-return-notice-vat-calendar-*` (fabrique réemployée, AC-10, AC-17) ; échéance du T2 2027 recomptée (29.08, non
  30.08) ; `codes` en `HashMap` ; références de lignes (`LigneCodeeLue :421`, `vat_annual.rs:870`) ; « une connexion »
  précisé (AC-11) ; `FaitsDeLEcheancier` défini ; inventaire des délais nommant le site de remboursement de tva4b-3 ;
  angles morts du seuil écrits (organisations sans but lucratif, chiffre 280). Propagation : valeurs `echeance_de_paiement`,
  `not_set`, `SEUIL_DE_LIBERATION`, `JOURS_AVANT`, `30.08`, `vat-calendar-notice`, `cinq statuts` regrepées sur la fiche
  entière.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, lentille : la remédiation de la P1) : 0 CRITICAL, 0 HIGH,
  4 MEDIUM, 3 LOW avant remédiation. Deux MEDIUM viennent de la remédiation P1 (recyclage), deux de la fiche d'origine.
  Statut laissé `drafted`. Remédié : **M1** (recyclage de M3 P1) `not_registered` jugé sur le motif servi, alors que
  `motif_d_indisponibilite` (`vat_form.rs:398-412`) juge méthode et mode avant l'inscription : une période sans inscription
  d'une année TDFN ou en reçu serait sortie `overdue` ; jugé désormais sur `from = null` (bornes assujetties absentes),
  paramètre `inscrite` de `statut_d_echeance` (AC-3, AC-10, T-2, M-12, C-4-12) ; **M2** (recyclage de M4 P1) `periodicity_assumed`
  forcé sur tous les délais d'une année sans réglage signalait comme supposée la périodicité réglée de l'année suivante
  (`delai_de`, `vat_annual.rs:927-945`) ; forcé seulement quand la période de dépôt tombe dans l'année (AC-7, AC-11 étape 3,
  T-23, T-23b, M-13, C-4-4, C-4-15) ; **M3** (origine) `rapproche` et la périodicité tirés de `ResumeDuDepot`, qui ne porte ni
  `payment_entry_id` ni `periodicity` : lus sur `VatReturnRecord` par `vat_returns::list_by_year_on` (`vat_returns.rs:726`),
  liste inchangée (AC-2, AC-11 étape 5, C-4-19) ; **M4** (origine) notices « dans la langue de l'utilisateur » : la traduction
  est celle de l'installation (`errors.rs:94`, C-4a-17) ; AC-10 et T-29 corrigés. LOW : `HANDLERS_MIGRES` à `:2843` ; R6
  (l'année analysée par le handler, comme `list_vat_returns`) au lieu de « avant la validation de l'année » ; `paymentDue: null`
  pour un montant nul et `Paiement.due` servi une seule fois (AC-2). Propagation : valeurs `unavailableReason =
  "not_registered"`, `langue de l'utilisateur`, `locale de l'utilisateur`, `tous les délais`, `2840`, `avant la validation`
  regrepées sur la fiche entière (restes légitimes : M-12, motifs de C-4-15 et de l'étape 3).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, lentille : la remédiation de la P2) : 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 3 LOW avant remédiation. Les deux MEDIUM sont des recyclages de la P2 ou un résidu de la P1 qu'elle n'a pas relevé.
  Statut laissé `drafted` (MEDIUM remédiés, passe suivante requise). Remédié : **M1** (résidu de M3 P1, non relevé par la P2)
  T-2 disait encore « `not_registered` pour le seul motif `not_registered` », contraire à AC-3 et à M-12 : réécrit sur
  `from = null` quel que soit le motif ; **M2** (recyclage de L2 P2) la P2 avait laissé la validation de `year` au handler,
  contraire à R6 (« la validation de la demande vit dans le service ») et à R7 (refus de l'exigence avant la validation et
  avant la lecture) : AC-8 (service `echeancier(acces, lecture, paires)`, `exiger` puis `annee_unique`), T-26, C-4-16 ;
  **L1** `migration 20261214000001` de D-4b remplacée par `20261215000001_vat_return_payment.sql` (`tva4b-1`, ligne 46 et
  AC-4 ; la branche `epic/tva-4b-comptabiliser` la cite sous ce nom) ; **L2** `periodicity` de `VatReturnRecord` est un
  `String` de l'entité (AC-11 étape 5) ; **L3** T-29 pointait un « patron des tests des notices de 84-4a et 84-5 » non localisé :
  remplacé par `crates/kesh-api/tests/i18n_e2e.rs` (32-1d), vérifié. Vérifié sans finding : M2 (`delai_de`,
  `vat_annual.rs:927-945`, la condition « année de dépôt = année » équivaut à `jour.year() == year`) ; M3 (`list_by_year_on`,
  `vat_returns.rs:726`, champs `period_start`, `period_end`, `periodicity`, `payment_entry_id` d'après tva4b-1 AC-4 ; `ResumeDuDepot`
  sans `periodicity` ni `payment_entry_id`) ; M4 (`errors.rs` `I18N` initialisée à `config.locale`, `main.rs:360`) ; M1 (`motif_d_indisponibilite`,
  `vat_form.rs:398-412`, ordre méthode → mode → inscription) ; `HANDLERS_MIGRES` à `services_motif.rs:2843` ; propagation des
  valeurs P2 regrepée sur la fiche (restes légitimes : M-12, C-4-12, C-4-15, étape 3).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, lentille : la remédiation de la P3 et les reprises croisées) :
  0 CRITICAL, 0 HIGH, 5 MEDIUM, 2 LOW avant remédiation. Statut laissé `drafted` (MEDIUM remédiés, passe suivante requise). Les
  remédiations de la P3 (T-2 sur `from = null`, service `echeancier(acces, lecture, paires)`, R6/R7, T-26, nom de migration
  `20261215000001`) sont justes au code et à la fiche ; deux MEDIUM sont des résidus de remédiations passées, trois des reprises
  croisées jamais appliquées. Remédié : **M1** (recyclage de H1 P1) `statut_du_paiement` écrit à trois arguments alors que
  tva4b-3 AC-22 le fait à quatre (`rapproche, montant, echeance, aujourd_hui`) et rend lui-même `nothing_due` : Contexte, AC-4
  (87-4 n'ajoute plus que `direction`), AC-5, AC-10 (`filingInterestFrom`), D-4b, constante `MONTANT_SUPPOSE_DU`, C-4-20, M-14 ;
  **M2** (recyclage de M2 P3) AC-11 portait encore `echeancier(acces, lecture, year)` : alignée sur AC-8 (`paires`, `year =
  annee_unique(paires)?` après l'exigence ; `annee_unique` finit par `annee_du_chemin`) ; **M3** (origine ; reprise de 87-5b P1)
  l'écran sans `year` prenait l'année de `today`, servi par une route qui exige `year` : année par défaut de `todayInZurich()`,
  statuts et date toujours servis (Contexte, AC-14 (1), C-4-6) ; **M4** (origine ; reprise de 87-5a P1) `instalments` servi dès
  qu'un acompte est saisi, même hors `yearly` ou sans réglage (AC-10, AC-14 (5)) ; **M5** (origine ; reprise de 87-5a P1)
  `computed_amount_due` devient le reste à payer de l'initiale `yearly` : AC-2, AC-4, D-5a bis, C-4-21. LOW : T-28 gagne
  `nothing_due` et le reste à payer (reprise) ; règle d'interface écrite (AC-14 (7) : écran en lecture seule, aucun formulaire ni
  dialogue). Propagation : valeurs `statut_du_paiement(`, `nothing_due`, `todayInZurich`, `(acces, lecture, year`, `instalments`
  regrepées sur la fiche entière (restes légitimes : historique des Change Log P1 à P3).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A, lentille : la remédiation de la P4) : 0 CRITICAL, 0 HIGH,
  3 MEDIUM, 4 LOW avant remédiation. Statut laissé `drafted` (MEDIUM remédiés, passe suivante requise). Remédiations de la P4
  justes au code et aux fiches : `statut_du_paiement` à quatre arguments et `nothing_due` rendu par tva4b-3 (tva4b-3 AC-22,
  `tva4b-3-reference-rf-montant-serveur.md:345`), AC-11 sur `paires`, `todayInZurich` (`local-date.ts:37`), `instalments` hors
  `yearly` (87-5a AC-15), `computed_amount_due` reste à payer (87-5a AC-10, tableau des sites). Remédié : **M1** (recyclage de
  M1 P4) `statut_d_acompte` passait `MONTANT_SUPPOSE_DU` pour un acompte saisi, alors que 87-5a (AC-7, AC-15, D-4 (a)) lui
  fournit le montant de l'acompte ; la table des constantes et C-4-20 disaient aussi « acompte légal » (qui n'appelle pas
  `statut_du_paiement`) et « trois appels » (un seul) : signature `statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>,
  aujourd_hui)` (AC-5, T-4, D-5a (b)), constante réservée à `filingInterestFrom` (table, C-4-20) ; **M2** (origine, survivant
  des P1 à P4) l'exemple JSON de l'AC-10 servait des acomptes légaux pour une année `quarterly`, contre la règle de la même
  AC : `instalments: null` dans l'exemple, la forme `legal` donnée sous la règle ; **M3** (recyclage de M3 P4) l'année par
  défaut tirée de `todayInZurich()` n'avait aucun test : T-30 (passage d'année à Zurich, `today` servi affiché), M-16. LOW :
  D-5a (b) gagne « même hors `yearly` » ; la clause « après 87-5a » de T-28 dite jouée par 87-5a ; T-30 gagne les acomptes
  saisis d'une année `quarterly` ; M-15 (`MONTANT_SUPPOSE_DU` à 0 → T-21) ; indentation de l'AC-2. Propagation : valeurs
  `MONTANT_SUPPOSE_DU`, `paid: Option<bool>`, `Some(rapproche)`, `trois appels`, `acompte légal ou saisi`, `"instalments": {`
  regrepées sur la fiche entière (aucun reste hors Change Log).
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C, lentille : la remédiation de la P5) : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 0 LOW avant remédiation. Le MEDIUM est un recyclage de la P5 (M-16 et T-30, écrits par la remédiation). Remédiations
  de la P5 contrôlées : `statut_d_acompte(due_date, saisi, aujourd_hui)` juste au code (`statut_du_paiement`, `open`/`paid`/`overdue`,
  `chk_vat_instalments_amount` de 87-5a AC-1, l. 139 de `87-5a-acomptes-serveur.md`) et cohérent avec AC-5, T-4, D-5a (b), C-4-20 ;
  `MONTANT_SUPPOSE_DU` réservé à `filingInterestFrom` (table, AC-10, M-15, C-4-20) ; exemple JSON de l'AC-10 (`instalments: null`
  en `quarterly`, règle de la même AC et T-21) ; T-30 (passage d'année à Zurich : 2027-12-31 23:30 UTC = 1er janvier 2028 00:30 à
  Zurich, exact ; `todayInZurich` existe, `local-date.ts:37`) ; M-15 (T-21 rougit à `filingInterestFrom` absent) ; la clause « après
  87-5a » de T-28 et D-5a (b) « même hors `yearly` » sont justes. **M1** (recyclage de la P5, M-16 et T-30) : la moitié « année »
  de M-16 ne rougit que sous un fuseau de l'exécution autre que Zurich ; une mutation qui survit sur le poste de développement
  (Zurich) n'est pas une mutation jouée. Remédié : T-30 impose son fuseau (choix écrit au Change Log à l'étape 0) et M-16 se joue
  sous `TZ=Europe/Zurich` et sous `TZ=UTC`, rouge sous les deux. Propagation : `TZ=UTC`, `getFullYear`, `M-16` regrepés sur la fiche
  entière (aucun autre reste). Statut laissé `drafted` : la passe a rendu un MEDIUM (remédié ; passe suivante requise).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B, lentille : la remédiation de la P6) : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  0 LOW avant remédiation. Le MEDIUM est un recyclage de la P6 (M-16 et T-30). **M1** : la P6 exigeait M-16 « rouge sous
  `TZ=Europe/Zurich` et sous `TZ=UTC` », or sous Zurich `new Date().getFullYear()` rend 2028 à 2027-12-31 23:30 UTC (00:30 le
  2028-01-01 à Zurich), comme `todayInZurich` : la moitié « année » survit par construction, l'exigence était inatteignable.
  Remédié : T-30 impose `TZ=UTC` et vérifie son propre fuseau (pas de passage à vide), M-16 sépare ses deux moitiés (date servie :
  tout fuseau ; année : `TZ=UTC` seulement) ; le moyen d'imposer le fuseau (worker à fils ignorant `process.env.TZ`) est renvoyé à
  l'étape 0 du développement. Contrôlé sans finding : la remédiation P6 pour le reste, `todayInZurich` (`local-date.ts:37`), l'absence
  de `TZ` dans `frontend/vite.config.ts`, aucun `%` ni formulaire (décisions du 2026-12-10 sans objet), reprises croisées
  de 87-4 (signature `statut_d_acompte`, `nothing_due`, `instalments` hors `yearly`) déjà appliquées. Propagation : `TZ=`, `getFullYear`,
  `M-16`, `rouge sous` regrepés sur la fiche entière. Statut laissé `drafted` : la passe a rendu un MEDIUM.
- 2026-12-10 — **Validation P8** (passe ciblée (P8), modèle A, lentille : la remédiation de la P7) : 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  2 LOW avant remédiation. Contrôlé sans finding : T-30 sous `TZ=UTC` (à 2027-12-31 23:30 UTC, `getFullYear()` rend 2027 sous UTC,
  2028 à Zurich : la moitié « année » de M-16 rougit ; la moitié « date du jour » rougit sous tout fuseau, `today` servi
  2028-03-02 différant de la date du poste) ; M-16 en deux moitiés, cohérente avec T-30, C-4-6 et AC-14 (1) ; `todayInZurich`
  (`frontend/src/lib/shared/utils/local-date.ts`, fuseau `Europe/Zurich` explicite) ; reprises croisées de 87-4 déjà appliquées ;
  aucun taux en `%`, écran sans formulaire (AC-14 (7)). **L1** : la parenthèse « un worker à fils ne la prend pas en compte »
  pouvait se lire comme visant la configuration du dépôt ; or le pool par défaut de Vitest 4 est `forks` (« resolved.pool ??=
  "forks" » dans la distribution 4.1.12) et `frontend/vite.config.ts` ne fixe pas `pool` : précisé dans T-30. **L2** : la
  vérification `new Date(…).getTimezoneOffset() === 0` laissait l'instant en blanc ; la condition exacte est, sous l'horloge
  fixée, `new Date().getFullYear() === 2027` (le décalage nul en reste une forme suffisante) : T-30 l'écrit. Propagation :
  `getTimezoneOffset`, `worker à fils`, `forks` regrepés sur la fiche entière (l'entrée P7 du Change Log, relevé daté, laissée
  telle quelle). Aucun MEDIUM : statut passé à `ready-for-dev`.
