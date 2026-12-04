# Epic TVA-1 — registre des choix autonomes et des questions produit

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
  la release de l'epic n'est pas taguée. *Retenu* : « *depuis la release de l'Epic TVA-1* », à remplacer par le numéro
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

### Story tva1-1b — validation P1 (2026-12-04)

- **C-1b-1** — *Contexte* : `VatCodeKind::form_boxes()` admet 200 pour `sale`, alors que 200 est le total des
  contre-prestations calculé par le décompte (conception § 3.1, `droit-tva.md` § 9.2) et que le jeu n'en porte aucun
  (AC-6 de tva1-1a). *Retenu* : l'écran ne propose pas 200 ; le serveur l'admet toujours (à tracer en issue par
  l'orchestrateur : refuser 200 serait un changement de tva1-1a). *Alternatives* : le proposer (un code sans effet) ;
  le refuser côté serveur (hors périmètre). *Réversibilité* : totale (table de l'écran).
- **C-1b-2** — *Contexte* : le serveur n'exige pas que la cible d'une équivalence soit du même genre que sa source.
  *Retenu* : l'écran propose les codes actifs valides pour la méthode, autres que le code, groupés par genre, celui du
  code en premier ; aucune restriction de genre. *Alternatives* : restreindre au genre (écarté : plus strict que le
  serveur, sans règle de droit pour l'imposer). *Réversibilité* : totale.
- **C-1b-3** — *Contexte* : les règles de l'AC-4 de tva1-1a (chiffres, catégorie) sont recopiées côté écran pour proposer
  les champs. *Retenu* : un module `vat-codes.rules.ts` en entrées d'une ligne, et un test de `kesh-db` qui l'égale à
  `form_boxes()` et `valider_code` dans les deux sens ; le serveur reste l'autorité. *Alternatives* : route de règles
  côté serveur (écartée : aucune route neuve dans cette story) ; recopie sans garde (écartée : dérive silencieuse).
  *Réversibilité* : totale.
- **C-1b-4** — *Contexte* : le `PUT` remplace tout ; le libellé d'un code du jeu est une clé i18n. *Retenu* : tout
  enregistrement renvoie le `label` brut reçu quand le champ n'est pas modifié ; une saisie modifiée est un texte libre.
  *Alternatives* : toujours renvoyer le texte affiché (écartée : perte de la traduction). *Réversibilité* : totale.

### Story tva1-1b — validation P2 (2026-12-04)

- **C-1b-5** (précise C-1b-1 et C-1b-3) — *Contexte* : la garde du miroir des règles était placée dans un module de
  tests de `kesh-db` (`repositories/vat_codes.rs`), alors que la garde des tables de libellés suit le patron G24 dans
  `crates/kesh-api/tests/textes_coherents.rs` (deux extracteurs de fichiers TypeScript dans deux crates) ; et la table
  « sans 200 » contredisait une égalité « dans les deux sens » avec `form_boxes()`. *Retenu* : les deux gardes dans
  `textes_coherents.rs`, un seul extracteur qui échoue fort (patron de `cles_de_la_table_des_reason`) ; la table de
  l'écran est le miroir exact du serveur, 200 et « vente sans chiffre » compris, et l'exclusion de 200 vit dans une
  constante nommée `CHIFFRES_NON_PROPOSES`, que la garde exige incluse dans `form_boxes()`. *Alternatives* : garde dans
  `kesh-core` (un module de plus) ou dans `kesh-db` (écartée : sans rapport avec la persistance, extracteur dupliqué).
  *Réversibilité* : totale (tests seuls).
- **C-1b-6** — *Contexte* : `lint-i18n-ownership.js` refuse un gabarit `vat-category-…` écrit sous
  `lib/features/vat-codes/` ou `lib/features/vat-rates/` (dossier à tiret : préfixe du dossier exigé). *Retenu* :
  l'assistant de libellé de catégorie vit dans `frontend/src/lib/shared/`, employé par l'écran des codes et par celui des
  taux ; l'entrée de la page des taux à `SITES_GABARIT_ATTENDUS` passe à l'assistant. *Alternatives* : entrée à
  `KNOWN_VIOLATIONS` (écartée : liste de dette) ; un second site de gabarit dans la route (écarté : DRY).
  *Réversibilité* : totale.

### Story tva1-1b — validation P3 (2026-12-04)

- **C-1b-7** — *Contexte* : le test G1 doit admettre sept taux 2018-2023 « sur les lignes du passage », mais le source
  LaTeX est coupé en lignes et un taux n'est pas forcément sur la ligne du repère. *Retenu* : le passage est un bloc
  entre deux commentaires `% taux-2018-2023:debut` / `:fin` (patron de `bloc_marque`, G23) ; G1 en retire le bloc avant
  `perimes` et échoue si un marqueur manque. *Alternatives* : repère sur une seule ligne (écarté : un taux sur la ligne
  suivante rougirait) ; G1 déplacé dans `kesh-api` (écarté : un test de plus déplacé sans rapport avec le sujet).
  *Réversibilité* : totale (test et un commentaire TeX).
- **C-1b-8** — *Contexte* : les deux raisons du compte rendu (`exists`, `overlap`) n'ont pas d'ensemble fermé
  énumérable côté serveur (`RateSkipReason` sans `ALL`), alors que la fiche les rangeait parmi les familles à gabarit et
  à garde croisée. *Retenu* : deux clés littérales, sans gabarit ni garde croisée ; un cas de Vitest par raison.
  *Alternatives* : ajouter `RateSkipReason::ALL` à `kesh-db` (écarté : production de `kesh-db` touchée, nextest et module
  de plus pour deux valeurs). *Réversibilité* : totale.
- **C-1b-9** — *Contexte* : `ANGLE_MORT_CLE_EN_COLONNE` est épinglée à la ligne `vat-rates/+page.svelte:63`, que le retrait
  de `categoryLabel` (C-1b-6) décale. *Retenu* : la ligne se relève après le retrait, par la garde ; le site neuf du
  libellé de code est nommé de même. *Alternatives* : épingler au nom de fonction (écarté : changer la garde sort du
  périmètre). *Réversibilité* : totale.

### Story tva1-1b — validation P4 (2026-12-04)

- *Annotation de C-1b-7 (validation P4, 2026-12-04)* : « admettre sept taux 2018-2023 » se lit « admettre les taux
  2018-2023 » — `TAUX_SUISSES_2018_2023` en porte quatre, dont trois non nuls, que G1 exige dans le bloc.
- **C-1b-10** — *Contexte* : tva1-1b, tva1-2a, tva1-2b et tva1-3 touchent des fichiers communs que la fiche ne
  nommait pas (`vat_rates.rs`, `settings/vat-rates/+page.svelte` épinglé par `ANGLE_MORT_CLE_EN_COLONNE`,
  `user-manual.tex:1704` lu par G1, l'extracteur de G24 que tva1-1b et tva1-3 paramètrent tous deux, les numéros de
  garde). *Retenu* : la seconde arrivée relève la ligne épinglée par la garde, reprend le paramétrage de l'extracteur de
  la première, renumérote ses gardes ; un taux 2018-2023 ne s'écrit dans un manuel que dans le bloc
  `% taux-2018-2023` ; la revue du code d'intégration de l'epic le vérifie. *Alternatives* : fixer d'avance l'ordre des
  fusions (écarté : la règle « première terminée, première fusionnée » vaut). *Réversibilité* : totale.
- **C-1b-11** — *Contexte* : la garde d'appartenance (`lint-i18n-ownership.js`) impose `vat-codes-` à tva1-1b et
  `vat-settings-` à tva1-3 : les trois méthodes de décompte se traduisent deux fois. *Retenu* : deux familles, dette
  tracée en issue à la story de solde (DRY, P4). *Alternatives* : famille partagée `vat-method-` dans
  `lib/shared/utils/` (écarté ici : tva1-3 est déjà en développement avec ses clés ; à reprendre par l'issue).
  *Réversibilité* : totale (clés et un assistant).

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
