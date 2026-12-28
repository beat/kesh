# Story 124-7 : dette du serveur MCP

Status: review

*Fiche courte, écrite le 2026-12-28. Base : `fb5b2a22a`. Huit issues P3, des listes de points relevés aux revues de l'Epic 32. Ni migration, ni règle comptable, ni changement de l'API ou du contrat MCP.*

Trois règles inchangées : le serveur MCP n'écrit rien dans les livres, un envoi attend l'approbation d'un Administrateur, une clé ne lit que ses portées.

| Issue | Sujet | Verdict |
|---|---|---|
| #768 | validation avant envoi | corrigée ; point 1 déjà réglé (Story 33-6) |
| #749 | listes, échéancier | corrigée |
| #765 | table des envois | corrigée ; quatre points déjà réglés |
| #783 | prompts en base | corrigée |
| #773 | écran des envois | corrigée, sauf le point 5, soumis |
| #781 | outils de lecture | manuel corrigé ; point 1 soumis |
| #786 | catalogue des prompts | corrigée, sauf le point 4, soumis |
| #738 | couche de services | corrigée |

## Gestes et tests

**#768.** Si la réponse du `COMMIT` d'un dépôt se perd, Kesh relit la base : l'envoi enregistré rend son numéro, au lieu d'une erreur et d'une seconde entrée au journal. La proposition d'un prompt avait le même défaut. Tests : `depot_enregistre_dont_la_reponse_se_perd`, `depot_non_enregistre_rend_une_erreur`, `proposition_dont_la_reponse_du_commit_se_perd`, par un relais TCP devant MariaDB (`tests/common/relais.rs`). Aussi : `"content": null` vaut « tel quel », et une purge en échec n'empêche pas le dépôt.

**#749.** Le total et la page se lisent dans une transaction, pour les neuf listes qui avaient le défaut : factures fournisseur, factures, contacts, écritures, produits, journal d'audit, règles de réconciliation, avoirs, lots de paiement. Test : `total_et_page_d_une_seule_vue`, sur les quatre premières. **Limite** : la recherche par mots échappe à cette vue, l'index plein texte ne la suivant pas. Restent hors : les imports bancaires, et l'échéancier, qui lit page et résumé en parallèle (choix écrit). S'ajoutent des tests de l'ordre des refus et du résumé filtré.

**#765, #783 (point 4).** Les jointures vers la clé et l'utilisateur vérifient la société : une ligne incohérente ne montre plus un nom d'une autre société. Tests : `liste_et_detail_sans_nom_d_une_autre_societe`, `historique_sans_nom_d_une_autre_societe`.

**#783.** Chaque refus de la base est attribué à sa contrainte ; les écritures simultanées ont leur test ; la garde lexicale lit `'\''`.

**#773.** Aucun geste pendant un rechargement ; *Rétablir* retire le refus du texte modifié ; l'adresse n'accepte que des chiffres. Manuel : effacement au dépôt, écritures de droite à gauche, blancs.

**#781, #786, #738.** Manuel ; `portee()` et `arguments()` retirés du catalogue (réponse identique) ; `#[must_use]` sur `Rapport` ; tests de l'ordre des refus et de la trace en échec.

## Questions soumises

1. **#773, point 5** : un envoi validé puis échu s'affiche « Échu » sans dire qu'il a été validé, et « Contenu effacé » avant l'effacement réel.
2. **#781, point 1** : la consultation d'un rapport est tracée même si la réponse, trop grande, est ensuite refusée.
3. **#786, point 4** : outils, envois et prompts partagent trois connexions de lecture.

## Essais

Joués dans l'arbre de travail, avant les commits.

- **Rust, sans le correctif de comportement** : 36 tests, 5 rouges, les cinq attendus (dépôt, proposition, vue unique, deux jointures) ; 31 verts, dont les tests qui figent un comportement déjà juste.
- **Rust, avec le correctif** : 81 tests, 80 verts. Le seul rouge, sur les écritures filtrées par mots, a montré la limite de l'index plein texte. Le test filtre depuis par date : rejoué avec deux voisins, 3 sur 3. Sa variante par date n'a pas été vue rouge pour les écritures.
- **Front** : 3 rouges sur 49 sans le correctif, puis 49 sur 49. Avec les autres écrans du serveur MCP et une garde de clés : 91 sur 91. `npm run check` : 0 erreur. `npm run lint-i18n-ownership` : vert.
- **Non joués** : clippy, le gate complet, la suite E2E, la génération des PDF, la garde `sitesTotal` (aucun appel de traduction ajouté).

À jouer à l'intégration : `frontend/tests/e2e/mcp-sends.spec.ts` (modifiée). À capturer : le détail d'un envoi pendant un rechargement, boutons inactifs ; puis après *Rétablir*, sans message.

## Notes de version

- Serveur MCP : quand la connexion à la base se coupe au moment d'enregistrer un envoi ou une proposition de prompt, l'agent reçoit le vrai résultat, et le journal d'audit ne porte plus deux entrées pour un même appel.
- Listes : le total affiché et les lignes de la page viennent du même instant, sauf pour une recherche par mots.
- Écran des envois : les boutons sont inactifs pendant un rechargement, et *Rétablir* retire le message d'erreur du texte modifié.
