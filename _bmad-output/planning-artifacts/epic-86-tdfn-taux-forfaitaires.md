# Epic 86 — TDFN et taux forfaitaires

*Kickoff du 2026-12-10.* Ex-TVA-6 de la conception de la TVA opposable. Branche `epic/tva-6-tdfn`, partie de la tête
de `epic/tva-4-depots` (`75f6a73c5` : Epics 81, 82, la partie « gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b et les
stories 84-1 à 84-5 de l'Epic 84). **Préparation seulement** : fiches et validations. Le développement suit la fin
des Epics 84 et 85 ; la branche reprend alors leurs têtes (C-0-1). L'epic n'entre dans `main` que terminé.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0 (principes), § 1.1 (codes,
`activity_id`, équivalences), **§ 1.4** (activités et taux nets), § 1.6 (documents), § 2.1 à **§ 2.3** (réglages par
année, contrôles, écritures de transition), § 3.1 (formulaire « en TDFN et en taux forfaitaire »), § 5 (XML,
`simpleTaxRateMethod`), § 6.3 (écriture de décompte en TDFN), § 9, § 11 (risque 3), **§ 12 section *TVA-6***,
l'addendum du 2026-12-05 (codes lisibles, juridiction : filtre `CH` en TDFN) — et ses notes de droit (art. 36, 37
LTVA ; art. 78 à 82, 86, 97 à 100 OTVA ; Info TVA 12). Les fiches recopient ce qu'elles en retiennent : elles font
foi pour le développement.

**Type de release** : `b` — **une migration** (DDL seul, non breaking, `kesh_version_min_required` inchangé) et
⚠️ **des changements de contrat de l'API** (§ *Contrat de l'API* ci-dessous). L'epic sort après les Epics 81 à 85, ou
avec eux.

**Taille** : epic de **fonctionnalité nouvelle** (deux méthodes de décompte), **dix stories, solde compris** (après C-0-16 à C-0-18 : 86-1, 86-4 et 86-5a découpées, 86-6, 86-7 et 86-8 sorties) — au-delà
des six de la règle des epics de correction, comme le permet le § *Travailler à plusieurs développeurs* à condition de
le dire au kickoff ; dans la borne de dix fixée pour la TVA. Le découpage serveur, puis écran, est fait au kickoff.

## Ce qui existe déjà sur la branche (lu au code, 2026-12-10)

- **Réglages par année** (Epic 81, 81-3) : `vat_years.method` admet `effective`, `net_tax_rate`, `flat_rate` ; les
  contrôles du § 2.2 de la conception sont posés (`crates/kesh-core/src/accounting/vat_settings.rs` : périodicités
  par méthode, `NET_TAX_RATE_TOO_EARLY`, `NET_TAX_RATE_THRESHOLDS`, `FLAT_RATE_TOO_SHORT`,
  `FLAT_RATE_PERIODICITY_UNCONFIRMED`, `NEW_REGISTRANT_NET_TAX_RATE`, taux forfaitaire refusé hors `Association`).
  **L'epic ne refait pas ces contrôles.**
- **Codes** (81-1) : `vat_codes.valid_net_tax_rate`, `valid_flat_rate`, équivalences par méthode
  (`vat_code_equivalences`). Le jeu suisse n'a **aucun code de vente valide en TDFN** (`TVA`, `TVARED`, `TVAHEB`,
  `DIMCP*` sont `effective` seulement ; `codes-tva-final.md` : « Codes TDFN : définis par l'Epic 86 »).
- **Ligne codée** (81-4) : en TDFN et en taux forfaitaire, une ligne `tax` d'un code `CH` est déjà refusée
  (`vat_lines.rs`, rang 5, `TaxLineNotAllowed`).
- **Assistant** (82-1) : en TDFN et en taux forfaitaire, base TVA comprise et aucune ligne de TVA
  (`vat_assistant.rs`, règle 2).
- **Formulaire** (83-1) : refusé hors effective (`409 VAT_FORM_UNAVAILABLE`, motif `method_not_served`,
  `vat_form.rs`).
- **XML** (83-5a) : la crate `kesh-vat` écrit déjà `simpleTaxRateMethod` (`SimpleTaxRateMethod`,
  `ActivityTurnover`, `ActivityId`, variantes `NetTaxRate` et `FlatTaxRate`, codes d'activité techniques
  `T0001`-`T0020`) ; la route `…/xml` (83-5b, `services/vat_xml.rs`) ne construit que `effectiveReportingMethod`.
- **Dépôts** (Epic 84) : `vat_returns.method` admet les trois méthodes (instantané) ; « Comptabiliser et payer »
  (TVA-4.3, #397) est **un epic à part**, accepté par le mainteneur (C-0-3 de l'Epic 84) — `settlement_entry_id`
  déclaré, jamais écrit.

## Principes retenus de la conception

1. **Générique** : les trois méthodes réglées par année ; toutes les périodicités admises par méthode ; convenu et
   reçu (le reçu reste servi par l'Epic 87 : le formulaire garde son refus `consideration_not_served` jusque-là) ;
   aucune règle propre à un utilisateur ; aucun nom de code du jeu suisse en dur dans le code de production.
2. **La ligne de vente porte un code d'activité, en rôle `base`, pour le montant TVA comprise ; aucune ligne de TVA.**
   L'impôt se calcule au décompte (base TVA comprise × taux net de l'année) et s'écrit une fois, à la
   comptabilisation.
3. **Un code n'est pas un taux** : un code d'activité dit l'activité (`activity_id`) et le taux **légal affiché** sur
   la facture (`rate_category`) ; le taux net se lit dans `vat_net_rates` pour l'année de la ligne.
4. **Signaler, jamais bloquer, sauf certitude** : la part d'une activité au-delà de 10 % sans taux propre et la
   caducité d'un taux avertissent ; une ligne d'activité sans taux net pour son année avertit à la saisie et rend le
   formulaire de la période non calculable (avertissement bloquant qui nomme l'activité) ; seul l'impossible se refuse
   (code technique dont le taux ne correspond pas à la norme, ligne de TVA en TDFN, taux forfaitaire hors
   `Association`, taux net figé par un décompte déposé).
5. **Kesh propose, l'utilisateur confirme** : les codes d'activité et leurs équivalences sont proposés à la création
   d'une activité ; les écritures de transition (art. 79 et 81 OTVA) sont proposées, jamais passées d'office.
6. **Les constantes de droit non confirmées** se nomment, se documentent et se testent **dans `kesh-vat`, en un seul
   endroit** (module `kesh_vat::droit`, registre `CONSTANTES_A_CONFIRMER`) ; `kesh-core` les lit, sans second
   littéral (C-0-6).

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Migration** (86-1a, une seule) : `crates/kesh-db/migrations/20261218000001_vat_activities.sql` (horodatage choisi
au-delà des migrations attendues de l'Epic 85 ; l'ordre se recontrôle à l'intégration, et le nom ne change plus après
une première application, P8).

- **`vat_activities`** — les activités de la société : `id`, `company_id`, `activity_number` (`VARCHAR(5)`, l'élément
  `activityID` d'eCH-0217 : cinq chiffres, ou un code technique `T` suivi de quatre chiffres, contrôlé à l'octet),
  `label`, `active`, `version`, `created_at`, `updated_at` ; unique `(company_id, activity_number)`. Une activité
  employée par un code ne se supprime pas : elle se désactive.
- **`vat_net_rates`** — le taux de l'année tel que l'AFC l'applique : `id`, `company_id`, `activity_id`, `year`
  (année civile, comme `vat_years`), `method` (`net_tax_rate`, `flat_rate` : les deux valeurs déclarées d'emblée),
  `rate` (`DECIMAL(5,2)`, en pour-cent, `> 0` et `≤ 100`), `own_rate` (booléen : taux propre accordé à l'activité,
  ou taux d'une autre activité que l'AFC lui applique — C-0-8), `granted_on` (date de la décision, facultative),
  `afc_reference` (facultative), `version`, `created_at`, `updated_at` ; unique `(activity_id, year)`.
- **`vat_codes.activity_id`** — `BIGINT NULL`, clé étrangère vers `vat_activities` (`ON DELETE RESTRICT`), index.
  Un code qui porte une activité est un **code d'activité** : genre `sale`, chiffre `NULL`, catégorie de taux
  obligatoire (le taux légal affiché), méthodes de validité ⊆ {`net_tax_rate`, `flat_rate`}, juridiction `CH`,
  part déductible 100. Règle dans `kesh-core` (`valider_code`), pas en `CHECK`.

**Codes proposés** : à la création d'une activité, Kesh propose un code d'activité au taux légal normal — code court
`ACT<numéro d'activité>` (par exemple `ACT12345`), suffixes `RED` et `HEB` pour les catégories réduite et spéciale,
libellé « Ventes — <libellé de l'activité> » — et, pour la méthode de l'activité, l'équivalence du code de vente
suisse de même catégorie vers ce code (et l'inverse vers la méthode effective). L'utilisateur confirme, renomme ou
refuse (C-0-9).

**Refus** (codes stables) : `400 VAT_ACTIVITY_INVALID` (numéro, libellé), `409 VAT_ACTIVITY_IN_USE` (suppression
d'une activité employée), `400 VAT_NET_RATE_INVALID` (taux hors bornes, méthode hors liste),
`400 VAT_NET_RATE_TECHNICAL_MISMATCH` (code technique `T…` et taux différent de la norme — certitude, la norme
refuse le XML), `409 VAT_NET_RATE_FROZEN` (taux net d'une année dont un décompte déposé compte une ligne de
l'activité — symétrique de `VAT_RATE_FROZEN` de l'Epic 84), `400 VAT_CODE_ACTIVITY_RULES` (code d'activité qui viole
la règle ci-dessus ; nom définitif à la fiche 86-1a si le refus existant des règles de code le couvre déjà).

**Avertissements** (codes stables, jamais bloquants à la saisie) : `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` (part de
l'année au-delà du seuil, taux non propre), `VAT_NET_RATE_LAPSED` (taux propre sous le seuil trois périodes de suite),
`VAT_NET_RATE_MISSING` (ligne d'activité sans taux net pour son année ; **bloquant au formulaire**, avertissement à
la saisie), `VAT_NET_RATE_METHOD_MISMATCH` (taux net d'une autre méthode que celle de l'année).

**Routes** : `GET|POST /api/v1/vat-activities`, `GET|PUT|DELETE /api/v1/vat-activities/{id}`,
`GET /api/v1/vat-activities/{id}/net-rates`, `PUT /api/v1/vat-activities/{id}/net-rates/{year}`,
`DELETE /api/v1/vat-activities/{id}/net-rates/{year}` (si rien ne la fige), `GET /api/v1/vat-activities/shares?year=`
(parts et avertissements) ; `vat-codes` accepte et rend `activityId` ; `GET /api/v1/vat-settings/years/{year}/transitions`
(écritures de transition proposées, ex-86-8, sortie vers l'Epic 87 — C-0-17 ; la route se crée avec elle). Les fiches précisent formes, rôles et refus.

**Audit** : `vat_activity.created`, `vat_activity.updated`, `vat_activity.deleted`, `vat_net_rate.set`,
`vat_net_rate.deleted`.

**Constantes de droit** (`kesh_vat::droit`, 86-1a ; registre `CONSTANTES_A_CONFIRMER`) : `SEUIL_PART_ACTIVITE_PCT`
(10, art. 86 al. 1 OTVA, état 2025), `PERIODES_AVANT_CADUCITE` (3, art. 86 al. 4 OTVA), et les constantes de chaque
story qui en ajoute (chiffres TDFN depuis 2025 — 86-5a1 ; périodicités du taux forfaitaire — ex-86-6 ; période et chiffre
des corrections de transition — ex-86-8, Epic 87).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 86-1a — Activités et taux nets, le domaine | migration (deux tables, `vat_codes.activity_id`) ; entités et dépôts `kesh-db` ; règles `kesh-core` (activité, taux net) ; module `kesh_vat::droit` et ses constantes ; `.keshbackup` (inventaire, absences admises), P5-P7, squash, `sha384` | — | **oui** | Epic 81, Epic 83 (83-5a : `kesh-vat`) |
| 86-1b — Activités et taux nets, les routes | routes `vat-activities` et taux nets ; `activityId` sur `vat-codes` et règle du code d'activité (`valider_code`, C-1-17) ; codes et équivalences proposés puis confirmés ; audit, RBAC ; `docs/api-external.md` | — | non | 86-1a |
| 86-2 — Activités et taux nets, l'écran | *Paramètres → TVA → Activités* (liste, création, taux par année, désactivation) ; code d'activité au sélecteur de code (Epic 82) et à l'écran des codes ; acceptation des codes proposés ; manuel ; captures ; E2E | — | non | 86-1b |
| 86-3 — Saisie en TDFN et parts des activités | proposition d'un code d'activité à la saisie (code du compte, équivalence de méthode) ; contrôles de la ligne d'activité (TVA comprise, sans ligne de TVA ; acquisitions et corrections en rôle `base`) ; `VAT_NET_RATE_MISSING` averti ; parts des activités et avertissements des 10 % et de la caducité (route `…/shares`, affichage à l'écran des activités et au formulaire d'écriture) ; recodage (82-3) en TDFN par l'équivalence | — | non | 86-1a, 86-1b, 86-2 |
| 86-4a — Documents en TDFN, côté serveur | facture client comptabilisée TVA comprise contre le code d'activité, sans ligne de TVA ; avoirs et soldes de même (forme de la vente) ; facture fournisseur sans impôt préalable ; articles proposant le code d'activité ; inventaire clos des chemins qui écrivent un document | — | non | 86-1a, **Epic 85** (5.2 à 5.5) |
| 86-4b — Documents en TDFN, l'écran | taux légal affiché, avis de la méthode aux formulaires de facture, d'avoir, de solde et de facture fournisseur ; i18n ; manuel ; captures ; E2E | — | non | 86-4a, 86-2 |
| 86-5a1 — Formulaire et XML TDFN, côté serveur | calcul `kesh-core` par activité (chiffre 200 TVA comprise, chiffres par activité × taux net, acquisitions, 415, 500/510) ; formulaire servi en TDFN (refus `method_not_served` levé pour `net_tax_rate`) ; concordance de période ; `simpleTaxRateMethod` (variante `NetTaxRate`) à la route `…/xml` ; instantané TDFN et sa conversion | — | non | 86-1a, 86-3, Epic 83, Epic 84 |
| 86-5a2 — Dépôt TDFN, côté serveur | dépôt, brouillon périmé, rectificatif et concordance annuelle de l'Epic 84 en TDFN ; `409 VAT_NET_RATE_FROZEN` | — | non | 86-5a1, Epic 84 |
| 86-5b — Formulaire TDFN, l'écran | écran du formulaire par activité, détail des lignes comptées, PDF et CSV, avertissements (taux manquant, parts) ; dépôt depuis l'écran (Epic 84) sans changement ; manuel ; captures ; E2E | — | non | 86-5a1, 86-5a2, 86-3 |
| 86-9 — Solde | dette des stories de l'epic (plafond ci-dessous) ; manuel et `docs/api-external.md` relus d'un tenant ; notes de version assemblées | — | non | toutes |

**Hors de l'epic** :
- **Les taux forfaitaires** (ex-86-6, associations) : sortis vers un epic de suite par C-0-18 ; le formulaire d'une
  année au taux forfaitaire reste non servi (`method_not_served`) à la sortie de l'Epic 86, et le reste de l'epic
  est écrit pour que la méthode s'y branche sans reprise. Sa fiche reste sur la branche, statut `moved`.
- **Les transitions de méthode** (ex-86-8, conception § 2.3, art. 79 et 81 OTVA) : sorties vers l'Epic 87, qui porte
  la transition convenu ↔ reçu (C-0-17) ; sa fiche reste sur la branche, statut `moved`.
- **L'écriture de décompte en TDFN et en taux forfaitaire** (ex-86-7, conception 6.3) : sortie vers l'epic
  « Comptabiliser et payer » (`epic/tva-4b-comptabiliser`) par C-0-16 ; sa fiche reste sur la branche, statut `moved`.
- **Les débiteurs et créanciers au changement de méthode** (art. 79 al. 4, art. 81 OTVA) : en contre-prestations
  convenues, la créance et la dette ont déjà été déclarées au taux de leur période, et rien n'est à corriger
  (*déduit*) ; en contre-prestations reçues, la correction suit l'Epic 87, qui sert le reçu (transition convenu ↔ reçu,
  art. 106-107 OTVA) — C-0-10.
- **Le changement de taux net en cours d'année** (art. 81 al. 2 OTVA) : le taux est annuel (`vat_net_rates.year`,
  conception § 1.4). Limite écrite au manuel ; issue ouverte par 86-1b (« on trace toujours »).
- **Les collectivités publiques et les fondations** au taux forfaitaire (non modélisées par `org_type`) : limite
  écrite, issue ouverte par la fiche ex-86-6 (epic de suite).
- **Les stocks au changement de méthode** (`droit-tva.md` § 11.7) : à confirmer ; la fiche ex-86-8 l'écrit comme limite.

**Ordre de développement** : 86-1a, 86-1b, 86-2, 86-3, puis 86-5a1, 86-5a2, 86-4a et 86-4b (après la fin de
l'Epic 85), 86-5b, 86-9. Les fiches se
valident en parallèle ; le développement va l'un après l'autre (un seul travail lourd sur la station).

## Contrat de l'API

| Changement | Nature |
|---|---|
| Routes neuves `/api/v1/vat-activities…` (activités, taux nets, parts) ; `activityId` facultatif sur `vat-codes`  | ajouts |
| ⚠️ `GET …/vat-periods/:year/:period/form`, `…/concordance`, `…/xml`, la concordance annuelle et `vat-returns` servent une année en TDFN (86-5a1, 86-5a2) : `200` au lieu de `409 VAT_FORM_UNAVAILABLE` (`method_not_served`) ; la réponse du formulaire porte la méthode et les chiffres par activité. Le motif `method_not_served` reste rendu pour le taux forfaitaire (ex-86-6, epic de suite) | `b` |
| ⚠️ Une facture, un avoir, un solde ou une facture fournisseur daté d'une année en TDFN ou en taux forfaitaire s'écrit TVA comprise, sans ligne de TVA (86-4a) | `b` |
| ⚠️ `409 VAT_NET_RATE_FROZEN` (86-5a2) : un taux net qui couvre une ligne comptée par un décompte déposé ne se modifie plus | `b` |
| ⚠️ `vat-codes` : une vente imposable de code suisse valide en TDFN ou en taux forfaitaire sans activité est refusée à la création et à l'élargissement de ses méthodes (`400 VALIDATION_ERROR`, 86-1b, C-1-7, C-1-11) ; un code employé ne change plus d'activité (`409 VAT_CODE_IN_USE` étendu) | `b` |
| ⚠️ Documents d'une année au taux net : une ligne de vente sans code est refusée (`VAT_CODE_REQUIRED`, 86-4a) ; raisons neuves de `VAT_DOCUMENT_NOT_CODED` | `b` |
| ⚠️ Méthode effective : une ligne d'un code d'activité devient un avertissement bloquant du formulaire (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, 86-5a1) ; l'affichage des taux suit la règle du mainteneur (« 8,1 % », C-0-27) ; l'export CSV du formulaire gagne une colonne `Activité` (86-5b) | `b` |
| Refus neufs des routes neuves (`VAT_ACTIVITY_*`, `VAT_NET_RATE_*`) | ajouts |

`docs/api-external.md` suit chaque story serveur (Kesh n'a pas de description OpenAPI). Le serveur MCP n'expose pas ces
routes (rien à vérifier au-delà de la liste des routes exposées, que 86-1b relit).

## Dépendances envers d'autres epics

- **Epic 85 — Les documents codés** (branche `epic/tva-5-documents`, fiche d'epic pas encore écrite au kickoff) :
  86-4a et 86-4b supposent les documents codés (articles et factures client — 5.2 ; avoirs — 5.3 ; soldes — 5.4 ; factures
  fournisseur — 5.5) : `vat_code_id` sur les lignes de document, ordre de proposition du code, écriture de lignes
  codées à la validation, `prices_include_vat` recopiée. **Partage attendu** : l'Epic 85 écrit les documents en
  méthode effective et, pour une date en TDFN ou en taux forfaitaire, **refuse** la validation (ou la laisse au
  comportement que sa fiche fixe) sans écrire de ligne de TVA codée ; 86-4a lève ce cas. Si l'Epic 85 traite déjà la
  TDFN (conception, 5.2 : « TDFN et reçu respectés à la date »), 86-4a se réduit à ce qu'il laisse, et sa fiche le
  recontrôle à l'étape 0 (C-0-3).
- **Epic 84** : dépôt, gel, rectificatif, concordance annuelle — 86-5a1 et 86-5a2 y branchent la TDFN sans migration (valeurs
  déclarées par 84-1).
- **Epic « Comptabiliser et payer »** (TVA-4.3, #397, branche `epic/tva-4b-comptabiliser`) : il reçoit l'écriture de
  décompte en TDFN et en taux forfaitaire (ex-86-7, C-0-16), sur l'instantané TDFN de 86-5a1.
- **Epic 87 — Contre-prestations reçues** : TDFN et reçu combinés (art. 82 OTVA) restent non servis jusqu'à lui
  (`consideration_not_served`) ; corrections des débiteurs et créanciers au changement de méthode en reçu.
- **Epic 88 (partie « prix TTC », 8.3)** : sans effet sur la TDFN, qui comptabilise toujours TVA comprise ; une
  facture saisie hors TVA en TDFN se comptabilise à son montant TVA comprise (86-4a).

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic (LOW de revue hors périmètre, constats tracés pendant l'epic).
Le reste s'ouvre en issue (« on trace toujours »). Les issues de limite ouvertes par 86-1b n'entrent pas dans
ce plafond : ce sont des limites de la conception, non des dettes.

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff : pas d'accès à GitHub pour ce travail. Demandée au mainteneur dans le message de
début ; si elle arrive, 86-9 en prend une ou deux parmi les P3 et P4 des écrans de TVA (réglages, codes), du
formulaire d'écriture et de la crate `kesh-vat`.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `test-schema/`, `migrations.sha384`, `docs/migrations-idempotence-audit.md` | 86-1a | tout epic à migration (84, 85, 87, 88) ; compteurs recomptés après fusion ; ordre des horodatages contrôlé à l'intégration |
| `crates/kesh-vat/src/` (module neuf `droit.rs`, `checks.rs`) | 86-1a, 86-5a1 | 83 |
| `crates/kesh-core/src/accounting/vat_codes.rs` (`valider_code`), `vat_settings.rs` (constantes lues de `kesh-vat`) | 86-1a (constantes), 86-1b (`valider_code`) | 81 |
| `crates/kesh-core/src/accounting/vat_lines.rs`, `vat_assistant.rs`, `vat_recoding.rs` | 86-3 | 81, 82, 85 |
| `crates/kesh-core/src/accounting/vat_form.rs`, `vat_concordance.rs`, `vat_annual.rs`, `vat_returns.rs` | 86-5a1, 86-5a2 | 83, 84 |
| `crates/kesh-api/src/services/formulaire_tva.rs`, `vat_xml.rs`, `concordance_tva.rs`, `concordance_annuelle.rs`, `depots_tva.rs` | 86-5a1, 86-5a2 | 83, 84, « Comptabiliser et payer » |
| `crates/kesh-api/src/routes/vat_codes.rs`, `vat_settings.rs`, routes neuves `vat_activities.rs` | 86-1b | 81 |
| `crates/kesh-db/src/repositories/{invoices,credit_notes,invoice_settlements_write,supplier_invoices}.rs` | 86-4a | **85**, 87 ; 54, 67, 70, 72 |
| `crates/kesh-api/src/routes/admin_backup*`, `crates/kesh-db/src/backup.rs`, `post_restore.rs` | 86-1a | 84, 85, 87, 88 ; 41, #1609 |
| `crates/kesh-api/src/lib.rs` (registres de routes), `audit_route_registry.rs`, `audit_labels.rs` | 86-1b | 82, 83, 84, 85 |
| `frontend/src/routes/(app)/settings/vat/`, `vat-codes/`, `frontend/src/lib/features/vat-settings/`, `vat-codes/`, sélecteur de code (82) | 86-2 | 81, 82 |
| `frontend/src/lib/features/vat-form/`, `vat-returns/` | 86-5b | 83, 84 |
| formulaire d'écriture (`frontend/…/journal-entries/`), formulaires de facture, d'avoir, de facture fournisseur, articles | 86-3, 86-4a, 86-4b | 82, **85**, 88 ; 70, 72 |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | 81 à 88 : un bloc par story, compteur recompté |
| `docs/manual/fr/user-manual.tex` (chapitre TVA), `admin-manual.tex`, `docs/api-external.md` | toutes | 81 à 88 ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* En tête : ⚠️ sauvegarde complète avant la
mise à jour (migration) ; ⚠️ changements de contrat de l'API (formulaire, XML et dépôts servis en TDFN, le taux
forfaitaire restant non servi ; documents d'une année en TDFN écrits TVA comprise ; `409 VAT_NET_RATE_FROZEN`).

## Décisions du mainteneur

- Conception (2026-12-03) et décisions transmises au kickoff : conception générique pour toutes les méthodes, réglées
  par année (effective, TDFN, taux forfaitaires pour les associations), convenu ou reçu, périodicités ; le code TVA est
  copié sur la ligne ; codes et taux distincts ; les décomptes déposés gèlent leurs écritures (Epic 84) ; le XML suit
  eCH-0217 (Epic 83, `simpleTaxRateMethod` pour la TDFN) ; signaler, jamais bloquer, sauf certitude (avertir des 10 %
  et de la caducité, sans bloquer).

## Choix du kickoff (orchestrateur)

Reportés au registre `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` : C-0-1 (branche et reprise
des Epics 84 et 85), C-0-2 (une seule migration), C-0-3 (partage avec l'Epic 85), C-0-4 (écriture de décompte et
l'epic « Comptabiliser et payer »), C-0-5 (dix stories), C-0-6 (constantes de droit dans `kesh-vat`), C-0-7 (taux
annuel), C-0-8 (`own_rate`), C-0-9 (codes d'activité proposés), C-0-10 (débiteurs et créanciers), C-0-11 (formulaire
en reçu) ; après les fiches : C-0-12 à C-0-17 (découpage de 86-1 et de 86-4, sortie de 86-7 et de 86-8).
