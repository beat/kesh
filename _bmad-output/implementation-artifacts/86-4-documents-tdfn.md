# Story 86-4 : Les documents en TDFN et au taux forfaitaire

Status: drafted

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception, story 6.2). Fiche écrite le 2026-12-10 en mode non
interactif, en même temps que ses sœurs (aucune n'existait à la rédaction) ; les choix sont écrits sous « Choix
autonomes et questions produit » (C-4-k, Q-4-k), à reporter au registre par l'orchestrateur. Story déjà découpée au
kickoff (C-0-5) : elle ne se découpe pas davantage (dérogation motivée plus bas, C-0-15). **Elle se développe après la fin de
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
  juridiction `CH`), avertissements `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` (86-3, avertis à la
  saisie). **Écarts motivés** : le refus `VAT_CODE_REQUIRED` de l'Epic 85 **étendu** aux ventes d'une année en TDFN ou
  en taux forfaitaire (C-4-4), et **deux raisons neuves** (`sale_method_differs`, `expense_nature_account`) de
  l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 (C-4-6, C-4-11) — **aucun code neuf**.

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
   jusqu'à l'Epic 87 (C-0-11) ; l'avertissement garde la `details.reason` que l'Epic 85 fixe pour ce cas (à lire à
   l'étape 0). La date jugée est celle du document : facture `invoices.date`, avoir `credit_notes.date`,
   solde `settled_on`, facture fournisseur `invoice_date`. **Pour un avoir ou un solde, la date ne suffit pas** : la
   forme de l'écriture de la vente compte aussi (AC-13).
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

5. **AC-5 — `ventiler_tva_comprise`.** Une fonction pure unique de `kesh-core`, dans le module du pied de 85-3 (`pied.rs`,
   nom définitif à lire), appelée **par la seule validation d'une facture** (l'avoir et le solde relisent l'écriture de
   la vente, AC-12 et AC-14 ; la facture fournisseur lit les totaux de 85-7a, AC-16). Elle reçoit le **`Pied`** de la
   facture (85-3 : `par_taux[].par_code[]`, règle de la pièce) et les parts HT de chaque clé (compte, code), et rend le
   montant TVA comprise de chaque clé :
   - **TVA d'un code** = `CodePied.tva` du pied (85-3 AC-4), **jamais recalculée ni répartie une seconde fois entre
     codes** : le pied répartit déjà la TVA d'un taux entre les codes de ce taux (écart au code de plus grand net), et
     le décompte TDFN lit une base **par code d'activité** (86-5a) ;
   - **entre les comptes d'un même code** : la TVA du code est répartie au prorata du HT de chaque (compte, code),
     méthode du **plus grand reste** (au centime ; égalité départagée par compte croissant) — une **seule** fonction de
     répartition au plus grand reste, réemployée par AC-14 ; en règle `per_line`, la TVA d'une clé est la somme des
     `line_vat_amount` de ses lignes (`vat.rs:40`, DC7), exacte sans répartition (85-3 AC-2 : aucun écart) ;
   - **invariant** (les deux règles) : Σ des montants TVA comprise de toutes les clés = `Pied.brut` (avant l'arrondi
     aux 5 centimes) = débit de créance − écart d'arrondi ; Σ des clés d'un code = HT du code + `CodePied.tva`. Aucun
     second calcul du brut : la fonction lit le pied, elle ne le recalcule pas.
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
   86-1, C-0-9). Aujourd'hui `proposer_code` rend le code d'article **tel quel** (`vat_lines.rs:236-259`) ; ni 85-4a ni 86-3 ne
   l'étend (86-3 n'y touche pas, 85-4a ne le dit pas) : 86-4 étend le rang « article » à l'équivalence (même règle que
   le rang « compte », `vat_lines.rs:279-289`), sans dupliquer la recherche d'équivalence (C-4-12, Dépendances) ; si
   l'Epic 85 l'a faite à l'étape 0, 86-4 la réemploie.
10. **AC-10 — Le PDF et la QR-facture affichent le taux légal.** Le PDF d'une facture TDFN montre, par ligne et au
    pied (« TVA par taux », Epic 85-3 et 85-6), le **taux légal** de la catégorie du code et la TVA légale ; aucune
    mention d'exonération n'est ajoutée pour un code d'activité (genre `sale`, chiffre `NULL` : les mentions de 85-6
    se lisent au genre et au chiffre) ; le montant de la QR-facture est le total à payer, identique à celui de la
    méthode effective. Aucun mot « TDFN » ni « taux net » n'apparaît sur le document remis au client (le taux net est
    une affaire entre l'assujetti et l'AFC). Le PDF figé (`freeze_pdf`) suit sans changement.
11. **AC-11 — Taux net manquant : averti.** Une ligne dont le code d'activité n'a pas de taux net pour l'année du
    document (`vat_net_rates`) n'est **pas** refusée. Les avertissements de taux net de 86-3 (`VAT_NET_RATE_MISSING`,
    `VAT_NET_RATE_METHOD_MISMATCH`, mêmes `details` : activité, année, groupe) sont calculés **par la création
    d'écriture elle-même** (`journal_entries::create_in_tx`, `JournalEntryWithLines.vat_warnings`, déjà portés par
    l'audit `journal_entry.created`, `journal_entries.rs:1093`, 86-3 § Contexte) : 86-4 **les relit** de l'écriture
    qu'elle vient d'écrire, les rend dans la réponse de la validation et les ajoute aux détails de l'entrée d'audit du
    document (`invoice.validated`) ; elle n'appelle **aucune seconde fois** les deux fonctions de 86-3 que
    `controler_tva_in_tx` appelle déjà (86-3 AC-5 : `vat_lines::lire_taux_nets_in_tx`, puis
    `avertissements_taux_net_des_lignes`, noms recontrôlés à l'étape 0) et ne relit aucun taux net. Aucune action
    d'audit neuve.

### Avoir

12. **AC-12 — Contre-passation codée au taux net.** `credit_notes::create_credit_note`
    (`repositories/credit_notes.rs:396`) d'un avoir daté d'une année au taux net (AC-2) **dont la vente est elle-même
    au taux net** (AC-13) écrit le **miroir ligne par ligne** de l'écriture de la facture (85-5 AC-2) : crédit créance,
    **débit** de chaque ligne de base de la vente — compte, code, groupe et **montant TVA comprise relus sur
    l'écriture de la vente, jamais recalculés** —, arrondi recopié (`credit_notes.rs:770-794`), **aucune ligne de TVA
    due** ; les lignes d'avoir héritent du code, du taux, du type et de la règle d'arrondi de la ligne de facture
    (85-5 AC-1). Pour une facture et son avoir tous deux au taux net, les deux écritures s'annulent **compte par compte
    et code par code** (patron du test `contre_passation_cancels_invoice_entry_account_by_account`,
    `credit_notes.rs:1190`). **Les deux refus de l'Epic 85 ne se lèvent pas** : (i) 85-1 relit la TVA de la vente avec
    un `expected` que l'appelant calcule depuis les lignes de la facture à leur taux légal (85-1 AC-1 et AC-4), non vide
    pour une vente au taux net qui n'a **aucune** ligne de TVA, ce qui rendrait `409 SALE_VAT_NOT_FOUND` à tout avoir
    et tout solde ; l'appelant passe donc à `sale_vat_lines` un `expected` **vide** quand la vente est au taux net
    (AC-13), et la lecture ne rend alors aucune ligne et n'exige rien ; (ii) le **recoupement** du miroir de 85-5
    (AC-3 : « le total des bases au débit par compte égale le total des lignes de la facture par compte », sinon `409
    SALE_VAT_NOT_FOUND`) compare des bases HT : une base au taux net est TVA comprise et ne l'égale jamais dès que la
    TVA légale n'est pas nulle. Dans la branche au taux net, le recoupement devient : **Σ des bases lues = débit de
    créance de la vente − son arrondi** (`Pied.brut` figé dans l'écriture) **et** total au débit = total au crédit ;
    sinon le même `409 SALE_VAT_NOT_FOUND`, rien d'écrit. Aucun recalcul du pied ni de `ventiler_tva_comprise` pour
    ce contrôle.
13. **AC-13 — La forme de la vente décide, pas seulement la date.** La forme se lit **sur l'écriture de la vente**
    (gelée, comme la créance et l'arrondi ; jamais sur les lignes de la facture) : elle est **« au taux net »** si
    l'écriture porte au moins une ligne de base codée (`journal_entry_lines.vat_code_id` non NULL) et **aucune** ligne
    en rôle `tax` ; sinon elle est **à TVA séparée** (écriture codée avec TVA de l'Epic 85, écriture non codée d'avant,
    et **toute facture validée dans une année au taux net avant le déploiement de 86-4**, par la branche
    `VAT_DOCUMENT_NOT_CODED` de l'Epic 85). Une vente codée **sans aucune TVA** (exportation, exonérée : codes valides
    pour les trois méthodes) a la forme au taux net quelle que soit la méthode de sa date : ses deux formes coïncident,
    son miroir codé contre-passe tout. Trois cas, et trois seulement :
    - **(a) date au taux net, vente au taux net** : branche au taux net (AC-12, AC-14), codes recopiés, contrôlés par
      `create_in_tx` ;
    - **(b) date au taux net, vente à TVA séparée** : écriture de repli de l'Epic 85 (85-5 AC-4 : contre-passation
      **sans code**, la TVA de la vente relue par 85-1 et débitée) ;
    - **(c) date hors du taux net (effective, non assujettie, reçu), vente au taux net portant au moins un code
      d'activité** (`vat_codes.activity_id` non NULL, 86-1) : l'Epic 85 ne sait pas l'écrire — son miroir recopierait
      des codes d'activité refusés hors TDFN (rang 4), et son repli recalculerait une TVA que la vente n'a jamais
      créditée (débit sans origine, ou `409 SALE_VAT_NOT_FOUND`). 86-4 l'écrit : **miroir des lignes de base de la
      vente, codes retirés** (montants TVA comprise relus), aucune ligne de TVA, `expected` vide pour 85-1, recoupement
      de l'AC-12 (ii) ; pour un solde, AC-15. Une vente au taux net **sans** code d'activité (sans TVA) suit, hors du
      taux net, l'écriture ordinaire de l'Epic 85 (miroir codé), sans avertissement.
    En (b) et (c), l'avoir ou le solde rend l'avertissement `VAT_DOCUMENT_NOT_CODED` avec `details.reason =
    "sale_method_differs"` (`documentMethod` : méthode à la date du document, `saleForm` : `"net_rate"` ou
    `"separate_vat"`, `invoiceId`), écrit dans les détails de l'audit de l'avoir ou du solde ; en reçu, la raison de
    l'Epic 85 pour le reçu prime (AC-2) et le cas (c) garde l'écriture de 86-4. **Aucune traduction par l'équivalence,
    aucun refus** : une écriture qui ne contre-passerait pas la TVA de la vente (une vente à TVA séparée contre-passée
    sans ligne de TVA laisserait le compte de TVA due crédité ; une vente au taux net contre-passée avec une ligne de
    TVA débiterait un compte jamais crédité) est la seule erreur que ce choix évite. La diminution n'est alors pas
    comptée au décompte de sa date : le recodage (Epic 82, 86-8) la reprend. Q-4-2 (règle à confirmer).

### Soldes (escompte, perte)

14. **AC-14 — Ventilation par code, sans TVA séparée.** `invoice_settlements_write::write_off_invoice`
    (`repositories/invoice_settlements_write.rs:618`) d'un solde daté d'une année au taux net **dont la vente est au
    taux net** (AC-13), pour une nature qui corrige la TVA (`SettlementWriteOffNature::corrects_vat`,
    `entities/invoice_settlement.rs:162` : escompte, perte) : le montant soldé est réparti entre les **codes** de la
    vente au prorata de leur montant TVA comprise **relu sur les lignes de base de l'écriture de la vente** (somme par
    code ; même fonction de répartition au plus grand reste qu'AC-5, au centime), une ligne de **débit** par code sur
    le compte de la nature, codée en rôle `base` avec le code d'activité de la vente (Q-0-2), **aucune ligne de TVA
    due** ; `write_off_vat` (C-4-7) reste le tableau vide `[]` de la forme v1 (celui d'un solde sans correction de TVA
    aujourd'hui, `invoice_settlements.rs:489`), lisible par `parse_write_off_vat` ; la forme v2 de 85-5 n'est **pas**
    écrite. Frais bancaires et reste d'arrondi : inchangés (non codés). Σ des lignes de nature = montant soldé.
    **Compte de nature de type charge** (le rang 8 de `vat_lines.rs:595` refuse un code de vente au débit d'une
    charge ; 85-5 C-5-1 ne code pas la ligne de nature pour cette raison) : la ligne de nature s'écrit **sans code**, le
    solde **n'est pas refusé**, et l'avertissement `VAT_DOCUMENT_NOT_CODED` rend `details.reason =
    "expense_nature_account"` (C-4-11) ; la diminution n'est alors pas comptée au décompte (recodage).
15. **AC-15 — Forme de la vente et date du solde** : même règle que l'AC-13 sur la date du solde (`settled_on`) :
    cas (a), branche au taux net (AC-14) ; cas (b), l'écriture de repli de 85-5 et `VAT_DOCUMENT_NOT_CODED`
    `sale_method_differs` ; cas (c) (vente au taux net à code d'activité, date hors du taux net) : **aucune correction
    de TVA** — la ligne de nature porte le montant soldé entier, sans code, `write_off_vat` = `[]` (forme v1, C-4-7),
    aucune lecture de `sale_vat_lines` exigée (`expected` vide), avec `VAT_DOCUMENT_NOT_CODED` `sale_method_differs` ;
    jamais la ventilation par taux de 85-5, qui débiterait une TVA que la vente n'a pas créditée.

### Facture fournisseur

16. **AC-16 — Aucun impôt préalable.** `supplier_invoices::validate_in_tx` (`repositories/supplier_invoices.rs:2075`)
    d'une facture fournisseur datée d'une année au taux net écrit : débit de chaque ligne de charge au montant **brut**
    de la ligne tel que la fonction des totaux de 85-7a le rend (`(net, tva, brut)` par ligne, **seule définition** :
    elle prend déjà en compte `pricesIncludeVat` — `line_total` est le brut quand il vaut `true` — et la TVA facturée
    saisie `vat_amount` (85-7a AC-2), sinon la TVA attendue ; 86-4 ne recalcule rien), crédit créanciers inchangé,
    **aucune ligne d'impôt préalable**, aucune part non déductible scindée (tout est charge). **Invariant** : le crédit
    aux créanciers est identique à celui de la même pièce en méthode effective (test de parité, pièce HT et pièce TTC).
    La TVA facturée saisie reste **informative** : elle est gardée sur la ligne, elle entre dans le montant de la
    charge, elle ne crée aucune ligne de TVA ; l'avertissement d'écart de l'Epic 85 (`VAT_AMOUNT_DEVIATION`) reste tel
    qu'il est.
17. **AC-17 — Codes d'une ligne fournisseur.** Une ligne fournisseur peut rester **sans code** à une date au taux
    net (aucun `VAT_CODE_REQUIRED` côté achat : aucun impôt préalable à compter ; C-4-4). Une ligne qui porte un code
    l'écrit sur la ligne de charge en rôle `base` (code d'acquisition compris, valide pour les trois méthodes, 86-3
    AC-3.4 : la ligne s'écrit sans ligne de TVA ; le traitement de l'impôt sur les acquisitions au décompte est à
    confirmer, Q-4-5) et passe les contrôles de `create_in_tx` : un code d'impôt préalable non valide pour la méthode
    est refusé `400 VAT_CODE_NOT_VALID_FOR_METHOD` (rang 4, existant ; certitude : la ligne ne peut pas être écrite
    avec ce code), la ligne nommée. La proposition (AC-9) ne propose pas un code d'impôt préalable non valide pour la
    méthode.
18. **AC-18 — Ligne de TVA seule** (TVA d'importation, `declared_base_amount`, Epic 85-7a) : à une date au taux net,
    elle s'écrit comme une **charge** sans code, sur le compte de charge de la ligne, pour le montant de TVA payé
    (non déductible : « die Ermittlung der Vorsteuer entfällt », `droit-tva.md` § 1 ; le cas particulier de
    l'importation n'y est pas traité, Q-4-5). Pièce importée (`imported_supplier_invoices`) : la complétion crée un
    brouillon (`create_draft_in_tx_with_policy`, `routes/imported_supplier_invoices.rs:221`) puis passe par la même
    validation — aucun chemin propre.

### Transverses

19. **AC-19 — Inventaire clos des écritures de document** (Dev Notes, « Inventaire de l'AC-19 ») : un test de garde
    (`crates/kesh-db/tests/ecritures_de_documents_closes.rs`, lecture des sources) parcourt **tous** les fichiers de
    `crates/*/src/` (modules `#[cfg(test)]` exclus ; `journal_entries.rs`, qui les définit, exclu nommément) et relève
    tout appel des fonctions publiques ou de crate qui **écrivent** une écriture — liste close, relue au code de
    `journal_entries.rs` à l'étape 0 : `create`, `create_with_policy`, `create_in_tx`, `create_in_tx_with_policy`,
    `create_opening_in_tx`, `create_opening_entry`, `create_copying_projects_in_tx`, `reverse`,
    `reverse_at_next_fiscal_year_start`, `reverse_in_tx`, `reverse_owned_in_tx`, `reverse_at_next_fiscal_year_start_in_tx`
    —, qu'il soit préfixé (`journal_entries::`, `super::journal_entries::`) ou importé ; une fonction d'écriture neuve
    de `journal_entries.rs` hors de la liste fait elle aussi rougir le test ; chaque fichier et son **nombre** d'appels figurent
    dans une liste **close** en dur, avec sa classe : **« branché »** (respecte la méthode à la date : validation de
    facture, avoir, solde, validation de facture fournisseur), **« sans TVA »** (règlement, paiement : ni code ni ligne
    de TVA, la méthode est sans effet), **« copie »** (contre-passation ou annulation qui recopie les attributs de
    l'écriture annulée, C-4-10 de l'Epic 81) ou **« écriture hors document »** (saisie, assistant, rapprochement,
    imports de prestataires, réévaluation, recodage, ouverture, données de démonstration : portées par les Epics 81 à
    83 et 86-3, non par 86-4). Le test
    rougit sur un appel neuf ou un fichier neuf non classé, et sur un nombre d'appels qui change.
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
    assujettissement ou en reçu (l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 y reste). (b) Le sélecteur de code de la ligne (composant unique
    de l'Epic 81/82, ligne de facture et d'article de 85-4b) **propose et montre** le code d'activité (AC-9). (c) Le
    dialogue du solde dit « sans correction de TVA » au lieu de la ventilation de TVA **quand la vente est au taux net
    et porte un code d'activité** (cas (a) et (c) de l'AC-13 ; la réponse de la fiche de la facture validée gagne le
    champ `saleForm` — `"net_rate"` ou `"separate_vat"`, lu sur l'écriture de la vente, C-4-13 — et le drapeau
    `saleHasActivityCode` ; sinon la ventilation de 85-5). (d) Les avertissements de taux net de 86-3 (`VAT_NET_RATE_MISSING`,
    `VAT_NET_RATE_METHOD_MISMATCH`) et `VAT_DOCUMENT_NOT_CODED` (raisons `sale_method_differs`,
    `expense_nature_account`) s'affichent comme les autres avertissements de document (Epic 85). Aucun écran neuf.
23. **AC-23 — Contrat et documentation.** `docs/api-external.md` : dans les sections des factures (validation), des
    avoirs, du solde du reste et du cycle d'une facture fournisseur, un paragraphe « TDFN et taux forfaitaire »
    (écriture, refus et avertissements, parité des totaux), marqué ⚠️ changement de contrat ; la liste des refus et
    avertissements gagne l'extension de `VAT_CODE_REQUIRED` et les deux raisons neuves de `VAT_DOCUMENT_NOT_CODED`
    (avec leurs `details`) ; la réponse de la fiche d'une facture, les champs `saleForm` et `saleHasActivityCode`. Gardes de
    `crates/kesh-api/tests/textes_coherents.rs` vertes.
24. **AC-24 — i18n.** Messages serveur des deux raisons neuves de `VAT_DOCUMENT_NOT_CODED` (au bloc de l'Epic 85, une clé par raison) et clés de l'avis et du dialogue de solde,
    quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), bloc propre à la story ; `sitesTotal`
    de `i18n-keys.test.ts` **recompté** depuis la source ; `npm run lint-i18n-ownership` vert.
25. **AC-25 — Manuel FR** (`.tex` seul, aucun PDF) : `chapitres/utilisateur/facturation.tex`, sous-section neuve
    `\subsection{Facturer en TDFN ou au taux forfaitaire}\label{sec:facturer-tdfn}` après « Valider une facture »
    (`:230`) : taux légal affiché, écriture TVA comprise sans ligne de TVA, code d'activité proposé, ligne sans code
    refusée, avoir et solde (diminutions au débit, code de la vente), avoir ou solde dont la vente est d'une autre forme
    (contre-passation sans code, avertissement, règle à confirmer), documents déjà validés inchangés ; `factures-fournisseurs-et-paiements.tex`,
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
  citer au Change Log les lignes lues : générateurs codés de l'Epic 85 (noms, signatures), `pied`, `Pied`, `par_code`
  et la règle de la pièce, branche `VAT_DOCUMENT_NOT_CODED` (ses `details.reason`), `sale_vat_lines` et son refus
  `SALE_VAT_NOT_FOUND` (85-1), forme v1 et v2 de `write_off_vat`, fonction des totaux d'une ligne fournisseur (85-7a),
  prédicat de 86-1/86-3, avertissements de taux net rendus par `create_in_tx` (86-3 : `lire_taux_nets_in_tx`,
  `avertissements_taux_net_des_lignes`, appelées par `controler_tva_in_tx`), extension de `proposer_code` au
  rang article. **Si l'Epic 85 traite déjà la TDFN** (C-0-3), réduire la story à ce qu'il laisse et
  l'écrire au Change Log, AC par AC. Aucune migration : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`
  sans objet.
- [ ] **T1 — kesh-core, tests d'abord** (AC-1, AC-5, AC-6, AC-9)
  - [ ] `VatMethod::impot_au_decompte` ; remplacer les deux `matches!` (`vat_lines.rs:556`, `vat_recoding.rs:186`).
  - [ ] `ventiler_tva_comprise` (AC-5 : TVA du code lue au `Pied`, répartie entre ses comptes au plus grand reste) et
    sa variante de répartition d'un montant au prorata (solde, AC-14) — **une** fonction de répartition au plus grand
    reste, réemployée.
  - [ ] `proposer_code` : rang « article » traduit par l'équivalence (C-4-12 ; réemployé si l'Epic 85 l'a fait).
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
  - [ ] `VAT_CODE_REQUIRED` étendu aux ventes au taux net (AC-8) ; avoir et solde : forme de la vente lue une fois sur
    son écriture (AC-13, cas (a) à (c)), `expected` vide pour 85-1, recoupement au taux net (AC-12 (ii)), branche de l'Epic 85 et `VAT_DOCUMENT_NOT_CODED` `sale_method_differs` (AC-12, AC-13, AC-15), nature
    de charge (AC-14) ; avertissements de taux net relus de l'écriture (AC-11).
  - [ ] Test de garde `tests/ecritures_de_documents_closes.rs` (AC-19).
- [ ] **T3 — kesh-api** (AC-11, AC-13 à AC-15, AC-23, AC-24) : avertissements dans les réponses de validation,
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
   = HT + Σ TVA arrondie par ligne ; Σ = `invoice_total_ttc` (`vat.rs:106`) = `Pied.brut`.
3. `tva_comprise_per_rate_plus_grand_reste` : **deux codes au même taux**, l'un sur trois comptes dont les parts HT
   tombent sur des demi-centimes ; TVA de chaque code = `CodePied.tva` du pied (jamais recalculée) ; Σ des comptes d'un
   code = HT + TVA du code ; départage par compte croissant ; Σ total = `Pied.brut`.
4. `tva_comprise_code_sans_categorie` : TVA nulle, base = HT.
5. `repartition_du_solde_au_prorata` : 10.00 sur trois codes (1/3 chacun) → 3.34, 3.33, 3.33 ; Σ = montant ; c'est la
   fonction de répartition d'AC-5 (un seul corps, test partagé).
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
    aucune ligne de TVA ; arrondi recopié ; montants **relus** de l'écriture de la vente (une vente dont les montants
    ont été retouchés après coup est contre-passée telle qu'écrite).
16. `avoir_et_solde_tdfn_ne_refusent_pas_sale_vat_not_found` (85-1) : facture TDFN à taux légal non nul, aucune
    ligne de TVA dans l'écriture : l'avoir et le solde ne rendent pas `409 SALE_VAT_NOT_FOUND`, ni par la lecture de
    85-1 (`expected` vide), ni par le recoupement du miroir (AC-12 (ii) : Σ des bases TVA comprise = créance − arrondi) ;
    contre-épreuves : une vente à TVA séparée dont la ligne de TVA a été retirée après coup le rend toujours, et une
    vente au taux net dont une base a été retouchée (Σ des bases ≠ créance − arrondi) aussi, rien d'écrit.
17. `avoir_vente_de_forme_differente` (cas de l'AC-13) : (b1) vente effective codée avec TVA, avoir daté d'une année
    au taux net → repli de l'Epic 85 (sans code, TVA de la vente contre-passée : le compte de TVA due revient à zéro),
    `VAT_DOCUMENT_NOT_CODED` `sale_method_differs` (`saleForm = "separate_vat"`), audit ; (b2) vente validée par la
    branche de l'Epic 85 dans une année au taux net, avoir daté de la même année → comme (b1), compte de TVA soldé ;
    (c) vente au taux net à code d'activité, avoir daté d'une année effective → bases TVA comprise au débit **sans
    code**, aucune ligne de TVA, aucun `409`, avertissement (`saleForm = "net_rate"`) ; (a') facture TDFN d'**exportations
    seules** (code `sale` sans catégorie, valide pour les trois méthodes, aucun code d'activité), avoir daté de la même
    année → branche au taux net, code recopié, **aucun** avertissement ; la même vente, avoir daté d'une année
    effective → miroir codé de l'Epic 85, aucun avertissement ; aucun cas ne rend `VAT_CODE_NOT_VALID_FOR_METHOD`.
18. `solde_tdfn_escompte_par_code_sans_tva` : deux codes, montant réparti au prorata TVA comprise relu de la vente,
    débit de la nature par code, aucune ligne de TVA, `write_off_vat` = `[]` (forme v1) ; frais bancaires : inchangé ;
    `solde_tdfn_nature_de_charge_sans_code` : compte de nature de type charge → solde écrit, ligne de nature sans code,
    `VAT_DOCUMENT_NOT_CODED` `expense_nature_account` ; `solde_vente_de_forme_differente` (cas du test 17 ; en (c) :
    ligne de nature au montant entier, sans code, `write_off_vat` = `[]`, aucune ligne au compte de TVA due).
19. `achat_tdfn_sans_impot_prealable` : charge = brut de la ligne (85-7a) — base + TVA facturée saisie ; sans
    `vat_amount` : TVA attendue ; **pièce TTC (`pricesIncludeVat`)** : charge = `line_total`, non augmentée ; aucune ligne
    `VatRecoverable` ; créancier égal à la même pièce en effective (parité, HT et TTC).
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
10. Décider la branche de l'avoir sur sa seule date, sans lire la forme de la vente → test 17 (compte de TVA non soldé).
11. Ajouter un `create_in_tx` dans n'importe quel fichier de `crates/*/src/` sans le classer → garde de l'AC-19.
12. Passer à 85-1 l'`expected` calculé au taux légal pour une vente au taux net → test 16.
16. Garder le recoupement HT par compte de 85-5 dans la branche au taux net → tests 15, 16.
17. Lire la forme de la vente au seul code d'activité (et non « codée sans ligne `tax` ») → test 17 (a').
18. Cas (c) d'un solde écrit par la ventilation par taux de 85-5 → test 18 (`solde_vente_de_forme_differente`).
13. Charge fournisseur = brut + TVA d'une pièce TTC (double compte) → test 19.
14. Répartir la TVA d'un taux entre les clés sans passer par `CodePied.tva` → test 3.
15. Refuser un solde dont la nature est un compte de charge → test 18.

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
  `vat_lines.rs:595`) ne refuse donc pas le code d'activité sur ces comptes ; un compte de nature de type charge le
  refuserait, comme pour l'Epic 85 (Dépendances, 85-5).
- **Facture fournisseur** : `validate_in_tx` (`supplier_invoices.rs:2075`) → `generate_purchase_journal_lines`
  (`:147`) : débit charge HT par ligne, **une ligne d'impôt préalable agrégée** (`default_vat_recoverable_account_id`),
  crédit créanciers TTC (`purchase_invoice_totals`, `kesh-core/src/accounting/purchase.rs:96`) ; `create_in_tx`
  (`:2306`). Pièce importée : `create_draft_in_tx_with_policy` (`routes/imported_supplier_invoices.rs:221`) puis la
  même validation. `create_validated_in_tx` (`:716`) appelle `validate_in_tx` (`:723`).
- **Contrôles des lignes codées** : `vat_lines.rs` — rang 4 `NotValidForMethod`, rang 5 `TaxLineNotAllowed` (ligne
  `tax` d'un code `CH` en TDFN ou taux forfaitaire, `:551-559`), rang 8 (`:595`), rangs 9-10 (groupes). La porte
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

- Effective, non assujetti, reçu : écriture de l'Epic 85 inchangée, octet pour octet — **sauf** l'avoir et le solde
  d'une vente au taux net à code d'activité (AC-13 (c), AC-15), que l'Epic 85 ne sait pas écrire (tests existants de l'Epic 85
  verts sans modification).
- Totaux, reste dû, QR, PDF figé, échéancier, rappels, lettrage, règlements : rien ne lit la ligne de TVA due de la
  facture, sauf l'avoir et le solde (85-1) — c'est pourquoi l'AC-12 et l'AC-14 l'écrivent.
- Ordre des verrous de `validate_invoice` (`invoices.rs:2135-2170`) : aucune lecture verrouillante neuve ; le statut
  TVA est déjà lu par l'Epic 85.

### Inventaire de l'AC-19 (ensemble clos, à recompter au code de la branche à l'étape 0)

Relevé des appels des fonctions d'écriture de l'AC-19 (`grep -rnE "journal_entries::(create|reverse)\w*\(" crates/*/src`)
sur la branche d'aujourd'hui (tête `e3ee34795`), hors commentaires et hors modules `#[cfg(test)]` (validation P2 : le
relevé de la P1 ne cherchait que `journal_entries::create`, omettait quatre sites et deux fonctions, et classait deux
fichiers sans appel). Le test de garde (AC-19) fige **fichier et nombre d'appels** ; l'Epic 85 en ajoute ou en déplace
(étape 0, recompte).

| Site (branche d'aujourd'hui) | Fonction | Écriture | Classe |
|---|---|---|---|
| `kesh-db/…/invoices.rs:2596` (`validate_invoice`) | `create_in_tx` | vente | **branché** |
| `kesh-db/…/credit_notes.rs:799` (`create_credit_note`) | `create_in_tx` | avoir | **branché** |
| `kesh-db/…/invoice_settlements_write.rs:805` (`write_off_invoice`) | `create_in_tx` | solde | **branché** (escompte, perte) ; frais, reste d'arrondi : sans TVA |
| `kesh-db/…/supplier_invoices.rs:2306` (`validate_in_tx`) | `create_in_tx` | achat | **branché** (route, `create_validated_in_tx`, pièce importée) |
| `kesh-db/…/invoice_settlements_write.rs:421` (`settle_invoice`) | `create_in_tx` | règlement | sans TVA |
| `kesh-db/…/supplier_invoices.rs:2719` (`pay_in_tx_as`) | `create_in_tx` | paiement (aussi par le lot, `payment_batches.rs:799` → `pay_in_tx`) | sans TVA |
| `kesh-db/…/grouped_settlements.rs:1307` | `create_copying_projects_in_tx` | règlement groupé (recopie des projets) | sans TVA |
| `kesh-db/…/grouped_settlements.rs:2024`, `:2217` ; `kesh-db/…/reconciliation_cancel.rs:973` | `reverse_in_tx` | annulation de règlement, de rapprochement | **copie** (C-4-10 de l'Epic 81) |
| `kesh-db/…/supplier_invoices.rs:3226`, `:3550` ; `kesh-db/…/invoice_settlements_write.rs:1202` | `reverse_owned_in_tx` | annulation de facture fournisseur, de paiement, de règlement | **copie** |
| `kesh-api/…/routes/journal_entries.rs:780`, `:819` | `reverse`, `reverse_at_next_fiscal_year_start` | contre-passation d'une écriture | **copie** |
| `kesh-api/…/routes/journal_entries.rs:1268` | `create_with_policy` | saisie manuelle | **hors document** |
| `kesh-api/…/routes/reconciliation.rs:3447`, `:4500`, `:5025`, `:5972`, `:6471` (`accept_one_invoice` `:2926`, `accept_one_split` `:4206`, acceptations manuelles) | `create_in_tx` | règlements, écritures de rapprochement | sans TVA (règlements) ou **hors document** (écritures saisies) |
| `kesh-api/…/routes/provider_accept.rs:1892`, `kesh-api/…/routes/wise.rs:1202` | `create_in_tx` | écritures de prestataires (Epic 82, `rule`/`fee`) | **hors document** (déjà en TDFN : codées, sans ligne de TVA) |
| `kesh-api/…/routes/opening_balances.rs:506` ; `kesh-db/…/opening_complement.rs:744` | `create_opening_entry`, `create_opening_in_tx` | soldes d'ouverture | **hors document** |
| `kesh-db/…/fx_revaluation.rs:943` | `create_in_tx` | réévaluation de fin d'exercice (Epic 37) | **hors document** |
| `kesh-db/…/journal_entry_conversions.rs:618`, `:628`, `:751` | `create_in_tx_with_policy`, `create_in_tx` | conversions d'écritures | **hors document** |
| `kesh-db/…/vat_recoding.rs:1998`, `:2257`, `:2408`, `:2500` | `create` | recodage (Epic 82) | **hors document** |
| `kesh-seed/src/pieges.rs:527` | `create` | données de démonstration (en effective) | **hors document** |

La dévalidation d'une facture (`invoices.rs:1647`, `unvalidate`) supprime l'écriture et n'en crée aucune : hors du
relevé (elle figurait à tort dans celui de la P1, comme `settlement_cancellation.rs`, qui n'appelle que
`reversal_blockers` et `cancellation_date_verdict`). Hors inventaire, assumés : les factures de l'API de ventes
externes (epic à venir), qui passeront par la même validation.

### Dérogation à la règle de splitting

La story touche **plus de cinq modules** : `kesh-core` (`vat_codes.rs`, `vat.rs`, `vat_lines.rs`), `kesh-db`
(factures, avoirs, soldes, factures fournisseur), `kesh-api` (réponses, erreurs, documentation), `kesh-i18n`,
`frontend` (formulaires de facture et de facture fournisseur, dialogues). **Motif de la dérogation : C-0-15 du
registre** — aucune fiche de l'epic ne se découpe, la borne de dix stories, solde compris, fixée au kickoff (C-0-5),
l'interdisant. Deux contreparties, tenues par cette fiche :

1. **Développement en deux temps ordonnés**, chacun avec son commit et sa revue de code : **(i) serveur** — AC-1 à
   AC-21, AC-23, AC-26, la part serveur de l'AC-24 (messages des raisons neuves) ; T0 à T3, tests kesh-core, kesh-db,
   kesh-api et garde de l'AC-19 ; **(ii) écran, E2E et manuel** — AC-22, la part frontend de l'AC-24, AC-25 ; T4 à T6
   et les captures. Les gates du dernier commit de code (T7) valent pour chaque temps.
2. **Si une passe de validation ou de revue voit un défaut recyclé** (né d'une remédiation, ou revenu sous une autre
   forme), le découpage redevient la règle — 86-4a (serveur) et 86-4b (écran, E2E, manuel), selon la coupe
   ci-dessus — et l'orchestrateur retire une autre story de l'epic (86-7, C-0-15) pour rester dans la borne.

*(Validation P1 : signal de splitting déclaré au Project Lead. **Validation P2 : un défaut recyclé est relevé** — la
lecture de la forme de la vente et le cas (c) de l'AC-13, nés de la remédiation H1 de la P1 —, si bien que la
contrepartie (2) s'applique : la décision du découpage revient à l'orchestrateur, la fiche reste une, la coupe est
prête.)*

### Sécurité

Aucune route ni rôle neuf ; aucun champ neuf en entrée. Les lectures (statut, codes, équivalences, taux nets) sont
filtrées par la société du document, dans la transaction.

### Dépendances (à recontrôler à la validation et à l'étape 0)

**Epic 85** (aucune fiche à la rédaction ; attendus d'après son fichier d'epic) :

| Story | Ce que 86-4 attend exactement | Si absent à l'étape 0 |
|---|---|---|
| 85-1 | `invoice_settlements::sale_vat_lines(conn, company_id, sale_entry_id, expected, rounding_amount)` et son refus `409 SALE_VAT_NOT_FOUND` (`DbError::SaleVatNotFound`) ; « Facture sans TVA (`expected` vide) : liste vide, aucune lecture » (85-1 AC-1) ; `expected` calculé par l'appelant (85-1 AC-4) — **86-4 passe un `expected` vide pour une vente au taux net** (AC-12 (i)) ; recoupement du miroir de 85-5 AC-3 remplacé au taux net (AC-12 (ii)) | `expected` est déjà un paramètre de l'appelant (fiche 85-1) : rien à demander à 85-1 ; si le développement l'a déplacé dans la fonction, 86-4 le remet à l'appelant (test 16) |
| 85-2 | colonnes `invoice_lines.vat_code_id`, `price_type`, `credit_note_lines.vat_code_id`, `invoices.vat_rounding`, `credit_notes.vat_rounding`, `supplier_invoice_lines.vat_code_id`, `vat_amount`, `declared_base_amount`, `supplier_invoices.prices_include_vat`, `products.vat_code_id` | bloquant : 86-4 ne se développe pas |
| 85-3 | `pied(lignes, regle, arrondi) -> Pied` (`pied.rs`, nom définitif à sa fiche) : `Pied.brut`, `par_taux[].par_code[]` (`CodePied.tva`, répartition entre codes d'un taux au plus grand net), règles `per_line` / `per_rate` ; `footer` n'est que la forme de lecture de l'API | bloquant (AC-5 lit le pied) |
| 85-4a | générateur codé de la facture (une base par (compte, code), une TVA par code, `vat_group`), ordre de proposition, refus `VAT_CODE_REQUIRED` (année effective), branche `VAT_DOCUMENT_NOT_CODED` (`details.reason` : `net_tax_rate`, `flat_rate`, `received`) lisant le statut à la date dans la transaction, `vat_rate` recalculé depuis le code ; l'ancien générateur est **gardé** pour les années non servies | 86-4 branche TDFN et taux forfaitaire sur le générateur codé (paramètre) ; l'ancien reste pour le reçu ; 85-4a ne dit rien de l'équivalence au rang article : AC-9 l'ajoute (C-4-12) |
| 85-4b | sélecteur de code sur la ligne de facture et d'article, filtré par la méthode de la date du document, avertissements de document affichés | AC-22 (b) étend le filtre aux codes d'activité |
| 85-5 | lignes d'avoir héritant du code, du taux, du type et de la règle d'arrondi (AC-1) ; contre-passation ligne par ligne d'une vente codée, **sans code** pour une vente non codée ou une date non servie (AC-2 à AC-4) ; `write_off_vat` v1 (tableau) et v2 (`{version, shares}`), lecture des deux formes ; **ligne de nature d'un solde sans code** (C-5-1, le rang 8 refuse un code de vente au débit d'une charge) | 86-4 ajoute son paramètre aux générateurs livrés ; AC-14 code la ligne de nature **seulement** sur un compte de produit (C-4-11) |
| 85-6 | PDF : pied par taux, mentions lues au genre et au chiffre du code | AC-10 se teste sur le PDF livré |
| 85-7a | générateur codé de l'achat ; fonction des totaux `(net, tva, brut)` par ligne (convention `pricesIncludeVat`, `vat_amount` saisi ou attendu) ; ligne de TVA seule ; scission non déductible | AC-16 à AC-18 se branchent sur ses calculs (charge = brut), sans second calcul de la TVA d'une ligne |
| 85-7b | formulaire de facture fournisseur codé | AC-22 (a) y pose l'avis |

**Sœurs de l'Epic 86** (aucune n'existait à la rédaction) :

- **86-1** : `vat_codes.activity_id` lu dans `CodeLu` (ou équivalent) ; codes d'activité valides pour
  `net_tax_rate`/`flat_rate`, catégorie obligatoire, juridiction `CH` ; codes et **équivalences proposés** (C-0-9) ;
  `vat_net_rates` et leur lecture par (activité, année). Bloquant.
- **86-2** : le sélecteur de code montre les codes d'activité ; section du manuel où renvoyer (activités).
- **86-3** : les avertissements `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH`, calculés **dans**
  `create_in_tx` (86-3 AC-4, AC-5 : `controler_tva_in_tx` appelle `vat_lines::lire_taux_nets_in_tx` puis
  `avertissements_taux_net_des_lignes`) et rendus par `JournalEntryWithLines.vat_warnings` — 86-4 les relit (AC-11),
  sans appel de ces fonctions ; 86-3 n'étend **pas** `proposer_code` (zone de l'Epic 85) : l'extension est à 86-4 (AC-9) ; la
  règle « acquisitions en rôle `base` » (AC-17, 86-3 AC-3.4).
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
TDFN, et avec `VAT_DOCUMENT_NOT_CODED` (`sale_method_differs`) ; dialogue de solde sur un compte de nature de charge (`expense_nature_account`) ; dialogue de solde « sans correction de TVA » ; formulaire de facture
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
- Un avoir ou un solde dont la facture n'est pas de la même forme que sa date (changement de méthode entre les deux,
  facture validée avant cette version) s'écrit sans code, en contre-passant la facture telle qu'elle a été écrite
  (avec sa TVA si elle en a une, TVA comprise et sans correction de TVA sinon), avec l'avertissement
  `VAT_DOCUMENT_NOT_CODED` (raison neuve `sale_method_differs` ; un solde sur un compte de nature de charge :
  `expense_nature_account`) ; les avertissements de taux net (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`)
  sont rendus aussi à la validation des documents ; la fiche d'une facture validée rend `saleForm` et
  `saleHasActivityCode`.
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
- **C-4-6** — **Avoir ou solde dont la vente n'est pas de la même forme que sa date : une contre-passation sans code
  qui suit la forme de la vente, et un avertissement, pas de traduction** (AC-13, AC-15). La forme de la vente (au taux net ou à TVA séparée) se lit sur
  son écriture (codée sans ligne `tax`, validation P2 : une lecture au seul code d'activité classait à tort une
  facture TDFN d'exportations seules) ; la branche au taux net exige que la date **et** la vente le soient ; le cas
  d'une vente au taux net à code d'activité contre-passée hors du taux net, que l'Epic 85 ne sait pas écrire, est
  écrit par 86-4 (AC-13 (c), AC-15). Motif : une traduction par
  l'équivalence (première rédaction) écrit une diminution qui ne contre-passe pas la TVA de la vente (compte de TVA
  due non soldé, ou débité sans origine) et contredit « une contre-passation reprend le code et le taux de l'écriture
  qu'elle annule » (85-5, AC-2 à AC-4). Pas de code d'avertissement neuf : **raison neuve `sale_method_differs`** de
  `VAT_DOCUMENT_NOT_CODED` (Epic 85), `details` : `documentMethod`, `saleForm`, `invoiceId`. Alternatives : un
  avertissement `VAT_DOCUMENT_METHOD_DIFFERS` (écarté : un code neuf pour le même fait « diminution non codée ») ;
  refuser (écarté : un avoir de janvier sur une facture de décembre après un changement de méthode est le cas
  courant, non une certitude d'erreur). Réversible : oui.
- **C-4-7** — **`write_off_vat` reste `[]` (forme v1) en TDFN** : il décrit la TVA corrigée, et il n'y en a aucune ; la
  ventilation par code vit sur les lignes de l'écriture. La forme v2 de 85-5 est réservée aux soldes d'une vente
  codée à TVA séparée. Alternative : y écrire des parts à TVA nulle en v2 (écarté : une forme lue par le rapport, le
  détail et l'annulation pour un contenu vide). Réversible : oui (aucune donnée lue ailleurs que l'annulation, qui
  relit l'écriture).
- **C-4-8** — **Charge fournisseur = base + TVA facturée saisie** (sinon calculée) : le créancier est celui de la
  pièce, identique à la méthode effective ; la TVA reste informative (aucune ligne de TVA). TVA d'importation en
  charge non codée.
- **C-4-9** — **Avis informatif unique** `VatMethodNotice.svelte` sur les formulaires (AC-22) : sans lui, l'absence de
  ligne de TVA paraît une erreur. Aucun mot TDFN sur le document remis au client.
- **C-4-10** — **Dérogation à la règle de splitting**, motif **C-0-15** du registre (borne de dix stories) ; deux
  contreparties : développement en deux temps ordonnés (serveur, puis écran, E2E et manuel), chacun avec son commit
  et sa revue ; découpage rétabli si un défaut recyclé apparaît (section « Dérogation »).
- **C-4-11** — **Solde dont la nature est un compte de charge, en TDFN** : la ligne de nature s'écrit sans code, le solde
  n'est pas refusé, `VAT_DOCUMENT_NOT_CODED` raison `expense_nature_account`. Motif : le rang 8 (`vat_lines.rs:595`)
  refuse un code de vente au débit d'une charge, et 85-5 C-5-1 ne code pas cette ligne pour la même raison (85-5 porte
  la diminution par une ligne de TVA à base déclarée et écarte « coder la ligne de nature seulement quand c'est un
  compte de produit » ; en TDFN il n'y a aucune ligne de TVA qui puisse porter une base déclarée, si bien que coder la
  ligne de nature sur un compte de produit est la seule forme qui compte la diminution — les deux formes, selon le
  plan comptable, sont ici un choix forcé, écrit) ; refuser
  le solde bloquerait un geste courant pour un choix de plan comptable (signaler, jamais bloquer). Coût : la diminution
  n'est pas comptée au décompte (recodage). Réversible : oui.
- **C-4-12** — **Rang « article » de la proposition traduit par l'équivalence** : écrit par 86-4 (AC-9) puisque ni 85-4a ni
  86-3 ne le fait ; zone partagée avec l'Epic 85 (à signaler à son fichier d'epic : même règle pour toutes les
  méthodes, conception § 1.3).
- **C-4-13** — **Forme de la vente exposée à l'écran** : la réponse de la fiche d'une facture validée gagne
  `saleForm` (`"net_rate"` | `"separate_vat"`, lu sur l'écriture de la vente, AC-13) et `saleHasActivityCode`
  (booléen), pour que le dialogue de solde dise « sans correction de TVA » sans relire l'écriture côté écran (AC-22
  (c)) ; mêmes valeurs que `details.saleForm` de `sale_method_differs`. Alternative : déduire la forme de l'écran
  depuis la méthode de la date de la facture (fausse pour une facture validée avant 86-4). Réversible : oui (champs de
  sortie, absents d'un brouillon).

### Questions produit

- **Q-4-1** — **Ligne de vente sans code en TDFN : refus ou avertissement ?** *Réponse retenue* : refus à la
  validation (AC-8), comme l'Epic 85 en effective (C-0-8 de l'Epic 85) ; brouillon libre. *Certitude* : le décompte
  TDFN compte une base **par code d'activité** lue au grand livre (86-5a) ; une ligne sans code n'entre dans aucune
  activité, la déclaration serait fausse sans signe visible. La conception (§ 1.3) ne liste pas ce refus : il vient de
  l'Epic 85 et s'étend ; `details` nomme la ligne et, si la société n'a aucune activité, dit d'en créer une. Réversible.
- **Q-4-2** — **Avoir ou solde dont la vente est d'une autre forme que sa date** (art. 41 LTVA ; art. 79, 81 OTVA) :
  *réponse retenue* — l'écriture contre-passe la vente telle qu'elle est écrite (C-4-6), sans code, avec
  avertissement ; la diminution n'est pas comptée au décompte de sa date et se reprend par le recodage ; **à
  confirmer** par le décideur TVA (`droit-tva.md` § 4.2 ne traite pas les diminutions après un changement de méthode).
- **Q-4-3** — **Escompte et perte en TDFN** : *réponse retenue* — au débit du compte de la nature, codés du code
  d'activité de la vente, répartis au prorata TVA comprise, sans TVA séparée (Q-0-2) ; leur report au 235 relève de
  86-5a.
- **Q-4-4** — **Facture fournisseur : faut-il garder le code d'impôt préalable « pour mémoire » en TDFN ?** *Réponse
  retenue* : non — un code non valide pour la méthode est refusé (rang 4), la ligne reste sans code ou porte un code
  valide (acquisition) ; la TVA facturée reste sur la ligne de document (`vat_amount`).

- **Q-4-5** — **Impôt sur les acquisitions et TVA d'importation en TDFN** : *réponse retenue* — la ligne d'acquisition
  s'écrit en charge, base seule ; la TVA d'importation en charge non codée (« Vorsteuer entfällt ») ; **à confirmer** :
  `droit-tva.md` ne traite ni l'un ni l'autre sous la TDFN (point à ajouter à son § 11). Ce que 86-5a compte pour une
  base d'acquisition est à sa fiche ; aucune constante de droit n'est écrite ici.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** — passe complète : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW (avant remédiation) ; tous d'origine
  de la fiche (aucun recyclage : première passe). Statut laissé `drafted` (findings au-dessus de LOW). Remédié :
  - **H1** (AC-12, AC-13, AC-15, C-4-6, Q-4-2) : l'avoir et le solde d'une vente de forme différente de leur date
    (effective codée contre-passée en TDFN, vente au taux net contre-passée en effective, facture validée avant 86-4 par
    la branche de l'Epic 85) laissaient le compte de TVA due non soldé ou débité sans origine ; la traduction par
    l'équivalence contredisait 85-5 (AC-2 à AC-4). La forme de la vente décide ; écriture de l'Epic 85 et raison neuve
    `sale_method_differs` de `VAT_DOCUMENT_NOT_CODED` ; **plus aucun code d'avertissement neuf**.
  - **H2** (AC-12, Dépendances 85-1) : refus nommé `CREDIT_NOTE_SALE_VAT_ACCOUNT_NOT_FOUND` — inexistant, c'est
    `409 SALE_VAT_NOT_FOUND` — et `attendu` de 85-1 (calculé au taux légal) non vide pour une vente au taux net sans
    ligne de TVA : l'avoir et le solde de toute facture TDFN auraient été refusés ; l'appelant passe un `attendu` vide.
  - **M1** (AC-5) : seconde répartition de la TVA entre clés au prorata du HT par taux, doublon de `par_code` (85-3
    AC-4) ; TVA d'un code lue au `Pied`, répartie seulement entre ses comptes. **M2** (AC-14, C-4-11) : compte de
    nature de type charge, rang 8 — 85-5 C-5-1 évite ce refus, la fiche l'attribuait à tort à l'Epic 85 ; ligne sans
    code et raison `expense_nature_account`. **M3** (AC-16) : `pricesIncludeVat` oublié, charge TTC comptée deux fois ;
    totaux de 85-7a. **M4** (AC-19) : garde limitée à quatre fichiers, inventaire non clos (prestataires, réévaluation,
    conversions, recodage, rapprochement) ; garde sur `crates/*/src`, fichier et nombre d'appels. **M5** (AC-11) :
    avertissements de taux net relus de l'écriture (86-3 les calcule dans `create_in_tx`), les deux codes.
  - LOW : C-4-7 (`[]` v1), Q-4-5 (acquisitions et importation en TDFN, à confirmer), C-4-12 (rang « article » de
    `proposer_code`, propriétaire désigné), Q-4-1 (certitude argumentée), libellé « avis de l'Epic 85 », raison de
    l'avertissement pour TDFN et reçu. Signal de splitting déclaré (Dérogation). Propagation : grep des valeurs
    `VAT_DOCUMENT_METHOD_DIFFERS`, `CREDIT_NOTE_SALE_VAT_ACCOUNT_NOT_FOUND`, `footer`, « traduit », « équivalence » dans la
    fiche, résidus traités.
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée (remédiation de la P1) : 0 CRITICAL, 1 HIGH,
  3 MEDIUM, 5 LOW (avant remédiation). Statut laissé `drafted` (findings au-dessus de LOW). **Trois MEDIUM recyclés**
  (nés des remédiations H1 et M4 de la P1) : contrepartie (2) de C-0-15 déclarée — le découpage 86-4a/86-4b redevient
  la règle, décision à l'orchestrateur (section « Dérogation », coupe prête). Remédié :
  - **H1** (AC-12, tests 15-16, mutation 16 ; fiche d'origine, remédiation H2 de la P1 incomplète) : le recoupement du
    miroir de 85-5 AC-3 (bases au débit par compte = lignes HT de la facture, sinon `409 SALE_VAT_NOT_FOUND`) refusait
    tout avoir d'une vente au taux net, dont les bases sont TVA comprise ; recoupement au taux net : Σ des bases =
    créance − arrondi, débit = crédit.
  - **M1** (AC-13, C-4-6, test 17 (a'), mutation 17 ; recyclé de H1) : la forme lue au seul code d'activité classait
    « à TVA séparée » une facture TDFN d'exportations seules (`EXPORT`, `TOUTES` les méthodes, `vat_codes.rs:497-504`),
    d'où un avertissement et une diminution 220 non comptée ; forme lue sur l'écriture (codée, sans ligne `tax`).
  - **M2** (AC-13 (c), AC-15, AC-22 (c), Préservé, test 17 (c), test 18, mutation 18 ; recyclé de H1) : « s'écrit comme
    l'Epic 85 » était inécrivable pour une vente au taux net contre-passée hors du taux net (codes d'activité refusés
    au rang 4, repli de 85-5 AC-4 qui recalcule une TVA jamais créditée) et contredisait le test 17 (b) ; 86-4 écrit ce
    cas : miroir des bases sans code, aucune TVA ; solde sans correction de TVA, `write_off_vat` = `[]`.
  - **M3** (AC-19, inventaire ; recyclé de M4) : liste des fonctions sans `create_with_policy`,
    `create_opening_in_tx`, `create_opening_entry`, ni les `reverse*` (contre-passations, classe « copie ») ; sites
    omis (`routes/journal_entries.rs:1268`, `opening_balances.rs:506`, `opening_complement.rs:744`,
    `journal_entry_conversions.rs:618`) ; `kesh-seed` déclaré hors inventaire alors que la garde parcourt
    `crates/*/src` ; `invoices.rs:1647` et `settlement_cancellation.rs` classés sans aucun appel. Relevé refait à la tête
    `e3ee34795` (`grep -rnE "journal_entries::(create|reverse)\w*\("`), tableau avec la fonction de chaque site.
  - LOW : signature de 85-1 (`expected`, `rounding_amount` ; `expected` déjà calculé par l'appelant, 85-1 AC-4 — la
    reprise demandée à 85-1 par la P1 est sans objet) ; rang 8 à `vat_lines.rs:595` (et non `:598`) ; C-4-11 répond à
    l'alternative que 85-5 C-5-1 écarte (choix forcé en TDFN, sans ligne de TVA porteuse d'une base déclarée) ;
    champ `saleForm`/`saleHasActivityCode` de la fiche de facture nommé (C-4-13, AC-22, AC-23, notes de version) ;
    `details.saleMethod` (indéfini pour une vente d'avant 86-4) remplacé par `saleForm`.
  - Reprises croisées appliquées : C-0-15 (motif et deux contreparties de la dérogation, C-4-10) ; 86-3 P1 (AC-11,
    T0, Dépendances : `lire_taux_nets_in_tx` puis `avertissements_taux_net_des_lignes`, appelées par
    `controler_tva_in_tx`, non rappelées par 86-4). Propagation : grep des valeurs `attendu`, `saleMethod`, `:598`,
    « comme l'Epic 85 l'écrit », « lue sur ses lignes », `journal_entries::create" crates` dans la fiche ; seules
    restent les occurrences de l'entrée P1 du Change Log (relevé daté, non réécrit).
