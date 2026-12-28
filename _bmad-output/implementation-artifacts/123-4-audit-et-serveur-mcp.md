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
- Reste sans marque : la consultation d'un rapport d'avant la v0.17.5, dont le détail ne dit pas le canal.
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

1. **#1840.** Le refus d'une version non servie répond en texte, alors que le protocole demande du JSON pour la réponse à une requête (Transports, *Sending Messages to the Server*, point 5). Options : (a) erreur JSON-RPC `-32600`, `id` nul, même statut 400 ; (b) garder le texte et le documenter. Recommandation : (a).
2. **#1841.** Les erreurs `-32700`, `-32600` et `-32603` du transport n'ont pas d'`id`, alors que JSON-RPC § 5 demande `null` pour les deux premières, et que le 401 le porte déjà ; le schéma MCP, lui, ne prévoit pas `null`. Options : (a) `null` partout, sauf le 403, que la page Transports décrit sans `id` ; (b) ne rien changer. Recommandation : (a).
3. **#1347.** Une facture de plus de 24 576 octets ne peut pas être lue par `kesh_facture`. Options : (a) `limit` et `offset` sur les lignes, avec leur nombre total ; (b) une sortie résumée ; (c) garder le refus. Recommandation : (a).

## Notes de version

- Le journal d'audit et son export nomment « clé du serveur MCP » l'auteur d'un appel d'agent, y compris pour les entrées déjà écrites (#1057).

## Essais joués

- Rouge de #1057, avec la conversion de #1130 en place : 69 essais, 68 verts et le test neuf de #1057 rouge (`user` au lieu de `mcp_key`). Ce passage couvre #1130, #1132, #759 (point 3) et le test de #1126.
- Après #1057 : 87 essais, 86 verts ; le rouge était une assertion du test neuf (le type d'entité porte le même libellé). Assertion corrigée, `audit_log_e2e` seul : 19 sur 19.
- La garde `aucune_fonction_ne_recoit_la_cle_a_part_de_son_utilisateur` n'a pas été vue rouge sur l'ancien code ; sa sonde contrôle le motif.
- Écran : 43 essais (page du journal, deux gardes i18n) ; `npm run check` sans erreur ; `lint-i18n-ownership` vert.
- Non joués : le contrôle `clippy`, l'E2E, le gate complet.
