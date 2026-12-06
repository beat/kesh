# Epic 83 — Le décompte tiré du grand livre, et son XML

*Ébauche du 2026-12-03 (la crate `kesh-vat` seule) ; kickoff complet le 2026-12-06, après la fin de l'Epic 81.*
Numéro **attribué par le mainteneur le 2026-12-04** : Epic 83 (ex-TVA-3). Les clés provisoires `tva3-N` des fiches et
des commits valent `83-N` ; les noms de branches restent (`epic/tva-3-xml`, `story/tva3-…`), comme les renvois
« fiche tva3-5a » des commentaires de la crate `kesh-vat`. Branche `epic/tva-3-xml`, partie de `main` à `fb291efc2`
(v0.23.0) ; l'Epic 81 (`epic/tva-1-codes`, `ready-for-release`, tête `5361f1dd4`) y est fusionné le 2026-12-06. L'epic
n'entre dans `main` que terminé.

**Source** : la conception finale de la TVA opposable (document de conception hors dépôt, § 0, § 3, § 4, § 5, § 9.2,
§ 12 section *TVA-3*, et son addendum du 2026-12-05 : codes lisibles, chiffres datés, juridiction), une note sur la TVA
étrangère (§ 5.2, lignes TVA-3.1, 3.3 et 3.5 ; § 7, plusieurs juridictions sur une opération) et la liste arrêtée des
codes suisses. Les fiches recopient ce qu'elles en retiennent : elles font foi pour le développement.

**Type de release** : `b` — **aucune migration**, mais une **rupture du contrat de l'API** : l'ancien rapport de TVA
`GET /api/v1/reports/vat` et son export sont remplacés par les routes du décompte sous `/api/v1/` (décision du
mainteneur : pas de `/api/v2`, pas de période de dépréciation ; ⚠️ en tête des notes de version). **Les Epics 81, 82
et 83 sortent ensemble, en une release** (décision du mainteneur).

## Principes retenus de la conception

1. **Le décompte se reproduit depuis le grand livre** : chaque chiffre est une somme de lignes d'écriture codées,
   datées de la période (art. 70 al. 1 LTVA). Kesh ne lit plus ni le statut ni le type des documents (#390, #391).
2. **Le formulaire suisse ne lit que les codes de juridiction `CH`**, explicitement : une TVA étrangère ne gonfle
   jamais un chiffre suisse (note sur la TVA étrangère, TVA-3.1 ; test avec un code `DE` de fixture).
3. **Aucune hypothèse d'une seule ligne de TVA par base** : bases et impôts se somment chacun de leur côté (§ 7 de
   la note : une opération peut toucher plusieurs juridictions ; 81-4b scinde déjà une TVA en part déductible et
   non déductible).
4. **Les chiffres viennent de la table datée de l'Epic 81** (`vat_chiffres.rs`) et de `vat_codes.form_box` ; le
   chiffre 383 s'agrège comme le fait déjà `kesh-vat` (une seule ligne, avertissement si les taux diffèrent).
5. **La concordance compare au mouvement complet des comptes de TVA**, sans jointure aux documents (#392).
6. **Le réglage de l'année gouverne** : périodes depuis la périodicité de l'année (`vat_years`), méthode effective
   seule dans cet epic (TDFN et taux forfaitaires : Epic 86 ; mode reçu : Epic 87).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 83-1 — Formulaire effectif : calcul | périodes selon la périodicité de l'année ; chiffres du § 3.1 (méthode effective) depuis les lignes codées par date, filtre `CH` explicite, bases et impôts sommés séparément, chiffres datés, diminutions en 235 ; détail des lignes comptées par chiffre ; API `GET /api/v1/vat-periods/:year/:period/form` | closes #390, #391, #1605 | non | Epic 81 |
| 83-2 — Formulaire : écran, PDF et CSV | `split` le 2026-12-06 (C-2-1) : 83-2a (exports PDF et CSV, serveur), 83-2b (écran) ; la troisième fille, le retrait de l'ancien rapport, est réunie à 83-6 (C-0-8) | — | non | 83-1 |
| 83-3 — Concordance réelle | § 3.2 : impôt du formulaire contre le mouvement complet des comptes de TVA due et d'impôt préalable (rôles suisses seulement), écarts ligne à ligne ; `…/concordance` ; test `credit_note_excludes_vat_from_report` réécrit pour rougir sur l'ancien comportement | closes #392 | non | 83-1 |
| 83-4 — Corrections de l'impôt préalable et part déductible | codes `correction` 410, 415, 420 avec motif au formulaire ; part non déductible par code (`deductible_pct`) au formulaire, à la concordance et à la saisie | refs #393 | non | 83-1 |
| 83-5 — XML eCH-0217 2.0.0 | `split` le 2026-12-03 (C-0-1) : 83-5a et 83-5b | — | non | — |
| 83-5a — crate `kesh-vat` | **done** le 2026-12-03 : modèle eCH-0217, centimes entiers, contrôles TVA-0003 à TVA-0007, UID, une ligne 383, arrondi facultatif, faux écart 500/510, tests XSD ignorés | — | non | — |
| 83-5b — Route `…/xml` | remplit `kesh_vat::VatReturn` depuis le formulaire calculé (83-1, 83-4), types 1, 2 et 3, arrondi facultatif, avertissements traduits, test de forme en CI et validation XSD au gate local | — | non | 83-1, 83-4, 83-5a |
| 83-6 — Ancien rapport retiré, manuel et solde | partie A : `GET /api/v1/reports/vat` et son export retirés (`404`), onglet *Rapports* → *TVA* retiré, ⚠️ notes de version (ex-83-2c, C-0-8) ; partie B : chapitre « Décompte de TVA » du manuel utilisateur et d'administration achevé, `docs/api-external.md` complet des routes `…/vat-periods/…`, PDF régénérés non commités ; partie C : dette des stories de l'epic (plafond ci-dessous) ; notes de version assemblées | — | non | toutes les autres (83-1a à 83-5b) |

Ordre : 83-1, puis 83-2, 83-3, 83-4 (fiches validées en parallèle, développement l'un après l'autre : un seul
travail lourd sur la station), puis 83-5b, puis 83-6. Le découpage préventif s'applique dès la fiche ; l'epic reste
dans huit à dix stories (83-5a comprise). *(Annoté le 2026-12-06 : après les découpages, dix stories — 83-1a, 83-1b,
83-2a, 83-2b, 83-3a, 83-3b, 83-4a, 83-5a, 83-5b, 83-6 ; regroupements C-0-7 et C-0-8.)*

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic (LOW de revue hors périmètre, constats tracés pendant l'epic).
Le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune déclarée au kickoff : la liste des P3 et P4 des modules touchés n'a pas pu être relue (pas d'accès GitHub
pour ce travail). La story 83-6 peut en absorber si le mainteneur en donne la liste.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-report/src/{vat_report,pdf,csv,lib}.rs`, `tests/vat_report_*.rs` | 83-2, 83-3, 83-6 (retrait) | 54 (totaux de TVA) |
| `crates/kesh-api/src/routes/reports.rs`, `services/rapports.rs`, `lib.rs` (registres de routes) | 83-1, 83-2, 83-3, 83-5b, 83-6 (retrait) | 54, 82 (routes neuves) |
| calcul du formulaire (`kesh-core/src/accounting/…`), `kesh-db` (lecture des lignes codées) | 83-1, 83-3, 83-4 | 82 (lignes codées, recodage), 84 (dépôt figé) |
| `crates/kesh-vat` | 83-5b | 86 (TDFN) |
| `frontend/src/lib/features/reports/` (`VatReportView.svelte`), `frontend/src/routes/(app)/reports/` | 83-2, 83-6 (retrait) | 54, 55, 56 |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | 81, 82 : un bloc par story, compteur recompté |
| `docs/manual/fr/user-manual.tex` (chapitre TVA), `admin-manual.tex`, `docs/api-external.md` | toutes | 81, 82 ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

⚠️ **L'Epic 82** (`epic/82-saisie-recodage`, en développement) écrit des lignes codées (assistant, recodage,
prestataires) et touche le manuel de la TVA et ses écrans ; ses fiches parlent de l'ancien rapport « jusqu'à
TVA-3 ». À l'intégration des trois epics, relire ensemble le manuel, `api-external.md` et les écrans de rapport.

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* ⚠️ En tête : changement de contrat de l'API —
`GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export` remplacés par les routes du décompte
(`/api/v1/vat-periods/…`).

## Décisions du mainteneur

- 2026-12-04 : numéro (Epic 83) ; issues reprises par les epics TVA : #390, #391, #392 (et #525, #1198 ailleurs).
- 2026-12-06 : Epics 81, 82 et 83 dans une seule release ; ancienne route remplacée sous `/api/v1/`, ⚠️ en tête des
  notes ; #390, #391, #392 et #1605 fermées par l'Epic 83, #393 en partie ; licence des XSD toujours ouverte : test de
  forme en CI, validation XSD au gate local.

## Questions au mainteneur (ouvertes)

Celles de la conception (§ 13) qui touchent l'epic, et celles des fiches, reportées au registre
`_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md`.
