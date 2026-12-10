# Story 85-5 : Diminutions codées — avoirs et soldes

Status: drafted

Epic 85 « Les documents codés » (TVA-5, stories 5.3 et 5.4 de la conception, réunies : registre C-0-3). **refs #391**
(fermée par l'Epic 83, registre C-0-10). Aucune migration (colonnes de 85-2).

## Story

En tant que **comptable d'une société assujettie**,
je veux **que l'avoir et le solde d'une facture (escompte, perte sur débiteur) écrivent des lignes codées qui héritent
du code et du taux de la vente**,
afin que **la diminution de contre-prestation entre dans le décompte de sa propre période, au bon chiffre (235 pour
une vente imposable, le chiffre de la vente pour une exportation), sans recodage**.

## Contexte

- Conception § 1.6 (« les diminutions de contre-prestation sont codées avec le code de la vente, au débit ; elles
  comptent au chiffre 235 et réduisent le 3xx de leur taux » ; « la ventilation figée des soldes passe d'une
  ventilation par taux à une ventilation par code »), § 4 (ajustement daté de la période où il est comptabilisé,
  art. 41 LTVA).
- Décisions : **une diminution hérite du code de la ligne diminuée** (une exportation diminuée réduit 200 et 220,
  jamais 235 ; le code de diminution est réservé aux ventes imposables — `codes-tva-final.md`, C-1a-15 de l'Epic 83) ;
  **une contre-passation reprend le taux et le code de l'écriture qu'elle annule** ; l'ancien chiffre du formulaire
  reste en usage tant qu'il existe (une diminution d'une vente d'une période ancienne va au chiffre et au taux anciens :
  le formulaire le tient, C-1a-14, Q-1-8 de l'Epic 83, `ventes_anciennes_des_groupes`, `vat_form.rs` ~l. 1486).
- Formulaire (Epic 83, `vat_form.rs:1451` `contributions_de_vente`) : base d'un code de vente au **débit** → 235 et
  réduction du 3xx ; base déclarée (`vat_base_amount`) d'une ligne `tax` signée par son côté (C-1-6, C-1-20 : seulement
  sans ligne de base dans le groupe).
- Avoir : `credit_notes::create_credit_note` (`credit_notes.rs:396`) contre-passe la facture **entière** ; reprend les
  taux des lignes, jugés à la date de la facture (`ensure_rates_valid`, `VatRateBasis::InvoiceDate`, ~l. 500 ; choix
  C-2-2 de tva1-2a) ; générateur `credit_note_journal_lines` (~l. 280-347), `credit_note_vat_by_rate` (`:198`). 85-1
  y lit déjà la TVA sur l'écriture de vente (`sale_vat_lines`).
- Solde : `write_off_invoice` (`invoice_settlements_write.rs:618`), parts `write_off_vat_shares` (`vat.rs` ~l. 227, par
  taux), lignes `write_off_journal_lines` (`invoice_settlements.rs:396` : débit nature = montant − TVA, débit TVA par
  part, crédit créance), JSON figé `write_off_vat_json` / `parse_write_off_vat` (`invoice_settlements.rs:489`, `:512`,
  clés `ratePercent`, `baseHt`, `vatAmount`). 85-1 y lit la TVA sur l'écriture de vente.
- Contrôle de l'Epic 81 (`vat_lines.rs:595`) : **un code de vente au débit d'une charge est refusé**
  (`VAT_SALE_CODE_ON_EXPENSE_DEBIT`). Le compte de la nature d'un solde (escompte, perte) peut être une charge.

## Acceptance Criteria

### L'avoir

1. **AC-1** — Chaque ligne d'avoir (`credit_note_lines`) recopie de sa ligne de facture : `vat_code_id`, `vat_rate`,
   `price_type`, compte de produit ; l'avoir (`credit_notes.vat_rounding`) prend la règle de sa facture (registre
   C-0-6). Le taux reste jugé à la **date de la facture** (règle existante, conforme à la décision : la contre-passation
   reprend le taux) : un avoir daté après un changement de taux garde le taux de la facture.
2. **AC-2** — **Facture à écriture codée** (validée après 85-4a) : l'écriture de l'avoir, **datée de l'avoir**, est la
   contre-passation **ligne par ligne** de l'écriture de vente : chaque ligne de base au débit avec son compte, son code
   et son groupe ; chaque ligne de TVA au débit sur son compte (85-1), son code et son groupe ; créance au crédit ;
   arrondi inversé. Elle passe les contrôles de ligne codée de l'Epic 81 (une contre-passation de vente est au débit
   d'un compte de produit : pas de refus « charge »). Le formulaire la compte dans la période de l'avoir : 235 et 3xx
   réduit pour une vente imposable, 200 et 220 réduits pour une exportation (test d'intégration avec
   `calculer_formulaire`, deux cas). Test « s'annulent compte par compte **et code par code** » (étend le test existant
   de la Story 16-1a, D5).
3. **AC-3** — **Facture à écriture non codée** (toutes les factures d'avant l'epic, et les années non servies, C-0-4) :
   l'avoir garde l'écriture actuelle (lignes sans code ; TVA sur le compte de la vente, 85-1). Il ne code pas une
   contre-passation dont l'origine n'est pas codée : coder l'avoir seul compterait une diminution sans vente au
   décompte. Le recodage (Epic 82) traite l'origine et l'avoir ensemble.
4. **AC-4** — **Années non servies à la date de l'avoir** : si l'avoir est daté d'une année en TDFN, taux forfaitaire
   ou reçu alors que la facture était codée, l'avoir s'écrit sans code et porte `VAT_DOCUMENT_NOT_CODED` (C-0-4).

### Le solde

5. **AC-5** — `write_off_vat_shares` devient une ventilation **par code** : pour une facture codée, les parts se
   calculent par code (net et TVA par code du pied 85-3, `par_code`) au prorata du montant soldé sur le total figé ;
   pour une facture non codée, par taux comme aujourd'hui. Une part porte `vat_code_id` (ou `None`), le taux, la base
   et la TVA.
6. **AC-6** — **Lignes du solde d'une facture codée** : par code, une ligne de **TVA** au débit sur le compte de TVA de
   la vente (85-1), `vat_role = 'tax'`, code de la vente, `vat_base_amount` = part de la base, **sans ligne de base
   codée** ; le compte de la nature reste une ligne ordinaire sans code (montant − TVA, comme aujourd'hui). Motif
   (C-5-1) : le compte de la nature peut être une charge, où un code de vente au débit est refusé (`vat_lines.rs:595`) ;
   la base déclarée porte la diminution au formulaire (C-1-6, C-1-20 de l'Epic 83 : base déclarée sans ligne de base).
   Facture non codée : lignes actuelles.
7. **AC-7** — JSON figé `write_off_vat` : forme neuve `{"version": 2, "shares": [{"vatCodeId", "ratePercent",
   "baseHt", "vatAmount"}]}` ; `parse_write_off_vat` lit **les deux formes** (tableau par taux de la version 1, objet
   de la version 2) et rend un type commun ; une forme inconnue reste une erreur. Les lecteurs (rapport, détail du
   solde, annulation) passent par lui. Test de lecture des deux formes.
8. **AC-8** — Annulation d'un solde : contre-passe l'écriture du solde (codes, groupes et bases déclarées repris) ;
   test sur un solde v1 et un solde v2.
9. **AC-9** — `docs/api-external.md` : ⚠️ `writeOffVat` (ou nom réel lu au code) d'un solde rend la forme v2 pour un
   solde neuf d'une facture codée ; v1 pour les autres. L'avoir : lignes codées héritées.

### L'écran

10. **AC-10** — Le dialogue de création de l'avoir (fiche de la facture) et sa fiche montrent, par ligne, le code
    hérité (lecture seule) ; le dialogue du solde (`features/invoices/WriteOffDialog.svelte`) et le détail d'un solde
    (`InvoiceSettlements.svelte`) montrent la TVA corrigée par code (libellé du code et taux) au lieu de par taux.
    i18n quatre locales, `sitesTotal` recompté. Captures (thème clair) : avoir d'une facture à deux codes ; solde par
    escompte d'une facture codée.
11. **AC-11** — Manuel FR (avoirs, solde du reste, chapitre TVA : diminutions) : le code hérité, la période de l'avoir,
    235 ou chiffre de la vente.

### Tests prescrits (AC-12)

- Avoir d'une facture codée à deux codes (vente imposable, exportation) : contre-passation ligne par ligne ; formulaire
  de la période de l'avoir : 235 et 303 réduits, 200 et 220 réduits.
- Avoir d'une facture codée de 2023 (taux 7,7) daté de 2026 : taux 7,7 gardé ; formulaire : chiffre et taux anciens
  (Q-1-8).
- Avoir d'une facture non codée : écriture actuelle.
- Solde par escompte d'une facture codée, compte de nature de type charge : aucune ligne refusée ; formulaire : 235.
- Perte sur débiteur, deux codes : parts par code, somme juste, reliquat au compte de la nature.
- `parse_write_off_vat` : v1, v2, forme inconnue.
- Annulation d'un solde v1 et v2.
- Gel : avoir et solde datés d'une période déposée → `409 VAT_PERIOD_FILED` (Epic 84) ; datés d'une période ouverte →
  admis même si la facture est d'une période déposée (principe 2 de l'Epic 84).
- **Mutations** : (M1) coder la ligne de nature du solde → refus « charge » sur une nature de type charge ; (M2) dater
  la contre-passation de la facture → formulaire de la mauvaise période ; (M3) donner à l'avoir le taux à sa date.

## Tâches

- [ ] T1 — Tests d'abord.
- [ ] T2 — Avoir : recopie des colonnes, contre-passation codée ligne par ligne.
- [ ] T3 — Solde : parts par code, lignes de TVA à base déclarée, JSON v2, lecture v1/v2, annulation.
- [ ] T4 — Écran, i18n, manuel, captures, `docs/api-external.md`.

## Dépendances

- **85-1** : `sale_vat_lines` (comptes, codes et groupes des lignes de TVA de la vente). **85-2** : colonnes.
  **85-3** : `pied` (`par_code`, règle de la facture). **85-4a** : écriture de vente codée (forme dont l'avoir est la
  contre-passation).
- Epic 83 : règles du formulaire (235, ventes anciennes, base déclarée). Epic 84 : gel.

## Dev Notes

- Modules : `kesh-core` (`vat.rs` : parts par code), `kesh-db` (`credit_notes.rs`, `invoice_settlements.rs`,
  `invoice_settlements_write.rs`, `settlement_cancellation.rs`), `kesh-api` (routes de l'avoir et du solde, sérialisation),
  frontend (avoir, solde), i18n, manuel. **Cinq modules et plus** : dérogation ci-dessous.

### Dérogation à la règle de splitting

L'avoir et le solde appliquent la même règle (une diminution hérite du code de la vente) sur les mêmes dépôts ; le
registre C-0-3 les a réunis pour tenir la borne de dix stories. La partie écran est mince (lecture seule). Risque
accepté ; si la revue P1 de la fiche voit la règle se recycler, l'orchestrateur découpe (serveur, écran) en
retirant une autre story.

## Choix autonomes et questions produit

- **C-5-1** — Solde codé par **lignes de TVA à base déclarée**, sans ligne de base codée (AC-6) : le compte de la nature
  peut être une charge, et l'Epic 81 refuse un code de vente au débit d'une charge ; la base déclarée est la forme que
  la conception prévoit pour une TVA sans base dans l'écriture (§ 1.3). Alternative écartée : coder la ligne de nature
  seulement quand c'est un compte de produit (deux formes, un formulaire qui dépendrait du plan comptable).
- **C-5-2** — L'avoir d'une facture non codée n'est pas codé (AC-3).
- **C-5-3** — JSON v2 versionné plutôt qu'un tableau étendu : un lecteur reconnaît la forme sans deviner.
- **Q-5-1** — Un avoir **partiel** n'existe pas aujourd'hui (l'avoir est total) ; le rabais partiel passe par le solde.
  Tranché : hors périmètre ; le jour où un avoir partiel existera, ses lignes hériteront de la même façon.

## Notes de version

- Les avoirs et les soldes (escompte, perte) d'une facture codée écrivent des lignes codées qui héritent du code et du
  taux de la vente ; ils comptent dans le décompte de leur période (235, ou le chiffre de la vente pour une
  exportation). ⚠️ Contrat : ventilation d'un solde par code (forme v2).

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
