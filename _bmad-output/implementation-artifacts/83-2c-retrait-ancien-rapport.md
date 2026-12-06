# Story 83-2c — Le retrait de l'ancien rapport de TVA

Status: drafted

<!-- Fille de 83-2 (`83-2-formulaire-ecran-pdf.md`, découpage C-2-1), écrite par bmad-create-story le 2026-12-06 en
autonomie, sur `epic/tva-3-xml` (tête 7e80b426e). Lignes citées : ce commit ; elles auront bougé après 83-1, 83-2a
et 83-2b — le développement les relit (étape 0) depuis l'inventaire, non depuis les numéros. -->

## Story

En tant que **mainteneur de Kesh et utilisateur de son API**,
je veux **que l'ancien rapport de TVA par taux — calculé depuis les factures validées — disparaisse entièrement :
routes, calcul, rendus, écran, textes et tests**,
afin qu'**il n'existe plus qu'un décompte, celui qui se reproduit depuis le grand livre**, et qu'aucun client ne
lise un chiffre faux (#390, #391) en le croyant encore servi.

- Epic **83**, fille **c** de 83-2, développée **après 83-2b** (l'écran neuf existe avant que l'onglet disparaisse).
- ⚠️ **Rupture du contrat de l'API** : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export` supprimés, sans
  dépréciation ni `/api/v2` (décision du mainteneur du 2026-12-06) ; ⚠️ **en tête** des notes de version (fiche mère).
- **Aucune migration** ; aucune donnée touchée (le calcul lisait `invoice_lines`, `invoice_settlements.vat_breakdown`
  et des soldes de compte : ces données restent).

## Dérogation à la règle de splitting préventif

Modules touchés : `kesh-report`, `kesh-api`, `kesh-i18n`, `frontend`, `docs/`, `scripts/` — **six**. Dérogation
assumée (`CLAUDE.md`, § *Règle de splitting préventif* : « la sous-story rollout est revue au file-by-file ») :
la story **ne fait que retirer**, sur une **liste close** de sites relevés au code (AC-2), et ne crée aucun
comportement ; la découper laisserait la branche d'epic avec un écran qui appelle une route disparue, ou des routes
servies sans écran ni tests. **Risque accepté** : une suppression oubliée ; il est couvert par l'AC-9 (inventaire
des non-résolus : la recherche finale doit rendre zéro site hors de la liste des historiques admis). Revue de code :
**fichier par fichier** contre l'AC-2.

## Critères d'acceptation

**AC-1 — Les routes n'existent plus.** `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export?format=pdf`
répondent **`404`** (route absente du routeur, `lib.rs:1625-1628` retiré) — pas `405`, pas `410`. Test e2e neuf
(dans `crates/kesh-api/tests/vat_form_export_e2e.rs` de 83-2a, ou un fichier dédié court) : les deux routes, session
et clé d'API, rendent 404 ; **sonde positive** dans le même test : `GET /api/v1/vat-periods/{year}` rend 200 ou 409
(le routeur est bien monté).

**AC-2 — La liste close des sites, et le sort de chacun** (inventaire de la fiche mère, relu au code à l'étape 0) :

| Site | Sort |
|---|---|
| `kesh-report/src/vat_report.rs` | **supprimé** (et ses 6 tests unitaires) |
| `kesh-report/src/lib.rs` : `pub mod vat_report`, `pub use vat_report::…`, `pub use csv::render_vat_report_csv`, `pub use pdf::{VatPdfLabels, render_vat_report_pdf}` | retirés |
| `kesh-report/src/pdf.rs` : `use crate::vat_report::VatReport`, section « Rapport TVA — Story 11-2 » (`VatPdfLabels`, `VAT_COL_RATE_X`, `VAT_BASE_RIGHT_MM`, `VAT_DUE_RIGHT_MM`, `format_rate`, `draw_vat_row`, `render_vat_report_pdf`), tests `fixture_vat`, `vat_report_pdf_*`, `with_write_off` et suivants | retirés ; `format_rate` (`:2010`, testé `:3808`, `:5491`) **gardé** s'il sert au PDF du formulaire (83-2a) — la recherche le dit ; retiré avec ses deux tests sinon ; commentaire `:2121` (« précédent `VatPdfLabels` ») réécrit sans le nom |
| `kesh-report/src/csv.rs` : `use`, `render_vat_report_csv`, tests `vat_report`, `csv_of`, `vat_csv_*` | retirés ; commentaire `:919` (« patron `render_vat_report_csv` ») renvoie au CSV du formulaire |
| `kesh-report/tests/vat_report_reconciliation.rs`, `vat_report_recoverable.rs`, `vat_report_write_off.rs` | **supprimés** (AC-3 avant) ; `credit_note_excludes_vat_from_report` disparaît avec le premier — son successeur est écrit par 83-3a dans `crates/kesh-api/tests/vat_concordance_e2e.rs` (C-2-11, C-3-1) |
| `kesh-report/tests/rapports_chf_seulement.rs:224-227` | l'assertion TVA retirée ; le test garde ses autres rapports (son objet : les rapports restent en CHF) |
| `kesh-api/src/lib.rs:1625-1628` | montage retiré |
| `kesh-api/src/routes/reports.rs` : imports `VatPdfLabels`, `VatReport`, `render_vat_report_*`, section « Story 11-2 » (`get_vat_report`, `export_vat_report`), commentaire `:92` (« la TVA, qui partage `ReportQuery` ») | retirés ; commentaire réécrit |
| `kesh-api/src/services/rapports.rs` : imports `VatReport`, `generate_vat_report`, `EXIGENCES_TVA`, `tva`, mentions « TVA » des commentaires `:204`, `:439` | retirés ; commentaires réécrits ; `EXIGENCES_FORMULAIRE_TVA` (83-1) **ne dépend pas** d'`EXIGENCES_TVA` après le retrait (s'il était défini comme son alias, il prend `LIVRES` directement) |
| `kesh-api/tests/vat_report_e2e.rs` | **supprimé** (AC-3 avant) |
| `kesh-api/tests/services_motif.rs` : `Svc::Tva`, lignes 9 et 10 de `TABLE_DES_TRACES`, `SERVICES` (9 → 8), bras `:731`, `:1132`, contrôle `:1664-1673`, en-tête « dix-huit handlers » | retirés, numéros des lignes suivantes et décomptes de l'en-tête **recomptés** depuis la table (jamais décrémentés de confiance) |
| `kesh-api/tests/reports_e2e.rs:2682-2696` (boucle `for route in ["vat"]`) et commentaire `:2645` | retirés |
| `kesh-i18n` : `reports-vat`, `reports-vat-column-rate`, `-column-base-ht`, `-column-vat-due`, `-total-base-ht`, `-recoverable`, `-balance`, `-write-off-title`, `-total-write-off`, `-due-net`, `-reconciliation-warning`, `reports-filename-vat` — quatre catalogues | retirées (12 × 4 = 48 lignes) ; aucune autre clé `reports-*` touchée |
| `frontend/src/lib/features/reports/VatReportView.svelte`, `VatReportView.test.ts` | **supprimés** |
| `reports.api.ts` : import `VatReportDto`, `getVatReport`, cas `'vat'` d'`isReportEmpty`, union du paramètre, `TYPE_SLUGS_FALLBACK.vat` | retirés |
| `reports.types.ts` : `VatReportRow`, `VatWriteOffRow`, `VatReportDto`, `'vat'` de `ReportType` | retirés |
| `reports-url.ts` : `'vat'` de `REPORT_TABS`, `ClassicTab`, `CLASSIC`, commentaire « Les neuf onglets » | retirés, commentaire à « huit » |
| `routes/(app)/reports/+page.svelte` : import de la vue, `getVatReport`, `VatReportDto`, réglages de facturation lus pour l'onglet TVA (`vatSettings`, `vatSettingsRequested`, `vatAccounts`, `accountRefOf` s'il ne sert plus), état `vatReport`, cas `'vat'` du chargement, de `hasReport` et de la période, onglet `{ id: 'vat', … }`, rendu `VatReportView` | retirés ; **redirection** AC-4 ajoutée |
| tests Vitest : `reports-url.test.ts` (« les neuf onglets » → huit), `reports.api.groupes.test.ts:128` (`'vat'` retiré de la boucle), `routes/(app)/reports/reports-page.test.ts:51`, `reports-page-55-2.test.ts` (mock `getVatReport`, fixture `tva`, son cas) | ajustés ; tout test dont l'**unique** objet était l'onglet TVA est supprimé et nommé au Change Log |
| `lib/shared/i18n-keys.test.ts:1587`, `:1778` (listes `reports-filename-`) ; `sitesTotal` | `'vat'` retiré ; `sitesTotal` **recompté** depuis la source ; le commentaire historique `:456` reste |
| `lib/features/reconciliation/CancelReconciliationDialog.svelte:255` (commentaire citant `vat_report.rs`) | réécrit : le décompte lit le grand livre codé |
| E2E `tests/e2e/reports.spec.ts:50` (« 9 tabs ») ; `:194-248` (aide `createValidatedInvoiceWithVatViaApi` et test 18-1f AC2) | 8 onglets ; aide et test supprimés (l'aide n'a pas d'autre appelant : 2 occurrences, définition et appel) |
| E2E `tests/e2e/reports-navigation.spec.ts:431-447` (55-2 AC-6, AC-7 — TVA) | supprimé ; le parcours « lien de compte → grand livre → Retour » reste couvert par les tests 55-2 du Journal et du Grand livre (`:386`, `:407`) ; `preparer552` garde ses autres appelants |
| `docs/api-external.md` : `:415` (« L'export des journaux et de la TVA ignore… ») ; la phrase de 83-1 « l'ancien rapport `GET /reports/vat` reste servi jusqu'à la story qui le remplace » ; toute mention de `/reports/vat` | réécrits : « L'export des journaux ignore… » ; la phrase de 83-1 devient la note de rupture (AC-6) |
| `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:455` (« le rapport TVA » parmi ce qui reste en CHF), `:773` (« Décompte TVA » parmi les titres de PDF des Rapports) | `:455` : « le décompte TVA » (il lit les montants CHF des lignes : 83-1 AC-12) ; `:773` : retiré de la liste des Rapports |
| `docs/testing.md:706` ; `scripts/recette-montee.sh:472-476`, `:780-792` ; `scripts/tests/recette-montee.test.sh:245-250` | AC-5 |
| `README.md:59` (« TVA suisse : taux, TVA sur les factures et rapport par période ») | « … et décompte AFC (méthode effective) tiré du grand livre » ; feuille de route inchangée (l'epic n'est pas clos) |
| **Laissés, historiques** | `CHANGELOG.md` (entrées publiées) ; `mise-a-jour-de-kesh.tex:197` (récit d'une release passée) ; fiches et rétrospectives de `_bmad-output/` ; commentaires « Story 11-2 / 18-1x / 25-4-d2c » **dans du code qui reste** s'ils décrivent ce code — sinon réécrits |
| **Hors périmètre** | brochure, annexes du manuel (83-6) ; MCP (aucun usage, vérifié) |

**AC-3 — Ce que les tests supprimés prouvaient et qui doit survivre** (avant toute suppression de fichier de test) :
pour **chacun** des 36 tests supprimés (`vat_report_reconciliation.rs` 12, `vat_report_recoverable.rs` 7,
`vat_report_write_off.rs` 7, `vat_report_e2e.rs` 10 ; recompter à l'étape 0), le Dev Agent Record dit en une ligne
s'il prouve **seulement** le comportement de l'ancien rapport (supprimé sans successeur) ou **aussi** un fait du
grand livre ou d'un autre module (porté ailleurs, avec le nom du test d'accueil). Cas connus à trancher :
`s631_ac3_a_cancelled_discount_is_reversed_in_its_own_period` (`vat_report_write_off.rs:321` : la date de la
contre-passation d'un solde annulé — vérifier qu'un test de `kesh-db/tests/invoice_write_off.rs` ou de
`kesh-api/tests/` l'établit au grand livre, sinon le porter là, assertion sur `entry_date`) ;
`a_malformed_breakdown_is_an_error` (`:371` : l'erreur sur un `vat_breakdown` mal formé — seul lecteur supprimé :
noter que la colonne reste écrite par `invoice_settlements_write.rs` et n'est plus lue par aucun rapport ; issue de
dette ouverte si aucun autre lecteur n'existe, « on trace toujours ») ; `vat_report_ignores_unpriced_lines`
(#1242 : fait des factures, sans objet pour le formulaire qui ne lit pas les factures).

**AC-4 — L'ancienne adresse de l'écran** (C-2-10, Q-2-4). Une adresse `/reports?tab=vat…` (signet, lien partagé)
mène à `/vat` (`goto('/vat', { replaceState: true })`, sans paramètre : les dates d'exercice de l'ancienne adresse
ne se traduisent pas en période de TVA) ; toute autre adresse des Rapports est inchangée (`parseReportUrl` ignore
déjà un onglet inconnu : la redirection est un cas explicite **avant** la lecture). Test Vitest de la page : `tab=vat`
→ redirection ; `tab=journals` → inchangé. Capture `01-rapports-sans-onglet-tva` (huit onglets),
`02-ancienne-adresse-menee-au-decompte`.

**AC-5 — La recette de montée** (C-2-12, Q-2-5). `scripts/recette-montee.sh` interrogeait l'ancien rapport des deux
côtés (`tva-avant.json`, `tva-apres.json`, empreinte `api`, D10) ; la recette d'une montée **vers** cette release
part de l'image publiée précédente (qui sert la route) vers ce binaire (qui ne la sert plus) : la comparaison avant
= après est impossible par construction. Changements : la sonde TVA de l'empreinte `api` est **retirée des deux
côtés** (`:472-476`, `:780-792`), avec un commentaire daté qui dit pourquoi ; une sonde **à sens unique** est ajoutée
**après** la montée : `GET /api/v1/vat-periods/<année du jour>` rend `200` ou `409 VAT_FORM_UNAVAILABLE` (jamais
`404` ni `500`) ; `scripts/tests/recette-montee.test.sh` : le faux serveur ne répond plus à `/reports/vat`, répond à
la sonde neuve, et un cas rouge (la sonde rend 500 → la recette échoue) ; `docs/testing.md:706` : la phrase sur
« le rapport TVA de la période du peuplement » remplacée par ce qui est comparé désormais et la sonde neuve. La
couverture perdue (D10 : « le seul lecteur filtré par le type de ligne ») est écrite au paragraphe : le formulaire
ne filtre plus par type de ligne de facture.

**AC-6 — `docs/api-external.md`.** Une note ⚠️ **Changement de contrat** dans la section du décompte (posée par 83-1,
complétée par 83-2a) : depuis la release des Epics 81 à 83, `GET /reports/vat` et `GET /reports/vat/export` n'existent
plus (`404`) ; correspondance des usages (TVA due par taux → `suppliesPerRate` ; TVA récupérable → chiffres 400, 405
et `totals.inputTax` ; solde → 500/510 ; export PDF/CSV → `…/form/export`) et la différence de fond (les lignes
codées du grand livre, non les factures). Aucune autre mention de `/reports/vat` dans le fichier (AC-9).

**AC-7 — Notes de version** : l'entrée ⚠️ de tête de la fiche mère, telle quelle ; le Dev Agent Record la recopie
pour l'assemblage de la release.

**AC-8 — Aucune régression des Rapports.** Les huit onglets restants se chargent, s'exportent et naviguent comme
avant : `reports*.spec.ts` verts (hors échecs attendus de `docs/testing.md`), `reports_e2e.rs`, `services_motif.rs`
verts ; aucun autre écran ni route ne change (diff limité à la liste de l'AC-2, plus l'AC-4 et l'AC-5).

**AC-9 — Inventaire des non-résolus.** La commande
`grep -rniE "vat_report|VatReport|vatReport|reports/vat|reports-vat|reports-filename-vat|rapports::tva|EXIGENCES_TVA|Svc::Tva|getVatReport|render_vat_report|VatPdfLabels"`
sur tout le dépôt, hors `target/`, `node_modules/`, `.git/`, `_bmad-output/`, `CHANGELOG.md`, rend **exactement** la
liste des sites historiques admis de l'AC-2 (écrite au Dev Agent Record, sortie collée), et rien d'autre. Faite au
dernier commit de code, et rejouée par la revue.

## Tâches

- [ ] T0 — Étape 0 : rejouer l'inventaire (AC-9, commande) sur la tête de branche après 83-2b, comparer à l'AC-2,
  noter tout site neuf (83-1, 83-2a, 83-2b, Epic 82 fusionné ?) au Change Log et le traiter.
- [ ] T1 — AC-3 : tableau des 36 tests, portages éventuels **d'abord**.
- [ ] T2 — Retraits serveur (`kesh-report`, `kesh-api`), AC-1 et son test.
- [ ] T3 — Retraits écran et catalogues, redirection (AC-4), tests Vitest ; `sitesTotal` recompté.
- [ ] T4 — E2E retirés et ajustés ; captures AC-4.
- [ ] T5 — Recette de montée (AC-5) et son test shell ; `docs/testing.md`.
- [ ] T6 — `api-external.md` (AC-6), manuel (`:455`, `:773`), README, commentaires.
- [ ] T7 — AC-9 ; gates au dernier commit de code : nextest complète (`nextest.sh 2c final` : `kesh-report` et
  `kesh-api` perdent des tests, le décompte se vérifie), `front.sh 2c final`, E2E partiel `reports*.spec.ts`,
  `vat-form.spec.ts` (`e2e.sh`), `bash scripts/tests/recette-montee.test.sh` ; `cargo build --workspace
  --all-targets` et `clippy` sans `dead_code` neuf (une aide privée devenue sans appelant est retirée).

## Dev Notes

- **Ordre** : les portages de l'AC-3 avant toute suppression ; puis le serveur (compilation guide : retirer le
  module fait rougir chaque usage restant) ; puis l'écran.
- **Les aides d'export** de `routes/reports.rs` (`validate_format`, `build_filename`…) servent aussi aux autres
  rapports et, depuis 83-2a, au formulaire : seules les fonctions propres à l'ancien rapport partent.
- **`accountRefOf`** et les réglages de facturation de `+page.svelte` (`:195-217`) n'existaient que pour la ligne
  « Comptes au grand livre » de l'onglet TVA (Story 55-2, AC-6) : vérifier par recherche qu'aucun autre onglet ne
  les lit avant de les retirer.
- **Base de dev** : aucun changement de schéma ; la nextest complète reste obligatoire (deux crates perdent des
  binaires de test).

## Choix autonomes et questions produit

- **C-2-10** — `/reports?tab=vat` mène au décompte (`/vat`), sans traduire les dates. Alternative : onglet inconnu,
  donc onglet par défaut (silencieux). Q-2-4.
- **C-2-11** — 83-2c supprime les trois fichiers `vat_report_*.rs` entiers ; le test #392 réécrit est écrit à neuf
  par 83-3a (`vat_concordance_e2e.rs`, C-3-1) ; l'ancien texte reste lisible dans l'historique (`git show
  v0.23.0:crates/kesh-report/tests/vat_report_reconciliation.rs`). Alternative : laisser le fichier à 83-3 (il ne
  compilerait plus sans `vat_report.rs`).
- **C-2-12** — Recette de montée : sonde TVA retirée des deux côtés, sonde à sens unique sur la route neuve.
  Alternative : comparer l'ancien rapport d'avant au formulaire d'après (grandeurs différentes : écart permanent).
  Q-2-5.
- **C-2-14** — Les douze clés `reports-vat*` et `reports-filename-vat` sont retirées des quatre catalogues (aucune
  n'est réemployée : le décompte a ses clés `vat-form-*`).
- **Q-2-4** — Faut-il garder la redirection de `/reports?tab=vat` au-delà de cette release ?
- **Q-2-5** — La recette de montée perd sa seule sonde « lecteur filtré par type de ligne de facture » : acceptable,
  puisque plus aucun rapport ne filtre ainsi ?

## Dépendances

| Story | Attendu |
|---|---|
| 83-1 | routes `…/vat-periods/…` (sonde de l'AC-1, de l'AC-5) ; `EXIGENCES_FORMULAIRE_TVA` indépendante d'`EXIGENCES_TVA` ; phrase de `api-external.md` à retirer |
| 83-2a | export `…/form/export` (correspondance de l'AC-6) ; les aides d'export partagées |
| 83-2b | l'écran `/vat` (cible de la redirection) ; le § `sec:decompte-tva` déjà réécrit |
| 83-3a | écrit le successeur de `credit_note_excludes_vat_from_report` ; si 83-3a est développée **avant** 83-2c, elle retire seulement cette fonction (fiche 83-3) et 83-2c supprime le reste du fichier |

## Notes de version

Voir la fiche mère (⚠️ de tête).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 9 AC, dérogation de splitting (retrait seul, liste close), choix C-2-10,
  C-2-11, C-2-12, C-2-14, questions Q-2-4, Q-2-5.
