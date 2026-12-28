# Story 123-5 : rapprochement bancaire (lot de sept issues)

Status: review

*Ni migration, ni changement d'API, ni règle comptable. Un avertissement de l'écran gagne une phrase.*

## Issues et verdicts

| Issue | Prio | Verdict |
|---|---|---|
| #838 | P3 | **risque accepté et documenté**, rejeu éprouvé ; l'issue peut se fermer |
| #1038 | P3 | corrigée en partie : l'avertissement dit sa réserve |
| #1235 | P3 | faite ; prémisse en partie fausse |
| #568 | P3 | défaut confirmé ; à décider (contrat de l'API) |
| #827 | P3 | à décider (règle de candidature) |
| #1842 | P3 | à décider (borne de date) |
| #1034 | P4 | à décider (champ d'API neuf) |

## #838 : deux dé-rapprochements croisés

**Crainte.** Deux règlements payés par un compte et rapprochés sur l'autre : chaque annulation revérifie les deux comptes, dans l'ordre inverse de l'autre ; avec une clôture en file sur chacun, un cycle à quatre.

**Constat.** Le cycle est possible, mais rare et sans dommage.

- D'ordinaire, il ne se forme pas : la contre-passation cherche l'exercice ouvert de sa date par une lecture `FOR UPDATE`, qui verrouille aussi les exercices parcourus avant lui. La seconde annulation attend là, avant tout compte bancaire.
- Ce n'est pas un invariant : cette lecture n'a pas d'`ORDER BY`. Quand la base passe par l'index des **noms** d'exercice et que leur ordre n'est pas celui des dates (« Premier exercice », puis « Exercice 2026 »), les deux annulations tiennent chacune un compte, et le cycle se forme.
- InnoDB le rompt alors (`1213`) ; l'annulation, la clôture et la réouverture sont rejouées par leurs routes. Rien n'est écrit deux fois.

**Décision.** Risque accepté. L'ordre des verrous ne change pas : un `ORDER BY` toucherait toutes les contre-passations.

**Geste.** Le commentaire de `reconciliation_cancel::cancel_in_tx` (étape 6 bis) dit le cycle, pourquoi il est rare et pourquoi il est accepté.

**Tests.**

- `crates/kesh-db/tests/reconciliation_cancel.rs` : `s123_5_derapprochements_croises_exercice_ancien_d_abord`, `…_exercice_recent_d_abord` (la seconde attend, aucun rejeu), `…_noms_inverses_cycle_rejoue` (le cycle se forme, tout finit).
- `crates/kesh-api/tests/rejeu_interblocage_e2e.rs` : `s123_5_reconciliation_cancel_is_replayed_when_it_is_the_deadlock_victim` (la route, victime, est rejouée ; une seule contre-passation, une seule trace).

**Limites des tests.** Règlements fournisseur seulement : le règlement client prend ses comptes dans le même ordre, lu au code. Deux départs au même instant ne sont pas joués ; un `1213` a été vu une fois ainsi au premier montage, avant tout compte bancaire, sur une paire de verrous non établie. Quand un des deux gestes défait le premier groupe lettré de la base, l'autre attend dès l'écriture de ses lignes, et le cycle ne se forme pas non plus ; le test écarte ce cas. Un délai d'attente dépassé (`1205`) n'est pas rejoué.

**L'issue** peut se fermer : risque documenté, rejeu éprouvé.

## #1038 : deux comptes bancaires au même compte du grand livre

**Geste.** L'avertissement « l'autre côté d'un virement » ajoute, quand un autre compte bancaire ouvert est relié au même compte du grand livre, que la transaction peut être sans rapport et qu'il faut vérifier la date et le libellé. La fenêtre « Rattacher » la redit sous l'écriture d'un virement choisie. Quatre langues, manuel utilisateur.

**Tests.** `already-booked.test.ts`, `already-booked-i18n.test.ts`, `ReconciliationProposals.test.ts`, `LinkSettlementModal.test.ts`.

**Reste à décider.** Départager vraiment les deux comptes : (a) n'annoncer que si les dates sont proches, (b) ne plus conseiller le rattachement dans ce cas. Lire le compte bancaire de l'écriture ne suffit pas : elle n'en porte pas. Recommandé : en rester à l'avertissement.

## #1235 : gardes communes

La fenêtre « Rattacher » avait déjà ses gardes contre une réponse tardive, et n'a pas de champ de recherche : rien à retarder. Elle emploie maintenant `createSessionGuard`, comme la fenêtre des règlements groupés. Couverte par les tests existants de la fenêtre.

## Issues à décider

- **#568.** Un règlement qu'un exercice postérieur clos empêche d'annuler est annoncé annulable ; le refus ne vient qu'au clic. (a) L'annoncer, (b) en rester là. Recommandé : (a). Test vu rouge, ébauche gardée hors du dépôt. Portée de (a) :
  - API : valeur neuve `LATER_FISCAL_YEAR_CLOSED` dans `cancelBlockedBy` (rapprochement, règlement client, règlement fournisseur) et dans `settlementCancelBlockedBy` ; `cancellable` passe de vrai à faux dans ce cas ;
  - guide de l'API : l'« angle mort assumé » est à retirer ;
  - écran : types fermés, textes dans quatre langues, et la phrase de la fenêtre « Rattacher » qui dit « sans que Kesh le voie » ;
  - tests `predicateur_muet_*` de `filet_bilan_clos.rs`, à inverser.
- **#827.** Un règlement passé sur l'ancien compte du grand livre d'un compte bancaire, ou saisi sur un autre compte bancaire, n'est pas proposé à sa transaction. (a) Lire aussi l'ancien compte, (b) offrir un geste de correction, (c) avertir au changement du compte lié. Recommandé : (c) d'abord, sur les deux écrans qui changent ce lien (`PATCH` et `PUT`). Cela prévient les cas neufs, sans réparer les règlements déjà passés ; pour eux, le manuel dit déjà quoi faire.
- **#1842.** Un règlement ou un solde daté de la veille de la facture : le serveur l'accepte (un jour de tolérance), les deux fenêtres de l'écran le refusent ; le manuel décrit l'écart. (a) Un jour de tolérance partout, (b) aucune. Recommandé : (a), sans effet sur l'API ; le message « ne peut être antérieure à la date de facture » serait à récrire en quatre langues, et le manuel à accorder.
- **#1034.** Une écriture déjà rapprochée de ses deux côtés n'est plus signalée à une troisième transaction du même montant. (a) Un compteur additif `fullyMatchedCount`, hors d'`entryCount`, et un simple avertissement, **borné à 7 jours** entre la transaction et l'écriture ; (b) en rester là. Sans borne, un virement mensuel du même montant serait signalé chaque mois. Recommandé : (a) avec la borne, sinon (b).

## Essais joués

- #838 : `s123_5_` dans `reconciliation_cancel` et `rejeu_interblocage_e2e` : 4 passés, 0 échec. Le cycle s'y forme avec les noms d'exercice inversés : plus de quatre essais comptés pour quatre gestes.
- #568 (ébauche non commitée) : test rouge, le motif `LATER_FISCAL_YEAR_CLOSED` n'est pas annoncé.
- #1038 : correctif de l'écran retiré, 1 échec sur 3 ; rétabli, tout passe.
- Écran, dossiers `reconciliation` et `shared/i18n` : 44 fichiers, 1198 passés, 0 échec.
- `npm run check` : 0 erreur ; `lint-i18n-ownership` : passé ; `sitesTotal` 6761, relevé par la garde.
- Non joués : clippy, suite Rust complète, E2E, captures, PDF du manuel.

## Notes de version

- Rapprochement bancaire : quand deux de vos comptes bancaires sont reliés au même compte du grand livre, l'avertissement « l'autre côté d'un virement » le dit et vous demande de vérifier la date et le libellé avant de rattacher la transaction ; la fenêtre de rattachement le redit.

## Captures attendues

- *Banque → Réconciliation*, une ligne « l'autre côté d'un virement », avec un second compte bancaire relié au même compte du grand livre : la réserve suit l'avertissement.
- La fenêtre « Rattacher à une écriture existante » de cette ligne, écriture du virement choisie : la réserve sous le texte.
