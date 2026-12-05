# Epic 82 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et la préparation suit la proposition de la conception en attendant.

## Choix

- **C-82-0-1** (kickoff, 2026-12-05) — Le geste « attributs de ligne » (82-2) **appelle** la fonction de décision
  des gels de l'Epic 88 (`freezes::edit_permission`, gestes `VatAttributes` et `OtherAttributes`, 88-2 AC-5) au lieu
  de réécrire un contrôle des verrous de période et des exercices clos. Motif : l'Epic 88 a déjà écrit cette fonction
  pour ce geste et ne l'écrit pas lui-même (« pour qu'il n'existe pas deux fois ») ; une seconde table des gels
  serait ce que 88-2 supprime. Conséquence : le développement de 82-2 attend que l'Epic 88 soit dans `main` ou
  fusionné dans `epic/82-saisie-recodage`. Alternative écartée : contrôler en 82-2 le seul verrou de période et
  l'exercice clos (lettre de la conception, 2.2), puis rebrancher à la fusion de 88 — deux tables le temps d'un epic,
  et un rebranchement qui changerait le comportement d'un geste publié. Réversible avant le développement.
- **C-82-0-2** (kickoff, 2026-12-05) — Plafond de la story de solde fixé à **3 issues** (epic sans migration, plus
  petit que l'Epic 81, plafond 4 ; même plafond que l'Epic 88). Réversible au kickoff suivant.
- **C-82-0-3** (kickoff, 2026-12-05) — La branche de l'epic part de `epic/tva-1-codes` (Epic 81 non terminé) et s'y
  empile : les fiches se valident contre le modèle de l'Epic 81 tel qu'il est sur sa branche et dans ses fiches
  ouvertes, et chaque fiche nomme les stories de l'Epic 81 dont elle dépend ; l'étape 0 du développement relit ces
  dépendances au code. Alternative : attendre la fin de l'Epic 81 pour écrire les fiches ; écartée (consigne de
  préparation).

## Questions produit

- **Q-82-0-1** — Publier les Epics 81 et 82 dans la même release (conception § 13, question 13) ? La préparation le
  suppose possible : 82 est sans migration et ne se publie pas sans 81.
- **Q-82-0-2** — Ordre des Epics 82 et 88 : 82-2 a besoin de `edit_permission` (88-2). Faut-il fusionner l'Epic 88
  avant 82 dans `main`, ou fusionner `epic/tva-8-gels` dans la branche de l'Epic 82 au démarrage de 82-2 ?
