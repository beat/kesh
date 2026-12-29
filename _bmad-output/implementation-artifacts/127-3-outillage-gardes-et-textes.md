# Story 127-3 : outillage de test, gardes et textes

Status: review

*Fiche courte, écrite le 2026-12-29. Base : `fc7cfeab2`. Neuf issues P3 ou P4, et une phrase au manuel. Ni migration, ni règle comptable, ni changement de route ou de code d'erreur.*

| Issue | Sujet | Verdict |
|---|---|---|
| #549 | harnais des tests recopié | corrigée en partie (`refs`) : 21 fichiers branchés, le reste plus bas |
| #794 | prompts du serveur MCP, huit points | corrigée, sauf le point 7 (question 2) |
| #2031 | nom de la liste des absences admises | corrigée |
| #2222 | garde des noms de trois lettres | corrigée pour les catalogues (`refs`, question 1) |
| #2323 | programmes nommés à l'écran MCP | corrigée |
| #1138 | commentaire du retard | corrigée |
| #1086 | guillemets en bout de ligne | corrigée à l'écran, en français (`refs`, reste plus bas) |
| #912 | limites de l'avertissement de session | corrigée au manuel ; à fermer |
| #1217 | réaligner le compte analytique | corrigée |

## Gestes et tests

**#1217.** Le bouton *Enregistrer* était inactif tant que le choix ne changeait pas : il est toujours actif. Le serveur réalignait déjà une ligne divergente et n'écrivait rien si tout concordait. Quand rien ne change, l'écran le dit (`projects-reassign-nothing`, quatre langues) ; il compare la version rendue à la version envoyée, parce que la facture peut changer sans qu'aucune écriture change. Tests : `ProjectReassignDialog.test.ts` et `invoice-settlements-page.test.ts` (trois cas). Manuel adapté.

**#794.** Point 1 : un `prompts/get` sans `name`, ou dont les `params` ne sont pas un objet, entre au journal des accès (`prompts_get_journalise`). Si le journal ne peut pas s'écrire, une telle demande rend l'erreur interne (`-32603`) au lieu de `-32602`, comme toute autre demande de prompt : c'est la règle voulue. Le manuel d'administration dit maintenant « chaque demande de prompt, servie ou refusée ». Point 5 : une version n'est « servable » que si le nom du prompt est conforme (`un_nom_non_conforme_n_est_pas_servable`). Points 3, 4 et 6 : commentaires ; un refus inatteignable dit maintenant « (arguments) ». Points 2 et 8 : trois tests neufs sur un comportement déjà juste (`detail_d_un_texte_a_retours_chariot`, `refus_d_etat_sans_proposition_ni_standard`, `prompt_d_une_autre_societe_indiscernable_d_un_absent`).

**#2323.** L'écran ne nomme plus aucun programme tiers, sauf Docker, avec lequel Kesh s'installe. La garde G23 le vérifie sur toutes les clés de l'écran, par une liste des seuls noms admis : elle n'écrit le nom d'aucun programme. Angles morts : elle ne lit pas l'allemand, où tout nom commun prend la majuscule ; dans les trois autres langues, elle laisse passer un nom écrit en minuscules, en début de phrase, après « : » ou juste après un guillemet. Le journal d'audit dit maintenant « Prompt du serveur MCP demandé », et non « servi », puisqu'une demande refusée y paraît aussi (#794, quatre langues, manuel). Les noms des clés ne changent pas (`mcp-server-guarantee-tailscale`). Le manuel d'administration nomme encore des programmes tiers dans `le-serveur-mcp.tex` : non touché.

**#2222.** Une seconde liste d'empreintes, pour six noms de banques de trois lettres (non écrits ici), se cherche dans les quatre catalogues : `g26_aucun_nom_court_dans_les_catalogues`.

**#2031.** `ABSENCES_ADMISES_EPIC_37` devient `ABSENCES_ADMISES`. L'ancien nom reste dans le commentaire d'une migration appliquée, qui ne se modifie pas ; la constante le dit.

**#1138, #912.** Un commentaire ; une puce au chapitre *Premiers pas*. Pas de test.

**Phrase demandée au manuel** (suite de la fiche 125-10) : chapitre *Facturation*, § *Le code TVA d'une ligne*.

**#549.** `crates/kesh-api/tests/common/harnais.rs` porte la configuration, le serveur et le jeton. Les 21 fichiers branchés en avaient une copie identique. Quatre autres copies identiques restent, parce que d'autres lots modifient ces fichiers : `reconciliation_e2e`, `reconciliation_group_e2e`, `credit_card_e2e`, `bank_accounts_e2e`. Il reste 46 fichiers avec leur propre `forge_jwt`, dont ces quatre ; beaucoup diffèrent par l'horloge, les messages traduits ou le délai de la base. Ils se branchent au fil des stories qui les touchent.

**#1086.** Mesure : 335 messages français portent des guillemets. Leur texte est répété en repli sur environ 930 lignes de code, et des centaines de lignes de test le comparent. Modifier le catalogue aurait donc touché tout le dépôt. Les espaces deviennent insécables quand Kesh compose le dictionnaire de l'écran (`I18nBundle::all_messages`), en français seulement ; tout message futur en profite. Test : `guillemets_du_dictionnaire_francais_insecables`. **Reste** : les textes que le serveur compose lui-même (messages d'erreur, PDF, courriels, exports), les textes de repli, et les autres langues.

## Questions

1. **#2222.** Un nom de banque cité en exemple dans un manuel, un test ou un commentaire tombe-t-il sous la règle des noms de tiers ? (a) Oui : les remplacer par des noms fictifs et étendre la garde ; (b) non : la garde reste aux catalogues. Recommandation : (b), l'exemple d'une vraie banque aide le lecteur.
2. **#794, point 7.** Une proposition de prompt peut attendre jusqu'à 50 s le verrou de la société, comme un dépôt d'envoi. (a) Laisser ; (b) borner l'attente et rendre une erreur à l'agent, pour les deux gestes. Recommandation : (a), aucun cas n'a été observé.

## Essais

Joués dans l'arbre de travail, avant les commits.

- **Rust, sans les correctifs** : 11 tests, 5 rouges, les cinq attendus : journal du prompt sans nom, nom non conforme, G23, noms courts (un nom planté dans le catalogue), guillemets. Les 6 verts comptent les trois tests d'un comportement déjà juste.
- **Rust, avec les correctifs** : 351 sur 351. Joués en entier : `kesh-i18n`, `textes_coherents`, les deux binaires des prompts MCP, `i18n_e2e`, `spa_resilience`, `i18n_cles_au_catalogue`, `rejeu_interblocage_e2e`. Pour les vingt autres fichiers branchés sur le harnais, un seul test chacun. Trois imports inutiles retirés ensuite ; les trois fichiers rejoués : 3 sur 3, sans avertissement.
- **Front** : 2 rouges sur 15 sans le correctif de #1217 ; puis 1289 sur 1289 (comptes analytiques, serveur MCP, gardes partagées ; `sitesTotal` à 6829). `npm run check` : 0 erreur. `npm run lint-i18n-ownership` : vert.
- **Après la relecture P1** (3 MEDIUM et 6 LOW : tous corrigés, sauf L4, règle voulue dite plus haut), sans les correctifs : 2 rouges sur 4 en Rust (`params` non objet ; G23, un nom inventé planté au catalogue) et 1 sur 65 à l'écran (la facture seule change). Avec : `textes_coherents` et `mcp_prompts_e2e` en entier, 109 sur 109 ; écran 288 sur 288 ; `npm run check` : 0 erreur. L'expression régulière de `fiscal-years.spec.ts` a été essayée hors de Playwright : l'ancienne ne reconnaît pas l'espace insécable, la nouvelle oui.
- **Non joués** : clippy, le gate complet, la suite E2E, la génération des PDF. L'effet des espaces insécables n'a pas été vu à l'écran.

Specs E2E adaptées, à jouer à l'intégration : `project-reassignment.spec.ts` et `fiscal-years.spec.ts` (une expression régulière sur un `title` à guillemets, que l'espace insécable de #1086 aurait fait rougir). Recherche faite sur toutes les specs : aucune autre ne compare par expression régulière un texte du dictionnaire à guillemets. #1086 ne change aucune espace devant « : », « ? » ou « ! ».

À capturer : fiche d'une facture, *Changer le compte analytique* à l'ouverture (*Enregistrer* actif), puis l'avis « Rien à changer » ; écran du serveur MCP, introduction et « Ce que le filtre ne garantit pas » ; notice d'une clé MCP neuve.

## Notes de version

- Compte analytique d'une facture : *Enregistrer* est toujours actif. Garder le compte actuel remet à ce compte les lignes d'écriture qui en portent un autre ; si aucune ne diffère, Kesh le dit et n'écrit rien.
- Serveur MCP : une demande de prompt mal formée est maintenant inscrite au journal d'audit, où l'action s'appelle « Prompt du serveur MCP demandé ». L'écran du serveur MCP ne nomme plus de programmes tiers.
- En français, un guillemet ne se retrouve plus seul en fin ou en début de ligne dans les textes de l'écran.
- Manuel de l'utilisateur : les limites de l'avertissement avant la fermeture de la session, et le code TVA d'une ligne sans compte quand le compte de produit par défaut change.
