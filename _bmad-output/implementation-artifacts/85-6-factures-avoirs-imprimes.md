# Story 85-6 : Factures et avoirs imprimés — pied et mentions

Status: drafted

Epic 85 « Les documents codés » (TVA-5). Aucune migration. Le PDF de la facture et de l'avoir montre le pied décidé et
les mentions de TVA que le code de chaque ligne appelle.

## Story

En tant que **comptable**,
je veux **que la facture et l'avoir imprimés montrent le net, la TVA par taux (avec sa base) et le brut, et portent la
mention légale qu'appelle le code d'une ligne (exportation, prestation à l'étranger, exonérée, exclue)**,
afin que **le document remis au client soit conforme (art. 26 LTVA) et prouve l'exonération ou le lieu de la
prestation, sans que je l'écrive à la main**.

## Contexte

- Droit : art. 26 LTVA (mentions de la facture : taux et montant de TVA ; exonération) ; plan des factures, point 3
  (mentions par code), point 2 (numéro TVA du client), point 1 (pays), point 7 (une facture importée garde son PDF
  d'origine : hors périmètre) ; décision du 2026-12-06 (pied : net, TVA par taux, brut).
- PDF : `crates/kesh-qrbill/src/pdf.rs` — récapitulatif `recap_lines` (`pdf.rs:2152` : sous-total HT, une ligne
  « TVA x % » par taux sans sa base, arrondi, total), réserve de hauteur `plancher_des_lignes` (~l. 752) et contrôle
  de capacité (Epic 49), `generate_credit_note_pdf` (`:232`) ; données `InvoicePdfData` (`types.rs:120`, `vat_lines`
  issues de `vat_breakdown_by_rate`, commentaire l. ~149), `InvoiceVatLinePdf` (`types.rs:224`), `QrBillI18n`
  (`:237`). Assemblage : `crates/kesh-api/src/routes/invoice_pdf_service.rs`, `invoice_pdf.rs`,
  `issued_invoice_pdf.rs` (PDF figé, `invoices.pdf_language`, `pdf_frozen_at`).
- Registre : C-0-9 (langue des mentions = langue du document, `pdf_language`) ; 85-3 (`pied`) ; 85-4a (codes des lignes,
  `supply_country`, `customer_vat_number`).

## Acceptance Criteria

### Le pied

1. **AC-1** — Le récapitulatif du PDF devient le pied de 85-3 : *Net* (`Pied.net`), par taux non nul une ligne
   *TVA x,x % sur CHF base : CHF montant* (`TauxPied.net`, `TauxPied.tva`), *Brut* (`Pied.brut`), *Arrondi* (si non nul
   au centime, règle actuelle), *Total*. Données : `InvoicePdfData` porte le `Pied` (ou ses champs) au lieu de
   `subtotal_ht`/`vat_lines` calculés à part ; plus aucun calcul de TVA dans `kesh-qrbill` ni dans l'assemblage
   (DRY). La QR porte `Pied.total` (inchangé pour une pièce `per_line`).
2. **AC-2** — Pièces `per_line` existantes : un PDF régénéré montre les **mêmes montants** qu'avant (la base par taux
   et le brut sont des lignes ajoutées, le total ne bouge pas) ; un **PDF figé** n'est jamais réécrit (il fait foi) :
   seule une génération neuve (brouillon, première émission, régénération explicite existante) suit le format neuf.
3. **AC-3** — Capacité : la réserve de hauteur compte les lignes neuves du pied (base par taux, brut, mentions) ; le
   contrôle de capacité (Epic 49) refuse comme aujourd'hui une facture qui ne tient pas — test aux limites.

### Les mentions

4. **AC-4** — Une **mention** par catégorie présente sur le document, imprimée une fois sous le pied, déterminée par le
   **chiffre** (`form_box`) et le **genre** du code des lignes, jamais par son nom :
   - 220 (exportation et autres prestations exonérées) : « Exportation ou prestation exonérée de la TVA suisse (art. 23
     LTVA) » ;
   - 221 (prestation fournie à l'étranger) : « Prestation fournie à l'étranger, non soumise à la TVA suisse » ; et, si
     le client a un **numéro TVA** et un **pays de l'UE** (liste des 27 États tenue en constante nommée,
     `kesh-core`), « Autoliquidation par le destinataire (reverse charge) » — mention **marquée « à confirmer »** au
     manuel (art. 226 de la directive non relu : plan, « À vérifier ») ;
   - 230 (exclue sans option) : « Prestation exclue du champ de l'impôt (art. 21 LTVA) » ;
   - 225 (procédure de déclaration) : « Transfert selon la procédure de déclaration (art. 38 LTVA) ».
   Les textes exacts vivent dans les catalogues (quatre locales) et sont relus contre les sources de droit à la revue ;
   l'association chiffre → clé est une table unique en `kesh-core` (testée exhaustive sur les chiffres fixes des codes
   de vente). Ligne sans code (pièce non codée) : aucune mention, comportement actuel.
5. **AC-5** — **Client** : sous l'adresse du destinataire, *N° TVA : …* si `customer_vat_number` (facture validée) ou, pour
   un brouillon, le `vatNumber` courant du contact ; le pays est déjà dans l'adresse (aucune ligne de plus).
6. **AC-6** — **Langue** : mentions et libellés du pied dans la langue du document (`pdf_language`, règle existante de
   la facture ; registre C-0-9) ; l'avoir suit sa règle existante (lue au code).
7. **AC-7** — Avoir : même pied et mêmes mentions, montants de l'avoir (règle de sa facture, 85-5).

### i18n, manuel, captures, tests

8. **AC-8** — i18n quatre locales des libellés du pied et des mentions (catalogues des PDF) ; garde de couverture des
   clés existante.
9. **AC-9** — Manuel FR (facturation : le PDF) : pied, mentions et leur condition, mention d'autoliquidation « à
   confirmer », numéro TVA du client ; captures.
10. **AC-10** — Captures (pages rendues en PNG, hors dépôt `kesh-gate-logs/epic-tva/epic-85/e856/`) : facture à deux
    taux ; exportation ; prestation à l'étranger à un client UE avec numéro TVA ; avoir.
11. **AC-11** — Tests : texte extrait du PDF (`pdftotext` aplati, comme les tests existants, ou extraction interne) —
    pied (net, base par taux, brut, total), chaque mention selon le chiffre, autoliquidation seulement avec numéro TVA
    et pays UE, aucune mention sans code, PDF d'une pièce `per_line` aux mêmes montants, capacité aux limites, langue
    du document. **Mutations** : (M1) mention choisie par nom de code → test d'un code renommé rouge ; (M2) TVA
    recalculée dans `kesh-qrbill` → test de parité avec `pied` rouge.

## Tâches

- [ ] T1 — Tests d'abord.
- [ ] T2 — `InvoicePdfData` porte le pied ; assemblage depuis `pied`.
- [ ] T3 — Rendu du pied, mentions, numéro TVA, réserve de hauteur.
- [ ] T4 — i18n, manuel, captures.

## Dépendances

- **85-3** (`pied`, `Pied`, `TauxPied`), **85-4a** (codes des lignes, `supply_country`, `customer_vat_number`,
  `vatNumber`), **85-5** (avoir codé, règle de la facture). Epic 49 (capacité du PDF).

## Dev Notes

- Modules : `kesh-qrbill` (rendu, types), `kesh-api` (assemblage, PDF figé), `kesh-core` (table chiffre → mention, liste
  UE), `kesh-i18n`, manuel. Quatre modules.
- Recoupement : #957 (PDF figés, partie paiement) n'est pas traité ici.

## Choix autonomes et questions produit

- **C-6-1** — Une mention par catégorie présente, sous le pied, plutôt qu'à chaque ligne : lisible, et l'art. 26 n'exige
  pas la répétition.
- **C-6-2** — Langue des mentions = langue du document (registre C-0-9).
- **C-6-3** — Liste des États de l'UE en constante nommée et datée (`kesh-core`), corrigée en un endroit.
- **Q-6-1** — Texte exact de la mention d'autoliquidation (directive, art. 226) : tranché provisoirement par le texte
  ci-dessus, marqué « à confirmer » au manuel ; constante corrigeable sans migration.

## Notes de version

- La facture et l'avoir imprimés montrent le net, la TVA par taux avec sa base et le brut, la mention d'exonération ou
  de prestation à l'étranger qu'appelle le code d'une ligne, et le numéro TVA du client. Les PDF figés ne changent pas.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
