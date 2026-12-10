# Story 85-4a : Articles et factures client codés — serveur

Status: drafted

Epic 85 « Les documents codés » (TVA-5, story 5.2 de la conception, côté serveur). **refs #396.** Aucune migration
(colonnes de 85-2). L'écran est 85-4b, l'impression 85-6.

## Story

En tant que **comptable d'une société assujettie**,
je veux **que chaque ligne de facture porte un code TVA proposé par l'article ou le compte de produit, et que la
validation écrive des lignes d'écriture codées**,
afin que **le décompte, tiré du grand livre par l'Epic 83, compte mes factures sans recodage**.

## Contexte

- Conception § 1.3 (ordre de proposition : saisi → article → défaut du compte, équivalent pour la méthode ; contrôles),
  § 1.6 (« la validation écrit des lignes codées, une ligne de TVA par code, liée à sa base ; le taux est contrôlé à la
  date du document » ; `vat_rate` instantané recalculé depuis le code), § 9.2 (ligne TVA-5 : `VAT_CODE_REQUIRED`).
- Plan des factures : point 1 (pays figé), 2 (numéro TVA du client sur le contact, repris sur la facture), 4
  (avertissement pays et code : signaler, jamais bloquer), 10 (numéro TVA du fournisseur sur le contact), 12-14 (type
  de prix de l'article, copié sur la ligne).
- Existant : proposition pure `kesh_core::accounting::vat_lines::proposer_code` (`vat_lines.rs:247`) — son entrée
  `EntreeProposition.article` est « toujours `None` jusqu'à TVA-5 » (l. 212-214) : c'est ici qu'elle se branche ;
  wrapper `kesh-db` `repositories::vat_lines::proposer_code` (`vat_lines.rs:218`) et `proposer_code_du_defaut`
  (`:249`) ; contrôles `controler_lignes` (`kesh-core vat_lines.rs:805`, `kesh-db vat_lines.rs:131`) ; plan de codage
  d'une ligne de contrepartie `planifier_codage` (`kesh-core vat_lines.rs:989`, Epic 82 — symétrique de ce qu'écrit la
  validation). Taux à la date : `vat_rates::ensure_rates_valid` (`vat_rates.rs:261`), appelé par `validate_invoice`
  (`invoices.rs:2380`, `VatRateBasis::DocumentDate`) et par les articles (81-2).
- Écriture de vente : `generate_invoice_journal_lines` (`invoices.rs:1959`) agrège le produit par compte et la TVA par
  taux, sans attribut `vat` (`vat: None`, l. ~2010, ~2033). `validate_invoice` (`invoices.rs:2223`).
- Contacts : `country` (`CHAR(2)`, défaut `CH`), `address_country`, `ide_number` (IDE suisse) ; aucune adresse de
  livraison dans Kesh.
- Epic 70 du mainteneur (`origin/epic/70-factures-recurrentes`, D5, D6) : prix datés (`product_prices`), type de produit
  avec une TVA « exclu » proposée pour un loyer à la création d'un article. Story 89-7 (#1854) : le taux d'un article
  inactif (test `products_revenue_account_e2e.rs:561`, décision du mainteneur du 2026-12-06 — à lire avant d'écrire la
  règle de l'article).

## Acceptance Criteria

### L'article

1. **AC-1** — `POST`/`PUT /api/v1/products` acceptent `vatCodeId` (facultatif) et `priceType` (`net` ; `gross` →
   `400 PRICE_TYPE_NOT_SERVED`, registre C-0-7, jusqu'à la story 8.3 de l'Epic 88) ; un article neuf sans `priceType`
   prend `defaultProductPriceType` des réglages (AC-12). Contrôles du code : existe dans la société
   (`VAT_CODE_NOT_FOUND`), actif (`VAT_CODE_INACTIVE`), genre `sale` ou `outside` (code d'achat sur un article →
   `400 VAT_SALE_CODE_EXPECTED`, nom à confirmer au code s'il existe un symétrique), juridiction `CH` (C-0 ;
   note internationale § 5.2 : `vat_code_id` est le défaut suisse). Le code de l'article n'est **pas** jugé à une date
   (un article n'a pas de date) ; son taux (`vat_rate`, existant) devient un instantané recalculé depuis le code à la
   date du jour quand un code est posé — à concilier avec la règle de la 89-7 lue au code. `GET` rend `vatCodeId`,
   `priceType`.
2. **AC-2** — Changer le code ou le type d'un article ne touche aucune facture existante (principe 1 : la ligne
   décide). Audit : l'entrée existante de modification d'un article porte les champs neufs.

### La ligne de facture

3. **AC-3** — Les lignes de `POST`/`PUT /api/v1/invoices` acceptent `vatCodeId` et `priceType` (même refus `gross`).
   Une ligne créée depuis un article (le formulaire envoie l'article ou ses valeurs : lire au code comment la ligne se
   relie à l'article) reçoit le **type de l'article** ; une ligne libre prend `net`.
4. **AC-4** — **Proposition** à l'enregistrement d'un brouillon : une ligne chiffrée sans `vatCodeId` reçoit le code
   proposé par `proposer_code` avec `article = code de l'article` (s'il y en a un), `defaut = code par défaut du
   compte de produit de la ligne` (compte de la ligne, sinon compte par défaut de l'article, sinon des réglages — même
   repli que la validation), statut TVA et méthode **à la date de la facture**. La réponse rend, par ligne,
   `vatCodeId` et `vatCodeSource` (`entered`, `article`, `account`, `equivalence`, ou absent). Aucune proposition ne
   remplace un code saisi.
5. **AC-5** — **Taux recalculé depuis le code** : une ligne codée prend le taux de la catégorie du code à la date de
   la facture (`find_for_category_at_date`, juridiction du code) ; code sans catégorie (exportation, hors champ…) →
   taux 0. Un `vatRate` envoyé qui diffère du taux du code à la date est **remplacé**, et la réponse porte un
   avertissement `VAT_RATE_FROM_CODE` (signaler). Ligne sans code : le taux envoyé reste, contrôlé à la date comme
   aujourd'hui (81-2).
6. **AC-6** — **Contrôles à la validation**, à la date de la facture, par les contrôles de l'Epic 81 réutilisés (pas
   de seconde table de règles) : code actif, valide pour la méthode, imposable seulement sur une date assujettie
   (`VAT_CODE_NOT_REGISTERED`), genre de vente sur une ligne de produit. **`400 VAT_CODE_REQUIRED`** si la société est
   assujettie en **méthode effective** à la date et qu'une ligne chiffrée n'a pas de code après proposition
   (`details.lines: [{position}]`) ; brouillon libre (C-0-8). Ordre des refus écrit au Dev Agent Record (après les
   refus existants de forme, avant l'exercice et la numérotation : rien n'est écrit).

### L'écriture de la vente

7. **AC-7** — Année **effective, convenue, assujettie** à la date de la facture : la validation écrit
   - la créance (débit, total du pied 85-3) ;
   - une **base** au crédit par **(compte de produit, code)**, `vat_role = 'base'`, `vat_code_id`, `vat_group` = numéro
     du groupe du code dans l'écriture ;
   - une ligne de **TVA** par code au taux non nul, `vat_role = 'tax'`, même `vat_group`, montant `par_code.tva` du pied
     (85-3), sur le compte de TVA due (réglage, comme aujourd'hui — c'est le compte de la vente) ; un code d'une autre
     juridiction n'existe pas sur une facture (refus AC-1/AC-6) ;
   - l'arrondi en dernière ligne, comme aujourd'hui.
   L'écriture passe les contrôles de ligne codée de l'Epic 81 (`controler_tva_in_tx`) : la validation n'écrit jamais
   une écriture que la saisie manuelle refuserait. Une base à 0 % (exportation…) n'a pas de ligne de TVA.
8. **AC-8** — **Années non servies** (registre C-0-4) : méthode TDFN ou taux forfaitaire, ou contre-prestations
   reçues, à la date de la facture → écriture actuelle (lignes sans code), et la réponse de la validation porte
   l'avertissement `VAT_DOCUMENT_NOT_CODED` (`details: { reason: "net_tax_rate" | "flat_rate" | "received" }`) ; date
   non assujettie → écriture actuelle sans avertissement (les lignes peuvent porter un code non imposable, posé sans
   effet sur l'écriture). Les codes restent posés sur les lignes du document (pour les Epics 86 et 87).
9. **AC-9** — Gel : la validation écrit par `journal_entries::create_in_tx` ; une ligne codée datée d'une période
   déposée est refusée par le gel de l'Epic 84 (`409 VAT_PERIOD_FILED`) — test E2E.

### Le client

10. **AC-10** — `contacts.vat_number` : `POST`/`PUT /api/v1/contacts` acceptent `vatNumber` (facultatif) ; normalisé
    (majuscules, espaces et points retirés sauf la forme suisse) ; contrôle de forme **seulement** pour un numéro
    suisse (`CHE` + 9 chiffres + suffixe `TVA`/`MWST`/`IVA`, chiffre de contrôle de l'IDE par la fonction existante
    s'il y en a une) → `400 CONTACT_VAT_NUMBER_INVALID` ; libre (2 à 32 caractères alphanumériques) sinon (C-0-11).
    Audit des contacts : champ neuf.
11. **AC-11** — À la validation, `invoices.supply_country` = `address_country` du contact, sinon `country` ;
    `invoices.customer_vat_number` = `vat_number` du contact (NULL s'il n'en a pas). Figés : une modification
    ultérieure du contact ne les change pas ; la dévalidation les remet à NULL (comme les autres valeurs posées à la
    validation). Avertissement `VAT_CODE_COUNTRY_MISMATCH` (non bloquant, réponse de la validation et de
    l'enregistrement du brouillon) : (a) une ligne au code de chiffre 220 ou 221 (exportation, prestation à
    l'étranger) pour un client de pays `CH` ; (b) une ligne imposable (code à catégorie) pour un client étranger qui a
    un numéro TVA. Lus par le chiffre et la catégorie, jamais par le nom du code.

### Réglages, contrat, manuel

12. **AC-12** — `company_invoice_settings.default_product_price_type` : `GET`/`PUT` des réglages de facturation
    (`defaultProductPriceType`, Administrateur comme les autres réglages) ; `gross` refusé (C-0-7).
13. **AC-13** — `docs/api-external.md` : articles, lignes de facture, contacts, réglages, validation (lignes codées,
    refus et avertissements neufs, années non servies) ; ⚠️ en tête de la section des factures.
14. **AC-14** — Manuel FR (chapitre facturation et chapitre TVA) : code d'une ligne de facture, d'où il vient, ce que
    la validation écrit, années non servies, pays et numéro TVA figés ; les captures sont de 85-4b.
15. **AC-15** — i18n quatre locales : refus et avertissements neufs ; `sitesTotal` recompté si l'écran les consomme
    (85-4b).

### Tests prescrits (AC-16)

- Proposition : article codé l'emporte sur le compte ; compte seul ; équivalence de méthode ; code saisi jamais
  remplacé ; aucune proposition → validation refusée `VAT_CODE_REQUIRED` en effective, acceptée en non assujetti.
- Taux depuis le code : code au taux normal sur une facture de 2023 → taux de 2023 ; `vatRate` contraire remplacé avec
  avertissement.
- Écriture : facture à trois lignes (deux comptes, deux codes dont une exportation) → bases par (compte, code), une
  ligne de TVA, groupes justes ; le formulaire de l'Epic 83 calculé sur la période compte 200, 220, 303 justes (test
  d'intégration avec `calculer_formulaire`).
- Années non servies : TDFN, reçu → écriture sans code, avertissement ; non assujetti → aucune exigence.
- Gel : période déposée → `409 VAT_PERIOD_FILED`.
- Client : `supply_country` et `customer_vat_number` figés, inchangés après modification du contact, effacés à la
  dévalidation ; avertissements (a) et (b) ; `vatNumber` suisse invalide refusé, étranger libre.
- `gross` refusé sur l'article, la ligne, les réglages.
- Multi-société : code d'une autre société refusé (`VAT_CODE_NOT_FOUND`), sans fuite.
- **Mutations** : (M1) ignorer le code de l'article dans la proposition ; (M2) écrire la TVA par taux au lieu de par
  code ; (M3) ne pas refuser une ligne sans code en effective ; (M4) écrire des lignes codées en TDFN.

## Tâches

- [ ] T1 — Tests d'abord (AC-16).
- [ ] T2 — Articles (route, dépôt, contrôles), réglage du type par défaut.
- [ ] T3 — Lignes de facture : proposition, taux depuis le code, type copié.
- [ ] T4 — Validation : contrôles, écriture codée (générateur codé à côté de l'ancien, conservé pour les années non
      servies), années non servies, gel.
- [ ] T5 — Contacts (`vatNumber`), pays et numéro figés, avertissements.
- [ ] T6 — `docs/api-external.md`, manuel FR, i18n.

## Dépendances

- **85-2** : colonnes et enums. **85-3** : `pied` et `par_code` (montants de TVA par code, règle de la pièce).
- Epic 81 (proposition, contrôles, sélecteur), Epic 84 (gel `VAT_PERIOD_FILED`).
- Attendu par **85-4b** (champs et refus), **85-5** (lignes de facture codées que l'avoir hérite ; générateur codé dont
  l'avoir contre-passe la forme), **85-6** (`supply_country`, `customer_vat_number`, codes des lignes), **85-7a**
  (`vatNumber` du fournisseur).

## Inventaire des chemins qui créent ou valident une facture

À clore au développement (`grep -rn "validate_invoice\|invoices::create\b\|INSERT INTO invoice_lines"`) : création par
l'écran, par l'API, duplication, conversion (devis ?), factures récurrentes (Epic 80, à venir), import de ventes
externes (epic à venir : hors périmètre, l'interface est le champ `vatCodeId`). Chaque site passe par la même
proposition et la même validation, ou s'écrit comme angle mort.

## Dev Notes

- Modules : `kesh-core` (aucune règle neuve hors un assembleur pur des lignes codées de vente, à côté de
  `planifier_codage`), `kesh-db` (`products.rs`, `invoices.rs`, `contacts.rs`, `company_invoice_settings.rs`),
  `kesh-api` (routes `products`, `invoices`, `contacts`, `company_invoice_settings`, `errors.rs`), `kesh-i18n`,
  `docs/`. **Cinq modules** ; dérogation ci-dessous.
- Aucun nom de code en dur : chiffre (`form_box` 220, 221), genre, catégorie, juridiction.

### Dérogation à la règle de splitting

Cinq modules, mais les contacts et les réglages ne portent qu'un champ chacun, sans règle propre hors du contrôle de
forme ; les séparer en story coûterait une story au-delà de la borne de dix. Risque accepté.

## Choix autonomes et questions produit

- **C-4a-1** — Le taux d'une ligne codée est **remplacé** par celui du code à la date, avec avertissement, plutôt que
  refusé : le code décide (principe 1), le taux n'est qu'un instantané (conception § 1.6).
- **C-4a-2** — `VAT_CODE_REQUIRED` à la validation seulement (registre C-0-8).
- **C-4a-3** — Une base par (compte, code) et une TVA par code : la ventilation analytique par compte reste celle
  d'aujourd'hui ; le code ajoute une dimension.
- **C-4a-4** — `supply_country` lu sur le contact (pas d'adresse de livraison dans Kesh) ; quand une adresse de
  livraison existera, elle l'emportera (plan point 1).
- **C-4a-5** — Code d'un article : genres `sale` et `outside` seulement, juridiction `CH`.
- **Q-4a-1** — La proposition « exclu » du type *loyer* de l'Epic 70 doit-elle devenir une proposition de code ?
  Tranché : oui, par le chiffre de l'exclusion (230), à l'intégration avec l'Epic 70 si son type entre dans `main` ;
  sinon rien à faire ici (écrit au fichier d'epic, recoupements).

## Notes de version

- Les lignes de facture et les articles portent un **code TVA** ; la validation écrit des lignes codées, que le
  décompte compte directement. ⚠️ Contrat : `400 VAT_CODE_REQUIRED` à la validation d'une ligne sans code (année
  assujettie en méthode effective) ; taux d'une ligne codée recalculé depuis le code ; `priceType` (`gross` refusé
  jusqu'à la prise en charge des prix TTC) ; une ligne de TVA par code dans l'écriture.
- Les factures des années en TDFN, en taux forfaitaire ou en contre-prestations reçues ne sont pas encore codées.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
