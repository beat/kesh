# Epic 88 (reste) — registre des choix autonomes et des questions produit

Registre du reste de l'Epic 88 (8.3, 8.4, 8.5) ; celui de la partie « gels » est `epic-88-choix-autonomes.md`. Mis à
jour **par union** (une entrée par choix, `C-<story>-<k>` ; un numéro en double se renumérote).

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-8-reste` partie de la tête de `epic/tva-4-depots`
  (`75f6a73c5`) ; l'Epic 85 s'y reprend avant 88-3a ; 88-4 se développe sur la branche qui porte tous les epics de la
  TVA (sinon le manuel décrirait du code absent).
- **C-0-2** (kickoff) — Registre propre au reste (ce fichier), pour que la branche de release des Epics 81 à 83, qui
  porte la partie « gels », ne se fusionne pas en conflit avec lui.
- **C-0-3** (kickoff, récrit le 2026-12-10 après lecture du fichier de l'Epic 85) — Les colonnes de type de prix et de
  règle d'arrondi sont **posées par l'Epic 85** (`price_type` des articles et des lignes, `vat_rounding` des factures
  et avoirs, `default_product_price_type`) ; ce reste suit ses noms. *Première rédaction : noms supposés
  `prices_include_vat` par article et par ligne ; remplacés.*
- **C-0-4** (kickoff, récrit) — **Type d'une ligne** : celui de l'article ; une ligne libre prend `gross` si la
  convention de l'année est TVA comprise (`vat_years.prices_include_vat`), sinon `net` ; modifiable en brouillon ; figé
  à la validation.
- **C-0-5** (kickoff, récrit) — **Arrondi** : celui de l'Epic 85 — au centime **par taux** pour une pièce neuve
  (`vat_rounding = per_rate`), par ligne pour une pièce existante (`per_line`, montants inchangés) — puis le total aux
  5 centimes ; 8.3 implémente la branche `gross` déclarée par 85-3, sa signature telle quelle. *Première rédaction :
  arrondi par ligne pour tout, motivé par FR55 ; remplacée, l'Epic 85 ayant figé la règle sur la pièce, ce qui laisse
  les pièces existantes inchangées.*
- **C-0-6** (kickoff) — 88-4 est une **liste de contrôle par epic** (81, 82, 83, 84, TVA-4b, 85, 86, 87, 88), chaque
  point vérifié contre le code (ligne lue) ; #1692 n'est pas refaite (soldée par l'Epic 83, story 83-6), seulement
  relue.
- **C-0-8** (orchestrateur, 2026-12-10) — **Affichage HT ou TTC de la société** (plan, point 13, seconde moitié ;
  porté par 8.3 selon l'interface de l'Epic 85) : l'Epic 85 ne pose pas sa colonne. Demande faite pour qu'il l'ajoute
  à sa migration (`company_invoice_settings.price_display VARCHAR(8) NOT NULL DEFAULT 'net'`, `net` ou `gross`), qui
  n'est pas encore développée ; à défaut, 88-3a pose une migration DDL non breaking pour elle seule (P1–P8) et la
  release du reste devient `b`.
- **C-0-9** (orchestrateur, validation P1 de 88-3a, C-3a-3) — **C-0-4 précisé** : la convention de l'année ne
  s'applique qu'**à l'écran** (préremplissage d'une ligne libre) ; à l'API, une ligne sans `priceType` reste `net`, et
  une ligne créée par `productId` reprend le type de l'article (85-4a). Motif : ne pas changer le sens d'un appel
  existant de l'API selon un réglage de l'année.
- **C-0-12** (orchestrateur, 2026-12-10, fichier de l'Epic 85 relu à `f8012b658`) — **C-0-8 résolu** : l'Epic 85 pose
  `company_invoice_settings.price_display` dans sa migration ; il déclare aussi `pied_des_lignes_ttc(lignes, regle)`,
  les sous-groupes HT et TTC d'un taux arrondis chacun puis additionnés, et `repartir_au_plus_fort_reste` générique.
  **Aucune migration dans ce reste** ; la release du reste est de type `c`.
- **C-0-13** (orchestrateur, validation P2 de 88-3a) — Signal de découpage de 88-3a (HIGH en P1 puis HIGH résiduel en
  P2) **déclaré, non suivi** : la sévérité totale baisse (2 HIGH et 5 MEDIUM, puis 1 HIGH et 2 MEDIUM), le HIGH résiduel
  est un oubli de propagation du même symptôme (comparateurs `is_no_op_change`), non une dispersion. Couture 88-3a1
  (kesh-core) / 88-3a2 (db, api, MCP, réglage) écrite à la fiche ; elle s'applique si la P3 rend encore un MEDIUM ou plus
  né d'une remédiation.
- **C-0-14** (orchestrateur, validation P1 de 88-3b) — 88-3b reste une seule story (quinze AC, quatre zones, règle de
  découpage non déclenchée) ; couture 88-3b1 (saisie) / 88-3b2 (affichage) écrite à la fiche, appliquée seulement si la
  sévérité stagne ou remonte.
- **C-0-15** (orchestrateur, après la validation P4 de 88-3a) — **Découpage de 88-3a appliqué** (règle de splitting
  préventif, non-convergence réelle) : P1 2 HIGH + 5 MEDIUM, P2 1 HIGH + 2 MEDIUM, P3 3 MEDIUM, P4 4 MEDIUM, dont des
  MEDIUM nés des remédiations P2 et P3 (recyclage, non des défauts d'origine neufs) ; la condition posée par C-0-13 est
  remplie. Couture de C-0-13 : **88-3a1 — le calcul pur** (`kesh-core` : branche `gross`, `per_line`/`per_rate`,
  sous-groupes HT/TTC, répartition par code au plus fort reste sur `brut_gross(code)`, vecteurs, mutations du calcul) et
  **88-3a2 — validation, API, MCP et réglage** (`kesh-db`, `kesh-api`, MCP, `docs/` : bases codées, avoirs, miroir SQL et
  parité, `total_amount`, levée de `PRICE_TYPE_NOT_SERVED`, `is_no_op_change`, `typePrix`, `priceDisplay`, inventaire,
  guide, notes de version), qui dépend de 88-3a1. Contenu validé réparti sans perte ni doublon (tables de correspondance
  dans les trois fiches) ; AC renumérotés par fiche, identifiants C-3a-* gardés. La couture ne laisse aucun montant faux :
  une ligne `gross` reste refusée à l'API jusqu'à 88-3a2 (C-3a1-1). 88-3a passe `split`, les deux fiches `drafted`, leur
  validation à reprendre. L'epic compte **cinq stories** (C-0-7 en disait quatre), toujours sous la borne de six.
- **C-0-10** (mainteneur, 2026-12-10) — Taux affichés en « 8,1 % » en français (virgule décimale), dans tout texte,
  écran, PDF, manuel et exemple (88-3b : pied de facture et PDF ; 88-4 : manuel).
- **C-0-11** (mainteneur, règle d'interface du 2026-12-10) — Un formulaire de quatre champs ou plus s'ouvre dans un
  panneau de la page, plus dans une fenêtre ; une fiche à historique a sa page entière ; une fenêtre de création rapide
  reste permise, réduite aux champs indispensables. S'applique à 88-3b (fiche d'article, réglages) ; 88-4 le décrit au
  manuel là où il décrit les écrans de la TVA.
- **C-0-7** (kickoff) — Quatre stories, solde compris ; plafond du solde : 3 issues (fixé au kickoff de la partie
  « gels »).

## Questions produit (tranchées en attendant la réponse du mainteneur)

- **Q-0-1** — *Sans objet depuis le réalignement sur l'Epic 85 (C-0-5) : la règle `per_rate` figée sur la pièce répond
  à la décision du 2026-12-06 sans changer les pièces existantes.* Reste : la répartition de la TVA extraite d'un taux
  sur plusieurs bases (compte, code) — tranchée à la fiche 88-3a.
- **Q-0-2** — **Ligne TTC d'un code sans taux** (exonéré, exclu, hors champ) : brut = net, aucune TVA extraite ; la
  ligne s'affiche sans TVA.
- **Q-0-3** — **Listes de prix** et plusieurs types par article : reportées (décision du 2026-12-06) ; 88-5 ouvre
  l'issue si elle n'existe pas.

### Choix des fiches (reportés par union)

Les choix propres à chaque story vivent dans sa fiche, section des choix autonomes, et ne sont pas recopiés ici :
- 88-3a1 : C-3a1-* (dont la tolérance en formule `0,015 × (1 + taux ÷ 100) + 0,005`, AC-5) ;
- 88-3a2 : C-3a2-1 à C-3a2-5 (C-3a2-5 : écart base × taux d'une pièce TTC, deux centimes au plus pour un taux d'au plus
  30 %, somme des bornes plus 0,005 pour un code mixte) ;
- 88-3b, 88-4, 88-5 : leurs C-3b-*, C-4-*, C-5-*.
Reprises à l'étape 0 du développement : `kesh-gate-logs/epic-tva/epic-88-reste/reprises-croisees.md` (88-3b et 88-4 :
« deux centimes au plus pour un taux d'au plus 30 % »).
