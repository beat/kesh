# Story 86-5b — Formulaire TDFN, l'écran

Status: ready-for-dev

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en mode non interactif, sur `epic/tva-6-tdfn` (tête
`403b05fe3`, partie de `epic/tva-4-depots` `75f6a73c5` : Epics 81, 82, partie « gels » de l'Epic 88, Epic 83 jusqu'à
83-5b, stories 84-1 à 84-5). Aucune fiche sœur de l'Epic 86 n'existait à l'écriture : ce que cette story attend de
86-1, 86-2, 86-3, 86-5a et 86-6 est à la section « Dépendances », par les noms partagés du fichier d'epic et les noms
proposés ici ; tout se recontrôle à la validation et à l'étape 0 du développement (T0). Les choix sont numérotés
`C-5b-<n>`, les questions produit `Q-5b-<n>` ; l'orchestrateur les reporte au registre. Lignes citées : tête
`403b05fe3`. -->

## Story

En tant qu'**assujetti à la TVA qui décompte selon la méthode des taux de la dette fiscale nette (TDFN)** (ou son
comptable),
je veux que l'écran *Mensuel → Décompte TVA* me montre, pour une période d'une année en TDFN, **le formulaire par
activité** — numéro et libellé de l'activité, taux net de l'année, chiffre d'affaires **TVA comprise**, impôt —, le
**détail des lignes** qui font chaque chiffre, les **avertissements** propres à la TDFN (taux net manquant, qui empêche
de calculer et de déposer ; part d'une activité au-delà du seuil ; taux devenu caduc), et que le **PDF**, le **CSV**,
le **dépôt**, le **rectificatif**, la **concordance annuelle** et les **pièces** fonctionnent comme en méthode
effective,
afin de contrôler mon décompte TDFN contre mes livres, de le déposer depuis Kesh et d'en garder la trace, sans changer
de parcours.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-5b** du découpage du kickoff (C-0-5) :
  l'écran ; le serveur est 86-5a1 (formulaire, concordance de période, XML, instantané) et 86-5a2 (dépôts, delta,
  concordance annuelle, brouillon périmé), découpage de 86-5a (C-0-18). Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`.
- **Modules touchés** (règle de splitting préventif) : `frontend` (paquet npm : `lib/features/vat-form/`,
  `lib/features/vat-returns/`, `lib/shared/utils/vat-method-label.ts`, specs E2E ; il **lit** `lib/features/vat-activities/`
  de 86-2 et 86-3 sans l'écrire), `kesh-i18n` (quatre catalogues seulement), `kesh-report` (PDF et CSV du formulaire : c'est là que
  l'Epic 83 les produit), `kesh-api` (libellés du PDF, `routes/vat_periods.rs` ; garde G33 de
  `tests/textes_coherents.rs`). **Quatre crates et paquets, mais plus de cinq modules métier** (`vat-form`, `vat-returns`
  et `shared` du frontend, `kesh-report`, `kesh-api`, `kesh-i18n`) : la dérogation C-0-15 s'applique (section
  « Dérogation à la règle de splitting »). `docs/` n'est pas un module (manuel FR, `docs/api-external.md`). Aucune
  ligne de `kesh-core`, de `kesh-db` ni de `kesh-vat`.
- **Aucune migration.** **Aucun changement de contrat de l'API JSON** (l'écran consomme ce que 86-5a1 et 86-5a2 servent) ;
  ⚠️ **changement du fichier CSV exporté** : une colonne `Activité` ajoutée **en dernière position** (C-5b-7) ;
  le PDF d'une année en TDFN change de forme (sections par activité).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.
- **Contrôles visibles** : oui (lignes par activité, détail, avertissements, raisons des boutons inactifs, vues du
  dépôt) → captures d'écran (AC-21).

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt), § 1.4, § 3.1, § 5, § 6 ; `droit-tva.md` § 1, 1.1, 9.1 à 9.3,
§ 11 (point 5) ; fichier d'epic (principes 1 à 6, noms partagés).

1. **En TDFN et en taux forfaitaire** (`simpleTaxRateMethod`, depuis 2025) : « 200 est le chiffre d'affaires **TVA
   comprise** (eCH-0217, ch. 3.2). Les chiffres par activité donnent la base TVA comprise × le taux net de l'année.
   Viennent ensuite 415 (corrections) et 500. *La liste exacte des chiffres TDFN depuis 2025 est à confirmer* »
   (§ 3.1 ; `droit-tva.md` § 11, point 5 : les formulaires 550 et 0550 de l'AFC ne s'ouvrent pas). Les chiffres
   300 à 379 portent « les prestations par taux, ou par activité en TDFN dès 2025 » (`droit-tva.md` § 9.2) ; TVA-0005 :
   « le chiffre 299 égale la somme des chiffres 3xx » (§ 9.3).
2. **Aucun impôt préalable** en TDFN : « Die Ermittlung der Vorsteuer entfällt » (`droit-tva.md` § 1).
3. **Sorties** : « un écran, un PDF au format du formulaire, un CSV des lignes comptées chiffre par chiffre, et le
   XML » (§ 3.1). Le XML est à 86-5a1 (`simpleTaxRateMethod`, variante `NetTaxRate`) ; l'écran en garde le bouton.
4. **Avertissements** (fichier d'epic, principe 4 ; § 1.4) : la part d'une activité au-delà de 10 % sans taux propre
   et la caducité d'un taux (art. 86 al. 1 et 4 OTVA) **avertissent** ; une ligne d'activité sans taux net pour son
   année « rend le formulaire de la période non calculable (avertissement bloquant qui nomme l'activité) » ;
   `VAT_NET_RATE_METHOD_MISMATCH` avertit d'un taux d'une autre méthode que celle de l'année.
5. **Dépôt, gel, rectificatif, concordance annuelle, pièces** (§ 6, Epic 84) : mêmes gestes en TDFN ; l'instantané
   porte la méthode (`vat_returns.method` admet les trois méthodes, 84-1). 86-5a1 (instantané) et 86-5a2 (dépôts) y branchent la TDFN ; cette story
   **affiche** ce que l'instantané porte, sans changer de parcours.
6. **Générique** (principe 1) : aucun nom de code du jeu suisse, aucun numéro de chiffre TDFN écrit dans l'écran ; les
   chiffres, les taux nets et les activités viennent de la réponse. L'écran est écrit pour les **deux méthodes
   simples** (`net_tax_rate`, `flat_rate`) : le taux forfaitaire, non servi à la sortie de l'Epic 86 (ex-86-6, epic de
   suite, C-0-18), s'y branchera sans reprise de l'écran (C-5b-11).

## État du code lu (tête `403b05fe3`)

### L'écran du décompte (Epic 83, 83-2b et 83-3b ; Epic 84, 84-3b, 84-4b, 84-5)

- **Page** `frontend/src/routes/(app)/vat/+page.svelte`, composant `frontend/src/lib/features/vat-form/VatFormScreen.svelte`
  (653 lignes) : état dans l'adresse (`vat-form-url.ts`), lecture de `…/form` à chaque changement du couple
  (année, période) `:131-171`, refus `409 VAT_FORM_UNAVAILABLE` lu en `unavailable` `:147-154` et affiché `:595-605`
  (motif `method_not_served` : libellé de la méthode et « pas encore produit ») ; en-tête « Méthode » par
  `vatMethodLabel(list.method)` `:554-569` (déjà générique) ; boutons PDF et CSV `:571-585` (`downloadVatForm`,
  `vat-form.api.ts:205-216`) ; bouton XML `VatFormXmlExport` `:586-589` ; avertissements `VatFormWarnings` `:616` ;
  les trois sections `VatFormFigures` `:625-638` ; détail `VatFormBoxDetail` `:640-642` ; lignes non comptées
  `VatFormUncounted` `:644` ; concordance `VatConcordanceSection` `:646` ; section du dépôt `VatFilingSection`
  `:530-539`, qui reçoit `filingFormState` `:455-461` (`served`, `blocking`, `provisional`, `unavailableReason`,
  `error`).
- **Types** `vat-form.types.ts` : `VatForm` `:158-171` (`method`, `figures`, `suppliesPerRate`, `acquisitions`,
  `totals`, `lines`, `warnings`, `corrections?`, `nonDeductible?`) ; `VatFormRateLine` `:66-72` (`box`, `category`,
  `rate`, `base`, `tax`) ; `VatFormContribution` `:85-90` (`box`, `rate`, `part`, `amount`) ; `VatFormWarning`
  `:114-123` (`code`, `lineId?`, `category?`, `date?`, `box?`, `expected?`, `found?`, `blocking`). **Aucun champ
  d'activité.**
- **Les trois sections** `VatFormFigures.svelte` (219 lignes, extraites par 84-3b, C-3b-4) : props `:28-44`
  (`figures`, `suppliesPerRate`, `acquisitions`, `totals`, `roundPayableTo5ct`, `interactive`, `testIdPrefix`,
  `isOpen`, `onOpenDetail`, `afterTax`) ; section II `:122-195` : lignes par taux des ventes puis des acquisitions
  `:135-163` (colonnes Chiffre, Libellé, Taux, Prestations, Impôt ; l'impôt est le bouton de détail), total 399
  `:164-168`, chiffres de la section II `:169-175`, **total 479 toujours rendu** `:176-180`, solde `:181-185`.
  Réemployées par `VatFilingPanel.svelte:493-496` (brouillon figé) et `VatReturnFiledView.svelte:66-69` (version
  déposée), qui passent les champs de l'instantané.
- **Détail d'un chiffre** `VatFormBoxDetail.svelte` : `detailTarget(form, box, rate)` `:25-35` (un chiffre de
  `figures` hors totaux, ou une ligne par taux trouvée **par chiffre et taux**) ; `contributionsTo` `:38-47` ; titre
  `vat-form-detail-title` `:112` ; mode `single` (une colonne) ou `split` (base, impôt) `:129`.
- **Adresse** `vat-form-url.ts` : ordre canonique `year`, `period`, `box`, `rate`, `returnId` `:7-11` ; `rate` lu
  seulement avec `box` `:53` ; `build(parse(u)) === u` pour toute adresse canonique.
- **Libellés** `vat-form-labels.ts` (164 lignes) : forme imposée par la garde G33 (e) et (f) de
  `crates/kesh-api/tests/textes_coherents.rs` `:5454` et suivantes (constantes sur une ligne, tables à une entrée par
  ligne, sans commentaire) ; `VAT_FORM_TOTAL_BOXES` `:40` ; `VAT_FORM_WARNING_LABELS` `:57` (neuf codes, ordre
  de `CodeAvertissementFormulaire::ALL`) ; `vatFormRateLineLabel` `:93` ; `splitFigures` `:145-155`.
- **Avertissements** `VatFormWarnings.svelte` (103 lignes) : bandeau « Ce décompte laisse des lignes non comptées »
  pour **tout** bloquant `:55-58` ; lien « voir les lignes non comptées » pour **tout** groupe bloquant `:65-73` ;
  entrée sans ligne : « ne vise aucune ligne du formulaire » `:93`. Message détaillé `VatFormWarningDetail.svelte`
  (trois codes, `switch`). `VatFormXmlExport.svelte:43-46` : bouton inactif sur tout bloquant, raison « laisse des
  lignes non comptées ». `VatFilingPanel.svelte:127-131` : *Préparer le dépôt* inactif sur `formState.blocking`, raison
  `vat-returns-prepare-blocking`, et lien « voir les lignes non comptées » `:439-441`.
- **Dépôt** (`lib/features/vat-returns/`) : `vat-returns.types.ts` — `VatReturnDetail` `:85-118` (`method`, `figures`,
  `suppliesPerRate`, `acquisitions`, `totals`, `delta?`) ; `VatReturnDelta` `:154-171` (`suppliesPerRate:
  VatReturnDeltaRate[]`) ; `VatReturnStaleDetails.rates` `:221-238` (`list` vaut `suppliesPerRate` ou
  `acquisitions`, côté serveur `crates/kesh-api/src/services/depots_tva.rs:209`, `:472`) ; `VatAnnualReconciliation`
  `:354-376` (`suppliesPerRate: VatAnnualRateLine[]`) ; `VatFilingFormState` `:383-394`. Composants qui lisent les
  lignes par taux : `VatReturnDelta.svelte:28-31` (`tauxChanges`), `VatAnnualReconciliation.svelte:94-95`
  (`nonZeroRateLines`, `vat-annual.ts:49-51`) et `:286-298` (`lignesParTaux`), `VatReturnFileDialog.svelte:179-181`
  (`libelleDuTaux`) et `:320-337` (écarts par taux d’un brouillon périmé). **Aucun ne lit de ligne par activité.**
  Les pièces (84-6b, `VatReturnDocumentsPanel.svelte`, fiche `ready-for-dev`, pas encore sur la branche) ne lisent
  aucun chiffre : indépendantes de la méthode.
- **Libellé de méthode** `frontend/src/lib/shared/utils/vat-method-label.ts:31` (`vatMethodLabel`) : déjà les trois
  méthodes. Aucun prédicat « méthode simple ».
- **Répartition des chiffres en sections** `vat-form-labels.ts:145-155` (`splitFigures`, `findIndex` `:146`) : la section II commence au
  premier chiffre égal à `VAT_FORM_TAX_SECTION_FIRST_BOX` (**400**, `:36`) ; **sans 400, `findIndex` rend `-1`** et
  tout `figures` (hors autres flux) tombe en section I, 415, 500 et 510 compris. La liste TDFN de 86-5a1
  (AC-2 et AC-3 de 86-5a1, `CHIFFRES_FORMULAIRE_SIMPLE`, 200 à 299, 415, 500, 510, 900, 910 : ni 400, ni 405, 410, 420) la met en défaut.
  Totaux : `VatFormFigures.svelte:164-168` (399, **toujours rendu**), `:176-180` (479, toujours rendu).
- **Concordance** `VatConcordanceSection.svelte` et `vat-concordance.types.ts:87-95` (`VatConcordance` : `period`,
  `status`, `form`, `ledger`, `difference`, `discrepancies`, `designatedAccountMismatches`) : ni `method` ni
  `computedTotals`, que 86-5a1 ajoute à la réponse (AC-15 de 86-5a1, ex-AC-C2).
- **Tri du CSV** `crates/kesh-report/src/csv.rs:1388-1395` (`rang_du_chiffre`) : lit `CHIFFRES_DU_FORMULAIRE` (liste
  de la méthode effective) ; 86-5a1 le laisse à cette story (inventaire de 86-5a1, classe 2).
- **Colonnes du PDF** `crates/kesh-report/src/pdf/vat_form.rs:424-436` (`en_tete_de_colonnes`) : lit déjà
  `labels.column_rate` et `labels.column_base` ; `libelles_du_pdf` (`vat_periods.rs:424-490`) les résout aux clés
  `vat-form-column-rate` et `vat-form-column-base` (catalogue fr-CH `:5571-5572`, « Prestations »).
- **Aides E2E** `frontend/tests/e2e/helpers/vat-form-fixtures.ts` (`creerCompte`, `compteDeRole`, `saisir`,
  `codesDeRecette`, `fileVatReturnViaApi`) : aucune aide d'activité, de taux net ni de période TDFN.

### Les exports (Epic 83, 83-2a, 83-3b) — produits par `kesh-report`, branchés par `kesh-api`

- **Route** `crates/kesh-api/src/routes/vat_periods.rs` : `export_vat_period_form` `:119-180` — refus du formulaire par
  le service tracé `rapports::formulaire_tva_rapport` (le même que `…/form` : **une année servie par 86-5a1 l'est aussi à
  l'export**, sans geste ici), puis rendu `render_vat_form_pdf` ou `render_vat_form_csv`, trace `report.exported`.
  `libelles_du_pdf` `:424-490` résout les libellés du PDF : titre **fixe** `vat-form-pdf-title` (« … méthode
  effective ») `:449`, un libellé par élément de `supplies_per_rate` `:464-468`, par code d'avertissement présent
  `:443-447`.
- **PDF** `crates/kesh-report/src/pdf/vat_form.rs` (758 lignes) : `VatFormPdfLabels` `:67-125` ; section II
  `dessiner_section_impot` `:467-585` — lignes de `supplies_per_rate` `:470-473`, acquisitions, total 399, chiffres de
  la section II, **total 479 toujours imprimé** `:497-503` (constante à `:499`), solde ; avertissements `dessiner_avertissements` `:382-405`
  (titres par code de `CodeAvertissementFormulaire::ALL` présent : un code neuf s'y imprime dès qu'il a son titre).
  Tests `crates/kesh-report/src/pdf/vat_form/tests.rs` (extracteur `crate::texte_pdf`, fixtures
  `crates/kesh-report/src/vat_form_fixture.rs`).
- **CSV** `crates/kesh-report/src/csv.rs` : en-tête `EN_TETE_FORMULAIRE_TVA` (19 colonnes) `:1347-1367` ;
  `render_vat_form_csv` `:1409-1505` — un enregistrement par contribution, trié par `(rang_du_chiffre, taux
  décroissant, ligne, contribution)` `:1446-1452`. Documenté dans `docs/api-external.md:2471-2508`.

### Ce que la story ne trouve pas, et attend de 86-5a1 et 86-5a2

Rien, à la tête lue, ne porte les **chiffres par activité** : ni `kesh-core` (`FormulaireTva`,
`crates/kesh-core/src/accounting/vat_form.rs:810-833`, sans `supplies_per_activity`), ni les instantanés, ni les codes
d'avertissement TDFN. La forme attendue est celle que fixent les fiches 86-5a1 et 86-5a2, nées du découpage de 86-5a (C-0-18 ; section
**Dépendances**, D-1 ; AC-6, AC-9, AC-10, AC-15, AC-18 de 86-5a1 ; AC-1, AC-3, AC-7 de 86-5a2 ; C-5a-26, C-5a-27 ; Q-5a-7),
en miroir des lignes par taux (C-5b-1) : `suppliesPerActivity` **omis en effective**, `rate`, `ownRate` et `tax`
**`null`** quand aucun taux net de l'année n'est de la méthode, avertissements qui ne portent que `activityId`,
`date`, `expected`, `found`, parts et caducité **hors du formulaire** (route des parts de 86-3).

## Critères d'acceptation

### Le formulaire d'une année en méthode simple

**AC-1 — Les types reflètent la réponse de 86-5a1 et 86-5a2.** `vat-form.types.ts` gagne `VatFormActivityLine` — `box` (numéro
**interne** des contributions par activité, C-5b-14), `activityId`, `activityNumber`, `label`, `rate: string | null`
(taux net de l'année ; `null` s'il manque), `ownRate: boolean | null`, `base` (chiffre d'affaires **TVA comprise**),
`tax: string | null` (`null` si le taux manque) — et `VatForm.suppliesPerActivity?: VatFormActivityLine[]` (**omis en
méthode effective**, lu comme `[]`) ; `VatFormContribution.activityId?: number` et `outsideVatAccounts?: boolean`
(omis quand absents ou faux) ; `VatFormWarning.activityId?: number` (les autres champs de l'avertissement, `date`,
`expected`, `found`, existent déjà : C-5a-26 n'en ajoute pas). Aucun montant converti en `number`. `rate` et `tax` à
`null` se rendent avant tout appel au formateur (Pièges).

**AC-2 — Les lignes par activité, à la section II.** `VatFormFigures.svelte` reçoit `suppliesPerActivity` (défaut
`[]`) et `method` ; il rend, **après** les lignes par taux des ventes et **avant** les acquisitions, une ligne par
élément de `suppliesPerActivity`, dans l'ordre de la réponse (par numéro d'activité, à l'octet) : **cellule du
chiffre vide** (C-5b-14 : le numéro interne n'est pas un chiffre du formulaire), libellé `vatFormActivityLineLabel(l)`
(« Activité 12345 — Conseil »), taux net (« 6,2 % » en `fr-CH`, rendu par `formatSwissRate` et `common-vat-rate` de l'AC-26, ou « taux net
manquant » si `rate` est `null`), chiffre
d'affaires TVA comprise, impôt (« — » si `tax` est `null`). En mode `interactive`, l'impôt est un bouton de détail
(`data-testid="{prefix}-box-button-activity-{activityId}"`, `aria-label` qui nomme l'activité et le montant,
`aria-expanded`) ; un impôt `null` reste un bouton (le détail montre les lignes de l'activité). `data-testid` de la
ligne : `{prefix}-row-activity-{activityId}`. **Les deux listes se rendent sans condition de méthode** (en effective,
`suppliesPerActivity` est vide ; en TDFN, `suppliesPerRate` l'est) — C-5b-2.

**AC-3 — Sections, en-têtes et totaux suivent la méthode.**
- **(a) Les sections de `figures`.** `splitFigures` (`vat-form-labels.ts:144-154`) ne suppose plus le chiffre 400 :
  la section II commence au **premier chiffre de `figures` au moins égal à `VAT_FORM_TAX_SECTION_FIRST_BOX`, hors
  autres flux et hors solde** (400 en effective, 415 en méthode simple), la section I est ce qui précède, et 500 et 510
  n'entrent **jamais** en section I (`payableFigure` les rend). Fonction pure, sans paramètre de méthode. Tests : la
  liste TDFN de 86-5a1 (200, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510, 900, 910) → section I = 200 à 299,
  section II = 415, autres flux = 900 et 910 ; la liste effective → répartition **inchangée** (rendu de référence).
- **(b) Les en-têtes.** Une fonction `vatFormRateColumnLabels(method)` de `vat-form-labels.ts` rend les deux en-têtes
  de la section II par **un seul `switch` exhaustif sur la méthode** (valeur inconnue : les en-têtes de la méthode
  effective) : `effective` → `vat-form-column-rate` et `vat-form-column-base` ; `net_tax_rate` → `vat-form-column-net-rate`
  (« Taux net ») et `vat-form-column-turnover-gross` (« Chiffre d'affaires TVA comprise ») ; `flat_rate` →
  `vat-form-column-flat-rate` (« Taux forfaitaire », posée ici, reprise de l'ex-86-6) et la même colonne TVA comprise.
  C'est le **seul** site de la correspondance méthode → en-têtes (C-5b-15) ; test : pour chaque méthode, les en-têtes
  diffèrent de ceux de la méthode effective si et seulement si `isSimpleVatMethod` est vrai.
- **(c) Les totaux.** Pour une méthode simple, la ligne du **total 479 n'est pas rendue** (aucun impôt préalable,
  `droit-tva.md` § 1 ; C-5b-3) ; la ligne du total 399 reste (l'impôt dû sert au solde ; Q-5b-5). 415 reste rendu
  comme chiffre de `figures`.
- En effective, rien ne change hors de la forme des taux (AC-26) : test de non-régression sur le rendu actuel (mêmes
  lignes, mêmes `data-testid`, mêmes en-têtes ; cellules de taux à la française).

**AC-4 — Un seul prédicat de méthode simple.** `frontend/src/lib/shared/utils/vat-method-label.ts` exporte
`isSimpleVatMethod(method: string): boolean` — vrai pour `net_tax_rate` et `flat_rate`, faux pour `effective` et pour
toute valeur inconnue. C'est le **seul prédicat** de l'écran sur les méthodes simples (inventaire, Dev Notes) ; le
`switch` des en-têtes de l'AC-3 (b) est l'unique autre site qui énumère les méthodes, et un test les tient d'accord.
L'epic de suite des taux forfaitaires (ex-86-6) n'en ajoutera pas d'autre.

**AC-5 — Le libellé d'une activité, en un seul endroit.** `vat-form-labels.ts` exporte
`vatFormActivityLineLabel({ activityNumber, label })` → `i18nMsg('vat-form-activity-line', 'Activité { $number } —
{ $label }', …)`. Il sert à la section II, au titre du détail, aux avertissements (AC-9), au delta (AC-14), à la
concordance annuelle (AC-15), aux écarts d'un brouillon périmé (AC-16) ; le PDF emploie la **même clé** côté serveur
(AC-17). Aucune autre composition « numéro — libellé » dans l'écran.

**AC-6 — Le formulaire TDFN servi s'affiche ; le taux forfaitaire garde son motif.** Une période d'une année
`net_tax_rate` servie par 86-5a1 (`200`) affiche le formulaire (en-tête « Méthode : Taux de la dette fiscale nette »,
trois sections, avertissements, détail, lignes non comptées, concordance, dépôt) **sans branche propre** dans
`VatFormScreen.svelte` hormis le passage de `suppliesPerActivity` et `method` à `VatFormFigures` et à
`VatFormBoxDetail`, et le montage du bloc des parts (AC-9 (b)) et de la concordance (AC-25) pour une méthode simple. Une année `flat_rate`,
non servie à la sortie de l'Epic 86 (ex-86-6, epic de suite, C-0-18), garde le rendu `method_not_served` actuel (`:595-605`) ; une année en TDFN **et** en
contre-prestations reçues garde `consideration_not_served` (C-0-11) — les deux par un test Vitest.

### Le détail d'une activité

**AC-7 — L'adresse porte l'activité.** `vat-form-url.ts` gagne le paramètre `activity` (entier positif sûr) :
`VatFormUrlState.activity?: number | null` ; lu **seulement** avec `box` et **sans** `rate` (`rate` et `activity` sont
exclusifs : avec les deux, `activity` est ignoré) ; écrit après `box` (à la place de `rate`), avant `returnId`. Ordre
canonique documenté : `year`, `period`, `box`, `rate` | `activity`, `returnId`. `build(parse(u)) === u` pour toute
adresse canonique ; `?year=2025&period=1&box=322&activity=7` est canonique ; `…&box=322&rate=6.2&activity=7` se lit
sans `activity` (C-5b-4).

**AC-8 — Le détail d'une activité.** `detailTarget(form, box, rate, activity)` gagne le genre `{ kind: 'activity';
box; line: VatFormActivityLine }` (ligne trouvée par `box` **et** `activityId`) ; `contributionsTo` retient, pour ce
genre, les contributions de **même chiffre et de même `activityId`** (jamais par le taux : deux activités au même taux
net ne se mêlent pas). `VatFormBoxDetail` rend : un titre `vat-form-detail-activity-title` (« Détail de l'activité
{ $activity } », **sans numéro de chiffre**, C-5b-14) à la place de `vat-form-detail-title` ; une phrase de résumé
`vat-form-detail-activity-summary` (« Taux net { $rate } — chiffre d'affaires TVA comprise { $base } — impôt
{ $tax } », `{ $rate }` déjà composé par `common-vat-rate`, « % » compris, C-5b-24 (AC-26) ; variante `vat-form-detail-activity-summary-no-rate` quand le taux manque) ; la table des lignes en mode
`single` (une colonne : la contribution de base, TVA comprise) et son total de contrôle (`sumAmounts`).
**Une acquisition d'une méthode simple** (`isSimpleVatMethod(form.method)`) se détaille aussi en mode `single` (base
seule) : 86-5a1 ne pose aucune contribution d'impôt par ligne (AC-6 de 86-5a1, ex-AC-B5, point 4), et une colonne d'impôt à zéro sous un
impôt non nul tromperait ; la mise en page à deux colonnes reste celle de l'effective (test des deux).
Un `box`/`activity` d'adresse qui ne désigne aucune ligne se retire (`retirerUnDetailInvalide`, comme aujourd'hui).
`openDetail` et `estOuvert` de `VatFormScreen` portent l'activité ; *Fermer le détail* et le Retour du navigateur
fonctionnent comme pour un taux.

### Les avertissements

**AC-9 — Les avertissements propres à la TDFN.**

**(a) Ceux du formulaire, à l'entrée.** 86-5a1 ne pose au formulaire que trois codes neufs (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`,
`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH` : AC-10 de 86-5a1, ex-AC-B9), et les fait porter `activityId`, `date`,
`expected`, `found` seulement (C-5a-26). `VatFormWarningDetail.svelte` gagne trois cas (textes au catalogue, hors du
préfixe `vat-form-warning-`, réservé aux titres — G33 (d)) ; l'activité se lit **par `activityId` dans
`suppliesPerActivity`** (nouvelle prop `activities`, passée par `VatFormWarnings` depuis le formulaire), jamais sur
l'avertissement :
- `VAT_NET_RATE_MISSING` → `vat-form-net-rate-missing-detail` : « Aucun taux net pour { $activity } en { $year } :
  les lignes de cette activité ne peuvent pas être calculées. » (`{ $year }` = année de `date`) ; variante
  `vat-form-net-rate-missing-detail-no-activity` si l'activité n'est pas à `activities` ;
- `VAT_NET_RATE_METHOD_MISMATCH` → `vat-form-net-rate-method-mismatch-detail` : « Le taux de { $activity } est un taux
  « { $found } », l'année est en « { $expected } ». » (méthodes par `vatMethodLabel` ; `found` et `expected` sont des
  noms de méthode) ; variante `…-no-activity` ;
- `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` → `vat-form-line-not-served-detail` : « Cette ligne ne se compte pas en méthode
  « { $expected } » : changez son code, ou la méthode de l'année. » (la ligne est bloquante et nommée par l'entrée).
Un champ absent rend la variante sans lui (pas de « undefined »). Dans `VatFormWarnings`, une entrée sans `lineId`
mais dont l'`activityId` figure à `activities` ne dit plus « ne vise aucune ligne du formulaire » (`:93`) : le détail
nomme l'activité.

**(b) Ceux des parts, lus de la route des parts (86-3), hors du formulaire** (Q-5a-7 ; C-5b-9). La part d'une
activité au-delà de 10 % sans taux propre et la caducité d'un taux (art. 86 al. 1 et 4 OTVA) portent sur l'**année** :
pour une période d'une année en méthode simple, `VatFormScreen` appelle une fois par année `getVatActivityShares(year)`
(client de 86-3, `vat-activities.api.ts` ; `GET /api/v1/vat-activities/shares?year=`, lecture, tout rôle, sans audit)
et un composant `VatFormActivityShares.svelte` (`data-testid="vat-form-activity-shares"`, sous les avertissements) rend,
**un par ligne**, les avertissements de la réponse (`warnings[]`), chacun rendu par **`vatActivityWarningText(w, activite, reponse, locale)`** de 86-3
(`vat-activities-labels.ts`, D-9), avec l'activité trouvée par `activityId` dans `activities[]` de la réponse, le seuil
et le nombre de périodes de la réponse (la fonction lit elle-même `year` de la réponse et `lapsedFrom` de l'avertissement) : le texte de 86-3 tel quel — aucune clé neuve, aucune table neuve, aucune
seconde composition de la phrase, aucun `10` ni `3` écrit ; un titre `vat-form-activity-shares-title` (« Parts des
activités en { $year } »). Ils **n'inhibent rien** : ni bloquants, ni causes au sens de l'AC-10, aucun effet sur les
boutons. Aucun bloc pour une année effective ou lorsque la réponse ne porte aucun avertissement ; **échec de la lecture** :
le formulaire reste affiché et le bloc dit `vat-form-activity-shares-unavailable` (« Les parts des activités n'ont pas pu
être lues. ») avec *Réessayer* — jamais un échec du formulaire. Le bloc ne figure pas sur le brouillon ni sur la
version déposée (surfaces figées). Tests : Vitest du composant (deux avertissements ; aucun ; échec ; année effective :
aucun appel) ; M16.

**AC-10 — Le taux net manquant : bloquant, sans « lignes non comptées ».** `vat-form-labels.ts` exporte
`vatFormBlockingCauses(warnings): { uncounted: boolean; netRateMissing: boolean }` — `netRateMissing` vrai s'il existe
un avertissement bloquant de code `VAT_NET_RATE_MISSING`, `uncounted` vrai s'il existe un autre avertissement
bloquant ; c'est le **seul** site de l'écran qui nomme ce code hors des tables (constante
`VAT_FORM_NET_RATE_MISSING_CODE`, une ligne). Il gouverne :
- le **bandeau** de `VatFormWarnings` (`:55-58`) : la phrase actuelle si `uncounted`, la phrase
  `vat-form-not-fileable-net-rate-missing` (« Le taux net d'une activité manque pour l'année : le décompte ne peut être
  ni calculé ni déposé. ») si `netRateMissing`, les deux si les deux ;
- le **lien** d'un groupe bloquant (`:65-73`) : « voir les lignes non comptées » pour un groupe autre que
  `VAT_NET_RATE_MISSING` ; pour ce groupe, un lien **« Saisir le taux net »** (`vat-form-warnings-set-net-rate`) vers
  l'écran des activités de 86-2 pour l'Administrateur (`isAdmin`, passé par `VatFormScreen`), par
  `vatActivitiesHref(activityId, year)` (C-2-14 de 86-2 : l'écran ouvre la saisie du taux de cette activité et de cette
  année — un panneau de la page sous la règle d'interface C-0-22, AC-27 ; `activityId` de l'avertissement, `year` de l'année de la période), **porté par chaque entrée du groupe** (l'entrée nomme son activité ; le groupe ne
  porte que son titre), la phrase « Demandez à l'administrateur de
  saisir le taux net dans Paramètres → TVA → Activités. » (`vat-form-warnings-ask-admin-net-rate`) pour les autres
  rôles ;
- la **raison du bouton XML** (`VatFormXmlExport.svelte:45-46`) : `vat-form-xml-not-fileable-net-rate-missing` si
  `netRateMissing` seul, la raison actuelle sinon ; le lien « voir les lignes non comptées » du bouton (`:121-124`)
  seulement si `uncounted` ;
- la **raison de *Préparer le dépôt*** (`VatFilingPanel.svelte:127-131`) : `VatFilingFormState` gagne
  `blockingCauses?: { uncounted: boolean; netRateMissing: boolean }` (rempli par `VatFormScreen` depuis la même
  fonction) ; raison `vat-returns-prepare-blocking-net-rate-missing` si `netRateMissing` seul, la raison actuelle
  sinon ; le lien `vat-returns-prepare-show-uncounted` (`:439-441`) seulement si `uncounted`. Champ absent
  (comportement actuel) : rien ne change.
Le bouton XML et *Préparer le dépôt* restent inactifs sur **tout** bloquant (comportement actuel inchangé) : seuls le
texte et le lien changent. Le PDF et le CSV restent actifs (C-2-6 de l'Epic 83).

### Le dépôt, le rectificatif, la concordance annuelle, les pièces

**AC-11 — Le brouillon et la version déposée, par activité.** `VatReturnDetail` gagne `suppliesPerActivity?:
VatFormActivityLine[]` (D-1 ; omis en effective ; `rate`, `ownRate` et `tax` peuvent être `null` dans un état lu du
grand livre, C-5a-27, jamais dans un brouillon ni une version déposée). `VatFilingPanel` (brouillon figé, `:493-496`) et `VatReturnFiledView` (`:66-69`)
passent `suppliesPerActivity` et `method` (de l'instantané, jamais de l'année courante) à `VatFormFigures`
(`interactive` faux) : un décompte TDFN déposé montre ses lignes par activité **telles que figées** — numéro, libellé et
taux net de l'instantané (C-5b-13), sans relire les activités.

**AC-12 — Le parcours de dépôt ne change pas.** *Préparer le dépôt*, *Télécharger le XML*, *J'ai déposé ce décompte*,
le verrou proposé, la suppression d'un brouillon, la réouverture, *Préparer le rectificatif*, l'historique et la
lecture d'une version passée fonctionnent pour une période TDFN par les mêmes composants, sans branche de méthode
(test Vitest de `VatFilingSection` sur un instantané TDFN : mêmes boutons, mêmes `data-testid` qu'en effective).

**AC-13 — Les pièces.** Les pièces d'un dépôt (84-6b) ne dépendent pas de la méthode : aucune modification ; si
84-6b est sur la branche à T0, l'E2E de l'AC-20 joint une pièce à la version TDFN déposée (étape 6), sinon écart
noté au Change Log.

**AC-14 — Le delta d'un rectificatif, par activité.** `VatReturnDelta` gagne `suppliesPerActivity?:
VatReturnDeltaActivity[]` (D-1 : `box`, `activityId`, `activityNumber`, `label`, `rate: string | null`,
`previousBase`, `currentBase`, `deltaBase`, `previousTax`, `currentTax`, `deltaTax` — les trois impôts `string | null`,
« — » à l'écran, C-5a-27). `VatReturnDelta.svelte` rend les lignes par
activité dont un écart n'est pas nul (même filtre que `tauxChanges`, généralisé : une fonction qui juge `deltaBase`
et `deltaTax`, réemployée pour les deux listes ; un impôt `null` s'écrit « — », jamais « 0 »), après les lignes par taux, **par une clé
neuve `vat-returns-delta-activity`** (« { $activity } { $rate } : base { $base }, impôt », `{ $activity }` par
`vatFormActivityLineLabel`, `{ $rate }` déjà composé par `common-vat-rate` (« taux net manquant » si `null`, C-5b-24), aucun numéro de chiffre : le gabarit existant
`vat-returns-delta-rate` porte `{ $box }` et une catégorie, qui n'existent pas pour une activité, C-5b-14) ; la
phrase « Aucun écart » tient compte des activités.

**AC-15 — La concordance annuelle, par activité.** `VatAnnualReconciliation` (type) gagne `suppliesPerActivity?:
VatAnnualActivityLine[]` (D-1 : `box`, `activityId`, `activityNumber`, `label`, `rate: string | null`, `filedBase`,
`ledgerBase`, `deltaBase`, `filedTax`, `ledgerTax`, `deltaTax` — les trois impôts `string | null`, « — » à l'écran :
l'état du grand livre d'une activité sans taux net est lu, non refusé, C-5a-27). `VatAnnualReconciliation.svelte` rend ses lignes non nulles
(`nonZeroRateLines` généralisée à toute ligne qui porte `deltaBase`/`deltaTax`, `vat-annual.ts:49`) dans le tableau des
lignes par taux (`:467-488`), après les ventes par taux, avec le libellé de l'activité suivi de son taux (`vatFormActivityLineLabel` puis `common-vat-rate`, « taux net manquant » si `null`, comme `libelleDuTaux` le fait
pour une ligne par taux, sans numéro de chiffre en tête de ligne) ; le snippet `lignesParTaux`
reçoit un libellé déjà calculé plutôt qu'une catégorie (une seule forme de ligne rendue). Les lignes du delta
(`VatReturnLine`) ne changent pas (D-1).

**AC-16 — Le brouillon périmé, par activité.** Un écart `rates[]` de `list === 'suppliesPerActivity'` (D-1 : avec
`activityId`, `activityNumber` et `label`, sans `category` — qui devient facultative dans `VatReturnStaleDetails`,
AC-7 de 86-5a2, ex-AC-D7) s'affiche dans `VatReturnFileDialog` (`:320-337`) par `vat-returns-stale-activity` (« { $activity }
{ $rate } : chiffre d'affaires brouillon { $snapshotBase }, grand livre { $ledgerBase } ; impôt brouillon
{ $snapshotTax }, grand livre { $ledgerTax } », `{ $activity }` par `vatFormActivityLineLabel`, sans chiffre, `{ $rate }` déjà composé par `common-vat-rate`, C-5b-24) ; **`rate`, `snapshotTax` et
`ledgerTax` d'un écart d'activité peuvent être `null`** (un taux net supprimé avant le dépôt rend deux éléments, dont l'un au
taux `null` sans impôt, 86-5a2 AC-3 et AC-7) : « taux net manquant » et « — » (`VatStaleRate.rate`, `snapshotTax`, `ledgerTax`
deviennent `string | null`), jamais « null » ni « NaN » ; la clé de la boucle des écarts (`:319`) porte `activityId` à la
place de `category` pour ces éléments ;
`libelleDuTaux` (`:179-181`) ne reçoit plus d'écart d'activité. Les en-têtes « base » des tableaux du delta et de la concordance
annuelle disent « chiffre d'affaires TVA comprise » quand la méthode de l'instantané est simple (`isSimpleVatMethod`).

### Le PDF et le CSV (`kesh-report`, `kesh-api`)

**AC-17 — Le PDF d'une période en méthode simple.** Dans `crates/kesh-report/src/pdf/vat_form.rs` :
`VatFormPdfLabels` gagne **deux champs** : `activities: Vec<String>` (un libellé par élément de
`supplies_per_activity`, même rang) et `rate_language: LangueTaux` (la langue du formateur serveur de 85-4a, règle des
taux, AC-26, C-0-27) ; les en-têtes de la section II restent `column_rate` et `column_base`
(`en_tete_de_colonnes`, `:424-436`, inchangée), que `libelles_du_pdf` résout selon la méthode (AC-18) — aucun champ de
colonne neuf. `dessiner_section_impot` imprime, après les lignes par taux des ventes, une ligne par activité (**sans
numéro de chiffre**, C-5b-14 ; libellé, taux net, chiffre d'affaires TVA comprise, impôt ; « — » pour un taux ou un
impôt absent), par une fonction `dessiner_activites` (patron « chaque section est une fonction », en-tête du module,
ligne écrite par `ligne(b, None, …)` comme le solde arrondi) ; **le total 479 n'est pas imprimé** pour une méthode
simple (C-5b-3 ; le 399 l'est, Q-5b-5). La règle « méthode simple » côté Rust est **`variante_simple(form.method)`
de 86-5a1** (`kesh-core`, AC-4 de 86-5a1, ex-AC-B3 : « `Some` » pour une méthode simple) — une seule fonction du module la
réemploie (`methode_simple(form)`), **aucune seconde correspondance** ni liste de chaînes. Le PDF ne lit pas
`supplies_per_rate` en TDFN (vide). Les titres des trois codes d'avertissement neufs s'impriment par le chemin
existant (`dessiner_avertissements`, un titre par code présent). En effective, le PDF est **identique** à celui d'avant la story pour la
fixture existante **hors des cellules de taux**, qui suivent la règle des taux (AC-26, décision du mainteneur C-0-21) :
test de non-régression sur le texte extrait, le texte attendu des cellules de taux étant écrit en clair, selon la table
de cas de `format_vat_rate` de 85-4a (« 8,1 % » en `fr-CH`, espace ordinaire, imprimé tel quel, d'un seul tenant
à la coupe des lignes, C-5b-23 ; « 8.1% » en `en-CH`).

**AC-18 — Les libellés du PDF.** `libelles_du_pdf` (`crates/kesh-api/src/routes/vat_periods.rs:424`) : **un seul
`match` exhaustif sur `form.method` (`VatMethod`, sans bras par défaut, C-5b-8)** rend le titre et les deux en-têtes :
effective → `vat-form-pdf-title`, `vat-form-column-rate`, `vat-form-column-base` (inchangés) ; `net_tax_rate` →
`vat-form-pdf-title-net-tax-rate` (« Décompte TVA — méthode des taux de la dette fiscale nette »),
`vat-form-column-net-rate`, `vat-form-column-turnover-gross` ; `flat_rate` → `vat-form-pdf-title-flat-rate`
(« Décompte TVA — méthode des taux forfaitaires »), `vat-form-column-flat-rate`, `vat-form-column-turnover-gross`.
Ces clés sont **celles de l'écran** (AC-3 (b), C-5b-15 : le PDF et l'écran ne se contredisent pas). `activities` par
la clé `vat-form-activity-line` (variables `number`, `label`), la même que l'écran (AC-5). Les titres des trois codes
d'avertissement neufs viennent de `cle_du_titre_d_avertissement` (posés par 86-5a1, AC-29, ex-AC-G6).

**AC-19 — Le CSV des lignes comptées.** `EN_TETE_FORMULAIRE_TVA` passe à **20 colonnes** : `Activité` ajoutée **en
dernière position** (après `ID écriture`, C-5b-7) ; elle porte le numéro de l'activité de la contribution
(`activity_number` de la ligne par activité désignée par `activity_id` ; vide si l'activité ne figure pas à
`supplies_per_activity`), vide pour une contribution sans activité et pour un enregistrement sans contribution. Le tri
devient `(rang_du_chiffre, rang de l'activité dans supplies_per_activity, taux décroissant, ligne, contribution)` —
une contribution sans activité au rang 0 : l'ordre des enregistrements d'un formulaire effectif est inchangé (test).
**`rang_du_chiffre` (`csv.rs:1388-1395`) lit la liste de la méthode du formulaire**, `chiffres_de_la_methode(form.method)`
de 86-5a1 (AC-3, ex-AC-B2), et non plus `CHIFFRES_DU_FORMULAIRE` : le numéro interne des contributions par activité et les
38x se rangent avant 415 en TDFN (test : ordre TDFN ; ordre effectif inchangé). La somme des `Montant` par chiffre,
activité et partie redonne la base de chaque ligne par activité (test). `docs/api-external.md` (`:2496-2508`) dit la
colonne, ce qu'elle porte, et que le `Chiffre` d'un enregistrement d'activité est un **numéro interne**, à confirmer
(C-5b-14).

### Manuel, captures, E2E, textes

**AC-20 — E2E neuf `frontend/tests/e2e/vat-form-net-tax-rate.spec.ts`.** Un seul test séquentiel, état partagé
(patron `vat-form.spec.ts`). **Mise en place par l'API** : `seedTestState('with-company')`, jeu suisse, comptes de
rôle, exercice et inscription de l'année **précédente** (`todayInZurich`, aucune date en dur), année précédente en
`net_tax_rate`, `half_yearly`, `agreed` (un contrôle de réglage qui avertit ou demande un motif se satisfait par la voie
que l'API offre, recontrôlée à T0) ; trois activités par les **aides neuves** de `helpers/vat-form-fixtures.ts`
(T14 : `creerActiviteAvecTaux`, `reglerAnneeSimple`, prenant la méthode en paramètre, réemployables par l'epic de suite, ex-86-6) sur les
routes de 86-1b (D-3) — A et B à **taux propre**, C sans taux propre (`ownRate` faux) — avec leurs taux nets de l'année
(`rate` en chaîne décimale, `"7.80"`) et leurs codes d'activité **acceptés** (codes retrouvés par `activityId`, jamais
par nom) ; écritures de vente codées en rôle `base`, TVA comprise, sans ligne de TVA (D-4) : au semestre 1, A et B, et C
pour une part au-delà du seuil ; au semestre 2, une vente d'une activité D **sans taux net** pour l'année. Parcours :
1. *(Administrateur)* `/vat?year=…&period=1` → en-tête TDFN ; section II : une ligne par activité (cellule du chiffre
   vide), taux nets, chiffres d'affaires TVA comprise et impôts **égaux** à `GET …/form` lu par l'API (taux rendus par la règle
   de l'AC-26 : « 7,8 % » pour `"7.80"`, aucun taux à point) ; en-têtes
   « Taux net » et « Chiffre d'affaires TVA comprise » ; 415, 500 et 510 hors de la section I ; pas de ligne 479 ; 200
   et 500 égaux à la réponse (capture 01) ;
2. clic sur l'impôt de A → détail : titre de l'activité, résumé, lignes de A seules, total égal à la base de A ;
   l'adresse porte `box` et `activity` ; Retour → détail fermé (capture 02) ;
3. le bloc des parts (`vat-form-activity-shares`) : la part de C au-delà du seuil, avec son message de 86-3 (capture
   03) ; une période d'une année effective n'en montre aucun et n'appelle pas la route (capture 10) ;
4. PDF téléchargé : le texte (`helpers/pdf.ts`) porte le titre TDFN, les numéros d'activité, « TVA comprise » et ne
   porte pas le libellé du 479 ; CSV : 20 colonnes, dernière `Activité`, numéro de A sur les enregistrements de A ;
5. `period=2` → bandeau du taux net manquant, lien « Saisir le taux net » (adresse `vatActivitiesHref` de l'activité D
   et de l'année), bouton XML inactif avec sa raison, *Préparer le dépôt* inactif avec sa raison, aucun lien « lignes
   non comptées » (capture 04) ; taux net de D posé par l'API, relecture de la période → bloquant disparu ;
6. période 1 : *Préparer le dépôt* → brouillon, chiffres figés par activité (capture 05) ; *J'ai déposé ce décompte* →
   version déposée par activité (capture 06) ; pièce jointe si 84-6b est sur la branche (AC-13) ;
7. réouverture par l'API (84-4a), vente de A modifiée par l'API à sa date, *Préparer le rectificatif* à l'écran →
   delta, ligne de A seule changée, égal à `GET /vat-returns/{id}.delta` (capture 07) ;
8. période 2 déposée par l'API (`fileVatReturnViaApi`), concordance annuelle de l'année affichée sans erreur, ses
   lignes par activité s'il y en a (capture 08) ; la concordance de la période 1 (AC-25) montre l'impôt calculé,
   égal à `computedTotals.taxDue` de l'API (capture 11) ;
9. *(Comptable, `createUser`)* : `period=2` d'une seconde activité sans taux (posée par l'API) → phrase « Demandez à
   l'administrateur… », pas de lien (capture 09) ; *(Consultation)* : formulaire et détail, aucun geste ;
10. axe à zéro violation sur l'état peuplé (patron des specs existantes).
Spec ajoutée à la liste de l'E2E partiel. **`vat-form.spec.ts` étape (7)** (`:356-365`, « l'année TDFN : option
désactivée, motif `method_not_served` ») : **reprise par 86-5a1** (T9 de 86-5a1, C-5a-18 : année TDFN servie ; cette
story ne la touche pas) ; à T0, relire l'étape telle que 86-5a1 l'a laissée et, si elle ne couvre plus le cas **TDFN
et contre-prestations reçues** (`consideration_not_served`, C-0-11) ni le cas `flat_rate` (`method_not_served`, non
servi à la sortie de l'Epic 86), le rétablir ici avec la capture `06-periode-indisponible`. `docs/testing.md` § des échecs attendus inchangé.

**AC-21 — Captures (thème clair).** Prises par la spec (`capturePath`, `KESH_E2E_CAPTURES_DIR`), rangées dans
`kesh-gate-logs/epic-tva/epic-86/e865b/captures/` (hors dépôt), jointes au Dev Agent Record et au prompt de revue :
`01-tdfn-formulaire-par-activite`, `02-tdfn-detail-activite`, `03-tdfn-part-au-dela-du-seuil`,
`04-tdfn-taux-net-manquant-admin`, `05-tdfn-brouillon-par-activite`, `06-tdfn-depose-par-activite`,
`07-tdfn-rectificatif-delta`, `08-tdfn-concordance-annuelle`, `09-tdfn-taux-net-manquant-comptable`,
`10-effectif-inchange` (une période effective, pour la non-régression visible de la section II) et
`11-tdfn-concordance-calculee` (la concordance d'une période TDFN, AC-25).

**AC-22 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
dans `\subsection{Décompte TVA}` (`sec:decompte-tva`, `:521`) : une sous-sous-section **« Le décompte en méthode des
taux de la dette fiscale nette »** (`\subsubsection`, `\label{sec:decompte-tva-tdfn}`, placée avant la concordance,
`:559`) — **créée par cette story** : l'AC-30 de 86-5a1 (`:529`, `:561`) et l'AC-15 de 86-5a2 (`:641`), ex-AC-H1, ne
touchent que des phrases existantes et lui laissent la description de l'écran ; à T0, si 86-5a1, 86-5a2 ou une autre
story l'a créée, celle-ci la complète sans la
renommer. Ce qu'elle y dit, dans cet ordre : (1) ce que montre l'écran — une ligne par activité (activité, taux net de
l'année, chiffre d'affaires TVA comprise, impôt), 200 TVA comprise, pas d'impôt préalable, puis 415 et le montant à
payer ; (2) le détail d'une activité ; (3) les avertissements — taux net manquant (bloquant : ni XML ni dépôt, où
saisir le taux, qui peut le faire), taux d'une autre méthode, ligne non servie par la méthode ; et, dans un bloc à
part, **lus des parts de l'année** (hors du formulaire), la part au-delà de 10 % sans taux propre et la caducité —
et ce qu'ils demandent ; (4) PDF (titre de la méthode, lignes par activité, sans 479) et CSV (colonne `Activité`) ;
(5) dépôt, rectificatif, concordance annuelle et pièces : mêmes gestes que la méthode effective (renvois aux
sous-sections existantes) ; la concordance d'une période montre l'impôt calculé, qui ne passe aux comptes qu'à
l'écriture du décompte ; (6) limites — les numéros des chiffres
TDFN depuis 2025 sont à confirmer sur le formulaire de l'AFC (le XML, lui, ne porte que l'activité et son taux) ; le
reçu en TDFN reste non servi (Epic 87) ; la concordance des comptes de TVA en TDFN avant la comptabilisation du décompte
(epic « Comptabiliser et payer », ex-86-7). Les phrases périmées se corrigent : « (méthode effective) » de l'introduction (`:523`) et la limite « Une année
en méthode des taux de la dette fiscale nette ou des taux forfaitaires ne se dépose pas encore » (sous-section
`sec:depot-tva`) ne valent plus que pour le taux forfaitaire (non servi à la sortie de l'Epic 86, ex-86-6). Figures `\keshscreenshot` d'au moins
trois états (`01`, `04`, `06` de l'AC-21) copiés en `docs/manual/fr/screenshots/tva-tdfn-<état>.png` (données de
démonstration). Les taux et les parts s'écrivent à la française au `.tex` (`8,1~\%`, `10~\%` ; AC-26, C-0-21). Le prompt de revue nomme le manuel (règle du `CLAUDE.md`) ; le PDF se contrôle à la release.

**AC-23 — Textes : quatre locales, garde G33, `sitesTotal`.** Toute clé neuve (liste en Dev Notes) est dans les
quatre catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, repli français de l'écran égal à la
valeur fr-CH. La garde G33 de `crates/kesh-api/tests/textes_coherents.rs` gagne un point **(h)** : chaque
`VatMethod::ALL` a sa clé de titre du PDF (`vat-form-pdf-title` pour `effective`,
`vat-form-pdf-title-<méthode en kebab>` sinon) dans les quatre catalogues, et aucune clé `vat-form-pdf-title-*`
orpheline ; et les trois clés d'en-tête de la section II d'une méthode simple (`vat-form-column-net-rate`,
`vat-form-column-flat-rate`, `vat-form-column-turnover-gross`) y figurent aussi ; la ligne de G33 du tableau d'en-tête
le dit. `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
(`:1666`) se **recompte** depuis la source après la story (jamais incrémenté de confiance), avec son commentaire de
justification ; le Change Log déclare le périmètre du compte.

**AC-24 — RBAC, société, audit.** Aucune route neuve : l'écran lit les routes existantes (tous rôles, société de
`current_user`), dont `GET /api/v1/vat-activities/shares?year=` de 86-3 (lecture, tout rôle, sans audit, société de
l'appelant). Le lien « Saisir le taux net » n'est rendu qu'à l'Administrateur (`isAdmin`) ; les gestes du dépôt
gardent leurs règles (`vat-returns-access.ts`). Aucun geste qui écrit n'est ajouté : aucune entrée d'audit neuve ;
l'export garde sa trace `report.exported` (test existant de la route, rejoué sur une année TDFN : une entrée, format
`pdf` puis `csv`).

### La concordance d'une période

**AC-25 — L'impôt calculé, à la concordance d'une période en méthode simple.** 86-5a1 ajoute à la réponse de la
concordance `method` et, en méthode simple, `computedTotals` (`{ taxDue, inputTax }`, AC-15 de 86-5a1, ex-AC-C2 : le membre
« formulaire » et le grand livre y sont nuls, aucun compte de TVA ne bouge pendant la période). `vat-concordance.types.ts`
gagne `method?: string` et `computedTotals?: { taxDue: string; inputTax: string }` ; `VatConcordanceSection.svelte`,
quand `computedTotals` est présent, ajoute sous le tableau une ligne `vat-form-concordance-computed-tax`
(`data-testid="vat-form-concordance-computed-tax"` ; « Impôt calculé par le formulaire : { $taxDue } — il ne passe
aux comptes qu'à l'écriture du décompte. ») : sans elle, un tableau à zéro à côté d'un impôt non nul se lirait comme
une anomalie. Le tableau, les écarts et les statuts restent ceux que 86-5a1 sert (aucun calcul à l'écran). Champ absent
(effective) : rien ne change. Test Vitest du composant (réponse effective : aucune ligne ; réponse TDFN : la ligne et le
montant formaté, sans conversion en `number`).

### Les taux et la forme des écrans (décisions du mainteneur C-0-21, C-0-22 et C-0-27)

**AC-26 — Les taux, à la française** (C-0-21, C-0-24, **C-0-27**, C-5b-18, C-5b-21, C-5b-23, C-5b-24, Q-5b-7). Tout taux que
cette story rend ou dont elle touche la cellule s'écrit par **la règle unique des taux** (C-0-27 du registre, décision du
mainteneur, qui amende C-0-21 et C-0-24 ; fichier d'epic 85, § « Écriture des taux » ; AC-18 de 85-4b, AC-6 de 85-4a),
jamais par un formateur de cette story : sans zéro final, « 8,1 % », « 6,2 % » en `fr-CH` et « 8.1 % » en `de-CH`
(**espace ordinaire** U+0020 avant « % »), « 8.1% » en `it-CH` et en `en-CH` (collé) ; taux entier ou nul : « 8 % »,
« 0 % » (fr, de), « 8% », « 0% » (it, en) ; **aucune espace insécable** (U+00A0), jamais « 8.10 % », ni « 8.1 % » en
`fr-CH`, ni « 8,1% » ; l'API garde ses chaînes décimales à point (`"7.80"`).
- **À l'écran**, le **nombre** par **`formatSwissRate(rate, locale)`** (`frontend/src/lib/shared/utils/amount-format.ts`,
  de la release des Epics 81 à 83, commit `a7f177a2f`, que la branche reprend avant le développement, C-0-1), locale par
  `i18nLocale()` (`lib/shared/utils/i18n.svelte.ts:36`) ; le **« % » par le gabarit de la locale**, jamais par le code :
  `{ $rate } %` en `fr-CH` et `de-CH`, `{ $rate }%` en `it-CH` et `en-CH`. Un taux **seul** (cellule, `aria-label`, libellé
  composé en code) passe par la clé **`common-vat-rate`** de 85-4b (AC-18 de 85-4b : `i18nMsg('common-vat-rate',
  '{ $rate } %', { rate: formatSwissRate(r, locale) })`), sans clé neuve ici. Aucune fonction de format dans cette story,
  aucun `formatVatRate` (85-4b le supprime), aucun appel à `tauxCourt`, aucun « % » écrit en Svelte ni en littéral de
  gabarit TypeScript hors du repli français d'un `i18nMsg` (le repli est le gabarit `fr-CH`, « % » compris). Un taux
  `null` (activité sans taux net, écart d'un brouillon périmé) rend « taux net manquant » (`vat-form-net-rate-missing`)
  **avant** l'appel : `formatSwissRate` lit par `Big` et **lève** sur `null` ou une chaîne illisible (contrat de 85-4b,
  Pièges). **Sites** (inventaire par la commande de l'inventaire « classe 3 », Dev Notes) :
  `VatFormFigures.svelte:140` (cellule) et `:147` (`aria-label`) — lignes par taux des ventes, acquisitions et lignes par
  activité : en TDFN, acquisitions au taux légal et activités partagent la section II, une seule forme s'impose ;
  `VatFormBoxDetail.svelte:75` (titre d'une ligne par taux) et le résumé du détail (AC-8) ;
  `VatFormNonDeductible.svelte:80` (taux, et `:82` la part déductible : même table, même règle) ; tous par
  `common-vat-rate`. `VatReturnDelta.svelte:112` et `VatReturnFileDialog.svelte:325` : gabarits **existants**
  `vat-returns-delta-rate` et `vat-returns-stale-rate`, qui **gardent** leur « % » (le taux d'une ligne par taux n'est
  jamais `null`) ; leur valeur `it-CH` et `en-CH` passe de `{ $rate } %` à `{ $rate }%` ; `{ $rate }` reçoit
  `formatSwissRate` au lieu de `formatReportAmount`. `VatAnnualReconciliation.svelte:221` (`libelleDuTaux`, libellé
  composé en code, par `common-vat-rate`) et `:581` (cellule de taux des lignes du delta, `common-vat-rate`, « — » si
  `null` comme aujourd'hui). Les gabarits **neufs** de cette story dont le taux peut manquer
  (`vat-form-detail-activity-summary`, `vat-returns-delta-activity`, `vat-returns-stale-activity`) reçoivent
  `{ $rate }` **déjà composé** — la sortie de `common-vat-rate`, ou « taux net manquant » — et ne portent donc pas de
  « % » (C-5b-24). Les `data-testid` et le paramètre d'adresse `rate` gardent la chaîne de l'API (inchangés).
- **Au PDF du formulaire**, toutes ses cellules de taux (ventes par taux, acquisitions, activités, part non déductible ;
  effective comprise ; aujourd'hui `format_rate` et `taux_colle`, `vat_form.rs:252`, `:693`, `:700`) par le formateur
  serveur de 85-4a, **`kesh_core::accounting::vat_lines::format_vat_rate(&rate, labels.rate_language)`** (C-4a-23,
  Q-4a-p7-1 de 85-4a ; il rend les mêmes chaînes que l'écran, « % » compris, espace ordinaire en fr et de ; `kesh-report`
  dépend déjà de `kesh-core`, `crates/kesh-report/Cargo.toml:8`) ; l'import de `format_rate` dans `vat_form.rs`
  disparaît. **`taux_colle` (`:662`) disparaît aussi, mais son rôle est repris** (C-5b-21, C-5b-23) : elle collait le « % »
  à son taux dans l'en-tête de la part non déductible (`:693`, `:700`), ligne que `couper_en_lignes` (`:155`) coupe aux
  blancs par `split_whitespace` (`:159`) ; sans reprise, le « 8,1 % » de `format_vat_rate` se couperait avant « % ».
  `couper_en_lignes` **lie** donc un mot réduit à « % » à son prédécesseur (une seule unité « 8,1 % », jointe par une
  espace ordinaire, mesurée par `largeur_mm` comme tout mot), documenté à son doc-comment et testé ; elle garde
  `split_whitespace`, sans autre changement. Le texte imprimé est la sortie du formateur, telle quelle : aucune
  substitution à l'impression, aucun caractère U+00A0 dans `vat_form.rs` (C-5b-22 retiré). `libelles_du_pdf` remplit
  `rate_language` depuis la `Locale` de la requête par la conversion `Locale` → `LangueTaux` que l'Epic 85 emploie pour
  ses propres appels (recontrôlée à T0 ; si l'Epic 85 n'en nomme aucune, un `match` exhaustif sur les quatre locales,
  sans bras par défaut, dans `libelles_du_pdf`, signalé comme écart à l'orchestrateur) — aucune fonction de format
  neuve, aucun séparateur ni « % » écrit en Rust. `format_rate` de `crates/kesh-report/src/pdf.rs:2031` n'est plus
  appelé par le formulaire ; ses autres appelants sont ceux du PDF du **rapport TVA** (`pdf.rs:2085`, `:2104`, par
  `render_vat_report_pdf`, que 83-6 retire). **À T0, relever ses appelants** : s'il n'en reste aucun hors de
  `vat_form.rs`, la fonction et ses assertions de test (`pdf.rs:3828-3829`, commentaire et assertion dans
  `le_cours_de_change_se_formate_par_unite` ; `:5512`, dans `format_rate_et_rendement_arrondissent`, dont l'assertion de
  `format_rendement` reste) partent dans le commit qui retire
  le dernier appel (sans quoi `dead_code` rougit sous `clippy -D warnings` ; reprise de 86-9, AC-6 de 86-9) ; s'il en
  reste, elle n'est pas touchée ici (inventaire « classe 3 »).
- **Au manuel** (AC-22) : `8,1~\%`, `10~\%` au `.tex` (la liaison `~` de LaTeX ne met aucun caractère U+00A0 dans le
  texte ; le PDF imprime une espace ordinaire et ne coupe pas avant « % »).
- **Si `formatSwissRate`, `common-vat-rate` ou `format_vat_rate` ne sont pas dans la branche au développement** (C-0-27) :
  l'étape 0 le recontrôle et le signale à l'orchestrateur ; la story n'écrit pas de formateur ni de clé de remplacement.
Tests : Vitest `VatFormFigures` (« 6,2 % » en `fr-CH` pour une activité, « 8,1 % » pour une acquisition, « 8.1% » en
`en-CH`, aucun « . » dans une cellule de taux en `fr-CH`, « taux net manquant » pour un taux `null`), `VatReturnDelta`,
`VatReturnFileDialog` et `VatAnnualReconciliation` (taux d'une ligne par taux et d'une activité, dont un taux `null`
sans « % » orphelin) **contrôlés par `textContent()` et une assertion sur la chaîne exacte, espace ordinaire U+0020
avant « % » en `fr-CH`, aucun U+00A0** (`toHaveText` et `toContainText` peuvent normaliser les espaces ; patron de
86-3, AC-17) ; la table de cas de la règle elle-même est aux tests de 85-4b et de 85-4a, non recopiée ici ; Rust
`vat_form/tests.rs` (une cellule de taux en `fr-CH` et en `en-CH` par `rate_language` ; l'en-tête de la part non
déductible en `fr-CH` s'imprime « 8,1 % » (espace ordinaire au texte extrait, jamais « 8,1% ») d'un seul tenant dans
une colonne assez étroite pour couper la ligne, jamais « % » seul en tête de ligne ; une cellule de taux alignée à
droite en `fr-CH` s'imprime de même « 8,1 % » ; `couper_en_lignes("a 8,1 %", …)`, à une largeur où « a 8,1 % » ne tient
pas et « 8,1 % » tient, rend `["a", "8,1 %"]` ; les assertions existantes `CODEND — 8.10% — PARTCODE: 50.00%` (`:536`) et
`CODEINC — TAUXINCONNU — PARTCODE: 50.00%` (`:547`, part déductible par le même formateur) passent à la forme imprimée
du formateur, texte attendu écrit en clair) ; M20, M21.

**AC-27 — La forme des écrans** (règle d'interface du 10.12, C-0-22, C-5b-19). Classement de chaque formulaire et
dialogue que la story prescrit ou touche, avec son nombre de champs :

| Élément | Champs | Classe | Effet sur la story |
|---|---|---|---|
| Section II par activité, détail d'une activité (AC-2, AC-8), bloc des parts (AC-9 (b)), ligne de l'impôt calculé (AC-25) | 0 | sections de la page *Décompte TVA* (lecture) | aucun dialogue, aucune fenêtre ; le détail reste la section sous le formulaire (83-2b) |
| `VatReturnFileDialog` (Epic 84, touché par AC-16 : une ligne de texte par écart d'activité) | 1 case à cocher par étape | dialogue de **confirmation** (permis) | inchangé ; aucun champ ajouté |
| *Préparer le dépôt*, *Préparer le rectificatif*, `VatReturnReopenDialog`, `VatReturnDeleteDialog` (Epic 84, AC-12) | 0 ou 1 | confirmations (permises) | inchangés, sans branche de méthode |
| Historique des dépôts et version passée (Epic 84) | — | dans la page *Décompte TVA* | inchangés |
| Saisie du taux net, atteinte par le lien « Saisir le taux net » (AC-10) | quatre ou plus (corps de `PUT …/net-rates/{year}`, D-3 : méthode, taux, taux propre, date d'octroi, référence) | **panneau de la page** *Paramètres → TVA → Activités* (formulaire de quatre champs ou plus) — écran de 86-2 | la story ne dit plus « dialogue » : elle ouvre la saisie par `vatActivitiesHref` (D-2), quelle qu'en soit la forme ; à 86-2 de la classer (À reprendre) |

La story n'ajoute **aucun** formulaire, **aucun** dialogue ni fenêtre de création ; aucune fiche à historique nouvelle.
Un dialogue ajouté plus tard à la story se classe avant d'être écrit.

## Tâches

Développement en **deux temps ordonnés** (dérogation C-0-15) : **temps 1 — le PDF et le CSV** (T8 à T10 avec `format_vat_rate` de 85-4a, T13 pour le
CSV et le PDF, clés du PDF de T11, G33 (h)) ; **temps 2 — l'écran** (T2 à T7, le reste de T11, T12, T14, T15). Chaque
temps a son commit, sa revue et ses gates.

- [ ] **T0 — Recontrôle (étape 0)** : relire au code les noms de D-1 à D-9 (fiches 86-1a, 86-1b, 86-2, 86-3, 86-5a1,
  86-5a2 telles que développées ; ex-86-6 pour ce qu'elle réemploiera, D-5), la tête de la branche après reprise des Epics 84 et 85 (C-0-1) et chaque ligne citée
  ici ; écarts au Change Log, ligne lue citée ; écart de contrat signalé à l'orchestrateur avant tout code.
- [ ] **T1 — Tests d'abord** (AC-1 à AC-19, AC-25, AC-26) : écrire les tests Vitest et Rust ci-dessous, les voir rougir.
- [ ] **T2 — Types et libellés** (AC-1, AC-3 (a) (b), AC-4, AC-5, AC-10, AC-26 pour l'écran : `formatSwissRate` de la release et `common-vat-rate` de 85-4b réemployés, aucune fonction de format) : `vat-form.types.ts`, `vat-returns.types.ts`,
  `vat-concordance.types.ts`, `vat-method-label.ts` (`isSimpleVatMethod`), `vat-form-labels.ts` (`splitFigures`,
  `vatFormRateColumnLabels`, `vatFormActivityLineLabel`, `vatFormBlockingCauses`, `VAT_FORM_NET_RATE_MISSING_CODE`) ;
  fixtures de test (`vat-form.test-helper.ts`, `vat-returns.test-helper.ts`, `vat-concordance.test-helper.ts`)
  étendues d'un formulaire, d'un instantané et d'une concordance TDFN.
- [ ] **T3 — Adresse** (AC-7) : `vat-form-url.ts` et ses tests.
- [ ] **T4 — Section II** (AC-2, AC-3) : `VatFormFigures.svelte` ; `VatFormScreen.svelte` passe `suppliesPerActivity`
  et `method`.
- [ ] **T5 — Détail** (AC-8) : `VatFormBoxDetail.svelte` (`detailTarget`, `contributionsTo`, résumé, acquisition en
  mode `single`), `VatFormScreen` (`openDetail`, `estOuvert`, `retirerUnDetailInvalide`, état `activity`).
- [ ] **T6 — Avertissements et causes bloquantes** (AC-9, AC-10) : `VatFormWarningDetail.svelte` (prop `activities`),
  `VatFormWarnings.svelte` (props `isAdmin`, `activities`, lien vers les activités), `VatFormActivityShares.svelte`
  (neuf), `VatFormXmlExport.svelte`, `VatFilingPanel.svelte`, `VatFormScreen.svelte`
  (`filingFormState.blockingCauses`, lecture des parts).
- [ ] **T7 — Dépôt et concordance** (AC-11 à AC-16, AC-25, AC-26) : `VatFilingPanel.svelte`, `VatReturnFiledView.svelte`,
  `VatReturnDelta.svelte`, `VatAnnualReconciliation.svelte`, `vat-annual.ts`, `VatReturnFileDialog.svelte`,
  `VatConcordanceSection.svelte`, `VatFormNonDeductible.svelte` et `VatFormBoxDetail.svelte:75` (taux par `formatSwissRate` et `common-vat-rate` ; gabarits `vat-returns-delta-rate` et `vat-returns-stale-rate` à `{ $rate }%` en `it-CH` et `en-CH`, AC-26).
- [ ] **T8 — PDF** (AC-17, AC-26) : `crates/kesh-report/src/pdf/vat_form.rs` (cellules de taux par `format_vat_rate` de 85-4a, champ `rate_language` ; `taux_colle` retirée, `couper_en_lignes` sans coupe avant un « % » seul, C-5b-21, C-5b-23 ; `format_rate` retirée s'il ne lui reste aucun appelant, AC-26), tests `pdf/vat_form/tests.rs`, fixture
  `vat_form_fixture.rs` (formulaire TDFN synthétique).
- [ ] **T9 — CSV** (AC-19) : `crates/kesh-report/src/csv.rs` (`rang_du_chiffre` par méthode comprise) et ses tests.
- [ ] **T10 — Libellés du PDF** (AC-18, AC-26) : `crates/kesh-api/src/routes/vat_periods.rs` (le `match` unique,
  `rate_language`) et ses tests.
- [ ] **T11 — Textes** (AC-23) : quatre catalogues, G33 (h), `sitesTotal` recompté.
- [ ] **T12 — Manuel FR** (AC-22) et figures.
- [ ] **T13 — `docs/api-external.md`** (AC-19) : colonne `Activité` du CSV, `Chiffre` interne, PDF d'une méthode simple.
- [ ] **T14 — E2E et captures** (AC-20, AC-21) : aides neuves de `helpers/vat-form-fixtures.ts` (`creerActiviteAvecTaux`,
  `reglerAnneeSimple`, `method` en paramètre) ; `vat-form.spec.ts` étape (7) relue (AC-20).
- [ ] **T15 — Gates** (section « Gates prescrits ») ; Change Log (trend des passes, décomptes recomptés).

## Dev Notes

### Ce que cette story ne fait pas

- Aucun calcul : chiffres, taux nets, impôts, parts et caducité viennent de la réponse de 86-5a1 (et de
  l'instantané, 86-5a1 et 86-5a2) ; l'écran ne fait que les sommes de contrôle du détail (`sumAmounts`, exactes).
- Ni le XML (86-5a1 : `simpleTaxRateMethod`, variante `NetTaxRate` ; le bouton reste celui de 83-5b), ni l'écriture
  de décompte en TDFN (epic « Comptabiliser et payer », ex-86-7), ni le taux forfaitaire (ex-86-6, epic de suite :
  il activera `flat_rate` sur la même mécanique), ni l'écran
  des activités et de leurs taux (86-2), ni les parts des activités hors du formulaire (86-3, route `…/shares`).
- Aucun numéro de chiffre TDFN **écrit** (celui des lignes d'activité vient de la réponse et ne s'affiche pas,
  C-5b-14), aucun nom de code, aucune chaîne de méthode ailleurs que dans `isSimpleVatMethod`, le `switch` de
  `vatFormRateColumnLabels` et le `match` de `libelles_du_pdf` (côté Rust, `methode_simple` lit `variante_simple` de
  86-5a1).
- Aucun calcul des parts : le bloc des parts (AC-9 (b)) affiche ce que la route de 86-3 rend.

### Ce qui change, et ce qui se préserve

- **Préservé, à l'identique** : le rendu de la méthode effective (écran, PDF, ordre du CSV) hors de la forme des taux
  (AC-26, décision du mainteneur C-0-21), les `data-testid`
  existants, le parcours de dépôt, les refus et leur affichage, la lecture tracée de `…/form` une fois par couple
  (C-2-35 de 83-2b), le motif `method_not_served` pour le taux forfaitaire (non servi à la sortie de l'Epic 86).
- **Change** : la section II d'une méthode simple ; le détail d'une activité ; le texte et le lien des causes
  bloquantes quand le taux net manque ; le PDF d'une méthode simple ; une colonne en fin de CSV ; la forme des taux
  à l'écran et au PDF du formulaire (AC-26).

### Pièges

- **Deux activités au même taux net** : ne jamais trouver une ligne par activité ni ses contributions par le taux
  (`rateEquals`) ; toujours par `activityId`. Mutation M2.
- **`rate` et `tax` nuls** (taux manquant) : `formatReportAmount(null)` n'existe pas ; rendre « taux net manquant » /
  « — » avant d'appeler le formateur (`formatSwissRate` lève sur `null` ou une chaîne illisible, contrat de 85-4b ; vaut aussi pour les écarts d'un brouillon périmé,
  AC-16).
- **Le PDF ne doit pas changer en effective, hors des cellules de taux** (AC-26) : la fixture existante redonne le même
  texte extrait, cellules de taux exceptées (test de non-régression d'abord, avant toute modification de
  `dessiner_section_impot`).
- **Un taux se rend par une seule règle** (AC-26, C-0-27) : à l'écran le nombre par `formatSwissRate(rate, locale)` et le
  « % » par le gabarit de la locale (`common-vat-rate` de 85-4b pour un taux seul), jamais `formatReportAmount`
  (« 8.10 % »), `tauxCourt` suivi d'un « % », un « % » écrit dans le code ou dans une chaîne de gabarit TypeScript hors du
  repli français d'un `i18nMsg`, ni une espace insécable ; au PDF `format_vat_rate` de 85-4a, jamais `format_rate` de
  `pdf.rs` (« 8.13 % »). L'API garde ses chaînes à point (`"7.80"`) ; l'E2E compare les taux rendus par la même règle.
  Mutation M20.
- **Le « % » ne commence jamais une ligne du PDF** (C-5b-23) : `format_vat_rate` rend « 8,1 % » à espace ordinaire en
  `fr-CH` et en `de-CH`, que `split_whitespace` sépare ; `couper_en_lignes` lie le « % » à son prédécesseur. Mutation M21.
- **Un taux `null` dans un gabarit neuf** (C-5b-24) : `{ $rate }` y reçoit le texte déjà composé (`common-vat-rate` ou
  « taux net manquant ») ; un gabarit neuf qui écrirait lui-même « % » afficherait « taux net manquant % ».
- **G33 (f)** : `VAT_FORM_WARNING_LABELS` doit égaler `CodeAvertissementFormulaire::ALL` dans l'ordre ; si 86-5a1 a
  ajouté les codes et leurs entrées (D-1), ne pas les dupliquer ; sinon, les ajouter ici dans l'ordre exact de `ALL`.
  Une entrée par ligne, sans commentaire dans le bloc.
- **La garde G33 (e)** lit les constantes de `vat-form-labels.ts` : `VAT_FORM_NET_RATE_MISSING_CODE` est une chaîne,
  hors des formes numériques contrôlées ; la poser sur une seule ligne quand même (forme imposée du fichier).
- **`VatFormFigures` sert trois surfaces** (formulaire, brouillon, version déposée) : chaque surface passe sa
  `method` (formulaire : `form.method` ; instantané : `vatReturn.method` / `draft.method`), jamais celle de l'année.
- **Instantané d'avant la story** (brouillon TDFN figé par 86-5a1 sans `suppliesPerActivity`, si 86-5a1 l'avait omis) :
  lu comme `[]`, aucune erreur ; écart signalé à T0. En **effective**, 86-5a1 **omet** `suppliesPerActivity` (et
  `activityId`, `outsideVatAccounts`) : le lire comme `[]` partout (`?? []`), jamais `.length` sur `undefined`.
- **`splitFigures` sans 400** : la liste TDFN n'a ni 400, ni 405, ni 410, ni 420 ; chercher la section II par le
  chiffre 400 rend `-1` et jette 415, 500 et 510 en section I (AC-3 (a)). Mutation M14.
- **Une seule correspondance méthode → en-têtes**, à l'écran (`vatFormRateColumnLabels`) et au PDF (`match` de
  `libelles_du_pdf`) : le taux forfaitaire ne doit jamais se lire « Taux net » (ex-86-6, AC-20). Mutation M15.
- **Le 399 reste, le 479 s'en va** (Q-5b-5) : ne pas retirer le 399 par symétrie ; il porte l'impôt dû qui fait le
  solde.
- **Le bloc des parts ne bloque rien** : un échec de `…/shares` ne fait ni échouer ni masquer le formulaire
  (AC-9 (b)) ; il ne passe jamais par `vatFormBlockingCauses`.
- **Captures** : prises en haut de page (`capturer` de `vat-form.spec.ts`, en-tête collant).

### Dérogation à la règle de splitting (C-0-15)

La story touche, **par module métier** (§ *Règle de splitting préventif* du `CLAUDE.md`), `frontend/src/lib/features/vat-form/`,
`frontend/src/lib/features/vat-returns/`, `frontend/src/lib/shared/`, `kesh-report`, `kesh-api` et `kesh-i18n` — **six
modules, plus de cinq** (la fiche d'origine en comptait quatre, au niveau des seuls crates et paquets) : la règle
demanderait de la découper, et l'exception « cycle de dépendance ou fusions intermédiaires intestables » ne s'applique
pas ici.

**Motif de la dérogation : C-0-15 et C-0-18 du registre** (aucune fiche ne se découpe plus ; la borne de dix stories fixée au kickoff
l'interdit). Ce n'est pas un argument sur les modules. Deux contreparties :

1. **Développement en deux temps ordonnés**, chacun avec son commit et sa revue : **temps 1, les exports** — AC-17 à
   AC-19 et la part PDF de l'AC-26, avec leurs tâches (T8, T9, T10, T13 pour le CSV et le PDF), les clés du PDF et G33 (h) de T11 ; Rust seul,
   testable sans l'écran (un PDF et un CSV se lisent par leurs tests) ; **temps 2, l'écran** — AC-1 à AC-16, AC-20 à
   AC-25, la part écran de l'AC-26 et l'AC-27 (T2 à T7, le reste de T11, T12, T14), qui dépend du temps 1 pour le titre et les en-têtes communs. Entre les
   deux commits, l'écran d'une période TDFN n'existe pas encore (état de la branche, jamais publié, C-0-1).
2. **Si une passe de validation ou de revue voit un défaut recyclé** (né d'une remédiation, ou revenu sous une autre
   forme), le signal de découpage **se déclare** au Change Log et au rapport, sans faire sortir de story (C-0-18, fin de
   la cascade) : les deux temps restent strictement séparés, **chacun avec sa revue de code complète**. *(Rédaction de
   la validation P1 — découpage en 86-5b-i et 86-5b-ii, une autre story retirée — remplacée à la validation P2 par
   C-0-18.)*

### Mutations prescrites (chacune doit faire rougir au moins un test nommé au Change Log)

| # | Mutation | Test qui rougit (à nommer) |
|---|---|---|
| M1 | `VatFormFigures` ne rend pas `suppliesPerActivity` | Vitest : lignes par activité présentes, dans l'ordre |
| M2 | `contributionsTo` / `detailTarget` comparent le taux au lieu de `activityId` | Vitest : deux activités au même taux, détail de A sans les lignes de B |
| M3 | ligne 479 rendue pour une méthode simple (écran) ou imprimée (PDF) | Vitest `VatFormFigures` ; Rust `pdf/vat_form/tests.rs` |
| M4 | `vatFormBlockingCauses` compte `VAT_NET_RATE_MISSING` comme `uncounted` | Vitest : bandeau, lien, raison XML, raison du dépôt |
| M5 | lien « voir les lignes non comptées » offert sur le groupe `VAT_NET_RATE_MISSING` | Vitest `VatFormWarnings` |
| M6 | lien « Saisir le taux net » rendu à un non-Administrateur | Vitest `VatFormWarnings` |
| M7 | `isSimpleVatMethod('effective')` vrai, ou valeur inconnue vraie | Vitest `vat-method-label` |
| M8 | colonne `Activité` vide sur une contribution d'activité, ou insérée ailleurs qu'en dernier | Rust `csv.rs` |
| M9 | tri du CSV sans le rang de l'activité | Rust : deux activités au même chiffre et au même taux, enregistrements groupés par activité |
| M10 | titre du PDF effectif pour une année TDFN | Rust `vat_periods.rs` (tests de `libelles_du_pdf`) |
| M11 | `parseVatFormUrl` garde `activity` avec `rate` | Vitest `vat-form-url` |
| M12 | `VatReturnDelta` ignore `suppliesPerActivity` dans « Aucun écart » | Vitest `VatReturnDelta` |
| M13 | instantané : `method` de l'année courante passée au lieu de celle de l'instantané | Vitest `VatReturnFiledView` (instantané TDFN, année réglée en effective depuis) |
| M14 | `splitFigures` cherche la section II au chiffre 400 seul | Vitest `vat-form-labels` : liste TDFN (415 en section II, 500 et 510 hors section I) |
| M15 | l'en-tête du taux d'un `flat_rate` rendu « Taux net » (écran), ou titre/en-têtes du PDF d'un `flat_rate` pris à `net_tax_rate` | Vitest `vat-form-labels` ; Rust `vat_periods.rs` (`libelles_du_pdf`, trois méthodes) |
| M16 | le bloc des parts appelle la route pour une année effective, ou fait échouer le formulaire quand la lecture échoue | Vitest `VatFormActivityShares` et `VatFormScreen` |
| M17 | `rang_du_chiffre` du CSV lit `CHIFFRES_DU_FORMULAIRE` pour un formulaire TDFN | Rust `csv.rs` : ordre TDFN (numéro interne d'activité avant 415) |
| M18 | le détail d'une acquisition d'une méthode simple en mode `split` | Vitest `VatFormBoxDetail` |
| M19 | `computedTotals` rendu pour une concordance effective, ou non rendu pour une TDFN | Vitest `VatConcordanceSection` |
| M20 | un taux rendu à point en `fr-CH` (« 6.20 % » par `formatReportAmount`, ou « 8.13 % » par `format_rate` au PDF), `format_rate` gardé à une cellule du PDF du formulaire, un « % » écrit dans le code hors du repli d'un gabarit, une espace insécable avant « % », ou « 8.1 % » en `en-CH` (gabarit `it-CH`/`en-CH` resté à `{ $rate } %`) | Vitest `VatFormFigures`, `VatReturnDelta`, `VatReturnFileDialog` ; Rust `pdf/vat_form/tests.rs` |
| M21 | `couper_en_lignes` qui coupe avant un « % » seul (le « % » d'un taux isolé en tête de ligne, C-5b-23) | Rust `pdf/vat_form/tests.rs` (en-tête de la part non déductible, test de `couper_en_lignes`) |
| M22 | *(retirée à la validation P8 : C-0-27 retire l'espace insécable, donc `imprimable` et C-5b-22 ; numéro non réemployé)* | — |

### Inventaire des sites non résolus (classe : « une surface qui lit les lignes par taux sans lire les lignes par activité »)

Commande (relevé à la tête `403b05fe3`, à rejouer à T0 et au dernier commit) :

```sh
grep -rn "suppliesPerRate\|supplies_per_rate" frontend/src crates/kesh-report/src crates/kesh-api/src \
  --include=*.ts --include=*.svelte --include=*.rs | grep -v "test\|fixture"
```

| Site | Résolu par |
|---|---|
| `vat-form.types.ts:164`, `vat-returns.types.ts:99`, `:160`, `:369` | AC-1, AC-11, AC-14, AC-15 (champ `suppliesPerActivity` à côté) |
| `VatFormFigures.svelte:30`, `:48`, `:135` | AC-2 |
| `VatFormScreen.svelte:627` | AC-6 |
| `VatFormBoxDetail.svelte:22`, `:31` | AC-8 |
| `VatFilingPanel.svelte:495`, `VatReturnFiledView.svelte:68` | AC-11 |
| `VatReturnDelta.svelte:30` | AC-14 |
| `VatAnnualReconciliation.svelte:94` | AC-15 |
| `VatReturnFileDialog.svelte` (`list` des écarts, `:320-337`) | AC-16 |
| `crates/kesh-report/src/pdf/vat_form.rs:63`, `:96`, `:470` | AC-17 |
| `crates/kesh-api/src/routes/vat_periods.rs:466` | AC-18 |
| `crates/kesh-report/src/csv.rs` (contributions, `:1446-1452`) | AC-19 |
| `VatConcordanceSection.svelte`, `vat-concordance.types.ts:87` (ne lit aucune ligne par taux, mais la réponse de la concordance gagne `computedTotals`) | AC-25 |
| `crates/kesh-api/src/services/vat_xml.rs:629`, `depots_tva.rs:209`, `:472`, `:742`, `:868`, `concordance_annuelle.rs:917` | **hors de cette story** : serveur, 86-5a1 (`vat_xml.rs`) et 86-5a2 (`depots_tva.rs`, `concordance_annuelle.rs`) (D-1) |

Un site neuf rendu par la commande au dernier commit est soit résolu, soit ajouté à ce tableau comme angle mort
assumé, avec sa raison.

**Classe 2 — une surface qui suppose la liste des chiffres, ou le chiffre 400, de la méthode effective** (classe 2 de
l'inventaire de 86-5a1, laissée à cette story pour `kesh-report` et l'écran) :

```sh
grep -rn "CHIFFRES_DU_FORMULAIRE\|VAT_FORM_TAX_SECTION_FIRST_BOX\|VAT_FORM_BOX_INPUT_TAX\|CHIFFRE_TOTAL_IMPOT_PREALABLE" \
  frontend/src crates/kesh-report/src crates/kesh-api/src --include=*.ts --include=*.svelte --include=*.rs | grep -v "test\|fixture"
```

| Site | Résolu par |
|---|---|
| `vat-form-labels.ts:36`, `:146` (`splitFigures`) | AC-3 (a) |
| `VatFormFigures.svelte:164-180` (399 et 479) | AC-3 (c) |
| `crates/kesh-report/src/csv.rs:1389` (`rang_du_chiffre`) | AC-19 |
| `crates/kesh-report/src/pdf/vat_form.rs:411` (`chiffres_de_la_section_i`), `:497-503` (479) | AC-17 : la section I se lit sur la liste effective, qui contient la liste simple dans le même ordre relatif (AC-3 de 86-5a1, ex-AC-B2) — **inchangée** ; 479 non imprimé en méthode simple |
| `crates/kesh-api/src/routes/vat_periods.rs:505-558` | inchangé : table des libellés de chiffres, par `figures` du formulaire |

**Classe 3 — une surface qui écrit un taux (ou une part) sans passer par la règle unique** (`formatSwissRate` et le gabarit de la locale à l'écran, `format_vat_rate` au PDF, C-0-27) (AC-26 ; relevé à la tête
`403b05fe3`, à rejouer à T0 et au dernier commit) :

```sh
grep -rnE "(rate|Rate|Pct).{0,40} %|(rate|Rate|Pct).{0,40}%\`" frontend/src/lib/features/vat-form \
  frontend/src/lib/features/vat-returns --include=*.svelte --include=*.ts | grep -v "test"
```

| Site | Résolu par |
|---|---|
| `VatFormFigures.svelte:140`, `:147` | AC-26 (`formatSwissRate`, `common-vat-rate`) |
| `VatFormBoxDetail.svelte:75` | AC-26 |
| `VatFormNonDeductible.svelte:80`, `:82` (taux et part déductible) | AC-26 |
| `VatReturnDelta.svelte:112` (gabarit `vat-returns-delta-rate`) | AC-26 : le gabarit garde son « % » (`{ $rate }%` en `it-CH` et `en-CH`), `{ $rate }` par `formatSwissRate` |
| `VatReturnFileDialog.svelte:325` (gabarit `vat-returns-stale-rate`) | AC-26 : idem |
| `VatAnnualReconciliation.svelte:221` (`libelleDuTaux`), `:581` | AC-26 |
| `crates/kesh-report/src/pdf/vat_form.rs:252`, `:693`, `:700` (`format_rate`, `taux_colle`) | AC-26 (`format_vat_rate` de 85-4a) |
| `crates/kesh-report/src/pdf.rs:2031` (`format_rate` du PDF du **rapport TVA**, `render_vat_report_pdf` `:2046`, appelé `:2085`, `:2104`) | **hors de cette story** tant qu'il a ces appelants ; s'il n'en a plus à T0 (83-6 retire ce PDF), retiré avec ses tests par cette story (AC-26, AC-6 de 86-9) |
| `frontend/src/lib/features/products/product-helpers.ts:43` (`formatVatRate`) | **par 85-4b** (AC-18 : supprimé, son appelant passe à `formatSwissRate`) ; recontrôlé à T0 |

Un site neuf rendu par la commande au dernier commit est soit résolu, soit ajouté ici comme angle mort assumé. Les replis
français des gabarits qui gardent leur « % » (`'… { $rate } % …'` de `vat-returns-delta-rate`, `vat-returns-stale-rate` et
`common-vat-rate`) sont rendus par la commande et sont résolus par construction (le « % » du gabarit, C-0-27).

### Clés i18n neuves (quatre locales)

**Vingt-cinq clés**, chacune dans les quatre catalogues (100 entrées de catalogue ; les « sites » de `sitesTotal` se
recomptent par la garde) : `vat-form-activity-line`, `vat-form-column-turnover-gross`, `vat-form-column-net-rate`,
`vat-form-column-flat-rate`, `vat-form-net-rate-missing` (« taux net manquant »), `vat-form-detail-activity-title`,
`vat-form-detail-activity-summary`, `vat-form-detail-activity-summary-no-rate`, `vat-form-not-fileable-net-rate-missing`,
`vat-form-xml-not-fileable-net-rate-missing`, `vat-returns-prepare-blocking-net-rate-missing`,
`vat-form-warnings-set-net-rate`, `vat-form-warnings-ask-admin-net-rate`, `vat-form-net-rate-missing-detail`,
`vat-form-net-rate-missing-detail-no-activity`, `vat-form-net-rate-method-mismatch-detail`,
`vat-form-net-rate-method-mismatch-detail-no-activity`, `vat-form-line-not-served-detail`,
`vat-form-activity-shares-title`, `vat-form-activity-shares-unavailable`, `vat-form-concordance-computed-tax`,
`vat-returns-stale-activity`, `vat-returns-delta-activity`, `vat-form-pdf-title-net-tax-rate`, `vat-form-pdf-title-flat-rate`. **Deux clés
existantes changent de valeur** en `it-CH` et en `en-CH`, sans être neuves : `vat-returns-delta-rate` et
`vat-returns-stale-rate` passent de `{ $rate } %` à `{ $rate }%` (AC-26, C-0-27 ; `fr-CH` et `de-CH` gardent `{ $rate } %`,
`{ $rate }` reçoit `formatSwissRate`). Les gabarits neufs à `{ $rate }` ne portent pas de « % » (`{ $rate }` déjà composé
par `common-vat-rate` de 85-4b, C-5b-24) ; aucune clé neuve pour le taux seul (`common-vat-rate` est de 85-4b). **Aucune clé** pour
les avertissements des parts et de la caducité (réemploi de 86-3, AC-9 (b)). Les titres des **trois** codes
d'avertissement neufs (`vat-form-warning-<suffixe>`) sont à 86-5a1 (AC-29, ex-AC-G6). `vat-form-column-flat-rate` est posée ici
(AC-3 (b)) : l'epic de suite (ex-86-6) ne l'ajoute pas. Recompté (validation P3) : 26 clés (26 occurrences distinctes de la liste, 26 × 4 = 104 entrées). Recompté (validation P4, `vat-form-rate-percent` retirée par C-0-24) : 25 clés, 100 entrées.

### Tests prescrits (tests d'abord : chacun rougit sans le code)

- **Vitest** : `vat-method-label.test.ts` (`isSimpleVatMethod`, M7) ; `vat-form-labels.test.ts`
  (`vatFormActivityLineLabel`, `vatFormBlockingCauses` : aucun bloquant, l'un, l'autre, les deux ; M4 ;
  `splitFigures` : liste TDFN et liste effective, M14 ; `vatFormRateColumnLabels` : trois méthodes et valeur inconnue,
  accord avec `isSimpleVatMethod`, M15) ; `VatFormActivityShares.test.ts` (AC-9 (b), M16 ; texte par
  `vatActivityWarningText`) ; taux à la française dans `VatFormFigures.test.ts`, `VatReturnDelta.test.ts`,
  `VatAnnualReconciliation.test.ts`, `VatReturnFileDialog.test.ts` (AC-26, M20) ;
  `VatConcordanceSection.test.ts` (AC-25, M19) ;
  `vat-form-url.test.ts` (AC-7, M11, aller-retour) ; `VatFormFigures.test.ts` (AC-2, AC-3 : TDFN, effective inchangé,
  taux manquant, `interactive` faux ; M1, M3) ; `VatFormBoxDetail.test.ts` (AC-8 : deux activités au même taux, M2 ;
  résumé, variante sans taux) ; `VatFormWarnings.test.ts` et `VatFormWarningDetail.test.ts` (AC-9, AC-10 ; M5, M6) ;
  `VatFormXmlExport.test.ts` (raison) ; `VatFormScreen.test.ts` (AC-6 : TDFN servi, `flat_rate` `method_not_served`,
  TDFN + reçu `consideration_not_served` ; adresse `activity` ; `filingFormState.blockingCauses`) ;
  `VatFilingPanel.test.ts` (raison et lien, AC-10) ; `VatFilingSection.test.ts` (AC-12) ; `VatReturnFiledView.test.ts`
  (AC-11, M13) ; `VatReturnDelta.test.ts` (AC-14, M12) ; `VatAnnualReconciliation.test.ts` et `vat-annual.test.ts`
  (AC-15) ; `VatReturnFileDialog.test.ts` (AC-16).
- **Rust** : `crates/kesh-report/src/pdf/vat_form/tests.rs` — non-régression effective (texte extrait identique avant
  et après), TDFN (titre par libellé de test, lignes par activité, en-tête « TVA comprise », pas de 479, « — » pour un
  taux absent ; M3) ; `crates/kesh-report/src/csv.rs` (tests) — 20 colonnes, `Activité` en dernier, valeur, ordre
  effectif inchangé, ordre TDFN par `rang_du_chiffre`, groupement par activité, somme par activité égale à la base
  (M8, M9, M17) ; `crates/kesh-api/src/routes/vat_periods.rs` (tests) — titre et en-têtes par méthode (les trois) dans
  les quatre locales, libellés d'activité au même rang (M10, M15) ; `textes_coherents.rs` G33 (h).
- **E2E** : AC-20.

### Gates prescrits (au dernier commit de code de la story ; non lancés à la préparation)

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` ;
- **nextest complète** (`scripts/test-fast.sh`, base remise à zéro avant) — la story touche `kesh-report` et
  `kesh-api` (consignes de l'epic : nextest complète au dernier commit de code) ;
- gate frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ;
- **E2E partiel** des specs touchées ou neuves : `vat-form-net-tax-rate.spec.ts`, `vat-form.spec.ts`,
  `vat-returns.spec.ts`, `vat-return-correction.spec.ts`, `vat-annual-reconciliation.spec.ts`, `vat-concordance.spec.ts` ;
- au **temps 1** (PDF et CSV, sans le frontend) : fmt, clippy, nextest complète (`kesh-report`, `kesh-api`), et la spec
  E2E ne se rejoue qu'au temps 2 ; au **temps 2** : tout ce qui précède ;
- `scripts/gate-ci.sh` et E2E complet : fin d'epic. Tout sous `scripts/mem-guard.sh` et le verrou de gate.

### Fichiers

- **Modifiés** : `frontend/src/lib/features/vat-form/{vat-form.types.ts, vat-form-labels.ts, vat-form-url.ts,
  VatFormFigures.svelte, VatFormBoxDetail.svelte, VatFormNonDeductible.svelte, VatFormWarnings.svelte, VatFormWarningDetail.svelte,
  VatFormXmlExport.svelte, VatFormScreen.svelte, VatConcordanceSection.svelte, vat-concordance.types.ts,
  vat-concordance.test-helper.ts, vat-form.test-helper.ts}` et leurs tests ;
  `frontend/src/lib/features/vat-returns/{vat-returns.types.ts, vat-annual.ts, VatFilingPanel.svelte,
  VatReturnFiledView.svelte, VatReturnDelta.svelte, VatAnnualReconciliation.svelte, VatReturnFileDialog.svelte,
  vat-returns.test-helper.ts}` et leurs tests ; `frontend/src/lib/shared/utils/vat-method-label.ts` (+ test) ;
  `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; `frontend/tests/e2e/helpers/vat-form-fixtures.ts`
  (aides d'activité, de taux net et d'année simple) ; `frontend/tests/e2e/vat-form.spec.ts` (seulement si l'étape (7)
  relue à T0 a perdu un cas, AC-20) ; `crates/kesh-report/src/{pdf/vat_form.rs, pdf/vat_form/tests.rs, csv.rs, vat_form_fixture.rs}` ;
  `crates/kesh-api/src/routes/vat_periods.rs` ; `crates/kesh-api/tests/textes_coherents.rs` ;
  `crates/kesh-report/src/pdf.rs` (seulement si `format_rate` n'a plus d'appelant à T0, AC-26) ;
  `crates/kesh-i18n/locales/*/messages.ftl`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` ;
  `docs/api-external.md`.
- **Neufs** : `frontend/src/lib/features/vat-form/VatFormActivityShares.svelte` (+ son test) ;
  `frontend/tests/e2e/vat-form-net-tax-rate.spec.ts` ; `docs/manual/fr/screenshots/tva-tdfn-*.png`.
- **Jamais** : PDF des manuels (régénérés à la release), `CHANGELOG.md` (assemblé à la release), migrations.

### Références

- Conception finale (hors dépôt) § 1.4, § 3.1, § 5, § 6 ; `droit-tva.md` § 1, 1.1, 9.1-9.3, 11 (point 5).
- Fichier d'epic `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` (noms partagés, principes,
  fichiers communs) ; registre `epic-86-choix-autonomes.md` (C-0-1, C-0-5, C-0-6, C-0-11).
- Fiches modèles : `83-2a-formulaire-exports-serveur.md`, `83-2b-formulaire-ecran.md`, `84-3b-depot-ecran.md`,
  `84-4b-rectificatif-ecran.md`, `84-5-concordance-annuelle.md`.

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-5a1 (a, b, c, d, f, g, h) et 86-5a2 (instantané, delta, concordance annuelle et brouillon périmé de e ; g pour `:641`) | (a) `GET …/vat-periods/{year}/{period}/form` servi pour `net_tax_rate` (`200`), `flat_rate` encore `409 method_not_served`, TDFN + reçu `409 consideration_not_served` (C-0-11) ; l'export `…/form/export` servi du même coup, **sans garde**, dans la mise en page effective (AC-27 de 86-5a1, ex-AC-G4 : cette story le remplace). (b) `FormulaireTva.supplies_per_activity`, sérialisé **`suppliesPerActivity`**, **omis en effective**, présent en méthode simple (éventuellement vide) : éléments `{ box, activityId, activityNumber, label, rate, ownRate, base, tax }` triés par `activityNumber` ; `base` = chiffre d'affaires TVA comprise ; `rate`, `ownRate` et `tax` **`null`** quand aucun taux net de l'année n'est de la méthode (AC-6 de 86-5a1, C-5a-26) ; `box` = numéro **interne** (`CHIFFRE_PAR_ACTIVITE`, à confirmer) ; `supplies_per_rate` **vide** en méthode simple. (c) `Contribution.activity_id` sérialisé **`activityId`** (omis hors activité) et `outsideVatAccounts` (omis si faux, vrai pour le 415 TDFN) ; **aucune contribution d'impôt par ligne** en méthode simple (l'impôt se calcule sur la base cumulée de l'activité et des acquisitions) ; 415 porté par le montant de la ligne de correction. (d) **Trois** codes neufs dans `CodeAvertissementFormulaire::ALL` — `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` (bloquant), `VAT_NET_RATE_MISSING` (bloquant), `VAT_NET_RATE_METHOD_MISMATCH` — avec leurs titres (`cle_du_titre_d_avertissement`, quatre catalogues) et leurs entrées dans `VAT_FORM_WARNING_LABELS` (G33 (c) et (f) verts à la fin de 86-5a1, AC-10, AC-29) ; champs de l'avertissement : `activityId` (omis hors taux net), `date`, `expected` (méthode de l'année), `found` (méthode du taux lu, pour le mismatch) — **ni numéro, ni libellé d'activité, ni `year`, `share`, `threshold`, `periods`, `rateMethod`** (C-5a-26) ; **les avertissements des parts et de la caducité ne sont pas au formulaire** (Q-5a-7 : route des parts de 86-3, D-9). (e) Instantanés : `VatReturnDetail.suppliesPerActivity` (86-5a2 AC-6 ; omis en effective, figée au brouillon ; `rate`, `ownRate`, `tax` facultatifs, C-5a-27) ; `delta.suppliesPerActivity` (86-5a2 AC-3) (`box`, `activityId`, `activityNumber`, `label`, `rate`, `previousBase`, `currentBase`, `deltaBase`, `previousTax`, `currentTax`, `deltaTax`) ; concordance annuelle `suppliesPerActivity` (86-5a2 AC-1 ; `box`, identité, `rate`, `filedBase`, `ledgerBase`, `deltaBase`, `filedTax`, `ledgerTax`, `deltaTax` — ni `ownRate` ni `tax` ; son `blocking` reste la liste close de l'Epic 84 et ne porte jamais `VAT_NET_RATE_MISSING`, Q-5a2-1) ; écarts d'un brouillon périmé `rates[]` (86-5a2 AC-7) avec `list: "suppliesPerActivity"`, `activityId`, `activityNumber`, `label`, `category` omise. Lignes d'instantané (`VatReturnLine`) inchangées. (f) La concordance d'une période porte `method` et, en méthode simple, `computedTotals` `{ taxDue, inputTax }` (AC-15 de 86-5a1). (g) Manuel : ni 86-5a1 ni 86-5a2 **ne créent** `sec:decompte-tva-tdfn` (86-5a1 AC-30, 86-5a2 AC-15 : trois phrases) ; cette story la crée (AC-22). (h) `vat-form.spec.ts` étape (7) **convertie par 86-5a1** (T9, C-5a-18). **Tout écart de nom se recontrôle à T0 ; un champ manquant (b, c, e, f) est un écart de contrat signalé à l'orchestrateur, non comblé côté écran.** |
| **D-2** | 86-2 | `vat-activities/vat-activities.href.ts` exporte `VAT_ACTIVITIES_HREF` et `vatActivitiesHref(activityId?, year?)` (C-2-14, AC-18 de 86-2) ; la section porte `id="vat-activities"` et ouvre la saisie du taux de l'activité et de l'année de l'adresse (panneau de la page, C-0-22 : formulaire de plus de quatre champs ; adresse `/settings/vat?activity=<id>&year=<année>#vat-activities`), sans rien écrire. Le lien « Saisir le taux net » les réemploie (AC-10), jamais une chaîne recopiée. |
| **D-3** | 86-1b | Routes pour l'E2E : `POST /api/v1/vat-activities` (numéro, libellé ; la réponse porte la proposition de codes), `PUT /api/v1/vat-activities/{id}/net-rates/{year}` (corps `{ method, rate, ownRate?, grantedOn?, afcReference?, version? }`, **`rate` en chaîne décimale** `"7.80"`, `201` à la création, `200` au remplacement avec `version`), `POST /api/v1/vat-activities/{id}/codes` (confirmation des codes proposés, `201 { codes, updatedCodes }`) et `GET /api/v1/vat-codes` rendant `activityId` (code retrouvé par activité) ; refus `VAT_NET_RATE_FROZEN` sur un taux couvert par un dépôt (l'E2E ne le provoque pas ; il est à 86-5a2, AC-12). |
| **D-4** | 86-3 | Une écriture de vente d'une année en TDFN, codée avec un code d'activité en rôle `base`, TVA comprise, sans ligne de TVA, acceptée par `POST /api/v1/journal-entries` ; `VAT_NET_RATE_MISSING` seulement averti à la saisie (l'E2E saisit une vente d'une activité sans taux). |
| **D-5** | ex-86-6 (epic de suite des taux forfaitaires, fiche `moved`) | Réemploiera `isSimpleVatMethod`, `vatFormRateColumnLabels` (dont l'arme `flat_rate` et la clé `vat-form-column-flat-rate`, **posées ici**), la clé `vat-form-pdf-title-flat-rate`, le `match` de `libelles_du_pdf`, `vatFormActivityLineLabel`, le bloc des parts et les aides E2E de `helpers/vat-form-fixtures.ts` (`method` en paramètre) ; ne crée ni second prédicat, ni second libellé d'activité, ni seconde clé d'en-tête. Rien n'est attendu d'elle par cette story. |
| **D-6** | Epic 84 | Composants de 84-3b, 84-4b, 84-5 tels que sur la branche (cités ci-dessus) ; 84-6b (`VatReturnDocumentsPanel`) indépendant de la méthode : rien n'est attendu de lui au-delà de sa présence éventuelle (AC-13). |
| **D-7** | Epic 85 (85-4a, 85-4b) | Le formulaire lit le grand livre ; les documents en TDFN (86-4a) produisent des lignes que l'écran montre comme toute ligne codée. **La règle unique des taux** (C-0-27, AC-26) : à l'écran le nombre par `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`, release des Epics 81 à 83, commit `a7f177a2f`, reprise par la branche avant le développement ; lève sur une chaîne illisible) et le « % » par le gabarit de la locale, la clé `common-vat-rate` pour un taux seul et la suppression de `formatVatRate` étant de 85-4b (AC-18, C-4b-12 : « 8,1 % » en `fr-CH`, « 8.1 % » en `de-CH`, espace ordinaire, « 8.1% » en `it-CH` et `en-CH`) ; au serveur `kesh_core::accounting::vat_lines::format_vat_rate(&Decimal, LangueTaux)` et l'enum `LangueTaux` posés par 85-4a (AC-6, C-4a-23, Q-4a-p7-1 : mêmes chaînes, « % » compris), avec la conversion `Locale` → `LangueTaux` qu'emploient ses appelants. Absents de la branche au développement : signalé à l'orchestrateur à T0, aucun formateur ni clé de remplacement. |
| **D-8** | Epic « Comptabiliser et payer » (ex-86-7) | Rien : la concordance des comptes de TVA en TDFN s'affiche telle que 86-5a1 la sert, avec l'impôt calculé (AC-25) ; le manuel en dit la limite (AC-22). |
| **D-9** | 86-3 | `GET /api/v1/vat-activities/shares?year=` (réponse : `year`, `method`, `provisional`, `thresholdPct`, `periodsBeforeLapse`, `total`, `activities[]` avec `activityId`, `activityNumber`, `label`, `active`, `turnover`, `sharePct`, `netRate` (objet `{ rate, method, ownRate }` ou `null`), et, **à la racine**, `warnings[]` `{ code, activityId, lapsedFrom? }`) ; client `getVatActivityShares(year)` exporté de `vat-activities.api.ts` (fichier de 86-2, aucun second client) ; texte d'un avertissement annuel par la fonction pure exportée **`vatActivityWarningText(w, activite, reponse, locale)`** de `vat-activities-labels.ts` (AC-12 de 86-3, reprise de 86-5b P1 : table `VAT_ACTIVITIES_WARNING_LABELS`, seuil et périodes lus de la réponse, taux par la règle de C-0-27 — `formatSwissRate` et gabarit —, telle que 86-3 la reprend à son étape 0). Le bloc des parts (AC-9 (b)) l'appelle, sans second libellé ; sa signature se relit à T0. |

## Choix autonomes et questions produit

- **C-5b-1 — Une ligne par activité en miroir d'une ligne par taux**, avec `base` pour le chiffre d'affaires TVA
  comprise (et `previousBase`, `filedBase`… dans le delta et la concordance) : les surfaces du dépôt se généralisent
  par une seule forme de ligne ; seul le libellé change. Alternative : `turnover` (nom de la norme) ; écartée (deux
  familles de noms dans les instantanés). Adopté par 86-5a1 et 86-5a2 (D-1, C-5a-26) ; réversible avant développement.
- **C-5b-2 — Les deux listes se rendent sans condition de méthode** ; la méthode ne décide que des en-têtes et du
  total 479. Motif : un rendu de moins à brancher, et un instantané mixte impossible à afficher faux. Réversible.
- **C-5b-3 — Pas de ligne 479 en méthode simple** (écran et PDF) : aucun impôt préalable en TDFN ni au taux
  forfaitaire (`droit-tva.md` § 1) ; un total à zéro ou négatif (415 seul) serait trompeur. 415 reste rendu comme
  chiffre s'il est dans `figures` ; **le 399 reste** (Q-5b-5). Alternative : garder 479 ; écartée. Réversible.
- **C-5b-4 — Paramètre d'adresse `activity`** (identifiant), exclusif de `rate` : une ligne par activité se désigne
  par son activité, non par un taux que deux activités peuvent partager. Réversible avant la fusion.
- **C-5b-5 — Détail d'une activité en mode `single`** (contribution de base TVA comprise) avec une phrase de résumé :
  aucune contribution d'impôt par ligne en TDFN (D-1 (c)) ; une colonne d'impôt vide tromperait. Réversible.
- **C-5b-6 — Une seule fonction des causes bloquantes**, `vatFormBlockingCauses` ; le taux net manquant n'offre pas
  « voir les lignes non comptées » (les lignes sont comptées, c'est le taux qui manque) mais le lien vers la saisie du
  taux (Administrateur) ou la phrase pour les autres rôles. Les boutons restent inactifs sur tout bloquant. Réversible.
- **C-5b-7 — Colonne `Activité` ajoutée en dernière position du CSV** : un lecteur qui lit les colonnes par rang ne
  casse pas ; le `Code TVA` seul ne suffit pas (nom modifiable par l'utilisateur). Alternative : pas de colonne ;
  écartée (le CSV est l'instrument de contrôle « Σ des lignes = chiffre », par activité en TDFN). Noté aux notes de
  version comme changement du fichier.
- **C-5b-8 — Titres du PDF par méthode, `flat_rate` compris dès maintenant** : un `match` exhaustif sur `VatMethod`
  sans bras par défaut ; la clé du taux forfaitaire coûte une ligne par catalogue et évite un `_ =>`. G33 (h) garde
  la complétude. Réversible.
- **C-5b-9 — Les avertissements de part et de caducité se lisent de la route des parts de 86-3, hors du formulaire**
  (Q-5a-7 : ils portent sur l'année, le formulaire sur une période ; le calcul n'est pas répété au formulaire). L'écran
  appelle `getVatActivityShares(year)` une fois par année, en lecture, et réemploie les textes de 86-3 ; un échec de
  lecture ne touche pas le formulaire (AC-9 (b)). *Amendé à la validation P1* : la fiche d'origine les attendait au
  formulaire, avec `activityNumber`, `year`, `share`, `threshold`, `periods` sur chaque avertissement — ce que 86-5a1 ne
  sert pas. Alternative écartée : les ajouter au formulaire (recalcul des parts annuelles à chaque lecture). Réversible.
- **C-5b-10 — Le libellé « Activité <numéro> — <libellé> » en un seul endroit** par surface (écran :
  `vatFormActivityLineLabel` ; PDF : même clé, résolue par `kesh-api`).
- **C-5b-11 — L'écran est écrit pour les deux méthodes simples** (`isSimpleVatMethod`) : l'epic de suite (ex-86-6)
  n'aura qu'à servir le formulaire. Générique (principe 1).
- **C-5b-12 — Une spec E2E neuve** plutôt qu'un allongement de `vat-form.spec.ts` (déjà un seul long test
  séquentiel) ; l'étape (7) de celle-ci est reprise par 86-5a1 (C-5a-18) ; elle se relit à T0 (AC-20). Réversible.
- **C-5b-13 — Un dépôt TDFN se lit tel que figé** : numéro, libellé et taux net de l'instantané, jamais relus de
  `vat_activities` (une activité renommée ensuite ne change pas un décompte déposé). Adopté par 86-5a1 et 86-5a2 (D-1 (e)).
- **C-5b-14 — Le numéro interne des contributions par activité ne s'affiche pas comme un chiffre** (écran, PDF,
  titre du détail) : 86-5a1 le pose (`CHIFFRE_PAR_ACTIVITE`) comme clé de contribution, « jamais écrit dans le XML » et
  « à confirmer » (`droit-tva.md` § 11, point 5) ; l'imprimer comme chiffre du formulaire ferait lire un numéro non
  confirmé comme un numéro de formulaire. Les lignes se reconnaissent à l'activité (numéro et libellé de l'activité,
  `data-testid` par `activityId`) ; l'adresse du détail garde `box` (clé interne) et `activity`. Le CSV, instrument de
  contrôle, garde la colonne `Chiffre` brute, dite « numéro interne » dans `docs/api-external.md`. Alternative :
  afficher le numéro ; écartée tant que § 11.5 est ouvert. Réversible (une cellule).
- **C-5b-15 — Une seule correspondance méthode → en-têtes de la section II**, à l'écran (`vatFormRateColumnLabels`,
  un `switch` exhaustif) et au PDF (le `match` de `libelles_du_pdf`), sur les **mêmes clés** ; le taux forfaitaire a sa
  clé (`vat-form-column-flat-rate`) posée ici, que l'epic de suite réemploiera (reprise croisée de l'ex-86-6 P1). Alternative : une clé
  de colonne unique « Taux » ; écartée (le formulaire de l'AFC nomme le taux). Réversible.
- **C-5b-16 — Le détail d'une acquisition d'une méthode simple se lit en mode `single`** (base) : 86-5a1 ne pose aucune
  contribution d'impôt par ligne ; la colonne d'impôt de la mise en page à deux colonnes y serait vide sous un impôt non
  nul. Réversible.
- **C-5b-17 — La concordance d'une période en méthode simple montre l'impôt calculé** (`computedTotals`, une ligne)
  sans note de principe (Q-5b-1) : le tableau est à zéro par construction (86-5a1, point 6 du modèle), et seul le
  montant calculé évite de le lire comme une anomalie. Réversible.
- **Q-5b-1 — Une note à l'écran sur la concordance des comptes de TVA en TDFN** (l'impôt n'est porté aux comptes qu'à
  la comptabilisation du décompte, epic « Comptabiliser et payer », ex-86-7) ? **Réponse retenue en attendant** : la ligne de l'impôt calculé (AC-25, C-5b-17)
  et rien de plus à l'écran ; la concordance s'affiche telle que servie, et le manuel dit le reste (AC-22, (5) et (6)).
- **Q-5b-2 — Afficher la part de chaque activité au formulaire** (colonne « part ») ? **Réponse retenue** : non ;
  les parts se lisent à l'écran des activités (86-3), le formulaire n'en montre que les avertissements (bloc de l'AC-9 (b)).
- **Q-5b-3 — Mentionner à l'écran que les numéros des chiffres TDFN sont à confirmer** (`droit-tva.md` § 11, point 5) ?
  **Réponse retenue** : non à l'écran ni au PDF ; le manuel l'écrit comme limite ; le XML, qui seul se dépose, ne porte
  que l'activité et son taux.
- **Q-5b-4 — Distinguer à l'écran un taux propre d'un taux emprunté à une autre activité** (`ownRate`, C-0-8) ?
  **Réponse retenue** : non dans cette story (`ownRate` est servi, D-1 (b), mais l'écran ne le rend pas) ; l'avertissement des 10 % le dit
  quand il compte.
- **Q-5b-5 — Le total « impôt dû » (399) en méthode simple** : la liste des chiffres TDFN de 86-5a1 n'en porte pas
  (`CHIFFRES_FORMULAIRE_SIMPLE`), mais le total sert de base au solde (500/510 = `taxDue`). **Réponse retenue** : la
  ligne reste, avec le libellé et le numéro de la méthode effective, jusqu'à la confirmation du formulaire 2025
  (`droit-tva.md` § 11, point 5), dite au manuel (limites) ; la retirer ou la renuméroter est une cellule. À signaler à
  l'orchestrateur.
- **Q-5b-6 — Le bloc des parts signale-t-il qu'elles sont provisoires** (`provisional` de la réponse de 86-3, jusqu'à la
  fin de l'année) ? **Réponse retenue** : non dans cette story ; l'écran des activités (86-3) porte le badge ; le bloc du
  formulaire renvoie à l'année dans son titre. Réversible.

- **C-5b-18 — Les taux à la française, par la règle unique de l'Epic 85** (décision du mainteneur C-0-21, arbitrage
  C-0-24, amendés par C-0-27 du registre ; AC-26) : à l'écran le nombre par `formatSwissRate(rate, locale)` et le « % » par
  le gabarit de la locale (`common-vat-rate` de 85-4b pour un taux seul), au PDF `format_vat_rate` de 85-4a, sur
  **toutes** les cellules de taux des tables que la story touche, effective comprise : en TDFN, les acquisitions au taux
  légal et les activités au taux net partagent la section II, et deux formes dans une table se liraient comme deux sortes de
  taux. Le CSV et l'API gardent le point (données, non affichage). Alternatives écartées : `formatReportAmount`
  (« 8.10 % », rendu actuel), `tauxCourt` + « % » écrit ici, une fonction propre à la story (`vatFormRate`, retirée à la
  validation P4). Effet visible en effective (« 8.10 % » → « 8,1 % » en `fr-CH`, « 8.1 % » en `de-CH`, « 8.1% » en `it-CH` et
  `en-CH`), dit aux notes de version. Réversible (un appel par cellule). L'inventaire « classe 3 » liste les sites.
- **C-5b-19 — Classement des formes d'écran** (règle d'interface C-0-22 ; AC-27) : la story n'ajoute aucun formulaire ni
  dialogue ; ceux qu'elle touche sont des sections de page ou des confirmations ; la saisie du taux net, atteinte par
  lien, est un formulaire de 86-2 de quatre champs ou plus, donc un panneau de la page : la fiche ne dit plus
  « dialogue » et ne dépend pas de la forme (lien `vatActivitiesHref`). Réversible.
- **C-5b-20 — (retiré à la validation P4)** : le choix d'origine (une fonction `vatFormRate` et une clé `vat-form-rate-percent`)
  est remplacé par C-0-24 du registre, un seul formateur, celui de l'Epic 85, le « % » et l'espace insécable dans la fonction
  (C-5b-18). Reste de ce choix : les gabarits existants `vat-returns-delta-rate` et `vat-returns-stale-rate` perdent leur « % »
  et reçoivent `{ $rate }` déjà formaté. Numéro non réemployé. *Amendé à la validation P8 (C-0-27)* : ce reste tombe — les
  deux gabarits **gardent** leur « % », collé en `it-CH` et `en-CH` (AC-26).
- **Q-5b-7 — Le PDF du formulaire suit-il C-0-21, et comment, sans formateur de taux par locale côté Rust ?**
  **Réponse retenue** (amendée à la validation P4 par C-0-24) : oui pour **toutes** les cellules de taux du PDF du formulaire
  (la section II mêle acquisitions et activités ; la part non déductible aussi) ; elles passent par `format_vat_rate` de 85-4a
  (champ `rate_language: LangueTaux` des libellés), sans `decimal_separator`, sans fonction de `vat_form.rs`. `format_rate` de
  `pdf.rs` est celui du PDF du **rapport TVA** (non des factures, qui sont dans `kesh-qrbill`), hors de cette story (À
  reprendre : 86-9 ou une issue). Alternatives écartées : changer `format_rate` pour tous les PDF (hors du périmètre) ; ne
  traiter que les lignes d'activité (deux formes dans une table) ; une fonction `decimal_separator(locale)` de `kesh-i18n`
  (retirée à la P4). Réversible avant développement. *Amendé à la validation P8* : forme de C-0-27 (espace ordinaire, aucune insécable) ;
  `format_rate` est retirée par cette story si elle n'a plus d'appelant à T0 (AC-26, reprise de 86-9).
- **C-5b-21 — Le « % » d'un taux de `fr-CH` ne se coupe pas au PDF** (validation P5 ; AC-26) : `taux_colle` (`vat_form.rs:662`)
  retirait l'espace ordinaire d'un taux de l'en-tête de la part non déductible pour que `couper_en_lignes` ne rejette pas « % »
  en tête de ligne. Le formateur de 85-4a rend « 8,1\u{a0}% » (insécable) en `fr-CH` et `couper_en_lignes` coupe par
  `split_whitespace`, qui coupe aussi à l'insécable. Option retenue : `couper_en_lignes` ne coupe plus aux U+00A0 (filtre
  `char::is_whitespace` sauf U+00A0), `taux_colle` est retirée. Alternatives : garder `taux_colle` en retirant aussi l'insécable
  (le taux imprimé perd son espace en `fr-CH`, contre la décision du mainteneur) ; écartée. Effet de bord : un libellé de
  catalogue qui contient un U+00A0 ne se coupe plus à cet endroit (largeur mesurée comme tout mot, coupe dans le mot en dernier
  recours). Réversible (une ligne et son test). *Amendé à la validation P6* : l'insécable ne survit pas à l'impression
  (C-5b-22) ; ce choix ne règle que la coupe. Aucun libellé de catalogue du formulaire ne porte U+00A0 (le test de
  `vat_periods.rs:712` refuse tout caractère hors cp1252) : l'effet de bord ne touche que le texte libre (motif d'une
  correction). *Amendé à la validation P8 (C-0-27, aucune espace insécable)* : ce qui ne valait que pour U+00A0 se retire —
  `couper_en_lignes` garde `split_whitespace`, sans filtre « sauf U+00A0 », et l'effet de bord disparaît ; restent `taux_colle`
  retirée et le « % » lié à son prédécesseur (C-5b-23).
- **C-5b-22 — (retiré à la validation P8, C-0-27)** : le choix (substituer U+00A0 par une espace ordinaire au seul point
  d'impression, aide `imprimable` dans `ligne`, mutation M22) n'avait d'objet que pour l'espace insécable, que C-0-27 retire :
  `format_vat_rate` rend une espace ordinaire, imprimée telle quelle par la police intégrée (Helvetica, WinAnsi). Numéro non
  réemployé.
- **C-5b-23 — Le « % » d'un taux reste lié à son prédécesseur à la coupe des lignes du PDF** (validation P7 ; récrit à la
  validation P8 sur l'arbitrage C-0-27 du registre ; AC-26, C-5b-21). Contexte : la validation P7 avait relevé que la
  planification de l'Epic 85 changeait la forme du formateur unique (`formatSwissRate` et gabarit de locale, espace
  ordinaire), et avait écrit une fiche qui tenait pour les deux formes ; le mainteneur a tranché (C-0-27) : une seule forme,
  « 8,1 % » en `fr-CH` et « 8.1 % » en `de-CH` à espace ordinaire, « 8.1% » en `it-CH` et `en-CH`, aucune espace insécable,
  `formatSwissRate` à l'écran, `format_vat_rate` au serveur. Option retenue : la fiche est écrite à cette seule forme ; au PDF,
  `couper_en_lignes` garde `split_whitespace` et **lie** un mot réduit à « % » à son prédécesseur (une unité « 8,1 % »,
  jointe par une espace ordinaire), si bien que « % » ne commence jamais une ligne ; le texte imprimé est la sortie du
  formateur, sans substitution. Alternatives : garder `taux_colle` (« 8,1% », contre C-0-27) ; ne rien lier (« % » isolé en
  tête de ligne dans une colonne étroite) ; écartées. Réversible (quelques lignes et leur test).
- **C-5b-24 — Un gabarit neuf dont le taux peut manquer reçoit le taux déjà composé** (validation P8 ; AC-8, AC-14, AC-16,
  AC-26). Contexte : sous C-0-27, le « % » est posé par le gabarit de la locale ; or `vat-form-detail-activity-summary`,
  `vat-returns-delta-activity` et `vat-returns-stale-activity` affichent un taux net qui peut être `null` (« taux net
  manquant ») — un gabarit qui écrirait `{ $rate } %` afficherait « taux net manquant % ». Option retenue : ces trois
  gabarits reçoivent `{ $rate }` **déjà composé** — `common-vat-rate` de 85-4b (nombre par `formatSwissRate`, « % » de la
  locale) ou « taux net manquant » — et ne portent pas de « % » ; aucune clé neuve (25 clés, 100 entrées, inchangé). Les deux
  gabarits existants (`vat-returns-delta-rate`, `vat-returns-stale-rate`), dont le taux n'est jamais `null`, gardent leur « % »
  comme le veut l'Epic 85. Alternatives : une variante `-no-rate` par gabarit (deux clés de plus, huit entrées) ; un « % »
  écrit dans le code (contre C-0-27) ; écartées. Réversible (trois gabarits et leurs appels).

## Notes de version (à assembler à la release)

- **Ajouté** — **Le décompte TVA en méthode des taux de la dette fiscale nette, à l'écran** : sur *Mensuel* →
  *Décompte TVA*, une période d'une année en TDFN montre une ligne par activité (taux net de l'année, chiffre
  d'affaires TVA comprise, impôt), le détail des lignes de chaque activité et les avertissements de la TDFN : taux net
  manquant (le décompte ne se calcule ni ne se dépose tant qu'il manque, avec un lien vers sa saisie), taux d'une autre
  méthode, ligne que la méthode ne sert pas ; et, d'après les parts de l'année, part d'une activité au-delà de 10 %
  sans taux propre et taux devenu caduc. La concordance d'une période montre l'impôt calculé. Le PDF suit la méthode
  (titre, en-têtes, lignes par activité, sans impôt préalable). Dépôt, rectificatif, concordance annuelle et pièces se
  font comme en méthode effective.
- ⚠️ **Changé** — le **CSV** des lignes comptées du décompte gagne une colonne `Activité`, en dernière position.
- **Changé** — les taux du décompte TVA (écran, PDF, dépôt, rectificatif, concordance annuelle) s'écrivent dans la forme
  de la langue, sans zéro final : « 8,1 % » en français, « 8.1 % » en allemand, « 8.1% » en italien et en anglais ; le CSV et
  l'API gardent le point.
- ⚠️ **Limites** — les numéros des chiffres du formulaire TDFN depuis 2025 restent à confirmer sur le formulaire de
  l'AFC ; une année en TDFN et en contre-prestations reçues n'est pas encore servie (Epic 87).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), en autonomie ; aucune fiche sœur de l'Epic 86 n'existait : attentes en
  D-1 à D-8, à recontrôler à la validation.
- 2026-12-10 — **Validation P1** (passe complète, contexte frais). Décompte avant remédiation : **0 CRITICAL, 1 HIGH,
  9 MEDIUM, 8 LOW**, tous de la fiche d'origine (aucune passe antérieure, donc aucun recyclage : la fiche a été écrite
  avant ses sœurs, dont 86-5a a ensuite changé les formes à sa propre validation). HIGH : (H1) `splitFigures`
  (`vat-form-labels.ts:144-154`) cherche la section II au chiffre 400 (`:36`), absent de la liste TDFN de 86-5a :
  415, 500 et 510 tombaient en section I → AC-3 (a), M14. MEDIUM : (M1) AC-9 attendait au formulaire les avertissements
  des parts et de la caducité et des champs (`activityNumber`, `year`, `share`, `threshold`, `periods`, `rateMethod`)
  que 86-5a ne sert pas (C-5a-26, Q-5a-7), et ignorait `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` → AC-9 (a) par `activityId`
  dans `suppliesPerActivity`, AC-9 (b) bloc des parts lu de la route de 86-3 (D-9), C-5b-9 amendé, M16 ; (M2) le
  numéro interne des contributions par activité (`CHIFFRE_PAR_ACTIVITE`, « à confirmer ») affiché comme chiffre du
  formulaire (écran, PDF, titre du détail) → C-5b-14 ; (M3) détail d'une acquisition en mode `split` sans contribution
  d'impôt par ligne → mode `single`, C-5b-16, M18 ; (M4) « quatre modules, sans dérogation » : six modules métier →
  section « Dérogation » (C-0-15, deux temps ordonnés, exports puis écran) ; (M5) en-têtes de colonnes figés sur
  « Taux net » et deux champs de colonne neufs au PDF, contre la reprise de 86-6 (une seule correspondance méthode →
  clé) → `vatFormRateColumnLabels` et `match` de `libelles_du_pdf` sur les mêmes clés, `vat-form-column-flat-rate`
  posée ici, PDF sans champ de colonne neuf, `methode_simple` lit `variante_simple` de 86-5a, C-5b-15, M15 ; (M6)
  `rang_du_chiffre` du CSV (`csv.rs:1388-1395`) lit la liste effective, site laissé à 86-5b par 86-5a (classe 2) →
  AC-19, inventaire classe 2, M17 ; (M7) types et attentes contraires à 86-5a : `suppliesPerActivity` omis en
  effective, `ownRate`, `rate`/`tax` `null` jusque dans l'instantané, le delta et la concordance annuelle (C-5a-27) →
  AC-1, AC-11, AC-14, AC-15, D-1 réécrite ; (M8) `computedTotals` de la concordance, attendu de 86-5b par 86-5a (D-4),
  non affiché → AC-25, C-5b-17, M19, capture 11 ; (M9) aides E2E d'activité et de taux net que 86-6 attend de
  86-5b (D-6, AC-21) absentes → `helpers/vat-form-fixtures.ts` (T14). LOW remédiés : D-3 (`rate` en chaîne, route de
  confirmation des codes, 86-1b) ; lien « Saisir le taux net » par `vatActivitiesHref` et par entrée (C-2-14 de 86-2) ;
  étape (7) de `vat-form.spec.ts` reprise par 86-5a (C-5a-18) ; section du manuel non créée par 86-5a (AC-H1) ; total 399
  conservé, question Q-5b-5 ; trois codes neufs et non quatre ; gates par temps, `vat-concordance.spec.ts` à l'E2E
  partiel ; clés recomptées (24, 96 entrées de catalogue). Symptômes grepés par la valeur dans la fiche : `quatre codes`,
  `Quatre modules`, `toujours présent`, `l'a créée`, `column_net_rate`, `column_turnover_gross`, `activityLabel`,
  `rateMethod`, `lapsed-detail`, `above-threshold`, `D-1 (d)`, `Proposé à 86-5a`. Vérifié sans rien à remédier : lignes
  citées de `VatFormFigures.svelte`, `VatFormWarnings.svelte`, `VatFormXmlExport.svelte`, `VatFilingPanel.svelte`,
  `VatFormScreen.svelte`, `vat-form-labels.ts`, `csv.rs`, `pdf/vat_form.rs`, `vat_periods.rs` relues au code ; `VatMethod::ALL`
  (`vat_codes.rs:131`) ; clés `vat-form-column-rate`/`-base`, `vat-form-pdf-title` au catalogue fr-CH. **Signal de
  splitting** : déclaré, non recyclé ; C-0-15 s'applique (dérogation tenue, découpage 86-5b-i / 86-5b-ii seulement sur
  défaut recyclé). Statut laissé `drafted` (un HIGH et des MEDIUM ont été rendus).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée, contexte frais, une lentille : la remédiation de la
  P1 (`d78898dc3`), plus les axes imposés (décisions du mainteneur C-0-21 et C-0-22, renvois 86-5a → 86-5a1/86-5a2,
  C-0-19, reprises croisées). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 3 LOW**. Aucun MEDIUM n'est un
  défaut créé par la P1 : tous viennent de la fiche d'origine ou de textes justes à leur date que des décisions
  postérieures (découpage de 86-5a, C-0-18, C-0-21, C-0-22) ont rendus faux. MEDIUM : (M1, C-0-21) taux écrits
  « 6,20 % » ou rendus par `formatReportAmount` (« 8.10 % », `VatFormFigures.svelte:140`, `:147`), aucun formateur nommé,
  PDF par `format_rate` (« 8.13 % », `pdf.rs:2031`) → AC-26 (`tauxCourt`, `vat-code-select.ts:168`, toutes les cellules
  de taux des tables touchées ; PDF par `decimal_separator` de `kesh-i18n` et une fonction de `vat_form.rs`), AC-3,
  AC-17 (non-régression effective hors cellules de taux), AC-20, AC-22, Pièges, Dev Notes, T1, T2, T7, T8, T10,
  fichiers, notes de version, C-5b-18, Q-5b-7, M20 ; (M2, C-0-22) aucun classement des formulaires et dialogues, et la
  saisie du taux net (formulaire de 86-2 de quatre champs ou plus) dite « dialogue » (AC-10, D-2) → AC-27 (tableau de
  classement), C-5b-19 ; (M3) renvois à la fiche 86-5a, `split` (C-0-18), par ses anciens numéros d'AC (B2, B3, B5, B9,
  C2, C5, D1, D3, D7, G4, G6, H1) → 86-5a1 / 86-5a2 et leurs numéros, ligne par ligne selon le rapport du découpage
  (en-tête, attentes, AC-1, AC-3, AC-6, AC-8, AC-9, AC-16 à AC-20, AC-22, AC-25, T0, Dev Notes, inventaires, D-1, choix) ;
  (M4) « jusqu'à 86-6 », « avant 86-6 », « 86-6 n'y ajoute », « (86-7) », « routes de 86-1 », « (86-4) » contraires à
  C-0-16 à C-0-18 → « ex-86-6 (epic de suite) », « ex-86-7 », 86-1b, 86-4a, sans promesse ; (M5) la dérogation (point 2,
  rédaction P1) prescrivait le découpage en 86-5b-i / 86-5b-ii sur défaut recyclé, contraire à C-0-18 → signal déclaré,
  deux temps stricts chacun avec sa revue complète. LOW remédiés : (L1, résidu du patch P1 : `:144-154` corrigé l. 121,
  laissé faux l. 99-102) lignes de `vat-form-labels.ts` relues au code (`:40`, `:57`, `:93`, `:145-155`, `findIndex`
  `:146`) ; (L2) D-9 : `warnings[]` à la racine, `netRate` objet (réponse de 86-3, l. 357-372) ; (L3, reprise croisée)
  AC-9 (b) et D-9 réemploient `vatActivityWarningText(w, activite, reponse, locale)` de 86-3 (AC-12 de 86-3), sans
  seconde composition. Vérifié sans rien à remédier : AC-3 (a) contre `splitFigures` (`:145-155`) et la liste TDFN de
  86-5a1 (`CHIFFRE_PAR_ACTIVITE` = 322 hors de `figures`, AC-2 de 86-5a1) ; AC-19 contre `rang_du_chiffre`
  (`csv.rs:1388-1394`, 322 et 38x rangés avant 415) ; AC-17 contre `dessiner_section_impot` (`vat_form.rs:467-503`) ;
  AC-9 (a) contre AC-10 de 86-5a1 ; AC-11, AC-14, AC-15 contre C-5a-26 et C-5a-27 ; `VatReturnFileDialog` (une case à
  cocher par étape, `:263`, `:378`). C-0-19 tenu (parts au seul `…/shares`). Symptômes grepés par la valeur dans la
  fiche : `dialogue du taux`, `6,20`, `un seul champ`, `octet près`, `AC-[BCDGH][0-9]` (restes : renvois `ex-AC-…`
  voulus), `jusqu'à 86-6`, `avant 86-6`, `en 86-6`, `(86-7)`, `86-4)`, `86-5a` nu (restes : en-tête historique,
  mentions du découpage), `rien ne change`, `à l'identique`, `8.10 %`, `accesseur`, `86-5b-i`. Aucune clé i18n ajoutée
  (24 clés, 96 entrées, inchangé ; le séparateur décimal vient d'un `match`, non du catalogue). **Signal de
  splitting** : non levé (aucun défaut recyclé ; MEDIUM 9 → 5, distincts) ; C-0-18 s'applique. Statut laissé `drafted`
  (des MEDIUM ont été rendus).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** — passe ciblée, contexte frais, une lentille : la remédiation de la
  P2 (`b248aa391`), plus les reprises croisées (jusqu'à « Depuis 86-5b P2 »). Décompte avant remédiation : **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 4 LOW**. MEDIUM : (M1, **recyclage** : vient de la rédaction de l'AC-26 de la P2) le « % » d'un taux
  laissé « dans le gabarit ou le catalogue », écrit en Svelte et en littéraux de gabarit (`VatFormFigures.svelte:140`,
  `:147`), à espace ordinaire dans les gabarits existants `vat-returns-delta-rate` et `vat-returns-stale-rate`, contre la
  reprise de 86-3 P5 et P6 (« jamais du code », espace insécable U+00A0 écrite au catalogue `fr-CH`) → une seule fonction
  `vatFormRate` (`tauxCourt` + clé neuve `vat-form-rate-percent`, `fr-CH` et `de-CH` `{ $value } %` à espace insécable,
  `it-CH` et `en-CH` `{ $value }%`), `rate_suffix` du PDF de la même clé, tests par `textContent()` avec U+00A0, C-5b-20,
  AC-17, AC-2, AC-8, AC-16, Pièges, M20 ; (M2, **recyclage** : liste de sites de l'AC-26, P2) quatre sites de taux
  oubliés sur le même écran (`VatFormBoxDetail.svelte:75`, `VatFormNonDeductible.svelte:80` et `:82`,
  `VatAnnualReconciliation.svelte:221` et `:581`), et un « tableau de la concordance annuelle » dit à cellule de taux alors
  que le libellé de ligne est composé en code (`:221`) → inventaire « classe 3 » (commande rejouée : neuf sites, dont deux
  hors de la story, nommés), C-5b-18 amendé, T7 ; (M3, fiche d'origine et reprise de 86-5a2 P1) les lignes par activité
  du delta (AC-14), de la concordance annuelle (AC-15) et du brouillon périmé (AC-16) sans gabarit propre (celui du delta
  porte `{ $box }` et une catégorie, absents d'une activité, C-5b-14) et sans traitement du `rate` et des impôts `null`
  que 86-5a2 sert aux écarts (AC-3 et AC-7 de 86-5a2) → clé `vat-returns-delta-activity`, `VatStaleRate` à champs
  `string | null`, « taux net manquant » et « — », clé de boucle par `activityId`. LOW remédiés : (L1) D-3 « il est à
  86-5a » → 86-5a2 (reprise de 86-5a2 P1) ; (L2) D-2 : adresse `/settings/vat?activity=<id>&year=<année>#vat-activities`
  (reprise de 86-2 P2) ; (L3) AC-9 (b) : `year` et `lapsedFrom` lus par `vatActivityWarningText` (reprise de 86-3 P5) ;
  (L4) police du PDF et espace insécable : contrôle à T0 (AC-26). Clés : 24 → 26 (104 entrées de catalogue, recomptées
  depuis la liste de la fiche), deux clés existantes dont la valeur change. Reprises croisées appliquées : 86-5a2 P1, 86-3
  P4, P5 et P6 (espace et « % »), 86-2 P2 (adresse) ; montants : les cellules d'une table existante gardent
  `formatReportAmount` (`montant`, même table que les taux), `formatSwissAmount` de la reprise de 86-3 P4 n'est pas introduit
  dans cette story (même rendu, un seul formateur par table). Symptômes grepés par la valeur : `{ $rate } %`, `% :`,
  `86-5a)`, `24 clés`, `96 entrées`, `deux champs`, `quatre champs`, `formatReportAmount(.*rate` (restes : sites hors story,
  nommés à l'inventaire). **Signal de splitting** : défaut recyclé (M1 et M2 naissent de la remédiation de la P2) — déclaré ;
  C-0-18 : aucune story ne sort, deux temps stricts, chacun avec sa revue de code complète. Statut laissé `drafted` (des
  MEDIUM ont été rendus).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** — passe ciblée, contexte frais, une lentille : la remédiation de la
  P3 (`51af889a1`), sous l'arbitrage C-0-24 du registre (postérieur à la P3, il prime), plus les reprises croisées
  (jusqu'à « Depuis 86-1b P1 »). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 2 LOW**. MEDIUM : (M1,
  **recyclage** : vient de la remédiation M1 de la P3) `vatFormRate`, la clé `vat-form-rate-percent`, `rate_suffix` et
  `decimal_separator` de `kesh-i18n` contredisent C-0-24 (un seul formateur, celui de l'Epic 85 ; ni `tauxCourt` + « % »,
  ni clé portant le « % », ni fonction serveur neuve) et la table de cas de 85-4b (Q-4b-2 : « 8.1% » hors du français, là
  où la clé prescrivait `{ $value } %` en `de-CH`) → AC-26 récrite sur `formatVatRate(d, locale)` de 85-4b à l'écran et
  `kesh_core::accounting::vat_lines::format_vat_rate(&rate, LangueTaux)` de 85-4a au PDF (champ `rate_language` de
  `VatFormPdfLabels` au lieu de `decimal_separator` et `rate_suffix`, AC-17), un taux `null` rendu « taux net manquant »
  avant l'appel (le contrat de `formatVatRate` rend `""`), AC-8, AC-14 à AC-16, T2, T7, T8, T10, Pièges, M20, Fichiers
  (`formatting.rs` retiré), clés 26 → 25 (100 entrées, recomptées depuis la liste), C-5b-20 retiré, C-5b-18 et Q-5b-7
  amendés ; l'inventaire « classe 3 » est gardé ; (M2, fiche d'origine, rendu faux par C-0-24) D-7 disait n'attendre
  « rien directement » de l'Epic 85 → D-7 nomme `formatVatRate` (85-4b) et `format_vat_rate` / `LangueTaux` (85-4a),
  absence signalée à T0 ; (M3, **recyclage** : inventaire « classe 3 » de la P3, frontend seul) les cellules de taux de la
  part non déductible du PDF (`vat_form.rs:693`, `:700`, `taux_colle(&format_rate(…))`) restaient hors de l'AC-26, d'où
  deux formes de taux dans un même PDF → ajoutées à l'AC-26 et à l'inventaire (`vat_form.rs:252`, `:693`, `:700`). LOW
  remédiés : (L1) `pdf.rs:2031` (`format_rate`) est le PDF du **rapport TVA** (`render_vat_report_pdf`, `:2046`), non
  des factures (dans `kesh-qrbill`) → AC-26, Pièges, inventaire ; (L2) reprise de 86-5a2 P2 : D-1 (e) l'instantané
  `VatReturnDetail.suppliesPerActivity` est de 86-5a2 AC-6, et le `blocking` de la concordance annuelle ne porte jamais
  `VAT_NET_RATE_MISSING` (Q-5a2-1). Symptômes grepés par la valeur : `vatFormRate`, `vat-form-rate-percent`,
  `rate_suffix`, `decimal_separator`, `taux_de_la_locale`, `formatting.rs`, `tauxCourt`, `factures`, `26 clés`,
  `104 entrées`, `86-5a1 AC-18` (restes : entrées passées du Change Log et choix amendés, laissés comme relevés datés) ;
  exemples de taux à virgule passés à l'espace insécable. **Signal de splitting** : défauts recyclés (M1 et M3 naissent
  de la remédiation de la P3, sous un arbitrage du registre venu après elle) — déclaré ; C-0-18 : aucune story ne sort,
  deux temps stricts, chacun avec sa revue de code complète. Statut laissé `drafted` (des MEDIUM ont été rendus).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** — passe ciblée, contexte frais, une lentille : la remédiation de la
  P4 (`090600117`) et les reprises croisées jusqu'à « Depuis 86-5b P4 ». Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 2 LOW**. MEDIUM : (M1, **recyclage** : vient de la remédiation M3 de la P4) elle prescrivait que `taux_colle`
  « disparaisse s'il n'a plus d'appelant », alors qu'elle collait le « % » dans l'en-tête de la part non déductible
  (`vat_form.rs:693`, `:700`) que `couper_en_lignes` (`:159`, `split_whitespace`) coupe aussi aux espaces insécables : le
  « 8,1 % » de `format_vat_rate` (85-4a) se serait coupé avant « % » et aurait perdu son insécable au texte imprimé →
  AC-26 (PDF), C-5b-21 neuf (`couper_en_lignes` sans coupe aux U+00A0, `taux_colle` retirée), T8, tests (en-tête en `fr-CH`,
  `couper_en_lignes`, assertion `:536`), mutation M21. LOW remédiés : (L1) C-5b-18, C-5b-20 et Q-5b-7 gardaient leur texte
  d'origine (`tauxCourt`, `vatFormRate`, `decimal_separator`) sous un amendement en queue → réécrits à l'état courant,
  C-5b-20 réduit à une mention de retrait ; (L2) notes de version : l'effet dans les trois autres locales (« 8.10 % » →
  « 8.1% ») n'était pas dit. Relu et juste au code : sites `VatFormFigures.svelte:140`, `:147`, `VatFormBoxDetail.svelte:75`,
  `VatFormNonDeductible.svelte:80`, `:82`, `VatAnnualReconciliation.svelte:221`, `:581`, `VatReturnDelta.svelte:112`,
  `VatReturnFileDialog.svelte:325` ; `vat_form.rs:252`, `:662`, `:693`, `:700` ; `pdf.rs:2031` (rapport TVA) ; `kesh-report`
  dépend de `kesh-core` (`Cargo.toml:8`) et `libelles_du_pdf` est dans `kesh-api` (`vat_periods.rs:424`, qui porte `Locale`) ;
  contrats de 85-4a (`format_vat_rate(&Decimal, LangueTaux)`) et de 85-4b (`null` → `""`) ; 25 clés recomptées depuis la
  liste. Symptômes grepés par la valeur : `taux_colle`, `split_whitespace`, `vatFormRate`, `rate_suffix`,
  `decimal_separator`, `tauxCourt`, `25 clés`, `100 entrées`, `C-5b-20`. **Signal de splitting** : défaut recyclé (M1 naît de
  la remédiation de la P4) — déclaré ; C-0-18 : aucune story ne sort, deux temps stricts, chacun avec sa revue de code
  complète. Statut laissé `drafted` (un MEDIUM a été rendu, une passe de plus s'impose).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** — passe ciblée, contexte frais, une lentille : la remédiation de la
  P5 (`9bd25c43c`) et les reprises croisées jusqu'à « Depuis 86-5b P5 ». Décompte avant remédiation : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 4 LOW**. MEDIUM : (M1, **recyclage** : vient de la remédiation M1 de la P5, C-5b-21, sur la prescription
  PDF de la P4) C-5b-21, AC-26 et M21 promettaient que « 8,1 % » garde son espace insécable au texte imprimé ; or la police
  intégrée du PDF ne peut pas écrire U+00A0 (`pdf.rs:54-56`, `est_cp1252` ; table WinAnsi de `lopdf` 0.31 : 0xA0 nommé
  `space`, `string_to_bytes` retire le caractère ; `kesh-qrbill/src/largeurs.rs:505`) : le taux se serait imprimé « 8,1% »
  et le test prescrit n'aurait pas pu passer → C-5b-22 neuf (`imprimable` dans `ligne`, seul point d'impression,
  U+00A0 → espace ordinaire après la coupe ; `couper_en_lignes` mesure la forme imprimée), AC-17, AC-26 (texte, tests),
  T8, Pièges, mutation M22, C-5b-21 amendé. LOW remédiés : (L1) le filtre « sauf U+00A0 » écrit `'\u{a0}'` aurait fait
  rougir la garde `le_code_de_production_de_pdf_ne_contient_que_du_cp1252`, qui lit `pdf/vat_form.rs` et refuse tout
  échappement `\u{…}` → `0xA0_u8 as char` prescrit ; (L2) l'assertion `CODEINC — TAUXINCONNU — PARTCODE: 50.00%`
  (`tests.rs:547`) change aussi et n'était pas nommée ; (L3) D-9 disait encore « taux par `tauxCourt` » (C-0-24) ;
  (L4) l'effet de bord de C-5b-21 sur les libellés de catalogue est sans objet (`vat_periods.rs:712` refuse U+00A0). Relu
  et juste au code : `vat_form.rs:155` (`couper_en_lignes`), `:159` (`split_whitespace`), `:200`-`:221` (`ligne`,
  `write_inline`, `write_right`), `:252`, `:433`, `:435`, `:662` (`taux_colle`), `:693`, `:700` ; `tests.rs:536`, `:547` ;
  `kesh-qrbill/src/texte.rs:184` (`texte_imprime` rend U+00A0 en espace). Symptômes grepés par la valeur : `u{a0}`,
  `insécable au`, `police du PDF`, `8,1%`, `50.00%`, `tauxCourt`, `C-5b-22`, `M22`. **Signal de splitting** : défaut
  recyclé (M1 naît de la remédiation de la P5) — déclaré ; C-0-18 : aucune story ne sort, deux temps stricts, chacun avec
  sa revue de code complète. Statut laissé `drafted` (un MEDIUM a été rendu, une passe de plus s'impose).
- 2026-12-10 — **Validation P7 (ciblée sur la P6)** — passe ciblée, contexte frais, une lentille : la remédiation de la
  P6 (`6132690c0`) et les reprises croisées jusqu'à « Depuis 86-5b P6 ». Décompte avant remédiation : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 2 LOW**. La remédiation de la P6 est juste au code (`vat_form.rs:155`, `:159`, `:200`-`:221`, `:433`-`:435`,
  `:662`-`:700` ; `pdf.rs:54-56`, `:5711-5724` pour la garde cp1252 ; `vat_periods.rs:712` ; `tests.rs:536`, `:547` ;
  `kesh-qrbill/src/texte.rs:184`) et sans copie restante (grep de `insécable`, `U+00A0`, `u{a0}`, `8,1%` dans la fiche).
  MEDIUM : (M1, **fait nouveau, pas un recyclage** : la planification de l'Epic 85 a changé à 15:04, après la P6) la
  forme du formateur unique (`formatSwissRate` et gabarit de locale, « 8,1 % » et « 8.1 % » à espace ordinaire, « aucun
  `formatVatRate` frontend ») contredit AC-26, D-7, C-5b-21 et C-5b-22, écrits pour la forme C-0-24 à U+00A0 ; avec une
  espace ordinaire, `couper_en_lignes` couperait avant « % » → C-5b-23 neuf (la fiche tient pour les deux formes : nom et
  sortie lus à T0 ; `couper_en_lignes` lie un « % » seul à son prédécesseur), AC-26, D-7, T8, mutation M21. LOW remédiés :
  (L1) le filtre « `char::is_whitespace` sauf U+00A0 » rend des mots vides s'il est écrit en `split` → filtre prescrit
  (C-5b-23) ; (L2) le test de `couper_en_lignes` ne disait pas si U+00A0 est rendu tel quel ou substitué → rendu tel quel,
  la substitution est de `ligne` (AC-26). Reprises croisées vérifiées appliquées (renvois 86-5a1/86-5a2, 86-4b, 86-3,
  panneau du taux, `"7.80"`). Symptômes grepés par la valeur : `insécable`, `U+00A0`, `u{a0}`, `formatVatRate`,
  `formatSwissRate`, `8,1 %`, `C-5b-23`, `M21`. **Signal de splitting** : aucun (le MEDIUM ne vient d'aucune remédiation).
  Statut laissé `drafted` (un MEDIUM a été rendu, une passe de plus s'impose).
- 2026-12-10 — **Validation P8 (ciblée sur la P7)** — passe ciblée, contexte frais, une lentille : la remédiation de la
  P7 (`253746222`), sous l'arbitrage C-0-27 du registre (décision du mainteneur, postérieure à la P7, qui tranche C-5b-23),
  plus les reprises croisées jusqu'à « Depuis 86-9 P1 ». Dernière passe permise (plafond de huit). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**. MEDIUM : (M1, **fait nouveau, pas un recyclage** : C-0-27) AC-26,
  D-7, C-5b-18, C-5b-20 à C-5b-23, T2, T7, T8, Pièges, M20 à M22, inventaire « classe 3 », clés i18n et notes de version
  étaient écrits pour la forme C-0-24 (`formatVatRate`, U+00A0, « 8.1% » hors du français, « % » jamais au catalogue) ou
  pour les deux formes (C-5b-23 de la P7) → fiche récrite à la seule forme de C-0-27 : à l'écran le nombre par
  `formatSwissRate`, le « % » par le gabarit de la locale (`common-vat-rate` de 85-4b pour un taux seul), « 8,1 % » et
  « 8.1 % » à espace ordinaire, « 8.1% » en `it-CH` et `en-CH` ; au PDF `format_vat_rate` imprimé tel quel ;
  `couper_en_lignes` garde `split_whitespace` et lie un « % » seul à son prédécesseur ; ce qui ne valait que pour
  l'insécable est retiré (filtre « sauf U+00A0 », aide `imprimable`, constante `0xA0_u8 as char`, garde cp1252 citée) :
  C-5b-21 amendé, C-5b-22 et M22 retirés, C-5b-23 récrit ; les gabarits existants `vat-returns-delta-rate` et
  `vat-returns-stale-rate` gardent leur « % » (`{ $rate }%` en `it-CH` et `en-CH`). (M2, fiche d'origine, révélé par
  C-0-27) les trois gabarits neufs dont le taux peut manquer auraient affiché « taux net manquant % » si le « % » y était
  posé → C-5b-24 neuf (`{ $rate }` déjà composé par `common-vat-rate` ou « taux net manquant » ; aucune clé neuve, 25 clés,
  100 entrées inchangées), AC-8, AC-14, AC-16, Pièges. LOW remédiés : (L1) reprise de 86-9 P1 non appliquée — `format_rate`
  (`pdf.rs:2031`) retirée avec ses assertions (`:3828-3829`, `:5512`) si elle n'a plus d'appelant à T0 → AC-26, T8,
  inventaire, Fichiers, Q-5b-7 ; (L2) la commande de l'inventaire « classe 3 » rend désormais les replis français des
  gabarits qui gardent leur « % » → dits résolus par construction ; (L3) `8,1~\%` du manuel : la liaison LaTeX ne met aucun
  U+00A0 dans le texte → précisé ; (L4) quatre « 8,1 % », « 6,2 % », « 7,8 % » de la fiche (AC-2, AC-17, AC-20, notes de
  version ; un cinquième dans C-5b-22, retiré) portaient un U+00A0 littéral → espace ordinaire ; (L5) notes de version et C-5b-18 : formes `de-CH`, `it-CH`,
  `en-CH` dites. Symptômes grepés par la valeur dans toute la fiche : `formatVatRate`, `U+00A0`, `u{a0}`, `0xA0`,
  octet U+00A0 littéral, `insécable`, `imprimable`, `perdent leur`, `sort du gabarit`, `8.1% » dans`, `C-0-24`, `C-5b-22`,
  `M22`, `format_rate` ; ne restent que les entrées historiques annotées (C-5b-20, C-5b-21, C-5b-22 retiré, Change Log).
  **Signal de splitting** : aucun (les MEDIUM ne viennent d'aucune remédiation). **Clôture au plafond** (règle du
  `CLAUDE.md`, décision du 2026-10-24) : les deux MEDIUM sont remédiés sans passe de plus ; le recontrôle se fait à l'étape 0
  (T0) et se déclare au Change Log, ligne lue citée — lignes lues à cette passe : `formatSwissRate`
  (`a7f177a2f:frontend/src/lib/shared/utils/amount-format.ts:76-80`, rend le seul nombre, virgule en français),
  `vat-codes-select-option` (`a7f177a2f`, `de-CH/messages.ftl:5148` `{ $rate } %`, `en-CH/messages.ftl:5154` `{ $rate }%`),
  AC-18 de 85-4b (`common-vat-rate`, suppression de `formatVatRate`) et AC-6 de 85-4a (`format_vat_rate`, « 8,1 % » à
  U+0020) sur `epic/tva-5-documents` (`32b6f21de`), `couper_en_lignes` (`vat_form.rs:155-196`, `split_whitespace` `:159`),
  `taux_colle` (`:662`), gabarits `vat-returns-delta-rate` et `vat-returns-stale-rate` (`fr-CH/messages.ftl:6202`, `:6068` ;
  `en-CH` `:6110`, `:5976`, `{ $rate } %` aujourd'hui), `VatAnnualReconciliation.svelte:221`, `:581`,
  `VatFormNonDeductible.svelte:80`, `:82`, `format_rate` (`pdf.rs:2031`, appelants `:2085`, `:2104`). À T0 : présence de
  `formatSwissRate`, `common-vat-rate` et `format_vat_rate` sur la branche, sortie de `format_vat_rate` (« 8,1 % »),
  appelants restants de `format_rate`. Statut passé à `ready-for-dev`.
