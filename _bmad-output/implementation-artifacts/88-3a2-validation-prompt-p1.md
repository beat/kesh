Tu es la passe **P1** de validation (`bmad-create-story validate`, revue adversariale de fiche) de la story
**88-3a2** de l'Epic 88 de Kesh (reste : « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde »). Contexte frais : tu ne connais pas les passes précédentes, sauf par le Change Log de la fiche
et leurs rapports. Mode : **passe complète (P1), modèle B**.

Lis d'abord en entier `<station>/kesh-gate-logs/epic-tva/epic-88-reste/consignes-communes.md` et respecte-le à la lettre (aucune compilation, aucun test, aucun
script ; écriture seulement dans le worktree et sous `<station>/kesh-gate-logs/epic-tva/epic-88-reste/`).

Worktree : `<station>/kesh-wt/e88r-epic`. Fiche : `_bmad-output/implementation-artifacts/88-3a2-prix-ttc-validation-api.md`.

Mission :
1. Revue adversariale de la fiche contre (a) la conception et ses annexes
   (`<station>/kesh-gate-logs/epic-tva/conception-finale.md` : § 0, § 1.6, § 2.1, § 9, § 12 « TVA-8 » ; `plan-factures-tva.md` points 12 à 15 ; `droit-tva.md` § 1.2 ; le courrier `<station>/kesh-gate-logs/mails/2026-12-06-prix-ht-ttc.md`), (b) le fichier d'epic
   `_bmad-output/planning-artifacts/epic-88-reste-prix-manuel.md` (noms partagés, interfaces) et le registre `epic-88-reste-choix-autonomes.md`, (c) le code
   réel du worktree (chaque affirmation de la fiche sur le code se vérifie au `grep -nF`, ligne citée), (d) les fiches
   dont elle dépend (Epic 88 sœurs `88-3a`, `88-3b`, `88-4`, `88-5` ; Epics 81 à 84 sur la branche, 83-6 pour #1692 ; Epic 85 sur `epic/tva-5-documents` s'il existe, Epics 87 et TVA-4b dans leurs worktrees — lecture seule) : ce qu'elle en attend existe-t-il, sous ce nom et cette forme ? (e) le `CLAUDE.md`
   (P1–P8 si migration, i18n quatre locales, manuel, captures, API externe, audit, RBAC, multi-société, splitting,
   pattern batch).
   Cherche : AC non testables ou contradictoires, oublis, règles propres à un utilisateur (interdit : conception
   générique — méthodes, périodicités, convenu et reçu), erreurs de droit ou de comptabilité (sens des écritures,
   débit/crédit, signes, arrondis), défauts de sécurité (RBAC, société), concurrence (verrou optimiste, ordre des
   verrous, transactions), un chemin d'écriture qui contournerait un gel, un refus là où la conception dit
   « signaler », un appariement qui créerait au lieu de proposer, DRY (le symétrique existe peut-être déjà), un
   inventaire de sites qui ne serait pas clos.
   Axes imposés de cette passe : Fiche issue du découpage de 88-3a (commit 51b960dea, table de correspondance en tête) : vérifie qu'aucun AC, test ni mutation de 88-3a n'est perdu ni doublé entre 88-3a1 et 88-3a2, et la couture (C-3a1-1, C-3a2-1). Interface avec l'Epic 85 (epic-85-documents-codes.md et fiches 85-3, 85-4a sur epic/tva-5-documents, worktree <station>/kesh-wt/e85-epic) ; reprises croisées ; taux « 8,1 % ». Points propres : validation (bases par ligne en per_line, C-4a-25 de 85-4a), avoirs, API et priceType absent = net (C-0-9), is_no_op_change (factures par 85-4a, articles et réglages ici), MCP typePrix, priceDisplay, miroir SQL et parité, inventaire des sites, notes de version.
   **Toujours** : (a) applique d'abord, dans ta remédiation, les entrées de `<station>/kesh-gate-logs/epic-tva/epic-88-reste/reprises-croisees.md` qui concernent cette fiche (et vérifie celles déjà appliquées) ; (b) décisions du mainteneur du 2026-12-10 (consignes communes, fin) : taux en « 8,1 % » en français, et règle d'interface (formulaire de quatre champs ou plus dans un panneau de la page, fiche à historique en page entière, fenêtre de création rapide réduite aux champs indispensables) — pour une fiche d'écran, chaque formulaire et dialogue s'y conforme.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent d'une
   remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<station>/kesh-gate-logs/epic-tva/epic-88-reste/88-3a2-validate-p1.md` : findings, **liste des axes exercés et de ceux non
   exercés** (une passe qui ne la donne pas ne compte pas).
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple et dans le périmètre)
   dans la fiche ; après chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une
   question produit va dans la section des choix de la fiche (tranche comme le dirait la conception). Une incohérence
   d'une **autre** fiche ou du fichier d'epic se signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P1 » : décompte C/H/M/L, modèle (« passe complète (P1), modèle B », sans nom
   de modèle), ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe rend 0 finding
   au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Versionne ce prompt dans
   `_bmad-output/implementation-artifacts/88-3a2-validation-prompt-p1.md` en remplaçant le préfixe de station des
   chemins par `<station>` (aucun chemin absolu de station dans un fichier versionné). Commit :
   `docs(88-3a2) : validation P1` (la fiche et le prompt seulement, chemins exacts ; si
   `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push.

Quand tout est fini, écris ton rapport final court dans `<station>/kesh-gate-logs/epic-tva/epic-88-reste/done/88-3a2-validate-p1.md` (en dernier) :
décompte C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de
splitting éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final, SHA du commit. Rends-le
aussi, court.
