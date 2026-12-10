# Story 85-1 : Avoir et solde — la TVA revient sur le compte de la vente

Status: drafted

Epic 85 « Les documents codés » (TVA-5, story 5.1 de la conception). Issues : **closes #525**, **closes #1198** (P2,
conformité légale ; sorties de la story 53-2 vers les epics TVA, décision du mainteneur du 2026-12-04). Aucune
migration. Indépendante des autres stories de l'epic : elle vaut pour les factures non codées (toutes celles
d'aujourd'hui) comme pour les factures codées (après 85-4a).

## Story

En tant que **comptable**,
je veux que **l'avoir et le solde d'une facture (escompte, perte sur débiteur) corrigent la TVA sur le compte de TVA
due que la facture a crédité**,
afin que **le compte de TVA de la vente revienne à zéro et que le décompte et la concordance tombent juste, même si
le réglage *TVA due* a changé entre la facture et la correction**.

## Contexte

- L'avoir (`credit_notes::create_credit_note`, `crates/kesh-db/src/repositories/credit_notes.rs:396`) contre-passe la
  facture entière. Il relit déjà la **créance** et l'**arrondi** sur l'écriture de vente
  (`invoice_settlements::sale_receivable_account`, `invoice_settlements.rs:723` ;
  `sale_rounding_account`, `:768` ; Story 15-6a, #473, #523), mais la **TVA due** vient des réglages du moment :
  doc-comment `credit_notes.rs:360` (« la TVA due (#525, angle mort tracé) viennent encore des réglages du
  moment ») et `:516` ; `vat_payable_to_lock = settings.default_vat_payable_account_id` (~`:566`).
- Le solde du reste (`invoice_settlements_write::write_off_invoice`, `invoice_settlements_write.rs:618`) corrige la TVA
  d'un escompte ou d'une perte « sur le compte de TVA due **courant** » (doc-comment `:591`), lu par
  `company_invoice_settings::vat_payable_account_for_write` (`:784`) — c'est #1198.
- Conséquence : si le réglage *TVA due* change entre la facture et la correction, l'ancien compte garde le crédit de
  la vente et le nouveau reçoit un débit sans vis-à-vis. Depuis l'Epic 83, le décompte se lit au grand livre par
  lignes codées : une telle écriture fausse la concordance (`conception § 3.2`).
- L'écriture de vente actuelle (`invoices::generate_invoice_journal_lines`, `invoices.rs:1959`) écrit dans cet
  ordre : (0) débit de la créance, (1..M) crédits de produit par compte croissant, (2..N) crédits de TVA due **par
  taux croissant**, tous sur le seul compte de TVA due du moment, puis l'arrondi en dernière ligne
  (`generate_invoice_journal_lines_rounded`, `:2077`). Après 85-4a, les lignes de TVA porteront `vat_role = 'tax'`,
  leur code et leur groupe.

## Acceptance Criteria

### Le lecteur de la TVA de la vente (kesh-db)

1. **AC-1** — Une fonction `invoice_settlements::sale_vat_lines(conn, company_id, sale_entry_id, attendu)` (nom
   définitif au développement, à côté de `sale_receivable_account` et `sale_rounding_account`, mêmes conventions :
   portée par `je.company_id`, aucun verrou, lignes de vente gelées) rend les lignes de TVA de l'écriture de vente :
   pour chaque ligne, `account_id`, montant au crédit, et, si la ligne est codée, `vat_code_id` et `vat_group`.
   - **Écriture codée** (au moins une ligne `vat_role = 'tax'`) : les lignes `tax` au crédit, telles quelles.
   - **Écriture non codée** (existante) : les lignes au crédit qui suivent les lignes de produit et précèdent
     l'arrondi, **recoupées** avec la TVA attendue par taux (`attendu` : `[(taux, montant)]` calculé depuis les
     lignes de la facture par la règle d'arrondi de la facture — `per_line` pour toutes les factures existantes),
     dans l'ordre des taux croissants. Toute autre forme (nombre de lignes, montants, sens) est un refus, comme
     pour l'arrondi (`sale_rounding_account`, recoupement).
   - Facture sans TVA (`attendu` vide ou tout à zéro) : liste vide, aucune lecture exigée.
2. **AC-2** — Refus : si la TVA de la vente ne se retrouve pas (forme inattendue, ligne absente, montant différent),
   l'appelant rend **`409 SALE_VAT_NOT_FOUND`** (`DbError` typé, `details: { saleEntryId,
   expected: [{rate, amount}] }`), sans rien écrire — et non `DbError::Invariant` : une écriture de vente retouchée
   à la main est atteignable (import, données anciennes) et doit se dire à l'utilisateur. Clé i18n dans les quatre
   locales ; le message dit que la TVA de la facture ne se retrouve pas sur son écriture et propose de corriger par
   une écriture manuelle.

### L'avoir

3. **AC-3** — `create_credit_note` contre-passe chaque ligne de TVA de la vente **sur son compte et pour son
   montant** (lignes rendues par AC-1), au lieu du compte des réglages : `credit_note_journal_lines` (`credit_notes.rs`
   ~l. 280-347) prend la liste des lignes de TVA de la vente. Pour une écriture codée, la ligne contre-passée garde le
   code et le groupe de la ligne d'origine (attributs `vat` de `NewJournalEntryLine`) ; le reste du codage de l'avoir
   (lignes de base codées) est à 85-5.
4. **AC-4** — L'avoir **n'exige plus** de réglage *TVA due* : un réglage vidé ou changé depuis la facture n'empêche
   pas d'émettre l'avoir (même doctrine que la créance, 15-6a). Le verrou partagé de l'étape (3 ter) porte sur les
   comptes de TVA lus sur la vente (remplace `vat_payable_to_lock`) ; un compte de TVA de la vente **archivé** depuis
   refuse comme aujourd'hui (`CreditNoteAccountsArchived`, même liste nommée).
5. **AC-5** — Doc-comments mis à jour (`credit_notes.rs:350-362`, `:510-517`) : plus aucun « angle mort tracé » ;
   la liste des comptes relus sur la vente comprend la TVA.

### Le solde du reste

6. **AC-6** — `write_off_invoice` corrige la TVA d'un escompte ou d'une perte sur les comptes de TVA de la vente :
   la part de TVA de chaque taux (`write_off_vat_shares`) va au compte de la ligne de TVA de la vente de ce taux (une
   ligne par compte et par taux ; pour une écriture codée, par code, avec le code et le groupe d'origine — la
   ventilation par code proprement dite est à 85-5, qui reprend ce lecteur). Le réglage *TVA due* n'est plus lu par
   ce flux.
7. **AC-7** — Les gardes du flux restent, adaptées à la source : la comparaison « la TVA due n'est pas la créance »
   (`refuse_if_claim_account`, rôle `VatPayable`) s'applique au compte lu sur la vente ; le contrôle de type de la TVA
   due (#1044, `DesignatedAccountsWrongType` via `vat_payable_account_for_write`) **ne s'applique plus** au solde :
   la doctrine de la contre-passation est « mêmes comptes que l'origine, seule l'inactivité bloque » (15-6a). Un
   compte archivé refuse (refus existant du flux pour un compte archivé, à réutiliser : nom à lire au code). Écrire
   ce changement de contrat (⚠️, notes de version et `docs/api-external.md` : `write-off` ne rend plus
   `DESIGNATED_ACCOUNT_WRONG_TYPE` pour la TVA due).
8. **AC-8** — L'annulation d'un solde (`cancel_settlement_in_tx`) contre-passe l'écriture du solde elle-même :
   inchangée (elle relit déjà ses lignes) ; un test le confirme sur un solde écrit avec l'ancien compte.

### Contrat, i18n, manuel

9. **AC-9** — `docs/api-external.md` (avoir, solde) : la TVA se contre-passe sur le compte de la vente ; refus
   `409 SALE_VAT_NOT_FOUND` ; plus d'exigence de réglage *TVA due* ; `write-off` sans
   `DESIGNATED_ACCOUNT_WRONG_TYPE` pour la TVA due.
10. **AC-10** — Manuel FR (`docs/manual/fr/…`, chapitre facturation : avoirs, solde du reste) : la phrase qui dit
    que la TVA de l'avoir va au compte désigné au moment de l'avoir est remplacée ; la limite connue (#525) retirée.
    `grep` de « TVA due désigné au moment » et de « #525 » dans `docs/manual/fr/` et `CHANGELOG.md` (sans réécrire
    les entrées publiées du CHANGELOG).
11. **AC-11** — i18n : la clé du refus dans les quatre locales ; `sitesTotal` de `i18n-keys.test.ts` recompté si la
    clé est consommée par le frontend (le refus s'affiche dans le dialogue de l'avoir et du solde par le mappeur
    d'erreurs existant).

## Tâches

- [ ] T1 — Tests d'abord (AC-12) : rouges sur le code actuel.
- [ ] T2 — `sale_vat_lines` et son refus typé (`DbError::SaleVatNotFound`, bras du mappeur `kesh-api/src/errors.rs`,
      `error_code()` exhaustif).
- [ ] T3 — Avoir : lecture, verrou partagé, génération, doc-comments.
- [ ] T4 — Solde : lecture, gardes, génération.
- [ ] T5 — i18n, `docs/api-external.md`, manuel FR.

## Tests prescrits (AC-12)

Dans `crates/kesh-db` (`#[sqlx::test]`, squash) et `crates/kesh-api/tests/` (E2E HTTP) :

- `avoir_tva_sur_le_compte_de_la_vente_apres_changement_de_reglage` — facture validée (TVA due = A), réglage passé à
  B, avoir : la ligne de TVA de l'avoir est au débit de **A**, B n'est pas mouvementé ; solde de A nul.
- `avoir_sans_reglage_tva_due` — réglage vidé après la facture : l'avoir s'émet.
- `avoir_facture_deux_taux` — deux taux : deux lignes contre-passées, montants exacts.
- `avoir_facture_sans_tva` — aucune ligne de TVA lue ni écrite.
- `avoir_ecriture_de_vente_retouchee_refuse` — ligne de TVA modifiée en base : `409 SALE_VAT_NOT_FOUND`,
  rien écrit (ni avoir, ni numéro, ni écriture).
- `avoir_compte_tva_archive_refuse` — compte A archivé : refus existant, nommé.
- `solde_escompte_tva_sur_le_compte_de_la_vente` et `solde_perte_…` — même scénario de changement de réglage.
- `solde_tva_due_retypee_n_est_plus_refusee` — l'ancien test #1044 du solde réécrit : le compte de la vente retypé
  n'empêche plus le solde (doctrine 15-6a) ; la garde « TVA due ≠ créance » tient toujours.
- `solde_annule_contre_passe_l_ancien_compte` (AC-8).
- Écriture codée (fixture : écriture de vente avec lignes `tax` codées, construite à la main jusqu'à 85-4a) : l'avoir
  garde code et groupe sur la ligne contre-passée.

**Mutations prescrites** : (M1) remettre la lecture du réglage pour l'avoir → le premier test rougit ; (M2) retirer
le recoupement des montants du lecteur → `avoir_ecriture_de_vente_retouchee_refuse` rougit ; (M3) idem pour le solde.

## Dépendances

- **Aucune story préalable.** 85-5 reprend `sale_vat_lines` pour la ventilation par code et le codage des lignes de
  base ; 85-3 fournit plus tard la TVA attendue par la règle de la facture (`vat_rounding`) : jusqu'à 85-2/85-3, la
  TVA attendue se calcule par la règle `per_line` actuelle (`line_vat_amount` par ligne, sommée par taux) ; après
  85-3, par le pied (`per_line` ou `per_rate` selon la facture). Le lecteur prend `attendu` en paramètre pour ne pas
  dépendre de l'ordre de développement.
- Gels (Epics 88, 84) : l'avoir et le solde écrivent par `journal_entries::create_in_tx` ; inchangé.

## Inventaire des chemins qui lisent le compte de TVA due des réglages pour une contre-passation

`grep -rn "default_vat_payable_account_id\|vat_payable_account_for_write" crates/` : sites à classer au développement
— (a) **écritures d'origine** (validation d'une facture : reste sur les réglages, c'est le compte de la vente) ;
(b) **corrections d'une vente** (avoir, solde : corrigés ici) ; (c) autres (rapprochement, lot, prestataires : à
lister, et un site non résolu s'écrit comme angle mort avec issue). L'inventaire clos va au Dev Agent Record.

## Dev Notes

- Patron : `sale_rounding_account` (`invoice_settlements.rs:768-800`) pour le recoupement positionnel et son refus.
- Modules : `kesh-db` (`invoice_settlements.rs`, `credit_notes.rs`, `invoice_settlements_write.rs`, `errors.rs`),
  `kesh-api` (`errors.rs`, tests), `kesh-i18n`, `docs/`. Quatre modules : pas de dérogation.
- RBAC et multi-société : routes existantes (`POST /api/v1/credit-notes`, `POST /api/v1/invoices/{id}/write-off`),
  rôles inchangés ; le lecteur est porté par la société.
- Audit : entrées existantes de l'avoir et du solde ; elles portent déjà l'écriture.

## Choix autonomes et questions produit

- **C-1-1** — Refus nommé `409 SALE_VAT_NOT_FOUND` (et non `DbError::Invariant`, qui rend un 500) : une
  écriture de vente modifiée est atteignable et l'utilisateur doit savoir quoi faire. Le même code sert au solde
  (une seule cause : la TVA de la vente introuvable). Alternative : deux codes. Réversible avant la release.
- **C-1-2** — Le solde ne contrôle plus le **type** du compte de TVA de la vente (#1044) : il le contre-passe, comme
  l'avoir et le règlement contre-passent la créance (« seule l'inactivité bloque »). Le refus #1044 reste à la
  validation d'une facture (compte désigné pour l'avenir). ⚠️ Changement de contrat écrit.
- **C-1-3** — Lecteur positionnel recoupé pour les écritures non codées (pas de rôle de compte), lecture par
  `vat_role` pour les écritures codées. Alternative écartée : lire « les lignes sur un compte de rôle `VatPayable` »
  — un compte dont le rôle a été retiré depuis serait manqué.
- **Q-1-1** — Faut-il proposer une écriture corrective quand la TVA de la vente est introuvable ? Tranché : non,
  le refus le dit et renvoie à l'écriture manuelle (aucun appariement automatique qui crée).

## Notes de version

- La TVA d'un avoir et celle d'un escompte ou d'une perte sur débiteur se corrigent sur le compte de TVA due **de la
  facture**, même si le réglage a changé depuis (#525, #1198).
- ⚠️ Contrat : refus `409 SALE_VAT_NOT_FOUND` ; le solde ne rend plus `DESIGNATED_ACCOUNT_WRONG_TYPE` pour
  la TVA due ; l'avoir n'exige plus de réglage *TVA due*.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
