# Story 82-2b : Le geste « attributs de ligne », écran — « Modifier les attributs » sur la fiche d'écriture, et le manuel

Status: drafted

<!-- Fille de 82-2 (découpée le 2026-12-05 à la validation P2, décision de l'orchestrateur C-82-0-4, qui tranche
     Q-82-2-5) : l'écran (bouton et dialogue de la fiche d'écriture), son i18n, ses tests Vitest, son E2E partiel, ses
     captures, et le manuel utilisateur. Le serveur est à 82-2a. Contexte commun, choix communs C-82-2-1 à C-82-2-16 et
     correspondance des AC : fiche mère `82-2-attributs-de-ligne.md`. Les lignes citées valent à `4b904e8f6` pour la
     branche de l'epic et à `816e77980` pour `epic/tva-8-gels` ; elles se relisent à T0. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 7.2, § 7.3, § 12 (ligne TVA-2.2).
**Fiche mère** : `82-2-attributs-de-ligne.md` (statut `split`). **Branche** : `story/82-2b-attributs-de-ligne-ecran`,
partie de `epic/82-saisie-recodage`. **Issues** : aucune (`refs` seulement si une issue naît en cours de route ; aucun
mot-clé de fermeture). **Migration** : **aucune**. **Type** : aucun changement du contrat de l'API (consomme la route
de 82-2a), release `c`.

**Modules touchés (règle de splitting préventif) : deux** — `frontend` (bouton, dialogue, client, types, tests, et les phrases de la fiche de 88-2 devenues fausses, C-82-2-25),
`kesh-i18n` (libellés de l'écran, quatre catalogues). Aucun crate Rust de code modifié.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`.** T0 relit au code ce que la fiche en attend ; tout écart s'écrit au Change Log avant la
première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **82-2a** (serveur du geste) | tout | `PATCH /api/v1/journal-entries/{id}/line-attributes` (AC-1 de sa fiche : corps à trois états par champ, `version`, `acknowledgeClosedPeriods`), réponse `JournalEntryResponse` avec `warnings` (AC-2), codes `409 LINE_ATTRIBUTES_CLOSED_PERIOD` et `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` avec `details { entryCount, fiscalYears, lockedThrough }` (AC-5), refus de propriété et de réévaluation (AC-3, pas 4 et 5), messages serveur `error-line-attributes-*` | fiche **`drafted`** |
| **88-2** (le plus strict l'emporte) | tout | projection `editPermission` du `GET /journal-entries/{id}` (AC-6 de sa fiche : `amounts`, `vatAttributes`, `otherAttributes`, chacun `{ verdict: allowed \| needsAcknowledgement \| refused, cause }`, `crates/kesh-api/src/routes/journal_entries.rs:287-303` sur `epic/tva-8-gels`) ; `modificationBlockedBy` (`:258-265`) ; `freezeCauseLabel` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17`) | **done** sur `epic/tva-8-gels` ; ni dans `main`, ni dans la branche de l'epic |
| **81-5a** (formulaire et fiche de l'écriture codée) | tout | *(validation P3 : la ligne disait « les cellules TVA de ligne du formulaire », qui n'existent pas comme composant — 81-5a les écrit **dans** `JournalEntryForm.svelte` (1549 lignes) et range seulement l'orchestration dans un module à runes ; elle dit aussi que l'écran **n'a pas de sélecteur** de rôle ni de groupe)* : (a) la **logique pure** de `frontend/src/lib/features/journal-entries/vat-lines.ts` — `isVatAccountRole`, `isVatTaxRole`, `groupFor(lines, uid, codeId)` (AC-4 : rôle dérivé du compte, groupe dérivé à la pose d'un code), `readJournalAmount` pour la base déclarée — et `vat-refusals.ts` (`isVatRefusalCode`, refus de TVA rendus sous la ligne, AC-8) ; (b) `vat-entry-warnings.ts` (table des avertissements, AC-6 b) ; (c) `showVatCodeField` de `frontend/src/lib/features/vat-codes/vat-code-visibility.ts` (AC-1) ; (d) `vat-entry.svelte.ts` (orchestration du statut et des taux à la date, **une instance par formulaire**) : le dialogue ne le monte que si T0 constate qu'il se monte hors du formulaire, sinon il lit le statut par `getVatStatus` (81-3) ; (e) la colonne TVA de la fiche (AC-10 de sa fiche) et le chargement unique de `vatCodes` par la fiche `[id]` (AC-1). **Ne sont PAS attendus de 81-5a** : un composant de cellules, un sélecteur de rôle ou de groupe, une proposition de code à l'ouverture (C-82-2-22, C-82-2-23) | fiche **`drafted`** |
| **81-1b** (écran des codes) | tout | feature `frontend/src/lib/features/vat-codes/` : `listVatCodes()` (`vat-codes.api.ts:26`, pose `includeInactive=true`), le type `VatCodeResponse` et `codeLabel` (`vat-codes-labels.ts:85`, seul site de résolution du libellé d'un code, que 81-5a réemploie) pour la liste des codes du dialogue | code **en revue** (fiche `review`) |
| **81-3** (réglages par année) | tout *(validation P3)* | `getVatStatus(date)` (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:34`), `VatStatusResponse` (`subject`, `reason` ∈ `not_registered` / `year_not_set`, `setting.method`, `vat-settings.types.ts:58-64`) : l'assujettissement et la méthode **à la date de l'écriture** décident des cellules du dialogue (AC-1) | **fusionnée** dans la branche de l'epic |

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie** (Administrateur ou Comptable),
je veux **un bouton « Modifier les attributs » sur la fiche d'une écriture que le formulaire ne peut plus modifier**
(période verrouillée, exercice clos, montants gelés, écriture de pièce), qui ouvre un dialogue où je corrige le code
TVA (le rôle et le groupe s'en déduisent, comme à la saisie), la base déclarée, le projet et le libellé — les montants
restant visibles et intouchables —,
afin de **corriger un attribut sans attendre l'écran de recodage par lots** (82-3), et de trouver la marche à suivre
dans le manuel.

## Contexte

Voir la fiche mère (§ Contexte) et l'AC-1 à l'AC-5 de 82-2a. L'écran **conseille, le serveur tranche** : un bouton
offert à tort ne laisse jamais passer un geste refusé, il mène à un refus du serveur, affiché par message.

## Acceptance Criteria

**AC-1 — Écran : « Modifier les attributs » sur la fiche d'écriture** (C-82-2-9 de la mère ; AC-11 de la mère).
- **Où** : fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, dans le bloc des actions
  (`{#if entry && canWrite && !editing}`, `:530`), un bouton « Modifier les attributs », offert quand **le `PUT` ne
  couvre pas le besoin** — `entry.modifiable` faux **ou** `editPermission.amounts.verdict` différent de `allowed` — **et**
  qu'**au moins un champ du dialogue soit modifiable** (un verdict `vatAttributes` ou `otherAttributes` non `refused`
  **et**, pour `otherAttributes` seul, une écriture sans garde de propriété : sinon le dialogue s'ouvrirait entièrement
  désactivé, test), et que l'écriture n'est pas une réévaluation. **`vatAttributes` ne compte comme modifiable que si
  le dialogue montrerait des cellules de TVA** *(validation P4, M2)* : même prédicat `showVatCodeField` de 81-5a que
  ci-dessous (« Quelles cellules ») — `carriesCode` = une ligne de l'écriture porte un code, `hasActiveCode` = `vatCodes`
  (chargés par la fiche, 81-5a AC-1) compte un code actif, `registration` tiré du statut de la **date de l'écriture**
  (`getVatStatus(entry.entryDate)`, lu par la fiche **seulement quand la décision en dépend** : aucune ligne codée, un
  code actif, `vatAttributes` non refusé, et `otherAttributes` ne suffisant pas à offrir le bouton ; statut pas encore
  arrivé → `'pending'`, bouton absent ; échec → `'unknown'`, bouton offert, le serveur juge). Sans cela, une société
  non assujettie verrait le bouton sur **toutes** ses écritures de pièce, pour un dialogue sans aucun champ modifiable (C-82-2-26).
  Tests : société `not_registered`, écriture de facture d'une période ouverte : absent, et aucun appel au statut quand
  une ligne est codée ou qu'aucun code n'est actif ; même écriture, statut `subject` : présent ; statut en échec :
  présent. **Un verdict `needsAcknowledgement` compte comme
  « modifiable » pour tout rôle d'écriture** *(validation P3)* : un Comptable ouvre alors un dialogue **informatif**
  (phrase de l'accusé, champs désactivés, envoi désactivé : ci-dessous), jamais un dialogue qui s'ouvre sans rien dire
  (C-82-2-24). **Deux boutons sous gel des montants** *(validation P3, C-82-2-21 : la phrase d'origine « pas deux
  boutons pour le même effet » se contredisait elle-même)* : sous gel des montants d'un compte, `modifiable` reste vrai
  (le gel n'est pas un motif de `modificationBlockedBy`) et *Modifier* reste offert — le `PUT` d'attributs seuls y est
  permis (88-2, AC-1 bis ; `classify_update` range un `PUT` à montants inchangés en `OtherAttributes`,
  `crates/kesh-core/src/accounting/freezes.rs:562-573` sur `epic/tva-8-gels`) — ; le nouveau bouton s'y offre aussi, parce
  que la conception (§ 7.1) y renvoie les attributs « par le geste du § 7.3 » : il ne montre aucun montant modifiable et
  met les lignes à jour en place. Partout ailleurs (`modifiable` vrai **et** montants permis), le formulaire existant
  (81-5a) est le seul chemin : pas de nouveau bouton.
- **D'où l'écran tire la garde de propriété et la réévaluation** *(validation P2)* : `modificationBlockedBy` ne porte
  qu'**un** motif, le premier dans l'ordre du serveur (`FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `IS_A_REVERSAL`,
  `ALREADY_REVERSED`, `OWNED_BY_*`, `MATCHED_BANK_TRANSACTION`, `DETACHED_SUPPLIER_SETTLEMENT`,
  `ENTRY_IS_FX_REVALUATION`, `ACCOUNT_FROZEN_FULL`, `PERIOD_LOCKED`, `ENTRY_LETTERED` — doc du champ,
  `routes/journal_entries.rs:258-265` sur `epic/tva-8-gels`) : sur une écriture de pièce d'un exercice clos, il vaut
  `FISCAL_YEAR_CLOSED` et tait la pièce. L'écran **ne s'y fie donc pas seul** : la garde de propriété se lit aussi sur
  `reversalBlockedBy` (motifs de contre-passation, calculés **sans** les gels : toute valeur autre que
  `ACCOUNT_ARCHIVED` est une garde de propriété, celle-là même que `modification_guard` retient, `repositories/journal_entries.rs:1637-1640` sur la branche de l'epic, `:1698` sur `epic/tva-8-gels`),
  et sur `modificationBlockedBy` ∈ {`OWNED_BY_*`, `IS_A_REVERSAL`, `ALREADY_REVERSED`, `MATCHED_BANK_TRANSACTION`,
  `DETACHED_SUPPLIER_SETTLEMENT`} ; la réévaluation, sur `modificationBlockedBy` = `ENTRY_IS_FX_REVALUATION`. T0 relit
  le calcul de `reversalBlockedBy`. **Limite écrite** : une réévaluation, ou un règlement de facture fournisseur
  annulée dont le paiement est détaché (`DETACHED_SUPPLIER_SETTLEMENT`, absent des motifs de contre-passation :
  `modification_guard` le lit à part, `repositories/journal_entries.rs:1648-1658` sur la branche de l'epic, `:1707` sur `epic/tva-8-gels`),
  d'un exercice clos ou d'une période verrouillée **n'est pas reconnu à l'écran** (aucun champ ne le porte alors, et
  l'API ne s'élargit pas pour lui) ; le bouton s'offre, et le serveur le refuse (`409 ENTRY_IS_FX_REVALUATION`, ou
  `ENTRY_NOT_MODIFIABLE` pour le libellé et le projet), message affiché dans le dialogue. Plus généralement, tout refus
  du serveur (`409 ENTRY_NOT_MODIFIABLE`, `ENTRY_IS_REVERSED`, `ENTRY_IS_FX_REVALUATION`, `OPTIMISTIC_LOCK_CONFLICT`,
  `400` d'une ligne, `details.line` traduit selon sa famille : puce suivante) s'affiche par son message dans le dialogue, sans
  le fermer. Tests Vitest : écriture **saisie à la main** d'un exercice clos (TVA désactivée par le verdict, libellé et
  projet ouverts, avec accusé) ; écriture de **facture** d'un exercice clos : bouton absent (TVA refusée, libellé et
  projet gardés : rien de modifiable — *validation P4, M1 : le test décrivait un dialogue que le bouton n'ouvre
  jamais*) ; écriture de pièce d'une période verrouillée (TVA active, libellé et projet désactivés) ; refus `409`
  affiché.
- **Le rang d'une ligne refusée a deux sens** *(validation P4, M4)* : les refus de **forme** du geste (`400
  VALIDATION_ERROR` sur `lines[i].vat.baseAmount` ou `lines[i].lineId`, `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`) portent
  `details.line` = **rang dans `lines` de la requête** (82-2a, AC-1), et le dialogue n'envoie que les lignes changées ;
  les refus de **contrôle** (les dix codes de 81-4b) portent le **rang dans l'écriture** (82-2a, AC-6). Le dialogue
  traduit donc par famille : rang de la requête → `lineId` de l'élément envoyé → ligne affichée ; rang d'écriture →
  ligne affichée (l'ordre de `line_order`). Une fonction pure, testée sur les deux familles (une base « 0 » sur la
  seconde ligne changée, qui est la quatrième de l'écriture, s'affiche sous la quatrième).
- **Le dialogue** `frontend/src/lib/features/journal-entries/LineAttributesDialog.svelte` : les lignes (compte, débit,
  crédit **en lecture seule**), et par ligne **la liste des codes** (codes actifs et code inactif déjà porté, libellé par
  `codeLabel` de 81-1b, plus *Aucun*), le **rôle** et le **groupe** — **affichés, dérivés, non saisis** (C-82-2-22 :
  81-5a n'offre aucun sélecteur de rôle ni de groupe ; le rôle se déduit du compte par `isVatAccountRole` / `isVatTaxRole`,
  le groupe se déduit à la pose d'un code par `groupFor`, **fonctions de `vat-lines.ts` réemployées, non recopiées**) —, la
  **base déclarée** (`baseAmount`, champ montant lu par `readJournalAmount`, **seulement sur une ligne `tax`**), le projet
  (liste des projets chargée à l'ouverture, comme `editProjects` du formulaire) ; le libellé de l'écriture. **Les
  comptes** (leur rôle) se lisent de la liste des comptes que la fiche charge déjà pour le formulaire ou, à défaut, par le
  même client que lui (T0). *(Validation P3.)* **Comptes non chargés** (`accountsLoadError`, `[id]/+page.svelte:272-277`)
  *(validation P4, L2)* : le rôle ne se dérive plus ; les cellules de TVA s'affichent **désactivées**, avec un avis
  (« Les comptes n'ont pas pu être chargés : rechargez la page pour corriger la TVA »), le libellé et le projet restant
  ouverts selon leur verdict — jamais un rôle `base` posé par défaut sur un compte qu'on ne connaît pas.
  - **Quelles cellules de TVA, selon la date de l'écriture** (C-82-2-23) : le statut de la date (`getVatStatus`, 81-3)
    et le prédicat `showVatCodeField` de 81-5a décident, **comme au formulaire** : société non inscrite
    (`not_registered`) et aucune ligne codée → **aucune cellule de TVA** (le dialogue ne porte que le libellé et les
    projets) ; `year_not_set` → cellules et avis « année non réglée dans *Paramètres → TVA* » ; `subject` → cellules ;
    statut illisible → cellules et avis (le serveur juge). **Méthode TDFN ou taux forfaitaire** : aucune ligne `tax`
    ne s'ajoute ni ne se garde (`VAT_TAX_LINE_NOT_ALLOWED`) — le dialogue **n'ajoute jamais de ligne** (le geste ne crée
    ni ne supprime de ligne) ; il montre la phrase de 81-5a (« la base se saisit TVA comprise ») et retire le code d'une
    ligne `tax` si l'utilisateur le demande ; un code posé sur un compte de TVA (rôle `tax`) n'est pas empêché, **comme
    au formulaire** : le serveur le refuse sous la ligne (`VAT_TAX_LINE_NOT_ALLOWED`) *(validation P4, L4)*. **Rôles différés** (`VatPayableDeferred`, `VatRecoverableDeferred`) :
    cellule du code désactivée sauf *Aucun* (`VAT_ROLE_DEFERRED_NOT_SUPPORTED` jusqu'à TVA-7). **Recoder une base**
    d'un groupe qui a une ligne `tax` laisse cette ligne sans base : le serveur la refuse
    (`VAT_TAX_LINE_WITHOUT_BASE` ou `VAT_GROUP_MIXED_CODES`), sous la ligne ; l'utilisateur recode la ligne `tax` dans le
    même envoi (le serveur juge l'écriture entière **après** modification, 82-2a AC-6) — le dialogue ne le fait pas à sa
    place (C-82-2-23). **Aucune proposition de code** à l'ouverture ni au changement de ligne : le geste « n'infère
    jamais un code » (82-2a, Contexte ; § *Un appariement automatique propose, il ne crée jamais*), `proposeVatCode`
    n'est **pas** appelé (le compte étant en lecture seule, aucun « choix de compte » ne le déclencherait d'ailleurs) ;
    proposer un lot de codes est l'affaire du recodage (82-3).
  - **Refus de TVA sous la ligne** : les codes `VAT_*` du `400` (`details.line` = rang de la ligne **dans
    l'écriture** pour les dix codes de contrôle, soit l'ordre des lignes affichées : le dialogue les montre toutes, sans
    saut ; rang dans la requête pour `VAT_ROLE_DEFERRED_NOT_SUPPORTED`, refus de forme — traduction de la puce « Le rang
    d'une ligne refusée a deux sens ») se rendent sous la ligne
    par `vat-refusals.ts` de 81-5a (`isVatRefusalCode`), non par un second tableau ; un code inconnu s'affiche par son
    message de serveur.
  Les champs se désactivent selon `editPermission` : TVA si `vatAttributes` est `refused`, libellé et
  projet si `otherAttributes` est `refused` ou si l'écriture porte une garde de propriété (ci-dessus) : phrase « Le
  libellé d'une écriture de pièce ne se change pas ; son projet se change depuis la pièce, quand elle l'offre ».
  Le dialogue n'envoie que **ce qui a changé** (diff local ; la `version` de la fiche) ; **rien de changé, envoi
  désactivé** (et gardé dans la fonction d'envoi, patron `if (submitting || !changed) return;`,
  `ProjectReassignDialog.svelte:78`) : 82-2a refuse en `400` une requête sans libellé ni ligne *(validation P4, L1)*.
- **L'accusé** : patron du dialogue partagé de la réaffectation (`frontend/src/lib/features/projects/ProjectReassignDialog.svelte`,
  `send(acknowledge)`, `:75-84`) — sur `409 LINE_ATTRIBUTES_CLOSED_PERIOD`, une confirmation qui nomme les exercices et
  la borne (dates en forme suisse), puis le renvoi avec `acknowledgeClosedPeriods: true` ; sur `403 …_ADMIN_ONLY`, le
  message du serveur. Un Comptable voit d'avance, sous le verdict `needsAcknowledgement`, la phrase « Seul un
  Administrateur peut modifier les attributs d'une écriture d'une période close » et les champs concernés désactivés
  (l'écran conseille, le serveur tranche) *(validation P3 : l'état est celui-ci, et lui seul — **champs et envoi
  désactivés**, dialogue informatif ; la version d'avant promettait aussi au Comptable un refus `403` à l'écran, que des
  champs désactivés rendent inatteignable : le `403` ne s'atteint plus que par une course — rôle changé entre la lecture
  et l'envoi —, il est testé par Vitest sur une réponse simulée, sans capture ni E2E, C-82-2-24)*. Le rôle se lit de l'état d'authentification, comme `canWrite` de la fiche
  (`authState.currentUser?.role`, `[id]/+page.svelte:351-353` ; la valeur est `Admin`, non `Administrateur`).
- **Après succès** : la fiche se relit (88-2 : les réponses du `PUT` et du geste ne portent pas `editPermission`) ; les
  `warnings` s'affichent comme ceux du formulaire (messages de 81-5a, `vat-entry-warnings.ts`, table close réemployée,
  non recopiée), « Ligne n » étant ici le **rang dans l'écriture** (`line_order`, le dialogue montrant toutes les lignes,
  sans le saut des lignes vides que `formIndexOfServerLine` corrige au formulaire).
- **Accessibilité** *(validation P3)* : le dialogue est le composant `dialog` de la feature (`$lib/components/ui/dialog`,
  comme `ProjectReassignDialog`) — piège du focus et retour au bouton à la fermeture ; chaque champ désactivé porte la
  raison par `aria-describedby` vers la phrase du verdict (pas par `title` seul) ; le refus du serveur et l'avis de
  l'accusé sont dans une région `role="alert"` ; chaque cellule a un libellé (`aria-label` « Code TVA, ligne n »). Test
  Vitest : le `aria-describedby` d'un champ désactivé désigne un élément qui porte la cause.
- Client `patchLineAttributes(id, body)` dans le module API des écritures ; types TypeScript de la requête et des codes
  d'erreur neufs.
- **i18n** : quatre catalogues (`crates/kesh-i18n/locales/*/messages.ftl`), clés de l'écran au préfixe
  **`journal-entries-line-attributes-`** — le préfixe du **dossier** `features/journal-entries/` qu'exige
  `lint-i18n-ownership` (les clés `journal-entry-…` de ce dossier sont des violations connues,
  `frontend/scripts/lint-i18n-ownership.js:62-66` ; patron de 81-5a, `journal-entries-vat-warning-`) *(validation P2)* ;
  un seul repli `i18nMsg` par clé égal à la valeur fr-CH (gardes `i18n-un-repli-par-cle.test.ts`,
  `lint-i18n-ownership`), **`sitesTotal`** de `i18n-keys.test.ts` recompté depuis la source après la fusion. Les messages
  d'erreur du serveur (`error-line-attributes-*`) sont ceux de 82-2a, non recopiés. *(Validation P4, L3.)* **Deux gardes
  de plus** : `i18n-libelle-en-dur.test.ts` — toute déclaration neuve en `*Label`, `*Text` ou `*Display` passe par
  `i18nMsg` (ou rend une donnée) et fait bouger `CANDIDATES_ATTENDUES` (`:561`) et la ventilation (`:1078`), recomptés
  par la garde et la déclaration **nommée** au commentaire, non ajustés au jugé ; `i18n-entrees-a-variables.test.ts` —
  une entrée à variables (libellé d'accessibilité « Code TVA, ligne { $line } », avis d'accusé) a un repli en
  `{ $x }`, jamais un gabarit JS, ses arguments en objet littéral en 3ᵉ argument d'`i18nMsg`, et les mêmes variables
  dans les quatre locales. Le rôle affiché (« Base », « TVA ») reprend le libellé de rôle de la colonne TVA de 81-5a
  (AC-10 de sa fiche), non une seconde clé.
- **Textes de la fiche devenus faux** *(validation P4, M3, C-82-2-25)* : à côté du bouton, des phrases de la fiche
  disent l'écriture figée ou en lecture seule — motifs `modificationBlockerLabel` (`blocker-messages.ts:90`, `:95`,
  `:109` sur `epic/tva-8-gels`, clés `journal-entries-modify-blocked-fiscal-year-closed`, `-later-fiscal-year-closed`,
  `-period-locked` : « … elle est figée. Corrigez-la par une contre-passation. ») et `editPermissionNotice` de 88-2
  (`edit-permission-messages.ts:119`, `journal-entries-freeze-remaining-read-only` « L'écriture est en lecture seule. »,
  dont le test `edit-permission-messages.test.ts:124-127` est le cas même d'une pièce sous verrou où le bouton s'offre ;
  `:124`, `journal-entries-freeze-remaining-attributes`, qui sous gel des montants ne nomme pas le code TVA). Les trois
  motifs se réécrivent pour ne parler que **des montants** (« … ses montants restent figés : corrigez-les par une
  contre-passation. »), vrai que le bouton s'offre ou non ; `remaining` rend, **quand le bouton est offert**, une phrase
  neuve (`journal-entries-line-attributes-remaining`, « Les montants ne se modifient plus ; le code TVA, la base
  déclarée, le libellé et les projets se corrigent par *Modifier les attributs*. ») au lieu de « lecture seule » ; la
  phrase du gel des montants nomme aussi le code TVA. Valeurs changées dans les quatre catalogues et dans les replis
  (garde `i18n-un-repli-par-cle`) ; tests de `blocker-messages.test.ts` et `edit-permission-messages.test.ts` mis à
  jour, cas « pièce sous verrou » : la phrase neuve. Le prédicat « bouton offert » est **une** fonction pure, partagée par
  le bouton et `editPermissionNotice` (DRY).
- **Tests Vitest** : visibilité du bouton (modifiable sans gel : absent ; verrou de période : présent ; gel complet :
  absent ; gel des montants : présent, **à côté de *Modifier*** (C-82-2-21) ; Consultation : absent ; pièce d'un exercice
  clos : absent — TVA refusée, autres attributs gardés ; **Comptable sous verrou de période : présent, dialogue
  informatif, champs et envoi désactivés** ; réévaluation reconnue : absent), champs désactivés par verdict et par garde,
  diff envoyé (seulement les lignes et champs changés, `vat` entier par ligne changée, `version` de la fiche), **rôle et
  groupe dérivés** (code posé sur une base : rôle `base` et groupe de `groupFor` ; code posé sur un compte de TVA : rôle
  `tax` ; base d'un code changée dont la ligne `tax` est gardée : refus de TVA sous la ligne, puis les deux lignes
  recodées dans un envoi), **cellules selon le statut** (`not_registered` sans ligne codée : aucune cellule ; `year_not_set` :
  cellules et avis ; TDFN : phrase de 81-5a, et un code posé sur un compte de TVA rend le refus
  `VAT_TAX_LINE_NOT_ALLOWED` sous la ligne (réponse simulée) ; comptes non chargés : cellules désactivées, avis ;
  envoi désactivé sans changement ; rôle différé : *Aucun* seul ; base déclarée
  seulement sur une ligne `tax`), **aucun appel `proposeVatCode`** à l'ouverture ni au changement de code, parcours
  d'accusé (409 puis renvoi), 403 affiché (réponse simulée), refus du serveur affiché sans fermer le dialogue, `warnings`
  de la réponse affichés, accessibilité (ci-dessus).
- **E2E partiel** (Playwright, spec neuve `frontend/tests/e2e/journal-entry-line-attributes.spec.ts`, patron
  `project-reassignment.spec.ts` : montage par l'API, verrou des livres levé en `finally` et par un `beforeAll`, utilisateur
  Comptable par `createUser`, captures sous `KESH_E2E_CAPTURES_DIR`) : société assujettie à l'année de l'écriture (réglage
  de 81-3 et codes de 81-1a posés par l'API ; T0 relit les fixtures de l'E2E de 81-5a, AC-13) ; sur une écriture d'une
  période verrouillée, l'Administrateur change le code d'une ligne et confirme : la fiche montre le nouveau code, la
  `version` a augmenté, les montants sont inchangés (relus par `GET`, la valeur qui traverse la frontière HTTP) ; un
  Comptable voit la phrase, les champs désactivés, et ne peut pas envoyer.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : la fiche avec le bouton et sa phrase des gels (C-82-2-25, pièce sous verrou de période), le
  dialogue sans gel, sous gel des montants, sous exercice clos (TVA désactivée), la confirmation d'accusé, le dialogue
  informatif d'un Comptable (phrase, champs désactivés) — jointes au Dev Agent Record et au prompt de la revue de code.

**AC-2 — Manuel utilisateur FR** (AC-12 de la mère). `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` :
une sous-section « Modifier les attributs d'une écriture » — ce qui change (code TVA, base déclarée, projet, libellé ; le
rôle et le groupe se déduisent du compte et du code), ce qui ne change pas (montants, comptes, date), quand le bouton
apparaît (dont : sous gel des montants, à côté de *Modifier* ; et pourquoi il n'apparaît pas sur une écriture de pièce d'une société non inscrite à la TVA), la table des gels (renvoi, par son `\label`, à la
sous-section de 88-2 « Pourquoi une écriture est en lecture seule », que 88-2 écrit à son AC-10 et dont T0 relève le
chemin et l'étiquette — la fiche de 88-2 dit `user-manual.tex`, les chapitres vivent sous `chapitres/utilisateur/`),
l'accusé de l'Administrateur (et ce que voit un Comptable), les écritures de pièce (TVA oui ; libellé non ; projet
depuis la pièce quand elle l'offre, aujourd'hui la facture client), **les cas non reconnus d'avance** (une réévaluation ou
un règlement détaché d'un exercice clos : le bouton s'offre et le refus s'affiche) ; renvoi depuis
`tracabilite-journal-d-audit.tex` pour l'action d'audit `journal_entry.line_attributes_changed` (82-2a, AC-8) : ce
chapitre n'a pas de catalogue d'actions, la phrase s'ajoute à la puce « Les filtres » ou en paragraphe propre
(« Modifier les attributs : l'entrée porte l'écriture avant et après »). *(Validation P3)* **Phrases devenues fausses,
corrigées dans le même commit** : `ecritures-comptables.tex:134` (« Une fois l'exercice clôturé, ou la période verrouillée,
l'écriture est figée et ne se corrige plus que par contre-passation ») et `:292` (liste des écritures « figées »), et tout
passage de la section du verrou de période (`:161-230`) ou de `exercices-comptables.tex` qui dit qu'on ne peut rien y
corriger sans réserver les attributs ; greper `figée`, `ne se corrige`, `contre-passation` et `lecture seule` dans
`docs/manual/fr/chapitres/` avant d'écrire — le titre même de la sous-section de 88-2 « Pourquoi une écriture est en
lecture seule » ne vaut plus que pour les montants, et sa phrase d'ouverture le dit *(validation P4, L6)*. Le **PDF n'est pas commité** dans la
branche (règle des fichiers communs) : il se régénère à la release ; la revue contrôle le `.tex` et, à la release, le
PDF aplati (`pdftotext … | tr '\n' ' '`).

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances avant de commencer** : 82-2a fusionnée (route, codes, forme des refus) ;
  88-2 (`editPermission`, `modificationBlockedBy`, `reversalBlockedBy` et leur calcul, `freezeCauseLabel`, et
  l'emplacement de sa section du manuel) ; 81-5a (`vat-lines.ts` : `isVatAccountRole`, `groupFor` ; `vat-refusals.ts` ;
  `vat-code-visibility.ts` ; `vat-entry-warnings.ts` ; **où vivent réellement les cellules TVA** — composant ou balisage
  du formulaire — et si `vat-entry.svelte.ts` se monte hors du formulaire : sinon, T2 écrit les cellules du dialogue
  **sur les fonctions pures**, sans les recopier ni extraire le formulaire de 81-5a) ; 81-3 (`getVatStatus`) ; 81-1b
  (`features/vat-codes/`, `codeLabel`). Relire les lignes citées, et les phrases de la fiche à réécrire
  (`blocker-messages.ts`, `edit-permission-messages.ts` de 88-2 et leurs tests ; *validation P4*). Écarts au Change
  Log, ligne lue citée.
- [ ] **T1 — Client et types** (AC-1) : `patchLineAttributes`, types, test du client.
- [ ] **T2 — Dialogue et bouton** (AC-1) : tests Vitest rouges d'abord, puis le dialogue et le bouton (prédicat
  « bouton offert » unique, statut de la date lu à la demande, traduction du rang d'une ligne refusée), les phrases de
  la fiche devenues fausses (C-82-2-25) ; i18n quatre catalogues.
- [ ] **T3 — E2E partiel et captures** (AC-1).
- [ ] **T4 — Manuel** (AC-2).
- [ ] **T5 — Gates** : frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel de la story ;
  `gate-ci` et E2E complet à la fin de l'epic. Propagation : après chaque correctif, greper le symptôme
  (`line-attributes`, `LINE_ATTRIBUTES_`, `journal-entries-line-attributes-`) sur code, fiche, i18n (quatre locales) et
  manuel.

## Dev Notes

- **Écran** : actions de la fiche `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:530-540` ; dialogue
  d'accusé `frontend/src/lib/features/projects/ProjectReassignDialog.svelte:75-84`.
- **Projection 88-2** (`epic/tva-8-gels`) : `EditPermissionResponse` et `GestureVerdictResponse`
  (`crates/kesh-api/src/routes/journal_entries.rs:287`, `:299`), verdicts `allowed` / `needsAcknowledgement` / `refused` ;
  `reversalBlockedBy` (même structure de détail, `:246`, premier motif de `reversal_blockers`, `services/ecritures.rs:264-265`) ; `modificationBlockedBy` (`:265`).
- **Garde de propriété au serveur** : `modification_guard` (`crates/kesh-db/src/repositories/journal_entries.rs:1629` sur la branche de l'epic, `:1687` sur `epic/tva-8-gels`, où T0 la relit)
  retient le premier motif de contre-passation autre que `AccountArchived` (`:1637-1640`, `:1698` sur `epic/tva-8-gels`), puis le règlement détaché.
- **Phrases de la fiche** (`epic/tva-8-gels`) : `frontend/src/lib/features/journal-entries/blocker-messages.ts:90`,
  `:95`, `:109` ; `edit-permission-messages.ts:97` (`editPermissionNotice`), `:119`, `:124` ; test
  `edit-permission-messages.test.ts:124-127` ; fr-CH `messages.ftl:536`, `:539`, `:554`, `:555`. Ces fichiers sont
  de l'Epic 88 : leur modification se déclare au tableau des fichiers communs du fichier d'epic (orchestrateur).
- **i18n** : `frontend/scripts/lint-i18n-ownership.js` (préfixe du dossier) ; `sitesTotal` recompté après fusion ;
  `CANDIDATES_ATTENDUES` de `i18n-libelle-en-dur.test.ts` recompté par la garde.
- Revue de code : le prompt de chaque passe nomme le manuel (`.tex`, puis le PDF à la release) et les captures ; passes
  complètes en rotation de modèles, passe ciblée en fin de boucle ; une boucle ne se clôt que sur une passe sans finding
  au-dessus de LOW.

## Notes de version

*(S'assemble avec celle de 82-2a.)* Sur la fiche d'une écriture que le formulaire ne peut plus modifier, un bouton
**Modifier les attributs** corrige le code TVA (le rôle et le groupe s'en déduisent), la base déclarée, le projet et le libellé, sans toucher aux
montants ; un Administrateur confirme pour une écriture d'une période verrouillée ou d'un exercice clos.

## Choix autonomes et questions produit

Les choix communs **C-82-2-1 à C-82-2-16** (les C-82-2-17 à C-82-2-19 sont à 82-2a) et les questions **Q-82-2-1 à Q-82-2-5** sont à la fiche mère et valent pour
cette fille.

### Choix

- **C-82-2-20** *(validation P2)* — **Garde de propriété lue aussi sur `reversalBlockedBy`**, réévaluation lue sur
  `modificationBlockedBy` seul, avec la limite écrite (AC-1) ; pas de champ de réponse neuf. Contexte :
  `modificationBlockedBy` ne porte qu'un motif. Alternative : un champ additif au `GET` du détail (p. ex. la garde de
  propriété et la réévaluation séparées des gels) — élargirait 82-2a et la projection de 88-2 pour un cas où le serveur
  refuse de toute façon proprement. Réversible : un champ additif pourra s'ajouter si la limite gêne.
- **C-82-2-21** *(validation P3)* — **Sous gel des montants, deux boutons : *Modifier* (le `PUT`) et *Modifier les
  attributs* (le geste).** Contexte : `modifiable` reste vrai sous ce gel et le `PUT` d'attributs seuls y passe (88-2,
  AC-1 bis) ; la conception (§ 7.1) renvoie pourtant les attributs au geste. Option retenue : offrir les deux, le geste
  étant le chemin qui ne montre aucun montant modifiable et ne remplace pas les lignes. Alternatives : masquer le geste
  tant que `modifiable` est vrai (un seul chemin, mais la correction par lots de 82-3 serait seule à passer par le
  geste, et l'écran dirait « attributs » sans bouton propre sous gel) ; masquer *Modifier* sous gel (retire un geste que
  88-2 a voulu laisser, hors périmètre). Réversible : une condition de l'écran.
- **C-82-2-22** *(validation P3)* — **Rôle et groupe affichés et dérivés, non saisis.** Contexte : 81-5a n'offre aucun
  sélecteur de rôle ni de groupe (le rôle se déduit du compte, le groupe de `groupFor` ; un sélecteur ferait naître
  `VAT_GROUP_MIXED_CODES` que l'utilisateur ne peut pas lever à l'écran). Le serveur, lui, accepte tout rôle et tout
  groupe valides (l'API, le recodage de 82-3). Alternative : sélecteurs libres dans le dialogue (réservés à
  l'Administrateur). Réversible : cellule à ajouter.
- **C-82-2-23** *(validation P3)* — **Le dialogue suit le statut et la méthode de la date comme le formulaire, ne
  propose aucun code et ne recode pas la ligne `tax` à la place de l'utilisateur.** Contexte : conception § 1.3 et § 1.4
  (TDFN et taux forfaitaire : aucune ligne de TVA) ; « un appariement automatique propose, il ne crée jamais ». Le
  dialogue n'ajoute ni ne retire de ligne (le geste n'en crée pas). Alternative : propager le recodage d'une base à sa
  ligne `tax` dans l'écran. Réversible : fonction pure de plus.
- **C-82-2-24** *(validation P3)* — **Un Comptable sous `needsAcknowledgement` ouvre un dialogue informatif** (phrase,
  champs et envoi désactivés), et le `403 …_ADMIN_ONLY` ne se teste que par réponse simulée. Alternative : masquer le
  bouton au Comptable (rien à y faire, mais aucune explication à l'écran, alors que la fiche dit pourquoi un bouton
  manque). Réversible : une condition de l'écran.
- **C-82-2-25** *(validation P4)* — **Les phrases de la fiche qui disent l'écriture figée parlent désormais des
  montants, et « lecture seule » cède la place à une phrase qui nomme le bouton quand il est offert.** Contexte : sous
  verrou de période, la fiche disait « reste figée. Corrigez-la par une contre-passation » et « L'écriture est en lecture
  seule » à côté d'un bouton qui corrige le code TVA (88-2 : `blocker-messages.ts`, `edit-permission-messages.ts`).
  Option retenue : réécrire les trois motifs (vrais que le bouton s'offre ou non) et faire dépendre la phrase
  `remaining` du prédicat « bouton offert », partagé avec le bouton. Alternatives : laisser les phrases et ajouter une
  ligne sous le bouton (deux textes contradictoires sur la même fiche) ; ne rien toucher (texte faux). Réversible :
  des valeurs de catalogue et une condition.
- **C-82-2-26** *(validation P4)* — **La TVA ne rend le bouton offert que si le dialogue en montrerait des cellules**
  (`showVatCodeField`, statut de la date lu à la demande ; en attente : bouton absent ; en échec : offert). Contexte :
  sur une société non assujettie, toutes les écritures de pièce auraient offert un dialogue vide. Alternative : offrir
  le bouton et afficher « rien à modifier » dans le dialogue (un clic pour rien). Réversible : une condition.

### Questions produit

(aucune propre à cette fille)

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — **Fiche créée par découpage** de la fiche mère 82-2 à la validation P2 (décision de l'orchestrateur
  C-82-0-4, qui tranche Q-82-2-5) : AC-11 de la mère (devenu AC-1) et AC-12 (devenu AC-2), T5 et T6 de la mère ; deux
  modules (`frontend`, `kesh-i18n`). L'historique des passes P0 et P1 est au Change Log de la mère.
- 2026-12-05 — **Validation P2** (passe complète, contexte frais, sur la mère puis cette fille ; rapport
  `82-2-validate-p2.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** avant remédiation. MEDIUM (origine) : l'écran tirait la
  garde de propriété et la réévaluation de `modificationBlockedBy`, qui ne porte qu'un motif, le premier (exercice clos
  avant la pièce, `routes/journal_entries.rs:258-265` sur `epic/tva-8-gels`) → lecture aussi de `reversalBlockedBy`,
  limite écrite pour la réévaluation, refus du serveur affiché dans le dialogue, tests (C-82-2-20). LOW remédiés :
  préfixe i18n `journal-entries-line-attributes-` (garde `lint-i18n-ownership`) ; état de 81-1b (`review`, non
  `drafted`). Statut laissé `drafted` : un MEDIUM appelle une passe P3.
- 2026-12-05 — **Validation P3** (passe complète, contexte frais ; rapport `82-2b-validate-p3.md`) : **0 CRITICAL, 0 HIGH,
  5 MEDIUM, 4 LOW** avant remédiation. MEDIUM — (M1, origine) le contrat de 81-5a mal consommé : « cellules TVA de ligne »
  et « module `vat-entry.svelte.ts` réemployés » visent des objets qui n'existent pas comme composant (les cellules sont
  dans le formulaire, qui n'a ni sélecteur de rôle ni de groupe), et `vat-lines.ts`, `vat-refusals.ts`,
  `vat-code-visibility.ts`, `codeLabel` et `getVatStatus` n'étaient pas nommés → Dépendances et AC-1 réécrits, rôle et
  groupe dérivés (C-82-2-22), refus de TVA par `vat-refusals.ts`, comptes et projets chargés ; (M2, origine) statut,
  méthode (TDFN, taux forfaitaire), rôles différés, base déclarée d'une ligne `tax` oubliés → AC-1, tests (C-82-2-23) ;
  (M3, origine) `proposeVatCode` réemployé contredisait « un appariement propose » et 82-2a (« n'infère jamais un code »)
  → aucune proposition (C-82-2-23) ; (M4, origine : phrase de la fiche mère, non une remédiation de la P2) un Comptable à champs
  désactivés d'avance ne pouvait ni atteindre le `403` de la capture ni voir un dialogue « modifiable » → dialogue
  informatif, `needsAcknowledgement` compté comme modifiable, `403` par réponse simulée (C-82-2-24) ; (M5, origine) « pas
  deux boutons pour le même effet » se contredisait avec « gel des montants : présent » (`modifiable` reste vrai sous ce
  gel, le `PUT` d'attributs y passe) → deux boutons assumés (C-82-2-21). LOW remédiés : limite écrite étendue au règlement
  détaché d'un exercice clos ; manuel (phrases devenues fausses `ecritures-comptables.tex:134` et `:292`, section des gels
  nommée, chapitre d'audit sans catalogue) ; accessibilité ; spec E2E nommée avec ses montages. Les trois remédiations de
  la P2 relues au code : `reversalBlockedBy` existe et se rend dans le `GET` (`routes/journal_entries.rs:246`,
  `reversal_blocker`, `services/ecritures.rs:265`), sa règle « autre que `ACCOUNT_ARCHIVED` = garde de propriété » est
  exacte (`ACCOUNT_ARCHIVED` est le dernier motif, `repositories/journal_entries.rs:1637-1640`) ; préfixe i18n conforme
  (`lint-i18n-ownership.js:187-190`). Statut laissé `drafted` : des MEDIUM appellent une passe P4.
- 2026-12-05 — **Validation P4** (passe complète, contexte frais ; rapport `82-2b-validate-p4.md`) : **0 CRITICAL, 0 HIGH,
  4 MEDIUM, 6 LOW** avant remédiation. MEDIUM — (M1, rédaction P2) un test décrivait le dialogue d'une écriture de facture
  d'un exercice clos, que le bouton n'ouvre jamais → test porté sur une écriture saisie à la main, facture : bouton absent ;
  (M2, **recyclage** de C-82-2-23, P3) la condition du bouton comptait `vatAttributes` comme modifiable même quand le
  dialogue ne montrerait aucune cellule de TVA (société non inscrite : bouton sur toutes les écritures de pièce, dialogue
  vide) → `showVatCodeField` dans la condition, statut de la date lu à la demande, tests (C-82-2-26) ; (M3, **propagation
  incomplète** de la remédiation P3 du manuel) les phrases de la fiche « figée … contre-passation » (`blocker-messages.ts`)
  et « lecture seule » (`edit-permission-messages.ts` de 88-2, test `:124-127` : le cas même d'une pièce sous verrou)
  deviennent fausses à côté du bouton → réécrites, prédicat « bouton offert » partagé (C-82-2-25) ; (M4, rédaction P2)
  `details.line` a deux sens dans les refus du geste (rang dans la requête pour les refus de forme, dans l'écriture pour
  les contrôles, 82-2a AC-1 et AC-6), le dialogue n'envoie que les lignes changées → traduction par famille, test. LOW
  remédiés : envoi désactivé sans changement ; comptes non chargés ; gardes `i18n-libelle-en-dur` et
  `i18n-entrees-a-variables` nommées, libellé de rôle de 81-5a réemployé ; test TDFN précisé ; lignes de
  `modification_guard` situées par branche ; manuel, grep de `lecture seule`. Remédiations P3 relues au code et dans les
  fiches (rôle et groupe dérivés : 82-2a attend bien un `vat` entier envoyé par le client ; `vat-lines.ts`,
  `vat-refusals.ts`, `vat-code-visibility.ts`, `codeLabel`, `getVatStatus`, `classify_update` `freezes.rs:562-573` et
  `verdict_of` `:341-366` sur `epic/tva-8-gels`, manuel `:134` et `:292` : exacts). Signalés hors fiche : C-82-2-9 de la
  mère (« offert quand le `PUT` ne l'est pas ») contredit C-82-2-21 ; le double sens de `details.line` est à écrire à
  `docs/api-external.md` par 82-2a. Signal de splitting déclaré (sévérité MEDIUM → MEDIUM avec un recyclage), sans
  découpage : deux modules, défauts distincts de ceux de la P3. Statut laissé `drafted` : des MEDIUM appellent une passe P5.
