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
- **C-0-4** (orchestrateur, 2026-12-04, écrit en validation P5 de tva1-4a) — Le dispositif de verrous sur les codes
  TVA (lectures verrouillantes, fonctions `*_locked`, ordre `companies` → code, rejeu des routes des codes, tests à deux
  connexions) recyclait des défauts depuis trois passes (P1 → P4) : il est remplacé par le plus simple. (1) L'intégrité
  repose sur les clés étrangères `RESTRICT` : un `DELETE` de code employé échoue en 1451, traduit en
  `409 VAT_CODE_IN_USE` ; une ligne ou un compte qui vise un code supprimé entre-temps échoue en 1452, traduit en `400`
  nommant le champ (`lines[].vat.codeId` / `defaultVatCodeId`) ; aucune lecture verrouillante neuve, aucune fonction
  `*_locked` / `*_for_update`, aucun rejeu ajouté. (2) Le gel des champs structurants d'un code employé reste contrôlé
  sans verrou : la fenêtre de course (première utilisation pendant un `PUT` du code) est une limite écrite (fiche,
  `docs/api-external.md`), avec une issue à ouvrir. (3) Les AC, tâches, tests de concurrence et obligations reportées
  sur tva1-4b qui en dépendaient sont retirés. Sans effet sur le comportement visible hors de ces courses.
  Alternatives : garder le dispositif (recyclage constaté) ; verrou sentinelle sur toute écriture codée (sérialise la
  saisie). Réversible : un verrou se rajoute sans changer le contrat.
  *(Précisé en validation P6 de tva1-4a : « aucun rejeu ajouté » vaut pour les lectures et les routes d'écriture ; le
  `DELETE` d'un code est rejoué sur interblocage, décision de l'orchestrateur, C-4a-p6-1.)*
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

### Story tva1-4 — Ligne d'écriture codée, côté serveur (fiche du 2026-12-04)

- **C-4-1** — Migration `20261204000001_journal_lines_vat.sql`, postérieure à `20261203000003` de tva1-3. Réversible
  avant publication.
- **C-4-2** — Un seul champ `vat: Option<LineVat>` sur `NewJournalEntryLine` (et un objet `vat` dans la requête et la
  réponse de l'API, omis quand absent), patron de `foreign` (Story 37-3a). Alternatives : quatre champs à plat (quatre
  lignes de plus à chaque site de construction, JSON moins lisible) ; un `Default` (contraire au principe du type).
  Réversible avant publication.
- **C-4-3** — Index `idx_jel_vat_code (vat_code_id, entry_id)` ; la date vit sur `journal_entries` et son index
  `(company_id, entry_date)` existe déjà. Alternative : dénormaliser la date sur la ligne (colonne de plus, à tenir
  au `PUT`) ; écartée, mesure de performance laissée à TVA-3. Réversible (index seul).
- **C-4-4** — `vat_base_amount` positif, sens donné par le côté de la ligne ; `CHECK` de cohérence (tout ou rien,
  groupe 1-999, base sur rôle `tax`/`tax_deferred` seulement), en plus de la liste des quatre rôles. Alternative : les
  règles en Rust seulement ; écartée, la forme est stable (patron `chk_jel_fx_all_or_none`). Assouplir un `CHECK` plus
  tard reste hors de la liste de P3.
- **C-4-5** — Rôles différés **non singletons** : `singleton_role` inchangée (la modifier serait un `MODIFY COLUMN`),
  plans comptables inchangés. Alternative : singletons (garde des plans `chart_of_accounts/mod.rs:787` → comptes neufs
  dans les trois plans, rien pour les sociétés existantes). Question Q-4-3.
- **C-4-6** — `chk_accounts_role` supprimée puis recréée à douze valeurs, **sans** marqueur `-- breaking-skip-bump:` :
  l'opération n'est pas dans la liste de P3 et élargit la liste ; commentaire SQL explicatif. Alternative : le marqueur
  par prudence ; écartée (P4 vise les opérations listées). La passe de validation peut le contester.
- **C-4-7** — L'écran des comptes (liste des rôles, libellés `account-role-*`, tests de longueur du frontend) est
  laissé à tva1-5 : tva1-4 ne touche aucun fichier du frontend. Un compte de rôle différé posé par l'API s'affiche
  d'ici là sans libellé propre.
- **C-4-8** — Rôles `base_deferred` et `tax_deferred` admis par la base, **refusés par l'API** (`400
  VAT_ROLE_DEFERRED_NOT_SUPPORTED`) jusqu'à TVA-7. Réversible (TVA-7 lève le refus).
- **C-4-9** — Le contrôle des doublons du `POST` ignore les attributs de TVA.
- **C-4-10** — La contre-passation recopie les attributs de TVA (débit et crédit permutés) et ne les contrôle pas :
  elle reflète une écriture acceptée. Alternative : la contrôler (bloquerait une contre-passation datée d'une année
  non assujettie).
- **C-4-11** — Colonnes neuves **hors** `ABSENCES_ADMISES_EPIC_37` (précédent 47-1 ; la règle générique tolère une
  colonne nullable absente). Alternative : les y inscrire (patron 37-3a).
- **C-4-12** — `journal_entry_lines.vat_code_id` et `accounts.default_vat_code_id` sont deux **emplois** (`ON DELETE
  RESTRICT`) : un code défaut d'un compte ne se supprime pas et ses champs structurants se figent. Alternative : le
  défaut en `ON DELETE SET NULL`, hors emplois (modification des comptes sans entrée d'audit) ; écartée.
- **C-4-13** — La proposition est servie par une route de lecture `GET /vat-codes/proposal`, source unique pour
  tva1-5. Alternative : recalcul côté client depuis `GET /accounts`, `GET /vat-codes` et le statut (règle dupliquée).
- **C-4-14** — Le serveur ne recopie jamais d'office le défaut du compte sur une ligne reçue sans `vat`. Question Q-4-4.
- **C-4-15** — Au `PUT`, un code inactif déjà porté par l'écriture avant la modification est admis (patron C-1a-rp1-3).
- **C-4-16** — Hors assujettissement, refus des codes `sale` à catégorie de taux, `purchase`, `acquisition`,
  `correction`. Question Q-4-5.
- **C-4-17** — « Compte de TVA » se décide par le rôle du compte (`VatPayable`, `VatRecoverable`, et les variantes
  différées pour le refus d'une base), non par les désignations des paramètres de facturation ; une ligne `tax` exige
  `VatPayable` ou `VatRecoverable`. Question Q-4-2.
- **C-4-18** — Scission : la part non déductible est une ligne ordinaire sans code sur le compte de la charge ; le
  serveur contrôle la part déductible par l'avertissement base × taux × part déductible (`scinder_tva`, arrondi de
  `line_vat_amount`). Question Q-4-1.
- **C-4-19** — Découpage de tva1-4 (sept modules) : tva1-4a (partie A, schéma et transport ; dérogation écrite pour les trois
  crates qui ne reçoivent que `vat: None`) et tva1-4b (partie B, proposition et contrôles, quatre modules). Alternative :
  découpe plus fine du rollout mécanique ; écartée, il ne porte aucune règle. Réversible tant que tva1-4a n'est pas développée.
- **C-4a-v1-1** (validation P1 de tva1-4a) — `POST /journal-entries/conversions` partage la ligne de requête de la
  saisie : une ligne d'une conversion qui porte `vat` est **refusée** (`400 VALIDATION_ERROR`, `details.entry`), avant
  la transaction. Alternative : transporter le code comme à la saisie (les contrôles de tva1-4b s'appliqueraient par
  `create_in_tx_with_policy`) ; écartée, une conversion entre devises ne porte pas de TVA, et le refus laisse l'ouverture
  possible plus tard sans rupture. Réversible.
- **C-4a-v1-2** (validation P1 de tva1-4a) — tva1-4a ne lit pas le code reçu : inconnu → `400 FOREIGN_KEY_VIOLATION`
  générique, d'une autre société → enregistré ; remplacés par `400 VAT_CODE_NOT_FOUND` en tva1-4b ; la branche de
  l'epic ne se publie pas sans tva1-4b, et aucun test de tva1-4a ne fige ces comportements. Alternative : porter le rang 1
  de tva1-4b dans tva1-4a ; écartée pour garder la frontière transport / contrôles. Réversible.
- **C-4a-v1-3** (validation P1 de tva1-4a) — `codeId` et `group` reçus en `i64` : un `group` hors 1-999, même hors
  `i16`, rend le `400` de forme ; un type non entier rend le `422` d'Axum, comme `accountId`. Alternative : chaînes
  (patron `ForeignLineRequest`, `400` partout) ; écartée, `accountId` et `projectId` sont déjà des entiers. Réversible
  avant publication.
- **C-4a-v1-4** (validation P1 de tva1-4a) — `defaultVatCodeId` omis de la réponse d'un compte quand il n'est pas posé
  (patron `currency`, `mirrorAccountId`, C-37-9). Alternative : toujours rendu, `null` compris ; écartée, le JSON d'un
  compte sans défaut changerait. Réversible avant publication.
- **C-4a-v1-5** (validation P1 de tva1-4a) — Concurrence des emplois : `PUT` et `DELETE /vat-codes/{id}` lisent la
  ligne du code `FOR UPDATE` puis comptent les emplois en lecture verrouillante (`LOCK IN SHARE MODE`), les écritures
  et les comptes ne prenant pas le verrou sentinelle de la société. Alternative : faire prendre le verrou sentinelle à
  toute écriture codée ; écartée, elle sérialiserait toute la saisie d'une société. Réversible.
  *(Retiré en validation P5 de tva1-4a : C-0-4.)*
- **C-4a-p2-1** (validation P2 de tva1-4a) — `accepts_account_type` ne change pas pour `VatPayableDeferred` et
  `VatRecoverableDeferred` : son bras `_` accepte déjà actif et passif (décision D1 de la 14-3a). Alternative : fixer le
  côté (passif / actif) des rôles différés ; écartée, contraire à D1 (le plan de l'utilisateur décide du côté).
  Réversible.
- **C-4a-p2-2** (validation P2 de tva1-4a) — `AccountUpdate` porte le défaut par un type à trois états
  `DefaultVatCodeChange` (`Unchanged`, `Clear`, `Set`), patron `MirrorChange` ; les refus du défaut se jugent dans la
  transaction du dépôt, sous le verrou de la ligne du compte. Alternative : `Option<i64>` et contrôles en pré-vol de la
  route ; écartée, elle ne distingue pas « absent » de « `null` » et laisse une course avec l'archivage. Réversible.
- **C-4a-p2-3** (validation P2 de tva1-4a) — Le refus de `vat` dans une conversion se lit sur les lignes de la requête,
  avant `parse_entry_body` ; un `vat` de mauvais type rend le `400` de l'extracteur `ConversionBody` (et non le `422`
  de `POST` / `PUT`), écrit à `docs/api-external.md`. Alternative : refuser après l'analyse de forme ; écartée, un `vat`
  mal formé et un `vat` bien formé recevraient des messages différents pour la même raison. Réversible.
- **C-4a-p2-4** (validation P2 de tva1-4a) — Les lectures verrouillantes de la concurrence des emplois sont deux
  fonctions neuves du dépôt (`find_by_id_for_company_for_update`, `references_of_for_update_in_tx`) ; les fonctions
  existantes restent non verrouillantes, tva1-4b lisant le code de chaque ligne à chaque écriture. Alternative : rendre
  les fonctions existantes verrouillantes ; écartée (sérialisation de la saisie sur la ligne du code). Réversible.
  *(Précisé en validation P3 de tva1-4a, C-4a-p3-1 : la première fonction devient
  `find_by_id_for_company_locked` à deux modes ; le motif « sérialisation » ne vaut que pour un `FOR UPDATE`.)*
  *(Retiré en validation P5 de tva1-4a : C-0-4, aucune fonction verrouillante neuve.)*
- **C-4a-p2-5** (validation P2 de tva1-4a) — `LineVat` dérive `Debug, Clone, PartialEq, Eq, Serialize, Deserialize`,
  `VatLineRole` aussi et `Copy` : `JournalEntryLineDraft` les dérive et porte le champ. Sans alternative utile (le
  brouillon ne compilerait pas). Réversible.
- **C-4a-p2-6** (validation P2 de tva1-4a) — `insert_lines` nomme les quatre colonnes de TVA dans ses deux `INSERT`
  (NULL liés pour une ligne sans `vat`), les montages de schéma antérieur recevant les colonnes neuves. Alternative :
  ne nommer les colonnes que pour une ligne codée (quatre formes d'`INSERT`) ; écartée, la lecture exige de toute façon
  les colonnes sur ces montages. Réversible.
- **C-4a-p3-1** (validation P3 de tva1-4a) — Le code TVA lu pour une écriture qui le pose se lit en **lecture courante
  partagée** (`LOCK IN SHARE MODE`) : le défaut d'un compte dès tva1-4a, le code de chaque ligne en **tva1-4b**. Une
  fonction neuve `find_by_id_for_company_locked(tx, company_id, id, mode)` (`Partage` / `Exclusif`) sert ces lectures
  et celles du `PUT` / `DELETE` d'un code (`Exclusif`). Motif : une lecture non verrouillante peut précéder le commit
  d'un `PUT` structurant ou d'un `DELETE` du code (jugement sur un état ancien, ou `1452` au lieu du refus de forme) ;
  deux verrous partagés ne s'excluent pas, et le contrôle de clé étrangère de l'écriture en prend déjà un — la saisie
  n'est pas sérialisée. Ordre des verrous inchangé (`companies` d'abord dans les deux gestes, puis le code). Alternative :
  lecture non verrouillante et fenêtre écrite comme limite ; écartée, le contrôle de tva1-4b porterait sur un code
  qu'un geste concurrent vient de changer. Réversible.
  *(Retiré en validation P5 de tva1-4a : C-0-4 retient l'alternative — lecture non verrouillante, clés étrangères
  `RESTRICT`, fenêtre écrite comme limite.)*
- **C-4a-p3-2** (validation P3 de tva1-4a) — Un `PUT` d'écriture dont une ligne omet `vat` l'écrit **sans code**
  (sémantique de remplacement, comme `projectId` ; les lignes n'ont pas d'identifiant), écrit à `docs/api-external.md`
  § 8 bis et testé. **tva1-5** : le formulaire de modification relit et renvoie `vat` de chaque ligne (sinon l'écran
  retirerait les codes posés par l'API). Alternative : garder le code d'une ligne « inchangée » ; écartée, rien
  n'identifie une ligne d'un `PUT` à l'autre. Réversible avant publication.
- **C-4a-p3-3** (validation P3 de tva1-4a) — Les champs de `VatLineRequest` sont des `Option` à `#[serde(default)]`
  (patron `ForeignLineRequest`) : un `codeId`, un `role` ou un `group` absent rend le `400` de forme nommant le champ,
  et non le `422` « missing field » d'Axum ; `vat` absent ou `null` = ligne sans TVA. Alternative : champs requis
  (`422`) ; écartée, un client recevrait deux codes pour deux défauts de même nature. Réversible avant publication.
- **C-4a-p4-1** (validation P4 de tva1-4a) — Les routes `PUT` et `DELETE /vat-codes/{id}` rejouent leur transaction
  entière sur interblocage (`crate::retry::retry_app_on_deadlock`) : un cycle existe avec le `PUT` d'une écriture
  (lignes supprimées portant le code, puis réinsertion, contre le décompte verrouillant du code). Alternative : un
  décompte sans verrou sur les lignes (rouvre la fenêtre de C-4a-v1-5) ; écartée. Le `PUT` d'écriture est déjà rejoué.
  Réversible.
- **C-4a-p4-2** (validation P4 de tva1-4a) — Corrige « ordre des verrous inchangé » de C-4a-p3-1, vrai pour un compte,
  faux pour la création d'écriture : l'ordre à tenir est `companies` → code ; à la création, tva1-4b prend `companies`
  en partage (avancé, non neuf : l'en-tête le prend) avant la première lecture d'un code, seulement si une ligne porte
  `vat` ; à la modification, la lecture précède le `DELETE` des lignes. Alternative : lire le code après l'en-tête
  (le refus de forme viendrait après une écriture à défaire). Réversible.
- **C-4a-p4-3** (validation P4 de tva1-4a) — Les tests de concurrence des emplois : le détenteur du code est une
  **modification** d'écriture (la création et le compte prennent `companies` d'abord, la sentinelle bloquerait avant le
  verrou du code) ; le test du compte affirme l'attente sur `companies` ; mutation du `FOR UPDATE` constatée. Sans
  alternative utile (un test qui ne peut pas rougir ne protège rien). Réversible.
  *(C-4a-p4-1 à C-4a-p4-3 retirés en validation P5 de tva1-4a : C-0-4 — ni rejeu des routes des codes, ni ordre de
  verrous imposé à tva1-4b, ni test à deux connexions.)*
- **C-4a-p5-1** (validation P5 de tva1-4a, application de C-0-4) — Traductions : la 1451 d'un `DELETE /vat-codes/{id}`
  se traduit **dans la route** (`409 VAT_CODE_IN_USE`, `details.id` pris au chemin, le message de MariaDB ne portant
  pas l'identifiant du parent), sur le préfixe `Cannot delete or update a parent row` (toute clé vers `vat_codes` qui
  n'est pas un emploi est `CASCADE`) ; les 1452 de `fk_jel_vat_code` et `fk_accounts_default_vat_code` dans la
  traduction **globale** (nom de contrainte et préfixe `Cannot add or update a child row`, patron #184), en
  `400 VALIDATION_ERROR` nommant le champ, clé i18n `error-vat-code-reference-unknown` ; tests sans concurrence (forme
  du message au dépôt, traduction en unitaire). Alternatives : un numéro d'erreur porté par `DbError` (changement de
  la variante partagée, hors périmètre) ; un code d'erreur dédié (`VAT_CODE_NOT_FOUND` appartient à tva1-4b, avec
  `details.line`, que la 1452 ne peut pas fournir). Réversible.
  *(C-4a-v1-2 précisé du même coup : un `codeId` inexistant rend ce `400` nommant `lines[].vat.codeId`, et non plus le
  `FOREIGN_KEY_VIOLATION` générique.)*
- **C-4a-p6-1** (orchestrateur, validation P6 de tva1-4a ; remplace la limite (b) écrite en P5) — Le `DELETE
  /vat-codes/{id}` est rejoué sur interblocage au lieu d'écrire l'interblocage `DELETE` d'un code ↔ `PUT` d'une
  écriture qui le garde comme limite : la tentative entière de `delete_vat_code` est enveloppée dans l'enveloppe
  **`AppError`** `crate::retry::retry_app_on_deadlock` (`retry.rs:40`), la 1451 étant traduite dans la tentative et
  tout autre `AppError` (1213 compris) rendu inchangé. Ce n'est pas l'enveloppe `DbError`
  `kesh_db::retry::retry_on_deadlock` qu'emploie `update_journal_entry` (`routes/journal_entries.rs:1195`) : la
  tentative du `DELETE` ouvre sa transaction dans le handler et rend `AppError` ; les deux enveloppes partagent
  `retry_with`. Aucune lecture verrouillante ajoutée ; le `PUT` d'un code n'est pas rejoué ; test de forme (le corps
  de `delete_vat_code` appelle le rejeu avant `delete_in_tx`), pas de test à deux connexions. Alternative : limite
  écrite et issue (P5) ; écartée par l'orchestrateur. Réversible.
- **C-4a-p6-2** (validation P6 de tva1-4a) — Les refus du défaut d'un compte, jugés dans le dépôt, se portent par deux
  variantes neuves de `DbError` : `VatCodeReferenceRefused { field, reason }` (inconnu ou d'une autre société,
  inactif ; réponse `400 VALIDATION_ERROR` nommant le champ, clés `error-vat-code-reference-unknown` et
  `error-vat-code-reference-inactive`, la première étant aussi celle de la traduction des 1452) et
  `VatDefaultOnVatAccount { account_id }` (`400 VAT_DEFAULT_ON_VAT_ACCOUNT`, `details.accountId`). Alternatives :
  `DbError::InvalidInput(String)` (ne porte ni le champ ni l'identifiant) ; un contrôle en pré-vol de la route par le
  pool (écarté en P2 : refus jugés hors transaction). Réversible avant publication.
  *(Précisé en validation P7 de tva1-4a : `account_id` devient `Option<i64>`, C-4a-p7-1.)*
- **C-4a-p6-3** (validation P6 de tva1-4a) — `VAT_ROLE_DEFERRED_NOT_SUPPORTED` est une variante `AppError` dédiée avec
  `details.line` (rang 1-based) et un message sans argument, contrôlée dans `parse_entry_body` après le contrôle du
  rôle et avant celui du groupe. Alternative : un `VALIDATION_ERROR` de forme (perd le code stable que TVA-7 lèvera).
  Réversible (TVA-7 lève le refus).
- **C-4a-p7-1** (validation P7 de tva1-4a) — `VAT_DEFAULT_ON_VAT_ACCOUNT` à la **création** d'un compte : le refus
  précède l'`INSERT`, le compte n'a pas d'identifiant ; la variante porte `account_id: Option<i64>`, `details.accountId`
  posé à la modification, `details` absent à la création. Ordre des refus du défaut : code inconnu ou d'une autre
  société, code inactif, compte de TVA. Alternatives : `details.accountId: null` à la création (un champ toujours
  présent mais vide, contre la convention « omis quand absent ») ; `details.role` (le rôle refusé) à la place de
  l'identifiant (perd le compte visé à la modification). Réversible avant publication.

### Story tva1-4b — Ligne codée, contrôles et proposition (validation P1, 2026-12-04)

- **C-4b-v1-1** — Les avertissements de TVA remontent du dépôt par un champ `vat_warnings: Vec<AvertissementTva>` de
  `JournalEntryWithLines` (vide hors contrôle), le refus par `DbError::VatLineRefused(RefusTva)` puis une variante
  `AppError` dédiée. Alternatives : nouveaux types de retour de `create_with_policy` et d'`update` (signatures de
  tous les appelants) ; recalcul des avertissements dans la route (lecture en double, et l'audit, écrit au dépôt, ne
  les aurait pas). Réversible avant publication.
- **C-4b-v1-2** — Le refus `VAT_CODE_NOT_REGISTERED` porte `details.reason` (`not_registered` / `year_not_set`, le
  motif de `StatutTva::NonAssujetti` de tva1-3) et deux messages. Alternative : un message unique (une société
  inscrite dont l'année n'est pas réglée lirait qu'elle n'est pas assujettie). Réversible.
- **C-4b-v1-3** — Hors assujettissement, la proposition rend le défaut du compte s'il est actif et admis par le rang 3
  (`outside`, `sale` sans catégorie), jamais d'équivalent. Alternative : ne rien proposer (une proposition plus
  stricte que les contrôles, sans motif). Réversible.
- **C-4b-v1-4** — En méthode effective, un groupe dont le code a une catégorie de taux et qui n'a aucune ligne `tax`
  reçoit l'avertissement `VAT_AMOUNT_DEVIATION` (`found` = `0.00`) quand l'attendu n'est pas nul. Alternative : ne
  contrôler que les lignes `tax` (la TVA oubliée passerait sans signal jusqu'à la concordance de TVA-3). Réversible.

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
- **Q-4-1** (tva1-4) — Part non déductible d'un code d'achat : ligne ordinaire sans code sur le compte de la charge, ou
  ligne codée (même code, rôle `base`) ? *Proposition suivie* : sans code (C-4-18).
- **Q-4-2** (tva1-4) — « Compte de TVA » par le rôle du compte seul, ou aussi par les désignations des paramètres de
  facturation ? *Proposition suivie* : le rôle seul (C-4-17).
- **Q-4-3** (tva1-4) — Rôles différés non singletons dès TVA-1 ; en faire des singletons plus tard serait un
  `MODIFY COLUMN` de `singleton_role`. *Proposition suivie* : non singletons (C-4-5).
- **Q-4-4** (tva1-4) — Le serveur recopie-t-il d'office le défaut du compte sur une ligne reçue sans code ?
  *Proposition suivie* : non, contrat des intégrations inchangé (C-4-14).
- **Q-4-5** (tva1-4) — Codes refusés hors assujettissement. *Proposition suivie* : ventes imposables, impôt préalable,
  acquisitions, corrections ; hors champ et ventes sans taux admis (C-4-16).
- **Q-4-6** (tva1-4) — Dérogation à la borne de six stories de l'epic : neuf stories, par les découpages de tva1-1, tva1-2 et tva1-4.
  *Proposition suivie* : oui, la découpe n'ajoute rien au périmètre.
- **Q-4b-1** (tva1-4b, validation P1) — Impôt sur les acquisitions hors assujettissement : l'art. 45 al. 2 let. b LTVA
  (*non relu dans `droit-tva.md`*) y soumet une personne non inscrite au-delà de 10 000 CHF d'acquisitions par année
  civile ; le rang 3 de tva1-4b refuse pourtant un code `acquisition` à une date non assujettie (C-4-16). *Proposition
  suivie* : refus (conception § 1.3, `droit-tva.md` § 5), limite écrite ; à trancher avant TVA-3.

### Story tva1-4b — validation P2 (2026-12-04)

- **C-4b-p2-1** — La course d'un changement de réglage TVA pendant l'écriture est une limite écrite : le réglage se lit
  sans verrou (`status_at_on`, instantané de la transaction), comme la borne du verrou de période. Alternative : verrou
  partagé sur les réglages (chaque écriture attendrait toute modification de réglage, gain nul). Issue à ouvrir : « une
  écriture codée peut être jugée sur le réglage TVA d'avant un changement validé pendant sa transaction » (limite
  assumée de tva1-4b, bornée dès TVA-4 par `VAT_PERIOD_FILED`). Réversible.
- **C-4b-p2-2** — Le refus de TVA du dépôt (`DbError::VatLineRefused`) est rendu par un bras du `match db_err` d'
  `AppError::Database` et une table `vat_line_db_refusal`, non par une variante `AppError` dédiée (que rien ne
  produirait). Alternative : variante dédiée avec conversion explicite dans les routes (un second chemin d'erreur).
  Corrige le transport de C-4b-v1-1 (le champ `vat_warnings` est inchangé). Réversible.
- **C-4b-p2-3** — `JournalEntryWithLines.vat_warnings` est `#[serde(skip)]` et la déstructuration du serveur MCP prend
  `..`. Alternative : dériver `serde` sur `AvertissementTva` et sérialiser (changerait un JSON qu'aucune route ne rend).
  Réversible.

### Story tva1-4b — validation P3 (2026-12-04)

- **C-4b-p3-1** — Les onze clés i18n des refus de ligne s'écrivent `error-vat-line-<code en minuscules à tirets>` (rang
  3 : `error-vat-line-not-registered`, `error-vat-line-year-not-set`), et le message d'un refus d'une ligne passe par
  `line_message` (`kesh-api/src/errors.rs`). Alternative : clés au soulignement du motif (`not_registered`), forme
  que le catalogue n'emploie pas. Réversible avant publication.
- **C-4b-p3-2** — La route de proposition lit compte, codes, équivalences et statut dans une seule transaction de
  lecture ; `accounts::find_by_id_in_company` devient générique sur l'exécuteur. Alternative : lecture du compte sur le
  pool, hors transaction (instantané différent des autres lectures). Réversible.
