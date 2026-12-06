# Story 83-6 — L'ancien rapport retiré, le manuel achevé, le solde de l'epic

Status: drafted

<!-- Écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 40f1fe303 ; le code est
celui de 7e80b426e : aucun commit hors `_bmad-output/` depuis). Regroupe l'ex-83-2c (retrait de l'ancien rapport,
fille de 83-2) et l'ancienne 83-6 « Manuel et solde » (choix C-0-8). Lignes citées : ce commit ; elles auront bougé
après 83-1a à 83-5b — le développement les relit (étape 0) depuis les inventaires, non depuis les numéros. -->

## Story

En tant que **mainteneur de Kesh, utilisateur de son API et assujetti qui lit le manuel**,
je veux **que l'ancien rapport de TVA par taux — calculé depuis les factures validées — disparaisse entièrement
(routes, calcul, rendus, écran, textes et tests), que le manuel et la documentation de l'API décrivent exactement le
décompte livré par l'epic, et que la dette laissée par les stories de l'epic soit soldée dans la limite fixée**,
afin qu'**il n'existe plus qu'un décompte, celui qui se reproduit depuis le grand livre**, qu'aucun client ne lise un
chiffre faux (#390, #391) en le croyant encore servi, et que l'epic sorte sans écart entre ce que Kesh fait et ce
qu'il dit faire.

- Epic **83**, dernière story : développée **après 83-2b, 83-3b, 83-4a et 83-5b** (toutes les autres stories de
  l'epic). Trois parties, développées dans l'ordre : **A** le retrait (l'ex-83-2c), **B** le manuel et
  `docs/api-external.md` (ils décrivent le produit sans l'ancien rapport), **C** le solde.
- ⚠️ **Rupture du contrat de l'API** : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export` supprimés, sans
  dépréciation ni `/api/v2` (décision du mainteneur du 2026-12-06) ; ⚠️ **en tête** des notes de version (AC-17).
- **Aucune migration** ; aucune donnée touchée (l'ancien calcul lisait `invoice_lines`,
  `invoice_settlements.vat_breakdown` et des soldes de compte : ces données restent).
- **Aucune issue fermée par la partie A ni par la partie B** ; la partie C cite en `refs` les issues de dette
  qu'elle solde (la PR porte les `closes`, posés par le mainteneur).

## Origine — regroupement (C-0-8)

La borne de l'epic est de **dix stories** (règle du mainteneur) ; les découpages préventifs (83-1a/1b, 83-2a/2b/2c,
83-3a/3b, 83-4a) la portaient à onze avec 83-5a, 83-5b et 83-6. L'ex-83-2c et l'ancienne 83-6 se font toutes deux
en fin d'epic et touchent les mêmes fichiers (manuel, `api-external.md`, catalogues, specs E2E) : elles sont réunies
ici. Les choix et questions de l'ex-83-2c gardent leurs numéros (`C-2-10`, `C-2-11`, `C-2-12`, `C-2-14`, `Q-2-4`,
`Q-2-5`) ; ceux de cette fiche sont `C-6-<k>` et `Q-6-<k>`.

| AC | Origine |
|---|---|
| AC-1 à AC-6, AC-8, AC-9 | ex-83-2c, AC-1 à AC-6, AC-8, AC-9 (mêmes numéros) ; AC-2 complété (site `api-external.md:352`, brochure et annexes rentrées dans le périmètre) |
| AC-7 | ex-83-2c AC-7 (notes de version), renvoyé à l'AC-17 |
| AC-10 à AC-14 | ancienne 83-6 (« chapitre achevé, `api-external.md` ») ; C-2-16 (83-2b réécrit la section, 83-6 l'achève) |
| AC-15, AC-16 | ancienne 83-6 (« dette des stories de l'epic, plafond 3 issues ») ; fichier d'epic, § *Story de solde* et § *Issues peu coûteuses* |
| AC-17 | fiche mère 83-2 (⚠️ de tête), fichier d'epic § *Notes de version*, notes des fiches 83-1a à 83-5b |

## Dérogation à la règle de splitting préventif

Modules touchés : `kesh-report`, `kesh-api`, `kesh-i18n`, `frontend`, `docs/`, `scripts/` — **six** (la partie B ne
touche que `docs/` et `README.md` ; la partie C, au plus trois correctifs, dans ces mêmes modules — AC-15). Dérogation
assumée (`CLAUDE.md`, § *Règle de splitting préventif* : « la sous-story rollout est revue au file-by-file ») :

- **Partie A** : elle **ne fait que retirer**, sur une **liste close** de sites relevés au code (AC-2), et ne crée
  aucun comportement ; la découper laisserait la branche d'epic avec un écran qui appelle une route disparue, ou des
  routes servies sans écran ni tests. **Risque accepté** : une suppression oubliée, couvert par l'AC-9 (inventaire
  des non-résolus).
- **Partie B** : documentation seule, jugée phrase par phrase contre le code (AC-10 : table au Dev Agent Record).
- **Partie C** : bornée à trois correctifs, chacun avec son test rouge avant, dans un commit à lui (AC-15) ; un
  correctif qui sortirait des six modules ou exigerait une migration ou un changement de contrat n'entre pas (il
  reste en issue).

Revue de code : **fichier par fichier** contre l'AC-2 pour la partie A ; contre la table de l'AC-10 pour la partie
B ; correctif par correctif pour la partie C. Le prompt de revue **nomme le manuel** et exige le contrôle du PDF
aplati (`CLAUDE.md`, § *Le prompt d'une passe doit NOMMER le manuel*).

## Critères d'acceptation

### Partie A — Le retrait de l'ancien rapport (ex-83-2c)

**AC-1 — Les routes n'existent plus** (ex-83-2c AC-1). `GET /api/v1/reports/vat` et
`GET /api/v1/reports/vat/export?format=pdf` répondent **`404`** (route absente du routeur, `lib.rs:1625-1628`
retiré) — pas `405`, pas `410`. Test e2e neuf (dans `crates/kesh-api/tests/vat_form_export_e2e.rs` de 83-2a, ou un
fichier dédié court) : les deux routes, session et clé d'API, rendent 404 ; **sonde positive** dans le même test :
`GET /api/v1/vat-periods/{year}` rend 200 ou 409 (le routeur est bien monté).

**AC-2 — La liste close des sites, et le sort de chacun** (ex-83-2c AC-2 ; inventaire de la fiche mère 83-2, relu au
code à l'étape 0) :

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
| `kesh-api/src/services/rapports.rs` : imports `VatReport`, `generate_vat_report`, `EXIGENCES_TVA`, `tva`, mentions « TVA » des commentaires `:204`, `:439` | retirés ; commentaires réécrits ; `EXIGENCES_FORMULAIRE_TVA` (83-1b) **ne dépend pas** d'`EXIGENCES_TVA` après le retrait (s'il était défini comme son alias, il prend `LIVRES` directement) |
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
| `docs/api-external.md` : `:352` (« les autres routes les ignorent, même répétés : `GET /reports/vat`, et les exports des journaux et de la TVA » — **site relevé à la création de cette fiche**, absent de l'inventaire de l'ex-83-2c) ; `:415` (« L'export des journaux et de la TVA ignore… ») ; la phrase de 83-1b « l'ancien rapport `GET /reports/vat` reste servi jusqu'à la story qui le remplace » ; toute mention de `/reports/vat` | réécrits : `:352` « … les ignorent, même répétés : les exports des journaux » ; `:415` « L'export des journaux ignore… » ; la phrase de 83-1b devient la note de rupture (AC-6) |
| `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:455` (« le rapport TVA » parmi ce qui reste en CHF), `:773` (« Décompte TVA » parmi les titres de PDF des Rapports) | `:455` : « le décompte TVA » (il lit les montants CHF des lignes : 83-1a/1b) ; `:773` : retiré de la liste des Rapports |
| `docs/testing.md:706` ; `scripts/recette-montee.sh:472-476`, `:780-792` ; `scripts/tests/recette-montee.test.sh:245-250` | AC-5 |
| `README.md:59` (« TVA suisse : taux, TVA sur les factures et rapport par période ») | « … et décompte AFC (méthode effective) tiré du grand livre, avec son fichier XML » ; feuille de route : relue à la clôture de l'epic, non ici |
| Brochure `marketing-brochure.tex:409-411`, `:489` ; annexes du manuel `annexes.tex:118`, `:133` | **partie B** (AC-14), non retirés ici : ils décrivent le produit, non l'ancien rapport seul |
| **Laissés, historiques** | `CHANGELOG.md` (entrées publiées) ; `mise-a-jour-de-kesh.tex:197` (récit d'une release passée) ; fiches et rétrospectives de `_bmad-output/` ; commentaires « Story 11-2 / 18-1x / 25-4-d2c » **dans du code qui reste** s'ils décrivent ce code — sinon réécrits |
| **Hors périmètre** | MCP (aucun usage, vérifié : `mcp/outils/rapports.rs` n'appelle que les rapports par groupes) ; `website/` (relevé à la release, liste de contrôle de `CLAUDE.md`) |

**AC-3 — Ce que les tests supprimés prouvaient et qui doit survivre** (ex-83-2c AC-3 ; avant toute suppression de
fichier de test) : pour **chacun** des 36 tests supprimés (`vat_report_reconciliation.rs` 12,
`vat_report_recoverable.rs` 7, `vat_report_write_off.rs` 7, `vat_report_e2e.rs` 10 ; recompter à l'étape 0), le Dev
Agent Record dit en une ligne s'il prouve **seulement** le comportement de l'ancien rapport (supprimé sans
successeur) ou **aussi** un fait du grand livre ou d'un autre module (porté ailleurs, avec le nom du test d'accueil).
Cas connus à trancher : `s631_ac3_a_cancelled_discount_is_reversed_in_its_own_period`
(`vat_report_write_off.rs:321` : la date de la contre-passation d'un solde annulé — vérifier qu'un test de
`kesh-db/tests/invoice_write_off.rs` ou de `kesh-api/tests/` l'établit au grand livre, sinon le porter là, assertion
sur `entry_date`) ; `a_malformed_breakdown_is_an_error` (`:371` : l'erreur sur un `vat_breakdown` mal formé — seul
lecteur supprimé : noter que la colonne reste écrite par `invoice_settlements_write.rs` et n'est plus lue par aucun
rapport ; issue de dette à ouvrir si aucun autre lecteur n'existe, « on trace toujours » — elle **ne compte pas** au
plafond de l'AC-15, qui solde la dette des stories, non celle qu'ouvre cette story) ;
`vat_report_ignores_unpriced_lines` (#1242 : fait des factures, sans objet pour le formulaire qui ne lit pas les
factures).

**AC-4 — L'ancienne adresse de l'écran** (ex-83-2c AC-4 ; C-2-10, Q-2-4). Une adresse `/reports?tab=vat…` (signet,
lien partagé) mène à `/vat` (`goto('/vat', { replaceState: true })`, sans paramètre : les dates d'exercice de
l'ancienne adresse ne se traduisent pas en période de TVA) ; toute autre adresse des Rapports est inchangée
(`parseReportUrl` ignore déjà un onglet inconnu : la redirection est un cas explicite **avant** la lecture). Test
Vitest de la page : `tab=vat` → redirection ; `tab=journals` → inchangé. Captures `01-rapports-sans-onglet-tva`
(huit onglets), `02-ancienne-adresse-menee-au-decompte`.

**AC-5 — La recette de montée** (ex-83-2c AC-5 ; C-2-12, Q-2-5). `scripts/recette-montee.sh` interrogeait l'ancien
rapport des deux côtés (`tva-avant.json`, `tva-apres.json`, empreinte `api`, D10) ; la recette d'une montée **vers**
cette release part de l'image publiée précédente (qui sert la route) vers ce binaire (qui ne la sert plus) : la
comparaison avant = après est impossible par construction. Changements : la sonde TVA de l'empreinte `api` est
**retirée des deux côtés** (`:472-476`, `:780-792`), avec un commentaire daté qui dit pourquoi ; une sonde **à sens
unique** est ajoutée **après** la montée : `GET /api/v1/vat-periods/<année du jour>` rend `200` ou
`409 VAT_FORM_UNAVAILABLE` (jamais `404` ni `500`) ; `scripts/tests/recette-montee.test.sh` : le faux serveur ne
répond plus à `/reports/vat`, répond à la sonde neuve, et un cas rouge (la sonde rend 500 → la recette échoue) ;
`docs/testing.md:706` : la phrase sur « le rapport TVA de la période du peuplement » remplacée par ce qui est comparé
désormais et la sonde neuve. La couverture perdue (D10 : « le seul lecteur filtré par le type de ligne ») est écrite
au paragraphe : le formulaire ne filtre plus par type de ligne de facture.

**AC-6 — La note de rupture dans `docs/api-external.md`** (ex-83-2c AC-6). Une note ⚠️ **Changement de contrat**
dans la section du décompte (posée par 83-1b, complétée par 83-2a, 83-3a, 83-4a et 83-5b) : depuis la release des
Epics 81 à 83, `GET /reports/vat` et `GET /reports/vat/export` n'existent plus (`404`) ; correspondance des usages
(TVA due par taux → `suppliesPerRate` ; TVA récupérable → chiffres 400, 405 et `totals.inputTax` ; solde → 500/510 ;
export PDF/CSV → `…/form/export` ; fichier pour l'AFC → la route XML de 83-5b) et la différence de fond (les lignes
codées du grand livre, non les factures). Aucune autre mention de `/reports/vat` dans le fichier (AC-9).

**AC-7 — Notes de version du retrait** (ex-83-2c AC-7) : l'entrée ⚠️ de tête, telle que l'AC-17 la fixe ; le Dev
Agent Record la recopie pour l'assemblage de la release.

**AC-8 — Aucune régression des Rapports** (ex-83-2c AC-8). Les huit onglets restants se chargent, s'exportent et
naviguent comme avant : `reports*.spec.ts` verts (hors échecs attendus de `docs/testing.md`), `reports_e2e.rs`,
`services_motif.rs` verts ; aucun autre écran ni route ne change (diff de la partie A limité à la liste de l'AC-2,
plus l'AC-4 et l'AC-5).

**AC-9 — Inventaire des non-résolus du retrait** (ex-83-2c AC-9). La commande
`grep -rniE "vat_report|VatReport|vatReport|reports/vat|reports-vat|reports-filename-vat|rapports::tva|EXIGENCES_TVA|Svc::Tva|getVatReport|render_vat_report|VatPdfLabels"`
sur tout le dépôt, hors `target/`, `node_modules/`, `.git/`, `_bmad-output/`, `CHANGELOG.md`, rend **exactement** la
liste des sites historiques admis de l'AC-2 (écrite au Dev Agent Record, sortie collée), et rien d'autre. Faite au
dernier commit de code, et rejouée par la revue.

### Partie B — Le manuel et la documentation de l'API

**AC-10 — Le § « Décompte TVA » du manuel utilisateur, relu de bout en bout contre le code livré**
(`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `\label{sec:decompte-tva}`, réécrit par 83-2b,
complété par 83-3b ; C-2-16 : 83-6 l'achève). Chaque phrase qui affirme un comportement est jugée contre le code de
la tête de branche, et le Dev Agent Record porte une table **phrase → ligne de code lue** (fichier:ligne), avec le
verdict (juste / corrigée / retirée). Le § couvre au moins, chacun **une fois** et au bon endroit :

- l'accès (*Mensuel* → *Décompte TVA*, page `/vat`, tous rôles) et l'ancienne adresse redirigée (AC-4) ;
- les périodes (périodicité de l'année réglée, bornes ramenées à l'assujettissement, « provisoire ») et chaque
  **refus** nommé (`MotifFormulaireIndisponible::ALL` de 83-1a : année non réglée, non assujettie, TDFN, taux
  forfaitaire, contre-prestations reçues), avec le geste qui le lève ;
- ce qui fait un chiffre (lignes **codées** du grand livre, juridiction suisse seule, par date d'écriture ; bases et
  impôts sommés chacun de son côté ; 235 ; 383) et ce qui n'y entre pas — en particulier, jusqu'à l'Epic 85, une
  facture validée n'écrit pas de lignes codées et n'entre au formulaire qu'une fois recodée (Q-1-2, Q-3-4) ;
- **chaque avertissement** de la liste close (`::ALL` de 83-1a, plus les codes ajoutés par 83-4a), bloquant ou non,
  et ce que l'utilisateur en fait ; un avertissement de la liste absent du § est un défaut de l'AC (inventaire par
  la liste, non par lecture) ;
- le détail d'un chiffre et le lien vers l'écriture ; les lignes non comptées ;
- les exports PDF (langue de la société, C-2-3) et CSV (une ligne par contribution), le nom de fichier ;
- la concordance (83-3a, 83-3b) : ce qu'elle compare, les cinq genres d'écart (`GenreEcartConcordance::ALL`), ce
  qu'elle ne voit pas (écriture de décompte, Epic 84 ; bilan d'ouverture, Q-3-3) ;
- les corrections 410/415/420 avec leur motif, la part non déductible (83-4a, 83-3b) ;
- le **fichier XML eCH-0217** (83-5b) : le bouton, les types de décompte proposés, l'arrondi facultatif, les refus
  (avertissement bloquant, contrôles de la crate `kesh-vat`) et ce que Kesh ne fait pas (il ne dépose rien au
  portail de l'AFC ; il ne valide pas contre le schéma XSD en production si 83-5b ne le fait pas — la phrase dit ce
  que le code fait) ;
- ce que le décompte ne fait pas encore : TDFN et taux forfaitaires (Epic 86), contre-prestations reçues (Epic 87),
  décompte déposé figé (Epic 84) — sans numéro de version, sans promesse de date.

Le **paragraphe « Alerte d'écart » et son encadré** (`:539-577` à la tête de cette fiche : « Cette alerte ne
rapproche pas le décompte du grand livre », avoir, solde annulé) est **retiré** s'il subsiste après 83-2b : il décrit un défaut que le
formulaire n'a plus. Toute phrase « depuis la version x.y » du § se rapporte à la release des Epics 81 à 83 en
toutes lettres (« depuis la release des Epics 81 à 83 »), le numéro n'étant acquis qu'au tag. Les autres passages
du manuel utilisateur qui renvoient au § (`facturation.tex:824` : « retranchée au décompte de la période ») sont
relus : la phrase reste si le solde écrit une ligne codée comptée au 235, sinon elle dit ce qui se passe (inventaire
de l'AC-14).

**AC-11 — Le manuel d'administration**, là où une route, une exigence ou une trace du décompte s'y décrit. Relus et
mis à jour, chacun noté au Dev Agent Record (passage, verdict, ligne de code) :

- traces : `premier-demarrage.tex:518` (`report.generated`, `report.exported` : la liste reste générique ; ajouter
  les `report_type` `vat-form` et `vat-concordance` seulement si le passage énumère les types) et le registre des
  traces de `securite.tex` (ses **compteurs** se recomptent depuis la source, consignes de l'epic) ;
- clés d'API : le décompte se lit avec une clé en lecture (exigences du formulaire, C-1-13) — le passage des
  portées le dit s'il énumère les ressources ;
- serveur MCP (`le-serveur-mcp.tex`) : aucun outil du décompte (C-1-13, C-3-11) ; une phrase seulement si le
  chapitre énumère les rapports exposés ;
- `conformite-legale-suisse.tex:64-67` (comptes de TVA, « l'usage côté comptable (décompte, réconciliation) ») :
  « réconciliation » devient « concordance », renvoi au § de l'AC-10 ;
- aucune variable d'environnement neuve : `KESH_ECH0217_DIR` est une variable de **test** (C-5a-3) et n'entre pas au
  manuel d'administration.

Un passage relu et jugé juste s'écrit « relu, juste » au Dev Agent Record ; rien ne s'ajoute « pour la forme ».

**AC-12 — `docs/api-external.md` complet des routes `…/vat-periods/…`.** Une section « Le décompte de TVA —
`/api/v1/vat-periods/…` » décrit **chaque** route que le routeur monte sous `vat-periods` (inventaire par
`grep -n "vat-periods" crates/kesh-api/src/lib.rs` au dernier commit de code, sortie collée au Dev Agent Record,
chaque route rapprochée de sa sous-section) — attendues : `GET /vat-periods/{year}`, `…/{period}/form`,
`…/{period}/form/export?format=pdf|csv`, `…/{period}/concordance`, la route XML de 83-5b. Pour chacune : portée et
rôles, paramètres, **ordre des refus** et codes (repris du code, non de la fiche), forme de la réponse (champs, types,
montants en chaînes), avertissements (liste close), trace écrite, un exemple `curl`. S'y ajoutent : la ligne du
tableau du § 7 (*Ressources disponibles*), les codes d'erreur neufs au tableau du § 10 (`VAT_FORM_UNAVAILABLE` et ses
`reason`, `VAT_PERIOD_NOT_FOUND`, ceux de 83-5b), la note de rupture (AC-6). Ce que 83-1b, 83-2a, 83-3a, 83-4a et
83-5b ont écrit est **relu, non réécrit** : seuls les écarts au code se corrigent, et les doublons se fondent.

**AC-13 — Les PDF des manuels régénérés, non commités.** `make fr` (dans `docs/manual/`) produit les trois PDF sans
erreur ni référence indéfinie (`grep -c "undefined" *.log` à 0, sortie au Dev Agent Record) ; le texte aplati
(`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contient les phrases clés de l'AC-10 (au moins : le nom de la page,
un refus, un avertissement, la concordance, le XML) et **ne contient plus** « Rapports → TVA » ni « Alerte d'écart ».
**Aucun PDF dans les commits de la story** (`git diff --name-only <base>..HEAD -- '*.pdf'` vide, sortie collée) : les
PDF se régénèrent à la release (`CLAUDE.md`, § *Fichiers communs*). Les gardes de textes (`textes_coherents.rs`)
restent vertes.

**AC-14 — Brochure, annexes et renvois** (inventaire clos de la partie B). La commande
`grep -rniE "décompte TVA|decompte-tva|e-décompte|rapport TVA|rapport de TVA|eCH-0217|Rapports.{0,12}TVA" docs/manual/fr README.md`
est faite à l'étape 0 et au dernier commit de code ; chaque site rendu est soit relu juste, soit réécrit, soit
historique (liste au Dev Agent Record). Sites connus à la création de la fiche :
`marketing-brochure.tex:411` (« Décompte TVA … contrôle de cohérence … e-décompte ESTV … à venir ») et `:489`
(« Décompte TVA officiel AFC (e-décompte ESTV) », dans la liste « à venir ») ; `annexes.tex:118` et `:133` (même
contenu) ; `facturation.tex:824` (AC-10) ; `conformite-legale-suisse.tex:67` (AC-11). Ils disent désormais : décompte
de la méthode effective tiré du grand livre, concordance avec les comptes de TVA, fichier XML eCH-0217 à importer au
portail ; « à venir » ne reste que pour TDFN, taux forfaitaires et contre-prestations reçues. Les manuels DE, IT, EN
ne sont pas traduits (aucun chapitre TVA traduit à ce jour : noté au Dev Agent Record « à traduire »).

### Partie C — Le solde de l'epic

**AC-15 — La dette des stories de l'epic, plafond 3 issues** (fichier d'epic, § *Story de solde*). La liste se
**fixe au démarrage du développement** (T0), non à l'écriture de cette fiche, selon cette règle de tri :

1. **Source** : les Change Logs et rapports de revue des fiches `83-1a`, `83-1b`, `83-2a`, `83-2b`, `83-3a`,
   `83-3b`, `83-4a`, `83-5a`, `83-5b` (et de cette story pour ses parties A et B), et les constats tracés pendant
   l'epic (« on trace toujours ») : tout LOW **hors périmètre** renvoyé en issue, et tout constat ouvert en issue
   pendant l'epic. Ni la dette d'un autre epic, ni une issue antérieure à l'Epic 83, ni l'issue de dette que
   l'AC-3 peut ouvrir.
2. **Exclus d'office** : ce qui exige une migration, un changement de contrat de l'API, un module hors des six de
   la dérogation, ou une décision produit ouverte (une question `Q-…` du registre).
3. **Ordre** : un comportement faux visible (`bug`) avant un test manquant, une dette de code ou une phrase de
   documentation ; à égalité, la priorité (`P2` avant `P3` avant `P4`), puis le moindre coût.
4. **Plafond** : les **trois premières** de cet ordre sont soldées ; les suivantes restent ouvertes (ou s'ouvrent,
   si elles ne l'étaient pas encore). On ne ferme jamais une issue pour tenir le plafond.
5. **Écrit avant tout correctif** : la liste triée (retenues, écartées avec leur motif) au Dev Agent Record.

Chaque correctif retenu : un test qui rougit avant le correctif (constaté et consigné), un commit à lui en
`refs #N`, son passage du manuel ou d'`api-external.md` s'il en a un. Faute d'accès à GitHub pour l'agent, les
issues à ouvrir sont écrites au Dev Agent Record (titre, corps, labels, priorité) et ouvertes par l'orchestrateur ;
leurs numéros sont reportés ensuite. Les LOW de revue **de cette story** qui entrent dans son périmètre se corrigent
dans la story (une passe ciblée sur ce seul lot), hors plafond.

**AC-16 — Les issues peu coûteuses des modules touchés.** Aucune n'a été déclarée au kickoff (fichier d'epic). Si le
mainteneur en donne la liste avant le développement, elles s'ajoutent **à part du plafond de l'AC-15**, dans la
seule mesure de cette liste, avec les mêmes exigences (test rouge avant, commit à part, `refs #N`) ; sans liste,
aucune (C-6-3, Q-6-1).

### Notes de version

**AC-17 — Les notes de version de l'epic, assemblées.** La section *Notes de version* de cette fiche porte l'entrée
⚠️ de tête **telle qu'écrite ci-dessous**, puis recopie au développement, sans les réécrire, les notes des fiches
83-1b, 83-2a, 83-2b, 83-3a, 83-3b, 83-4a et 83-5b, et celles de la partie C (une ligne par correctif). Le
`CHANGELOG.md` n'est pas écrit (assemblé à la release).

## Tâches

- [ ] T0 — Étape 0 : rejouer l'inventaire du retrait (AC-9, commande) et celui de la partie B (AC-14) sur la tête de
  branche après 83-5b ; comparer à l'AC-2 ; noter tout site neuf (83-1a à 83-5b, Epic 82 fusionné ?) au Change Log
  et le traiter. Relever la liste de la dette (AC-15) et l'écrire triée au Dev Agent Record.
- [ ] T1 — AC-3 : tableau des 36 tests, portages éventuels **d'abord**.
- [ ] T2 — Retraits serveur (`kesh-report`, `kesh-api`), AC-1 et son test.
- [ ] T3 — Retraits écran et catalogues, redirection (AC-4), tests Vitest ; `sitesTotal` recompté.
- [ ] T4 — E2E retirés et ajustés ; captures AC-4.
- [ ] T5 — Recette de montée (AC-5) et son test shell ; `docs/testing.md`.
- [ ] T6 — Sites de documentation du retrait (AC-2 : `api-external.md:352`, `:415`, manuel `:455`, `:773`, README),
  commentaires ; AC-9.
- [ ] T7 — Manuel utilisateur (AC-10) : table phrase → ligne de code ; encadré de l'ancien rapport retiré.
- [ ] T8 — Manuel d'administration (AC-11).
- [ ] T9 — `docs/api-external.md` (AC-12, AC-6).
- [ ] T10 — Brochure, annexes, renvois (AC-14).
- [ ] T11 — Solde (AC-15, AC-16) : un correctif par commit, test rouge avant.
- [ ] T12 — Gates au dernier commit de code : nextest complète (`nextest.sh 6 final` : `kesh-report` et `kesh-api`
  perdent des tests, le décompte se vérifie aux deux bornes), `front.sh 6 final`, E2E partiel `reports*.spec.ts`,
  `vat-form.spec.ts` et toute spec touchée par la partie C (`e2e.sh`), `bash scripts/tests/recette-montee.test.sh` ;
  `cargo build --workspace --all-targets` et `clippy` sans `dead_code` neuf (une aide privée devenue sans appelant
  est retirée) ; `make fr` puis AC-13 (PDF non commités).
- [ ] T13 — Notes de version assemblées (AC-17).

## Dev Notes

- **Ordre** : partie A, puis B, puis C. Dans A : les portages de l'AC-3 avant toute suppression ; puis le serveur
  (compilation guide : retirer le module fait rougir chaque usage restant) ; puis l'écran. B après A : le manuel
  décrit le produit sans l'ancien rapport. C en dernier : ses correctifs peuvent toucher un passage que B vient de
  relire — B se relit alors pour ce passage.
- **Les aides d'export** de `routes/reports.rs` (`validate_format`, `build_filename`…) servent aussi aux autres
  rapports et, depuis 83-2a, au formulaire : seules les fonctions propres à l'ancien rapport partent.
- **`accountRefOf`** et les réglages de facturation de `+page.svelte` (`:195-217`) n'existaient que pour la ligne
  « Comptes au grand livre » de l'onglet TVA (Story 55-2, AC-6) : vérifier par recherche qu'aucun autre onglet ne
  les lit avant de les retirer.
- **Base de dev** : aucun changement de schéma ; la nextest complète reste obligatoire (deux crates perdent des
  binaires de test).
- **Manuel** : seul le `.tex` change ; les captures neuves vont dans `docs/manual/fr/screenshots/` (thème clair).
  Les phrases du manuel ne nomment ni numéro de version à venir ni date ; elles disent « depuis la release des
  Epics 81 à 83 » quand une comparaison à l'avant est utile.
- **Recouvrement avec l'Epic 82** : il écrit des lignes codées et touche le manuel de la TVA ; ses fiches parlent de
  l'ancien rapport « jusqu'à TVA-3 ». Si l'Epic 82 est fusionné dans la branche avant cette story, ses passages sont
  dans l'inventaire de l'AC-14 ; sinon la relecture conjointe se fait à l'intégration des trois epics (fichier
  d'epic, § *Fichiers communs*), et le Dev Agent Record le note.

## Choix autonomes et questions produit

- **C-2-10** (ex-83-2c) — `/reports?tab=vat` mène au décompte (`/vat`), sans traduire les dates. Alternative :
  onglet inconnu, donc onglet par défaut (silencieux). Q-2-4.
- **C-2-11** (ex-83-2c) — Les trois fichiers `vat_report_*.rs` sont supprimés entiers ; le test #392 réécrit est
  écrit à neuf par 83-3a (`vat_concordance_e2e.rs`, C-3-1) ; l'ancien texte reste lisible dans l'historique
  (`git show v0.23.0:crates/kesh-report/tests/vat_report_reconciliation.rs`). Alternative : laisser le fichier à
  83-3 (il ne compilerait plus sans `vat_report.rs`).
- **C-2-12** (ex-83-2c) — Recette de montée : sonde TVA retirée des deux côtés, sonde à sens unique sur la route
  neuve. Alternative : comparer l'ancien rapport d'avant au formulaire d'après (grandeurs différentes : écart
  permanent). Q-2-5.
- **C-2-14** (ex-83-2c) — Les douze clés `reports-vat*` et `reports-filename-vat` sont retirées des quatre
  catalogues (aucune n'est réemployée : le décompte a ses clés `vat-form-*`).
- **C-6-1** — Trois parties dans une story, dans l'ordre retrait, manuel, solde ; une seule dérogation de modules
  (les six de l'ex-83-2c). Alternative : garder 83-2c à part (onze stories, au-delà de la borne). Réversible tant
  que rien n'est développé.
- **C-6-2** — La liste de la dette se fixe au T0 du développement par une règle écrite (AC-15), non à la fiche :
  les revues de 83-1a à 83-5b n'ont pas encore eu lieu. Alternative : liste nominative à la fiche (vide aujourd'hui).
- **C-6-3** — Les issues peu coûteuses (AC-16) comptent à part du plafond de dette et ne s'ajoutent que sur liste du
  mainteneur ; l'issue de dette ouverte par l'AC-3 ne compte pas au plafond. Alternative : tout sous un seul
  plafond de trois (la dette de l'epic serait évincée par des issues anciennes).
- **C-6-4** — Les phrases du manuel disent « depuis la release des Epics 81 à 83 », non un numéro (acquis au tag
  seulement). Réversible à la release.
- **Q-2-4** (ex-83-2c) — Faut-il garder la redirection de `/reports?tab=vat` au-delà de cette release ?
- **Q-2-5** (ex-83-2c) — La recette de montée perd sa seule sonde « lecteur filtré par type de ligne de facture » :
  acceptable, puisque plus aucun rapport ne filtre ainsi ?
- **Q-6-1** — Le mainteneur veut-il donner une liste d'issues peu coûteuses des modules touchés (AC-16) ? Suivi :
  aucune.

## Dépendances

| Story | Attendu |
|---|---|
| 83-1a, 83-1b | routes `…/vat-periods/…` (sondes de l'AC-1, de l'AC-5) ; `EXIGENCES_FORMULAIRE_TVA` indépendante d'`EXIGENCES_TVA` ; listes closes (`MotifFormulaireIndisponible::ALL`, codes d'avertissement) pour l'AC-10 ; phrase de `api-external.md` à transformer (AC-6) |
| 83-2a | export `…/form/export` (correspondance de l'AC-6) ; les aides d'export partagées ; nom de fichier et langue du PDF (AC-10) |
| 83-2b | l'écran `/vat` (cible de la redirection) ; le § `sec:decompte-tva` réécrit (AC-10 l'achève) |
| 83-3a, 83-3b | le successeur de `credit_note_excludes_vat_from_report` ; la concordance, ses genres d'écart et sa section d'écran (AC-10, AC-12) ; si 83-3a est développée **avant** cette story, elle retire seulement cette fonction (fiche 83-3) et la partie A supprime le reste du fichier |
| 83-4a | corrections 410/415/420, part non déductible, avertissements neufs (AC-10, AC-12) |
| 83-5b | la route XML, ses refus et le bouton de l'écran (AC-6, AC-10, AC-12) |
| toutes | leurs Change Logs et rapports de revue (source de l'AC-15) ; leurs notes de version (AC-17) |

## Notes de version

- ⚠️ **En tête — changement de contrat de l'API** : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export`
  **n'existent plus** (`404`). Le décompte se lit par `GET /api/v1/vat-periods/{year}` (périodes de l'année),
  `GET /api/v1/vat-periods/{year}/{period}/form` (le formulaire, chiffre par chiffre, et les lignes comptées),
  s'exporte par `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv`, se contrôle par
  `…/concordance` et se dépose par le fichier XML de `…/xml` (chemins exacts : `docs/api-external.md`). Il n'y a ni
  période de transition ni `/api/v2`. L'ancien rapport calculait la TVA due depuis les factures validées : il ne se
  reproduisait pas depuis le grand livre (#390) et perdait les avoirs d'une période déjà passée (#391).
- **Retiré** — L'onglet *Rapports* → *TVA* ; une ancienne adresse `/reports?tab=vat` mène au décompte.
- *(Au développement : notes des fiches 83-1b, 83-2a, 83-2b, 83-3a, 83-3b, 83-4a, 83-5b, recopiées ; une ligne par
  correctif de la partie C.)*

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) par regroupement de l'ex-83-2c (retrait de l'ancien rapport, 9 AC repris sous
  leurs numéros) et de l'ancienne 83-6 « Manuel et solde » (C-0-8) : 17 AC en trois parties ; site
  `api-external.md:352` ajouté à la liste close ; brochure et annexes rentrées au périmètre (partie B) ; choix
  C-2-10, C-2-11, C-2-12, C-2-14 (repris), C-6-1 à C-6-4 ; questions Q-2-4, Q-2-5 (reprises), Q-6-1.
