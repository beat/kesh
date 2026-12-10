# Story 87-1a : Reçu — validation en rôles différés, côté serveur

Status: ready-for-dev

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception, story 7.1, moitié serveur).
Fiche écrite le 2026-12-10 en mode non interactif, à la tête de `epic/tva-7-recu` (`061a2389e`) ; les choix sont
écrits sous « Choix autonomes et questions produit » (C-1a-k, Q-1a-k), à reporter au registre par l'orchestrateur.
Story déjà découpée au kickoff : l'écran est 87-1b, le transfert au règlement 87-2a et 87-2b. **Elle ne se
développe qu'après la reprise de l'Epic 85** (C-0-1) : les lignes codées des documents n'existent pas encore sur la
branche ; ce qu'elle en attend est écrit comme interface (§ Dépendances) et se recontrôle à l'étape 0.*

## Story

En tant que **Comptable ou Administrateur** d'une société assujettie qui décompte selon les **contre-prestations
reçues** (art. 39 al. 2 LTVA, autorisation de l'AFC),
je veux que **la validation d'une facture client, d'un avoir et d'une facture fournisseur datés d'une telle année
écrive la base et la TVA en rôles différés, la TVA sur le compte de TVA différée**,
afin que **le grand livre reste la seule source du décompte** : la TVA d'une pièce ouverte reste hors du formulaire,
et ce sont les règlements (87-2a, 87-2b) qui la feront naître, au prorata, dans la période du paiement.

## Contexte

- **Conception § 1.5** : en reçu, « à la validation d'une facture datée d'une année en mode reçu, la base et la TVA
  s'écrivent en rôles **différés**, la TVA sur le compte différé. Le formulaire ne compte jamais les rôles
  différés » ; une écriture de caisse ou de banque reste en rôles ordinaires (principe 4 du fichier d'epic). § 9.2 :
  ⚠️ en mode reçu, l'écriture d'une facture validée change. § 11 risque 6 : les chemins de règlement (87-2a/2b).
- **Registre de l'epic** : **C-0-3** (choix du compte différé, refus `VAT_DEFERRED_ACCOUNT_MISSING` et
  `VAT_DEFERRED_ACCOUNT_AMBIGUOUS`), **C-0-6** (mode lu à la date de la pièce), C-0-2 (aucune migration : rôles et
  colonnes déclarés par l'Epic 81), Q-0-2 (pas de colonne de désignation).
- **Ce qui existe sur la branche** (lu au code, worktree `e87-epic`) :
  - les quatre rôles de ligne `VatLineRole` (`crates/kesh-core/src/accounting/vat_lines.rs:46-82`,
    `is_tax()` `:75`, `is_deferred()` `:80`) et les rôles de compte `VatPayableDeferred`,
    `VatRecoverableDeferred`, non singletons (`crates/kesh-core/src/chart_of_accounts/mod.rs:95-98`, `:174`,
    `is_vat_account()` `:190-200`) ; la colonne `accounts.role` est libre de plusieurs comptes par rôle différé ;
  - le réglage de l'année `ReglageAnnee.consideration` (`crates/kesh-core/src/accounting/vat_settings.rs:326-330`,
    `VatConsideration` `:166-175`), lu à une date par `vat_settings::status_at_on`
    (`crates/kesh-db/src/repositories/vat_settings.rs:107`) qui rend `StatutTva::Assujetti { reglage, .. }`
    (`vat_settings.rs:552` côté core) ;
  - **les contrôles de fond de l'Epic 81 (81-4b)** — `kesh_core::accounting::vat_lines::refus_de_ligne`
    (`vat_lines.rs:517`) : au **rang 6**, une ligne `is_tax()` d'un code `CH` n'est admise **que** sur `VatPayable`
    ou `VatRecoverable` (`vat_lines.rs:~560-585`, commentaire « les comptes différés restant à TVA-7 : rang 6 ») ;
    **aujourd'hui, une ligne `tax_deferred` sur un compte différé est donc refusée**
    (`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`) ; le doc-comment de `est_cote_impot_prealable` (`:490-504`) écrit ses bras
    différés « inatteignables » pour cette raison ;
  - ces contrôles courent dans `journal_entries::create_in_tx_inner` pour toute écriture qui porte une ligne codée et
    n'est pas une contre-passation (`journal_entries.rs:925-950`, `controle_tva_requis`) — donc sur les écritures de
    validation des trois documents dès que l'Epic 85 les code ;
  - **le gel des périodes déposées** (Epic 84, 84-2) : `create_in_tx_inner` lit les décomptes déposés si
    `ligne_codee = new.lines.iter().any(|l| l.vat.is_some())` (`journal_entries.rs:718`) — une ligne différée **est**
    une ligne codée ;
  - **le formulaire (83-1)** ignore les rôles différés : `vat_form.rs:973-974`, `:1207`, `:1534`
    (`l.vat_role.is_deferred()` → non compté) ; et `motif_d_indisponibilite` (`vat_form.rs:398-412`) ne sert pas une
    année en reçu (`ConsiderationNotServed`) ;
  - **la concordance (83-3a)** ne lit que les comptes de rôle `VatPayable` et `VatRecoverable`
    (`CoteTva::du_role`, `vat_concordance.rs:231-240`) ; une ligne différée sur un compte de TVA ordinaire y est
    rangée `CODED_LINE_NOT_COUNTED`, motif `deferred_role` (`:200-201`, `:485`) ; ses écarts base × taux ne prennent
    que les rôles `base` et `tax` (`ecarts_base_fois_taux`, `:510-520`) ;
  - la concordance annuelle (84-5) passe par le formulaire (aucune contribution d'une ligne différée,
    `vat_annual_tests.rs:874`) ;
  - **l'API refuse les rôles différés** à la saisie manuelle et au geste « attributs de ligne » :
    `parse_vat_line` (`crates/kesh-api/src/routes/journal_entries.rs:984-1000`, appelée `:909` et `:2081`) →
    `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED` (`crates/kesh-api/src/errors.rs:1193-1198`, réponse `:5471-5478`, clé
    `error-vat-role-deferred-not-supported`, `crates/kesh-i18n/locales/fr-CH/messages.ftl:5124`, « pas encore pris
    en charge ») ; le recodage de l'Epic 82 écarte les années en reçu (`kesh-core/src/accounting/vat_recoding.rs:183`).
- **Les trois points d'entrée d'aujourd'hui** (que l'Epic 85 réécrit en lignes codées) :
  - facture client : `invoices::validate_invoice` (`crates/kesh-db/src/repositories/invoices.rs:2223`), génération
    `generate_invoice_journal_lines` (`:1959`) et `…_rounded` (`:2077`, créance **première** ligne au débit, arrondi
    **dernière** ligne — invariants relus par `invoice_settlements::sale_receivable_account` `:723` et
    `sale_rounding_account` `:768`) ; verrou partagé des comptes désignés (2 bis', suite) `:2365` ; écriture
    `:2596` ; audit `invoice.validated` `:2667-2697` (lignes **sans** attributs TVA aujourd'hui) ;
  - avoir : `credit_notes::create_credit_note` (`credit_notes.rs:396`), génération
    `generate_credit_note_journal_lines` (`:274-347`), écriture `:799` (datée de l'avoir, `entry_date: date`) ; **un
    avoir n'est possible que pour une facture sans règlement ni `paid_at`** (`credit_notes.rs:429`, statut `validated`, puis garde de règlement `:~445-465`) : en reçu, il
    contre-passe donc toujours une TVA encore entièrement différée ;
  - facture fournisseur : `supplier_invoices::validate_in_tx` (`supplier_invoices.rs:2075`, appelée par `validate`
    `:1476` et `create_validated_in_tx` `:715`), génération `generate_purchase_journal_lines` (`:147`), écriture
    `:2306`, audit `supplier_invoice.validated` `:2356`.
- **Ce qui n'en est pas** : le transfert au règlement (87-2a, 87-2b), la transition de l'art. 106 OTVA et la
  concordance des comptes différés (87-3a), les écrans (87-1b), le service du formulaire pour une année en reçu
  (Q-1a-1).

## Acceptance Criteria

### Le mode et le compte différé (kesh-core, pur)

1. **AC-1 — Module pur `kesh_core::accounting::vat_received`** (nouveau fichier `vat_received.rs`, déclaré dans
   `accounting/mod.rs` ; le pendant `kesh-db` porte le même nom). Ce module ne porte pas le calcul du transfert au
   règlement : 87-2a le loge dans le module distinct `vat_transfert` (C-2a-10, qui amende C-0-5 et C-1a-1). Il expose :
   - `est_recu(statut: &StatutTva) -> bool` : `true` si et seulement si `Assujetti` et
     `reglage.consideration == Received` ; `NonAssujetti` → `false` ;
   - `role_differe(r: VatLineRole) -> VatLineRole` : `Base → BaseDeferred`, `Tax → TaxDeferred`, un rôle déjà différé
     inchangé ;
   - `role_de_compte_differe(r: AccountRole) -> Option<AccountRole>` : `VatPayable → VatPayableDeferred`,
     `VatRecoverable → VatRecoverableDeferred`, tout autre rôle (étranger compris) → `None` ;
   - `role_ordinaire(r: VatLineRole) -> VatLineRole` (`BaseDeferred → Base`, `TaxDeferred → Tax`, un rôle ordinaire
     inchangé) et `role_de_compte_ordinaire(r: AccountRole) -> Option<AccountRole>` (`VatPayableDeferred → VatPayable`,
     `VatRecoverableDeferred → VatRecoverable`, tout autre rôle → `None`) : les inverses, qu'emploie l'avoir de mode
     changé (AC-7, C-1a-13) ;
   - `choisir_compte_differe(role: AccountRole, candidats: &[i64]) -> Result<i64, RefusCompteDiffere>` : un seul
     candidat → lui ; aucun → `RefusCompteDiffere::Manquant { role }` ; plusieurs →
     `RefusCompteDiffere::Ambigu { role, comptes }` (identifiants **triés croissants**, dédoublonnés) ;
   - `differer(lignes: &[LigneADifferer]) -> Vec<Differe>` : pour chaque ligne, sa transformation — une ligne sans
     TVA (`vat: None`) ou d'un code **non suisse** reste telle quelle ; une ligne codée d'un code `CH` prend
     `role_differe` ; une ligne `is_tax()` d'un code `CH` sur un compte de rôle `VatPayable`/`VatRecoverable`
     demande en plus le compte différé `role_de_compte_differe(rôle du compte)`. `LigneADifferer` porte
     `{ vat: Option<LineVat>, juridiction_du_code: Option<Juridiction>, role_du_compte: Option<AccountRole> }` ;
     `Differe` porte `{ role: Option<VatLineRole>, compte_differe: Option<AccountRole> }`. Le code, le groupe, la base
     déclarée (`vat_base_amount`), les montants, le côté et l'ordre des lignes ne changent pas.
   - Doc-comments `///` sur chaque fonction, avec le renvoi à la conception § 1.5 et à C-0-3, C-0-6.
2. **AC-2 — Contrôles de fond (81-4b), rang 6** (`vat_lines.rs`, `refus_de_ligne`) : pour un code `CH`,
   - une ligne `Tax` n'est admise que sur `VatPayable` ou `VatRecoverable` (inchangé) ;
   - une ligne **`TaxDeferred`** n'est admise que sur **`VatPayableDeferred` ou `VatRecoverableDeferred`** ;
   - toute autre combinaison rend `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` (rang 6) — `tax` sur un compte différé, et
     `tax_deferred` sur un compte de TVA ordinaire ou hors compte de TVA ; une ligne de TVA sur un compte de TVA
     étrangère garde le rang 6 bis ;
   - pour un code **non suisse**, une ligne `TaxDeferred` est refusée (C-1a-4 : aucun compte différé étranger
     n'existe ; le reçu est un réglage du décompte suisse) : **rang 6 bis** (`VAT_TAX_LINE_JURISDICTION_MISMATCH`) si
     elle est sur un compte de TVA suisse, différé compris ; **rang 6** (`VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`) sur un
     compte de TVA étrangère ou hors compte de TVA ;
   - les rangs 7 (base sur un compte de TVA, différé compris) et suivants sont inchangés ;
   - le commentaire de `:~564` et le doc-comment d'`est_cote_impot_prealable` (`:490-504`) sont mis à jour : les bras
     différés deviennent atteignables (l'avertissement base × taux compare un groupe différé comme un groupe
     ordinaire, côté impôt préalable pour `VatRecoverableDeferred`).
   - **Aucun contrôle « rôle différé seulement en année reçu »** (C-1a-5) : la transition de 87-3a écrira des lignes
     `tax_deferred` datées d'une année en convenu, et une contre-passation recopie les rôles de son origine.

### La validation des trois documents (kesh-db)

3. **AC-3 — Lecture des comptes différés** : `repositories::vat_received::deferred_account_candidates_in_tx(tx,
   company_id, role)` rend les identifiants des comptes **de la société**, `role = <rôle>`, `active = TRUE`,
   `postable = TRUE`, `currency IS NULL` (CHF), triés par `id`, lus **en verrou partagé** (`LOCK IN SHARE MODE` —
   pas `FOR SHARE`, refusé par MariaDB 10.11) ; un compte archivé, non imputable, en devise ou d'une autre société
   n'est pas candidat. Aucune lecture par numéro de compte. Une seconde fonction, sans verrou, sert la lecture de
   l'AC-11 (même requête, mêmes filtres — une seule chaîne SQL partagée, DRY).
4. **AC-4 — Point d'application unique** : `repositories::vat_received::appliquer_mode_recu_aux_lignes(tx, company_id,
   date, lignes: &mut [NewJournalEntryLine], candidats: &CandidatsDifferes) -> Result<(), DbError>` est **la** fonction
   (C-1a-13) ; `appliquer_mode_recu(tx, company_id, date, generated: &mut GeneratedLines, candidats:
   &CandidatsDifferes)` n'en est que l'enveloppe des deux générateurs qui rendent `GeneratedLines` (facture client,
   facture fournisseur : elle appelle la première puis retire les rôles désignés, ci-dessous) ; l'avoir, dont le
   générateur rend un `Vec<NewJournalEntryLine>` (`credit_notes.rs:274`), appelle la première directement. Elle lit le statut à `date`
   (`vat_settings::status_at_on`, dans la transaction) ; s'il n'est pas reçu (`est_recu`), ne fait **rien** et ne
   lit rien d'autre ; sinon, lit la juridiction des codes des lignes (`vat_codes::find_by_id_for_company`, non
   verrouillante, via `vat_lines::code_lu`) et le rôle des comptes des lignes de TVA, applique `differer` (AC-1) et,
   pour chaque rôle de compte différé demandé, `choisir_compte_differe` sur les candidats lus à l'AC-3 ; remplace le
   rôle des lignes et le compte des lignes de TVA ; **retire de `generated.roles`** les rôles désignés
   `VatPayable`/`VatRecoverable` qui ne sont plus écrits (la garde `check_written` ne juge que ce qui est écrit,
   C-1a-6). Un refus de choix rend `DbError::VatDeferredAccountMissing { role }` ou
   `DbError::VatDeferredAccountAmbiguous { role, account_ids }`, **sans rien écrire** (la transaction de l'appelant
   est annulée : aucun numéro de pièce ni d'écriture consommé).
5. **AC-5 — Facture client** (`invoices::validate_invoice`) : la date lue est `invoice_before.date` (C-0-6) ; les
   candidats différés (côté TVA due) sont verrouillés **juste après** les comptes désignés (2 bis', suite) et avant
   l'exercice (3) — étape nommée « (2 différé) » dans le doc-comment de l'ordre des verrous (`invoices.rs:2101-2150`),
   lue **seulement** si l'année de la date est en reçu ; `appliquer_mode_recu` s'applique aux lignes générées
   **avant** `designated.check_written` et `create_in_tx` ; le refus de compte différé vient **après** le
   `ConfigurationRequired` de la TVA due, que le générateur rend toujours quand le compte ordinaire manque et que la
   TVA est non nulle (`invoices.rs:2038` ; C-1a-6 : le compte ordinaire reste exigé en reçu, le règlement y
   transférera la TVA) — doc-comment « Ordre des refus » mis à jour, ordre prouvé par T-d14. Les invariants positionnels sont gardés : créance **première** ligne au débit, arrondi **dernière** ligne (aucune
   ligne ajoutée ni déplacée). Une facture d'une année en reçu **sans ligne de TVA** (tout exonéré, exclu, hors champ,
   exportation) ne demande aucun compte différé : ses bases passent en `base_deferred`, sans refus.
6. **AC-6 — Facture fournisseur** (`supplier_invoices::validate_in_tx`) : même règle à `invoice_date` — candidats
   différés (côté impôt préalable, et côté TVA due pour une acquisition) lus en partagé juste après le verrou des
   comptes désignés de la validation, avant l'exercice, seulement si l'année est en reçu ; même ordre des refus,
   `ConfigurationRequired("default_vat_recoverable_account_id")` du générateur (`supplier_invoices.rs:179-180`)
   d'abord ; côté impôt
   préalable (`VatRecoverableDeferred`) pour les lignes de TVA sur `VatRecoverable` ; pour un code `acquisition`
   (art. 45 LTVA), la ligne de dette (sur `VatPayable`) va au `VatPayableDeferred` et la déduction au
   `VatRecoverableDeferred` (Q-1a-2) ; la part non déductible (scission de l'Epic 81, portée sur la charge) suit le
   rôle de sa ligne (`base` → `base_deferred`), sans compte différé ; la ligne de TVA seule à base déclarée (TVA
   d'importation, 85-7a) devient `tax_deferred` avec sa base déclarée. `create_validated_in_tx` est couvert par
   construction (il appelle `validate_in_tx`).
7. **AC-7 — Avoir** (`credit_notes::create_credit_note`) — le mode se lit **à la date de l'avoir** (C-0-6, C-1a-7),
   sans verrou en (2 bis), avec les taux (C-1a-14), dans tous les cas ci-dessous ; le doc-comment de l'ordre des
   verrous (`credit_notes.rs:366-379`) gagne la ligne `(2 bis) vat_years lu SANS verrou` :
   - **même mode que la vente** (écriture de vente en rôles différés et avoir en reçu, ou les deux ordinaires) : la
     TVA est contre-passée **sur le compte et avec le rôle de chaque ligne de TVA de la vente**, relus sur son
     écriture par le lecteur de 85-1 (`sale_vat_lines`, § Dépendances) **étendu au rôle `tax_deferred`** ; les lignes
     de base de l'avoir prennent `base_deferred` en reçu ; un compte différé changé ou multiplié depuis la vente ne
     change rien (la relecture prime, aucun `choisir_compte_differe`) ; le compte relu **archivé** depuis refuse comme
     les autres comptes relus (`CreditNoteAccountsArchived`, liste nommée de 85-1) ;
   - **mode changé entre la vente et l'avoir** (année de la vente en reçu, de l'avoir en convenu, ou l'inverse) :
     l'avoir s'écrit dans **son** mode, à partir des lignes que le lecteur de 85-1 rend (comptes, codes, groupes, rôles
     de la vente) :
     - **vente en reçu, avoir en convenu** : les rôles repassent à l'ordinaire (`role_ordinaire`, base comprise) et
       **chaque ligne de TVA passe du compte différé de la vente au compte de TVA due désigné aux réglages**
       (`role_de_compte_ordinaire` ; `default_vat_payable_account_id`), comme le ferait la validation d'une facture
       datée de l'avoir. ⚠️ **C'est la seule lecture de ce réglage que l'avoir garde** après 85-1 (AC-4 de 85-1 : « n'exige
       plus de réglage », sans restriction au mode ; 85-1 vaut tel quel à sa livraison, et **87-1a rétablit cette lecture
       pour ce seul cas**, sans rien demander à 85-1 : une vente en rôles différés n'existe qu'à partir de 87-1a). Ordre, dans les étapes de 85-1 (C-1a-15) : le mode de l'avoir est
       lu en (2 bis) ; le mode de la vente est connu en (3 bis) (lecture de son écriture) ; **réglage absent et TVA non nulle → `ConfigurationRequired
       ("default_vat_payable_account_id")` rendu en (3 bis), avant le verrou partagé de (3 ter)** (le générateur de l'avoir ne porte
       plus ce refus après 85-1, AC-3 de 85-1) ; le compte des réglages remplace, dans le verrou partagé de (3 ter)
       (un seul appel, identifiants croissants), les comptes différés de la vente, qui ne sont plus écrits ; **archivé
       → `CreditNoteAccountsArchived`** (il rejoint la liste nommée des comptes de l'avoir, `credit_notes.rs:619-633`,
       comme le compte de TVA due des réglages y figurait avant 85-1 : même code `ACCOUNT_ARCHIVED`, refus avant
       l'exercice) ; **type et imputabilité** jugés ensuite par `DesignatedAccountsSnapshot::check_written`
       (`company_invoice_settings.rs:1314`) appelé sur le seul rôle `VatPayable` — l'avoir n'a pas de
       `GeneratedLines` et `credit_notes.rs` n'appelle pas `check_written` aujourd'hui : cet appel est neuf, limité à
       ce cas (`DesignatedAccountsWrongType`, `DesignatedAccountsNotPostable`) ; parmi les doc-comments que 85-1
       (AC-5) réécrit, **ceux de l'avoir seuls** ajoutent l'exception « sauf à mode changé » (la TVA due vient alors des
       réglages, type et imputabilité contrôlés) : `credit_notes.rs` en-tête de module (`:12-14`, pour la seule clause « TVA due » ; 85-1 AC-5 ne vise que `:14` et ne
       réécrit pas `:12-13` : si ce n'est pas fait à la reprise, 87-1a le réécrit, T0 le constate), `:350-362` et
       `:510-517`, et la puce de l'avoir de `company_invoice_settings.rs:1194-1199` (dont « jamais `postable` », faux
       dans ce cas) ; ceux du solde du reste (`invoice_settlements_write.rs`, `invoice_settlements.rs:380-381` et `:830`,
       `errors.rs:2062`, puce `company_invoice_settings.rs:1200-1204`) ne changent pas ; aucune occurrence neuve de `#525`
       ni d'« angle mort tracé » (sonde de 85-1 AC-5 : l'exception s'écrit sans ces mots) ;
     - **vente en convenu, avoir en reçu** : rôles et compte différés par `appliquer_mode_recu_aux_lignes` (AC-4, refus
       compris), candidats différés lus en partagé juste après (3 ter) et avant l'exercice (4), seulement dans ce cas ;
       le compte de TVA due de la vente n'est plus écrit ;
     - une vente **sans ligne de TVA** (exonérée) ne demande aucun compte, dans les deux sens.

     Motif : la transition de l'art. 106 OTVA (87-3a) a transféré au 1er janvier la TVA des créances ouvertes ;
     contre-passer le rôle d'origine laisserait le compte différé en négatif. Sans transition confirmée, l'écart se
     verra à la concordance des comptes différés (87-3a, limite écrite au manuel par 87-1b) ;
   - le mode de la vente se lit sur **son écriture** (au moins une ligne `tax_deferred` ou `base_deferred` →
     différée), jamais sur le réglage actuel de l'année de la facture.
8. **AC-8 — Ce qui ne change pas** : une pièce datée d'une année en **convenu**, d'une date **non assujettie** ou
   sans réglage écrit exactement l'écriture que livre l'Epic 85 (aucune lecture des comptes différés : l'étape
   « (2 différé) » ne s'exécute pas — test qui compte les requêtes ou sonde par un compte différé archivé qui ne
   refuse rien) ; l'**annulation** d'une facture fournisseur (`cancel_in_tx`, `reverse_owned_in_tx`
   `supplier_invoices.rs:3226`) est une contre-passation qui **recopie** les rôles différés sans contrôle (C-4-10,
   inchangé) ; la **dévalidation** d'une facture fournisseur (`unvalidate_in_tx`) et celle d'une facture client
   (`invoices.rs:1822`) **suppriment** les écritures (`delete_in_tx`, `supplier_invoices.rs:1926` et `:1928` : l'écriture
   d'achat et, s'il y en a une, sa contre-passation) : inchangé, gels de 84-2 et de l'Epic 88 compris — une ligne
   différée est une ligne codée pour eux (AC-9). La branche « années non servies » de l'Epic 85 (C-0-4 de l'Epic 85 ;
   avertissement `VAT_DOCUMENT_NOT_CODED`, `details.reason`) **perd sa raison `received`** : une pièce d'une année en
   reçu **en méthode effective** est codée par la génération ordinaire (85-4a, 85-5, 85-7a), puis différée ici. Les
   fiches de l'Epic 85 écrivent la condition « année servie » à **plusieurs** sites, tous à changer ensemble
   (C-1a-16) : 85-4a AC-7 (`VAT_CODE_REQUIRED` « en méthode effective, en contre-prestations convenues »), AC-8
   (génération codée, « année effective, convenue, assujettie ») et AC-9 (années non servies, raison `received`) ;
   85-7a AC-6, AC-7 et AC-10, mêmes trois rôles côté fournisseur ; 85-5 (raison `received` de l'avoir, mêmes valeurs
   que 85-4a AC-9). 87-1a les ramène à **un seul prédicat** — « année servie en documents codés » = méthode
   effective, convenu **ou reçu** — lu par ces sites (s'il existe déjà au code de l'Epic 85, il est réemployé ;
   sinon 87-1a l'extrait, DRY) ; l'étape 0 recense les sites au code (`grep -rn "Received\|received"` sur les
   trois dépôts et le module de la branche non servie), liste collée au Change Log, chacun résolu. Le texte de la
   raison `received` à l'écran est retiré par 87-1b (AC-7 de 87-1b). **Précédence** : la méthode décide d'abord — une année en
   **TDFN ou en taux forfaitaire**, reçue ou non, garde la branche non servie (`net_tax_rate` ou `flat_rate`, lignes
   sans code, donc rien à différer) jusqu'à l'Epic 86 ; `est_recu` ne suffit pas à choisir la génération codée. Une
   année **en reçu et en TDFN** (art. 82 OTVA) une fois l'Epic 86 livré : les bases qu'il écrit (sans ligne de TVA)
   passent en `base_deferred` par le même point d'application, sans compte différé. **`VAT_CODE_REQUIRED`** (85-4a
   AC-7, 85-7a AC-6) s'applique aux pièces d'une année en reçu en méthode effective, comme en convenu (elles sont
   codées) — T-d14.
9. **AC-9 — Gel** (C-1a-8) : une écriture de validation, d'avoir ou de facture fournisseur en rôles différés datée
   d'une période de TVA **déposée** non rouverte est refusée `409 VAT_PERIOD_FILED` comme toute écriture codée
   (règle de 84-2 inchangée : `ligne_codee` compte les rôles différés). Les gels de l'Epic 88 (`ACCOUNT_FROZEN`, y
   compris sur un compte différé gelé), le verrou de période et l'exercice clos s'appliquent tels quels. Aucun chemin
   neuf ne contourne `journal_entries::create_in_tx`.
10. **AC-10 — Audit** : les entrées `invoice.validated`, `credit_note.created` et `supplier_invoice.validated`
    gardent leur action ; la liste `journalEntry.lines` de leurs détails porte, pour chaque ligne codée,
    `vatCodeId`, `vatRole`, `vatGroup` et `vatBaseAmount` (s'ils n'y sont pas déjà depuis l'Epic 85 : une seule
    fonction de sérialisation des lignes pour les trois, DRY, à nommer au code dans `repositories/journal_entries.rs`
    et réemployée par les trois dépôts), de sorte qu'une ligne différée se lise à l'audit.

### Lecture pour l'écran (kesh-api)

11. **AC-11 — `GET /api/v1/vat-settings`** porte un champ neuf `deferredAccounts` :
    `{ "payable": { "status": "ok"|"missing"|"ambiguous", "accountIds": [..] }, "recoverable": { … } }` — le
    résultat de `choisir_compte_differe` sur les candidats de l'AC-3 (lecture sans verrou), pour la société de
    l'utilisateur, **quel que soit le réglage des années** (87-1b décide quand l'afficher). Ajout seulement ; tous
    rôles (route existante, `lib.rs:1467`). 87-1b s'en sert pour montrer les comptes retenus et avertir.

### Refus, i18n, contrat, manuel

12. **AC-12 — Refus** : `DbError::VatDeferredAccountMissing { role }` → `400 VAT_DEFERRED_ACCOUNT_MISSING`,
    `details: { "accountRole": "VatPayableDeferred"|"VatRecoverableDeferred" }` ;
    `DbError::VatDeferredAccountAmbiguous { role, account_ids }` → `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS`,
    `details: { "accountRole": …, "accountIds": [..] }` (triés). Les deux sur `POST /api/v1/invoices/{id}/validate`,
    `POST /api/v1/credit-notes`, `POST /api/v1/supplier-invoices/{id}/validate` (et toute route qui valide par ces
    dépôts) ; mappés dans `kesh-api/src/errors.rs` (bras `From<DbError>` et réponse codée `coded_response`, clés
    `error-vat-deferred-account-missing`, `error-vat-deferred-account-ambiguous`). Le message dit quel rôle manque ou
    est porté par plusieurs comptes, et renvoie au plan comptable (*Plan comptable*, rôle du compte).
13. **AC-13 — `VAT_ROLE_DEFERRED_NOT_SUPPORTED`** reste le refus de la saisie manuelle et du geste « attributs de
    ligne » (C-1a-9) ; son message et sa documentation ne disent plus « pas encore pris en charge » mais que les rôles
    différés sont écrits par Kesh seul, à la validation des pièces d'une année en contre-prestations reçues (FR, DE,
    IT, EN ; `errors.rs:5476` et les quatre `messages.ftl`).
14. **AC-14 — i18n** : les deux clés neuves et la clé modifiée dans les **quatre** locales de `kesh-i18n`
    (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), parité contrôlée par les tests existants du
    crate ; aucune clé du frontend dans cette story (87-1b), donc `sitesTotal` de `i18n-keys.test.ts` inchangé —
    vérifié au gate.
15. **AC-15 — `docs/api-external.md`** : ⚠️ section « Lignes codées TVA » (`:513-520` : le rôle différé, le rang 6
    élargi) ; « Valider une facture », « Émettre un avoir », « Le cycle d'une facture fournisseur » : en année reçue,
    base et TVA en rôles différés, TVA sur le compte différé, les deux refus neufs ; « Émettre un avoir » : la règle du
    mode à la date de l'avoir ; `GET /api/v1/vat-settings` : `deferredAccounts` ; table des codes (`:3087`) : texte
    de `VAT_ROLE_DEFERRED_NOT_SUPPORTED` et deux lignes neuves ; chaque ajout marqué *(depuis la release de
    l'Epic 87)*.
16. **AC-16 — Manuel FR** (`.tex` seulement, aucun PDF) : `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`
    § « Les rôles des contre-prestations reçues » (`:371-376`, « dont l'emploi viendra dans une version
    ultérieure ») réécrit : les rôles servent à la validation des pièces d'une année en reçu ; **un seul** compte
    actif, imputable, en CHF par rôle ; aucun ou plusieurs → la validation est refusée (les deux refus nommés) ; les
    comptes de TVA due et d'impôt préalable restent exigés (le règlement y transférera la TVA). Le reste du manuel
    (chapitre TVA, écrans, mention sur les pièces, phrase de `ecritures-comptables.tex:71-73`) est à 87-1b ; `grep -n
    "version ultérieure\|pas encore pris en charge" docs/manual/fr/` relevé au Dev Agent Record, chaque site attribué
    à 87-1a ou 87-1b.
17. **AC-17 — Multi-société, RBAC** : aucune route neuve ; les routes de validation gardent leurs rôles ; toute
    lecture neuve (candidats, codes, statut) est portée par `company_id` ; un compte différé d'une autre société
    n'est jamais candidat (test).

## Tasks / Subtasks

- [ ] T0 — Étape 0 (avant toute ligne) : reprise de l'Epic 85 dans la branche ; recontrôle **au code** de chaque
  point du § Dépendances (noms, signatures, lignes), écart écrit au Change Log avec la ligne lue ; recompte de
  l'inventaire des sites (§ Inventaire) ; état de 87-2a/87-2b/87-3a (noms des modules `vat_received` — ce fichier — et `vat_transfert` — 87-2a).
- [ ] T1 — Tests d'abord (§ Tests prescrits), rouges sur la branche reprise (AC-1 à AC-12).
- [ ] T2 — `kesh-core` : `accounting/vat_received.rs` (AC-1) ; rang 6 et doc-comments (AC-2).
- [ ] T3 — `kesh-db` : `repositories/vat_received.rs` (AC-3, AC-4), `DbError` neufs (`errors.rs`) ; branchement dans
  `validate_invoice` (AC-5), `validate_in_tx` (AC-6), `create_credit_note` (AC-7), extension du lecteur de 85-1 au
  rôle différé ; prédicat « année servie » (C-1a-16) aux sites de l'Epic 85, retrait du reçu de la branche « non
  servie » (AC-8) ; avoir à mode changé (AC-7, C-1a-15) ; audit (AC-10).
- [ ] T4 — `kesh-api` : mappage des refus (AC-12), texte d'AC-13, `deferredAccounts` (AC-11).
- [ ] T5 — `kesh-i18n` : clés (AC-14).
- [ ] T6 — `docs/api-external.md` (AC-15), manuel `.tex` (AC-16) ; grep du symptôme (« pas encore pris en charge »,
  « version ultérieure », « VAT_ROLE_DEFERRED_NOT_SUPPORTED ») sur tout le dépôt, sites traités ou attribués à 87-1b.
- [ ] T7 — Mutations (§ Mutations), relevé au Change Log ; gate de story (nextest, front, E2E partiel — consignes de
  la station) ; Dev Agent Record (décomptes recomptés à la source, périmètre déclaré).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**kesh-core (unitaires, `vat_received.rs` et `vat_lines.rs`)**

- T-c1 `est_recu` : `Assujetti` + `Received` → vrai ; `Agreed` → faux ; `NonAssujetti` (chaque motif) → faux.
- T-c2 `role_differe` et `role_ordinaire` sur les quatre rôles (aller-retour identité sur les rôles de leur
  domaine) ; `role_de_compte_differe` et `role_de_compte_ordinaire` sur **tous** les `AccountRole::ALL` (seuls les
  deux bras attendus de chacune rendent `Some`).
- T-c3 `choisir_compte_differe` : `[]` → `Manquant` ; `[7]` → `7` ; `[9, 4, 9]` → `Ambigu { comptes: [4, 9] }`.
- T-c4 `differer` : ligne sans TVA inchangée ; code étranger inchangé ; base `CH` → `base_deferred` sans compte ;
  `tax` `CH` sur `VatPayable` → `tax_deferred` + `VatPayableDeferred` ; sur `VatRecoverable` →
  `VatRecoverableDeferred` ; base déclarée, groupe, code conservés.
- T-c5 rang 6 : `tax_deferred` `CH` sur `VatPayableDeferred` et sur `VatRecoverableDeferred` → admis ;
  `tax_deferred` sur `VatPayable` → `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` ; `tax` sur `VatPayableDeferred` → idem ;
  `tax_deferred` hors compte de TVA → idem ; `tax_deferred` d'un code étranger sur `ForeignVatPayable` → idem ;
  `tax_deferred` `CH` sur `ForeignVatPayable` → rang 6 bis ; `base_deferred` sur un compte différé → rang 7.
- T-c6 avertissement base × taux sur un groupe différé (base `base_deferred` 100, TVA `tax_deferred` 8,20 au taux
  8,1 %) → `VAT_AMOUNT_DEVIATION` ; côté impôt préalable pour `VatRecoverableDeferred`.

**kesh-db (`#[sqlx::test]` sur le squash, nouveau binaire `crates/kesh-db/tests/vat_received_validation.rs`)**

- T-d1 facture client, année en reçu, deux codes imposables et un exonéré : bases `base_deferred` avec code et
  groupe ; une ligne `tax_deferred` par code sur l'unique compte `VatPayableDeferred` ; créance première ligne au
  débit ; arrondi dernière ligne (facture arrondie) ; totaux inchangés par rapport à la même facture en convenu.
- T-d2 frontière C-0-6 : réglage 2026 convenu, 2027 reçu — facture du 31.12.2026 ordinaire, du 01.01.2027 différée,
  **validées le même jour** (l'horloge n'entre pas en jeu).
- T-d3 aucun compte `VatPayableDeferred` → `VatDeferredAccountMissing`, et ni écriture, ni numéro de facture, ni
  numéro d'écriture consommés (compteurs relus) ; deux comptes → `Ambiguous` avec les deux identifiants triés.
- T-d4 non-candidats : compte différé archivé, non imputable, en devise, d'une autre société → `Missing` (chacun
  seul) ; un candidat valide plus un archivé → le valide.
- T-d5 facture d'une année en reçu toute exonérée, sans aucun compte différé : validée, bases `base_deferred`, aucun
  refus.
- T-d6 convenu inchangé : la même facture en convenu, **avec deux comptes `VatPayableDeferred`** (qui refuseraient en
  reçu) → validée, rôles ordinaires ; idem pour une date non assujettie.
- T-d7 avoir, même mode (vente et avoir en reçu) : contre-passation sur le compte différé **de la vente**, même après
  que le rôle a été déplacé sur un autre compte et qu'un second compte le porte (pas de refus d'ambiguïté) ; solde du
  compte différé de la pièce à zéro après l'avoir ; compte relu archivé → `CreditNoteAccountsArchived`.
- T-d8 avoir, mode changé : vente 2026 en reçu, avoir 2027 en convenu → ligne de TVA `tax` sur **le compte de TVA due des
  réglages** (non celui de la vente), bases `base`, réglage vidé → `ConfigurationRequired` (refus rendu avant (3 ter) : rien écrit, aucun numéro d'avoir consommé),
  compte désigné archivé → `CreditNoteAccountsArchived` (le compte nommé), compte désigné non imputable →
  `DesignatedAccountsNotPostable`, retypé → `DesignatedAccountsWrongType` ;
  vente 2026 convenu, avoir 2027 reçu → `tax_deferred` sur le compte différé (et `Missing` sans compte différé).
- T-d9 facture fournisseur, année en reçu : bases `base_deferred` au débit de la charge, `tax_deferred` au débit du
  `VatRecoverableDeferred` ; part non déductible sur la charge ; acquisition (dette et déduction différées, deux
  comptes différés) ; TVA d'importation à base déclarée ; `Missing` côté impôt préalable.
- T-d10 gel : facture d'une année en reçu datée d'une période déposée → `VatPeriodFiled` ; rouverte → validée.
- T-d11 contre-passation : facture fournisseur reçue validée puis annulée (`cancel_in_tx`) → les lignes inverses
  portent les rôles différés et les comptes différés d'origine ; aucun contrôle de fond (un compte différé ajouté
  entre-temps ne refuse rien). **Dévalidation** (`unvalidate_in_tx`) d'une facture fournisseur reçue validée puis
  annulée : les deux écritures sont supprimées, aucune ligne différée ne reste ; datée d'une période déposée →
  `VatPeriodFiled` (le gel tient sur la suppression, comme pour une facture client).
- T-d12 formulaire et concordance inchangés (relecture des dépôts 83-1b, 83-3a) : une écriture différée (contre-
  passation de T-d11 datée d'une période d'une année en convenu, ou écriture posée par le dépôt dans le test) ne
  change aucun chiffre du formulaire de la période ni la concordance (aucun écart nommé), comparé à la même période
  sans elle.
- T-d14 ordre des refus : facture d'une année en reçu avec TVA non nulle, **sans compte de TVA due aux réglages** et
  sans compte différé → `ConfigurationRequired("default_vat_payable_account_id")` (le générateur d'abord) ; avec le
  réglage et sans compte différé → `VatDeferredAccountMissing` ; réglage renseigné mais compte archivé en reçu : validée
  (non jugé à la validation, C-1a-6). Aucune réponse d'une pièce en reçu ne porte `VAT_DOCUMENT_NOT_CODED` de raison
  `received` ; une année en TDFN **et** en reçu garde `net_tax_rate` et des lignes sans code (précédence de l'AC-8).
  Une facture d'une année en reçu avec une ligne chiffrée **sans code** → `VAT_CODE_REQUIRED` (comme en convenu).
  Côté fournisseur : facture d'une année en reçu avec TVA non nulle, sans compte d'impôt préalable aux réglages →
  `ConfigurationRequired("default_vat_recoverable_account_id")` ; avec le réglage, sans `VatRecoverableDeferred` →
  `VatDeferredAccountMissing` ; une ligne sans code → `VAT_CODE_REQUIRED`. Aucune réponse d'avoir ni de facture
  fournisseur en reçu ne porte la raison `received`.
- T-d13 audit : les détails de `invoice.validated` d'une facture reçue nomment `vatRole = "tax_deferred"` et le code.

**kesh-api (e2e, binaire existant des factures, avoirs et factures fournisseur, ou `vat_received_e2e.rs`)**

- T-a1 `POST /api/v1/invoices/{id}/validate` en reçu : 200, écriture rendue avec les rôles différés ; sans compte
  différé → `400 VAT_DEFERRED_ACCOUNT_MISSING`, `details.accountRole` ; deux comptes → `…_AMBIGUOUS`,
  `details.accountIds`. Même paire pour `POST /api/v1/credit-notes` et `POST /api/v1/supplier-invoices/{id}/validate`.
- T-a2 `GET /api/v1/vat-settings` : `deferredAccounts` à `missing`, `ok` (`accountIds: [id]`), `ambiguous` ; scopé
  par société (un compte d'une autre société n'apparaît pas).
- T-a3 `VAT_ROLE_DEFERRED_NOT_SUPPORTED` toujours rendu par `POST /journal-entries` et par le geste « attributs de
  ligne », message neuf (FR).
- T-a5 le formulaire d'une année en reçu reste indisponible après cette story (la levée est à 87-3a, C-0-10) :
  `GET /api/v1/vat-periods/{year}/{period}/form` → `409 VAT_FORM_UNAVAILABLE`, `details.reason =
  "consideration_not_served"`, et `GET /api/v1/vat-periods/{year}` → `unavailableReason` de même — le test existant
  (`crates/kesh-api/tests/vat_form_e2e.rs`, cas `2028`) n'est pas touché.
- T-a4 parité des clés i18n des quatre locales (test existant du crate, recompté).

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

- M1 `role_differe` rend le rôle inchangé → T-c2, T-d1 rouges.
- M2 `choisir_compte_differe` prend le premier candidat au lieu de refuser l'ambiguïté → T-c3, T-d3 rouges.
- M3 le mode lu à la date du jour au lieu de la date de la pièce → T-d2 rouge.
- M4 rang 6 admet `tax_deferred` sur `VatPayable` → T-c5 rouge.
- M5 l'avoir recopie toujours le rôle de la vente (sans règle du mode) → T-d8 rouge.
- M6 le filtre `active` (ou `postable`, ou `currency IS NULL`, ou `company_id`) retiré des candidats → T-d4 rouge.
- M7 le compte différé exigé même sans ligne de TVA → T-d5 rouge.
- M8 l'étape « (2 différé) » lue aussi en convenu (refus d'ambiguïté en convenu) → T-d6 rouge.
- M10 l'avoir de mode changé recopie le compte de TVA de la vente au lieu de celui des réglages (ou l'inverse) → T-d8 rouge.
- M11 `ConfigurationRequired` supprimé en reçu → T-d14 rouge.
- M12 la condition de `VAT_CODE_REQUIRED` laissée à « convenu » (prédicat de C-1a-16 non employé par ce site) →
  T-d14 rouge (ligne sans code d'une année en reçu).
- M9 `appliquer_mode_recu` ne retire pas `VatPayable` de `generated.roles` → un test où le compte de TVA due est
  **non imputable** et la facture en reçu (validée) rougit (à ajouter à T-d1 comme cas).

## Inventaire des sites — chemins qui écrivent l'écriture d'une pièce validée (ensemble clos, recompté à l'étape 0)

Commande : `grep -rn "journal_entries::create_in_tx\|create_in_tx_with_policy(\|reverse_owned_in_tx(" crates/kesh-db/src crates/kesh-api/src --include=*.rs`
(relevé à la fiche : 21 appels de production hors commentaires et définitions), trié :

| # | Site | Classe | Sort dans 87-1a |
|---|---|---|---|
| 1 | `invoices.rs:2596` (`validate_invoice`) | validation facture client | **résolu** (AC-5) |
| 2 | `credit_notes.rs:799` (`create_credit_note`) | avoir | **résolu** (AC-7) |
| 3 | `supplier_invoices.rs:2306` (`validate_in_tx` ; `create_validated_in_tx` `:715` par lui) | validation facture fournisseur | **résolu** (AC-6) |
| 4 | `supplier_invoices.rs:3226` (`cancel_in_tx`, `reverse_owned_in_tx`) | contre-passation | **résolu par construction** : recopie (C-4-10), T-d11 |
| 4 bis | dévalidation fournisseur (`unvalidate_in_tx`, `supplier_invoices.rs:1926`, `:1928`, `delete_in_tx` ×2) | suppression | inchangé (gels de 84-2 et 88 sur la suppression), T-d11 |
| 5 | dévalidation d'une facture client (`invoices.rs:1822`, `delete_in_tx`) | suppression | inchangé (gels de 84-2 et 88 sur la suppression) |
| 6 | `invoice_settlements_write.rs:421`, `:805`, `:1202` (annulation, `reverse_owned_in_tx`) ; `supplier_invoices.rs:2719`, `:3550` (annulation du règlement) ; `routes/reconciliation.rs:3447`, `:4500`, `:5025`, `:5972`, `:6471` ; règlements groupés ; annulations (`settlement_cancellation.rs`) | règlements, soldes, paiements | **hors story** → 87-2a (client), 87-2b (fournisseur) ; d'ici là, un solde d'une facture reçue lit les lignes différées par le lecteur de 85-1 : comportement transitoire interne à la branche, jamais publié seul (l'epic sort entier) |
| 7 | `journal_entries.rs:467` (saisie), `journal_entry_conversions.rs:618`, `:628`, `:751`, `fx_revaluation.rs:943`, `routes/wise.rs:1202`, `routes/provider_accept.rs:1892`, assistant de TVA | écritures manuelles, de caisse, de banque, de prestataire, conversions | **non concernés** (principe 4 : datées du paiement, rôles ordinaires) ; la saisie refuse les rôles différés (AC-13) |
| 8 | geste « attributs de ligne » (`routes/journal_entries.rs:2081`), recodage et appariement (Epic 82, années reçues écartées `vat_recoding.rs:183`) | modification d'attributs | **angle mort assumé** : le code d'une ligne différée ne se corrige pas par le geste (rôle différé refusé) — dévalider puis revalider la pièce ; issue à ouvrir au développement (Q-1a-3) |
| 9 | restauration d'un `.keshbackup` (`backup.rs`) | copie brute des colonnes | non concerné (aucune règle à appliquer à une copie) |
| 10 | `kesh-seed` (`pieges.rs:592`, `:616`) | données de démonstration | passent par les sites 1 et 3 ; rien à faire |

Un site trouvé à l'étape 0 hors de ce tableau (par exemple une route de ventes externes, une validation par lot) est
résolu dans la story s'il valide un des trois documents par un autre chemin que les dépôts 1 à 3, sinon écrit ici
avec son sort.

### Lecteurs des comptes de TVA — ce que le mode reçu change pour eux (ensemble clos, recompté à l'étape 0)

Commande, **les deux côtés** (TVA due et impôt préalable) :
`grep -rln "default_vat_payable_account_id\|default_vat_recoverable_account_id\|VatPayable\b\|VatRecoverable\b" crates/kesh-db/src crates/kesh-report/src crates/kesh-api/src --include=*.rs`
(relevé à la validation P2, hors `test_fixtures.rs` et définitions — `entities/account.rs`,
`entities/company_invoice_settings.rs`, `errors.rs` des deux crates — : kesh-db `invoices`, `credit_notes`,
`supplier_invoices`, `invoice_settlements`, `invoice_settlements_write`, `company_invoice_settings`, `vat_concordance`,
`vat_recoding`, `accounts` ; kesh-report `vat_report`, `balance_sheet` ; kesh-api `vat_tax_account`,
`routes/company_invoice_settings`, `routes/contrepartie_tva`, `routes/journal_entries`, `exports/csv_tables`).

| Lecteur | Ce que la validation en rôles différés lui fait | Sort |
|---|---|---|
| `kesh-report/src/vat_report.rs:186-` (`GET /api/v1/reports/vat`, rapport « par taux » de la 11-2) | la TVA due vient des **lignes de factures validées**, la réconciliation (`:211-226`, solde lu par `due_account_balance_sales_scope` `:266`) la compare au solde du compte de TVA due des réglages **isolé aux écritures de ventes** : en reçu, ce solde reste vide jusqu'au règlement, le rapport annoncerait `reconciliation_status = "delta"` pour toute période d'une année en reçu ; le solde de l'impôt préalable (`recoverable_balance` `:373`) est vide de même | **sans objet une fois 83-6 livrée** (Q-1a-5) : la story 83-6 (Epic 83, `ready-for-dev`, dernière de l'epic, avant l'Epic 85 donc avant le développement de 87-1a) supprime le rapport, ses routes et `vat_report.rs` ; l'étape 0 le vérifie (`test -e crates/kesh-report/src/vat_report.rs` faux) ; s'il existe encore, angle mort assumé et issue ouverte au développement |
| `kesh-api/src/vat_tax_account.rs` (`compte_tva_designe`, assistant de TVA 82-1a, codage 82-5a) | choisit le compte **ordinaire** désigné d'un rôle ; écrit des rôles ordinaires (principe 4) | non concernés |
| `kesh-api/src/exports/csv_tables.rs:1486-1514` | exporte les deux colonnes de réglage des comptes de TVA (copie brute) | non concerné |
| `kesh-api/src/routes/company_invoice_settings.rs` | lit et écrit les réglages de compte de TVA (due et impôt préalable) ; ne lit ni n'écrit aucun rôle de compte | non concerné |
| validations (`invoices`, `supplier_invoices`) et `accounts` | sites 1 et 3 de l'inventaire ; `accounts` lit et écrit le rôle d'un compte | AC-5, AC-6 ; `accounts` non concerné |
| formulaire (83-1) et concordance (83-3a), 84-5 | ignorent les rôles différés ; la concordance ne lit que les comptes `VatPayable`/`VatRecoverable` | **vérifié** (§ Contexte), T-d12 |
| `kesh-report/src/balance_sheet.rs:512` | classe déjà les deux comptes différés au bilan | rien à faire |
| avoir, solde, règlement (`credit_notes`, `invoice_settlements*`, `sale_vat_lines`) | lisent la TVA de la vente sur son écriture | avoir : AC-7 ; solde et règlement : 87-2a |
| assistant de TVA et saisie manuelle (`contrepartie_tva`, `routes/journal_entries.rs`) | écrivent des rôles ordinaires (principe 4) | non concernés |
| recodage et appariement (`vat_recoding`) | écartent les années en reçu (`vat_recoding.rs:183`) | non concernés (angle mort n° 8) |

**Gels** (classe fermée « une écriture différée échappe-t-elle à un gel ? ») : tout site 1 à 4 passe par
`create_in_tx_inner` (gel de période déposée sur `ligne_codee`, gels de compte et d'exercice, verrou de période) ou
par `reverse_owned_in_tx` (qui passe par le socle de la contre-passation et ses gels — à relire au code à l'étape 0, ligne citée au Change Log) — aucun non résolu à la date de la fiche.

## Dev Notes

### État du code lu (worktree `e87-epic`, `061a2389e`)

Voir § Contexte (chemins et lignes). À retenir pour l'implémentation :

- `generate_invoice_journal_lines` écrit aujourd'hui `vat: None` partout (`invoices.rs:2003-2052`) ; c'est l'Epic 85
  (85-4a) qui y met les attributs. **87-1a ne réécrit pas le générateur** : elle transforme ses lignes après coup
  (C-1a-2), au seul point `appliquer_mode_recu_aux_lignes` (C-1a-13), appelé par les trois dépôts (par son enveloppe `appliquer_mode_recu` pour les deux générateurs à `GeneratedLines`).
- `GeneratedLines { lines, roles }` (rôles désignés écrits) est la structure commune des générateurs facture et achat
  (définie `company_invoice_settings.rs:1066`, rendue par `invoices.rs:1959`, `:2077` et `supplier_invoices.rs:147`) ; le générateur d'avoir rend `Vec<NewJournalEntryLine>`
  (`credit_notes.rs:274`) : la transformation y prend les lignes seules
  (`appliquer_mode_recu_aux_lignes`, tranché : C-1a-13).
- `create_in_tx` contrôle les lignes codées (rang 6 compris) **après** la transformation : un oubli de compte
  différé ou de rôle se verrait au rang 6, pas au grand livre.
- Ordre des verrous : les candidats différés en partagé après les comptes désignés (2 bis', suite) et avant
  l'exercice — compatible avec les verrous partagés de `fk_jel_account` (doc-comment de `validate_invoice`,
  `invoices.rs:2160-2177`).
- Lecture des codes : `vat_codes::find_by_id_for_company` + `vat_lines::code_lu` (`repositories/vat_lines.rs:52`,
  seule construction de `CodeLu`) pour la juridiction ; ne pas relire la juridiction autrement.

### Ce qui doit être préservé

- Créance première ligne au débit et arrondi dernière ligne de l'écriture de vente (règlement, solde, rapprochement
  et avoir les relisent positionnellement).
- Les écritures en convenu, octet pour octet (T-d6).
- L'exclusion de la contre-passation des contrôles de fond (C-4-10).
- `VAT_ROLE_DEFERRED_NOT_SUPPORTED` aux routes manuelles (code et `details` inchangés ; seul le texte change).

### Sécurité, multi-société, RBAC

Aucune route neuve ; `deferredAccounts` lu sous la société de l'utilisateur ; candidats scopés `company_id` ; aucun
identifiant d'une autre société ne peut entrer dans `details.accountIds`.

### Périmètre et découpage

Modules touchés : `kesh-core` (`accounting/vat_received.rs` neuf, `vat_lines.rs`), `kesh-db`
(`repositories/vat_received.rs` neuf, `invoices.rs`, `credit_notes.rs`, `supplier_invoices.rs`,
`invoice_settlements.rs` — lecteur de 85-1 —, `errors.rs`), `kesh-api` (`errors.rs`, `routes/vat_settings.rs`),
`kesh-i18n`, `docs/`. Quatre crates et la documentation : sous la borne de cinq modules, **aucune dérogation**.
Story non redécoupée (consigne du kickoff).

### Dépendances (à recontrôler à la validation et à l'étape 0)

- **Epic 85 (documents codés, `epic/tva-5-documents`, fiches en préparation — numérotation réelle : 85-1, 85-4a,
  85-5, 85-7a, déjà celle du fichier d'epic 87 depuis son réalignement du 2026-12-10, `8cf008c06`)** — 87-1a attend exactement :
  - **85-4a** : la validation d'une facture client écrit des lignes codées — `vat: Some(LineVat { code_id, role:
    Base|Tax, group, base_amount })`, une base par (compte, code), une ligne `tax` par code liée par `vat_group`, **sur
    le compte de TVA due de la juridiction du code** (pour `CH`, rôle `VatPayable`) — par une génération qui rend des
    `NewJournalEntryLine` (ou `GeneratedLines`) **avant** `create_in_tx`, sans l'appeler elle-même, et qui garde les
    invariants positionnels (créance, arrondi) ; **et** la branche « années non servies » (C-0-4 de l'Epic 85) écrite
    de façon à ce que 87-1a y fasse entrer le reçu par **un seul prédicat** partagé avec la condition de
    `VAT_CODE_REQUIRED` (AC-7 de 85-4a) et celle de la génération codée (AC-8), C-1a-16 — le reçu passe alors par la
    génération codée ; même attente envers 85-7a (AC-6, AC-7, AC-10) et 85-5 ;
  - **85-5** : l'avoir codé (lignes héritant du code et du groupe de la facture) et la ventilation des soldes par
    code ; le lecteur `invoice_settlements::sale_vat_lines` de **85-1**, que 87-1a étend au rôle `tax_deferred`
    (rendre le rôle de chaque ligne ; écriture « codée » si au moins une ligne `tax` **ou** `tax_deferred`) — si 85-1
    le nomme autrement, 87-1a reprend son nom ;
  - **85-7a** : la validation d'une facture fournisseur écrit des lignes codées, TVA sur `VatRecoverable` (et, pour
    une acquisition, dette sur `VatPayable`), part non déductible portée à la charge, ligne de TVA seule à base
    déclarée — même forme qu'au point 85-4a ;
  - si l'Epic 85 écrit déjà une sérialisation des lignes codées pour l'audit, AC-10 la réemploie.
- **Epic 86 (TDFN, `epic/tva-6-tdfn`)** : la génération des documents en TDFN (story 6.2) passe par les mêmes trois
  dépôts, avant `create_in_tx` ; aucune ligne de TVA ; 87-1a lui applique `appliquer_mode_recu_aux_lignes` sans rien attendre
  d'autre. Si l'Epic 86 crée un autre point d'écriture, il appelle `appliquer_mode_recu_aux_lignes`.
- **Epic 81** (sur la branche) : rang 6 de `refus_de_ligne` modifié par AC-2 (comportement nouveau sur des lignes
  que seul Kesh écrit ; l'API manuelle refuse toujours les rôles différés en forme).
- **Epic 83** (sur la branche) : le formulaire et la concordance ignorent les rôles différés — vérifié au code
  (§ Contexte), rien à changer ; **le service du formulaire pour une année en reçu (`ConsiderationNotServed`) n'est
  pas levé par 87-1a** (Q-1a-1, C-0-10) ; **83-6** retire l'ancien rapport `GET /api/v1/reports/vat` avant 87-1a
  (Q-1a-5 sans objet, vérifié à l'étape 0).
- **Epic 84** (sur la branche) : gel `VAT_PERIOD_FILED` sur `ligne_codee` (différée comprise), inchangé (C-1a-8).
- **Epic TVA-4b** : rien d'attendu par 87-1a.
- **87-1b** : affiche `deferredAccounts` (AC-11) et les messages des deux refus (clés frontend) ; écrit le chapitre
  TVA du manuel et la phrase `ecritures-comptables.tex:71-73` ; mention « TVA due au paiement » à partir de
  `GET /vat-settings/status` (`setting.consideration`, existant).
- **87-2a** : loge le calcul du transfert dans `kesh_core::accounting::vat_transfert` (module distinct, C-2a-10) ; lit le mode de
  la pièce **sur son écriture** (rôles différés présents), comme l'avoir de l'AC-7 ; reprend le lecteur étendu au
  rôle `tax_deferred` pour trouver le compte différé de chaque code.
- **87-2b** : même chose pour les factures fournisseur (deux comptes différés pour une acquisition).
- **87-3a** : la transition écrit des lignes `tax_deferred` datées d'une année en convenu (admises : AC-2, C-1a-5) ;
  son écriture est le présupposé de l'AC-7 « mode changé » ; la concordance des comptes différés (conception § 3.2)
  emploie `deferred_account_candidates` (AC-3) ou lit les rôles, à son choix.

### Project Structure Notes

- Neuf : `crates/kesh-core/src/accounting/vat_received.rs` (+ `vat_received_tests.rs` si le patron du dossier sépare
  les tests, comme `vat_form_tests.rs`), `crates/kesh-db/src/repositories/vat_received.rs`,
  `crates/kesh-db/tests/vat_received_validation.rs`.
- Modifiés : listés au § Périmètre. Aucune migration ; aucun fichier de `migrations/`, `test-schema/`,
  `migrations.sha384` ne change (vérifié au diff).

### References

- Conception finale de la TVA opposable (hors dépôt) : § 1.3, **§ 1.5**, § 1.6, § 3.2, § 9.2, § 11 (6), § 12 TVA-7.
- `droit-tva.md` § 2 (art. 39 LTVA ; art. 106-107 OTVA).
- Fichier d'epic `_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md` (noms partagés, interfaces) ;
  registre `epic-87-choix-autonomes.md` (C-0-3, C-0-6) ; fichier d'epic 85 (branche `epic/tva-5-documents`, C-0-4) ;
  fiche 85-1 (commitée sur `epic/tva-5-documents`, relue à la tête `2db787e31`) ; fiche 83-6 (retrait de l'ancien
  rapport de TVA).

## Notes de version

- ⚠️ **Changement du contrat de l'API, pour les années réglées en contre-prestations reçues seulement** : la
  validation d'une facture client, d'un avoir et d'une facture fournisseur écrit la base en `base_deferred` et la TVA
  en `tax_deferred` sur le compte de **TVA due sur créances ouvertes** (ou d'**impôt préalable sur dettes ouvertes**) ;
  refus neufs `400 VAT_DEFERRED_ACCOUNT_MISSING` et `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (un seul compte actif,
  imputable, en CHF par rôle). Rien ne change pour une année en contre-prestations convenues.
- Un avoir s'écrit dans le mode de **sa** date.
- `GET /api/v1/vat-settings` : champ `deferredAccounts` (ajout).
- Le texte de `VAT_ROLE_DEFERRED_NOT_SUPPORTED` change (le code non).

## Choix autonomes et questions produit

### Choix

- **C-1a-1** — Module pur nommé `kesh_core::accounting::vat_received` (fichier neuf) : mode de l'année, rôles différés,
  choix du compte différé, validation. Le calcul du transfert n'y entre pas : 87-2a le loge dans `vat_transfert`
  (C-2a-10, qui amende C-0-5 — deux modules purs au lieu d'un). Le pendant `kesh-db` porte le même nom. Motif : un
  module par responsabilité du reçu (réalignement sur 87-2a, validation P6).
- **C-1a-2** — **Transformation après génération**, non paramètre du générateur de l'Epic 85 : les lignes codées
  ordinaires sont générées, puis `appliquer_mode_recu` change rôles et comptes en un seul point appelé par les trois
  dépôts. Motif : ne pas dépendre de la forme interne des générateurs de l'Epic 85 (et de l'Epic 86), un seul site à
  tester, et la parité convenu/reçu des montants vraie par construction. Alternative écartée : un paramètre de mode
  dans chaque générateur (trois sites, couplage à leur signature).
- **C-1a-3** — Le compte différé se déduit du **rôle du compte d'origine** de la ligne de TVA (`VatPayable →
  VatPayableDeferred`, `VatRecoverable → VatRecoverableDeferred`), non du sens ni du genre du document : une
  acquisition (dette et déduction) et un avoir (TVA au débit) tombent juste sans cas particulier.
- **C-1a-4** — Seules les lignes d'un code de juridiction `CH` sont différées ; un code étranger (aujourd'hui en
  fixture seulement) garde ses rôles ordinaires et ses comptes `Foreign*`, et le rang 6 refuse une ligne
  `tax_deferred` d'un code étranger. Motif : `vat_years` est le réglage du décompte suisse (addendum du 2026-12-05).
- **C-1a-5** — Pas de refus « rôle différé hors année en reçu » : la transition (87-3a) et les contre-passations en
  écrivent légitimement dans une année en convenu ; le rang 6 suffit à garder le compte.
- **C-1a-6** — En reçu, le compte de TVA due (ou d'impôt préalable) des réglages reste **exigé** par la génération
  (`ConfigurationRequired` inchangé : le règlement y transférera la TVA), mais il n'est plus « écrit » à la
  validation : retiré de `generated.roles`, il n'est plus jugé par `check_written` (type, imputabilité) à ce moment —
  il le sera au règlement (87-2a/2b).
- **C-1a-7** — Avoir : le mode se lit à la date de l'avoir (C-0-6 appliqué à la pièce « avoir ») ; même mode que la
  vente → relecture des comptes et rôles de la vente (doctrine de 85-1) ; mode changé → écriture dans le mode de
  l'avoir. Motif : après la transition du 1er janvier (art. 106 OTVA), la TVA de la créance ouverte n'est plus sur
  le compte de la vente.
- **C-1a-8** — Gel : une ligne différée est une ligne codée pour `VAT_PERIOD_FILED` (règle de 84-2 inchangée), bien
  qu'elle ne compte pas au formulaire. Motif : ne pas refaire les gels (consigne de l'epic) ; le plus strict
  l'emporte ; une pièce tardive se date dans une période ouverte, comme en convenu. Alternative écartée : exempter les
  écritures entièrement différées (elles changeraient la concordance des comptes différés d'une période déposée).
- **C-1a-9** — `VAT_ROLE_DEFERRED_NOT_SUPPORTED` reste aux routes manuelles et au geste « attributs de ligne » : les
  rôles différés ne sont écrits que par Kesh (validation, transfert, transition). Seul son texte change.
- **C-1a-10** — Numéros de l'Epic 85 : 85-4a (factures client codées), 85-5 (avoirs et soldes codés, `write_off_vat` par
  code), 85-7a (factures fournisseur codées), 85-1 (lecteur de la TVA de la vente) ; le fichier d'epic 87 les porte
  depuis son réalignement du 2026-12-10 (`8cf008c06`), rien à reporter. Fiches de l'Epic 85 lues à la validation P1
  à la tête `fbd5167b1` de `epic/tva-5-documents`, relues à la validation P2 à la tête `2db787e31` (85-1 validée P2 :
  `sale_vat_lines`, AC-3 et AC-4 de 85-1 inchangés pour ce qu'en attend 87-1a ; forme codée limitée à `tax`, d'où
  l'extension au rôle `tax_deferred` par 87-1a).
- **C-1a-11** — `deferredAccounts` sur `GET /api/v1/vat-settings` (ajout), calculé par la même règle que la
  validation : l'écran (87-1b) n'a pas à reproduire la règle C-0-3 (DRY).
- **C-1a-13** — **Une seule fonction sur des lignes** : `appliquer_mode_recu_aux_lignes(&mut [NewJournalEntryLine])`
  porte toute la règle (AC-4) ; `appliquer_mode_recu` n'est que l'enveloppe des deux générateurs à `GeneratedLines`.
  Motif : l'avoir n'a pas de `GeneratedLines` (`credit_notes.rs:274`), et trois points d'appel doivent rester un seul
  site à tester (DRY, C-1a-2).
- **C-1a-14** — Le statut du réglage de l'année se lit **sans verrou** à l'étape « (2 différé) » (pour l'avoir, en (2 bis), avec les taux), comme les taux
  (doc-comment de `validate_invoice`, « fenêtre de la milliseconde ») : un changement de mode commité entre cette
  lecture et le commit de la validation peut passer ; écrit comme angle mort assumé, la transition (87-3a) étant le
  seul geste qui change le mode d'une année en cours.
- **C-1a-15** — **Avoir à mode changé, convenu à la date de l'avoir** : le refus `ConfigurationRequired` du réglage
  de TVA due se rend en (3 bis), avant le verrou partagé de (3 ter), et le compte des réglages est jugé comme les autres comptes de
  l'avoir — archivé → `CreditNoteAccountsArchived` (convention de l'avoir, `credit_notes.rs:619-633`), type et
  imputabilité par `check_written` sur le seul rôle `VatPayable`. Motif : une seule table de refus par geste (l'avoir
  nomme ses comptes archivés) ; `InactiveOrInvalidAccounts`, refus de la validation d'une facture, n'a pas cours ici.
- **C-1a-16** — **Un seul prédicat « année servie en documents codés »** (méthode effective, convenu ou reçu,
  assujettie) pour les sites de l'Epic 85 qui jugent aujourd'hui « convenu » (85-4a AC-7, AC-8, AC-9 ; 85-7a AC-6,
  AC-7, AC-10 ; 85-5) : réemployé s'il existe, extrait sinon. Motif : la raison `received` et l'exigence du code se
  retirent et s'étendent ensemble, sans qu'un site oublié laisse une pièce en reçu non codée.
- **C-1a-12** — Aucune capture d'écran : la story n'ajoute aucun contrôle visible (87-1b les prend).

### Questions produit

- **Q-1a-1** — **Tranchée (validation P1), reportée au registre en C-0-10** : le formulaire ne sert pas encore une année en reçu
  (`ConsiderationNotServed`, `vat_form.rs:407` dans `motif_d_indisponibilite`, `:398-412`). **87-1a ne la lève pas** : sans
  le transfert des deux côtés (87-2a, 87-2b) le formulaire d'une année en reçu compterait zéro. **La levée est à 87-3a**
  (dernière story serveur avant l'écran, avec la concordance des comptes différés) : elle retire la branche
  `ConsiderationNotServed` de `motif_d_indisponibilite`, adapte les tests qui l'attendent et ajoute le formulaire d'une
  année en reçu aux E2E ; 87-2a et 87-2b prouvent leurs chiffres par le calcul pur `calculer_formulaire`, sans passer par
  la route. T-a5 garde la route inchangée ici. Le registre la porte (C-0-10 : formulaire, concordance, XML
  `formOfReporting = 2` et dépôt servis au reçu par 87-3a) ; la ligne de 87-3a du fichier d'epic la nomme depuis `db59a10e8`
  (constat de la validation P2, levé à la P3).
- **Q-1a-2** — Impôt sur les acquisitions en reçu : différé comme le reste (la créance naît au paiement, art. 48
  LTVA, **non relu dans `droit-tva.md`** ni, à la validation P1, sur le texte officiel — la page n'était pas lisible
  par l'outil —, à confirmer par le décideur TVA) ; tranché ainsi en attendant. **Portée de l'incertitude** : dette et
  déduction sont différées ensemble et s'annulent (partie `VatPayableDeferred` au crédit, partie `VatRecoverableDeferred`
  au débit), donc l'écart ne porte que sur la **période** de l'impôt sur les acquisitions, jamais sur son montant net ;
  si l'article exige la période de la facture, 87-2b ne transfère pas ces deux lignes et AC-6 écrit l'acquisition en
  rôles ordinaires.
- **Q-1a-5** — Le rapport « par taux » (`GET /api/v1/reports/vat`, `vat_report.rs`) lit les factures et non les rôles :
  pour une période d'une année en reçu, sa réconciliation annoncerait `delta` à tort (inventaire des lecteurs).
  **Sans objet** dès que la story **83-6** est livrée : elle retire ce rapport (routes, calcul, rendus, écran ; rupture
  de contrat décidée par le mainteneur le 2026-12-06), et elle se développe avant l'Epic 85, donc avant 87-1a. L'étape
  0 le vérifie ; si le rapport existait encore à la release de l'Epic 87, l'angle mort serait réel : une issue
  s'ouvrirait (« on trace toujours »), sans correctif dans 87-1a (`kesh-report` hors de ses modules).
- **Q-1a-6** — **TVA d'importation en reçu** : la ligne de TVA seule à base déclarée (85-7a) est différée comme tout
  impôt préalable de l'année en reçu (AC-6, T-d9) ; le texte de loi sur le moment de la déduction de l'impôt sur
  l'importation (payé à l'administration, non à un fournisseur) n'est pas relu : à confirmer. Si elle se déduit à la
  décision de taxation quel que soit le mode, la ligne d'importation reste en rôle ordinaire (un cas d'exemption dans
  `differer`).
- **Q-1a-3** — Le code d'une ligne différée ne se corrige pas par le geste « attributs de ligne » (angle mort,
  inventaire n° 8) : dévalider puis revalider la pièce. Une issue s'ouvre au développement (« on trace toujours ») ;
  l'admettre (rôle différé accepté s'il est déjà celui de la ligne) serait une story suivante.
- **Q-1a-4** — Avoir à mode changé sans transition confirmée : Kesh écrit dans le mode de l'avoir sans avertir à la
  validation ; l'écart se lit à la concordance des comptes différés (87-3a). Un avertissement à l'émission de l'avoir
  pourrait venir de 87-3a si le mainteneur le souhaite.

### Garde de release

87-1a seule, sans 87-2a et 87-2b, ne se publie jamais : une pièce en reçu validée y garderait sa TVA sur les comptes
différés **sans que rien ne la transfère à son règlement** (le formulaire ne la compterait jamais). L'epic sort entier
(fichier d'epic) ; la branche d'intégration n'est jamais taguée entre 87-1a et 87-2b. Un règlement ou un solde passé
entre-temps sur une pièce en reçu est un état de développement, sans valeur de test.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif, à la tête de `epic/tva-7-recu` (`061a2389e`).
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 8 LOW avant remédiation (rapport
  `87-1a-validate-p1`, hors dépôt). Tous issus de la fiche d'origine, aucun recyclage. MEDIUM remédiés : (1) AC-5 et C-1a-6
  se contredisaient sur `ConfigurationRequired` — l'ordre des refus est écrit (générateur d'abord, compte différé ensuite),
  T-d14, M11 ; (2) AC-7, avoir de mode changé : la « règle de l'Epic 85 pour une ligne de TVA neuve » n'existe pas (85-1
  AC-4 retire la lecture du réglage de l'avoir) — règle écrite (compte des réglages, inverses `role_ordinaire` et
  `role_de_compte_ordinaire`, `ConfigurationRequired`, verrou, `check_written`), fonction unique sur lignes (C-1a-13), T-d8
  étendu, M10 ; (3) Q-1a-1 tranchée, la levée de `ConsiderationNotServed` est à 87-3a, T-a5 ; (4) inventaire des sites :
  la dévalidation fournisseur **supprime** les écritures (`delete_in_tx`, `supplier_invoices.rs:1926`, `:1928`), elle ne les
  contre-passe pas — AC-8, site 4 bis, T-d11 ; (5) lecteurs des comptes de TVA non inventoriés : le rapport `GET
  /reports/vat` annoncerait `delta` en reçu — table des lecteurs, Q-1a-5. LOW remédiés : précédence méthode / reçu et raison
  `received` de `VAT_DOCUMENT_NOT_CODED` (AC-8, T-d14), rang 6 / 6 bis d'une ligne `tax_deferred` étrangère (AC-2),
  numéros de l'Epic 85 périmés (C-1a-10, Dépendances), fonction d'audit des lignes nommée (AC-10), lecture du statut sans
  verrou (C-1a-14), portée de Q-1a-2 et Q-1a-6 (importation), garde de release, emplacement de `GeneratedLines`. Statut laissé
  à `drafted` (MEDIUM présents).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, sur la remédiation de la P1, `c4ee1b8a6`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 8 LOW avant remédiation (rapport `87-1a-validate-p2`, hors dépôt). Les trois MEDIUM viennent de la
  remédiation de la P1 (recyclage). MEDIUM remédiés : (1) avoir à mode changé — le compte des réglages archivé rendait
  `InactiveOrInvalidAccounts` par `check_written` « rejoignant les rôles écrits de l'avoir », alors que l'avoir n'a pas
  de rôles écrits ni d'appel à `check_written` et nomme ses comptes archivés (`CreditNoteAccountsArchived`,
  `credit_notes.rs:619-633`), et le `ConfigurationRequired` n'avait plus de site après 85-1 (AC-3 de 85-1) : refus en
  (3 bis), archivé → `CreditNoteAccountsArchived`, type et imputabilité par `check_written` sur `VatPayable` seul
  (C-1a-15), T-d8 corrigé ; (2) table des lecteurs : la commande ne cherchait que le côté TVA due et manquait
  `vat_tax_account.rs`, `exports/csv_tables.rs`, `supplier_invoices` — commande des deux côtés, lignes ajoutées ;
  (3) « retire la raison `received` en un seul endroit » : l'Epic 85 juge « convenu » à plusieurs sites (85-4a AC-7,
  AC-8, AC-9 ; 85-7a AC-6, AC-7, AC-10 ; 85-5), `VAT_CODE_REQUIRED` cité à AC-6 au lieu d'AC-7 — prédicat unique
  (C-1a-16), recensement à l'étape 0, T-d14 étendu, M12. LOW remédiés : Q-1a-1 renvoie au registre C-0-10 ; Q-1a-5 et
  la ligne du rapport `/reports/vat` sans objet une fois 83-6 livrée (vérifié à l'étape 0) ; T-a5 nomme les vraies
  routes et le test existant ; T-c2 couvre `role_ordinaire` et `role_de_compte_ordinaire` ; T-d14 couvre la facture
  fournisseur ; étape de verrou des candidats différés nommée pour la facture fournisseur et l'avoir (AC-6, AC-7) ;
  listes Markdown réindentées (AC-1, AC-2, AC-5, AC-7) ; tête de l'Epic 85 relue (`2db787e31`, C-1a-10, References).
  Statut laissé à `drafted` (MEDIUM présents).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, sur la remédiation de la P2, `77168c506`) : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 3 LOW avant remédiation (rapport `87-1a-validate-p3`, hors dépôt). Les trois MEDIUM viennent de la
  remédiation de la P2 (recyclage). MEDIUM remédiés : (1) « avant tout verrou » (C-1a-15, AC-7) et « aucun verrou pris »
  (T-d8) : l'étape (3) de l'avoir prend déjà `FOR UPDATE` sur la configuration (`credit_notes.rs`, doc-comment des
  étapes) — la règle devient « avant le verrou partagé de (3 ter) », T-d8 ne vise plus « aucun verrou » ; (2) table des
  lecteurs : `routes/company_invoice_settings.rs`, listé par la commande, n'avait pas de ligne — ajoutée ; (3) la
  restriction « n'exige plus de réglage » au seul même mode, écrite comme citation de l'AC-4 de 85-1, n'y figure pas :
  85-1 AC-4 est sans restriction — la fiche écrit l'exception (avoir à mode changé) et la signale à reprendre dans 85-1
  (rapport de la P3, non éditée). LOW remédiés : Q-1a-1 disait que la ligne de 87-3a du fichier d'epic ne nomme pas la
  levée de `ConsiderationNotServed` — elle la nomme depuis `db59a10e8` (constat de la P2 levé) ; chemin de
  `balance_sheet.rs:512` précisé (`kesh-report`). LOW non remédiés, cosmétiques : ordre d'énumération des mutations (M9
  après M12), des tests (T-a4/T-a5, T-d13 après T-d14), C-1a-12 après C-1a-16. Statut laissé à `drafted` (MEDIUM présents).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, sur la remédiation de la P3, `4d022bedd`) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 2 LOW avant remédiation (rapport `87-1a-validate-p4`, hors dépôt). Le MEDIUM vient de la remédiation de
  la P3 (recyclage). MEDIUM remédié : l'exception de l'avoir à mode changé était écrite « à porter dans 85-1 AC-4, signalé au
  rapport de la validation P3 » — demande inutile à 85-1 (une vente en rôles différés n'existe qu'à partir de 87-1a ; 85-1
  vaut tel quel à sa livraison, C-1a-10 le dit déjà) et renvoi d'une fiche à un rapport hors dépôt : 87-1a rétablit elle-même
  la lecture du réglage pour ce seul cas, et nomme les doc-comments de 85-1 (AC-5) qu'elle ré-écrit (« sauf à mode changé »,
  sonde `#525` / « angle mort tracé » non réintroduite). LOW remédiés : le pas où l'avoir lit le mode de son année n'était pas
  écrit alors que le refus de (3 bis) en dépend — sans verrou en (2 bis), avec les taux (AC-7, C-1a-14) ; T-d8 « aucun compte
  verrouillé en (3 ter) » n'était pas observable — « refus rendu avant (3 ter) : rien écrit, aucun numéro d'avoir consommé ».
  Statut laissé à `drafted` (MEDIUM présent).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A, sur la remédiation de la P4, `7075ddbd4`) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 1 LOW avant remédiation (rapport `87-1a-validate-p5`, hors dépôt). Le MEDIUM vient de la remédiation de
  la P4 (recyclage). MEDIUM remédié : la clause des doc-comments de 85-1 AC-5 visait « les doc-comments que 85-1 a
  réécrits », ce qui embrassait ceux du solde du reste (où « sauf à mode changé » serait faux) et la plage
  `company_invoice_settings.rs:1194-1204`, qui comprend la puce du solde ; elle omettait `credit_notes.rs:350-362` et
  `:510-517`, et « jamais `postable` » (`company_invoice_settings.rs:1198`), que le nouvel appel à `check_written` rend faux ;
  la citation « plus aucun angle mort tracé », lue comme texte de doc-comment, invitait à réintroduire les mots que la sonde
  de 85-1 AC-5 interdit. Liste fermée des sites de l'avoir écrite, ceux du solde déclarés inchangés. LOW remédié : la lecture
  du mode de l'avoir en (2 bis) n'était écrite que dans la branche « vente en reçu, avoir en convenu » ; elle passe en tête
  d'AC-7 (tous les cas) avec la ligne neuve du doc-comment de l'ordre des verrous. Statut laissé à `drafted` (MEDIUM présent).
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C, sur la remédiation de la P5, `179859822`) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 1 LOW avant remédiation (rapport `87-1a-validate-p6`, hors dépôt). Le MEDIUM n° 2 vient de la
  remédiation de la P5 (recyclage), le n° 1 de la fiche d'origine (reprise de 87-2a, C-2a-10). MEDIUM remédiés : (1) le
  calcul du transfert était dit logé dans `vat_received` (AC-1, Dépendances « 87-2a », C-1a-1, qui le disait partagé
  « avec 87-2a » et citait C-0-5) — la fiche 87-2a (C-2a-10, AC-1) le loge dans le module distinct `vat_transfert` ;
  réalignement de ces trois sites et de T0 ; (2) la liste fermée des sites de l'avoir (AC-7) omettait l'en-tête de
  `credit_notes.rs` aux lignes `:12-13` (« TVA due non configurés dans les réglages »), que l'exception « sauf à mode
  changé » rend fausse hors mode changé ; `:12-14` est désormais visé, pour la seule clause « TVA due ». LOW remédié :
  taux écrits « 8,1 % » et « 8,20 » en français (T-c6), décision du mainteneur du 2026-12-10 (C-0-15). Décision d'interface
  (C-0-16) : sans objet, la fiche ne décrit aucun écran ni formulaire (C-1a-12). Statut laissé à `drafted` (deux MEDIUM
  avant remédiation : une passe de plus requise).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B, sur la remédiation de la P6, `a5ab6cdf0`) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 1 LOW avant remédiation (rapport `87-1a-validate-p7`, hors dépôt). Relus au code et aux fiches liées :
  `vat_transfert` (AC-1, T0, Dépendances, C-1a-1 alignés sur C-2a-10 de 87-2a et sur le fichier d'epic), en-tête de
  `credit_notes.rs:12-14` (clause « TVA due non configurés » vraie aujourd'hui, fausse hors mode changé après 85-1), taux
  « 8,1 % » (aucune copie restante). LOW remédié : AC-7 disait que 85-1 AC-5 réécrit les doc-comments de l'avoir, or
  85-1 AC-5 ne vise que `:14` ; la réécriture de `:12-13` est précisée (à la charge de 87-1a si 85-1 ne l'a pas faite).
  Statut passé à `ready-for-dev` (aucun finding au-dessus de LOW).
