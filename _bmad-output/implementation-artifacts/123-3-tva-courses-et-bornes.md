# Story 123-3 : TVA, courses et bornes (lot de 10 issues)

Status: review

Lot 3C, branche `story/solde-3c`. Aucune migration, aucun changement de l'écran. Aucun montant ni aucune règle de TVA ne change. Condition reçue en cours de lot : un refus neuf de l'API attend la réponse du mainteneur.

## Issues et verdicts

| Issue | Verdict | Geste |
|---|---|---|
| #2148 | corrigée | la création ne verrouille plus la dernière écriture |
| #2021 | corrigée | le code et l'activité se verrouillent avant le décompte des emplois ; une écriture dont le code a changé est rejouée par le serveur |
| #2142 | corrigée (test) | l'ordre exercice puis versions est éprouvé |
| #2014 | sans défaut, test ajouté | une ligne identique garde son cours et sa provenance (`journal_entry_fx.rs`, `apparier_avec_avant`) |
| #2022 | sans défaut | limite déjà écrite au guide de l'API ; le résultat est celui d'une écriture enregistrée un instant plus tôt |
| #2023 | sans défaut | le type de société ne change qu'à l'étape 3 de l'assistant ; les réglages de TVA exigent l'assistant terminé |
| #2145 | corrigée | `vat_return_settlement_e2e.rs` emploie `common::decompte_tva` |
| #2007 | corrigée | `vat_form_export_e2e.rs` emploie `common::tva` |
| #2020 | décision attendue | refuser `_` dans un montant est un refus neuf |
| #2212 | décision attendue | un plafond de la base déclarée est un refus neuf |

## Ordre des verrous

**#2148, création d'une écriture.**
- Avant : exercice, comptes, compteur, **ligne de la dernière écriture**, en-tête, lignes. L'annulation, la contre-passation, la modification et la suppression prennent l'écriture puis l'exercice : cycle sur la dernière écriture.
- Après : exercice, comptes, compteur, **intervalle du numéro à prendre** (aucune ligne), en-tête, lignes. L'ancien verrou ne revient que si une écriture arrivée hors du compteur occupe déjà ce numéro.
- L'ordre écriture puis exercice des autres gestes ne change pas. Prendre l'exercice d'abord au seul dé-rapprochement aurait créé un cycle avec eux.

**#2021, `PUT` d'un code TVA ou d'une activité.**
- Avant : société, décompte des emplois sans verrou, puis la ligne du code (à l'`UPDATE`).
- Après : société, **ligne du code**, décompte, `UPDATE`. Mêmes verrous, même ordre entre eux ; la ligne est prise plus tôt. Aucun cycle neuf. Le geste est désormais rejoué sur interblocage, comme le `DELETE` d'un code.

**#2021, écriture codée.**
- Avant et après : en-tête (société en partage), lignes (codes en partage par la clé étrangère). La relecture des codes vient après l'insertion et ne redemande que ce partage : aucun verrou neuf.
- Un changement du genre, du chiffre, de la catégorie, des méthodes ou de l'activité entre le contrôle et l'insertion fait rejouer la transaction entière, comme un interblocage et sous la même borne (trois passages) : le second écrit, ou rend le refus `VAT_*` existant. Aucun code ni refus neuf. Une contre-passation, qui recopie ses codes sans les juger, n'est pas revérifiée.

**#2142.** Société, `vat_years`, exercice, versions du décompte : inchangé. À savoir : la localisation du décompte tient déjà sa ligne en partage avant le rang 3 ; l'exclusif vient après l'exercice, ce que le test éprouve. La mutation M13 de l'issue n'a pas été rejouée : elle exige de régénérer le schéma de test.

## Tests

| Issue | Test |
|---|---|
| #2148 | `une_creation_n_attend_pas_la_derniere_ecriture` (`kesh-db/tests/reconciliation_cancel.rs`) |
| #2142 | `lock_for_settlement_l_exercice_avant_les_versions` (`kesh-db/tests/vat_return_settlement.rs`) |
| #2021 | `un_code_change_pendant_la_creation_la_fait_rejouer` et `un_code_change_n_arrete_pas_une_contre_passation` (`kesh-db/tests/journal_lines_vat_repository.rs`), `un_code_change_pendant_la_saisie_fait_rejouer_l_ecriture` (`kesh-api/tests/journal_lines_vat_e2e.rs`), `banque_…` et `paypal_un_code_change_pendant_le_lot_le_fait_rejouer` (`kesh-api/tests/contrepartie_tva_e2e.rs`), `un_put_voit_l_emploi_pose_pendant_lui` (`kesh-api/tests/vat_codes_e2e.rs` et `vat_activities_e2e.rs`) |
| #2014 | `sous_gel_des_montants_le_libelle_d_une_ecriture_en_devise_passe` (`kesh-db/tests/journal_entries_foreign_currency.rs`) |

#2145 et #2007 ne demandaient aucun test neuf : deux montages en double sont réunis, les tests gardent leurs assertions.

*(À la réunion de l'Epic 123 : l'Epic 122 avait réuni les mêmes montages ; les siens sont gardés, et ces deux issues comptent chez lui.)*

Chaque course se prouve à deux connexions : l'une tient un verrou, l'autre est vue en attente ou terminée dans la liste des requêtes du serveur.

## Essais joués

1. **Rouge**, à `fb5b2a22a` avec les tests seuls : 6 tests, 6 rouges. Quatre par le défaut visé (#2148, #2021 trois fois). Deux par une erreur de montage, corrigée (#2142, #2014).
2. **Mutations**, correctifs en place : rangs 3 et 4 inversés dans `verrouiller_rangs_2_a_4`, appariement des lignes neutralisé dans `journal_entry_fx.rs`. 91 tests, 89 verts, 2 rouges : `lock_for_settlement_l_exercice_avant_les_versions` et `sous_gel_des_montants_le_libelle_d_une_ecriture_en_devise_passe`.
3. **Vert** : à `b176baf8e`, sans les mutations : les mêmes 91 tests, 91 verts.
4. **Après la relecture P1** : à `329b2de0d`, essai élargi aux lots, au registre des routes et au guide de l’API : 263 tests, 263 verts. Un premier lancement n’avait pas compilé. Les tests de ce tour n’ont pas été joués sur l’ancien code ni sur une mutation.
5. **Mutation de la passe ciblée** : `reverifier_codes` retiré d'`update_in_tx`, `un_code_change_pendant_la_saisie_fait_rejouer_l_ecriture` rouge (200 au lieu de 400), puis remis.
6. **Après la passe ciblée**, à `f12806cee` : 264 tests, 264 verts.

N'ont pas tourné : la suite entière, `clippy`, l'E2E, la mutation M13.

## Questions ouvertes

- **#2020.** L'API lit `1_000.50` comme `1000.50` dans la plupart des montants ; les cours de change le refusent déjà. Options : (a) refuser partout ; (b) laisser et l'écrire au guide. Recommandation : (a), la valeur lue est juste, mais aucun texte n'annonce cette forme.
- **#2212.** Options : (a) plafond de 1 000 000 000 000, celui du total de ligne, avec « Ligne N : base déclarée trop élevée » ; (b) laisser le refus générique de la base. Aujourd'hui, une base est acceptée jusqu'à 999 999 999 999 999.99 (colonne `DECIMAL(19,4)`, montant au centime) ; (a) refuserait donc des valeurs acceptées entre 1 000 000 000 000 et ce maximum. Recommandation : (a).

## Notes de version

- **Corrigé** : une écriture créée pendant l'annulation de la dernière écriture du même exercice ne provoque plus d'interblocage (#2148).
- **Corrigé** : le genre, le chiffre, la catégorie, les méthodes ou l'activité d'un code TVA ne peuvent plus changer pendant qu'une écriture emploie ce code pour la première fois ; de même pour le numéro d'une activité (#2021).

## Relecture P1

0 critique, 0 haut, 1 moyen, 6 bas.

| Constat | Suite |
|---|---|
| M-1, L-1 | corrigés : rejeu de la transaction ou du lot entier au lieu de `409 OPTIMISTIC_LOCK_CONFLICT` |
| L-2 | corrigé : une contre-passation n'est plus revérifiée |
| L-3 | les deux limites de la numérotation sont écrites au commentaire |
| L-4 | tests ajoutés : cinq champs, modification, réponse HTTP, deux lots, contre-passation |
| L-5, L-6 | textes corrigés |

## Passe ciblée

Rien au-dessus de bas, 3 bas, corrigés.

| Constat | Suite |
|---|---|
| C-1 | la modification et un lot bancaire dont le code est désactivé rendent `VAT_CODE_INACTIVE` au second passage ; la première proposition du lot est écrite une seule fois |
| C-2 | la vraie cause est tracée avec l'identifiant du code ; le texte du lot ne parle plus d'interblocage |
| C-3 | les numéros se suivent après un rejeu, à la saisie et dans les lots bancaires |
