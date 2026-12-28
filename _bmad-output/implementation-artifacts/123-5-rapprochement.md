# Story 123-5 : rapprochement bancaire (lot de sept issues)

Status: review

*Ni migration, ni changement d'API, ni règle comptable. Un avertissement de l'écran gagne une phrase.*

## Issues et verdicts

| Issue | Prio | Verdict |
|---|---|---|
| #838 | P3 | **risque accepté et documenté**, rejeu éprouvé ; l'issue peut se fermer comme risque accepté |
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

**Limites des tests.** Règlements fournisseur seulement : le règlement client prend ses comptes dans le même ordre, lu au code. Deux départs au même instant ne sont pas joués ; un `1213` a été vu une fois ainsi au premier montage, avant tout compte bancaire, sur une paire de verrous non établie. Quand un des deux gestes défait le premier groupe lettré de la base, l'autre attend dès l'écriture de ses lignes, et le cycle ne se forme pas non plus ; le test écarte ce cas.

**Limite du rejeu.** Trois essais au plus. Après trois interblocages de suite, ou un délai d'attente dépassé (`1205`, jamais rejoué), l'utilisateur voit une erreur interne (500). Rien n'est écrit ; il refait le geste.

**Texte de fermeture proposé.**

> Risque accepté, non corrigé. Un test de course montre que le cycle peut se former : deux annulations de rapprochement croisées sur deux comptes bancaires, deux clôtures de compte en attente, et des exercices dont les noms ne suivent pas l'ordre des dates. La base le rompt et Kesh rejoue le geste ; rien n'est écrit deux fois. Après trois essais, l'utilisateur verrait une erreur interne, sans rien d'écrit, et referait le geste. Changer l'ordre des verrous toucherait toutes les contre-passations : le remède coûterait plus que le risque.

## #1038 : deux comptes bancaires au même compte du grand livre

**Geste.** L'avertissement « l'autre côté d'un virement » ajoute, quand un autre compte bancaire ouvert est relié au même compte du grand livre, que la transaction peut être sans rapport et qu'il faut vérifier la date et le libellé. La fenêtre « Rattacher » la redit sous l'écriture d'un virement choisie. Quatre langues, manuel utilisateur.

**Tests.** `already-booked.test.ts`, `already-booked-i18n.test.ts`, `ReconciliationProposals.test.ts`, `LinkSettlementModal.test.ts`.

Le reste est une question, ci-dessous.

## #1235 : gardes communes

La fenêtre « Rattacher » avait déjà ses gardes contre une réponse tardive, et n'a pas de champ de recherche : rien à retarder. Elle emploie maintenant `createSessionGuard`, comme la fenêtre des règlements groupés. Couverte par les tests existants de la fenêtre.

## Questions pour Guy

**1. Annoncer d'avance une annulation impossible (#568, P3).** Quand un exercice postérieur est déjà clos, un règlement ne peut plus être annulé. Kesh l'annonce pourtant comme annulable, et ne refuse qu'au clic. Le cas ne vient que de données d'avant la v0.13.0.

- (a) L'annoncer d'avance, avec le nom de l'exercice.
- (b) En rester au refus au clic.
- Recommandé : (a). Le refus au clic est déjà exact : si ces données anciennes n'existent plus, (b) suffit.

**2. Un règlement passé sur un autre compte (#827, P3).** La transaction du relevé ne retrouve pas son règlement dans deux cas : le compte bancaire a été relié entre-temps à un autre compte du grand livre, ou le règlement a été saisi sur un autre compte bancaire.

- (a) Chercher aussi sur l'ancien compte du grand livre. Kesh ne le conserve pas aujourd'hui : il faudrait un historique.
- (b) Offrir un geste de correction.
- (c) Avertir au moment de relier le compte bancaire à un autre compte.
- Recommandé : (c), qui prévient le premier cas. Pour le second, et pour les règlements déjà passés, annuler et ressaisir, comme le dit le manuel.

**3. Un règlement daté de la veille de la facture (#1842, P3).** L'écran le refuse ; l'API et le rapprochement bancaire l'acceptent, avec un jour de tolérance.

- (a) Un jour de tolérance partout.
- (b) Aucune tolérance ; l'API et le rapprochement refuseraient alors ce qu'ils acceptent.
- Recommandé : (a).

**4. Un virement déjà rapproché des deux côtés (#1034, P4).** Une troisième transaction du même montant arrive, et rien ne signale l'écriture de ce virement.

- (a) Avertir, si la transaction est à 5 jours au plus de l'écriture : le délai déjà décidé le 2026-12-08 pour un montant identique déjà comptabilisé. Sans délai, un virement mensuel serait signalé chaque mois.
- (b) En rester là.
- Recommandé : (a).

**5. Deux comptes bancaires reliés au même compte du grand livre (#1038, P3).** Kesh ne sait pas duquel des deux vient un virement. L'avertissement le dit maintenant et demande de vérifier la date et le libellé.

- (a) S'en tenir à cet avertissement.
- (b) Ne conseiller le rattachement que si les dates sont proches.
- (c) Ne plus le conseiller dans ce cas.
- Recommandé : (a).

**Noms techniques, pour le développement**

- #568 (a) : valeur neuve `LATER_FISCAL_YEAR_CLOSED` dans `cancelBlockedBy` (rapprochement, règlements client et fournisseur) et `settlementCancelBlockedBy` ; `cancellable` passe de vrai à faux ; « angle mort assumé » à retirer du guide de l'API ; types et textes de l'écran en quatre langues, phrase « sans que Kesh le voie » de la fenêtre « Rattacher » ; tests `predicteur_muet_*` de `filet_bilan_clos.rs` à inverser. Test vu rouge, ébauche hors du dépôt.
- #827 (c) : le lien change par `PATCH` et par `PUT /bank-accounts/{id}`, donc sur deux écrans. (a) : `bank_accounts.journal_account_id` ne garde que le compte actuel ; un historique demande une migration.
- #1842 (a) : aucun effet sur l'API ; deux messages à récrire en quatre langues (`invoice-error-settled-on-before-invoice-date`, `invoices-write-off-error-date-before-invoice`) et deux passages de `facturation.tex`.
- #1034 (a) : champ additif `fullyMatchedCount`, hors d'`entryCount` ; délai `SAME_AMOUNT_WINDOW_DAYS`.

## Essais joués

- #838 : `s123_5_` dans `reconciliation_cancel` et `rejeu_interblocage_e2e` : 4 passés, 0 échec. Le cycle s'y forme avec les noms d'exercice inversés : plus de quatre essais comptés pour quatre gestes.
- #838, stabilité : les trois tests de `reconciliation_cancel`, dix fois de suite : 30 passés, 0 échec. L'index choisi par la base est contrôlé en tête du test du cycle.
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
