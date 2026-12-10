# Story 88-5 : Solde du reste de l'Epic 88

Status: drafted

*Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.5). Fiche **cadre**,
écrite au kickoff du reste : la dette réelle n'existe pas encore (aucun code de 88-3a à 88-4 n'est développé). Elle fixe
le plafond, la **méthode de choix** de la dette et son contrôle, le texte de l'issue « listes de prix », les contrôles
d'un tenant et la forme des notes de version. Elle se **complète** quand 88-3a, 88-3b et 88-4 sont terminées (contenu
retenu, comme 84-7), puis repasse une validation sur ce contenu avant le développement. Patron : 85-8 et 84-7.*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder, dans un plafond fixé d'avance, la dette que 88-3a, 88-3b et 88-4 laissent dans leur périmètre,
tracer le report des listes de prix, et assembler les notes de version du reste de l'Epic 88**,
afin que **le reste de l'epic entre dans `main` sans dette connue dans son périmètre, avec ses reports écrits et des
notes de version prêtes pour la release**.

## Contexte

- Fichier d'epic, § « Story de solde — plafond » : **3 issues** (celui que le kickoff de la partie « gels » a fixé pour
  la 8.5 ; registre C-0-7) ; « Les LOW de revue dans le périmètre se corrigent dans la story ; le reste s'ouvre en
  issue (« on trace toujours ») ».
- § « Issues peu coûteuses des modules touchés » : aucune liste relue au kickoff (pas d'accès à GitHub) ; demandée au
  mainteneur ; si elle arrive, 88-5 en prend **une** parmi les P3 et P4 des factures, des articles ou du manuel de la
  TVA, **en plus** du plafond, déclarée ici avant le développement (règle du mainteneur du 2026-11-26 : chaque epic
  absorbe quelques P3/P4 de ses modules, déclarés au kickoff).
- Principe 6 du fichier d'epic et registre **Q-0-3** : plusieurs types de prix par article et listes de prix (B2B HT,
  B2C TTC) **reportés** (décision du 2026-12-06 ; plan des factures, point 15) ; « 88-5 ouvre l'issue si elle n'existe
  pas ». L'ouverture est faite par l'orchestrateur (aucune commande `gh` dans cette préparation) ; cette fiche donne
  le texte prêt (§ *Issue « listes de prix »*).
- `CLAUDE.md` : § *Priorités des défauts* (« tarir la source, puis solder » ; un LOW qui touche la production peut se
  corriger dans la story, la boucle se rouvrant sur une passe ciblée ; l'étiquette `bug` décrit un comportement faux
  visible, sinon `technical-debt` ou `documentation`) ; § *Issue Tracking Rule* (une issue par problème, template,
  priorité à la création ; aucun mot-clé de fermeture dans un commit) ; § *Travailler à plusieurs développeurs*
  (CHANGELOG assemblé à la release depuis les notes des fiches ; PDF non commités).
- **Aucune migration.**

## Acceptance Criteria

1. **AC-1 — Relevé de la dette** (en fin d'epic, T0). Sources, et seulement elles (aucune issue inventée) : les
   findings LOW **hors périmètre** et « à reprendre ailleurs » des rapports de validation et de revue de code de 88-3a,
   88-3b et 88-4 (`kesh-gate-logs/epic-tva/epic-88-reste/`), leurs Dev Agent Records (« Completion Notes », angles
   morts assumés : par exemple 88-3a C-3a-8, le spécimen d'e-mail en lignes `net`), les écarts que 88-4 renvoie au
   code (88-4 AC-11), et les constats tracés pendant l'epic. Chaque entrée relevée porte : origine (story, passe,
   identifiant du finding), symptôme, comportement faux visible ou non, priorité proposée (P1 à P4), module.
2. **AC-2 — Méthode de choix** (au plus **trois** entrées retenues) :
   1. **Éligibilité** : l'entrée vient d'une story du reste (88-3a, 88-3b, 88-4) ; elle reste dans les modules déjà
      touchés par ces stories ; elle n'exige **ni migration, ni changement de contrat de l'API, ni nouvelle route** ;
      elle se ferme par un critère testable (un test qui rougit sans le correctif, ou, pour la documentation, une
      phrase vérifiée au code, ligne citée).
   2. **Ordre** : priorité (P1, puis P2, puis P3, puis P4) ; à priorité égale, comportement faux visible avant dette
      de test ou de documentation ; puis l'entrée qui touche le calcul du montant dû (pied, miroir SQL, écriture) avant
      l'écran ; puis la plus ancienne.
   3. **Un P1 trouvé** (erreur de montant, perte de données) n'attend pas le solde : il se corrige dans la story qui l'a
      produit ou dans une story dédiée, et il est nommé à la rétrospective (engagement 2 du § *Priorités des
      défauts*) ; il ne consomme pas le plafond.
   4. **Contrôle du choix** : la table du relevé (AC-1), avec le verdict de chaque entrée (*retenue*, *issue*,
      *corrigée dans sa story*), est écrite dans la fiche avant la validation de contenu ; une entrée écartée l'est par
      un critère d'éligibilité ou d'ordre cité.
3. **AC-3 — Les entrées non retenues s'ouvrent en issues** : un fichier hors dépôt
   (`kesh-gate-logs/epic-tva/epic-88-reste/issues-a-ouvrir.md`), une issue par problème, avec titre, corps, template
   (`bug_report.yml`, `known_failure.yml` ou `feature_request.yml`), priorité, étiquettes (`bug` seulement pour un
   comportement faux visible) ; l'orchestrateur les ouvre. Aucune n'est fermée pour tenir le plafond.
4. **AC-4 — Les entrées retenues sont soldées** : tests d'abord (rouges sans le correctif), un commit par entrée
   (`refs #N`), boucle de revue de la story ; une remédiation qui touche la production rouvre la boucle sur une passe
   ciblée.
5. **AC-5 — Issue « listes de prix »** : l'orchestrateur vérifie qu'aucune issue ouverte ne la porte déjà (recherche
   « listes de prix », « price list », « plusieurs prix », « B2B ») ; sinon il l'ouvre avec le texte du § *Issue
   « listes de prix »* (`feature_request.yml`, `enhancement`, P3 proposée) ; le numéro s'écrit dans le fichier d'epic
   (principe 6) et au registre (Q-0-3). Si une issue existe, son numéro s'y écrit et rien n'est ouvert.
6. **AC-6 — Recoupements de fin d'epic** : (a) l'interface avec l'Epic 85 relue contre le code livré — signature de
   la branche `gross` (88-3a AC-1, paramètre `regle`), retrait de `PRICE_TYPE_NOT_SERVED` (code, guide, i18n : grep à
   zéro), constante frontale *TTC non servi* retirée (88-3b AC-1), colonne `price_display` (posée par 85-2 ou par
   88-3a, une seule fois) ; (b) les fiches 85-8 (AC-3) et 86-4 (branche `gross` de `ventiler_tva_comprise`) relues :
   un écart s'écrit au fichier d'epic et va à l'epic concerné ; (c) `sitesTotal` et, si 88-3a a posé une migration,
   les compteurs de `docs/migrations-idempotence-audit.md` **recomptés depuis la source** après la dernière fusion.
7. **AC-7 — Notes de version assemblées** dans `_bmad-output/planning-artifacts/epic-88-reste-prix-manuel.md`
   § « Notes de version », depuis les sections « Notes de version » des fiches 88-3a, 88-3b, 88-4 (et 88-5 si elle
   corrige un comportement visible) : en tête, « prix saisis TVA comprise par article ; aucune facture HT existante ne
   change de montant » ; ⚠️ **sauvegarde complète avant la mise à jour** si 88-3a a posé la migration (C-0-8), et le
   type de release (`c` ou `b`) ; contrat de l'API (ajouts : `priceType` `gross`, `priceDisplay` ; retrait du refus
   `PRICE_TYPE_NOT_SERVED`) ; limites (listes de prix reportées, issue citée ; spécimen d'e-mail en HT). Aucun
   `CHANGELOG.md` écrit (assemblé à la release).
8. **AC-8 — Registre et statuts** : toutes les entrées `C-3a-…`, `C-3b-…`, `C-4-…`, `C-5-…` et `Q-…` des fiches
   reportées au registre `epic-88-reste-choix-autonomes.md` par union (par l'orchestrateur, comme pour chaque fiche) ;
   `sprint-status.yaml` à jour ; issues peu coûteuses (si une liste est arrivée) déclarées ici avant le développement.

### Tests prescrits (AC-9)

- Pour chaque entrée retenue : le test qui rougit sans le correctif (nommé au Dev Agent Record), et une **mutation**
  qui le fait rougir (le correctif retiré).
- Pour une entrée de documentation : la phrase corrigée, la ligne de code qui la fonde, et la garde de textes
  touchée (`textes_coherents.rs`) verte.
- Contrôles d'AC-6 : greps à zéro (`PRICE_TYPE_NOT_SERVED`, constante *TTC non servi*), commandes et résultats au
  Change Log.
- Gate complet de fin d'epic (`scripts/gate-ci.sh` et E2E complet), au dernier commit de code du reste.

## Issue « listes de prix » (texte prêt, ouverture par l'orchestrateur)

- **Titre** : `Listes de prix et plusieurs types de prix par article (B2B HT, B2C TTC)`
- **Template** : `feature_request.yml` (étiquettes du template : `enhancement`, `triage`) ; priorité proposée **P3**.
- **Corps** :

  > **Contexte.** Depuis le reste de l'Epic 88, chaque article porte un seul prix, de type HT ou TTC
  > (`products.price_type`), et ce type décide seul qui supporte un changement de taux légal (décision du
  > 2026-12-06). Une ligne de facture garde le type saisi ; la société règle l'affichage HT ou TTC des factures.
  >
  > **Besoin reporté.** Vendre le même article à deux publics : un prix HT pour les clients assujettis (B2B) et un prix
  > TTC pour les particuliers (B2C), voire plusieurs listes de prix (par client, par catégorie de client, par période).
  > Aujourd'hui il faut deux articles, ou corriger le prix et le type sur chaque ligne.
  >
  > **Pistes, à concevoir.** Une table à part (`product_price_lists` ou équivalent : liste, article, prix, type,
  > période de validité), plutôt qu'un troisième type de prix (le `CHECK` à deux valeurs de `price_type` ne s'élargit
  > pas : migration breaking à la lettre) ; un choix de liste par contact ; la proposition du prix à la ligne
  > (« l'article et le client proposent, la ligne décide ») ; le lien avec les prix datés de l'Epic 70
  > (`product_prices`). Aucune règle de rattachement automatique qui tranche seule (§ « Un appariement automatique
  > propose, il ne crée jamais »).
  >
  > **Hors de cette issue.** L'affichage HT ou TTC par client (aujourd'hui réglage de la société).
  >
  > Références : plan des factures, point 15 ; fichier d'epic du reste de l'Epic 88, principe 6 ; registre Q-0-3.

## Tâches

- [ ] T0 — En fin d'epic : relever la dette (AC-1), appliquer la méthode (AC-2), écrire la table et le contenu retenu,
      repasser la validation de contenu.
- [ ] T1 — Issues non retenues (AC-3) et issue « listes de prix » (AC-5), textes prêts pour l'orchestrateur.
- [ ] T2 — Entrées retenues, tests d'abord (AC-4, AC-9).
- [ ] T3 — Recoupements (AC-6), notes de version (AC-7), registre et statuts (AC-8).

## Dépendances

- **88-3a, 88-3b, 88-4** terminées et fusionnées dans `epic/tva-8-reste` (ou la branche qui la porte) ; leurs
  rapports de revue sous `kesh-gate-logs/epic-tva/epic-88-reste/`.
- **Epic 85** : fiche 85-8 (AC-3, interface avec la 8.3) et 85-2 (colonne `price_display` posée ou non) — relues à
  AC-6. **Epic 86** : 86-4 (branche `gross`) — relue à AC-6. **Epics 83, 84, 87, TVA-4b** : aucune attente.
- **Orchestrateur** : ouverture des issues (AC-3, AC-5), report au registre, liste des issues peu coûteuses si elle
  arrive.

## Dev Notes

- **Modules** : ceux des entrées retenues, dans le périmètre de 88-3a à 88-4 (aucun neuf) ; `_bmad-output/` (fichier
  d'epic, registre). Aucune dérogation à la règle de splitting attendue (au plus trois correctifs bornés).
- **i18n, manuel, `docs/api-external.md`, audit, RBAC, multi-société, captures** : seulement si une entrée retenue
  les touche ; alors avec les mêmes exigences que la story d'origine (quatre locales, `sitesTotal` recompté, phrase
  vérifiée au code, captures du contrôle visible).
- Messages de commit : `refs #N` seulement ; « validation terminée », jamais un mot-clé de fermeture.

## Choix autonomes et questions produit

- **C-5-1** — Fiche cadre au kickoff, complétée en fin d'epic : inventer de la dette avant le code serait faux
  (précédents 84-7, 85-8).
- **C-5-2** — Méthode de choix écrite d'avance (éligibilité, ordre, contrôle), pour que le choix de fin d'epic se
  vérifie au lieu de se croire.
- **C-5-3** — Un P1 ne consomme pas le plafond et n'attend pas le solde.
- **C-5-4** — Issue « listes de prix » : P3, `enhancement` ; table à part suggérée plutôt qu'un troisième type (le
  `CHECK` à deux valeurs ne s'élargit pas sans migration breaking ; 85-2 C-2-1).
- **C-5-5** — Une issue peu coûteuse au plus (si la liste arrive), en plus du plafond, déclarée avant le développement.
- **Q-5-1** — Faut-il ouvrir l'issue « listes de prix » dès maintenant plutôt qu'au solde ? Tranché : au solde, comme
  le dit le registre (Q-0-3) ; l'orchestrateur peut l'ouvrir plus tôt avec le même texte.

## Notes de version

*Sans objet propre : cette story assemble celles du reste de l'epic (AC-7), et ajoute les siennes si une entrée
retenue change un comportement visible.*

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche cadre créée (agent de fiche, mode non interactif). Statut `drafted`.
