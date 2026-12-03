# Epic TVA-8 — registre des choix autonomes

Mis à jour **par union** (jamais par écrasement) ; entrées `C-<story>-<k>` ; un numéro en double se renumérote.

## Kickoff

**C-kickoff-1 — Découpage de la partie « gels » en trois stories.**
Contexte : la conception place en 8.1 la colonne, la pose, la levée et le refus, et en 8.2 la fonction unique. Le
refus touche kesh-core, kesh-db (trois dépôts d'écriture), kesh-api (erreurs, lots), le frontend et la doc : plus de
cinq modules. Option retenue : 8.1 scindée en tva8-1a (bornes, pose, levée, écran ; la migration) et tva8-1b (refus
sur tous les chemins, inventaire) ; tva8-2 garde la fonction unique et la cause affichée. Alternatives écartées : une
story 8.1 unique (règle de splitting préventif) ; fusionner 8.1b et 8.2 (même raison). Réversible : oui (découpage).

**C-kickoff-2 — Le geste « attributs de ligne » reste à TVA-2.**
Contexte : la conception le place en 2.2 (« socle du recodage et du gel des montants »), TVA-8.1 en dépendant. Option
retenue : TVA-8 ne l'écrit pas ; il fournit la fonction de décision qu'il appellera, et, d'ici là, le `PUT` d'une
écriture dont ni la date, ni les comptes, ni les montants ne changent reste permis sous gel des montants. Alternative
écartée : écrire le `PATCH` ici (doublon avec TVA-2.2). Réversible : oui.

**C-kickoff-3 — Une seule branche d'epic, stories en branches `story/tva8-…` dans le même worktree.**
Contexte : les trois stories s'enchaînent (1a → 1b → 2). Option retenue : un worktree, une branche par story partie
de la branche d'epic et fusionnée en `--no-ff`. Réversible : oui.

## Questions produit

*(à compléter par les fiches)*
