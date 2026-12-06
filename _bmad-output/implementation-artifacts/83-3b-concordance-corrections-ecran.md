# Story 83-3b — Concordance et corrections à l'écran

Status: drafted

<!-- Fiche écrite le 2026-12-06, en autonomie, sur `epic/tva-3-xml`, par regroupement de deux filles d'écran non
validées : `83-3b-concordance-ecran.md` (fille de 83-3, 9 AC) et `83-4b-corrections-impot-prealable-ecran-pdf.md`
(fille de 83-4, 7 AC), retirées du dépôt par le même commit. Motif (C-0-7) : l'epic tient en dix stories au plus,
et les deux filles touchent les mêmes fichiers (vue du décompte de 83-2b, catalogues, section du manuel). Chaque AC
porte entre parenthèses son origine ; rien n'est retiré hors des doublons nommés au § « Ce qui a été fusionné ».
Les noms des fichiers d'écran et de PDF de 83-2 (filles 83-2a, 83-2b) ne sont pas encore au code : l'étape 0 les
relit. Validation à lancer. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui prépare son décompte dans Kesh**,
je veux **voir, à l'écran du décompte de la période, la concordance avec mes comptes de TVA et la liste des écritures
qui l'expliquent, chacune avec un lien vers l'écriture ; et, à l'écran comme au PDF du formulaire, le motif de chaque
correction de l'impôt préalable et, code par code, la part non déductible attendue, avec les avertissements qui s'y
rapportent**,
afin de **corriger ou recoder ce qui manque, justifier mes corrections et repérer une déduction excessive avant de
déposer**, sans chercher l'écart à la main (#392, #393).

- Epic **83**, partie écran des stories **3.3** (concordance) et **3.4** (corrections, part déductible) de la
  conception. Fiches mères : `83-3-concordance.md` et `83-4-corrections-impot-prealable.md` (`split`) ; serveur :
  `83-3a-concordance-serveur.md` et `83-4a-corrections-impot-prealable-serveur.md`.
- **Issues** : commits `refs #392 #393` ; la PR de l'epic porte `closes #392` (fermé par 83-3a et cette story) et
  **`refs #393`** seulement (fermeture partielle, fiche 83-4).
- **Aucune migration**, aucune route neuve. Code Rust touché : le seul rendu du PDF du formulaire (`kesh-report`) et
  le remplissage de ses libellés (`kesh-api`), pour les deux sections neuves de l'AC-10.

## Ce qui a été fusionné (origine des AC)

| AC de 83-3b | Origine | AC de 83-3b | Origine |
|---|---|---|---|
| AC-1 | 83-3b (concordance) AC-1 | AC-9 | 83-4b AC-3 (affichage ; catalogue → AC-12) |
| AC-2 | 83-3b AC-2 | AC-10 | 83-4b AC-4 |
| AC-3 | 83-3b AC-3 | AC-11 | 83-4b AC-5 |
| AC-4 | 83-3b AC-4 | AC-12 | 83-3b AC-7 et la partie catalogue de 83-4b AC-3 |
| AC-5 | 83-3b AC-5 | AC-13 | 83-3b AC-8 et la partie E2E de 83-4b AC-7 |
| AC-6 | 83-3b AC-6 | AC-14 | 83-3b AC-9 (manuel) et 83-4b AC-6 |
| AC-7 | 83-4b AC-1 | AC-15 | 83-3b AC-9 (captures) et la partie recette de 83-4b AC-7 |
| AC-8 | 83-4b AC-2 | | |

**Doublons retirés** (rien d'autre) : les deux recomptes de `sitesTotal` et les deux exigences « quatre locales, lint
de propriété vert » (un seul bloc de catalogue, AC-12) ; les deux paragraphes « seul le `.tex` change » et les deux
renvois au manuel (AC-14) ; les deux recettes visuelles (une seule série de captures, AC-15) ; les deux étapes 0 et
les deux tâches de gates (T0, T8). **Contradiction levée** : 83-3b (concordance) n'exigeait aucune nextest (aucun
Rust), 83-4b une nextest complète si le PDF touche une crate Rust ; le PDF de l'AC-10 vit dans `kesh-report` (fiche
83-2a, AC-4) : la nextest complète s'impose à la story entière (T8). **Préfixe des clés** : `vat-concordance-*` de
83-3b est remplacé par `vat-form-concordance-*` (C-3b-3, règle de propriété des clés du dossier `vat-form/`).

## Critères d'acceptation

### La concordance (section de l'écran du décompte)

**AC-1 (83-3b AC-1) — La section et son seul point de contact avec 83-2 (C-3-1).** Un composant neuf
`VatConcordanceSection.svelte` (nom au choix du développement, **un** composant), placé dans le dossier de
fonctionnalité que 83-2b crée pour l'écran du décompte (`frontend/src/lib/features/vat-form/`, fiche mère 83-2,
« Dossier de l'écran »), avec son client d'API (`GET /api/v1/vat-periods/{year}/{period}/concordance`) et ses types
(`ConcordanceTva` de 83-3a AC-9, champs recopiés tels quels) dans des fichiers **à lui**. Pour la concordance, le seul
fichier de 83-2b modifié est la page (ou la vue) du décompte : **un import et une balise**, sous le formulaire, à
l'endroit du commentaire repère que 83-2b y laisse, avec `year` et `period` en propriétés. Le Dev Agent Record cite
le diff de ce fichier (deux lignes). *(Les AC-7 à AC-9, eux, modifient le détail par chiffre et la liste des
avertissements de 83-2b : voir « Fichiers de 83-2 touchés », Dev Notes.)*

**AC-2 (83-3b AC-2) — Le chargement.** La section charge la concordance **après** que le formulaire de la même
période s'est affiché, et la recharge quand la période change (aucune requête pour une période que le formulaire
refuse : un `409 VAT_FORM_UNAVAILABLE` est montré par 83-2b, la section ne s'affiche pas). Pendant le chargement, un
état « chargement » ; une erreur réseau ou `500` → message d'erreur de la section seule (le formulaire reste lisible).

**AC-3 (83-3b AC-3) — Le résumé.** Un tableau à deux lignes (*TVA due*, *Impôt préalable*) et trois colonnes
(*Formulaire*, *Comptes de TVA*, *Différence*), montants au format suisse (helpers de montant du dépôt) ; sous lui,
le statut :
- `balanced` → « Les comptes de TVA concordent avec le formulaire. » ;
- `amount_deviations_only` → « Les comptes concordent ; certaines TVA s'écartent de base × taux (à vérifier). » ;
- `discrepancies` → « N écritures expliquent la différence. » (pluriel par la règle i18n du dépôt).
Si la période est `provisional`, la mention « provisoire » de 83-2b vaut aussi pour la section (aucune mention en
double). Les comptes lus (`ledger.accounts`) se listent en une ligne (numéro et nom, lien vers le grand livre du
compte sur la période, composant existant `AccountLink` / `LedgerIconLink`, `frontend/src/lib/features/reports/`).

**AC-4 (83-3b AC-4) — La liste des écarts.** Une table : date, numéro d'écriture (lien vers l'écriture,
`EntryLink.svelte`, `lib/shared/navigation/`, patron des liens d'écriture des rapports), journal, libellé, compte,
code (vide si sans code), débit, crédit, **effet sur la TVA due**, **effet sur l'impôt préalable**, et le **genre** en
clair. Un libellé par genre (`UNCODED_LINE_ON_VAT_ACCOUNT`, `CODED_LINE_NOT_COUNTED`, `TAX_LINE_OFF_VAT_ACCOUNT`,
`TAX_LINE_ON_OTHER_SIDE`, `TAX_AMOUNT_DEVIATION`) et par motif (`foreign_code`, `deferred_role`, `base_role`,
`form_warning` — ce dernier affiche le libellé de l'avertissement du formulaire que 83-2b traduit déjà, sans doublon
de clé) ; un écart base × taux affiche « attendu X, trouvé Y ». Pied de table : la somme des effets, égale à la
différence du résumé (le test Vitest le vérifie sur une réponse simulée). Un genre ou un motif inconnu (réponse d'un
serveur plus récent) s'affiche par son code brut, sans planter (test).

**AC-5 (83-3b AC-5) — Les comptes désignés.** Si `designatedAccountMismatches` n'est pas vide, un avis : « Le compte
désigné pour la TVA due (n°…) n'est pas le compte de rôle TVA due (n°…) : la TVA des factures y est passée hors de
la concordance. » avec un lien vers *Paramètres → Facturation* (ou l'écran qui règle les comptes désignés, relu au
code).

**AC-6 (83-3b AC-6) — La phrase sur les documents non codés (Q-3-4).** Si au moins un écart
`UNCODED_LINE_ON_VAT_ACCOUNT` existe, une phrase d'aide sous la liste : « La TVA des factures et des avoirs n'est pas
encore codée : recodez ces écritures pour qu'elles entrent au formulaire. » avec un lien vers l'écran de recodage de
l'Epic 82 **s'il existe dans la branche** à l'intégration (sinon, sans lien ; à relire à l'intégration des Epics 81 à
83).

### Les corrections de l'impôt préalable et la part déductible (écran du formulaire)

**AC-7 (83-4b AC-1) — Le motif au détail des chiffres 410, 415, 420.** Au détail d'un chiffre de correction (le
détail par chiffre de 83-2b), chaque écriture contributive se lit avec sa date, son numéro, son code, son **motif**
(`reason` de `corrections`, 83-4a AC-1) et son montant ; la somme affichée égale le chiffre. Le motif s'affiche en
entier (retour à la ligne, pas de troncature silencieuse, C-4-12). Test Vitest : un formulaire de fixture à deux
corrections 415 et une 410 rend trois lignes avec leurs motifs ; une période sans correction n'affiche pas de détail
vide.

**AC-8 (83-4b AC-2) — La section « Part non déductible (information) ».** Sous les chiffres de l'impôt préalable,
une section, présente **seulement** si `nonDeductible` n'est pas vide (C-4-11), en tableau : code, taux, part
déductible (%), base, TVA attendue, part déductible attendue, part non déductible attendue, impôt préalable déduit.
Une phrase dit qu'il s'agit d'une information **sans effet sur les chiffres du décompte**. Un taux inconnu
(`rate: null`) s'affiche « taux inconnu à la date », sans montants attendus (C-4-9). Montants au format suisse
(helpers de formatage existants du frontend, aucun nouveau). Un total d'affichage de la section est permis (Q-4-5 :
le serveur n'en rend pas). Test Vitest : section absente quand la liste est vide ; présente avec deux codes ; taux
inconnu.

**AC-9 (83-4b AC-3, affichage) — Les deux avertissements.** `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` (« L'impôt préalable
déduit ({found}) dépasse la part déductible attendue ({expected}) : la part non déductible n'a peut-être pas été
portée à la charge ») et `VAT_FORM_CORRECTION_NEGATIVE` (« Le chiffre {box} est négatif pour la période »)
s'affichent dans la liste des avertissements de 83-2b, comme **non bloquants** (C-4-10), avec un lien vers
l'écriture de `lineId` (le lien d'écriture de 83-2b). Leurs messages : AC-12. *(Si 83-4a les a déjà ajoutés au
catalogue — sa tâche T6 —, cette story les réemploie et n'ajoute que leur affichage.)*

### Le PDF et le CSV du formulaire

**AC-10 (83-4b AC-4) — Le PDF.** Le PDF du formulaire de 83-2a (`render_vat_form_pdf`, `kesh-report`) porte, après
les chiffres : (a) une section « Corrections de l'impôt préalable » (date, numéro, code, motif, montant, par chiffre)
quand `corrections` n'est pas vide ; (b) la section « Part non déductible (information) » de l'AC-8 quand
`nonDeductible` n'est pas vide (C-4-11) ; (c) les deux avertissements dans le bloc des avertissements du PDF de 83-2a.
Libellés par le mécanisme de libellés du PDF de 83-2a (`VatFormPdfLabels`, rempli par `kesh-api` depuis
`kesh-i18n` dans la langue de la société ; aucune chaîne en dur hors de lui). Un motif long passe à la ligne sans
déborder de la colonne (patron de retour à la ligne du PDF de 83-2a, C-4-12). Tests : rendu du PDF d'un formulaire de
fixture, texte extrait contenant les motifs et les montants (patron des tests de PDF de `kesh-report`, `lopdf`) ;
formulaire sans correction ni part non déductible : aucune des deux sections.

**AC-11 (83-4b AC-5) — Le CSV.** Rien à ajouter : le CSV des lignes comptées de 83-2a porte déjà le libellé de
l'écriture de chaque ligne contributive au 410, 415, 420. Un test le vérifie sur une ligne de correction (le motif
s'y lit).

### Libellés, tests, manuel, recette

**AC-12 (83-3b AC-7 ; 83-4b AC-3, catalogue) — Libellés, quatre locales.** Toutes les clés neuves dans **un bloc**
`# Story 83-3b` des quatre catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), préfixées
`vat-form-` (C-3b-3) : `vat-form-concordance-*` (section, genres, motifs, statuts, avis, phrase d'aide),
`vat-form-corrections-*`, `vat-form-non-deductible-*`, et les deux messages
`vat-form-warning-VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` / `…_CORRECTION_NEGATIVE` (forme exacte : celle des clés
d'avertissement de 83-2a, relue à l'étape 0 ; omis si 83-4a les a posés). Repli français dans les composants
(`i18nMsg(clé, repli)`, `$lib/shared/utils/i18n.svelte`) ; les libellés du PDF lisent **les mêmes clés** (fiche
mère 83-2, C-2-13). `npm run lint-i18n-ownership` vert ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
(4447 à la tête des fiches d'origine) **recompté depuis la source** après fusion, et non additionné ; garde G33 de
`textes_coherents.rs` verte si 83-2a/83-2b la font porter sur les clés d'avertissement.

**AC-13 (83-3b AC-8 ; 83-4b AC-7, E2E) — Tests.**
- Vitest de la section de concordance : les trois statuts ; liste vide ; chaque genre et chaque motif (libellé) ;
  genre inconnu ; pied = différence ; avis des comptes désignés ; phrase des documents non codés ; erreur de
  chargement ; pas de requête quand le formulaire est refusé ; liens d'écriture et de compte.
- Vitest du client d'API de la concordance (URL, `year`, `period`).
- Vitest des AC-7 à AC-9 (listés à chaque AC).
- Tests `kesh-report` du PDF (AC-10) et test du CSV (AC-11).
- **E2E Playwright**, données créées par l'API dans la spec (aucun seed nouveau) :
  - spec neuve `frontend/tests/e2e/vat-concordance.spec.ts` : une année réglée, une facture validée (TVA sans code)
    et une écriture codée dans la période → la section montre un écart « TVA sans code » sur la ligne de la facture,
    le pied égale la différence, le lien ouvre l'écriture ; une période sans écart → « concordent » ;
  - spec neuve, ou cas ajouté à celle de l'écran de 83-2b : une écriture de correction 415 et un achat à 50 % non
    scindé passés par l'API → l'écran du formulaire montre le motif au détail du 415, la section part non
    déductible et l'avertissement `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`.

**AC-14 (83-3b AC-9 ; 83-4b AC-6) — Manuel utilisateur.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
section `\label{sec:decompte-tva}` (`:521` à la tête des fiches d'origine, réécrite par 83-2b) :
- une sous-section « Concordance » — ce que l'on compare, les cinq genres d'écart en une phrase chacun, l'invariant
  (la différence est la somme des écarts), la phrase sur les documents non codés, et ce que la concordance ne lit pas
  (comptes différés, TVA étrangère) ;
- un paragraphe « Corrections de l'impôt préalable » (codes de correction 410, 415, 420 ; le motif est le libellé de
  l'écriture ; un exemple de part privée) et un paragraphe « Part non déductible » (information, renvoi à la saisie
  scindée, `ecritures-comptables.tex:121-127`, et aux deux avertissements) ; limites écrites : factures fournisseur
  (documents codés), corrections non calculées par Kesh ;
- une capture de la section part non déductible (thème clair, `docs/manual/fr/screenshots/`).
**Seul le `.tex` change** (aucun PDF de manuel commité ; PDF à la release). Gardes de textes vertes
(`textes_coherents.rs` : aucun nom de tiers, aucune règle propre à un utilisateur). Le prompt de revue nomme le
manuel et exige le contrôle du `.tex` contre le code (règle de `CLAUDE.md`).

**AC-15 (83-3b AC-9 ; 83-4b AC-7, recette) — Recette visuelle.** Captures d'écran (thème clair, base de
démonstration) de chaque état touché : les trois statuts de la concordance, l'avis des comptes désignés, la phrase
des documents non codés ; le détail d'un chiffre de correction ; la section part non déductible ; les deux
avertissements ; le PDF (sections corrections et part non déductible). Rangées sous `kesh-gate-logs/`, jointes au
Dev Agent Record et au prompt de revue.

## Tâches

- [ ] T0 — Étape 0 : relire au code l'écran de 83-2b (dossier, vue, commentaire repère, détail par chiffre, liste
  des avertissements, format des montants, liens d'écriture), le PDF et le CSV de 83-2a (`render_vat_form_pdf`,
  `VatFormPdfLabels`, retour à la ligne, forme des clés d'avertissement), la réponse réelle de 83-3a (un appel e2e)
  et les champs de 83-4a (`corrections`, `nonDeductible`, avertissements) ; écrire au Change Log les noms retenus et
  tout écart.
- [ ] T1 — Types et clients d'API : `ConcordanceTva` et son client (AC-1) ; types du formulaire de 83-2b complétés
  de `corrections`, `nonDeductible` et des champs optionnels des avertissements (`expected`, `found`, `box`).
- [ ] T2 — Section de concordance (AC-2 à AC-6), montage dans la vue de 83-2b (deux lignes).
- [ ] T3 — Écran du formulaire : détail des 410/415/420 (AC-7), section part non déductible (AC-8), avertissements
  (AC-9).
- [ ] T4 — Catalogues i18n ×4, un bloc, `sitesTotal` recompté (AC-12).
- [ ] T5 — PDF (AC-10, `kesh-report` et libellés dans `kesh-api`) et test du CSV (AC-11).
- [ ] T6 — Vitest et E2E (AC-13).
- [ ] T7 — Manuel et captures (AC-14, AC-15).
- [ ] T8 — Gates : nextest complète (le PDF touche `kesh-report` et `kesh-api`), `front.sh` (check,
  lint-i18n-ownership, test:unit, build), E2E partiel (specs neuves et specs de l'écran du décompte de 83-2b).

## Dev Notes

- **Contrats** : `ConcordanceTva` de 83-3a (AC-9) ; les listes fermées (genres, motifs, statuts) sont recopiées en
  types TypeScript **avec** un repli pour une valeur inconnue (AC-4). `FormulaireTva.corrections`, `nonDeductible` et
  les deux avertissements de 83-4a.
- **Ce que l'écran ne fait pas** : il ne recalcule rien ; il affiche `corrections` et `nonDeductible` tels que le
  serveur les rend (aucune somme de contrôle recalculée côté client, hors total d'affichage de la section part non
  déductible si le développement en met un — Q-4-5).
- **Saisie** : inchangée ; la scission existe depuis 81-5a (`taxLineOffer`, `vat-lines.ts:435`) et le manuel la
  décrit (`ecritures-comptables.tex:121-127`). Les acquisitions partiellement déductibles ne sont pas scindées à la
  saisie (limite de la mère 83-4, Q-4-4).
- **Écran existant** : `frontend/src/lib/features/reports/VatReportView.svelte` (l'ancien rapport, avec son bloc
  « Écart de réconciliation », `:52-55`) est retiré par 83-6 (partie A — ex-83-2c) ; ne rien y ajouter.
- **Composants réemployables** : `AccountLink.svelte`, `LedgerIconLink.svelte`, `ReportPeriodHeading.svelte`
  (`frontend/src/lib/features/reports/`) ; `EntryLink.svelte` (`lib/shared/navigation/`) ; `i18nMsg`
  (`$lib/shared/utils/i18n.svelte`). Un composant d'un autre dossier n'emporte pas ses clés : la section n'utilise que
  des clés `vat-form-*` ou globales (lint de propriété).
- **Fichiers de 83-2 touchés** : pour la concordance, la seule vue du décompte (deux lignes, C-3-1) ; pour les
  corrections, le composant du détail par chiffre, la liste des avertissements et les types du formulaire de 83-2b,
  et le rendu PDF de 83-2a (`kesh-report`) avec le remplissage de `VatFormPdfLabels` (`kesh-api`). Chaque fichier de
  83-2 modifié est cité au Dev Agent Record avec son diff.
- **Recouvrement** : catalogues i18n et manuel partagés par blocs (règle des fichiers communs de `CLAUDE.md`) ; la
  section du manuel est relue à l'intégration avec l'Epic 82.
- **Recette visuelle** obligatoire (contrôles visibles neufs) : AC-15.

### Splitting préventif

Modules : paquet npm `frontend`, `kesh-i18n` (catalogues), `docs/manual/fr`, `kesh-report` (rendu du PDF) et
`kesh-api` (remplissage des libellés du PDF, au plus quelques lignes) — **cinq**, au seuil de la règle, non au-delà.
Pas de découpage (le regroupement est la décision C-0-7). Si l'étape 0 montre que les libellés du PDF se remplissent
sans toucher `kesh-api` (liste de clés lue par `kesh-report`), le compte tombe à quatre.

### Choix propres à la story (à reporter au registre par union ; numéros d'origine gardés)

- **C-3b-1** (83-3b d'origine) — La section se charge après le formulaire, par sa propre requête (la concordance est
  un second rapport tracé) ; alternative : un seul appel qui rend les deux (contrat plus lourd, trace confondue).
  Réversible.
- **C-3b-2** (83-3b d'origine) — Les écarts ne se regroupent pas par document à l'écran (Q-3-4) : une ligne par ligne
  d'écriture, comme la route. Réversible : un regroupement d'affichage.
- **C-3b-3** (regroupement) — Les clés neuves sont préfixées `vat-form-` (`vat-form-concordance-*`, et non
  `vat-concordance-*` comme l'écrivait 83-3b d'origine) : le composant vit dans `lib/features/vat-form/`, dont la
  règle de `frontend/scripts/lint-i18n-ownership.js` (`keyBelongsToFeature`, dossier à tiret) n'admet que les clés
  `vat-form-*`. Alternative : un dossier `vat-concordance/` à part (deux dossiers pour un écran). Réversible.
- **C-4-11** (83-4b d'origine) — La section part non déductible ne s'affiche que si elle a du contenu, au PDF comme à
  l'écran : un formulaire sans code partiellement déductible ne change pas d'aspect.
- **C-4-12** (83-4b d'origine) — Le motif s'affiche en entier, à la ligne, jamais tronqué (une correction se justifie
  par son texte).

S'appliquent aussi : C-3-1 à C-3-11 et Q-3-1 à Q-3-4 (mère 83-3), C-4-1 à C-4-6 et Q-4-1 à Q-4-4 (mère 83-4), C-4-7
à C-4-10 et Q-4-5 (83-4a), C-0-7 (regroupement).

## Dépendances

| Story | Ce que la fiche en attend | État |
|---|---|---|
| **83-2** (83-2a, 83-2b) | 83-2b : l'écran du décompte dans `lib/features/vat-form/` (vue d'une période, `year` et `period` connus, commentaire repère pour la section), la mention « provisoire », la liste des avertissements traduits avec lien vers l'écriture, le détail par chiffre ; **aucune** section de concordance (C-3-1). 83-2a : `render_vat_form_pdf` et `VatFormPdfLabels` (mécanisme de libellés, bloc des avertissements, retour à la ligne des textes longs), le CSV des lignes comptées avec le libellé de l'écriture. 83-6 (partie A, ex-83-2c) : le retrait de `VatReportView.svelte` et de son bloc de réconciliation ; la section du manuel réécrite (83-2b). | fiches 83-2a (drafted), 83-2b, 83-6 (ex-83-2c) en écriture |
| **83-3a** | la route `…/concordance` et `ConcordanceTva` (AC-9 de 83-3a), listes fermées de genres, motifs et statuts, `designatedAccountMismatches` | drafted |
| **83-4a** | `FormulaireTva.corrections` (`box`, `entryId`, `entryNumber`, `entryDate`, `vatCodeId`, `vatCode`, `reason`, `amount`), `nonDeductible` (champs de son AC-3, attendus `null` si taux inconnu), avertissements `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` (`lineId`, `expected`, `found`) et `VAT_FORM_CORRECTION_NEGATIVE` (`box`, `lineId`), `blocking: false` ; les messages au catalogue s'il les y a posés (T6 de 83-4a) | drafted |
| 83-1 | les refus `409 VAT_FORM_UNAVAILABLE` (affichés par 83-2b) | en validation |
| 81-5a | scission à la saisie, paragraphe du manuel | done, fusionnée |
| Epic 82 | l'écran de recodage (lien facultatif de l'AC-6) | en développement, epic parallèle |

## Notes de version

- **Ajouté** — L'écran du décompte de TVA montre la **concordance** de la période : le formulaire en regard des comptes
  de TVA due et d'impôt préalable, et la liste des écritures qui expliquent la différence, avec un lien vers chacune
  (#392).
- **Ajouté** — L'écran et le PDF du décompte de TVA montrent le motif de chaque correction de l'impôt préalable
  (410, 415, 420) et, pour les codes d'achat partiellement déductibles, la part non déductible attendue et l'impôt
  préalable déduit, avec leurs avertissements (#393, en partie).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) par regroupement de `83-3b-concordance-ecran.md` (9 AC, C-3b-1, C-3b-2) et
  `83-4b-corrections-impot-prealable-ecran-pdf.md` (7 AC, C-4-11, C-4-12), retirées du dépôt (C-0-7 : borne de dix
  stories, fichiers communs) : 15 AC (répartition au § « Ce qui a été fusionné »), choix neuf C-3b-3 (préfixe des
  clés) ; cinq modules, au seuil.
