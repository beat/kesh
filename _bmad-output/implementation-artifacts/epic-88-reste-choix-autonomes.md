# Epic 88 (reste) — registre des choix autonomes et des questions produit

Registre du reste de l'Epic 88 (8.3, 8.4, 8.5) ; celui de la partie « gels » est `epic-88-choix-autonomes.md`. Mis à
jour **par union** (une entrée par choix, `C-<story>-<k>` ; un numéro en double se renumérote).

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-8-reste` partie de la tête de `epic/tva-4-depots`
  (`75f6a73c5`) ; l'Epic 85 s'y reprend avant 88-3a ; 88-4 se développe sur la branche qui porte tous les epics de la
  TVA (sinon le manuel décrirait du code absent).
- **C-0-2** (kickoff) — Registre propre au reste (ce fichier), pour que la branche de release des Epics 81 à 83, qui
  porte la partie « gels », ne se fusionne pas en conflit avec lui.
- **C-0-3** (kickoff) — Les colonnes de type de prix sont **posées par l'Epic 85** (conception : « colonnes posées en
  5.2 ») ; le fichier d'epic déclare les noms attendus. Si, à l'étape 0 de 88-3a, une colonne manque (par exemple le
  type par ligne, que la décision du 2026-12-06 exige : « la ligne garde le prix tel qu'il est saisi »), 88-3a porte
  une migration DDL non breaking pour la seule colonne manquante, et l'écrit (P1–P8).
- **C-0-4** (kickoff) — **Type d'une ligne** : celui de l'article ; une ligne libre prend le défaut du document,
  recopié de la convention de l'année à la création de la pièce ; modifiable en brouillon ; figé à la validation.
- **C-0-5** (kickoff) — **Arrondi** : la TVA se calcule **par ligne**, arrondie au centime (`line_vat_amount` pour une
  ligne HT, `vat_from_gross` pour une ligne TTC), et le pied somme les lignes par taux : le montant par taux est ainsi
  au centime ; puis le total à payer s'arrondit aux 5 centimes par le réglage existant. Motif : la conception (8.3 :
  « arrondi par ligne »), l'exigence FR55 du PRD et le code actuel (`line_vat_amount`, « arrondi par ligne (FR55) ») ;
  aucune facture HT existante ne change de montant. Alternative écartée : TVA calculée sur la base agrégée de chaque
  taux, qui changerait les totaux de factures existantes (changement de contrat). Question Q-0-1.
- **C-0-6** (kickoff) — 88-4 est une **liste de contrôle par epic** (81, 82, 83, 84, TVA-4b, 85, 86, 87, 88), chaque
  point vérifié contre le code (ligne lue) ; #1692 n'est pas refaite (soldée par l'Epic 83, story 83-6), seulement
  relue.
- **C-0-7** (kickoff) — Quatre stories, solde compris ; plafond du solde : 3 issues (fixé au kickoff de la partie
  « gels »).

## Questions produit (tranchées en attendant la réponse du mainteneur)

- **Q-0-1** — **Arrondi par ligne ou par taux** : la décision du 2026-12-06 dit « arrondi au centime par taux » ; la
  conception (8.3) dit « arrondi par ligne » et le code suit FR55. Nous lisons « par taux » comme « le montant de TVA de
  chaque taux, au centime » — ce que donne la somme des lignes arrondies (C-0-5). Si le mainteneur veut le calcul sur la
  base agrégée, ce serait un changement de contrat (totaux des factures existantes), à traiter dans une story à part.
- **Q-0-2** — **Ligne TTC d'un code sans taux** (exonéré, exclu, hors champ) : brut = net, aucune TVA extraite ; la
  ligne s'affiche sans TVA.
- **Q-0-3** — **Listes de prix** et plusieurs types par article : reportées (décision du 2026-12-06) ; 88-5 ouvre
  l'issue si elle n'existe pas.

### Choix des fiches (reportés par union)

*(à reporter par l'orchestrateur après chaque fiche et chaque passe)*
