# Story 81-1c : Codes lisibles et chiffres datés

Status: drafted

> ⚠️ **Suspendue — conception à arrêter** (2026-12-05). Une étude est en cours sur la TVA étrangère et sur une
> dimension de **pays** pour les codes, les taux et les décomptes ; elle peut changer le jeu de codes, la table des
> chiffres datés et le sélecteur. Cette fiche est un **brouillon** : aucune validation n'est à lancer avant que la
> conception soit arrêtée. Ce qui suit vaut proposition, à reprendre alors.

<!-- Fiche écrite en mode non interactif sur la décision de conception du 2026-12-05 (« décision 81-1c », hors
     dépôt), qui fait foi pour cette story et s'ajoute à la conception de la TVA opposable et à la note de droit. -->

**Epic** : 81 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** :
`story/tva1-1c-codes-lisibles`, partie de `epic/tva-1-codes` après 81-1a, 81-1b, 81-2a, 81-2b, 81-3, 81-4a.
**Issue** : refs #394 (le `closes` est porté par la PR de l'epic). **Migration** : **aucune** (C-1c-3).
**Dépend de** : 81-1a (jeu suisse, `valider_code`, routes `/vat-codes`), 81-1b (écran des codes, gardes G31 et G32),
81-2a (`find_for_category_at_date`, `?date=`), 81-2b (chargeur daté `TauxALaDate`), 81-3 (`GET /vat-settings/status`).
**Bloque** : 81-5a et 81-5b (qui emploieront le sélecteur, § *Ce que 81-5a et 81-5b reprennent*), l'Epic 82 (fiches
d'écran 82-1b, 82-2b, 82-3c, 82-4b, 82-5b, adaptées par le coordinateur après la fusion de 81-1c). **81-4b** lit les
codes par leur identifiant et leurs attributs, jamais par leur nom court : elle n'est pas touchée (à relire à T0).

**Modules touchés** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` — **cinq**, à la borne ; plus
`docs/` (manuel `.tex`, `api-external.md`). **Signal de splitting levé** (§ *Splitting préventif*) : découpe proposée
en 81-1c (serveur) et 81-1d (sélecteur), **non appliquée**.

## Story

En tant qu'**utilisateur d'une société assujettie**,
je veux **des codes TVA lisibles** (TVA, IPI, EXPORT…) **et un seul sélecteur de code**, qui me montre pour chaque code
son nom clair, le taux et le chiffre du formulaire **à la date de l'opération**, filtré selon le compte et la méthode
de l'année,
afin de **choisir le bon code sans connaître la numérotation de l'AFC**, et que le chiffre suive la version du
formulaire (302 avant 2024, 303 depuis) sans que le code change de nom.

**Ce que cette story ne fait pas** : aucune colonne de code sur la ligne d'écriture (81-5a) ni sur l'écran des comptes
(81-5b) — elles emploieront le sélecteur ; aucun rapport par chiffre (TVA-3) ; aucun chiffre TDFN par activité (TVA-6) ;
aucune migration.

## Contexte

Le jeu de 81-1a nomme ses codes par le chiffre du formulaire (`220`, `400N`, `383`) : un code porte ainsi une
numérotation qui **change avec le formulaire** (les ventes imposables passent de 302/312/342 à 303/313/343 en 2024,
l'impôt sur les acquisitions de 382 à 383) et que l'utilisateur ne connaît pas. La décision du 2026-12-05 :

1. des **codes lisibles et stables**, en français, qui remplacent ceux du jeu suisse ;
2. le **chiffre devient un attribut daté** : table « genre et catégorie → chiffre » par version du formulaire, tenue
   par Kesh ; le taux reste lu à la date (81-2a) ;
3. **rien n'est publié**, mais la migration `20261203000001_vat_codes.sql` a pu être appliquée sur des bases de dev
   persistantes (Epic 82 empilé) : elle ne se modifie pas (P8) ;
4. un **sélecteur unique**, factorisé, réemployé partout.

## Le jeu suisse — vingt-cinq codes

Libellés : clés `vat-code-std-<code en minuscules>` (C-1-5 de 81-1a), texte français ci-dessous, traduits dans les
trois autres locales ; **les codes restent en français** dans les quatre. `EFF` = méthode effective seule ; `TOUTES` =
effective, TDFN, taux forfaitaire (lecture de Q-1-2, inchangée). Part déductible 100 pour tous. Chiffre : fixe
(`form_box` posé) ou **dérivé** (`form_box` vide, chiffre lu dans la table datée de l'AC-2).

| Code | Genre | Chiffre | Catégorie | Méthodes | Libellé (fr-CH) | Remplace |
|---|---|---|---|---|---|---|
| `TVA` | sale | dérivé (302 / 303) | normal | EFF | Vente au taux normal | `VN` |
| `TVARED` | sale | dérivé (312 / 313) | reduced | EFF | Vente au taux réduit | `VR` |
| `TVAHEB` | sale | dérivé (342 / 343) | special | EFF | Vente au taux spécial (hébergement) | `VS` |
| `OPTION` | sale | 205 | normal | TOUTES | Prestation exclue imposée par option (art. 22 LTVA) | `205` |
| `EXPORT` | sale | 220 | — | TOUTES | Exportation (art. 23 al. 2 ch. 1 LTVA) | `220` |
| `EXONERE` | sale | 220 | — | TOUTES | Autre prestation exonérée (art. 23 LTVA) | *(neuf)* |
| `PSETR` | sale | 221 | — | TOUTES | Prestation fournie à l'étranger | `221` |
| `TRANS` | sale | 225 | — | TOUTES | Transfert selon la procédure de déclaration (art. 38 LTVA) | `225` |
| `EXCLU` | sale | 230 | — | TOUTES | Prestation exclue (art. 21 LTVA) | `230` |
| `DIMCP` | sale | 235 | normal | EFF | Diminution de la contre-prestation, taux normal | *(neuf)* |
| `DIMCPRED` | sale | 235 | reduced | EFF | Diminution de la contre-prestation, taux réduit | *(neuf)* |
| `DIMCPHEB` | sale | 235 | special | EFF | Diminution de la contre-prestation, taux spécial | *(neuf)* |
| `DIVERS` | sale | 280 | — | TOUTES | Divers (déductions du chiffre d'affaires) | `280` |
| `APSETR` | acquisition | dérivé (382 / 383) | normal | TOUTES | Impôt sur les acquisitions (art. 45 LTVA) | `383` |
| `IPM` | purchase | 400 | normal | EFF | Impôt préalable — matériel et prestations | `400N` |
| `IPMRED` | purchase | 400 | reduced | EFF | Impôt préalable — matériel et prestations (taux réduit) | `400R` |
| `IPMHEB` | purchase | 400 | special | EFF | Impôt préalable — matériel et prestations (taux spécial) | `400S` |
| `IPI` | purchase | 405 | normal | EFF | Impôt préalable — investissements et charges | `405N` |
| `IPIRED` | purchase | 405 | reduced | EFF | Impôt préalable — investissements et charges (taux réduit) | `405R` |
| `IPIHEB` | purchase | 405 | special | EFF | Impôt préalable — investissements et charges (taux spécial) | `405S` |
| `DEGR` | correction | 410 | — | EFF | Dégrèvement ultérieur de l'impôt préalable | `410` |
| `COR` | correction | 415 | — | TOUTES | Corrections de l'impôt préalable (double affectation, part privée) | `415` |
| `REDUC` | correction | 420 | — | EFF | Réductions de la déduction de l'impôt préalable (subventions) | `420` |
| `MF1` | outside | 900 | — | TOUTES | Subventions et autres contributions des pouvoirs publics | `900` |
| `MF2` | outside | 910 | — | TOUTES | Dons, dividendes, dédommagements et autres opérations hors champ | `910` |

Écarts à la décision et choix, tous au registre : `APSETR` à chiffre **dérivé** et non fixe (C-1c-1) ; `DIMCP*` en
méthode effective seule, catégorie exigée (C-1c-2, Q-1c-2) ; `EXONERE` et `EXPORT` distincts au même chiffre, tous deux
`TOUTES` comme l'ancien `220` (C-1c-1) ; libellés des codes normaux sans « taux normal » (forme de l'exemple de la
décision : « Impôt préalable — investissements et charges, 8,1 % (IPI · 405) »), les autres avec la catégorie entre
parenthèses pour rester distincts sur l'écran des codes, où aucun taux n'est forcément affiché (C-1c-6).

## Acceptance Criteria

**AC-1 — Le jeu suisse lisible.** `JEU_SUISSE` (`kesh-core/src/accounting/vat_codes.rs:392`) compte les **vingt-cinq**
codes du tableau ci-dessus, dans cet ordre, chacun valide par `valider_code`, codes et clés uniques (sans casse), chaque
code ≤ 16 caractères, en lettres majuscules ASCII seulement (aucun chiffre : le nom ne porte plus le chiffre du
formulaire). Test : `jeu_suisse_vingt_cinq_codes_valides_et_uniques` remplace `jeu_suisse_vingt_et_un_codes_…`
(`:795`) ; `jeu_suisse_aucun_code_ne_porte_de_chiffre` (motif `^[A-Z]+$`) ; la table des remplacements de l'AC-5 est une
bijection entre les vingt et un anciens codes et vingt et un nouveaux.

**AC-2 — Le chiffre daté.** Un module neuf `kesh-core/src/accounting/vat_chiffres.rs`, sans I/O, porte :

- `VERSIONS_DES_CHIFFRES` : les versions du formulaire, chacune avec sa date de début (incluse) et de fin (exclue,
  `None` pour la courante), et ses chiffres dérivés par catégorie :

  | Version | Du | Au | `normal` | `reduced` | `special` | acquisitions |
  |---|---|---|---|---|---|---|
  | 2018 | 2018-01-01 | 2024-01-01 | 302 | 312 | 342 | 382 |
  | 2024 | 2024-01-01 | — | 303 | 313 | 343 | 383 |

  chaque nombre étant une **constante nommée** (`CHIFFRE_VENTE_NORMAL_2024` …) dont le commentaire dit qu'il est **à
  confirmer** sur le formulaire 2024 (conception § 3.1, Q-1c-1) ;
- `chiffre_du_code(kind, form_box, rate_category, date) -> Option<u16>` : le `form_box` s'il est posé (chiffre fixe) ;
  sinon, pour `sale`, le chiffre de la catégorie dans la version qui couvre `date` ; pour `acquisition`, le chiffre des
  acquisitions de cette version ; `None` pour une date antérieure à la première version, une catégorie inconnue de la
  table (catégorie propre à la société) ou un autre genre ;
- la version se choisit par la **date de l'opération** (celle du taux), non par la période déclarée : une vente de
  décembre 2023 déclarée en 2024 va au 302 (C-1c-4).

Tests (d'abord) : bornes de chaque version (2017-12-31 → `None`, 2018-01-01 → 302, 2023-12-31 → 302, 2024-01-01 → 303),
chaque catégorie, l'acquisition, un chiffre fixe rendu tel quel à toute date, une catégorie inconnue → `None` ; les
versions se suivent sans trou ni chevauchement ; les chiffres dérivés n'appartiennent à aucun `form_boxes()`.

**AC-3 — `valider_code` suit le chiffre daté.** Dans `valider_code` (`vat_codes.rs:298`) et `form_boxes()` (`:67`) :

- `sale` admet en plus **235**, catégorie **exigée** (comme 205) ; `categorie_exigee` (`:274`) gagne `(Sale, Some(235))` ;
- `acquisition` n'a **plus de chiffre fixe** : `form_boxes()` rend `&[]`, l'absence de chiffre est admise (dérivé),
  la catégorie reste exigée, et un chiffre posé est refusé par un refus neuf `FormBoxDerived(kind)` (« le chiffre de ce
  genre se déduit du taux à la date : n'en posez pas », champ `formBox`) ;
- la doc de `valider_code` (tableau au-dessus de `:298`) et celle du genre `Acquisition` (`:37`) suivent.

`CHIFFRES_COUVERTS` (`:509`) devient la liste des chiffres **fixes** du jeu (205, 220, 221, 225, 230, 235, 280, 400,
405, 410, 415, 420, 900, 910) ; un test neuf vérifie que le jeu couvre aussi, à toute date d'une version, chacun des
chiffres dérivés de cette version. Tests : `vente_235_exige_une_categorie`, `acquisition_sans_chiffre_admise`,
`acquisition_chiffre_pose_refuse` (383 et 382 refusés, `FormBoxDerived`, champ `formBox`), et les tests existants
réécrits (`acquisition_383_exige_une_categorie` `:664`, `chiffre_hors_de_son_genre_refuse` `:698`).

**AC-4 — Le miroir de l'écran.** Les tables gardées de l'écran (`vat-codes.rules.ts`, `vat-codes-labels.ts`) suivent :
235 ajouté (libellé « Diminutions de la contre-prestation »), 383 retiré des chiffres proposables, acquisition sans
chiffre ; le dialogue de 81-1b propose « chiffre déduit du taux à la date » pour `sale` sans chiffre **et** pour
`acquisition`. Les gardes **G31** et **G32** (`crates/kesh-api/tests/textes_coherents.rs:4980` et suivantes) restent
vertes sans changement de leur code ; si l'extracteur ne sait pas lire une liste vide de chiffres pour un genre, il est
adapté avec un test de sa fonction pure. Les quatre catalogues gagnent `vat-codes-box-235` et le refus neuf.

**AC-5 — Les bases où l'ancien jeu est installé.** Aucune migration n'écrit de données, et aucune n'est ajoutée
(C-1c-3). L'action explicite *Installer le jeu suisse* (`POST /api/v1/vat-codes/swiss-set`,
`routes/vat_codes.rs:644` ; `install_swiss_set_in_tx`, `repositories/vat_codes.rs:441`) **renomme d'abord l'ancien
jeu** puis installe ce qui manque :

- `REMPLACEMENTS_JEU_1A` (kesh-core) : les vingt et un couples `(ancien, nouveau)` de la colonne *Remplace* ;
- pour chaque couple, si l'ancien code existe **et** porte encore sa définition d'origine (`label` = l'ancienne clé
  `vat-code-std-…`, même genre, même catégorie, même chiffre) **et** que le nouveau code est absent : `UPDATE` du `code`
  et du `label` (nouvelle clé) **sur la même ligne** (même `id` : les lignes d'écriture, les défauts de comptes et les
  équivalences qui le désignent le gardent), et, pour `383` → `APSETR`, `form_box` vidé (chiffre dérivé, AC-3) ;
  `version` incrémentée ;
- sinon le couple est **ignoré**, avec sa raison : `target_exists` (le nouveau code est pris) ou `modified` (l'ancien a
  été modifié par l'utilisateur) — rien n'est fusionné, rien n'est supprimé ;
- le compte rendu (`SwissSetReport`, `:363` et suivantes) gagne `codesRenamed: [{ from, to }]` et
  `renamesSkipped: [{ from, to, reason }]` ; `installed_anything()` compte un renommage ; l'entrée d'audit
  `vat_code.swiss_set_installed` porte les deux listes (`snake_case`) ;
- l'ordre des verrous reste `companies → vat_codes → vat_rates`, dans la même transaction ; l'onboarding
  (`onboarding.rs:1216`) et la démonstration (`kesh-seed`) appellent la même fonction : une société neuve n'a rien à
  renommer.

Les anciennes clés `vat-code-std-vn` … `vat-code-std-420` sont **retirées** des quatre catalogues (C-1c-5). Tests
(dépôt, `kesh-db/tests/vat_codes_repository.rs`) : base portant l'ancien jeu → vingt et un renommages, quatre
installations (`EXONERE`, `DIMCP`, `DIMCPRED`, `DIMCPHEB`), ids conservés, une ligne d'écriture et un défaut de compte
codés `VN` désignent ensuite `TVA` ; ancien code au libellé modifié → `modified` ; nouveau code déjà pris →
`target_exists` ; seconde installation → rien (pas d'entrée d'audit) ; société neuve → vingt-cinq installations.

**AC-6 — Le chiffre et le taux à la date, par l'API.** `GET /api/v1/vat-codes` accepte un paramètre facultatif
`date=AAAA-MM-JJ` (même analyse et même refus que le `?date=` de 81-2a : `400 VALIDATION_ERROR` qui nomme `date`, bornes
de date stockable). Avec lui, chaque code porte `atDate: { date, rate, formBox }` : `rate`, le taux de sa catégorie à
cette date par `vat_rates::find_for_category_at_date` (`repositories/vat_rates.rs:226`), en chaîne décimale comme
`VatRateResponse`, `null` sans catégorie ou sans taux à la date ; `formBox`, `chiffre_du_code` (AC-2). Sans `date`, la
réponse est **inchangée** (aucun `atDate`). Le champ `formBox` existant reste le chiffre **posé** (`null` pour un chiffre
dérivé). Ajout au contrat, non breaking ; `docs/api-external.md` (ligne `:242` et la section des codes) le décrit, avec
les codes lisibles et le renommage de l'AC-5. Tests (`kesh-api/tests/vat_codes_e2e.rs`) : `TVA` à 2023-06-30 → `7.70`
et 302, à 2024-01-01 → `8.10` et 303 ; `APSETR` → 382 / 383 ; `EXPORT` → `rate: null`, 220 ; date invalide → 400 ;
sans `date`, corps égal à celui d'avant (instantané des clés).

**AC-7 — Le sélecteur unique : composant et fonctions pures.** `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`
(un seul composant) et `vat-code-select.ts` (fonctions pures, testées d'abord) :

1. **Options** : les codes actifs valides pour la méthode donnée (`method`, ou toutes si `null`), **filtrés par le type
   de compte** (`accountType`) selon `GENRES_PAR_TYPE_DE_COMPTE` (C-1c-7 : `Revenue` → `sale`, `outside` ; `Expense` →
   `purchase`, `acquisition`, `correction` ; `Asset` → `purchase`, `acquisition` ; `Liability` → `outside` ; sans type,
   aucun filtre) ; puis une entrée **« Autres codes… »** qui déplie les codes actifs valides pour la méthode mais hors de
   ce filtre. Un code non valide pour la méthode n'est jamais offert ; la **valeur courante** (code inactif, ou non
   valide pour la méthode) reste affichée et choisie, marquée « (inactif) » ou « (hors méthode) ».
2. **Libellé** d'une option : « nom clair, taux à la date (CODE · chiffre) », p. ex. « Impôt préalable — investissements
   et charges, 8,1 % (IPI · 405) » ; sans taux (régime sans catégorie, ou aucun taux à la date) : « Exportation (art. 23
   al. 2 ch. 1 LTVA) (EXPORT · 220) » ; sans chiffre connu à la date : « … (TVA) ». Le nom vient de `codeLabel`
   (`vat-codes-labels.ts:85`), le taux au format suisse de l'application (formateur existant, relu à T0), le gabarit par
   **un** message à arguments `vat-code-select-option` (et ses deux variantes sans taux, sans chiffre), jamais une clé
   fabriquée.
3. **Date** : le taux et le chiffre suivent la date de l'opération. Un chargeur daté `CodesALaDate`
   (`vat-codes-at-date.svelte.ts`, patron de `TauxALaDate`, `features/vat-rates/vat-rates-at-date.svelte.ts:44` : un
   seul site d'appel, compteur de séquence, réponse périmée ignorée, liste affichée gardée sur échec, `charger(date)`
   seulement pour une date stockable) appelle `listVatCodes({ date, includeInactive: true })` ; le composant reçoit la
   liste et se recalcule quand elle change. Le changement de date ne change **jamais** la valeur choisie.
4. **Recherche** : par nom traduit (sans casse ni accents), par code, par chiffre (posé ou à la date) ; « 405 » trouve
   `IPI`, `IPIRED`, `IPIHEB` ; « invest » les mêmes.
5. **Pendant la saisie** (propriétés `accountDefault` et `provenance`) : sans code, l'entrée vide s'affiche « Aucune » ;
   quand la valeur vient d'une proposition (`provenance` = `account` ou `equivalence`, valeur non choisie par
   l'utilisateur), le champ affiche « Selon compte : <libellé> » (ou « Selon compte, équivalent pour la méthode :
   <libellé> ») ; la **valeur liée reste l'identifiant réel du code** — c'est lui qui part à l'enregistrement. **Relue**,
   une ligne dont le code égale le défaut de son compte affiche « <libellé> (défaut du compte) ». Choisir une option,
   ou « Aucune », marque la valeur comme choisie (événement `onchoose`, que l'appelant emploie pour son état « choisi »).
6. **Accessibilité et tests** : combobox clavier (flèches, Entrée, Échap), patron d'`AccountAutocomplete.svelte`
   (`features/journal-entries/`), propriété `idPrefix`, `data-testid` `{idPrefix}-vat-code` (champ),
   `{idPrefix}-vat-code-option-{code}` (option), `{idPrefix}-vat-code-others` (« Autres codes… »). `disabled` et
   `hint` (phrase sous le champ désactivé).

Tests Vitest d'abord : fonctions pures (filtre par type × méthode, « Autres codes », valeur courante inactive ou hors
méthode, libellé avec et sans taux ou chiffre, recherche, texte de provenance, « (défaut du compte) ») ; composant
(banc `VatCodeSelectHarness.svelte` qui lie `value`) ; chargeur (réponse périmée, échec qui garde la liste, date non
stockable ignorée).

**AC-8 — Le sélecteur sur l'écran des codes.** Les trois `<select>` d'équivalence du dialogue
(`VatCodeDialog.svelte:428-440`) emploient `VatCodeSelect` (méthode de l'équivalence comme filtre, sans type de compte,
« Aucune » pour l'absence d'équivalent, le code édité exclu, liste chargée à la date du jour de Zurich). Les tests de la
page et du dialogue (`vat-codes-page.test.ts`, `VatCodeDialog.test.ts`) suivent ; la liste de l'écran montre aussi, pour
un chiffre dérivé, « déduit du taux (303 aujourd'hui) ».

**AC-9 — Textes, quatre locales.** Les vingt-cinq libellés du jeu et les messages neufs (gabarit d'option, « Aucune »,
« Selon compte : … », « (défaut du compte) », « Autres codes… », « (inactif) », « (hors méthode) », recherche sans
résultat, refus `FormBoxDerived`, raisons `modified` et `target_exists`, chiffre déduit) dans `fr-CH`, `de-CH`, `it-CH`,
`en-CH`, **codes non traduits**. Gardes : `vat_codes_libelles.rs` (libellés du jeu dans les quatre locales), G31, G32,
`sitesTotal` de `i18n-keys.test.ts` (`:1474`) **recompté** après coup, `MOTIFS_DYNAMIQUES` (famille `vat-codes-box-`
à quinze entrées), `npm run lint-i18n-ownership`, garde des libellés en dur.

**AC-10 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (section *Codes TVA*, `:571-650`,
où le jeu est énuméré par ses anciens codes, `:623-626`) : les vingt-cinq codes par groupe, le chiffre déduit du taux à
la date (302 avant 2024, 303 depuis), le renommage de l'ancien jeu par *Installer le jeu suisse*, le sélecteur (filtre,
« Autres codes… », recherche, libellé). `administration/premier-demarrage.tex:472` (« n'ajoute que ce qui manque et ne
modifie rien ») suit l'AC-5. Garde G1 du manuel verte ; aucun PDF commité.

**AC-11 — E2E et captures.** `frontend/tests/e2e/vat-codes.spec.ts` : installation sur une société neuve → vingt-cinq
codes, `TVA` en tête des ventes ; recherche « 405 » dans le sélecteur d'équivalence → les trois `IPI*`. Captures (thème
clair, hors dépôt, `kesh-gate-logs/`) : liste des codes, dialogue avec le sélecteur ouvert, « Autres codes… » déplié,
recherche par chiffre.

**AC-12 — Aucune régression.** Les tests qui citent les anciens codes sont réécrits avec les nouveaux, sans en retirer
d'assertion : `kesh-db/tests/vat_codes_repository.rs`, `vat_codes_schema.rs`, `kesh-api/tests/vat_codes_e2e.rs`,
`admin_full_import_e2e.rs`, `exports_global_e2e.rs`, et côté frontend `vat-codes.api.test.ts`,
`vat-codes-page.test.ts`, `VatCodeDialog.test.ts`, `vat-codes.rules.test.ts`, `vat-codes.validate.test.ts`,
`i18n-keys.test.ts` (inventaire au `grep -rnE "\b(VN|VR|VS|400N|400R|400S|405N|405R|405S|383)\b"` de T0 ; le site de
`kesh-qrbill/src/validation.rs` est hors sujet).

## Tasks / Subtasks

- [ ] **T0 — Relecture** : la conception arrêtée (cette fiche est suspendue) ; les lignes citées ci-dessous, après
  reprise de l'epic ; 81-4b fusionnée ou non (lit-elle un nom de code ? `grep` des anciens codes dans sa branche) ; le
  formateur de taux du frontend ; l'extracteur de G31/G32 sur une liste vide.
- [ ] **T1 — Tests kesh-core d'abord** (AC-1 à AC-3, AC-5) : jeu, table datée, `valider_code`, `REMPLACEMENTS_JEU_1A`.
- [ ] **T2 — kesh-core** : `vat_chiffres.rs` (module, `mod.rs`), jeu, règles, remplacements.
- [ ] **T3 — kesh-db** (AC-5) : tests du dépôt d'abord, puis renommage dans `install_swiss_set_in_tx`, compte rendu,
  audit. ⚠️ nextest **complète** (règle de l'epic : tout patch de `kesh-db`).
- [ ] **T4 — kesh-api** (AC-6) : tests e2e d'abord ; `ListVatCodesQuery.date`, `atDate` ; `api-external.md`.
- [ ] **T5 — i18n** (AC-9) : quatre catalogues, anciennes clés retirées, gardes.
- [ ] **T6 — Frontend, fonctions pures et chargeur** (AC-7) : tests d'abord.
- [ ] **T7 — Composant `VatCodeSelect`** (AC-7) et banc ; **T8 — écran des codes** (AC-4, AC-8).
- [ ] **T9 — Manuel** (AC-10) ; **T10 — E2E et captures** (AC-11) ; **T11 — réécriture des tests** (AC-12).
- [ ] **T12 — Gates** : nextest complète, `front.sh`, E2E partiel (`vat-codes.spec.ts`, `vat-rate-at-date.spec.ts`).

## Dev Notes

### État actuel (lu le 2026-12-05 dans la branche de l'epic, à relire à T0)

- `vat_codes.rs:67-77` `form_boxes()` : `Sale` = `[200, 205, 220, 221, 225, 230, 280]`, `Acquisition` = `[383]` ;
  `:274` `categorie_exigee` ; `:298` `valider_code` ; `:392` `JEU_SUISSE` (21 codes) ; `:509`
  `CHIFFRES_COUVERTS`.
- `20261203000001_vat_codes.sql` : `form_box SMALLINT NULL` (CHECK 100-999), `code VARCHAR(16)`, aucun CHECK sur les
  chiffres ni sur les noms de code — **le schéma admet déjà tout ce que cette story écrit** (C-1c-3). Le `COMMENT` de
  `form_box` (« NULL = vente imposable ») devient incomplet (acquisition aussi) : il **n'est pas modifié** (P8, et un
  `MODIFY COLUMN` serait un site P3 pour un simple commentaire) ; la doc de l'entité `kesh-db/src/entities/vat_code.rs`
  le dit à sa place.
- `repositories/vat_codes.rs:441-506` `install_swiss_set_in_tx` : verrou de société, `code_exists_in_tx` (collation),
  `INSERT` simple, « ne modifie aucun code ni taux existant » — doc à reprendre (AC-5) ; `:511` `trace_swiss_set_in_tx`.
- `routes/vat_codes.rs:52-70` `ListVatCodesQuery` (`includeInactive` reçu en chaîne) ; `:430-458` `list_vat_codes`.
- `exports/csv_tables.rs:1013-1032` exporte `form_box` tel que posé : inchangé (le chiffre dérivé n'est pas une donnée).
- Frontend : `vat-codes-labels.ts:39-55` (`VAT_CODE_FORM_BOX_LABELS`, lue par G32) ; `:85` `codeLabel` ;
  `VatCodeDialog.svelte:417-440` (équivalences, `<select>` natifs) ; `vat-rates-at-date.svelte.ts:44` (`TauxALaDate`).

### Ce que 81-5a et 81-5b reprennent du sélecteur

Les fiches validées de 81-5a et 81-5b (dans le worktree de 81-5) ont été écrites avant cette décision ; elles devront,
après la fusion de 81-1c :

- **81-5a** (colonne « Code TVA » du formulaire d'écriture) : remplacer sa cellule de code par `VatCodeSelect`
  (`idPrefix` par ligne), avec `accountType` = type du compte de la ligne, `method` = `setting.method` du statut de la
  date (81-3, son AC-2 ; `null` si la société n'est pas assujettie), `codes` = la liste de **`CodesALaDate`** chargée à
  la date de l'écriture (au lieu de `listVatCodes()` sans date, son AC-1 ; même rebond de date que son AC-2) ; `value` =
  `vatCodeId` de la ligne ; `provenance` = la source rendue par `GET /vat-codes/proposal` (son AC-3) **tant que la ligne
  n'est pas choisie** — les textes « proposé par le compte » / « équivalent pour la méthode » de son AC-3 deviennent ceux
  du sélecteur (« Selon compte : … »), à ne pas dupliquer ; `onchoose` marque la ligne « choisie » ; à la relecture,
  `accountDefault` = le défaut du compte de la ligne, pour « (défaut du compte) ». La règle d'affichage de la colonne
  (`showVatCodeField`) ne change pas.
- **81-5b** (champ *Code TVA par défaut* des comptes) : `AccountVatDefaultField.svelte` garde son rôle (affichage,
  désactivation par `isVatAccountRole`, options tirées du défaut ouvert `current`) mais **rend `VatCodeSelect`** au lieu
  d'un `<select>` natif : `accountType` = type du compte du dialogue, `method` = `null` (le défaut n'est pas daté,
  C-5-25 de 81-5b), liste chargée à la date du jour, « Aucune » au lieu de *Aucun*, `disabled` et `hint` pour la phrase
  du champ désactivé ; `vatDefaultOptions(codes, current)` devient inutile (la valeur courante inactive est tenue par le
  sélecteur, AC-7.1) ; ses `data-testid` deviennent `{idPrefix}-vat-code…` (son AC-5 et son E2E suivent).
- **Epic 82** : mêmes propriétés ; le coordinateur adapte les cinq fiches d'écran.

### Splitting préventif

Cinq modules (crates et paquets npm) : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` — à la borne, et la
story porte à la fois un changement de règle serveur, un composant neuf et la reprise d'un écran. **Proposé, non
appliqué** : **81-1c — Codes lisibles et chiffres datés, serveur** (AC-1 à AC-6, AC-9 pour les libellés du jeu et le
refus, AC-10 pour le jeu, AC-12 serveur ; `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` + les tables gardées de
l'écran, AC-4, que G31 impose dans la même story) et **81-1d — Le sélecteur de code** (AC-7, AC-8, AC-9 pour l'écran,
AC-10 pour le sélecteur, AC-11, AC-12 frontend ; `frontend`, `kesh-i18n`) ; 81-1d dépend de 81-1c, 81-5a et 81-5b de
81-1d.

### Pièges

- **P8** : ne pas toucher `20261203000001_vat_codes.sql` ; aucune migration n'est nécessaire (C-1c-3). Si la conception
  arrêtée en exige une (dimension de pays), elle est DDL seul, horodatée après `20261204000001`, avec P5, P6, P7 et le
  schéma de test.
- Le renommage est **une écriture de données hors migration**, par une action explicite d'administrateur, tracée à
  l'audit : conforme à la règle de l'epic (« aucune migration n'écrit de données »).
- Le chiffre dérivé ne se **stocke** jamais : `form_box` reste vide pour `TVA*` et `APSETR`, exports compris.
- Une clé `vat-code-std-…` retirée laisse s'afficher la clé brute sur une base non renommée : sans effet hors des bases
  de dev (rien n'est publié), et *Installer le jeu suisse* y remédie.

### Notes de version

- **Modifié** — Codes TVA du jeu suisse : des noms lisibles (`TVA`, `IPI`, `EXPORT`…) au lieu des numéros du formulaire ;
  le chiffre du formulaire des ventes imposables et de l'impôt sur les acquisitions se déduit du taux à la date
  (302 avant 2024, 303 depuis). *Installer le jeu suisse* renomme les codes d'un jeu installé auparavant (sans toucher
  à ceux que vous avez modifiés) et ajoute les codes neufs : autre prestation exonérée, diminutions de la
  contre-prestation.
- **Ajouté** — Un sélecteur de code TVA : nom clair, taux et chiffre à la date, filtre par type de compte et par méthode,
  « Autres codes… », recherche par nom ou par chiffre.
- **API** — `GET /vat-codes?date=` : `atDate` (taux et chiffre à la date) ; refus `FormBoxDerived` sur un chiffre posé
  pour un code d'acquisition ; compte rendu de `POST /vat-codes/swiss-set` : `codesRenamed`, `renamesSkipped`.

### Références

- Décision de conception 81-1c (2026-12-05, hors dépôt) ; conception de la TVA opposable § 1.1, § 3.1, § 9 ; note de
  droit § 9.2 (chiffres de l'eCH-0217), § 11.5.
- Fiches 81-1a (AC-4, AC-6, AC-8), 81-1b (AC-1, AC-2), 81-2b (AC-1), 81-3 (statut), 81-5a (AC-1 à AC-3), 81-5b (AC-1).

## Questions produit

- **Q-1c-1** — Correspondance des chiffres 3xx et 38x et des taux (302/312/342/382 pour 7,7/2,5/3,7, 303/313/343/383
  pour 8,1/2,6/3,8) : à confirmer sur le formulaire 2024 (conception § 3.1). *Proposition* : la table de l'AC-2,
  constantes nommées.
- **Q-1c-2** — Le chiffre 235 existe-t-il en TDFN depuis 2025 (note de droit § 11.5) ? *Proposition* : `DIMCP*` en
  méthode effective seule, réglable par l'utilisateur.
- **Q-1c-3** — La version des chiffres se choisit-elle par la date de l'opération (taux) ou par la période déclarée ?
  *Proposition* : date de l'opération (C-1c-4).
- **Q-1c-4** — Le filtre par type de compte (C-1c-7) : un compte de passif doit-il proposer les codes hors champ ?
  *Proposition* : oui, le reste sous « Autres codes… ».

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche écrite (brouillon, **suspendue — conception à arrêter**) : 12 AC, choix C-1c-1 à C-1c-7, questions
  Q-1c-1 à Q-1c-4 ; aucune migration ; signal de splitting levé (cinq modules, découpe 81-1c / 81-1d proposée, non
  appliquée). Validation non lancée.
