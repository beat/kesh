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
