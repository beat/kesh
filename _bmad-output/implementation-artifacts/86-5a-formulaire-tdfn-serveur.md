# Story 86-5a — Formulaire, XML et dépôt TDFN, côté serveur

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête e839c4990 ; le code de `crates/`, `frontend/` et `docs/` y est celui de 75f6a73c5 : Epics 81, 82, la partie
« gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b, l'Epic 84 de 84-1 à 84-5). Fiches sœurs lues : 86-1, 86-2, 86-3, 86-6,
86-7, 86-8 ; 86-4 et 86-5b n'existaient pas (depuis : 86-1 se découpe en 86-1a et 86-1b, 86-4 en 86-4a et 86-4b, ex-86-7
et ex-86-8 sortent de l'epic — C-0-16, C-0-17 ; les renvois ci-dessous visent la partie qui livre). Ce que cette story attend de chacune est à la section « Dépendances » et se
recontrôle à la validation et à l'étape 0 (T0). Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti qui décompte selon la méthode des taux de la dette fiscale nette (TDFN)**,
je veux que Kesh calcule le **formulaire de décompte TDFN** depuis mes lignes codées — chiffre 200 TVA comprise,
déductions, **un chiffre par activité** (chiffre d'affaires TVA comprise × taux net de l'année), impôt sur les
acquisitions, corrections 415, 500/510 —, en contrôle la concordance, en écrive le **XML `simpleTaxRateMethod`** et le
fasse **déposer, rouvrir, rectifier et concorder** comme en méthode effective,
afin de remettre à l'AFC un décompte qui se reproduit depuis mes livres, et que le taux net d'une année déjà déclarée
ne change plus en silence.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-5a** du découpage du kickoff (C-0-5).
  Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, ligne 86-5a.
- **Serveur seul** ; l'écran, le PDF et le CSV du formulaire TDFN sont la 86-5b.
- **Aucune migration** (celle de l'epic est 86-1a ; `vat_returns.method` admet déjà `net_tax_rate`, Epic 84). Les
  migrations connues d'autres epics (`20261215000001`, Epic 84 bis ; `20261216000001`, Epic 87) ne touchent rien de ce
  que cette story lit ; `20261218000001` (86-1a) reste la dernière de la branche de l'epic.
- **Contrat de l'API** : ⚠️ trois changements (`b`) — formulaire, concordance, XML, concordance annuelle et dépôts
  servis pour une année en TDFN (`200` au lieu de `409 VAT_FORM_UNAVAILABLE` / `method_not_served`), export PDF/CSV
  compris (mise en page effective jusqu'à 86-5b, C-5a-11) ; réponse du formulaire augmentée (chiffres par activité,
  champs des contributions et des avertissements ; `method` y est déjà, `vat_form.rs:812-813`) ; `409
  VAT_NET_RATE_FROZEN` sur les écritures des taux nets.
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 3.1, « En TDFN et en taux forfaitaire »** (`simpleTaxRateMethod`, depuis 2025) : « 200 est le chiffre
  d'affaires **TVA comprise** (eCH-0217, ch. 3.2). Les chiffres par activité donnent la base TVA comprise × le taux net
  de l'année. Viennent ensuite 415 (corrections) et 500. *La liste exacte des chiffres TDFN depuis 2025 est à
  confirmer* (`droit-tva.md` § 11.5). » Les autres règles du § 3.1 valent : chaque chiffre est une somme de lignes
  codées datées de la période ; 500/510 arrondis aux 5 centimes en faveur de l'assujetti si `round_payable_to_5ct` ;
  rapports intermédiaires « provisoire ».
- **Conception § 1.4** : « la ligne de vente porte un code d'activité, en rôle `base`, pour le montant **TVA
  comprise**. Elle n'a **aucune ligne de TVA**. L'impôt se calcule au décompte et s'écrit une fois, à la
  comptabilisation (§ 6.3). » `vat_net_rates` donne « le taux net de l'année, tel que l'AFC l'a accordé ».
- **Conception § 3.2** (concordance) : elle compare « l'impôt du formulaire au **mouvement complet** des comptes de TVA
  due et d'impôt préalable », sans jointure aux documents, et liste chaque écart ligne à ligne. *En TDFN, aucun compte
  de TVA ne bouge pendant la période* : cette fiche définit ce que la concordance compare (§ « Le modèle », point 6).
- **Conception § 4** : rectificatif (`typeOfSubmission = 2`) et concordance annuelle (`= 3`, seul le delta) ; « ce qui
  distingue un ajustement d'une erreur, c'est la date de l'écriture ».
- **Conception § 5** : `simpleTaxRateMethod` par `activityId` (TDFN et taux forfaitaires dès 2025) ;
  `netTaxRateMethod` et `flatTaxRateMethod` (périodes jusqu'au 31.12.2024) hors périmètre ; arrondi à deux décimales,
  sans arrondi intermédiaire ; 5 centimes seulement pour 500/510.
- **Conception § 6.1** : un décompte déposé fige ses lignes ; « les taux dont la validité couvre une ligne comptée ne
  se modifient plus » — en TDFN, le taux net de l'année (`409 VAT_NET_RATE_FROZEN`, noms partagés).
- **Droit** (`droit-tva.md` § 1, 1.2, 9.1, 9.2, 9.3) : TDFN = contre-prestations imposables **TVA comprise** × taux
  autorisé, impôt préalable non déduit (art. 37 LTVA) ; eCH-0217 ch. 3.2 : « les montants des chiffres d'affaires
  doivent toujours être indiqués bruts pour la méthode des taux de la dette fiscale » ; éléments de la méthode simple :
  `suppliesPerTaxRate` par activité, `acquisitionTax`, `inputTaxCorrections` (415), `payableTax` ; TVA-0003 : semestre
  ou année en TDFN ; TVA-0005 : 299 = somme des chiffres d'affaires par taux (ici par activité). **§ 11.5** : les
  chiffres du formulaire TDFN depuis 2025 sont **à confirmer** (formulaires 550 et 0550 introuvables).
- **Registre de l'epic** : C-0-6 (constantes de droit dans `kesh_vat::droit`, un seul endroit, `kesh-core` les lit) ;
  C-0-11 (ordre des contrôles de service : méthode, mode, inscription ; TDFN + reçu reste `consideration_not_served`) ;
  **Q-0-2** (diminutions en TDFN : codées avec le code d'activité de la vente, au débit ; comptées au 235 et déduites du
  chiffre de l'activité ; **constante nommée de 86-5a**, à confirmer).
- **Consignes de l'epic** : ne pas refaire les Epics 81 à 84 ; générique (aucun nom de code du jeu suisse en dur ;
  genre, chiffre, activité, catégorie, juridiction) ; signaler, jamais bloquer, sauf certitude ; filtre `CH` en TDFN
  (addendum du 2026-12-05) ; aucune ligne perdue en silence.

## Contexte au code (relevé à e839c4990)

### État du code lu — ce qui existe et que la story **ne refait pas**

| Besoin | Où c'est fait (lignes lues) | Ce que la story fait |
|---|---|---|
| Refus du formulaire hors effective | `crates/kesh-core/src/accounting/vat_form.rs:398-412` `motif_d_indisponibilite` : `method != Effective` → `MethodNotServed`, puis `consideration`, puis inscription | lève le refus pour `NetTaxRate` **dans ce seul site** ; `FlatRate` le garde (86-6) |
| Calcul effectif, pur | `vat_form.rs:949` `calculer_formulaire` (boucle `:972-1047`, figures `:1060-1074`, solde `:1049-1057`) ; `contributions_de_ligne` `:1660` ; `contributions_de_vente` `:1453` ; `effet_sur_les_totaux` `:542` ; `prealable` `:189` | **un seul calcul** : la boucle, les filtres (rôle différé, période, juridiction, inscription) et l'assemblage restent ; une branche par méthode pour les contributions et les totaux |
| Liste fermée des avertissements | `vat_form.rs:557-653` (`ALL` de neuf, `est_bloquant` `:637`, seule écriture du caractère bloquant) | trois variantes neuves (AC-B9) |
| Lignes sans contribution admise | `vat_form.rs:726` `SANS_CONTRIBUTION_ADMISE` = (base, achat), (base, correction) | inchangée en effective ; la TDFN a sa propre table (AC-B3) |
| Chiffres du formulaire | `vat_form.rs:109` `CHIFFRES_DU_FORMULAIRE` (19) ; chiffres datés 3xx/38x : `vat_chiffres.rs:29-46` | `chiffres_de_la_methode` (AC-B2) ; liste TDFN lue de `kesh_vat::droit` |
| Ligne de TVA refusée en TDFN | `vat_lines.rs:551-558`, rang 5 (`TaxLineNotAllowed`) ; rang 4 `:548` (code non valide pour la méthode) | **rien** ; le formulaire ne suppose pas ces refus (une année peut changer de méthode : AC-B3) |
| Avertissement base × taux hors effective | `vat_lines.rs:608` `avertissements_du_groupe`, rien hors effective (`:630-636`) | **rien** : la concordance TDFN n'a donc aucun écart base × taux (AC-C3) |
| Lecture des lignes et des codes | `crates/kesh-db/src/repositories/vat_form.rs:59` `lignes_codees_suisses`, `:171` `codes_des_lignes` (qui construit chaque code par `vat_lines::code_du_formulaire`, `crates/kesh-db/src/repositories/vat_lines.rs:87`, seule construction de `CodeDuFormulaire` hors des tests) | `code_du_formulaire` recopie `VatCode::activity_id` (86-1a) ; lecture neuve des activités et taux nets (AC-G2) |
| Boucle du calcul | `vat_form.rs:1022-1043` : toute contribution portant un taux va à `acquisitions` ou à `ventes` (d'où `supplies_per_rate`) ; `tax_due`/`input_tax` s'y cumulent par `effet_sur_les_totaux` | en TDFN, une contribution d'activité va aux activités, jamais à `ventes` ; les totaux viennent de `totaux_simples`, non du cumul (AC-B5, AC-B6) |
| Brouillon périmé | `services/depots_tva.rs:452` `ecarts` (`:471-488`, `EcartParTaux` `:211-222`, `category: String`), `pour_audit_commun` `:331` | écarts par activité (AC-D7) |
| Service du formulaire | `crates/kesh-api/src/services/formulaire_tva.rs:113` `formulaire_tva_et_entree_sur`, `:146` `entree_de_la_periode_sur`, `:75` `refus_du_motif` | `entree_de_la_periode_sur` lit activités et taux nets ; rien d'autre |
| Concordance | `crates/kesh-core/src/accounting/vat_concordance.rs:607` `concorder` ; `VueFormulaire::effet` `:394-401` ; `mouvement` `:414` ; `classer` `:461` ; `ecarts_base_fois_taux` `:514` ; service `services/concordance_tva.rs:33` | l'effet lu devient `effet_sur_les_comptes` ; réponse augmentée (AC-C1 à AC-C4) |
| Crate XML | `crates/kesh-vat/src/model.rs:218` `SimpleTaxRateMethod` (`variant`, `supplies_per_activity`, `acquisition_tax`, `input_tax_corrections`), `:240` `ActivityTurnover`, `:256` `ActivityId::parse` ; `tax.rs:210` `exact_tax` (simple : `+ 3xx + 38x + 415`) ; `checks.rs:55` `SIMPLE_METHOD_FIRST_DAY`, `:62` `PERIOD_MONTHS_NET_TAX_RATE`, TVA-0005 `:372-405`, codes techniques `:461-499` | **rien dans la crate** (prête) ; un module `droit.rs` neuf (86-1a) reçoit les constantes de cette story |
| Conversion formulaire → XML | `crates/kesh-api/src/services/vat_xml.rs:594` `vers_vat_return` (écrit toujours `ReportingMethod::Effective`, `:718`) ; table chiffre ↔ élément `:148` ; `produire_xml` `:1012` (refus d'un formulaire non déposable, crate, comparaison des 500) | `vers_vat_return` construit la méthode simple pour une année `net_tax_rate` (AC-E1) |
| Instantané d'un dépôt | `crates/kesh-core/src/accounting/vat_returns.rs:555` `InstantaneDecompte` (format 1, champs additifs `#[serde(default)]` admis, doc `:548-554`), `:602` `LigneInstantanee`, `:735` `lignes_de`, `:840` `instantane_du_formulaire`, `:1023` `formulaire_de_l_instantane`, `:1183` `DeltaDecompte`, `:1262` `delta_entre_instantanes` | champs additifs (activités), delta par activité (AC-D1 à AC-D4) |
| Concordance annuelle | `crates/kesh-core/src/accounting/vat_annual.rs:412` `somme_des_instantanes` (itère `CHIFFRES_DU_FORMULAIRE` `:422`), `:346` `sommer_par_taux`, `:519` `chiffres_compares`, `:604` `instantane_de_la_concordance`, `:574` `par_taux_du_delta`, `:1077` `est_sans_difference` ; service `services/concordance_annuelle.rs:153` (motif), `:917` (JSON) | activités sommées et comparées ; chiffres par méthode (AC-D5) |
| Dépôts, réouverture, rectificatif | `services/depots_tva.rs` (création par `formulaire_tva_et_entree_sur` puis `instantane_du_formulaire` ; XML par `produire_xml` ; réglage changé → `settings_changed` `:1369-1382`) ; détail `:742`, `:868` | aucune règle neuve ; le détail rend les activités (AC-D6) |
| Gel des taux légaux | `crates/kesh-db/src/repositories/vat_rates.rs:654` `refuser_si_ligne_comptee` ; `repositories/vat_returns.rs:1103` `counted_line_in_rate_range_in_tx` (statut `filed` seul, `LOCK IN SHARE MODE`, sentinelle de société) ; `DbError::VatRateFrozen` `kesh-db/src/errors.rs:2899`, code `:3534` ; `kesh-api/src/errors.rs:2865` `vat_freeze_details`, `:2958` message, `:8455` mappage `409` | symétrique `VAT_NET_RATE_FROZEN` (AC-F1 à AC-F4) |
| Export PDF/CSV du formulaire | `crates/kesh-api/src/routes/vat_periods.rs:130` `export_vat_period_form` (mise en page effective, `kesh-report` ; le PDF filtre `figures` par section, `pdf/vat_form.rs:451`, `:483`) | **aucune garde** : servi en TDFN par le même service, mise en page effective jusqu'à 86-5b, état intermédiaire jamais publié (C-5a-11, AC-G4) |
| Générateur des propriétés | `vat_form_generateur.rs` (déterministe, briques publiques, feature `test-support`) ; `reglage_effectif` `:259` | **étendu** (activités, taux nets, réglage TDFN), non réécrit (AC-B12) |
| Titres des avertissements | `services/formulaire_tva.rs` `cle_du_titre_d_avertissement` ; catalogue `crates/kesh-i18n/locales/fr-CH/messages.ftl:5594-5606` ; garde G33 (c), (f) `crates/kesh-api/tests/textes_coherents.rs:38`, `:5316` ; écran `frontend/src/lib/features/vat-form/vat-form-labels.ts:57` `VAT_FORM_WARNING_LABELS` | trois titres ×4 locales ; trois entrées de données dans `VAT_FORM_WARNING_LABELS` (G33 (f)) |

### Ce que les fiches sœurs posent (noms à recontrôler à T0)

- **86-1a** (domaine, migration, dépôts ; les routes et la proposition des codes sont à 86-1b) : `vat_activities`, `vat_net_rates` (`method`, `rate DECIMAL(5,2)`, `own_rate`, unique `(activity_id,
  year)`), `vat_codes.activity_id` ; `VatCode::activity_id` ; `VatNetRate::method() -> Option<VatMethod>` ;
  `vat_net_rates::list_for_company_year(executor, company_id, year)` ; écritures `upsert_in_tx`, `delete_in_tx`,
  `vat_activities::delete_in_tx`, sous la sentinelle de société ; module `kesh_vat::droit` et son registre
  `CONSTANTES_A_CONFIRMER: &[ConstanteAConfirmer]` ; un code employé ne change plus d'activité (`409 VAT_CODE_IN_USE`).
- **86-3** : `CodeAvertissementTva::NetRateMissing` (`"VAT_NET_RATE_MISSING"`) et `NetRateMethodMismatch`
  (`"VAT_NET_RATE_METHOD_MISMATCH"`) dans `vat_lines.rs` ; aucune activité dans `CodeLu` (C-3-1) ; acquisitions et
  corrections 415 admises en rôle `base` seul en TDFN, « comptées par 86-5a » (Q-3-2).

## Le modèle du formulaire TDFN (décisions structurantes)

1. **Un seul calcul.** `calculer_formulaire` reste la seule fonction ; ses filtres (rôle différé, bornes calendaires,
   code absent, juridiction, jour inscrit) sont communs ; les contributions d'une ligne passent par
   `contributions_de_ligne` (effective) ou `contributions_de_ligne_simple` (TDFN, puis taux forfaitaire en 86-6), selon
   `variante_simple(reglage.method)` ; l'assemblage (figures, 289, 299, 500/510, arrondi, avertissements) est commun,
   la liste des chiffres venant de `chiffres_de_la_methode`.
2. **Les chiffres TDFN** (`kesh_vat::droit::CHIFFRES_FORMULAIRE_SIMPLE`, à confirmer, § 11.5) : 200, 220, 221, 225,
   230, 235, 280, 289, 299, 415, 500, 510, 900, 910 — les chiffres que porte `simpleTaxRateMethod` (aucun 205, 400, 405,
   410, 420 : la méthode simple n'a ni option, ni impôt préalable). Les chiffres par activité ne sont pas dans
   `figures` : ils forment `suppliesPerActivity`, une ligne par activité.
3. **Ce que compte chaque ligne `CH` d'un jour inscrit, en TDFN** — table close (rôle × genre du code) :

   | Rôle | Genre et code | Contribution | Avertissement |
   |---|---|---|---|
   | `tax` | tout code `CH` | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | vente **d'activité** (`activity_id` posé, valide pour la méthode) | `s = crédit − débit` : `s > 0` → 200 ; `s < 0` → 235 (`−s`) si `DIMINUTIONS_SIMPLE_AU_235`, sinon 200 (`s`) ; et l'activité : base `s` au chiffre `CHIFFRE_PAR_ACTIVITE`, taux net de l'année, `activityId`. **Taux absent ou d'une autre méthode** : les mêmes contributions, la contribution d'activité **sans taux** (`rate = None`) ; l'activité figure dans `suppliesPerActivity` avec `rate` et `tax` nuls (AC-B5) | `VAT_NET_RATE_MISSING` (bloquant) si aucun taux de l'année pour la méthode ; `VAT_NET_RATE_METHOD_MISMATCH` (non bloquant) en plus si le taux de l'année est d'une autre méthode |
   | `base` | vente d'activité dont le code n'est pas valide pour la méthode de l'année | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | vente non imposable (chiffre 220, 221, 225, 230, 280, sans activité) | 200 et son chiffre, signés `s` (comme en effective) : **une diminution d'exportation reste codée en TDFN** (code non imposable, au débit) et réduit le chiffre 220 comme le 200 (`s < 0`) | — |
   | `base` | vente imposable **sans activité** (chiffre `None`, 205, 235) | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | vente d'un autre chiffre | aucune | `VAT_FORM_BOX_UNRESOLVED`, bloquant (comme en effective) |
   | `base` | hors champ 900, 910 | son chiffre, `s` (comme en effective) ; autre chiffre → `BOX_UNRESOLVED` | — |
   | `base` | acquisition (catégorie posée) — la ligne d'acquisition s'écrit **en charge, base seule** (Q-4-5 de 86-4a) | base `débit − crédit` au 38x de la date, taux **légal** à la date ; aucune TVA d'importation (Q-4-5 : en charge non codée, hors du formulaire) | `VAT_RATE_MISSING_AT_DATE` / `BOX_UNRESOLVED` (comme en effective) |
   | `base` | correction de chiffre 415 | **le montant de la ligne**, `débit − crédit`, au 415 (aucun taux, Q-5a-1), contribution d'impôt **hors comptes de TVA** | — |
   | `base` | correction d'un autre chiffre (410, 420) ou sans chiffre | aucune | `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant |
   | `base` | achat | aucune — sans contribution admise (liste de la TDFN : `SANS_CONTRIBUTION_ADMISE_SIMPLE`) | — |

   **Une ligne sans code n'est jamais lue** (`lignes_codees_suisses`, `repositories/vat_form.rs:59` ne rend que les lignes
codées ; la boucle `vat_form.rs:972-1047` ne voit donc pas les autres) : une diminution
   non codée — une écriture que le recodage (86-3) n'a pas encore reprise (86-4a, Q-4-5 et son recodage) — ne réduit ni
   le 200 ni le chiffre de l'activité ; la concordance la montre comme toute ligne sans code sur un compte de TVA
   (AC-C3), le recodage la reprend.

   Et, **en méthode effective**, une ligne dont le code porte une activité ne compte pas et porte
   `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant (aujourd'hui elle compterait comme une vente au taux légal sans
   impôt — une ligne fausse en silence, possible après un changement de méthode). Rien d'autre ne change en effective.

   **Une contribution d'activité (celle qui porte `activity_id`) ne va jamais à `ventes` ni à `fixes`**
   (`vat_form.rs:1022-1043`), qu'elle ait un taux ou non : elle va aux activités, si bien que `supplies_per_rate` est
   vide en TDFN et que le chiffre interne `CHIFFRE_PAR_ACTIVITE` n'entre dans aucun chiffre fixe. Ses contributions de vente se construisent par `contributions_de_vente`
   (`vat_form.rs:1453`), réemployée avec `chiffre_par_taux = CHIFFRE_PAR_ACTIVITE` et le taux net (DRY), le drapeau
   `DIMINUTIONS_SIMPLE_AU_235` décidant seulement du chiffre d'une base négative, puis `activity_id` posé (et, taux
   absent, `rate` remis à `None` sur la contribution d'activité ; la signature exacte se choisit au développement, sans
   copie du corps).
4. **L'impôt se calcule par activité, jamais par ligne** : `tax = base × taux / 100`, exact (`Decimal`), sur la base
   cumulée de l'activité ; de même pour chaque ligne d'acquisition `(38x, catégorie, taux)`. Motifs : un impôt par ligne
   aurait jusqu'à huit décimales et ne tiendrait pas dans `vat_return_lines.amount DECIMAL(19,4)` ; et la crate calcule
   l'impôt sur les chiffres d'affaires cumulés par taux (`tax.rs:210`) — Kesh rend le même montant exact. Les totaux
   TDFN : `taxDue = Σ impôt des activités + Σ impôt des acquisitions + 415`, `inputTax = 0`, `payable = taxDue`
   (une activité sans taux n'y apporte rien ; le formulaire est alors bloqué par `VAT_NET_RATE_MISSING`).
   **Seule écriture** de cette somme : `totaux_simples` (AC-B6). Le cumul de la boucle par `effet_sur_les_totaux`
   (`vat_form.rs:1041-1043`) n'est pas lu en TDFN : il rendrait `inputTax = −415` (`prealable(415)` est réducteur,
   `:194-197`).
5. **Contribution hors comptes de TVA.** Une contribution porte `hors_comptes_de_tva: bool` (JSON
   `outsideVatAccounts`, omis quand faux) : vrai pour le 415 de la TDFN, la seule contribution d'impôt de la TDFN posée
   sur une ligne. `effet_sur_les_comptes(c)` = `(0, 0)` si vrai, sinon `effet_sur_les_totaux(c)` — seule écriture de
   la règle. En effective, aucune contribution n'est hors comptes : les deux effets y sont égaux (test).
6. **La concordance en TDFN** compare le **mouvement des comptes de TVA due et d'impôt préalable** à ce que le
   formulaire y attend : rien. Le membre « formulaire » devient `Σ effet_sur_les_comptes` des lignes (égal aux totaux
   du formulaire en effective, test d'invariant ; nul en TDFN) ; le membre « grand livre » et les genres d'écart sont
   inchangés. En TDFN, toute ligne qui touche un compte de TVA due ou d'impôt préalable dans la période est donc un
   écart (`UNCODED_LINE_ON_VAT_ACCOUNT`, ou `CODED_LINE_NOT_COUNTED` avec l'avertissement bloquant qui la nomme) — c'est
   ce que la concordance TDFN vérifie : l'impôt calculé n'est passé à aucun compte avant l'écriture de décompte
   (ex-86-7, epic « Comptabiliser et payer », au compte `VatSettlement`, que la concordance ne lit pas). La réponse porte `method` et, en TDFN,
   `computedTotals` (les totaux calculés du formulaire, pour information).
7. **L'instantané** d'un dépôt TDFN porte `method = net_tax_rate`, ses `figures` dans l'ordre TDFN, ses
   `suppliesPerActivity` (identifiant **et numéro** de l'activité, libellé, taux, `ownRate`, base, impôt — par valeur),
   ses acquisitions ; les lignes d'activité de `vat_return_lines` portent `form_box = CHIFFRE_PAR_ACTIVITE`, `rate` = le
   taux net, `base_amount` = la base, `amount = 0` (aucun impôt par ligne, point 4) et **`rate_category = NULL`** (le
   taux légal affiché ne fait aucun chiffre TDFN : `VAT_RATE_FROZEN` ne gèle pas un taux légal pour elles). Format
   inchangé (`1`) : champs additifs à `#[serde(default)]`, comme 84-5 l'a fait (`vat_returns.rs:548-554`).
8. **Le gel du taux net** (`409 VAT_NET_RATE_FROZEN`) : changer le `rate` ou la `method` d'un taux net, ou le
   supprimer, est refusé si un décompte **déposé** (`filed`) de la société pour cette année compte une ligne de
   l'activité — lu **par valeur** dans les `suppliesPerActivity` des instantanés déposés de l'année, sans relire
   `vat_codes` ni ajouter de colonne. `own_rate`, `granted_on`, `afc_reference` restent libres. Symétrique de
   `VAT_RATE_FROZEN` (84-2) : même statut gelant, même sentinelle, même forme de `details`.

## Critères d'acceptation

### A. Droit (`kesh-vat`)

**AC-A1** — Dans `kesh_vat::droit` (module de 86-1a), trois constantes, documentées (source, état lu, unité) et
inscrites au registre `CONSTANTES_A_CONFIRMER` :
- `pub const CHIFFRES_FORMULAIRE_SIMPLE: [u16; 14] = [200, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510,
  900, 910];` — chiffres du formulaire de la méthode simple depuis 2025, d'après les éléments de `simpleTaxRateMethod`
  (eCH-0217 2.0.0) ; **à confirmer** sur le formulaire de l'AFC (`droit-tva.md` § 11.5) ; un tableau n'a pas de
  `to_string()` : sa `valeur` au registre est `format!("{:?}", CHIFFRES_FORMULAIRE_SIMPLE)`, et le test d'égalité du
  patron de 86-1a la compare ainsi (C-5a-25) ;
- `pub const CHIFFRE_PAR_ACTIVITE: u16 = 322;` — numéro **interne** des contributions par activité (contributions,
  `vat_return_lines.form_box`), jamais écrit dans le XML (qui porte `activityID`) ; **à confirmer** (numéro imprimé au
  formulaire 2025, § 11.5) ; ne collide avec aucun chiffre daté (`vat_chiffres.rs:29-46`) ni avec la liste ci-dessus ;
- `pub const DIMINUTIONS_SIMPLE_AU_235: bool = true;` — une diminution de la contre-prestation d'une activité est
  comptée au 235 et déduite du chiffre de l'activité (Q-0-2) ; **à confirmer** (§ 11.5).

Tests (dans `droit.rs`) : une valeur attendue par constante ; registre et balayage du source selon le patron de 86-1a ;
`CHIFFRE_PAR_ACTIVITE ∉ CHIFFRES_FORMULAIRE_SIMPLE` ; la liste est strictement croissante.

### B. Le calcul (`kesh-core`, pur)

**AC-B1** — `motif_d_indisponibilite` (`vat_form.rs:398`) : `FlatRate` → `MethodNotServed` ; puis
`consideration != Agreed` → `ConsiderationNotServed` ; puis inscription (C-0-11). `NetTaxRate` n'y est plus un motif.
Doc de `MethodNotServed` : « rendu pour le taux forfaitaire jusqu'à 86-6 ». Tests : effective et TDFN en convenu
inscrits → `None` ; TDFN en reçu → `ConsiderationNotServed` ; taux forfaitaire (convenu ou reçu) → `MethodNotServed`.

**AC-B2** — `pub fn chiffres_de_la_methode(m: VatMethod) -> &'static [u16]` dans `vat_form.rs` : `Effective` →
`&CHIFFRES_DU_FORMULAIRE` ; `NetTaxRate` et `FlatRate` → `&CHIFFRES_DU_FORMULAIRE_SIMPLE`, où `pub const
CHIFFRES_DU_FORMULAIRE_SIMPLE: [u16; 14] = kesh_vat::droit::CHIFFRES_FORMULAIRE_SIMPLE;` (lecture, aucun second
littéral). `pub const CHIFFRE_PAR_ACTIVITE: u16 = kesh_vat::droit::CHIFFRE_PAR_ACTIVITE;`. `match` exhaustif sans `_`.
**Seule** écriture « méthode → chiffres ». Tests : chaque chiffre de la liste simple appartient à
`CHIFFRES_DU_FORMULAIRE`, dans le même ordre relatif ; aucune liste n'y contient 205, 400, 405, 410, 420 côté simple.

**AC-B3** — `pub fn variante_simple(m: VatMethod) -> Option<SimpleVariant>` (`Effective` → `None`, `NetTaxRate` →
`Some(NetTaxRate)`, `FlatRate` → `Some(FlatTaxRate)`), seule correspondance méthode → variante (86-6, AC-7, la
réemploie). `calculer_formulaire` appelle `contributions_de_ligne_simple` quand elle rend `Some`, et produit pour
chaque ligne la contribution ou l'avertissement de la table du § « Le modèle », point 3, **et rien d'autre** ; en
effective, une ligne d'un code d'activité porte `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` (bloquant, sans contribution).
La précondition documentée de `calculer_formulaire` (`:938-948`) est réécrite pour les deux méthodes.

**AC-B4** — **Aucune ligne perdue en silence** (même règle qu'en effective, AC-9 de 83-1a) : en TDFN, toute ligne
`CH` d'un jour inscrit contribue, ou est sans contribution admise (`SANS_CONTRIBUTION_ADMISE_SIMPLE = [(Base,
Purchase)]`, liste close), ou porte un avertissement **bloquant** qui la nomme. Propriété sur le générateur (AC-B12),
1 000 tirages, et un test par case de la table.

**AC-B5** — Les chiffres par activité : `pub struct LigneParActivite { chiffre: u16 (JSON "box"), activity_id: i64,
activity_number: String, label: String, rate: Option<Decimal>, own_rate: Option<bool>, base: Decimal, tax:
Option<Decimal> }` (JSON camelCase, `rate`, `ownRate` et `tax` à `null` quand aucun taux de l'année n'est de la
méthode — jamais omis), `chiffre = CHIFFRE_PAR_ACTIVITE`, une par activité qui a au moins une contribution dans la
période (base nulle comprise, taux absent compris), triées par `activity_number` à l'octet ; `base` = Σ des
contributions de l'activité ; `tax = base × rate / 100`, exact, `None` si `rate` l'est. `FormulaireTva` gagne `pub
supplies_per_activity: Option<Vec<LigneParActivite>>` (`None` en effective, omis du JSON ; `Some` en TDFN, liste
éventuellement vide). **En TDFN, `supplies_per_rate` est vide** (test : aucun élément, quelle que soit l'entrée tirée
par le générateur ; mutation M14). Les acquisitions TDFN gardent `LigneParTaux` (`acquisitions`), `tax = base × rate /
100` exact (calculé sur la base cumulée de `(38x, catégorie, taux)` : `lignes_par_taux` sommerait des impôts de ligne
qui n'existent pas en TDFN).

**AC-B6** — `fn totaux_simples(...) -> TotauxDuFormulaire` (seule source des totaux en TDFN ; le cumul de la boucle
par `effet_sur_les_totaux` n'y est pas lu) : `tax_due = Σ tax des activités (celles qui ont un taux) + Σ tax des
acquisitions + chiffre 415` ; `input_tax = 0` ; `payable = tax_due` ; `payable_rounded = arrondir_solde(payable, …)` (`Overflow` →
`BOX_UNRESOLVED`, comme `:1050-1057`) ; `acquisition_base`, `acquisition_tax` comme en effective. 500/510 par le
même calcul que l'effective (`max(payable, 0)`, `max(−payable, 0)`). 289 = 220 + 221 + 225 + 230 + 235 + 280 ; 299 =
200 − 289. **Invariant TVA-0005** (propriété, 1 000 tirages, et pour les deux valeurs de `DIMINUTIONS_SIMPLE_AU_235`
par une fonction de calcul qui reçoit le drapeau — la constante n'est lue qu'à l'appel) : `299 = Σ base des
activités`.

**AC-B7** — `EntreeFormulaire` gagne `pub activites: HashMap<i64, ActiviteLue>` (`activity_number`, `label`) et `pub
taux_nets: HashMap<(i64, i32), TauxNetLu>` (`(activity_id, année)` → `method: VatMethod`, `rate`, `own_rate`) ;
`CodeDuFormulaire` gagne `pub activity_id: Option<i64>` (C-3-1 : `CodeLu` inchangé). Le taux d'une ligne se lit pour
`(activity_id, entry_date.year())`. Une activité absente de `activites` → `BOX_UNRESOLVED` bloquant (invariant de
lecture). Toutes les constructions littérales d'`EntreeFormulaire` reçoivent les champs — à e839c4990, **12** (périmètre :
`grep -rnE 'EntreeFormulaire *\{' crates --include=*.rs` rend 15 lignes, dont trois signatures `-> EntreeFormulaire {`
écartées ; trois hors des fichiers de test : `services/formulaire_tva.rs:159`, `vat_form_generateur.rs:487`,
`vat_annual.rs:129`, ce dernier par `..e.clone()` qui les recopie sans geste ; neuf en tests : `vat_settings_e2e.rs:1206`,
`vat_return_freezes_e2e.rs:140`, `vat_returns_tests.rs:463`, `vat_concordance_tests.rs:223`, `vat_form_tests.rs:86`,
`vat_annual_tests.rs:89`, `vat_returns_repository.rs:77` et `:448`, `vat_return_freezes.rs:103`) — et `CodeDuFormulaire` les reçoit à sa seule construction
de production, `vat_lines::code_du_formulaire` (`kesh-db/src/repositories/vat_lines.rs:87`), au générateur et dans les
tests ; inventaire recompté à T0 par `grep -rnE '(EntreeFormulaire|CodeDuFormulaire) *\{' crates --include=*.rs`, signatures
`-> … {` écartées.

**AC-B8** — `Contribution` gagne `pub activity_id: Option<i64>` (JSON `activityId`, omis si `None`) et `pub
hors_comptes_de_tva: bool` (JSON `outsideVatAccounts`, omis si faux) ; `pub fn effet_sur_les_comptes(c:
&Contribution) -> (Decimal, Decimal)` (§ « Le modèle », point 5). Toutes les constructions littérales de
`Contribution` reçoivent les champs (inventaire recompté à T0, `grep -rn 'Contribution {' crates`, signatures et
`PartContribution` écartés). Le JSON d'un formulaire effectif est **identique à l'octet** à celui d'avant (test sur une fixture de 83-1a
sérialisée avant et après).

**AC-B9** — `CodeAvertissementFormulaire` gagne `LineNotServedByMethod` (`"VAT_FORM_LINE_NOT_SERVED_BY_METHOD"`,
bloquant), `NetRateMissing` (bloquant) et `NetRateMethodMismatch` (non bloquant) — ces deux derniers rendent
`CodeAvertissementTva::NetRateMissing.as_str()` et `NetRateMethodMismatch.as_str()` de 86-3 (aucun second littéral) ;
`ALL` passe à douze ; `est_bloquant` les range. `AvertissementFormulaire` gagne `pub activity_id: Option<i64>` (JSON
`activityId`, omis si `None`), posé par les deux avertissements de taux net, avec `date` = date de la ligne et
`expected` = la méthode de l'année (`as_str`), `found` = la méthode du taux lu (mismatch seulement).
`LineNotServedByMethod` pose `expected` = la méthode de l'année. Le numéro et le libellé de l'activité ne sont pas
recopiés sur l'avertissement : l'activité nommée par `activityId` figure toujours dans `suppliesPerActivity` (AC-B5,
taux absent compris), où l'écran les lit (C-5a-26). Les avertissements des parts et de la caducité (86-3) ne sont
**pas** des avertissements du formulaire (Q-5a-7).

**AC-B10** — Avant 2025 : une période TDFN qui commence avant `kesh_vat::checks::SIMPLE_METHOD_FIRST_DAY` se calcule
comme les autres (aucun motif, aucun avertissement neuf) ; son XML est refusé par la crate
(`SIMPLE_METHOD_BEFORE_2025`, AC-E3). Test : année 2024 TDFN, formulaire calculé.

**AC-B11** — `corrections_des_lignes` (`:1143`) : en TDFN, la liste des corrections ne porte que le 415 (dérivée des
contributions, sans changement de la fonction) ; `parts_non_deductibles` (`:1200`) rend une liste vide en TDFN (aucun
impôt préalable) ; l'avertissement du taux d'une autre période (`ventes_anciennes_des_groupes`, `:1519`) ne se calcule
pas en TDFN (aucune ligne de TVA) — test : aucun `VAT_FORM_RATE_OF_OTHER_PERIOD` en TDFN.

**AC-B12** — Le générateur (`vat_form_generateur.rs`) gagne, **par ses briques** : `reglage_tdfn(year)`, des codes
d'activité dans `catalogue_de_codes` (genre `sale`, chiffre `None`, catégorie, méthodes `{net_tax_rate}`), une table
d'activités et de taux nets tirée (dont une activité sans taux pour l'année, une au taux d'une autre méthode), des
lignes de correction 415 et d'acquisition en rôle `base`, et — pour la propriété AC-B4 — des lignes interdites (ligne
`tax`, vente sans activité, correction 410) que le formulaire doit nommer. Les propriétés effectives existantes
gardent leurs graines et leurs résultats (le catalogue étendu ne change pas leurs tirages : fonctions neuves, non
ajout aux listes tirées par les propriétés existantes).

### C. Les concordances

**AC-C1** — `concorder` (`vat_concordance.rs:607`) lit l'effet d'une ligne par `effet_sur_les_comptes` (dans
`VueFormulaire::effet` `:394-401` et `cote_de_la_contribution` `:375`) ; le membre « formulaire » de la réponse est `Σ
effet_sur_les_comptes` des lignes du formulaire. Invariant : en effective, il égale `(totals.taxDue,
totals.inputTax)` — sinon `InvariantConcordance::ResiduNonNul` (test). En TDFN, il est nul.

**AC-C2** — `ConcordanceTva` gagne `method: VatMethod` (JSON chaîne) et `computed_totals: Option<Totaux>` (JSON
`computedTotals`, omis en effective ; en TDFN `{ taxDue: totals.taxDue, inputTax: 0 }`). Test : une période TDFN sans
ligne sur un compte de TVA → `balanced`, `form` et `ledger` nuls, `computedTotals.taxDue` = l'impôt calculé.

**AC-C3** — Écarts en TDFN, sans genre neuf : une ligne sans code sur un compte de TVA due dans la période →
`UNCODED_LINE_ON_VAT_ACCOUNT` ; une ligne de TVA d'un code `CH` (passée avant un changement de méthode) sur un compte
de TVA → `CODED_LINE_NOT_COUNTED`, motif `form_warning`, `formWarning = VAT_FORM_LINE_NOT_SERVED_BY_METHOD` ; aucun
écart pour les lignes de vente d'activité, d'acquisition et de 415 (mouvement nul, effet sur les comptes nul) ; aucun
écart base × taux (`vat_lines.rs:630-636`). Le statut suit les règles existantes.

**AC-C4** — Le service (`services/concordance_tva.rs`) est inchangé hors du passage de la méthode. La concordance d'une
période TDFN est servie (`200`) ; en reçu, `409 consideration_not_served`.

**AC-C5** — Concordance annuelle (84-5) en TDFN : `somme_des_instantanes` (`vat_annual.rs:412`) itère
`chiffres_de_la_methode(modele.method)` (non plus `CHIFFRES_DU_FORMULAIRE`) et somme `supplies_per_activity` par
`(activity_id, rate)`, `rate` étant un `Option` (fonction `sommer_par_activite`, patron de `sommer_par_taux` `:346` ; une
activité sans taux se somme à part, `rate = None`, base seule), les totaux par
`totaux_simples`-compatibles (somme des totaux) ; `chiffres_compares` et la réponse (`concordance_annuelle.rs:917`)
portent `suppliesPerActivity` (une fonction `par_activite` sur le patron de `par_taux`, `:720-735` : `box`,
`activityId`, `activityNumber`, `label`, `rate`, `filedBase`, `ledgerBase`, `deltaBase`, `filedTax`, `ledgerTax`,
`deltaTax`, omis en effective) ; `instantane_de_la_concordance` (`:604`) pose les activités du delta ;
`est_sans_difference` (`:1077`) les lit. Le XML type 3 d'une année TDFN est `simpleTaxRateMethod` (AC-E1). Test e2e :
une année TDFN semestrielle, deux périodes déposées, une correction datée dans la première, delta d'une activité.

### D. L'instantané, le dépôt, le rectificatif

**AC-D1** — `InstantaneDecompte` gagne `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub
supplies_per_activity: Vec<ParActiviteInstantane>` (`box`, `activityId`, `activityNumber`, `label`, `rate`,
`ownRate`, `base`, `tax` ; montants en chaînes comme les autres ; `rate`, `ownRate` et `tax` **facultatifs** (`null`,
comme au formulaire, AC-B5 ; C-5a-27) : l'instantané se tire aussi du grand livre par la concordance annuelle
(`concordance_annuelle.rs:111` `instantane_de`, appelée à `:168` pour l'année et dans la boucle des périodes), qui ne filtre aucun avertissement bloquant — une
activité sans taux net y est un état de lecture, non un invariant rompu (un taux obligatoire y rendrait
`AppError::Internal`, un `500` sur une lecture). Ce qui ne passe jamais l'instantané sans taux : un **brouillon**
(il se crée après son XML d'essai, refusé `409 VAT_XML_FORM_NOT_FILEABLE` par `VAT_NET_RATE_MISSING`,
`depots_tva.rs:1094-1100`) ; l'instantané d'un décompte déposé porte donc toujours ses taux, et le gel (AC-F1) les
suppose sans les lire) ; `AvertissementInstantane` gagne `#[serde(default)] pub
activity_id: Option<i64>`. `FORMAT_INSTANTANE` reste `1`. Test : un instantané effectif écrit avant la story se relit
à l'identique et se réécrit à l'octet ; un instantané TDFN fait l'aller-retour formulaire → instantané → formulaire
sans perte (`instantane_du_formulaire` `:840`, `formulaire_de_l_instantane` `:1023`), **y compris pour une activité sans
taux net** (`rate`, `ownRate`, `tax` à `null`) ; e2e : une année TDFN dont une vente d'activité n'a pas de taux net →
`GET /vat-returns/annual-reconciliation?year=` (concordance annuelle) répond `200` avec la ligne sans taux, jamais `500`, et la création d'un
brouillon est refusée `409 VAT_XML_FORM_NOT_FILEABLE`.

**AC-D2** — `lignes_de` (`:735`) : une contribution d'activité donne une ligne d'instantané `form_box =
CHIFFRE_PAR_ACTIVITE`, `rate` = le taux, `base_amount` = sa base, `amount = 0` ; pour une ligne dont le code porte
une activité, `rate_category = None` sur toutes ses lignes d'instantané (§ « Le modèle », point 7) ; le 415 TDFN donne
`form_box = 415`, `rate = None`, `amount` = la contribution. `controler_coherence` passe (aucun montant à plus de
quatre décimales). Test : une ligne de vente d'activité de 1 234,55 à 6,2 % → ligne d'instantané `amount = 0`,
`base_amount = 1234.55`, `rate_category = None`.

**AC-D3** — `DeltaDecompte` gagne `supplies_per_activity: Vec<DeltaParActivite>` (clé `(activity_id, rate)`,
`rate: Option<Decimal>` ; champs `box`, `activityId`, `activityNumber`, `label`, `rate`, `previousBase`, `currentBase`,
`deltaBase`, `previousTax`, `currentTax`, `deltaTax` (`tax` : `Option` si le taux manque) ; numéro et libellé de l'instantané courant, à défaut du précédent) ; `delta_entre_instantanes` (`:1262`) le remplit ; `est_nul` (`:1192`) le lit. Les chiffres du delta
suivent l'ordre de `chiffres_de_la_methode` (`:1274-1279`). Test : rectificatif TDFN dont une vente d'activité est
corrigée → delta de l'activité et du 200.

**AC-D4** — Dépôt (84-3a), dépôt effectif (« J'ai déposé »), réouverture et rectificatif (84-4a) d'une période TDFN :
servis **sans règle neuve** — création par le formulaire courant, XML de l'instantané (`simpleTaxRateMethod`, type 1
ou 2), `settings_changed` inchangé (`depots_tva.rs:1369-1382`), recalcul au dépôt par `delta_entre_instantanes`. Test
e2e : créer, déposer, rouvrir, rectifier une période TDFN ; l'instantané porte `method: "net_tax_rate"`.

**AC-D5** — **Gel des écritures** (84-2) inchangé : les écritures des lignes d'activité, d'acquisition et de 415 d'un
décompte TDFN déposé sont figées (`409 VAT_RETURN_FROZEN`), la période close pour la TVA (`409 VAT_PERIOD_FILED`) —
par `journal_entry_id` des lignes d'instantané, sans changement. Test e2e : `PUT` d'une écriture de vente d'activité
d'une période TDFN déposée → `409 VAT_RETURN_FROZEN`. Un taux légal changé à une date d'une ligne d'activité comptée
n'est **plus** refusé (`rate_category = NULL`) ; il l'est toujours pour une acquisition TDFN comptée (test des deux).

**AC-D6** — Détail d'un dépôt (`depots_tva.rs:742`, `:868`) et lignes de l'instantané : `suppliesPerActivity` rendu
depuis `figures` ; aucun autre changement de forme.

**AC-D7** — **Brouillon périmé** (`409 VAT_RETURN_STALE`, `ecarts`, `depots_tva.rs:452`) : la boucle des listes
(`:471-488`) parcourt aussi `delta.supplies_per_activity`, sous `list: "suppliesPerActivity"` ; `EcartParTaux`
(`:211-222`) gagne `activity_id`, `activity_number`, `label` (`Option`, omis quand `None`) et `category` devient
`Option<String>` (omis quand `None`, toujours `Some` pour les deux listes existantes : JSON effectif inchangé à
l'octet, test) ; `pour_audit_commun` (`:331`) écrit les mêmes champs en snake_case. `est_vide` lit `rates` comme
avant. Test e2e : brouillon TDFN, vente d'activité ajoutée dans la période → `409 VAT_RETURN_STALE`, un élément
`rates[]` de `list: "suppliesPerActivity"` portant l'activité ; un taux net changé avant dépôt → un élément par taux.

### E. Le XML

**AC-E1** — `vers_vat_return` (`vat_xml.rs:594`) : pour `variante_simple(f.method) = Some(v)`, il écrit
`ReportingMethod::SimpleTaxRate(SimpleTaxRateMethod { variant: v, supplies_per_activity, acquisition_tax,
input_tax_corrections: lu(415) })` : une `ActivityTurnover` par ligne de `supplies_per_activity` (`ActivityId::parse`
du numéro — une erreur est un invariant rompu, le numéro étant contrôlé à l'écriture par 86-1a : `tracing::error!` puis
`AppError::Internal` ; comme `vers_vat_return` rend `Result<VatReturn, Vec<ConstatKesh>>` (`:594`), le développement
choisit entre un contrôle préalable dans `produire_xml` (`:1012`, qui rend `AppError`) et un type d'erreur élargi, et
l'écrit au Change Log ; jamais d'`unwrap` ni d'`expect`, jamais un `422` pour un invariant ;
`tax_rate` par `en_centiemes` ; `turnover` par `en_centimes`, refus `montant_hors_centimes` réunis comme pour les
lignes par taux) ; les acquisitions comme en effective ; `turnover` (200 à 280) comme en effective ; aucun `opted`.
`TABLE_DES_CHIFFRES` (`:148`) n'est pas dupliquée : la conversion simple lit les chiffres de la table qui sont dans
`chiffres_de_la_methode(f.method)`. Test d'inventaire : tout chiffre de `CHIFFRES_DU_FORMULAIRE_SIMPLE` hors 289, 299,
500, 510 a son élément dans la table ; tout élément de la table absent de la liste simple est `opted` ou un impôt
préalable (400, 405, 410, 420).

**AC-E2** — Le 500 du fichier (calculé par la crate sur les chiffres d'affaires écrits) égale `payable_rounded` du
formulaire TDFN au même arrondi : aucun `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` sur les fixtures TDFN (test, deux taux
nets, une acquisition, un 415, arrondi au centime et aux 5 centimes).

**AC-E3** — Tests XML : (a) XSD 2.0.0 valide d'un fichier TDFN (`crates/kesh-api/tests/vat_xml_xsd.rs`, même régime
que 83-5a : en CI si le XSD est versionné, sinon au gate local), avec sonde négative ; (b) une période TDFN
semestrielle sans avertissement TVA-0003 (e2e) ; une période trimestrielle en TDFN avec l'avertissement (la variante est
bien `NetTaxRate`) — **en test unitaire** (`vat_xml_tests.rs`, formulaire construit) : une année TDFN trimestrielle ne
se règle pas par l'API (`PERIODICITES_TDFN`, `crates/kesh-core/src/accounting/vat_settings.rs:217-218`) ; (c) un code technique `T0005` au taux de la norme passe ; (d) une période 2024 TDFN → `422
VAT_XML_REJECTED` portant `SIMPLE_METHOD_BEFORE_2025` ; (e) TVA-0005 vérifiée par la crate sans refus.

**AC-E4** — La route `…/xml` d'une période TDFN : `200` (type 1 ou 2), refus inchangés (`409
VAT_XML_FORM_NOT_FILEABLE` si `VAT_NET_RATE_MISSING` ou `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, avec leurs titres
traduits) ; trace `report.exported` inchangée.

### F. Le gel du taux net (`409 VAT_NET_RATE_FROZEN`)

**AC-F1** — `kesh-core` : `pub fn decompte_qui_compte_l_activite(instantanes: &[(i64, NaiveDate, NaiveDate,
InstantaneDecompte)], activity_id: i64) -> Option<(i64, NaiveDate, NaiveDate)>` (dans `vat_returns.rs`) : le premier
décompte (plus petite `period_start`, puis plus petit identifiant) dont `supplies_per_activity` porte l'activité. Pur,
testé (aucun, un, deux décomptes ; activité absente ; concordance annuelle comprise).

**AC-F2** — `kesh-db` : `vat_returns::filed_snapshots_of_year_in_tx(tx, company_id, year)` (statut `filed` seul, dans
le SQL ; `LOCK IN SHARE MODE` ; `company_id` filtré) rend `(id, period_start, period_end, figures)` relus par
`InstantaneDecompte::depuis_json` (erreur de lecture → `DbError::Invariant`) ; `vat_net_rates::refuser_si_taux_net_fige
(tx, company_id, activity_id, year)` → `DbError::VatNetRateFrozen { activity_id, year, vat_return_id, period_start,
period_end }`, appelée **dans** `upsert_in_tx` (quand `rate` ou `method` changent, ou à la création), `delete_in_tx`
et `vat_activities::delete_in_tx` (avant la suppression des taux) — les trois chemins de l'inventaire de 86-1a, et
aucun autre. Code `"VAT_NET_RATE_FROZEN"` (`error_code`).

**AC-F3** — `kesh-api` : `409 VAT_NET_RATE_FROZEN`, rangé avec les trois refus de 84-2 (`errors.rs:8455`),
`details` par `vat_freeze_details` (`{ activityId, year, vatReturnId, periodStart, periodEnd }`, ISO), message traduit
(clé `vat-net-rate-frozen`, quatre locales, dates suisses) par `vat_freeze_message`.

**AC-F4** — Tests `kesh-db` (`crates/kesh-db/tests/vat_return_freezes.rs`, module neuf) : les trois chemins refusés
quand un décompte déposé de l'année compte l'activité ; admis quand il est `reopened`, `superseded` (sa version
`filed` remplaçante ne compte plus l'activité) ou `draft`, ou d'une autre année, ou d'une autre société ; changement de
`own_rate` seul admis ; et e2e (`vat_return_freezes_e2e.rs`) par HTTP sur `PUT` et `DELETE
/vat-activities/{id}/net-rates/{year}`, aucune trace d'audit écrite au refus.

### G. Le service et le contrat (`kesh-api`, `kesh-db`)

**AC-G1** — `GET /vat-periods/{year}/{period}/form` d'une année TDFN convenue inscrite : `200`, `method:
"net_tax_rate"`, `figures` dans l'ordre TDFN, `suppliesPerActivity`, `acquisitions`, `lines` (contributions
`activityId` / `outsideVatAccounts`), `warnings`. `GET /vat-periods/{year}` : périodes `available: true`. Audit
`report.generated` inchangé.

**AC-G2** — `kesh-db` : `vat_lines::code_du_formulaire` (`repositories/vat_lines.rs:87`, appelée par
`codes_des_lignes`, `repositories/vat_form.rs:171`) recopie `activity_id` du `VatCode` ; dans `repositories/vat_form.rs`, fonction neuve
`activites_et_taux_nets(conn, company_id, year)` (activités de la société, actives ou non ; taux de
`vat_net_rates::list_for_company_year`), appelée par `entree_de_la_periode_sur` (`formulaire_tva.rs:146`) pour l'année
du réglage. Multi-société : filtre `company_id` ; test — les activités et taux d'une autre société ne sont jamais lus.

**AC-G3** — Tests existants qui attendaient `method_not_served` **pour une année TDFN** — `vat_form_e2e.rs:~384`
(cas `2026/1`) et la liste `:426`, `vat_concordance_e2e.rs:771`, `vat_returns_e2e.rs:552` (son année TDFN, posée en
SQL, garde la périodicité trimestrielle : la conversion la passe en semestrielle), `:1724`, `vat_annual_e2e.rs:437` —
sont convertis : ils attendent le service. Restent : les cas `flat_rate` (`vat_concordance_e2e.rs:772`, 86-6 les
convertit) et `vat_form_tests.rs:268` (liste des chaînes des motifs, inchangée : le motif reste dans la liste close).
Liste recomptée à T0 par `grep -rn 'method_not_served' crates frontend`.

**AC-G4** — **L'export d'une période TDFN, sans garde** : `export_vat_period_form` (`routes/vat_periods.rs:130`) sert
une année TDFN par le même service que `…/form` (86-5b, D-1 (a), l'attend « sans geste ») ; le rendu est celui de la
méthode effective jusqu'à 86-5b — état intermédiaire de la branche, jamais publié (C-0-1), comme l'écran (§ Pièges) ;
aucune capture. Test e2e de robustesse : PDF et CSV d'une période TDFN → `200`, aucun `panic`, une trace
`report.exported` ; il n'affirme rien de la mise en page (86-5b le remplace). (Le PDF et le CSV du formulaire TDFN sont
la 86-5b.)

**AC-G5** — `docs/api-external.md` : le formulaire (§ vers la ligne 2397 : `method`, `suppliesPerActivity`,
contributions `activityId` et `outsideVatAccounts`, `warnings[].activityId`, figures par méthode, liste des chiffres
TDFN « à confirmer », sens du 415 en TDFN (montant de la ligne de correction, Q-5a-1) ; la phrase des lignes 2458-2466, « servi seulement en méthode effective »), la concordance
(ligne 2577 : `method`, `computedTotals`, ce qu'elle compare en TDFN), le XML (ligne 2511 : `simpleTaxRateMethod`,
avant 2025 refusé), les dépôts et la concordance annuelle (lignes 2663-2700 et la liste des motifs de la ligne 2877 :
TDFN servie, `suppliesPerActivity` ; brouillon périmé : `rates[]` de `list: "suppliesPerActivity"`), le tableau des
erreurs (ligne 3072 : `method_not_served` ne vaut plus que pour le taux forfaitaire ; ligne neuve `409
VAT_NET_RATE_FROZEN` à côté de `VAT_RATE_FROZEN`, ligne 3161), les trois codes d'avertissement neufs ; l'export PDF/CSV
d'une année TDFN, servi dans la mise en page effective, n'est pas décrit (86-5b le décrit) ; chaque changement marqué ⚠️ et « *depuis
la release de l'Epic 86* ».

**AC-G6** — Titres i18n (quatre locales, `crates/kesh-i18n/locales/*/messages.ftl`, bloc de la story) :
`vat-form-warning-line-not-served-by-method`, `vat-form-warning-net-rate-missing`,
`vat-form-warning-net-rate-method-mismatch` (sans variable, G33 (c)), `vat-net-rate-frozen` (variables
`periodStart`, `periodEnd`, `year`). `frontend/src/lib/features/vat-form/vat-form-labels.ts:57` : trois entrées de
données dans `VAT_FORM_WARNING_LABELS` (ordre de `ALL`, G33 (f)) ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` recompté. Aucun changement d'affichage du formulaire (86-5b).

**AC-G7** — **Le refus du taux net figé à l'écran des activités** (attente D-3 de 86-2) : entrée `VAT_NET_RATE_FROZEN`
dans `VAT_ACTIVITIES_REFUSAL_LABELS` (`frontend/src/lib/features/vat-activities/`, table de 86-2, forme `code →
[suffixe, repli]`, clé recontrôlée à T0) et sa clé dans les quatre catalogues (un texte sans chiffre : « un décompte
déposé compte une ligne de cette activité pour cette année ; rouvrez-le pour modifier le taux ») ; le test des tables
`vat-activities-labels.test.ts` fige le code et sa clé ; l'exemple de repli d'un code inconnu, qui citait
`VAT_NET_RATE_FROZEN`, passe à un autre code inconnu — **retiré par 86-2** (reprise croisée) : à T0, si l'exemple cite
encore ce code, cette story le remplace. Contrôle visible modifié (un avis du dialogue d'un taux) : **une
capture** du dialogue montrant le refus, sur une base de démonstration (décompte TDFN déposé par l'API), au Dev Agent
Record et au prompt de revue.

### H. Le manuel (FR, `.tex` seulement)

**AC-H1** — `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` : `:529` (motifs d'indisponibilité : la TDFN
n'en est plus un ; le taux forfaitaire et le reçu le restent), `:561` (la concordance existe en TDFN ; ce qu'elle y
compare, § « Le modèle », point 6), `:641` (une année TDFN se dépose ; le taux net d'une année déposée est figé,
`VAT_NET_RATE_FROZEN` ; avant 2025, le fichier n'est pas produit ; en TDFN, la ligne de base d'une correction porte
le **montant** de la correction, compté au 415, à confirmer — Q-5a-1 — et ne se compte plus si l'année repasse en
méthode effective, Q-5a-8). `docs/manual/fr/chapitres/administration/
conformite-legale-suisse.tex:57` (« la méthode effective est seule supportée » → TDFN servie depuis l'Epic 86, taux
forfaitaire à venir). La description de l'écran du formulaire TDFN est la 86-5b. PDF non régénéré.

## Tâches

- [ ] **T0 — Étape 0** : recontrôler chaque ligne citée ; lire les fiches 86-1a, 86-1b, 86-3, 86-4a, 86-4b, 86-5b, 86-6
  (et, statut `moved`, ex-86-7 et ex-86-8) dans leur dernier état et la tête des Epics 84 et 85 reprise par la branche (C-0-1) ; vérifier les noms de la
  section « Dépendances » ; écrire au Change Log les écarts et leur traitement.
- [ ] **T1 — Tests d'abord** (rougissent sans le code) : AC-A1, AC-B1 à AC-B12, AC-C1 à AC-C3, AC-D1 à AC-D3, AC-F1.
- [ ] **T2 — `kesh-vat`** : constantes et registre (AC-A1).
- [ ] **T3 — `kesh-core`, formulaire** : AC-B1 à AC-B11 (`vat_form.rs`, tests dans un fichier neuf
  `vat_form_simple_tests.rs`, déclaré comme `vat_form_tests.rs`).
- [ ] **T4 — générateur** : AC-B12 et propriétés AC-B4, AC-B6.
- [ ] **T5 — concordance** : AC-C1 à AC-C3 (`vat_concordance.rs`).
- [ ] **T6 — instantané, delta, annuelle** : AC-D1 à AC-D3, AC-C5, AC-F1 (`vat_returns.rs`, `vat_annual.rs`).
- [ ] **T7 — `kesh-db`** : AC-G2, AC-F2 (`repositories/vat_form.rs`, `vat_lines.rs`, `vat_returns.rs`,
  `vat_net_rates.rs`, `vat_activities.rs`, `errors.rs`) ; **gate complet** (règle `kesh-db`).
- [ ] **T8 — `kesh-api`** : AC-E1, AC-E2, AC-F3, AC-G1, AC-G4, AC-C4, AC-D4, AC-D6, AC-D7 (`vat_xml.rs`,
  `formulaire_tva.rs`, `concordance_tva.rs`, `concordance_annuelle.rs`, `depots_tva.rs`, `routes/vat_periods.rs`,
  `errors.rs`) ; `kesh-report` : champs neufs des constructions de `FormulaireTva` (`vat_form_fixture.rs`, `csv.rs`,
  `pdf/vat_form/tests.rs`), mécanique.
- [ ] **T9 — tests e2e et conversions** : AC-G3 ; montages TDFN réutilisables (C-5a-24) ; e2e AC-C2, AC-C5, AC-D4,
  AC-D5, AC-D7, AC-E3, AC-E4, AC-F4, AC-G1, AC-G4 ; E2E Playwright `vat-form.spec.ts` étape (7) convertie (C-5a-18).
- [ ] **T10 — textes et écran des activités** : AC-G5, AC-G6, AC-G7 (libellé, test des tables, capture), AC-H1 ;
  garde G33 verte.
- [ ] **T11 — mutations** (§ Dev Notes), chacune nommée au Change Log avec le test qui rougit.
- [ ] **T12 — gates** (§ Dev Notes) ; Change Log, File List, notes de version.

## Dev Notes

### Ce que cette story ne fait pas

- Ni l'écran du formulaire TDFN, ni son PDF, ni son CSV (86-5b) ; ni le taux forfaitaire (86-6, qui lève le dernier
  motif de méthode) ; ni l'écriture de décompte (ex-86-7, epic « Comptabiliser et payer ») ; ni les transitions de méthode (ex-86-8, Epic 87) ; ni les avertissements des parts et
  de la caducité au formulaire (86-3 les porte à la saisie et sur `…/shares` ; le formulaire ne les répète pas).
- Ni migration, ni route neuve, ni action d'audit neuve.
- Ni `netTaxRateMethod` (périodes avant 2025, hors conception).

### Pièges

- **Un impôt par ligne** paraît plus « traçable » : il casse `vat_return_lines.amount` (huit décimales) et
  `controler_coherence`. L'impôt TDFN vit dans `suppliesPerActivity` et les totaux (C-5a-3).
- **`effet_sur_les_totaux` dans la concordance** : laissé tel quel, chaque 415 TDFN deviendrait un écart
  `TAX_LINE_OFF_VAT_ACCOUNT` ; d'où `effet_sur_les_comptes` (mutation M5).
- **`CHIFFRES_DU_FORMULAIRE` itéré en dur** : `somme_des_instantanes` (`vat_annual.rs:422`) rendrait dix-neuf chiffres
  pour une somme TDFN ; tout site qui itère cette liste passe par `chiffres_de_la_methode` (inventaire ci-dessous).
- **JSON effectif** : les champs neufs sont omis quand vides ou faux ; un test compare l'octet (AC-B8). Les tests
  existants de 83-1b, 83-3a, 84-3a ne changent pas.
- **Données jamais vues par l'Epic 84** : un instantané TDFN porte `rate_category = NULL` sur les lignes d'activité ;
  `counted_line_in_rate_range_in_tx` (`vat_returns.rs:1103`) filtre par égalité de catégorie et les ignore donc — voulu.
- **Ordre des verrous** : la garde du taux net lit `vat_returns` sous la sentinelle de société que prennent déjà les
  routes de 86-1b et le dépôt (C-0-8 de l'Epic 84 : société → … → `vat_returns`) ; aucun verrou neuf.
- **Écran intermédiaire** : entre 86-5a et 86-5b, l'écran du formulaire (83-2b) recevrait un formulaire TDFN qu'il
  afficherait selon la mise en page effective. L'epic n'entre dans `main` que terminé (C-0-1) ; aucune capture de cet
  état n'est prise ; l'E2E converti ne visite pas d'année TDFN. **Même règle pour l'export PDF/CSV** (AC-G4,
  C-5a-11) : servi dans la mise en page effective jusqu'à 86-5b, sans garde ni capture.

### Tests prescrits

- **`kesh-vat`** : AC-A1.
- **`kesh-core`** (`vat_form_simple_tests.rs`, neuf) : un test par case de la table du point 3 (dont effective +
  code d'activité) ; exemple chiffré complet en centimes — deux activités (taux nets 6,2 % et 0,6 %, synthétiques), une
  vente de 10 000.00 et une de 2 500.00, une diminution de 500.00, une exportation de 1 000.00, une acquisition de
  2 000.00 au taux normal 8,1 %, un 415 de 120.00, un don de 300.00 : 200 = 13 500.00, 220 = 1 000.00, 235 = 500.00,
  289 = 1 500.00, 299 = 12 000.00 = Σ activités, activité 1 : 9 500.00 × 6,2 % = 589.00, activité 2 : 2 500.00 × 0,6 %
  = 15.00, acquisition 162.00, 415 = 120.00, 500 = 886.00, 910 = 300.00 (vérifier l'exemple à T1, valeurs recalculées
  à la main au Change Log) ; propriétés AC-B4, AC-B6 (1 000 tirages, graine fixe) ; AC-B1, AC-B2, AC-B3, AC-B9 à
  AC-B11 ; JSON effectif à l'octet (AC-B8).
- **`kesh-core`** (`vat_concordance_tests.rs`, `vat_returns_tests.rs`, `vat_annual_tests.rs`) : AC-C1 à AC-C3,
  AC-C5 (somme, comparaison, delta, sans différence), AC-D1 à AC-D3, AC-F1.
- **`kesh-db`** : AC-F4 ; lecture AC-G2 (deux sociétés).
- **`kesh-api`** : `vat_xml_tests.rs` (AC-E1, AC-E2, inventaire de la table) ; `vat_xml_xsd.rs` (AC-E3 a) ; e2e
  `vat_form_e2e.rs` (AC-G1, AC-B10), `vat_concordance_e2e.rs` (AC-C2, AC-C3), `vat_xml_e2e.rs` (AC-E3 b-e, AC-E4),
  `vat_returns_e2e.rs` et `vat_returns_corrections_e2e.rs` (AC-D4, AC-D6), `vat_annual_e2e.rs` (AC-C5),
  `vat_return_freezes_e2e.rs` (AC-D5, AC-F4), `vat_form_export_e2e.rs` (AC-G4, robustesse), brouillon périmé
  (AC-D7, fichier des écarts de 84-3a recontrôlé à T0) ; `vat_xml_tests.rs` (AC-E3 b, période trimestrielle) ; garde G33.
- **Frontend** (AC-G7) : `vat-activities-labels.test.ts`.
- **Frontend** : Vitest des libellés (`vat-form-labels.test.ts`, `i18n-keys.test.ts`) ; E2E `vat-form.spec.ts`.

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

| # | Mutation | Doit rougir |
|---|---|---|
| M1 | l'impôt d'une activité au taux **légal** au lieu du taux net | exemple chiffré, AC-E2 |
| M2 | diminution d'activité comptée au 200 alors que `DIMINUTIONS_SIMPLE_AU_235 = true` | exemple chiffré, TVA-0005 |
| M3 | `NetRateMissing` non bloquant | AC-B9, AC-E4 |
| M4 | `motif_d_indisponibilite` garde `NetTaxRate` | AC-B1, AC-G1 |
| M5 | la concordance lit `effet_sur_les_totaux` | AC-C2, AC-C3 |
| M6 | `vers_vat_return` écrit `Effective` pour une année TDFN | AC-E1, AC-E3 |
| M7 | garde du taux net retirée de `upsert_in_tx` ; ou lit aussi `reopened` | AC-F4 |
| M8 | `somme_des_instantanes` ignore les activités | AC-C5 |
| M9 | acquisitions TDFN non comptées | exemple chiffré |
| M10 | ligne d'un code d'activité comptée en effective | AC-B3 |
| M11 | signe du 415 TDFN inversé | exemple chiffré, AC-E2 |
| M12 | `rate_category` gardé sur les lignes d'activité de l'instantané | AC-D2, AC-D5 |
| M13 | `effet_sur_les_comptes` = `effet_sur_les_totaux` pour toute contribution | AC-C1 (invariant), AC-C3 |
| M14 | une contribution d'activité routée vers `ventes` (`supplies_per_rate`) | AC-B5 (`supplies_per_rate` vide en TDFN), exemple chiffré |
| M15 | `ecarts` ignore `delta.supplies_per_activity` | AC-D7 |
| M16 | totaux TDFN lus du cumul de la boucle (`effet_sur_les_totaux`) | exemple chiffré (500), AC-E2 |
| M17 | `instantane_du_formulaire` rejette une activité sans taux (taux obligatoire) | AC-D1 (aller-retour sans taux), e2e de la concordance annuelle (`200`, non `500`) |

### Inventaire des sites non résolus

**Classe 1 — un site qui traite les lignes par taux (`supplies_per_rate`) et oublie les activités.** Ensemble clos,
`grep -rn 'supplies_per_rate' crates --include=*.rs` hors tests (26 sites à e839c4990) :

| Site | Résolution |
|---|---|
| `vat_form.rs:821, :1098, :1120` | `supplies_per_activity` posé à côté (AC-B5) |
| `vat_returns.rs:568, :851, :918, :1057` (instantané et retour) | AC-D1 |
| `vat_returns.rs:1185, :1196, :1257, :1304` (delta) | AC-D3 |
| `vat_annual.rs:352, :443, :662, :1080` | AC-C5 |
| `vat_xml.rs:629` | AC-E1 |
| `depots_tva.rs:472` (brouillon périmé, `ecarts`) | AC-D7 |
| `depots_tva.rs:742, :868` (détail) | AC-D6 |
| `concordance_annuelle.rs:917` | AC-C5 |
| `routes/vat_periods.rs:466` (libellés du PDF) | **angle mort assumé** : rendu effectif provisoire en TDFN (AC-G4), 86-5b |
| `routes/vat_periods.rs:565` | test (`#[cfg(test)]` dès `:494`) : champ ajouté |
| `kesh-report/src/pdf/vat_form.rs:470`, `csv.rs:3493` | **angle mort assumé** : 86-5b (rendu effectif provisoire, `supplies_per_rate` vide en TDFN) |
| `kesh-report/src/pdf/vat_form/tests.rs:49` (sous `src/`, test) | champ ajouté si la fixture le demande |
| `kesh-report/src/vat_form_fixture.rs:165, :198` | champ ajouté (fixture) |

**Classe 2 — un site qui itère `CHIFFRES_DU_FORMULAIRE` pour un formulaire de méthode quelconque** (`grep -rn
'CHIFFRES_DU_FORMULAIRE' crates frontend/src`) : `vat_form.rs:1060` → `chiffres_de_la_methode` ; `vat_annual.rs:422`
→ idem ; `vat_returns.rs:1274-1279` (ordre du delta) → idem ; `kesh-report` `csv.rs:1389`, `pdf/vat_form.rs:411` →
angle mort 86-5b ; `routes/vat_periods.rs:505-558`, `:691` (tests), `vat_form_fixture.rs` (fixture effective),
`vat-form-labels.test.ts:40` → inchangés (effectifs par nature).

**Classe 3 — un site qui rend `method_not_served`** : `motif_d_indisponibilite` (seul calcul du motif ; ses appelants
`formulaire_tva.rs:125`, `:255`, `concordance_annuelle.rs:153` ; les dépôts et l'export le reçoivent par
`formulaire_tva_et_entree_sur`). Aucun autre site n'écrit la chaîne (`vat_form.rs:356`).

**Classe 4 — une ligne `CH` perdue en silence en TDFN** : la table du point 3 est close sur (rôle ∈ {base, tax}) ×
(genre ∈ {sale, purchase, acquisition, correction, outside}) ; les rôles différés ne sont jamais comptés (filtre
commun, `consideration_not_served` en reçu). Propriété AC-B4.

### Dérogation à la règle de splitting (C-0-15)

La story touche `kesh-vat` (trois constantes), `kesh-core` (cinq modules de la TVA), `kesh-db` (quatre dépôts, une
erreur), `kesh-api` (cinq services, une route, les erreurs), `kesh-report` (constructions de structures, mécanique),
`kesh-i18n` et le frontend (données de libellés, table des refus de l'écran des activités) — **plus de cinq modules** :
la règle de splitting préventif (§ *Review Iteration Rule* du `CLAUDE.md`) demanderait de la découper, et l'exception
« cycle de dépendance ou fusions intermédiaires intestables » ne s'applique pas ici.

**Motif de la dérogation : C-0-15 du registre** (arbitrage de l'orchestrateur, signal de splitting de 86-1 P1 et
dérogations de 86-3, 86-4, 86-5a) — *aucune fiche ne se découpe*, la borne de dix stories fixée au kickoff l'interdit.
Ce n'est pas un argument sur les modules. Deux contreparties, écrites ici :

1. **Développement en deux temps ordonnés**, chacun avec son commit et sa revue (la coupe de la fiche) :
   - **Temps 1 — le formulaire et son fichier** : AC-A1, AC-B1 à AC-B12, AC-C1 à AC-C4, **AC-D1 et AC-D2** (l'instantané
     et ses lignes : le XML d'un brouillon se tire de l'instantané, `produire_xml`, et lirait sinon un formulaire sans
     activités), AC-E1 à AC-E4, AC-G1 à AC-G6, AC-H1 pour `:529` et `:561` ; tâches T0 à T5, T7 pour `repositories/vat_form.rs`
     et `vat_lines.rs` seuls, T8 pour `vat_xml.rs`, `formulaire_tva.rs`, `concordance_tva.rs`, `routes/vat_periods.rs`.
   - **Temps 2 — le décompte déposé** : AC-C5, AC-D3 à AC-D7, AC-F1 à AC-F4, AC-G7, AC-H1 pour `:641` et la
     conformité ; tâches T6 (reste), T7 (dépôts du gel), T8 (`depots_tva.rs`, `concordance_annuelle.rs`, `errors.rs`),
     T9 à T12 ; dépend du temps 1. Entre les deux commits, le recalcul d'un dépôt TDFN (`delta_entre_instantanes`) ignore
     encore les activités : état de la branche, jamais publié (C-0-1), qu'aucun e2e de dépôt n'exerce avant le temps 2
     (AC-D4 et suivants sont du temps 2).
2. **Si une passe de validation ou de revue voit un défaut recyclé** (né d'une remédiation, ou revenu sous une autre
   forme), **le découpage redevient la règle** : 86-5a-i (temps 1) et 86-5a-ii (temps 2), et l'orchestrateur retire alors
   une autre story de l'epic pour tenir la borne (C-0-15). *Au 2026-12-10, la validation P2 a rendu un MEDIUM recyclé
   (AC-D1, taux obligatoire de l'instantané, né de la remédiation de P1) : signal déclaré à l'orchestrateur, voir le
   Change Log.*

Risque accepté tant que la fiche reste unique : la revue de code relit le transport fichier par fichier (classe 1 de
l'inventaire), et chaque temps passe sa propre revue.

### Audit, RBAC, multi-société, captures

- **Audit** : aucune action neuve ; `report.generated` et `report.exported` inchangés ; les audits des dépôts
  (`vat_return.*`) inchangés ; un refus `VAT_NET_RATE_FROZEN` n'écrit rien (transaction annulée, test AC-F4).
- **RBAC** : aucune route neuve ; exigences existantes (`EXIGENCES_FORMULAIRE_TVA`, `EXIGENCE_DEPOSER`,
  `EXIGENCE_LIRE_DEPOT`) ; écritures des taux nets : Administrateur (86-1b).
- **Multi-société** : activités, taux nets et instantanés lus pour `acces.company_id()` ; tests AC-G2, AC-F4.
- **Captures** : une seule, le refus `VAT_NET_RATE_FROZEN` au dialogue d'un taux net (AC-G7) ; aucune du formulaire
  TDFN (86-5b).

### Gates prescrits (au développement, non lancés à la préparation)

- La story touche `crates/kesh-db/` (dépôts) : **nextest complète, sans ciblage**, au dernier commit de code (et
  pendant la boucle dès qu'un patch touche un dépôt) ; base de gate remise à zéro avant.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`).
- **E2E partiel** : `vat-form.spec.ts` (converti) et la spec de l'écran des activités de 86-2 si AC-G7 la touche ;
  validation XSD consignée au journal si elle ne tourne pas en CI.
- `scripts/gate-ci.sh` et E2E complet : fin d'epic.

### Références

- Conception : § 1.4, § 3.1, § 3.2, § 4, § 5, § 6.1, § 12 *TVA-6* ; addendum du 2026-12-05. Droit : `droit-tva.md`
  § 1, 1.2, 9.1-9.3, 11.5. Registre : C-0-1, C-0-5, C-0-6, C-0-11, Q-0-2.
- Fiches : `83-1a` (AC-9, C-1a-6, générateur), `83-3a` (concordance, C-3a-12), `83-5a`, `83-5b` (C-5b-21),
  `84-1` (instantané, C-1-1, C-1-5), `84-2` (AC-9, `VAT_RATE_FROZEN`), `84-3a`, `84-4a`, `84-5` ; 86-1a, 86-1b, 86-3,
  86-4a, 86-6 ; ex-86-7 et ex-86-8 (sorties de l'epic, C-0-16, C-0-17).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| D-1 | **86-1a** (domaine, dépôts) et **86-1b** (routes) | Tables et colonne de la migration ; `VatCode::activity_id` ; `VatActivity` (`id`, `activity_number`, `label`, `active`) ; `VatNetRate` (`activity_id`, `year`, `method()`, `rate`, `own_rate`) ; `vat_net_rates::list_for_company_year` ; écritures `vat_net_rates::upsert_in_tx`, `delete_in_tx`, `vat_activities::delete_in_tx` sous la sentinelle de société, où la garde AC-F2 s'insère ; module `kesh_vat::droit` et `CONSTANTES_A_CONFIRMER: &[ConstanteAConfirmer]` (patron de tests) ; `activity_number` contrôlé à l'octet par `ActivityId::parse` à l'écriture ; un code employé ne change pas d'activité (`409 VAT_CODE_IN_USE`) ; règle du code d'activité (genre `sale`, chiffre `NULL`, catégorie posée, méthodes ⊆ {`net_tax_rate`, `flat_rate`}, juridiction `CH`). Tout ce qui précède est de 86-1a ; **86-1b** ne fournit que les routes `PUT`/`DELETE …/net-rates/{year}` et `DELETE /vat-activities/{id}` que les e2e d'AC-F4 appellent (la garde est aux dépôts de 86-1a, le mappage `409` à cette story). |
| D-2 | **86-3** | `CodeAvertissementTva::NetRateMissing` et `NetRateMethodMismatch` et leurs chaînes (réemployées, AC-B9) ; aucune activité dans `CodeLu` (C-3-1) ; lignes de vente d'activité en rôle `base` au montant TVA comprise, diminutions au débit (Q-0-2) ; acquisitions et corrections 415 en rôle `base` seul (Q-3-2) — **la ligne de 415 porte le montant de la correction** (Q-5a-1) : si 86-3 ou son manuel disent « base × taux », l'un des deux se corrige à la validation. Recontrôlé à la validation P1 : 86-3 ne dit ni l'un ni l'autre (son AC-3, cas 5, admet la ligne ; son AC-16 dit « saisies en ligne de base ») ; son manuel gagnerait à dire « le montant de la correction » (signalé). |
| D-3 | **86-4a** (serveur) | Documents d'une année TDFN : lignes de vente d'activité en rôle `base`, TVA comprise, sans ligne de TVA ; avoirs au débit du même code ; rien d'autre. |
| D-4 | **86-5b** | Affichage du formulaire TDFN (`suppliesPerActivity`, avertissements neufs et leurs titres, `computedTotals` de la concordance) ; PDF/CSV TDFN (l'export est déjà servi, sans garde : AC-G4, conforme à sa D-1 (a)) ; description de l'écran au manuel. Écarts de forme avec sa D-1 signalés à l'orchestrateur (validation P1) : `suppliesPerActivity` omis en effective (sa lecture « absent ou vide » l'admet), `activityId` omis hors activité, champs d'avertissement (C-5a-26), avertissements des parts hors formulaire (Q-5a-7). |
| D-5 | **86-6** | Réemploie `variante_simple`, `chiffres_de_la_methode`, `contributions_de_ligne_simple`, `totaux_simples`, la lecture des taux nets **paramétrée par `reglage.method`** (déjà ici), la garde du taux net (taux `flat_rate` compris) ; retire `FlatRate` de `motif_d_indisponibilite` ; convertit les cas `flat_rate` des tests. Le comportement avant 2025 (AC-B10, AC-E3 d) est celui que 86-6 AC-13 attend. Les deux avertissements de taux sur une ligne dont le taux est d'une autre méthode (mismatch non bloquant + missing bloquant) répondent à 86-6 AC-8. |
| D-6 | **ex-86-7** (epic « Comptabiliser et payer », fiche `moved`) | Sa D-6 et son piège 1 attendent « impôt calculé dans `amount` » des lignes d'activité de `vat_return_lines` : **écart** — ici `amount = 0` (C-5a-3). Recontrôlé à la validation P1 : sans effet fonctionnel — 86-7 tire le montant de `totals.payable_rounded` (son AC-3) et ne forme sa partie (a) que des lignes `vat_role = tax` (son piège 1) ; le 415 TDFN est en rôle `base`, son `amount` non nul n'y entre pas. Les textes de 86-7 sont à corriger (signalé). Montages TDFN réutilisables (C-5a-24) ; `vat_return_lines.amount` vaut 0 sur les lignes d'activité, à transmettre avec la fiche. |
| D-7 | **ex-86-8** (transitions de méthode, Epic 87, fiche `moved`) | Sa D-2 (sens du 410 et du 415 en effective inchangé) tient : `prealable` n'est pas modifié ; le 415 de la TDFN est un chemin propre. |
| D-8 | **Epic 84** | 84-6a, 84-6b, 84-7 terminées quand la branche reprend la tête de l'Epic 84 : lignes citées recontrôlées (instantané, dépôts, pièces) ; aucune attente neuve. |
| D-9 | **Epic 85** | Aucune attente directe (documents codés : 86-4a). |
| D-10 | **Epic 87** | TDFN + reçu reste `consideration_not_served` (C-0-11). |
| D-11 | **86-2** | Table `VAT_ACTIVITIES_REFUSAL_LABELS` et son test `vat-activities-labels.test.ts` (sa D-3 attend de 86-5a le libellé de `VAT_NET_RATE_FROZEN`, AC-G7) ; dialogue d'un taux net qui affiche le refus. |

## Choix autonomes et questions produit

- **C-5a-1** — **Un seul calcul**, une branche par méthode pour les contributions et les totaux (§ « Le modèle »,
  point 1). Alternative : `calculer_formulaire_simple` séparé (doublerait filtres et assemblage). Réversible.
- **C-5a-2** — Les contributions par activité portent le chiffre interne `CHIFFRE_PAR_ACTIVITE` (322, à confirmer) et
  `activityId` ; le numéro n'est jamais écrit dans le XML. Alternative : un chiffre par activité (310 + rang : instable
  si une activité se désactive). Réversible tant qu'aucun décompte TDFN n'est déposé.
- **C-5a-3** — L'impôt TDFN (activités, acquisitions) se calcule **par agrégat**, jamais par ligne (DECIMAL(19,4) de
  `vat_return_lines`, identité avec la crate) ; `totaux_simples` est la seule somme. Alternative : impôt par ligne,
  arrondi (arrondi intermédiaire interdit, § 5).
- **C-5a-4** — Le 415 de la TDFN compte le **montant de la ligne** de correction (`débit − crédit`), sans taux
  (Q-5a-1). Alternative : base × taux légal (sous-centime → `422` au XML, qui exige le centime pour le 415).
- **C-5a-5** — Drapeau `hors_comptes_de_tva` sur la contribution et `effet_sur_les_comptes`, seule règle lue par la
  concordance. Alternative : passer le rôle de la ligne à la concordance (plus fragile, deux lectures).
- **C-5a-6** — Concordance TDFN : membre « formulaire » = effets sur les comptes (nul) ; `method` et `computedTotals`
  ajoutés ; aucun genre d'écart neuf. Alternative : ne pas servir la concordance en TDFN (contraire au tableau de
  l'epic).
- **C-5a-7** — Un seul avertissement bloquant neuf, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, pour les lignes que la
  méthode de l'année ne sait pas compter (ligne `tax` en TDFN, vente imposable sans activité, correction 410/420, code
  d'activité non valide pour la méthode ; code d'activité en effective). Alternative : `BOX_UNRESOLVED` (moins
  parlant) ou un code par cas.
- **C-5a-8** — `VAT_NET_RATE_METHOD_MISMATCH` non bloquant **et** `VAT_NET_RATE_MISSING` bloquant quand le taux de
  l'année est d'une autre méthode (aligné sur 86-6 AC-8) ; chaînes de 86-3 réemployées.
- **C-5a-9** — `activityId` sur l'avertissement du formulaire et sur l'avertissement d'instantané (additif).
- **C-5a-10** — Avant 2025 : formulaire servi, XML refusé par la crate (`SIMPLE_METHOD_BEFORE_2025`), donc aucun
  dépôt ; aucun motif neuf (Q-5a-6).
- **C-5a-11** — Export PDF/CSV d'une année TDFN : **servi sans garde** par le même service que le formulaire, dans la
  mise en page effective jusqu'à 86-5b ; état intermédiaire de la branche, jamais publié (C-0-1), traité comme l'écran.
  *(Amendé à la validation P1 : la fiche posait un `409 method_not_served` provisoire, que 86-5b ne prévoyait pas de
  lever — sa D-1 (a) attend l'export « servi du même coup, sans geste » — et que la conception ne pose pas.)*
  Alternatives : la garde provisoire (refus hors conception, à lever par une autre story) ; servir le CSV dès ici
  (scinderait l'export entre deux stories). Réversible.
- **C-5a-12** — Instantané : champs additifs à `#[serde(default)]`, format `1` gardé (patron 84-5).
- **C-5a-13** — `rate_category = NULL` sur les lignes d'instantané d'un code d'activité : `VAT_RATE_FROZEN` ne gèle
  pas un taux légal qui ne fait aucun chiffre TDFN (acquisitions TDFN gelées comme avant). Alternative : sur-gel
  accepté (contraire à « refuser seulement l'impossible »).
- **C-5a-14** — `VAT_NET_RATE_FROZEN` lu par valeur dans les instantanés déposés de l'année (aucune migration, aucune
  relecture de `vat_codes`, C-1-1 de l'Epic 84) ; gèlent `rate` et `method`, et la suppression ; `own_rate`,
  `granted_on`, `afc_reference` restent libres.
- **C-5a-15** — Aucun champ `edit_permission` ni « figé » sur les taux nets : non pertinent (ce ne sont pas des
  écritures ; le `409` suffit). Son libellé à l'écran des activités est ajouté ici (AC-G7), comme 86-2 l'attend (D-3
  de 86-2). *(Amendé à la validation P1 : la fiche renvoyait au traitement générique de 86-2.)*
- **C-5a-16** — `suppliesPerActivity` du formulaire est `Option` (absent en effective : JSON effectif inchangé).
- **C-5a-17** — `chiffres_de_la_methode` est la seule correspondance « méthode → chiffres » ; ordre TDFN = ordre
  relatif de `CHIFFRES_DU_FORMULAIRE`.
- **C-5a-18** — Tests qui attendaient `method_not_served` pour la TDFN : convertis en service ; cas `flat_rate`
  gardés (86-6) ; l'étape (7) de `vat-form.spec.ts` passe à une année en **contre-prestations reçues** (motif
  `consideration_not_served`, durable jusqu'à l'Epic 87) au lieu d'une année TDFN.
- **C-5a-19** — Frontend : trois entrées de données dans `VAT_FORM_WARNING_LABELS` pour la garde G33 (f), rien
  d'affiché ; état intermédiaire de l'écran accepté (l'epic entre dans `main` entier).
- **C-5a-20** — `variante_simple` écrite complète ici (le bras `FlatRate` est une correspondance pure) ; le service
  reste gardé par le motif.
- **C-5a-21** — Une activité figure dans `suppliesPerActivity` dès qu'une ligne y contribue, base nette nulle
  comprise (affichage, gel) ; tri par numéro à l'octet. Elle passe aussi au XML (`turnover` 0), que TVA-0005 et le
  XSD admettent (test AC-E3).
- **C-5a-22** — Le taux net d'une ligne se lit pour l'année de sa date (égale à l'année du réglage pour toute période
  servie).
- **C-5a-23** — Rien d'autre ne change en méthode effective que l'avertissement des lignes de code d'activité ; test
  JSON à l'octet.
- **C-5a-24** — Montages TDFN réutilisables par 86-6 et par l'epic « Comptabiliser et payer » (ex-86-7) : `crates/kesh-api/tests/common/tdfn.rs` (année TDFN,
  activités, taux nets, ventes d'activité, décompte déposé), déclaré dans `tests/common/mod.rs`.
- **C-5a-25** (validation P1) — La `valeur` au registre `CONSTANTES_A_CONFIRMER` d'une constante tableau est son
  `format!("{:?}")` (un tableau n'a pas de `to_string()`, que le patron de 86-1a compare). Alternative : ne pas
  inscrire la liste au registre (contraire à C-0-6). Réversible.
- **C-5a-26** (validation P1) — Formes alignées sur ce que 86-5b attend quand c'est sans coût : `box` sur les lignes
  par activité du formulaire, de l'instantané, du delta et de la concordance annuelle ; `label` sur le delta ; `rate`,
  `ownRate`, `tax` à `null` quand le taux manque (AC-B5) ; écarts du brouillon périmé sous `list:
  "suppliesPerActivity"` (AC-D7). Non repris : le numéro et le libellé de l'activité recopiés sur chaque
  avertissement (l'écran les lit par `activityId` dans `suppliesPerActivity`, où l'activité figure toujours), les noms
  `year`/`rateMethod` (le formulaire garde `date`, `expected`, `found` de 83-1a) ; `suppliesPerActivity` et
  `activityId` omis plutôt que `null`/vides en effective (JSON effectif identique à l'octet, AC-B8). Réversible avant
  développement.

- **C-5a-27** (validation P2) — Dans l'instantané (AC-D1), le delta (AC-D3) et la concordance annuelle (AC-C5), `rate`,
  `ownRate` et `tax` d'une activité sont **facultatifs** (`null` quand aucun taux net de l'année n'est de la méthode),
  comme au formulaire (AC-B5) : l'instantané se tire aussi du grand livre par la concordance annuelle, qui ne filtre
  aucun avertissement bloquant ; un taux obligatoire y aurait rendu un `500` sur une lecture. Le dépôt, lui, ne passe
  jamais l'instantané sans taux (XML d'essai refusé). Alternative : refuser la concordance annuelle d'une année
  dont une activité n'a pas de taux (refus que ni la conception ni l'Epic 84 ne posent). Réversible avant
  développement.

- **Q-5a-1** — **Le 415 en TDFN** : la ligne de correction (rôle `base`, seul possible) porte-t-elle le montant de la
  correction ou une base à multiplier par le taux légal ? *Réponse retenue en attendant* : le montant de la correction
  (le 415 se déclare au centime, et aucune ligne de TVA ne peut le porter en TDFN) ; à confirmer avec le décideur TVA ;
  manuel et `docs/api-external.md` le disent.
- **Q-5a-2** — **La liste des chiffres TDFN depuis 2025 et le numéro des chiffres par activité** (§ 11.5) : *réponse
  retenue* : `CHIFFRES_FORMULAIRE_SIMPLE` d'après les éléments de `simpleTaxRateMethod` ; `CHIFFRE_PAR_ACTIVITE = 322`,
  interne ; constantes à confirmer.
- **Q-5a-3** — **Diminutions au 235** (Q-0-2) : *réponse retenue* : oui (`DIMINUTIONS_SIMPLE_AU_235 = true`), le
  chiffre de l'activité net des diminutions ; TVA-0005 tient dans les deux cas.
- **Q-5a-4** — **Acquisitions en TDFN** : impôt au taux légal à la date, sans déduction (la TDFN ne déduit aucun impôt
  préalable, art. 37 LTVA). *Réponse retenue* : oui (Q-3-2).
- **Q-5a-5** — **Une vente imposable sans activité en TDFN** (code `OPTION`, chiffre 205, valide pour les trois
  méthodes au jeu suisse) : la méthode simple n'a pas d'`opted` ; *réponse retenue* : ligne non comptée, avertissement
  bloquant — une vente imposable en TDFN porte un code d'activité (cohérent avec Q-3-1).
- **Q-5a-6** — **Une année TDFN avant 2025** : *réponse retenue* : formulaire calculé, fichier refusé (la norme ne sert
  `simpleTaxRateMethod` qu'à partir de 2025 ; `netTaxRateMethod` hors conception) ; dit au manuel.
- **Q-5a-7** (validation P1) — **Les avertissements des parts et de la caducité** (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`,
  `VAT_NET_RATE_LAPSED`, 86-3) **au formulaire** ? 86-5b (D-1 (d)) les attend dans `CodeAvertissementFormulaire::ALL`.
  *Réponse retenue* : non — ils portent sur l'**année** (part du chiffre d'affaires annuel, trois années de suite),
  le formulaire sur une **période** ; ils ne bloquent rien ; la route `GET /vat-activities/shares?year=` (86-3) les
  sert déjà, et l'écran du formulaire peut l'appeler (le tableau de l'epic place leur **affichage** à 86-5b, non leur
  calcul au formulaire). Les ajouter recalculerait les parts annuelles à chaque formulaire. Signalé à l'orchestrateur.
- **Q-5a-8** (validation P1) — **Une correction TDFN quand l'année change de méthode.** En TDFN, la ligne de base d'une
  correction porte le montant compté au 415 (Q-5a-1) ; en méthode effective, la même ligne est « sans contribution
  admise » (`SANS_CONTRIBUTION_ADMISE`, `vat_form.rs:726`), le 415 venant de la ligne de TVA. Le réglage d'une année
  sans décompte déposé peut changer de méthode (seul `VAT_YEAR_FILED` l'interdit, `vat_settings.rs:344`) : une
  correction saisie en TDFN ne se compte alors plus, **sans avertissement**, dans l'année repassée en effective ; à
  l'inverse, une correction saisie en effective porte une ligne de TVA, bloquante en TDFN (point 3), qui la signale.
  *Réponse retenue* : limite écrite (manuel, AC-H1 ; notes de version) ; aucun avertissement neuf en effective
  (C-5a-23) ; ex-86-8 (Epic 87), qui traitera le changement de méthode, est invitée à lister ces lignes au dialogue des
  transitions (signalé à l'orchestrateur). Le sens du 415 en TDFN lui-même reste à confirmer avec le décideur TVA (Q-5a-1) : les
  codes de correction du jeu suisse visent la double affectation et la part privée (art. 30, 31 LTVA,
  `codes-tva-final.md`), corrections de l'impôt préalable que la TDFN, sans impôt préalable, n'a peut-être pas.

## Notes de version (à assembler à la release)

- **Ajouté** — Le formulaire de décompte de la TVA, sa concordance, son fichier XML et les dépôts (premier dépôt,
  rectificatif, concordance annuelle) pour une année décomptée selon la **méthode des taux de la dette fiscale nette**
  (TDFN), dès 2025 : chiffre 200 TVA comprise, un chiffre par activité au taux net de l'année, impôt sur les
  acquisitions, corrections 415.
- ⚠️ **Changé (contrat de l'API)** — `GET /vat-periods/{year}/{period}/form`, `…/concordance`, `…/xml`, la concordance
  annuelle et `vat-returns` servent une année en TDFN (`200` au lieu de `409 VAT_FORM_UNAVAILABLE`,
  `method_not_served`) ; la réponse du formulaire porte `suppliesPerActivity`, des contributions `activityId` et
  `outsideVatAccounts` ; la concordance porte `method` et `computedTotals` ; trois avertissements neufs
  (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, `VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`) ; les `details` de
  `409 VAT_RETURN_STALE` portent des écarts `rates[]` de `list: "suppliesPerActivity"`. L'export `…/form/export` sert
  aussi une année TDFN ; sa mise en page TDFN suit (86-5b).
- ⚠️ **Changé (contrat de l'API)** — `409 VAT_NET_RATE_FROZEN` : le taux net d'une année dont un décompte déposé compte
  une ligne de l'activité ne se modifie plus et ne se supprime plus.
- **Changé** — En méthode effective, une ligne d'un code d'activité n'est plus comptée comme une vente au taux légal :
  elle porte un avertissement bloquant. Un taux légal n'est plus figé par une ligne de vente d'activité comptée en TDFN.
  Le brouillon périmé d'un décompte TDFN liste ses écarts par activité.
- **Limites** — Les chiffres du formulaire TDFN de 2025 et le sens du 415 en TDFN sont à confirmer ; une année TDFN
  antérieure à 2025 n'a pas de fichier XML ; une correction saisie en TDFN ne se compte plus si l'année repasse en
  méthode effective (Q-5a-8). Le PDF et le CSV d'une période TDFN gardent la mise en page effective jusqu'à 86-5b,
  publiée dans la même release.

## Dev Agent Record

### Agent Model Used

(à remplir au développement)

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`bmad-create-story`, mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, contexte frais). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  9 MEDIUM, 11 LOW**, tous de la fiche d'origine (aucune passe antérieure, donc aucun recyclage). MEDIUM : (M1)
  dérogation à la règle de splitting non tenable au sens du `CLAUDE.md` → section réécrite, **signal de splitting**
  déclaré, découpage 86-5a-i / 86-5a-ii proposé ; (M2) garde `409` de l'export (C-5a-11, AC-G4) contraire à la D-1 (a)
  de 86-5b et à la conception → garde retirée, export servi dans la mise en page effective jusqu'à 86-5b, test de
  robustesse ; (M3) taux net absent : `LigneParActivite.rate` non facultatif, comptage ambigu → `rate`, `ownRate`,
  `tax` facultatifs, ligne comptée au 200 et à l'activité, instantané à taux obligatoire (AC-B5, AC-D1, point 3) ; (M4)
  boucle du calcul (`vat_form.rs:1022-1043`) absente de l'inventaire : une contribution d'activité serait allée à
  `supplies_per_rate`, et le cumul `effet_sur_les_totaux` rendrait `inputTax = −415` → routage écrit, `supplies_per_rate`
  vide en TDFN, M14, M16 ; (M5) brouillon périmé (`depots_tva.rs:452`, `EcartParTaux.category: String`) non traité, la
  ligne `:472` étant rangée sous AC-D6 → AC-D7, M15 ; (M6) libellé `VAT_NET_RATE_FROZEN` à l'écran des activités attendu
  par la D-3 de 86-2 → AC-G7, D-11, une capture ; (M7) AC-E3 (b) : période TDFN trimestrielle non constructible par
  l'API (`vat_settings.rs:217-218`) → test unitaire ; (M8) 415 TDFN porté par la ligne de base, perdu en silence si
  l'année repasse en effective → Q-5a-8, limite au manuel et aux notes, signalé à 86-8 ; (M9) formes attendues par 86-5b
  (D-1 b, d, e) → `box`, `label`, champs de la concordance annuelle, C-5a-26, Q-5a-7 (avertissements des parts hors
  formulaire). LOW remédiés : `valeur` d'une constante tableau au registre (C-5a-25) ; signature de `vers_vat_return`
  et `AppError::Internal` (AC-E1) ; construction de `CodeDuFormulaire` par `vat_lines::code_du_formulaire` (AC-G2, T7) ;
  décomptes d'AC-B7 et AC-B8 recomptés ; AC-G3 (`vat_form_tests.rs:268` inchangé, `:772` en taux forfaitaire) ;
  `method` déjà dans la réponse ; lignes 2458-2466 et 2877 de `docs/api-external.md` ; correction sans chiffre ;
  réemploi de `contributions_de_vente` (DRY) ; chemin de `i18n-keys.test.ts` ; écart avec 86-7 D-6 recontrôlé (sans
  effet fonctionnel, signalé). Symptômes grepés par la valeur dans la fiche (`409`, `garde`, `rate: Decimal`, `23`,
  `20`, `angle mort`, `Dérogation`). Statut laissé `drafted` (des MEDIUM ont été rendus).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée, contexte frais). Décompte avant remédiation : **0
  CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**. MEDIUM : (M1, **recyclé** — né de la remédiation P1 du MEDIUM « taux net absent »)
  l'instantané à `rate`, `ownRate`, `tax` obligatoires rendait `AppError::Internal` (`500`) sur la concordance annuelle
  (`concordance_annuelle.rs:111`, `:168`, `:190`, qui tire l'instantané du grand livre sans filtrer les avertissements
  bloquants) pour une année TDFN dont une activité n'a pas de taux net → champs facultatifs (AC-D1, AC-D3, AC-C5), C-5a-27,
  test e2e, M17 ; (M2, **de la remédiation P1**, texte provisoire en attente d'arbitrage) la section de splitting
  déclarait un signal sans les deux contreparties de C-0-15 et sa coupe plaçait AC-D1/AC-D2 dans le second temps alors que
  le XML d'un brouillon se tire de l'instantané → section réécrite (dérogation C-0-15, deux temps ordonnés, AC-D1/AC-D2
  au temps 1, découpage rétabli sur défaut recyclé). LOW remédiés : recompte d'AC-B7 faux (20 → **12** constructions
  littérales d'`EntreeFormulaire`, neuf en tests, trois signatures écartées — recompté par `grep -rnE`) ; renvois précisés
  (86-1a/86-1b, 86-4a, ex-86-7 et ex-86-8, C-0-16 et C-0-17) ; migrations d'autres epics (reprise de 86-1 P1) ; ce que la
  TDFN compte pour une base d'acquisition (Q-4-5), diminution d'exportation (reste codée, réduit le 220), diminution non
  codée (jamais lue, reprise par le recodage) — reprises de 86-4 P1 et P2 ; exemple de repli du libellé de
  `VAT_NET_RATE_FROZEN` (retiré par 86-2, sinon ici). Vérifié sans rien à remédier : chaque ligne citée par P1 relue au
  code (`vat_form.rs:398-412`, `:1022-1043`, `:726`, `:189-197`, `:542`, `:1453` ; `vat_xml.rs:594`, `:718` ;
  `depots_tva.rs:452-488`, `:211-222`, `:1090-1102` ; `vat_settings.rs:217-218`, `:344` ; `concordance_annuelle.rs:720-735`),
  garde de l'export retirée (cohérente avec 86-5b D-1 (a)), exemple chiffré (200 = 13 500, 299 = 12 000, 500 = 886.00),
  Q-5a-7 (écart avec 86-5b C-5b-9 signalé). Symptômes grepés par la valeur dans la fiche : `rate`/`ownRate`/`tax`
  obligatoires, `obligatoire`, `20`/`17`, `86-1`, `86-4`, `86-7`, `86-8`, `signal de splitting`. Statut laissé `drafted`
  (des MEDIUM ont été rendus).
