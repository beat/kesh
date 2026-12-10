# Story 87-3a : Transition convenu ↔ reçu et concordance des comptes différés — côté serveur

Status: ready-for-dev

Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7, story 7.3 de la conception ; l'écran est 87-3b).
Aucune issue. **Aucune migration.** Dépend de 87-2a et 87-2b (module du transfert, reste différé d'une pièce lu au
grand livre), de 87-1a (compte différé, C-0-3), de l'Epic 83 (formulaire 83-1, concordance 83-3a), de l'Epic 84 (gels,
dépôt) ; laisse à l'Epic 86 un point d'entrée nommé pour l'art. 107 OTVA. **Lève `ConsiderationNotServed`** (C-0-10) :
le formulaire, le XML et le dépôt servent désormais une année en contre-prestations reçues (volet F).

## Story

En tant que **comptable d'une société qui change de mode de décompte d'une année à la suivante**,
je veux **que Kesh calcule, sur les créances et les dettes ouvertes, les corrections de l'art. 106 OTVA, me les
propose, et les écrive une seule fois quand je les confirme ; que la concordance de la TVA rapproche le solde des
comptes différés des pièces ouvertes ; et que le formulaire, le XML et le dépôt servent une année en contre-prestations
reçues**,
afin que **la TVA des pièces ouvertes au changement ne soit ni imposée deux fois ni perdue, et que tout écart du
différé se voie ligne à ligne**.

## Contexte

### Ce que dit la source (recopié ; la fiche fait foi)

- Conception § 2.2 : « Convenu ↔ reçu : une période au moins ; autorisation de l'AFC pour le reçu — avertit sans date
  d'autorisation ; **propose les corrections de transition** (§ 2.3) » ; tout changement prend effet au 1er janvier ;
  « reçu et TDFN combinés — admis » (art. 82 OTVA).
- Conception § 2.3 : « Convenu → reçu, ou reçu → convenu : sur les créances et dettes ouvertes au 31 décembre, le
  transfert entre comptes différés et comptes de TVA » (art. 106 OTVA ; art. 107 OTVA en TDFN) ; principe 6 : « les
  transitions de méthode sont des propositions, que l'utilisateur confirme ».
- Droit (`droit-tva.md` § 2, paraphrase de l'art. 106 OTVA) : « du reçu au convenu : la période suivante **impose les
  créances ouvertes** et **déduit l'impôt préalable des dettes ouvertes** ; du convenu au reçu : la période suivante
  en fait **l'inverse** ; en TDFN, l'art. 107 OTVA s'applique ».
- Conception § 3.2 : la concordance liste, « en reçu, le solde des comptes différés rapproché des créances et dettes
  ouvertes ».
- Registre : **C-0-7** (écriture datée du 1er janvier de la première année du nouveau mode ; proposée une fois par
  année ; confirmée, elle se rattache à l'année, `vat_transition.posted`, et ne se repropose plus, `409
  VAT_TRANSITION_ALREADY_POSTED` ; annulation par contre-passation ordinaire ; la fiche dit comment l'écriture est
  retrouvée sans colonne neuve), **C-0-6** (mode lu à la date de la pièce ; la transition règle les pièces ouvertes),
  C-0-3 (compte différé), **C-0-10** (le formulaire, la concordance, le XML `formOfReporting = 2` et le dépôt servent
  le reçu : **cette story lève `ConsiderationNotServed`**, une fois la validation différée (87-1a) et les transferts
  (87-2a, 87-2b) en place ; elle restreint aussi `TRANSITION_ENTRIES_NOT_PROPOSED`, AC-14).

### Le sens exact de chaque correction (établi ici, C-3a-1)

Soit `N` la première année du nouveau mode, `N − 1` la dernière de l'ancien. La correction est écrite **par pièce**,
datée du **1.1.N**, sur l'état des pièces **au moment de la confirmation** (C-3a-3).

| Changement | Ventes (créances ouvertes) | Achats (dettes ouvertes) | Suite de la pièce |
|---|---|---|---|
| **convenu → reçu** | La TVA de la part encore due, déjà déclarée à la facturation en convenu, est **retirée** de la TVA due et portée au compte différé : `D TVA due` (`tax`, code, base déclarée) / `C compte différé` (`tax_deferred`, même code, base déclarée) ; code sans impôt : `D compte de produit` (`base`) / `C même compte` (`base_deferred`). Au formulaire de la première période de `N` : diminution (235 et 3xx réduits, règle existante d'une base au débit). | L'impôt préalable de la dette ouverte, déjà déduit, est **repris** et porté au différé : `D compte différé` (`tax_deferred`) / `C impôt préalable` (`tax`, base déclarée) — 400/405 réduits. | La pièce a désormais un **reste différé** (les lignes de transition) : son règlement en `N` transfère la TVA (87-2a, 87-2b), qui est alors déclarée **une seconde fois, après avoir été retirée une fois** : déclarée une seule fois au total, au paiement. |
| **reçu → convenu** | La TVA encore différée de la créance ouverte est **imposée** : transfert du reste entier, `D compte différé` (`tax_deferred`) / `C TVA due` (`tax`, base déclarée) — la forme exacte d'un transfert de 87-2a ; reclassement `base_deferred → base` pour un code sans impôt. Formulaire de la première période de `N` : 200 et 3xx. | L'impôt préalable différé de la dette ouverte est **déduit** : `D impôt préalable` (`tax`) / `C compte différé` (`tax_deferred`). | Le reste différé de la pièce tombe à zéro : son règlement en `N` n'écrit **aucun** transfert (87-2a, AC-7, par le grand livre), la TVA ayant été déclarée au 1.1.N. |

*Sans double imposition ni perte* (§ Tests prescrits, premiers cas d'intégration) : sur la vie de chaque pièce, la somme des lignes `tax`
comptées au formulaire égale la TVA de la part réellement encaissée (ventes) ou payée (achats), plus — pour une pièce
de `N − 1` en convenu — la TVA déclarée en `N − 1` sur la part payée avant le changement. Une perte ou un escompte en
`N` après convenu → reçu s'éteint sans rien déclarer (`Eteinte`, 87-2a) : retirée au 1.1.N, la TVA de la part perdue
n'est déclarée qu'une fois, en `N − 1`, puis retirée — net nul, comme il se doit.

### Ce qu'est le code aujourd'hui (lu au worktree, `7704d5079`)

- **Réglages par année** : `vat_years.consideration` (`VatConsideration { Agreed, Received }`,
  `kesh-core/src/accounting/vat_settings.rs:166`) ; lecture `vat_settings::load_for_company` /
  `find_year_for_company` (`kesh-db/src/repositories/vat_settings.rs:54`, `:340`). À l'enregistrement d'un réglage
  qui change de méthode ou de mode, l'avertissement **`TRANSITION_ENTRIES_NOT_PROPOSED`** (Information) est émis
  (`vat_settings.rs:1010-1016` du cœur) ; l'Epic 86 (86-8, AC-11, `86-8-transitions-methode.md`) le resserre au seul
  changement de **mode** et laisse à l'Epic 87 de le retirer (son D-9).
- **L'Epic 86 crée `crates/kesh-core/src/accounting/vat_transitions.rs`** (86-8, transitions de **méthode**, route
  `GET /api/v1/vat-settings/years/{year}/transitions`, sans route d'écriture). Cette fiche **ne prend pas ce nom** :
  module `vat_mode_transition.rs` (C-3a-6), pour qu'aucune fusion ne crée deux fois le même fichier.
- **Le reçu est aujourd'hui refusé au formulaire** (C-0-10) : `MotifFormulaireIndisponible::ConsiderationNotServed`
  (`kesh-core/src/accounting/vat_form.rs:337`, `ALL` `:346`, `as_str` `:357`), rendu par `motif_d_indisponibilite`
  (`:398-412`, branche `:406-408`, après la méthode et avant l'inscription) ; consommé par le formulaire
  (`kesh-api/src/services/formulaire_tva.rs:125`), la liste des périodes (`:255`) et la concordance annuelle
  (`services/concordance_annuelle.rs:153`) ; message `errors.rs:2772` (clé `error-vat-form-unavailable-consideration-not-served`) ;
  front `vat-form.types.ts:22`, `VatFormScreen.svelte:601` (87-3b). **Le reste est déjà prêt** : le formulaire ignore les
  rôles différés (`vat_form.rs:973-974`, `:1207`, `:1534`) et compte une ligne `tax` à base déclarée (`:1670-1760`) ; le XML
  mappe `Received` sur `formOfReporting = 2` (`kesh-api/src/services/vat_xml.rs:685-688`, `kesh-vat/src/model.rs:85-100`,
  test « inatteignable aujourd'hui » `services/vat_xml_tests.rs:238-244`) ; le dépôt recopie le mode dans l'instantané
  (`kesh-db/src/repositories/vat_returns.rs:339`, `services/depots_tva.rs:865`). Tests qui attendent le refus :
  `vat_form_tests.rs:300-320` (cœur), `kesh-api/tests/vat_form_e2e.rs:380-400`, `:428-432`, `:434-436`,
  `kesh-api/tests/vat_concordance_e2e.rs:773` (AC-19).
- **Le reste différé d'une pièce** : `vat_transfert::restes_de_la_piece_in_tx(PieceRef)` et le point d'entrée vide
  `sources_de_transition(tx, company_id, PieceRef) -> Vec<i64>` (87-2a, AC-6 ; 87-2b, AC-2), que cette story remplit.
- **La concordance** (83-3a) : calcul pur `vat_concordance::concorder` (`kesh-core/src/accounting/vat_concordance.rs:
  607`), réponse `ConcordanceTva { period, status, form, ledger, difference, discrepancies,
  designated_account_mismatches }` (`:330-339`), lecture `kesh-db/src/repositories/vat_concordance.rs:48`
  (`lignes_de_concordance`, comptes `VatPayable`/`VatRecoverable` seulement — les comptes différés n'y sont **pas**),
  service `kesh-api/src/services/concordance_tva.rs:36` (`concordance_tva`, un seul instantané de lecture, appelé par
  `concordance_tva_rapport`, `services/rapports.rs:1038`), route `GET /api/v1/vat-periods/{year}/
  {period}/concordance` (`kesh-api/src/lib.rs:1487`, `routes/vat_periods.rs:99`). `StatutConcordance` est une liste
  fermée de trois valeurs (`vat_concordance.rs:209-219`) : on ne l'élargit pas (C-3a-9).
- **Retrouver une écriture par l'audit** : précédent `grouped_settlements::group_size_at_payment` et
  `detached_debt_lines` (`grouped_settlements.rs:~1705-1760`), qui lisent `audit_log.details_json` par `JSON_VALUE`
  pour retrouver ce que le grand livre ne relie pas (« la seule trace qui en reste »).
- **Routes d'écriture comptable** : montées dans le bloc « Admin + Comptable ; clé `read-write` »
  (`lib.rs:~740-800`, p. ex. `/api/v1/vat-returns`) ; lectures dans `authenticated_routes` (`lib.rs:~1465-1530`).
  Registre des routes mutantes : `kesh-api/tests/audit_route_registry.rs` ; bloc des refus aux clés d'administration :
  `admin_pat_denied_e2e.rs` ; garde des dates reçues : `dates_recues_garde.rs`. Libellés d'audit :
  `kesh-api/src/audit_labels.rs:~264-270` et `audit-log-action-…` des catalogues (`messages.ftl:5980`).

## Acceptance Criteria

### A. Le calcul pur (`kesh-core`)

1. **AC-1 — Module `crates/kesh-core/src/accounting/vat_mode_transition.rs`** (tests `vat_mode_transition_tests.rs`),
   sans I/O. Types (noms fixés au développement) :
   - `SensTransition { ConvenuVersRecu, RecuVersConvenu }` ; `fn sens_de_la_transition(n_moins_1: Option<&ReglageAnnee>,
     n: Option<&ReglageAnnee>) -> Result<SensTransition, NonApplicable>` avec `NonApplicable { AnneeNonReglee(i32),
     MemeMode, MethodeForfaitaire }` — `MethodeForfaitaire` dès que l'une des deux années n'est pas en méthode
     effective (art. 107 OTVA, Epic 86 ; AC-3) ;
   - `PieceOuverte { piece: PieceRef, label, du: Decimal, ttc: Decimal, ventes: Vec<LigneDeLaPiece>, restes:
     RestesDifferes }` — `ventes` : les lignes codées `tax` et `base` de l'écriture d'origine (convenu), par code et
     compte ; `restes` : le reste différé lu par 87-2a ;
   - `fn proposer(sens, pieces: &[PieceOuverte], comptes: ComptesCibles) -> Proposition`, `Proposition { pieces:
     Vec<CorrectionDePiece>, ignorees: Vec<PieceIgnoree> }`, `CorrectionDePiece { piece, parts_imposees, parts_sans_impot
     }` (types de 87-2a), `PieceIgnoree { piece, motif: MotifIgnore }` ;
   - `ComptesCibles { tva_due, impot_prealable, differe_vente, differe_achat: Option<i64> }` — les comptes **résolus**
     par `kesh-db` (AC-6), `None` quand la résolution refuse ; `fn comptes_requis(sens, &Proposition) -> ComptesRequis {
     tva_due, impot_prealable, differe_vente, differe_achat: bool }` dit lesquels la proposition exige (par côté et par
     part imposée, AC-6). Les **montants** des parts ne dépendent d'aucun compte cible : `proposer` les calcule toujours ;
     un compte cible non résolu laisse seulement sans compte les lignes qui l'emploient (C-3a-16).
2. **AC-2 — Les parts, par sens** :
   - `RecuVersConvenu` : pour chaque pièce dont le reste est non nul, `vat_transfert::calculer_transfert` avec
     `regle = du_avant = du`, `Issue::Encaissee` — le reste **entier** (réemploi, aucune formule neuve) ; le compte de
     TVA due ou d'impôt préalable désigné n'est lu que pour une pièce qui porte une **part imposée** (87-2a, AC-10) :
     une pièce aux seuls codes sans impôt appelle `lignes_de_transfert` sans compte de TVA ; reste vide →
     pièce absente ; incohérence (AC-4 de 87-2a) → `PieceIgnoree { motif: ResteIncoherent }` (la proposition se fait
     quand même pour les autres pièces ; l'écart se voit à la concordance, AC-12).
   - `ConvenuVersRecu` : pour chaque pièce sans reste différé (`restes` vide ou nul, 87-2a AC-6 : aucune ligne différée non soldée), à lignes codées : par code, impôt `=
     vat::prorata_au_centime(impôt du code, du, ttc)` et base `= prorata_au_centime(base du code, du, ttc)` (la part
     **encore due**, AC-2 de 87-2a ; facture fournisseur ouverte : `du = ttc`, parts entières) ; code sans ligne `tax`
     : part de base par compte, même formule. Les lignes sont **l'inverse** d'un transfert (C-3a-2) : celles de
     `lignes_de_transfert` (87-2a, AC-8) dont le **débit et le crédit sont échangés**, rôles, codes, groupes et bases
     déclarées inchangés (aide `inverser_lignes`, `kesh-db`, un seul site) ; la TVA est retirée **du compte de la ligne
     `tax` d'origine** (`ventes` porte le compte de chaque ligne), non du compte désigné d'aujourd'hui, pour que le
     solde de chaque compte de TVA reste juste si la désignation a changé depuis (un compte de rôle `VatPayable` ou
     `VatRecoverable` par le rang 6). `lignes_de_transfert(transfert, cote, compte_tva_id, premier_groupe)` ne prend
     qu'**un** compte de TVA : les parts imposées de la pièce sont regroupées par le compte de leur ligne `tax`
     d'origine et la fonction est appelée **une fois par compte** (le plus souvent un seul), le `premier_groupe` de
     chaque appel étant le groupe suivant rendu par le précédent ; les parts sans impôt passent dans le premier appel ;
     une pièce **sans aucune part imposée** n'appelle la fonction qu'une fois, **sans compte de TVA** (`compte_tva_id`
     absent : ses parts sans impôt n'en lisent aucun) (C-3a-15). Pièce sans ligne
     codée (antérieure à l'Epic 85, ou année non servie) → `PieceIgnoree { motif: NonCodee }` (à recoder d'abord,
     Epic 82) ; pièce qui a déjà un reste différé non nul (transition déjà passée, ou pièce écrite en différé) →
     `PieceIgnoree { motif: DejaDifferee }`.
   - Une part dont l'impôt ou la base arrondit à zéro n'est pas rendue (même règle que 87-2a) ; une pièce sans aucune
     part non nulle n'est pas proposée.
3. **AC-3 — Art. 107 OTVA (TDFN), point d'entrée nommé.** `fn transition_art_107(...) -> NonServi` déclarée dans le
   module, documentée « Epic 86 » ; `sens_de_la_transition` rend `MethodeForfaitaire` quand `N − 1` ou `N` n'est pas
   en méthode effective : aucune proposition, la route le dit (AC-6). L'Epic 86 branche son calcul derrière ce nom.
4. **AC-4 — Empreinte de la proposition.** `kesh-core` n'a pas `sha2` (vérifié : `sha2` figure aux `Cargo.toml` de
   `kesh-db`, `kesh-api`, `kesh-qrbill`) : le module pur rend `fn forme_canonique(sens: SensTransition, date: NaiveDate, proposition: &Proposition, comptes:
   &ComptesCibles) -> String` (la `Proposition` ne porte ni le sens, ni la date, ni les comptes : ils sont des paramètres ; pièces
   triées (genre, id), parts triées (code, compte), montants à quatre décimales, sens et date ; parmi les `comptes`, ceux
   que `comptes_requis(sens, proposition)` exige seulement, un compte exigé non résolu écrit `-`) ; **l'empreinte est le
   SHA-256 hexadécimal de cette chaîne**, calculé dans `kesh-api` (service de la route, un seul site pour la `GET` et la
   `POST`). Une proposition identique rend la même empreinte ; tout montant, pièce, compte de part, compte exigé, sens ou
   date changé la change ; un compte non exigé changé ne la change pas (tests unitaires).

### B. La lecture et l'écriture (`kesh-db`)

5. **AC-5 — Dépôt `crates/kesh-db/src/repositories/vat_mode_transitions.rs`** :
   - `pieces_ouvertes_in_tx(tx, company_id, n_moins_1) -> Vec<PieceOuverte>` : factures client `validated` datées au
     plus du 31.12.`N − 1` dont le reste dû **actuel** (`invoice_settlements::amount_due`) est positif ; factures
     fournisseur `open` datées au plus du 31.12.`N − 1` ; lignes de l'écriture d'origine lues bornées par
     `je.company_id` ; `restes` par `restes_de_la_piece_in_tx` (87-2a), **appelée seulement pour une pièce dont le
     reste dû est positif** (les candidates filtrées d'abord ; aucune lecture de reste pour une pièce soldée).
     **Sous `FOR UPDATE`** quand l'appelant est la
     `POST` (paramètre `verrouiller: bool`, AC-7 étape 3) : les factures client puis les factures fournisseur, **par id
     croissant** dans chaque famille. Lecture en lot (pas de N+1 : une requête par
     famille et une pour les lignes, découpées par 500 comme `document_owners`).
   - `transition_active_in_tx(tx, company_id, n) -> Option<TransitionPassee>` : la dernière entrée d'audit
     `vat_transition.posted` de la société pour l'année `n` (`entity_type = 'vat_year'`, `entity_id = n`,
     filtre sur la paire, `audit_log.rs:89-97`), avec la liste `entries[]` de ses détails ; **active** si au moins une
     de ses écritures existe encore et n'est pas contre-passée (`journal_entries.reverses_entry_id`), C-3a-5.
   - `sources_de_transition(tx, company_id, piece)` (le point d'entrée de 87-2a, **rempli ici**) : les écritures
     `entries[].journalEntryId` de toutes les entrées `vat_transition.posted` de la société dont `pieceKind`/`pieceId`
     désignent la pièce, plus leurs contre-passations (écritures dont `reverses_entry_id` est l'une d'elles) ; une
     écriture supprimée disparaît d'elle-même. Lecture par `JSON_TABLE` ou `JSON_SEARCH` bornée par `company_id` et
     `action`, patron `group_size_at_payment` (C-3a-4).
6. **AC-6 — `GET /api/v1/vat-transitions/{year}`** (`crates/kesh-api/src/routes/vat_transitions.rs`, neuf ; `year` =
   `N`, lu par `annee_du_chemin`). Tout rôle, clés d'API comprises (lecture). Aucune écriture, aucune trace. `200` :
   ```json
   {
     "year": 2027, "direction": "agreed_to_received" | "received_to_agreed" | null,
     "reason": null | "year_not_set" | "previous_year_not_set" | "same_consideration" | "net_tax_rate_epic_86",
     "entryDate": "2027-01-01",
     "posted": null | { "postedAt", "postedBy", "entries": [{ "journalEntryId", "entryNumber", "pieceKind", "pieceId" }] },
     "proposal": {
       "fingerprint": "…",
       "pieces": [{ "kind": "invoice" | "supplierInvoice", "id", "label", "due",
                    "lines": [{ "accountId", "accountNumber", "debit", "credit",
                                "vat": { "codeId", "role", "group", "baseAmount" } }] }],
       "ignored": [{ "kind", "id", "label", "reason": "not_coded" | "already_deferred" | "inconsistent_remaining" }],
       "totals": { "taxDue": "…", "inputTax": "…" }   // signés, voir ci-dessous
     },
     "blockers": [ … ]
   }
   ```
   `proposal` est `null` quand `reason` ou `posted` n'est pas `null` ; `entryDate` est servi dans tous les cas. **`posted` est servi dès qu'une transition est
   active pour l'année (AC-5), quel que soit `reason`** : une transition passée reste visible quand le mode a changé de
   nouveau depuis (`direction` est alors `null`, `reason` dit pourquoi aucune proposition n'est faite). **Signe des
   `totals`** (chaînes à deux décimales) : `taxDue` = Σ (crédit − débit) des lignes `tax` des factures client de la
   proposition, `inputTax` = Σ (débit − crédit) des lignes `tax` des factures fournisseur — **positifs** pour
   `received_to_agreed` (TVA imposée, impôt préalable déduit), **négatifs** pour `agreed_to_received` (TVA retirée,
   impôt préalable repris) ; `"0.00"` pour un côté sans pièce. Une ligne dont le compte cible n'est pas résolu (blocker
   de compte ci-dessous) est servie avec `accountId` et `accountNumber` à `null` : l'aperçu reste lisible (C-3a-16).
   `blockers` (liste close, ordre fixe, calculés à
   la lecture, chacun = un refus que le `POST` rendrait ; d'autres refus de la création d'écriture — compte d'une pièce
   gelé ou archivé depuis, compte de TVA désigné d'un type contraire (`400 DESIGNATED_ACCOUNT_WRONG_TYPE`),
   `VAT_DEFERRED_BALANCE_INCONSISTENT` — ne se voient qu'au `POST`) :
   `year_not_started` (la date du jour, de Zurich, précède le 1.1.N : voir C-3a-12 ; lue sur l'horloge de l'état,
   trait `Horloge` de `kesh-core/src/horloge.rs`, par `aujourd_hui()` de la poignée, `services/poignees.rs:62` ; le test
   monte une `HorlogeFixe`), `vat_payable_account_missing` et
   `vat_recoverable_account_missing` (les comptes de TVA due et d'impôt préalable désignés, relus par
   `vat_account_for_transfer` de 87-2a, **pour `RecuVersConvenu` seulement**, et chacun **seulement si la proposition
   porte une pièce de son côté qui a une part imposée** — factures client pour le premier, fournisseur pour le second :
   `ConvenuVersRecu` retire la TVA du compte de la ligne d'origine, AC-2, et une pièce aux seuls codes sans impôt
   n'en lit aucun, AC-2), `deferred_account_missing`,
   `deferred_account_ambiguous` (le choix de C-0-3, par `choisir_compte_differe` de 87-1a, pour `ConvenuVersRecu`,
   **par côté** — rôle `VatPayableDeferred` pour les factures client, `VatRecoverableDeferred` pour les factures
   fournisseur — et **seulement si la proposition porte, de ce côté, une part imposée** : une part sans impôt reste sur
   son compte de base, C-0-4, sans compte différé),
   `fiscal_year_unavailable` (aucun exercice ouvert au 1.1.N), `period_filed` (la période qui contient le 1.1.N est
   déposée et non rouverte, `vat_returns::find_current_for_period`) — ces deux-là **seulement quand la proposition porte au
   moins une pièce** : une proposition vide n'écrit rien, la `POST` rend `200` (AC-7 étape 4) —, `not_registered_at_date`
   (toujours, même proposition vide : la `POST` le refuse avant tout calcul, AC-7 étape 2).
7. **AC-7 — `POST /api/v1/vat-transitions/{year}`**, corps `{ "proposalFingerprint": "…" }`. Administrateur et
   Comptable ; clé `read-write` (bloc des routes d'écriture comptable). Dans **une** transaction :
   1. verrou d'une sentinelle : `vat_years` de `(company_id, N)` `FOR UPDATE` (sérialise deux confirmations et un
      changement de réglage concurrent) ;
   2. `reason` non nul → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details { reason }` ; puis le blocker `not_registered_at_date` (sans `reason` de la `GET`) → même refus, `details { reason: "not_registered_at_date" }` (C-3a-17) ; puis `year_not_started` →
      `409 VAT_TRANSITION_NOT_YET_DUE`, `details { year, entryDate }` (C-3a-12) ; transition active (AC-5) → `409
      VAT_TRANSITION_ALREADY_POSTED`, `details { year, entries }` ;
   3. **verrou des pièces** : les pièces de la proposition lues `FOR UPDATE` (AC-5, `verrouiller`), les factures client
      puis fournisseur, par id croissant — le verrou que chaque chemin de règlement prend déjà sur sa facture (87-2a,
      AC-11 ; 87-2b) : un règlement concurrent **attend** la fin de la confirmation et lit alors la transition
      (`sources_de_transition`), au lieu de s'écrire sur un reste sans elle (TVA retirée au 1.1.N et jamais redéclarée, ou
      déclarée deux fois) ; un règlement qui a commité avant le verrou change l'empreinte (étape 4) ;
   4. proposition recalculée sous les verrous ; empreinte différente → `409 VAT_TRANSITION_PROPOSAL_CHANGED`, `details {
      year }` (l'écran relit, C-3a-7) ; proposition vide → `409 VAT_TRANSITION_PROPOSAL_CHANGED` aussi si l'empreinte
      reçue n'est pas celle du vide, sinon `200` sans écriture ni trace ;
   4-bis. **comptes cibles** : un compte que `comptes_requis` exige et qui n'est pas résolu rend le refus de sa
      résolution, rien d'écrit — compte différé : `400 VAT_DEFERRED_ACCOUNT_MISSING` / `400
      VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (87-1a, AC-12, `details.accountRole`) ; compte de TVA due ou d'impôt préalable
      (accesseur `vat_account_for_transfer` de 87-2a) : `400 CONFIGURATION_REQUIRED` ou `400
      DESIGNATED_ACCOUNT_WRONG_TYPE` (`details { rejected: [{ accountId, accountNumber, setting, expectedType, actualType }] }`, 87-2a AC-12) ; un compte non exigé n'est pas lu (C-3a-15, C-3a-16) ;
   5. **une écriture par pièce** (C-3a-4), datée du 1.1.N, journal OD, exercice du 1.1.N, acteur de la requête (clé
      d'API comprise : la trace `journal_entry.created` de chacune la nomme), libellé normalisé « Transition TVA {N}
      (art. 106 OTVA) — {pièce} », lignes de la proposition (forme de 87-2a, `lignes_de_transfert`, inversées pour
      `ConvenuVersRecu`), par `journal_entries::create_in_tx` (tous les gels : exercice, verrou de période, `409
      VAT_PERIOD_FILED`, `ACCOUNT_FROZEN` ; contrôles de l'Epic 81) ; l'exercice du 1.1.N est cherché **une fois, avant la première écriture**, par `fiscal_years::find_open_covering_date(...).ok_or(DbError::FiscalYearInvalid)` (le patron de `credit_notes.rs:643` : `create_in_tx` reçoit l'identifiant de l'exercice, il ne le cherche pas) : aucun exercice ouvert au 1.1.N rend `400 FISCAL_YEAR_INVALID` (blocker `fiscal_year_unavailable`) ; une période déposée `409 VAT_PERIOD_FILED` (blocker `period_filed`) — le premier refus annule **tout** (C-3a-8 : une
      transition à moitié écrite laisserait l'année à moitié corrigée) ;
   6. audit `vat_transition.posted` (une entrée, `entity_type = 'vat_year'`, `entity_id = N`, acteur clé comprise) :
      `{ year, direction, fingerprint, entries: [{ journalEntryId, pieceKind, pieceId }], totals, ignored }` ;
   7. réponse `201` : la vue de l'AC-6 relue dans la transaction (`posted` rempli).
   Rejouée sur interblocage (`retry_app_on_deadlock`, patron des routes de décompte ; l'ordre des verrous est celui de
   l'étape 3, suivi de l'exercice du 1.1.N, lu `FOR UPDATE` par `find_open_covering_date` à l'étape 5
   (`fiscal_years.rs:1021`) : un chemin qui prend l'exercice avant la facture peut s'interbloquer avec la `POST`, d'où le rejeu) ; ajoutée au registre des routes
   mutantes (`audit_route_registry.rs`, statut « tracée », rejeu déclaré), au bloc de `admin_pat_denied_e2e.rs` si la
   route y relève, et à `dates_recues_garde.rs` si elle reçoit une date (elle n'en reçoit pas : l'année est dans le
   chemin ; le dire au test si la garde l'exige).
8. **AC-8 — Annulation** (C-0-7) : par la contre-passation ordinaire de chaque écriture
   (`POST /journal-entries/{id}/reverse`, datée du jour ou de l'origine selon la route existante). Une transition dont
   toutes les écritures sont contre-passées ou supprimées n'est plus active : la `GET` la propose de nouveau, la `POST`
   l'accepte (C-3a-5). Une écriture de transition n'appartient à aucune pièce (`document_owners` ne la voit pas) : elle
   se modifie et se supprime comme une écriture saisie, sous les gels ; le reste des pièces suit le grand livre (87-2a,
   AC-6) — angle mort assumé A-5. ⚠️ **Contre-passer la transition d'une pièce que des règlements ont suivie** (convenu
   → reçu : un transfert a été écrit ; reçu → convenu : le règlement n'a rien transféré) fausse la TVA — double
   imposition dans le premier cas, TVA perdue dans le second : angle mort assumé **A-7**, que le manuel écrit (« annuler
   la transition avant tout règlement des pièces ») et que la concordance montre (`negative_remaining`,
   `closed_piece_remaining`, AC-13) ; le chemin que prescrit l'AC-11 ne s'y expose pas, les gestes qu'il couvre
   exigeant une pièce sans règlement en cours.

### C. La suite d'une pièce transitionnée — inventaire clos des gestes

9. **AC-9 — Règlement et paiement** : aucun code neuf — 87-2a et 87-2b lisent le reste au grand livre, transition
   comprise (`sources_de_transition`). Tests : convenu → reçu, règlement partiel puis total en `N` (transfert, différé
   à zéro) ; reçu → convenu, règlement en `N` (aucun transfert).
10. **AC-10 — Solde d'une pièce transitionnée** (`write_off_invoice`, chemin S2 de 87-2a) :
    - convenu → reçu (reste non nul) : escompte et perte → `Issue::Eteinte` (87-2a, inchangé) ;
    - **reçu → convenu** (écriture de vente en rôles différés, reste nul) : escompte et perte corrigent la TVA **sur le
      compte de TVA due** où la transition l'a portée — la forme de 85-5 (lignes `tax` au débit, base déclarée, 235),
      avec le compte de TVA due relu par l'accesseur de 87-2a, `company_invoice_settings::vat_account_for_transfer(conn,
      company_id, DesignatedRole::VatPayable)` (AC-10 de 87-2a, C-2a-11, verrou partagé), **au lieu** du compte de TVA lu sur
      l'écriture de vente (qui est le compte différé, où une ligne `tax` est refusée). Règle de choix dans S2 : reste
      non nul → `Eteinte` ; reste nul **et** écriture de vente à lignes différées → 85-5 avec compte de TVA due des
      réglages ; sinon → 85-5 tel quel. Test : escompte en `N` d'une facture de `N − 1` en reçu transitionnée.
11. **AC-11 — Gestes qui contre-passent l'écriture d'origine d'une pièce transitionnée** : l'avoir
    (`credit_notes::create_credit_note`), la dévalidation d'une facture (`invoices::unvalidate`, `:1647`),
    l'annulation d'une facture fournisseur ouverte (`supplier_invoices::cancel_in_tx`) et son repassage en brouillon
    (`unvalidate_in_tx_with_policy`). Chacun défait l'écriture d'origine dans **son** mode : sur une pièce dont la
    transition est passée, il laisserait la TVA corrigée deux fois (convenu → reçu : TVA due débitée par la
    contre-passation **et** par la transition) ou jamais (reçu → convenu : différé contre-passé, TVA due imposée au
    1.1.N gardée). **Refus de certitude** : `409 VAT_TRANSITION_POSTED_FOR_PIECE`, `details { pieceKind, pieceId,
    journalEntryIds }`, quand la contribution de la transition au reste de la pièce est non nulle
    (`sources_de_transition` non vide et de somme non nulle). Le chemin : contre-passer d'abord l'écriture de
    transition de la pièce (AC-8), puis le geste. Motifs ajoutés aux fonctions de motifs existantes (une seule
    fonction pour lire et refuser) : `UnvalidationBlocker` (client), `SupplierUnvalidationBlocker`,
    `SettlementCancelBlocker` (annulation fournisseur, `supplier_invoice_cancel_blocker`), garde de l'avoir
    (`credit_notes.rs:~444-460`, à côté de la garde 25-4-a). C-3a-10.
12. **AC-12 — Inventaire des gestes sur une pièce transitionnée** (fermé ; chacun résolu ou angle mort) :

    | Geste | Traitement |
    |---|---|
    | règlement client S1-S4, paiement fournisseur P1-P2 | résolu par 87-2a/87-2b (reste au grand livre) |
    | annulation d'un règlement ou paiement, dé-rapprochement | résolu (contre-passation recopiée) |
    | solde : escompte, perte, frais, arrondi | résolu — AC-10 |
    | avoir, dévalidation, annulation fournisseur ouverte, repassage en brouillon | refusés — AC-11 |
    | annulation fournisseur payée | refusée par 87-2b (AC-9 de 87-2b) si le paiement porte un transfert ; reçu → convenu : le paiement n'en porte pas, l'annulation contre-passe l'achat différé → refusée ici par AC-11 (contribution de transition non nulle) |
    | modification, suppression, recodage de l'écriture de transition | angle mort A-5 : permis sous les gels ; le reste suit le grand livre ; la concordance le montre (AC-13) |
    | contre-passation de la transition d'une pièce que des règlements ont suivie | angle mort A-7 : permis ; double imposition (convenu → reçu) ou TVA perdue (reçu → convenu) ; la concordance le montre (AC-13), le manuel l'écrit |
    | règlement daté de `N − 1` créé ou annulé **après** la confirmation | angle mort A-6 : la transition reste celle de la confirmation ; le reste de la pièce suit le grand livre et le dernier règlement solde le différé ; l'écart éventuel au 1.1.N se voit à la concordance |
    | pièce datée de `N − 1` **validée après** la confirmation (facture de décembre validée en janvier) | angle mort **A-10** : hors transition, qui ne se repropose pas tant qu'elle est active (C-3a-5) ; aucune double imposition ni perte — sa TVA est déclarée une fois, selon le mode de sa date (en `N − 1` en convenu ; au règlement en reçu, par le transfert de 87-2a) — mais à une autre période que celle de l'art. 106 OTVA ; invisible à la concordance (la pièce ouverte explique ses lignes) ; le manuel recommande de valider les pièces de `N − 1` avant de confirmer, ou, tant qu'aucune pièce transitionnée n'est réglée (A-7), de contre-passer la transition et de la reconfirmer |
    | pièces réglées entre le 1.1.N et la confirmation | **résolu par construction** (C-3a-3) : reçu → convenu, le règlement a transféré le reste (87-2a) et la pièce n'est plus proposée ; convenu → reçu, la part réglée n'est pas retirée (seule la part encore due l'est), déclarée une fois en `N − 1` |

### D. La concordance des comptes différés

13. **AC-13 — Bloc `deferredAccounts` de la concordance d'une période** (`GET /api/v1/vat-periods/{year}/{period}/
    concordance`) : **ajouté** à `ConcordanceTva` (champ facultatif, sérialisé seulement quand il est présent : la
    réponse d'une société sans compte différé ne change pas), présent quand l'année de la période est en reçu **ou**
    qu'un compte de rôle `VatPayableDeferred`/`VatRecoverableDeferred` a un solde non nul à la fin de la période.
    Calcul pur `vat_concordance::concorder_les_differes(e: &EntreeDifferes) -> Result<ConcordanceDifferes,
    InvariantConcordance>` (même module que 83-3a, la même liste fermée d'invariants élargie d'une variante si besoin) :
    - `asOf` = fin de la période ; `accounts[]` : par compte différé, `{ accountId, number, name, balance, openPieces,
      difference }` (`balance` : solde des lignes datées au plus `asOf`, sens du côté ; `openPieces` et `difference`
      définis ci-dessous, **par compte**, dans cet objet) ;
    - `openPieces` : `Σ` des restes **positifs**, par compte différé, des **unités** ouvertes — une unité est une
      pièce, ou plusieurs pièces qui partagent une écriture de règlement (groupe) ; ouverte = reste dû à `asOf` positif
      (règlements datés au plus `asOf`) ; restes calculés par la règle de 87-2a sur les seules lignes datées au plus
      `asOf` ; **la partie négative d'un reste d'unité ouverte n'entre pas dans `openPieces`** : elle est l'écart
      `negative_remaining` (C-3a-14) ;
    - `discrepancies[]` (liste fermée de genres, `kind`) : `unattributed_line` (ligne d'un compte différé dans une
      écriture d'aucune pièce ni transition — saisie, écriture modifiée), `closed_piece_remaining` (unité soldée à
      `asOf` dont le reste n'est pas nul), `negative_remaining` (unité ouverte dont un reste est de sens contraire : `amount` = la partie négative, signée comme
      le solde du compte),
      `reversed_after_date` (écriture d'une pièce dont la contre-passation est postérieure à `asOf` — le règlement a
      été annulé après la période) ; chacune `{ kind, accountId, amount, entryId?, lineId?, pieces?: [{kind, id}] }` ;
      une paire écriture/contre-passation sans pièce, toutes deux au plus `asOf`, s'annule et n'est pas listée ;
    - `difference = Σ balance − Σ openPieces` par compte ; **invariant exact** : `difference = Σ amount` des écarts
      du compte (les quatre genres, `negative_remaining` compris, par l'exclusion ci-dessus) — sinon
      `InvariantConcordance`, un bug, jamais un écart ;
    - **Nature du rapprochement** (C-3a-14) : le bloc vérifie que **chaque ligne d'un compte différé s'explique par une
      pièce ouverte, une transition ou un règlement**, que **toute pièce soldée a un reste nul** et qu'**aucun reste
      n'est de sens contraire** ; il ne recalcule pas la TVA différée attendue d'une pièce ouverte à partir de son
      reste dû (le prorata `du / ttc` ne rend pas, à l'arrondi près, le reste qu'ont écrit des règlements au centime) —
      angle mort assumé **A-8**, dit au manuel ; la concordance **annuelle** (84-5) ne gagne pas ce bloc (angle mort
      **A-9** : la concordance de la dernière période de l'année le porte) ;
    - `status` propre au bloc : `balanced` | `discrepancies` (le `status` de la concordance, liste fermée, ne change
      pas, C-3a-9).
    Lecture neuve dans `kesh-db/src/repositories/vat_concordance.rs` (lignes des comptes différés datées au plus
    `asOf`, propriété de leurs écritures par `document_owners`, sources de transition), bornée par `company_id`, dans le
    même instantané que la concordance (même transaction de lecture du service `concordance_tva`,
    `services/concordance_tva.rs:36`).
    **Pièces fournisseur** : `restes_de_la_piece_in_tx` ne compte jamais le paiement d'une facture fournisseur (87-2b,
    AC-2, C-2b-9) ; la concordance, elle, **rattache à chaque facture fournisseur son écriture de paiement**
    (`settlement_journal_entry_id`, partagée entre les membres d'un paiement groupé, qui forment une unité) **et sa
    contre-passation** lorsqu'elles sont datées au plus `asOf`, et calcule le reste de l'unité sur l'ensemble : une
    facture payée à `asOf` a un reste nul et n'est pas un écart ; payée après `asOf` ou annulée après, son paiement
    n'entre pas (ou sort, `reversed_after_date`) et l'unité est ouverte. Sans ce rattachement, chaque facture
    fournisseur payée en reçu sortirait en écart `closed_piece_remaining`. Test : facture fournisseur payée en reçu,
    seule puis dans un paiement groupé → concordance équilibrée.
14. **AC-14 — Avertissement des réglages** (C-0-10) : `TRANSITION_ENTRIES_NOT_PROPOSED` (`vat_settings.rs:1010-1016` du
    cœur) n'est plus émis pour un changement de **mode** — Kesh propose ces écritures. Deux états possibles de la
    branche à l'étape 0 : (a) **86-8 absente** : la condition `r.method != p.method || r.consideration !=
    p.consideration` devient `r.method != p.method` (le changement de méthode reste sans proposition jusqu'à l'Epic 86,
    seul cas que la C-0-10 laisse à l'avertissement) ; (b) **86-8 déjà fusionnée** (condition `r.consideration !=
    p.consideration` seule, 86-8 AC-11 et son D-9) : la branche est retirée, l'avertissement n'est plus jamais émis.
    Dans les deux cas le code reste dans la liste fermée (`:644`, `:692`), documenté « émis seulement pour un changement
    de méthode, jamais après l'Epic 86 », pour ne pas changer le contrat ; les tests `transition_entries_not_proposed`
    et voisins (`vat_settings_tests.rs:~558`, `:~896-912`) sont réécrits en conséquence (cas mode → absent ; cas méthode →
    présent en (a), absent en (b)). **À l'intégration des Epics 86 et 87, la condition est la conjonction : jamais
    émis.** Le texte du libellé suit à 87-3b (AC-8 de 87-3b) ; l'écran ne dépend pas de l'état (a) ou (b).

### E. Contrat, documentation, droits

15. **AC-15 — `docs/api-external.md`** : section « Transition convenu ↔ reçu — `GET|POST /api/v1/vat-transitions/
    {year}` » (*depuis la release de l'Epic 87*) : forme, sens des corrections (table du Contexte), refus
    (`VAT_TRANSITION_NOT_APPLICABLE`, `VAT_TRANSITION_NOT_YET_DUE`, `VAT_TRANSITION_ALREADY_POSTED`,
    `VAT_TRANSITION_PROPOSAL_CHANGED`, ceux de la
    création d'écriture), annulation par contre-passation, audit ; ⚠️ refus neuf `409 VAT_TRANSITION_POSTED_FOR_PIECE`
    sur l'avoir, la dévalidation, l'annulation et le repassage en brouillon d'une pièce transitionnée ; bloc
    `deferredAccounts` de la concordance (ajout) ; l'avertissement de réglage qui n'est plus émis ; ⚠️ **le formulaire,
    la liste des périodes, le XML et le dépôt d'une année en reçu ne sont plus refusés** (`409 VAT_FORM_UNAVAILABLE` avec
    `reason = consideration_not_served` n'est plus rendu ; `formOfReporting = 2` au XML) ; table des routes.
16. **AC-16 — i18n, quatre locales** : `audit-log-action-vat-transition-posted` ; messages des refus neufs
    (`vat-transitions-not-applicable` (un message par valeur de `details.reason`, `not_registered_at_date` comprise), `vat-transitions-not-yet-due`, `vat-transitions-already-posted`,
    `vat-transitions-proposal-changed`,
    `…-posted-for-piece` pour la fiche de facture, d'avoir et de facture fournisseur) ; libellé de l'écriture
    (« Transition TVA { $year } (art. 106 OTVA) — { $piece } », dans la langue de la société) ; libellés des genres
    d'écart du bloc différé (servis à 87-3b, déclarés ici si le serveur les rend traduits, sinon par 87-3b) ;
    `sitesTotal` recompté ; texte de l'avertissement de l'AC-14 relu.
17. **AC-17 — Manuel FR** (`.tex`) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (TVA : changement
    de mode, la table des corrections, confirmation, annulation, pièces non codées, concordance des comptes différés),
    sous un `\subsubsection{Changer de mode de décompte}\label{sec:recu-transition}` que **cette story pose** dans le
    même niveau que le `\subsubsection{Les contre-prestations reçues}` de 87-1b (`sec:recu-tva`), juste après lui — 87-3b y ajoute l'écran (son AC-13) ; la
    concordance des différés étant de cette story, elle réécrit aussi `:561` (« ni contre-prestations reçues » : la
    concordance est servie en reçu, avec le bloc des comptes différés) et `:579` (« Ce que la concordance ne lit pas » :
    les comptes de TVA différée sont désormais lus, par leur bloc) ; `facturation.tex` et
    `factures-fournisseurs-et-paiements.tex` (refus AC-11 et le chemin) ; le paragraphe « le décompte d'une année en reçu
    n'est pas encore produit » (s'il existe, lu à l'étape 0 : `grep -n 'contre-prestations reçues'` dans le chapitre
    TVA) est réécrit — le formulaire, le XML et le dépôt servent le reçu ; angle mort A-7 (annuler une transition après
    des règlements), A-8 (nature du rapprochement) et A-10 (valider les pièces de `N − 1` avant de confirmer). L'écran est 87-3b ; captures avec elle.
18. **AC-18 — RBAC et multi-société** : `GET` tout rôle et clés ; `POST` Administrateur et Comptable, clé `read-write`
    (Consultation `403`, clé `read` `403`, sans jeton `401`) ; toutes les lectures par `company_id` ; test à deux
    sociétés (réglages, pièces, audit de l'autre invisibles ; une transition de l'une n'est pas active pour l'autre).
    Non exposée par le serveur MCP.

### F. Le reçu servi au formulaire, au XML et au dépôt (C-0-10)

19. **AC-19 — Levée de `ConsiderationNotServed`.** `motif_d_indisponibilite` (`vat_form.rs:398-412`) ne rend plus ce
    motif : la branche `:406-408` est retirée, l'ordre devient méthode effective, puis inscription. La variante reste dans
    l'enum, dans `ALL` (`:346`) et dans `as_str` (`:357`), documentée « n'est plus rendue » (le motif sert encore à relire
    un refus ancien et le contrat de `reason` ne perd pas de valeur, comme l'AC-14) ; son message (`errors.rs:2772`) et sa
    clé i18n restent. Le formulaire, la liste des périodes (`formulaire_tva.rs:255` : `available` vrai pour une année en
    reçu inscrite), la concordance d'une période (`services/concordance_tva.rs:45`, par
    `formulaire_tva_et_entree_sur`, qui rend les refus du formulaire tels quels) et la concordance annuelle
    (`concordance_annuelle.rs:153`) servent donc l'année ; le XML exporte
    `formOfReporting = 2` (déjà converti, `vat_xml.rs:685-688`) ; le dépôt (`POST /vat-returns`, `…/file`) recopie
    `consideration = 'received'` à l'instantané (`vat_returns.rs:339`). **Aucun code de plus** pour le XML et le dépôt :
    ils sont prouvés par les E2E de l'AC-20. Tests existants réécrits : `vat_form_tests.rs:300-320` (reçu inscrit → `None`,
    reçu non inscrit → `NotRegistered`, TDFN en reçu → `MethodNotServed`), `kesh-api/tests/vat_form_e2e.rs:380-400` (le
    cas de l'année 2028, `/vat-periods/2028/1/form`, devient un cas servi ; les cas de la TDFN gardent leur refus),
    **le même fichier `:428-432`** (la liste de 2028 ne rend plus `unavailableReason = consideration_not_served` :
    `available` vrai) **et `:434-436`** (la boucle « chaque motif de `ALL` est rendu par une route » : la variante n'est
    plus rendue, elle y est ajoutée à la main comme `NotRegistered` à `:433`, avec le commentaire « n'est plus rendue,
    87-3a » — elle reste dans `ALL` pour la garde G33 de `textes_coherents.rs`, qui exige
    `VAT_FORM_UNAVAILABLE_LABELS` = `ALL` ; C-3a-11), `kesh-api/tests/vat_concordance_e2e.rs:773` (la concordance de
    `2028/1` n'est plus refusée : le cas sort de la table des refus, ou devient un cas servi `200`),
    `kesh-api/src/services/vat_xml_tests.rs:238-244` (le commentaire « inatteignable aujourd'hui : 83-1b le refuse »
    tombe), `kesh-core/src/accounting/vat_form_tests.rs:262-272` (`motifs_dans_les_deux_sens` : la variante reste dans `ALL`, le test reste juste). Inventaire de l'étape 0 : `grep -rn 'consideration_not_served\|ConsiderationNotServed' crates frontend/src`
    — chaque site de test qui attend le refus est réécrit ou motivé au Change Log ; les sites frontend
    (`vat-form-labels.ts:74`, `VatFormScreen.svelte:601`, `VatFormScreen.test.ts:447-458`) sont ceux de 87-3b.
20. **AC-20 — Le cycle d'une année en reçu, de bout en bout** (`kesh-api/tests/vat_received_e2e.rs`, `#[sqlx::test]`) :
    année réglée en reçu (autorisation de l'AFC datée), facture client de 1 081 (TVA 81 à 8,1 %) validée en T1, encaissée
    en deux fois (T1 et T2), puis facture fournisseur payée en T2 : formulaire de T1 (200, 3xx et 400 sans la TVA du
    deuxième encaissement) et de T2 (la TVA des deux règlements au prorata, somme = 81, impôt préalable déduit au
    paiement) ; XML de T2 : `formOfReporting = 2` valide contre le schéma (`vat_xml_xsd.rs`) ; concordance de chaque
    période : équilibrée, bloc `deferredAccounts` à zéro ; décompte déposé (`POST /vat-returns` puis `file`) :
    instantané `consideration = received`, gel `VAT_PERIOD_FILED` sur un règlement daté de T1 ensuite ; concordance annuelle
    (84-5) servie. Le cas de la transition (convenu → reçu et reçu → convenu sur deux années, formulaires des deux années,
    somme déclarée = la TVA de la part réellement encaissée) est celui des tests prescrits ci-dessous.

## Tests prescrits (tests d'abord)

Unitaires (`vat_mode_transition_tests.rs`) : `sens_de_la_transition` (six cas : non réglée × 2, même mode, deux sens,
TDFN) ; `ConvenuVersRecu` : facture à deux codes réglée à 40 % en `N − 1` → parts à 60 %, lignes inversées ; facture
fournisseur ouverte → parts entières ; pièce non codée et pièce déjà différée ignorées ; pièce dont les lignes `tax`
d'origine sont sur deux comptes de TVA → deux appels de `lignes_de_transfert`, chaque retrait sur son compte, groupes
continus et uniques (C-3a-15) ; pièce aux seuls codes sans impôt → un appel sans compte de TVA, ses lignes `base`/`base_deferred` seules ; `RecuVersConvenu` : reste
entier par `calculer_transfert` (une seule formule) ; empreinte stable et sensible (`forme_canonique` : même chaîne pour
deux appels identiques ; chaîne changée par un montant, une pièce, un compte exigé, le sens ou la date ; **même chaîne**
quand seul un compte non exigé par `comptes_requis` diffère ; `-` pour un compte exigé non résolu).

Intégration (`kesh-api/tests/vat_transitions_e2e.rs`, `#[sqlx::test]` sur le squash) :
- **sans double imposition ni perte** — convenu (2026) → reçu (2027) : facture 1 081 (base 1 000, TVA 81 à 8,1 %), 400
  encaissés en 2026, transition au 1.1.2027 sur le reste 681 (TVA retirée 51,03 = 81 × 681 / 1 081, base 629,97),
  reste encaissé en 2027 (transfert 51,03) ; formulaires : 2026 = 81 ; 2027 T1 = −51,03 (235) puis +51,03 (200) ;
  total 81 ; facture fournisseur symétrique (400/405) ;
- reçu (2026) → convenu (2027) : facture différée de 1 081 réglée de 540,50 en 2026 (transfert 40,50) ; transition
  (transfert du reste 40,50 au 1.1.2027) ; règlement 2027 sans transfert ; total déclaré 81 ;
- perte en 2027 après convenu → reçu (`Eteinte`) : TVA déclarée au total = celle de la part encaissée ;
  escompte en 2027 après reçu → convenu (AC-10) : 235 sur le compte de TVA due ;
- `POST` deux fois → `409 VAT_TRANSITION_ALREADY_POSTED` ; empreinte périmée (un règlement entre `GET` et `POST`) →
  `409 VAT_TRANSITION_PROPOSAL_CHANGED` ; contre-passation de toutes les écritures → proposée de nouveau ;
- période T1 2027 déposée → `409 VAT_PERIOD_FILED`, **rien** d'écrit (atomicité) ; rouverte → admise ;
- AC-11 : avoir, dévalidation, annulation et repassage en brouillon d'une pièce transitionnée → `409
  VAT_TRANSITION_POSTED_FOR_PIECE` ; après contre-passation de sa transition → admis ; motifs rendus aussi par les
  vues de lecture ;
- TDFN en `N` → `reason = net_tax_rate_epic_86`, `POST` → `400` ; **société non inscrite au 1.1.N** : `GET` rend le blocker `not_registered_at_date`, `POST` → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details.reason = not_registered_at_date`, rien d'écrit ; **aucun exercice ouvert au 1.1.N** (pièce ouverte proposée) : blocker `fiscal_year_unavailable`, `POST` → `400 FISCAL_YEAR_INVALID`, rien d'écrit ; même cas à proposition vide : la `GET` ne rend pas le blocker `fiscal_year_unavailable`, `POST` → `200`, rien d'écrit ;
- **avant le 1.1.N** (horloge injectée au 15.12.N−1) : `GET` rend la proposition et `year_not_started`, `POST` → `409
  VAT_TRANSITION_NOT_YET_DUE`, rien d'écrit ; après le 1.1.N (horloge au 2.1.N) : admis ;
- **concurrence** : deux connexions, un règlement partiel d'une pièce proposée tenu ouvert pendant que la `POST` démarre :
  la `POST` attend le verrou de la facture, relit la proposition et rend soit `409 VAT_TRANSITION_PROPOSAL_CHANGED`
  (règlement commité avant le verrou), soit une transition qui **inclut** le règlement ; jamais une transition calculée
  sans lui (convenu → reçu : TVA retirée sur le TTC entier, déclarée une fois de trop ; M7) ; deux `POST` simultanées :
  une seule écrit, l'autre `409 …ALREADY_POSTED` ;
- **formulaire, XML et dépôt d'une année en reçu** : AC-20 ;
- **pièces aux seuls codes sans impôt** (aucune part imposée), dans les deux sens, **société sans compte de TVA
  désigné de leur côté ni compte différé** : la `GET` ne rend aucun blocker de compte, la `POST` écrit les lignes
  `base`/`base_deferred` seules (M12) ;
- **compte cible manquant** (compte différé de vente non désigné, convenu → reçu, une facture client imposée) : la `GET`
  rend `deferred_account_missing` et la proposition, ses lignes `tax_deferred` à `accountId`/`accountNumber` `null` ;
  la `POST` → `400 VAT_DEFERRED_ACCOUNT_MISSING`, rien d'écrit ; compte désigné → l'empreinte change (C-3a-16) ;
- **vue** : `totals` négatifs en convenu → reçu, positifs en reçu → convenu (exemples chiffrés ci-dessus : `taxDue`
  `-51.03`, puis `40.50`) ; transition passée puis mode de `N` changé de nouveau : `reason = same_consideration` (ou
  autre) **et** `posted` servi, `proposal` `null` ;
- concordance : quatre genres d'écart, chacun seul ; `negative_remaining` : l'invariant tient (partie négative exclue
  d'`openPieces`, comptée aux écarts) ; invariant ; facture fournisseur payée en reçu, seule puis dans un paiement
  groupé : équilibrée, et `reversed_after_date` si le paiement est annulé après `asOf` ; bloc absent pour une société
  sans compte différé (réponse identique à 83-3a, octet pour octet) ;
- RBAC et multi-société (AC-18) ; audit (`vat_transition.posted`, acteur clé).

**Mutations prescrites** : M1 calculer la part `ConvenuVersRecu` sur le TTC entier au lieu de la part due → test
« 400 encaissés » rouge (double retrait) ; M2 écrire la transition `ConvenuVersRecu` dans le sens d'un transfert →
double imposition constatée ; M3 ne pas inclure les contre-passations dans `sources_de_transition` → test
« contre-passée puis réglée » rouge ; M4 lire l'empreinte hors du verrou → test de course (deux `POST`) rouge ou
documenté ; M5 retirer le refus AC-11 de l'avoir → test « sans double » de l'avoir rouge ; M6 omettre
`reversed_after_date` → invariant de la concordance rompu sur le cas monté ; M7 lire les pièces sans `FOR UPDATE` →
test de concurrence rouge ; M8 retirer `year_not_started` → test « avant le 1.1.N » rouge ; M9 remettre la branche
`ConsiderationNotServed` → les E2E de l'AC-20 rouges ; M10 compter la partie négative d'un reste dans `openPieces` →
invariant rompu sur le cas `negative_remaining` ; M11 retirer la TVA du seul compte désigné (un appel unique) → test
« deux comptes de TVA d'origine » rouge ; M12 exiger un compte de TVA ou un compte différé pour une pièce sans part
imposée (blocker ou erreur à l'écriture) → test « seuls codes sans impôt » rouge.

## Tâches

- [ ] T0 — Étape 0 : recontrôler 87-2a et 87-2b livrés (noms, `sources_de_transition`), 87-1a (choix du compte
  différé), 86-8 (nom du module, état de l'avertissement), 85-5 (forme du solde) ; lignes citées au Change Log.
- [ ] T1 — Tests d'abord.
- [ ] T2 — `kesh-core` : `vat_mode_transition.rs`, bloc différé de `vat_concordance.rs`, avertissement (AC-14), levée
  de `ConsiderationNotServed` (AC-19).
- [ ] T3 — `kesh-db` : `vat_mode_transitions.rs` (pièces, transition active, `sources_de_transition`), écriture
  atomique, audit ; motifs AC-11 ; branche S2 (AC-10) ; lecture du bloc différé.
- [ ] T4 — `kesh-api` : routes, montage (`lib.rs`), erreurs, `audit_labels.rs`, registres de test, service de la
  concordance.
- [ ] T5 — i18n, manuel FR, `docs/api-external.md`.
- [ ] T5b — E2E du cycle d'une année en reçu (AC-20), tests réécrits de l'AC-19.
- [ ] T6 — Mutations ; gate complet (dépôts `kesh-db`).

## Dev Notes

- **Modules touchés** : `kesh-core` (`vat_mode_transition.rs` neuf, `vat_concordance.rs`, `vat_settings.rs`,
  `vat.rs` si `prorata_au_centime` n'y est pas encore) ; `kesh-db` (`vat_mode_transitions.rs` neuf,
  `vat_transfert.rs`, `vat_concordance.rs`, `credit_notes.rs`, `invoices.rs`, `supplier_invoices.rs`,
  `invoice_settlements_write.rs`, `errors.rs`) ; `kesh-core` encore : `vat_form.rs` (levée, AC-19) ; `kesh-api`
  (`routes/vat_transitions.rs` neuf, `lib.rs`, `errors.rs`, `audit_labels.rs`, `services/concordance_tva.rs`,
  `services/formulaire_tva.rs` et `vat_xml.rs` seulement par leurs tests, tests de registres) ; `kesh-i18n` ; `docs/`.
  **Plus de cinq modules** : dérogation ci-dessous.
- **Verrous** (AC-7, étapes 1 à 3) : sentinelle `vat_years (company, N) FOR UPDATE` en tête de la `POST` ; puis les pièces
  de la proposition lues `FOR UPDATE` (client puis fournisseur, id croissant, comme le groupe de 43-1a), puis les
  écritures. Un règlement concurrent qui passe avant le verrou des pièces change l'empreinte → `409
  …PROPOSAL_CHANGED` ; celui qui arrive après attend et lit la transition. Les chemins de règlement prennent le verrou
  de leur facture **avant** de lire le reste différé (`sources_de_transition` y comprise) : l'ordre est le même des deux
  côtés.
- **Coût de `sources_de_transition`** : une requête sur `audit_log` (`action = 'vat_transition.posted'`, société
  bornée, index `idx_audit_log_entity` / `idx_audit_log_company_date`, quelques lignes par société) à **chaque**
  lecture de reste d'une pièce, y comprise une pièce en convenu : l'AC-7 de 87-2a (« aucune lecture de plus ») est
  nuancé d'**une** lecture, gratuite à l'échelle (signalé à 87-2a, § À reprendre ailleurs du rapport).
- **Ce qui ne change pas** : les réglages par année et leurs contrôles (hors AC-14), les gels, la concordance de
  83-3a quand le bloc est absent.

### Dérogation à la règle de splitting

La story réunit trois volets qui partagent un seul calcul (le reste différé d'une pièce, 87-2a) : la transition
(route, écriture), les gestes qui la respectent (AC-10, AC-11) et la concordance du différé. Les séparer ferait
écrire la règle du reste trois fois en recontrôle. Depuis C-0-10, un quatrième volet (F, le reçu servi) s'y ajoute.
Le découpage proposé par la validation P1 — 87-3a-i transition et gestes (AC-1 à AC-12, AC-14, AC-15 à AC-18 pour ce
qui les concerne), 87-3a-ii concordance des comptes différés et reçu servi (AC-13, AC-19, AC-20) — porterait l'epic à
onze stories, au-delà de la borne de dix (C-0-9). **Tranché par le mainteneur le 2026-12-10 (registre, C-0-13) :
87-3a reste une seule story**, avec cette dérogation écrite. Risque accepté : plus de cinq modules, quatre volets ; il
est tenu par l'ordre des tâches (T2 à T5b, le volet F en dernier, après la transition) et par les mutations M1 à M12,
une au moins par volet.

## Dépendances (recontrôlées à l'étape 0)

- **87-2a** : `calculer_transfert`, `lignes_de_transfert` (compte de TVA **facultatif** : absent pour une pièce sans part imposée, C-3a-15 ; à reprendre dans 87-2a, AC-8), `ComptesTva` (un compte par rôle, 87-2a AC-11) n'est pas employé ici : la transition appelle `lignes_de_transfert` compte par compte, avec les comptes de `ComptesCibles` (AC-1) ; `RestesDifferes` (vide ≠ reste nul, 87-2a AC-6), `restes_de_la_piece_in_tx`, le point d'entrée
  `sources_de_transition` (créé vide, rempli ici), `vat::prorata_au_centime`, l'accesseur `vat_account_for_transfer` (rôle `VatPayable`), la
  branche S2 du solde (AC-10 s'y ajoute), le traitement « groupe de transfert » des avertissements de taux (les
  lignes de transition `RecuVersConvenu` en sont ; celles de `ConvenuVersRecu` aussi — un groupe à une ligne
  `tax_deferred` et une ligne `tax` du même code).
- **87-2b** : `PieceRef::SupplierInvoice`, `vat_account_for_transfer` en rôle `VatRecoverable` (même fonction, C-2a-11), côté par rôle du compte différé, motif
  d'annulation `SupplierInvoicePaidWithVatTransfer` (AC-12 s'y adosse).
- **87-1a** : choix du compte différé (C-0-3) et ses refus, réemployés pour `ConvenuVersRecu` (blockers
  `deferred_account_missing`, `deferred_account_ambiguous`) ; rang 6 élargi.
- **87-3b** : l'écran (proposition au changement de mode et depuis le décompte, confirmation, bloc différé de la
  concordance) consomme exactement les formes des AC-6, AC-7 et AC-13.
- **Epic 85** : 85-4a (écritures de vente codées : les lignes que lit `ConvenuVersRecu`) ; 85-5 (forme du solde codé,
  réemployée par l'AC-10) ; 85-7a (achats codés).
- **Epic 83** : 83-3a (concordance, étendue) ; formulaire (83-1 : 235 d'une base au débit, 400/405, 200 par base
  déclarée ; `motif_d_indisponibilite`, levée AC-19) ; export XML (`kesh-vat`, `formOfReporting`) ; **83-6** retire
  l'ancien rapport `GET /api/v1/reports/vat` (sinon sa réconciliation annoncerait `delta` en reçu : Q-1a-5 de 87-1a,
  vérifié à l'étape 0).
- **Epic 84** : `VAT_PERIOD_FILED`, `find_current_for_period`, réouverture (84-4a) ; dépôt (`POST /vat-returns`,
  `…/file`, instantané du mode `vat_returns.rs:339`) et concordance annuelle (84-5) que l'AC-19 et l'AC-20 exercent en
  reçu.
- **Epic 86** : 86-8 (module `vat_transitions.rs` — nom évité ; branche « méthode » de l'avertissement) ; l'art. 107
  OTVA se branche sur `transition_art_107` (AC-3).
- **Epic TVA-4b** : aucune dépendance ; **à lire** : l'écriture du décompte (tva4b) ne lit que les comptes
  `VatPayable`/`VatRecoverable` (les différés restent hors décompte) — recontrôlé à l'étape 0 sur un décompte d'une
  année en reçu (AC-20).

## Choix autonomes et questions produit

- **C-3a-1** — Sens des corrections de l'art. 106 OTVA : table du Contexte (convenu → reçu : TVA de la part due
  retirée et portée au différé, puis transférée au paiement ; reçu → convenu : reste différé transféré au 1.1.N).
- **C-3a-2** — `ConvenuVersRecu` écrit l'**inverse** d'un transfert (même forme de lignes) ; `RecuVersConvenu` est un
  transfert (même fonction) : un seul module, aucune forme neuve.
- **C-3a-3** — La transition porte sur l'état **à la confirmation** (reste dû actuel, reste différé actuel) des pièces
  datées au plus du 31.12.`N − 1` : les pièces réglées entre le 1.1.N et la confirmation sont traitées juste par
  construction, sans date de coupure à reconstituer.
- **C-3a-4** — **Une écriture par pièce**, retrouvée par l'audit `vat_transition.posted` (`entries[]`), sans colonne
  neuve (C-0-7) : une écriture modifiée par l'utilisateur reste attribuée en entier à sa pièce (le reste suit le grand
  livre) ; une seule écriture à groupes par pièce se désattribuerait au premier `PUT`. Précédent : la relecture par
  l'audit des paiements groupés détachés (43-1b).
- **C-3a-5** — « Une seule fois » = une seule transition **active** par année : contre-passée ou supprimée en entier,
  elle se propose de nouveau.
- **C-3a-6** — Module `vat_mode_transition.rs` (l'Epic 86 prend `vat_transitions.rs`).
- **C-3a-7** — Confirmation par empreinte de la proposition (`409 VAT_TRANSITION_PROPOSAL_CHANGED`) : l'utilisateur
  confirme ce qu'il a vu.
- **C-3a-8** — Écriture atomique (toutes les pièces ou aucune) : la confirmation est un seul geste, pas un lot de
  propositions indépendantes (le patron `{ accepted, failed }` ne s'applique pas).
- **C-3a-9** — Bloc `deferredAccounts` à statut propre ; la liste fermée `StatutConcordance` ne change pas.
- **C-3a-10** — Refus `VAT_TRANSITION_POSTED_FOR_PIECE` (AC-11) plutôt qu'une correction automatique dans l'avoir, la
  dévalidation ou l'annulation : le chemin « contre-passer la transition de la pièce, puis le geste » donne un grand
  livre exact par les gestes existants ; le solde (AC-10), fréquent, est servi.
- **C-3a-11** — Levée de `ConsiderationNotServed` (C-0-10) : la branche seule est retirée, la variante, `ALL`, `as_str`
  et le message restent (contrat de `reason`, comme l'avertissement de l'AC-14 ; la garde G33 de `textes_coherents.rs`
  exige `VAT_FORM_UNAVAILABLE_LABELS` = `ALL`, et le retrait de la variante obligerait 87-3b à retirer un libellé) ; le
  test qui exige que chaque motif de `ALL` soit rendu par une route (`vat_form_e2e.rs:434-436`) l'admet comme « n'est
  plus rendue » ; XML et dépôt n'ont aucun code à écrire, ils sont prouvés (AC-20).
- **C-3a-12** — **Pas de confirmation avant le 1.1.N** (`year_not_started`, `409 VAT_TRANSITION_NOT_YET_DUE`) : la
  transition lit l'état à la confirmation (C-3a-3) et date l'écriture du 1.1.N ; confirmée en décembre, elle ferait
  lire à un règlement de décembre un reste différé non nul sur une pièce encore en convenu et transférerait la TVA une
  seconde fois. Refus de certitude (date du jour de Zurich, horloge injectable) ; la `GET` montre la proposition en
  avance, sans écriture.
- **C-3a-13** — **Les pièces proposées se verrouillent à la confirmation** (AC-7 étape 3) : le calcul de la transition
  et les chemins de règlement lisent le même état sous le même verrou ; sans lui, un règlement qui s'écrit pendant la
  confirmation laisse la TVA retirée jamais redéclarée.
- **C-3a-14** — **Nature du bloc de concordance des comptes différés** : structurelle (chaque ligne a sa pièce, toute
  pièce soldée a un reste nul, aucun reste de sens contraire), non un recalcul de la TVA différée d'une pièce depuis son
  reste dû ; `openPieces` ne compte que les restes positifs, la partie négative est l'écart `negative_remaining`
  (l'invariant `difference = Σ écarts` tient). Un recalcul par `du / ttc` serait faux à l'arrondi des règlements.
- **C-3a-15** — **Un appel de `lignes_de_transfert` par compte de TVA d'origine** (`ConvenuVersRecu`, AC-2) : la
  fonction de 87-2a ne prend qu'un compte de TVA ; le retrait sur le compte de la ligne d'origine se fait en
  regroupant les parts par ce compte ; les groupes se suivent par le `premier_groupe` rendu. Le cas usuel (un seul
  compte) fait un seul appel. Une pièce sans part imposée (codes sans impôt seuls) fait un appel **sans compte de TVA** :
  sans cet appel, ses parts sans impôt ne seraient écrites nulle part. Le compte de TVA y est facultatif, exigence
  faite à 87-2a (Dépendances). Un tel appel ne lit ni compte de TVA ni compte différé : les blockers de comptes (AC-6)
  ne visent que les pièces à part imposée.
- **C-3a-16** — **Proposition servie malgré un compte cible manquant** : les montants des parts ne dépendent d'aucun
  compte cible ; un compte exigé (`comptes_requis`) et non résolu devient un blocker de la `GET` (l'aperçu reste lisible,
  ses lignes sans compte à `accountId`/`accountNumber` `null`, l'empreinte écrit `-`) et, à la `POST`, le refus de sa
  résolution (AC-7, étape 4-bis), par les codes existants de 87-1a et de 87-2a — aucun code neuf. Désigner le compte
  change l'empreinte : l'écran relit avant de confirmer.
- **C-3a-17** — **Blockers sans refus propre de la `POST`** (`not_registered_at_date`, `fiscal_year_unavailable`) : chacun
  rend, à la `POST`, le refus qu'un blocker doit rendre (comme les comptes, C-3a-16). `not_registered_at_date` (aucune
  inscription ne couvre le 1.1.N) → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details { reason: "not_registered_at_date" }` :
  pas de confirmation d'une transition hors assujettissement, sans code neuf ; `fiscal_year_unavailable` → `400
  FISCAL_YEAR_INVALID` (la recherche de l'exercice du 1.1.N, étape 5, `DbError::FiscalYearInvalid`, code existant) ;
  `period_filed` → `409 VAT_PERIOD_FILED` (gels de `create_in_tx`) — ces deux refus **seulement si la proposition porte une
  pièce** (proposition vide : `200`, rien à écrire ; AC-6). Tranché ainsi : un blocker de date ou d'exercice se refuse à la confirmation comme un blocker de compte.
- **Q-3a-1** — **Chiffre de la correction convenu → reçu** : au formulaire, la TVA retirée sur les créances ouvertes
  tombe au 235 (diminution) par la règle existante d'une base au débit (`vat_form.rs:1453-1471`, `:1701-1735`) ; pour
  un code sans impôt, la base retirée diminue le 200 et la case du code (`vat_form.rs:1691-1700`). Tranché ainsi : c'est
  le sens de l'art. 106 OTVA (déduction dans la première période suivant le changement de mode) tel que
  `droit-tva.md` § 2 le paraphrase, et la seule case que le formulaire rend à la base au débit d'un code de vente ;
  **à confirmer sur le formulaire de l'AFC** (aucune case dédiée relue dans `droit-tva.md`) : si l'AFC prescrivait le
  280 ou une mention, la correction se déplacerait par un code de TVA dédié sans changer ce calcul. Sens inverse
  (reçu → convenu) : 200 et 3xx, aucun doute de case.
- **Q-3a-2** — **Pièces non codées** (antérieures à l'Epic 85) ouvertes au changement : non proposées, listées
  « à recoder » ; Kesh n'écrit pas de correction sans code. Tranché ainsi.
- **Q-3a-3** — **Fin et début d'assujettissement** (pas de changement de mode, mais même problème des pièces
  ouvertes) : hors de cette story (angle mort A-1 de 87-2a).

## Notes de version

- **Changement de mode convenu ↔ reçu** : Kesh propose, pour l'année du changement, les corrections de l'art. 106 OTVA
  sur les créances et dettes ouvertes (`GET /api/v1/vat-transitions/{year}`) et les écrit une fois confirmées (une
  écriture par pièce, datée du 1er janvier, `POST`) ; la concordance de la TVA rapproche le solde des comptes différés
  des pièces ouvertes. ⚠️ Refus neuf `409 VAT_TRANSITION_POSTED_FOR_PIECE` sur l'avoir, la dévalidation,
  l'annulation et le repassage en brouillon d'une pièce transitionnée (contre-passer d'abord sa transition) ; une pièce
  de l'ancienne année validée après la confirmation reste hors de la transition (valider les pièces de l'ancienne
  année avant de confirmer) ; l'avertissement
  `TRANSITION_ENTRIES_NOT_PROPOSED` n'est plus émis pour un changement de mode. ⚠️ **Le formulaire, la liste des
  périodes, le XML (`formOfReporting = 2`) et le dépôt servent désormais une année en contre-prestations reçues** :
  `409 VAT_FORM_UNAVAILABLE` avec `reason = consideration_not_served` n'est plus rendu ; la confirmation d'une
  transition est refusée avant le 1er janvier de l'année (`409 VAT_TRANSITION_NOT_YET_DUE`).

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif ; même agent que 87-2a et 87-2b, fiches tenues
  cohérentes). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B). Décompte avant remédiation : **0 CRITICAL, 1 HIGH, 3
  MEDIUM, 8 LOW** ; les MEDIUM+ viennent de la **fiche d'origine** (aucun recyclage : c'est la première passe).
  HIGH : la levée de `ConsiderationNotServed` (C-0-10, formulaire, XML, dépôt) n'était nulle part — ni AC, ni test, ni
  note de version — alors que 87-1a, 87-1b et 87-3b la renvoient à cette story (volet F ajouté : AC-19, AC-20, C-3a-11,
  mutation M9). MEDIUM : (1) le verrou des pièces n'était qu'aux Dev Notes, hors AC et sans test : un règlement
  concurrent pouvait laisser la TVA retirée au 1.1.N jamais redéclarée (AC-7 étape 3, AC-5 `verrouiller`, test de
  concurrence, M7, C-3a-13) ; (2) confirmation possible avant le 1.1.N, d'où un règlement de décembre qui transférait la
  TVA une seconde fois (blocker `year_not_started`, `409 VAT_TRANSITION_NOT_YET_DUE`, test à horloge injectée, M8,
  C-3a-12) ; (3) AC-13 : `openPieces` comptait les restes négatifs alors que `negative_remaining` les listait en écart,
  d'où un invariant `difference = Σ écarts` faux sur un état légitime (partie négative exclue d'`openPieces`, test, M10,
  C-3a-14). LOW remédiés : retrait de la TVA du compte de la ligne d'origine et aide d'inversion nommée (AC-2) ;
  empreinte : forme canonique dans le cœur, SHA-256 dans `kesh-api` (le cœur n'a pas `sha2`, AC-4) ; AC-14 réécrit pour
  les deux états de 86-8 (absente : restreint à la méthode, C-0-10 ; fusionnée : jamais émis) ; angle mort A-7
  (contre-passer une transition après des règlements), A-8 (nature structurelle du rapprochement), A-9 (concordance
  annuelle sans bloc) ; `blockers` non exhaustifs écrit ; renvoi « AC-17 » devenu « § Tests prescrits » ; coût
  d'une lecture d'audit par reste de pièce nommé ; dérogation de splitting : non couverte par C-0-13, onzième story si
  découpée (arbitrage de l'orchestrateur). Q-3a-1 (chiffre 235) : motivée au code et à l'art. 106 OTVA, reste à
  confirmer sur le formulaire de l'AFC. Statut laissé `drafted` (une passe de plus : HIGH et MEDIUM rendus).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A), sur la remédiation de la P1 (`21bae58b8`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW** ; les deux MEDIUM viennent d'une **remédiation de la P1**
  (recyclage). MEDIUM : (1) AC-2 — le retrait de la TVA « du compte de la ligne `tax` d'origine » (LOW de la P1) ne se
  réalisait pas avec `lignes_de_transfert(transfert, cote, compte_tva_id, premier_groupe)` de 87-2a, qui ne prend
  qu'un compte : un appel par compte d'origine, groupes continus (C-3a-15, test, M11) ; (2) AC-19 (HIGH de la P1) —
  inventaire incomplet des tests qui attendent le refus : `vat_form_e2e.rs:428-432` (liste de 2028), `:434-436` (chaque
  motif de `ALL` rendu par une route, contraire au maintien de la variante dans `ALL` sans règle écrite) et
  `vat_concordance_e2e.rs:773` (concordance d'une période), et la concordance d'une période absente des consommateurs
  (`services/concordance_tva.rs:45`) : ajoutés, maintien dans `ALL` motivé par la garde G33 (C-3a-11), grep
  d'inventaire à l'étape 0. LOW remédiés : dérogation de splitting mise au fait de la décision du mainteneur (C-0-13 :
  une seule story) ; reprises croisées appliquées (accesseur `vat_account_for_transfer` nommé à l'AC-10 et aux
  blockers ; `restes_de_la_piece_in_tx` appelée seulement pour un reste dû positif, AC-5) ; blockers des comptes de TVA
  conditionnés au côté des pièces proposées ; horloge de `year_not_started` citée (`kesh-core/src/horloge.rs`,
  `poignees.rs:62`) ; chemin et lignes de `services/vat_xml_tests.rs:238-244` unifiés ; service de la concordance cité
  à son vrai site (`services/concordance_tva.rs:36`, non `rapports.rs`) ; angle mort **A-10** (pièce de `N − 1` validée
  après la confirmation : hors transition, sans double ni perte, période décalée) à l'AC-12, au manuel (AC-17) et aux
  notes de version. Vérifiés au code et justes : `vat_form.rs:337,346,357,398-412,406-408`, `formulaire_tva.rs:125,255`,
  `concordance_annuelle.rs:153`, `errors.rs:2772`, `vat_xml.rs:685-688`, `vat_returns.rs:339`, `depots_tva.rs:865`,
  `vat_settings.rs:1010-1016,644,692`, `sha2` absent de `kesh-core`, rang 6 par le rôle du compte
  (`vat_lines.rs:560-575`) ; `openPieces` restes positifs : invariant recalculé sur les quatre genres, juste. Statut
  laissé `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), sur la remédiation de la P2 (`04c09914b`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW**. MEDIUM : (1) recyclage de la P2 — AC-2 et C-3a-15
  écrivaient « un appel par compte d'origine » et « les parts sans impôt passent dans le premier appel », qui ne rend
  rien pour une pièce sans aucune part imposée (codes sans impôt seuls) : ses parts sans impôt n'étaient écrites nulle
  part, `lignes_de_transfert` de 87-2a (AC-8) prenant un compte de TVA sans le rendre facultatif. Remédié : un appel
  sans compte de TVA pour une telle pièce (AC-2, C-3a-15), exigence faite à 87-2a (Dépendances), test unitaire ajouté
  aux tests prescrits ; (2) reprise croisée de 87-2b (P2) non appliquée à AC-13 : la concordance doit ajouter elle-même
  les écritures de paiement fournisseur, sinon chaque facture fournisseur payée en reçu sort en
  `closed_piece_remaining` ; appliquée. LOW remédiés : le qualificatif « pour `RecuVersConvenu` seulement » ne portait
  que sur `vat_recoverable_account_missing` (AC-6), `vat_payable_account_missing` est désormais dans la même phrase ;
  inventaire de l'AC-19 complété par `vat_form_tests.rs:262-272` (liste des quatre motifs, juste sans changement).
  Vérifiés au code et justes : `vat_form_e2e.rs:428-436`, `vat_concordance_e2e.rs:773`, `concordance_tva.rs:36,45`,
  `vat_form.rs:337,346,357,398-412` (branche `:406-408`), `services/vat_xml_tests.rs:238-244`, `errors.rs:2772`,
  `VatFormScreen.svelte:601`, `vat-form-labels.ts:74`, `textes_coherents.rs:5565` (G33), « 8,1 % » dans les deux
  exemples. Statut laissé `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), sur la remédiation de la P3 (`aea2cdc53`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. MEDIUM (recyclage : suite de la remédiation de la P3, qui
  rend le compte de TVA facultatif pour une pièce sans part imposée sans en tirer les conséquences aux blockers) : les
  blockers de comptes de l'AC-6 exigeaient un compte de TVA dès qu'une pièce « de son côté » était proposée, et les deux
  blockers du compte différé n'avaient ni condition de côté ni condition de part imposée — une société dont les pièces
  ouvertes n'ont que des codes sans impôt (ou n'ont qu'un côté) se voyait refuser la transition pour un compte que 87-2a
  ne lit pas (AC-10 : « seulement si une part `Encaissee` imposée existe ») ni que `ConvenuVersRecu` n'écrit (la base
  sans impôt reste sur son compte, C-0-4). Remédié : conditions « pièce à part imposée » et « par côté » à l'AC-6, au
  bras `RecuVersConvenu` de l'AC-2 et à C-3a-15 ; test d'intégration « seuls codes sans impôt », mutation M12 (la
  dérogation de splitting passe à M1 à M12). LOW remédiés : phrase de l'AC-13 coupée par l'insertion de la P3 (« bornée
  par `company_id`. La concordance ajoute… dans le même instantané ») rétablie ; rattachement des paiements fournisseur
  précisé (`settlement_journal_entry_id`, unité d'un paiement groupé, contre-passation, `reversed_after_date`) avec son
  test ; ligne de l'AC-2 renvoyée à la ligne ; notes de version : retrait du « repassage en brouillon » omis (liste de
  l'AC-15), indentation, « pièces de l'ancienne année ». Vérifiés au code et justes : `vat_form.rs:337,346,357,
  398-412` (branche `:406-408`), `vat_form_tests.rs:262-272,300-320`, `vat_form_e2e.rs:428-436`,
  `vat_concordance_e2e.rs:773`, `concordance_tva.rs:36,45`, `vat_xml_tests.rs:238-244`, `errors.rs:2772` ; inventaire
  `grep` de `ConsiderationNotServed` : aucun site de test Rust hors ceux de l'AC-19 ; chiffres des deux exemples
  (51,03 ; 629,97 ; 40,50 ; total 81) recalculés, justes ; « 8,1 % » partout, aucun formulaire ni dialogue (fiche
  serveur). Reprises croisées de 87-3a : toutes appliquées. Statut laissé `drafted` (MEDIUM rendu : une passe de plus).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A), sur la remédiation de la P4 (`6c6b3c3bb`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW**. MEDIUM (1) — fiche d'origine, rendu
  visible par la remédiation de la P4 (qui conditionne les blockers de comptes au **contenu** de la proposition) :
  `ComptesCibles` n'était défini nulle part, et rien ne disait ce que la `GET` sert quand un compte exigé manque (les
  lignes en ont besoin) ni quel refus rend la `POST` (l'AC-7 n'en citait aucun pour les blockers de comptes). Remédié :
  `ComptesCibles` à comptes résolus facultatifs et `comptes_requis` (AC-1), empreinte à compte absent `-` (AC-4), lignes
  sans compte à `null` (AC-6), étape 4-bis de la `POST` par les codes existants de 87-1a et 87-2a (aucun code neuf),
  C-3a-16, test. MEDIUM (2) — fiche d'origine (reprises de 87-3b P1 et arbitrage de l'orchestrateur, déclarées
  « toutes appliquées » par la P4 sans l'être) : `posted` servi quel que soit `reason`, signe des `totals` écrit,
  `openPieces` et `difference` placés dans `accounts[]`, renvoi « AC-7 de 87-3b » devenu « AC-8 » (AC-14), sous-section
  `\label{sec:recu-transition}` posée et lignes `:561` et `:579` du chapitre revendiquées, chemin complet du chapitre
  (AC-17) ; tests de la vue. LOW remédiés : `DESIGNATED_ACCOUNT_WRONG_TYPE` ajouté aux refus vus seulement au `POST`
  (AC-6). LOW non remédié (hors fiche) : 87-3b doit afficher une ligne à compte `null` (À reprendre ailleurs). Vérifiés
  justes : remédiation de la P4 (blockers conditionnés à la part imposée et au côté, bras `RecuVersConvenu`, C-3a-15,
  test « seuls codes sans impôt », M12) contre 87-2a AC-8 (`compte_tva_id: Option<i64>`, l. 186-199) et 87-1a AC-4
  (choix du compte différé « pour chaque rôle demandé », l. 144) ; rattachement fournisseur de l'AC-13
  (`supplier_invoices.settlement_journal_entry_id`, migration `20260628000001`, l. 47) ; codes
  `CONFIGURATION_REQUIRED` (`errors.rs:8820-8829`) et `DesignatedAccountsWrongType` (`:8641`) ; « 8,1 % » partout,
  aucun formulaire ni dialogue (fiche serveur). Statut laissé `drafted` (MEDIUM rendus : une passe de plus).
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C), sur la remédiation de la P5 (`abc60119a`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW**. MEDIUM — fiche d'origine, non recyclage de
  la P5 (la P5 n'a fixé la forme des refus de la `POST` que pour les blockers de comptes) : `not_registered_at_date` et
  `fiscal_year_unavailable` n'avaient aucun refus de la `POST`, alors que « chacun = un refus que le POST rendrait »
  (AC-6). Remédié : étape 2 (`not_registered_at_date` → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details { reason }`),
  étape 5 (`400 FISCAL_YEAR_INVALID`, `409 VAT_PERIOD_FILED`), C-3a-17. LOW — recyclage de la P5 : empreinte (AC-4) sur
  les comptes que `comptes_requis` exige, et non sur tous les `ComptesCibles` (une empreinte sensible à un compte jamais
  lu) ; AC-17 : la sous-section est posée au même niveau que `sec:recu-tva` de 87-1b, et non « dans le sous-chapitre ».
  LOW — reprises croisées appliquées : Dépendances 87-2a (`ComptesTva` non employé, `RestesDifferes` vide ≠ reste nul) ;
  AC-2 (pièce « sans reste différé » = `restes` vide ou nul) ; forme `details { rejected: [...] }` du refus
  `DESIGNATED_ACCOUNT_WRONG_TYPE` (87-2a AC-12, AC-7 étape 4-bis) ; `entryDate` servi dans tous les cas (AC-6, reprise de
  87-3b P2). Vérifiés au code et justes (`grep -nF`) : `DESIGNATED_ACCOUNT_WRONG_TYPE` (`crates/kesh-db/src/errors.rs:3467`,
  variante `DesignatedAccountsWrongType` `:2080`, mappage `crates/kesh-api/src/errors.rs:8641`) ; `CONFIGURATION_REQUIRED`
  (`crates/kesh-api/src/errors.rs:8824`) ; `FiscalYearInvalid` (`crates/kesh-db/src/repositories/journal_entries.rs:4846`) ;
  `VatPeriodFiled` (`crates/kesh-db/src/errors.rs:2886`) ; `VAT_DEFERRED_ACCOUNT_MISSING` et `…_AMBIGUOUS` (87-1a AC-12) ;
  `sec:recu-tva` (87-1b) ; `:561` et `:579` de `rapports-comptables.tex` (texte lu) ; AC-8 de 87-3b (l. 211). Reprises
  87-3a relues contre la fiche : appliquées après cette passe. Statut laissé `drafted` (MEDIUM rendu : une passe de plus).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B), sur la remédiation de la P6 (`5d3c080a1`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. MEDIUM — recyclage des P5 et P6 :
  `forme_canonique(&Proposition)` (AC-4) devait écrire le sens, la date et les comptes exigés, que la `Proposition` ne porte
  pas ; la signature prend désormais `sens`, `date` et `&ComptesCibles`, et n'écrit que les comptes que `comptes_requis`
  exige (test : un compte non exigé ne change pas la chaîne). LOW — recyclage de la P6 : `fiscal_year_unavailable` et
  `period_filed` annoncés comme refus de la `POST` alors qu'une proposition vide rend `200` (AC-7 étape 4) : ces deux
  blockers ne sont rendus que pour une proposition qui porte une pièce, `not_registered_at_date` toujours (AC-6, C-3a-17) ;
  ordre des refus de l'étape 2 écrit (`reason`, puis `not_registered_at_date`, puis `year_not_started`) ; recherche de
  l'exercice du 1.1.N nommée (`find_open_covering_date` puis `FiscalYearInvalid`, patron de `credit_notes.rs:643` : la
  ligne `journal_entries.rs:4846` citée en P6 est celle de la contre-passation, non de la création) ; tests des refus de la
  `POST` pour les trois blockers ajoutés ; message de `vat-transitions-not-applicable` par valeur de `details.reason`
  (AC-16). Vérifiés au code (`grep -nF`) : `create_in_tx` reçoit `fiscal_year_id` (`journal_entries.rs:535-541`),
  `FISCAL_YEAR_INVALID` (`kesh-api/src/errors.rs:8812-8816`), `DbError::FiscalYearInvalid` (`kesh-db/src/errors.rs:3083`,
  `:3560`) ; `sec:recu-tva` sous `\subsection{Paramètres TVA}` (87-1b AC-11, `rapports-comptables.tex:494`) : niveau
  `\subsubsection` juste. Reprises croisées de 87-3a : toutes déjà appliquées. Statut laissé `drafted` (MEDIUM rendu).

- 2026-12-10 — **Validation P8** (passe ciblée (P8), modèle A), sur la remédiation de la P7 (`021757350`) et les reprises
  croisées. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Remédiations de la P7 vérifiées justes
  au code (`grep -nF`) : `fiscal_years::find_open_covering_date(tx, company_id, date)` (`fiscal_years.rs:1016`, lecture
  `FOR UPDATE` l. 1021) suivi de `.ok_or(DbError::FiscalYearInvalid)` (`credit_notes.rs:641-643`) ; `create_in_tx(tx,
  fiscal_year_id, …)` (`journal_entries.rs:535-541`) ; `VatPeriodFiled` rendu par `create_in_tx` pour une écriture à
  ligne codée (`journal_entries.rs:3139-3142`), ce que sont toutes les lignes d'une transition ;
  `find_current_for_period` (`vat_returns.rs:744`) ; signature de `forme_canonique` cohérente avec `ComptesCibles` et
  `comptes_requis(sens, &Proposition)` (AC-1) ; blockers `fiscal_year_unavailable`/`period_filed` à pièce seulement, en
  accord avec l'étape 4 (proposition vide → `200` avant l'étape 5) et C-3a-17 ; ordre de l'étape 2. LOW remédiés : (1)
  AC-4 disait encore « tout … compte … changé la change », contraire au compte non exigé sans effet — écrit « compte de
  part, compte exigé », et un compte non exigé ne la change pas ; (2) l'ordre des verrous (rejeu, AC-7) omettait
  l'exercice du 1.1.N, désormais lu `FOR UPDATE` à l'étape 5 — ajouté, avec le risque d'interblocage couvert par le
  rejeu ; (3) le test de `forme_canonique` (fonction pure de `kesh-core`) était rangé dans les tests d'intégration de
  `kesh-api` — déplacé aux tests unitaires et précisé ; le cas « aucun exercice, proposition vide » vérifie aussi que la
  `GET` ne rend pas `fiscal_year_unavailable`. Valeurs grepées dans la fiche (`compte non exigé`, `fiscal_year_unavailable`,
  `forme_canonique`, `find_open_covering_date`) : aucune copie contraire. Reprises croisées de 87-3a : toutes appliquées ;
  « 8,1 % » conforme ; fiche serveur, sans formulaire ni dialogue. **Aucun finding au-dessus de LOW : statut passé à
  `ready-for-dev`.**
