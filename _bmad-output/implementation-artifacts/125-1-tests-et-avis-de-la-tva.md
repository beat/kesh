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
| #2150 | sort du lot | Change la valeur rendue par l'API : question ci-dessous. | — |
| #2151 | corrigée | Le détecteur d'écrivains s'arrête à la fin du statement ; un statement écrit en plusieurs littéraux reste lu en entier. | `t10_sonde_bornes_du_statement` |
| #2154 | corrigée | Chaque exemption cp1252 sert une fois ; une exemption sans objet fait rougir la garde. | `la_garde_cp1252_n_exempte_que_la_constante_nommee`, `le_code_de_production_de_pdf_ne_contient_que_du_cp1252` |

## #2150 : question

`settlementPending` vaut vrai pour un rectificatif de mêmes chiffres ou une concordance sans écart, alors que la comptabilisation sera refusée (`VAT_SETTLEMENT_NOTHING_TO_POST`) : l'avis « pas encore comptabilisé » mène à un refus. Le guide de l'API dit pourtant du champ qu'il vaut vrai si la version « peut la recevoir ».

- (a) **recommandé** : le champ vaut faux quand il n'y a rien à comptabiliser. Aucun champ neuf ; la valeur change dans ce seul cas. Le calcul du delta vit dans `kesh-api` : il se ferait dans les deux routes qui rendent le champ.
- (b) garder le champ et nuancer l'avis des deux écrans, en quatre langues.
- (c) ne rien changer.

Le sous-point du lien sans contrôle du rôle est sans effet : l'écran de rapprochement renvoie le rôle Consultation vers les relevés (`routes/(app)/reconciliation/+page.ts`).

## Limites

- #2151 : une clause ajoutée à un `QueryBuilder` **après** l'ouverture d'une autre requête dans la même fonction ne serait plus vue. Aucun code n'a cette forme.
- #2144 : l'étape de CI télécharge pdfium depuis la même adresse que le `Dockerfile` ; une panne de cette adresse rougit le job `backend`, comme elle rougit déjà `docker-build`. Elle n'a pas encore tourné en CI.

## Essais

Joués le 2026-12-28 sur `b09db5f22` plus les changements de cette fiche, avant leurs commits.

- **Rouge groupé** : 33 tests, 26 passés, 7 échoués, tous dus aux quatre mutations posées. Date changée ignorée : `un_verrou_de_periode_…` rend 200. Sentinelle prise pour toute annulation : `t34e_…`, et avec lui `t34a_…` et `t34d_…`. Borne du statement retirée : `t10_sonde_bornes_du_statement`. Exemption non consommée : les deux gardes cp1252.
- **Vert groupé**, mutations retirées : 17 tests, 17 passés. T4 et `decode_spc_from_pdf_single_page`, sans changement ici, ont passé dans l'essai rouge.
- **E2E** `vat-return-settlement.spec.ts` : passé sans pdfium, puis avec (`KESH_E2E_PDFIUM=1`).
- `npm run check` : 0 erreur. `lint-i18n-ownership` : passé.
- `scripts/tests-pdfium.sh` : joué avec un faux `cargo` (réussite, test manquant, empreinte fausse). Avec le vrai `cargo`, non joué : les tests qu'il lance l'ont été par nextest.
- Clippy, `shellcheck`, gate complet et E2E complet : non joués ici, ils le sont sur l'arbre fusionné.

## Notes de version

Rien à annoncer à l'utilisateur.
