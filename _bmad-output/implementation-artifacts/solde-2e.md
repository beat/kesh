# Lot 2E de l'epic de solde : pièces, PDF d'origine, gardes et textes

Status: review

Six issues P3 et P4, code lu à `f173cc39c`. Ni migration, ni route, ni code d'erreur, ni champ d'API neufs.

## Issues

| Issue | Prio | Verdict | Commit |
|---|---|---|---|
| #2312 | P3 | corrigée | `fix(documents)` |
| #2313 | P3 | corrigée | `fix(factures)` |
| #1695 | P3 | corrigée, deux gardes sur trois | `fix(comptes)`, deux commits |
| #2012 | P3 | corrigée | `fix(gardes)` |
| #2041 | P4 | corrigée | `fix(cours)` |
| #1868 | P4 | corrigée | `fix(textes)` |

## #2312 : une écriture lente retenait le serveur

La pièce d'un décompte de TVA passe par `ecrire_le_fichier`, comme les autres pièces. L'import des factures reçues écrit, et rétablit une copie archivée, dans un `spawn_blocking`.

**Test.** `les_routes_ecrivent_hors_du_fil_asynchrone` ne tolère plus aucun des deux écrivains et lit aussi `restore_document`. Seule exception écrite : l'import d'une sauvegarde, dont `routes/admin.rs` met déjà la fonction entière hors du fil asynchrone.

## #2313 : un PDF altéré donnait « Erreur interne »

Le téléchargement et l'envoi par e-mail rendent `409 INVOICE_PDF_INTEGRITY`, le code du refigeage, au lieu de `500`. Le message nomme le fichier et dit le remède, selon trois cas : facture validée (restaurer, ou écarter le fichier puis refiger), facture annulée (restaurer), PDF d'origine (restaurer ou joindre de nouveau). Rien n'est servi, comme avant. À l'écran, *Joindre de nouveau le PDF d'origine* paraît aussi pour un original altéré.

**Tests.** `un_fichier_fige_altere_dit_comment_le_reparer_sans_rien_servir`, `sans_figer_un_fichier_perdu_ou_altere`, `un_original_perdu_ne_se_refige_pas`, `envoyer_un_fichier_altere_est_refuse_sans_rien_envoyer` ; `pdf-error.test.ts` et `invoice-original-pdf-page.test.ts`.

## #1695 : un compte bancaire archivé reste lié

Décision du mainteneur, écrite dans l'issue le 2026-11-26. Deux gardes comptent désormais les comptes archivés : le changement de type d'un compte lié, et la désignation comme compte débiteurs ou créanciers (réglages et fin de l'assistant). Le lien d'un compte archivé ne se change plus : le refus du changement de type et celui de l'assistant le disent. *Administration → Facturation* ne propose plus un compte lié à un compte bancaire archivé (revue P1) ; aucun autre écran n'offre de choisir ces deux comptes.

`count_other_active_for_company` garde son filtre, avec la raison en commentaire : un compte archivé ne devient jamais principal, et le compter interdirait d'archiver le dernier compte.

`first_active_bank_account_linked_to` garde son nom, devenu inexact, pour ne pas croiser les lots parallèles ; son commentaire le dit.

**Tests.** `retypage_refuse_si_le_lien_est_archive_permis_s_il_est_absent` et `receivable_linked_to_a_bank_account_is_refused_when_it_changes` affirmaient l'inverse : retournés. `le_compte_lie_d_un_compte_clos_reste_lie` et `retypage_refuse_par_la_route` complétés.

## #2012 : une exemption couvrait tout le fichier

L'exemption `fx-filtre-comptes` vaut pour la seule liste de comptes que son commentaire touche. Une seconde liste, une exemption détachée ou une marque citée en commentaire font rougir la garde ; trois cas le prouvent. Vingt-cinq commentaires ont rejoint leur déclaration, sans changer de code.

**Limite.** La marque de filtre se cherche encore dans tout le code du fichier : la garde ne dit pas quelle liste elle filtre. À côté d'une liste typée, une liste reçue par `Promise.all` ou `.then` sans type écrit lui échappe.

## #2041 : le nom de l'exercice entre parenthèses

Les deux textes du genre de cours citent l'exercice entre guillemets, dans les quatre langues et dans les replis.

## #1868 : « projet analytique »

L'expression devient « compte analytique » dans les sources Rust et du frontend, tests compris. Le rapprochement reconnaissait un compte analytique archivé au mot « projet » du message : il le reconnaît à « compte analytique » (`other_errors_keep_their_mapping`, `accept_with_rule_fails_proposal_when_default_project_archived`).

La garde G25 lit désormais ces sources, même quand l'expression est coupée par un retour à la ligne ; six cas la font rougir. Restent tels quels : les migrations, qui ne se modifient plus, le glossaire et l'audit des migrations, qui racontent l'histoire du terme.

## Essais

Lancés sur l'arbre avant le découpage en commits ; le contenu final est le même.

- Rust, sans les correctifs : 8 essais sur 8 rouges (#2312, #2313, #1695), chacun pour le motif attendu.
- Rust, avec les correctifs : 168 sur 168 verts, dont toute la suite `textes_coherents`.
- Vitest, sans les correctifs : 5 rouges (#2313, #2041). Avec : 219 sur 219 verts dans 9 fichiers, gardes i18n comprises.
- `npm run check` et `npm run lint-i18n-ownership` : verts.
- Non lancés : clippy, la suite complète et l'E2E. Quatre specs E2E ne changent que des titres et des commentaires.

Le premier commit de #1695 ne compile pas seul : une ligne y était mal placée, le commit suivant la remet.

## Revue P1

0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW : les sept vérifiés au code et corrigés en un lot.

- M1 : l'écran *Facturation* lit aussi les comptes bancaires archivés ; son test, qui affirmait l'inverse, est retourné.
- L1, L2, L3 : guide de l'API, deux chapitres du manuel, un commentaire.
- L4 : essai de l'envoi par e-mail d'un PDF altéré, `409`, rien d'envoyé.
- L5 : G25 voit l'expression coupée dans un littéral continué.
- L6 : la garde des comptes en devise lit aussi `const x = await fetchAccounts(…)` et une prop écrite sur une ligne. À la réunion des lots, une telle prop suffit à faire juger le fichier ; le banc de test `AccountMirrorFieldHarness.svelte`, seul de cette forme, porte une exemption.

Essais après ce lot : Rust 91 sur 91 verts (`textes_coherents` entière et trois essais du PDF altéré) ; Vitest 365 sur 365 verts dans 16 fichiers ; `npm run check` vert. Seule la garde des comptes en devise prouve ses cas rouges dans son propre essai, comme G25 ; les autres corrections n'ont pas été revues rouges.

## Notes de version

- Un PDF de facture altéré sur le serveur est toujours refusé, mais Kesh dit maintenant quel fichier est touché et comment le réparer.
- Un PDF d'origine altéré se joint de nouveau depuis la facture.
- Un compte lié à un compte bancaire archivé ne change plus vers un type que ce compte bancaire n'admet pas, et ne peut plus être choisi comme compte débiteurs ou créanciers.
- L'écriture d'une pièce de décompte de TVA ou d'une facture importée ne ralentit plus les autres demandes.
- API : `GET /invoices/{id}/pdf` et `POST /invoices/{id}/send-email` rendent `409 INVOICE_PDF_INTEGRITY` au lieu de `500` quand le fichier du PDF est altéré.
