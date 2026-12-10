# Story 86-4 : Les documents en TDFN et au taux forfaitaire

Status: drafted

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception, story 6.2). Fiche écrite le 2026-12-10 en mode non
interactif, en même temps que ses sœurs (aucune n'existait à la rédaction) ; les choix sont écrits sous « Choix
autonomes et questions produit » (C-4-k, Q-4-k), à reporter au registre par l'orchestrateur. Story déjà découpée au
kickoff (C-0-5) : elle ne se découpe pas davantage (dérogation motivée plus bas). **Elle se développe après la fin de
l'Epic 85** (ordre de développement du fichier d'epic) : ses lignes « au code » décrivent la branche d'aujourd'hui,
où les documents ne sont **pas encore codés** ; l'étape 0 les recontrôle sur la branche qui aura repris l'Epic 85.*

## Story

En tant que **Comptable ou Administrateur** d'une société dont l'année est réglée au **taux de la dette fiscale
nette** (TDFN) ou au **taux forfaitaire**,
je veux **que mes factures, avoirs, soldes et factures fournisseur de cette année affichent le taux légal et se
comptabilisent TVA comprise contre le code d'activité, sans aucune ligne de TVA ni impôt préalable**,
afin que **le grand livre porte exactement ce que le décompte TDFN compte (chiffre d'affaires TVA comprise par
activité, art. 37 LTVA, eCH-0217 ch. 3.2) et que la facture remise au client indique le taux légal (Info TVA 12,
ch. 1.2)**.

## Contexte

- **Conception § 1.4** : « Les factures affichent le taux légal (`rate_category` du code) et se comptabilisent TVA
  comprise, sans ligne de TVA. » La ligne de vente porte un **code d'activité**, en rôle `base`, pour le montant TVA
  comprise ; l'impôt se calcule au décompte (86-5a) et s'écrit une fois (86-7). Le taux forfaitaire « emploie la même
  mécanique ».
- **Conception § 1.6** (documents codés, Epic 85) : la validation écrit des lignes codées ; les diminutions (avoirs,
  escomptes, pertes) sont codées avec le code de la vente, au débit ; `write_off_vat` passe à une ventilation par code.
- **Conception § 12, TVA-5 (5.2 à 5.5) et TVA-6 (6.2)** ; principe 4 de la conception (« le réglage de l'année
  gouverne … se lisent à la date de chaque ligne »).
- **Droit** (`droit-tva.md` § 1, 1.2) : TDFN et taux forfaitaire : base = contre-prestations **TVA comprise** ;
  « Die Ermittlung der Vorsteuer entfällt » — **aucun impôt préalable** ; la facture indique le taux légal même en TDFN.
- **Registre** : **C-0-3** (partage avec l'Epic 85 : il code les documents, 86-4 traite la date en TDFN ou en taux
  forfaitaire ; se réduit à ce que l'Epic 85 laisse), **Q-0-1** (le taux affiché vient de la catégorie du code ; une
  activité à deux taux légaux a deux codes), **Q-0-2** (diminutions en TDFN : code d'activité de la vente, au débit ;
  report au 235 à confirmer, constante de 86-5a), **C-0-11** (TDFN **et** contre-prestations reçues : non servi
  jusqu'à l'Epic 87).
- **Epic 85** (fichier d'epic `epic-85-documents-codes.md`, worktree `e85-epic`, lu en lecture seule ; **aucune fiche
  85-x n'existait à la rédaction**) : il code les documents des années en méthode **effective** et en **convenu** ;
  pour une année en TDFN, en taux forfaitaire ou en reçu il garde l'écriture actuelle **sans code**, avec
  l'avertissement `VAT_DOCUMENT_NOT_CODED` (son **C-0-4** : « Réversible : les Epics 86 et 87 remplacent la
  branche »). **86-4 remplace cette branche pour la TDFN et le taux forfaitaire, en convenu** ; le reçu (seul ou combiné
  à la TDFN) garde la branche de l'Epic 85 jusqu'à l'Epic 87.
- **Noms partagés de l'Epic 86** (fichier d'epic) : `vat_codes.activity_id`, « code d'activité » (genre `sale`,
  chiffre `NULL`, catégorie de taux obligatoire = taux légal affiché, méthodes ⊆ {`net_tax_rate`, `flat_rate`},
  juridiction `CH`), avertissement `VAT_NET_RATE_MISSING` (averti à la saisie). **Écarts motivés** : un avertissement
  neuf, `VAT_DOCUMENT_METHOD_DIFFERS` (avoir ou solde daté d'une autre méthode que sa facture, C-4-6), et le refus
  `VAT_CODE_REQUIRED` de l'Epic 85 **étendu** aux ventes d'une année en TDFN ou en taux forfaitaire (C-4-4) — aucun
  autre code neuf.

## Acceptance Criteria

### La règle commune — « méthode au taux net »

1. **AC-1 — Un seul prédicat.** `VatMethod::impot_au_decompte(self) -> bool` (`crates/kesh-core/src/accounting/vat_codes.rs`,
   à côté de `VatMethod`, `:120`) rend `true` pour `NetTaxRate` et `FlatRate`, `false` pour `Effective` ; c'est la
   **seule** écriture du test « TDFN ou taux forfaitaire » du dépôt : les deux `matches!` existants
   (`vat_lines.rs:556`, `vat_recoding.rs:186`) et toute branche neuve de cette story l'appellent. Si 86-1 ou 86-3 a déjà
   posé un prédicat équivalent sous un autre nom, 86-4 le réemploie (aucun second nom ; Dépendances).
2. **AC-2 — Quand la branche s'applique.** Un document (facture, avoir, solde, facture fournisseur) prend la branche
   « au taux net » **si et seulement si** le statut TVA de sa date (`vat_settings::status_at_on`, `repositories/vat_settings.rs:107`)
   est `Assujetti` avec `reglage.method.impot_au_decompte()` **et** `reglage.consideration = Agreed`. Date non
   assujettie : comportement de l'Epic 85 (lignes sans TVA, codes imposables refusés). Méthode effective : Epic 85.
   **Reçu** (avec ou sans TDFN) : branche de l'Epic 85 (`VAT_DOCUMENT_NOT_CODED`, écriture d'avant), inchangée
   jusqu'à l'Epic 87 (C-0-11). La date jugée est celle du document : facture `invoices.date`, avoir `credit_notes.date`,
   solde `settled_on`, facture fournisseur `invoice_date`.
3. **AC-3 — Ce que la branche écrit** (pour les quatre écritures ci-dessous) : **exactement** les lignes codées que
   l'Epic 85 écrirait en méthode effective, à trois différences près, et à aucune autre :
   (a) **aucune ligne en rôle `tax`** (ni TVA due, ni impôt préalable, ni ligne de TVA seule à base déclarée), et
   aucun compte désigné de TVA dans les rôles écrits (`GeneratedLines.roles` sans `VatPayable` ni `VatRecoverable` :
   la garde `check_written` ne réclame donc pas un compte de TVA que l'écriture n'écrit pas) ;
   (b) chaque ligne de base reçoit la **TVA légale** de sa part (AC-5), si bien que son montant est **TVA comprise** ;
   (c) les codes sont ceux valides pour la méthode de la date (proposition, AC-9), contrôlés par `create_in_tx`
   (rangs 1 à 10, `vat_lines.rs`) comme toute ligne codée. La créance (ou la dette fournisseur), la ligne d'arrondi
   aux 5 centimes et leur **position** (créance première ligne au débit, arrondi dernière ligne :
   `invoices.rs:2059-2075`) sont **identiques** à celles de la méthode effective : un client paie le même montant.
4. **AC-4 — Groupes.** Une ligne de base par (compte, code), comme l'Epic 85 ; chaque code a son groupe
   (`vat_group` ≥ 1, un groupe par code, numérotés par code croissant) : aucun groupe à deux codes (rang 9), aucune
   ligne de TVA sans base (rang 10, sans objet).

### Le montant TVA comprise — un seul calcul

5. **AC-5 — `ventiler_tva_comprise`.** Une fonction pure unique de `kesh-core` (`accounting/vat.rs`), appelée par
   les quatre écritures, reçoit les parts HT d'un document par clé (compte, code) avec le taux légal de chacune et la
   règle d'arrondi de la pièce, et rend le montant TVA comprise de chaque clé :
   - règle `per_line` (pièces existantes, Epic 85 C-0-6) : TVA comprise d'une clé = Σ de ses `line_total` + Σ des
     `line_vat_amount(line_total, taux)` de ses lignes (arrondi par ligne, `vat.rs:40`, DC7) — **comme le PDF** ;
   - règle `per_rate` (pièces neuves de l'Epic 85) : la TVA de chaque taux est celle du **pied** de l'Epic 85 (85-3,
     fonction pure du pied : centime par taux), répartie entre les clés de ce taux **au prorata de leur HT, méthode du
     plus grand reste** (au centime ; égalité départagée par clé croissante) ;
   - **invariant** (les deux règles) : Σ des montants TVA comprise = **brut du pied** (`footer.gross` de l'Epic 85,
     avant l'arrondi aux 5 centimes) = débit de créance − écart d'arrondi. Aucun second calcul du brut : la fonction
     lit le pied, elle ne le recalcule pas.
   - Branche `gross` (prix saisis TTC, story 8.3 de l'Epic 88) : la TVA comprise d'une ligne `gross` est son brut tel
     que 8.3 le calcule ; tant que `gross` est refusé (`PRICE_TYPE_NOT_SERVED`, Epic 85 C-0-7), la branche est
     déclarée et testée par le seul cas `net` (Dépendances).
6. **AC-6 — Taux légal.** Le taux légal d'une ligne est celui de la **catégorie du code** à la date du document
   (`vat_rates`, juridiction du code, Epic 81 ; Q-0-1), jamais un taux saisi ni celui de l'article ; un code sans
   catégorie (exportation, exclue, exonérée, hors champ) a une TVA légale nulle : sa base TVA comprise = son HT. La
   colonne `vat_rate` des lignes de document reste l'**instantané** recalculé depuis le code (Epic 85, principe 2).

### Facture client

7. **AC-7 — Validation.** `invoices::validate_invoice` (`repositories/invoices.rs:2223`) d'une facture datée d'une
   année au taux net (AC-2) écrit : débit créance (brut, arrondi compris), crédit de chaque (compte de produit, code)
   au montant TVA comprise (AC-5), ligne d'arrondi s'il y a lieu — **aucune ligne de TVA due**. Le total de la
   facture, son reste dû, sa QR-facture et son PDF sont **identiques** à ceux de la même facture en méthode effective
   (test de parité).
8. **AC-8 — Ligne sans code refusée.** À la validation d'une facture datée d'une année au taux net, toute ligne
   chiffrée sans code est refusée `400 VAT_CODE_REQUIRED` (refus de l'Epic 85, même forme, même `details`, la ligne
   nommée) : une ligne sans code d'activité ne compterait à aucune activité du décompte (certitude ; C-4-4). Le
   brouillon reste libre.
9. **AC-9 — Proposition du code d'activité.** Sur une ligne de facture (et sur la ligne d'article), le code proposé
   suit l'ordre de l'Epic 85 (saisi → article → défaut du compte de produit), **avec l'équivalence de méthode à chaque
   rang autre que « saisi »** : un code d'article ou de compte non valide pour la méthode de la date est remplacé par
   son équivalent actif et valide pour cette méthode (`vat_code_equivalences`), sinon aucun code n'est proposé. Une
   date en TDFN propose donc le code d'activité équivalent du code de vente suisse (codes et équivalences proposés par
   86-1, C-0-9). Aujourd'hui `proposer_code` rend le code d'article **tel quel** (`vat_lines.rs:236-259`) : si 85-4a
   ou 86-3 ne l'a pas déjà étendu, 86-4 étend le rang « article » à l'équivalence (même règle que le rang « compte »,
   `vat_lines.rs:279-289`), sans dupliquer la recherche d'équivalence (Dépendances).
10. **AC-10 — Le PDF et la QR-facture affichent le taux légal.** Le PDF d'une facture TDFN montre, par ligne et au
    pied (« TVA par taux », Epic 85-3 et 85-6), le **taux légal** de la catégorie du code et la TVA légale ; aucune
    mention d'exonération n'est ajoutée pour un code d'activité (genre `sale`, chiffre `NULL` : les mentions de 85-6
    se lisent au genre et au chiffre) ; le montant de la QR-facture est le total à payer, identique à celui de la
    méthode effective. Aucun mot « TDFN » ni « taux net » n'apparaît sur le document remis au client (le taux net est
    une affaire entre l'assujetti et l'AFC). Le PDF figé (`freeze_pdf`) suit sans changement.
11. **AC-11 — Taux net manquant : averti.** Une ligne dont le code d'activité n'a pas de taux net pour l'année du
    document (`vat_net_rates`) n'est **pas** refusée : la validation rend l'avertissement `VAT_NET_RATE_MISSING`
    (fonction de 86-3, mêmes `details` : activité, année) dans sa réponse et l'écrit dans les détails de l'entrée
    d'audit existante de la validation (`invoice.validated`) ; aucune action d'audit neuve.

### Avoir

12. **AC-12 — Contre-passation codée au taux net.** `credit_notes::create_credit_note`
    (`repositories/credit_notes.rs:396`) d'un avoir daté d'une année au taux net écrit le **miroir** de l'écriture de
    la facture : crédit créance, **débit** de chaque (compte de produit, code) au montant TVA comprise, arrondi recopié
    (`credit_notes.rs:770-794`), **aucune ligne de TVA due** ; les lignes d'avoir héritent du code, du taux, du type et
    de la règle d'arrondi de la ligne de facture (85-5). Pour une facture et son avoir tous deux au taux net, les deux
    écritures s'annulent **compte par compte et code par code** (patron du test
    `contre_passation_cancels_invoice_entry_account_by_account`, `credit_notes.rs:1190`). Le refus de 85-1 (TVA de la
    vente introuvable) ne se lève **pas** quand l'écriture de vente n'a aucune ligne de TVA et que l'avoir n'en
    contre-passe aucune (Dépendances, 85-1).
13. **AC-13 — Méthode différente de celle de la facture.** Un avoir suit la méthode de **sa** date (AC-2). Si la
    facture a été validée dans une année d'une autre méthode : chaque ligne d'avoir prend le code de la ligne de facture
    **traduit par l'équivalence** vers la méthode de l'avoir (s'il n'est pas valide pour elle) ; sans équivalent valide,
    `400 VAT_CODE_NOT_VALID_FOR_METHOD` (refus de l'Epic 81, réemployé par l'Epic 85) nomme la ligne ; sinon l'avoir
    s'écrit selon la méthode de sa date et rend l'avertissement **`VAT_DOCUMENT_METHOD_DIFFERS`**
    (`details` : `documentMethod`, `invoiceMethod`, `invoiceId`), écrit dans les détails de l'audit de l'avoir. Q-4-2
    (règle à confirmer).

### Soldes (escompte, perte)

14. **AC-14 — Ventilation par code, sans TVA séparée.** `invoice_settlements_write::write_off_invoice`
    (`repositories/invoice_settlements_write.rs:618`) d'un solde daté d'une année au taux net, pour une nature qui
    corrige la TVA (`SettlementWriteOffNature::corrects_vat`, `entities/invoice_settlement.rs:162` : escompte, perte) :
    le montant soldé est réparti entre les codes de la facture **au prorata de leur montant TVA comprise** (plus grand
    reste, au centime, AC-5 pour le départage), une ligne de **débit** par code sur le compte de la nature, codée en
    rôle `base` avec le code d'activité de la vente (Q-0-2), **aucune ligne de TVA due** ; `write_off_vat` (C-4-7) ne
    porte **aucune** correction de TVA (vide, comme un solde sans TVA aujourd'hui). Frais bancaires et reste
    d'arrondi : inchangés (non codés). Σ des lignes de nature = montant soldé.
15. **AC-15 — Méthode différente** : même règle que l'AC-13 (codes traduits par l'équivalence, refus sans équivalent,
    `VAT_DOCUMENT_METHOD_DIFFERS`), sur la date du solde.

### Facture fournisseur

16. **AC-16 — Aucun impôt préalable.** `supplier_invoices::validate_in_tx` (`repositories/supplier_invoices.rs:2075`)
    d'une facture fournisseur datée d'une année au taux net écrit : débit de chaque ligne de charge au montant **TVA
    comprise** de la ligne — sa base + sa TVA, la TVA étant la **TVA facturée saisie** (`vat_amount`, Epic 85-7a) si
    elle est saisie, sinon la TVA calculée de la ligne comme l'Epic 85 la calcule —, crédit créanciers inchangé, **aucune
    ligne d'impôt préalable**, aucune part non déductible scindée (tout est charge). **Invariant** : le crédit aux
    créanciers est identique à celui de la même pièce en méthode effective (test de parité). La TVA facturée saisie
    reste **informative** : elle est gardée sur la ligne, elle entre dans le montant de la charge, elle ne crée aucune
    ligne de TVA ; l'avertissement d'écart de l'Epic 85 (`VAT_AMOUNT_DEVIATION`) reste tel qu'il est.
17. **AC-17 — Codes d'une ligne fournisseur.** Une ligne fournisseur peut rester **sans code** à une date au taux
    net (aucun `VAT_CODE_REQUIRED` côté achat : aucun impôt préalable à compter ; C-4-4). Une ligne qui porte un code
    l'écrit sur la ligne de charge en rôle `base` (code d'acquisition compris : l'impôt sur les acquisitions se calcule
    au décompte depuis la base, 86-3 et 86-5a) et passe les contrôles de `create_in_tx` : un code d'impôt préalable non
    valide pour la méthode est refusé `400 VAT_CODE_NOT_VALID_FOR_METHOD` (rang 4, existant ; certitude), la ligne
    nommée. La proposition (AC-9) ne propose pas un code d'impôt préalable non valide pour la méthode.
18. **AC-18 — Ligne de TVA seule** (TVA d'importation, `declared_base_amount`, Epic 85-7a) : à une date au taux net,
    elle s'écrit comme une **charge** sans code, sur le compte de charge de la ligne, pour le montant de TVA payé
    (non déductible en TDFN). Pièce importée (`imported_supplier_invoices`) : la complétion crée un brouillon
    (`create_draft_in_tx_with_policy`, `routes/imported_supplier_invoices.rs:221`) puis passe par la même validation —
    aucun chemin propre.

### Transverses

19. **AC-19 — Inventaire clos des écritures de document** (Dev Notes, « Inventaire de l'AC-19 ») : tout appel de
    `journal_entries::create_in_tx` dans `repositories/{invoices,credit_notes,invoice_settlements_write,supplier_invoices}.rs`
    est classé soit **« branché »** (respecte la méthode à la date : validation de facture, avoir, solde, validation de
    facture fournisseur), soit **« sans TVA »** (règlement, paiement : ni code ni ligne de TVA, la méthode est sans
    effet) ; un test de garde (`crates/kesh-db/tests/ecritures_de_documents_closes.rs`, lecture des sources) rougit
    sur un appel neuf non classé. Les chemins hors de ces fichiers qui écrivent l'écriture d'un document (lot de
    paiement, règlement groupé, rapprochement, annulation de règlement, dévalidation) sont listés avec leur classe.
20. **AC-20 — Le gel tient.** Toutes les écritures passent par `create_in_tx` (gels des Epics 84 et 88 :
    `409 VAT_PERIOD_FILED` sur une ligne codée datée d'une période déposée) ; aucun chemin neuf ne les contourne.
21. **AC-21 — Les documents déjà validés ne changent pas.** Une facture, un avoir, un solde ou une facture
    fournisseur validé avant le déploiement (écriture sans code, avec ligne de TVA, branche `VAT_DOCUMENT_NOT_CODED`)
    n'est ni relu ni réécrit ; la concordance (86-5a) et le recodage (86-3) les montrent. Aucune migration, aucune
    donnée écrite.
22. **AC-22 — Écran.** (a) Formulaire de facture, d'avoir (dialogue), de solde (dialogue) et de facture fournisseur :
    à une date d'une année au taux net, un avis informatif unique (composant `VatMethodNotice.svelte` dans
    `frontend/src/lib/features/vat-settings/`, lisant `GET /api/v1/vat-settings/status?date=`,
    `vat-settings.api.ts:35`) dit « Année au taux de la dette fiscale nette (ou : au taux forfaitaire) : la facture
    affiche le taux légal et se comptabilise TVA comprise, sans ligne de TVA » (facture, avoir, solde) ou « … : aucun
    impôt préalable ; la TVA facturée entre dans la charge » (facture fournisseur) ; aucun avis en effective, hors
    assujettissement ou en reçu (l'avis de l'Epic 85 y reste). (b) Le sélecteur de code de la ligne (composant unique
    de l'Epic 81/82, ligne de facture et d'article de 85-4b) **propose et montre** le code d'activité (AC-9). (c) Le
    dialogue du solde dit « sans correction de TVA » au lieu de la ventilation de TVA en TDFN. (d) Les avertissements
    `VAT_NET_RATE_MISSING` et `VAT_DOCUMENT_METHOD_DIFFERS` s'affichent comme les autres avertissements de document
    (Epic 85). Aucun écran neuf.
23. **AC-23 — Contrat et documentation.** `docs/api-external.md` : dans les sections des factures (validation), des
    avoirs, du solde du reste et du cycle d'une facture fournisseur, un paragraphe « TDFN et taux forfaitaire »
    (écriture, refus et avertissements, parité des totaux), marqué ⚠️ changement de contrat ; la liste des refus et
    avertissements gagne `VAT_DOCUMENT_METHOD_DIFFERS` et l'extension de `VAT_CODE_REQUIRED`. Gardes de
    `crates/kesh-api/tests/textes_coherents.rs` vertes.
24. **AC-24 — i18n.** Messages serveur de `VAT_DOCUMENT_METHOD_DIFFERS` et clés de l'avis et du dialogue de solde,
    quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), bloc propre à la story ; `sitesTotal`
    de `i18n-keys.test.ts` **recompté** depuis la source ; `npm run lint-i18n-ownership` vert.
25. **AC-25 — Manuel FR** (`.tex` seul, aucun PDF) : `chapitres/utilisateur/facturation.tex`, sous-section neuve
    `\subsection{Facturer en TDFN ou au taux forfaitaire}\label{sec:facturer-tdfn}` après « Valider une facture »
    (`:230`) : taux légal affiché, écriture TVA comprise sans ligne de TVA, code d'activité proposé, ligne sans code
    refusée, avoir et solde (diminutions au débit, code de la vente), avoir ou solde d'une autre méthode
    (avertissement, règle à confirmer), documents déjà validés inchangés ; `factures-fournisseurs-et-paiements.tex`,
    « Saisir une facture fournisseur » (`:10`) : aucun impôt préalable, TVA facturée dans la charge, TVA d'importation
    en charge ; renvoi au chapitre TVA (`rapports-comptables.tex`, section des activités écrite par 86-2). Tout
    compteur de ces fichiers recompté.
26. **AC-26 — RBAC et multi-société.** Aucune route neuve ; les routes existantes gardent leurs rangs (valider :
    Comptable et Administrateur, clé `read-write`) ; le statut TVA, les codes, les équivalences et les taux nets lus
    le sont **de la société du document** (test à deux sociétés : B en TDFN, A en effective, la facture de A s'écrit
    en effective).

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle)** : la branche a repris les têtes de l'Epic 84 et de l'Epic 85 (C-0-1) ; lire ce
  qu'ont livré 85-1, 85-2, 85-3, 85-4a, 85-4b, 85-5, 85-6, 85-7a, 85-7b et les sœurs 86-1, 86-2, 86-3 (Dépendances) ;
  citer au Change Log les lignes lues : générateurs codés de l'Epic 85 (noms, signatures), fonction du pied et sa
  forme `footer`, branche `VAT_DOCUMENT_NOT_CODED`, refus 85-1, forme de `write_off_vat` par code, calcul de la TVA
  d'une ligne fournisseur (`vat_amount`), prédicat de 86-1/86-3, fonction de `VAT_NET_RATE_MISSING`, extension de
  `proposer_code` au rang article. **Si l'Epic 85 traite déjà la TDFN** (C-0-3), réduire la story à ce qu'il laisse et
  l'écrire au Change Log, AC par AC. Aucune migration : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`
  sans objet.
- [ ] **T1 — kesh-core, tests d'abord** (AC-1, AC-5, AC-6, AC-9)
  - [ ] `VatMethod::impot_au_decompte` ; remplacer les deux `matches!` (`vat_lines.rs:556`, `vat_recoding.rs:186`).
  - [ ] `vat::ventiler_tva_comprise` (règles `per_line`, `per_rate`, plus grand reste) et sa variante de répartition
    d'un montant au prorata (solde, AC-14) — **une** fonction de répartition au plus grand reste, réemployée.
  - [ ] `proposer_code` : rang « article » traduit par l'équivalence (si non fait par 85-4a ou 86-3).
- [ ] **T2 — kesh-db, tests d'abord** (AC-2 à AC-4, AC-7, AC-8, AC-11 à AC-18, AC-20, AC-21 ; **nextest complète
  obligatoire**, exception `kesh-db` du `CLAUDE.md`)
  - [ ] Un paramètre de méthode d'écriture (enum `EcritureTva { Effective, AuTauxNet }`, nom à aligner sur l'Epic 85)
    passé aux générateurs **codés** de l'Epic 85 — facture (successeur de `generate_invoice_journal_lines_rounded`,
    `invoices.rs:2077`), avoir (successeur de `generate_credit_note_journal_lines`, `credit_notes.rs:274`), solde
    (successeur de `write_off_journal_lines`, `invoice_settlements.rs:396`), achat (successeur de
    `generate_purchase_journal_lines`, `supplier_invoices.rs:147`) ; **aucun cinquième générateur** : la branche
    retire les lignes `tax`, ajoute la TVA légale aux bases (AC-5) et retire les rôles désignés de TVA.
  - [ ] La décision de branche (AC-2) lue **une fois** par écriture, dans la transaction, par `status_at_on`, là où
    l'Epic 85 lit déjà le statut pour sa branche `VAT_DOCUMENT_NOT_CODED` (aucune lecture ni verrou neuf).
  - [ ] `VAT_CODE_REQUIRED` étendu aux ventes au taux net (AC-8) ; avoir et solde : traduction par l'équivalence et
    `VAT_DOCUMENT_METHOD_DIFFERS` (AC-13, AC-15) ; `VAT_NET_RATE_MISSING` (AC-11) par la fonction de 86-3.
  - [ ] Test de garde `tests/ecritures_de_documents_closes.rs` (AC-19).
- [ ] **T3 — kesh-api** (AC-11, AC-13, AC-15, AC-23, AC-24) : avertissements dans les réponses de validation,
  d'avoir et de solde (enveloppe de l'Epic 85) ; détails d'audit ; `errors.rs` (message du refus étendu) ;
  `docs/api-external.md`.
- [ ] **T4 — Frontend** (AC-22, AC-24) : `VatMethodNotice.svelte` et son test Vitest ; branchement dans
  `components/invoices/InvoiceForm.svelte`, le dialogue d'avoir et de solde (`routes/(app)/invoices/[id]/+page.svelte`,
  ou les composants que 85-4b/85-5 en extraient), `features/supplier-invoices/SupplierInvoiceForm.svelte` ; texte du
  dialogue de solde ; avertissements. Catalogues quatre locales, `sitesTotal` recompté.
- [ ] **T5 — E2E** (Tests prescrits, Playwright) : `invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts`.
- [ ] **T6 — Manuel et captures** (AC-25, Captures) : `.tex` seuls ; captures hors dépôt (`kesh-gate-logs/`), thème
  clair.
- [ ] **T7 — Gates** au dernier commit de code (Gates).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**kesh-core** (unitaires) :
1. `impot_au_decompte_par_methode` : `Effective` faux, `NetTaxRate` et `FlatRate` vrais.
2. `tva_comprise_per_line_egale_le_brut` : trois lignes, deux codes, deux comptes, taux 8.1 et 2.6 ; montants par clé
   = HT + Σ TVA arrondie par ligne ; Σ = `invoice_total_ttc` (`vat.rs:106`).
3. `tva_comprise_per_rate_plus_grand_reste` : un taux partagé par trois clés dont les parts HT tombent sur des
   demi-centimes ; Σ par taux = TVA du pied ; départage par clé croissante ; Σ total = brut du pied.
4. `tva_comprise_code_sans_categorie` : TVA nulle, base = HT.
5. `repartition_du_solde_au_prorata` : 10.00 sur trois codes (1/3 chacun) → 3.34, 3.33, 3.33 ; Σ = montant.
6. `proposition_article_traduite_par_equivalence` (si T1 l'étend) : article `TVA` (effective) à une date TDFN →
   code d'activité équivalent, source `Article` ; sans équivalent valide → aucun code ; code saisi : rendu tel quel.

**kesh-db** (`#[sqlx::test(migrations = "./test-schema")]`, montage commun `tdfn_fixture` : société assujettie, année
`net_tax_rate` convenu, activité, taux net de l'année, code d'activité normal et réduit, équivalences ; et sa variante
`flat_rate` sur une société `Association`) :
7. `facture_tdfn_sans_ligne_de_tva` : aucune ligne `tax`, aucune ligne au compte `VatPayable` ; bases codées TVA
   comprise ; créance = brut + arrondi ; arrondi dernière ligne, créance première au débit.
8. `facture_tdfn_parite_avec_effective` : même facture validée dans une société jumelle en effective : même total,
   même créance, même reste dû (`total_ttc`, `invoices.rs:287`), même montant de QR.
9. `facture_tdfn_sans_compte_de_tva_designe` : aucun `default_vat_payable_account_id` → la validation **réussit**
   (le générateur n'exige pas un compte qu'il n'écrit pas).
10. `facture_tdfn_ligne_sans_code_refusee` : `VAT_CODE_REQUIRED`, ligne nommée, rien d'écrit ; brouillon libre.
11. `facture_tdfn_code_effective_refuse` : code `sale` valide en effective seulement, saisi → `VAT_CODE_NOT_VALID_FOR_METHOD`.
12. `facture_flat_rate_comme_tdfn` : même écriture au taux forfaitaire.
13. `facture_tdfn_recu_garde_la_branche_85` : année TDFN en reçu → écriture de l'Epic 85 (`VAT_DOCUMENT_NOT_CODED`).
14. `facture_tdfn_taux_net_manquant_averti` : pas de `vat_net_rates` → validée, avertissement `VAT_NET_RATE_MISSING`.
15. `avoir_tdfn_annule_compte_par_compte_et_code_par_code` : somme des deux écritures nulle par (compte, code) ;
    aucune ligne de TVA ; arrondi recopié.
16. `avoir_tdfn_sans_tva_de_vente_ne_refuse_pas` (85-1) : aucun refus « TVA de la vente introuvable ».
17. `avoir_tdfn_d_une_facture_effective` : codes traduits, avertissement `VAT_DOCUMENT_METHOD_DIFFERS`, audit ; sans
    équivalent → `VAT_CODE_NOT_VALID_FOR_METHOD`.
18. `solde_tdfn_escompte_par_code_sans_tva` : deux codes, montant réparti au prorata TVA comprise, débit de la nature
    par code, aucune ligne de TVA, `write_off_vat` vide ; frais bancaires : inchangé.
19. `achat_tdfn_sans_impot_prealable` : charge = base + TVA facturée saisie ; sans `vat_amount` : TVA calculée ; aucune
    ligne `VatRecoverable` ; créancier égal à la même pièce en effective (parité).
20. `achat_tdfn_code_impot_prealable_refuse` et `achat_tdfn_sans_code_admis`.
21. `achat_tdfn_tva_importation_en_charge`.
22. `multi_societe_methode_de_la_societe_du_document` (AC-26).
23. `documents_valides_avant_inchanges` : écriture d'une facture validée par la branche 85 avant le passage, relue
    identique après une nouvelle validation d'une autre facture.

**kesh-api, intégration** (`tests/documents_tdfn_e2e.rs`) : réponses HTTP de validation, avoir, solde, facture
fournisseur en TDFN (codes, avertissements, forme) ; PDF d'une facture TDFN (`invoice_pdf_e2e.rs` en patron) : le
texte du PDF aplati contient le taux légal (« 8.1 »), ne contient ni « TDFN » ni « taux net » ; audit (détails des
avertissements) ; clé `read-write` admise, Consultation `403` (inchangé).

**Garde** `tests/ecritures_de_documents_closes.rs` (AC-19).

**Vitest** : `VatMethodNotice.test.ts` (TDFN, taux forfaitaire, effective, non assujetti, reçu, erreur de lecture :
aucun avis), textes du dialogue de solde, avertissements affichés.

**E2E Playwright** :
- `invoice-tdfn.spec.ts` : année TDFN et activité posées par l'API (86-1), article au code de vente suisse → la ligne
  de facture propose le code d'activité (visible) → validation → `GET` de l'écriture : aucune ligne de TVA, base TVA
  comprise → le PDF se télécharge → avoir (avis visible) → solde d'escompte d'une seconde facture (« sans correction
  de TVA ») ;
- `supplier-invoice-tdfn.spec.ts` : avis visible, validation, écriture sans impôt préalable.

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

1. Laisser la ligne de TVA due en TDFN → tests 7, 15.
2. Bases écrites au HT au lieu du TVA comprise → tests 7, 8 (l'écriture serait déséquilibrée : `create_in_tx` refuse,
   ou la parité rougit).
3. `per_rate` réparti sans plus grand reste (arrondi de chaque clé) → test 3.
4. Prédicat limité à `NetTaxRate` → test 12.
5. Prendre la branche au taux net en reçu → test 13.
6. Ne pas étendre `VAT_CODE_REQUIRED` → test 10.
7. Solde : garder la correction de TVA → test 18.
8. Achat : charge à la base seule (TVA facturée oubliée) → test 19 (parité du créancier).
9. Achat : exiger le compte d'impôt préalable désigné → test 19 (sans compte désigné, validation réussie).
10. Lire la méthode à la date de la facture au lieu de celle de l'avoir → test 17.
11. Ajouter un `create_in_tx` dans `invoices.rs` sans le classer → garde de l'AC-19.

## Dev Notes

### État du code lu (worktree `e86-epic`, branche `epic/tva-6-tdfn`, tête `403b05fe3`, sur `75f6a73c5`)

⚠️ **L'Epic 85 n'est pas dans la branche** : les documents ne sont pas codés. Ce qui suit est l'état d'aujourd'hui ;
l'Epic 85 le réécrit, et l'étape 0 relit ses générateurs.

- **Facture** : `invoices::validate_invoice` (`repositories/invoices.rs:2223`) — taux contrôlés à la date
  (`ensure_rates_valid`, `:2380-2388` environ), puis `generate_invoice_journal_lines_rounded` (`:2580`, définie
  `:2077`) au-dessus de `generate_invoice_journal_lines` (`:1959`) : débit créance (HT + TVA), crédit produit HT par
  compte (`BTreeMap`), **une ligne de TVA due par taux** sur `default_vat_payable_account_id`, toutes `vat: None` ;
  rôles écrits `Receivable` (+ `VatPayable` si TVA > 0), contrôlés par `designated.check_written` (`:2593`) ;
  `create_in_tx` (`:2596`, `enforce_postable = false`). La TVA d'une ligne est arrondie par ligne (`line_vat_amount`,
  `kesh-core/src/accounting/vat.rs:40`, DC7). ⛔ créance première ligne au débit, arrondi dernière ligne
  (`invoices.rs:2059-2075` : relues par le règlement, le solde, le rapprochement et l'avoir).
- **Avoir** : `credit_notes::create_credit_note` (`:396`) — contre-passation **totale** de la facture,
  `generate_credit_note_journal_lines` (`:274`, miroir compte par compte, D5), arrondi recopié (`:770-794`),
  `create_in_tx` (`:799`) **sans** `reverses_entry_id` : les contrôles de lignes codées s'appliquent à l'avoir (seule
  une contre-passation au sens de `reverses_entry_id` les saute, `journal_entries.rs:932-948`, C-4-10 de l'Epic 81).
- **Solde** : `invoice_settlements_write::write_off_invoice` (`:618`) — pour escompte et perte, parts de TVA par taux
  (`write_off_vat_shares`, `vat.rs:227`, lues sur `invoice_lines`, `:724-737`), débit TVA due **courante**
  (`vat_payable_account_for_write`) ; lignes par `invoice_settlements::write_off_journal_lines` (`:396`) ;
  `create_in_tx` (`:805`). Les natures par défaut des plans livrés : escompte `3800`, perte `3805` — comptes de type
  **produit** (`chart_of_accounts/mod.rs:1403-1450`) : le rang 8 (« code de vente au débit d'une charge »,
  `vat_lines.rs:598`) ne refuse donc pas le code d'activité sur ces comptes ; un compte de nature de type charge le
  refuserait, comme pour l'Epic 85 (Dépendances, 85-5).
- **Facture fournisseur** : `validate_in_tx` (`supplier_invoices.rs:2075`) → `generate_purchase_journal_lines`
  (`:147`) : débit charge HT par ligne, **une ligne d'impôt préalable agrégée** (`default_vat_recoverable_account_id`),
  crédit créanciers TTC (`purchase_invoice_totals`, `kesh-core/src/accounting/purchase.rs:96`) ; `create_in_tx`
  (`:2306`). Pièce importée : `create_draft_in_tx_with_policy` (`routes/imported_supplier_invoices.rs:221`) puis la
  même validation. `create_validated_in_tx` (`:716`) appelle `validate_in_tx` (`:723`).
- **Contrôles des lignes codées** : `vat_lines.rs` — rang 4 `NotValidForMethod`, rang 5 `TaxLineNotAllowed` (ligne
  `tax` d'un code `CH` en TDFN ou taux forfaitaire, `:551-559`), rang 8 (`:598`), rangs 9-10 (groupes). La porte
  `controle_tva_requis` (`:438`). La proposition `proposer_code` (`:247`) : saisi et article rendus tels quels,
  équivalence au seul rang « compte » (`:279-289`).
- **Statut TVA à la date** : `vat_settings::status_at_on` (`repositories/vat_settings.rs:107`) → `StatutTva`
  (`kesh-core/src/accounting/vat_settings.rs:552`) ; `ReglageAnnee` (`:326`) porte `method`, `consideration`.
  `VatMethod` : `kesh-core/src/accounting/vat_codes.rs:120`. Le test « TDFN ou taux forfaitaire » est écrit deux
  fois (`vat_lines.rs:556`, `vat_recoding.rs:186`).
- **Précédent d'écriture TDFN** : l'acceptation d'une proposition `rule`/`fee` (Epic 82, `docs/api-external.md:1150-1167`)
  écrit déjà, en TDFN, « la ligne, montant entier, codée (rôle `base`), sans ligne de TVA » — même principe, appliqué
  ici aux documents.
- **Écran** : `GET /api/v1/vat-settings/status?date=` (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:35`) ;
  formulaires `frontend/src/lib/components/invoices/InvoiceForm.svelte`,
  `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte` ; E2E voisins `invoices.spec.ts`,
  `credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`.

### Ce qui doit être préservé

- Effective, non assujetti, reçu : écriture de l'Epic 85 inchangée, octet pour octet (tests existants de l'Epic 85
  verts sans modification).
- Totaux, reste dû, QR, PDF figé, échéancier, rappels, lettrage, règlements : rien ne lit la ligne de TVA due de la
  facture, sauf l'avoir et le solde (85-1) — c'est pourquoi l'AC-12 et l'AC-14 l'écrivent.
- Ordre des verrous de `validate_invoice` (`invoices.rs:2135-2170`) : aucune lecture verrouillante neuve ; le statut
  TVA est déjà lu par l'Epic 85.

### Inventaire de l'AC-19 (ensemble clos, à recompter au code de la branche à l'étape 0)

| Site (branche d'aujourd'hui) | Écriture | Classe |
|---|---|---|
| `invoices.rs:2596` (`validate_invoice`) | vente | **branché** |
| `credit_notes.rs:799` (`create_credit_note`) | avoir | **branché** |
| `invoice_settlements_write.rs:805` (`write_off_invoice`) | solde | **branché** (escompte, perte) ; frais, reste d'arrondi : sans TVA |
| `supplier_invoices.rs:2306` (`validate_in_tx`) | achat | **branché** (route, `create_validated_in_tx`, pièce importée) |
| `invoice_settlements_write.rs:421` (`settle_invoice`) | règlement | sans TVA |
| `supplier_invoices.rs:2719` (`pay_in_tx_as`) | paiement (aussi par le lot, `payment_batches.rs:799`) | sans TVA |
| `grouped_settlements.rs`, `routes/reconciliation.rs` (`accept_one_invoice` `:2926`, `accept_one_split` `:4206`) | règlements | sans TVA |
| annulations de règlement, `unvalidate` (`invoices.rs:1647`, `delete_in_tx`), annulation de facture fournisseur | contre-passation ou suppression | recopie des attributs (C-4-10 de l'Epic 81) |

Hors inventaire, assumés : les factures de l'API de ventes externes (epic à venir), qui passeront par la même
validation ; `kesh-seed` (données de démonstration, en effective).

### Dérogation à la règle de splitting

La story touche **plus de cinq modules** : `kesh-core` (`vat_codes.rs`, `vat.rs`, `vat_lines.rs`), `kesh-db`
(factures, avoirs, soldes, factures fournisseur), `kesh-api` (réponses, erreurs, documentation), `kesh-i18n`,
`frontend` (formulaires de facture et de facture fournisseur, dialogues). Elle n'est pas découpée davantage
(consigne du kickoff, C-0-5) : (1) **une seule règle** (AC-3 : retirer les lignes `tax`, ajouter la TVA légale aux
bases) appliquée par **un seul paramètre** aux quatre générateurs de l'Epic 85 — la découper par document écrirait le
même prédicat et la même fonction de ventilation dans deux ou trois stories, et le défaut redouté (un document resté
dans l'ancienne branche) se verrait moins ; (2) la parité des totaux et l'annulation facture/avoir se testent
ensemble ; (3) la partie écran est petite (un composant d'avis, deux textes). *Découpage possible si la validation
le juge nécessaire, proposé sans l'appliquer* : 86-4a « serveur » (AC-1 à AC-21, AC-23, AC-26) et 86-4b « écran »
(AC-22, AC-24 pour le frontend, AC-25, E2E). Risque accepté : une revue plus longue ; mitigation : l'inventaire clos
de l'AC-19 et les tests de parité.

### Sécurité

Aucune route ni rôle neuf ; aucun champ neuf en entrée. Les lectures (statut, codes, équivalences, taux nets) sont
filtrées par la société du document, dans la transaction.

### Dépendances (à recontrôler à la validation et à l'étape 0)

**Epic 85** (aucune fiche à la rédaction ; attendus d'après son fichier d'epic) :

| Story | Ce que 86-4 attend exactement | Si absent à l'étape 0 |
|---|---|---|
| 85-1 | la TVA d'un avoir et d'un solde relue sur l'écriture de vente ; son refus (`CREDIT_NOTE_SALE_VAT_ACCOUNT_NOT_FOUND`, nom définitif à sa fiche) **ne se lève que si l'avoir a une TVA à contre-passer** | 86-4 conditionne le refus à la présence d'une TVA à contre-passer (test 16) |
| 85-2 | colonnes `invoice_lines.vat_code_id`, `price_type`, `credit_note_lines.vat_code_id`, `invoices.vat_rounding`, `credit_notes.vat_rounding`, `supplier_invoice_lines.vat_code_id`, `vat_amount`, `declared_base_amount`, `supplier_invoices.prices_include_vat`, `products.vat_code_id` | bloquant : 86-4 ne se développe pas |
| 85-3 | fonction pure du pied (net, TVA par taux, brut, arrondi) et sa forme `footer`, règles `per_line` / `per_rate` | bloquant (AC-5 lit le pied) |
| 85-4a | générateur codé de la facture (une base par (compte, code), une TVA par code, `vat_group`), ordre de proposition avec équivalence, refus `VAT_CODE_REQUIRED`, branche `VAT_DOCUMENT_NOT_CODED` lisant le statut à la date dans la transaction, `vat_rate` recalculé depuis le code | 86-4 ajoute son paramètre au générateur livré ; s'il manque l'équivalence au rang article, AC-9 l'ajoute |
| 85-4b | sélecteur de code sur la ligne de facture et d'article, filtré par la méthode de la date du document, avertissements de document affichés | AC-22 (b) étend le filtre aux codes d'activité |
| 85-5 | lignes d'avoir héritant du code, du taux, du type et de la règle d'arrondi ; générateur codé de l'avoir ; `write_off_vat` par code ; placement du code sur la ligne de nature d'un solde | 86-4 ajoute son paramètre aux générateurs livrés |
| 85-6 | PDF : pied par taux, mentions lues au genre et au chiffre du code | AC-10 se teste sur le PDF livré |
| 85-7a | générateur codé de l'achat ; TVA d'une ligne = `vat_amount` saisi ou calculée ; ligne de TVA seule ; scission non déductible | AC-16 à AC-18 se branchent sur ses calculs, sans second calcul de la TVA d'une ligne |
| 85-7b | formulaire de facture fournisseur codé | AC-22 (a) y pose l'avis |

**Sœurs de l'Epic 86** (aucune n'existait à la rédaction) :

- **86-1** : `vat_codes.activity_id` lu dans `CodeLu` (ou équivalent) ; codes d'activité valides pour
  `net_tax_rate`/`flat_rate`, catégorie obligatoire, juridiction `CH` ; codes et **équivalences proposés** (C-0-9) ;
  `vat_net_rates` et leur lecture par (activité, année). Bloquant.
- **86-2** : le sélecteur de code montre les codes d'activité ; section du manuel où renvoyer (activités).
- **86-3** : la fonction qui rend `VAT_NET_RATE_MISSING` pour une ligne (activité, année), réemployée telle quelle ;
  le prédicat de méthode (AC-1) s'il l'a posé ; l'extension éventuelle de `proposer_code` (AC-9) ; la règle
  « acquisitions en rôle `base` » (AC-17).
- **86-5a** : compte les bases TVA comprise des codes d'activité au chiffre 200 et par activité — l'écriture de 86-4 est
  ce qu'il lit ; diminutions au débit (Q-0-2).
- **86-6** : codes valides au taux forfaitaire (le taux forfaitaire suit la même branche, test 12).
- **86-5b, 86-7, 86-8** : aucune attente.

**Autres epics** : **Epic 88, story 8.3** (prix TTC) — la branche `gross` de l'AC-5 reprend le brut qu'elle calcule ;
**Epic 87** (reçu) — reprend la branche reçu, TDFN comprise (C-0-11) ; **epic « Comptabiliser et payer »** — sans
effet ici.

### Project Structure Notes

- Aucune migration, aucune table, aucune colonne ; aucune route.
- Fichiers touchés : `crates/kesh-core/src/accounting/{vat_codes,vat,vat_lines,vat_recoding}.rs` ;
  `crates/kesh-db/src/repositories/{invoices,credit_notes,invoice_settlements,invoice_settlements_write,supplier_invoices}.rs`,
  `crates/kesh-db/tests/ecritures_de_documents_closes.rs` (neuf) ; `crates/kesh-api/src/errors.rs`, routes des
  factures, avoirs, soldes, factures fournisseur (réponses), `crates/kesh-api/tests/documents_tdfn_e2e.rs` (neuf) ;
  `crates/kesh-i18n/locales/*/messages.ftl` ; `frontend/src/lib/features/vat-settings/VatMethodNotice.svelte` (neuf),
  formulaires et dialogues ; `frontend/tests/e2e/{invoice-tdfn,supplier-invoice-tdfn}.spec.ts` (neufs) ;
  `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/{facturation,factures-fournisseurs-et-paiements}.tex`.
- Fichiers communs du kickoff : dépôts des documents (**85**, 87), formulaires des documents (**85**, 88), catalogues
  i18n et `sitesTotal`, manuel, `docs/api-external.md`.

### Captures d'écran (thème clair, base de démonstration, hors dépôt)

Formulaire de facture en TDFN (avis, code d'activité proposé sur la ligne) ; même formulaire en effective (aucun
avis) ; fiche de la facture validée et son écriture (aucune ligne de TVA) ; PDF (taux légal) ; dialogue d'avoir en
TDFN, et avec `VAT_DOCUMENT_METHOD_DIFFERS` ; dialogue de solde « sans correction de TVA » ; formulaire de facture
fournisseur en TDFN (avis) ; avertissement `VAT_NET_RATE_MISSING` à la validation. Jointes au Dev Agent Record et au
prompt de la revue de code.

### Gates (pour le développement, au dernier commit de code)

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, **nextest complète** (story
qui touche `crates/kesh-db/` : sans ciblage), gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`,
`build`), **E2E partiel** : `invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts` et les specs touchées
(`invoices.spec.ts`, `credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`, specs
fournisseur de l'Epic 85). `scripts/gate-ci.sh` et l'E2E complet : fin d'epic. Ne déclarer que ce qui a tourné.

### References

- Conception (hors dépôt) § 0 (principe 4), § 1.3, § 1.4, § 1.6, § 3.1, § 4, § 12 TVA-5 et TVA-6 ; `droit-tva.md`
  § 1, 1.2, § 11.5.
- `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` (noms partagés, contrat, dépendances) ;
  `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` (C-0-3, C-0-11, Q-0-1, Q-0-2).
- Epic 85 (lecture seule) : `epic-85-documents-codes.md` (principes 1 à 9, noms partagés, C-0-4 à C-0-8 du registre).
- Code : lignes citées sous « État du code lu ».

## Notes de version

- ⚠️ **Changement de contrat de l'API** : une facture, un avoir, un solde (escompte, perte) ou une facture fournisseur
  daté d'une année au taux de la dette fiscale nette ou au taux forfaitaire (contre-prestations convenues) s'écrit
  **TVA comprise contre son code d'activité, sans ligne de TVA** ; une facture fournisseur n'écrit plus d'impôt
  préalable. Les montants à payer ne changent pas.
- ⚠️ La validation d'une facture de ces années refuse une ligne chiffrée sans code (`400 VAT_CODE_REQUIRED`).
- Avertissement neuf `VAT_DOCUMENT_METHOD_DIFFERS` (avoir ou solde daté d'une autre méthode que sa facture) ;
  `VAT_NET_RATE_MISSING` rendu aussi à la validation des documents.
- La facture remise au client affiche le taux légal ; les documents déjà validés ne sont pas modifiés.

## Choix autonomes et questions produit

### Choix

- **C-4-1** — **Un paramètre, pas un générateur de plus** : la branche au taux net est un paramètre des générateurs
  codés de l'Epic 85 (AC-3, T2). Alternatives : quatre générateurs TDFN (doublons, dérive certaine) ; un
  post-traitement qui retire les lignes `tax` d'une écriture générée (fragile : rôles désignés, ordre des lignes).
  Réversible : oui.
- **C-4-2** — **Arrondi de la base TVA comprise** : `per_line` = arrondi par ligne (comme le PDF, consigne de la
  story) ; `per_rate` = TVA du pied par taux répartie au plus grand reste. Motif : Σ des bases = brut du pied, sans
  quoi la créance et les produits divergeraient d'un centime. Alternative : toujours par ligne (faux pour les pièces
  `per_rate` de l'Epic 85). Réversible : oui (calcul, sans donnée).
- **C-4-3** — **Prédicat unique `VatMethod::impot_au_decompte`** (AC-1), les deux `matches!` existants y passent.
  Alternative : un troisième `matches!`. Nom à aligner sur 86-1/86-3 s'ils en posent un.
- **C-4-4** — **`VAT_CODE_REQUIRED` étendu aux ventes au taux net, pas aux achats** : une vente sans code ne compte
  à aucune activité (certitude) ; un achat n'a rien à compter en TDFN. Réemploi du refus de l'Epic 85 plutôt qu'un code
  neuf.
- **C-4-5** — **Branche décidée par la méthode et le mode à la date du document** (AC-2), reçu exclu jusqu'à
  l'Epic 87 (C-0-11).
- **C-4-6** — **Avertissement neuf `VAT_DOCUMENT_METHOD_DIFFERS`** pour un avoir ou un solde d'une autre méthode que
  sa facture (signaler, jamais bloquer), avec codes traduits par l'équivalence ; refus seulement sans équivalent
  (certitude : rang 4). Écart aux noms partagés, motivé.
- **C-4-7** — **`write_off_vat` vide en TDFN** : il décrit la TVA corrigée, et il n'y en a aucune ; la ventilation par
  code vit sur les lignes de l'écriture. Alternative : y écrire des parts à TVA nulle (forme de 85-5 à suivre).
  Réversible : oui (aucune donnée lue ailleurs que l'annulation, qui relit l'écriture).
- **C-4-8** — **Charge fournisseur = base + TVA facturée saisie** (sinon calculée) : le créancier est celui de la
  pièce, identique à la méthode effective ; la TVA reste informative (aucune ligne de TVA). TVA d'importation en
  charge non codée.
- **C-4-9** — **Avis informatif unique** `VatMethodNotice.svelte` sur les formulaires (AC-22) : sans lui, l'absence de
  ligne de TVA paraît une erreur. Aucun mot TDFN sur le document remis au client.
- **C-4-10** — **Dérogation à la règle de splitting** écrite (une règle, un paramètre, quatre écritures) ; découpage
  86-4a/86-4b proposé sans être appliqué.

### Questions produit

- **Q-4-1** — **Ligne de vente sans code en TDFN : refus ou avertissement ?** *Réponse retenue* : refus à la
  validation (AC-8), comme l'Epic 85 en effective (C-0-8 de l'Epic 85) ; brouillon libre.
- **Q-4-2** — **Avoir ou solde daté d'une autre méthode que sa facture** (art. 41 LTVA ; art. 79, 81 OTVA) : *réponse
  retenue* — la méthode de la date de la diminution gouverne (principe 4), codes traduits par l'équivalence,
  avertissement ; **à confirmer** par le décideur TVA (`droit-tva.md` § 4.2 ne traite pas les diminutions après un
  changement de méthode).
- **Q-4-3** — **Escompte et perte en TDFN** : *réponse retenue* — au débit du compte de la nature, codés du code
  d'activité de la vente, répartis au prorata TVA comprise, sans TVA séparée (Q-0-2) ; leur report au 235 relève de
  86-5a.
- **Q-4-4** — **Facture fournisseur : faut-il garder le code d'impôt préalable « pour mémoire » en TDFN ?** *Réponse
  retenue* : non — un code non valide pour la méthode est refusé (rang 4), la ligne reste sans code ou porte un code
  valide (acquisition) ; la TVA facturée reste sur la ligne de document (`vat_amount`).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
