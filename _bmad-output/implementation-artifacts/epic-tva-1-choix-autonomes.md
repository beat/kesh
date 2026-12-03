# Epic TVA-1 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-1** (kickoff) — Plafond de la story de solde fixé à 4 issues. Alternative : 2 (Epic 56) ; écartée, l'epic
  porte trois migrations et un écran neuf. Réversible au kickoff suivant.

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
