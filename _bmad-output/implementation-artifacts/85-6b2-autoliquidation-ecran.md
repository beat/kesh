# Story 85-6b2 : Mention d'autoliquidation — l'écran

Status: drafted

Epic 85 « Les documents codés » (TVA-5). Seconde moitié de la story 85-6b, **découpée le 2026-12-16** en 85-6b1 (serveur,
migration, rendu : `85-6b1-autoliquidation-serveur.md`) et 85-6b2 (l'écran : cette fiche), selon la règle de splitting
préventif. Les AC [E] de la fiche d'origine `85-6b-mention-autoliquidation.md` forment cette fiche, renumérotés (ancien
numéro entre parenthèses). **Migration : non.** **Dépend de 85-6b1** (API, vecteurs communs, attribut des codes), elle-même
dépendante de 85-6.

## Story

En tant que **comptable d'une société suisse qui facture des services à des entreprises de l'Union européenne**,
je veux **voir sur la facture, à l'écran, la case « autoliquidation par le preneur » que Kesh me propose d'après le
code et le client, pouvoir la cocher ou la décocher dans les deux sens, la retrouver sur la fiche de la facture, et
régler l'attribut d'un code TVA dans le dialogue des codes**,
afin que **la décision reste la mienne et visible avant la validation, sans que Kesh affirme une autoliquidation que
je n'ai pas confirmée**.

Le serveur (attribut, colonne, proposition, gel, avoir, avertissements, API, rendu du PDF) est livré par 85-6b1 ; cette
fiche n'en refait rien : elle consomme `reverseCharge` et `reverseChargeProposed`, les trois avertissements et le
fichier de vecteurs communs.

## Contexte

### Le droit et la décision, en bref

Voir 85-6b1 (recherche du coordinateur, § 0, § 6, § 7, § 8). Retenir ici : un **seul** cas se déduit sûrement (un service
relevant de la règle générale à un client **assujetti établi dans l'UE**) ; tous les autres dépendent d'une option
nationale (art. 194) et restent **un choix de l'utilisateur**. D'où : **(a)** un code dédié (`PSETRUE`) porte un
attribut, seul à **proposer** la case ; **(b)** une case par facture, proposée, modifiable dans les deux sens, figée à la
validation (par le serveur). L'écran propose et laisse décider.

### Ce que le code est, lu pour cette fiche

- `frontend/src/lib/components/invoices/InvoiceForm.svelte` (1817 lignes) : conditions de paiement et projet
  `:220-222`, `:1314-1340`, charge utile `:1113-1114`.
- Fiche : `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (pays et numéro TVA figés `:1727-1742`,
  `InvoiceWarnings` `:1747`).
- Avertissements : `frontend/src/lib/features/invoices/invoice-warnings.ts` (table code → clé et repli, `:72-73`) ;
  types `frontend/src/lib/features/invoices/invoices.types.ts` (`:198-200`).
- Codes : `frontend/src/lib/features/vat-codes/` — `VatCodeDialog.svelte`, `vat-codes.rules.ts` (miroir de
  `valider_code`, garde G31), `vat-codes.types.ts` ; fixture `jeu-suisse.test-helper.ts` (trente et un codes **après
  85-6b1**, qui la met à jour).
- **Vecteurs partagés Rust–TS** : précédent `crates/kesh-core/tests/fixtures/pied-vecteurs.json`, lu côté écran par
  `document-footer.test.ts:38` ; le fichier de cette fonctionnalité,
  `crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json`, est **écrit par 85-6b1** (liste `etatsDeLUe` et cas
  `{ codes: [{ attribut }], pays, numero, attendu }`).
- Côté serveur, consommé tel quel : `GET /api/v1/vat-codes` porte `reverseCharge` ; les réponses `POST`, `PUT` et `GET`
  d'une facture portent `reverseCharge` (`null`, `true`, `false`) et `reverseChargeProposed` (proposition d'un
  brouillon, `null` pour une facture validée) ; `warnings` des `POST` et `PUT` portent les trois avertissements
  (`REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` avec `details.case` ∈ `country_unknown`, `country_not_eu`, `no_vat_number` ;
  `REVERSE_CHARGE_CODE_UNCHECKED` et `REVERSE_CHARGE_WITH_SWISS_VAT` avec `details.lines`) ; refus `400
  VALIDATION_ERROR` nommant `reverseCharge` pour un code qui n'admet pas l'attribut.

## Dérogation à la règle de splitting préventif

Sans objet : la dérogation demandée par la fiche d'origine n'a pas été retenue ; l'orchestrateur a découpé le
2026-12-16. Le couplage serveur/écran est tenu par le fichier de vecteurs communs (85-6b1, AC-5), lu ici (AC-1).

## Acceptance Criteria

*(Ancien numéro de la fiche 85-6b entre parenthèses.)*

1. **AC-1 (ancien AC-13) — La case dans le formulaire de facture** (`InvoiceForm.svelte`, à côté des conditions de
   paiement) : case « Autoliquidation par le preneur (reverse charge) ». État affiché = choix enregistré, sinon
   proposition ; la proposition se recalcule **à chaque changement** de lignes, de code ou de client par le miroir TS
   `proposerAutoliquidation` (`frontend/src/lib/features/invoices/reverse-charge.ts`, constante `ETATS_DE_L_UE`
   miroir), tenu égal au serveur par les vecteurs communs écrits en 85-6b1 (test Vitest qui les lit, chemin du
   précédent `document-footer.test.ts:38`, et qui compare la liste `etatsDeLUe` à sa constante) ; les attributs des
   codes viennent de la liste des codes déjà chargée (`reverseCharge` de `GET /vat-codes`), le pays et le numéro du
   contact choisi. Tant que l'utilisateur n'a pas touché la case, une note discrète dit « proposée d'après le code et le
   client » et la requête envoie `reverseCharge: null` ; dès qu'il la touche, la requête envoie `true` ou `false`, la
   note disparaît, et un lien « Revenir à la proposition » remet `null` (aucun état bloqué). À l'édition d'un
   brouillon, l'état vient de `reverseCharge` et `reverseChargeProposed` de la réponse. Les avertissements d'AC-8 de
   85-6b1 s'affichent par `InvoiceWarnings` (`invoice-warnings.ts` : trois codes, quatre cas avec `details.case`, textes
   à clés i18n et replis).
2. **AC-2 (ancien AC-14) — La fiche de la facture** (`invoices/[id]/+page.svelte`, bloc du pays et du numéro figés) :
   pour une facture validée, la ligne « Autoliquidation par le preneur : oui » quand la case figée est cochée (rien
   sinon, `NULL` compris) ; pour un brouillon, « oui » ou « non », suivi de « (proposée) » quand `reverseCharge` est
   `null`.
3. **AC-3 (ancien AC-15) — Le dialogue d'un code TVA** (`VatCodeDialog.svelte`) : case « Autoliquidation par le
   preneur », active seulement quand la règle d'AC-1 de 85-6b1 l'admet (miroir dans `vat-codes.rules.ts`, garde G31
   étendue : même table de cas que `valider_code`) ; la décocher d'office quand le genre, le chiffre ou la catégorie la
   rendent inadmissible ; la liste des codes la montre (pastille ou colonne « Autoliquidation », au patron des pastilles
   existantes). Type `reverseCharge: boolean` dans `vat-codes.types.ts`.
4. **AC-4 (ancien AC-16, partie [E]) — i18n quatre locales** (`kesh-i18n/locales/*/messages.ftl`, bloc `85-6b` de
   l'écran, à la suite de celui de 85-6b1) : libellés de la case, de la note de proposition, du lien de retour, de la
   ligne de fiche, de la case du dialogue des codes, textes des trois avertissements et de leurs cas. `sitesTotal` de
   `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** (non incrémenté de confiance, depuis la source, après la
   fusion de 85-6b1) ; `npm run lint-i18n-ownership` vert.
5. **AC-5 (ancien AC-18, partie écran) — Manuel FR** (`.tex` seulement, jamais de PDF) : dans
   `docs/manual/fr/chapitres/utilisateur/facturation.tex`, **à la suite du paragraphe d'autoliquidation écrit par
   85-6b1**, la description de l'écran : où se trouve la case (à côté des conditions de paiement), la note « proposée
   d'après le code et le client », le lien « Revenir à la proposition », les avertissements affichés, la ligne de la
   fiche ; dans `rapports-comptables.tex` § `sec:codes-tva`, la case « Autoliquidation par le preneur » du dialogue des
   codes et la pastille de la liste. Contrôle par `pdftotext` aplati **à la release** seulement (PDF non commités).
6. **AC-6 (ancien AC-20) — Captures** (PNG, hors dépôt, `kesh-gate-logs/epic-tva/epic-85/e856b/`) : formulaire, case
   proposée cochée (code dédié, client allemand avec numéro) ; case décochée par l'utilisateur avec l'avertissement
   `REVERSE_CHARGE_CODE_UNCHECKED` ; case cochée pour un client suisse avec `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` ;
   fiche validée (« Autoliquidation par le preneur : oui ») ; dialogue d'un code avec la case active, puis inactive
   (code imposable) ; page du PDF rendu avec la mention, en français et en allemand ; avoir avec la mention. *(Les
   deux dernières captures montrent le rendu de 85-6b1 ; elles se prennent ici, une fois l'écran disponible.)* Charte
   d'interface : les écrans se vérifient contre elle (étape 0).
7. **AC-7 (ancien AC-21, partie [E]) — Tests d'abord, mutation prescrite.**
   - Vitest : miroir et vecteurs (liste de l'UE et cas) ; formulaire (proposition, choix, retour à la proposition,
     charge utile `null` / `true` / `false`) ; fiche ; dialogue des codes (miroir de la règle, garde G31 étendue) ;
     avertissements (trois codes, quatre cas).
   - E2E (Playwright, `fr_CH`) : créer un brouillon au code `PSETRUE` pour un client allemand avec numéro → case
     cochée « proposée » ; valider → fiche « oui », `GET` rend `reverseCharge: true` ; décocher sur un second
     brouillon → avertissement affiché.
   - **Mutation** : (M9) miroir TS divergent (liste de l'UE ou règle) → Vitest des vecteurs rouge. *(Numéro de la fiche
     d'origine ; les mutations M1 à M8, M10 et M11, celles du serveur, sont à 85-6b1.)*

## Tâches

- [ ] T0 — **Étape 0** : lire la charte d'interface (`git show origin/main:_bmad-output/planning-artifacts/charte-interface.md`
  et `charte-interface-ecarts.md`) pour AC-1 à AC-3 ; relire au code la tête de la branche d'epic après la fusion de
  85-6b1 (réponses des factures, avertissements, `GET /vat-codes`, format du fichier de vecteurs) et les écrire au Dev
  Agent Record.
- [ ] T1 — Tests d'abord (AC-7) ; lecture des vecteurs communs.
- [ ] T7 — Écran : miroir TS (`reverse-charge.ts`), formulaire, fiche, dialogue et liste des codes, avertissements, i18n
  de l'écran, `sitesTotal`.
- [ ] T6b — Manuel de l'écran (`facturation.tex`, `rapports-comptables.tex`).
- [ ] T8 — Gates par les scripts de l'epic : `front.sh` ; `e2e.sh` ciblé au dernier commit de code ; captures (AC-6) ;
  notes de version.

## Dépendances

- **85-6b1** (bloquante) : API des codes et des factures (`reverseCharge`, `reverseChargeProposed`), avertissements,
  fichier `autoliquidation-vecteurs.json`, fixture à trente et un codes, texte de la mention au PDF. Si 85-6b1 change
  l'une de ces formes avant sa fusion, 85-6b2 reprend la sienne à l'étape 0 (T0) ; 85-6b2 se développe **après** la
  fusion de 85-6b1.
- **85-4b** : `InvoiceForm.svelte`, `InvoiceWarnings` et `invoice-warnings.ts` (table code/cas → clé), affichage du
  pays et du numéro figés sur la fiche ; `VatCodeSelect` alimenté par `GET /vat-codes`.
- **85-7a / 85-7b** : fixture `jeu-suisse.test-helper.ts` et garde G31 de `vat-codes.rules.ts`.
- **85-8** (solde) : assemble les notes de version (ci-dessous).

## Dev Notes

- **Générique** : aucun nom de code en dur dans l'écran — l'attribut `reverseCharge` du code, reçu de l'API, décide ;
  `PSETRUE` n'apparaît que dans les tests et les captures. La liste de l'UE n'est écrite qu'ici (TS) et en Rust
  (85-6b1), tenues égales par les vecteurs.
- **Un appariement propose, il ne crée jamais** : la case est **proposée** et visible (note « proposée ») ; l'utilisateur
  décide dans les deux sens, et peut revenir à la proposition.
- **Le gel tient** : l'écran n'écrit aucune écriture ; la case n'est qu'un champ de la facture, que le serveur fige à la
  validation (85-6b1, AC-7).
- **RBAC** : aucune route neuve ; l'écriture des codes TVA reste réservée à l'Administrateur. **Multi-société** : rien
  de neuf côté écran.
- **Modules** : frontend, catalogues i18n, documentation.
- **Gates** : par les scripts de `kesh-gate-logs/epic-tva/epic-85/` uniquement ; E2E au dernier commit de code.
- **Recoupements** : Epic 70 du mainteneur (`InvoiceForm.svelte`) et Epic 101 (101-4, dialogues de la fiche d'une
  facture) — le second arrivé résout, garder les deux intentions.

## Choix autonomes et questions produit

*(Repris de la fiche d'origine ; « commun » = écrit aussi dans 85-6b1, où le détail complet figure.)*

- **C-6b-1** (**commun**) — *Une case nullable sur la facture* : `NULL` = « suivre la proposition » au brouillon ;
  `TRUE`/`FALSE` = choix de l'utilisateur ou valeur figée. Pour l'écran : la requête envoie `null` tant que la case n'est
  pas touchée, `true` ou `false` ensuite.
- **C-6b-6** (**commun**) — *La dévalidation garde la case* : la facture redevient un brouillon qui porte, comme choix,
  la valeur imprimée ; une valeur venue d'une proposition devient un choix, et le lien « Revenir à la proposition » la
  remet à `NULL` ; les avertissements signalent une incohérence si le client ou les lignes changent.
- **C-6b-8** (**commun**) — *Troisième avertissement, `REVERSE_CHARGE_WITH_SWISS_VAT`* : défini par 85-6b1 ; l'écran en
  porte les textes (quatre locales) et l'entrée de la table de `invoice-warnings.ts`.
- **C-6b-10** — *Miroir TS de la proposition, tenu par des vecteurs communs* (précédent 85-3, `pied-vecteurs.json`) :
  la case se met à jour pendant la saisie, avant tout enregistrement ; le serveur reste la source à la validation. Le
  fichier de vecteurs est écrit par 85-6b1 ; le Vitest d'ici le lit et compare aussi la liste de l'UE.
- **Q-6b-2** (**commun**) — *Territoires exclus du territoire TVA de l'UE* (Canaries, DOM…) : la proposition se fonde sur
  le pays ; le manuel liste les territoires et dit de décocher ; aucune détection par adresse.
- **C-6b2-1** — *Partage des tâches du manuel* (choix du découpage) : voir C-6b1-1 de 85-6b1 ; la description de l'écran
  est ici, la règle et les textes là-bas. Réversible (une phrase déplacée).
- **C-6b2-2** — *Captures du rendu PDF prises ici* : elles ne dépendent que du rendu de 85-6b1 mais s'obtiennent par
  l'écran ; elles font donc partie de la recette de cette fiche.

## Notes de version

- Une case « Autoliquidation par le preneur » sur la facture, à côté des conditions de paiement : Kesh la propose
  cochée (« proposée d'après le code et le client ») quand une ligne porte le code des services à un assujetti de l'UE
  et que le client est dans l'Union européenne avec un numéro TVA ; vous la cochez ou la décochez, et « Revenir à la
  proposition » rétablit la proposition. La fiche de la facture dit si elle est cochée. Trois avertissements, non
  bloquants, s'affichent : case cochée pour un client hors de l'UE ou sans numéro, case décochée malgré le code, case
  cochée sur une ligne à TVA suisse.
- Le dialogue d'un code TVA porte la case « Autoliquidation par le preneur », active seulement pour un code de vente
  sans taux aux chiffres 220 ou 221.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-16 — Fiche issue du **découpage** de 85-6b (créée le 2026-12-16, agent de fiche) en 85-6b1 et 85-6b2 sur
  décision de l'orchestrateur (règle de splitting préventif). AC [E] de la fiche d'origine renumérotés (ancien numéro
  entre parenthèses), AC-16, AC-18 et AC-21 partagés avec 85-6b1. Aucune règle ni aucun critère ajouté ou retiré.
  Statut `drafted`.
