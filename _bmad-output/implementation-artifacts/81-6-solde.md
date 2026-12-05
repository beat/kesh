# Story 81-6 : Solde de l'Epic 81

Status: drafted

**Epic** : 81 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-6-solde`,
créée pour la fiche sur l'epic d'avant 81-1b (les fichiers de l'écran des codes n'y existent pas encore) ; **le
développement ne commence qu'après la fusion de 81-1b, 81-2b, 81-4a, 81-4b, 81-5a et 81-5b dans l'epic, et après la
fusion de l'epic dans cette branche** (T0 ; la solde se développe en dernier). **Issue** : aucune (le `closes` éventuel est porté par la PR de l'epic). **Migration** : non.
**Dépend de** : toutes les stories de l'epic. **Plafond** : 4 issues de dette (fichier d'epic, § *Story de solde*) :
quatre points, un par issue de dette, plafond tenu.

**Modules touchés** : `kesh-core` (`vat_codes.rs`), `kesh-api` (module `routes/`, test `textes_coherents.rs`),
`frontend` (écran des codes, assistant partagé), `kesh-i18n` (famille de clés), documentation (`docs/`).
**Fichiers communs non déclarés au kickoff de l'epic** : `routes/mcp_keys.rs`, `routes/mcp_prompts.rs`,
`routes/mod.rs`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md` et les lignes `123-124` de
`docs/migrations-idempotence-audit.md` (renommage) ; un conflit avec un autre epic se résout en gardant les deux côtés.
Aucune migration, aucune route. Le refus du chiffre 200 (AC-1) touche des routes que l'epic crée et qu'aucune
release n'a publiées : ce n'est pas un changement de contrat d'une version publiée.

## Story

En tant que **mainteneur**, je veux **solder la dette que les stories de l'Epic 81 ont laissée** (un chiffre de
formulaire admis à tort, deux doublons de code, un nom d'epic incohérent), afin de **livrer l'epic sans reliquat
évitable** et de ne pas reporter ces points d'epic en epic.

**Ce que cette story ne fait pas** : aucune fonction nouvelle ; aucune des issues du § *Hors périmètre* ; aucun
changement de comportement des routes (point 3 : même code, même message d'erreur).

## Contexte

Quatre points de dette, nés de revues de l'epic. L'existant est établi au code ; **les lignes citées pour le point 1
valent à la branche de 81-1b** (non encore fusionnée à la rédaction de cette fiche) : T0 les relit sur l'epic
d'alors.

### Existant, lu au code

**Point 1 — le chiffre 200.**
- `crates/kesh-core/src/accounting/vat_codes.rs:67-75` : `VatCodeKind::form_boxes()` admet `200` pour `sale`
  (`&[200, 205, 220, 221, 225, 230, 280]`). `valider_code` (`:299-310`) refuse tout chiffre hors de cette liste
  (`FormBoxNotAllowed`) ; la table de commentaire de `valider_code` (`:290`) et le test
  `vente_sans_taux_interdit_la_categorie` (`:639`, boucle sur `[200, 220, …]`) citent 200.
- `:507-508` : `CHIFFRES_COUVERTS` omet déjà 200 (« total que le rapport calcule ») ; le jeu suisse ne le porte pas.
- Conception § 3.1 : le chiffre 200 est un **total calculé** du décompte (somme des bases des codes `sale` et
  `outside` comptés au chiffre d'affaires), qu'aucune ligne ne porte ; `droit-tva.md` § 9.2 le nomme « total des
  contre-prestations » (`totalConsideration`). ⚠️ **La conception § 1.1 cite pourtant 200 parmi les valeurs de
  `form_box`** : les deux paragraphes se contredisent ; la fiche suit § 3.1, et l'écart est écrit en question produit
  (Q-6-1, **tranchée par l'orchestrateur le 2026-12-05** : la proposition est suivie, § 3.1 gouverne le calcul), comme l'avaient déjà fait C-1-27 (jeu suisse « sans 200 ») et C-1b-1 (200 non proposé à l'écran).
- Écran (branche 81-1b) : `frontend/src/lib/features/vat-codes/vat-codes.rules.ts:32` (`{ kind: 'sale', formBox:
  200, … }`) et `:54` (`CHIFFRES_NON_PROPOSES = [200]`, **seule valeur**), lue par `proposedFormBoxes` (`:78-86`,
  branche `|| r.formBox === current` de `:82` ; la valeur courante hors tableau est ajoutée par `:84`, indépendamment
  de la liste) ; en-têtes qui citent 200 : `vat-codes.rules.ts:4` (« 200 compris ») et `:49-53`,
  `vat-codes-labels.ts:7-8` (« 200 compris »), et l'en-tête `vat-codes.rules.ts:10-12` et le commentaire de
  `proposedFormBoxes` (`:75-76`), qui nomment `CHIFFRES_NON_PROPOSES` ; `vat-codes-labels.ts:41` (`200: ['200', 'Total des
  contre-prestations']`) ; tests `vat-codes.rules.test.ts:18-27` et `:48` (`isFormBoxAllowed('sale', 200)` vrai),
  `vat-codes-labels.test.ts:47-57` (« quinze chiffres, 200 compris » ; `toHaveLength(15)`), `VatCodeDialog.test.ts:142` et `:255-258`
  (« valeur courante : 200 posé par l'API reste montré »). Le contrôle du client (`vat-codes.validate.ts:83`,
  `isFormBoxAllowed`) refusera de lui-même un 200 courant une fois la règle retirée.
- Gardes miroir (`crates/kesh-api/tests/textes_coherents.rs`, branche 81-1b) : G31 (`:4837`, `:4980-5060`) égale
  `VAT_CODE_RULES` et `CHIFFRES_NON_PROPOSES` à `form_boxes()` (commentaire de `:4980-4985`, « 200 compris ») ; ses
  auto-tests d'extracteur (`:4906-4977`) emploient `OUVERTURE_NON_PROPOSES` (`:4847`) pour éprouver
  `liste_sur_une_ligne` (`:2798`, partagée), qui **refuse une liste vide** (`:4966`) ; G32 (`:4838`, `:5109-5180`)
  égale les tables de libellés aux ensembles fermés, dont les chiffres de `form_boxes()` (commentaire de `:5109-5113`,
  « 200 compris ») — la clé `vat-codes-box-200` existe dans les quatre catalogues. **Leurs lignes de présentation** (tableau d'en-tête de
  `textes_coherents.rs`, `:36` pour G31 — « chiffres non proposés admis par le serveur » — et `:37` pour G32 —
  « (`vat-codes-labels.ts`) ») sont à suivre. **Garde de comptage** : `i18n-keys.test.ts` (branche 81-1b) porte la
  liste attendue de la famille `vat-codes-box-` avec `'200'` (`:1573-1575`), les commentaires `:1484` et `:1511`
  (« 200 compris ») ; le cardinal de la famille (`:1660`) est lu de la table, il suit de lui-même.
- Manuel (branche 81-1b) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:604-606` dit « le chiffre
  200, total des contre-prestations que le décompte calcule, n'est pas proposé ».

**Point 2 — libellés des méthodes, traduits deux fois.**
- Écran des réglages : `frontend/src/lib/features/vat-settings/vat-settings-labels.ts:84-93` (`methodLabel`, clés
  `vat-settings-method-effective|net-tax-rate|flat-rate`, catalogue `fr-CH/messages.ftl:5016-5018`) ; emploi
  `VatSettingsScreen.svelte:38` (import), `:141`, `:460`, `:546`. Écran des codes (branche 81-1b) : emploi
  `VatCodeDialog.svelte:36`, `:395`, `:427` et `routes/(app)/settings/vat-codes/+page.svelte:34`, `:262`.
- Écran des codes (branche 81-1b) : `vat-codes-labels.ts:66-69` (`methodLabel`, table `VAT_CODE_METHOD_LABELS`, clés
  `vat-codes-method-…`, catalogue `:5031-5033`). **Les textes divergent** : « Taux forfaitaires » (codes) contre
  « Taux forfaitaire » (réglages) en français ; en allemand, italien et anglais, la TDFN diverge aussi
  (`Saldosteuersätze` / `Saldosteuersatz (SSS)`, `Aliquote saldo` / `Aliquota saldo (ASA)`, `Net tax rates` /
  `Net tax rate`), comme le taux forfaitaire (pluriel contre singulier).
- Gardes : `i18n-keys.test.ts` (déclarations de famille `'vat-codes-method-'` aux lignes `1572`, `1659`, `1758` de la
  branche 81-1b ; la famille `vat-settings-method-` n'y a pas de garde propre) ; G32 (`textes_coherents.rs:5139`).
  ⚠️ **Une seconde garde compte ces fonctions** : `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
  (`CANDIDATES_ATTENDUES = 195` sur l'epic, `:561`, et 203 sur la branche de 81-1b, `:568` ; elle relève les
  fonctions dont le nom finit en `Label`, `Text` ou `Display`, et ses commentaires `:555` et, sur 81-1b, `:561`
  citent les deux `methodLabel`).
- Patron : `frontend/src/lib/shared/utils/vat-category-label.ts` (81-1b), hors de `lib/features/` parce que
  `lint-i18n-ownership.js` n'admet, dans un dossier de feature à tiret, que les clés qui portent son nom.

**Point 3 — `begin`/`commit` recopiés.** Quatre copies identiques de deux fonctions de transaction (message
d'erreur `begin tx: …` / `commit tx: …`, `AppError::Internal`) : `routes/mcp_prompts.rs:427-441`,
`routes/mcp_keys.rs:228-242`, `routes/vat_settings.rs:416-430`, `routes/vat_codes.rs:405-419` (81-1a). Seules les
signatures diffèrent par la qualification des types (`sqlx::Transaction<'static, sqlx::MySql>` ou imports ;
`commit` prend `Transaction<'_, MySql>` dans les deux routes TVA). Les autres sites ouvrent ou valident une
transaction **en ligne**, sans fonction : `grep -rnF 'AppError::Internal(format!("begin tx: {e}"))'
crates/kesh-api/src` en rend 29, dont **25 hors des quatre copies, au message identique** (`dunning_levels.rs`
×3, `invoice_pdf_service.rs:242`, `api_keys.rs` ×2, `dunning_reminders.rs` ×2, `invoice_email.rs:555`, `vat.rs`
×3 — de la Story 11-1 —, `projects.rs` ×3, `mcp_server_settings.rs:238`, `company_dunning_settings.rs:62`,
`mcp_envois.rs:233`, `bank_accounts.rs` ×7 : **onze fichiers**), et 22 pour `commit tx: {e}` — **dont les quatre
copies**, soit 18 hors copies, dans dix fichiers — ; d'autres portent un message différent
(`setup.rs:169`, « setup begin tx ») ou une autre conversion. Ces sites **pourraient** passer à l'utilitaire sans
changement de message ; ils restent **hors périmètre** parce qu'ils ne sont pas une dette de l'epic (code
antérieur ; onze fichiers, dont un seul, `routes/vat.rs`, est touché par l'epic — par 81-2a, sans que ses trois sites
`begin tx` bougent) et que le plafond est atteint : le reste se trace (AC-11).

**Point 4 — nom de l'epic.** Occurrences de « Epic TVA-1 » et `tva1-…` hors code : `docs/api-external.md` (19 fois
« Epic TVA-1 », dont le tableau des routes, les notes ¹ᶜ et ¹ᵈ, le tableau d'erreurs) ;
`docs/migrations-idempotence-audit.md` (2 « Epic TVA-1 », `tva1-1a`, `tva1-3`, lignes `123-124` et notes) ;
`docs/MULTI-TENANT-SCOPING-PATTERNS.md` (`tva1-1a` ×3, `tva1-3` ×1). Le **manuel** n'en porte aucune sur la
branche de 81-1b (`e8112f621`) : `docs/manual/fr/chapitres/administration/securite.tex:70` y dit « depuis la version qui
les introduit » et « livrée avec la version qui les introduit » (numéro de version à poser à la release, AC-11
point 7), non « Epic TVA-1 » ; les branches de 81-4a et 81-5a en ajoutent dans les trois fichiers de `docs/` : T0
recompte sur tout `docs/`, manuel compris. Les commentaires de code, les en-têtes de
migration (P8 : un fichier appliqué ne se modifie pas, pas même un commentaire), les catalogues (commentaires) et
les tests citent aussi `tva1-…` : **historique laissé tel quel**.

## Acceptance Criteria

### Point 1 — le chiffre 200

**AC-1 — Le serveur refuse 200.** `VatCodeKind::form_boxes()` de `sale` devient `[205, 220, 221, 225, 230, 280]` ;
`valider_code` refuse un code `sale` de chiffre 200 par `FormBoxNotAllowed` (`400`, même code d'erreur et même
message que tout chiffre non admis). Le commentaire de `form_boxes()`, la table de `valider_code`, les tests
(boucles sur `[220, 221, …]` sans 200 ; test neuf : 200 refusé, avec et sans catégorie ; test neuf : la réunion
des `form_boxes()` des cinq genres égale `CHIFFRES_COUVERTS`, ce qui lie les deux listes une fois 200 retiré) et le
test d'API `vat_codes_e2e.rs` (`POST` d'un code de chiffre 200, et `PUT` qui porte un code existant à 200 : `400
VALIDATION_ERROR` nommant `formBox`) suivent. Le jeu suisse n'est pas touché.

**AC-2 — L'écran n'a plus à cacher 200.** `VAT_CODE_RULES` perd la ligne du 200. `CHIFFRES_NON_PROPOSES` n'a que
200 pour valeur, et `liste_sur_une_ligne` refuse une liste vide : la constante **disparaît**, avec son commentaire
(`:49-53`), la branche `|| r.formBox === current` de `proposedFormBoxes` (`:82`, la valeur courante restant ajoutée
par `:84`), ses tests, son contrôle dans G31 et la constante `OUVERTURE_NON_PROPOSES` ; les auto-tests de
l'extracteur (`:4940-4977`) éprouvent `liste_sur_une_ligne` sur `OUVERTURE_PART_DEDUCTIBLE` (ou une ouverture
fictive), sans perdre aucun témoin rouge. (Si T0 trouve une autre valeur ajoutée par une story fusionnée, la liste
garde son rôle et perd seulement le 200.) La table de libellés des chiffres perd 200 et la clé `vat-codes-box-200`
des quatre catalogues, **et la liste attendue de la famille `vat-codes-box-` de `i18n-keys.test.ts`
(`:1573-1575`) perd `'200'`** (quatorze clés), avec ses commentaires (`:1484`, `:1511`) ; le test des tables
(`vat-codes-labels.test.ts:47-57`) attend quatorze chiffres, sans 200. Les lignes de présentation de G31 et de G32
(tableau d'en-tête de `textes_coherents.rs`, `:36-37`) et l'en-tête `vat-codes.rules.ts:10-12` suivent. Les en-têtes qui disent « 200 compris » (`vat-codes.rules.ts:4`, `vat-codes-labels.ts:7-8`,
commentaires de G31 et de G32) sont corrigés. La « valeur courante hors tableau » reste montrée par le dialogue
(comportement existant : un chiffre posé par l'API s'affiche, son libellé retombe sur le chiffre seul) : le test
« valeur courante : 200 » devient « valeur courante : un chiffre hors tableau », sur un autre chiffre fictif, et
le commentaire `VatCodeDialog.test.ts:142` (« 200 n'est pas proposé ») est retiré ;
`isFormBoxAllowed('sale', 200)` devient faux (`vat-codes.rules.test.ts:48`). Le manuel
(`rapports-comptables.tex:604-606`) ne dit plus « n'est pas proposé » mais que le chiffre 200, total que le décompte
calcule, n'est pas un chiffre de code (`.tex` seul).

**AC-3 — Les gardes suivent, sans perdre leur sens.** G31 et G32 sont adaptées : les ensembles de chiffres
attendus sont ceux de `form_boxes()` sans 200 ; une sonde négative (le 200 rajouté à `form_boxes()` ou à l'écran
fait rougir la garde) est jouée une fois à la main et déclarée au Change Log. `sitesTotal` de `i18n-keys.test.ts`
est **recompté depuis la source**, non fusionné.

**AC-4 — Les données existantes.** L'Epic 81 n'étant pas publié (aucune installation ne porte de code de chiffre
200 posé par l'écran, qui ne le proposait pas), **aucune migration** ni aucune reprise. Un code de chiffre 200 posé
par l'API pendant le développement reste lisible (liste, export, sauvegarde et import d'installation, qui ne
passent pas par `valider_code`) ; sa modification est refusée tant que le chiffre n'est pas changé. ⚠️ **Limite
écrite** : un tel code **employé** ne peut plus être ni modifié (son chiffre est figé, `VAT_CODE_IN_USE`, et le
garder est refusé, `400 formBox` jugé d'abord) ni désactivé (la désactivation passe par le `PUT`), ni supprimé
(`409`) ; aucune installation n'en porte, la limite reste au Change Log et à la note de l'API. Choix C-6-1. Une note de l'API (`docs/api-external.md`, rubrique des codes TVA) dit les chiffres admis par
genre, 200 absent, avec la raison (total calculé).

### Point 2 — libellés des méthodes

**AC-5 — Une famille partagée.** `frontend/src/lib/shared/utils/vat-method-label.ts` exporte `vatMethodLabel(method:
string): string` (clé `vat-method-<méthode en tirets>` — `effective`, `net-tax-rate`, `flat-rate` —, repli
français, méthode brute si inconnue) et la table `VAT_METHOD_LABELS`, sur le patron de `vat-category-label.ts`
(en-tête sur la place hors `lib/features/`). `VAT_METHOD_LABELS` suit la **forme imposée** des tables lues par
l'extracteur de G32 (`libelles_d_une_table`) : `export const VAT_METHOD_LABELS: Record<string, [string, string]> = {`,
une entrée par ligne `clé: ['suffixe', 'repli'],`, aucun commentaire dans le bloc, écrite dans l'en-tête du fichier.
Les `methodLabel` de `vat-settings-labels.ts` et de `vat-codes-labels.ts` (avec `VAT_CODE_METHOD_LABELS`)
sont supprimés ; leurs appelants (`VatSettingsScreen.svelte`, écran des codes, tests) emploient l'assistant. Les
clés `vat-settings-method-*` et `vat-codes-method-*` sont supprimées des quatre catalogues et la famille
`vat-method-` ajoutée aux quatre (trois clés chacune).

**AC-6 — Gardes recomptées.** `i18n-keys.test.ts` : les déclarations des familles `vat-codes-method-` sont
remplacées par `vat-method-` (clés attendues, cardinal `Object.keys(VAT_METHOD_LABELS).length`, fichier propriétaire
`lib/shared/utils/vat-method-label.ts`) ; `sitesTotal` recompté ; le commentaire de `vat-codes-labels.ts:13-15`
(familles exportées) suit, ainsi que son en-tête (`:5-8`, qui range `VatMethod::ALL` parmi les tables de ce fichier)
et les commentaires de `i18n-keys.test.ts` qui nomment `vat-codes-method-` (`:1480-1486`, `:1508-1511`, `:1737` sur
81-1b ; le décompte des familles est inchangé, une famille en remplaçant une). `CANDIDATES_ATTENDUES` de `i18n-libelle-en-dur.test.ts` est **recompté par la garde**
(deux `methodLabel` retirés, `vatMethodLabel` ajouté), avec sa ligne d'historique datée et `conforme`/`ecartee`
relevés. **G32 est généralisée, non recopiée (DRY)** : chaque table qu'elle lit porte son fichier ; la table des
méthodes passe de `vat-codes-labels.ts` (`vat-codes-method-`) à `lib/shared/utils/vat-method-label.ts`
(`VAT_METHOD_LABELS`, famille `vat-method-`), égalée à `VatMethod::ALL` et à ses clés des quatre catalogues ; son
commentaire le dit. Le `data-testid` des cases à cocher du dialogue (`vat-codes-method-<m>`) ne change pas (ce n'est
pas une clé). Les tests de `methodLabel` de `vat-codes-labels.test.ts` (`:21`, `:31-35`, `:53-56`) passent à un test
de l'assistant ; l'import `VatMethod` de `vat-settings-labels.ts` (`:21`), s'il n'a plus d'emploi, est retiré ; les imports de
`VAT_CODE_METHOD_LABELS` (`i18n-keys.test.ts:31`, `vat-codes-labels.test.ts:18`) et de `methodLabel`
(`vat-codes-labels.test.ts:21`) deviennent ceux de `VAT_METHOD_LABELS` et de `vatMethodLabel`. L'exemple de l'auto-test
de l'extracteur de G32 (`textes_coherents.rs:5079-5081`) n'emploie le nom `VAT_CODE_METHOD_LABELS` que comme table
fictive : il peut le garder.

**AC-7 — Le texte retenu.** Les libellés sont ceux des réglages : « Méthode effective », « Taux de la dette
fiscale nette (TDFN) », « Taux forfaitaire » (singulier : nom de la méthode), dans les quatre langues — les
textes `vat-settings-method-*` de chaque catalogue, TDFN comprise (`Saldosteuersatz (SSS)`, `Aliquota saldo (ASA)`,
`Net tax rate`) ; les divergences de l'écran des codes (pluriels) disparaissent, **repli français de `VAT_METHOD_LABELS` compris** : la
table reprend `Taux forfaitaire` (singulier), non le repli `Taux forfaitaires` de l'ancienne table
(`vat-codes-labels.ts:36`). Choix C-6-2. Aucun test, Vitest ou E2E, ne lit le libellé
pluriel (recherche au 2026-12-05 : `vat-codes.spec.ts` et `VatCodeDialog.test.ts` ne lisent que des `data-testid`) ;
les captures hors dépôt (T7) montrent le singulier.

### Point 3 — transaction

**AC-8 — Un utilitaire.** Un module `crates/kesh-api/src/routes/tx.rs` (`pub(crate) mod tx` dans `routes/mod.rs`)
porte `begin(state: &AppState) -> Result<Transaction<'static, MySql>, AppError>` et `commit(tx: Transaction<'_,
MySql>) -> Result<(), AppError>`, **messages d'erreur identiques** (`begin tx: …`, `commit tx: …`,
`AppError::Internal`), documentés (`///`). Les quatre routes (`mcp_prompts`, `mcp_keys`, `vat_settings`,
`vat_codes`) l'emploient et perdent leurs copies ; elles importent les fonctions (`use super::tx::{begin, commit};`),
non le module : les sites d'appel (`begin(&state)`, `commit(tx)`) restent tels quels, et le module `tx` ne se
confond pas avec la variable locale du même nom. Aucun test de comportement ne change. Les deux fonctions
construisent leur erreur par une fonction pure du module (`fn interne(etape: &str, e: sqlx::Error) -> AppError`,
`format!("{etape} tx: {e}")`), et un test unitaire, sans base, vérifie sur `sqlx::Error::PoolClosed` les deux
messages exacts `begin tx: …` et `commit tx: …` en variante `AppError::Internal` (choix C-6-5) ; `AppError` ne
dérive pas `PartialEq` (`errors.rs:180`, `Debug` et `Error` seuls) : le test lit la variante par `matches!`
(`AppError::Internal(m)`) et compare `m` à `format!("begin tx: {}", sqlx::Error::PoolClosed)`, non l'erreur entière.

**AC-9 — Rien d'autre ne bouge.** Les sites en ligne (liste de l'existant, 25 au message identique et les autres)
ne sont pas touchés ; leur passage à l'utilitaire est tracé (AC-11). `cargo fmt`, `clippy -D warnings` verts ; les suites `mcp_*_e2e`, `vat_settings_e2e` passent sans modification de
test ; `vat_codes_e2e` n'est modifiée que par les cas neufs de l'AC-1 (un refus de 200 au `POST` et au `PUT`) et passe
au reste sans changement.

### Point 4 — nom de l'epic

**AC-10 — Un seul nom.** Dans **tout `docs/`** — `docs/api-external.md`, `docs/migrations-idempotence-audit.md`,
`docs/MULTI-TENANT-SCOPING-PATTERNS.md`, et le manuel si T0 y relève une occurrence (aucune sur 81-1b ;
`.tex` seul, aucun PDF), plus tout site que T0 relève : « Epic TVA-1 » devient « Epic 81 » (« depuis la release de
l'Epic 81 »), `tva1-N[x]` devient « Story 81-N[x] ». Le numéro de version des nouveautés (`docs/` et
manuel) n'est **pas** posé (il se pose à la release). Aucune migration, aucun commentaire de code, aucun catalogue
n'est modifié (P8 et historique). Contrôle : `grep -rnEi "epic tva-?1|tva1-[0-9]" docs README.md website` ne rend
rien ; les tests qui lisent ces fichiers (garde de l'audit
d'idempotence, compteurs) restent verts.

### Traçage

**AC-11 — Issues du hors-périmètre.** Les points ci-dessous s'ouvrent en issues (ou sont demandés à
l'orchestrateur, l'agent n'ayant pas d'accès GitHub), numéros au Change Log ; **ils ne comptent pas dans le plafond
de 4** (ils ne sont pas absorbés) :
1. paramètres de requête inconnus ignorés en silence (routes TVA) ;
2. séparateurs `_` acceptés dans les montants ;
3. fenêtre de course du gel des champs structurants d'un code ;
4. course d'un changement de réglage TVA ;
5. Q-3-3 (changement d'`org_type` d'une société avec une année en taux forfaitaire) ;
6. Q-3-4 (collectivités publiques et fondations non modélisées) ;
7. numéro de version des nouveautés de `docs/api-external.md` et du manuel (« depuis la version qui les
   introduit », `securite.tex:70` sur 81-1b ; à la release, non une issue si la release le fait) ;
8. renommage de la constante `ABSENCES_ADMISES_EPIC_37` (`kesh-db::backup`), qui porte depuis 81-1a les tables de
   l'Epic 81 aussi — laissé « à une story de dette » par C-1-7, non absorbé (plafond atteint) ;
9. DRY : les 25 sites en ligne au message `begin tx: {e}` (et les 18 `commit tx: {e}` hors des quatre copies) de
   `kesh-api` passent à `routes::tx` (technical-debt, P4 ; sans changement de message).

Ne s'ouvre pas : le rouge de `dates_bornes_e2e::q_taux_tva_date` (entrée 9 de la liste des issues à ouvrir de
l'epic), corrigé dans l'epic par `a9a40544b`. Les issues P3/P4 peu coûteuses des modules touchés (fichier d'epic,
§ *Issues peu coûteuses*) n'ont pas été déclarées au kickoff : la solde n'en absorbe que si le mainteneur en
transmet la liste, dans le plafond.

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [ ] **T0 — Étape 0** : vérifier que 81-1b, 81-2b, 81-4a, 81-4b, 81-5a et 81-5b sont fusionnées dans
  `epic/tva-1-codes` (sinon, ne pas commencer et le signaler), puis fusionner l'epic dans `story/tva1-6-solde` ; sur
  ce code, relire chaque ligne citée ; relever les `form_box`, méthodes et
  `begin`/`commit` ajoutés par 81-1b, 81-2b, 81-4a/b, 81-5a/b (un site neuf employant les copies, ou `200`, entre
  dans la tâche) ; recompter les occurrences du point 4 ; écart déclaré au Change Log, ligne lue citée.
- [ ] **T1 — Point 1, serveur** (AC-1, AC-4) : tests rouges (200 refusé, boucles), puis `vat_codes.rs`, test d'API,
  note d'API.
- [ ] **T2 — Point 1, écran et gardes** (AC-2, AC-3) : tests Vitest rouges, puis règles, libellés, catalogues,
  G31/G32 ; sonde négative à la main.
- [ ] **T3 — Point 2** (AC-5 à AC-7) : tests de l'assistant, puis assistant, remplacement des appelants, catalogues
  ×4, gardes (`i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`, G32 généralisée), `sitesTotal` et
  `CANDIDATES_ATTENDUES` recomptés.
- [ ] **T4 — Point 3** (AC-8, AC-9) : test du module, puis `routes/tx.rs` et les quatre routes.
- [ ] **T5 — Point 4** (AC-10) : remplacements par l'outil d'édition ; contrôle par `grep`.
- [ ] **T6 — Traçage** (AC-11).
- [ ] **T7 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-core` et `kesh-api`),
  gate frontend, E2E partiel des specs des codes TVA et des réglages TVA ; ne déclarer que ce qui a tourné, avec
  ses chiffres. Captures : les libellés des méthodes aux deux écrans (contrôle visible modifié).

## Dev Notes

- **Pièges.** (1) `lint-i18n-ownership.js` : la famille `vat-method-` ne peut vivre que dans un fichier hors d'un
  dossier de feature à tiret. (2) Un test Rust lit `vat-settings-labels.ts` (G28) et `vat-codes-labels.ts` (G32)
  par un extracteur de forme imposée : retirer `methodLabel` ne doit pas casser la forme des tables qui restent
  (une entrée par ligne, aucun commentaire dans le bloc). (3) `sitesTotal` et `CANDIDATES_ATTENDUES` se
  recomptent, ne se fusionnent pas.
  (4) Retirer 200 de `form_boxes()` change le résultat de `FormBoxNotAllowed` pour ce chiffre : le message du
  refus nomme le chiffre et le genre, il reste juste. (5) Une garde qui cite 200 en dur (liste d'attendus)
  rougit : c'est voulu, la corriger plutôt que l'assouplir ; les auto-tests d'extracteur qui emploient 200 comme
  simple littéral (`textes_coherents.rs:4908`, `:4913`) peuvent le garder.
- **Documentation.** Manuel utilisateur (écran des codes) : il cite le chiffre 200 (`rapports-comptables.tex:604-606`,
  AC-2) ; vérifier qu'il ne cite pas « Taux forfaitaires » ; manuel d'administration : aucune occurrence de « Epic TVA-1 »
  sur 81-1b (`securite.tex:70` dit « la version qui les introduit », AC-11 point 7), T0 recompte (AC-10) ;
  `.tex` seul, aucun PDF. Pas de `CHANGELOG.md`.
- **Revue.** Passe sur le périmètre complet (quatre points, modules distincts mais corrections mécaniques) ;
  prompt versionné à côté de la fiche si une passe ciblée est jouée.

## Notes de version

- **Codes TVA** : le chiffre 200 du formulaire (total des contre-prestations) n'est pas un chiffre de code : c'est un
  total que le décompte calcule. API (routes neuves de cette release) : `POST` et `PUT /vat-codes` refusent ce chiffre
  en `400`. *(À l'usage de l'assembleur : ces écrans et ces routes sont neufs à cette release, la note n'annonce donc
  aucun retrait ; elle ne s'écrit qu'avec la rubrique des codes TVA.)*
- *(Aucune note pour l'utilisateur sur les libellés des méthodes : les deux écrans sont neufs à cette release.)*

## Questions produit

- **Q-6-1** *(tranchée par l'orchestrateur le 2026-12-05 : la proposition est suivie, le § 3.1 gouvernant le calcul ; le 200 est retiré des chiffres admis, la correction du § 1.1 reste à faire au mainteneur)* — La conception se contredit sur le chiffre 200 : § 1.1 le cite parmi les valeurs de `form_box`, § 3.1
  le définit comme un total calculé des autres codes. *Proposition suivie* : § 3.1 (200 n'est le chiffre d'aucun
  code), dans la ligne de C-1-27 et de C-1b-1 ; la conception § 1.1 est à corriger au mainteneur. Réversible (une
  ligne de `form_boxes()`).

## Choix pour le registre (C-6-k, à reporter par union dans `epic-81-choix-autonomes.md`)

- **C-6-1** — Retrait du 200 sans migration ni reprise : l'epic n'est pas publié et l'écran ne proposait pas ce
  chiffre. Alternative : migration qui efface ou réécrit les lignes de 200 (écartée : aucune base publiée n'en
  porte ; une migration pour un cas hypothétique ajoute du risque P7/P8). Réversible (une ligne de `form_boxes()`).
- **C-6-2** — Libellé de méthode : « Taux forfaitaire » (singulier) partout, texte des réglages (dans chaque langue,
  TDFN comprise). Alternative : le
  pluriel des codes ; écartée, la méthode porte un nom. Réversible (textes).
- **C-6-3** — `routes/tx.rs` ne couvre que les quatre routes à copies de fonctions (dette de l'epic) ; les sites
  en ligne restent, y compris les 25 au message identique, qui pourraient passer à l'utilitaire sans changement de
  message : ils sont antérieurs à l'epic, dans onze fichiers dont un seul (`vat.rs`) est touché par l'epic, et le plafond est atteint ; leur
  passage est tracé en issue (AC-11, point 9). Alternative : tout unifier (écartée : hors dette de l'epic, au-delà du
  plafond). *(Motif corrigé en validation P1 : la fiche disait les messages différents, et un tel changement
  observable ; 25 sites portent le même message. Recompté en validation P2 : onze fichiers, non treize, dont `vat.rs`
  que l'epic touche ; 18 `commit tx` hors des quatre copies, non 22.)* Réversible.
- **C-6-4** — Le nom « Epic 81 » s'applique à tout `docs/` : `docs/MULTI-TENANT-SCOPING-PATTERNS.md` et le manuel
  aussi (même défaut que les deux fichiers nommés). Réversible. *(Annoté en validation P3 : le manuel de 81-1b ne
  porte aucune occurrence — `securite.tex:70` dit « la version qui les introduit » ; la règle reste, pour ce que T0
  relèverait.)*
- **C-6-5** — Le test de `routes/tx.rs` passe par une fonction pure de construction de l'erreur, éprouvée sur
  `sqlx::Error::PoolClosed`, sans base. Alternative : un pool fermé dans un `#[sqlx::test]` (écartée : exige une
  base pour éprouver un `format!`, et ne couvre pas `commit`). Réversible.

- **C-6-6** — Trois choix de structure sans effet sur le comportement : (a) `CHIFFRES_NON_PROPOSES` disparaît avec
  le 200, sa seule valeur, au lieu de rester vide (`liste_sur_une_ligne` refuse une liste vide) ; (b) la table des
  méthodes vit dans `lib/shared/utils/vat-method-label.ts`, sur le patron de `vat-category-label.ts` ; (c) G32 lit
  chaque table dans son fichier, au lieu d'une seconde garde de même forme. Alternatives : (a) une liste vide tolérée
  (écartée : affaiblit l'extracteur partagé) ; (b) laisser la table aux codes et la faire importer par les réglages
  (écartée : la famille de clés ne peut pas vivre dans un dossier de feature à tiret, et un écran importerait l'autre) ;
  (c) deux gardes (écartée : DRY). Réversible.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche écrite (statut `drafted`), existant établi au code de la branche de l'epic (81-1a, 81-2a,
  81-3, main v0.24.1) et, pour le point 1 et la moitié du point 2, de la branche de 81-1b ; validation à lancer.
- 2026-12-05 — **Validation P1** (passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 8 MEDIUM, 10 LOW**, tous
  remédiés dans la fiche. MEDIUM : (M1) point 3, motif faux — 25 sites en ligne portent le message identique
  `begin tx: {e}` ; motif corrigé (hors dette de l'epic, plafond atteint), passage tracé (AC-11 point 9), C-6-3
  annoté ; (M2) `availableFormBoxes` n'existe pas (`proposedFormBoxes`, `vat-codes.rules.ts:78-86`) ; inventaire
  complété (`:48` du test, auto-tests d'extracteur de G31 sur `OUVERTURE_NON_PROPOSES`, liste vide refusée par
  `liste_sur_une_ligne`) et AC-2 tranchée : la constante disparaît ; (M3) garde `i18n-libelle-en-dur.test.ts`
  (`CANDIDATES_ATTENDUES`) omise : AC-6, T3, pièges ; (M4) manuel : `rapports-comptables.tex:604-606` cite le 200,
  `securite.tex:70` porte « Epic TVA-1 » (81-1b) : AC-2, AC-10 étendue à tout `docs/` ; (M5) conception § 1.1
  contredit § 3.1 sur le 200 : question produit Q-6-1 ; (M6) dette C-1-7 (`ABSENCES_ADMISES_EPIC_37`, « laissé à une
  story de dette ») ni absorbée ni tracée : AC-11 point 8 ; (M7) la branche part de l'epic sans 81-1b (les fichiers
  de l'écran des codes n'y sont pas) et T0 ne fusionnait pas l'epic : en-tête et T0 ; (M8) DRY : une garde « de même
  forme » que G32 devient G32 généralisée (fichier par table). LOW : référence d'AC (AC-3 → AC-1) et contrat d'API
  (routes non publiées) ; emploi `:460` de `methodLabel` et appelants de l'écran des codes ; limite d'un code 200
  employé (ni modifiable, ni désactivable) écrite à AC-4 ; test de `routes/tx.rs` décidé (fonction pure, C-6-5) ;
  source du « total calculé » (§ 3.1, non `droit-tva.md`) ; en-têtes « 200 compris » listés ; forme imposée de
  `VAT_METHOD_LABELS` ; rouge `q_taux_tva_date` déjà corrigé (`a9a40544b`) et issues peu coûteuses ; test liant
  `form_boxes()` et `CHIFFRES_COUVERTS` ; littéraux 200 des auto-tests d'extracteur admis. Registre : C-6-5, Q-6-1,
  annotation de C-6-3 et C-6-4. Rapport hors dépôt (`81-6-validate-p1.md`). Une passe P2 est requise (MEDIUM rendus).
- 2026-12-05 — **Validation P2** (passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW**, tous
  remédiés dans la fiche. MEDIUM : (M1) `i18n-keys.test.ts` porte la liste attendue de la famille `vat-codes-box-`
  avec `'200'` (`:1573-1575`, commentaires `:1484` et `:1511` sur la branche 81-1b), absente de l'AC-2 : le retrait du
  200 faisait rougir la garde — inventaire de la remédiation P1-M2 incomplet ; (M2) motif du hors-périmètre du point 3
  (remédiation P1-M1) : « treize fichiers que l'epic ne touche pas » faux — onze fichiers, dont `routes/vat.rs`, que
  l'epic modifie (81-2a, sans toucher ses trois sites), et « 22 `commit tx` » comptait les quatre copies (18 hors
  copies, dix fichiers) : existant, AC-11 point 9 et C-6-3 recomptés ; (M3) AC-9 (« `vat_codes_e2e` sans
  modification de test ») contredisait l'AC-1 (cas neufs dans ce fichier) : précisé. LOW : lignes de présentation de G31 et
  G32 (`textes_coherents.rs:36-37`) et en-têtes `vat-codes.rules.ts:10-12`, `:75-76` ; `toHaveLength(15)` du test des
  tables ; import `VatMethod` de `vat-settings-labels.ts` devenu inutile et tests de `methodLabel` à déplacer ; importer
  `begin`/`commit` (non le module `tx`, homonyme de la variable locale) ; aucun test ne lit le libellé pluriel ; notes
  de version qui annonçaient un « retrait » sur des écrans neufs ; fichiers communs non déclarés au kickoff ; Q-6-1
  tranchée par l'orchestrateur (proposition suivie, § 3.1). Les MEDIUM M1 et M2 viennent des remédiations de la P1 ; M3
  est un défaut d'origine. Registre : C-6-3 annotée, Q-6-1 tranchée. Rapport hors dépôt (`81-6-validate-p2.md`).
  Une passe P3 est requise (MEDIUM rendus).
- 2026-12-05 — **Validation P3** (passe complète, contexte frais ; remédiations de la P2 relues au code de l'epic et de
  la branche de 81-1b, `e8112f621`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**, tous remédiés dans la fiche. MEDIUM :
  (M1) point 4 et AC-10 nommaient une occurrence « depuis la release de l'Epic TVA-1 » au manuel
  (`securite.tex:70`, 81-1b) qui n'existe pas : la ligne dit « depuis la version qui les introduit » et « livrée avec
  la version qui les introduit » — défaut venu de la remédiation P1-M4 (déjà faux à sa date, 81-1b étant à
  `e8112f621` depuis 08:58) ; existant, AC-10, AC-11 point 7, Dev Notes et C-6-4 (annotée, ici et au registre)
  corrigés. Les remédiations de la P2 (liste `vat-codes-box-` de `i18n-keys.test.ts:1573-1575`, décomptes 29/25 et
  22/18 en onze et dix fichiers, AC-9) sont justes au code. LOW : divergence des libellés de méthode aussi sur la TDFN
  en allemand, italien et anglais (existant, AC-7, C-6-2) ; en-tête `vat-codes-labels.ts:5-8` et commentaires de
  `i18n-keys.test.ts` (`:1480-1486`, `:1508-1511`, `:1737`) qui nomment la famille des méthodes (AC-6) ; commentaire
  `VatCodeDialog.test.ts:142` (AC-2) ; la limite de l'AC-4 (code de 200 posé par l'API) n'a pas de test, ce qui
  est admis (comportement par construction de `valider_code`, aucune installation n'en porte) — non remédié.
  Rapport hors dépôt (`81-6-validate-p3.md`). Une passe P4 est requise (MEDIUM rendu).
- 2026-12-05 — **Validation P4** (passe complète, contexte frais ; remédiations de la P3 relues au code de l'epic et de
  la branche de 81-1b, `e8112f621`, et aux fichiers de `docs/` des branches de 81-4a et de 81-5) : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 4 LOW**, tous remédiés dans la fiche. Les remédiations de la P3 sont justes au code : aucune
  occurrence « Epic TVA-1 » au manuel (`securite.tex:70` dit « la version qui les introduit », deux fois), libellés de
  méthode divergents en quatre langues (`messages.ftl` de l'epic et de 81-1b), lignes de `i18n-keys.test.ts`
  (`:1484`, `:1511`, `:1572-1575`, `:1659`, `:1737`, `:1758`), de `vat-codes-labels.ts` (`:5-8`, `:13-15`, `:66-69`) et de
  `VatCodeDialog.test.ts` (`:142`, `:255-258`) ; décomptes 29/25 et 22/18 `begin tx`/`commit tx` en onze et dix fichiers
  recomptés au `grep -rnF` ; aucune garde de `src/routes/` ne s'oppose à un module `tx.rs`. LOW : (L1) `AppError` ne
  dérive pas `PartialEq` : le test de `routes/tx.rs` (AC-8) lit la variante par `matches!` ; (L2) imports de
  `VAT_CODE_METHOD_LABELS` et `methodLabel` des tests (`i18n-keys.test.ts:31`, `vat-codes-labels.test.ts:18`, `:21`)
  absents de l'AC-6 ; (L3) le repli français de la table partagée n'était pas dit : l'ancien repli `Taux forfaitaires`
  (`vat-codes-labels.ts:36`) aurait été recopié (AC-7) ; (L4) trois choix de structure (constante supprimée, table
  partagée, G32 par fichier) sans entrée au registre : C-6-6. Registre : C-6-6. Rapport hors dépôt
  (`81-6-validate-p4.md`). Aucun MEDIUM rendu : la boucle peut se clore sur cette passe (§ *Review Iteration Rule*,
  aucune remédiation ne touche la production).
