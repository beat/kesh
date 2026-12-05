# Story 81-1d : Le sélecteur de code TVA

Status: drafted

<!-- Fiche écrite le 2026-12-05, en mode non interactif, sur la décision de conception 81-1c (§ 4, le sélecteur ; hors
     dépôt) et la conception arrêtée du même jour (liste des codes, note sur la TVA étrangère, addendum). Sœur de 81-1c,
     née de sa découpe par la règle de splitting préventif (C-0-10) : 81-1c porte le serveur, 81-1d le composant. Statut
     `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 81 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** :
`story/tva1-1d-selecteur-de-code`, partie de `epic/tva-1-codes` **après la fusion de 81-1c** (donc de 81-4b et 81-5b,
fusionnées avant 81-1c). **Issue** : refs #394. **Migration** : aucune.

**Dépend de** : **81-1c** (`GET /vat-codes?date=` et `atDate`, `jurisdiction`, noms clairs et descriptions du jeu
suisse, chiffres dérivés) ; 81-1b (écran des codes, dialogue) ; 81-2b (patron du chargeur daté `TauxALaDate`) ; 81-3
(`GET /vat-settings/status?date=`, méthode de l'année) ; **81-5b** (champ `AccountVatDefaultField`, que 81-1d fait rendre
le sélecteur). **Bloque** : 81-5a (la colonne « Code TVA » de l'écriture emploie le sélecteur), l'Epic 82 (fiches
d'écran 82-1b, 82-2b, 82-3c, 82-4b, 82-5b, adaptées par le coordinateur après la fusion de 81-1d).

**Modules touchés : deux** — `frontend`, `kesh-i18n` ; plus `docs/` (manuel `.tex`), qui ne compte pas (C-0-2). Aucun
changement serveur.

## Story

En tant qu'**utilisateur qui code ses écritures, ses comptes et ses codes TVA**,
je veux **un seul sélecteur de code TVA** qui me montre pour chaque code son nom clair, le taux et le chiffre du
formulaire **à la date de l'opération**, filtré selon le type de compte et la méthode de l'année, avec « Autres codes… »
et une recherche par nom ou par chiffre,
afin de **choisir le bon code sans connaître la numérotation de l'AFC**, partout de la même manière.

**Ce que cette story ne fait pas** : la colonne de code de la ligne d'écriture (81-5a l'écrit avec ce composant, § *Ce
que 81-5a devra reprendre*) ; aucun écran de l'Epic 82 ; aucun changement de l'API (81-1c a tout livré).

## Acceptance Criteria

**AC-1 — Les fonctions pures, testées d'abord.** `frontend/src/lib/features/vat-codes/vat-code-select.ts`, sans état ni
appel :

1. **`GENRES_PAR_TYPE_DE_COMPTE`** (C-1d-1) : `Revenue` → `sale`, `outside` ; `Expense` → `purchase`, `acquisition`,
   `correction` ; `Asset` → `purchase`, `acquisition` ; `Liability` → `outside` ; sans type, aucun filtre.
2. **`optionsDuSelecteur(codes, { accountType, method, current, exclude })`** rend `{ principales, autres }` :
   `principales` = les codes **actifs**, de juridiction **`CH`**, valides pour `method` (toutes méthodes si `method` est
   `null`), dont le genre passe le filtre du type ; `autres` = les codes actifs valides pour la méthode hors de ce filtre,
   **et** les codes actifs d'une autre juridiction (C-1d-2), triés comme `GET /vat-codes`. Un code non valide pour la
   méthode n'est **jamais** offert ; `exclude` (un identifiant) est retiré des deux listes ; la **valeur courante**
   (`current`) reste toujours présente, en tête des principales, marquée `inactive` (code désactivé) ou `horsMethode`
   (non valide pour la méthode).
3. **`libelleOption(code, atDate, locale)`** — « nom clair, taux à la date (CODE · chiffre) », p. ex. « Impôt préalable
   — investissements et charges, 8,1 % (IPI · 405) » ; sans taux (code sans catégorie, ou aucun taux à la date) :
   « Exportation de biens (EXPORT · 220) » ; sans chiffre connu à la date : « Ventes au taux normal, 8,1 % (TVA) » ; un
   code d'une autre juridiction : « … (DE19 · DE) » — la juridiction à la place du chiffre, qui est celui du décompte
   suisse (C-1d-2). Le nom vient de `codeLabel` (`vat-codes-labels.ts:85`) ; le taux par une fonction
   `tauxCourt(rate, locale)` du module : sans zéro final, séparateur et espace de la locale (« 8,1 % » en `fr-CH`) —
   `formatVatRate` (`features/products/product-helpers.ts:43`) rend « 8.10% » et ne convient pas (C-1d-6) ; le gabarit par
   **un** message à arguments `vat-code-select-option` (`$name`, `$rate`, `$code`, `$box`) et ses variantes
   `vat-code-select-option-no-rate`, `-no-box`, `-no-rate-no-box`, `-foreign`, jamais une clé fabriquée.
4. **`filtrer(options, saisie)`** — par nom clair et description traduits (sans casse ni accents), par code, par chiffre
   (posé ou à la date) : « 405 » trouve `IPI`, `IPIRED`, `IPIHEB` ; « invest » les mêmes ; « ipi » les mêmes ; « 303 »
   trouve `TVA` à une date de 2024 et non à une date de 2023.
5. **`texteDeValeur({ value, provenance, accountDefault, codes, atDates })`** — le texte du champ fermé : sans code,
   « Aucune » ; une valeur **proposée** (`provenance` = `account`) : « Selon compte : <libellé> » ; une valeur proposée
   par équivalence (`provenance` = `equivalence`) : « Selon compte, équivalent pour la méthode : <libellé> » ; une valeur
   **choisie** (`provenance` = `null`) égale à `accountDefault` : « <libellé> (défaut du compte) » ; sinon le libellé.
   La valeur liée reste **toujours l'identifiant réel** du code (ou `null`) : c'est lui qui part à l'enregistrement.

Tests Vitest d'abord (`vat-code-select.test.ts`) : chaque type × chaque méthode ; « Autres codes » ; valeur courante
inactive, hors méthode, exclue ; code `DE` de fixture sous « Autres codes » avec son libellé ; libellés avec et sans
taux, sans chiffre ; formes de recherche (nom, sans accent, code, chiffre posé, chiffre à la date) ; les cinq textes de
valeur.

**AC-2 — Le chargeur daté `CodesALaDate`.** `frontend/src/lib/features/vat-codes/vat-codes-at-date.svelte.ts`, patron de
`TauxALaDate` (`features/vat-rates/vat-rates-at-date.svelte.ts:44-100` : un seul site d'appel, compteur de séquence
`#seq`, réponse périmée ignorée, liste affichée gardée sur échec, `charger(date)` seulement pour une date stockable,
`chargerParDefaut()` à la date du jour de Zurich) ; il appelle `listVatCodes({ date, includeInactive: true })`
(`vat-codes.api.ts:26`, qui gagne le paramètre `date` facultatif sans changer ses appelants actuels) et rend la liste avec
`atDate`. Le changement de date ne change **jamais** la valeur choisie. Tests : réponse périmée ignorée, échec qui garde
la liste, date non stockable ignorée, un seul appel par date.

**AC-3 — Le composant unique `VatCodeSelect.svelte`.** `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`, un
**combobox** clavier (flèches, Entrée, Échap, Tab) au patron d'`AccountAutocomplete.svelte`
(`features/journal-entries/`, et ses classes `account-autocomplete-classes.ts`) (C-1d-3). Propriétés : `value`
(`$bindable`, `number | null`), `codes` (liste du chargeur, avec `atDate`), `accountType` (`AccountType | null`), `method`
(`VatMethod | null`), `provenance` (`'account' | 'equivalence' | null`), `accountDefault` (`number | null`), `exclude`
(`number | null`), `disabled`, `hint` (phrase sous le champ désactivé, `aria-describedby`), `idPrefix`, `label`, `onchoose`
(appelé quand l'utilisateur choisit une option ou « Aucune »). Rendu : l'entrée « Aucune » en tête, les principales, puis
une entrée **« Autres codes… »** qui déplie les autres (repliées par défaut, dépliées d'office si la recherche ne trouve
qu'elles, ou si la valeur courante en est une) ; une recherche qui filtre (AC-1.4) ; « Aucun code ne correspond » sans
résultat ; les marques « (inactif) », « (hors méthode) ». Le libellé se recalcule quand `codes` (donc la date) change.
`data-testid` : `{idPrefix}-vat-code` (champ), `{idPrefix}-vat-code-option-{code}` (option), `{idPrefix}-vat-code-none`,
`{idPrefix}-vat-code-others` (« Autres codes… »), `{idPrefix}-vat-code-hint`. Tests (banc `VatCodeSelectHarness.svelte`
qui lie `value`) : ouverture, choix au clavier et à la souris, `onchoose`, « Aucune », « Autres codes… » déplié, recherche,
libellé recalculé à un changement de `codes`, valeur inchangée, `disabled` et `hint`.

**AC-4 — Le sélecteur sur l'écran des codes.** Les trois `<select>` d'équivalence du dialogue
(`VatCodeDialog.svelte:417-440`) emploient `VatCodeSelect` : `method` = la méthode de l'équivalence, sans type de compte,
« Aucune » pour l'absence d'équivalent, `exclude` = le code édité, liste de `CodesALaDate` chargée à la date du jour de
Zurich. Les `data-testid` `vat-codes-equivalence-{m}` restent ceux du champ (`idPrefix` = `vat-codes-equivalence-{m}`,
quitte à adapter les tests). Tests : `VatCodeDialog.test.ts`, `vat-codes-page.test.ts`.

**AC-5 — Le sélecteur au code par défaut d'un compte (reprise de 81-5b).** `AccountVatDefaultField.svelte` (81-5b) garde
son rôle (affichage par `vatDefaultShown`, désactivation et vidage quand le rôle choisi est un rôle de TVA, phrase du champ
désactivé) mais **rend `VatCodeSelect`** au lieu du `<select>` natif : `accountType` = type du compte du dialogue, `method`
= `null` (le défaut d'un compte n'est pas daté, C-5-25 de 81-5b), liste de `CodesALaDate` à la date du jour, « Aucune » au
lieu de *Aucun*, `disabled` et `hint`. Sa valeur passe de chaîne (`''` / identifiant en texte) à `number | null` ;
`vatDefaultFieldForCreate` et `vatDefaultFieldForUpdate` (`features/accounts/vat-default.ts`) suivent ;
`vatDefaultOptions(codes, current)` disparaît (la valeur courante inactive est tenue par le sélecteur, AC-1.2) avec ses
tests. Les `data-testid` `{idPrefix}-dialog-vat-default` et `-hint` deviennent `{idPrefix}-dialog-vat-default-vat-code`
et `-vat-code-hint` (`idPrefix` = `{account-create|account-edit}-dialog-vat-default`), et `AccountVatDefaultField.test.ts`,
`accounts-page.test.ts` et `frontend/tests/e2e/account-vat-default-reports.spec.ts` suivent. La clé
`accounts-vat-default-none` est retirée des quatre catalogues si plus rien ne la lit.

**AC-6 — Textes, quatre locales.** Les messages neufs (gabarits d'option et leurs variantes, « Aucune », « Selon compte :
… », « Selon compte, équivalent pour la méthode : … », « (défaut du compte) », « Autres codes… », « (inactif) », « (hors
méthode) », « Aucun code ne correspond », libellé du champ de recherche) dans `fr-CH`, `de-CH`, `it-CH`, `en-CH` ; **codes
non traduits** ; noms clairs et descriptions lus des clés de 81-1c. Gardes : `sitesTotal` de `i18n-keys.test.ts`
**recompté**, `npm run lint-i18n-ownership`, garde des libellés en dur.

**AC-7 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (section *Codes TVA*) : le sélecteur
— filtre par type de compte et par méthode, « Autres codes… », recherche par nom ou par chiffre, libellé « nom, taux
(CODE · chiffre) » qui suit la date — ; `plan-comptable.tex` (code TVA par défaut d'un compte, tel que 81-5b l'a écrit) :
le même sélecteur. Garde G1 verte ; aucun PDF commité.

**AC-8 — E2E et captures.** `frontend/tests/e2e/vat-codes.spec.ts` : dans le dialogue d'un code, recherche « 405 » dans le
sélecteur d'équivalence → les trois `IPI*` ; « Autres codes… » déplié. `account-vat-default-reports.spec.ts` (81-5b) : le
défaut d'un compte de charge choisi par le sélecteur (principales = impôt préalable, acquisitions, corrections). Captures
(thème clair, hors dépôt) : sélecteur ouvert, « Autres codes… » déplié, recherche par chiffre, champ du code par défaut
d'un compte, champ désactivé d'un compte de TVA.

## Tasks / Subtasks

- [ ] **T0 — Relecture** après la fusion de 81-1c : `atDate` et `jurisdiction` dans `vat-codes.types.ts` (81-1c les
  ajoute-t-elle au type ? sinon ici) ; le format du taux dans les autres écrans (`tauxCourt`, C-1d-6) ; `AccountAutocomplete.svelte` ; `AccountVatDefaultField.svelte` et
  `vat-default.ts` tels que 81-5b les a fusionnés ; les tests et l'E2E de 81-5b qui lisent les `data-testid`.
- [ ] **T1 — Fonctions pures** (AC-1), tests d'abord.
- [ ] **T2 — Chargeur** (AC-2), tests d'abord.
- [ ] **T3 — Composant et banc** (AC-3), tests d'abord.
- [ ] **T4 — Écran des codes** (AC-4) ; **T5 — champ du code par défaut** (AC-5).
- [ ] **T6 — i18n** (AC-6) ; **T7 — Manuel** (AC-7) ; **T8 — E2E et captures** (AC-8).
- [ ] **T9 — Gates** au dernier commit de code : `front.sh` ; nextest complète **non requise** (aucun code Rust ; les
  gardes de `textes_coherents.rs` et `vat_codes_libelles.rs` lisent les catalogues : les lancer, `binary(textes_coherents)`
  et `binary(vat_codes_libelles)`) ; E2E partiel (`vat-codes.spec.ts`, `account-vat-default-reports.spec.ts`).

## Dev Notes

### État actuel (lu le 2026-12-05, à relire à T0)

- `vat-codes.api.ts:26` `listVatCodes()` (toujours `?includeInactive=true`) ; `vat-codes-labels.ts:85` `codeLabel` (81-1c y
  ajoute `codeDescription`) ; `VatCodeDialog.svelte:417-440` (équivalences, `<select>` natifs, `vat-codes-equivalence-{m}`).
- `features/vat-rates/vat-rates-at-date.svelte.ts:44-100` (`TauxALaDate`, `#seq`, `charger`, `chargerParDefaut`).
- `features/journal-entries/AccountAutocomplete.svelte`, `account-autocomplete-classes.ts` (combobox de référence).
- 81-5b (branche `story/tva1-5b-ligne-codee-comptes-rapports`, commit `f7e566cf8`) :
  `features/accounts/AccountVatDefaultField.svelte` (`<select>` natif, *Aucun*, `vatDefaultOptions`, effet qui vide la
  valeur sous un rôle de TVA), `features/accounts/vat-default.ts` (`vatDefaultOptions` `:26`, `vatDefaultShown` `:50`,
  `vatDefaultFieldForCreate` `:67`, `vatDefaultFieldForUpdate` `:77`), `routes/(app)/accounts/+page.svelte:881` et `:995`
  (deux emplois, création et modification), `features/vat-codes/vat-code-visibility.ts` (`showVatCodeField`).

### Ce que 81-1d change dans 81-5b

Les fichiers ci-dessus, **après leur fusion** (81-5b est fusionnée avant 81-1c, C-0-10) : le champ rend `VatCodeSelect`,
sa valeur devient numérique, `vatDefaultOptions` disparaît, les `data-testid` changent (AC-5), et les tests unitaires,
de page et l'E2E de 81-5b suivent. Rien ne change dans ce que 81-5b envoie au serveur (`defaultVatCodeId` absent, `null`
ou un identifiant), ni dans la règle d'affichage du champ (`vatDefaultShown`), ni dans `kesh-report`. La fiche de 81-5b
n'est pas modifiée (elle n'est pas sur la branche de l'epic) ; son Change Log se lit avec celui-ci.

### Ce que 81-5a devra reprendre

La fiche de 81-5a (branche `story/tva1-5a-ligne-codee-formulaire`), validée avant cette décision, devra, après la fusion de
81-1d (sa reprise est à l'orchestrateur) :

- **AC-1** (colonne « Code TVA ») : sa cellule de code rend `VatCodeSelect` (`idPrefix` par ligne), `accountType` = type du
  compte de la ligne, `method` = `setting.method` du statut de la date (81-3 ; `null` si la société n'est pas assujettie),
  `codes` = la liste de **`CodesALaDate`** chargée à la date de l'écriture, au lieu de `listVatCodes()` sans date ; la
  règle d'affichage de la colonne (`showVatCodeField`) ne change pas.
- **AC-2** (réglage et taux à la date) : le rebond de date recharge `CodesALaDate` en plus du statut ; le taux affiché par
  ligne se lit dans `atDate` du code, non par un second chargeur de taux.
- **AC-3** (proposition) : `value` = `vatCodeId` de la ligne ; `provenance` = la `source` rendue par
  `GET /vat-codes/proposal` **tant que la ligne n'est pas choisie** ; les textes « proposé par le compte » / « équivalent
  pour la méthode » de son AC-3 deviennent ceux du sélecteur (« Selon compte : … »), à ne pas dupliquer ; `onchoose` marque
  la ligne « choisie » ; à la relecture, `accountDefault` = le défaut du compte de la ligne, pour « (défaut du compte) ».
- **AC-8** (refus sous la ligne) : le onzième refus `VAT_TAX_LINE_JURISDICTION_MISMATCH` (81-1c) a son message, au même
  titre que les dix de 81-4b.
- **AC-11** (i18n) : ne recrée aucun des messages du sélecteur.
- **AC-13** (tests et E2E) : les `data-testid` de la cellule sont ceux du sélecteur.

### Epic 82

Mêmes propriétés ; le coordinateur adapte les cinq fiches d'écran (82-1b, 82-2b, 82-3c, 82-4b, 82-5b) après la fusion de
81-1d (C-0-8).

### Pièges

- **La valeur n'est jamais le texte affiché** : « Selon compte : … » et « (défaut du compte) » sont de l'affichage ; un test
  vérifie que la valeur liée reste l'identifiant.
- **Un changement de date ne change pas le choix** (AC-2) : seul le libellé se recalcule.
- **Le taux vient du serveur** (`atDate`), jamais d'un calcul côté écran : un seul site de vérité (C-1d-4).
- Un `$effect` qui charge à la date ne lit que la date (patron de `TauxALaDate`, sa note `:24-26`).

### Notes de version

- **Ajouté** — Un sélecteur de code TVA : nom clair, taux et chiffre du formulaire à la date, filtré selon le type de
  compte et la méthode de l'année, « Autres codes… », recherche par nom ou par chiffre ; il sert aux équivalences des codes
  et au code TVA par défaut d'un compte.

### Références

- Décision de conception 81-1c § 4 ; liste arrêtée des codes suisses ; fiches 81-1b (dialogue), 81-1c (AC-12, AC-13),
  81-2b (chargeur daté), 81-3 (statut), 81-5b (AC-1, AC-5), 81-5a (AC-1 à AC-3, AC-8).

## Questions produit

- **Q-1d-1** *(ex Q-1c-4)* — Un compte de passif doit-il proposer les codes hors champ en tête ? *Proposition* : oui, le
  reste sous « Autres codes… ».
- **Q-1d-2** — Le code par défaut d'un compte : filtrer par la méthode de l'année en cours plutôt que par aucune ?
  *Proposition* : aucune (le défaut n'est pas daté, C-5-25), le serveur proposant l'équivalent à la saisie.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche écrite (découpe de 81-1c, C-0-10) : 8 AC, choix C-1d-1 à C-1d-6, questions Q-1d-1 et Q-1d-2 ; deux
  modules (`frontend`, `kesh-i18n`) ; aucune migration ; dépend de 81-1c (et de 81-5b, dont elle remplace le `<select>`
  natif). Validation à lancer.
