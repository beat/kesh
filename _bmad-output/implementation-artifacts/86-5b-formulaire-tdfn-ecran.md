# Story 86-5b — Formulaire TDFN, l'écran

Status: drafted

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
  l'écran ; le serveur est 86-5a. Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`.
- **Modules touchés** (règle de splitting préventif) : `frontend` (paquet npm : `lib/features/vat-form/`,
  `lib/features/vat-returns/`, `lib/shared/utils/vat-method-label.ts`, specs E2E), `kesh-i18n` (quatre catalogues),
  `kesh-report` (PDF et CSV du formulaire : c'est là que l'Epic 83 les produit), `kesh-api` (libellés du PDF,
  `routes/vat_periods.rs` ; garde G33 de `tests/textes_coherents.rs`). **Quatre modules**, sous le seuil de cinq :
  sans dérogation. `docs/` n'est pas un module (manuel FR, `docs/api-external.md`). Aucune ligne de `kesh-core`, de
  `kesh-db` ni de `kesh-vat`.
- **Aucune migration.** **Aucun changement de contrat de l'API JSON** (l'écran consomme ce que 86-5a sert) ;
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
   XML » (§ 3.1). Le XML est à 86-5a (`simpleTaxRateMethod`, variante `NetTaxRate`) ; l'écran en garde le bouton.
4. **Avertissements** (fichier d'epic, principe 4 ; § 1.4) : la part d'une activité au-delà de 10 % sans taux propre
   et la caducité d'un taux (art. 86 al. 1 et 4 OTVA) **avertissent** ; une ligne d'activité sans taux net pour son
   année « rend le formulaire de la période non calculable (avertissement bloquant qui nomme l'activité) » ;
   `VAT_NET_RATE_METHOD_MISMATCH` avertit d'un taux d'une autre méthode que celle de l'année.
5. **Dépôt, gel, rectificatif, concordance annuelle, pièces** (§ 6, Epic 84) : mêmes gestes en TDFN ; l'instantané
   porte la méthode (`vat_returns.method` admet les trois méthodes, 84-1). 86-5a y branche la TDFN ; cette story
   **affiche** ce que l'instantané porte, sans changer de parcours.
6. **Générique** (principe 1) : aucun nom de code du jeu suisse, aucun numéro de chiffre TDFN écrit dans l'écran ; les
   chiffres, les taux nets et les activités viennent de la réponse. L'écran est écrit pour les **deux méthodes
   simples** (`net_tax_rate`, `flat_rate`) : 86-6 n'y ajoute que ce qui distingue le taux forfaitaire (C-5b-11).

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
  ligne, sans commentaire) ; `VAT_FORM_TOTAL_BOXES` `:130` ; `VAT_FORM_WARNING_LABELS` `:147-157` (neuf codes, ordre
  de `CodeAvertissementFormulaire::ALL`) ; `vatFormRateLineLabel` `:183-189` ; `splitFigures` `:235-245`.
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

### Les exports (Epic 83, 83-2a, 83-3b) — produits par `kesh-report`, branchés par `kesh-api`

- **Route** `crates/kesh-api/src/routes/vat_periods.rs` : `export_vat_period_form` `:119-180` — refus du formulaire par
  le service tracé `rapports::formulaire_tva_rapport` (le même que `…/form` : **une année servie par 86-5a l'est aussi à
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

### Ce que la story ne trouve pas, et attend de 86-5a

Rien, à la tête lue, ne porte les **chiffres par activité** : ni `kesh-core` (`FormulaireTva`,
`crates/kesh-core/src/accounting/vat_form.rs:810-833`, sans `supplies_per_activity`), ni les instantanés, ni les codes
d'avertissement TDFN. La forme attendue est fixée à la section **Dépendances** (D-1), en miroir exact des lignes par
taux (C-5b-1).

## Critères d'acceptation

### Le formulaire d'une année en méthode simple

**AC-1 — Les types reflètent les chiffres par activité.** `vat-form.types.ts` gagne `VatFormActivityLine` — `box`,
`activityId`, `activityNumber`, `label`, `rate: string | null` (taux net ; `null` s'il manque), `base` (chiffre
d'affaires **TVA comprise**), `tax: string | null` (`null` si le taux manque) — et `VatForm.suppliesPerActivity?:
VatFormActivityLine[]` (absent ou vide en méthode effective, lu comme `[]`) ; `VatFormContribution.activityId?:
number | null` ; `VatFormWarning` gagne les champs facultatifs de D-1 (`activityId`, `activityNumber`,
`activityLabel`, `year`, `share`, `threshold`, `periods`, `rateMethod`). Aucun montant converti en `number`.

**AC-2 — Les lignes par activité, à la section II.** `VatFormFigures.svelte` reçoit `suppliesPerActivity` (défaut
`[]`) et `method` ; il rend, **après** les lignes par taux des ventes et **avant** les acquisitions, une ligne par
élément de `suppliesPerActivity`, dans l'ordre de la réponse : chiffre (`box` de la réponse), libellé
`vatFormActivityLineLabel(l)` (« Activité 12345 — Conseil »), taux net (« 6,20 % », ou « taux net manquant » si `rate`
est `null`), chiffre d'affaires TVA comprise, impôt (« — » si `tax` est `null`). En mode `interactive`, l'impôt est un
bouton de détail (`data-testid="{prefix}-box-button-{box}-activity-{activityId}"`, `aria-label` qui nomme le chiffre,
l'activité et le montant, `aria-expanded`) ; un impôt `null` reste un bouton (le détail montre les lignes de
l'activité). `data-testid` de la ligne : `{prefix}-row-{box}-activity-{activityId}`. **Les deux listes se rendent
sans condition de méthode** (en effective, `suppliesPerActivity` est vide ; en TDFN, `suppliesPerRate` l'est) —
C-5b-2.

**AC-3 — Les en-têtes et le total de l'impôt préalable suivent la méthode.** Pour une méthode simple
(`isSimpleVatMethod(method)`, AC-4) : l'en-tête de la colonne des bases de la section II est « Chiffre d'affaires TVA
comprise » (`vat-form-column-turnover-gross`) au lieu de « Prestations », celui du taux « Taux net »
(`vat-form-column-net-rate`) ; la ligne du **total 479 n'est pas rendue** (aucun impôt préalable, `droit-tva.md` § 1 ;
C-5b-3). En effective, rien ne change (test de non-régression sur le rendu actuel : mêmes lignes, mêmes `data-testid`,
mêmes en-têtes).

**AC-4 — Un seul prédicat de méthode simple.** `frontend/src/lib/shared/utils/vat-method-label.ts` exporte
`isSimpleVatMethod(method: string): boolean` — vrai pour `net_tax_rate` et `flat_rate`, faux pour `effective` et pour
toute valeur inconnue. C'est le **seul** site de l'écran qui énumère les méthodes simples (inventaire, Dev Notes) ;
86-6 n'en ajoute pas d'autre.

**AC-5 — Le libellé d'une activité, en un seul endroit.** `vat-form-labels.ts` exporte
`vatFormActivityLineLabel({ activityNumber, label })` → `i18nMsg('vat-form-activity-line', 'Activité { $number } —
{ $label }', …)`. Il sert à la section II, au titre du détail, aux avertissements (AC-9), au delta (AC-14), à la
concordance annuelle (AC-15), aux écarts d'un brouillon périmé (AC-16) ; le PDF emploie la **même clé** côté serveur
(AC-17). Aucune autre composition « numéro — libellé » dans l'écran.

**AC-6 — Le formulaire TDFN servi s'affiche ; le taux forfaitaire garde son motif.** Une période d'une année
`net_tax_rate` servie par 86-5a (`200`) affiche le formulaire (en-tête « Méthode : Taux de la dette fiscale nette »,
trois sections, avertissements, détail, lignes non comptées, concordance, dépôt) **sans branche propre** dans
`VatFormScreen.svelte` hormis le passage de `suppliesPerActivity` et `method` à `VatFormFigures`. Une année `flat_rate`
non encore servie (avant 86-6) garde le rendu `method_not_served` actuel (`:595-605`) ; une année en TDFN **et** en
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
net ne se mêlent pas). `VatFormBoxDetail` rend : titre `vat-form-detail-title` avec le libellé de l'activité ; une
phrase de résumé `vat-form-detail-activity-summary` (« Taux net { $rate } % — chiffre d'affaires TVA comprise
{ $base } — impôt { $tax } », variante `vat-form-detail-activity-summary-no-rate` quand le taux manque) ; la table des
lignes en mode `single` (une colonne : la contribution de base, TVA comprise) et son total de contrôle (`sumAmounts`).
Un `box`/`activity` d'adresse qui ne désigne aucune ligne se retire (`retirerUnDetailInvalide`, comme aujourd'hui).
`openDetail` et `estOuvert` de `VatFormScreen` portent l'activité ; *Fermer le détail* et le Retour du navigateur
fonctionnent comme pour un taux.

### Les avertissements

**AC-9 — Les avertissements propres à la TDFN, à l'entrée.** `VatFormWarningDetail.svelte` gagne quatre cas (textes
au catalogue, hors du préfixe `vat-form-warning-`, réservé aux titres — G33 (d)) :
- `VAT_NET_RATE_MISSING` → `vat-form-net-rate-missing-detail` : « Aucun taux net pour { $activity } en { $year } :
  les lignes de cette activité ne peuvent pas être calculées. » ;
- `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` → `vat-form-activity-share-above-threshold-detail` : « { $activity } fait
  { $share } % du chiffre d'affaires de { $year }, au-delà de { $threshold } % : un taux propre est exigé
  (art. 86 al. 1 OTVA). » ;
- `VAT_NET_RATE_LAPSED` → `vat-form-net-rate-lapsed-detail` : « Le taux propre de { $activity } est resté sous
  { $threshold } % pendant { $periods } périodes fiscales : il devient caduc au début de la suivante (art. 86 al. 4
  OTVA). » ;
- `VAT_NET_RATE_METHOD_MISMATCH` → `vat-form-net-rate-method-mismatch-detail` : « Le taux de { $activity } est un taux
  « { $found } », l'année est en « { $method } ». » (méthodes par `vatMethodLabel`).
`{ $activity }` vaut `vatFormActivityLineLabel` (AC-5) ; un champ absent rend la variante sans lui (pas de
« undefined ») — une variante par cas, ou un repli « — » documenté. Dans `VatFormWarnings`, une entrée sans `lineId`
mais avec `activityNumber` ne dit plus « ne vise aucune ligne du formulaire » (`:93`) : elle nomme l'activité.

**AC-10 — Le taux net manquant : bloquant, sans « lignes non comptées ».** `vat-form-labels.ts` exporte
`vatFormBlockingCauses(warnings): { uncounted: boolean; netRateMissing: boolean }` — `netRateMissing` vrai s'il existe
un avertissement bloquant de code `VAT_NET_RATE_MISSING`, `uncounted` vrai s'il existe un autre avertissement
bloquant ; c'est le **seul** site de l'écran qui nomme ce code hors des tables (constante
`VAT_FORM_NET_RATE_MISSING_CODE`, une ligne). Il gouverne :
- le **bandeau** de `VatFormWarnings` (`:55-58`) : la phrase actuelle si `uncounted`, la phrase
  `vat-form-not-fileable-net-rate-missing` (« Le taux net d'une activité manque pour l'année : le décompte ne peut être
  ni calculé ni déposé. ») si `netRateMissing`, les deux si les deux ;
- le **lien** d'un groupe bloquant (`:65-73`) : « voir les lignes non comptées » pour un groupe autre que
  `VAT_NET_RATE_MISSING` ; pour ce groupe, un lien **« Saisir le taux net »** vers l'écran des activités de 86-2
  (D-2) pour l'Administrateur (`isAdmin`, passé par `VatFormScreen`), la phrase « Demandez à l'administrateur de
  saisir le taux net dans Paramètres → TVA → Activités. » pour les autres rôles ;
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
VatFormActivityLine[]` (D-1). `VatFilingPanel` (brouillon figé, `:493-496`) et `VatReturnFiledView` (`:66-69`)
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
VatReturnDeltaActivity[]` (D-1 : `box`, `activityId`, `activityNumber`, `label`, `rate`, `previousBase`,
`currentBase`, `deltaBase`, `previousTax`, `currentTax`, `deltaTax`). `VatReturnDelta.svelte` rend les lignes par
activité dont un écart n'est pas nul (même filtre que `tauxChanges`, généralisé : une fonction qui juge `deltaBase`
et `deltaTax`, réemployée pour les deux listes), libellé `vatFormActivityLineLabel`, après les lignes par taux ; la
phrase « Aucun écart » tient compte des activités.

**AC-15 — La concordance annuelle, par activité.** `VatAnnualReconciliation` (type) gagne `suppliesPerActivity?:
VatAnnualActivityLine[]` (D-1 : `box`, `activityId`, `activityNumber`, `label`, `rate`, `filedBase`, `ledgerBase`,
`deltaBase`, `filedTax`, `ledgerTax`, `deltaTax`). `VatAnnualReconciliation.svelte` rend ses lignes non nulles
(`nonZeroRateLines` généralisée à toute ligne qui porte `deltaBase`/`deltaTax`, `vat-annual.ts:49`) dans le tableau des
lignes par taux (`:467-488`), après les ventes par taux, avec le libellé de l'activité ; le snippet `lignesParTaux`
reçoit un libellé déjà calculé plutôt qu'une catégorie (une seule forme de ligne rendue). Les lignes du delta
(`VatReturnLine`) ne changent pas (D-1).

**AC-16 — Le brouillon périmé, par activité.** Un écart `rates[]` de `list === 'suppliesPerActivity'` (D-1 : avec
`activityNumber` et `label`, sans `category`) s'affiche dans `VatReturnFileDialog` (`:320-337`) par
`vat-returns-stale-activity` (« { $box } { $label } { $rate } % : chiffre d'affaires brouillon { $snapshotBase },
grand livre { $ledgerBase } ; impôt brouillon { $snapshotTax }, grand livre { $ledgerTax } ») ; `libelleDuTaux`
(`:179-181`) ne reçoit plus d'écart d'activité. Les en-têtes « base » des tableaux du delta et de la concordance
annuelle disent « chiffre d'affaires TVA comprise » quand la méthode de l'instantané est simple (`isSimpleVatMethod`).

### Le PDF et le CSV (`kesh-report`, `kesh-api`)

**AC-17 — Le PDF d'une période en méthode simple.** Dans `crates/kesh-report/src/pdf/vat_form.rs` :
`VatFormPdfLabels` gagne `activities: Vec<String>` (un libellé par élément de `supplies_per_activity`, même rang),
`column_turnover_gross` et `column_net_rate` ; `dessiner_section_impot` imprime, après les lignes par taux des ventes,
une ligne par activité (chiffre, libellé, taux net, chiffre d'affaires TVA comprise, impôt ; « — » pour un taux ou un
impôt absent), par une fonction `dessiner_activites` (patron « chaque section est une fonction », en-tête du module) ;
l'en-tête de colonnes (`en_tete_de_colonnes`, `:422`) prend `column_net_rate` et `column_turnover_gross` pour une
méthode simple ; **le total 479 n'est pas imprimé** pour une méthode simple (C-5b-3). La règle « méthode simple »
côté Rust se lit sur `FormulaireTva.method` par une **seule** fonction du module (`methode_simple(form)`), qui
s'appuie sur la méthode de `kesh-core` (`VatMethod`), sans liste de chaînes. En effective, le PDF est **identique à
l'octet près** à celui d'avant la story pour la fixture existante (test de non-régression : même texte extrait).

**AC-18 — Les libellés du PDF.** `libelles_du_pdf` (`crates/kesh-api/src/routes/vat_periods.rs:424`) : le titre
suit la méthode — `vat-form-pdf-title` (effective, inchangé), `vat-form-pdf-title-net-tax-rate` (« Décompte TVA —
méthode des taux de la dette fiscale nette »), `vat-form-pdf-title-flat-rate` (« Décompte TVA — méthode des taux
forfaitaires ») par un `match` **exhaustif** sur `VatMethod` (C-5b-8) ; `activities` par la clé
`vat-form-activity-line` (variables `number`, `label`), la même que l'écran (AC-5) ; `column_turnover_gross`,
`column_net_rate` par les clés de l'écran (C-2-13 de l'Epic 83 : mêmes clés). Les titres des quatre codes
d'avertissement TDFN viennent de `cle_du_titre_d_avertissement` (posés par 86-5a, D-1).

**AC-19 — Le CSV des lignes comptées.** `EN_TETE_FORMULAIRE_TVA` passe à **20 colonnes** : `Activité` ajoutée **en
dernière position** (après `ID écriture`, C-5b-7) ; elle porte le numéro de l'activité de la contribution
(`activity_number` de la ligne par activité désignée par `activity_id`), vide pour une contribution sans activité et
pour un enregistrement sans contribution. Le tri devient `(rang_du_chiffre, rang de l'activité dans
supplies_per_activity, taux décroissant, ligne, contribution)` — une contribution sans activité au rang 0 : l'ordre
des enregistrements d'un formulaire effectif est inchangé (test). La somme des `Montant` par chiffre, activité et
partie redonne la base de chaque ligne par activité (test). `docs/api-external.md` (`:2496-2508`) dit la colonne et ce
qu'elle porte.

### Manuel, captures, E2E, textes

**AC-20 — E2E neuf `frontend/tests/e2e/vat-form-net-tax-rate.spec.ts`.** Un seul test séquentiel, état partagé
(patron `vat-form.spec.ts`). **Mise en place par l'API** : `seedTestState('with-company')`, jeu suisse, comptes de
rôle, exercice et inscription de l'année **précédente** (`todayInZurich`, aucune date en dur), année précédente en
`net_tax_rate`, `half_yearly`, `agreed` (un contrôle de réglage qui avertit ou demande un motif se satisfait par la voie
que l'API offre, recontrôlée à T0) ; trois activités par les routes de 86-1 (D-3) — A et B à **taux propre**, C sans
taux propre (`ownRate` faux) — avec leurs taux nets de l'année et leurs codes d'activité **acceptés** (codes retrouvés
par `activityId`, jamais par nom) ; écritures de vente codées en rôle `base`, TVA comprise, sans ligne de TVA (D-4) :
au semestre 1, A et B, et C pour une part au-delà du seuil ; au semestre 2, une vente d'une activité D **sans taux net**
pour l'année. Parcours :
1. *(Administrateur)* `/vat?year=…&period=1` → en-tête TDFN ; section II : une ligne par activité, taux nets, chiffres
   d'affaires TVA comprise et impôts **égaux** à `GET …/form` lu par l'API ; pas de ligne 479 ; 200 et 500 égaux à la
   réponse (capture 01) ;
2. clic sur l'impôt de A → détail : résumé, lignes de A seules, total égal à la base de A ; l'adresse porte `box` et
   `activity` ; Retour → détail fermé (capture 02) ;
3. avertissement de la part de C au-delà du seuil, avec son message (capture 03) ;
4. PDF téléchargé : le texte (`helpers/pdf.ts`) porte le titre TDFN, les numéros d'activité, « TVA comprise » et ne
   porte pas le libellé du 479 ; CSV : 20 colonnes, dernière `Activité`, numéro de A sur les enregistrements de A ;
5. `period=2` → bandeau du taux net manquant, lien « Saisir le taux net », bouton XML inactif avec sa raison,
   *Préparer le dépôt* inactif avec sa raison, aucun lien « lignes non comptées » (capture 04) ; taux net de D posé par
   l'API, relecture de la période → bloquant disparu ;
6. période 1 : *Préparer le dépôt* → brouillon, chiffres figés par activité (capture 05) ; *J'ai déposé ce décompte* →
   version déposée par activité (capture 06) ; pièce jointe si 84-6b est sur la branche (AC-13) ;
7. réouverture par l'API (84-4a), vente de A modifiée par l'API à sa date, *Préparer le rectificatif* à l'écran →
   delta, ligne de A seule changée, égal à `GET /vat-returns/{id}.delta` (capture 07) ;
8. période 2 déposée par l'API (`fileVatReturnViaApi`), concordance annuelle de l'année affichée sans erreur, ses
   lignes par activité s'il y en a (capture 08) ;
9. *(Comptable, `createUser`)* : `period=2` d'une seconde activité sans taux (posée par l'API) → phrase « Demandez à
   l'administrateur… », pas de lien (capture 09) ; *(Consultation)* : formulaire et détail, aucun geste ;
10. axe à zéro violation sur l'état peuplé (patron des specs existantes).
Spec ajoutée à la liste de l'E2E partiel. **`vat-form.spec.ts` étape (7)** (`:356-365`, « l'année TDFN : option
désactivée, motif `method_not_served` ») : si 86-5a ne l'a pas déjà reprise (D-1), cette story la remplace par une
année en TDFN **et** en contre-prestations reçues (`consideration_not_served`, C-0-11), capture `06-periode-indisponible`
reprise. `docs/testing.md` § des échecs attendus inchangé.

**AC-21 — Captures (thème clair).** Prises par la spec (`capturePath`, `KESH_E2E_CAPTURES_DIR`), rangées dans
`kesh-gate-logs/epic-tva/epic-86/e865b/captures/` (hors dépôt), jointes au Dev Agent Record et au prompt de revue :
`01-tdfn-formulaire-par-activite`, `02-tdfn-detail-activite`, `03-tdfn-part-au-dela-du-seuil`,
`04-tdfn-taux-net-manquant-admin`, `05-tdfn-brouillon-par-activite`, `06-tdfn-depose-par-activite`,
`07-tdfn-rectificatif-delta`, `08-tdfn-concordance-annuelle`, `09-tdfn-taux-net-manquant-comptable`, et
`10-effectif-inchange` (une période effective, pour la non-régression visible de la section II).

**AC-22 — Manuel utilisateur FR (`.tex` seul, aucun PDF).** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
dans `\subsection{Décompte TVA}` (`sec:decompte-tva`, `:521`) : une sous-sous-section **« Le décompte en méthode des
taux de la dette fiscale nette »** (`\label{sec:decompte-tva-tdfn}`) — **si 86-5a l'a créée avec les règles, cette
story la complète par l'écran** sans la renommer (D-1). Ce qu'elle y dit, dans cet ordre : (1) ce que montre l'écran
— une ligne par activité (chiffre, activité, taux net de l'année, chiffre d'affaires TVA comprise, impôt), 200 TVA
comprise, pas d'impôt préalable, puis 415 et le montant à payer ; (2) le détail d'une activité ; (3) les
avertissements — taux net manquant (bloquant : ni XML ni dépôt, où saisir le taux, qui peut le faire), part au-delà de
10 % sans taux propre, caducité, taux d'une autre méthode — et ce qu'ils demandent ; (4) PDF (titre de la méthode,
lignes par activité, sans 479) et CSV (colonne `Activité`) ; (5) dépôt, rectificatif, concordance annuelle et pièces :
mêmes gestes que la méthode effective (renvois aux sous-sections existantes) ; (6) limites — les numéros des chiffres
TDFN depuis 2025 sont à confirmer sur le formulaire de l'AFC (le XML, lui, ne porte que l'activité et son taux) ; le
reçu en TDFN reste non servi (Epic 87) ; la concordance des comptes de TVA en TDFN avant la comptabilisation du décompte
(86-7). Les phrases périmées se corrigent : « (méthode effective) » de l'introduction (`:523`) et la limite « Une année
en méthode des taux de la dette fiscale nette ou des taux forfaitaires ne se dépose pas encore » (sous-section
`sec:depot-tva`) ne valent plus que pour le taux forfaitaire (jusqu'à 86-6). Figures `\keshscreenshot` d'au moins
trois états (`01`, `04`, `06` de l'AC-21) copiés en `docs/manual/fr/screenshots/tva-tdfn-<état>.png` (données de
démonstration). Le prompt de revue nomme le manuel (règle du `CLAUDE.md`) ; le PDF se contrôle à la release.

**AC-23 — Textes : quatre locales, garde G33, `sitesTotal`.** Toute clé neuve (liste en Dev Notes) est dans les
quatre catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, repli français de l'écran égal à la
valeur fr-CH. La garde G33 de `crates/kesh-api/tests/textes_coherents.rs` gagne un point **(h)** : chaque
`VatMethod::ALL` a sa clé de titre du PDF (`vat-form-pdf-title` pour `effective`,
`vat-form-pdf-title-<méthode en kebab>` sinon) dans les quatre catalogues, et aucune clé `vat-form-pdf-title-*`
orpheline ; la ligne de G33 du tableau d'en-tête le dit. `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
(`:1666`) se **recompte** depuis la source après la story (jamais incrémenté de confiance), avec son commentaire de
justification ; le Change Log déclare le périmètre du compte.

**AC-24 — RBAC, société, audit.** Aucune route neuve : l'écran lit les routes existantes (tous rôles, société de
`current_user`). Le lien « Saisir le taux net » n'est rendu qu'à l'Administrateur (`isAdmin`) ; les gestes du dépôt
gardent leurs règles (`vat-returns-access.ts`). Aucun geste qui écrit n'est ajouté : aucune entrée d'audit neuve ;
l'export garde sa trace `report.exported` (test existant de la route, rejoué sur une année TDFN : une entrée, format
`pdf` puis `csv`).

## Tâches

- [ ] **T0 — Recontrôle (étape 0)** : relire au code les noms de D-1 à D-6 (fiches 86-1, 86-2, 86-3, 86-5a, 86-6
  telles que développées), la tête de la branche après reprise des Epics 84 et 85 (C-0-1) et chaque ligne citée ici ;
  écarts au Change Log, ligne lue citée ; écart de contrat signalé à l'orchestrateur avant tout code.
- [ ] **T1 — Tests d'abord** (AC-1 à AC-19) : écrire les tests Vitest et Rust ci-dessous, les voir rougir.
- [ ] **T2 — Types et libellés** (AC-1, AC-4, AC-5, AC-10) : `vat-form.types.ts`, `vat-returns.types.ts`,
  `vat-method-label.ts` (`isSimpleVatMethod`), `vat-form-labels.ts` (`vatFormActivityLineLabel`,
  `vatFormBlockingCauses`, `VAT_FORM_NET_RATE_MISSING_CODE`) ; fixtures de test (`vat-form.test-helper.ts`,
  `vat-returns.test-helper.ts`) étendues d'un formulaire et d'un instantané TDFN.
- [ ] **T3 — Adresse** (AC-7) : `vat-form-url.ts` et ses tests.
- [ ] **T4 — Section II** (AC-2, AC-3) : `VatFormFigures.svelte` ; `VatFormScreen.svelte` passe `suppliesPerActivity`
  et `method`.
- [ ] **T5 — Détail** (AC-8) : `VatFormBoxDetail.svelte` (`detailTarget`, `contributionsTo`, résumé), `VatFormScreen`
  (`openDetail`, `estOuvert`, `retirerUnDetailInvalide`, état `activity`).
- [ ] **T6 — Avertissements et causes bloquantes** (AC-9, AC-10) : `VatFormWarningDetail.svelte`,
  `VatFormWarnings.svelte` (prop `isAdmin`, lien vers les activités), `VatFormXmlExport.svelte`, `VatFilingPanel.svelte`,
  `VatFormScreen.svelte` (`filingFormState.blockingCauses`).
- [ ] **T7 — Dépôt** (AC-11 à AC-16) : `VatFilingPanel.svelte`, `VatReturnFiledView.svelte`, `VatReturnDelta.svelte`,
  `VatAnnualReconciliation.svelte`, `vat-annual.ts`, `VatReturnFileDialog.svelte`.
- [ ] **T8 — PDF** (AC-17) : `crates/kesh-report/src/pdf/vat_form.rs`, tests `pdf/vat_form/tests.rs`, fixture
  `vat_form_fixture.rs` (formulaire TDFN synthétique).
- [ ] **T9 — CSV** (AC-19) : `crates/kesh-report/src/csv.rs` et ses tests.
- [ ] **T10 — Libellés du PDF** (AC-18) : `crates/kesh-api/src/routes/vat_periods.rs` et ses tests.
- [ ] **T11 — Textes** (AC-23) : quatre catalogues, G33 (h), `sitesTotal` recompté.
- [ ] **T12 — Manuel FR** (AC-22) et figures.
- [ ] **T13 — `docs/api-external.md`** (AC-19) : colonne `Activité` du CSV, PDF d'une méthode simple.
- [ ] **T14 — E2E et captures** (AC-20, AC-21) ; `vat-form.spec.ts` étape (7) si D-1 ne l'a pas faite.
- [ ] **T15 — Gates** (section « Gates prescrits ») ; Change Log (trend des passes, décomptes recomptés).

## Dev Notes

### Ce que cette story ne fait pas

- Aucun calcul : chiffres, taux nets, impôts, parts et caducité viennent de la réponse de 86-5a (et de
  l'instantané) ; l'écran ne fait que les sommes de contrôle du détail (`sumAmounts`, exactes).
- Ni le XML (86-5a : `simpleTaxRateMethod`, variante `NetTaxRate` ; le bouton reste celui de 83-5b), ni l'écriture
  de décompte en TDFN (86-7), ni le taux forfaitaire (86-6 : il active `flat_rate` sur la même mécanique), ni l'écran
  des activités et de leurs taux (86-2), ni les parts des activités hors du formulaire (86-3, route `…/shares`).
- Aucun numéro de chiffre TDFN, aucun nom de code, aucune chaîne de méthode ailleurs que dans `isSimpleVatMethod` et
  le `match` de `libelles_du_pdf` / `methode_simple`.

### Ce qui change, et ce qui se préserve

- **Préservé, à l'identique** : le rendu de la méthode effective (écran, PDF, ordre du CSV), les `data-testid`
  existants, le parcours de dépôt, les refus et leur affichage, la lecture tracée de `…/form` une fois par couple
  (C-2-35 de 83-2b), le motif `method_not_served` pour le taux forfaitaire jusqu'à 86-6.
- **Change** : la section II d'une méthode simple ; le détail d'une activité ; le texte et le lien des causes
  bloquantes quand le taux net manque ; le PDF d'une méthode simple ; une colonne en fin de CSV.

### Pièges

- **Deux activités au même taux net** : ne jamais trouver une ligne par activité ni ses contributions par le taux
  (`rateEquals`) ; toujours par `activityId`. Mutation M2.
- **`rate` et `tax` nuls** (taux manquant) : `formatReportAmount(null)` n'existe pas ; rendre « taux net manquant » /
  « — » avant d'appeler le formateur.
- **Le PDF ne doit pas changer en effective** : la fixture existante redonne le même texte extrait (test de
  non-régression d'abord, avant toute modification de `dessiner_section_impot`).
- **G33 (f)** : `VAT_FORM_WARNING_LABELS` doit égaler `CodeAvertissementFormulaire::ALL` dans l'ordre ; si 86-5a a
  ajouté les codes et leurs entrées (D-1), ne pas les dupliquer ; sinon, les ajouter ici dans l'ordre exact de `ALL`.
  Une entrée par ligne, sans commentaire dans le bloc.
- **La garde G33 (e)** lit les constantes de `vat-form-labels.ts` : `VAT_FORM_NET_RATE_MISSING_CODE` est une chaîne,
  hors des formes numériques contrôlées ; la poser sur une seule ligne quand même (forme imposée du fichier).
- **`VatFormFigures` sert trois surfaces** (formulaire, brouillon, version déposée) : chaque surface passe sa
  `method` (formulaire : `form.method` ; instantané : `vatReturn.method` / `draft.method`), jamais celle de l'année.
- **Instantané d'avant la story** (brouillon TDFN figé par 86-5a sans `suppliesPerActivity`, si 86-5a l'avait omis) :
  lu comme `[]`, aucune erreur ; écart signalé à T0.
- **Captures** : prises en haut de page (`capturer` de `vat-form.spec.ts`, en-tête collant).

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
| `crates/kesh-api/src/services/vat_xml.rs:629`, `depots_tva.rs:209`, `:472`, `:742`, `:868`, `concordance_annuelle.rs:917` | **hors de cette story** : serveur, 86-5a (D-1) |

Un site neuf rendu par la commande au dernier commit est soit résolu, soit ajouté à ce tableau comme angle mort
assumé, avec sa raison.

### Clés i18n neuves (quatre locales)

`vat-form-activity-line`, `vat-form-column-turnover-gross`, `vat-form-column-net-rate`, `vat-form-net-rate-missing`
(« taux net manquant »), `vat-form-detail-activity-summary`, `vat-form-detail-activity-summary-no-rate`,
`vat-form-not-fileable-net-rate-missing`, `vat-form-xml-not-fileable-net-rate-missing`,
`vat-returns-prepare-blocking-net-rate-missing`, `vat-form-warnings-set-net-rate`,
`vat-form-warnings-ask-admin-net-rate`, `vat-form-net-rate-missing-detail`,
`vat-form-activity-share-above-threshold-detail`, `vat-form-net-rate-lapsed-detail`,
`vat-form-net-rate-method-mismatch-detail` (et les variantes sans champ que l'AC-9 retient), `vat-returns-stale-activity`,
`vat-form-pdf-title-net-tax-rate`, `vat-form-pdf-title-flat-rate`. Les titres des quatre codes d'avertissement
(`vat-form-warning-<suffixe>`) sont à 86-5a (D-1). Le nombre exact se recompte au Change Log.

### Tests prescrits (tests d'abord : chacun rougit sans le code)

- **Vitest** : `vat-method-label.test.ts` (`isSimpleVatMethod`, M7) ; `vat-form-labels.test.ts`
  (`vatFormActivityLineLabel`, `vatFormBlockingCauses` : aucun bloquant, l'un, l'autre, les deux ; M4) ;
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
  effectif inchangé, groupement par activité, somme par activité égale à la base (M8, M9) ;
  `crates/kesh-api/src/routes/vat_periods.rs` (tests) — titre par méthode dans les quatre locales, libellés
  d'activité au même rang (M10) ; `textes_coherents.rs` G33 (h).
- **E2E** : AC-20.

### Gates prescrits (au dernier commit de code de la story ; non lancés à la préparation)

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` ;
- **nextest complète** (`scripts/test-fast.sh`, base remise à zéro avant) — la story touche `kesh-report` et
  `kesh-api` (consignes de l'epic : nextest complète au dernier commit de code) ;
- gate frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ;
- **E2E partiel** des specs touchées ou neuves : `vat-form-net-tax-rate.spec.ts`, `vat-form.spec.ts`,
  `vat-returns.spec.ts`, `vat-return-correction.spec.ts`, `vat-annual-reconciliation.spec.ts` ;
- `scripts/gate-ci.sh` et E2E complet : fin d'epic. Tout sous `scripts/mem-guard.sh` et le verrou de gate.

### Fichiers

- **Modifiés** : `frontend/src/lib/features/vat-form/{vat-form.types.ts, vat-form-labels.ts, vat-form-url.ts,
  VatFormFigures.svelte, VatFormBoxDetail.svelte, VatFormWarnings.svelte, VatFormWarningDetail.svelte,
  VatFormXmlExport.svelte, VatFormScreen.svelte, vat-form.test-helper.ts}` et leurs tests ;
  `frontend/src/lib/features/vat-returns/{vat-returns.types.ts, vat-annual.ts, VatFilingPanel.svelte,
  VatReturnFiledView.svelte, VatReturnDelta.svelte, VatAnnualReconciliation.svelte, VatReturnFileDialog.svelte,
  vat-returns.test-helper.ts}` et leurs tests ; `frontend/src/lib/shared/utils/vat-method-label.ts` (+ test) ;
  `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; `frontend/tests/e2e/vat-form.spec.ts` (si D-1 ne l'a
  pas fait) ; `crates/kesh-report/src/{pdf/vat_form.rs, pdf/vat_form/tests.rs, csv.rs, vat_form_fixture.rs}` ;
  `crates/kesh-api/src/routes/vat_periods.rs` ; `crates/kesh-api/tests/textes_coherents.rs` ;
  `crates/kesh-i18n/locales/*/messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` ;
  `docs/api-external.md`.
- **Neufs** : `frontend/tests/e2e/vat-form-net-tax-rate.spec.ts` ; `docs/manual/fr/screenshots/tva-tdfn-*.png`.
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
| **D-1** | 86-5a | (a) `GET …/vat-periods/{year}/{period}/form` servi pour `net_tax_rate` (`200`), `flat_rate` encore `409 method_not_served`, TDFN + reçu `409 consideration_not_served` (C-0-11) ; l'export `…/form/export` servi du même coup (même service tracé). (b) `FormulaireTva.supplies_per_activity`, sérialisé **`suppliesPerActivity`**, toujours présent (vide en effective) : éléments `{ box, activityId, activityNumber, label, rate, base, tax }` — `base` = chiffre d'affaires TVA comprise, `rate` = taux net de l'année (`null` s'il manque), `tax` (`null` s'il manque) ; numéro et libellé de l'activité **à la date du calcul** (C-5b-1). (c) `Contribution.activity_id` sérialisé **`activityId`** (`null` hors activité) sur les contributions de base d'une ligne d'activité, au chiffre de l'activité ; aucune contribution d'impôt par ligne en TDFN (l'impôt est calculé sur la somme). (d) Les quatre codes `VAT_NET_RATE_MISSING` (bloquant au formulaire), `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`, `VAT_NET_RATE_METHOD_MISMATCH` dans `CodeAvertissementFormulaire::ALL`, **avec** leurs titres (`cle_du_titre_d_avertissement`, quatre catalogues) et leurs entrées dans `VAT_FORM_WARNING_LABELS` (G33 (c) et (f) verts à la fin de 86-5a) ; champs de l'avertissement : `activityId`, `activityNumber`, `activityLabel`, `year`, `share`, `threshold`, `periods`, `rateMethod` (ceux qui s'appliquent au code). (e) Instantanés : `VatReturnDetail.suppliesPerActivity` (même forme que (b), figée au brouillon) ; `delta.suppliesPerActivity` (`previousBase`, `currentBase`, `deltaBase`, `previousTax`, `currentTax`, `deltaTax` + champs d'identité) ; concordance annuelle `suppliesPerActivity` (`filedBase`, `ledgerBase`, `deltaBase`, `filedTax`, `ledgerTax`, `deltaTax` + identité) ; écarts d'un brouillon périmé `rates[]` avec `list: "suppliesPerActivity"`, `activityId`, `activityNumber`, `label`, sans `category`. Lignes d'instantané (`VatReturnLine`) inchangées. (f) Section du manuel `sec:decompte-tva-tdfn` créée avec les règles, ou non (AC-22 s'adapte). (g) `vat-form.spec.ts` étape (7) reprise, ou non (AC-20 s'adapte). **Tout écart de nom se recontrôle à T0 ; un champ manquant (b, c, e) est un écart de contrat signalé à l'orchestrateur, non comblé côté écran.** |
| **D-2** | 86-2 | L'adresse de l'écran des activités (*Paramètres → TVA → Activités*), exportée comme constante (par exemple `VAT_ACTIVITIES_HREF` dans `lib/features/vat-activities/`) ; le lien « Saisir le taux net » la réemploie, jamais une chaîne recopiée. Si 86-2 ancre la saisie d'un taux par activité et année dans l'adresse, le lien la porte (`activityId`, `year` de l'avertissement). |
| **D-3** | 86-1 | Routes pour l'E2E : `POST /api/v1/vat-activities` (numéro, libellé), `PUT /api/v1/vat-activities/{id}/net-rates/{year}` (`method`, `rate`, `ownRate`), acceptation des codes proposés et `vat-codes` rendant `activityId` (code retrouvé par activité) ; refus `VAT_NET_RATE_FROZEN` sur un taux couvert par un dépôt (l'E2E ne le provoque pas ; il est à 86-5a). |
| **D-4** | 86-3 | Une écriture de vente d'une année en TDFN, codée avec un code d'activité en rôle `base`, TVA comprise, sans ligne de TVA, acceptée par `POST /api/v1/journal-entries` ; `VAT_NET_RATE_MISSING` seulement averti à la saisie (l'E2E saisit une vente d'une activité sans taux). |
| **D-5** | 86-6 | Réemploie `isSimpleVatMethod`, la clé `vat-form-pdf-title-flat-rate` et toute la mécanique de cette story ; ne crée pas de second prédicat ni de second libellé d'activité. Rien n'est attendu d'elle par cette story. |
| **D-6** | Epic 84 | Composants de 84-3b, 84-4b, 84-5 tels que sur la branche (cités ci-dessus) ; 84-6b (`VatReturnDocumentsPanel`) indépendant de la méthode : rien n'est attendu de lui au-delà de sa présence éventuelle (AC-13). |
| **D-7** | Epic 85 | Rien directement : le formulaire lit le grand livre ; les documents en TDFN (86-4) produisent des lignes que l'écran montre comme toute ligne codée. |
| **D-8** | 86-7 et l'epic « Comptabiliser et payer » | Rien : la concordance des comptes de TVA en TDFN s'affiche telle que 86-5a la sert ; le manuel en dit la limite (AC-22). |

## Choix autonomes et questions produit

- **C-5b-1 — Une ligne par activité en miroir d'une ligne par taux**, avec `base` pour le chiffre d'affaires TVA
  comprise (et `previousBase`, `filedBase`… dans le delta et la concordance) : les surfaces du dépôt se généralisent
  par une seule forme de ligne ; seul le libellé change. Alternative : `turnover` (nom de la norme) ; écartée (deux
  familles de noms dans les instantanés). Proposé à 86-5a (D-1) ; réversible avant développement.
- **C-5b-2 — Les deux listes se rendent sans condition de méthode** ; la méthode ne décide que des en-têtes et du
  total 479. Motif : un rendu de moins à brancher, et un instantané mixte impossible à afficher faux. Réversible.
- **C-5b-3 — Pas de ligne 479 en méthode simple** (écran et PDF) : aucun impôt préalable en TDFN ni au taux
  forfaitaire (`droit-tva.md` § 1) ; un total à zéro ou négatif (415 seul) serait trompeur. 415 reste rendu comme
  chiffre s'il est dans `figures`. Alternative : garder 479 ; écartée. Réversible.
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
- **C-5b-9 — Les avertissements de part et de caducité viennent de la réponse du formulaire** (et s'impriment au
  PDF par le même chemin que les autres codes) ; l'écran n'appelle pas `…/vat-activities/shares`. Une seule source
  par surface. Proposé à 86-5a (D-1 (d)) ; si 86-5a ne les met pas au formulaire, l'écart se signale (pas de second
  appel improvisé).
- **C-5b-10 — Le libellé « Activité <numéro> — <libellé> » en un seul endroit** par surface (écran :
  `vatFormActivityLineLabel` ; PDF : même clé, résolue par `kesh-api`).
- **C-5b-11 — L'écran est écrit pour les deux méthodes simples** (`isSimpleVatMethod`) : 86-6 n'a qu'à voir le
  formulaire servi. Générique (principe 1).
- **C-5b-12 — Une spec E2E neuve** plutôt qu'un allongement de `vat-form.spec.ts` (déjà un seul long test
  séquentiel) ; l'étape (7) de celle-ci passe au cas TDFN + reçu si 86-5a ne l'a pas fait. Réversible.
- **C-5b-13 — Un dépôt TDFN se lit tel que figé** : numéro, libellé et taux net de l'instantané, jamais relus de
  `vat_activities` (une activité renommée ensuite ne change pas un décompte déposé). Proposé à 86-5a (D-1 (e)).
- **Q-5b-1 — Une note à l'écran sur la concordance des comptes de TVA en TDFN** (l'impôt n'est porté aux comptes qu'à
  la comptabilisation du décompte, 86-7) ? **Réponse retenue en attendant** : non à l'écran ; la concordance s'affiche
  telle que servie, et le manuel le dit (AC-22, (6)). Signaler sans ajouter un second canal.
- **Q-5b-2 — Afficher la part de chaque activité au formulaire** (colonne « part ») ? **Réponse retenue** : non ;
  les parts se lisent à l'écran des activités (86-3), le formulaire montre les avertissements qui en découlent.
- **Q-5b-3 — Mentionner à l'écran que les numéros des chiffres TDFN sont à confirmer** (`droit-tva.md` § 11, point 5) ?
  **Réponse retenue** : non à l'écran ni au PDF ; le manuel l'écrit comme limite ; le XML, qui seul se dépose, ne porte
  que l'activité et son taux.
- **Q-5b-4 — Distinguer à l'écran un taux propre d'un taux emprunté à une autre activité** (`ownRate`, C-0-8) ?
  **Réponse retenue** : non dans cette story (le formulaire ne le rend pas, D-1 (b)) ; l'avertissement des 10 % le dit
  quand il compte.

## Notes de version (à assembler à la release)

- **Ajouté** — **Le décompte TVA en méthode des taux de la dette fiscale nette, à l'écran** : sur *Mensuel* →
  *Décompte TVA*, une période d'une année en TDFN montre une ligne par activité (taux net de l'année, chiffre
  d'affaires TVA comprise, impôt), le détail des lignes de chaque activité et les avertissements de la TDFN : taux net
  manquant (le décompte ne se calcule ni ne se dépose tant qu'il manque, avec un lien vers sa saisie), part d'une
  activité au-delà de 10 % sans taux propre, taux devenu caduc. Le PDF suit la méthode (titre, lignes par activité,
  sans impôt préalable). Dépôt, rectificatif, concordance annuelle et pièces se font comme en méthode effective.
- ⚠️ **Changé** — le **CSV** des lignes comptées du décompte gagne une colonne `Activité`, en dernière position.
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
