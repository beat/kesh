# Epic 87 — Contre-prestations reçues, périodes et acomptes

*Kickoff du 2026-12-10.* Ex-TVA-7 de la conception de la TVA opposable (numéro 87 de la suite TVA, Epics 81 à 88).
Branche `epic/tva-7-recu`, partie de la tête de `epic/tva-4-depots` (`75f6a73c5` : Epics 81, 82, 88-gels, une partie
de l'Epic 83, stories 84-1 à 84-5). **L'epic dépend de l'Epic 85** (documents codés, préparé en parallèle sur
`epic/tva-5-documents`) et de l'**Epic TVA-4b** (comptabiliser et payer, `epic/tva-4b-comptabiliser`) : ces deux
branches se reprennent dans celle-ci avant le développement des stories qui en dépendent. L'epic n'entre dans `main`
que terminé, après les Epics 84, 85 et TVA-4b, ou avec eux.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0, **§ 1.5** (contre-prestations
reçues, comptes différés), § 1.6, § 2.1 et **§ 2.3** (transition convenu ↔ reçu), § 3.1, § 3.2 (concordance : comptes
différés), **§ 3.3** (échéancier), § 6.3 (acomptes, `vat_instalments`), § 9, § 11 (risque 6 : le mode reçu touche les
chemins de règlement), § 12 section *TVA-7* — et ses notes de droit (art. 39 LTVA et art. 106-107 OTVA ; art. 35,
35a, 71, 72, 86, 86a, 87 LTVA ; Info TVA 15 ; art. 10 LTVA, seuil de libération). Les fiches recopient ce qu'elles en
retiennent : elles font foi pour le développement.

**Type de release** : `b` — **une migration** (DDL seul, non breaking, `kesh_version_min_required` inchangé) et
⚠️ **un changement de contrat de l'API** : **pour une date d'une année réglée en contre-prestations reçues**, l'écriture
d'une facture client, d'un avoir ou d'une facture fournisseur validés change (base et TVA en rôles différés, TVA sur
le compte différé), et l'écriture d'un règlement ou d'un paiement porte des lignes de transfert vers le compte de TVA.
Rien ne change pour une année en convenu (le cas de toutes les sociétés à la mise à jour : aucune année n'est en reçu
sans réglage explicite) — *nuancé le 2026-12-10 après les validations : même en convenu, `computedAmountDue` d'un décompte annuel devient le reste à payer après acomptes payés (87-5a) ; 87-3a ajoute `409 VAT_TRANSITION_POSTED_FOR_PIECE` et n'émet plus `TRANSITION_ENTRIES_NOT_PROPOSED` pour un changement de mode ; les refus neufs de 87-2a, 87-2b, 87-3a et 87-5a, les avertissements `VAT_CALENDAR_*`, `VAT_INSTALMENT*`, et les refus déjà connus qu'un règlement en reçu peut désormais rendre (`VAT_PERIOD_FILED`, `ACCOUNT_FROZEN`, `CONFIGURATION_REQUIRED`…) sont listés par 87-6 (AC-9, AC-11, AC-14, C-6-9)*. Routes neuves : acomptes, échéancier, transitions.

## Principes retenus de la conception

1. **Le grand livre reste la seule source** : en reçu, la TVA naît au paiement (art. 39 al. 2 LTVA) ; la validation
   écrit en rôles **différés** (`base_deferred`, `tax_deferred`, TVA sur un compte de rôle `VatPayableDeferred` ou
   `VatRecoverableDeferred`), que le formulaire ne compte jamais ; chaque règlement écrit, **dans son écriture même**,
   un transfert du compte différé vers le compte de TVA, par code, au **prorata** du montant réglé.
2. **L'arrondi du prorata se règle au dernier règlement** : le solde différé de la pièce revient à zéro (risque 6).
3. **Tous les chemins de règlement** : encaissement, solde (escompte, frais, perte), lot de paiement, règlement
   groupé, annulation de rapprochement ou de règlement, facture fournisseur — l'inventaire des sites est fermé par la
   fiche, chaque site résolu ou écrit comme angle mort.
4. **Une écriture de caisse ou de banque** (vente au comptant, import de prestataire) est datée du paiement : elle
   reste en rôles ordinaires.
5. **Les transitions se proposent** (art. 106 OTVA ; art. 107 en TDFN, Epic 86) : Kesh calcule les corrections sur les
   créances et dettes ouvertes au 31 décembre, l'utilisateur confirme.
6. **L'échéancier signale**, il ne calcule pas l'intérêt moratoire (l'AFC le facture) ; le seuil de libération est
   averti, jamais imposé.
7. **Les acomptes facturés par l'AFC se saisissent**, se paient contre le compte de décompte par la proposition
   `vat_liability` de l'Epic TVA-4b, et s'imputent d'eux-mêmes sur le décompte annuel (solde du compte de décompte) ;
   Kesh avertit quand ils paraissent trop bas au regard de la révocation (Info TVA 15, ch. 2.1.5).
8. **Générique** : toutes les méthodes (reçu et TDFN combinés admis, art. 82 OTVA — la TDFN est branchée par l'Epic
   86), toutes les périodicités ; aucun code du jeu suisse en dur (genre, chiffre, juridiction, rôle de compte) ;
   signaler, jamais bloquer, sauf certitude.

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Migration** (87-5a, une seule, C-0-2) : `crates/kesh-db/migrations/20261216000001_vat_instalments.sql` —
**`vat_instalments`** : `id`, `company_id`, `year` (année de TVA), `sequence` (1 à 3 ; un seul en TDFN), `due_date`,
`amount` (positif), `rf_reference` (même contrainte de forme que `vat_returns.rf_reference`), `payment_entry_id`
(clé étrangère vers `journal_entries`, `ON DELETE RESTRICT`), `note`, `version` (verrou optimiste), `created_at`,
`created_by`, `updated_at` ; unicité `(company_id, year, sequence)`. DDL seul.

**Rôles de ligne et de compte** (déclarés par l'Epic 81, aucune migration) : `vat_role` `base_deferred`,
`tax_deferred` ; rôles de compte `VatPayableDeferred`, `VatRecoverableDeferred` (non singletons). **Choix du compte
différé** (C-0-3) : le compte actif imputable de juridiction suisse qui porte le rôle ; aucun → `400
VAT_DEFERRED_ACCOUNT_MISSING` ; plusieurs → `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (refus de certitude, à la validation
d'une pièce d'une année en reçu).

**Transfert** (87-2a, 87-2b) : lignes en rôle `tax` avec `vat_base_amount` (part de base réglée), par code, du compte
différé vers le compte de TVA (conception § 1.5) ; pour un code **sans impôt** (exonéré, exclu, hors champ, taux nul),
reclassement de la base réglée sur le compte de la base (`base_deferred` vers `base`, deux lignes de même montant et de
sens contraire, C-0-4). Le calcul pur vit dans `kesh-core` : **`vat_received`** (choix des rôles et du compte à la validation, 87-1a) et
**`vat_transfert`** (prorata, dernier règlement, reclassement, réemployé par tous les chemins de règlement, 87-2a ;
C-2a-10). Types partagés : `RestesDifferes` (vide = aucune ligne différée, distinct d'un reste nul), `ComptesTva` (un compte
par rôle), `TransfertEcrit` ; `vat_transfert` existe à la fois en `kesh-core` (calcul pur) et en `kesh-db` (lecture et
écriture) — homonymie voulue.

**Routes** : `GET /api/v1/vat-calendar?year=` (échéancier, 87-4) ; `GET /api/v1/vat-transitions/{year}` (corrections
proposées au changement de mode, 87-3a) et `POST /api/v1/vat-transitions/{year}` (confirmation) ;
`GET|POST /api/v1/vat-instalments`, `PUT|DELETE /api/v1/vat-instalments/{id}` (acomptes, 87-5a ; suppression refusée
s'il est payé). Le paiement d'un acompte passe par la proposition `vat_liability` du rapprochement (Epic TVA-4b,
tva4b-4), cible « acompte ».

**Refus** (codes stables, à préciser par les fiches) : `400 VAT_DEFERRED_ACCOUNT_MISSING`, `400
VAT_DEFERRED_ACCOUNT_AMBIGUOUS`, `409 VAT_TRANSITION_ALREADY_POSTED`, `409 VAT_INSTALMENT_PAID`, `404
VAT_INSTALMENT_NOT_FOUND` ; les refus des gels existants inchangés (`VAT_PERIOD_FILED`, `VAT_RETURN_FROZEN`, verrou de
période, exercice clos, `ACCOUNT_FROZEN`).

**Audit** : `vat_transition.posted`, `vat_instalment.created`, `vat_instalment.updated`, `vat_instalment.deleted`,
`vat_instalment.paid`, `vat_instalment.payment_cancelled`. La validation et les règlements gardent leurs actions
existantes (le détail des lignes différées y figure).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 87-1a — Reçu : validation en rôles différés, côté serveur | à la validation d'une facture client, d'un avoir et d'une facture fournisseur datés d'une année en reçu : base et TVA en rôles différés, TVA sur le compte différé (C-0-3) ; le formulaire et la concordance ne comptent pas les rôles différés (vérifié) ; refus ; `docs/api-external.md` | — | non (rôles déclarés par l'Epic 81) | Epic 85 (85-1, 85-4a, 85-5, 85-7a) |
| 87-1b — Reçu : les écrans | *Paramètres → TVA* : comptes différés montrés pour une année en reçu, avertissement s'il en manque ou s'il y en a plusieurs ; factures, avoirs, factures fournisseur : mention « TVA due au paiement » pour une pièce d'une année en reçu ; manuel ; captures ; E2E | — | non | 87-1a |
| 87-2a — Reçu : transfert au règlement des factures client | prorata par code à chaque règlement (encaissement, rapprochement, règlement groupé), solde (escompte, frais, perte : ventilation par code de l'Epic 85, 85-5), avoir imputé ; annulation d'un règlement ou d'un rapprochement (transfert inversé) ; arrondi au dernier règlement ; inventaire fermé des sites | — | non | 87-1a, 85-5 |
| 87-2b — Reçu : transfert au paiement des factures fournisseur | même mécanique pour les paiements fournisseur (rapprochement, lot de paiement, paiement marqué) et leurs annulations ; inventaire fermé des sites | — | non | 87-2a, 85-7a |
| 87-3a — Transition convenu ↔ reçu et concordance des comptes différés, côté serveur | corrections de l'art. 106 OTVA proposées sur les créances et dettes ouvertes au 31 décembre (route, calcul pur, écriture confirmée, une seule fois) ; concordance : solde des comptes différés rapproché des créances et dettes ouvertes (conception § 3.2) ; le formulaire, le XML (`formOfReporting = 2`) et le dépôt servent le reçu (levée de `ConsiderationNotServed`, C-0-10) | — | non | 87-2b |
| 87-3b — Transition et concordance des comptes différés, l'écran | proposition montrée au changement de mode de l'année (réglages) et depuis l'écran du décompte, confirmation ; écart des comptes différés à l'écran de concordance ; manuel ; captures ; E2E | — | non | 87-3a |
| 87-4 — Échéancier | route et écran : remise et paiement de chaque période (60 jours, art. 71 et 86), décompte annuel (fin février), corrections de l'exercice (période du 180e jour, finalisation au 240e, art. 72), acomptes (art. 86a) ; intérêt moratoire signalé avec sa date de départ ; seuil de libération averti (art. 10) ; manuel ; captures | — | non | TVA-4 (84-3a) |
| 87-5a — Acomptes, côté serveur | migration de l'epic (`vat_instalments`) ; routes des acomptes (saisie, modification, suppression d'un acompte non payé) ; cible « acompte » de la proposition `vat_liability` (Epic TVA-4b) ; `payment_entry_id` ; imputation : reste à payer du décompte annuel ; avertissement de révocation (moins de 50 % de l'impôt, 35 % en TDFN) ; audit ; RBAC | — | **oui** | 87-4, tva4b-4 |
| 87-5b — Acomptes, l'écran | liste et saisie des acomptes de l'année, statut payé, proposition au rapprochement, reste à payer à l'écran du décompte annuel, avertissement de révocation ; manuel ; captures ; E2E | — | non | 87-5a, tva4b-5, tva4b-6 |
| 87-6 — Solde | dette des stories (plafond ci-dessous) ; manuel et `docs/api-external.md` relus d'un tenant ; notes de version assemblées | — | non | toutes |

**Dix stories**, solde compris : la borne du lot de travail (dix au plus) ; la conception en prévoyait six, le découpage
préventif serveur puis écran (et client puis fournisseur pour le transfert) est fait au kickoff ; aucune fiche ne se
découpe davantage sans accord de l'orchestrateur. Epic de fonctionnalité nouvelle, au-delà de la borne de six,
déclaré au kickoff.

**Ordre de développement** : 87-4 peut partir le premier (il ne dépend que de l'Epic 84) ; puis, après la reprise de
l'Epic 85 : 87-1a, 87-1b, 87-2a, 87-2b, 87-3a, 87-3b ; après la reprise de l'Epic TVA-4b : 87-5a, 87-5b ; 87-6.

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic. Les LOW de revue dans le périmètre se corrigent dans la story
(règle du mainteneur du 2026-11-27) ; le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff (pas d'accès à GitHub pour ce travail) ; demandée au mainteneur dans le message de
début. Si elle arrive, 87-6 en prend une ou deux parmi les P3 et P4 des règlements, du rapprochement ou des écrans de
TVA.

## Interfaces avec les autres epics (déclarées au kickoff, recontrôlées à l'étape 0 de chaque story)

- **Epic 85** (documents codés, fiches en préparation) — ce que cet epic en attend : la validation d'une facture
  client, d'un avoir et d'une facture fournisseur écrit des **lignes codées** (`vat_code_id`, `vat_role`, `vat_group`,
  une ligne de TVA par code liée à sa base) par **une** fonction de génération partagée, où 87-1a branche le choix des
  rôles et du compte selon le mode de l'année ; la ventilation des soldes **par code** (`write_off_vat`, 85-5) ; les
  colonnes `prices_include_vat` et `vat_code_id` des documents ; le compte de TVA relu par l'avoir sur l'écriture de
  vente (85-1, #525) — en reçu, l'avoir d'une facture non réglée relit le compte **différé**. **Réalignement du 2026-12-10** (fichier `epic-85-documents-codes.md` lu après ce kickoff) : numéros de l'Epic 85 —
  85-1 avoir et solde sur le compte de la vente, 85-2 migration (`20261214000001_vat_documents.sql`), 85-3 pied,
  85-4a factures client codées, 85-5 diminutions (avoirs, soldes par code), 85-7a factures fournisseur codées ; une
  année en reçu y garde l'écriture actuelle, sans code, avec `VAT_DOCUMENT_NOT_CODED` (son C-0-4) : 87-1a lève cette
  exception pour le reçu. Si l'Epic 85 nomme ou
  découpe autrement, la fiche se réaligne à l'étape 0 et l'écrit au Change Log.
- **Epic TVA-4b** : proposition `vat_liability` du rapprochement (cible générique, tva4b-4), compte de décompte
  (`VatSettlement`), écran du décompte (tva4b-5) où s'affiche le reste à payer.
- **Epic 84** : périodes déposées et leur gel (`VAT_PERIOD_FILED`) — un transfert daté d'une période déposée est refusé
  comme toute ligne codée ; un règlement dans une période déposée rouverte suit la règle de la réouverture ; dates
  limites de la concordance annuelle (84-5), réemployées par l'échéancier.
- **Epic 83** : le formulaire (83-1) compte les lignes `tax` avec `vat_base_amount` (vérifier qu'il compte la base des
  lignes de transfert au chiffre 200 et au 3xx) et ignore les rôles différés ; la concordance (83-3a).
- **Epic 86** (TDFN) : reçu et TDFN combinés — la TDFN n'a pas de ligne de TVA ; le reclassement de la base (C-0-4) en
  reçu sert aussi à la TDFN ; l'art. 107 OTVA (transition en TDFN) est l'affaire de l'Epic 86, 87-3a lui laisse un
  point d'entrée nommé.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `test-schema/`, `migrations.sha384`, `docs/migrations-idempotence-audit.md`, inventaire du `.keshbackup` | 87-5a | 84, 85, 86, TVA-4b ; compteurs recomptés après fusion |
| `crates/kesh-db/src/repositories/{invoices,credit_notes,invoice_settlements_write,grouped_settlements}.rs` | 87-1a, 87-2a | 85 ; 54, 67, 70, 72 ; ventes externes par API |
| `crates/kesh-db/src/repositories/supplier_invoices.rs`, paiements et lots (`pain.001`) | 87-1a, 87-2b | 85 |
| `crates/kesh-core/src/accounting/` (génération des lignes codées, transfert, transition, échéancier) | 87-1a, 87-2a, 87-3a, 87-4 | 85, 86, 83, 84 |
| rapprochement (`kesh-reconciliation`, `repositories/reconciliation.rs`, annulation) | 87-2a, 87-2b, 87-5a | TVA-4b, 74 |
| `crates/kesh-db/src/repositories/vat_form.rs` (lecture des lignes codées), `crates/kesh-api/tests/services_motif.rs` | 87-4 | 83, 84 |
| `crates/kesh-api/tests/{vat_form_e2e,vat_concordance_e2e}.rs`, `crates/kesh-api/src/services/{vat_xml_tests,concordance_tva}.rs`, `crates/kesh-core/src/accounting/{vat_form,vat_settings}.rs` | 87-3a | 83, 84, 81 |
| `crates/kesh-db/src/repositories/invoice_settlements.rs`, `crates/kesh-api/src/errors.rs`, `frontend/…/invoice-cancel.ts` | 87-2a, 87-2b | 85, 54, 67 |
| `frontend/…/failed-proposal-label.ts`, `VatConcordanceSection.svelte`, `vat-concordance.types.ts`, `vat-settings/vat-settings-labels.ts` | 87-2a, 87-2b, 87-3b (et 86-8) | TVA-4b (tva4b-4, tva4b-6) |
| `crates/kesh-api/src/lib.rs` (registres), `audit_route_registry.rs`, `audit_labels.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs` | 87-3a, 87-4, 87-5a | 84, TVA-4b |
| `frontend/src/routes/(app)/settings/` (TVA), écrans de facture, d'avoir et de facture fournisseur, écran du décompte, concordance | 87-1b, 87-3b, 87-4, 87-5b | 85, TVA-4b, 84, 88 (8.3) |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | tous : un bloc par story, compteur recompté |
| `docs/manual/fr/…` (chapitre TVA), `docs/api-external.md` | toutes | tous ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* En tête : ⚠️ sauvegarde complète avant la mise
à jour (migration) ; ⚠️ changement de contrat de l'API pour les années réglées en contre-prestations reçues (écritures
de validation et de règlement) ; rien ne change en convenu.

## Décisions du mainteneur

- Conception (2026-12-03) et décisions transmises : conception générique, réglée par année ; le code TVA est copié sur
  la ligne ; un décompte déposé gèle ses écritures ; le reçu passe par des rôles différés ; signaler, jamais bloquer,
  sauf certitude.

## Choix du kickoff (orchestrateur)

Au registre `_bmad-output/implementation-artifacts/epic-87-choix-autonomes.md` : C-0-1 à C-0-9, questions Q-0-1 à
Q-0-5.
