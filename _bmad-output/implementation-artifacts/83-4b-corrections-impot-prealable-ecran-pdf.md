# Story 83-4b — Corrections de l'impôt préalable et part déductible : l'écran, le PDF et le manuel

Status: drafted

<!-- Fiche fille de 83-4 (`83-4-corrections-impot-prealable.md`, `split`), écrite par bmad-create-story le
2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e). L'écran, le PDF et le CSV du formulaire sont ceux
de 83-2, dont la fiche n'est pas encore écrite : cette story nomme ce qu'elle en attend (Dépendances) sans
présumer de ses noms de fichiers ; l'étape 0 du développement les relit au code. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui prépare son décompte**,
je veux **voir, à l'écran du formulaire et dans son PDF, le motif de chaque correction de l'impôt préalable et, code
par code, la part non déductible attendue, avec les avertissements qui s'y rapportent**,
afin de **pouvoir justifier mes corrections et repérer une déduction excessive avant de déposer**.

- Fille **écran et PDF** de 83-4 (mère : contexte, choix C-4-1 à C-4-6, questions, limites). Données : 83-4a.
- **Issue** : commits `refs #393` ; aucune fermeture.
- **Aucune migration**, aucune route neuve, aucun changement du serveur hors du PDF.

## Critères d'acceptation

**AC-1 — Le motif au détail des chiffres 410, 415, 420.** Au détail d'un chiffre de correction (le détail par
chiffre de 83-2), chaque écriture contributive se lit avec sa date, son numéro, son code, son **motif** (`reason`
de `corrections`, 83-4a AC-1) et son montant ; la somme affichée égale le chiffre. Le motif s'affiche en entier (retour
à la ligne, pas de troncature silencieuse). Test Vitest : un formulaire de fixture à deux corrections 415 et une 410
rend trois lignes avec leurs motifs ; une période sans correction n'affiche pas de détail vide.

**AC-2 — La section « Part non déductible (information) ».** Sous les chiffres de l'impôt préalable, une section,
présente **seulement** si `nonDeductible` n'est pas vide, en tableau : code, taux, part déductible (%), base, TVA
attendue, part déductible attendue, part non déductible attendue, impôt préalable déduit. Une phrase dit qu'il s'agit
d'une information **sans effet sur les chiffres du décompte**. Un taux inconnu (`rate: null`) s'affiche « taux
inconnu à la date », sans montants attendus. Montants au format suisse (helpers de formatage existants du
frontend, aucun nouveau). Test Vitest : section absente quand la liste est vide ; présente avec deux codes ; taux
inconnu.

**AC-3 — Les deux avertissements, traduits.** `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` (« L'impôt préalable déduit
({found}) dépasse la part déductible attendue ({expected}) : la part non déductible n'a peut-être pas été portée à
la charge ») et `VAT_FORM_CORRECTION_NEGATIVE` (« Le chiffre {box} est négatif pour la période ») s'affichent dans
la liste des avertissements de 83-2, comme **non bloquants**, avec un lien vers l'écriture de `lineId` (le lien
d'écriture de 83-2). Messages dans les **quatre locales** (fr, de, it, en), dans le bloc de l'Epic 83 du catalogue ;
`sitesTotal` de `i18n-keys.test.ts` recompté depuis la source ; lint de propriété i18n vert. *(Si 83-4a les a déjà
ajoutés au catalogue — sa tâche T6 —, cette story les réemploie et n'ajoute que leur affichage.)*

**AC-4 — Le PDF.** Le PDF du formulaire de 83-2 porte, après les chiffres : (a) une section « Corrections de
l'impôt préalable » (date, numéro, code, motif, montant, par chiffre) quand `corrections` n'est pas vide ; (b) la
section « Part non déductible (information) » de l'AC-2 quand `nonDeductible` n'est pas vide ; (c) les deux
avertissements dans la liste d'avertissements du PDF de 83-2. Libellés par le mécanisme de libellés du PDF de 83-2
(aucune chaîne en dur hors de lui). Un motif long passe à la ligne sans déborder de la colonne (patron de retour à la
ligne du PDF de 83-2). Tests : rendu du PDF d'un formulaire de fixture, texte extrait contenant les motifs et les
montants (patron des tests de PDF de `kesh-report`) ; formulaire sans correction ni part non déductible : aucune des
deux sections.

**AC-5 — Le CSV.** Rien à ajouter : le CSV des lignes comptées de 83-2 porte déjà la description de l'écriture de
chaque ligne contributive au 410, 415, 420. Un test le vérifie sur une ligne de correction (le motif s'y lit).

**AC-6 — Le manuel utilisateur.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, section du
décompte (`\label{sec:decompte-tva}`, `:521`, telle que 83-2 l'aura réécrite) : un paragraphe « Corrections de
l'impôt préalable » (codes de correction 410, 415, 420 ; le motif est le libellé de l'écriture ; un exemple de part
privée) et un paragraphe « Part non déductible » (information, renvoi à la saisie scindée,
`ecritures-comptables.tex:121-127`, et aux deux avertissements) ; une capture d'écran de la section (thème clair,
`docs/manual/fr/screenshots/`). **Seul le `.tex` change** : aucun PDF de manuel commité (consignes). Limites écrites
au manuel : factures fournisseur (documents codés), corrections non calculées par Kesh. Gardes de textes vertes
(`textes_coherents.rs` : aucun nom de tiers, aucune règle propre à un utilisateur).

**AC-7 — Recette visuelle et E2E.** Captures de chaque état touché (détail d'un chiffre de correction ; section
part non déductible ; les deux avertissements ; PDF), sur une base de démonstration, jointes au Dev Agent Record et
au prompt de la revue (hors dépôt, `kesh-gate-logs/`). Une spec Playwright (neuve, ou ajoutée à celle de l'écran de
83-2) : une écriture de correction 415 et un achat à 50 % non scindé passés par l'API, puis l'écran du formulaire
montre le motif au détail du 415, la section part non déductible et l'avertissement.

## Tâches

- [ ] T0 — Étape 0 : relire au code l'écran, le PDF et le CSV de 83-2, et les champs de 83-4a ; noter au Dev Agent
  Record les noms réels et tout écart.
- [ ] T1 — Types TypeScript du formulaire (ceux de 83-2) : `corrections`, `nonDeductible`, champs optionnels des
  avertissements (`expected`, `found`, `box`).
- [ ] T2 — Écran : détail des 410/415/420 (AC-1), section (AC-2), avertissements (AC-3) ; tests Vitest.
- [ ] T3 — Catalogues i18n (AC-3), recompte de `sitesTotal`.
- [ ] T4 — PDF (AC-4) et test du CSV (AC-5).
- [ ] T5 — Manuel (AC-6), capture.
- [ ] T6 — Spec Playwright et captures (AC-7).
- [ ] T7 — Gates : nextest complète si le PDF touche une crate Rust, gate frontend (front.sh), E2E partiel des specs
  touchées et neuves (e2e.sh).

## Dev Notes

- **Ce que l'écran ne fait pas** : il ne recalcule rien ; il affiche `corrections` et `nonDeductible` tels que le
  serveur les rend (aucune somme de contrôle recalculée côté client, hors total d'affichage de la section si le
  développement en met un — Q-4-5).
- **Saisie** : inchangée ; la scission existe depuis 81-5a (`taxLineOffer`, `vat-lines.ts:435`) et le manuel la
  décrit (`ecritures-comptables.tex:121-127`). Les acquisitions partiellement déductibles ne sont pas scindées à la
  saisie (limite de la mère, Q-4-4).
- **Fichiers communs** (fichier d'epic) : écran et PDF du formulaire (83-2), catalogues (un bloc par story), manuel
  (relu à l'intégration avec l'Epic 82).
- **Splitting** : `frontend`, le module du PDF (une crate Rust), catalogues, `docs/manual` — quatre, sous le seuil.

## Dépendances

| Story | Ce que la fiche en attend | État |
|---|---|---|
| 83-4a | `FormulaireTva.corrections` (`box`, `entryId`, `entryNumber`, `entryDate`, `vatCodeId`, `vatCode`, `reason`, `amount`), `nonDeductible` (champs de son AC-3, attendus `null` si taux inconnu), avertissements `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` (`lineId`, `expected`, `found`) et `VAT_FORM_CORRECTION_NEGATIVE` (`box`, `lineId`), `blocking: false` | drafted |
| 83-2 | l'écran du formulaire avec un détail par chiffre et une liste d'avertissements (lien vers l'écriture) ; le PDF du formulaire avec son mécanisme de libellés, sa liste d'avertissements et un retour à la ligne des textes longs ; le CSV des lignes comptées avec la description de l'écriture ; la section du manuel réécrite | fiche à écrire |
| 81-5a | scission à la saisie, paragraphe du manuel | done, fusionnée |

## Notes de version

- **Ajouté** — L'écran et le PDF du décompte de TVA montrent le motif de chaque correction de l'impôt préalable
  (410, 415, 420) et, pour les codes d'achat partiellement déductibles, la part non déductible attendue et l'impôt
  préalable déduit, avec leurs avertissements (#393, en partie).

## Choix autonomes et questions produit

Ceux de la mère et de 83-4a, et :

- **C-4-11** — La section part non déductible ne s'affiche que si elle a du contenu, au PDF comme à l'écran : un
  formulaire sans code partiellement déductible ne change pas d'aspect.
- **C-4-12** — Le motif s'affiche en entier, à la ligne, jamais tronqué (une correction se justifie par son texte).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`), fille écran et PDF de 83-4 : 7 AC, choix C-4-11 et C-4-12.
