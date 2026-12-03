# Epic TVA-1 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-1** (kickoff) — Plafond de la story de solde fixé à 4 issues. Alternative : 2 (Epic 56) ; écartée, l'epic
  porte trois migrations et un écran neuf. Réversible au kickoff suivant.

### Story tva1-3 — Réglages TVA par année (fiche du 2026-12-03)

- **C-3-1** — Migration `20261203000003_vat_settings.sql` : postérieure à celle de tva1-1a (`20261203000001`),
  `…000002` laissé libre pour une seconde migration éventuelle de tva1-1 ; **tva1-4 prend un horodatage supérieur à
  `20261203000003`**. Réversible tant qu'aucune base persistante d'un autre agent ne l'a appliquée (P8).
- **C-3-2** — `vat_registrations.vat_number` stocké **normalisé** (`CHE` + 9 chiffres, `CHECK` patron de
  `companies.ide_number`), validé par `CheNumber` (modulo 11) ; le suffixe `TVA` / `MWST` / `IVA` / `VAT` est
  d'affichage, dans la langue de l'interface. Non dérivé de `companies.ide_number` (une inscription passée peut porter
  un autre numéro ; l'IDE est facultatif) ; l'écran le pré-remplit avec l'IDE. Alternative : stocker la chaîne
  affichée `CHE-…-TVA` (écartée : comparaison et contrôle plus fragiles).
- **C-3-3** — Seules les **listes d'énumération** (`method`, `periodicity`, `consideration`, toutes leurs valeurs)
  sont en `CHECK` ; les règles croisées (périodicité selon la méthode, autorisation réservée au reçu, taux forfaitaire
  réservé aux associations, non-chevauchement des inscriptions) vivent dans `kesh-core` et l'API. Motif : un point de
  droit non confirmé (périodicité du taux forfaitaire) ne doit pas se figer dans une contrainte dont l'assouplissement
  serait breaking. `registered_to` **inclusif** (dernier jour assujetti).
- **C-3-4** — Trois natures d'avertissement : `exception` (règle calculée enfreinte : motif exigé, voie des
  exceptions de l'AFC), `to_verify` (données absentes de Kesh — seuils de chiffre d'affaires, dépôts, notification,
  historique antérieur : dit explicitement « à vérifier », sans motif), `information`. **Aucun seuil n'est calculé en
  tva1-3** (lignes codées en tva1-4, formulaire en TVA-3) : les avertissements de seuil sont tous `to_verify` jusqu'à
  ce qu'une story les calcule. Les durées minimales se calculent sur les années réglées (« période complète » = année
  réglée entièrement couverte par une inscription) ; un décompte qui bute sur une année inconnue rend `to_verify`.
- **C-3-5** — Refus « année déposée » : décidé par la fonction pure (testée avec `annee_deposee = true`), alimenté
  par le seul site `vat_settings::year_has_filed_period`, qui rend `false` jusqu'à TVA-4.1 ; une garde rougit dès
  qu'une table `vat_returns` existe alors que le marqueur `ACCROCHE-TVA-4` est encore dans la source.
- **C-3-6** — Routes dans un fichier neuf `routes/vat_settings.rs` ; `PUT /vat-settings/years/{year}` crée ou
  remplace (l'année est la clé naturelle) ; simulation par `?dryRun=true` sur les mutations (mêmes contrôles), plutôt
  qu'une route de contrôle séparée ; `GET /vat-settings/status?date=` expose la lecture de l'AC-9.
- **C-3-7** — Les deux tables entrent dans l'**export CSV global** et dans `ABSENCES_ADMISES_EPIC_37` (patron C-1-7,
  C-1-8) : une sauvegarde antérieure se réimporte, la société y est non assujettie.
- **C-3-8** — L'onboarding n'écrit **aucun** réglage par défaut : l'assujettissement se déclare ; la démonstration
  (`kesh-seed`) n'est pas touchée (un module de moins ; les captures se font par l'écran).
- **C-3-9** — Une seule action d'audit `vat_settings.changed` pour toutes les mutations, types d'entité
  `vat_registration` et `vat_year`, détails `{ operation, before, after, warnings, reason }`.

## Questions produit

- **Q-3-1** (tva1-3) — Périodicités admises pour le taux forfaitaire (non couvertes par la note de droit).
  *Proposition suivie* : les quatre admises, avertissement `to_verify` systématique, constante unique.
- **Q-3-2** (tva1-3) — Effective → TDFN : « trois ans » (loi) ou « trois périodes complètes » (Info TVA 12) ?
  *Proposition suivie* : trois périodes complètes, constante nommée, avertissement seulement.
- **Q-3-3** (tva1-3) — Société qui cesse d'être `Association` avec une année en taux forfaitaire : refuser le
  changement d'`org_type`, ou avertir ? *Proposition suivie* : rien en tva1-3 ; issue à ouvrir, refus proposé.
- **Q-3-4** (tva1-3) — Collectivités publiques et fondations non modélisées par `org_type` (taux forfaitaire).
  *Proposition suivie* : limite écrite, issue à ouvrir.
- **Q-3-5** (tva1-3) — Retrait rétroactif d'une autorisation (art. 80 OTVA) sur une année déposée : bloqué par
  `VAT_YEAR_FILED`. *Proposition suivie* : garder le refus ; la réouverture du dépôt (TVA-4.4) le lève.
- **Q-3-6** (tva1-3) — Motif exigé pour les seuls avertissements `exception`, non pour les « à vérifier ».
  *Proposition suivie* : oui.
