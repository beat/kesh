# Epic TVA-1 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-2** (orchestrateur, 2026-12-03) — Décompte de modules de la règle de splitting préventif : seuls les crates
  Rust et paquets npm comptent ; les manuels et `docs/` n'en sont pas. tva1-3 (cinq modules) n'est donc pas découpée
  malgré le signal de sa fiche ; tva1-1 (six crates avec `kesh-seed`) l'est. Réversible : découpe possible à la
  validation si une passe relève une non-convergence.
- **C-0-1** (kickoff) — Plafond de la story de solde fixé à 4 issues. Alternative : 2 (Epic 56) ; écartée, l'epic
  porte trois migrations et un écran neuf. Réversible au kickoff suivant.

### Story tva1-2 — Taux contrôlé à la date (fiche du 2026-12-03)

- **C-2-1** — « `find_for_category_at_date` comme seul accès » se lit comme **un prédicat daté unique**
  (`active AND valid_from <= date AND (valid_to IS NULL OR date < valid_to)`), écrit une fois dans
  `repositories/vat_rates.rs` et employé par `find_for_category_at_date`, la liste datée de tva1-1a et le contrôle
  par valeur de taux ; les documents portant un taux et non une catégorie jusqu'à TVA-5, le contrôle ne peut pas passer
  par la catégorie. Retirés : `find_active_by_rate`, `validate_vat_rate`, `verify_vat_rates_against_db`. Restent non
  datés, avec motif au doc-comment : `list_all_by_company` (historique, export, sauvegarde), `find_by_id_for_company`,
  `has_overlap_in_category` (CRUD). Alternative : un appel de `find_for_category_at_date` par catégorie, puis
  comparaison (N requêtes, même résultat). Réversible.
- **C-2-2** — Un avoir se juge à la **date de la facture créditée** (conception § 1.6 : avoir codé avec le code de la vente, donc au taux de la vente ; l'art. 41 LTVA ne fixe que la période),
  non à la sienne : un avoir de 2024 sur une facture de 2023 à 7,7 % est accepté. Alternative : date de l'avoir (lettre
  de la conception, refuserait une correction légitime). Question Q-2-1.
- **C-2-3** — Un article se juge par le prédicat « non échu au jour de Zurich » (actif, `valid_to` absente ou
  postérieure), celui de la liste par défaut de tva1-1a : un taux futur est admis. Alternatives : la date du jour stricte
  (refuserait de préparer les articles à un taux annoncé) ; tout taux actif (laisserait 7,7 % en 2026). Réversible.
- **C-2-4** — Le contrôle de la validation de facture et celui de l'avoir se font **dans la transaction** de
  `kesh-db` (patron « re-validation au posting » de la Story 16-1a), non dans le handler avec une course assumée
  (patron du contrôle PDF) ; il couvre aussi les appels directs au dépôt (fixture MCP). Réversible.
- **C-2-5** — Un **code unique** `VAT_RATE_NOT_VALID_AT_DATE` (400, `details { date, rates, basis }`) pour tout refus de
  taux de ces routes, taux inconnu compris (jusqu'ici `VALIDATION_ERROR`). Alternative : garder `VALIDATION_ERROR`
  (moins de rupture, mais le client ne distingue plus le refus du taux). Réversible avant publication.
- **C-2-6** — Écrans : cache des taux **par date** (patron inflight + génération par clé) ; un taux de ligne absent de
  la liste de la date est **gardé et marqué** « (non valide au …) », jamais changé en silence (#882). Réversible.
- **C-2-7** — Un article est contrôlé à **chaque** modification (comme aujourd'hui), non seulement quand son taux
  change (patron D4 des comptes de produit) : un article à taux échu doit être corrigé avant toute autre modification.
  Alternative : ne contrôler qu'au changement de taux (laisse des articles échus se propager aux factures, refusées
  ensuite). Réversible.
- **C-2-8** — Aucune garde serveur côté fournisseur (factures fournisseur, pièces importées, assistant d'achat) :
  TVA-5.5 (#396 a) ; leurs listes passent à la date (C-1-17). Un test de non-régression le constate.
- **C-2-9** — Facture fournisseur : le formulaire possède la date, la page la liste ; **la page charge la liste de la
  date initiale (prop) et le formulaire la recharge par le store au changement de date** (état local). Alternative :
  remonter la date à la page par un rappel (couplage, double état). Réversible. (Validation P1.)

## Questions produit

- **Q-2-1** (tva1-2) — Avoir : jugé à la date de la facture créditée (taux de la vente, conception § 1.6) et non « à la date du document »
  de la conception ; refus de l'avoir d'une facture dont un taux n'est pas valide à sa propre date. *Proposition
  suivie* : date de la facture, refus. Alternative, **recommandée par la validation P1** : accepter sans contrôle (l'avoir annule
  ce qui a été comptabilisé ; le remède du refus — saisir le taux daté — se heurte au non-chevauchement par catégorie), avec
  trace à l'audit.
- **Q-2-2** (tva1-2) — Brouillons existants à un taux hors date refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, dit aux notes de version.
