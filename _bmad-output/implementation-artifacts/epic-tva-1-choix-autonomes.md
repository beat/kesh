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

### Story tva1-1b — développement (2026-12-04)

- **C-1b-dev-1** — *Contexte* : AC-1, forme du dialogue. *Retenu* : un composant `VatCodeDialog.svelte` de la feature
  (`Dialog` du projet), la page en route ; confirmation de suppression et d'installation, compte rendu : trois
  `Dialog` de la page. *Alternatives* : formulaires en ligne (patron de la page des taux) ; tout dans la page.
  *Réversibilité* : totale.
- **C-1b-dev-2** — *Contexte* : AC-1, champ de la part déductible. *Retenu* : `<input type="text" inputmode="decimal">`
  lu par `decimalOf` (nombre, chaîne ou `null`), la virgule lue comme point : un champ numérique du navigateur ne
  laisse pas toujours passer la virgule. *Alternatives* : `type="number"` (patron des taux, avec le cas `badInput`).
  *Réversibilité* : totale.
- **C-1b-dev-3** — *Contexte* : AC-1, l'extracteur unique de G24, G28 et G29. *Retenu* : `entrees_d_une_table(source,
  ouverture, motif d'entrée, fermeture)` ; `cles_d_une_table(source, ouverture)` en est le cas `clé: [` / `};`, **même
  nom et même signature que chez tva1-3** (C-3-27), pour que la fusion n'ait qu'un extracteur ; `liste_sur_une_ligne`
  pour les deux constantes. *Alternatives* : paramétrer par l'ouverture seule (ne lit pas la table des règles, fermée
  par `];`). *Réversibilité* : totale (tests seuls).
- **C-1b-dev-4** — *Contexte* : AC-1, G28 « égale `valider_code` ». *Retenu* : les règles du serveur sont **déduites**
  de `valider_code` (chiffres de 0 à 999 et aucun, avec et sans catégorie), puis égalées à `form_boxes()` : le miroir
  ne recopie rien du serveur. *Alternatives* : recopier `categorie_exigee` (privée). *Réversibilité* : totale.
- **C-1b-dev-5** — *Contexte* : E2E, nombres du compte rendu. *Retenu* : attribut `data-count` sur chaque liste du
  compte rendu et `data-testid` par raison de taux ignoré (`vat-codes-report-skip-<raison>`), la spec ne lisant aucun
  libellé traduit. *Alternatives* : compter les éléments d'une liste séparée par des virgules (fragile).
  *Réversibilité* : totale.
- **C-1b-dev-6** — *Contexte* : E-1 de tva1-2a (C-2a-dev-8). *Retenu* : le chemin « Paramètres → Codes TVA → Installer
  le jeu suisse » rétabli dans les **deux** messages qui disent l'installation du jeu (`error-vat-rate-not-valid-at-date`,
  `-at-invoice-date`, quatre locales, repli Rust et test e2e), `vat-codes-title` inscrit à `SECTIONS_PARAMETRES` ; le
  troisième (`-today`, l'article) ne parle pas du jeu et reste tel quel. *Alternatives* : ajouter le chemin au troisième
  (sans objet : le remède y est de choisir un taux en vigueur). *Réversibilité* : totale.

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
