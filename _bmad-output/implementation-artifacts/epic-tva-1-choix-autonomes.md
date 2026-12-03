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
  `repositories/vat_rates.rs` et employé par `find_for_category_at_date`, la liste datée (écrite par tva1-2a) et le contrôle
  par valeur de taux ; les documents portant un taux et non une catégorie jusqu'à TVA-5, le contrôle ne peut pas passer
  par la catégorie. Retirés : `find_active_by_rate`, `validate_vat_rate`, `verify_vat_rates_against_db`. Restent non
  datés, avec motif au doc-comment : `list_all_by_company` (historique, export global ; la sauvegarde ne l'appelle pas), `find_by_id_for_company`,
  `has_overlap_in_category` (CRUD). Alternative : un appel de `find_for_category_at_date` par catégorie, puis
  comparaison (N requêtes, même résultat). Réversible. **Complété en validation P6 de tva1-2a** : tva1-1a (branche,
  `724150101`) ne crée pas de liste datée en SQL ; elle filtre en Rust dans `list_vat_rates` après
  `list_active_for_company`. tva1-2a écrit donc la liste datée dans `vat_rates.rs` (portées `ALaDate` / `NonEchuAu`),
  retire les deux filtres Rust de la route et retire `list_active_for_company`. `list_all_by_company` n'a que deux
  appelants (vue historique `?history=true`, export global) : la sauvegarde parcourt les tables sans passer par lui.
  **Complété en validation P8 de tva1-2a** : les deux lectures SQL de `vat_rates` écrites par tva1-1a hors du dépôt
  (`repositories/vat_codes.rs:461`, existence d'une clé avant installation ; `routes/vat_codes.rs:319`, existence d'une
  catégorie) se déplacent de préférence dans `vat_rates.rs`, comme fonctions non datées listées avec leur motif.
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
  remonter la date à la page par un rappel (couplage, double état). Réversible. (Validation P1.) Précisé en
  validation P2 : l'effet de rechargement du formulaire joue aussi au montage, sur sa date initiale ; `extraRates`
  devient dérivé des lignes et de la liste courantes.
- **C-2-10** — Le suffixe « (non valide au …) » des trois formulaires datés (facture, facture fournisseur, assistant
  d'achat) est **une** clé de l'espace global `common-` (`common-vat-rate-option-not-valid-at-date`) : le lint
  d'appartenance (`frontend/scripts/lint-i18n-ownership.js`) refuserait une clé d'un autre préfixe dans
  `features/supplier-invoices/` et `features/journal-entries/`. Alternative : une clé par formulaire (trois textes
  identiques, contraire au DRY). Réversible. (Validation P2.)
- **C-2-11** — Le cache des taux (store) est vidé après toute création, modification ou désactivation réussie d'un taux
  (`settings/vat-rates/+page.svelte`) et après l'installation du jeu suisse (écran des codes, tva1-1b : appel ajouté
  par l'union si tva1-1b n'est pas fusionnée au T0 de tva1-2) ; sans cela, le remède que dit le refus n'apparaît pas
  dans les formulaires avant une reconnexion. La spec E2E de tva1-2 installe le jeu suisse dans la base E2E partagée
  (installation idempotente) : une spec de tva1-1b qui supposerait une société sans jeu dépendrait de l'ordre — à
  vérifier à l'union. Alternative : vider à chaque ouverture de formulaire (requêtes en plus, cache sans objet).
  Réversible. (Validation P2.) Précisé en validation P4 : vidé après **toute tentative** de mutation, quelle qu'en
  soit l'issue (`finally`) — la bascule d'un taux enchaîne un `PUT` puis un `POST`, et un `POST` en échec ou d'issue
  inconnue laisse l'état des taux changé ; un vidage réservé au succès y garderait l'ancien taux clos.
- **C-2-12** — Signature des accès clients aux taux : `listVatRates(history = false, date?: string)` et
  `getVatRates(date?: string)` (positionnelle conservée, aucun autre appelant à changer) ; les deux pages de facture
  fournisseur chargent par `getVatRates(date)` du store (cache vidé après une mutation, C-2-11) et non par
  `listVatRates()`. Alternative : objet d'options (`{ history, date }`), qui change `settings/vat-rates/+page.svelte` et
  ses mocks. Réversible. (Validation P3.)
- **C-2-13** — Assistant d'achat sur une date sans taux valide : phrase propre en clé `common-vat-rates-none-at-date`
  (et non « aucun taux configuré ») ; `noRates` ne vaut que sans date ; l'insertion ne dépend plus de `noRates`.
  Alternative : clé `vat-purchase-…` (entrée de `KNOWN_VIOLATIONS`). Réversible. (Validation P3.) Précisé en
  validation P4 : `noRates` vaut aussi sur un échec de chargement, avec ou sans date — l'échec est un état propre de
  l'assistant, non une liste vide ; seule une liste datée reçue vide prend la phrase datée.
- **C-2-14** — Découpage de tva1-2 en **tva1-2a** (serveur : accès daté, contrôles, erreur, contrat de l'API, 3 modules)
  et **tva1-2b** (écrans : formulaires, store, i18n d'écran, E2E, manuel, 2 modules), après quatre passes de
  validation de la fiche mère dont les MEDIUM des P3 et P4 sont nés des remédiations précédentes, tous côté écrans
  (recyclage, règle de splitting préventif du `CLAUDE.md`). 2a et 2b sont publiées ensemble (tva1-1a exclut les taux échus
  de la liste sans date, les formulaires en dépendent). Alternative : fiche unique à validation longue (la sévérité
  décroissait, 3 M puis 2 M). Réversible. (2026-12-03.)
- **C-2-15** (tva1-2a, validation P5) — Le test de non-régression de PDF `pdf_avant_apres_e2e.rs`, dont les pièces
  sont à 7,70 en 2026, **déclare lui-même** le taux de ses pièces (`INSERT` direct dans `seed()` d'un 7,70 de catégorie
  `custom`, valide depuis 2018-01-01 sans fin) au lieu d'être repris à 8,10 : ses références
  (`tests/fixtures/avant-0.20.0/*.empreinte`) sont l'empreinte du texte dessiné par le code de la 0.19.0 et ne se
  recapturent pas sur le code courant. Alternatives : reprendre les pièces à 8,10 et recapturer les références sur le
  commit de la 0.19.0 (travail d'une capture en worktree, références neuves sans témoin de l'ancien rendu) ;
  abandonner le test. Les trois autres tests à 7,70 de 2026 sont repris à 8,10. Réversible.
- **C-2-16** (tva1-2b, validation P5) — Un **chargeur daté unique** (`frontend/src/lib/features/vat-rates/
  vat-rates-at-date.svelte.ts`, une instance par formulaire) porte pour la facture, la facture fournisseur et
  l'assistant d'achat la liste affichée et sa date, les états chargement / échec / chargée (éventuellement vide), le
  filtre `estDateStockable`, le compteur contre les réponses périmées et la règle « un rechargement qui échoue garde la
  liste affichée » ; le libellé « (non valide au …) » y est résolu en un seul site. Dans l'assistant, une `entryDate`
  non valide (vide pendant l'édition du champ compris) garde la liste affichée ; la liste par défaut n'est chargée
  qu'au premier chargement sans date valide. Alternative : la mécanique écrite dans chaque formulaire (trois copies,
  contraire au DRY ; c'est elle qui a produit les MEDIUM recyclés des P3 et P4). Réversible.
  Précisé en validation P6 : le chargeur a **deux** entrées, `charger(date)` (date valide seulement) et
  `chargerParDefaut()` (seulement tant qu'aucune liste n'a été reçue, seul chemin de la liste par défaut), et **un seul**
  site d'appel du store (`lancer(cle)`, toujours avec un argument) ; il importe le store par `./vat-rates.store.svelte`
  et les formulaires le libellé d'option par `vat-rates-at-date.svelte` (jamais par l'index, que des tests moquent).
  Alternative : un `charger(date | null)` unique, qui mêle « date non valide : rien » et « pas de date : liste par
  défaut » — le défaut même de la rédaction précédente. Réversible.
  Précisé en validation P7 : `chargerParDefaut()` lit l'état du chargeur sous `untrack` et ne part pas tant qu'un
  chargement daté est en vol ; et, tant que la date de la liste affichée diffère de la date valide du champ
  (rechargement en vol ou en échec), un formulaire qui refuse côté écran (facture) garde le marquage mais ne refuse pas
  une ligne pour son taux — le serveur tranche. Alternative : refuser sur la liste périmée (refuserait un taux valide à
  la nouvelle date) ou bloquer l'enregistrement pendant le rechargement (une attente de plus pour un cas que le
  serveur juge déjà). Réversible.
  Précisé en validation P8 : le critère exact du refus client est « la date du champ égale la date de la liste
  affichée » ; un champ de date non valide, la liste restant à son ancienne date, n'est jamais refusé pour son taux.
  Réversible.

## Questions produit

- **Q-2-1** (tva1-2) — Avoir : jugé à la date de la facture créditée (taux de la vente, conception § 1.6) et non « à la date du document »
  de la conception ; refus de l'avoir d'une facture dont un taux n'est pas valide à sa propre date. *Proposition
  suivie* : date de la facture, refus. Alternative, **recommandée par la validation P1** : accepter sans contrôle (l'avoir annule
  ce qui a été comptabilisé ; le remède du refus — saisir le taux daté — se heurte au non-chevauchement par catégorie), avec
  trace à l'audit. **Complété en validation P2** : le prédicat comprend `active`, si bien que l'avoir est refusé aussi
  pour une facture validée régulièrement dont un taux a été **désactivé** ensuite (l'écran n'offre pas la
  réactivation, le jeu suisse ne réinstalle pas une clé existante ; seule l'API la rétablit) ; l'abandon de créance de
  la même facture n'est pas contrôlé. Ce qui est implémenté en attendant est écrit à l'AC-7 de la fiche. **Complété en
  validation P5** : la réactivation d'un taux (`PUT /vat-rates/{id}`) est une route d'administration, fermée aux clés
  d'API (`403 API_KEY_ADMIN_FORBIDDEN`) et sans geste d'écran : seul un Administrateur en session peut la jouer.
  **Complété en validation P6 de tva1-2a** : cette route remplace tout le taux (`label`, `validTo` absents → libellé =
  catégorie, sans fin) ; une réactivation qui n'envoie que `active: true` et `version` rend un taux échu valide sans fin
  si aucun autre taux actif de sa catégorie ne la refuse pour chevauchement. Le message, le manuel et les notes de
  version disent de renvoyer les valeurs actuelles. **Complété en validation P8 de tva1-2a** : quand un autre taux
  actif de la catégorie couvre la période (taux désactivé puis remplacé), la réactivation est refusée pour
  chevauchement ; il ne reste qu'un taux daté sous une autre catégorie, à un `valid_from` autre que celui du taux
  désactivé (clé unique `(company_id, rate, valid_from)`).
- **Q-2-3** (tva1-2, validation P2) — Prestation effectuée avant un changement de taux et facturée après : le taux se
  juge à la date de la facture (conception § 9.2), si bien qu'une facture de janvier 2024 pour une prestation de
  décembre 2023 à 7,7 % est refusée, alors que le régime transitoire (art. 115 LTVA ; à confirmer, absent de
  `droit-tva.md`) applique le taux du moment de la prestation. *Proposition suivie* : refus à la date de la facture,
  limite écrite au manuel et aux notes de version. Alternatives : date de la prestation sur les documents (TVA-5) ;
  avertissement écrit à l'audit au lieu du refus pour un taux valide dans les douze mois précédents.
- **Q-2-2** (tva1-2) — Brouillons existants à un taux hors date refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, dit aux notes de version.
- **Q-2-4** (tva1-2, découpage) — Dérogation à la borne de six stories d'un epic de correction : l'epic TVA-1 compte huit
  stories avec le découpage de tva1-2 en 2a et 2b. *Proposition suivie* : découpage maintenu ; le mainteneur tranche.
