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

## Questions produit

- **Q-0-1** (kickoff) — Pièces du dépôt : table propre maintenant (C-0-5), rattachées au modèle de l'Epic 41 quand il
  existera. Convient-il, ou faut-il attendre l'Epic 41 ? Suivi : table propre.
- **Q-0-2** (kickoff) — Comptabiliser et payer (#397) : epic à part, dans la même release que l'Epic 84 ou la
  suivante ? Suivi : hors de l'epic (C-0-3).
