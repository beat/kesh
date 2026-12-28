# Story 123-4 : journal d'audit et serveur MCP

Status: review

*Lot de huit issues, code lu à `fb5b2a22a`. Sans migration.*

| Issue | Prio | Verdict |
|---|---|---|
| #1057 | P2 | corrigée, sans migration |
| #1130 | P3 | corrigée |
| #1132 | P4 | corrigée, avec #1130 |
| #1126 | P3 | déjà corrigée (`3d809959e`) |
| #759 | P3 | point 3 mesuré ; points 1 et 2 sortis (conception) |
| #1840 | P3 | sortie : contrat du serveur MCP, à décider par le Project Lead |
| #1841 | P4 | sortie : idem |
| #1347 | P4 | sortie : idem |

## #1057 — une clé du serveur MCP paraît comme un utilisateur

- L'acteur « clé d'API » ne convient pas : son numéro est celui d'une clé d'API, et une clé du serveur MCP a sa propre numérotation. Un type neuf en base demanderait une migration.
- Le type d'auteur se **déduit à la lecture** (`audit_labels::actor_type_code`) : action `mcp.tool_called` ou `mcp.prompt_served`, ou détail portant `channel = mcp` et `mcp_key_id`. La base ne change pas ; les entrées déjà écrites sont nommées aussi.
- Un geste d'administrateur sur une clé, un envoi ou un prompt reste celui d'un utilisateur.
- Reste sans marque : la consultation d'un rapport d'avant la v0.17.5, dont le détail ne dit pas le canal. L'export de souveraineté garde la valeur de la base, `user`.
- **À signaler** : `GET /api/v1/audit-log`, fermée aux clés d'API, peut rendre `actorType: "mcp_key"`, valeur neuve. Le geste est seul dans son commit.
- Test : `une_cle_du_serveur_mcp_est_nommee_dans_la_liste_et_l_export` (sept entrées, liste et export en allemand) ; un test de l'écran.

## #1130 et #1132 — la clé d'API passée à part

- Les fonctions, champs et alias qui portaient l'utilisateur et la clé à part prennent l'`Acteur`. Un appel ne peut plus écrire `None` à la place de la clé.
- Restent : `CurrentUser`, la réponse du journal, et les entités de `audit_log.rs` avec `for_actor`. La garde `audit_acteur_garde.rs` en tient la liste close (`CLES_A_PART`) et a sa sonde.
- La fixture des pièges passe l'acteur au marquage « envoyée ».

## #759 — l'attente d'une connexion

- Point 3 : `max_statement_time` compte l'attente d'un verrou de table. Test `h_l_attente_d_un_verrou_de_table_est_interrompue_par_la_borne` : la lecture retenue échoue (1969), puis passe une fois le verrou levé.
- Points 1 et 2 (journaliser un appel jamais commencé, partager les connexions entre clés) : à concevoir.

## Questions au Project Lead

1. **#1840.** Le refus d'une version non servie répond 400 en texte. Le protocole demande du JSON ou un flux pour la réponse à une requête (Transports, *Sending Messages to the Server*, point 5), mais la clause propre à la version ne demande que le 400. Options : (a) erreur JSON-RPC `-32600`, `id` nul, même statut ; (b) garder le texte et le documenter. Recommandation : (a). Deux nuances :
   - un client récent sonde en `2026-07-28` et lit ce corps pour décider de revenir à `initialize` ; `-32600` ne devrait pas l'en empêcher, mais le repli de Claude Code n'a été observé que sur le corps en texte : à rejouer avant la release ;
   - le 413 et le 400 « corps illisible » restent en texte ; le même argument les vise.
2. **#1841.** Les erreurs `-32700`, `-32600`, `-32603` et le 403 du transport n'ont pas d'`id` ; le 401 en a un, nul. La forme sans `id` est conforme au schéma MCP `2025-11-25`, qui ne prévoit pas `null` ; JSON-RPC § 5 demande `null` pour les deux premières. Transports écrit « has no `id` » pour le 403 et aussi pour une réponse ou une notification refusée. Aucun effet n'est démontré sur les clients. Options : (a) `null` partout, pour l'uniformité avec le 401 ; (b) ne rien changer. Recommandation : (b).
3. **#1347.** Une facture de plus de 24 576 octets ne peut pas être lue par `kesh_facture`, qui n'accepte que `id`. Options : (a) `limit` et `offset` facultatifs sur les lignes ; (b) une sortie résumée ; (c) garder le refus. Recommandation : (a), à deux conditions : sans argument, une facture qui passe aujourd'hui reste rendue entière ; le nombre total de lignes paraît toujours. `kesh_facture_fournisseur` est à examiner de même.

## Notes de version

- Le journal d'audit et son export nomment « clé du serveur MCP » l'auteur d'un appel d'agent, y compris pour les entrées déjà écrites (#1057).

## Essais joués

- Rouge de #1057, avec la conversion de #1130 en place : 69 essais, 68 verts et le test neuf de #1057 rouge (`user` au lieu de `mcp_key`). Ce passage couvre #1130, #1132, #759 (point 3) et le test de #1126.
- Après #1057 : 87 essais, 86 verts ; le rouge était une assertion du test neuf (le type d'entité porte le même libellé). Assertion corrigée, `audit_log_e2e` seul : 19 sur 19.
- La garde `aucune_fonction_ne_recoit_la_cle_a_part_de_son_utilisateur` n'a pas été jouée sur l'ancien code. Son motif, rejoué à la relecture, y trouve douze fichiers de plus que la liste close.
- Écran : 43 essais (page du journal, deux gardes i18n) ; `npm run check` sans erreur ; `lint-i18n-ownership` vert.
- **Capture manquante** : le journal d'audit avec les trois marques de la colonne *Auteur* (aucune, « clé API », « clé du serveur MCP »), à prendre par `audit-log.spec.ts`.
- Non joués : le contrôle `clippy`, l'E2E, le gate complet.

## Relecture

- P1 : 0/0/0/5. Corrigés : l'export de souveraineté et la limite d'avant la v0.17.5 dits au manuel et au guide, l'angle mort de la garde, le commentaire de `for_actor`. La capture reste à prendre. Questions #1840, #1841 et #1347 réécrites.
