# Story 83-3b — La concordance réelle : section de l'écran du décompte

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 en
validation ; 83-2 sans fiche à cette date). Fille de 83-3 (`83-3-concordance.md`, `split`), qui porte les choix
C-3-1 à C-3-11 et les questions Q-3-1 à Q-3-4. Les noms de fichiers d'écran de 83-2 ne sont pas encore connus :
l'étape 0 les relit au code. Validation à lancer. -->

## Story

En tant qu'**assujetti à la TVA qui prépare son décompte dans Kesh**,
je veux **voir, sous le formulaire de la période, la concordance avec mes comptes de TVA et la liste des écritures
qui l'expliquent, chacune avec un lien vers l'écriture**,
afin de **corriger ou recoder ce qui manque avant de déposer**, sans chercher l'écart à la main (#392).

- Epic **83**, story **3.3** de la conception, partie écran. Fiche mère : `83-3-concordance.md` ; serveur :
  `83-3a-concordance-serveur.md`.
- **Issues** : commits `refs #392` ; la PR de l'epic porte `closes #392`.
- **Aucune migration**, aucun fichier Rust (les libellés vont aux catalogues `crates/kesh-i18n/locales/*/messages.ftl`,
  fichiers de données).

## Critères d'acceptation

**AC-1 — La section et son seul point de contact avec 83-2 (C-3-1).** Un composant neuf `VatConcordanceSection.svelte`
(nom au choix du développement, **un** composant), placé dans le dossier de fonctionnalité que 83-2 a créé pour
l'écran du décompte, avec son client d'API (`GET /api/v1/vat-periods/{year}/{period}/concordance`) et ses types
(`ConcordanceTva` de 83-3a AC-9, champs recopiés tels quels) dans des fichiers **à lui**. Le seul fichier de 83-2
modifié est la page (ou la vue) du décompte : **un import et une balise**, sous le formulaire, avec `year` et
`period` en propriétés. Le Dev Agent Record cite le diff de ce fichier (deux lignes).

**AC-2 — Le chargement.** La section charge la concordance **après** que le formulaire de la même période s'est
affiché, et la recharge quand la période change (aucune requête pour une période que le formulaire refuse : un
`409 VAT_FORM_UNAVAILABLE` est montré par 83-2, la section ne s'affiche pas). Pendant le chargement, un état
« chargement » ; une erreur réseau ou `500` → message d'erreur de la section seule (le formulaire reste lisible).

**AC-3 — Le résumé.** Un tableau à deux lignes (*TVA due*, *Impôt préalable*) et trois colonnes (*Formulaire*,
*Comptes de TVA*, *Différence*), montants au format suisse (helpers de montant du dépôt) ; sous lui, le statut :
- `balanced` → « Les comptes de TVA concordent avec le formulaire. » ;
- `amount_deviations_only` → « Les comptes concordent ; certaines TVA s'écartent de base × taux (à vérifier). » ;
- `discrepancies` → « N écritures expliquent la différence. » (pluriel par la règle i18n du dépôt).
Si la période est `provisional`, la mention « provisoire » de 83-2 vaut aussi pour la section (aucune mention en
double). Les comptes lus (`ledger.accounts`) se listent en une ligne (numéro et nom, lien vers le grand livre du compte
sur la période, composant existant `AccountLink` / `LedgerIconLink`, `frontend/src/lib/features/reports/`).

**AC-4 — La liste des écarts.** Une table : date, numéro d'écriture (lien vers l'écriture, patron des liens
d'écriture des rapports), journal, libellé, compte, code (vide si sans code), débit, crédit, **effet sur la TVA due**,
**effet sur l'impôt préalable**, et le **genre** en clair. Un libellé par genre (`UNCODED_LINE_ON_VAT_ACCOUNT`,
`CODED_LINE_NOT_COUNTED`, `TAX_LINE_OFF_VAT_ACCOUNT`, `TAX_LINE_ON_OTHER_SIDE`, `TAX_AMOUNT_DEVIATION`) et par motif
(`foreign_code`, `deferred_role`, `base_role`, `form_warning` — ce dernier affiche le libellé de l'avertissement du
formulaire que 83-2 traduit déjà, sans doublon de clé) ; un écart base × taux affiche « attendu X, trouvé Y ». Pied de
table : la somme des effets, égale à la différence du résumé (le test Vitest le vérifie sur une réponse simulée). Un
genre ou un motif inconnu (réponse d'un serveur plus récent) s'affiche par son code brut, sans planter (test).

**AC-5 — Les comptes désignés.** Si `designatedAccountMismatches` n'est pas vide, un avis : « Le compte désigné pour
la TVA due (n°…) n'est pas le compte de rôle TVA due (n°…) : la TVA des factures y est passée hors de la
concordance. » avec un lien vers *Paramètres → Facturation* (ou l'écran qui règle les comptes désignés, relu au code).

**AC-6 — La phrase sur les documents non codés (Q-3-4).** Si au moins un écart `UNCODED_LINE_ON_VAT_ACCOUNT` existe,
une phrase d'aide sous la liste : « La TVA des factures et des avoirs n'est pas encore codée : recodez ces écritures
pour qu'elles entrent au formulaire. » avec un lien vers l'écran de recodage de l'Epic 82 **s'il existe dans la
branche** à l'intégration (sinon, sans lien ; à relire à l'intégration des Epics 81 à 83).

**AC-7 — Libellés, quatre locales.** Toutes les clés neuves dans **un bloc** `vat-concordance-*` des quatre catalogues
(`fr-CH`, `de-CH`, `it-CH`, `en-CH`), avec repli français dans le composant (`i18nMsg(clé, repli)`, patron de
`VatReportView.svelte:27`) ; `npm run lint-i18n-ownership` vert ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1506`, 4447 à la tête de la fiche) **recompté depuis la source** et
non additionné.

**AC-8 — Tests.**
- Vitest du composant : les trois statuts ; liste vide ; chaque genre et chaque motif (libellé) ; genre inconnu ;
  pied = différence ; avis des comptes désignés ; phrase des documents non codés ; erreur de chargement ; pas de
  requête quand le formulaire est refusé ; liens d'écriture et de compte.
- Vitest du client d'API (URL, `year`, `period`).
- **E2E Playwright** neuf `frontend/tests/e2e/vat-concordance.spec.ts` : une année réglée, une facture validée (TVA
  sans code) et une écriture codée dans la période → la section montre un écart « TVA sans code » sur la ligne de la
  facture, le pied égale la différence, le lien ouvre l'écriture ; une période sans écart → « concordent ».
  Données créées par l'API dans la spec (aucun seed nouveau).

**AC-9 — Manuel utilisateur et captures.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
section `\label{sec:decompte-tva}` (`:521`, réécrite par 83-2) : une sous-section « Concordance » — ce que l'on
compare, les cinq genres d'écart en une phrase chacun, l'invariant (la différence est la somme des écarts), la phrase
sur les documents non codés, et ce que la concordance ne lit pas (comptes différés, TVA étrangère). **Seul le `.tex`
change** (PDF à la release). Captures d'écran (thème clair) des trois statuts, de l'avis des comptes désignés, sur une
base de démonstration, rangées sous `kesh-gate-logs/` et jointes au Dev Agent Record et au prompt de revue. Le prompt
de revue nomme le manuel (règle de `CLAUDE.md`).

## Tâches

- [ ] T0 — Étape 0 : relire au code l'écran de 83-2 (dossier, page, composants d'avertissement, format des montants,
  liens d'écriture) et la réponse réelle de 83-3a (un appel e2e) ; écrire au Change Log les noms retenus.
- [ ] T1 — Types et client d'API (AC-1).
- [ ] T2 — Composant (AC-2 à AC-6), montage dans la page de 83-2 (deux lignes).
- [ ] T3 — Catalogues i18n ×4, `sitesTotal` recompté (AC-7).
- [ ] T4 — Vitest et E2E (AC-8).
- [ ] T5 — Manuel et captures (AC-9).
- [ ] T6 — Gates : `front.sh` (check, lint-i18n-ownership, test:unit, build), E2E partiel (spec neuve et specs de
  l'écran du décompte de 83-2), aucune nextest exigée (aucun Rust ; la garde des clés i18n côté serveur, s'il en est
  une, se relance si les catalogues la touchent).

## Dev Notes

- **Contrat** : `ConcordanceTva` de 83-3a (AC-9) ; les listes fermées (genres, motifs, statuts) sont recopiées en
  types TypeScript **avec** un repli pour une valeur inconnue (AC-4).
- **Écran existant** : `frontend/src/lib/features/reports/VatReportView.svelte` (l'ancien rapport, avec son bloc
  « Écart de réconciliation », `:52-55`) est retiré par 83-2 ; ne rien y ajouter.
- **Composants réemployables** : `AccountLink.svelte`, `LedgerIconLink.svelte`, `ReportPeriodHeading.svelte`
  (`frontend/src/lib/features/reports/`) ; `i18nMsg` (`$lib/shared/utils/i18n.svelte`).
- **Recouvrement** : la page de 83-2 est le seul fichier partagé (C-3-1) ; les catalogues i18n se partagent par blocs
  (règle des fichiers communs de `CLAUDE.md`).
- **Recette visuelle** obligatoire (contrôle visible neuf) : captures de chaque état touché.

### Choix propres à 83-3b (à reporter au registre par union)

- **C-3b-1** — La section se charge après le formulaire, par sa propre requête (la concordance est un second rapport
  tracé) ; alternative : un seul appel qui rend les deux (contrat plus lourd, trace confondue). Réversible.
- **C-3b-2** — Les écarts ne se regroupent pas par document à l'écran (Q-3-4) : une ligne par ligne d'écriture, comme
  la route. Réversible : un regroupement d'affichage.

### Splitting préventif

Modules : paquet npm `frontend`, `kesh-i18n` (catalogues), `docs/manual/fr` — trois, sous le seuil.

## Dépendances

| Story | Ce que la fiche en attend | État |
|---|---|---|
| **83-3a** | la route `…/concordance` et `ConcordanceTva` (AC-9 de 83-3a), listes fermées de genres, motifs et statuts | drafted |
| **83-2** | l'écran du décompte (page ou vue d'une période, `year` et `period` connus), la mention « provisoire », la traduction des avertissements du formulaire ; **aucune** section de concordance (C-3-1) ; le retrait de `VatReportView.svelte` et de son bloc de réconciliation | backlog |
| 83-1 | les refus `409 VAT_FORM_UNAVAILABLE` (affichés par 83-2) | drafted |
| Epic 82 | l'écran de recodage (lien facultatif de l'AC-6) | en développement, epic parallèle |

## Notes de version

- **Ajouté** — L'écran du décompte de TVA montre la **concordance** de la période : le formulaire en regard des comptes
  de TVA due et d'impôt préalable, et la liste des écritures qui expliquent la différence, avec un lien vers chacune
  (#392).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 9 AC, choix C-3b-1 et C-3b-2 ; trois modules.
