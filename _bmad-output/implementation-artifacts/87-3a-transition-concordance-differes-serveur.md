# Story 87-3a : Transition convenu ↔ reçu et concordance des comptes différés — côté serveur

Status: drafted

Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7, story 7.3 de la conception ; l'écran est 87-3b).
Aucune issue. **Aucune migration.** Dépend de 87-2a et 87-2b (module du transfert, reste différé d'une pièce lu au
grand livre), de 87-1a (compte différé, C-0-3), de l'Epic 83 (concordance 83-3a), de l'Epic 84 (gels) ; laisse à
l'Epic 86 un point d'entrée nommé pour l'art. 107 OTVA.

## Story

En tant que **comptable d'une société qui change de mode de décompte d'une année à la suivante**,
je veux **que Kesh calcule, sur les créances et les dettes ouvertes, les corrections de l'art. 106 OTVA, me les
propose, et les écrive une seule fois quand je les confirme ; et que la concordance de la TVA rapproche le solde des
comptes différés des pièces ouvertes**,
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
  C-0-3 (compte différé).

### Le sens exact de chaque correction (établi ici, C-3a-1)

Soit `N` la première année du nouveau mode, `N − 1` la dernière de l'ancien. La correction est écrite **par pièce**,
datée du **1.1.N**, sur l'état des pièces **au moment de la confirmation** (C-3a-3).

| Changement | Ventes (créances ouvertes) | Achats (dettes ouvertes) | Suite de la pièce |
|---|---|---|---|
| **convenu → reçu** | La TVA de la part encore due, déjà déclarée à la facturation en convenu, est **retirée** de la TVA due et portée au compte différé : `D TVA due` (`tax`, code, base déclarée) / `C compte différé` (`tax_deferred`, même code, base déclarée) ; code sans impôt : `D compte de produit` (`base`) / `C même compte` (`base_deferred`). Au formulaire de la première période de `N` : diminution (235 et 3xx réduits, règle existante d'une base au débit). | L'impôt préalable de la dette ouverte, déjà déduit, est **repris** et porté au différé : `D compte différé` (`tax_deferred`) / `C impôt préalable` (`tax`, base déclarée) — 400/405 réduits. | La pièce a désormais un **reste différé** (les lignes de transition) : son règlement en `N` transfère la TVA (87-2a, 87-2b), qui est alors déclarée **une seconde fois, après avoir été retirée une fois** : déclarée une seule fois au total, au paiement. |
| **reçu → convenu** | La TVA encore différée de la créance ouverte est **imposée** : transfert du reste entier, `D compte différé` (`tax_deferred`) / `C TVA due` (`tax`, base déclarée) — la forme exacte d'un transfert de 87-2a ; reclassement `base_deferred → base` pour un code sans impôt. Formulaire de la première période de `N` : 200 et 3xx. | L'impôt préalable différé de la dette ouverte est **déduit** : `D impôt préalable` (`tax`) / `C compte différé` (`tax_deferred`). | Le reste différé de la pièce tombe à zéro : son règlement en `N` n'écrit **aucun** transfert (87-2a, AC-7, par le grand livre), la TVA ayant été déclarée au 1.1.N. |

*Sans double imposition ni perte* (tests prescrits, AC-17) : sur la vie de chaque pièce, la somme des lignes `tax`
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
- **Le reste différé d'une pièce** : `vat_transfert::restes_de_la_piece_in_tx(PieceRef)` et le point d'entrée vide
  `sources_de_transition(tx, company_id, PieceRef) -> Vec<i64>` (87-2a, AC-6 ; 87-2b, AC-2), que cette story remplit.
- **La concordance** (83-3a) : calcul pur `vat_concordance::concorder` (`kesh-core/src/accounting/vat_concordance.rs:
  607`), réponse `ConcordanceTva { period, status, form, ledger, difference, discrepancies,
  designated_account_mismatches }` (`:330-339`), lecture `kesh-db/src/repositories/vat_concordance.rs:48`
  (`lignes_de_concordance`, comptes `VatPayable`/`VatRecoverable` seulement — les comptes différés n'y sont **pas**),
  service `kesh-api/src/services/rapports.rs:1038` (`concordance_tva_rapport`), route `GET /api/v1/vat-periods/{year}/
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
     }` (types de 87-2a), `PieceIgnoree { piece, motif: MotifIgnore }`.
2. **AC-2 — Les parts, par sens** :
   - `RecuVersConvenu` : pour chaque pièce dont le reste est non nul, `vat_transfert::calculer_transfert` avec
     `regle = du_avant = du`, `Issue::Encaissee` — le reste **entier** (réemploi, aucune formule neuve) ; reste vide →
     pièce absente ; incohérence (AC-4 de 87-2a) → `PieceIgnoree { motif: ResteIncoherent }` (la proposition se fait
     quand même pour les autres pièces ; l'écart se voit à la concordance, AC-12).
   - `ConvenuVersRecu` : pour chaque pièce sans reste différé, à lignes codées : par code, impôt `=
     vat::prorata_au_centime(impôt du code, du, ttc)` et base `= prorata_au_centime(base du code, du, ttc)` (la part
     **encore due**, AC-2 de 87-2a ; facture fournisseur ouverte : `du = ttc`, parts entières) ; code sans ligne `tax`
     : part de base par compte, même formule. Les lignes sont **l'inverse** d'un transfert (C-3a-2). Pièce sans ligne
     codée (antérieure à l'Epic 85, ou année non servie) → `PieceIgnoree { motif: NonCodee }` (à recoder d'abord,
     Epic 82) ; pièce qui a déjà un reste différé non nul (transition déjà passée, ou pièce écrite en différé) →
     `PieceIgnoree { motif: DejaDifferee }`.
   - Une part dont l'impôt ou la base arrondit à zéro n'est pas rendue (même règle que 87-2a) ; une pièce sans aucune
     part non nulle n'est pas proposée.
3. **AC-3 — Art. 107 OTVA (TDFN), point d'entrée nommé.** `fn transition_art_107(...) -> NonServi` déclarée dans le
   module, documentée « Epic 86 » ; `sens_de_la_transition` rend `MethodeForfaitaire` quand `N − 1` ou `N` n'est pas
   en méthode effective : aucune proposition, la route le dit (AC-6). L'Epic 86 branche son calcul derrière ce nom.
4. **AC-4 — Empreinte de la proposition.** `fn empreinte(&Proposition) -> String` : SHA-256 hexadécimal (crate
   `sha2`, déjà dépendance de `kesh-db` et `kesh-api` ; si `kesh-core` ne l'a pas, l'empreinte se calcule dans
   `kesh-db` sur une forme canonique rendue par le module pur) d'une forme canonique — pièces triées (genre, id), parts
   triées (code, compte), montants à quatre décimales. Une proposition identique rend la même empreinte ; tout montant,
   pièce ou compte changé la change (tests).

### B. La lecture et l'écriture (`kesh-db`)

5. **AC-5 — Dépôt `crates/kesh-db/src/repositories/vat_mode_transitions.rs`** :
   - `pieces_ouvertes_in_tx(tx, company_id, n_moins_1) -> Vec<PieceOuverte>` : factures client `validated` datées au
     plus du 31.12.`N − 1` dont le reste dû **actuel** (`invoice_settlements::amount_due`) est positif ; factures
     fournisseur `open` datées au plus du 31.12.`N − 1` ; lignes de l'écriture d'origine lues bornées par
     `je.company_id` ; `restes` par `restes_de_la_piece_in_tx` (87-2a). Lecture en lot (pas de N+1 : une requête par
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
       "totals": { "taxDue": "…", "inputTax": "…" }
     },
     "blockers": [ … ]
   }
   ```
   `proposal` est `null` quand `reason` ou `posted` n'est pas `null`. `blockers` (liste close, ordre fixe, calculés à
   la lecture, chacun = un refus que le `POST` rendrait) : `vat_payable_account_missing`,
   `vat_recoverable_account_missing`, `deferred_account_missing`, `deferred_account_ambiguous` (le choix de C-0-3, par
   la fonction de 87-1a, pour `ConvenuVersRecu`), `fiscal_year_unavailable` (aucun exercice ouvert au 1.1.N),
   `period_filed` (la période qui contient le 1.1.N est déposée et non rouverte, `vat_returns::find_current_for_period`),
   `not_registered_at_date`.
7. **AC-7 — `POST /api/v1/vat-transitions/{year}`**, corps `{ "proposalFingerprint": "…" }`. Administrateur et
   Comptable ; clé `read-write` (bloc des routes d'écriture comptable). Dans **une** transaction :
   1. verrou d'une sentinelle : `vat_years` de `(company_id, N)` `FOR UPDATE` (sérialise deux confirmations et un
      changement de réglage concurrent) ;
   2. `reason` non nul → `400 VAT_TRANSITION_NOT_APPLICABLE`, `details { reason }` ;
   3. transition active (AC-5) → `409 VAT_TRANSITION_ALREADY_POSTED`, `details { year, entries }` ;
   4. proposition recalculée sous le verrou ; empreinte différente → `409 VAT_TRANSITION_PROPOSAL_CHANGED`, `details {
      year }` (l'écran relit, C-3a-7) ; proposition vide → `409 VAT_TRANSITION_PROPOSAL_CHANGED` aussi si l'empreinte
      reçue n'est pas celle du vide, sinon `200` sans écriture ni trace ;
   5. **une écriture par pièce** (C-3a-4), datée du 1.1.N, journal OD, libellé normalisé « Transition TVA {N}
      (art. 106 OTVA) — {pièce} », lignes de la proposition (forme de 87-2a, `lignes_de_transfert`, inversées pour
      `ConvenuVersRecu`), par `journal_entries::create_in_tx` (tous les gels : exercice, verrou de période, `409
      VAT_PERIOD_FILED`, `ACCOUNT_FROZEN` ; contrôles de l'Epic 81) — le premier refus annule **tout** (C-3a-8 : une
      transition à moitié écrite laisserait l'année à moitié corrigée) ;
   6. audit `vat_transition.posted` (une entrée, `entity_type = 'vat_year'`, `entity_id = N`, acteur clé comprise) :
      `{ year, direction, fingerprint, entries: [{ journalEntryId, pieceKind, pieceId }], totals, ignored }` ;
   7. réponse `201` : la vue de l'AC-6 relue dans la transaction (`posted` rempli).
   Rejouée sur interblocage (`retry_app_on_deadlock`, patron des routes de décompte) ; ajoutée au registre des routes
   mutantes (`audit_route_registry.rs`, statut « tracée », rejeu déclaré), au bloc de `admin_pat_denied_e2e.rs` si la
   route y relève, et à `dates_recues_garde.rs` si elle reçoit une date (elle n'en reçoit pas : l'année est dans le
   chemin ; le dire au test si la garde l'exige).
8. **AC-8 — Annulation** (C-0-7) : par la contre-passation ordinaire de chaque écriture
   (`POST /journal-entries/{id}/reverse`, datée du jour ou de l'origine selon la route existante). Une transition dont
   toutes les écritures sont contre-passées ou supprimées n'est plus active : la `GET` la propose de nouveau, la `POST`
   l'accepte (C-3a-5). Une écriture de transition n'appartient à aucune pièce (`document_owners` ne la voit pas) : elle
   se modifie et se supprime comme une écriture saisie, sous les gels ; le reste des pièces suit le grand livre (87-2a,
   AC-6) — angle mort assumé A-5.

### C. La suite d'une pièce transitionnée — inventaire clos des gestes

9. **AC-9 — Règlement et paiement** : aucun code neuf — 87-2a et 87-2b lisent le reste au grand livre, transition
   comprise (`sources_de_transition`). Tests : convenu → reçu, règlement partiel puis total en `N` (transfert, différé
   à zéro) ; reçu → convenu, règlement en `N` (aucun transfert).
10. **AC-10 — Solde d'une pièce transitionnée** (`write_off_invoice`, chemin S2 de 87-2a) :
    - convenu → reçu (reste non nul) : escompte et perte → `Issue::Eteinte` (87-2a, inchangé) ;
    - **reçu → convenu** (écriture de vente en rôles différés, reste nul) : escompte et perte corrigent la TVA **sur le
      compte de TVA due** où la transition l'a portée — la forme de 85-5 (lignes `tax` au débit, base déclarée, 235),
      avec le compte de TVA due relu par l'accesseur de 87-2a (AC-10 de 87-2a) **au lieu** du compte de TVA lu sur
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
    | règlement daté de `N − 1` créé ou annulé **après** la confirmation | angle mort A-6 : la transition reste celle de la confirmation ; le reste de la pièce suit le grand livre et le dernier règlement solde le différé ; l'écart éventuel au 1.1.N se voit à la concordance |
    | pièces réglées entre le 1.1.N et la confirmation | **résolu par construction** (C-3a-3) : reçu → convenu, le règlement a transféré le reste (87-2a) et la pièce n'est plus proposée ; convenu → reçu, la part réglée n'est pas retirée (seule la part encore due l'est), déclarée une fois en `N − 1` |

### D. La concordance des comptes différés

13. **AC-13 — Bloc `deferredAccounts` de la concordance d'une période** (`GET /api/v1/vat-periods/{year}/{period}/
    concordance`) : **ajouté** à `ConcordanceTva` (champ facultatif, sérialisé seulement quand il est présent : la
    réponse d'une société sans compte différé ne change pas), présent quand l'année de la période est en reçu **ou**
    qu'un compte de rôle `VatPayableDeferred`/`VatRecoverableDeferred` a un solde non nul à la fin de la période.
    Calcul pur `vat_concordance::concorder_les_differes(e: &EntreeDifferes) -> Result<ConcordanceDifferes,
    InvariantConcordance>` (même module que 83-3a, la même liste fermée d'invariants élargie d'une variante si besoin) :
    - `asOf` = fin de la période ; `accounts[]` : par compte différé, `{ accountId, number, name, balance }` (solde des
      lignes datées au plus `asOf`, sens du côté) ;
    - `openPieces` : `Σ` des restes, par compte différé, des **unités** ouvertes — une unité est une pièce, ou
      plusieurs pièces qui partagent une écriture de règlement (groupe) ; ouverte = reste dû à `asOf` positif (règlements
      datés au plus `asOf`) ; restes calculés par la règle de 87-2a sur les seules lignes datées au plus `asOf` ;
    - `discrepancies[]` (liste fermée de genres, `kind`) : `unattributed_line` (ligne d'un compte différé dans une
      écriture d'aucune pièce ni transition — saisie, écriture modifiée), `closed_piece_remaining` (unité soldée à
      `asOf` dont le reste n'est pas nul), `negative_remaining` (unité dont un reste est de sens contraire),
      `reversed_after_date` (écriture d'une pièce dont la contre-passation est postérieure à `asOf` — le règlement a
      été annulé après la période) ; chacune `{ kind, accountId, amount, entryId?, lineId?, pieces?: [{kind, id}] }` ;
      une paire écriture/contre-passation sans pièce, toutes deux au plus `asOf`, s'annule et n'est pas listée ;
    - `difference = Σ balance − Σ openPieces` par compte ; **invariant exact** : `difference = Σ amount` des écarts
      du compte — sinon `InvariantConcordance`, un bug, jamais un écart ;
    - `status` propre au bloc : `balanced` | `discrepancies` (le `status` de la concordance, liste fermée, ne change
      pas, C-3a-9).
    Lecture neuve dans `kesh-db/src/repositories/vat_concordance.rs` (lignes des comptes différés datées au plus
    `asOf`, propriété de leurs écritures par `document_owners`, sources de transition), bornée par `company_id`,
    dans le même instantané que la concordance (même transaction de lecture du service `concordance_tva_rapport`).
14. **AC-14 — Avertissement des réglages** : la branche « mode » de `TRANSITION_ENTRIES_NOT_PROPOSED`
    (`vat_settings.rs:1010` du cœur) est **retirée** — Kesh propose désormais ces écritures. La branche « méthode »
    est celle de 86-8 ; à l'intégration, la condition est la conjonction des deux décisions (après 86-8 et 87-3a,
    l'avertissement n'est plus émis ; le code reste dans la liste fermée, documenté « n'est plus émis », pour ne pas
    changer le contrat). Les tests `transition_entries_not_proposed` et voisins (`vat_settings_tests.rs:~554`, `:~896`)
    sont réécrits en conséquence ; si 86-8 est déjà fusionnée à l'étape 0, le test devient « jamais émis ».

### E. Contrat, documentation, droits

15. **AC-15 — `docs/api-external.md`** : section « Transition convenu ↔ reçu — `GET|POST /api/v1/vat-transitions/
    {year}` » (*depuis la release de l'Epic 87*) : forme, sens des corrections (table du Contexte), refus
    (`VAT_TRANSITION_NOT_APPLICABLE`, `VAT_TRANSITION_ALREADY_POSTED`, `VAT_TRANSITION_PROPOSAL_CHANGED`, ceux de la
    création d'écriture), annulation par contre-passation, audit ; ⚠️ refus neuf `409 VAT_TRANSITION_POSTED_FOR_PIECE`
    sur l'avoir, la dévalidation, l'annulation et le repassage en brouillon d'une pièce transitionnée ; bloc
    `deferredAccounts` de la concordance (ajout) ; l'avertissement de réglage qui n'est plus émis ; table des routes.
16. **AC-16 — i18n, quatre locales** : `audit-log-action-vat-transition-posted` ; messages des refus neufs
    (`vat-transitions-not-applicable`, `vat-transitions-already-posted`, `vat-transitions-proposal-changed`,
    `…-posted-for-piece` pour la fiche de facture, d'avoir et de facture fournisseur) ; libellé de l'écriture
    (« Transition TVA { $year } (art. 106 OTVA) — { $piece } », dans la langue de la société) ; libellés des genres
    d'écart du bloc différé (servis à 87-3b, déclarés ici si le serveur les rend traduits, sinon par 87-3b) ;
    `sitesTotal` recompté ; texte de l'avertissement de l'AC-14 relu.
17. **AC-17 — Manuel FR** (`.tex`) : `rapports-comptables.tex` (TVA : changement de mode, la table des corrections,
    confirmation, annulation, pièces non codées, concordance des comptes différés) ; `facturation.tex` et
    `factures-fournisseurs-et-paiements.tex` (refus AC-11 et le chemin). L'écran est 87-3b ; captures avec elle.
18. **AC-18 — RBAC et multi-société** : `GET` tout rôle et clés ; `POST` Administrateur et Comptable, clé `read-write`
    (Consultation `403`, clé `read` `403`, sans jeton `401`) ; toutes les lectures par `company_id` ; test à deux
    sociétés (réglages, pièces, audit de l'autre invisibles ; une transition de l'une n'est pas active pour l'autre).
    Non exposée par le serveur MCP.

## Tests prescrits (tests d'abord)

Unitaires (`vat_mode_transition_tests.rs`) : `sens_de_la_transition` (six cas : non réglée × 2, même mode, deux sens,
TDFN) ; `ConvenuVersRecu` : facture à deux codes réglée à 40 % en `N − 1` → parts à 60 %, lignes inversées ; facture
fournisseur ouverte → parts entières ; pièce non codée et pièce déjà différée ignorées ; `RecuVersConvenu` : reste
entier par `calculer_transfert` (une seule formule) ; empreinte stable et sensible.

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
- TDFN en `N` → `reason = net_tax_rate_epic_86`, `POST` → `400` ;
- concordance : quatre genres d'écart, chacun seul ; invariant ; bloc absent pour une société sans compte différé
  (réponse identique à 83-3a, octet pour octet) ;
- RBAC et multi-société (AC-18) ; audit (`vat_transition.posted`, acteur clé).

**Mutations prescrites** : M1 calculer la part `ConvenuVersRecu` sur le TTC entier au lieu de la part due → test
« 400 encaissés » rouge (double retrait) ; M2 écrire la transition `ConvenuVersRecu` dans le sens d'un transfert →
double imposition constatée ; M3 ne pas inclure les contre-passations dans `sources_de_transition` → test
« contre-passée puis réglée » rouge ; M4 lire l'empreinte hors du verrou → test de course (deux `POST`) rouge ou
documenté ; M5 retirer le refus AC-11 de l'avoir → test « sans double » de l'avoir rouge ; M6 omettre
`reversed_after_date` → invariant de la concordance rompu sur le cas monté.

## Tâches

- [ ] T0 — Étape 0 : recontrôler 87-2a et 87-2b livrés (noms, `sources_de_transition`), 87-1a (choix du compte
  différé), 86-8 (nom du module, état de l'avertissement), 85-5 (forme du solde) ; lignes citées au Change Log.
- [ ] T1 — Tests d'abord.
- [ ] T2 — `kesh-core` : `vat_mode_transition.rs`, bloc différé de `vat_concordance.rs`, avertissement (AC-14).
- [ ] T3 — `kesh-db` : `vat_mode_transitions.rs` (pièces, transition active, `sources_de_transition`), écriture
  atomique, audit ; motifs AC-11 ; branche S2 (AC-10) ; lecture du bloc différé.
- [ ] T4 — `kesh-api` : routes, montage (`lib.rs`), erreurs, `audit_labels.rs`, registres de test, service de la
  concordance.
- [ ] T5 — i18n, manuel FR, `docs/api-external.md`.
- [ ] T6 — Mutations ; gate complet (dépôts `kesh-db`).

## Dev Notes

- **Modules touchés** : `kesh-core` (`vat_mode_transition.rs` neuf, `vat_concordance.rs`, `vat_settings.rs`,
  `vat.rs` si `prorata_au_centime` n'y est pas encore) ; `kesh-db` (`vat_mode_transitions.rs` neuf,
  `vat_transfert.rs`, `vat_concordance.rs`, `credit_notes.rs`, `invoices.rs`, `supplier_invoices.rs`,
  `invoice_settlements_write.rs`, `errors.rs`) ; `kesh-api` (`routes/vat_transitions.rs` neuf, `lib.rs`, `errors.rs`,
  `audit_labels.rs`, `services/rapports.rs`, tests de registres) ; `kesh-i18n` ; `docs/`. **Plus de cinq modules** :
  dérogation ci-dessous.
- **Verrous** : sentinelle `vat_years (company, N) FOR UPDATE` en tête de la `POST` ; puis les pièces sont lues (les
  factures `FOR UPDATE` par id croissant, comme le groupe de 43-1a, pour qu'un règlement concurrent attende), puis
  les écritures. Un règlement concurrent qui passe avant la sentinelle change l'empreinte → `409 …PROPOSAL_CHANGED`.
- **Ce qui ne change pas** : les réglages par année et leurs contrôles (hors AC-14), les gels, la concordance de
  83-3a quand le bloc est absent.

### Dérogation à la règle de splitting

La story réunit trois volets qui partagent un seul calcul (le reste différé d'une pièce, 87-2a) : la transition
(route, écriture), les gestes qui la respectent (AC-10, AC-11) et la concordance du différé. Les séparer ferait
écrire la règle du reste trois fois en recontrôle. Risque accepté, signalé : **découpage proposé** (non appliqué,
à l'arbitrage de l'orchestrateur) — 87-3a-i transition et gestes (AC-1 à AC-12, AC-14), 87-3a-ii concordance des
comptes différés (AC-13), qui peut se développer en parallèle de 87-3b.

## Dépendances (recontrôlées à l'étape 0)

- **87-2a** : `calculer_transfert`, `lignes_de_transfert`, `restes_de_la_piece_in_tx`, le point d'entrée
  `sources_de_transition` (créé vide, rempli ici), `vat::prorata_au_centime`, l'accesseur du compte de TVA due, la
  branche S2 du solde (AC-10 s'y ajoute), le traitement « groupe de transfert » des avertissements de taux (les
  lignes de transition `RecuVersConvenu` en sont ; celles de `ConvenuVersRecu` aussi — un groupe à une ligne
  `tax_deferred` et une ligne `tax` du même code).
- **87-2b** : `PieceRef::SupplierInvoice`, accesseur du compte d'impôt préalable, côté par rôle du compte différé, motif
  d'annulation `SupplierInvoicePaidWithVatTransfer` (AC-12 s'y adosse).
- **87-1a** : choix du compte différé (C-0-3) et ses refus, réemployés pour `ConvenuVersRecu` (blockers
  `deferred_account_missing`, `deferred_account_ambiguous`) ; rang 6 élargi.
- **87-3b** : l'écran (proposition au changement de mode et depuis le décompte, confirmation, bloc différé de la
  concordance) consomme exactement les formes des AC-6, AC-7 et AC-13.
- **Epic 85** : 85-4a (écritures de vente codées : les lignes que lit `ConvenuVersRecu`) ; 85-5 (forme du solde codé,
  réemployée par l'AC-10) ; 85-7a (achats codés).
- **Epic 83** : 83-3a (concordance, étendue) ; formulaire (235 d'une base au débit, 400/405, 200 par base déclarée).
- **Epic 84** : `VAT_PERIOD_FILED`, `find_current_for_period`, réouverture (84-4a).
- **Epic 86** : 86-8 (module `vat_transitions.rs` — nom évité ; branche « méthode » de l'avertissement) ; l'art. 107
  OTVA se branche sur `transition_art_107` (AC-3).
- **Epic TVA-4b** : aucune dépendance.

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
- **Q-3a-1** — **Chiffre de la correction convenu → reçu** : au formulaire, la TVA retirée sur les créances ouvertes
  tombe au 235 (diminution) par la règle existante d'une base au débit. Tranché ainsi ; à confirmer sur le formulaire
  de l'AFC (aucune case dédiée relue dans `droit-tva.md`).
- **Q-3a-2** — **Pièces non codées** (antérieures à l'Epic 85) ouvertes au changement : non proposées, listées
  « à recoder » ; Kesh n'écrit pas de correction sans code. Tranché ainsi.
- **Q-3a-3** — **Fin et début d'assujettissement** (pas de changement de mode, mais même problème des pièces
  ouvertes) : hors de cette story (angle mort A-1 de 87-2a).

## Notes de version

- **Changement de mode convenu ↔ reçu** : Kesh propose, pour l'année du changement, les corrections de l'art. 106 OTVA
  sur les créances et dettes ouvertes (`GET /api/v1/vat-transitions/{year}`) et les écrit une fois confirmées (une
  écriture par pièce, datée du 1er janvier, `POST`) ; la concordance de la TVA rapproche le solde des comptes différés
  des pièces ouvertes. ⚠️ Refus neuf `409 VAT_TRANSITION_POSTED_FOR_PIECE` sur l'avoir, la dévalidation et
  l'annulation d'une pièce transitionnée (contre-passer d'abord sa transition) ; l'avertissement
  `TRANSITION_ENTRIES_NOT_PROPOSED` n'est plus émis pour un changement de mode.

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif ; même agent que 87-2a et 87-2b, fiches tenues
  cohérentes). Statut `drafted`.
