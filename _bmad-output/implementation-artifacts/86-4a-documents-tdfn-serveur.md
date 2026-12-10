# Story 86-4a : Les documents en TDFN et au taux forfaitaire — serveur

Status: ready-for-dev

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception, story 6.2, partie serveur). Fiche issue du **découpage
de la story 86-4** (registre, **C-0-17**, 2026-12-10), après sa validation P2 ciblée qui a relevé trois défauts
recyclés (contrepartie (2) de C-0-15). Elle porte les écritures des documents en TDFN et au taux forfaitaire,
l'inventaire des chemins d'écriture, le PDF et l'API ; **86-4b** (écran : avis, sélecteur, dialogues, i18n de l'écran,
manuel, captures, E2E) **dépend d'elle**. L'historique des passes de 86-4 reste dans sa fiche
(`86-4-documents-tdfn.md`, statut `split`). Les choix gardent leur numéro d'origine (C-4-k, Q-4-k), à reporter au
registre par l'orchestrateur ; les choix de la validation P1 de 86-4a sont numérotés **C-4a-k** (numéros neufs). **Elle se
développe après la fin de l'Epic 85** (ordre de développement du fichier
d'epic) : ses lignes « au code » décrivent la branche d'aujourd'hui, où les documents ne sont **pas encore codés** ;
l'étape 0 les recontrôle sur la branche qui aura repris l'Epic 85.*

## Story

En tant que **Comptable ou Administrateur** d'une société dont l'année est réglée au **taux de la dette fiscale
nette** (TDFN) ou au **taux forfaitaire**,
je veux **que mes factures, avoirs, soldes et factures fournisseur de cette année affichent le taux légal et se
comptabilisent TVA comprise contre le code d'activité, sans aucune ligne de TVA ni impôt préalable**,
afin que **le grand livre porte exactement ce que le décompte TDFN compte (chiffre d'affaires TVA comprise par
activité, art. 37 LTVA, eCH-0217 ch. 3.2) et que la facture remise au client indique le taux légal (Info TVA 12,
ch. 1.2)**.

*(Partie serveur : écritures, refus, avertissements, PDF, réponses de l'API et leur documentation. Ce que voit
l'utilisateur dans les formulaires et les dialogues est à 86-4b.)*

## Contexte

- **Conception § 1.4** : « Les factures affichent le taux légal (`rate_category` du code) et se comptabilisent TVA
  comprise, sans ligne de TVA. » La ligne de vente porte un **code d'activité**, en rôle `base`, pour le montant TVA
  comprise ; l'impôt se calcule au décompte (86-5a1) et s'écrit une fois (ex-86-7, epic « Comptabiliser et payer »,
  C-0-16). Le taux forfaitaire « emploie la même mécanique ».
- **Conception § 1.6** (documents codés, Epic 85) : la validation écrit des lignes codées ; les diminutions (avoirs,
  escomptes, pertes) sont codées avec le code de la vente, au débit ; `write_off_vat` passe à une ventilation par code.
- **Conception § 12, TVA-5 (5.2 à 5.5) et TVA-6 (6.2)** ; principe 4 de la conception (« le réglage de l'année
  gouverne … se lisent à la date de chaque ligne »).
- **Droit** (`droit-tva.md` § 1, 1.2) : TDFN et taux forfaitaire : base = contre-prestations **TVA comprise** ;
  « Die Ermittlung der Vorsteuer entfällt » — **aucun impôt préalable** ; la facture indique le taux légal même en TDFN.
- **Registre** : **C-0-3** (partage avec l'Epic 85 : il code les documents, 86-4a traite la date en TDFN ou en taux
  forfaitaire ; se réduit à ce que l'Epic 85 laisse), **Q-0-1** (le taux affiché vient de la catégorie du code ; une
  activité à deux taux légaux a deux codes), **Q-0-2** (diminutions en TDFN : code d'activité de la vente, au débit ;
  report au 235 à confirmer, constante de 86-5a1), **C-0-11** (TDFN **et** contre-prestations reçues : non servi
  jusqu'à l'Epic 87), **C-0-15** et **C-0-17** (découpage de 86-4).
- **Epic 85** (fichier d'epic `epic-85-documents-codes.md`, fiches 85-1 à 85-8, worktree `e85-epic`, lu en lecture
  seule ; **aucune fiche 85-x n'existait à la rédaction de 86-4, elles sont lues à la validation P1 de 86-4a**) : il
  code les documents des années en méthode **effective** et en **convenu** ; pour une année en TDFN, en taux
  forfaitaire ou en reçu il garde l'écriture actuelle **sans code**, avec l'avertissement `VAT_DOCUMENT_NOT_CODED` (son
  **C-0-4** : « Réversible : les Epics 86 et 87 remplacent la branche »). Cette condition est écrite **une seule fois**,
  par le prédicat partagé `service_documents_codes` (85-4a AC-8, C-4a-20), que 85-4a, 85-5 et 85-7a appellent et dont
  l'Epic 85 dit : « 86-4a retire `NetTaxRate` et `FlatRate` de `NonServi` ». **86-4a change cette fonction seule** pour
  la TDFN et le taux forfaitaire, en convenu (AC-2, C-4a-1) ; le reçu (seul ou combiné à la TDFN) garde la branche de
  l'Epic 85 jusqu'à l'Epic 87.
- **Noms partagés de l'Epic 86** (fichier d'epic) : `vat_codes.activity_id`, « code d'activité » (genre `sale`,
  chiffre `NULL`, catégorie de taux obligatoire = taux légal affiché, méthodes ⊆ {`net_tax_rate`, `flat_rate`},
  juridiction `CH`), avertissements `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` (86-3, avertis à la
  saisie). **Écarts motivés** : le refus `VAT_CODE_REQUIRED` de l'Epic 85 **étendu** aux ventes d'une année en TDFN ou
  en taux forfaitaire (C-4-4), et **deux raisons neuves** (`sale_method_differs`, `expense_nature_account`) de
  l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 (C-4-6, C-4-11) — **aucun code neuf**.

## Correspondance des critères (86-4 → 86-4a)

| Ancien AC (86-4) | Nouvel AC (86-4a) | Remarque |
|---|---|---|
| AC-1 à AC-21 | AC-1 à AC-21 | numéros inchangés |
| AC-22 (c), part serveur | AC-22 | champs `saleForm` et `saleHasActivityCode` de la fiche de facture (le dialogue est à 86-4b AC-3) |
| AC-22 (a), (b), (d) | — | 86-4b AC-1, AC-2, AC-4 (les avertissements eux-mêmes sont rendus par AC-11, AC-13, AC-14) |
| AC-23 | AC-23 | |
| AC-24, part serveur | AC-24 | messages serveur des deux raisons neuves ; les clés de l'écran sont à 86-4b AC-5 |
| AC-25 | — | 86-4b AC-6 (manuel) |
| AC-26 | AC-25 | |

## Acceptance Criteria

### La règle commune — « méthode au taux net »

1. **AC-1 — Un seul prédicat de méthode, posé par 86-3.** `VatMethod::impot_au_decompte(self) -> bool`
   (`crates/kesh-core/src/accounting/vat_codes.rs`, à côté de `VatMethod`, `:120`) rend `true` pour `NetTaxRate` et
   `FlatRate`, `false` pour `Effective` ; **86-3 le pose la première** (C-3-23 : définition et test), 86-4a **le
   réemploie** et ne le redéfinit pas : elle convertit les deux `matches!` qui restent (`vat_lines.rs:556`,
   `vat_recoding.rs:186`) et toute branche neuve de cette story l'appelle (c'est aussi le prédicat que
   `service_documents_codes` de l'Epic 85 appelle, AC-2). Il n'y a qu'**un** test « TDFN ou taux forfaitaire » dans le
   dépôt ; si 86-3 n'était pas développée avant (ordre de l'epic : 86-3 puis 86-4a), 86-4a le poserait sous ce nom, à
   l'étape 0.
2. **AC-2 — Quand la branche s'applique : par `service_documents_codes`, étendu.** La condition « année servie en
   documents codés » est écrite **une seule fois**, par `kesh_core::accounting::vat_lines::service_documents_codes(statut:
   &StatutTva) -> ServiceDocumentsCodes` (85-4a AC-8, C-4a-20 ; nom et variantes recontrôlés à l'étape 0), que
   l'appelant alimente par `vat_settings::status_at_on` (`repositories/vat_settings.rs:107`) à la date du document. Les
   sites de 85-4a, 85-5 et 85-7a l'appellent déjà et **n'écrivent jamais le test à nouveau** (mutation M11 de 85-4a :
   aucun `Agreed` de production hors de cette fonction) : **86-4a ne réécrit donc aucune condition** (ni
   `Assujetti` + `impot_au_decompte()` + `Agreed` à la main), elle change **cette fonction seule** (C-4a-1) :
   - une variante neuve **`ServiAuTauxNet`** (nom à aligner à l'étape 0), rendue pour une date `Assujetti` dont
     `reglage.method.impot_au_decompte()` et `reglage.consideration = Agreed` ; `NonServi(NetTaxRate)` et
     `NonServi(FlatRate)` disparaissent (86-4a « les retire de `NonServi` », dit l'Epic 85) ;
   - **TDFN ou taux forfaitaire en mode reçu** → `NonServi(Received)` (C-0-11 : non servi jusqu'à l'Epic 87) : la
     raison est désormais celle du **mode**, non de la méthode — l'Epic 85 écrivait `net_tax_rate`/`flat_rate` pour ce
     cas parce que la méthode n'était pas servie ; elle l'est (C-4a-1) ; les valeurs `net_tax_rate` et `flat_rate` de
     `details.reason` ne sont plus rendues par aucun site (AC-23, Notes de version). **La raison porte la forme de la
     méthode** (C-4a-7) : `RaisonNonServi::Received { au_taux_net: bool }` (nom à aligner à l'étape 0), `code()` =
     `"received"` dans les deux cas — sans quoi le verdict d'une date TDFN en reçu serait identique à celui d'une date
     effective en reçu ;
   - **`est_assujetti_en_methode_effective()` reste exact** (accesseur du verdict posé par 85-4a, AC-8, C-4a-26 : 85-4a
     écrit que « 86-4a la garde exacte ») : vrai pour `Servi` et pour `NonServi(Received { au_taux_net: false })` ;
     **faux** pour `ServiAuTauxNet`, pour `NonServi(Received { au_taux_net: true })` et pour `NonAssujetti`. Sans la
     forme portée par la raison, une date TDFN en reçu rendrait l'accesseur vrai, et l'étape 1 de 85-5 (repli d'une vente
     non codée) avertirait `origin_not_coded` — « la diminution ne se compte pas au 235 » — pour une année que le
     décompte effectif ne concerne pas. Tout site qui juge « assujetti en méthode effective » lit cet accesseur, jamais
     un `match` sur `Servi | NonServi(Received)` écrit à la main (à transmettre à 85-5, AC-1 étape 1) ;
   - **Forme du verdict servi** : 85-4a (AC-8) suggère `Servi { au_taux_net: bool }` ; 86-4a retient une **variante
     distincte** (`ServiAuTauxNet`), parce qu'un site qui filtre `Servi { .. }` prendrait le taux net pour l'effective
     sans rougir, alors qu'une variante neuve rougit dans tout `match` exhaustif (C-4a-7) ;
   - `est_servi()` reste vrai pour `Servi` **et** `ServiAuTauxNet` (un document « servi » est codé) ; **chaque site
     fait un `match` exhaustif** sur la fonction (aucun `_ =>`), si bien que la variante neuve rougit à la compilation
     partout où l'Epic 85 a décidé de la branche — facture (générateur codé, paramètre `EcritureTva::AuTauxNet`, T2),
     avoir et solde (AC-12 à AC-15), facture fournisseur (AC-16 à AC-18) ;
   - **`VAT_CODE_REQUIRED`** : pour une **vente**, exigé en `Servi` **et** en `ServiAuTauxNet` (AC-8) ; pour un
     **achat**, exigé en `Servi` seulement (AC-17).
   Date non assujettie : `NonAssujetti`, comportement de l'Epic 85 (lignes sans TVA, codes imposables refusés).
   Méthode effective : `Servi`, Epic 85. **Reçu** (avec ou sans TDFN) : `NonServi(Received)`, branche de l'Epic 85
   (`VAT_DOCUMENT_NOT_CODED`, écriture d'avant), inchangée jusqu'à l'Epic 87. La date jugée est celle du document :
   facture `invoices.date`, avoir `credit_notes.date`, solde `settled_on`, facture fournisseur `invoice_date`. **Pour un
   avoir ou un solde, la date ne suffit pas** : la forme de l'écriture de la vente compte aussi (AC-13).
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
     codes** : le pied répartit déjà la TVA d'un taux entre les codes de ce taux (plus fort reste, 85-3 AC-4), et
     le décompte TDFN lit une base **par code d'activité** (86-5a1) ;
   - **entre les comptes d'un même code** : la TVA du code est répartie au prorata du HT de chaque (compte, code) par
     **`repartir_au_plus_fort_reste(total, parts_exactes)`** de 85-3 (`pied.rs`, AC-4 : parts exactes fournies par
     l'appelant — ici `tva_du_code × ht_clé ÷ ht_du_code`, multiplier avant de diviser —, tronquées au centime, centimes
     restants aux plus forts restes, égalité départagée par clé croissante : compte, puis code) ; 86-4a **n'écrit
     aucune fonction de répartition** : 85-3 la nomme comme appelante (« demandes de 86-4a, AC-5 »), et AC-14 la
     réemploie (C-4a-4) ; elle rend un `Result` : ici les parts exactes somment au total (au reste de la division
     décimale près), si bien qu'un `Err(RepartitionIncoherente)` est un défaut de construction → `DbError::Invariant`
     (500, `tracing::error!`), jamais un `unwrap` ni un repli silencieux (même règle pour AC-14) ; en règle `per_line`, la TVA d'une clé est la somme des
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
   colonne `vat_rate` des lignes de document reste l'**instantané** recalculé depuis le code (Epic 85, principe 2 ;
   85-4a AC-5, avertissement `VAT_RATE_FROM_CODE`) : **c'est elle que le pied (85-3) lit**, 86-4a ne relit aucun taux.
   Catégorie **sans taux** à la date (85-4a C-4a-6) : la ligne garde le taux qu'elle porte, avec l'avertissement
   `VAT_RATE_MISSING_AT_DATE` de l'Epic 85 (rendu tel quel) ; le pied, donc l'écriture, s'en servent sans règle de plus.

### Facture client

7. **AC-7 — Validation.** `invoices::validate_invoice` (`repositories/invoices.rs:2223`) d'une facture datée d'une
   année au taux net (AC-2) écrit : débit créance (brut, arrondi compris), crédit de chaque (compte de produit, code)
   au montant TVA comprise (AC-5), ligne d'arrondi s'il y a lieu — **aucune ligne de TVA due**. Le total de la
   facture, son reste dû, sa QR-facture et son PDF sont **identiques** à ceux de la même facture en méthode effective
   (test de parité).
8. **AC-8 — Ligne sans code refusée.** À la validation d'une facture datée d'une année au taux net, toute ligne
   chiffrée sans code est refusée `400 VAT_CODE_REQUIRED` (refus de l'Epic 85, même forme, même `details` :
   `lines: [ { position, proposedVatCodeId, proposedSource } ]`, 85-4a AC-7) : une ligne sans code d'activité ne
   compterait à aucune activité du décompte (certitude ; C-4-4). Le refus est jugé par `service_documents_codes`
   (AC-2 : `Servi` ou `ServiAuTauxNet`), à **l'endroit** où l'Epic 85 le juge (étape 2 quinquies de la validation) :
   aucune condition recopiée. Le brouillon reste libre.
9. **AC-9 — Proposition du code d'activité.** Sur une ligne de facture (et sur la ligne d'article), le code proposé
   suit l'ordre de l'Epic 85 (saisi → article → défaut du compte de produit), **avec l'équivalence de méthode à chaque
   rang autre que « saisi »** : un code d'article ou de compte non valide pour la méthode de la date est remplacé par
   son équivalent actif et valide pour cette méthode (`vat_code_equivalences`), sinon aucun code n'est proposé. Une
   date en TDFN propose donc le code d'activité équivalent du code de vente suisse (codes et équivalences proposés par
   86-1b, C-0-9). **Ce que l'Epic 85 écrit, et ce que 86-4a en change** : 85-4a (AC-4, **C-4a-9**) branche le rang
   « article » de `proposer_code` (`vat_lines.rs:247` ; `EntreeProposition.article` devient `Option<(i64, &CodeLu)>`)
   mais le filtre **sans équivalence** — un code d'article non valide pour la méthode est *sauté*, et la proposition
   passe au défaut du compte, motif pris de la conception § 1.3 (« si **ce défaut** n'est pas valide… »). Pour une
   année en TDFN, un article au code de vente *réduit* serait ainsi remplacé, en silence, par le défaut du compte
   (taux **normal** : taux légal faux sur la facture remise au client, sans signe visible). **86-4a change cette
   règle** (C-4a-2 ; 85-4a **C-4a-24** la lui délègue déjà : « c'est 86-4a qui l'étend à l'équivalence de méthode » ;
   à transmettre : le test de la règle pure de 85-4a, AC-17, « article non valide pour la méthode → sauté », que 86-4a
   adapte — le cas reste vert sans équivalent valide —, et le texte de provenance de 85-4b) : le rang
   « article » est traduit par l'équivalence **comme le rang « compte »** (`vat_lines.rs:279-289`), pour toutes les
   méthodes (l'effective n'est pas touchée : un code valide y reste tel quel). Forme : l'entrée porte, pour l'article,
   les équivalences de son code comme elle porte déjà celles du défaut (`equivalences` du rang « compte » ; **une seule
   fonction de recherche d'équivalence** pour les deux rangs, sans duplication) ; le filtre de genre
   `document_de_vente` (85-4a C-4a-19) s'applique au code d'article **et** à son équivalent ; société non assujettie :
   rang « article » rendu comme l'Epic 85 le filtre (jamais d'équivalent, la méthode n'existe pas) ; le code **saisi**
   reste rendu tel quel. Provenance : un code d'article traduit garde **`source = "article"`** (le rang d'où il vient ;
   86-4b AC-2 l'affiche « Selon l'article »), alors que le code du rang « compte » traduit rend `equivalence` (85-4a AC-4,
   `vatCodeSource`) : **choix délibéré** (C-4a-9 de cette fiche, à ne pas confondre avec C-4a-9 de 85-4a) — l'utilisateur qui lit « Selon l'article » retrouve l'article qu'il a posé,
   la traduction de méthode n'étant qu'un détail du code proposé. Si l'Epic 85 a déjà fait cette extension à l'étape 0, 86-4a la réemploie. *(L'affichage de la
   proposition dans le sélecteur est à 86-4b AC-2.)*
10. **AC-10 — Le PDF et la QR-facture affichent le taux légal.** Le PDF d'une facture TDFN montre, par ligne et au
    pied (« TVA par taux », Epic 85-3 et 85-6), le **taux légal** de la catégorie du code et la TVA légale ; aucune
    mention d'exonération n'est ajoutée pour un code d'activité (genre `sale`, chiffre `NULL` : les mentions de 85-6
    se lisent au genre et au chiffre) ; le montant de la QR-facture est le total à payer, identique à celui de la
    méthode effective. Aucun mot « TDFN » ni « taux net » n'apparaît sur le document remis au client (le taux net est
    une affaire entre l'assujetti et l'AFC). Le PDF figé (`freeze_pdf`) suit sans changement. **86-4a n'écrit aucun
    format de taux** : le taux est imprimé comme 85-6 l'imprime (décision du mainteneur du 2026-12-10, C-0-21 : en
    français « 8,1 % », virgule et espace insécable avant `%`, les autres langues selon l'Epic 85 ; aujourd'hui
    `kesh-qrbill/src/pdf.rs:791` écrit `format!("{}%", format_ch(taux, 2))`, soit « 8.10% ») — le test lit la forme que
    85-6 fixe, jamais un littéral de cette fiche. Un seul formateur (registre **C-0-24**) : au serveur, celui de 85-4a
    (`kesh_core::accounting::vat_lines::format_vat_rate`, C-4a-23 et Q-4a-p7-1 de l'Epic 85 : dans `kesh-core`, que le PDF de
    `kesh-qrbill` peut appeler) — 86-4a n'en écrit aucun, ni clé portant le « % ».
11. **AC-11 — Taux net manquant : averti.** Une ligne dont le code d'activité n'a pas de taux net pour l'année du
    document (`vat_net_rates`) n'est **pas** refusée. Les avertissements de taux net de 86-3 (`VAT_NET_RATE_MISSING`,
    `VAT_NET_RATE_METHOD_MISMATCH`, mêmes `details` : activité, année, groupe) sont calculés **par la création
    d'écriture elle-même** (`journal_entries::create_in_tx`, `JournalEntryWithLines.vat_warnings`, déjà portés par
    l'audit `journal_entry.created`, `journal_entries.rs:1093`, 86-3 § Contexte) : 86-4a **les relit** de l'écriture
    qu'elle vient d'écrire, les rend dans la réponse de la validation et les ajoute aux détails de l'entrée d'audit du
    document (`invoice.validated`) ; elle n'appelle **aucune seconde fois** les deux fonctions de 86-3 que
    `controler_tva_in_tx` appelle déjà (86-3 AC-5 : `vat_lines::lire_taux_nets_in_tx`, puis
    `avertissements_taux_net_des_lignes`, noms recontrôlés à l'étape 0) et ne relit aucun taux net. **Même relais pour
    l'avoir et le solde de la branche au taux net** (AC-12 et AC-14, cas (a)) : leurs lignes codées au débit portent
    le code d'activité, et un taux net manquant rend le formulaire de la période non calculable (86-5a1) ; les deux
    avertissements de taux net sont donc rendus dans le champ `warnings` de leur réponse (champ additif de 85-5 AC-1) et
    dans le `vatWarnings` de leur audit. Les avertissements base × taux de l'Epic 81 (`VAT_AMOUNT_DEVIATION`,
    `VAT_RATE_MISSING_AT_DATE`) restent **non repris** pour l'avoir et le solde (85-5 C-5-8, inchangé) ; pour la
    facture, ils suivent 85-4a AC-6 (C-4a-5). **Le rang de ligne** (C-4a-8, C-4a-9) : relus de l'écriture, ces avertissements portent `line` = rang d'une ligne
    **d'écriture** (créance et arrondi compris) et `group` ; 86-4a ne rend jamais ce rang tel quel. Elle remplace ce
    `line` par la **position dans le document** (1-based) de la **première ligne chiffrée dont le code est celui du
    groupe** (la règle de 85-4a AC-6 : `group` → code → positions des lignes chiffrées, la plus petite ; une seule règle,
    réemployée, jamais réécrite), dans le tableau `warnings` et dans le `vatWarnings` de l'audit : **facture** — ses
    lignes ; **avoir** — les lignes de l'avoir (elles héritent du code de la ligne de facture, 85-5 AC-1) ; **solde** —
    qui n'a aucune ligne, la **facture soldée** (ses lignes chiffrées de ce code, relues dans la transaction du solde,
    sous les verrous déjà posés : aucune lecture verrouillante neuve). `line` est donc **présent pour les trois
    documents** ; **aucun champ neuf** (pas de `documentLine` : registre **C-0-25**, l'enveloppe de 85-4a AC-6 reste
    seule). `group`, `activityId` et `year` sont gardés. C'est ce `line` que l'écran de 86-4b (AC-4 (i), C-4b-7) recopie
    tel quel, sans reconstruire de correspondance. Aucune action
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
    (gelée, comme la créance et l'arrondi ; jamais sur les lignes de la facture), **par le lecteur unique des lignes
    de l'écriture de vente de 85-5** (`invoice_settlements::sale_entry_lines`, AC-3 : compte, débit, crédit, code, rôle,
    groupe, lu par `jel.id`, scopé par `je.company_id`, aucun verrou) — 86-4a n'écrit **aucune seconde lecture** — et
    **au-dessus** du prédicat `ecriture_de_vente_codee` de 85-5 (« au moins une ligne porte un attribut `vat` ») ; le
    code d'activité d'une ligne se lit par `vat_codes.activity_id` du code lu (même société). La forme est **« au taux
    net »** si l'écriture porte au moins une ligne de base codée (`journal_entry_lines.vat_code_id` non NULL) et
    **aucune** ligne de TVA (rôle `tax`, ni `tax_deferred` que l'Epic 87 ajoute : le lecteur de 85-5 rend le rôle sous
    un type extensible) ; sinon elle est **à TVA séparée** (écriture codée avec TVA de l'Epic 85, écriture non codée d'avant,
    et **toute facture validée dans une année au taux net avant le déploiement de 86-4a**, par la branche
    `VAT_DOCUMENT_NOT_CODED` de l'Epic 85). Une vente codée **sans aucune TVA** (exportation, exonérée : codes valides
    pour les trois méthodes) a la forme au taux net quelle que soit la méthode de sa date : ses deux formes coïncident,
    son miroir codé contre-passe tout. Trois cas, et trois seulement :
    - **(a) date au taux net, vente au taux net** : branche au taux net (AC-12, AC-14), codes recopiés, contrôlés par
      `create_in_tx` ;
    - **(b) date au taux net, vente à TVA séparée** : écriture de repli de l'Epic 85 (85-5 AC-4 : contre-passation
      **sans code**, la TVA de la vente relue par 85-1 et débitée) ;
    - **(c) date hors du taux net (effective, non assujettie, reçu), vente au taux net portant au moins un code
      d'activité** (`vat_codes.activity_id` non NULL, 86-1a) : l'Epic 85 ne sait pas l'écrire — son miroir recopierait
      des codes d'activité refusés hors TDFN (rang 4), et son repli recalculerait une TVA que la vente n'a jamais
      créditée (débit sans origine, ou `409 SALE_VAT_NOT_FOUND`). 86-4a l'écrit : **miroir des lignes de base de la
      vente, codes retirés** (montants TVA comprise relus), aucune ligne de TVA, `expected` vide pour 85-1, recoupement
      de l'AC-12 (ii) ; pour un solde, AC-15. Une vente au taux net **sans** code d'activité (sans TVA) suit, hors du
      taux net, l'écriture ordinaire de l'Epic 85 (miroir codé), sans avertissement.
    **Où 86-4a s'insère dans la décision de 85-5** (C-4a-6 ; la fonction unique de 85-5 AC-1, nom lu à l'étape 0) :
    85-5 juge dans l'ordre (1) vente non codée → repli, (2) date non assujettie → repli sans avertissement, (3) année
    non servie (TDFN, forfait, reçu) → repli, (4) lignes codées jugées par les contrôles de l'Epic 81. Pris tel quel,
    le cas (c) n'est **jamais atteint** — une date non assujettie ou en reçu sort à l'étape 2 ou 3 vers le repli qui
    recalcule une TVA que la vente n'a jamais créditée, une date effective sort à l'étape 4 en `code_unusable` vers le
    même repli — et le cas (b2) rend à l'étape 1 un avertissement `origin_not_coded` que 85-5 ne réserve qu'à la date
    effective. 86-4a **ajoute donc une étape 0 à cette fonction**, avant l'étape 1 : la forme de la vente est lue
    (une fois, par `sale_entry_lines`) ; **vente au taux net à code d'activité et date hors du taux net → cas (c)**,
    écrit par 86-4a, quelle que soit la raison de la sortie (non assujettie, effective, reçu) ; **date au taux net
    (`ServiAuTauxNet`) → cas (a) ou (b)** selon la forme ; tout le reste continue aux étapes 1 à 4 de 85-5, inchangées.
    Gel : pour (b), le jugement de la version codée avant repli est celui de 85-5 AC-1, inchangé ; pour (c), l'écriture
    est sans code et `create_in_tx` la juge comme toute écriture non codée (AC-20) ; pour (a), les lignes codées passent
    par `create_in_tx` (AC-20).
    En (b) et (c), l'avoir ou le solde rend l'avertissement `VAT_DOCUMENT_NOT_CODED` avec `details.reason =
    "sale_method_differs"` (`documentMethod` : méthode à la date du document, `saleForm` : `"net_rate"` ou
    `"separate_vat"`, `invoiceId`), écrit dans les détails de l'audit de l'avoir ou du solde ; en reçu, la raison de
    l'Epic 85 pour le reçu prime (AC-2) et le cas (c) garde l'écriture de 86-4a. **Aucune traduction par l'équivalence,
    aucun refus** : une écriture qui ne contre-passerait pas la TVA de la vente (une vente à TVA séparée contre-passée
    sans ligne de TVA laisserait le compte de TVA due crédité ; une vente au taux net contre-passée avec une ligne de
    TVA débiterait un compte jamais crédité) est la seule erreur que ce choix évite. La diminution n'est alors pas
    comptée au décompte de sa date : le recodage (Epic 82 ; transitions de méthode : ex-86-8, Epic 87) la reprend.
    Q-4-2 (règle à confirmer).

### Soldes (escompte, perte)

14. **AC-14 — Ventilation par code, sans TVA séparée.** `invoice_settlements_write::write_off_invoice`
    (`repositories/invoice_settlements_write.rs:618`) d'un solde daté d'une année au taux net **dont la vente est au
    taux net** (AC-13), pour une nature qui corrige la TVA (`SettlementWriteOffNature::corrects_vat`,
    `entities/invoice_settlement.rs:162` : escompte, perte) : le montant soldé est réparti entre les **codes** de la
    vente au prorata de leur montant TVA comprise **relu sur les lignes de base de l'écriture de la vente** (somme par
    code ; **`repartir_au_plus_fort_reste`** de 85-3, la même qu'AC-5, parts exactes `montant × brut_du_code ÷ Σ
    bruts`, au centime — et non `write_off_vat_shares` de 85-5 AC-5, dont les parts portent base et TVA séparées et
    laissent le reliquat au compte de la nature : ici il n'y a ni TVA ni reliquat, C-4a-4), une ligne de **débit** par code sur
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
    saisie `vat_amount` (85-7a AC-2), sinon la TVA attendue ; 86-4a ne recalcule rien ; c'est aussi ce `(net, tva,
    brut)` par ligne que l'écran de 86-4b, AC-7, lit), crédit créanciers inchangé,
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
    méthode. Le refus `VAT_CODE_REQUIRED` d'une ligne d'achat sans code reste celui de 85-7a, jugé par
    `service_documents_codes` en `Servi` seulement (AC-2) : en `ServiAuTauxNet` il ne s'applique pas.
18. **AC-18 — Ligne de TVA seule** (TVA d'importation, `declared_base_amount`, Epic 85-7a) : à une date au taux net,
    elle s'écrit comme une **charge** sans code, sur le compte de charge de la ligne (obligatoire, de type charge,
    imputable : 85-7a AC-9), pour le montant de TVA payé (`line_total`, qui est son brut pour la fonction des totaux de
    85-7a : AC-16 la couvre) ; elle n'exige **aucun** code, et un code d'impôt préalable posé sur elle est refusé comme
    à l'AC-17 (rang 4), les refus de genre de 85-7a (`SUPPLIER_LINE_VAT_CODE_KIND`) restant ceux de l'Epic 85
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
    de `journal_entries.rs` hors de la liste fait elle aussi rougir le test (lecture du source : toute `fn` publique ou
    `pub(crate)` dont le nom commence par `create` ou `reverse` ; `update` et `delete_*`, qui modifient ou suppriment une
    écriture existante sous le gel de l'écriture, sont **hors liste, par écrit** dans le test) ; les modules
    `#[cfg(test)]` s'écartent par appariement des accolades du `mod` qui suit l'attribut (non « jusqu'à la fin du
    fichier » : `accounts.rs` en porte deux), vérifié par un test du lecteur sur une source synthétique ; chaque fichier et son **nombre** d'appels figurent
    dans une liste **close** en dur, avec sa classe : **« branché »** (respecte la méthode à la date : validation de
    facture, avoir, solde, validation de facture fournisseur), **« sans TVA »** (règlement, paiement : ni code ni ligne
    de TVA, la méthode est sans effet), **« copie »** (contre-passation ou annulation qui recopie les attributs de
    l'écriture annulée, C-4-10 de l'Epic 81) ou **« écriture hors document »** (saisie, assistant, rapprochement,
    imports de prestataires, réévaluation, recodage, ouverture, données de démonstration : portées par les Epics 81 à
    83 et 86-3, non par 86-4a). Le test
    rougit sur un appel neuf ou un fichier neuf non classé, et sur un nombre d'appels qui change.
20. **AC-20 — Le gel tient.** Toutes les écritures passent par `create_in_tx` (gels des Epics 84 et 88 :
    `409 VAT_PERIOD_FILED` sur une ligne codée datée d'une période déposée) ; aucun chemin neuf ne les contourne.
    Testé (test 24) : une facture, un avoir et un solde de la branche au taux net datés d'une période déposée sont
    refusés `409 VAT_PERIOD_FILED`, rien d'écrit, aucun numéro consommé.
21. **AC-21 — Les documents déjà validés ne changent pas.** Une facture, un avoir, un solde ou une facture
    fournisseur validé avant le déploiement (écriture sans code, avec ligne de TVA, branche `VAT_DOCUMENT_NOT_CODED`)
    n'est ni relu ni réécrit ; la concordance (86-5a1) et le recodage (82-3) les montrent. Aucune migration, aucune
    donnée écrite.
22. **AC-22 — Forme de la vente exposée** (ancien AC-22 (c), part serveur ; C-4-13). La réponse de la fiche d'une
    facture validée gagne le champ `saleForm` (`"net_rate"` ou `"separate_vat"`, lu sur l'écriture de la vente selon
    la règle de l'AC-13, la même fonction de lecture que l'avoir et le solde — aucune seconde règle) et le drapeau
    `saleHasActivityCode` (au moins une ligne de base de l'écriture de la vente porte un code d'activité, 86-1a) ;
    mêmes valeurs que `details.saleForm` de `sale_method_differs`. Absents d'un brouillon. Lus de la société de la
    facture. Le dialogue du solde qui s'en sert est à 86-4b (AC-3).
23. **AC-23 — Contrat et documentation.** `docs/api-external.md` : dans les sections des factures (validation), des
    avoirs, du solde du reste et du cycle d'une facture fournisseur, un paragraphe « TDFN et taux forfaitaire »
    (écriture, refus et avertissements, parité des totaux), marqué ⚠️ changement de contrat ; la liste des refus et
    avertissements gagne l'extension de `VAT_CODE_REQUIRED`, les deux raisons neuves de `VAT_DOCUMENT_NOT_CODED` **et le
    retrait des raisons `net_tax_rate` et `flat_rate`** que l'Epic 85 y documente (TDFN et taux forfaitaire en
    convenu sont servis ; en reçu la raison est `received`, AC-2)
    (avec leurs `details`) ; la réponse de la fiche d'une facture, les champs `saleForm` et `saleHasActivityCode`. Gardes de
    `crates/kesh-api/tests/textes_coherents.rs` vertes.
24. **AC-24 — i18n serveur** (ancien AC-24, part serveur). Messages serveur des deux raisons neuves de
    `VAT_DOCUMENT_NOT_CODED` (au bloc de l'Epic 85, **dans la forme que 85-4a AC-16 fixe**, lue à l'étape 0 : une clé par
    raison si le message dépend de la raison ; aucune clé si le texte est celui de l'écran seul, 86-4b AC-5) et message
    du refus `VAT_CODE_REQUIRED` étendu s'il change (un taux cité dans un message passe par la fonction de formatage par
    locale de 85-4a, C-4a-23), quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), bloc propre à la story
    (86-4a) ; `sitesTotal` de `i18n-keys.test.ts` **recompté** depuis la source s'il bouge ; `npm run
    lint-i18n-ownership` vert. Les clés de l'avis et du dialogue de solde sont à 86-4b (AC-5).
25. **AC-25 — RBAC et multi-société** (ancien AC-26). Aucune route neuve ; les routes existantes gardent leurs rangs
    (valider : Comptable et Administrateur, clé `read-write`) ; le statut TVA, les codes, les équivalences et les taux
    nets lus le sont **de la société du document** (test à deux sociétés : B en TDFN, A en effective, la facture de A
    s'écrit en effective).

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle)** : la branche a repris les têtes de l'Epic 84 et de l'Epic 85 (C-0-1) ; lire ce
  qu'ont livré 85-1, 85-2, 85-3, 85-4a, 85-5, 85-6, 85-7a et les sœurs 86-1a, 86-1b, 86-3 (Dépendances) ;
  citer au Change Log les lignes lues : générateurs codés de l'Epic 85 (noms, signatures), `pied`, `Pied`, `par_code`
  et la règle de la pièce, branche `VAT_DOCUMENT_NOT_CODED` (ses `details.reason`), `sale_vat_lines` et son refus
  `SALE_VAT_NOT_FOUND` (85-1), forme v1 et v2 de `write_off_vat`, fonction des totaux d'une ligne fournisseur (85-7a),
  `service_documents_codes` et ses variantes (85-4a AC-8), `repartir_au_plus_fort_reste` (85-3 AC-4),
  `sale_entry_lines` et `ecriture_de_vente_codee` (85-5), la fonction de décision de 85-5 AC-1, prédicat
  `impot_au_decompte` de 86-3 (C-3-23), avertissements de taux net rendus par `create_in_tx` (86-3 :
  `lire_taux_nets_in_tx`, `avertissements_taux_net_des_lignes`, appelées par `controler_tva_in_tx`), extension de
  `proposer_code` au rang article (85-4a C-4a-9). **Si l'Epic 85 traite déjà la TDFN** (C-0-3), réduire la story à ce qu'il laisse et
  l'écrire au Change Log, AC par AC. Aucune migration : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`
  sans objet.
- [ ] **T1 — kesh-core, tests d'abord** (AC-1, AC-5, AC-6, AC-9)
  - [ ] `VatMethod::impot_au_decompte` **réemployé** (posé par 86-3, C-3-23 ; posé ici seulement s'il manque) ;
    convertir les deux `matches!` restants (`vat_lines.rs:556`, `vat_recoding.rs:186`).
  - [ ] `service_documents_codes` : variante `ServiAuTauxNet`, TDFN et forfait en reçu → `NonServi(Received { au_taux_net:
    true })`, `NonServi(NetTaxRate|FlatRate)` retirées, `est_assujetti_en_methode_effective()` gardé exact (C-4a-7) ; chaque site de 85-4a, 85-5, 85-7a recompile sur un `match` exhaustif
    (AC-2, C-4a-1).
  - [ ] `ventiler_tva_comprise` (AC-5 : TVA du code lue au `Pied`, répartie entre ses comptes par
    `repartir_au_plus_fort_reste` de 85-3 — **aucune fonction de répartition écrite ici**, AC-14 la réemploie).
  - [ ] `proposer_code` : rang « article » traduit par l'équivalence (C-4-12, C-4a-2 : change 85-4a C-4a-9 ; réemployé
    si l'Epic 85 l'a fait), `EntreeProposition` : équivalences de l'article.
- [ ] **T2 — kesh-db, tests d'abord** (AC-2 à AC-4, AC-7, AC-8, AC-11 à AC-18, AC-20, AC-21 ; **nextest complète
  obligatoire**, exception `kesh-db` du `CLAUDE.md`)
  - [ ] Un paramètre de méthode d'écriture (enum `EcritureTva { Effective, AuTauxNet }`, nom à aligner sur l'Epic 85)
    passé aux générateurs **codés** de l'Epic 85 — facture (successeur de `generate_invoice_journal_lines_rounded`,
    `invoices.rs:2077`), avoir (successeur de `generate_credit_note_journal_lines`, `credit_notes.rs:274`), solde
    (successeur de `write_off_journal_lines`, `invoice_settlements.rs:396`), achat (successeur de
    `generate_purchase_journal_lines`, `supplier_invoices.rs:147`) ; **aucun cinquième générateur** : la branche
    retire les lignes `tax`, ajoute la TVA légale aux bases (AC-5) et retire les rôles désignés de TVA.
  - [ ] La fonction de décision de l'avoir et du solde de 85-5 AC-1 gagne son **étape 0** (forme de la vente, cas (a),
    (b), (c) ; AC-13, C-4a-6) ; la forme se lit par `sale_entry_lines` (85-5), jamais par une seconde lecture.
  - [ ] La décision de branche (AC-2) lue **une fois** par écriture, dans la transaction, par `status_at_on`, là où
    l'Epic 85 lit déjà le statut pour sa branche `VAT_DOCUMENT_NOT_CODED` (aucune lecture ni verrou neuf).
  - [ ] `VAT_CODE_REQUIRED` étendu aux ventes au taux net (AC-8) ; avoir et solde : forme de la vente lue une fois sur
    son écriture (AC-13, cas (a) à (c)), `expected` vide pour 85-1, recoupement au taux net (AC-12 (ii)), branche de l'Epic 85 et `VAT_DOCUMENT_NOT_CODED` `sale_method_differs` (AC-12, AC-13, AC-15), nature
    de charge (AC-14) ; avertissements de taux net relus de l'écriture (AC-11, facture, avoir et solde).
  - [ ] Test de garde `tests/ecritures_de_documents_closes.rs` (AC-19).
- [ ] **T3 — kesh-api** (AC-10, AC-11, AC-13 à AC-15, AC-22 à AC-25) : avertissements (`line` = position dans le document, solde compris : C-4a-9, C-0-25) dans les réponses de validation,
  d'avoir et de solde (enveloppe de l'Epic 85) ; détails d'audit ; champs `saleForm` et `saleHasActivityCode` de la
  fiche de facture (AC-22) ; `errors.rs` (message du refus étendu) ; messages serveur des raisons neuves (AC-24) ;
  `docs/api-external.md` ; tests d'intégration et PDF.
- [ ] **T4 — Gates** au dernier commit de code (Gates).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

*(Numéros d'origine de 86-4 gardés : les mutations s'y réfèrent.)*

**kesh-core** (unitaires) :
1. `impot_au_decompte_par_methode` : `Effective` faux, `NetTaxRate` et `FlatRate` vrais (test de 86-3 ; ici seulement
   s'il n'existe pas) ; **`service_documents_codes_par_statut`** (tableau statut × méthode × mode, extension du test
   de 85-4a) : TDFN et forfait convenus → `ServiAuTauxNet` ; TDFN et forfait **en reçu** → `NonServi(Received {
   au_taux_net: true })`, `code()` = `"received"` ; effective en reçu → `NonServi(Received { au_taux_net: false })` ;
   effective convenue → `Servi` ; non assujetti → `NonAssujetti` ; plus aucune valeur `NetTaxRate`/`FlatRate` de
   `RaisonNonServi` ; pour chaque ligne, `est_servi()` et **`est_assujetti_en_methode_effective()`** (vrai pour `Servi`
   et l'effective en reçu seulement ; faux pour `ServiAuTauxNet`, TDFN ou forfait en reçu, non assujetti — C-4a-7).
2. `tva_comprise_per_line_egale_le_brut` : trois lignes, deux codes, deux comptes, taux 8.1 et 2.6 ; montants par clé
   = HT + Σ TVA arrondie par ligne ; Σ = `invoice_total_ttc` (`vat.rs:106`) = `Pied.brut`.
3. `tva_comprise_per_rate_plus_grand_reste` : **deux codes au même taux**, l'un sur trois comptes dont les parts HT
   tombent sur des demi-centimes ; TVA de chaque code = `CodePied.tva` du pied (jamais recalculée) ; Σ des comptes d'un
   code = HT + TVA du code ; départage par compte croissant ; Σ total = `Pied.brut`.
4. `tva_comprise_code_sans_categorie` : TVA nulle, base = HT.
5. `repartition_du_solde_au_prorata` : 10.00 sur trois codes (1/3 chacun) → 3.34, 3.33, 3.33 ; Σ = montant ; appelle
   `repartir_au_plus_fort_reste` de 85-3 (un seul corps : le test de 86-4a vérifie les parts exactes fournies et
   le départage par clé croissante, non la fonction elle-même, testée par 85-3).
6. `proposition_article_traduite_par_equivalence` (si T1 l'étend) : article `TVA` (effective) à une date TDFN →
   code d'activité équivalent, source `Article` ; **article au code de vente *réduit* : l'équivalent réduit, non le
   défaut du compte au taux normal** (le cas que C-4a-9 de l'Epic 85 sautait) ; sans équivalent valide → rang sauté,
   défaut du compte ; code saisi : rendu tel quel ; société non assujettie : aucun équivalent ; année effective : code
   valide rendu tel quel (la mutation M1 de 85-4a — ignorer le code de l'article — rougit toujours ; son test d'AC-17
   « article non valide → sauté » est adapté au seul cas sans équivalent valide, C-4a-24 de 85-4a).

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
13. `facture_tdfn_recu_garde_la_branche_85` : année TDFN (et forfait) en reçu → écriture de l'Epic 85
    (`VAT_DOCUMENT_NOT_CODED`, `details.reason = "received"`, C-4a-1).
14. `facture_tdfn_taux_net_manquant_averti` : pas de `vat_net_rates` → validée, avertissement `VAT_NET_RATE_MISSING`,
    rendu dans la réponse et dans l'audit `invoice.validated` ; **avoir et solde de la branche au taux net** (cas (a)) :
    le même avertissement dans leur `warnings` et leur `vatWarnings` ; aucun `VAT_AMOUNT_DEVIATION` ni
    `VAT_RATE_MISSING_AT_DATE` sur l'avoir et le solde (85-5 C-5-8) ; **rang de ligne** (AC-11, C-4a-8, C-4a-9) : facture de
    trois lignes sur un même compte, la **première** au code B sans taux net, les deux autres au code A d'identifiant
    inférieur → `line = 1` (position de facture ; le rang d'écriture de la base B est 3 : créance, base A, base B) ;
    une ligne au code A (position 1) puis deux au code B sans taux net (positions 2 et 3) → `line = 2` (la première
    ligne **du code**, non la première du document) ; une ligne non chiffrée (`line_total = 0`) au code B en position 1,
    la ligne chiffrée au code B en position 2 → `line = 2` ; avoir : `line` = position de la ligne d'avoir ; solde :
    `line` = position de la première ligne chiffrée de la **facture soldée** portant le code du groupe (cas à deux
    lignes, code A puis code B → `line = 2`), `group` présent ; dans aucune réponse ni aucun `vatWarnings` un champ
    `documentLine` (C-0-25).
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
22. `multi_societe_methode_de_la_societe_du_document` (AC-25).
23. `documents_valides_avant_inchanges` : écriture d'une facture validée par la branche 85 avant le passage, relue
    identique après une nouvelle validation d'une autre facture.
24. `documents_tdfn_periode_deposee_refuses` (AC-20) : un décompte déposé couvrant la date ; la validation d'une
    facture, un avoir et un solde (escompte) de la branche au taux net datés de la période → `409 VAT_PERIOD_FILED`,
    rien d'écrit, aucun numéro consommé ; contre-épreuve : le même avoir, daté d'une période non déposée, passe.
25. `avoir_cas_c_ecrit_pour_chaque_sortie` (AC-13, point d'insertion) : vente au taux net à code d'activité, avoir daté
    (i) d'une année effective, (ii) d'une date **non assujettie**, (iii) d'une année en **reçu** : les trois écrivent
    le miroir sans code, sans ligne de TVA, sans `409` et avec `sale_method_differs` ; contre-épreuve : sans l'étape 0,
    (ii) et (iii) retombent dans le repli de 85-5 qui débite une TVA jamais créditée.

**kesh-api, intégration** (`tests/documents_tdfn_e2e.rs`) : réponses HTTP de validation, avoir, solde, facture
fournisseur en TDFN (codes, avertissements, forme) ; fiche d'une facture validée : `saleForm` et `saleHasActivityCode`
(vente au taux net à code d'activité, vente d'exportations seules, vente à TVA séparée ; brouillon : champs absents,
AC-22) ; PDF d'une facture TDFN (`invoice_pdf_e2e.rs` en patron) : le texte du PDF aplati contient le taux légal
(sous la forme que 85-6 fixe : « 8,1 % » en français, C-0-21 ; jamais un littéral propre à cette fiche), ne contient ni « TDFN » ni « taux net » ; audit (détails des avertissements) ; clé `read-write` admise,
Consultation `403` (inchangé).

**Garde** `tests/ecritures_de_documents_closes.rs` (AC-19).

*(Vitest et E2E Playwright : 86-4b.)*

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

*(Numéros d'origine de 86-4 gardés ; toutes les mutations **serveur** de 86-4 sont ici ; 86-4b prescrit ses propres
mutations d'écran, M1 à M6, numérotées à part.)*

1. Laisser la ligne de TVA due en TDFN → tests 7, 15.
2. Bases écrites au HT au lieu du TVA comprise → tests 7, 8 (l'écriture serait déséquilibrée : `create_in_tx` refuse,
   ou la parité rougit).
3. `per_rate` réparti sans plus fort reste (arrondi de chaque clé) → test 3.
4. Prédicat limité à `NetTaxRate` → test 12.
5. Prendre la branche au taux net en reçu → test 13.
6. Ne pas étendre `VAT_CODE_REQUIRED` → test 10.
7. Solde : garder la correction de TVA → test 18.
8. Achat : charge à la base seule (TVA facturée oubliée) → test 19 (parité du créancier).
9. Achat : exiger le compte d'impôt préalable désigné → test 19 (sans compte désigné, validation réussie).
10. Décider la branche de l'avoir sur sa seule date, sans lire la forme de la vente → test 17 (compte de TVA non soldé).
11. Ajouter un `create_in_tx` dans n'importe quel fichier de `crates/*/src/` sans le classer → garde de l'AC-19.
12. Passer à 85-1 l'`expected` calculé au taux légal pour une vente au taux net → test 16.
13. Charge fournisseur = brut + TVA d'une pièce TTC (double compte) → test 19.
14. Répartir la TVA d'un taux entre les clés sans passer par `CodePied.tva` → test 3.
15. Refuser un solde dont la nature est un compte de charge → test 18.
16. Garder le recoupement HT par compte de 85-5 dans la branche au taux net → tests 15, 16.
17. Lire la forme de la vente au seul code d'activité (et non « codée sans ligne `tax` ») → test 17 (a').
18. Cas (c) d'un solde écrit par la ventilation par taux de 85-5 → test 18 (`solde_vente_de_forme_differente`).
19. Écrire la condition « année au taux net » à la main (`Assujetti` + `impot_au_decompte` + `Agreed`) hors de
    `service_documents_codes` → le test de 85-4a (aucun `Agreed` de production hors de la fonction) et le test 1.
20. Ne pas ajouter l'étape 0 à la décision de 85-5 (cas (c) laissé aux étapes 2 à 4) → test 25.
21. Écrire une seconde fonction de répartition au plus fort reste (ou arrondir chaque clé) → test 3 et test 5.
22. Valider hors du gel (écriture d'avoir au taux net sans `create_in_tx`) → test 24.
23. `est_assujetti_en_methode_effective()` vrai pour une date TDFN ou forfait en reçu (raison sans la forme de la
    méthode) → test 1.
24. Rendre le `line` d'un avertissement de taux net au rang d'écriture (sans la conversion de 85-4a AC-6), le retirer
    au solde, ou, pour le solde, le prendre sur autre chose que la première ligne chiffrée du code de la facture soldée
    → test 14.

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
- *(L'état du code de l'écran — `vat-settings.api.ts`, formulaires, E2E voisins — est à 86-4b.)*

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
sur la branche d'aujourd'hui (tête `e3ee34795`), hors commentaires et hors modules `#[cfg(test)]` (validation P2 de
86-4 : le relevé de la P1 ne cherchait que `journal_entries::create`, omettait quatre sites et deux fonctions, et
classait deux fichiers sans appel). Le test de garde (AC-19) fige **fichier et nombre d'appels** ; l'Epic 85 en ajoute
ou en déplace (étape 0, recompte).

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

**Dix modules métier** au décompte du `CLAUDE.md` (« modules métier de premier niveau », comme les crates ; décision de
l'orchestrateur, C-0-17 et C-4a-3), pour un seuil de cinq : `kesh-core/accounting` (prédicat, pied, proposition),
`kesh-db` dépôts des **factures**, des **avoirs**, des **soldes** (`invoice_settlements` et `_write`) et des **factures
fournisseur**, `kesh-api` routes des factures, des avoirs et des factures fournisseur (réponses, fiche de facture),
catalogues i18n (messages serveur), `docs/` (`api-external.md`) ; plus un fichier de test de garde neuf. Le décompte par
crate (cinq : `kesh-core`, `kesh-db`, `kesh-api`, i18n, `docs/`) que la fiche d'avant le découpage retenait ne tenait pas
la règle. **Motif de la dérogation : l'arbitrage C-0-15 et la borne de dix stories** (86-4 est déjà découpée en 86-4a et
86-4b par C-0-17 ; un second découpage porterait l'epic à onze stories, que le kickoff interdit ; C-0-18 : fin de la
cascade, aucune story ne sort plus) — et le fait que ce qui s'étale sur ces modules est **un seul geste répété** : un
paramètre de méthode (`EcritureTva`) passé aux quatre générateurs codés de l'Epic 85, une règle de forme lue une fois
sur l'écriture de la vente. `kesh-qrbill` n'est pas modifié (AC-10 se teste sur le PDF livré par 85-6) ; s'il devait
l'être à l'étape 0, il s'ajouterait à ce décompte, à déclarer à l'orchestrateur. Deux contreparties, qui font partie
de la story :

1. **Développement en deux temps ordonnés**, chacun avec son commit et **sa revue de code complète** (C-0-18) :
   **temps 1 — ventes** : `kesh-core` (T1 : AC-1, AC-5, AC-6, AC-9, `service_documents_codes`) puis les dépôts de la
   facture, de l'avoir et du solde (T2 : AC-2 à AC-4, AC-7 à AC-9, AC-11 (relecture, rang de ligne, audit) à AC-15,
   AC-20, AC-21 ; tests 1 à 18, 22 à 25 pour les
   ventes ; mutations 1 à 7, 10, 12, 14 à 24) ; **temps 2 — achat et API** : le dépôt de la facture fournisseur
   (AC-16 à AC-18, tests 19 à 21, mutations 8, 9, 13), la garde AC-19 (qui ne se ferme qu'une fois tous les appelants
   branchés ; mutation 11), puis `kesh-api`, i18n et `docs/` (T3 : AC-10, AC-11 côté réponses, AC-22 à AC-25 ; test 22 complété pour
   l'achat). Le temps 2 ne commence qu'après la clôture de la revue du temps 1 ; les gates s'appliquent au dernier
   commit de code de chaque temps (nextest complète dès `crates/kesh-db/`, donc aux deux ; gate frontend et E2E partiel
   au temps 2).
2. **Un défaut recyclé se déclare** : une passe de validation ou de revue qui voit un défaut né d'une remédiation, ou
   revenu sous une autre forme, le déclare au Project Lead ; aucune story ne sort plus de l'epic (C-0-18) — les deux
   temps ci-dessus se séparent alors **strictement**, chacun avec sa revue de code complète, sans autre économie.

### Sécurité

Aucune route ni rôle neuf ; aucun champ neuf en entrée (`saleForm`, `saleHasActivityCode` sont des champs de sortie).
Les lectures (statut, codes, équivalences, taux nets, forme de la vente) sont filtrées par la société du document, dans
la transaction.

### Dépendances (à recontrôler à la validation et à l'étape 0)

**Epic 85** (aucune fiche à la rédaction de 86-4 ; **lu aux fiches 85-1 à 85-7a à la validation P1 de 86-4a**, worktree
`e85-epic`, états du 2026-12-10, à recontrôler à l'étape 0) :

| Story | Ce que 86-4a attend exactement | Si absent à l'étape 0 |
|---|---|---|
| 85-1 | `invoice_settlements::sale_vat_lines(conn, company_id, sale_entry_id, expected, rounding_amount)` et son refus `409 SALE_VAT_NOT_FOUND` (`DbError::SaleVatNotFound`) ; « Facture sans TVA (`expected` vide) : liste vide, aucune lecture » (85-1 AC-1) ; `expected` calculé par l'appelant (85-1 AC-4) — **86-4a passe un `expected` vide pour une vente au taux net** (AC-12 (i)) ; recoupement du miroir de 85-5 AC-3 remplacé au taux net (AC-12 (ii)) | `expected` est déjà un paramètre de l'appelant (fiche 85-1) : rien à demander à 85-1 ; si le développement l'a déplacé dans la fonction, 86-4a le remet à l'appelant (test 16) |
| 85-2 | colonnes `invoice_lines.vat_code_id`, `price_type`, `credit_note_lines.vat_code_id`, `invoices.vat_rounding`, `credit_notes.vat_rounding`, `supplier_invoice_lines.vat_code_id`, `vat_amount`, `declared_base_amount`, `supplier_invoices.prices_include_vat`, `products.vat_code_id` | bloquant : 86-4a ne se développe pas |
| 85-3 | `pied(lignes, regle, arrondi) -> Pied` (`pied.rs`, nom définitif à sa fiche) : `Pied.brut`, `par_taux[].par_code[]` (`CodePied.tva`, répartition entre codes d'un taux au **plus fort reste**, AC-4), règles `per_line` / `per_rate` ; **`repartir_au_plus_fort_reste(total, parts_exactes)`**, générique en sa clé, que 85-3 nomme « demande de 86-4a, AC-5 » ; `footer` n'est que la forme de lecture de l'API | bloquant (AC-5 lit le pied et appelle la répartition ; AC-14 l'appelle) |
| 85-4a | **`service_documents_codes(statut) -> ServiceDocumentsCodes`** (AC-8, C-4a-20 : `NonAssujetti`, `Servi`, `NonServi(RaisonNonServi)`), seule écriture de la condition « année servie », que 85-4a, 85-5 et 85-7a appellent (« 86-4a retire `NetTaxRate` et `FlatRate` de `NonServi` ») ; générateur codé de la facture (une base par (compte, code), une TVA par code, `vat_group`), ordre de proposition, refus `VAT_CODE_REQUIRED` (`Servi`), branche `VAT_DOCUMENT_NOT_CODED` (`details.reason` : `net_tax_rate`, `flat_rate`, `received`), `vat_rate` recalculé depuis le code (AC-5) ; l'ancien générateur est **gardé** pour les années non servies ; **rang « article » filtré sans équivalence (C-4a-9)** | 86-4a ajoute la variante `ServiAuTauxNet` à la fonction (AC-2, C-4a-1), garde `est_assujetti_en_methode_effective()` (C-4a-26 de 85-4a) exact par la forme portée par `Received` (C-4a-7), et branche le générateur codé par paramètre ; l'ancien reste pour le reçu ; AC-9 **change** C-4a-9 (C-4a-2) : à transmettre à l'Epic 85 ; si l'Epic 85 a déjà étendu l'équivalence à l'article, 86-4a la réemploie |
| 85-5 | **fonction unique de décision** d'une diminution (AC-1 : vente non codée, date non assujettie, année non servie, code inutilisable, dans cet ordre) ; **lecteur unique** `invoice_settlements::sale_entry_lines` et prédicat `ecriture_de_vente_codee` (AC-3) ; lignes d'avoir héritant du code, du taux, du type et de la règle d'arrondi (AC-2) ; contre-passation ligne par ligne d'une vente codée, **sans code** pour une vente non codée ou une date non servie (AC-3, AC-4), recoupement (iii) « bases par compte = lignes de la facture » ; `write_off_vat_shares` unique et `write_off_vat` v1 (tableau) et v2 (`{version, shares}`), lecture des deux formes ; **ligne de nature d'un solde sans code** (C-5-1, le rang 8 refuse un code de vente au débit d'une charge) ; avertissements de document dans `warnings` et `vatWarnings` (AC-1), base × taux non repris (C-5-8) | 86-4a ajoute son **étape 0** à la fonction de décision (AC-13, C-4a-6), remplace le recoupement (iii) par celui de l'AC-12 (ii) dans la branche au taux net, lit la forme par `sale_entry_lines`, et ajoute son paramètre aux générateurs livrés ; AC-14 code la ligne de nature **seulement** sur un compte de produit (C-4-11) |
| 85-6 | PDF : pied par taux, mentions lues au genre et au chiffre du code | AC-10 se teste sur le PDF livré |
| 85-7a | générateur codé de l'achat ; fonction des totaux `purchase_invoice_totals(prices_include_vat, lignes) -> Totaux { lignes: [(net, tva, brut)], … }` (convention `pricesIncludeVat`, `vat_amount` saisi ou attendu ; formes ordinaire, de TVA seule, d'acquisition) ; ligne de TVA seule (AC-9 : compte de charge obligatoire) ; scission non déductible ; `VAT_CODE_REQUIRED` en année servie ; années non servies : écriture d'avant (AC-10) | AC-16 à AC-18 se branchent sur ses calculs (charge = brut), sans second calcul de la TVA d'une ligne ; son AC-10 se lit par `service_documents_codes` (variante `ServiAuTauxNet`) |

*(85-4b et 85-7b — sélecteur, formulaires — sont des attentes de 86-4b.)*

**Sœurs de l'Epic 86** (aucune n'existait à la rédaction de 86-4) :

- **86-1a** : `vat_codes.activity_id` lu dans `CodeLu` (ou équivalent) ; codes d'activité valides pour
  `net_tax_rate`/`flat_rate`, catégorie obligatoire, juridiction `CH` ; `vat_net_rates` et leur lecture par
  (activité, année) ; prédicat de méthode s'il en pose un (AC-1). Bloquant.
- **86-1b** : codes d'activité et **équivalences proposés** puis confirmés (C-0-9), que la proposition de l'AC-9
  traduit. Bloquant pour l'AC-9 (et pour les montages qui posent une année TDFN par l'API).
- **86-3** : le prédicat `VatMethod::impot_au_decompte` (C-3-23, posé par elle, AC-1) ; les avertissements `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH`, calculés **dans**
  `create_in_tx` (86-3 AC-4, AC-5 : `controler_tva_in_tx` appelle `vat_lines::lire_taux_nets_in_tx` puis
  `avertissements_taux_net_des_lignes`) et rendus par `JournalEntryWithLines.vat_warnings` — 86-4a les relit (AC-11),
  sans appel de ces fonctions ; 86-3 n'étend **pas** `proposer_code` (zone de l'Epic 85) : l'extension est à 86-4a
  (AC-9) ; la règle « acquisitions en rôle `base` » (AC-17, 86-3 AC-3.4).
- **86-5a1** : compte les bases TVA comprise des codes d'activité au chiffre 200 et par activité — l'écriture de 86-4a
  est ce qu'il lit ; diminutions au débit (Q-0-2).
- **ex-86-6** (taux forfaitaires, sortie vers l'epic de suite, C-0-18 à C-0-20) : codes valides au taux forfaitaire ;
  aucune attente — l'écriture des documents reste générique (le taux forfaitaire suit la même branche, test 12,
  montage `flat_rate`), le formulaire garde `method_not_served`.
- **86-4b** : dépend de 86-4a (champs `saleForm`/`saleHasActivityCode`, avertissements dont `line` est la position dans le document, solde compris — AC-11, C-4a-9, C-0-25 —, proposition AC-9) ; 86-4a
  n'attend rien d'elle.
- **86-2, 86-5b, 86-9** : aucune attente. **Ex-86-7** (epic « Comptabiliser et payer », C-0-16) et **ex-86-8**
  (transitions de méthode, Epic 87, C-0-17) : aucune attente.

**Autres epics** : **Epic 88, story 8.3** (prix TTC) — la branche `gross` de l'AC-5 reprend le brut qu'elle calcule ;
**Epic 87** (reçu) — reprend la branche reçu, TDFN comprise (C-0-11) ; **epic « Comptabiliser et payer »** — sans
effet ici.

### Project Structure Notes

- Aucune migration, aucune table, aucune colonne ; aucune route.
- Fichiers touchés : `crates/kesh-core/src/accounting/{vat_codes,vat,vat_lines,vat_recoding}.rs` ;
  `crates/kesh-db/src/repositories/{invoices,credit_notes,invoice_settlements,invoice_settlements_write,supplier_invoices}.rs`,
  `crates/kesh-db/tests/ecritures_de_documents_closes.rs` (neuf) ; `crates/kesh-api/src/errors.rs`, routes des
  factures, avoirs, soldes, factures fournisseur (réponses ; fiche de facture : `saleForm`, `saleHasActivityCode`),
  `crates/kesh-api/tests/documents_tdfn_e2e.rs` (neuf) ; `crates/kesh-i18n/locales/*/messages.ftl` (messages
  serveur) ; `docs/api-external.md`.
- Fichiers communs du kickoff : dépôts des documents (**85**, 87), catalogues i18n et `sitesTotal`,
  `docs/api-external.md`.

### Gates (pour le développement, au dernier commit de code)

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, **nextest complète** (story
qui touche `crates/kesh-db/` : sans ciblage), gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`,
`build` : les catalogues changent), **E2E partiel** des specs que l'écriture serveur touche, en non-régression :
`invoices.spec.ts`, `credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`, specs
fournisseur de l'Epic 85. Les specs neuves (`invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts`) sont à 86-4b.
`scripts/gate-ci.sh` et l'E2E complet : fin d'epic. Ne déclarer que ce qui a tourné.

### References

- Conception (hors dépôt) § 0 (principe 4), § 1.3, § 1.4, § 1.6, § 3.1, § 4, § 12 TVA-5 et TVA-6 ; `droit-tva.md`
  § 1, 1.2, § 11.5.
- `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` (noms partagés, contrat, dépendances) ;
  `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` (C-0-3, C-0-11, C-0-15, C-0-17, Q-0-1, Q-0-2).
- Fiche d'origine : `_bmad-output/implementation-artifacts/86-4-documents-tdfn.md` (statut `split`, historique des
  passes) ; fiche sœur `86-4b-documents-tdfn-ecran.md`.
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
- Les raisons `net_tax_rate` et `flat_rate` de l'avertissement `VAT_DOCUMENT_NOT_CODED` (Epic 85) ne sont plus rendues :
  une année en TDFN ou au taux forfaitaire, en contre-prestations convenues, est servie ; en contre-prestations reçues
  la raison est `received`.

*(Les notes de l'écran — avis, dialogue de solde — sont à 86-4b.)*

## Choix autonomes et questions produit

*(Numéros d'origine de 86-4. Ici : C-4-1 à C-4-8, C-4-10 (mis à jour), C-4-11, C-4-12, C-4-13 (commun, part serveur) ; C-4a-1 à C-4a-6 (validation P1 de 86-4a), C-4a-7 et C-4a-8 (validation P2), C-4a-9 (validation P3, révisé P4) ;
Q-4-1 à Q-4-5. C-4-9 est à 86-4b ; C-4-10 et C-4-13 figurent dans les deux fiches.)*

### Choix

- **C-4-1** — **Un paramètre, pas un générateur de plus** : la branche au taux net est un paramètre des générateurs
  codés de l'Epic 85 (AC-3, T2). Alternatives : quatre générateurs TDFN (doublons, dérive certaine) ; un
  post-traitement qui retire les lignes `tax` d'une écriture générée (fragile : rôles désignés, ordre des lignes).
  Réversible : oui.
- **C-4-2** — **Arrondi de la base TVA comprise** : `per_line` = arrondi par ligne (comme le PDF, consigne de la
  story) ; `per_rate` = TVA du code lue au pied (répartie entre codes par 85-3), puis entre comptes au plus fort reste. Motif : Σ des bases = brut du pied, sans
  quoi la créance et les produits divergeraient d'un centime. Alternative : toujours par ligne (faux pour les pièces
  `per_rate` de l'Epic 85). Réversible : oui (calcul, sans donnée).
- **C-4-3** — **Prédicat unique `VatMethod::impot_au_decompte`** (AC-1), les deux `matches!` existants y passent.
  Alternative : un troisième `matches!`. *(Annoté à la validation P1 : 86-3 le pose la première, C-3-23 ; 86-4a le
  réemploie.)*
- **C-4-4** — **`VAT_CODE_REQUIRED` étendu aux ventes au taux net, pas aux achats** : une vente sans code ne compte
  à aucune activité (certitude) ; un achat n'a rien à compter en TDFN. Réemploi du refus de l'Epic 85 plutôt qu'un code
  neuf.
- **C-4-5** — **Branche décidée par la méthode et le mode à la date du document** (AC-2), reçu exclu jusqu'à
  l'Epic 87 (C-0-11).
- **C-4-6** — **Avoir ou solde dont la vente n'est pas de la même forme que sa date : une contre-passation sans code
  qui suit la forme de la vente, et un avertissement, pas de traduction** (AC-13, AC-15). La forme de la vente (au taux net ou à TVA séparée) se lit sur
  son écriture (codée sans ligne `tax`, validation P2 de 86-4 : une lecture au seul code d'activité classait à tort une
  facture TDFN d'exportations seules) ; la branche au taux net exige que la date **et** la vente le soient ; le cas
  d'une vente au taux net à code d'activité contre-passée hors du taux net, que l'Epic 85 ne sait pas écrire, est
  écrit par 86-4a (AC-13 (c), AC-15). Motif : une traduction par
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
- **C-4-10** — **Règle de splitting** (mise à jour au découpage, C-0-17). *Texte d'origine* : dérogation, motif
  **C-0-15** du registre (borne de dix stories) ; deux contreparties : développement en deux temps ordonnés (serveur,
  puis écran, E2E et manuel), chacun avec son commit et sa revue ; découpage rétabli si un défaut recyclé apparaît.
  *Après le découpage* : la contrepartie (2) a joué (validation P2), 86-4 est devenue 86-4a et 86-4b ; 86-4a touche
  cinq modules (Dev Notes, « Règle de splitting — décompte après le découpage ») : la dérogation est levée ici.
  *(Annoté à la validation P1 de 86-4a : ce décompte par crate est **rectifié** — dix modules métier, dérogation
  rétablie, motif C-0-15 ; C-4a-3.)*
- **C-4-11** — **Solde dont la nature est un compte de charge, en TDFN** : la ligne de nature s'écrit sans code, le solde
  n'est pas refusé, `VAT_DOCUMENT_NOT_CODED` raison `expense_nature_account`. Motif : le rang 8 (`vat_lines.rs:595`)
  refuse un code de vente au débit d'une charge, et 85-5 C-5-1 ne code pas cette ligne pour la même raison (85-5 porte
  la diminution par une ligne de TVA à base déclarée et écarte « coder la ligne de nature seulement quand c'est un
  compte de produit » ; en TDFN il n'y a aucune ligne de TVA qui puisse porter une base déclarée, si bien que coder la
  ligne de nature sur un compte de produit est la seule forme qui compte la diminution — les deux formes, selon le
  plan comptable, sont ici un choix forcé, écrit) ; refuser
  le solde bloquerait un geste courant pour un choix de plan comptable (signaler, jamais bloquer). Coût : la diminution
  n'est pas comptée au décompte (recodage). Réversible : oui.
- **C-4-12** — **Rang « article » de la proposition traduit par l'équivalence** : écrit par 86-4a (AC-9) puisque ni
  85-4a ni 86-3 ne le fait ; zone partagée avec l'Epic 85 (à signaler à son fichier d'epic : même règle pour toutes les
  méthodes, conception § 1.3).
- **C-4-13** — **Forme de la vente exposée à l'écran** (commun : part serveur ici, AC-22 ; usage à 86-4b, AC-3) : la
  réponse de la fiche d'une facture validée gagne `saleForm` (`"net_rate"` | `"separate_vat"`, lu sur l'écriture de
  la vente, AC-13) et `saleHasActivityCode` (booléen), pour que le dialogue de solde dise « sans correction de TVA »
  sans relire l'écriture côté écran ; mêmes valeurs que `details.saleForm` de `sale_method_differs`. Alternative :
  déduire la forme de l'écran depuis la méthode de la date de la facture (fausse pour une facture validée avant
  86-4a). Réversible : oui (champs de sortie, absents d'un brouillon).

- **C-4a-1** *(validation P1)* — **`service_documents_codes` est étendu, la condition n'est pas réécrite** (AC-2). Contexte :
  la fiche d'origine jugeait la branche par `status_at_on` + `impot_au_decompte()` + `Agreed` ; 85-4a AC-8 (C-4a-20)
  écrit cette condition une seule fois, que 85-4a, 85-5 et 85-7a appellent, avec un test de grep (M11), et annonce que
  86-4a en retire `NetTaxRate` et `FlatRate`. Option retenue : variante neuve `ServiAuTauxNet`, `est_servi()` vrai
  pour elle, `match` exhaustifs aux sites de l'Epic 85 ; TDFN ou forfait **en reçu** → `NonServi(Received)` (la raison
  est le mode : la méthode est servie). Alternatives : une seconde condition dans 86-4a (écartée : deux sites à tenir
  égaux, M11 rouge) ; garder `NonServi(NetTaxRate)` pour TDFN + reçu (écartée : « TDFN non servie » serait faux dès
  86-4a). Réversible : oui (calcul pur). Transmission : 85-4a AC-8/AC-9, 85-5 AC-1.3, 85-7a AC-10, 85-4b table des
  raisons (l. 195). *(Complété à la validation P2 : C-4a-7.)*
- **C-4a-2** *(validation P1)* — **Le rang « article » de la proposition est traduit par l'équivalence, pour toutes les
  méthodes** (AC-9, C-4-12). Contexte : 85-4a C-4a-9 le filtre **sans équivalence** (motif : conception § 1.3, « si ce
  défaut… ») ; en TDFN, un article au code de vente réduit tomberait sur le défaut du compte (taux normal), taux légal
  faux sur la facture, sans signe. Option retenue : le rang « article » est traduit comme le rang « compte » (même
  recherche d'équivalence, même filtre de genre). Alternative : garder C-4a-9 et accepter le défaut du compte
  (écartée : faux muet). **Change une règle de l'Epic 85** (85-4a C-4a-9 ; 85-4a C-4a-24 délègue l'extension à 86-4a ;
  test d'AC-17 de 85-4a, 85-4b texte de provenance, conception § 1.3 à relire) : à transmettre ; l'extension « pour
  toutes les méthodes » (et non la seule TDFN que vise C-4a-24) reste à confirmer par le Project Lead. Réversible : oui.
- **C-4a-3** *(validation P1)* — **Dérogation à la règle de splitting rétablie** : dix modules métier, motif C-0-15 ;
  deux temps ordonnés, revue complète de chacun (section *Dérogation à la règle de splitting*). Alternative : un second
  découpage, écarté par la borne de dix stories (C-0-15, C-0-18). Réversible : oui.
- **C-4a-4** *(validation P1)* — **Une seule fonction de répartition : `repartir_au_plus_fort_reste` de 85-3** (AC-5,
  AC-14) ; la fiche d'origine en écrivait une seconde (« plus grand reste », nom que 85-3 écrit « plus fort reste »). Pour le solde, parts exactes `montant ×
  brut_du_code ÷ Σ bruts`, Σ des lignes = montant soldé ; `write_off_vat_shares` de 85-5 n'est pas réemployée : ses
  parts séparent base et TVA et laissent un reliquat à la nature, deux choses qu'il n'y a pas en TDFN. Réversible : oui.
- **C-4a-5** *(validation P1)* — **Avertissements de taux net relayés aussi par l'avoir et le solde du cas (a)** (AC-11) :
  leurs lignes de débit portent le code d'activité, le taux manquant rend le formulaire non calculable ; les avertissements
  base × taux de l'Epic 81 restent non repris pour eux (85-5 C-5-8). Réversible : oui.
- **C-4a-6** *(validation P1)* — **Étape 0 de la décision de 85-5** (AC-13) : la forme de la vente se lit avant les
  quatre étapes de 85-5, par `sale_entry_lines` ; sans cela le cas (c) est inatteignable (étapes 2 et 3 : TVA
  recalculée, jamais créditée) et le cas (b2) rend une raison `origin_not_coded` réservée à la date effective.
  Alternative : un second point de décision dans le dépôt de l'avoir (écartée : deux décisions). Réversible : oui.
- **C-4a-7** *(validation P2)* — **La raison `Received` porte la forme de la méthode ; l'accesseur
  `est_assujetti_en_methode_effective()` reste exact** (AC-2). Contexte : la remédiation P1 (C-4a-1) range TDFN et
  forfait en reçu sous `NonServi(Received)` ; or 85-4a (AC-8, C-4a-26) dérive de ce verdict l'accesseur « assujetti en
  méthode effective », vrai pour `NonServi(Received)`, que lit l'étape 1 de 85-5 (`origin_not_coded`) — vrai à tort
  pour une date TDFN en reçu. Option retenue : `RaisonNonServi::Received { au_taux_net: bool }`, `code()` = `"received"`
  dans les deux cas, accesseur faux pour `au_taux_net: true` et pour `ServiAuTauxNet` ; verdict servi en **variante
  distincte** plutôt que `Servi { au_taux_net }` (que 85-4a suggère) : une variante neuve rougit dans tout `match`
  exhaustif, un champ neuf passe sous `Servi { .. }`. Alternatives : garder `NonServi(NetTaxRate)` pour la TDFN en reçu
  (écartée par C-4a-1) ; une raison `ReceivedNetRate` au code `"received"` (équivalente, deux variantes pour un code).
  Transmission : 85-5 AC-1 étape 1 lit l'accesseur, non `Servi | NonServi(Received)` écrit à la main. Réversible : oui
  (calcul pur, aucune donnée).
- **C-4a-8** *(validation P2)* — **Rang de ligne des avertissements de taux net relayés** (AC-11) : converti par la
  règle de 85-4a AC-6 pour la facture, la même sur les lignes de l'avoir, et, pour le solde (aucune ligne de
  document), sur les lignes de la facture soldée (registre C-0-25 ; la P2 retirait `line` au solde). Contexte : relus de l'écriture, ils portent le rang d'écriture, que l'écran de 86-4b (C-4b-7) ne doit pas
  reconvertir. Alternative : rendre le rang d'écriture et laisser l'écran convertir (écartée : seconde règle côté
  écran, sans les données). Réversible : oui (forme de sortie). *(Complété à la validation P3 : C-4a-9 ; « retiré pour
  le solde » remplacé à la validation P4 par la position de la facture soldée, registre C-0-25.)*
- **C-4a-9** *(validation P3, **révisé à la validation P4** : le registre C-0-25 prime)* — **`line` = position dans le
  document, solde compris, sans champ neuf ; provenance `article` assumée** (AC-11, AC-9). Contexte : la remédiation P2
  (C-4a-8) retirait toute position au solde ; la P3 avait ajouté un champ `documentLine`, que 86-4b a retiré de son côté
  (C-4b-7, P4) et que le registre C-0-25 écarte. Option retenue : `line` porte, pour la facture, l'avoir et le solde, la
  position de la première ligne chiffrée du document dont le code est celui du groupe (règle de 85-4a AC-6) ; pour le
  solde, ce document est la **facture soldée**. Alternatives : un champ `documentLine` à côté de `line` (écartée par
  C-0-25 : deux champs pour une position, et l'enveloppe de 85-4a AC-6 suffit) ; `line` absent au solde (écartée : l'écran
  n'aurait aucune ligne à nommer, et un texte sans ligne serait un second libellé). Provenance : le code d'article traduit
  garde `article`, le code du compte traduit rend `equivalence` (85-4a) — règle pour la lisibilité de l'écran, sans effet
  sur l'écriture. Réversible : oui (forme de sortie).

### Questions produit

- **Q-4-1** — **Ligne de vente sans code en TDFN : refus ou avertissement ?** *Réponse retenue* : refus à la
  validation (AC-8), comme l'Epic 85 en effective (C-0-8 de l'Epic 85) ; brouillon libre. *Certitude* : le décompte
  TDFN compte une base **par code d'activité** lue au grand livre (86-5a1) ; une ligne sans code n'entre dans aucune
  activité, la déclaration serait fausse sans signe visible. La conception (§ 1.3) ne liste pas ce refus : il vient de
  l'Epic 85 et s'étend ; `details` nomme la ligne et, si la société n'a aucune activité, dit d'en créer une. Réversible.
- **Q-4-2** — **Avoir ou solde dont la vente est d'une autre forme que sa date** (art. 41 LTVA ; art. 79, 81 OTVA) :
  *réponse retenue* — l'écriture contre-passe la vente telle qu'elle est écrite (C-4-6), sans code, avec
  avertissement ; la diminution n'est pas comptée au décompte de sa date et se reprend par le recodage ; **à
  confirmer** par le décideur TVA (`droit-tva.md` § 4.2 ne traite pas les diminutions après un changement de méthode).
  *(Le manuel de 86-4b la dit « règle à confirmer ».)*
- **Q-4-3** — **Escompte et perte en TDFN** : *réponse retenue* — au débit du compte de la nature, codés du code
  d'activité de la vente, répartis au prorata TVA comprise, sans TVA séparée (Q-0-2) ; leur report au 235 relève de
  86-5a1.
- **Q-4-4** — **Facture fournisseur : faut-il garder le code d'impôt préalable « pour mémoire » en TDFN ?** *Réponse
  retenue* : non — un code non valide pour la méthode est refusé (rang 4), la ligne reste sans code ou porte un code
  valide (acquisition) ; la TVA facturée reste sur la ligne de document (`vat_amount`).
- **Q-4-5** — **Impôt sur les acquisitions et TVA d'importation en TDFN** : *réponse retenue* — la ligne d'acquisition
  s'écrit en charge, base seule ; la TVA d'importation en charge non codée (« Vorsteuer entfällt ») ; **à confirmer** :
  `droit-tva.md` ne traite ni l'un ni l'autre sous la TDFN (point à ajouter à son § 11). Ce que 86-5a1 compte pour une
  base d'acquisition est à sa fiche ; aucune constante de droit n'est écrite ici.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — **Découpage (C-0-17)** — fiche née du découpage de la story 86-4 (`86-4-documents-tdfn.md`, dont le
  Change Log garde l'historique entier, non réécrit ici). Historique résumé de 86-4 : fiche créée (mode non
  interactif) ; **validation P1** (passe complète) : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW, remédiés ; **validation P2
  ciblée** sur la remédiation de la P1 : 0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW, remédiés, **trois MEDIUM recyclés**
  (nés des remédiations H1 et M4 de la P1) — contrepartie (2) de C-0-15, découpage décidé par l'orchestrateur
  (C-0-17). Cette fiche reçoit la partie serveur : anciens AC-1 à AC-21, AC-22 (c) part serveur, AC-23, AC-24 part
  serveur, AC-26 (table « Correspondance des critères » : 25 AC), tests 1 à 23, intégration `kesh-api` et garde de
  l'AC-19, mutations 1 à 18, inventaire de l'AC-19, choix C-4-1 à C-4-8, C-4-10 à C-4-13 (C-4-10 et C-4-13 communs avec
  86-4b), questions Q-4-1 à Q-4-5. Renvois précisés : 86-1 → 86-1a (activité, `activity_id`, taux nets, prédicat) ou
  86-1b (codes et équivalences proposés) ; 86-7 → ex-86-7 (epic « Comptabiliser et payer ») ; 86-8 → ex-86-8 (Epic 87).
  Section « Dérogation » retirée (cinq modules, C-4-10). Aucune passe de validation propre à 86-4a encore. Statut
  `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, contexte frais) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 8 LOW**, tous
  remédiés. Lu : les fiches 85-1, 85-3, 85-4a, 85-5, 85-6, 85-7a de l'Epic 85 (worktree `e85-epic`, lecture seule), les
  sœurs 86-1a, 86-1b, 86-3, 86-4b, 86-5a1, le code de la branche (lignes citées reprises une à une : `vat_codes.rs:120`,
  `vat_lines.rs:247`/`:556`/`:595`, `vat_recoding.rs:186`, `invoices.rs:2077`/`:2223`/`:2580`/`:2596`,
  `credit_notes.rs:274`/`:396`/`:761-799`, `invoice_settlements_write.rs:618`/`:805`, `supplier_invoices.rs:147`/`:2075`/`:2306`,
  `journal_entries.rs:535`/`:934-948`/`:1093`, `kesh-qrbill/src/pdf.rs:791`) ; l'inventaire de l'AC-19 recompté au code :
  32 sites, tous retrouvés, `accounts.rs:5228` et `:5283` sont sous `#[cfg(test)]`, `retry.rs:148` est un commentaire —
  la remédiation P2 (liste close) est **juste** ; les remédiations P2 de l'AC-12 (recoupement au taux net : signe de
  l'arrondi vérifié sur `generate_invoice_journal_lines_rounded` et `credit_notes.rs:773-792`) et de l'AC-13 (forme lue
  sur l'écriture) sont justes au code, mais le cas (c) n'était pas intégré à l'ordre de décision de 85-5 (M3, recyclé).
  **Remédié** : (H1) AC-2 écrit la condition par `service_documents_codes` de 85-4a (variante `ServiAuTauxNet`, TDFN et
  forfait en reçu → `NonServi(Received)`, `match` exhaustifs, `VAT_CODE_REQUIRED` vente/achat), C-4a-1 ; (M1) AC-5, AC-14,
  test 5 : `repartir_au_plus_fort_reste` de 85-3, aucune fonction de répartition écrite, C-4a-4 ; (M2) AC-9 : l'équivalence
  au rang « article » **change** 85-4a C-4a-9 (« sans équivalence »), forme de l'entrée, test 6 (article réduit), C-4a-2 ;
  (M3) AC-13 : étape 0 de la décision de 85-5, lecture par `sale_entry_lines`, test 25, C-4a-6 ; (M4) section
  « Dérogation à la règle de splitting » rétablie (dix modules métier, motif C-0-15, deux temps), C-4a-3 ; (M5) AC-10 et
  test d'API : plus de littéral « 8.1 », la forme de 85-6 (C-0-21) ; (M6) AC-20 : test 24 et mutation 22. LOW : AC-1
  (prédicat posé par 86-3, C-3-23), AC-11 (relais de taux net par l'avoir et le solde, C-4a-5), AC-6 (catégorie sans
  taux), AC-13 (rôle `tax_deferred`), AC-17/18 (ligne de TVA seule sans code requis), AC-19 (détection, `cfg(test)`,
  `update`/`delete_*` hors liste), AC-21 (« recodage (82-3) », reprise croisée), AC-24 (forme de 85-4a AC-16). Reprises
  croisées de la liste appliquées (86-3 P2 : AC-1 et l. « recodage » ; découpage de 86-4 : décompte par module métier).
  Mutations 19 à 22, tests 24 et 25 ajoutés (relevés en Change Log à la fin du développement). Statut : `drafted`
  (un HIGH et six MEDIUM au-dessus de LOW ; une passe de plus est requise).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `0140eca46`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**, tous remédiés. Relu contre les fiches de l'Epic 85 à
  leur dernier état (worktree `e85-epic`, lecture seule : 85-4a jusqu'à sa P6 — AC-8, AC-9, C-4a-9, C-4a-24, C-4a-26 —,
  85-5 jusqu'à sa P7 — AC-1, C-5-13 —, 85-3 — AC-4, `repartir_au_plus_fort_reste`) et 86-3 (forme de
  `VAT_NET_RATE_MISSING`), 86-4b (AC-4, C-4b-7), 86-5a1. Justes : H1 (sauf ce qui suit), M1 (contrat et départage de
  85-3 conformes), M3 (ordre des étapes de 85-5 AC-1 relu), M4, M5, M6. **Remédié** : (M1, **recyclé** de H1 de la P1)
  TDFN ou forfait en reçu → `NonServi(Received)` rendait vrai l'accesseur `est_assujetti_en_methode_effective()` de
  85-4a (C-4a-26), d'où un `origin_not_coded` à tort à l'étape 1 de 85-5 — la raison porte désormais la forme
  (`Received { au_taux_net }`), accesseur exact, variante distincte motivée contre `Servi { au_taux_net }` (AC-2, T1,
  test 1, mutation 23, Dépendances, C-4a-7) ; (M2, recyclé de L2 de la P1 pour l'avoir et le solde, d'origine pour la
  facture) rang de ligne des avertissements de taux net relayés (AC-11, test 14, mutation 24, C-4a-8). LOW : mention
  « 86-4b n'en reçoit aucune [mutation] » corrigée (reprise 86-4b P1) ; AC-9 `source = "article"` et renvois à 85-4a
  C-4a-24 et au test d'AC-17 (non « test M1 ») ; renvois 86-5a → 86-5a1, 86-6 → ex-86-6 ; listes des deux temps
  (AC-10 compté deux fois, mutation 11 absente) ; `Err` de `repartir_au_plus_fort_reste` → `DbError::Invariant` ;
  AC-16 : le `(net, tva, brut)` est ce que lit 86-4b AC-7. Valeurs grepées dans la fiche après chaque patch
  (`86-5a`, `86-6`, `test M1`, `reçoit aucune`, `NonServi(Received)`, `est_assujetti`). AC-10 renvoie au formateur
  unique du registre (C-0-24 ; AC-24 le citait déjà). Statut : `drafted` (deux MEDIUM
  au-dessus de LOW ; une passe de plus est requise).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `cc6eede52`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, tous remédiés. Relu contre les fiches de l'Epic 85 à leur
  dernier état (85-4a AC-6, AC-8, C-4a-26, Q-4a-p7-1 ; 85-5 AC-1 étapes 1 à 3, reprises déjà faites par 85-5 : l'accesseur
  est lu, aucune variante énumérée), 86-3 (forme des avertissements), 86-4b (AC-4 (i), C-4b-7 : dépendance sur `documentLine`),
  et les reprises croisées visant 86-4a (« Depuis 86-4b P2 » et « P3 »). Justes : M1 de la P2 (accesseur exact, variante
  `ServiAuTauxNet` distincte, `Received { au_taux_net }` ; cohérent avec 85-5 AC-1 étape 3, `raison.code()` = `received`),
  les renvois, le décompte des deux temps (24 mutations, tests 1 à 25 tous attribués), `Err` de la répartition →
  `DbError::Invariant`. **Remédié** : (M1, **recyclé** de la remédiation M2 de la P2) la P2 rendait `line` converti et
  retirait toute position au solde, en déclarant satisfaite la dépendance de 86-4b AC-4 ; or 86-4b (C-4b-7, P3) lit
  `documentLine`, dont le solde nomme la facture soldée — AC-11 rend désormais `documentLine` pour la facture, l'avoir et le
  solde, `line` égal pour facture et avoir, absent pour le solde (AC-11, test 14 — cas d'un code répété —, mutation 24, T3,
  Dépendances, C-4a-9). LOW : AC-10 citait `kesh_i18n::formatting::format_vat_rate`, que 85-4a P7 a déplacé dans `kesh-core`
  (`kesh_core::accounting::vat_lines::format_vat_rate`, Q-4a-p7-1) ; AC-9 : la provenance `article` d'un code traduit, contre
  `equivalence` au rang « compte », est motivée (reprise 86-4b P2, C-4a-9). Valeurs grepées dans la fiche après chaque patch
  (`kesh_i18n`, `formatting::`, `rang d'écriture`, `line`, `documentLine`, `C-4a-9`). Statut : `drafted` (un MEDIUM au-dessus
  de LOW, recyclé : une passe de plus est requise).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `654b6d09a`, sous l'arbitrage du registre C-0-25) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, tous remédiés.
  **Remédié** : (M1, **recyclé** de la remédiation M1 de la P3) la P3 ajoutait un champ `documentLine` et laissait `line`
  absent au solde ; le registre C-0-25 et 86-4b (C-4b-7, P4 : « nom `documentLine` retiré », l'écran recopie `line`) l'écartent,
  si bien que 86-4a rendait un champ que 86-4b ne lit plus et ne rendait pas, pour le solde, le `line` que 86-4b recopie.
  AC-11 : `line` = position dans le document de la première ligne **chiffrée** du code du groupe (règle de 85-4a AC-6),
  pour la facture, l'avoir et le solde (la facture soldée), aucun champ neuf ; test 14, mutation 24, T3, Dépendances
  (86-4b), C-4a-8 annoté, C-4a-9 révisé. LOW : (L1) test 14 n'exerçait pas le mot « chiffrée » (une ligne à zéro du code
  avant la ligne chiffrée) — cas ajouté ; (L2) le cas du solde n'avait pas de valeur attendue discriminante — cas
  « code A puis code B → `line = 2` » ajouté. Reprises croisées visant 86-4a relues (« Arbitrage C-0-25 », « Depuis 86-4a
  P3 ») : appliquées ; les plus anciennes l'étaient déjà. Valeurs grepées dans la fiche après chaque patch
  (`documentLine`, `absent pour le solde`, `retiré pour le solde`, `sans \`line\``) : restes voulus seulement (C-4a-8
  annoté, C-4a-9 révisé, AC-11 et test 14 qui l'excluent, Change Log P3). Statut : `drafted` (un MEDIUM au-dessus de
  LOW, recyclé : une passe de plus est requise).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `ea7882316`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW**, remédié. La remédiation P4 est juste : AC-11, test 14,
  mutation 24, T3, Dépendances et C-4a-9 disent tous `line` = position dans le document de la première ligne chiffrée du
  code du groupe, solde compris, sans champ `documentLine`, conformément au registre C-0-25 et à 86-4b (C-4b-7, AC-4 (i)) ;
  la règle citée (lignes chiffrées, `line_total > 0`) est celle de 85-4a AC-6. **Remédié** : (L1) le corps de C-4a-8
  disait encore « retiré pour le solde » (seule une annotation en fin d'entrée le corrigeait) — corps réécrit. Valeurs
  grepées dans toute la fiche (`documentLine`, `retiré pour le solde`, `absent pour le solde`, `rang d'écriture`) : restes
  voulus seulement (AC-11, test 14 qui excluent `documentLine`, C-4a-9 révisé, Change Log P3 et P4). Reprises croisées
  visant 86-4a : toutes appliquées. Aucun MEDIUM : statut `ready-for-dev`.

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.

### Note de l'orchestrateur — reprise de l'Epic 88 (88-3a1 P1), renvoyée à l'étape 0

Point déposé par la préparation de l'Epic 88 (prix saisis TTC, 88-3a1) : à l'AC-5, en arrondi `per_line`, une ligne
saisie TVA comprise (`gross`) prend sa TVA par `vat_from_gross` (fonction de 88-3a1). L'étape 0 relit 88-3a1 dans la
branche, aligne l'AC-5 et cite la ligne lue au Change Log.
