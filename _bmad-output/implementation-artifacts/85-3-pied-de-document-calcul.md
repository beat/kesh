# Story 85-3 : Le pied de document — calcul

Status: drafted

Epic 85 « Les documents codés » (TVA-5). Aucune migration (colonnes posées par 85-2). Story de **calcul** : une
fonction pure, son miroir SQL, ses consommateurs. L'impression est 85-6, l'écran 85-4b.

## Story

En tant que **comptable**,
je veux **un pied de facture et d'avoir calculé en un seul endroit — net, TVA par taux, brut, arrondi, total —, selon
une règle d'arrondi figée sur la pièce**,
afin que **l'écran, le PDF, la QR-facture, le reste dû, la balance âgée, le rapprochement et l'écriture comptable
disent tous le même montant, et que la règle décidée (centime par taux) s'applique aux pièces neuves sans changer un
centime des pièces émises**.

## Contexte

- Aujourd'hui (`crates/kesh-core/src/accounting/vat.rs`) : `line_vat_amount` (l. 40), `invoice_total_ttc` (l. 106,
  TVA arrondie **par ligne**, interdit DC7 : « ne jamais arrondir une base agrégée »), `invoice_rounding` (l. 125,
  5 centimes, figé sur la pièce dans `rounding_amount`), `invoice_total_ttc_rounded` (l. 136),
  `vat_breakdown_by_rate` (l. 166, récapitulatif par taux, #151). Miroir SQL : `line_ttc_sql!`,
  `INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_TTC_DERIVED_JOIN_SQL`, `INVOICE_TTC_DERIVED_SQL` (`invoices.rs:240-281`),
  tenu égal au helper par le test de parité `invoice_ttc_parity.rs`. Consommateurs (hors tests) : `kesh-api` routes
  `credit_notes`, `invoices`, `invoice_email`, `invoice_pdf_service`, `reconciliation`, `email_test/specimen` ;
  `kesh-db` `invoices`, `credit_notes`, `invoice_settlements_write`, `reconciliation`,
  `reconciliation_group_candidates` ; `kesh-qrbill/src/types.rs` ; `kesh-report/src/aged_receivables.rs` ;
  `kesh-core/src/accounting/purchase.rs` (factures fournisseur : hors périmètre, voir C-3-5).
- Décision du 2026-12-06 : le pied montre le net, la TVA par taux et le brut ; TVA **ajoutée** au net pour une ligne
  HT, **extraite** du brut pour une ligne TTC ; arrondi au centime **par taux**, puis aux 5 centimes sur le total à
  payer. L'extraction et l'arrondi des prix TTC sont à la **story 8.3 de l'Epic 88** (interface au fichier d'epic).
- Registre : C-0-6 (règle `vat_rounding` figée, `per_line` pour les pièces existantes, `per_rate` pour les neuves ;
  un avoir prend celle de sa facture), C-0-7 (`gross` refusé en amont jusqu'à 8.3).

## Acceptance Criteria

### La fonction pure (kesh-core)

1. **AC-1** — Module `crates/kesh-core/src/accounting/pied.rs` (nom définitif au développement), sans I/O, en
   `Decimal` :

   ```rust
   pub struct LignePied { pub montant: Decimal, pub taux: Decimal, pub code_id: Option<i64>, pub type_prix: PriceType }
   pub struct TauxPied { pub taux: Decimal, pub net: Decimal, pub tva: Decimal, pub brut: Decimal,
                         pub par_code: Vec<CodePied> }          // répartition, AC-4
   pub struct CodePied { pub code_id: Option<i64>, pub net: Decimal, pub tva: Decimal }
   pub struct Pied { pub net: Decimal, pub par_taux: Vec<TauxPied>, pub brut: Decimal,
                     pub arrondi: Decimal, pub total: Decimal }
   pub enum RefusPied { TypeNonServi }                         // une ligne `gross` sans la branche de 8.3
   pub fn pied(lignes: &[LignePied], regle: VatRounding, arrondi_5ct: ArrondiPied) -> Result<Pied, RefusPied>;
   /// Branche TTC : déclarée ici, implémentée par la story 8.3 de l'Epic 88.
   pub fn pied_des_lignes_ttc(lignes: &[LignePied]) -> Result<Vec<TauxPied>, RefusPied>;
   ```

   `ArrondiPied` : soit `Calcule { actif: bool }` (pièce en cours : `invoice_rounding` sur le brut), soit
   `Fige(Decimal)` (pièce émise : `rounding_amount` stocké). `PriceType` et `VatRounding` sont les enums de 85-2.
   Les noms sont indicatifs ; **la signature retenue s'écrit au Dev Agent Record et à l'interface du fichier
   d'epic**, que la story 8.3 reprend telle quelle.
2. **AC-2** — Règle `PerLine` (pièces existantes) : résultat **identique au centime** à
   `invoice_total_ttc`/`vat_breakdown_by_rate` actuels (TVA arrondie par ligne puis sommée par taux) — prouvé par un
   test de propriété sur des lignes aléatoires (même total, même ventilation). Taux 0 : compte au net et au brut,
   pas de ligne de TVA au récapitulatif (comportement actuel de `vat_breakdown_by_rate`).
3. **AC-3** — Règle `PerRate` (pièces neuves) : par taux, `net = Σ montants`, `tva = arrondi_centime(net × taux / 100)`
   (demi vers le haut, comme `line_vat_amount`), `brut = net + tva` ; `Pied.brut = Σ brut` ; `arrondi` aux 5 centimes
   sur `Pied.brut` ; `total = brut + arrondi`. Taux triés par valeur décroissante (convention actuelle). Exemples
   chiffrés au test (au moins un cas où `PerLine` et `PerRate` diffèrent d'un centime).
4. **AC-4** — Répartition par code (`par_code`) : deux codes au même taux (vente et option, par exemple) partagent la
   TVA du taux. `net` par code = Σ montants du code ; `tva` par code = arrondi de `net_code × taux / 100`, puis
   l'écart (`tva_du_taux − Σ tva_code`, au plus quelques centimes) va au code de plus grand `net` (départage par
   `code_id` croissant, `None` en dernier) : la somme des TVA par code **égale exactement** la TVA du taux. En règle
   `PerLine`, `tva` par code = Σ des TVA de ligne du code (aucun écart). C'est ce que 85-4a écrit au journal (une ligne
   de TVA par code).
5. **AC-5** — Une ligne `gross` : `pied` appelle `pied_des_lignes_ttc` ; jusqu'à la story 8.3, celle-ci rend
   `Err(RefusPied::TypeNonServi)`. Un pied sans ligne `gross` n'appelle pas la branche. Test qui fixe ce contrat (et
   que 8.3 réécrira).

### Le miroir SQL (kesh-db)

6. **AC-6** — Les expressions SQL du TTC (`INVOICE_TTC_SUBQUERY_SQL`, `INVOICE_TTC_DERIVED_JOIN_SQL`,
   `INVOICE_TTC_DERIVED_SQL` et leurs sœurs des avoirs si elles existent) se branchent sur `i.vat_rounding` :
   `per_line` → forme actuelle inchangée ; `per_rate` → somme par (pièce, taux) des montants, TVA arrondie au taux,
   puis somme, plus `rounding_amount`. Le test de parité `invoice_ttc_parity.rs` est étendu aux deux règles (cas
   aléatoires, Rust contre SQL). Aucune projection de total ne contourne ces expressions (`grep` des `SUM(` sur
   `invoice_lines` hors de ces constantes : inventaire clos au Dev Agent Record).
7. **AC-7** — Lignes `gross` en SQL : aucune n'existe tant que 8.3 n'est pas livrée (refus en amont) ; l'expression
   les traite comme `net` et un `debug_assert`/test documente que 8.3 doit étendre le miroir. Écrit à l'interface.

### Les consommateurs

8. **AC-8** — Tous les consommateurs listés au Contexte (hors `purchase.rs`) passent par `pied` (ou par le miroir SQL)
   avec la règle de la pièce : PDF et QR (`kesh-qrbill/src/types.rs`, `invoice_pdf_service.rs` : le montant de la QR
   est `Pied.total`), e-mail (`{amount}`), reste dû, balance âgée, rapprochement, solde du reste
   (`write_off_vat_shares` : prorata calculé sur le pied), validation (`validate_invoice` : `rounding_amount` calculé
   depuis `Pied.brut` en `ArrondiPied::Calcule`). Les anciens helpers sont retirés ou deviennent des appels de `pied`
   (DRY : une seule définition). **Aucun montant d'une pièce `per_line` ne change** : la suite existante reste verte
   sans modification de ses attentes (sauf les tests qui fixent les helpers retirés, réécrits sur `pied`).
9. **AC-9** — **Choix de la règle à la création** : toute facture créée après la livraison (brouillon `POST`,
   duplication, conversion, création par l'API) reçoit `vat_rounding = 'per_rate'` ; un brouillon existant (créé
   avant, `per_line`) le garde jusqu'à sa validation (C-3-2) ; un avoir prend la règle de sa facture (85-5 l'écrit,
   cette story fournit la règle). Site unique de choix (constante `VatRounding::POUR_UNE_PIECE_NEUVE`), inventaire
   des sites de création au Dev Agent Record.
10. **AC-10** — Exposition en lecture : `footer` sur `GET /api/v1/invoices/{id}` et `GET /api/v1/credit-notes/{id}`
    (`net`, `vatByRate: [{rate, net, vat, gross}]`, `gross`, `rounding`, `total`, `vatRounding`) ; brouillon :
    arrondi calculé, pièce émise : arrondi figé. `docs/api-external.md` mis à jour (champ neuf, règle par pièce).
    Les totaux existants des réponses (`totalTtc`…) restent, égaux à `footer.total`.

### Tests prescrits (AC-11)

- **Table de vecteurs commune** : `crates/kesh-core/tests/fixtures/pied-vecteurs.json` (lignes, règle, arrondi →
  pied attendu), lue par un test Rust de `pied` et, dans 85-4b, par le test Vitest du miroir frontal ; au moins
  vingt cas (deux règles, plusieurs taux, deux codes au même taux, taux 0, arrondi à 5 centimes positif et négatif).
- Propriété `per_line_identique_a_l_ancien_calcul` (AC-2), cas `per_rate` chiffrés (AC-3), répartition par code
  (AC-4 : somme exacte, départage), branche `gross` refusée (AC-5).
- Parité SQL deux règles (AC-6) ; total d'une facture `per_line` existante inchangé après livraison (fixture
  peuplée avant).
- E2E : une facture neuve à deux lignes au même taux dont l'arrondi par taux diffère de l'arrondi par ligne —
  `footer`, QR, reste dû et balance âgée égaux.
- **Mutations** : (M1) arrondir par ligne en `per_rate` → les cas chiffrés rougissent ; (M2) arrondir par taux en
  `per_line` → la propriété AC-2 rougit ; (M3) oublier la règle dans le miroir SQL → la parité rougit ; (M4) donner
  l'écart de répartition au plus petit code → test de départage rouge.

## Tâches

- [ ] T1 — Tests d'abord (AC-11).
- [ ] T2 — `pied.rs`, types, branche `gross` déclarée.
- [ ] T3 — Miroir SQL et parité.
- [ ] T4 — Consommateurs, retrait des anciens helpers, choix de la règle à la création.
- [ ] T5 — `footer` en lecture, `docs/api-external.md`.

## Dépendances

- **85-2** : enums `PriceType`, `VatRounding` ; colonnes `invoices.vat_rounding`, `credit_notes.vat_rounding`,
  `price_type` des lignes.
- Attendu par **85-4a** (montants des lignes codées : `par_code`), **85-4b** (le pied à l'écran, non recalculé à
  part — par une route de prévisualisation ou un miroir frontal tenu par des vecteurs de test communs, décision de
  85-4b), **85-5** (avoir : règle de la facture ; solde : prorata sur le pied), **85-6** (PDF), **8.3 de l'Epic 88**
  (implémente `pied_des_lignes_ttc` et étend le miroir SQL ; aucune migration).

## Dev Notes

- Modules : `kesh-core` (pied), `kesh-db` (miroir SQL, validation, avoir, solde, rapprochement), `kesh-api` (routes
  consommatrices, `footer`), `kesh-qrbill` (types), `kesh-report` (balance âgée). **Cinq modules** : la dérogation
  ci-dessous s'applique.
- Le module `vat.rs` porte l'interdit DC7 : le doc-comment est réécrit (« par ligne pour `per_line` ; par taux pour
  `per_rate`, décision du 2026-12-06 ») ; ne jamais laisser une affirmation contraire au code.

### Dérogation à la règle de splitting

La story touche cinq modules, mais un seul changement : remplacer une définition (le TTC) par une autre (le pied) chez
tous ses lecteurs. La scinder laisserait deux définitions du montant dû coexister d'une story à l'autre — l'écran et la
QR divergeraient. Risque accepté ; la revue de code relit chaque consommateur contre la parité.

## Choix autonomes et questions produit

- **C-3-1** — Écart de répartition par code au code de plus grand net (AC-4) : déterministe, minimal, et la TVA du
  taux (celle du pied, légale) reste exacte. Alternative : la plus grande partie fractionnaire (même effet, plus
  complexe).
- **C-3-2** — Un brouillon existant (`per_line`) garde sa règle à la validation : la changer à la validation ferait
  bouger le total que l'utilisateur a vu ; une duplication crée une pièce neuve (`per_rate`).
- **C-3-3** — La règle s'expose (`vatRounding`) pour que les intégrations sachent recalculer.
- **C-3-4** — Arrondi « demi vers le haut » (`MidpointAwayFromZero`), comme `line_vat_amount` et `ROUND` de MariaDB.
- **C-3-5** — Les factures fournisseur ne passent pas par ce pied : leur TVA est **facturée** et saisie (85-7a), pas
  calculée par Kesh ; `purchase_invoice_totals` reste leur définition.

## Notes de version

- Les factures et avoirs neufs arrondissent la TVA au centime **par taux** (puis aux 5 centimes) ; les pièces
  existantes gardent leur arrondi par ligne et leurs montants. ⚠️ Contrat : champ `footer` et `vatRounding` en
  lecture ; un total neuf peut différer d'un centime de l'ancienne règle.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
