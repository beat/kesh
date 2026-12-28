# Story 125-6 : pièces et PDF d'origine (lot 5F)

Status: review

Sept issues, code lu à `af9bd05d3`. Ni migration, ni route, ni champ d'API. Deux corrections d'affichage : #2314 et le lien de #1730.

| Issue | Prio | Verdict |
|---|---|---|
| #1738 | P3 | mesurée ; pas d'optimisation |
| #1730 | P4 | corrigée : documentation, et un lien par facture |
| #1497 | P4 | corrigée, essai seulement |
| #2314 | P3 | corrigée pour l'affichage |
| #2315 | sans | question au mainteneur |
| #2286 | sans | question au mainteneur |
| #2316 | sans | question au mainteneur |

## #1738 : le coût des icônes de justificatif au grand livre

Mesure par un essai jetable, non versionné : base éphémère, données inventées réparties sur trois ans, chaque écriture avec au moins un justificatif, page de 500 lignes. Médianes de neuf passages, en deux essais. Binaire non optimisé et station chargée, ce qui ralentit ; base en mémoire, plus rapide qu'un disque de serveur ; ni avoir, ni décompte, ni transition de TVA dans les données. Seuls les ordres de grandeur comptent.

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

Chaque document fournisseur de la liste porte maintenant un lien vers sa facture. Celui de l'en-tête mène toujours à la première. Une facture du groupe sans document n'est pas dans la liste.

## #1497 : l'essai qui compare le contrôle et le rendu

L'essai `le_controle_et_le_rendu_s_accordent` ne tirait que des commentaires et zéro à trois taux de TVA. Il couvre maintenant aussi les titres, quatre et sept taux au seuil exact (44 lignes tiennent, 45 non), zéro à sept taux dans les 600 pièces engendrées, et une pièce à trente-deux taux dont le bloc de fin occupe seul sa page.

Deux défauts posés exprès, puis retirés, montrent ce qu'il gagne : l'un décale d'une ligne l'impression des titres, l'autre supprime le cas du bloc de fin seul sur sa page. Dans les deux, le contrôle accepte une pièce que le rendu refuse. Le nouvel essai voit les deux ; l'ancien n'en voyait aucun.

La durée passe d'environ 71 s à 13 s, pour le même nombre de pièces. Les textes longs sont plus courts et plus rares, et les 600 pièces engendrées se dessinent sans QR ni fichier ; les pièces écrites gardent le rendu entier.

Depuis la correction #1374, la place laissée à une ligne ne dépend plus du nombre de taux : l'essai le vérifie, il n'a révélé aucun défaut.

## #2314 : un identifiant repris après une restauration

L'essai `identifiant_repris_apres_restauration_ni_document_faux_ni_montant_faux` rejoue les cinq conditions de l'issue, pour une facture client et une facture fournisseur, avec une vraie sauvegarde relue et restaurée (sans passer par l'archive ni la route).

- **Défaut** : l'écriture de l'ancienne transition montrait la nouvelle facture, ou son document.
- **Correction**, dans la seule liste des justificatifs : une facture n'est plus montrée si elle est plus récente que la trace de la transition **et** si sa création suit cette trace dans le journal d'audit. Les deux signes ensemble, pour ne jamais écarter un justificatif juste : l'heure seule se tromperait si l'horloge du serveur a reculé, l'ordre du journal seul si une sauvegarde a rendu la facture.
- **Montants** : inchangés, et justes pour une facture de même forme que l'ancienne (mêmes corrections, restes et transfert au règlement qu'une facture témoin). L'essai ne relit pas les décomptes.

**Ce qui reste**

- Si l'horloge a reculé entre la transition et la nouvelle facture, ou si la trace de sa création manque, le document faux reste montré.
- Le dépôt de la TVA lit toujours l'ancienne trace. Lu au code, non joué : une facture sans TVA différée qui hérite d'un identifiant pourrait être refusée dans un règlement groupé. C'est un refus, non un montant faux.
- Les autres traces d'audit retrouvées par identifiant ont la même faiblesse.

## Questions au mainteneur

**#2315 : voir dans la liste les factures qui attendent leur PDF d'origine.** Une facture émise par un autre outil peut s'enregistrer sans le PDF que le client a reçu. Seule sa page dit « Original manquant » ; il faut ouvrir les factures une à une pour savoir ce qui reste à joindre.

- (a) Une marque « Original manquant » dans la liste, et un filtre. Il faut un champ et un paramètre de plus à l'API, sans rien casser ni migrer.
- (b) La marque seule : utile pour une page, non pour des centaines de factures.
- (c) Rien.
- **Recommandation : (a)**, sur la même règle que la page, y compris pour une facture dont une correction a détaché l'original.

**#2286 : faut-il effacer du disque les fichiers que Kesh n'utilise plus ?** Kesh n'efface jamais un fichier du serveur. Trois sortes de fichiers y restent sans plus apparaître à l'écran :

- une pièce que l'utilisateur a effacée d'une écriture ;
- le PDF d'une facture revenue en brouillon après sa validation, que le client a peut-être déjà reçu ;
- le PDF d'origine d'une facture faite dans un autre outil, détaché par une correction, que le client a reçu lui aussi.

Les deux dernières peuvent être des pièces comptables, à garder dix ans dès la fin de l'exercice (art. 958f CO). Kesh ne sait pas distinguer une pièce à garder d'un fichier inutile. De plus, une sauvegarde complète n'emporte pas ces fichiers : une fois effacés, ils sont perdus. Et Kesh ne note pas sur le fichier depuis quand il ne sert plus.

- (a) Ne rien effacer, et le dire au manuel d'administration : quels fichiers restent, où, et pourquoi.
- (b) Un écran d'administrateur qui les liste, avec leur taille, sans rien effacer.
- (c) Un effacement par l'administrateur, limité aux exercices clos depuis plus de dix ans, après une archive de ces fichiers. Il faut d'abord noter la date où un fichier cesse de servir.
- **Recommandation : (a).** Le disque coûte peu, une pièce perdue ne se refait pas. À revoir si la place manque.

**#2316 : retirer un PDF d'origine joint par erreur.** Si l'on joint par erreur le PDF d'un autre outil à une facture créée dans Kesh, on peut le remplacer, mais non le retirer. Kesh ne produit alors plus ni le PDF ni la QR-facture de cette facture.

- (a) Un bouton « Retirer le PDF d'origine », pour une facture créée dans Kesh et jamais envoyée par e-mail. Le PDF retiré reste gardé avec l'écriture : rien n'est effacé. Refusé dans les mêmes cas que le remplacement (exercice clôturé, période verrouillée, compte dont les écritures sont bloquées).
- (b) Rien : le manuel décrit déjà le contournement, qui ne marche que si Kesh avait produit son PDF avant.
- **Recommandation : (a)**. Si Kesh avait déjà produit son PDF, le reprendre tel quel plutôt que d'en produire un nouveau. Il faut une route de plus à l'API, sans migration.
- Trois suites à connaître. Dans un exercice clôturé, on peut joindre un PDF mais non le retirer : une erreur faite là reste. Et le PDF retiré devient une pièce de l'écriture, que l'utilisateur peut effacer tant que la période est ouverte. Si le PDF que Kesh avait produit a disparu du disque, le retrait serait refusé, avec le nom du fichier à remettre.

## Essais

- Essai du PDF et ses deux défauts posés exprès : vus tous les deux, essai vert en 13 s.
- #2314 : binaire `vat_mode_transitions_e2e` et essais des justificatifs de `kesh-report`, verts (228 avec l'essai du PDF). Avec un filtre sur l'heure seule, l'essai rougit quand l'horloge recule.
- Écran : 341 essais verts sur 12 fichiers, `check` et `lint-i18n-ownership` verts ; E2E `supplier-documents`, 11 sur 11. Capture de la fiche d'écriture jointe au dossier du lot.
- Non joués : clippy, l'E2E complet, le reste des binaires.

## Notes de version

- Après une restauration dans une installation neuve, l'écriture d'une transition de TVA ne montre plus le document d'une autre facture qui a repris le même identifiant (#2314).
- La fiche d'une écriture donne un lien vers la facture sous chaque document fournisseur, donc vers chaque facture d'un règlement groupé (#1730).
- API : le guide précise que `sourceDocument` ne nomme qu'une facture d'un règlement fournisseur groupé, et où lire toutes les pièces.
