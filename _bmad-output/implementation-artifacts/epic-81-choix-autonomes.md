# Epic 81 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-2** (orchestrateur, 2026-12-03) — Décompte de modules de la règle de splitting préventif : seuls les crates
  Rust et paquets npm comptent ; les manuels et `docs/` n'en sont pas. tva1-3 (cinq modules) n'est donc pas découpée
  malgré le signal de sa fiche ; tva1-1 (six crates avec `kesh-seed`) l'est. Réversible : découpe possible à la
  validation si une passe relève une non-convergence.
- **C-0-3** (orchestrateur, 2026-12-03) — Signal de splitting de tva1-2 (P3 : trois MEDIUM venus des remédiations
  précédentes, recyclage) déclaré et non appliqué : sévérité décroissante (5, 7, 3 MEDIUM), quatre modules. La P4
  relit toutes les remédiations au code. Découpe serveur / écrans possible si la P4 recycle encore.
- **C-0-5** (orchestrateur, validation P6 de 81-5a, 2026-12-05) — **La ligne de TVA du formulaire d'écriture s'ajoute
  sur un bouton explicite** du groupe, « Ajouter la ligne de TVA » : le clic calcule base × taux à la date courante une
  fois, insère la ligne `tax` liée (et la part non déductible si `deductiblePct` < 100), puis la ligne n'est plus jamais
  recalculée ni retirée d'office ; l'écart éventuel s'avertit, comme pour une ligne retouchée. Le bouton n'est pas
  offert sans statut assujetti de la date, méthode effective, taux à la date, compte du rôle actif et imputable, base
  lisible et non nulle, ni quand l'écriture porte une ligne sans code sur le compte de TVA voulu. **Aucun rattrapage**
  des propositions : un compte choisi quand la demande ne peut pas partir (date illisible, colonne masquée) garde une
  cellule de code vide et visible. La proposition du code reste automatique au choix du compte, sans écraser un code
  choisi. Les lignes de l'assistant d'achat sont codées ensemble ou pas du tout (compte désigné sans rôle : aucune).
  Motif : la génération automatique a recyclé des défauts de la P1 à la P5 (P1 H-1, puis P4 M-1, P5 M-1, M-2, M-3) ; la
  conception dit seulement « ligne de TVA générée et liée » (§ 12, ligne 1.5). Alternative : génération d'office
  (C-5-4, C-5-15, C-5-27 c, C-5-29 a et b) ; écartée. **Remplace** C-5-4, C-5-15, C-5-19 c, la part « marques » de
  C-5-23 (`vatMark`, « TVA retirée »), C-5-27 c et C-5-29 a et b ; garde C-5-3, C-5-27 a et b, C-5-29 c, `uid`,
  `showVatCodeField`, `isVatAccountRole`. Tranche Q-5-1. Réversible (une génération d'office peut revenir sur le
  bouton, ses entrées étant les mêmes).
- **C-0-1** (kickoff) — Plafond de la story de solde fixé à 4 issues. Alternative : 2 (Epic 56) ; écartée, l'epic
  porte trois migrations et un écran neuf. Réversible au kickoff suivant.

### Story tva1-1 — Codes TVA (fiche du 2026-12-03)

- **C-1-1** — `methods` en **trois colonnes booléennes** (`valid_effective`, `valid_net_tax_rate`, `valid_flat_rate`)
  avec `CHECK` « au moins une ». Alternatives : type `SET` MariaDB (décodage en chaîne, et un élargissement serait un
  `MODIFY COLUMN`, breaking à la lettre de P3) ; table de liaison (une jointure de plus à chaque proposition de code).
  Une méthode future s'ajouterait par `ADD COLUMN`, non breaking. Réversible avant publication.
- **C-1-2** — **Pas de colonne `activity_id`** en tva1-1 : la conception (§ 9.1) l'ajoute en TVA-6.1 avec sa table
  cible `vat_activities` ; un `ADD COLUMN` nullable y est non breaking, et une colonne sans clé étrangère ni usage
  serait du schéma mort. Alternative : la déclarer dès maintenant (principe 7) ; écartée, le principe vise les
  valeurs d'énumération, non les colonnes.
- **C-1-3** — `form_box` et `rate_category` **sans liste fermée en base** (seulement une plage et « non vide ») ; les
  règles vivent dans `kesh-core` (`valider_code`) et l'API. Motif : les chiffres du formulaire changent avec les
  formulaires de l'AFC, et `vat_rates.category` est ouverte par décision de la Story 11-1 ; une liste en `CHECK`
  imposerait une migration breaking à chaque changement. `kind` reste en liste close (cinq valeurs, principe 7).
- **C-1-4** — La catégorie `exempt` est **refusée** comme `rate_category` d'un code : les régimes à 0 % se disent par
  le genre et le chiffre (220, 230, 900/910), catégorie `NULL`. C'est ce qui ferme #394 au niveau des codes.
- **C-1-5** — Les libellés du jeu suisse sont des **clés i18n** (`vat-code-std-…`) résolues à l'écran, patron des
  libellés de `vat_rates` (`product-vat-normal`) ; un libellé saisi par l'utilisateur est du texte libre.
- **C-1-6** — Contenu et codes courts du jeu suisse : dix-sept codes (`VN`, `VR`, `VS`, `220`, `230`, `900`, `910`,
  `400N/R/S`, `405N/R/S`, `383`, `410`, `415`, `420`), aucune équivalence ; `205`, `221`, `225` et `280` ne sont pas
  livrés (hors de la liste de la conception), l'utilisateur les crée au besoin.
  *(Amendé en validation P7 de tva1-1a par C-1-27 : vingt et un codes, `205`, `221`, `225` et `280` compris.)*
- **C-1-7** — `vat_codes` et `vat_code_equivalences` inscrites aux **absences admises** de l'import
  (`ABSENCES_ADMISES_EPIC_37`) : une sauvegarde antérieure se réimporte, tables vides. Le nom de la constante, propre
  à l'Epic 37, est gardé (renommage laissé à une story de dette). Alternative : refuser les sauvegardes antérieures
  (400) ; écartée, ce serait fermer la fenêtre d'import pour des tables de référentiel réinstallables d'un geste.
- **C-1-8** — Les deux tables entrent dans l'**export CSV global** (données comptables relues avec les lignes codées
  des stories suivantes). Alternative : `TABLES_HORS_EXPORT` avec motif.
- **C-1-9** — `DELETE` **supprime** un code sans emploi et refuse un code employé (`409 VAT_CODE_IN_USE`) ; les champs
  structurants (`kind`, `form_box`, `rate_category`, méthodes) d'un code employé sont figés. Les emplois sont lus
  d'une liste close gardée par un test sur les clés étrangères qui référencent `vat_codes`.
- **C-1-10** — Les équivalences s'écrivent par le `PUT` du code (remplacement complet), sans route propre.
- **C-1-11** — Les taux 2018-2023 font partie du jeu : installés à l'onboarding comme par l'action ; un taux qui
  chevaucherait un taux actif de sa catégorie n'est pas inséré, et le compte rendu le dit.
- **C-1-12** — La société de démonstration (`kesh-seed`) reçoit le jeu, pour que la démonstration et les captures le
  montrent.
- **C-1-13** — Une seule entrée d'audit `vat_code.swiss_set_installed` (compte rendu complet, taux compris), et non
  une entrée par code et par taux.
- **C-1-14** — Écran réservé à l'Administrateur (patron de *Taux de TVA*) ; routes dans un fichier neuf
  `routes/vat_codes.rs` (tva1-2 modifie `routes/vat.rs` en parallèle) ; colonne `version` pour le verrou optimiste.
- **C-1-15** — tva1-1 est découpée en **tva1-1a** (serveur : migration, catalogue, dépôt, onboarding et démo, API,
  sauvegarde et export, libellés du jeu, `docs/api-external.md`, cinq modules) et **tva1-1b** (écran, messages, manuels,
  test G1, E2E et captures, trois modules). Le test G1 va avec le manuel (1b) : il ne lit que les manuels, donc reste
  vert en 1a ; les clés de libellé du jeu vont en 1a (le catalogue les référence), les messages de l'écran en 1b ;
  le seul E2E de 1a est la non-régression des specs `vat-rates*`. Alternative écartée : mettre l'API dans la fille de
  l'écran (rompt la dépendance 1b → 1a). Réversible tant que les fiches ne sont pas en développement.
- **C-1-16** (tva1-1a, validation P1) — Le jeu installe aussi `exempt` 0.00 du 2018-01-01 au 2024-01-01 (libellé
  `product-vat-exempt`) : les documents choisissent un taux jusqu'à TVA-5, et `exempt` n'est valide que dès 2024 ;
  sans lui, le contrôle à la date (tva1-2) refuserait tout document à 0 % daté de 2018 à 2023. Alternative : le
  laisser à tva1-2 ; écartée, c'est le jeu qui porte les taux de 2018-2023. Réversible avant publication.
- **C-1-17** (tva1-1a, validation P1) — `GET /vat-rates` gagne `?date=AAAA-MM-JJ` (taux valides à cette date) ;
  le filtre par défaut (sans taux échu) ôterait sinon aux documents datés d'avant 2024 leur taux, et l'écran de
  facture refuserait un brouillon qui le porte. **Passage à tva1-2** : les formulaires de facture, d'avoir, de facture
  fournisseur et l'assistant d'achat demandent les taux à la date du document ; à recopier dans la fiche de tva1-2.
  Alternative : abandonner le filtre par défaut (les taux 2018-2023 paraîtraient dans toutes les listes) ; écartée.
- **C-1-18** (tva1-1a, validation P1) — La fixture de test partagée `kesh_db::test_fixtures::seed_accounting_company`
  (préréglages des E2E, 129 fichiers de tests) **n'installe pas** le jeu : l'y mettre changerait l'état de toute la
  suite pour un gain nul ; un test ou un E2E qui veut des codes appelle l'installation. Alternative : l'installer
  (la fixture se dit « reflet de l'état de production ») ; écartée pour son rayon d'impact. Réversible.
- **C-1-12, précisé** (tva1-1a, validation P1) — « la société de démonstration » est `kesh_seed::seed_demo`
  (`lib.rs:429`) ; la fixture du serveur MCP (`pieges.rs`, `societe_complete`) n'installe pas le jeu.

- **C-1-19** (tva1-1a, validation P2) — L'entrée d'audit `vat_code.swiss_set_installed` n'est écrite que si le compte
  rendu porte au moins un code ou un taux **installé**, et par un **écrivain unique** (`vat_codes::trace_swiss_set_in_tx`,
  `for_actor`) appelé par `finalize`, `seed_demo` et la route. Motif : patron de `vat_rate.created` (un taux réellement
  inséré), pas d'entrée de bruit au second `finalize`, une seule occurrence littérale de l'action pour
  `audit_label_registry.rs`. Alternative : écrire toujours l'entrée ; écartée. Réversible.
- **C-1-20** (tva1-1a, validation P2) — `vat_codes.code` reste en collation `utf8mb4_unicode_ci` (comme `vat_rates` ;
  une collation binaire est refusée au décodage par sqlx, C-37-1-1) : l'unicité est donc insensible à la casse et au
  remplissage ; le code est rogné par l'API, l'existence se décide par la base, le tri se fait en Rust. Alternative :
  `utf8mb4_bin` sur `code` ; écartée (décodage). Réversible avant publication.
- **C-1-21** (tva1-1a, validation P2) — Le compte rendu de l'installation du jeu est **détaillé** (listes de codes et de
  taux installés et ignorés, avec `reason` `overlap` ou `exists`), non des compteurs : l'écran de tva1-1b dit « ignorés et
  pourquoi ». Même forme dans le détail de l'audit. Réversible.
- **C-1-22** (tva1-1a, validation P2) — La migration est en `CREATE TABLE` simple (verdict P5 `tracked-by-sqlx`), non en
  `IF NOT EXISTS` : le test de garde des absences admises exige `CREATE TABLE <nom>`. Alternative : adapter le test ;
  écartée (assouplir une garde pour excuser une forme). Réversible avant publication.
- **C-1-23** (tva1-1a, validation P3) — Les taux 2018-2023 non nuls portent des clés de libellé **propres**,
  `product-vat-{normal,special,reduced}-2018` (« 7,70 % — Taux normal (2018-2023) »…), et le 0 % garde
  `product-vat-exempt` ; ils sont déclarés dans l'ordre de `DEFAULT_SWISS_RATES` (normal, special, reduced, exempt).
  Motif : le texte des clés 2024 porte le taux en vigueur (`product-vat-normal = 8,10 % — Taux normal`), si bien qu'un
  taux de 7.70 s'afficherait « 8,10 % ». Alternative : retirer le taux du texte des clés existantes ; écartée (change
  l'affichage de toutes les listes et des tests d'écran, hors périmètre). Réversible avant publication.
- **C-1-24** (tva1-1a, validation P4) — Le test du texte des clés de taux 2018-2023 tient une table `(locale,
  graphie)` : virgule en `fr-CH` et `it-CH`, point en `de-CH` et `en-CH`, comme les clés de 2024. Les clés de l'audit de
  l'installation du jeu sont en snake_case (convention des entrées neuves). Le `DELETE /vat-codes/{id}` rend `204`.
  Alternatives : une graphie unique (fausse en `de-CH` et `en-CH`) ; des clés d'audit en camelCase (celles de la
  réponse). Réversible avant publication.
- **C-1-25** (tva1-1a, validation P5) — Les corps des mutations de `/vat-codes` se lisent par un extracteur déclaré par
  `impl_validation_extractor!` (tout rejet du corps en `400 VALIDATION_ERROR` JSON), et `kind`, les valeurs de
  `methods`, `equivalences[].method` et `deductiblePct` se reçoivent en chaîne, analysées dans le handler pour que le
  refus nomme le champ. Motif : l'AC-11 promet un `400` qui nomme le champ, que le patron `Json<…>` nu de
  `routes/vat.rs` (`422` d'Axum) ne tient pas. Alternative : `Json<…>` nu et types serde (refus en `422` texte, contrat
  différent de la fiche). Réversible avant publication.

- **C-1-26** (tva1-1a, validation P6) — *Contexte* : `finalize` et `seed_demo` insèrent les taux de 2024 avant d'installer le jeu, si bien que
  la séquence réelle est `vat_rates → vat_codes → vat_rates`, non `vat_codes → vat_rates` comme la fiche l'écrivait. *Retenu* : écrire la
  séquence réelle au Pattern 5 et au doc-comment de `final_body` ; l'interblocage entre chemins est exclu par le verrou de société, tenu par
  chacun jusqu'à la fin de sa transaction. *Alternative* : installer le jeu avant les taux de 2024 (réordonne le seed, change l'ordre des
  entrées d'audit des taux, sans gain). *Réversibilité* : totale, sans effet sur le comportement du produit.

- **C-1-27** (tva1-1a, validation P7, décision de l'orchestrateur ; ferme Q-1-5) — *Contexte* : la conception est
  générique, et son § 1.1 énumère parmi les `form_box` les chiffres 205, 220, 221, 225, 230 et 280 ; le jeu de dix-sept
  codes (C-1-6) n'en couvrait que 220 et 230. *Retenu* : le jeu porte vingt et un codes, avec `205` (`sale`, 205,
  catégorie `normal`, option art. 22 LTVA), `221` (`sale`, 221, prestations fournies à l'étranger), `225` (`sale`, 225,
  procédure de déclaration) et `280` (`sale`, 280, divers), valides dans les trois méthodes ; libellés d'après l'objet
  des chiffres de l'eCH-0217 (`droit-tva.md` § 9.2), base légale, catégorie du `205` et méthodes « à confirmer »
  (Q-1-2). Un test de `kesh-core` exige que les `form_box` du jeu égalent la liste du § 1.1 sans 200 (total calculé
  par le rapport), plus 383. *Alternatives* : dix-sept codes et l'utilisateur crée les autres (proposition d'origine de
  Q-1-5, écartée : une société qui opte ou facture à l'étranger n'aurait rien pour coder ses lignes) ; un `205` par
  catégorie de taux (écarté : l'option se pratique surtout au taux normal, l'utilisateur ajoute les autres).
  *Réversibilité* : données du jeu, modifiables et désactivables par l'utilisateur ; avant publication, la constante
  se corrige sans migration.

- **C-1-28** (tva1-1a et tva1-1b, validation P8) — *Contexte* : deux tables entrent dans l'export global, dont le
  nombre (31) est écrit au manuel utilisateur (`user-manual.tex:5362`), dans la clé `export-global-content-includes`
  des quatre catalogues et dans son repli Svelte (`export/+page.svelte:76`) ; la Story 37-2 avait dû porter 30 à 31 aux
  mêmes sites. *Retenu* : 33 partout ; manuel et catalogues à tva1-1a (modules déjà touchés), repli Svelte à tva1-1b
  (seule story qui touche le frontend ; la borne de cinq modules de tva1-1a reste tenue). *Alternatives* : le repli
  Svelte à tva1-1a (écarté : sixième module) ; ne rien dire du nombre (écarté : un texte faux). *Réversibilité* :
  totale, textes seuls.
  *(Révisé au développement de tva1-1a, C-1a-dev-1 : le repli Svelte passe à tva1-1a.)*

### Story tva1-1a — développement (2026-12-03)

- **C-1a-dev-1** — *Contexte* : recontrôle (5) de l'étape 0 : `frontend/src/lib/shared/vocabulaire-analytique.test.ts`
  exige que le repli Svelte de `export-global-content-includes` égale sa valeur `fr-CH` ; changer le catalogue sans le
  repli fait rougir le gate frontend de tva1-1a. *Retenu* : le repli de `export/+page.svelte:76` change dans tva1-1a,
  avec le catalogue (une ligne de texte, aucun code frontend). *Alternatives* : laisser le repli à tva1-1b (écarté :
  gate rouge entre les deux stories) ; ne pas toucher le catalogue (écarté : AC-14). *Réversibilité* : totale ;
  tva1-1b n'a plus à toucher ce repli.
- **C-1a-dev-2** — *Contexte* : AC-12, filtre par défaut et `?date=` de `GET /vat-rates`. *Retenu* : filtrage en Rust
  dans le handler (`routes/vat.rs`), sur `list_active_for_company` inchangé ; aucune fonction de dépôt neuve dans
  `repositories/vat_rates.rs`, que tva1-2 modifie en parallèle. *Alternatives* : une requête SQL datée au dépôt
  (écartée : conflit avec tva1-2, gain nul sur des listes de quelques lignes). *Réversibilité* : totale.
- **C-1a-dev-3** — *Contexte* : AC-9, `vat_rate_rows_json` du test `production_path`. *Retenu* : `ORDER BY id LIMIT 4`
  (les taux de 2024, seuls tracés en `vat_rate.created`) ; les taux 2018-2023 sont vérifiés au détail de l'entrée
  `vat_code.swiss_set_installed`. *Alternatives* : comparer aux huit (écarté : l'entrée `vat_rate.created` n'en trace que
  quatre). *Réversibilité* : totale, test seul.
- **C-1a-dev-4** — *Contexte* : les deux refus `409` neufs. *Retenu* : deux variantes d'`AppError`
  (`VatCodeDuplicate { code }`, `VatCodeInUse { id }`), messages par les clés `error-vat-code-duplicate` et
  `error-vat-code-in-use` des quatre catalogues, `details` (`code`, `id`). Les `400` de validation restent des messages
  français littéraux préfixés du champ (`kind : …`, `equivalences[1] : …`), patron de `routes/vat.rs`.
  *Réversibilité* : totale.
- **C-1a-dev-5** — *Contexte* : `formBox` reçu comme nombre. *Retenu* : `Option<i64>`, borné en Rust (un nombre hors
  de `u16` ou d'un chiffre admis nomme `formBox`) ; une chaîne à la place d'un nombre rend le message générique de
  l'extracteur, comme tout champ numérique du dépôt. *Réversibilité* : totale.
- **C-1a-dev-6** — *Contexte* : régénération du squash par `scripts/regen-test-schema.sh` sur le serveur de la place 1 ;
  le client `mariadb-dump` de la station exige TLS par défaut, refusé par le serveur. *Retenu* : `MYSQL_HOME` vers un
  `my.cnf` hors dépôt (`skip-ssl`), sans toucher au script ; le client de la station écrit des en-têtes conditionnels
  `/*!40101 …*/` au lieu de `/*!50503 …*/` : diff cosmétique sur tout le fichier, schéma vérifié par le rejeu du script
  et par `test_schema_guard`. *Alternatives* : éditer le squash à la main (interdit). *Réversibilité* : la
  prochaine régénération par un autre client remet l'autre forme.
- **C-1a-dev-7** — *Contexte* : `docs/api-external.md` date chaque nouveauté par un numéro de version, inconnu tant que
  la release de l'epic n'est pas taguée. *Retenu* : « *depuis la release de l'Epic 81* », à remplacer par le numéro
  à la préparation de la release. *Réversibilité* : texte seul.
- **C-1a-dev-8** — *Contexte* : P8 et le registre `crates/kesh-db/migrations.sha384` (garde
  `published_migrations_keep_their_checksums`), qui exige la ligne de toute migration présente. *Retenu* : la ligne de
  `20261203000001` y est ajoutée dès cette story ; toute retouche de la migration avant la fusion dans l'epic doit
  la mettre à jour. *Réversibilité* : totale avant publication.

### Story tva1-1a — revue de code P1 (2026-12-03)

- **C-1a-rp1-1** — *Contexte* : L-1 de la revue P1, le squash régénéré par le client de la station changeait les
  en-têtes conditionnels de tout le fichier (C-1a-dev-6), d'où un conflit sur chaque table à chaque fusion avec un
  epic qui régénère par l'autre client. *Retenu* (décision de l'orchestrateur) : squash **minimal** — le fichier de
  la branche de l'epic, plus le compte de migrations de l'en-tête (99 → 100) et les deux tables neuves, à leur place
  alphabétique et dans la forme de l'en-tête d'origine (`/*!50503 …*/`) ; contrôlé par `test_schema_guard` (nextest
  complète). Remplace C-1a-dev-6 pour la forme du fichier. *Alternatives* : garder la régénération complète
  (conflits) ; corriger le script (hors périmètre). *Réversibilité* : toute régénération par le script.
- **C-1a-rp1-2** — *Contexte* : H-1 de la revue P1, la base compare les catégories en `utf8mb4_unicode_ci`.
  *Retenu* : la catégorie reçue est remplacée par la graphie **canonique** relue dans `vat_rates` (première ligne
  par `id`), et le refus `exempt` porte sur cette graphie (sans casse en `kesh-core` en plus). *Alternatives* :
  comparer sans casse ni accent en Rust (les accents exigeraient la collation de la base). *Réversibilité* : code seul.
- **C-1a-rp1-3** — *Contexte* : M-1 de la revue P1, `PUT` d'une source dont la cible a été désactivée. *Retenu* : une
  équivalence déjà portée par le code (même méthode, même cible) se garde sans le contrôle `active` ; une équivalence
  neuve vers un code inactif reste refusée. À reprendre par l'écran de tva1-1b (renvoyer les équivalences telles
  quelles). *Réversibilité* : code seul.

## Questions produit

- **Q-1-1** (tva1-1) — #394 se ferme-t-elle à tva1-1 (conception § 12), alors que factures, articles et avoirs
  choisissent encore un taux jusqu'à TVA-5 ? *Proposition suivie* : oui, la limite dite au commentaire de clôture.
- **Q-1-2** (tva1-1) — Méthodes de validité des codes du jeu (220, 230, 900, 910, 383 et 415 — et, depuis C-1-27,
  205, 221, 225 et 280 — valides dans les trois méthodes ; 410 et 420 en effective seulement) et chiffre 383 unique pour les acquisitions : lecture du droit et du
  formulaire à confirmer. *Proposition suivie* : telles qu'à l'AC-6 de la fiche, modifiables par l'utilisateur.
- **Q-1-3** (tva1-1) — `GET /vat-rates` sans `history` cesse de rendre les taux échus, pour que les taux 2018-2023 ne
  paraissent pas dans les listes déroulantes (changement de contrat de l'API). *Proposition suivie* : oui, dans la
  release de TVA-1 ; tva1-1 ne se publie pas sans tva1-2.
  *(Précisé en validation P1 de tva1-1a : `?date=` rend les taux d'une date, et les formulaires de documents
  l'emploient dès tva1-2, C-1-17.)*
- **Q-1-4** (epic) — Dérogation à la borne de six stories (sept, par le découpage de tva1-1). *Proposition suivie* :
  oui, la découpe n'ajoute rien au périmètre.
- **Q-1-5** (tva1-1a) — *Fermée en validation P7 de tva1-1a par C-1-27 (vingt et un codes).* Pas de code 221 (lieu de la prestation à l'étranger) au jeu suisse, ni 205, 225, 280 : la conception ne cite que l'exportation et les prestations exclues. *Proposition suivie* : dix-sept codes, l'utilisateur crée le 221 ; à décider avec la lecture du formulaire (Q-1-2).
### Story tva1-2 — Taux contrôlé à la date (fiche du 2026-12-03)

- **C-2-1** — « `find_for_category_at_date` comme seul accès » se lit comme **un prédicat daté unique**
  (`active AND valid_from <= date AND (valid_to IS NULL OR date < valid_to)`), écrit une fois dans
  `repositories/vat_rates.rs` et employé par `find_for_category_at_date`, la liste datée (écrite par tva1-2a) et le contrôle
  par valeur de taux ; les documents portant un taux et non une catégorie jusqu'à TVA-5, le contrôle ne peut pas passer
  par la catégorie. Retirés : `find_active_by_rate`, `validate_vat_rate`, `verify_vat_rates_against_db`. Restent non
  datés, avec motif au doc-comment : `list_all_by_company` (historique, export global ; la sauvegarde ne l'appelle pas), `find_by_id_for_company`,
  `has_overlap_in_category` (CRUD). Alternative : un appel de `find_for_category_at_date` par catégorie, puis
  comparaison (N requêtes, même résultat). Réversible. **Complété en validation P6 de tva1-2a** : tva1-1a (branche,
  `724150101`) ne crée pas de liste datée en SQL ; elle filtre en Rust dans `list_vat_rates` après
  `list_active_for_company`. tva1-2a écrit donc la liste datée dans `vat_rates.rs` (portées `ALaDate` / `NonEchuAu`),
  retire les deux filtres Rust de la route et retire `list_active_for_company`. `list_all_by_company` n'a que deux
  appelants (vue historique `?history=true`, export global) : la sauvegarde parcourt les tables sans passer par lui.
  **Complété en validation P8 de tva1-2a** : les deux lectures SQL de `vat_rates` écrites par tva1-1a hors du dépôt
  (`repositories/vat_codes.rs:461`, existence d'une clé avant installation ; `routes/vat_codes.rs:319`, existence d'une
  catégorie) se déplacent de préférence dans `vat_rates.rs`, comme fonctions non datées listées avec leur motif.
- **C-2-2** — Un avoir se juge à la **date de la facture créditée** (conception § 1.6 : avoir codé avec le code de la vente, donc au taux de la vente ; l'art. 41 LTVA ne fixe que la période),
  non à la sienne : un avoir de 2024 sur une facture de 2023 à 7,7 % est accepté. Alternative : date de l'avoir (lettre
  de la conception, refuserait une correction légitime). Question Q-2-1.
- **C-2-3** — Un article se juge par le prédicat « non échu au jour de Zurich » (actif, `valid_to` absente ou
  postérieure), celui de la liste par défaut de tva1-1a : un taux futur est admis. Alternatives : la date du jour stricte
  (refuserait de préparer les articles à un taux annoncé) ; tout taux actif (laisserait 7,7 % en 2026). Réversible.
- **C-2-4** — Le contrôle de la validation de facture et celui de l'avoir se font **dans la transaction** de
  `kesh-db` (patron « re-validation au posting » de la Story 16-1a), non dans le handler avec une course assumée
  (patron du contrôle PDF) ; il couvre aussi les appels directs au dépôt (fixture MCP). Réversible.
- **C-2-5** — Un **code unique** `VAT_RATE_NOT_VALID_AT_DATE` (400, `details { date, rates, basis }`) pour tout refus de
  taux de ces routes, taux inconnu compris (jusqu'ici `VALIDATION_ERROR`). Alternative : garder `VALIDATION_ERROR`
  (moins de rupture, mais le client ne distingue plus le refus du taux). Réversible avant publication.
- **C-2-6** — Écrans : cache des taux **par date** (patron inflight + génération par clé) ; un taux de ligne absent de
  la liste de la date est **gardé et marqué** « (non valide au …) », jamais changé en silence (#882). Réversible.
- **C-2-7** — Un article est contrôlé à **chaque** modification (comme aujourd'hui), non seulement quand son taux
  change (patron D4 des comptes de produit) : un article à taux échu doit être corrigé avant toute autre modification.
  Alternative : ne contrôler qu'au changement de taux (laisse des articles échus se propager aux factures, refusées
  ensuite). Réversible.
- **C-2-8** — Aucune garde serveur côté fournisseur (factures fournisseur, pièces importées, assistant d'achat) :
  TVA-5.5 (#396 a) ; leurs listes passent à la date (C-1-17). Un test de non-régression le constate.
- **C-2-9** — Facture fournisseur : le formulaire possède la date, la page la liste ; **la page charge la liste de la
  date initiale (prop) et le formulaire la recharge par le store au changement de date** (état local). Alternative :
  remonter la date à la page par un rappel (couplage, double état). Réversible. (Validation P1.) Précisé en
  validation P2 : l'effet de rechargement du formulaire joue aussi au montage, sur sa date initiale ; `extraRates`
  devient dérivé des lignes et de la liste courantes.
- **C-2-10** — Le suffixe « (non valide au …) » des trois formulaires datés (facture, facture fournisseur, assistant
  d'achat) est **une** clé de l'espace global `common-` (`common-vat-rate-option-not-valid-at-date`) : le lint
  d'appartenance (`frontend/scripts/lint-i18n-ownership.js`) refuserait une clé d'un autre préfixe dans
  `features/supplier-invoices/` et `features/journal-entries/`. Alternative : une clé par formulaire (trois textes
  identiques, contraire au DRY). Réversible. (Validation P2.)
- **C-2-11** — Le cache des taux (store) est vidé après toute création, modification ou désactivation réussie d'un taux
  (`settings/vat-rates/+page.svelte`) et après l'installation du jeu suisse (écran des codes, tva1-1b : appel ajouté
  par l'union si tva1-1b n'est pas fusionnée au T0 de tva1-2) ; sans cela, le remède que dit le refus n'apparaît pas
  dans les formulaires avant une reconnexion. La spec E2E de tva1-2 installe le jeu suisse dans la base E2E partagée
  (installation idempotente) : une spec de tva1-1b qui supposerait une société sans jeu dépendrait de l'ordre — à
  vérifier à l'union. Alternative : vider à chaque ouverture de formulaire (requêtes en plus, cache sans objet).
  Réversible. (Validation P2.) Précisé en validation P4 : vidé après **toute tentative** de mutation, quelle qu'en
  soit l'issue (`finally`) — la bascule d'un taux enchaîne un `PUT` puis un `POST`, et un `POST` en échec ou d'issue
  inconnue laisse l'état des taux changé ; un vidage réservé au succès y garderait l'ancien taux clos.
- **C-2-12** — Signature des accès clients aux taux : `listVatRates(history = false, date?: string)` et
  `getVatRates(date?: string)` (positionnelle conservée, aucun autre appelant à changer) ; les deux pages de facture
  fournisseur chargent par `getVatRates(date)` du store (cache vidé après une mutation, C-2-11) et non par
  `listVatRates()`. Alternative : objet d'options (`{ history, date }`), qui change `settings/vat-rates/+page.svelte` et
  ses mocks. Réversible. (Validation P3.)
- **C-2-13** — Assistant d'achat sur une date sans taux valide : phrase propre en clé `common-vat-rates-none-at-date`
  (et non « aucun taux configuré ») ; `noRates` ne vaut que sans date ; l'insertion ne dépend plus de `noRates`.
  Alternative : clé `vat-purchase-…` (entrée de `KNOWN_VIOLATIONS`). Réversible. (Validation P3.) Précisé en
  validation P4 : `noRates` vaut aussi sur un échec de chargement, avec ou sans date — l'échec est un état propre de
  l'assistant, non une liste vide ; seule une liste datée reçue vide prend la phrase datée.
- **C-2-14** — Découpage de tva1-2 en **tva1-2a** (serveur : accès daté, contrôles, erreur, contrat de l'API, 3 modules)
  et **tva1-2b** (écrans : formulaires, store, i18n d'écran, E2E, manuel, 2 modules), après quatre passes de
  validation de la fiche mère dont les MEDIUM des P3 et P4 sont nés des remédiations précédentes, tous côté écrans
  (recyclage, règle de splitting préventif du `CLAUDE.md`). 2a et 2b sont publiées ensemble (tva1-1a exclut les taux échus
  de la liste sans date, les formulaires en dépendent). Alternative : fiche unique à validation longue (la sévérité
  décroissait, 3 M puis 2 M). Réversible. (2026-12-03.)
- **C-2-15** (tva1-2a, validation P5) — Le test de non-régression de PDF `pdf_avant_apres_e2e.rs`, dont les pièces
  sont à 7,70 en 2026, **déclare lui-même** le taux de ses pièces (`INSERT` direct dans `seed()` d'un 7,70 de catégorie
  `custom`, valide depuis 2018-01-01 sans fin) au lieu d'être repris à 8,10 : ses références
  (`tests/fixtures/avant-0.20.0/*.empreinte`) sont l'empreinte du texte dessiné par le code de la 0.19.0 et ne se
  recapturent pas sur le code courant. Alternatives : reprendre les pièces à 8,10 et recapturer les références sur le
  commit de la 0.19.0 (travail d'une capture en worktree, références neuves sans témoin de l'ancien rendu) ;
  abandonner le test. Les trois autres tests à 7,70 de 2026 sont repris à 8,10. Réversible.
- **C-2-16** (tva1-2b, validation P5) — Un **chargeur daté unique** (`frontend/src/lib/features/vat-rates/
  vat-rates-at-date.svelte.ts`, une instance par formulaire) porte pour la facture, la facture fournisseur et
  l'assistant d'achat la liste affichée et sa date, les états chargement / échec / chargée (éventuellement vide), le
  filtre `estDateStockable`, le compteur contre les réponses périmées et la règle « un rechargement qui échoue garde la
  liste affichée » ; le libellé « (non valide au …) » y est résolu en un seul site. Dans l'assistant, une `entryDate`
  non valide (vide pendant l'édition du champ compris) garde la liste affichée ; la liste par défaut n'est chargée
  qu'au premier chargement sans date valide. Alternative : la mécanique écrite dans chaque formulaire (trois copies,
  contraire au DRY ; c'est elle qui a produit les MEDIUM recyclés des P3 et P4). Réversible.
  Précisé en validation P6 : le chargeur a **deux** entrées, `charger(date)` (date valide seulement) et
  `chargerParDefaut()` (seulement tant qu'aucune liste n'a été reçue, seul chemin de la liste par défaut), et **un seul**
  site d'appel du store (`lancer(cle)`, toujours avec un argument) ; il importe le store par `./vat-rates.store.svelte`
  et les formulaires le libellé d'option par `vat-rates-at-date.svelte` (jamais par l'index, que des tests moquent).
  Alternative : un `charger(date | null)` unique, qui mêle « date non valide : rien » et « pas de date : liste par
  défaut » — le défaut même de la rédaction précédente. Réversible.
  Précisé en validation P7 : `chargerParDefaut()` lit l'état du chargeur sous `untrack` et ne part pas tant qu'un
  chargement daté est en vol ; et, tant que la date de la liste affichée diffère de la date valide du champ
  (rechargement en vol ou en échec), un formulaire qui refuse côté écran (facture) garde le marquage mais ne refuse pas
  une ligne pour son taux — le serveur tranche. Alternative : refuser sur la liste périmée (refuserait un taux valide à
  la nouvelle date) ou bloquer l'enregistrement pendant le rechargement (une attente de plus pour un cas que le
  serveur juge déjà). Réversible.
  Précisé en validation P8 : le critère exact du refus client est « la date du champ égale la date de la liste
  affichée » ; un champ de date non valide, la liste restant à son ancienne date, n'est jamais refusé pour son taux.
  Réversible.

### Story tva1-2a — développement (2026-12-04)

- **C-2a-dev-1** — *Contexte* : AC-1, forme du prédicat unique et des accès datés. *Retenu* : dans
  `repositories/vat_rates.rs`, un `enum PorteeTaux { ALaDate(date), NonEchuAu(jour) }` qui rend le fragment SQL (deux
  constantes, `PREDICAT_A_LA_DATE`, `PREDICAT_NON_ECHU_AU`) et ses dates à lier ; `list_valid_for_company` (liste datée,
  tri `rate DESC`), `rates_not_valid` (contrôle : taux refusés, croissants), `ensure_rates_valid` (le contrôle ou le
  `DbError`), `rates_of_priced_lines` (collecte des lignes chiffrées côté dépôt), toutes génériques sur l'exécuteur
  sauf la dernière ; `find_for_category_at_date` passe au même prédicat. `taux_affiche` (normalisation des taux d'un
  refus) et `VatRateBasis` vivent dans `kesh_db::errors`, à côté de la variante. *Alternatives* : une fonction qui rend
  le fragment SQL par portée sans enum (deux signatures pour un même concept) ; le prédicat en Rust après une liste non
  datée (ce que la story retire). *Réversibilité* : totale, interne au dépôt.
- **C-2a-dev-2** — *Contexte* : AC-5, AC-7, place du contrôle. *Retenu* : validation — étape notée « (2 taux) », juste
  avant « (2 ter) » (l'étiquette « (2 bis'') » est déjà celle du montant minimum) ; avoir — étape « (2 bis) », juste
  après la copie des lignes et **avant** les réglages (3), si bien qu'un refus n'a pas même posé la ligne de réglages
  par `INSERT IGNORE`. *Alternatives* : après les réglages, comme la validation (le refus serait identique, la
  transaction annulée). *Réversibilité* : totale.
- **C-2a-dev-3** — *Contexte* : AC-12, garde d'inventaire. *Retenu* : un fichier de test neuf,
  `crates/kesh-api/tests/vat_rates_acces_garde.rs` (trois assertions, onze sondes) ; motif sans égard à la casse sur
  `FROM`, `JOIN`, `UPDATE` (`DELETE FROM` est couvert par `FROM`), les `INSERT` exclus (écritures, hors champ de l'AC-12) ;
  commentaires retirés par un petit analyseur qui respecte chaînes, chaînes brutes et caractères (une URL `https://`
  dans une chaîne ne coupe pas la ligne : sonde). Les noms retirés sont composés par concaténation dans la garde et le
  fichier est exempté par son chemin. *Alternatives* : ajout à `dates_recues_garde.rs` (garde d'un autre objet).
  *Réversibilité* : totale.
- **C-2a-dev-4** — *Contexte* : AC-9, graphie du taux. *Retenu* : `{ $rates } %` (espace) en fr-CH, de-CH et it-CH,
  comme `vat-purchase-description` ; `{ $rates }%` en en-CH, comme `invoice-detail-vat-rate` ; plusieurs taux joints
  par « , » (`7.70, 2.50 %`). *Alternatives* : l'espace insécable fine en français (aucune clé voisine ne l'emploie).
  *Réversibilité* : totale (textes).
- **C-2a-dev-5** — *Contexte* : AC-12, les deux SQL de tva1-1a hors du dépôt (recontrôle (1) de l'étape 0).
  *Retenu* : déplacés dans `vat_rates.rs`, `key_exists_in_tx` (installation du jeu suisse) et
  `canonical_category_in_tx` (catégorie d'un code), listés au doc-comment du module comme lectures non datées ; la liste
  close de la garde reste vide. *Alternatives* : les inscrire à la liste close (la fiche préfère le déplacement).
  *Réversibilité* : totale.
- **C-2a-dev-6** — *Contexte* : AC-3, tests de `vat_rates_e2e.rs` qui lisaient la liste non datée pour trouver un taux
  d'une autre société. *Retenu* : `vat_rates::list_all_by_company` filtré sur `active` (les tests ne sont pas dans le
  périmètre de la liste close des appelants, `crates/*/src`). *Alternatives* : la liste datée (une date arbitraire dans
  un test d'IDOR). *Réversibilité* : totale.
- **C-2a-dev-7** — *Contexte* : Pièges, tests existants rougis par le contrôle (relevé dynamique, temps 3). *Retenu* :
  une aide de fixture `test_fixtures::declare_custom_vat_rate` (taux `custom` dès 2018, sans fin), étendant C-2-15 aux
  tests dont le taux n'est pas l'objet et dont la date ou les montants le sont : `pdf_avant_apres_e2e` (7,70,
  C-2-15), `invoice_ttc_parity` (1 %, arrondi limite), `vat_report_e2e` (8 %, arrondi par ligne), `services_rollout`
  (8,10 en 2021, dates échues et TTC ronds aux 5 centimes de l'objet). Les sociétés montées à la main
  (`reports_e2e`, `admin_full_import_e2e`) reçoivent les quatre taux 2024 (`seed_default_swiss_rates`) ; les
  sites à 7,70 en 2026 sans référence (`company_address_e2e`, `invoice_pdf_e2e`) passent à 8,10 ; le montage de
  `lettering_documents_backfill` (factures de 2019 et 2022, schéma antérieur aux codes TVA) reçoit en SQL le
  `exempt` 0.00 de 2018-2023 que pose le jeu suisse ; `invoices_validate_vat` (photographie du taux) change le taux
  normal par un taux daté (fin du 8,10 au 2026-07-01, 9,00 ensuite) au lieu de le réécrire en place.
  *Alternatives* : installer le jeu suisse (codes compris) dans chaque test daté de 2018-2023 (impossible au montage
  du lettrage, dont le schéma précède les codes ; et rien de plus pour les autres) ; reprendre dates ou montants
  (changerait l'objet des tests). Jamais un affaiblissement du contrôle. *Réversibilité* : totale (tests).
- **C-2a-dev-8** — *Contexte* : garde G3-bis (`kesh-i18n/src/loader.rs`, `les_chemins_cites_aux_catalogues_existent`) :
  un chemin « Paramètres → X » d'un catalogue doit désigner une section réelle ; « Codes TVA » n'en est pas une
  avant tva1-1b. *Retenu* : les messages de l'AC-2 disent « l’administrateur installe le jeu suisse de codes TVA, qui
  en pose les taux » (quatre locales), sans chemin d'écran ; le jeu s'installe aujourd'hui par
  `POST /vat-codes/swiss-set`. *Alternatives* : inscrire une section « Codes TVA » à la garde et une clé de titre
  avant l'écran (fausse jusqu'à tva1-1b, et clé que 1b nommerait peut-être autrement) ; laisser la garde rouge.
  *Réversibilité* : totale — tva1-1b peut rétablir le chemin quand l'écran existe (proposé au rapport).

## Questions produit

- **Q-2-1** (tva1-2) — Avoir : jugé à la date de la facture créditée (taux de la vente, conception § 1.6) et non « à la date du document »
  de la conception ; refus de l'avoir d'une facture dont un taux n'est pas valide à sa propre date. *Proposition
  suivie* : date de la facture, refus. Alternative, **recommandée par la validation P1** : accepter sans contrôle (l'avoir annule
  ce qui a été comptabilisé ; le remède du refus — saisir le taux daté — se heurte au non-chevauchement par catégorie), avec
  trace à l'audit. **Complété en validation P2** : le prédicat comprend `active`, si bien que l'avoir est refusé aussi
  pour une facture validée régulièrement dont un taux a été **désactivé** ensuite (l'écran n'offre pas la
  réactivation, le jeu suisse ne réinstalle pas une clé existante ; seule l'API la rétablit) ; l'abandon de créance de
  la même facture n'est pas contrôlé. Ce qui est implémenté en attendant est écrit à l'AC-7 de la fiche. **Complété en
  validation P5** : la réactivation d'un taux (`PUT /vat-rates/{id}`) est une route d'administration, fermée aux clés
  d'API (`403 API_KEY_ADMIN_FORBIDDEN`) et sans geste d'écran : seul un Administrateur en session peut la jouer.
  **Complété en validation P6 de tva1-2a** : cette route remplace tout le taux (`label`, `validTo` absents → libellé =
  catégorie, sans fin) ; une réactivation qui n'envoie que `active: true` et `version` rend un taux échu valide sans fin
  si aucun autre taux actif de sa catégorie ne la refuse pour chevauchement. Le message, le manuel et les notes de
  version disent de renvoyer les valeurs actuelles. **Complété en validation P8 de tva1-2a** : quand un autre taux
  actif de la catégorie couvre la période (taux désactivé puis remplacé), la réactivation est refusée pour
  chevauchement ; il ne reste qu'un taux daté sous une autre catégorie, à un `valid_from` autre que celui du taux
  désactivé (clé unique `(company_id, rate, valid_from)`).
- **Q-2-3** (tva1-2, validation P2) — Prestation effectuée avant un changement de taux et facturée après : le taux se
  juge à la date de la facture (conception § 9.2), si bien qu'une facture de janvier 2024 pour une prestation de
  décembre 2023 à 7,7 % est refusée, alors que le régime transitoire (art. 115 LTVA ; à confirmer, absent de
  `droit-tva.md`) applique le taux du moment de la prestation. *Proposition suivie* : refus à la date de la facture,
  limite écrite au manuel et aux notes de version. Alternatives : date de la prestation sur les documents (TVA-5) ;
  avertissement écrit à l'audit au lieu du refus pour un taux valide dans les douze mois précédents.
- **Q-2-2** (tva1-2) — Brouillons existants à un taux hors date refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, dit aux notes de version.
- **Q-2-4** (tva1-2, découpage) — Dérogation à la borne de six stories d'un epic de correction : l'epic TVA-1 compte huit
  stories avec le découpage de tva1-2 en 2a et 2b. *Proposition suivie* : découpage maintenu ; le mainteneur tranche.
### Story tva1-3 — Réglages TVA par année (fiche du 2026-12-03)

- **C-3-1** — Migration `20261203000003_vat_settings.sql` : postérieure à celle de tva1-1a (`20261203000001`),
  `…000002` laissé libre pour une seconde migration éventuelle de tva1-1 ; **tva1-4 prend un horodatage supérieur à
  `20261203000003`**. Réversible tant qu'aucune base persistante d'un autre agent ne l'a appliquée (P8).
- **C-3-2** — `vat_registrations.vat_number` stocké **normalisé** (`CHE` + 9 chiffres, `CHECK` patron de
  `companies.ide_number`), validé par `CheNumber` (modulo 11) ; le suffixe `TVA` / `MWST` / `IVA` / `VAT` est
  d'affichage, dans la langue de l'interface. Non dérivé de `companies.ide_number` (une inscription passée peut porter
  un autre numéro ; l'IDE est facultatif) ; l'écran le pré-remplit avec l'IDE. Alternative : stocker la chaîne
  affichée `CHE-…-TVA` (écartée : comparaison et contrôle plus fragiles). *(Précisé en validation P4 : le `CHECK`
  porte `BINARY`, comme `exchange_rates.currency`, la collation de la table rendant sinon le `REGEXP` insensible à la
  casse.)*
- **C-3-3** — Seules les **listes d'énumération** (`method`, `periodicity`, `consideration`, toutes leurs valeurs)
  sont en `CHECK` ; les règles croisées (périodicité selon la méthode, autorisation réservée au reçu, taux forfaitaire
  réservé aux associations, non-chevauchement des inscriptions) vivent dans `kesh-core` et l'API. Motif : un point de
  droit non confirmé (périodicité du taux forfaitaire) ne doit pas se figer dans une contrainte dont l'assouplissement
  serait breaking. `registered_to` **inclusif** (dernier jour assujetti).
- **C-3-4** — Trois natures d'avertissement : `exception` (règle calculée enfreinte : motif exigé, voie des
  exceptions de l'AFC), `to_verify` (données absentes de Kesh — seuils de chiffre d'affaires, dépôts, notification,
  historique antérieur : dit explicitement « à vérifier », sans motif), `information`. **Aucun seuil n'est calculé en
  tva1-3** (lignes codées en tva1-4, formulaire en TVA-3) : les avertissements de seuil sont tous `to_verify` jusqu'à
  ce qu'une story les calcule. Les durées minimales se calculent sur les années réglées (« période complète » = année
  réglée entièrement couverte par une inscription) ; un décompte qui bute sur une année inconnue rend `to_verify`.
  *(Précisé en validation P3 : couverte par la **réunion** des inscriptions, AC-5 ; voir C-3-21.)*
- **C-3-5** — Refus « année déposée » : décidé par la fonction pure (testée avec `annee_deposee = true`), alimenté
  par le seul site `vat_settings::year_has_filed_period`, qui rend `false` jusqu'à TVA-4.1 ; une garde rougit dès
  qu'une table `vat_returns` existe alors que le marqueur `ACCROCHE-TVA-4` est encore dans la source.
- **C-3-6** — Routes dans un fichier neuf `routes/vat_settings.rs` ; `PUT /vat-settings/years/{year}` crée ou
  remplace (l'année est la clé naturelle) ; simulation par `?dryRun=true` sur les mutations (mêmes contrôles), plutôt
  qu'une route de contrôle séparée ; `GET /vat-settings/status?date=` expose la lecture de l'AC-9.
- **C-3-7** — Les deux tables entrent dans l'**export CSV global** et dans `ABSENCES_ADMISES_EPIC_37` (patron C-1-7,
  C-1-8) : une sauvegarde antérieure se réimporte, la société y est non assujettie.
- **C-3-8** — L'onboarding n'écrit **aucun** réglage par défaut : l'assujettissement se déclare ; la démonstration
  (`kesh-seed`) n'est pas touchée (un module de moins ; les captures se font par l'écran).
- **C-3-9** — Une seule action d'audit `vat_settings.changed` pour toutes les mutations, types d'entité
  `vat_registration` et `vat_year`, détails `{ operation, before, after, warnings, reason }`.
- **C-3-10** (validation P1) — Refus `VALIDATION_ERROR` d'une date ou d'une référence d'autorisation de l'AFC sur une
  année en mode `agreed` (la conception § 2.2 ne parle que d'avertir sans autorisation en `received`). Motif :
  intégrité des données, l'écran ne montre ces champs qu'en reçu, et le passage reçu → convenu les vide. Alternative :
  les admettre sans effet (écartée : une valeur orpheline serait lue plus tard comme une autorisation valide).
  Réversible (règle de `kesh-core`, non de la base).
- **C-3-11** (validation P1) — `ANNOUNCEMENT_DEADLINE_PASSED` est de nature `to_verify` et non `exception` : le jour
  de saisie dans Kesh n'est pas la date de l'annonce faite à l'AFC (donnée absente de Kesh, définition de C-3-4).
  Alternative : `exception` avec motif (écartée : elle exigerait un motif pour toute reprise d'une année passée).
  Réversible.
- **C-3-12** (validation P1) — Toute mutation d'une année `N` évalue aussi l'année `N+1` réglée (avertissements,
  jamais de refus, `params.year`). Alternative : ne rien dire (écartée : le changement passerait sous silence).
  Réversible.
- **C-3-13** (validation P2) — Sur une année dont une période est déposée, `VAT_YEAR_FILED` refuse la création, la
  suppression et la modification de la méthode, de la périodicité, du mode et des champs d'autorisation ; les
  conventions `prices_include_vat` (non légale) et `round_payable_to_5ct` (« modifiable au dépôt », conception
  § 2.1) restent modifiables. Alternative : tout refuser (écartée : contredit la conception). Réversible.
- **C-3-14** (validation P2, précise C-3-12) — La réévaluation porte sur les années réglées `N+1` à `N+3` (plus
  longue remontée des règles), par les seuls avertissements de changement et `YEARLY_RETURN_TOO_EARLY` ; elle
  s'applique aussi aux mutations d'inscription (années dont la couverture change et leurs trois suivantes). Une
  année `N-1` non réglée ne déclenche aucun avertissement de changement. Alternative : `N+1` seule (écartée : un
  changement de `N` peut rendre `N+3` prématurée sans rien dire). Réversible.
- **C-3-15** (validation P2) — `GET /vat-settings` rend `rules` (`periodicitiesByMethod`, `flatRateAllowed`) tiré
  des constantes de `kesh-core` et d'`org_type` : l'écran ne recopie pas la table des périodicités (DRY).
  Alternative : table recopiée dans le frontend (écartée : deux sources). Réversible (champ ajouté).
- **C-3-16** (validation P2) — `CheNumber` retire aussi le suffixe `VAT` (affichage en anglais), pour qu'un numéro
  copié de l'écran se ressaisisse. Alternative : afficher `TVA` en anglais (écartée : `VAT` est l'usage anglais).
  Réversible.
- **C-3-17** (validation P3) — `VAT_FLAT_RATE_NOT_ALLOWED` ne se contrôle qu'à la création d'une année et quand la
  modification fait devenir `flat_rate` la méthode ; une année déjà en taux forfaitaire d'une société qui a cessé
  d'être `Association` reste modifiable. Alternative : refuser toute sauvegarde d'une telle année (écartée : elle
  bloquerait la correction d'une convention, sans rien protéger). Réversible (règle de `kesh-core`).
- **C-3-18** (validation P3) — `YEARLY_RETURN_TOO_EARLY` exige `N-1` non connue en annuel : une année annuelle qui
  prolonge l'annuel de `N-1` n'est pas un retour. Alternative : la formule sans cette condition (écartée : elle
  réavertissait `exception`, motif exigé, à chaque année annuelle qui suit un retour prématuré déjà motivé). Réversible.
- **C-3-19** (validation P3) — `NEW_REGISTRANT_NET_TAX_RATE` vise l'année du `registered_from` de toute inscription
  (la première, ou une reprise après cessation, nouvel assujettissement), non de la seule première ; nature
  `to_verify`, sans motif. Alternative : la première seule (écartée : une reprise est un nouvel assujettissement au
  sens de l'art. 78 OTVA, point à confirmer). Réversible.
- **C-3-20** (validation P4) — La migration crée ses deux tables par `CREATE TABLE` **sans** `IF NOT EXISTS`, verdict
  P5 `tracked-by-sqlx`. Motif : c'est la forme de toutes les migrations du dépôt et de tva1-1a, et la garde
  `absences_admises_epic_37_sont_gardees` (`backup.rs:1168`) cherche `CREATE TABLE <TABLE>` dans le SQL normalisé —
  la forme conditionnelle la ferait rougir. Alternative : garder `IF NOT EXISTS` et apprendre la forme à la garde
  (écartée : un fichier de plus touché, pour une idempotence que sqlx assure déjà). Réversible avant la première
  application dans une base persistante (P8).
- **C-3-21** (validation P4) — Conséquences de la couverture par la réunion des inscriptions : `YEAR_NOT_REGISTERED`
  et `YEAR_PARTIALLY_REGISTERED` se jugent sur la réunion ; une inscription **jointive** à la précédente (lendemain
  de son `registered_to`) n'est pas un nouvel assujettissement pour `NEW_REGISTRANT_NET_TAX_RATE` ; dans
  `YEARLY_RETURN_TOO_EARLY`, « connue » veut dire réglée, quelle que soit la couverture ; le refus `VAT_YEAR_FILED`
  d'une mutation d'inscription n'interroge que les années réglées (la différence des plages est infinie quand une
  borne vaut `NULL`, et une année déposée est toujours réglée). Alternative : la lecture par inscription (écartée :
  elle contredirait l'AC-5 et avertirait à tort d'un simple changement de numéro). Réversible (règles de
  `kesh-core`).
- **C-3-22** (validation P5) — `dryRun` n'exige jamais le motif : une simulation dont un avertissement est de
  nature `exception` rend `200 { warnings }` sans `reason`, et seule la mutation réelle rend
  `400 VAT_SETTINGS_REASON_REQUIRED`. Motif : l'écran appelle `dryRun` avant de savoir qu'il doit demander un motif.
  Alternative : rendre le `400` dès la simulation (écartée : le flux de l'écran, AC-15, s'y briserait). Réversible
  (règle de route). Le paramètre se lit à la main (`true` / `false`) pour rendre le JSON `VALIDATION_ERROR`.
- **C-3-23** (validation P6) — La section du manuel utilisateur, la ligne du guide d'API et les notes de version
  s'appellent « Paramètres TVA », du nom de l'écran (*Paramètres → TVA*), et non « Réglages TVA » : la garde G2
  `aucun_renvoi_au_menu_reglages` refuse le mot capitalisé « Réglages » dans les manuels français et le `README.md`.
  Alternatives : « Assujettissement et années de TVA » (écartée : ne renvoie pas à l'écran). Réversible (texte).
- **C-3-24** (validation P7) — Les avertissements d'une mutation se jugent **par différence** : ceux de l'état après,
  moins ceux déjà présents dans l'état avant (même fonction d'évaluation, clé `(code, params.year)`). Motif : sans
  cela, la modification d'une simple convention, ou d'une année éloignée, ferait exiger de nouveau un motif pour un
  avertissement `exception` d'une année voisine déjà enregistrée. Alternative : tout réémettre à chaque mutation
  (écartée : motif exigé pour un écart qui ne vient pas de la mutation). Réversible (règle de `kesh-core`).
  *(Amendée à la validation P8 : C-3-28.)*
- **C-3-25** (validation P7) — Ordre des contrôles d'une mutation, identique en simulation et en mutation réelle :
  tous les `VALIDATION_ERROR`, puis `404`, puis `409 OPTIMISTIC_LOCK_CONFLICT`, puis les refus de droit
  (`VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`, `VAT_FLAT_RATE_NOT_ALLOWED`, `VAT_PERIODICITY_INCOMPATIBLE`), puis,
  pour la mutation réelle seule, `VAT_SETTINGS_REASON_REQUIRED`. Motif : un `Result<_, Refus>` unique rend le premier
  refus ; sans ordre écrit, deux règles violées à la fois rendraient un code au hasard de l'écriture. Alternative :
  laisser libre (écartée : test non déterministe). Réversible.
- **C-3-26** (validation P7) — L'écran affiche un refus par le libellé traduit de son **code** quand le code figure à
  la table des libellés (codes `VAT_*`), et le message du serveur (`errorMessageOf`) pour tout autre refus
  (`VALIDATION_ERROR`, qui nomme le champ, `OPTIMISTIC_LOCK_CONFLICT`). Alternative : toujours le message du serveur
  (écartée : en français littéral, il serait lu tel quel en allemand, en italien et en anglais). Réversible (écran).
- **C-3-27** (validation P7) — Libellés de l'écran : méthodes, périodicités, modes et natures par **clés littérales**
  (un `i18nMsg` par valeur) ; codes d'avertissement et de refus par deux tables littérales, patron de la G24, soit
  deux familles dynamiques de `i18n-keys.test.ts`. Alternative : tout en tables (écartée : cinq familles dynamiques
  de plus à tenir aux gardes pour douze valeurs). Réversible (écran).
- **C-3-28** (validation P8, amende C-3-24) — La différence des avertissements porte sur la clé
  `(code, params.year, nature)`, et **tout** avertissement d'année porte `params.year` (l'année mutée comprise). Motif :
  une mutation peut confirmer un écart — `NET_TAX_RATE_TOO_EARLY` d'une année passe de `to_verify` (décompte arrêté sur
  une année inconnue) à `exception` quand l'année manquante est créée dans une autre méthode ; sans la nature, l'écart
  confirmé serait tenu pour « déjà présent », ni rendu ni motivé. Les avertissements d'opération (`MID_YEAR_CHANGE`,
  `REGISTRATION_YEARS_NOT_SET`, `EXEMPTION_THRESHOLD`) restent hors différence. Alternative : ne rendre que
  l'avertissement dont la nature s'aggrave (écartée : un ordre des natures à définir pour un gain nul, un `to_verify`
  rendu de nouveau n'exigeant rien). Réversible (règle de `kesh-core`).
- **C-3-29** (validation P8) — La plage d'une inscription en cours, pour `REGISTRATION_YEARS_NOT_SET`, s'arrête au
  31 décembre de la plus grande des années du jour (Zurich) et de `registered_from`. Motif : sans borne, la liste
  des années non réglées irait jusqu'à 9999. Alternatives : la dernière année réglée (écartée : une société sans
  réglage n'aurait aucune borne), l'année suivant celle du jour (écartée : elle n'est pas encore à régler).
  Réversible (règle de `kesh-core`).
- **C-3-30** (validation P8) — Les libellés paramétrés des avertissements ont leur propre garde : `kesh-core` déclare
  les paramètres de chaque code, le test Rust de la liste close exige les mêmes variables dans les quatre catalogues,
  un test Vitest rend chaque libellé sans `{ $x }` survivant. Motif : `i18n-entrees-a-variables.test.ts` ne relève
  que les sites à clé littérale, et la table passe par un site à gabarit. Alternative : un `i18nMsg` littéral par code
  (écartée : dix-neuf sites au lieu d'une table, contre C-3-27). Réversible (tests).
- **C-3-31** (développement) — Le dépôt `vat_settings` expose deux formes de lecture : générique en exécuteur
  (`load_for_company`, `status_at`, par `sqlx::Acquire` : pool, connexion, transaction) et sur connexion
  (`load_for_company_on`, `status_at_on`, `&mut MySqlConnection`). Motif : le futur d'un handler Axum qui appelle la
  forme générique sur `&mut **tx` n'est pas `Send` (inférence de durée de vie de `Acquire<'a>`), ce qui rend le
  handler non montable ; la forme sur connexion le permet, et tva1-4 l'appellera dans sa transaction. Alternative :
  une seule forme sur connexion (écartée : l'export global et les tests lisent sur le pool). Réversible.
- **C-3-32** (développement ; *remplacé par C-3-37, annoté le 2026-12-05, revue P2*) — `year_has_filed_period` prend `&mut Transaction` (et non un exécuteur générique) :
  il n'est appelé que sous le verrou de société. Réversible à la branche des dépôts (TVA-4.1).
- **C-3-33** (développement) — L'avertissement d'année réévalué pour une **inscription** touche l'année elle-même
  (tous ses avertissements d'année, dont la couverture `YEAR_PARTIALLY_REGISTERED`) et ses trois suivantes réglées
  (avertissements de changement seuls), toujours par différence. Motif : « Couverture modifiée par une inscription »
  (AC-7) nomme les années touchées et leurs suivantes ; la couverture d'une année touchée est l'information la plus
  directe. Alternative : n'évaluer que les avertissements de changement aussi pour l'année touchée (écartée : la
  couverture devenue partielle ne serait pas dite). Réversible (`kesh-core`).
- **C-3-34** (développement) — Messages des refus `VAT_*` : `Display` de `Refus` dans `kesh-core`, première lettre
  capitalisée et point final par l'API ; `details` porte `{ method, periodicity }`, `{ otherRegistrationId }` ou
  `{ year }`. Le statut de `GET /status` rend `reason` `not_registered` ou `year_not_set`. Réversible.
- **C-3-35** (développement) — La garde Rust de la liste close est **G28** de `textes_coherents.rs` (numéro suivant
  G27) ; une autre story de l'epic qui ajouterait une garde la renumérote à la fusion. Le suffixe de clé d'un code se
  dérive du code (`VAT_` et `SETTINGS_` retirés, minuscules, tirets) et Vitest l'égale à la table. Réversible.
- **C-3-36** (développement) — Le numéro TVA s'affiche par une clé à variable (`vat-settings-number-display` :
  `{ $number } TVA`, `MWST`, `IVA`, `VAT`), et l'écran pré-remplit une inscription neuve avec l'IDE de la société
  (`GET /companies/current`), sans bloquer si la lecture échoue. Réversible.
- **C-3-37** (revue de code P1, L8) — `year_has_filed_period` devient générique en exécuteur (`Acquire`), comme
  l'AC-8 le nomme et comme `status_at` ; remplace C-3-32. Le corps ne lit encore rien (pas d'`acquire().await`) :
  les handlers restent `Send`. Si TVA-4.1, en branchant la requête, rend le futur d'un handler non `Send` (C-3-31),
  elle reprend le patron `status_at` / `status_at_on` (note au doc-comment). Alternative : garder `&mut Transaction`
  et écrire l'écart (écartée : l'AC-8 nomme un exécuteur). Réversible.
- **C-3-38** (revue de code P1, L7) — `REGISTRATION_YEARS_NOT_SET` liste au plus `ANNEES_NON_REGLEES_MAX`
  (cinquante) années, les **premières** sans réglage de l'inscription, dans l'ordre. Motif : une inscription du
  1000-01-01, admise par les bornes, ne doit emplir ni la réponse, ni l'audit, ni l'écran ; cinquante couvre toute
  inscription réelle (une borne de dix, essayée d'abord, tronquait les onze années d'un cas réel de
  `vat_settings_e2e`) ; garder les premières dit où le réglage commence à manquer. Alternatives : les plus récentes
  (écartée : une inscription jusqu'au 9999-12-31 rendrait les dernières années du calendrier) ; un paramètre « et N
  autres » (écartée : nouveau paramètre de libellé dans les quatre
  catalogues et G28 pour un cas d'école). Réversible (`kesh-core`).
- **C-3-39** (revue de code P1, M2) — Le refus `VAT_FLAT_RATE_NOT_ALLOWED`, l'aide de l'écran, le manuel et le guide
  d'API disent **la règle légale** (collectivités publiques, associations, fondations ; art. 37 al. 5 LTVA) **puis la
  limite de Kesh** (sociétés de type Association seulement), séparément. Le comportement ne change pas (Q-3-4).
  Réversible (textes).
- **C-3-40** (revue de code P1, L2, L3) — Écran : après un `409 OPTIMISTIC_LOCK_CONFLICT`, le dialogue reprend la
  ligne à jour (sa `version`) en gardant la saisie, et la simulation se refait ; une ligne disparue ferme le dialogue
  (refus en notification). La méthode **courante** d'une année en taux forfaitaire reste offerte dans la liste
  (`offeredMethods(rules, current)`), même si la société n'est plus Association (C-3-17). Réversible.
- **C-3-41** (revue de code P1, L6) — `MID_YEAR_CHANGE` se lit « changement d'une année déjà commencée » (quatre
  locales, repli, manuel) : il couvre l'année en cours comme une année passée qu'on corrige, conformément à la lettre
  de l'AC-7 (émis dès le 1er janvier N). Alternative : ne l'émettre que pour l'année en cours (écartée : change le
  comportement fixé par l'AC-7). Réversible (textes).

## Questions produit

- **Q-3-1** (tva1-3) — Périodicités admises pour le taux forfaitaire (la note de droit ne confirme que l'annuel,
  § 3.2 — précisé à la validation P2 de tva1-3 ; l'avertissement ne vise plus que les trois autres).
  *Proposition suivie* : les quatre admises, avertissement `to_verify` pour les trois non annuelles (systématique
  avant la validation P2), constante unique.
- **Q-3-2** (tva1-3) — Effective → TDFN : « trois ans » (loi) ou « trois périodes complètes » (Info TVA 12) ?
  *Proposition suivie* : trois périodes complètes, constante nommée, avertissement seulement.
- **Q-3-3** (tva1-3) — Société qui cesse d'être `Association` avec une année en taux forfaitaire : refuser le
  changement d'`org_type`, ou avertir ? *Proposition suivie* : rien en tva1-3 ; issue à ouvrir, refus proposé.
- **Q-3-4** (tva1-3) — Collectivités publiques et fondations non modélisées par `org_type` (taux forfaitaire).
  *Proposition suivie* : limite écrite, issue à ouvrir.
- **Q-3-5** (tva1-3) — Retrait rétroactif d'une autorisation (art. 80 OTVA) sur une année déposée : bloqué par
  `VAT_YEAR_FILED`. *Proposition suivie* : garder le refus ; la réouverture du dépôt (TVA-4.4) le lève.
- **Q-3-6** (tva1-3) — Motif exigé pour les seuls avertissements `exception`, non pour les « à vérifier ».
  *Proposition suivie* : oui.
- **Q-3-7** (tva1-3) — Radiation en cours d'année après le dépôt d'une période : `VAT_YEAR_FILED` se juge par année.
  *Proposition suivie* : garder le refus par année, la réouverture (TVA-4.4) le levant ; un refus par période se
  décidera en TVA-4 avec `vat_returns`.
- **C-3-42** (revue de code P3, 2026-12-05) — Choix d'affichage : sur l'écran des paramètres TVA, l'aide « le taux
  forfaitaire n'est pas offert » est masquée dès que la liste des méthodes contient `flat_rate`, y compris pour une
  société qui n'est plus de type Association et dont l'année est déjà en taux forfaitaire (la méthode courante reste
  offerte pour ne pas la perdre ; la limite est l'issue de Q-3-3). Réversible : une aide propre à ce cas.

### Story tva1-5 — Ligne d'écriture codée, côté saisie (fiche du 2026-12-05)

- **C-5-1** — Le formulaire lit la méthode à la date par `GET /vat-settings/status?date=` (81-3), une fois par date, et
  non par le champ `method` de la proposition (qui n'est servie qu'au choix d'un compte). Alternative : la méthode de la
  dernière proposition ; écartée (un code choisi à la main n'en a pas). Réversible.
- **C-5-2** — Le compte de la ligne de TVA générée se trouve par rôle (`VatPayable` pour une vente, `VatRecoverable`
  pour un achat, singletons), comme le serveur juge la ligne `tax` (C-4-17) ; absent : pas de génération, avis.
  Alternative : les désignations des réglages de facturation (`defaultVatRecoverableAccountId`) ; écartée, le serveur
  refuserait une ligne `tax` sur un compte sans rôle. Question Q-5-2.
- **C-5-3** — Un groupe par code : les bases d'un même code partagent un groupe et une ligne de TVA ; un code neuf
  prend le plus petit numéro libre ; une ligne relue garde son groupe. Conforme à la conception § 1.3. Réversible.
- **C-5-4** — La ligne générée se recalcule tant que son montant n'est pas retouché ; retouchée, relue ou venue de
  l'assistant, elle est gardée et l'écart s'avertit. Alternative : recalcul toujours ; écartée (Kesh ne recalcule pas
  la TVA facturée, art. 28 LTVA). Réversible.
- **C-5-5** — Part non déductible : ligne ordinaire sans code au compte de la **première base** du groupe, même côté
  (C-4-18). Alternative : une ligne par base au prorata ; écartée (arrondis multiples). Question Q-5-3.
- **C-5-6** — Colonne « Code TVA » affichée seulement si la société a un code actif ou si une ligne en porte un ;
  sinon aucun appel neuf (patron de la colonne analytique). Réversible.
- **C-5-7** — Grand livre et journal : le code au JSON et à l'écran seulement ; CSV et PDF inchangés (précédents
  C-15-1b-6, 37-4). Question Q-5-4.
- **C-5-8** — Écran des comptes : `defaultVatCodeId` omis du `PUT` si la liste des codes ne s'est pas chargée (absent =
  inchangé) ; jamais un retrait par défaut de chargement. Réversible.
- **C-5-9** — Assistant TVA achat : calcul inchangé (TVA-2.1) ; à l'insertion, si un code d'achat est proposé pour la
  charge et que la méthode est effective, la charge devient `base` et la ligne d'impôt préalable de l'assistant la
  ligne `tax` du groupe (aucune génération, pas de doublon) ; sinon lignes sans code. Question Q-5-5.
- **C-5-10** — Avertissements de la réponse (`warnings`) : avis non bloquant après l'enregistrement ; l'écart est
  aussi calculé à l'écran avant l'envoi, par la règle de 81-4b AC-5 (le serveur reste juge). Réversible.
- **C-5-11** — Le rôle de la ligne se dérive du compte (compte de TVA → `tax`, sinon `base`) ; pas de sélecteur de
  rôle à l'écran ; rôles différés non offerts (TVA-7). Alternative : un sélecteur ; écartée (le serveur refuse toute
  autre combinaison, rangs 6 et 7). Réversible.
- **C-5-12** — Les codes arrivent au formulaire par une prop `vatCodes` (défaut `[]`) chargée par les pages, comme
  `projects` : les tests existants du formulaire restent verts sans nouveau mock. Réversible.
- **C-5-13** — Signal de taille déclaré (quatre écrans, trois modules) : découpe 5a (formulaire et fiche) / 5b (comptes,
  grand livre, journal) proposée, non appliquée ; la validation tranche. Question Q-5-6.

- **C-5-14** (validation P1, 2026-12-05) — Taille : **81-5 n'est pas découpée** (3 modules, deux écrans sur quatre sans
  logique propre, second gate et second E2E que la découpe coûterait). Déclencheur écrit à la fiche : non-convergence
  de la validation ou de la revue (règle de splitting préventif) → découpe 5a (formulaire et fiche, AC-1 à AC-10) /
  5b (comptes, grand livre, journal, AC-11 et AC-12). Tranche C-5-13 et Q-5-6. Réversible.
- **C-5-15** (validation P1) — La ligne de TVA ne se génère que sur un **geste de l'utilisateur** dans la session,
  jamais au chargement, jamais sur un groupe relu, jamais quand l'écriture porte déjà une ligne sur le compte de TVA
  voulu (avis : coder cette ligne pour la lier). Alternative : générer dès qu'un groupe est sans ligne `tax` codée ;
  écartée (double TVA silencieuse sur une écriture relue ou saisie à la main). Précise C-5-4. Réversible.
- **C-5-16** (validation P1) — Préfixes de clés i18n : `journal-entries-vat-*` (et non `journal-entry-vat-*`, dette
  #30), `reports-ledger-*`, `reports-journal-*`, `accounts-*` ; pas de clé fabriquée par gabarit : tables littérales
  pour les textes choisis par un code (patron `vat-settings-labels.ts`). Corrige la fiche. Réversible.
- **C-5-17** (validation P1) — Rapports : la jointure `vat_codes` porte le prédicat de société
  (`vc.company_id = je.company_id`) ; défense en profondeur, `journal_entry_lines` n'ayant pas de `company_id`.
  Alternative : se fier au rang 1 de 81-4b ; écartée (un code étranger s'est enregistré avant lui et pourrait
  survivre). Réversible.
- **C-5-18** (validation P1) — Assistant TVA achat : ne code pas quand le code proposé a `deductiblePct` < 100
  (l'assistant ne scinde pas) ; code sinon, un taux choisi différent de celui du code étant averti par le serveur.
  Précise C-5-9 et Q-5-5. Réversible (TVA-2.1 reprend l'assistant). Le champ « Code TVA par défaut » de l'écran des
  comptes n'est envoyé que s'il est affiché (précise C-5-8). C-5-6 et C-5-12 s'entendent **du formulaire** : les pages
  chargent la liste des codes (`includeInactive=true`, lot tolérant), un appel neuf pour toute société.
- **C-5-19** (validation P2, 2026-12-05) — Trois précisions du formulaire : (a) seule une ligne **sans code** sur le
  compte de TVA voulu bloque la génération (avis « codez-la ») ; une ligne codée y est la ligne `tax` de son propre
  groupe et ne bloque pas un autre groupe (précise C-5-15, dont « codée ou non » bloquait le second code d'une écriture
  relue) ; (b) un code **proposé** (non choisi, non relu) est retiré quand la proposition suivante rend `null`, échoue
  ou n'est pas demandée (compte vidé, compte de TVA) — alternative : le garder ; écartée (faux rattachement muet,
  p. ex. un code de vente laissé sur une ligne de banque après correction du compte) ; (c) la ligne déductible et la
  ligne non déductible d'une scission forment une paire : une retouche de l'une marque les deux, la suppression de
  l'une garde l'autre et marque le groupe « TVA retirée », le retrait seul retire les deux (précise C-5-5). Réversible.
- **C-5-20** (validation P2) — Les avertissements après envoi se libellent par une table et **un** gabarit
  `journal-entries-vat-warning-…`, patron de `vat-settings-labels.ts`, déclaré aux trois tables de
  `i18n-keys.test.ts` (`SITES_GABARIT_ATTENDUS`, `MOTIFS_DYNAMIQUES`, `CARDINALITES` ; `sitesGabarit` 14 → 15).
  Alternative : un appel `i18nMsg` littéral par code ; écartée (le patron du dépôt pour les codes du serveur, et la
  cardinalité en dur qui rougit sur un code ajouté à la table). Pas de garde Rust du type G28 liant la table aux codes
  de `AvertissementTva` (81-4b) : limite écrite, un code inconnu s'affichant par son code. Corrige la fiche (C-5-16
  disait « pas de clé fabriquée par gabarit »). Réversible.

- **C-5-21** (découpage, 2026-12-05) — **81-5 est découpée** en **81-5a** (formulaire et fiche de l'écriture, AC-1 à AC-10)
  et **81-5b** (écran des comptes, grand livre et journal, AC-11 et AC-12), chacune avec sa part des AC de textes, de
  manuel et de recette : l'orchestrateur applique le déclencheur C-5-14 dès la P2, quatre MEDIUM sur cinq étant nés des
  corrections de la P1, tous côté formulaire (la P2 jugeait le déclencheur non atteint, la sévérité baissant). Alternative :
  une P3 sur la fiche entière ; écartée (le recyclage est constaté, la P3 ne le résorberait pas). 81-5b dépend de 81-4a et
  de 81-1b, non de 81-5a ; les deux se fusionnent dans l'ordre où elles sont prêtes et la seconde recompte les compteurs
  de `i18n-keys.test.ts`. Remplace C-5-14 (« non découpée »). Réversible.
- **C-5-22** (validation P3 de 81-5a, 2026-12-05) — La colonne « Code TVA » du formulaire ne s'affiche pas sur
  « un code actif » seul : le jeu suisse est installé actif à toute société neuve (81-1a AC-9), si bien que ce critère
  l'aurait imposée, avec l'avis de non-assujettissement et des appels de proposition, à une société qui n'est pas
  assujettie. Elle s'affiche si une ligne porte un code, ou si un code est actif **et** que le statut TVA de la date
  est `subject` ou `year_not_set` ; jamais pour `not_registered` sans ligne codée ; statut illisible : affichée avec
  l'avis. Le statut se lit donc dès qu'un code est actif, la colonne ou non ; taux et propositions seulement colonne
  affichée. Alternative : la colonne pour tout code actif (critère d'origine, C-5-6) ; écartée (contredit le principe
  « la saisie d'une société sans TVA ne change pas »). Précise C-5-6. Réversible. Question Q-5-8.
- **C-5-23** (validation P3) — Les lignes du brouillon gagnent une identité (`LineDraft.uid`, attribuée par le module de
  saisie TVA, optionnelle) : séquences de proposition, marques et paire de la scission s'adressent par `uid`, jamais par
  rang, la ligne de TVA s'insérant au milieu du tableau et `removeLine` décalant les rangs. L'état d'écran des lignes
  générées vit dans `vatMark` (`group`, `part` `tax` ou `rest`, `touched`), séparé de `vat` : la part non déductible est
  une ligne sans code (C-4-18) et n'a pas de `vat`. « TVA retirée » est un état du module, par groupe. Précise C-5-4 et
  C-5-19 (c). Réversible.
- **C-5-24** (validation P3) — `isVatAccountRole` et `isVatTaxRole` (`vat-lines.ts`) prennent `string | null` : le type
  `AccountRole` du frontend ne gagne les rôles différés qu'à 81-5b, et 81-5a ne touche pas `accounts.types.ts`
  (indépendance des deux filles, C-5-21). Sur un compte de rôle différé, la cellule du code est désactivée. Réversible
  (le paramètre se resserre une fois les deux filles fusionnées).
- **C-5-30** (validation P8 de 81-5a, 2026-12-05) — Deux précisions du formulaire. (a) **Le groupe ne suit `groupFor`
  qu'à la pose d'un code** (neuf, changé, ou *Aucun*) ; le changement de compte ne re-dérive que le rôle, et
  `groupFor` rend le groupe actuel d'une ligne dont le code ne change pas. Alternative : regrouper aussi au changement
  de compte (lecture de la P7, L-1) ; écartée — une base du second groupe relu d'un même code passait au premier, la
  ligne de TVA du second restait sans base. Précise C-5-3 et C-5-27 b. (b) **Sur un compte de rôle différé, une ligne
  qui porte déjà un code** (choisi ou relu, gardé au changement de compte) garde une cellule qui n'offre que *Aucun*,
  pour que le refus `VAT_BASE_LINE_ON_VAT_ACCOUNT` ait un remède à l'écran ; sans code, la cellule reste désactivée.
  Alternative : retirer le code d'office ; écartée (un code choisi ou relu n'est jamais retiré sans geste, AC-3).
  Précise C-5-24. Réversible.
- **C-5-25** (validation P3 de 81-5b, 2026-12-05) — Écran des comptes : le champ « Code TVA par défaut » s'affiche
  quand la liste des codes s'est chargée **et** que le compte porte déjà un défaut, ou que la liste compte un code actif
  et que la société a au moins une inscription TVA (`GET /vat-settings`, `registrations` non vide ; lecture en échec :
  affiché, comme le statut illisible de C-5-22) ; jamais si la liste des codes a échoué. L'envoi suit le patron du compte
  miroir (`mirrorFieldForUpdate`) : la clé seulement si la valeur change. Alternatives : « la liste compte un code »
  (critère de la fiche avant P3) ; écartée — le jeu suisse est installé à toute société neuve (81-1a AC-9), le champ
  serait apparu à toute société non assujettie ; le statut à la date du jour (`/vat-settings/status`) ; écarté — un
  défaut de compte n'est pas daté, et une inscription future ou passée doit permettre de le poser ou de le retirer.
  Précise C-5-8 et C-5-18. Réversible. Question Q-5-9.
- **C-5-26** (validation P3 de 81-5b) — Les quatre rôles de TVA se reconnaissent à l'écran des comptes par le même
  prédicat que le formulaire, `isVatAccountRole` (`vat-lines.ts`, C-5-24) ; la première des deux filles qui en a besoin
  l'ajoute, l'autre l'importe (règle déjà écrite pour la fonction de libellé d'un code). Alternative : une liste propre
  à la page des comptes ; écartée (DRY : une troisième copie de `AccountRole::is_vat_account`). Réversible.
- **C-5-27** (validation P4 de 81-5a, 2026-12-05) — Trois précisions du formulaire. (a) **Prédicat d'affichage
  unique** : la colonne « Code TVA » du formulaire (C-5-22) et le champ « Code TVA par défaut » de l'écran des comptes
  (C-5-25) s'affichent par **une** fonction pure, `showVatCodeField({ carriesCode, hasActiveCode, registration })`
  (`frontend/src/lib/features/vat-codes/vat-code-visibility.ts`), vraie si `carriesCode`, ou si `hasActiveCode` et
  `registration` ∈ {`registered`, `unknown`} ; `registration` ∈ {`registered`, `not_registered`, `unknown`, `pending`}.
  Le formulaire tire `registration` du statut à la date (`subject` ou `year_not_set` → `registered`), l'écran des
  comptes de l'inscription non datée (`registrations` non vide), et ajoute sa condition « liste chargée ». La première
  des deux filles qui en a besoin l'ajoute, l'autre l'importe (règle de C-5-26). Alternative : deux règles écrites
  chacune dans son écran ; écartée (DRY, et la valeur « en vol » n'était dite que d'un côté). **81-5b doit s'aligner**
  (AC-1 de 81-5b : nommer le prédicat). (b) **Groupe d'une ligne dont le code change** : elle quitte son groupe pour
  celui des bases du nouveau code (le plus petit numéro), sinon le plus petit numéro libre ; « une ligne relue garde son
  groupe » ne vaut que tant que son code ne change pas (sans quoi `VAT_GROUP_MIXED_CODES`, que l'écran ne permet pas de
  lever). Précise C-5-3. (c) **Génération par groupe éligible** : un geste sur une base rend son groupe éligible, et la
  génération s'évalue à chaque changement de ses entrées, arrivées asynchrones comprises (code proposé, statut, taux,
  cours) ; la colonne qui apparaît fait proposer les comptes déjà posés. Précise C-5-15. Réversible.
- **C-5-28** (validation P4 de 81-5b, 2026-12-05) — Écran des comptes, quatre précisions. (a) **Chargement** : la liste
  des codes et les réglages TVA se lisent une fois, dans un `$effect` propre (patron `loadCompany`), non dans celui de
  `loadAccounts` relancé à chaque coche de `showArchived` ; deux lectures indépendantes à trois états. (b) **Refus du
  serveur** (`VALIDATION_ERROR` sur `defaultVatCodeId`, `VAT_DEFAULT_ON_VAT_ACCOUNT`) : au pied du formulaire, message
  du serveur tel quel ; alternative « sous le champ » écartée (aucun champ structuré dans `VALIDATION_ERROR`, il faudrait
  lire le texte). (c) **Rôle de TVA choisi** : le champ se vide et ne se restaure pas au retour à un autre rôle ; la
  requête porte alors le rôle et `defaultVatCodeId: null`, que 81-4a doit juger sur l'état résultant (contrôle à T0 ;
  sinon la story s'arrête et le dit). (d) *Aucun* réemploie `accounts-mirror-none`. Précise C-5-8, C-5-25, C-5-27.
  Réversible.
- **C-5-29** (validation P5 de 81-5a, 2026-12-05) — Trois précisions de la règle du geste (C-5-27 c) et du groupe
  (C-5-27 b). (a) **La marque d'éligibilité est portée par la ligne** (son `uid`), non par le groupe : une ligne sans
  code n'a pas de groupe, que la proposition crée ; un groupe est éligible s'il compte une base touchée, et un groupe
  qui compte une ligne dont le `vat` a été relu à l'ouverture est « gardé » (jamais généré tant que son code ne change
  pas). Alternative : marque par groupe, écartée (rien à marquer au geste du parcours nominal). (b) **Le rattrapage des
  propositions est borné aux comptes choisis par l'utilisateur dans la session** (registre des demandes différées) :
  en modification, tous les comptes sont posés au montage et le statut arrive ensuite ; sans cette borne, ouvrir une
  écriture pour en changer le libellé aurait codé ses lignes. Alternative : rattraper toute ligne sans code ; écartée
  (écriture silencieuse sur une écriture relue). (c) **Numéro de groupe libre** = porté par aucune ligne, ligne de TVA
  comprise, quel que soit son code (sans quoi la base passée au code B reprenait le numéro de la ligne de TVA du code
  A). S'ajoutent deux précisions sans alternative : évaluation de génération idempotente, et statut et taux datés
  (aucun recalcul sur ceux d'une autre date). Précise C-5-3, C-5-15, C-5-27. Réversible.
- **C-5-31** (validation P5 de 81-5b, 2026-12-05) — Écran des comptes, deux précisions. (a) **L'envoi du défaut suit
  l'affichage** : `vatDefaultFieldForCreate(selected, shown)` et `vatDefaultFieldForUpdate(account, selected, shown)`
  rendent `{}` quand `shown` (le booléen même qui affiche le champ) est faux. Sans quoi le rôle de TVA choisi, qui vide
  l'état du champ (C-5-28 c), envoyait `null` sur un compte qui porte un défaut alors que la liste des codes était en vol
  ou en échec — un défaut retiré sur un échec de chargement, contre C-5-8. Dans ce cas, la clé est absente et le refus
  `VAT_DEFAULT_ON_VAT_ACCOUNT` du serveur s'affiche au pied du formulaire. Alternative : ne vider l'état qu'à champ
  affiché ; écartée (deux conditions au lieu d'une, et la fonction pure resterait aveugle au masquage). (b) *Aucun* a sa
  clé, `accounts-vat-default-none`, et ne réemploie plus `accounts-mirror-none` : « Keines » (de-CH) s'accorde à
  « das Konto », non à « der MWST-Code ». Remplace C-5-28 (d) ; précise C-5-8, C-5-28 c. Réversible.
- **C-5-32** (validation P6 de 81-5b, 2026-12-05) — Écran des comptes, deux précisions. (a) **Le champ « Code TVA par
  défaut » est un composant**, `features/accounts/AccountVatDefaultField.svelte` (patron `AccountMirrorField.svelte` :
  `<select>` natif, `idPrefix` `account-create` / `account-edit`, `data-testid` `{idPrefix}-dialog-vat-default` et
  `-hint`), et les deux fonctions pures d'envoi sont dans `features/accounts/vat-default.ts` (patron `mirror.ts`).
  Alternative : deux blocs dans les deux dialogues de la page ; écartée (DRY, page de 1070 lignes, aucun sélecteur
  nommé pour les tests). (b) **Les lectures des codes et des réglages TVA ne se lancent que pour un rôle qui peut
  modifier** (`canModify()`) : la consultation n'ouvre aucun dialogue. Alternative : les lire pour tout rôle ;
  écartée (deux appels sans usage). Précise C-5-28 a. Réversible.
- **C-5-33** (validation P7 de 81-5b, 2026-12-05) — Écran des comptes, deux précisions. (a) **Les options du champ « Code
  TVA par défaut » se calculent depuis le défaut du compte ouvert** (propriété `current` du composant, fonction pure
  `vatDefaultOptions(codes, current)` de `features/accounts/vat-default.ts` : codes actifs, plus `current` s'il est
  inactif), non depuis la valeur courante du `<select>`, et sans l'effet d'`AccountMirrorField` qui vide une valeur
  absente des candidats. Alternative : options tirées de `value` ; écartée (l'option du code inactif disparaîtrait au
  premier changement de choix, sans retour possible). (b) **Le second compte de l'étape « rôle de TVA + `null` » de
  l'E2E est un compte de passif** : les rôles autres que `DefaultRevenue` n'admettent que l'actif ou le passif
  (`accepts_account_type`), un compte de produit recevrait `ACCOUNT_ROLE_INVALID_FOR_TYPE`. Précise C-5-32 a.
  Réversible.

## Questions produit

- **Q-5-1** (tva1-5) — La ligne de TVA se génère-t-elle d'office (conception § 12 : « générée et liée ») ou par un
  bouton ? *Proposition suivie* : d'office, retirable, non regénérée pour le groupe une fois retirée.
  **Tranchée** (validation P6 de 81-5a, 2026-12-05, C-0-5) : par un bouton explicite du groupe, « Ajouter la ligne de
  TVA », calculée une fois et jamais recalculée d'office.
- **Q-5-2** (tva1-5) — Compte de la ligne générée par le rôle du compte, alors que l'assistant d'achat emploie la
  désignation des réglages de facturation (deux réglages qui peuvent diverger). *Proposition suivie* : le rôle
  (C-5-2, C-4-17) ; l'écart des deux réglages se dit au manuel.
- **Q-5-3** (tva1-5) — Part non déductible au compte de la première base du groupe. *Proposition suivie* : oui (C-5-5).
- **Q-5-4** (tva1-5) — Code TVA absent des exports CSV et PDF du grand livre et du journal. *Proposition suivie* : oui
  jusqu'à TVA-3 (C-5-7).
- **Q-5-5** (tva1-5) — Lignes de l'assistant d'achat codées par la proposition ; non codées si le compte désigné n'a
  pas le rôle `VatRecoverable`. *Proposition suivie* : oui (C-5-9), le calcul de l'assistant étant repris en TVA-2.1.
- **Q-5-6** (tva1-5) — Découper 81-5 en 5a / 5b (dix stories à l'epic). *Proposition suivie* : non découpée à la fiche ;
  la validation tranche (C-5-13).
- **Q-5-7** (tva1-5) — L'epic compte dix stories (81-5 découpée en 81-5a et 81-5b). *Proposition suivie* : oui, découpée
  (C-5-21) ; dépasse la borne de six stories des epics de correction, mais l'Epic 81 est un epic de fonctionnalité nouvelle.
- **Q-5-8** (tva1-5a, validation P3) — Une société qui n'est pas inscrite à la TVA, mais dont le jeu suisse est installé,
  ne voit-elle ni la colonne « Code TVA », ni l'avis de non-assujettissement sur ses écritures ? *Proposition suivie* :
  oui, sauf si une ligne porte déjà un code (C-5-22) ; une société inscrite sans année réglée voit la colonne et l'avis.
- **Q-5-9** (tva1-5b, validation P3) — Le champ « Code TVA par défaut » de l'écran des comptes est-il masqué pour une
  société qui n'a aucune inscription TVA (jeu suisse installé ou non), sauf sur un compte qui porte déjà un défaut ?
  *Proposition suivie* : oui (C-5-25) ; le critère est l'inscription, quelle qu'en soit la période, et non le statut à
  la date du jour.
