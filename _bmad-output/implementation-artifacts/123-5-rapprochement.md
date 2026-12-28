# Story 123-5 : rapprochement bancaire (lot de sept issues)

Status: review

*Ni migration, ni changement d'API, ni règle comptable. Un avertissement de l'écran gagne une phrase.*

## Issues et verdicts

| Issue | Prio | Verdict |
|---|---|---|
| #838 | P3 | **réfutée par deux tests**, aucun correctif de production |
| #1038 | P3 | corrigée en partie : l'avertissement dit sa réserve |
| #1235 | P3 | faite ; prémisse en partie fausse |
| #568 | P3 | défaut confirmé ; à décider (contrat de l'API) |
| #827 | P3 | à décider (règle de candidature) |
| #1842 | P3 | à décider (borne de date) |
| #1034 | P4 | à décider (champ d'API neuf) |

## #838 : deux dé-rapprochements croisés

**Crainte.** Deux règlements payés par un compte et rapprochés sur l'autre : chaque annulation revérifie les deux comptes, dans l'ordre inverse de l'autre ; avec une clôture en file sur chacun, un cycle à quatre.

**Constat.** Les deux annulations ne tiennent jamais leurs comptes en même temps. La contre-passation cherche l'exercice ouvert de sa date par une lecture `FOR UPDATE`, qui verrouille aussi les exercices parcourus avant lui : la seconde annulation attend là, avant tout compte bancaire, même sur un autre exercice.

**Geste.** Le commentaire de `reconciliation_cancel::cancel_in_tx` (étape 6 bis) disait ce cycle possible : récrit.

**Tests.** `crates/kesh-db/tests/reconciliation_cancel.rs` : `s123_5_derapprochements_croises_exercice_ancien_d_abord` et `…_exercice_recent_d_abord`.

**Limite.** Deux annulations parties au même instant sur deux exercices peuvent encore se heurter sur les exercices ou le lettrage (`1213`, vu une fois au montage). La route rejoue alors le geste ; rien n'est écrit deux fois.

## #1038 : deux comptes bancaires au même compte du grand livre

**Geste.** L'avertissement « l'autre côté d'un virement » ajoute, quand un autre compte bancaire ouvert est relié au même compte du grand livre, que la transaction peut être sans rapport et qu'il faut vérifier la date et le libellé. Quatre langues, manuel utilisateur.

**Tests.** `already-booked.test.ts`, `already-booked-i18n.test.ts`, `ReconciliationProposals.test.ts`.

**Reste à décider.** Départager vraiment les deux comptes : (a) lire le compte bancaire des deux transactions et de l'écriture, (b) n'annoncer que si les dates sont proches, (c) ne plus conseiller le rattachement dans ce cas. Recommandé : en rester à l'avertissement.

## #1235 : gardes communes

La fenêtre « Rattacher » avait déjà ses gardes contre une réponse tardive, et n'a pas de champ de recherche : rien à retarder. Elle emploie maintenant `createSessionGuard`, comme la fenêtre des règlements groupés. Couverte par les tests existants de la fenêtre.

## Issues à décider

- **#568.** Un règlement qu'un exercice postérieur clos empêche d'annuler est annoncé annulable ; le refus ne vient qu'au clic. Le guide de l'API décrit ce manque. (a) L'annoncer dans `cancelBlockedBy` (`LATER_FISCAL_YEAR_CLOSED`, avec l'exercice), (b) en rester là. Recommandé : (a). Test vu rouge, ébauche gardée hors du dépôt.
- **#827.** Un règlement passé sur l'ancien compte du grand livre d'un compte bancaire, ou saisi sur un autre compte bancaire, n'est pas proposé à sa transaction. (a) Lire aussi l'ancien compte, (b) offrir un geste de correction, (c) avertir au changement du compte lié. Recommandé : (c) d'abord ; le second cas reste l'annulation puis la ressaisie, déjà au manuel.
- **#1842.** Un règlement daté de la veille de la facture : le serveur l'accepte (un jour de tolérance), l'écran le refuse. (a) Un jour de tolérance partout, (b) aucune. Recommandé : (a), manuel accordé.
- **#1034.** Une écriture déjà rapprochée de ses deux côtés n'est plus signalée à une troisième transaction du même montant. (a) Un compteur additif `fullyMatchedCount` dans la réponse et un simple avertissement, (b) en rester là. Recommandé : (a).

## Essais joués

- #838 : `s123_5_` dans `reconciliation_cancel` : 2 passés, 0 échec. Aucun rouge du cycle : il ne se forme pas.
- #568 (ébauche non commitée) : test rouge, le motif `LATER_FISCAL_YEAR_CLOSED` n'est pas annoncé.
- #1038 : correctif de l'écran retiré, 1 échec sur 3 ; rétabli, tout passe.
- Écran, fichiers touchés et gardes des clés : 6 fichiers, 261 passés. Dossiers `reconciliation` et `shared/i18n` avant l'ajout de la clé à la liste fermée : 1191 passés, 4 échecs, tous sur cette liste, corrigés et repassés dans le premier essai.
- `npm run check` : 0 erreur ; `lint-i18n-ownership` : passé ; `sitesTotal` 6761, relevé par la garde.
- Non joués : clippy, suite Rust complète, E2E, captures, PDF du manuel.

## Notes de version

- Rapprochement bancaire : quand deux de vos comptes bancaires sont reliés au même compte du grand livre, l'avertissement « l'autre côté d'un virement » le dit et vous demande de vérifier la date et le libellé avant de rattacher la transaction.

## Captures attendues

- *Banque → Réconciliation*, une ligne « l'autre côté d'un virement », avec un second compte bancaire relié au même compte du grand livre : la réserve suit l'avertissement.
