# Story 125-1 : tests et avis de la TVA (lot 5A)

Status: review

*Fiche du 2026-12-28, base `b09db5f22`, branche `story/solde-5a`. Huit issues P3 et P4 triées sur le code de la base. Aucun changement du code servi : tests, gardes, une étape de CI, deux commentaires de documentation. Aucune migration, aucune règle de TVA, aucun changement de l'API.*

## Issues et verdicts

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #2143 | corrigée | Un verrou de période posé entre le calcul de la date et les verrous de la comptabilisation : `409 VAT_SETTLEMENT_PROPOSAL_CHANGED`, la proposition neuve au 1er avril, rien d'écrit. | `un_verrou_de_periode_pendant_la_comptabilisation` |
| #2144 | corrigée | `scripts/tests-pdfium.sh` joue les tests qui lisent un PDF, avec la bibliothèque du `Dockerfile`. Le job `backend` le lance. | T17, T17b, T4 et `decode_spc_from_pdf_single_page` |
| #2146 | corrigée | Un PDF de portail fictif, joint puis lu par le vrai serveur ; sans pdfium, la spec contrôle l'avis d'une pièce illisible. | `vat-return-settlement.spec.ts`, `t17b_la_piece_de_portail_des_e2e_se_lit` |
| #2147 | corrigée | La réponse simulée prend son texte au catalogue fr-CH. | `vat-return-settlement.spec.ts` |
| #2149 | corrigée | L'annulation ordinaire contre un geste de décompte : une seule victime, rejouée, une seule contre-passation. Les deux commentaires « sans test » suivent. | `t34e_le_cycle_de_l_annulation_ordinaire_est_rejoue` |
| #2150 | traitée par le texte | Le guide de l'API dit que `settlementPending` ne dit pas s'il y a quelque chose à comptabiliser, et que `nothingToPost` le dit. Logiciel inchangé, choix (b) ci-dessous. | — |
| #2151 | corrigée | Le détecteur d'écrivains s'arrête à la fin du statement ; un statement écrit en plusieurs littéraux reste lu en entier. | `t10_sonde_bornes_du_statement` |
| #2154 | corrigée | Chaque exemption cp1252 sert une fois ; une exemption sans objet fait rougir la garde. | `la_garde_cp1252_n_exempte_que_la_constante_nommee`, `le_code_de_production_de_pdf_ne_contient_que_du_cp1252` |

## #2150 : choix (b), à fermer avec cette explication

**Retenu le 2026-12-28 : (b)**, la phrase au guide de l'API (`docs/api-external.md`, deux passages). Ni règle ni contrat ne changent, la question n'est donc pas posée au mainteneur.

**Le constat.** Un décompte de TVA déposé peut n'avoir rien à comptabiliser : un trimestre sans mouvement, un rectificatif aux mêmes chiffres que la version déjà comptabilisée, une concordance annuelle sans écart. L'API dit pourtant qu'il attend sa comptabilisation (`settlementPending: true`).

**Ce que voit l'utilisateur.** Presque toujours, rien de faux. La page du décompte dit « Ce décompte n'est pas encore comptabilisé », puis « rien à comptabiliser », sans bouton. L'avis gênant (« son paiement est proposé, mais le compte ne se soldera qu'après la comptabilisation », avec un lien *Comptabiliser*) ne paraît, sur cette page et au rapprochement, que si un montant à payer ou à recevoir **différent de zéro** a été confirmé. Or le montant calculé est alors zéro : il faut avoir confirmé un montant contraire au calcul. Une exception, lue au code et non essayée : un décompte annuel sans mouvement, dont des acomptes ont été payés et sont à rembourser. Dans tous les cas, le lien mène à la page qui dit « rien à comptabiliser » ; aucun refus ne s'affiche.

**Ce que voit un programme qui emploie l'API.** Il lit `settlementPending: true`, demande la comptabilisation et reçoit un refus, `409 VAT_SETTLEMENT_NOTHING_TO_POST`. Rien n'est écrit. Il peut le savoir d'avance : la lecture de la proposition (`GET /vat-returns/{id}/settlement`) rend `nothingToPost: true`.

**Les choix.**

- (a) `settlementPending` devient faux quand il n'y a rien à comptabiliser. L'avis disparaît des deux écrans. La valeur rendue par l'API change dans ce cas, deux passages du guide sont à récrire, et chaque lecture du champ demande un calcul de plus. La phrase « pas encore comptabilisé » de la page du décompte reste.
- (b) **retenu** : ne rien changer au logiciel, et ajouter une phrase au guide de l'API : le champ ne dit pas s'il y a quelque chose à comptabiliser, `nothingToPost` le dit.
- (c) ne rien changer du tout.

**Pourquoi (b).** L'effet à l'écran est rare et sans conséquence sur les livres, et un programme a déjà la réponse sous la main ; un changement de l'API coûterait plus qu'il ne rapporte. *(La première version de cette question recommandait (a), sur un effet surestimé.)*

Le sous-point du lien sans contrôle du rôle est sans effet : l'écran de rapprochement renvoie le rôle Consultation vers les relevés (`routes/(app)/reconciliation/+page.ts`).

## Limites

- #2151 : une clause ajoutée à un `QueryBuilder` **après** l'ouverture d'une autre requête dans la même fonction ne serait plus vue. Aucun code n'a cette forme.
- #2144 : l'étape de CI télécharge pdfium depuis la même adresse que le `Dockerfile` ; une panne de cette adresse rougit le job `backend`, à sa dernière étape, après au plus quatre essais de deux minutes. `docker-build`, lui, ne télécharge pdfium que si sa couche manque au cache. Elle n'a pas encore tourné en CI.

## Essais

Joués le 2026-12-28 sur `b09db5f22` plus les changements de cette fiche, avant leurs commits.

- **Rouge groupé** : 33 tests, 26 passés, 7 échoués, tous dus aux quatre mutations posées. Date changée ignorée : `un_verrou_de_periode_…` rend 200. Sentinelle prise pour toute annulation : `t34e_…`, et avec lui `t34a_…` et `t34d_…`. Borne du statement retirée : `t10_sonde_bornes_du_statement`. Exemption non consommée : les deux gardes cp1252.
- **Vert groupé**, mutations retirées : 17 tests, 17 passés. T4 et `decode_spc_from_pdf_single_page`, sans changement ici, ont passé dans l'essai rouge.
- **E2E** `vat-return-settlement.spec.ts` : passé sans pdfium, puis avec (`KESH_E2E_PDFIUM=1`).
- `npm run check` : 0 erreur. `lint-i18n-ownership` : passé.
- `scripts/tests-pdfium.sh` : joué avec un faux `cargo` (réussite, test non passé, empreinte fausse, test ignoré absent de la liste, archive en chemin relatif). Avec le vrai `cargo`, non joué : les tests qu'il lance l'ont été par nextest.
- Après la relecture P1 : les tests PDF et ceux du détecteur, 10 passés sur 10 ; le script rejoué avec le faux `cargo`.
- Clippy, `shellcheck`, gate complet et E2E complet : non joués ici, ils le sont sur l'arbre fusionné.

## Notes de version

Rien à annoncer à l'utilisateur.
