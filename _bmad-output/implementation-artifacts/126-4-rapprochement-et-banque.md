# Story 126-4 : rapprochement et banque (lot 6D)

Status: review

Dix issues de priorité P3 et P4, chacune avec la décision de Guy ; code lu à `fc7cfeab2`. Ni migration, ni route, ni code d'erreur neufs ; aucune dépendance changée. Un champ d'API ajouté (`fullyMatchedCount`), deux comportements d'API changés, chacun dans son commit.

## Issues

| Issue | Prio | Verdict | Commit |
|---|---|---|---|
| #1842 | P3 | corrigée | `fix(factures)` |
| #827 | P3 | en partie : l'avertissement ; le second cas reste ouvert | `fix(comptes-bancaires)` |
| #1034 | P4 | corrigée | `fix(rapprochement) : signaler un virement…` |
| #841 | P3 | corrigée ⚠️ | `fix(import-bancaire)`, retirable seul |
| #1484 | P3 | corrigée ⚠️ | `fix(comptes)`, retirable seul |
| #1181 | P3 | corrigée | `fix(rapprochement) : la fenêtre d'éclatement…` |
| #579 | P4 | corrigée pour les textes et le code ; le champ d'API demande une décision | `fix(règlements)` |
| #1413 | dette P3 | corrigée | `refactor(rapprochement)` |
| #1759 | dette P3 | corrigée | `refactor(annulations)` |
| #2344 | P3 | déjà corrigée par `75e0f2321` (#2327) : liste par pages de 50, total affiché | aucun ici |

## #1842 : un jour de tolérance

Le serveur admet un règlement ou un solde daté de la veille de la facture ; l'écran le refusait. `earliestSettlementDate` donne ce jour aux deux dialogues (borne du champ et contrôle). Le message dit la règle, à l'écran comme au serveur.

**Tests.** Un cas dans `SettleInvoiceDialog.test.ts`, un dans `WriteOffDialog.test.ts`.

## #827 : changer le compte comptable lié

Quand le compte choisi diffère du compte lié, la fenêtre dit que les paiements déjà passés sur l'ancien compte ne seront plus proposés, et de rapprocher d'abord. Sous un compte lié, une phrase dit aussi, avant le geste, ce que fait *Délier* ; le message de réussite le répète. Au lien suivant, Kesh ne connaît plus l'ancien compte et ne dit rien. Rien n'est refusé.

**Reste ouvert.** Le second cas de l'issue : retrouver, après le changement, les paiements passés sur l'ancien compte.

**Tests.** `BankAccountJournalLinkForm.test.ts`, `bank-accounts-conflict-page.test.ts`.

## #1034 : un virement déjà rapproché de ses deux côtés

La recherche des écritures déjà passées écarte une écriture dont tous les côtés sont pris. Elle en compte maintenant à part celles qui ont un crédit et un débit rapprochés, du même montant et du même sens, à cinq jours au plus de la transaction : `alreadyBooked.fullyMatchedCount`, hors d'`entryCount`. L'écran n'affiche cette phrase que si aucune autre écriture n'est à rattacher. `ReconciliationProposals.svelte` n'est pas touché : la phrase passe par `already-booked.ts`.

**Effet à connaître.** Une ligne qui porte cet avis est une ligne signalée : Kesh demande donc confirmation avant les cinq gestes (*Accepter*, *Écriture manuelle*, *Éclater*, *Régler des factures…*, *Rejeter*). Pour *Rejeter*, la confirmation a son propre texte : rien n'est à rattacher, un doublon se rejette. Si la sélection mêle les deux sortes, une phrase s'ajoute au texte général.

**Coût.** Mesuré dans une base d'essai de 20 000 virements rapprochés, tous du montant cherché (le pire cas) : les deux `EXISTS` prennent environ 0,2 s, soit 10 µs par écriture ; la page entière, 1 s. L'index sur `matched_entry_id` les sert, et seules les écritures aux montants de la page sont lues.

**Tests.** `s126_4_virement_rapproche_des_deux_cotes`, `already-booked.test.ts`, `already-booked-i18n.test.ts` ; quatre égalités de réponse portent le champ.

## #841 : deux relevés qui partagent un jour

À la saisie d'un relevé, Kesh compare le solde de départ au relevé précédent, y compris s'il finit le jour où le nouveau commence. Si plusieurs relevés finissent ce jour, le solde de l'un d'eux, ou du dernier fini avant, suffit ; sinon l'écart se dit à celui qui commence le plus tard, quel que soit l'ordre de saisie. L'avertissement se confirme, comme avant. L'import d'un fichier et l'import Wise ne changent pas.

⚠️ `POST /bank-imports/manual` peut rendre `422 BANK_STATEMENT_OPENING_BALANCE_GAP` là où il enregistrait ; `confirmOpeningBalanceGap` le lève.

**Tests.** `s126_4_opening_gap_reads_a_statement_ending_that_day`, `s126_4_opening_gap_with_two_statements_ending_that_day`.

## #1484 : la devise d'un compte désigné par une règle

Une règle d'affectation n'interdit plus de donner une devise à son compte de contrepartie. La règle est jugée à chaque transaction : elle ne sert plus qu'à celles de cette devise. La fenêtre du compte nomme les règles actives concernées ; si elle ne peut pas les lire, elle le dit.

⚠️ `PUT /accounts/{id}` réussit là où il rendait `409 ACCOUNT_CURRENCY_IN_USE` avec `details.site = reconciliationRule`. Cette valeur n'est plus rendue.

**Tests.** `devise_refusee_a_chaque_site_de_configuration` (la règle n'y refuse plus), `AccountCurrencyRulesNotice.test.ts`, `accounts-currency.test.ts`.

## #1181 : l'éclatement à cinquante lignes

Les lignes défilent dans un cadre ; le titre, le reste à répartir et les boutons restent à l'écran. La liste du champ de compte sort du cadre et suit son champ (`liste-hors-cadre.ts`, une action employée dans ce seul cadre). Ajouter une ligne défile jusqu'à elle.

**Tests.** `liste-hors-cadre.test.ts`, `TransactionSplitModal.test.ts` ; `reconciliation-split.spec.ts` mesure à 50 lignes, à jouer sur l'arbre réuni.

## #579 : les reliquats du compte débiteurs ou créanciers

Les messages disent que les comptes bancaires qui pourraient servir sont reliés au compte de créance, et non « le seul compte lié ». Le refus du règlement ajoute le remède. `DbError::claim_account_refusal_details` remplace deux extractions jumelles.

**Question ouverte.** Le refus d'un règlement unitaire (`400 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`) nomme le compte comptable, non le compte bancaire. Le rapprochement et le lot rendent déjà `bankAccountId`. (a) L'ajouter aussi à ce refus, champ additif ; (b) garder. Recommandation : (a).

**Tests.** `settlement_counterparty_is_claim_account_error_code`, les essais des messages, `payment-batch-helpers.test.ts`, `supplier-settlement-page.test.ts`.

## #1413 : une seule écriture du lien retiré

La transaction dé-rapprochée et ses voisines du même paiement par carte groupé passent par `unlink_transaction_in_tx` et `audit_cancelled_in_tx`. Les deux inventaires de garde suivent. Aucun effet visible.

**Tests.** `bank_account_closed_inventory`, `vat_payment_inventory`, `audit_acteur_garde`, les essais du dé-rapprochement.

## #1759 : la datation du jour, retirée des annulations

Depuis la Story 63-1, toute annulation est datée de l'écriture d'origine. Le motif « aucun exercice ouvert au jour », le paramètre `dating` de sept fonctions, `fiscal_years::has_open_covering_date`, trois clés de texte dans quatre langues et trois bras d'écran ne servaient plus. `CancellationDating::Today` reste pour `POST /journal-entries/{id}/reverse`. Les essais de précédence jouent la seule datation réelle ; « sans exercice au jour, l'annulation passe » reste éprouvé pour le paiement et la facture fournisseur.

**Tests.** `cancellation_dating_today_lexical`, `la_precedence_de_l_annulation_lecture_et_ecriture`, `s631_*`, `tail_motives_through_the_supplier_path`, `invoice_cancel_motives_and_their_precedence`.

## Essais

Essais visés seulement ; la suite complète, clippy et les parcours navigateur se jouent sur l'arbre réuni.

- Rust, sans les correctifs : 3 rouges sur 3 (#841, #1034, #1484). Avec : 85 sur 85 avant #1759.
- Rust, #1759 : 88 sur 89 ; le rouge était une attente ancienne (`rank_2_bis_sees_a_frozen_document_group` : le verrou de période parle désormais). Attente corrigée, puis 10 sur 10 au code final, les trois essais neufs compris.
- Écran, sans les correctifs : 11 rouges sur 277, au moins un par issue visible (#1842, #827, #1034, #1484, #1181, #579). Avec : 5761 sur 5761 (274 fichiers), gardes i18n comprises.
- `npm run check` sans erreur, `lint-i18n-ownership` vert, `cargo fmt` propre.
- #1413 et #1759 ne changent aucun comportement visible : pas d'essai rouge avant.
- Compteurs relevés par la garde : `sitesTotal` 6830, clés fournisseur 635.

## Relecture P1

1 MEDIUM et 8 LOW, prémisses vérifiées au code, tous traités en un lot : confirmation de *Rejeter* pour un doublon (M1) ; guide de l'API, manuel et commentaire (L1) ; effet de *Délier* dit avant le geste (L2) ; message sans compte utilisable (L3) ; deux relevés du même jour (L4) ; terme allemand (L5) ; deux commentaires (L6) ; coût mesuré (L7) ; `fullyMatchedCount` exige un côté rapproché sur le compte de la page (L8).

- Rust, code d'avant : 2 rouges sur 3 (L4, L8). Avec : 3 sur 3, et les 30 essais du relevé saisi verts.
- Écran, code d'avant : 7 rouges sur 1672. Avec : 2986 sur 2987, le rouge étant le compteur `sitesTotal`, relevé à 6834 et rejoué vert.
- `npm run check` sans erreur, `lint-i18n-ownership` vert, `cargo fmt` propre.

## Captures à prendre sur l'arbre réuni

- Compte bancaire : l'avis au changement du compte lié, et le message de la déliaison.
- Compte comptable : l'avis des règles d'affectation au changement de devise.
- Règlement et solde d'une facture client : la date de la veille, le refus de l'avant-veille.
- Réconciliation : l'avertissement d'un virement déjà rapproché de ses deux côtés, et la confirmation de *Rejeter* sur cette ligne.
- Éclatement : dix lignes, liste des comptes ouverte sur la dernière.

## Notes de version

- Le règlement ou le solde d'une facture client peut être daté de la veille de la facture, à l'écran comme par l'API.
- Changer ou retirer le compte comptable d'un compte bancaire avertit : les paiements déjà passés sur l'ancien compte ne seront plus proposés à la réconciliation.
- La réconciliation signale une transaction dont le virement est déjà comptabilisé et rapproché de ses deux côtés, à cinq jours au plus. L'API le dit par `alreadyBooked.fullyMatchedCount`.
- ⚠️ À la saisie d'un relevé, Kesh compare aussi le solde de départ à un relevé qui finit le jour même. `POST /bank-imports/manual` peut donc demander `confirmOpeningBalanceGap` là où il enregistrait.
- ⚠️ Un compte désigné par une règle d'affectation peut recevoir une devise ; l'écran avertit. `ACCOUNT_CURRENCY_IN_USE` ne rend plus `details.site = reconciliationRule`.
- La fenêtre d'éclatement défile et garde ses boutons à l'écran, quel que soit le nombre de lignes.
- Le refus d'un règlement sur le compte débiteurs ou créanciers de la facture dit quel compte bancaire relier.
