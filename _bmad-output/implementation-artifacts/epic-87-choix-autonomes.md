# Epic 87 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote). Les
choix ne changent pas le comportement du produit tel que la conception le décrit ; les questions produit sont
tranchées comme le dirait la conception, et le développement suit la proposition en attendant le mainteneur.

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-7-recu` partie de la tête de `epic/tva-4-depots` (`75f6a73c5`).
  L'Epic 85 (documents codés) et l'Epic TVA-4b (comptabiliser et payer) n'y sont pas : leurs branches se reprennent
  ici avant le développement des stories qui en dépendent (87-1a à 87-3b après l'Epic 85 ; 87-5a et 87-5b après
  TVA-4b). 87-4 (échéancier) ne dépend que de l'Epic 84 et peut partir le premier. Les fiches déclarent ce qu'elles
  attendent des Epics 85 et TVA-4b et se réalignent à l'étape 0 du développement.
- **C-0-2** (kickoff) — **Une seule migration**, `vat_instalments`, dans 87-5a comme le place la conception (§ 9.1,
  TVA-7.5). Les rôles différés et `vat_base_amount` sont déclarés par l'Epic 81 : le mode reçu n'a besoin d'aucune
  colonne. Réversible avant la fusion de 87-5a (P8).
- **C-0-3** (kickoff) — **Compte différé** : le compte actif, imputable, de juridiction suisse qui porte le rôle
  (`VatPayableDeferred` pour les ventes, `VatRecoverableDeferred` pour les achats) ; aucun : `400
  VAT_DEFERRED_ACCOUNT_MISSING` ; plusieurs : `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (refus de certitude à la
  validation : Kesh ne sait pas sur quel compte écrire). Les rôles sont non singletons (Epic 81) ; aucune colonne de
  désignation n'est ajoutée (elle demanderait une migration). L'écran des réglages avertit avant la validation
  (87-1b). Alternative écartée : colonnes de désignation dans `company_invoice_settings`. Question Q-0-2.
- **C-0-4** (kickoff) — **Transfert d'un code sans impôt** (exonéré, exclu, hors champ, taux nul) : la conception
  porte la base réglée sur la ligne de transfert de TVA (`vat_base_amount`), qui n'existe pas quand l'impôt est nul.
  Kesh reclasse alors la base réglée sur le compte de la base : une ligne au débit en `base_deferred`, une au crédit
  en `base` (pour une vente ; l'inverse pour un achat), de même montant, même code. Le même reclassement servira la
  TDFN combinée au reçu (aucune ligne de TVA, Epic 86). Pour un code imposable, la conception est suivie (ligne `tax`
  avec `vat_base_amount`). Question Q-0-1.
- **C-0-5** (kickoff ; *annoté : deux modules purs, `vat_received` pour la validation et `vat_transfert` pour le
  transfert, C-2a-10 de la fiche 87-2a*) — **Le calcul du transfert** (prorata par code, arrondi au dernier règlement) vit dans un seul
  module pur de `kesh-core`, appelé par tous les chemins de règlement et de paiement ; l'inventaire des chemins
  (règlement, rapprochement, règlement groupé, solde, avoir imputé, lot de paiement, annulations) est fermé dans 87-2a
  et 87-2b.
- **C-0-6** (kickoff) — **Mode lu à la date de la pièce** pour la validation, et à la date de la pièce aussi pour le
  transfert : une facture validée en convenu reste en convenu à son règlement en reçu (et l'inverse), la transition de
  l'art. 106 OTVA (87-3a) réglant les pièces ouvertes au changement. Motif : le transfert n'a de sens que pour une
  pièce écrite en rôles différés.
- **C-0-7** (kickoff) — **Transition** : écriture datée du 1er janvier de la première année du nouveau mode, proposée
  une fois par année et par sens ; confirmée, elle se rattache à l'année (`vat_transition.posted`) et ne se repropose
  plus (`409 VAT_TRANSITION_ALREADY_POSTED`) ; son annulation suit la contre-passation ordinaire. La fiche 87-3a dit
  comment l'écriture est retrouvée sans colonne neuve (pièce de l'audit, ou libellé normalisé : à trancher au code).
- **C-0-8** (kickoff) — **Échéancier** : calculé à la lecture, sans table ; les dates des périodes déposées, des
  concordances et des acomptes viennent des tables existantes ; « 60 jours après la fin de la période » est calculé
  (art. 71 et 86 LTVA), l'usage d'une date d'échéance arrondie restant à confirmer (`droit-tva.md` § 6), constante
  nommée.
- **C-0-9** (kickoff) — **Dix stories**, solde compris : borne du lot de travail ; epic de fonctionnalité nouvelle,
  au-delà de la borne de six, déclaré au kickoff.

- **C-0-10** (orchestrateur, fiches 87-1a, 87-1b, 87-3b) — **Le formulaire, la concordance et le XML servent le reçu**
  dans **87-3a** : levée du refus `ConsiderationNotServed` (`vat_form.rs`, formulaire, XML `formOfReporting = 2`,
  dépôt), une fois la validation différée (87-1a) et les transferts (87-2a, 87-2b) en place ; 87-3a restreint aussi
  l'émission de l'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` (Epic 81) au cas qui reste sans transition
  proposée (changement de méthode, Epic 86). Q-1a-1 de 87-1a tranchée ainsi.
- **C-0-11** (orchestrateur) — Numéros de l'Epic 85 réalignés au fichier d'epic (85-1, 85-2, 85-3, 85-4a, 85-5, 85-7a ;
  commit `8cf008c06`) ; les fiches les suivent.

- **C-0-12** (orchestrateur, fiches 87-4 et tva4b-3) — **Un seul calcul de l'échéance et du statut de paiement d'un
  décompte** : celui de l'Epic TVA-4b (tva4b-3, C-0-13 de son registre : `echeance_du_paiement`,
  `statut_du_paiement`, `kesh-core/src/accounting/vat_payment.rs`). 87-4 le réemploie dans l'échéancier et n'en écrit
  pas de second ; si 87-4 se développe avant tva4b-3, il pose la fonction à cet endroit et sous ce nom, et tva4b-3 la
  reprend.
- **C-0-13** (orchestrateur) — Dérogations à la règle de splitting de 87-4 (six modules, échéancier en lecture seule) et
  de 87-5a (à la limite) acceptées *(87-3a, signal levé par sa validation P1 — découpage i/ii qui porterait l'epic à
  onze stories — : **tranché par le mainteneur le 2026-12-10, 87-3a reste une seule story**, avec sa dérogation
  écrite)* : découpages proposés par les fiches non retenus (l'epic est à la borne de dix).

- **C-0-14** (mainteneur via l'orchestrateur, 2026-12-10) — `vatLiabilityTargetLabel` est posé par tva4b-6 (Epic
  TVA-4b, C-0-16 de son registre) ; 87-5b y ajoute seulement le cas de l'acompte, sans le recréer.
- **C-0-15** (mainteneur, 2026-12-10) — Taux affichés en « 8,1 % » en français (virgule décimale), dans tout texte,
  écran, manuel et exemple.
- **C-0-16** (mainteneur, règle d'interface du 2026-12-10) — Un formulaire de quatre champs ou plus s'ouvre dans un
  **panneau de la page**, plus dans une fenêtre ; une fiche à historique a sa **page entière** ; une fenêtre de création
  rapide reste permise, réduite aux champs indispensables. S'applique aux fiches d'écran (87-1b, 87-3b, 87-4, 87-5b) ;
  une simple confirmation reste un dialogue.

## Questions produit (tranchées en attendant la réponse du mainteneur)

- **Q-0-1** — Reclassement de la base pour un code sans impôt en reçu (C-0-4) : la conception ne le dit pas ; nous
  suivons C-0-4.
- **Q-0-2** — Comptes différés sans colonne de désignation (C-0-3) : un seul compte par rôle ; si le mainteneur
  préfère une désignation explicite, elle viendra par une migration d'un epic suivant.
- **Q-0-3** — **Seuil de libération** (87-4) : Kesh avertit (i) une société non assujettie dont le chiffre d'affaires
  de l'année, calculé sur le grand livre, atteint 100 000 CHF (art. 10 al. 2 let. a, art. 14 al. 3 LTVA) ; (ii) une
  société assujettie dont le chiffre d'affaires passe sous le seuil (libération possible, art. 14 al. 5 : une baisse
  s'annonce). Jamais de refus. Le chiffre d'affaires du seuil compte les prestations non exclues, hors TVA, sur les
  contre-prestations convenues (al. 2bis) : calcul approché depuis les codes de vente ; l'approximation est écrite.
- **Q-0-4** — **Acompte trop bas** (87-5a) : avertissement quand la somme des acomptes de l'année est inférieure à
  50 % de l'impôt du décompte annuel (35 % en TDFN, Info TVA 15, ch. 2.1.5) ; signalé à l'écran, jamais bloquant.
- **Q-0-5** — **Intérêt moratoire** (87-4) : signalé avec sa date de départ (le lendemain de l'échéance), sans calcul
  ni taux (l'AFC le facture ; taux et seuil de 100 CHF à confirmer, `droit-tva.md` § 6 et § 11.6).

### Choix des fiches (reportés par union)

Les choix et questions des fiches vivent dans leur section « Choix autonomes et questions produit » et ne sont pas
recopiés ici (une seule source ; la fiche fait foi) : 87-1a (C-1a-*, Q-1a-*), 87-1b (C-1b-*, Q-1b-*), 87-2a (C-2a-*,
Q-2a-*), 87-2b (C-2b-1 à C-2b-11, Q-2b-*), 87-3a (C-3a-1 à C-3a-17, Q-3a-*), 87-3b (C-3b-*, Q-3b-*), 87-4 (C-4-1 à
C-4-21, Q-4-*), 87-5a (C-5a-1 à C-5a-19, Q-5a-*), 87-5b (C-5b-1 à C-5b-11, Q-5b-*), 87-6 (C-6-1 à C-6-9, Q-6-*). Les
choix transverses de l'orchestrateur sont les C-0-* ci-dessus.
