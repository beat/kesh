# Epic 84 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-1** (kickoff, 2026-12-07) — La tête de `epic/82-saisie-recodage` (`828a010ad`, `ready-for-release` ; elle
  contient l'Epic 81, la partie « gels » de l'Epic 88 et `main` v0.25.1) est fusionnée dans `epic/tva-4-depots` au
  kickoff. Motif : le gel des décomptes se branche sur `edit_permission` de l'Epic 88 (variante inerte
  `Gel::VatReturnFiled`), et doit refuser aussi les gestes de l'Epic 82 (`PATCH …/line-attributes`, recodage) ;
  l'Epic 83 prévoit la même fusion à sa fin. Alternatives : fusionner l'Epic 88 seul (23 fichiers en conflit contre
  12, et sans les gestes de l'Epic 82) ; attendre la branche de release (le gel ne se testerait pas). Réversible :
  non (fusion), sans effet sur le produit : les quatre epics sortent ensemble ou dans cet ordre.
- **C-0-2** (kickoff) — **Une seule migration** pour les trois tables (`vat_returns`, `vat_return_lines`,
  `vat_return_documents`), dans 84-1, au lieu de deux (conception § 9.1 : TVA-4.1 et TVA-4.2). Motif : principe 7 de
  la conception (toutes les valeurs déclarées dès la première migration) ; un seul squash, un seul `sha384`, une
  seule ligne d'audit ; les pièces arrivent dans la même release. Alternative : seconde migration en 84-6a.
  Réversible : avant la fusion de 84-1 seulement (P8).
- **C-0-3** (kickoff) — **Comptabiliser et payer** (conception TVA-4.3, #397) reste hors de l'epic : le périmètre
  transmis couvre le stockage, le gel, les correctifs et les pièces, en dix stories au plus. `settlement_entry_id`
  est déclaré par la migration ; la story suit dans un epic à part. Les pièces s'affichent à l'écran du décompte en
  attendant l'écriture de décompte. Proposé au mainteneur dans le message de début.
- **C-0-4** (kickoff) — Le numéro de version d'un décompte (conception : `version`) s'appelle **`revision`** ;
  `version` reste le verrou optimiste, comme partout dans Kesh. Réversible avant la migration.
- **C-0-5** (kickoff) — Les pièces ont leur **table propre** (`vat_return_documents`, conception § 6.2), rangées dans
  le dossier des documents avec leur `sha256` et emportées par le `.keshbackup` comme les documents fournisseur et les
  PDF figés : le modèle de pièces justificatives de l'Epic 41 (#235) n'est livré nulle part (ni `main` v0.25.1 ni une
  branche connue), et Kesh n'a aucune table de pièces jointes (`kesh-report/src/documents.rs`). Quand l'Epic 41
  livrera le sien, les pièces s'y rattacheront (justificatifs de l'écriture de décompte). Question Q-0-1.
- **C-0-6** (kickoff) — **Dix stories**, solde compris (84-1, 84-2, 84-3a, 84-3b, 84-4a, 84-4b, 84-5, 84-6a, 84-6b,
  84-7), découpage préventif fait au kickoff (serveur, puis écran) ; aucune fiche ne se découpe davantage sans accord
  de l'orchestrateur.
- **C-0-7** (kickoff) — Les correctifs empruntent les deux voies de la conception, sans geste nouveau pour la
  première : une **écriture correctrice datée d'une période ouverte** (contre-passation ou écriture neuve) entre dans
  le décompte de cette période ; une **erreur à corriger dans sa période** passe par la réouverture et le décompte
  rectificatif (84-4a) ; à la clôture, par la concordance annuelle (84-5).

- **C-0-8** (orchestrateur, après les fiches de la vague 1) — **Ordre unique des verrous** de tout geste qui change
  le statut d'un décompte (brouillon, dépôt, suppression, réouverture, rectificatif, concordance) : 1) ligne
  `companies` de la société (`FOR UPDATE`, sentinelle existante) ; 2) ligne `vat_years (company_id, year)` ; 3) les
  lignes `vat_returns` visées ; 4) s'il le faut, les exercices puis les écritures. *(Annoté à la validation P1 de 84-2 : la création d'une écriture ne prend pas la sentinelle de société ; les
  écrivains du journal lisent les faits du gel par une lecture verrouillante des lignes `vat_returns` aux statuts
  `draft`, `filed` et `reopened` — le statut `filed` filtré en Rust —, si bien qu'ils attendent un dépôt en cours ;
  ils ne prennent pas la sentinelle et passent sous `retry_on_deadlock`.)* Remplace les ordres divergents
  des premières fiches (C-1-13, C-2-11, C-3a-11, C-4a-4). Motif : un seul ordre, aucun cycle.
- **C-0-9** (orchestrateur) — `amount_due` reste **NULL** au dépôt et ne s'écrit qu'à la confirmation de l'utilisateur
  (`PUT …/payment`, 84-6a) ; le montant calculé par Kesh vit dans l'instantané (chiffres 500/510). Remplace C-3a-8.
  Motif : la conception fait confirmer le montant par l'utilisateur.
- **C-0-10** (orchestrateur) — Introuvable ou d'une autre société : `404 VAT_RETURN_NOT_FOUND` (code dédié, comme
  les autres ressources de Kesh qui en ont un) — à vérifier au code ; si Kesh rend partout `404 NOT_FOUND`, garder
  celui-là. Aligne 84-3a (C-3a-15) et 84-6a.

- **C-0-11** (orchestrateur, sur le signal de découpage de la validation P1 de 84-6a) — La **référence RF, le montant
  confirmé et leur proposition par la lecture du PDF du portail** (`PUT …/payment`, contrôle ISO 11649, lecture du
  texte du PDF) sortent de 84-6a et de 84-6b et rejoignent la story « Comptabiliser et payer » (#397, hors epic,
  C-0-3), qui en a l'usage (paiement proposé par la référence RF au rapprochement). 84-6a garde les pièces et la
  sauvegarde, 84-6b leur écran. Les colonnes `rf_reference` et `amount_due` restent déclarées par la migration,
  NULL. Motif : 84-6a touchait plus de cinq modules ; la découper portait l'epic à onze stories, au-delà de la borne
  de dix. Les PDF du portail (quittance, bulletin de versement) restent conservés comme pièces. Question Q-0-3.

- **C-0-12** (orchestrateur, question soulevée par la validation P1 de 84-4a) — Une **concordance annuelle déposée ne
  ferme pas** la réouverture d'une période de l'année : une erreur trouvée après elle se corrige par le décompte
  rectificatif de sa période jusqu'à la prescription (conception § 4, ligne « Erreur plus ancienne » ; art. 72 al. 2
  LTVA), avec un **avertissement** qui le dit. Ce qui ne se corrige plus, c'est la concordance elle-même (aucun
  rectificatif d'un `annual`, aucune seconde concordance déposée pour l'année). Le gel tenu par une concordance
  porte sur ses propres lignes comptées et se lève comme les autres par la réouverture de la période concernée.
  Remplace tout refus de réouverture « après concordance » des premières fiches. Question Q-0-4.

- **C-0-13** (orchestrateur, validations P1 de 84-2 et 84-3a, fiche 84-5) — **Ordre des verrous précisé** (complète
  C-0-8) : société → `vat_years (company_id, year)` → exercices qui chevauchent la période (`FOR UPDATE`, par
  `start_date`) → lignes `vat_returns` → écritures. Les écrivains du journal prennent l'exercice puis lisent
  `vat_returns` en lecture verrouillante : sous-suite du même ordre, sans cycle ; c'est le verrou des exercices qui
  sérialise un dépôt avec eux.
- **C-0-14** (orchestrateur, écart entre 84-4a D-4 et 84-5) — La concordance annuelle **admet une période rouverte
  sans rectificatif** (conception § 4 : corrections datées dans leur période, seul le delta se dépose) et refuse
  seulement s'il existe un brouillon en attente pour une période de l'année. 84-4a ne refuse pas la concordance
  pendant une réouverture. Au dépôt de la concordance, 84-5 dit ce que deviennent les périodes de l'année encore
  rouvertes, de sorte qu'un rectificatif ultérieur ne compte pas deux fois ce que la concordance a déjà déclaré.

- **C-0-15** (orchestrateur, Q-3b-5) — « J'ai déposé ce décompte » **enregistre un fait** : un brouillon dont le XML a
  été envoyé au portail se dépose toujours sur son instantané, **avec accusé**, même si le grand livre ou le réglage
  de l'année a changé depuis ; Kesh avertit qu'un rectificatif sera probablement nécessaire (et l'écrit à l'audit).
  Seul un refus de certitude demeure : version optimiste périmée, décompte qui n'est plus un brouillon, période déjà
  déposée. Remplace le refus « sans accusé possible si le réglage a changé » de 84-3a (C-3a-6, Q-3a-4) ; la
  concordance annuelle suit la même règle (84-5 C-5-8 à revoir).

- **C-0-16** (orchestrateur, impasse relevée par la validation P2 de 84-5) — **Au dépôt de la concordance annuelle,
  les versions de l'année encore `reopened` repassent `filed`** dans la même transaction (audit : leurs corrections
  sont déclarées par la concordance ; `reopened_at` et `reopen_reason` restent pour l'historique). La période est
  alors regelée, comme après un rectificatif. Une erreur trouvée ensuite se corrige en la rouvrant de nouveau
  (C-0-12) : `reopened_at > filed_at` de la concordance, donc le gel par date de la concordance ne s'applique pas à
  elle (règle de 84-2), et son rectificatif est signalé comme pouvant recouper ce que la concordance a déclaré. Aucune
  période ne reste donc murée. Remplace C-5-15 et C-5-16 de 84-5 sur ce point. C'est une transition `reopened →
  filed` de plus, à déclarer dans 84-1 (transitions gardées) et à inventorier au registre des écritures sur un
  décompte déposé (C-1-18).

## Questions produit

- **Q-0-1** (kickoff) — Pièces du dépôt : table propre maintenant (C-0-5), rattachées au modèle de l'Epic 41 quand il
  existera. Convient-il, ou faut-il attendre l'Epic 41 ? Suivi : table propre.
- **Q-0-2** (kickoff) — Comptabiliser et payer (#397) : epic à part, dans la même release que l'Epic 84 ou la
  suivante ? Suivi : hors de l'epic (C-0-3).
- **Q-0-3** (orchestrateur) — Référence RF et montant confirmés : avec « Comptabiliser et payer » (C-0-11) plutôt
  qu'avec les pièces. Suivi : oui.
- **Q-0-4** (orchestrateur) — Après une concordance annuelle déposée, une période de l'année reste rectifiable
  (erreur plus ancienne, avertissement) ; la concordance ne se corrige plus. Suivi : oui (C-0-12).
