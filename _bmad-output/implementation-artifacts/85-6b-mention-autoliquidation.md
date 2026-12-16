# Story 85-6b : Mention d'autoliquidation — code dédié et case par facture

Status: drafted

Epic 85 « Les documents codés » (TVA-5). Story ajoutée le 2026-12-16 (décision du décideur TVA : options (a) **et**
(b) de la recherche du coordinateur sur l'autoliquidation, `recherche-autoliquidation.md`, dossier de travail de
l'epic, hors dépôt). **Seconde migration de l'epic** (non breaking, après `20261214000001`). Dépend de **85-6**, qui a
retiré le déclenchement automatique de la mention (revue de code P1 de 85-6, M-2) et renvoyé Q-6-1 à cette recherche.

## Story

En tant que **comptable d'une société suisse qui facture des services à des entreprises de l'Union européenne**,
je veux **que Kesh me propose, facture par facture, la mention « autoliquidation par le preneur » quand une ligne porte
le code des services à un assujetti de l'UE et que le client est dans l'UE avec un numéro TVA, que je puisse cocher ou
décocher cette case dans les deux sens, et que la facture et ses avoirs l'impriment dans leur langue si et seulement
si elle est cochée**,
afin que **la facture remise au client respecte le droit de facturation de son État (art. 226 point 11 bis de la
directive 2006/112/CE) sans que Kesh affirme une autoliquidation que je n'ai pas confirmée, ni que je l'écrive à la
main**.

## Contexte

### Le droit, en bref (recherche du coordinateur, § 0, § 6, § 7, § 8)

- Le droit suisse **n'exige aucune mention** ; il interdit seulement de faire figurer la TVA suisse (art. 27 al. 2
  LTVA). L'obligation vient de l'État où la prestation est imposable, et elle **s'applique à un fournisseur suisse**
  (art. 219 bis de la directive ; § 13b Abs. 2 Nr. 1 et § 14a Abs. 5 UStG). Elle vaut pour un fournisseur établi hors
  de l'UE **qu'il soit ou non inscrit au registre suisse** : la directive vise tout assujetti au sens de son art. 9.
- **Un seul cas se déduit sûrement** : un **service** (biens immatériels et logiciels compris) relevant de la règle
  générale (art. 44), à un client **assujetti établi dans l'UE** → autoliquidation **obligatoire** (art. 196) et
  mention (art. 226 point 11 bis). Tous les autres cas (vente DDP au chiffre 220 vers la France ou l'Italie, montage,
  biens déjà dans l'UE, services liés à un immeuble ou à une manifestation…) dépendent d'une **option nationale**
  (art. 194) : ils restent **un choix de l'utilisateur**.
- Le chiffre 221 réunit au moins cinq familles, dont une seule appelle à coup sûr la mention ; la vente DDP, au
  chiffre 220, peut l'appeler aussi. D'où la décision : **(a)** un code dédié porte un **attribut** « autoliquidation
  par le preneur », seul à **proposer** la case ; **(b)** une **case par facture**, proposée, modifiable dans les deux
  sens, **figée à la validation**.
- Textes de la mention (art. 226 point 11 bis, versions officielles relevées par la recherche, § 8) : français
  « Autoliquidation », allemand « Steuerschuldnerschaft des Leistungsempfängers », italien « inversione contabile »,
  anglais « Reverse charge ». La mention dans la langue de la facture suffit (art. 248 bis).
- Horizon (note de TVA internationale § 1.3, hors périmètre) : à partir du 1.7.2028, le nouvel art. 194 rend
  l'autoliquidation obligatoire chaque fois qu'un fournisseur non identifié dans l'État y livre à un client identifié,
  **biens compris**. La case couvre ces cas à la main ; étendre la proposition sera une autre story (Q-6b-4).

### Ce que le code est, lu pour cette fiche (worktree de l'epic, branche `story/85-6-factures-avoirs-imprimes` pour 85-6)

- **Codes TVA** : table `vat_codes` (`20261203000001_vat_codes.sql`, l. 39-78 : `kind`, `form_box`, `rate_category`,
  méthodes, part déductible ; les règles de `form_box` et `rate_category` vivent dans `kesh-core`, non en base —
  commentaire l. 19-21). Entité `VatCode` (`crates/kesh-db/src/entities/vat_code.rs:28`), champs à écrire
  `VatCodeFields` (`:97`). Règle `valider_code` (`crates/kesh-core/src/accounting/vat_codes.rs:332`), refus
  `VatCodeRuleError` (`:249`) dont chaque variante nomme son champ (`champ()`, `:287`) ; `VatCodeRules` (`:233`,
  sept constructions dans le dépôt : `grep -rn "VatCodeRules {" crates` — `vat_codes.rs` de `kesh-core` et de
  `kesh-api`, `tests/textes_coherents.rs`). Le jeu suisse `JEU_SUISSE` (`:453`, **trente** codes depuis `SANSIP`,
  test `jeu_suisse_trente_codes_valides_et_uniques`, `:1159-1160`), constructeur `const fn c(…)` (`:421`).
  Installation : `install_swiss_set_in_tx` (`crates/kesh-db/src/repositories/vat_codes.rs:573`), qui **ajoute les
  codes absents** et ne modifie aucun code existant ; appelée par la mise en place (`onboarding.rs:1209`), la
  démonstration (`kesh-seed/src/lib.rs:435`) et `POST /api/v1/vat-codes/swiss-set` (`routes/vat_codes.rs:987`).
  Précédent : `SANSIP` (85-7a, registre C-0-17) entré au jeu **sans migration**, reconnu par ses attributs
  (`est_sans_impot_prealable`, `vat_lines_documents.rs:315`), jamais par son nom.
- **API des codes** : `VatCodeBody` (`routes/vat_codes.rs:196`), `VatCodeResponse` (`:122`, `build` `:152`), analyse
  `analyser` (`:272`, refus de règle levé au `POST`, différé au `PUT` — `Regles`, `:259`), désactivation seule
  `ne_fait_que_desactiver` (`:408`), instantané d'audit `snapshot` (`:499`). Export CSV `serialize_vat_codes_csv`
  (`crates/kesh-api/src/exports/csv_tables.rs:1031`).
- **Code lu par les documents** : `CodeLu` (`crates/kesh-core/src/accounting/vat_lines.rs:125`), construit par
  `vat_lines::code_lu` (`crates/kesh-db/src/repositories/vat_lines.rs:54`) — seule conversion `VatCode → CodeLu`.
- **Factures** : colonnes de `Invoice` dans **une seule liste**, la macro `invoice_columns!`
  (`crates/kesh-db/src/repositories/invoices.rs:91-99`) ; `NewInvoice` (`entities/invoice.rs:160`), `InvoiceUpdate`
  (`:193`) ; comparateur no-op `is_no_op_change` (`invoices.rs:1357`) ; instantané d'audit `invoice_snapshot_json`
  (`:114`, `supplyCountry`, `customerVatNumber` l. 163-164). **Gel à la validation** (85-4a, AC-12) : dans
  `validate_invoice`, le contact est relu dans la transaction (`SELECT name, address_country, vat_number FROM
  contacts`, `invoices.rs:2933-2953`), puis un **seul** `UPDATE` pose statut, numéro, écriture, arrondi,
  `supply_country` et `customer_vat_number` (`:3090-3103`) ; avertissements des valeurs figées
  `avertissements_pays_figes` (`:3065-3080`). **Dévalidation** : un seul `UPDATE` qui remet à `NULL` les colonnes
  figées (`:2014-2018`) ; refusée si la facture a un règlement ou un **avoir** (`invoices.rs`, `unvalidate`, étapes
  (1) et (2), l. ~1906-1935) — une facture créditée ne change donc plus.
- **Brouillon** : routes `create_invoice` (`crates/kesh-api/src/routes/invoices.rs:989`), `update_invoice`
  (`:1123`), `get_invoice` (`:965`, par le service partagé `services::factures::detail`) ; requêtes
  `CreateInvoiceRequest` (`:138`), `UpdateInvoiceRequest` (`:155`) ; réponse `InvoiceResponse` (`:324`,
  `supplyCountry`/`customerVatNumber` `:376-377`, `warnings` `:381`, `with_write_result` `:430`) ; préparation des
  lignes `preparer_brouillon` (`crates/kesh-db/src/repositories/sale_documents_vat.rs:247`), qui reçoit le client du
  moment (`ClientDuDocument { pays, numero_tva }`, `:219` ; route `preparer_les_lignes`, `invoices.rs:1103`) et rend
  `BrouillonPrepare { lignes, sources, avertissements }` (`:227`). Avertissements JSON `{ code, line?, details }`
  (précédent : `avertissement_pays`, `:149`).
- **Territoire** : `TERRITOIRE_SUISSE` (`crates/kesh-core/src/accounting/vat_lines_documents.rs:262`) ; constantes
  de chiffre `CHIFFRE_EXONEREES`, `CHIFFRE_A_L_ETRANGER` (`vat_form.rs`, lues par `avertissement_pays`, `:288-310`).
- **Rendu (85-6, branche en remédiation)** : `crates/kesh-core/src/accounting/mentions_tva.rs` — `MentionTva`
  (`Autoliquidation` déclarée entre `ALetranger` et `ProcedureDeDeclaration`, **jamais déclenchée** depuis la revue
  P1 M-2), `ETATS_DE_L_UE` (vingt-sept codes ISO alpha-2, `GR` non `EL`, datée au 2026-12-10), `CodeDeMention {
  genre, chiffre }`, `mentions_du_document(codes, assujetti)` ; test `l_autoliquidation_n_est_jamais_declenchee`.
  Assemblage : `crates/kesh-api/src/routes/invoice_pdf_service.rs` — `code_de_mention` (`:84`), `codes_de_mention`
  (`:94`), `TvaDuDocument::lire(pool, company_id, date, codes, pays, numero_client)` (`:136`),
  `mentions_du_controle(codes)` (`:166`), `controler_la_capacite_du_pdf(lignes, regle, arrondi, mentions,
  conditions, bundle)` (`:236`) ; rendu de la facture et du rappel (`:454`), de l'avoir
  (`routes/credit_notes.rs:389`, pays et numéro **de la facture d'origine**), contrôle de la validation
  (`routes/invoices.rs:1245-1262`). Dessin `lignes_de_mentions` (`crates/kesh-qrbill/src/pdf.rs:1388`, mentions en
  7,5 pt, pas de 3,5 mm, C-6-22). Texte au catalogue `invoice-pdf-mention-reverse-charge`
  (`kesh-i18n/locales/*/messages.ftl`, fr l. 940 : « Autoliquidation par le destinataire (reverse charge) ») et
  `I18N_KEYS` (`kesh-qrbill/src/types.rs:369`). Manuel : paragraphe « Autoliquidation » (`facturation.tex:706`,
  repère `% R480`) qui dit de l'écrire par une ligne de commentaire en attendant.
- **Sauvegarde** : absences admises `AbsenceAdmise { absence: Absence::Colonne(…), migration }`
  (`crates/kesh-db/src/backup.rs:303-373`, précédent 85-2) ; registre de rejeu `POST_RESTORE_BACKFILLS` /
  `EXEMPT_MIGRATIONS` (`post_restore.rs`, P7 : seulement pour une migration qui écrit des données).
- **Exports** : `serialize_invoices_csv` (`csv_tables.rs`, colonnes 85-2 « en fin de ligne », l. 641-644 et
  676-679 ; en-tête de test l. 2671-2672) ; `serialize_vat_codes_csv` (`:1031-1080`).
- **Écran** : `frontend/src/lib/components/invoices/InvoiceForm.svelte` (1817 lignes ; conditions de paiement et
  projet `:220-222`, `:1314-1340`, charge utile `:1113-1114`) ; fiche `frontend/src/routes/(app)/invoices/[id]/
  +page.svelte` (pays et numéro TVA figés `:1727-1742`, `InvoiceWarnings` `:1747`) ; avertissements
  `frontend/src/lib/features/invoices/invoice-warnings.ts` (table code → clé et repli, `:72-73`) ;
  `invoices.types.ts` (`:198-200`) ; codes : `frontend/src/lib/features/vat-codes/` (`VatCodeDialog.svelte`,
  `vat-codes.rules.ts` miroir de `valider_code`, garde G31 ; `vat-codes.types.ts` ; fixture
  `jeu-suisse.test-helper.ts`, trente codes). Vecteurs partagés Rust–TS : précédent
  `crates/kesh-core/tests/fixtures/pied-vecteurs.json` (lu par `pied_tests.rs:474` et `document-footer.test.ts:38`).

## Dérogation à la règle de splitting préventif

**Constat** : la story touche plus de cinq modules — `kesh-core` (codes, mentions), `kesh-db` (migration, entités,
dépôts, sauvegarde), `kesh-api` (routes des factures et des codes, assemblage du PDF, avoir, exports), `kesh-i18n`, le
frontend (formulaire et fiche de facture, dialogue des codes) et la documentation.

**Dérogation demandée, motivée** :

1. **Borne de l'epic** : l'epic compte déjà onze stories avec celle-ci (dix au kickoff, borne de `CLAUDE.md` : huit à
   dix) ; un découpage en porterait douze.
2. **Couplage** : la proposition de la case vit à deux endroits qui doivent dire la même chose (serveur pour l'API et la
   validation, écran pour la saisie), tenus égaux par **une table de vecteurs commune** (AC-6) ; les séparer en deux
   stories ferait valider un contrat d'API sans son seul consommateur visible.
3. **Taille de la partie écran** : deux cases à cocher et une ligne de fiche, sur des composants existants ; aucune
   page neuve.

**Si l'orchestrateur découpe malgré tout**, le découpage est mécanique : chaque AC porte une étiquette **[S]**
(serveur, migration, rendu) ou **[E]** (écran) ; les AC [S] forment **85-6b1 — serveur, migration et rendu**, les AC
[E] **85-6b2 — l'écran**, qui dépend de 85-6b1. Les tâches suivent la même étiquette.

## Acceptance Criteria

### (a) L'attribut du code et le code dédié

1. **AC-1 [S] — L'attribut `reverse_charge` d'un code TVA.**
   - Colonne `vat_codes.reverse_charge BOOLEAN NOT NULL DEFAULT FALSE` (migration d'AC-3) ; champ `reverse_charge:
     bool` sur `VatCode`, `VatCodeFields`, `VatCodeRules`, `CodeDuJeu` et `CodeLu` (lu par `vat_lines::code_lu`, seule
     conversion), et sur `CodeDeMention` de 85-6 (`autoliquidation: bool`, lu par `code_de_mention`).
   - **Règle** (`valider_code`, `kesh-core`) : l'attribut n'est admis que sur un code de genre `sale` **sans catégorie de
     taux** dont le chiffre est **220 ou 221** (`CHIFFRE_EXONEREES`, `CHIFFRE_A_L_ETRANGER` — jamais un nom de code) :
     une vente imposable porte de la TVA suisse, ce qui contredit l'autoliquidation ; 225, 230, 280 n'ont pas de sens
     pour un client de l'UE. Refus neuf `VatCodeRuleError::ReverseChargeNotAllowed`, champ `reverseCharge`, rendu par
     l'API comme les autres refus de règle (`400 VALIDATION_ERROR` dont le message nomme `reverseCharge`), levé au
     `POST` et différé au `PUT` comme eux (une désactivation seule d'un code reste admise, `ne_fait_que_desactiver`
     compare aussi l'attribut).
   - **API** : `reverseCharge` (booléen) dans le corps de `POST` et `PUT /api/v1/vat-codes` (`false` par défaut, absent
     = `false`) et dans `VatCodeResponse` (toujours rendu). L'instantané d'audit du code porte `reverse_charge`
     (entrées existantes `vat_code.*`, aucune action neuve). L'export CSV `vat_codes` ajoute la colonne
     `reverse_charge` **en fin de ligne** (`0`/`1`, comme les autres booléens du fichier).
   - Changer l'attribut d'un code ne touche **aucune facture** : il ne sert qu'à la proposition d'un brouillon (AC-5) ;
     la case d'une facture validée est figée (AC-7).
2. **AC-2 [S] — Le code dédié du jeu suisse.** `JEU_SUISSE` reçoit `PSETRUE` (C-6b-3), **juste après `PSETR`** :
   genre `sale`, chiffre 221, sans catégorie, les trois méthodes (comme `PSETR`), `reverse_charge = true`. **C'est le
   seul code du jeu qui porte l'attribut** ; tous les autres l'ont à `false` (le constructeur `c(…)` le pose à
   `false`, un second constructeur nommé le pose à `true` : aucun appelant n'écrit le booléen à la main). Libellé et
   description aux clés `vat-code-std-psetrue` et `vat-code-std-psetrue-description`, quatre locales : français
   « Services à un assujetti de l'UE (autoliquidation) » / « Services à une entreprise assujettie dans l'Union
   européenne, lieu chez le preneur (art. 44 et 196 de la directive TVA) : propose la mention d'autoliquidation » ;
   la description de `PSETR` devient « Autres prestations fournies à l'étranger (sans mention d'autoliquidation
   proposée) » (libellé inchangé). Le jeu passe de **trente à trente et un codes** : le test du nombre, l'ordre du
   jeu, la couverture des chiffres et la fixture d'écran `jeu-suisse.test-helper.ts` suivent (valeurs `30` et
   « trente » greppées et recomptées). **Aucune migration de données** : une société existante reçoit le code en
   relançant l'installation du jeu (`POST /vat-codes/swiss-set`, écran *Codes TVA*), qui ajoute les codes absents
   (rapport `codesInstalled`) ; le manuel le dit. **Étape 0** : relever au code si une version publiée porte déjà le
   jeu (précédent C-0-17) et l'écrire au Dev Agent Record ; si une contrainte de la base refusait le code, la
   correction passe par la migration de cette story, jamais par `20261214000001` (P8). Test : exactement un code du
   jeu porte l'attribut, et il est reconnu par ses attributs (genre, chiffre, attribut), non par son nom.

### (b) La case par facture

3. **AC-3 [S] — La migration** `crates/kesh-db/migrations/20261217000001_invoice_reverse_charge.sql` (horodatage
   **libre à vérifier à l'étape 0** contre les autres worktrees et epics : `20261215000001`, `20261216000001` et
   `20261218000001` sont pris ; il doit rester **après** `20261214000001`) :
   ```sql
   ALTER TABLE vat_codes
       ADD COLUMN reverse_charge BOOLEAN NOT NULL DEFAULT FALSE
           COMMENT 'Autoliquidation par le preneur : propose la case de la facture';
   ALTER TABLE invoices
       ADD COLUMN reverse_charge BOOLEAN NULL
           COMMENT 'Case « autoliquidation par le preneur » : NULL = proposition (brouillon), sinon choix ou valeur figée';
   ```
   - En-tête au patron de `20261214000001` : (a) **non breaking** (P1, P3 : `ADD COLUMN` à défaut ou nullable, aucune
     opération de P3) → `kesh_version_min_required` inchangé, aucun bump Cargo (P2, P2-bis) ; (b) **P7 : DDL seul**,
     aucune ligne écrite, ni registre ni exemption (le détecteur de `post_restore.rs` ne la relève pas — à vérifier
     par son test) ; (c) **le SQL qui la défait** (`ALTER TABLE … DROP COLUMN reverse_charge` sur les deux tables, puis
     `DELETE FROM _sqlx_migrations WHERE version = 20261217000001`), qui perd les cases et l'attribut ; (d) fenêtre
     d'import ; (e) DDL non transactionnel. Aucune contrainte `CHECK` neuve : la règle de l'attribut vit dans
     `kesh-core` comme celles de `form_box` et `rate_category` (C-6b-4), et une facture validée avant l'epic garde
     `NULL` (aucune contrainte « validée ⇒ non nulle » ne tiendrait sur les lignes existantes).
   - **P5** : une ligne à `docs/migrations-idempotence-audit.md` (`tracked-by-sqlx`), les **deux** sites du total et
     les trois compteurs de partition **recomptés depuis le tableau** (`ls crates/kesh-db/migrations/*.sql | wc -l`,
     `grep -c '^| \`20' docs/migrations-idempotence-audit.md`). **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to"
     crates/` (85 occurrences au 2026-12-16), chaque site inspecté ; `migrations_upgrade_path.rs` relu. **P8** :
     `20261214000001` n'est pas touchée. Squash `crates/kesh-db/test-schema/` régénéré par `scripts/regen-test-schema.sh`
     (sous `place.sh`), garde `test_schema_guard.rs` verte ; `crates/kesh-db/migrations.sha384` mis à jour.
   - **Sauvegarde** : deux `AbsenceAdmise { Absence::Colonne("vat_codes", "reverse_charge") }` et
     `("invoices", "reverse_charge")`, `migration: 20261217000001`, à la suite de celles de 85-2 : une sauvegarde
     antérieure se réimporte, chaque colonne à son défaut (`FALSE`, `NULL` — une facture validée sans case, donc sans
     mention, ce qu'elle imprimait avant). Une sauvegarde postérieure restaure les deux colonnes telles quelles (copie
     par colonne). Test aller-retour : `.keshbackup` d'une facture validée cochée et d'un `PSETRUE` → import → mêmes
     valeurs, même PDF (mention présente).
4. **AC-4 [S] — Persistance.** `Invoice.reverse_charge: Option<bool>` (macro `invoice_columns!`, seule liste ;
   inventaire des constructions `Invoice { … }` hors macro au Dev Agent Record — `services/factures.rs:427`,
   `kesh-reconciliation/src/matching.rs:356`, `repositories/reconciliation.rs:1633`, `invoice_email.rs:1680`,
   `csv_tables.rs:2511` et les tests) ; `NewInvoice` et `InvoiceUpdate` portent `reverse_charge: Option<bool>`,
   écrit tel quel par `create` et `update` ; `is_no_op_change` le compare (changer **seulement** la case est une
   modification : test) ; `invoice_snapshot_json` porte `reverseCharge` (`null`, `true`, `false`). L'export CSV
   `invoices` ajoute `reverse_charge` **en fin de ligne** (vide pour `NULL`, `0`/`1` sinon ; en-tête du test
   `csv_tables.rs:2671` mis à jour).
5. **AC-5 [S] — La règle de proposition, une fonction pure unique** (`kesh-core`, module `mentions_tva` de 85-6) :
   - `proposer_autoliquidation(codes: &[CodeDeMention], pays: Option<&str>, numero_tva: Option<&str>) -> bool` :
     **vrai si et seulement si** une ligne codée porte un code à l'attribut **et** le pays est dans
     `ETATS_DE_L_UE` **et** le numéro TVA est présent et non blanc. Pays inconnu (`None`) : faux (on n'affirme que ce
     dont on est sûr). Le chiffre seul ne propose **rien** : `PSETR` (221 sans attribut) et `EXPORT` (220) ne
     proposent jamais.
   - `autoliquidation_effective(choix: Option<bool>, proposee: bool) -> bool` = `choix.unwrap_or(proposee)`.
   - La juridiction du code n'entre pas dans la règle (comme `mention_du_chiffre`, 85-6 AC-7).
   - **Vecteurs communs** `crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json` : la liste `etatsDeLUe` (que
     le test Rust compare à `ETATS_DE_L_UE` et le test Vitest à sa constante, AC-13) et les cas `{ codes: [{ attribut
     }], pays, numero, attendu }` — au moins : code dédié + `DE` + numéro → vrai ; `GR` + numéro `EL…` → vrai ; `PSETR`
     seul + `DE` + numéro → faux ; code dédié + `CH`, `LI`, `GB`, `US`, `null` → faux ; code dédié + `DE` sans numéro
     ou numéro blanc → faux ; ligne sans code → faux ; deux lignes dont une au code dédié → vrai.
6. **AC-6 [S] — Le brouillon, par l'API.**
   - Requêtes `POST /api/v1/invoices` et `PUT /api/v1/invoices/{id}` : champ facultatif `reverseCharge` (`true`,
     `false` ou `null` ; **absent = `null`**, « suivre la proposition »). Le `PUT` est un remplacement complet, comme
     pour les autres champs : un client qui omet le champ remet la case à la proposition (écrit à
     `docs/api-external.md`, C-6b-7).
   - Réponses `POST`, `PUT` et `GET` d'une facture : `reverseCharge` (la valeur enregistrée : `null`, `true`, `false`)
     et `reverseChargeProposed` — pour un **brouillon**, la proposition calculée par `proposer_autoliquidation` sur
     les codes des lignes et le **contact du moment** (`address_country`, `vat_number`, comme l'avertissement pays de
     85-4a) ; pour une facture validée, `null` (rien ne se propose plus). La proposition se calcule par **une seule
     fonction** de `sale_documents_vat` (`kesh-db`), appelée par `preparer_brouillon` (POST, PUT : codes tels
     qu'ils seront écrits, proposition comprise) et par `get_invoice` pour un brouillon (lecture des codes des lignes
     en une requête scopée par société, `find_by_ids_for_company`) ; le service partagé `services::factures::detail`
     (MCP) n'est pas modifié.
   - Avertissements du brouillon (AC-8) ajoutés à `warnings` des réponses `POST` et `PUT`, calculés sur la case
     **effective** (choix, sinon proposition).
7. **AC-7 [S] — La validation fige la case.** Dans `validate_invoice`, après la relecture du contact dans la
   transaction (`invoices.rs:2933`) : la proposition se calcule sur les codes des lignes et les **valeurs que la
   validation fige** (`supply_country`, `customer_vat_number`) ; la case effective (`autoliquidation_effective(
   invoice_before.reverse_charge, proposee)`) s'écrit **dans le même `UPDATE`** que le pays et le numéro (aucun second
   `UPDATE`). Une facture validée a donc toujours `reverse_charge` non nul ; une facture validée **avant** cette story
   garde `NULL`, lu comme `false` partout. Les avertissements d'AC-8 sont rendus sur ces valeurs figées, à côté de
   ceux de `avertissements_pays_figes`. **Dévalidation** : la case **reste** telle que la facture l'a portée (elle
   devient le choix du brouillon ; C-6b-6) — l'`UPDATE` unique de `unvalidate` ne la touche pas ; test. Aucun autre
   chemin n'écrit la colonne (inventaire, AC-17).
8. **AC-8 [S] — Avertissements, jamais un refus** (« signaler, jamais bloquer ») ; objets `{ code, details }` du
   mécanisme de 85-4a, sans chiffre ni nom de code en dur :
   - `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` — case effective cochée alors que le client n'est pas un assujetti de l'UE
     connu : `details.case` = `country_unknown` (pays absent), `country_not_eu` (pays hors `ETATS_DE_L_UE`, Suisse
     comprise), `no_vat_number` (pays de l'UE, numéro absent ou blanc) ; un seul cas rendu, dans cet ordre ;
   - `REVERSE_CHARGE_CODE_UNCHECKED` — une ligne porte un code à l'attribut et la case effective est décochée ;
     `details.lines` = positions (base 1) des lignes concernées ;
   - `REVERSE_CHARGE_WITH_SWISS_VAT` — case effective cochée et une ligne chiffrée porte un taux de TVA suisse > 0
     (C-6b-8, recommandé par la recherche, § 7) ; `details.lines`.
   Rendus au brouillon (`POST`, `PUT`, sur le contact du moment) et à la validation (valeurs figées), jamais au `GET`
   (patron de `warnings`, absent du `GET`). Une fonction pure de `kesh-core` les calcule (une liste typée, convertie
   en JSON par `sale_documents_vat`). La validation ne refuse **rien** de neuf.
9. **AC-9 [S] — L'avoir hérite de la case de sa facture.** Aucune colonne sur `credit_notes` (C-6b-5) : l'avoir lit
   la case **sur la facture d'origine** (validée, donc figée ; une facture créditée ne se dévalide plus, `unvalidate`
   étape (2)), comme il y lit déjà le pays et le numéro (85-6 AC-9, AC-10). `create_credit_note` n'est pas modifiée.
   Test : avoir d'une facture cochée → mention ; décochée → aucune ; facture validée avant la story (`NULL`) → aucune.

### Le rendu

10. **AC-10 [S] — La mention s'imprime si et seulement si la case est cochée.** `TvaDuDocument::lire` (85-6) reçoit
    la case figée (`autoliquidation: bool` = `invoice.reverse_charge == Some(true)`) ; `mentions_du_document` reçoit
    ce booléen et ajoute `MentionTva::Autoliquidation` **quand il est vrai**, à sa place dans l'ordre d'impression
    (après la mention 221 si elle est présente), **quels que soient les codes des lignes** (une vente DDP au chiffre
    220 peut la porter) **et quel que soit l'assujettissement suisse à la date** (C-6b-2 : l'obligation vient du droit
    de l'État du client et vaut pour un fournisseur non inscrit en Suisse ; les mentions des chiffres suisses, elles,
    restent soumises à l'assujettissement, 85-6 AC-8). Facture et rappel : la case de la facture ; avoir : celle de
    la facture d'origine (AC-9) ; spécimen de l'e-mail d'essai : aucune. Un **PDF figé** n'est jamais réécrit
    (`get_or_freeze`) : une facture validée et figée avant cette story garde son document. Le test
    `l_autoliquidation_n_est_jamais_declenchee` de 85-6 est **remplacé** par les tests de cette règle (la mention
    n'est jamais déclenchée **par un code ni un chiffre** : `mention_du_chiffre` ne la rend toujours pas ; seule la
    case la déclenche).
11. **AC-11 [S] — Le texte de la mention**, clé existante `invoice-pdf-mention-reverse-charge` (aucune clé neuve,
    `I18N_KEYS` inchangé), réécrite aux **textes normalisés** de l'art. 226 point 11 bis (recherche, § 8) : fr
    « Autoliquidation », de « Steuerschuldnerschaft des Leistungsempfängers », it « inversione contabile », en
    « Reverse charge » — **sans** référence légale ajoutée (C-6b-9) et sans « à confirmer » (Q-6-1 close par cette
    story). Langue : celle du document (85-6 AC-12). Test : les quatre textes ne portent que des caractères WinAnsi
    (garde de 85-6) et tiennent sur une ligne en 7,5 pt sur toute la largeur (`lignes_de_mentions` rend une ligne).
12. **AC-12 [S] — Capacité : « contrôle accepté ⇒ rendu accepté » tient.** Le contrôle de la validation
    (`routes/invoices.rs:1245`) réserve la ligne de la mention **avec prudence** (C-6-11) : quand le brouillon porte
    `reverse_charge = Some(true)`, **ou** `None` et qu'une ligne porte un code à l'attribut (la proposition peut
    devenir vraie si le contact change avant la transaction : course de 85-6 L-6), quel que soit le client du
    moment ; `Some(false)` ne réserve rien. Fonction `mentions_du_controle(codes, reserver_autoliquidation)` (85-6,
    signature étendue). Tests à la place exacte : brouillon coché, une ligne de plus que la place → refusé
    (`INVOICE_LINES_DO_NOT_FIT_PDF`) ; à la place → accepté et rendu sans `TooManyLines` ; brouillon `None` au code
    dédié d'un client suisse → la ligne est réservée (prudence) et le rendu, sans mention, tient.

### L'écran

13. **AC-13 [E] — La case dans le formulaire de facture** (`InvoiceForm.svelte`, à côté des conditions de paiement) :
    case « Autoliquidation par le preneur (reverse charge) ». État affiché = choix enregistré, sinon proposition ;
    la proposition se recalcule **à chaque changement** de lignes, de code ou de client par le miroir TS
    `proposerAutoliquidation` (`frontend/src/lib/features/invoices/reverse-charge.ts`, constante `ETATS_DE_L_UE`
    miroir), tenu égal au serveur par les vecteurs communs d'AC-5 (test Vitest qui les lit, chemin du précédent
    `document-footer.test.ts:38`) ; les attributs des codes viennent de la liste des codes déjà chargée
    (`reverseCharge` de `GET /vat-codes`), le pays et le numéro du contact choisi. Tant que l'utilisateur n'a pas
    touché la case, une note discrète dit « proposée d'après le code et le client » et la requête envoie
    `reverseCharge: null` ; dès qu'il la touche, la requête envoie `true` ou `false`, la note disparaît, et un lien
    « Revenir à la proposition » remet `null` (aucun état bloqué). À l'édition d'un brouillon, l'état vient de
    `reverseCharge` et `reverseChargeProposed` de la réponse. Les avertissements d'AC-8 s'affichent par
    `InvoiceWarnings` (`invoice-warnings.ts` : trois codes, quatre cas avec `details.case`, textes à clés i18n et
    replis).
14. **AC-14 [E] — La fiche de la facture** (`invoices/[id]/+page.svelte`, bloc du pays et du numéro figés) : pour une
    facture validée, la ligne « Autoliquidation par le preneur : oui » quand la case figée est cochée (rien sinon,
    `NULL` compris) ; pour un brouillon, « oui » ou « non », suivi de « (proposée) » quand `reverseCharge` est `null`.
15. **AC-15 [E] — Le dialogue d'un code TVA** (`VatCodeDialog.svelte`) : case « Autoliquidation par le preneur »,
    active seulement quand la règle d'AC-1 l'admet (miroir dans `vat-codes.rules.ts`, garde G31 étendue : même table
    de cas que `valider_code`) ; la décocher d'office quand le genre, le chiffre ou la catégorie la rendent
    inadmissible ; la liste des codes la montre (pastille ou colonne « Autoliquidation », au patron des pastilles
    existantes). Type `reverseCharge: boolean` dans `vat-codes.types.ts`.

### Transversal

16. **AC-16 [S][E] — i18n quatre locales** (`kesh-i18n/locales/*/messages.ftl`, un bloc `85-6b`) : libellé et
    description de `PSETRUE`, description de `PSETR` précisée, texte de la mention (AC-11), libellés de la case, de la
    note de proposition, du lien de retour, de la ligne de fiche, de la case du dialogue des codes, des trois
    avertissements et de leurs cas. `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** (non
    incrémenté de confiance) ; `npm run lint-i18n-ownership` vert.
17. **AC-17 [S] — Inventaire clos des sites qui écrivent la case ou impriment la mention** (au Dev Agent Record, état
    de chacun) :
    - écrivent `invoices.reverse_charge` : `invoices::create`, `invoices::update` (choix du brouillon),
      `validate_invoice` (gel), import d'une sauvegarde (copie par colonne) ; **ne l'écrivent pas** : `unvalidate`
      (choix C-6b-6, test), la création d'un avoir, les règlements, le solde, l'envoi, le PDF, `kesh-seed`
      (`pieges.rs:576` : `None`) ;
    - écrivent `vat_codes.reverse_charge` : `vat_codes::create_in_tx` (route `POST`, installation du jeu),
      `vat_codes::update` (route `PUT`), import d'une sauvegarde ; `install_swiss_set_in_tx` ne modifie aucun code
      existant ;
    - impriment la mention : PDF de la facture (`get_or_freeze`, `refreeze`), du rappel, de l'avoir ; **jamais** : le
      spécimen, un PDF figé existant, `mention_du_chiffre` ;
    - lisent la proposition : `preparer_brouillon`, `get_invoice` (brouillon), `validate_invoice`, le contrôle de
      capacité (prudence d'AC-12), le miroir de l'écran. Un site non résolu s'écrit comme angle mort assumé.
18. **AC-18 [S] — Manuel FR** (`.tex` seulement, jamais de PDF) :
    - `docs/manual/fr/chapitres/utilisateur/facturation.tex` : le paragraphe `% R480` (« ajoutez-la vous-même par une
      ligne de commentaire ») est **remplacé** : la case, quand Kesh la propose, quand la cocher soi-même (services
      relevant de la règle générale à un assujetti de l'UE : toujours ; vente DDP, livraison avec montage, biens déjà
      dans l'UE, services liés à un immeuble ou à une manifestation : **selon l'État du client**, options nationales
      de l'art. 194 que Kesh ne tient pas et que l'utilisateur vérifie), quand la décocher (client qui n'achète pas
      pour son entreprise, établissement du fournisseur dans l'État du client intervenant dans la prestation),
      **territoires exclus** du territoire TVA de l'UE que Kesh ne distingue pas du pays (îles Canaries, départements
      d'outre-mer, Åland, mont Athos, Livigno, Campione d'Italia, Büsingen, Heligoland ; Irlande du Nord à part), les
      textes imprimés par langue, la case figée à la validation, gardée à la dévalidation, héritée par l'avoir, la
      mention imprimée même sans inscription TVA suisse, les trois avertissements, et la réforme de 2028 (art. 194
      obligatoire) en une phrase ; le tableau des places (C-6-22) compte la ligne de la mention ;
    - `rapports-comptables.tex` § `sec:codes-tva` : le code `PSETRUE`, l'attribut et sa règle (220 ou 221, sans
      taux), l'installation du jeu qui l'ajoute à une société existante ; `PSETR` pour les autres prestations à
      l'étranger.
    Contrôle par `pdftotext` aplati **à la release** seulement (PDF non commités).
19. **AC-19 [S] — `docs/api-external.md`** : § « Les factures client codées » — `reverseCharge` (requête et réponse,
    `null` = proposition, absent au `PUT` = `null`), `reverseChargeProposed`, les trois avertissements et leurs cas ;
    § des codes TVA — `reverseCharge` et son refus ; § du PDF (85-6) — la mention suit la case ; ⚠️ changement de
    contrat signalé : la colonne `reverse_charge` en fin de ligne des exports CSV `invoices` et `vat_codes`.
20. **AC-20 [E] — Captures** (PNG, hors dépôt, `kesh-gate-logs/epic-tva/epic-85/e856b/`) : formulaire, case proposée
    cochée (code dédié, client allemand avec numéro) ; case décochée par l'utilisateur avec l'avertissement
    `REVERSE_CHARGE_CODE_UNCHECKED` ; case cochée pour un client suisse avec `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` ;
    fiche validée (« Autoliquidation par le preneur : oui ») ; dialogue d'un code avec la case active, puis inactive
    (code imposable) ; page du PDF rendu avec la mention, en français et en allemand ; avoir avec la mention.
21. **AC-21 [S][E] — Tests d'abord, mutations prescrites.**
    - `kesh-core` : vecteurs d'AC-5 ; règle d'AC-1 (table : `sale` 220 et 221 sans catégorie admis ; `sale` imposable,
      205, 225, 230, 235, 280, et tous les autres genres refusés, champ `reverseCharge`) ; jeu (AC-2) ;
      `mentions_du_document` avec et sans case, assujetti ou non (AC-10) ; avertissements (AC-8, chaque cas).
    - `kesh-db` (gate complet obligatoire : migration et dépôts) : colonnes, défauts, aller-retour de sauvegarde,
      no-op, instantané, gel à la validation (contact modifié **après** la validation : la case ne bouge pas),
      dévalidation qui garde la case.
    - `kesh-api` (intégration HTTP) : POST/PUT/GET (`reverseCharge`, `reverseChargeProposed`, avertissements) ;
      validation (case figée, avertissements) ; codes (`reverseCharge`, refus, audit) ; PDF de la facture, du rappel
      et de l'avoir (texte extrait par la voie des tests de 85-6, `texte_pdf` aplati) dans les quatre langues ; mention
      **présente** pour une case cochée sans code dédié (vente 220) et à une date non assujettie ; **absente** pour une
      case décochée malgré le code dédié ; capacité (AC-12) ; exports CSV ; multi-société (code d'une autre société
      jamais lu : la proposition ignore un identifiant étranger) ; RBAC inchangé (un rôle en lecture ne modifie ni
      la case ni l'attribut : refus existants).
    - Vitest : miroir et vecteurs ; formulaire (proposition, choix, retour à la proposition, charge utile `null` /
      `true` / `false`) ; fiche ; dialogue des codes (miroir de la règle) ; avertissements.
    - E2E (Playwright, `fr_CH`) : créer un brouillon au code `PSETRUE` pour un client allemand avec numéro → case
      cochée « proposée » ; valider → fiche « oui », `GET` rend `reverseCharge: true` ; décocher sur un second
      brouillon → avertissement affiché.
    - **Mutations** (chacune rougit un test nommé au Dev Agent Record) : (M1) proposition sur le chiffre 221 au lieu
      de l'attribut → vecteur `PSETR` rouge ; (M2) sans le contrôle du pays de l'UE → vecteurs `CH`, `GB`, `null`
      rouges ; (M3) sans le numéro → vecteur « sans numéro » rouge ; (M4) case non figée (proposition recalculée au
      rendu) → test « contact modifié après la validation » rouge ; (M5) mention déclenchée par l'attribut et non par
      la case → test « case décochée, code dédié, aucune mention » rouge ; (M6) avoir qui ne lit pas la case de sa
      facture → test de l'avoir rouge ; (M7) contrôle de capacité qui ne réserve pas la ligne pour `None` + code
      dédié → test de prudence rouge ; (M8) attribut admis sur un code imposable → test de la règle rouge ; (M9)
      miroir TS divergent (liste de l'UE ou règle) → Vitest des vecteurs rouge ; (M10) mention soumise à
      l'assujettissement → test « date non assujettie, case cochée » rouge ; (M11) `unvalidate` qui remet la case à
      `NULL` → test de dévalidation rouge.

## Tâches

- [ ] T0 [S] — **Étape 0** : relire au code la tête de la branche de 85-6 (signatures de `mentions_du_document`,
  `TvaDuDocument::lire`, `mentions_du_controle`, `controler_la_capacite_du_pdf`, texte de la clé de mention, test
  `l_autoliquidation_n_est_jamais_declenchee`) et les écrire au Dev Agent Record ; horodatage de migration libre ;
  version publiée portant le jeu suisse (AC-2) ; charte d'interface (`git show
  origin/main:_bmad-output/planning-artifacts/charte-interface.md` et `charte-interface-ecarts.md`) pour AC-13 à AC-15.
- [ ] T1 [S][E] — Tests d'abord (AC-21) ; vecteurs communs (AC-5) ; inventaire d'AC-17 et des constructions de
  `Invoice`, `VatCodeRules`, `VatCodeFields`, `CodeLu`, `CodeDeMention`.
- [ ] T2 [S] — `kesh-core` : attribut et règle (`valider_code`, `VatCodeRuleError::ReverseChargeNotAllowed`), `PSETRUE`
  au jeu, `proposer_autoliquidation`, `autoliquidation_effective`, avertissements, `mentions_du_document` étendue.
- [ ] T3 [S] — Migration, P5, P6, P8, squash, `migrations.sha384`, absences de sauvegarde (AC-3).
- [ ] T4 [S] — `kesh-db` : entités, `invoice_columns!`, create/update/no-op/instantané, gel dans `validate_invoice`,
  `unvalidate` inchangé (test), `code_lu`, dépôt des codes, fonction de proposition et avertissements dans
  `sale_documents_vat`.
- [ ] T5 [S] — `kesh-api` : requêtes et réponses des factures, `get_invoice` (proposition d'un brouillon), API des
  codes (corps, réponse, analyse, désactivation seule, instantané), PDF (facture, rappel, avoir), contrôle de capacité,
  exports CSV.
- [ ] T6 [S] — i18n (clés serveur), manuel (`facturation.tex`, `rapports-comptables.tex`), `docs/api-external.md`.
- [ ] T7 [E] — Écran : miroir TS, formulaire, fiche, dialogue et liste des codes, avertissements, i18n de l'écran,
  `sitesTotal`, captures, E2E.
- [ ] T8 — Gates par les scripts de l'epic : `nextest.sh` complet (migration : gate complet même en boucle),
  `front.sh`, `e2e.sh` ciblé au dernier commit de code ; notes de version.

## Dépendances (ce que cette fiche attend exactement de ses sœurs — à recontrôler en validation)

- **85-6** (factures et avoirs imprimés, en remédiation) : `MentionTva::Autoliquidation` déclarée et dessinée à sa
  place dans l'ordre d'impression ; `ETATS_DE_L_UE` dans `kesh-core` (`mentions_tva.rs`) ; `CodeDeMention`
  construit par `code_de_mention` seul ; `mentions_du_document(codes, assujetti)` sans déclenchement de
  l'autoliquidation ; `TvaDuDocument::lire` appelé pour la facture, le rappel et l'avoir (l'avoir avec le pays et le
  numéro de la facture d'origine) ; `mentions_du_controle` appelé par la validation avant le numéro ; clé
  `invoice-pdf-mention-reverse-charge` présente dans les quatre catalogues et dans `I18N_KEYS` ; règle « aucune
  mention à une date non assujettie » (85-6 AC-8), **que 85-6b excepte pour la seule autoliquidation** (C-6b-2) ;
  paragraphe `% R480` du manuel. Si 85-6 change l'une de ces signatures avant sa fusion, 85-6b reprend la sienne à
  l'étape 0 (T0) ; 85-6b se développe **après** la fusion de 85-6 dans la branche de l'epic.
- **85-4a** : gel de `supply_country` (pays **de l'adresse**, `address_country`) et de `customer_vat_number` dans le
  `UPDATE` unique de `validate_invoice` ; `ClientDuDocument` et `preparer_brouillon` (contact du moment) ; mécanisme
  `warnings` (POST, PUT, validation ; absent du `GET`) ; `contacts.vat_number`.
- **85-4b** : `InvoiceForm.svelte`, `InvoiceWarnings` et `invoice-warnings.ts` (table code/cas → clé), affichage du
  pays et du numéro figés sur la fiche ; `VatCodeSelect` alimenté par `GET /vat-codes` (qui portera `reverseCharge`).
- **85-2** : migration `20261214000001` **non modifiée** (P8) ; absences de sauvegarde par colonne (patron) ;
  `create_credit_note` recopie code, taux et règle de la facture (85-6b n'y ajoute rien).
- **85-5** : l'avoir codé et son PDF (85-6b ne touche pas sa création).
- **85-7a / 85-7b** : précédent `SANSIP` (entrée au jeu sans migration, reconnaissance par attributs) ; fixture
  `jeu-suisse.test-helper.ts` (trente codes → trente et un) ; garde G31 de `vat-codes.rules.ts`.
- **85-3** : rien (le pied ne change pas). **85-1** : rien.
- **85-8** (solde) : assemble les notes de version (ci-dessous) ; reçoit, s'il y en a, les LOW hors périmètre.
- Hors epic : la story 8.3 de l'Epic 88 n'est pas concernée ; l'epic des ventes externes par API pourra porter la case
  (`reverseCharge`) sur une facture importée — non traité ici (le PDF d'origine reste la pièce, plan point 7).

## Dev Notes

- **Générique** : aucun nom de code en production — l'attribut, le genre et le chiffre décident ; `PSETRUE` n'apparaît
  que dans `JEU_SUISSE` (données), le catalogue et les tests. La liste de l'UE n'existe qu'en deux endroits tenus
  égaux par les vecteurs (Rust, TS).
- **Un appariement propose, il ne crée jamais** : la case est **proposée** ; rien n'est coché sans que l'utilisateur
  le voie, et sa décision prime dans les deux sens.
- **Le gel tient** : aucune écriture comptable neuve ; la case n'a aucun effet sur l'écriture de vente (le chiffre
  221 ou 220 de la ligne la porte au décompte comme avant) ; aucun chemin ne contourne `journal_entries::create_in_tx`.
- **RBAC** : aucune route neuve. Les factures restent à leurs rôles existants ; l'écriture des codes TVA reste
  réservée à l'Administrateur (et fermée aux clés d'API, `API_KEY_ADMIN_FORBIDDEN`). **Multi-société** : codes,
  contacts et factures lus par `company_id` ; la proposition ne lit que les codes de la société de la facture.
- **Audit** : la case entre dans l'instantané de la facture (création, modification, validation, dévalidation) et
  l'attribut dans celui du code ; aucune action d'audit neuve.
- **Modules** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, frontend, documentation — voir la dérogation.
- **Gates** : par les scripts de `kesh-gate-logs/epic-tva/epic-85/` uniquement ; la migration impose le gate complet
  `nextest` même en boucle de revue (CLAUDE.md, exception `kesh-db`) ; E2E au dernier commit de code.
- **Recoupements** : Epic 70 du mainteneur (`InvoiceForm.svelte`, migration `20261202000001`) — le second arrivé
  résout ; Epic 101 (101-4, dialogues de la fiche ; 101-6, acteur d'audit des dépôts des factures ; 101-5,
  `backup.rs`) — garder les deux intentions ; epics TVA voisins (86, 87, 88, TVA-4b) — horodatages de migration
  (T0), compteurs de l'audit des migrations recomptés après fusion.

## Choix autonomes et questions produit

- **C-6b-1** — *Une case nullable sur la facture* (`invoices.reverse_charge BOOLEAN NULL`). `NULL` = « suivre la
  proposition » au brouillon ; `TRUE`/`FALSE` = choix de l'utilisateur ou valeur figée. Motif : l'API et la validation
  calculent la proposition sans dépendre de l'écran, et une facture validée d'avant l'epic garde `NULL`, lu `false`
  (ce qu'elle imprimait). Alternatives écartées : un booléen non nul posé par l'écran (un client de l'API n'aurait
  jamais de proposition) ; deux colonnes, choix et valeur figée (une colonne de plus pour un état que `NULL` dit
  déjà). Réversible avant publication seulement (P8).
- **C-6b-2** — *La mention suit la case, non l'assujettissement suisse* (AC-10). Contexte : 85-6 AC-8 n'imprime aucune
  mention à une date non assujettie, à juste titre pour les mentions des chiffres suisses (une exonération d'une TVA
  qu'on ne perçoit pas). L'autoliquidation relève du droit de l'État du client et vaut pour tout assujetti au sens de
  la directive, inscrit ou non en Suisse. Retenu : imprimée dès que la case est cochée. Alternative écartée : la
  soumettre à l'inscription suisse (une société sous le seuil facturant des services à une entreprise de l'UE perdrait
  une mention que l'État du client exige). Réversible (une condition).
- **C-6b-3** — *Nom du code dédié* : `PSETRUE` (famille de `PSETR`, suffixe « UE »), placé juste après `PSETR` dans le
  jeu. Alternatives : `PSUE`, `AUTOLIQ` (moins lisibles dans la famille). Les identifiants des codes suivants d'une
  installation **neuve** se décalent d'un cran (fixtures d'écran ajustées) ; une installation existante reçoit le code
  à la fin. Réversible avant publication du jeu.
- **C-6b-4** — *Règle de l'attribut dans `kesh-core`, sans `CHECK` en base* : même partage que `form_box` et
  `rate_category` (commentaire de `20261203000001`, l. 19-21). Admis : `sale`, sans catégorie, chiffre 220 ou 221.
- **C-6b-5** — *Aucune colonne sur l'avoir* : il lit la case de sa facture d'origine, figée et non dévalidable tant que
  l'avoir existe ; une copie serait une seconde source à tenir égale. Réversible (une colonne plus tard si un avoir
  devait s'en écarter).
- **C-6b-6** — *La dévalidation garde la case* : la facture redevient un brouillon qui porte, comme choix, la valeur
  imprimée sur le document émis ; la remettre à `NULL` perdrait un choix explicite (une vente DDP cochée à la main).
  Coût : une valeur venue d'une proposition devient un choix ; l'avertissement d'AC-8 signale une incohérence si le
  client ou les lignes changent, et le lien « Revenir à la proposition » la remet à `NULL`. Différence assumée avec
  `supply_country` et `customer_vat_number`, que la dévalidation remet à `NULL` parce qu'ils se relisent sur le contact.
- **C-6b-7** — *Au `PUT`, un `reverseCharge` absent vaut `null`* : remplacement complet, comme les autres champs du
  `PUT` ; documenté. Alternative écartée : « absent = inchangé » (deux sémantiques dans un même corps).
- **C-6b-8** — *Troisième avertissement, `REVERSE_CHARGE_WITH_SWISS_VAT`* : recommandé par la recherche (§ 7) ; une
  case cochée sur une ligne à TVA suisse est presque toujours une erreur (le client ne paierait pas une TVA facturée).
  Coût : un code et un texte de plus.
- **C-6b-9** — *Textes normalisés, sans référence légale* : « art. 196 de la directive » serait faux pour les cas de
  l'art. 194 (DDP, montage) ; la mention exigée est le seul texte. Les textes remplacent ceux de 85-6 (« … par le
  destinataire (reverse charge) »), marqués « à confirmer ». L'italien garde la forme du texte légal (« inversione
  contabile »).
- **C-6b-10** — *Miroir TS de la proposition, tenu par des vecteurs communs* (précédent 85-3, `pied-vecteurs.json`) :
  la case se met à jour pendant la saisie, avant tout enregistrement ; le serveur reste la source à la validation.
- **C-6b-11** — *Contrôle de capacité prudent* (AC-12) : réserve la ligne dès que la case peut être cochée à la
  validation (`Some(true)`, ou `None` avec un code à l'attribut), comme C-6-11 pour l'inscription rétroactive. Coût :
  une pièce à la place exacte, au code dédié, pour un client suisse, est refusée alors qu'elle tiendrait.
- **C-6b-12** — *Horodatage `20261217000001`* : `20261215000001`, `20261216000001` et `20261218000001` sont pris par
  des epics voisins ; à revérifier à l'étape 0, l'ordre se contrôle à l'intégration.
- **Q-6b-1** — *Mention à une date non assujettie* : tranchée oui si la case est cochée (C-6b-2). À signaler au
  décideur TVA dans le rapport de l'epic.
- **Q-6b-2** — *Territoires exclus du territoire TVA de l'UE* (Canaries, DOM…) : Kesh ne connaît que le pays ;
  tranchée : la proposition se fonde sur le pays, le manuel liste les territoires et dit de décocher ; aucune
  détection par adresse. Alternative reportée : un champ « territoire » du contact.
- **Q-6b-3** — *Options nationales de l'art. 194 par pays* : aucune table par pays (non fiable à maintenir, recherche
  § 6.1) ; tranchée : choix de l'utilisateur, à vérifier par lui, écrit au manuel.
- **Q-6b-4** — *Réforme de 2028 (art. 194 obligatoire, biens compris)* : hors périmètre ; tranchée : la case couvre ces
  cas à la main ; **une issue est à ouvrir** (« on trace toujours ») pour réexaminer la proposition avant le 1.7.2028.
- **Q-6-1 (de 85-6)** — *Texte et déclenchement de la mention d'autoliquidation* : **close par cette story** (textes
  d'AC-11, déclenchement par la case).

## Notes de version

- ⚠️ **Seconde migration de l'Epic 85** (`20261217000001_invoice_reverse_charge`, non breaking) : la sauvegarde
  complète d'avant la mise à jour reste exigée.
- Nouveau code TVA `PSETRUE` « Services à un assujetti de l'UE (autoliquidation) », au chiffre 221 : une société
  existante le reçoit en relançant l'installation du jeu suisse (*Codes TVA*).
- Une case « Autoliquidation par le preneur » sur chaque facture : Kesh la propose cochée quand une ligne porte ce code
  et que le client est dans l'Union européenne avec un numéro TVA ; vous pouvez la cocher ou la décocher (vente DDP,
  montage, client qui n'est pas une entreprise…). Elle est figée à la validation, gardée à la dévalidation, et l'avoir
  la reprend. Quand elle est cochée, la facture, le rappel et l'avoir imprimés portent la mention dans la langue du
  document (« Autoliquidation », « Steuerschuldnerschaft des Leistungsempfängers », « inversione contabile »,
  « Reverse charge »). Trois avertissements signalent une case cochée pour un client hors de l'UE ou sans numéro, une
  case décochée malgré le code, ou une case cochée sur une ligne à TVA suisse.
- ⚠️ Contrat de l'API : `reverseCharge` et `reverseChargeProposed` sur les factures ; `reverseCharge` sur les codes
  TVA (refus d'un code imposable) ; colonne `reverse_charge` en fin de ligne des exports CSV `invoices` et `vat_codes`.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-16 — Fiche créée (agent de fiche, mode non interactif ; recherche du coordinateur et décision du décideur
  TVA : options (a) et (b)). Contexte établi au code du worktree de l'epic et de la branche de 85-6 (lignes citées).
  Dérogation à la règle de splitting demandée, découpage [S]/[E] prêt si l'orchestrateur le préfère. Statut `drafted`.
