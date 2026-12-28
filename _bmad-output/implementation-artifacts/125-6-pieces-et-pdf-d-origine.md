# Story 125-6 : pièces et PDF d'origine (lot 5F)

Status: review

Sept issues, code lu à `af9bd05d3`. Aucun changement de comportement : ni migration, ni route, ni champ d'API.

| Issue | Prio | Verdict |
|---|---|---|
| #1738 | P3 | mesurée ; pas d'optimisation |
| #1730 | P4 | corrigée par la documentation, seconde piste de l'issue |
| #1497 | P4 | corrigée, essai seulement |
| #2314 | P3 | reproduite par un essai ; correctif proposé, non écrit |
| #2315 | sans | question au mainteneur |
| #2286 | sans | question au mainteneur |
| #2316 | sans | question au mainteneur |

## #1738 : le coût des icônes de justificatif au grand livre

Mesure par un essai jetable, non versionné : base éphémère, données inventées réparties sur trois ans, chaque écriture avec au moins un justificatif, page de 500 lignes. Médianes de neuf passages, en deux essais. Binaire non optimisé et station chargée : seuls les ordres de grandeur comptent.

| Temps, sans puis avec les justificatifs | 1 460 écritures sur la période | 19 064 écritures sur la période |
|---|---|---|
| Compte très mouvementé | 119 → 216 ms ; 81 → 134 ms | 728 → 1170 ms ; 731 → 1203 ms |
| Compte peu mouvementé | 8 → 51 ms ; 5 → 44 ms | 12 → 466 ms ; 7 → 462 ms |
| Tous les comptes | 614 → 654 ms ; 395 → 478 ms | 3243 → 3723 ms ; 3379 → 3485 ms |
| Lecture des justificatifs seule | 65 ms ; 35 ms | 456 ms ; 524 ms |

Le coût suit le nombre d'écritures de la **période**, non celui de la page, comme le dit l'issue. Il ne se remarque pas au volume d'une petite entreprise. Vers 19 000 écritures par an, il ajoute environ une demi-seconde, sensible surtout sur un compte peu mouvementé.

**Décision : ne rien changer.** Si de tels volumes se présentent, ne lire que les justificatifs des écritures de la page rendue : 38 à 68 ms mesurés pour 500 écritures, aux deux volumes. Le plan d'exécution de la requête n'a pas été obtenu.

## #1730 : le règlement fournisseur groupé

Depuis la story 120-7c, la fiche d'une écriture montre tous les documents d'un règlement groupé, dans *Pièces justificatives*. Seul le champ `sourceDocument` de l'API n'en nomme qu'un. Le guide de l'API et les commentaires des deux fonctions renvoient maintenant de ce champ vers `GET /journal-entries/{id}/documents`. Le champ ne change pas.

Reste à l'écran : le lien « Facture fournisseur … » en tête de fiche ne mène qu'à la première facture du groupe.

## #1497 : l'essai qui compare le contrôle et le rendu

L'essai `le_controle_et_le_rendu_s_accordent` ne tirait que des commentaires et zéro à trois taux de TVA. Il couvre maintenant aussi les titres, quatre et sept taux au seuil exact (44 lignes tiennent, 45 non), zéro à sept taux dans les 600 pièces engendrées, et une pièce à trente-deux taux dont le bloc de fin occupe seul sa page.

Deux défauts posés exprès, puis retirés, montrent ce qu'il gagne : l'un décale d'une ligne l'impression des titres, l'autre supprime le cas du bloc de fin seul sur sa page. Dans les deux, le contrôle accepte une pièce que le rendu refuse. Le nouvel essai voit les deux ; l'ancien n'en voyait aucun. La durée ne monte pas : 76 s contre 83 s pour l'ancien, dans le même passage.

Depuis la correction #1374, la place laissée à une ligne ne dépend plus du nombre de taux : l'essai le vérifie, il n'a révélé aucun défaut.

## #2314 : un identifiant repris après une restauration

L'essai `identifiant_repris_apres_restauration_le_document_est_faux_les_montants_justes` rejoue les cinq conditions de l'issue, pour une facture client et une facture fournisseur, avec une vraie sauvegarde relue et restaurée (sans passer par l'archive ni la route).

- **Confirmé** : l'écriture de l'ancienne transition montre la nouvelle facture, ou son document.
- **Montants justes** : la facture qui hérite et une facture témoin donnent les mêmes corrections, les mêmes restes et le même transfert au règlement. L'essai ne relit pas les décomptes eux-mêmes.
- L'essai fixe le défaut constaté. Au correctif, ses deux assertions sur les documents se retournent.

**Correctif proposé, à décider** (la lecture des transitions sert aussi à la TVA) :

- **(a), recommandé** : ignorer une trace de transition plus ancienne que la facture qu'elle nomme (`created_at` des deux, que la restauration garde). Aux deux lectures : les justificatifs et le dépôt de la TVA. Aucune migration, et les installations déjà restaurées en profitent.
- (b) Garder les compteurs dans la sauvegarde. Plus large, car toute trace d'audit d'une pièce supprimée est concernée ; mais le format de la sauvegarde change, et rien n'est réparé pour les sauvegardes existantes.
- (c) Ne rien changer : le cas est rare et ne fausse aucun montant.

## Questions au mainteneur

**#2315 : voir dans la liste les factures qui attendent leur PDF d'origine.** Une facture émise par un autre outil peut s'enregistrer sans le PDF que le client a reçu. Seule sa page dit « Original manquant » ; il faut ouvrir les factures une à une pour savoir ce qui reste à joindre.

- (a) Une marque « Original manquant » dans la liste, et un filtre. Il faut un champ et un paramètre de plus à l'API, sans rien casser ni migrer.
- (b) La marque seule : utile pour une page, non pour des centaines de factures.
- (c) Rien.
- **Recommandation : (a)**, sur la même règle que la page, y compris pour une facture dont une correction a détaché l'original.

**#2286 : effacer du disque les fichiers que Kesh n'utilise plus.** Une pièce effacée dans Kesh disparaît de l'écran, mais son fichier reste sur le disque du serveur, lisible par qui y accède. C'est voulu : Kesh n'efface jamais un fichier. Une base restaurée depuis un dump peut encore avoir besoin de ces fichiers ; une sauvegarde complète de Kesh, non, puisqu'elle porte les siens.

- (a) Un geste réservé à l'administrateur : Kesh montre d'abord le nombre et la taille des fichiers inutilisés depuis au moins 90 jours, puis les efface après confirmation, avec une trace au journal d'audit.
- (b) Le même écran, sans effacement : la liste seulement, l'administrateur efface lui-même.
- (c) Rien, et le dire au manuel d'administration.
- **Recommandation : (a), plus tard et dans une story à part**, avec une sauvegarde complète exigée juste avant. Un délai règle aussi le cas d'un envoi en cours, car Kesh réécrit le fichier à chaque envoi et en rajeunit la date. En attendant, (c).

**#2316 : retirer un PDF d'origine joint par erreur.** Si l'on joint par erreur le PDF d'un autre outil à une facture créée dans Kesh, on peut le remplacer, mais non le retirer. Kesh ne produit alors plus ni le PDF ni la QR-facture de cette facture.

- (a) Un bouton « Retirer le PDF d'origine », pour une facture créée dans Kesh et jamais envoyée par e-mail. Le PDF retiré reste gardé avec l'écriture : rien n'est effacé. Refusé dans les mêmes cas que le remplacement (exercice clôturé, période verrouillée, compte gelé).
- (b) Rien : le manuel décrit déjà le contournement, qui ne marche que si Kesh avait produit son PDF avant.
- **Recommandation : (a)**. Si Kesh avait déjà produit son PDF, le reprendre tel quel plutôt que d'en produire un nouveau. Il faut une route de plus à l'API, sans migration.

## Essais

- Sur l'état final du code : `le_controle_et_le_rendu_s_accordent` et `identifiant_repris_apres_restauration_le_document_est_faux_les_montants_justes`, 2 sur 2 verts.
- Non joués : clippy, E2E, le reste des binaires. Aucun fichier de l'écran touché, donc aucune capture.

## Notes de version

Rien de visible pour l'utilisateur.

- API : le guide précise que `sourceDocument` ne nomme qu'une facture d'un règlement fournisseur groupé, et où lire toutes les pièces.
