# Story 83-2a — Le formulaire : exports PDF et CSV (serveur)

Status: drafted

<!-- Fille de 83-2 (`83-2-formulaire-ecran-pdf.md`, découpage C-2-1), écrite par bmad-create-story le 2026-12-06 en
autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 en validation, non développée). Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti à la TVA (ou sa fiduciaire)**,
je veux **télécharger le formulaire de décompte d'une période en PDF, présenté comme le formulaire de l'AFC, et la
liste des lignes du grand livre comptées, chiffre par chiffre, en CSV**,
afin de **reporter et archiver mon décompte, et de contrôler chaque chiffre hors de Kesh**.

- Epic **83**, fille **a** de 83-2. **Aucune migration**, **aucune issue fermée**. Ajout au contrat de l'API (route
  neuve) ; l'ancien rapport reste servi (retrait : 83-6, partie A — ex-83-2c, C-0-8).
- Modules : `kesh-report`, `kesh-api`, `kesh-i18n` (catalogues), `docs/api-external.md` — quatre, sous le seuil.

## Critères d'acceptation

### La route

**AC-1 — `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv`** (C-2-2). Montée à côté des routes
de 83-1 (`routes/vat_periods.rs`, routes authentifiées de `lib.rs`), tous rôles, clés d'API en lecture comprises
(comme `…/form`) ; société de `current_user.company_id`. **Ordre des contrôles** : `format` d'abord — absent ou autre
que `pdf`/`csv` (casse comprise : `PDF` refusé) → `400 VALIDATION_ERROR` par `validate_format`
(`routes/reports.rs:273`, réemployé : rendu `pub(crate)` ou déplacé dans `routes/` commun, **une seule** définition) ;
puis **exactement** les contrôles et refus de la route `…/form` (83-1 AC-3 : `400` sur `year`, `409
VAT_FORM_UNAVAILABLE` et sa `reason`, `404 VAT_PERIOD_NOT_FOUND`), obtenus en appelant le **même** service tracé que
`…/form`, en usage `Export(format)` — aucun contrôle recopié. Réponse : `200`, `Content-Type` de
`ExportFormat::content_type()` (PDF `application/pdf`, CSV `text/csv; charset=utf-8`), `Content-Disposition` par
`crate::util::build_content_disposition` (`filename*=UTF-8'<lang>'…`, patron `build_export_response_with_locale`,
`routes/reports.rs:1159`). Tests e2e : `format` absent, `xlsx`, `PDF` → 400 ; une année non réglée → 409
`year_not_set` **même** avec `format=pdf` (le format valide ne masque pas le refus) ; `format=xlsx` sur une année non
réglée → 400 (le format passe d'abord).

**AC-2 — Nom du fichier** (C-2-5). `kesh-<slug>-<société>-<calendarFrom>_<calendarTill>[-provisoire].<ext>` :
`<slug>` = valeur de la clé neuve `vat-form-filename` dans la langue de la société (`decompte-tva`,
`mwst-abrechnung`, `rendiconto-iva`, `vat-return` — glossaire `docs/i18n-glossaire.md:130`), slugifiée par
`crate::util::slugify_max` comme les autres types ; société par `slugify` ; bornes **calendaires** de la période
(`period.calendarFrom`, `period.calendarTill`, format `AAAA-MM-JJ`) ; suffixe `-provisoire` (clé
`vat-form-filename-provisional`, traduite) si `period.provisional`. La construction réemploie celle de
`build_filename` (`routes/reports.rs:1186`) **réécrite pour prendre deux dates** au lieu d'un `ReportPeriod`
(`kesh-report/src/period.rs:16`, qui porte un `fiscal_year_id` qu'une période de TVA n'a pas) : une seule fonction,
ses appelants existants inchangés au caractère près (test : les noms des exports existants ne changent pas — tests
`build_filename_*` de `routes/reports.rs` verts sans modification d'attendu). Tests unitaires : T2 2025 clos →
`kesh-decompte-tva-<soc>-2025-04-01_2025-06-30.pdf` ; provisoire → suffixe ; locale `de-CH` → `mwst-abrechnung`.

**AC-3 — La trace** (C-2-17). Un export réussi écrit **une** trace `report.exported` (patron `Rapport::exporter`,
`services/rapports.rs:573` : la trace suit le rendu, un rendu en échec n'écrit rien), `details_json` en snake_case
`{ "report_type": "vat-form", "format": "pdf"|"csv", "year", "period", "period_start", "period_end" }` — mêmes clés
que la trace d'affichage de 83-1 (AC-15 de 83-1), plus `format`. Une clé d'API écrit `actor_type = 'api_key'`. Un
refus (400, 404, 409) n'écrit **aucune** trace. Tests e2e : PDF et CSV, session et clé d'API ; refus sans trace.
`tests/services_motif.rs` : deux lignes neuves à `TABLE_DES_TRACES` (`formulaire_tva_export_pdf`,
`formulaire_tva_export_csv`), au patron des lignes 9 et 10 (`:467-486`), si 83-1 y a inscrit le service du
formulaire ; sinon 83-2a l'y inscrit avec ses trois usages.

### Le PDF

**AC-4 — Au format du formulaire** (méthode effective, sections de l'AFC). `kesh-report/src/pdf.rs` (ou module neuf
`vat_form_pdf.rs` si `pdf.rs`, 5798 lignes, gêne la revue — au choix du développement, une seule définition) :
`pub fn render_vat_form_pdf(form: &FormulaireTva, ctx: &PdfContext, labels: &VatFormPdfLabels) -> Result<Vec<u8>,
ReportError>`, réemployant `PdfBuilder`, `draw_header_with` (`pdf.rs:752`), `draw_totals_footer` (`:888`),
`format_swiss_amount` (`:348`), `format_swiss_date`. Contenu, dans cet ordre :
1. **En-tête** : nom de la société ; titre (`vat-form-pdf-title`, « Décompte TVA — méthode effective ») ; période
   (bornes **assujetties** `period.from`–`period.till`, et son nom : « 2e trimestre 2025 », clés
   `vat-form-period-<periodicity>` avec `{ $number }`, `{ $year }`) ; **numéro TVA** (C-2-7 : `vat_number` de
   l'inscription suisse qui couvre `period.till`, lue par le service d'export — `vat_settings::load_for_company`,
   `kesh-db/src/repositories/vat_settings.rs:54`, inscriptions `CH` seulement ; la plus récente si plusieurs) ;
   date d'établissement (jour de Zurich, `Lecture::aujourd_hui`, `services/poignees.rs:62` ; jamais `Utc::now()`,
   garde `date_du_jour_garde.rs`).
2. **« Provisoire »** si `period.provisional` : une ligne en gras sous l'en-tête (`vat-form-provisional`,
   « Provisoire — la période n'est pas terminée »).
3. **Avertissements** : si `warnings` n'est pas vide, un bloc qui donne le nombre d'avertissements **bloquants** et
   non bloquants, puis une ligne par **code** présent (libellé `vat-form-warning-<code>`, nombre de lignes
   concernées) ; un formulaire qui porte un avertissement bloquant dit en plus `vat-form-pdf-not-fileable`
   (« Ce décompte laisse des lignes non comptées : à corriger avant le dépôt »). L'export n'est **jamais refusé**
   pour un avertissement (C-2-6 : c'est le XML de 83-5b qui refuse).
4. **I. Chiffre d'affaires** : 200, 205, 220, 221, 225, 230, 235, 280, 289, 299 — chiffre, libellé, montant (lus
   dans `figures`, **dans l'ordre de `figures`**, sans liste recopiée : la section prend les chiffres de `figures`
   inférieurs à 300).
5. **II. Calcul de l'impôt** : une ligne par élément de `suppliesPerRate` (chiffre, libellé de catégorie et taux,
   base, impôt), puis par élément d'`acquisitions` (idem, libellé `vat-form-acquisition-rate`) ; **399** (total de
   l'impôt dû, `totals.taxDue`) ; 400, 405, 410, 415, 420 (de `figures`) ; **479** (`totals.inputTax`) ; puis
   **500** ou **510** (celui des deux qui n'est pas nul ; 500 à zéro si les deux le sont), et, si
   `roundPayableTo5ct`, la ligne `vat-form-payable-rounded` (`totals.payableRounded`, valeur absolue).
6. **III. Autres flux de fonds** : 900, 910.
Aucun numéro de chiffre n'est écrit en dur dans le rendu hors des totaux propres au formulaire (399, 479 : constantes
nommées) : les chiffres viennent de `figures`, `suppliesPerRate`, `acquisitions` (consigne de l'epic : « aucun
numéro de chiffre 3xx écrit en dur »). Un formulaire tout à zéro **n'est pas** rendu par `draw_empty_message` : il
s'imprime avec ses zéros (un formulaire à zéro se dépose). Tests unitaires (`kesh-report`) : signature `%PDF-1.` ;
texte relu par `lopdf` (déjà en dépendance de test, `kesh-report/Cargo.toml`, `[dev-dependencies]` ; patron de
lecture `pdf.rs:4387`, `Document::load_mem`, puis `extract_text` des pages), avec des `labels` de test à jetons
uniques, contenant chaque
chiffre de `figures`, les deux taux d'une fixture à deux lignes 303 (changement de taux), « Provisoire » si et
seulement si `provisional`, le bloc des avertissements si et seulement s'il y en a ; un formulaire tout à zéro
rend un PDF non vide qui porte 200 et 500.

**AC-5 — Libellés dans la langue de la société** (C-2-3, Q-2-1). `VatFormPdfLabels` (struct de `kesh-report`, aucun
défaut français en dur hors de `#[cfg(test)]`) est rempli par `kesh-api` depuis `kesh-i18n`, dans la locale de la
société (`rapports::identite_societe`, `services/rapports.rs:1095` → `util::map_language_to_bcp47` →
`kesh_i18n::Locale`, `state.i18n.format`) : clés `vat-codes-box-<n>` pour les chiffres d'un code (déjà dans les
quatre catalogues, `fr-CH/messages.ftl:5105-5118`), clés neuves `vat-form-box-<n>` pour 200, 289, 299, 399, 479,
500, 510, `vat-category-<c>` pour une ligne 3xx ou 38x (`fr-CH/messages.ftl:2884` et suivantes), `vat-form-*`
pour le reste (titre, sections, colonnes, provisoire, avertissements, période). Les en-têtes communs du
`PdfContext` (`section_labels.header_period`) restent ceux de `PdfContext::fr_ch_default` (`pdf.rs:325`) **sauf**
la période, que le rendu du formulaire écrit lui-même avec sa clé. Une clé absente d'une locale retombe sur la
valeur `fr-CH` (comportement de `kesh-i18n`). Test e2e : société en `de-CH` → le PDF porte le titre allemand et
`vat-codes-box-220` allemand ; en `fr-CH` → français.

### Le CSV

**AC-6 — Les lignes comptées, chiffre par chiffre** (C-2-4). `kesh-report/src/csv.rs` :
`pub fn render_vat_form_csv<W: Write>(form: &FormulaireTva, writer: W) -> Result<(), ReportError>`, réemployant
`write_bom` (`csv.rs:131`), `make_writer` (`:47`, `;`, CRLF), `format_amount_iso` (`:57`). En-tête fixe, en français
comme tous les CSV de Kesh (`csv.rs:919`) :
`Chiffre;Taux;Partie;Montant;Date;Écriture;Journal;Compte;Intitulé;Code TVA;Rôle;Groupe;Débit;Crédit;Base déclarée;Libellé;Avertissement;ID ligne;ID écriture`.
**Un enregistrement par contribution** d'une ligne (`lines[].contributions[]`) : une ligne qui contribue à deux
chiffres (200 et 303, par exemple) donne deux enregistrements. `Partie` = `base` ou `tax` ; `Taux` vide hors 3xx/38x.
Puis **un enregistrement par ligne sans contribution**, `Chiffre`, `Taux`, `Partie`, `Montant` vides, et
`Avertissement` = le code de l'avertissement qui la nomme (`warnings[].lineId`), vide pour une ligne « sans
contribution admise » (83-1 AC-10 bis). **Ordre** : par chiffre dans l'ordre du formulaire (celui de `figures`, les
3xx et 38x à leur rang numérique entre 289/299 et 400, par taux décroissant), puis dans l'ordre de `lines` ; les
lignes sans contribution à la fin. Montants et taux en notation ISO (`1234.50`, `8.10`) ; textes échappés comme le
fait déjà le CSV du journal (test `journal_csv_echappe_les_cellules_texte_pas_les_montants`, `csv.rs:2168` :
injection de formule neutralisée sur les cellules texte, jamais sur les montants). Aucune ligne de total (289, 299,
399, 479, 500, 510 ne sont pas des contributions). Formulaire sans ligne → en-tête seul. Tests : **somme** des
`Montant` par (`Chiffre`, `Taux`, `Partie`) égale au chiffre du formulaire, pour chaque chiffre hors totaux, sur une
fixture à plusieurs genres (vente, diminution 235, acquisition deux côtés, achat, hors champ) ; une ligne à deux
contributions → deux enregistrements ; une ligne avertie → enregistrement à `Avertissement` rempli ; BOM et `;` ;
libellé `=SUM(A1)` neutralisé.

### Libellés et gardes

**AC-7 — Catalogues.** Clés neuves dans les **quatre** catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/
messages.ftl`), en un bloc `# Story 83-2a` : `vat-form-filename`, `vat-form-filename-provisional`,
`vat-form-pdf-title`, `vat-form-pdf-not-fileable`, `vat-form-provisional`, `vat-form-section-turnover`,
`-section-tax`, `-section-other`, `vat-form-column-box`, `-column-rate`, `-column-base`, `-column-tax`,
`-column-amount`, `vat-form-box-200`, `-289`, `-299`, `-399`, `-479`, `-500`, `-510`, `vat-form-supply-rate`,
`vat-form-acquisition-rate` (variables `{ $category }`, `{ $rate }`), `vat-form-payable-rounded`,
`vat-form-period-monthly`, `-quarterly`, `-half-yearly`, `-yearly` (variables `{ $number }`, `{ $year }`),
`vat-form-warnings-count`, `vat-form-uid`, `vat-form-established-on`, et `vat-form-warning-<code>` pour **chaque**
code d'avertissement de 83-1. Libellés des totaux au plus près du formulaire officiel de l'AFC dans chaque langue
(« Total des contre-prestations convenues », « Total des déductions », « Chiffre d'affaires imposable », « Total de
l'impôt dû », « Total de l'impôt préalable », « Montant à payer », « Avoir de l'assujetti ») ; aucun nom de tiers ;
glossaire respecté (`docs/i18n-glossaire.md`). L'écran (83-2b) emploie les mêmes clés : elles appartiennent au
dossier `lib/features/vat-form/` (règle de `scripts/lint-i18n-ownership.js`).

**AC-8 — Garde G33, côté catalogue** (`crates/kesh-api/tests/textes_coherents.rs`, ligne neuve au tableau d'en-tête,
patron G28 et G32) : (a) chaque chiffre de la liste fixe des `figures` de `kesh-core` (constante de 83-1) a une clé de
libellé dans les quatre catalogues — `vat-codes-box-<n>` s'il est dans `VatCodeKind::form_boxes()`
(`kesh-core/src/accounting/vat_codes.rs:80`), sinon `vat-form-box-<n>` ; (b) 399 et 479 ont leur `vat-form-box-<n>` ;
(c) chaque code d'avertissement de la liste fermée de 83-1 a `vat-form-warning-<code en kebab>` dans les quatre
catalogues ; (d) aucune clé `vat-form-box-<n>` ni `vat-form-warning-<…>` des catalogues n'est orpheline (les deux
sens). Assertion positive adossée (le fichier est lu, la liste n'est pas vide). 83-2b étend G33 à la table de
l'écran. Sonde négative au Dev Agent Record : retirer une clé d'un catalogue rougit G33.

**AC-9 — `docs/api-external.md`.** La section des routes du décompte (posée par 83-1) reçoit l'export : paramètre
`format`, ordre des contrôles, nom du fichier, forme du CSV (colonnes, un enregistrement par contribution, lignes
sans contribution), langue du PDF, trace `report.exported`. Le tableau des ressources lisibles (ligne posée par 83-1,
à côté de `:243`) cite l'export. Aucune garde de textes ne rougit (G25, G26).

## Tâches

- [ ] T1 — `kesh-report` : `render_vat_form_pdf`, `VatFormPdfLabels` (AC-4) ; `render_vat_form_csv` (AC-6) ;
  re-exports dans `lib.rs` (bloc `// Story 83-2a`) ; tests unitaires.
- [ ] T2 — `kesh-api` : handler `export_vat_form` dans `routes/vat_periods.rs` ; `validate_format` partagé ;
  `build_filename` à deux dates (AC-2) ; remplissage de `VatFormPdfLabels` depuis `kesh-i18n` (AC-5) ; lecture du
  numéro TVA dans le service d'export (couche `services/`, jamais dans le handler, règle de la 32-3) ; montage
  `lib.rs` ; service tracé en `Export(format)` (dépendance 83-1).
- [ ] T3 — Catalogues (AC-7), G33 côté catalogue (AC-8).
- [ ] T4 — Tests e2e `crates/kesh-api/tests/vat_form_export_e2e.rs` (AC-1 à AC-6 : refus, en-têtes, nom, trace,
  CSV sommé contre le JSON de `…/form` de la même période, PDF de-CH/fr-CH) ; lignes de `services_motif.rs`.
- [ ] T5 — `docs/api-external.md` (AC-9).
- [ ] T6 — Captures : le PDF d'une période close avec 303 à deux taux et une acquisition, celui d'une période
  provisoire avec un avertissement bloquant, rendus en PNG (`pdftoppm -png -r 80`), dans
  `kesh-gate-logs/epic-tva/epic-83/e832a/captures/` ; joints au Dev Agent Record et au prompt de revue.
- [ ] T7 — Gates au dernier commit de code : nextest complète (`nextest.sh 2a final`), gate frontend (`front.sh`,
  pour les catalogues et `i18n-keys.test.ts`), pas d'E2E Playwright (aucun écran) ; recompte de `sitesTotal`
  (`i18n-keys.test.ts:1506`) depuis la source s'il bouge.

## Dev Notes

- **Ce qui existe et se réemploie** : `ExportFormat`, `validate_format` (`routes/reports.rs:273`), `mesurer`
  (`:293`, la mesure du span `report_export`), `render_csv_to_vec` (`:1144`), `load_pdf_context` (`:1097`),
  `resolve_type_slug` (`:1124` — **non** réemployée : elle lit `reports-filename-{type}`, et le décompte n'est pas un
  type de rapport des *Rapports* ; le slug se lit par `vat-form-filename`), `build_export_response_with_locale`
  (`:1159`), `build_filename` (`:1186`, tests `:1241`, `:1251`). Ces aides sont privées à `routes/reports.rs` : les rendre `pub(crate)` ou
  les déplacer dans un module commun (`routes/export_commun.rs`), au choix, **sans dupliquer**.
- **Patron du service tracé** : `rapports::tva` (`services/rapports.rs:928-941`) → `Rapport<T, U>`
  (`:470`), `exporter` (`:573`) ; le handler d'export de la TVA (`routes/reports.rs:1031-1080`) est le modèle exact
  du handler neuf (span `report_export`, `report_type = "vat-form"`).
- **Les PDF des rapports sont en français** aujourd'hui (`VatPdfLabels::fr_ch_defaults`, `ProjectExpensesPdfLabels`,
  « i18n PDF déférée ») : le formulaire est le premier PDF de rapport traduit (C-2-3). Ne pas toucher aux autres.
- **`kesh-report` dépend déjà de `kesh-core`** (`Cargo.toml`) : il prend `&FormulaireTva` directement ; aucune
  dépendance ajoutée.
- **Arrondi** : `payableRounded` vient du formulaire ; le PDF n'arrondit rien lui-même. Les taux s'impriment par
  `format_rate` (`pdf.rs:2010`, aujourd'hui propre à l'ancien rapport) : le réemployer, ce qui le garde en 83-6 (partie A).
- **Ne pas** imprimer les `lines` au PDF (Q-2-2) : le CSV les porte ; un PDF du formulaire tient sur une à deux pages.
- **Factures non codées** (83-1, Q-1-2) : un PDF d'une période dont les ventes ne sont pas encore recodées affiche
  des zéros ; c'est voulu, et c'est le manuel (83-2b) qui le dit.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-report` (`#[cfg(test)]`) | PDF : signature, chiffres présents, deux taux 303, provisoire oui/non, avertissements oui/non, tout à zéro non vide ; CSV : en-tête, une ligne par contribution, sommes par chiffre = formulaire, ligne avertie, ligne sans contribution admise, BOM, `;`, injection neutralisée, formulaire sans ligne |
| `kesh-api` (`routes`, unitaires) | nom de fichier : clos, provisoire, de-CH ; noms des exports existants inchangés |
| `kesh-api/tests/vat_form_export_e2e.rs` | format absent/`xlsx`/`PDF` → 400 ; 409 `year_not_set` avec `format=pdf` ; 404 ; `Content-Type`, `Content-Disposition` ; trace `report.exported` (session, clé d'API) ; aucun refus tracé ; CSV sommé contre `…/form` ; PDF de-CH et fr-CH |
| `textes_coherents.rs` | G33 (a) à (d), sonde négative au Dev Agent Record |

## Choix autonomes et questions produit

- **C-2-2** — Route d'export `…/form/export?format=pdf|csv`, au patron de `/reports/{type}/export`. Alternatives :
  `…/form.pdf` et `…/form.csv` (deux routes) ; négociation par `Accept`. Réversible avant la release.
- **C-2-3** — PDF dans la langue de la société (premier PDF de rapport traduit). Alternative : français seul, comme
  les autres rapports. Q-2-1.
- **C-2-4** — CSV : un enregistrement par contribution, lignes sans contribution à la fin avec leur avertissement,
  en-têtes français fixes (patron de tous les CSV). Alternative : un enregistrement par ligne et une colonne par
  chiffre (illisible à 20 chiffres).
- **C-2-5** — Nom de fichier aux bornes **calendaires**, suffixe `-provisoire` traduit ; c'est aussi la seule mention
  « provisoire » du CSV (un CSV de données ne porte pas de ligne de commentaire).
- **C-2-6** — L'export n'est jamais refusé pour un avertissement, même bloquant : le PDF le dit en tête ; seul le XML
  (83-5b) refuse.
- **C-2-7** — Numéro TVA au PDF : celui de l'inscription suisse qui couvre le dernier jour assujetti de la période.
- **C-2-17** — Trace d'export `report.exported`, mêmes détails que l'affichage plus `format`.
- **Q-2-1** — Langue du PDF : la société (choix) ou l'utilisateur, ou le français comme les autres PDF ?
- **Q-2-2** — Le PDF doit-il porter en annexe les lignes comptées (aujourd'hui : CSV seulement) ?

## Dépendances

Celles de la fiche mère (83-1 : `FormulaireTva`, listes closes, service tracé générique sur l'usage, routes et
refus). **Contrôle à l'étape 0 du développement** : relire `kesh-core/src/accounting/vat_form.rs` et
`routes/vat_periods.rs` tels que 83-1 les a livrés, et noter au Change Log tout écart avec la forme attendue
(fiche mère, § Dépendances), ligne lue citée.

## Notes de version

Voir la fiche mère (une seule entrée pour 83-2a, 83-2b et le retrait de 83-6 ; l'export y est nommé ; assemblée par 83-6, AC-17).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 9 AC, choix C-2-2 à C-2-7 et C-2-17, questions Q-2-1, Q-2-2.
