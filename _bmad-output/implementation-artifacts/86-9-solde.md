# Story 86-9 : Solde de l'Epic 86

Status: ready-for-dev

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception). Fiche écrite le 2026-12-10 en mode non interactif,
sur `epic/tva-6-tdfn` (tête `f119fb46b`, phase de préparation : aucune story de l'epic n'est développée). Le contenu
« dette » de cette story **ne peut pas être connu aujourd'hui** : il naît des revues de code des neuf autres stories.
La fiche fixe donc **comment le choisir** à la fin du développement (§ A), avec un critère d'ordre et un plafond, et
prescrit tout ce qui, lui, est connu dès maintenant : relectures d'un tenant, notes de version, registre des
constantes de droit, issues de limite, fiches sorties, compteurs, gates de fin d'epic. Les choix sont écrits sous
« Choix autonomes et questions produit » (C-9-k, Q-9-k), à reporter au registre par l'orchestrateur. Story de solde :
elle ne se découpe pas (C-0-18 : un signal de découpage se déclare, aucune story ne sort plus).*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'Epic 86 ont laissée dans leur périmètre, dans la limite de trois
issues choisies par une règle écrite, relire d'un tenant le manuel et le contrat de l'API de l'epic, vérifier que
chaque constante de droit non confirmée est nommée, sourcée et testée, et remettre à leurs epics les fiches sorties
avec ce qui les vise**,
afin que **l'epic entre dans `main` sans dette connue non tracée, avec une seule voix dans sa documentation, des
limites écrites et suivies, et ses notes de version prêtes pour la release**.

## Contexte

- **Ligne du fichier d'epic** (`_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, tableau des
  stories et § « Story de solde — plafond ») : « dette des stories de l'epic (plafond ci-dessous) ; manuel et
  `docs/api-external.md` relus d'un tenant ; notes de version assemblées ». **Plafond : 3 issues** de dette (LOW de
  revue hors périmètre, constats tracés pendant l'epic) ; le reste s'ouvre en issue (« on trace toujours ») ; les
  issues de limite ne comptent pas dans le plafond.
- **Le CHANGELOG ne s'écrit pas en cours d'epic** (`CLAUDE.md` § *Travailler à plusieurs développeurs*, fichiers
  communs) : les notes de version s'assemblent dans le fichier d'epic, § « Notes de version ». Aucun PDF de manuel
  n'est commité (régénérés à la release) ; le PDF se **contrôle** néanmoins, aplati, sur une génération locale non
  commitée (AC-10).
- **Aucune migration** dans cette story. Aucune route neuve, aucun changement de contrat de l'API, **sauf** si une
  issue retenue en demande un — ce qui l'exclut du choix (§ A, critère d'exclusion E2).
- **État de l'epic** (registre `epic-86-choix-autonomes.md`, C-0-16 à C-0-27) : neuf stories avant celle-ci — 86-1a,
  86-1b, 86-2, 86-3, 86-4a, 86-4b, 86-5a1, 86-5a2, 86-5b ; trois fiches **sorties** au statut `moved` : ex-86-6 (taux
  forfaitaires → epic de suite, C-0-18), ex-86-7 (écriture de décompte TDFN → epic « Comptabiliser et payer »,
  C-0-16), ex-86-8 (transitions de méthode → Epic 87, C-0-17). À la sortie de l'epic, le taux forfaitaire reste
  **non servi** au formulaire (`method_not_served`).
- **Points connus à la rédaction, qui visent cette story** (reprises croisées de la préparation) :
  1. `docs/manual/fr/chapitres/administration/conformite-legale-suisse.tex:57` : « La méthode effective (taux réels)
     est seule supportée ; le taux de la dette fiscale nette (TDFN) ne l'est pas » — périmée par l'epic. La phrase est
     prescrite à **86-5a2 AC-15** ; 86-9 vérifie qu'elle a été faite, et la fait sinon (reprise de 86-5a P1 ; AC-11).
  2. **Écran des codes TVA : formulaire en panneau** (règle d'interface du 10.12, C-0-22) — le dialogue `VatCodeDialog`
     de l'Epic 81 (neuf champs avec *Activité*) est laissé tel quel par 86-2 (C-2-18, Q-2-6) ; candidat au plafond ou
     issue (reprise de 86-2 P2 ; § A).
  3. **Format des taux hors de l'epic** (C-0-21, C-0-24, amendés par C-0-27) : `format_rate` de `crates/kesh-report/src/pdf.rs:2031`
     (« 8.10 % » ; **pas** celui des factures : il sert le PDF du **rapport TVA**, `render_vat_report_pdf` `:2046`,
     que 83-6 retire, et le PDF du formulaire, `pdf/vat_form.rs:252`, `:693`, `:700`, que 86-5b AC-26 bascule sur
     `format_vat_rate` de 85-4a — il peut donc n'avoir plus d'appelant à la fin de l'epic, AC-6) et `formatVatRate` des
     articles (`products/product-helpers.ts:43`, que C-0-27 remplace par `formatSwissRate`), transmis à l'Epic 85 (points E86-24, E86-26 et
     E86-28 de `a-reprendre-epic-85.md` ; le E86-17 y est déclaré sans objet par le E86-28, depuis C-0-27) ; et les **catalogues existants** dont un taux ne suit pas la forme de C-0-27
     (« % » ou espace insécable écrits dans la clé au lieu de passer par le formateur ; l'espace ordinaire de fr-CH,
     elle, est la forme voulue, contrairement à ce que 86-3 P6 relevait sous C-0-24) — reste à vérifier au solde (AC-6).
  4. **Issue de limite du taux annuel** (art. 81 al. 2 OTVA, C-0-7), ouverte par 86-1b (tâche 9) — vérifiée ouverte
     et citée (AC-13).
- **Issues peu coûteuses des modules touchés** : aucune liste reçue du mainteneur au kickoff (fichier d'epic,
  § « Issues peu coûteuses ») ; si elle arrive avant T0, l'AC-5 s'applique ; sinon aucune n'est prise (C-9-7).

## Acceptance Criteria

### A. La dette des stories de l'epic — choix des trois issues

1. **Liste source, une seule.** La dette proposée par les revues de code et les constats de développement des neuf
   stories est tenue par l'orchestrateur, pendant le développement, dans
   `kesh-gate-logs/epic-tva/epic-86/issues-a-ouvrir.md` (hors dépôt ; patron : la liste de l'Epic 84,
   `kesh-gate-logs/epic-tva/epic-84/issues-a-ouvrir.md`) : une entrée numérotée par point, avec son **origine**
   (story, passe, finding : « 86-3 revue P2 L4 »), son **label** proposé (`bug`, `technical-debt`, `documentation`,
   `enhancement`), sa **priorité** (P1 à P4, § *Priorités des défauts*), les **fichiers** qu'elle touche, et son
   état (`à ouvrir`, `[RETENUE PAR 86-9]`, `[RETIRÉE : motif]`). Les points 2 et 3 du Contexte y sont portés dès T0
   s'ils n'y sont pas. **Le fichier a été créé par l'orchestrateur le 2026-12-10, après la validation P1** (quatre entrées,
   avec origine, label, priorité, fichiers et état au relevé de la P3) : il complète ces champs au besoin et y verse, au fil des stories, les
   LOW hors périmètre des revues de code et les constats de développement — sans quoi l'AC-4 n'aurait rien à trier. Le
   label suit la règle du 2026-11-14 : `bug` seulement pour un comportement faux visible.
   **Hors de cette liste** : les LOW de revue **dans le périmètre** d'une story, corrigés dans la story même (règle
   « un LOW qui touche la production peut se corriger dans la story », passe ciblée) — ils n'arrivent pas ici.
2. **Critères d'exclusion** (une entrée qui en satisfait un n'est pas retenue, et reste `à ouvrir`) :
   - **E1** — elle touche un module **hors de l'epic** (fichier absent du tableau « Fichiers communs » du fichier
     d'epic) ou appartient à un autre epic (formateurs de l'Epic 85, fiches sorties) ; **ou** elle porte sur une
     clé, une fonction ou un texte que l'epic n'a pas écrit, même dans un fichier commun (un catalogue i18n est
     commun à tous les epics : une clé antérieure à l'epic reste à son propriétaire) ;
   - **E2** — elle exige une **migration**, une **route neuve** ou un **changement de contrat de l'API** (un ajout de
     champ de `details` ou de notice reste admis, comme 84-7) ;
   - **E3** — c'est une **limite de la conception** (taux annuel, collectivités et fondations, stocks, reçu) : elle
     relève des issues de limite (§ D), jamais du plafond ;
   - **E4** — son coût dépasse **un temps** de développement de cette story (au jugé de l'orchestrateur, écrit :
     plus de deux modules métier, ou une refonte d'écran existant hors de l'epic) ;
   - **E5** — elle est déjà ouverte sur GitHub par quelqu'un d'autre, ou recoupe une issue existante (la recouper
     dans le commentaire, ne pas la doubler).
3. **Critère d'ordre** parmi les entrées restantes, appliqué dans cet ordre jusqu'à départager :
   1. la **priorité** : P1 avant P2, P2 avant P3, P3 avant P4 ;
   2. le **label** : `bug` (comportement faux visible) avant `technical-debt`, puis `documentation`, puis
      `enhancement` ;
   3. l'**effet sur les livres ou la déclaration** : ce qui peut faire déclarer un montant faux (formulaire, XML,
      dépôt, écriture codée) avant ce qui ne touche que l'écran ou les tests ;
   4. la **proximité** : une entrée dont les fichiers sont déjà touchés par 86-9 (manuel, `docs/api-external.md`) ou
      par une autre entrée retenue avant une entrée qui ouvre un module de plus ;
   5. l'**ancienneté** : la première tracée (numéro le plus bas de la liste).

   **Un P1 ne passe pas d'un epic à l'autre sans être nommé** (`CLAUDE.md` § *Priorités des défauts*, engagement 2) :
   un P1 trouvé pendant le développement se corrige dans la story qui le porte, non au solde ; si un P1 arrive
   pourtant à la liste, il est retenu **avant** toute autre entrée, hors plafond s'il le faut, et une exclusion E2, E4
   ou E5 d'un P1 s'écrit au Change Log et au rapport de fin de story avec sa raison (pour décision du mainteneur).
4. **Retenue et trace.** L'orchestrateur applique les AC-2 et AC-3, marque **au plus trois** entrées
   `[RETENUE PAR 86-9]` (moins s'il n'y en a pas trois qui passent les exclusions : le plafond n'est pas un objectif),
   et écrit au Change Log de cette fiche, **avant** T2 : la liste complète triée, l'exclusion ou le rang de chaque
   entrée, et les trois retenues. Pour chaque retenue, il ajoute à cette fiche (section « D. Dette retenue », complétée
   à T1) un critère d'acceptation propre — le défaut, le test qui rougit sans le correctif (écrit avant le code), la
   mutation qui le prouve —, puis une **passe de validation ciblée** de cette section seule, avant tout code (règle de
   clôture de la § *Review Iteration Rule* : une passe qui ne rend aucun finding au-dessus de LOW). Toutes les autres entrées restent `à ouvrir` : le
   mainteneur, ou l'orchestrateur qui a l'accès, les ouvre en issue (« on trace toujours ») ; leur liste avec titre,
   label et priorité est jointe au rapport de fin de story et à la PR de l'epic.
5. **Issues peu coûteuses** (si le mainteneur a donné une liste avant T0) : une ou deux P3 ou P4 des écrans de TVA
   (réglages, codes), du formulaire d'écriture ou de la crate `kesh-vat`, choisies par les mêmes exclusions (E1, E2,
   E4) et le même ordre ; elles **ne comptent pas** dans le plafond de 3 (fichier d'epic) et se déclarent, comme
   les retenues de l'AC-4, au Change Log de cette fiche, avant T2. Elles se ferment par `closes #N` **dans la PR de l'epic**, jamais
   dans un commit (`refs #N`).
6. **Points de format hors de l'epic (point 3 du Contexte), tranchés à T0 sans entrer au plafond** : (a) `grep` des
   catalogues `crates/kesh-i18n/locales/fr-CH/messages.ftl` et du frontend sur un « % » écrit dans une clé qui
   affiche un taux (le formateur le rend, C-0-27) ou sur une espace insécable (U+00A0) avant « % », et sur `format_rate` (`kesh-report`),
   `formatVatRate` et `format_vat_rate` hors des formateurs de 85-4a (`kesh_core::accounting::vat_lines::
   format_vat_rate`, emplacement relu à T0) et `formatSwissRate` (`amount-format.ts`, C-0-27) ; l'état de `format_rate` (`pdf.rs:2031`) se
   relève : appelants restants après 83-6 et 86-5b AC-26, ou aucun — alors la fonction et ses assertions de test
   partent avec le dernier appelant, comme le prescrit 83-6 (`dead_code` rougirait le `clippy -D warnings`), dans
   la story qui retire ce dernier appelant ; si elle subsiste en fin d'epic sans appelant, c'est un défaut de 86-5b,
   corrigé ici hors plafond ; (b) chaque site trouvé hors des fichiers et des clés de l'Epic 86 entre à la liste de
   l'AC-1 avec la mention de l'epic propriétaire (« Epic 81 », « Epic 82 », « Epic 83 » ou « Epic 85 » : exclusion
   E1) et le point est transmis à l'orchestrateur de cet epic s'il ne l'a pas déjà été (Epic 85 : points E86-24, E86-26 et E86-28
   de `a-reprendre-epic-85.md`, le E86-17 étant sans objet). **`formatSwissRate` n'est pas dans la base de la branche**
   (`75f6a73c5` : `amount-format.ts` absent ; la fonction vit sur `release/tva-81-83`, commit `a7f177a2f`) : l'état de
   sa présence dans la branche se relève à T0 (D-5) ; absente, la recherche se tient sur les autres noms et le point
   reste transmis ; (c) un site trouvé **dans** une clé ou un fichier de l'Epic 86 est un défaut de la
   story qui l'a posé : corrigé ici **là où il est** (la clé, et l'appelant qui lui passe un taux non formaté), les
   quatre locales, un test, hors plafond, ligne au Change Log.

### B. Relectures d'un tenant

7. **Manuel FR relu d'un tenant contre le code de l'epic** (`.tex` seulement) : chapitre TVA de
   `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` — § `sec:parametres-tva` (méthode de l'année,
   activités et taux nets : écran *Paramètres → TVA → Activités*, 86-2), § `sec:decompte-tva` et ses sous-sections
   (formulaire TDFN par activité, détail, PDF, CSV, avertissements, XML `simpleTaxRateMethod`, dépôt, rectificatif,
   concordance annuelle, gel du taux net : 86-5a1, 86-5a2, 86-5b), § `sec:codes-tva` et le sélecteur
   (`sec:selecteur-code-tva` : codes d'activité, codes proposés et confirmés, 86-1b, 86-2) ; dans
   `ecritures-comptables.tex`, la saisie en TDFN (§ `sec:code-tva-lignes`, assistant, ligne d'activité TVA comprise,
   parts des activités, avertissements, recodage `sec:recodage-tva` : 86-3) ; dans `facturation.tex` et
   `factures-fournisseurs-et-paiements.tex`, les documents en TDFN (taux légal affiché, avis de la méthode, avoirs,
   soldes, facture fournisseur sans impôt préalable : 86-4a, 86-4b) ; dans l'administration, `securite.tex` (rôles et
   routes `vat-activities`, compte des routes), `sauvegarde-et-restauration.tex` (tables neuves au `.keshbackup`,
   86-1a) ; dans `utilisateur/tracabilite-journal-d-audit.tex` (actions d'audit `vat_activity.*`,
   `vat_net_rate.*`). **Cette liste n'est qu'un point de départ : l'inventaire est clos par une recherche**, jouée
   à T0 et au dernier commit —
   `grep -rnEi 'TDFN|dette fiscale nette|taux forfaitaire|taux net|activité' docs/manual/fr/chapitres --include=*.tex`
   (puis, pour les taux, `grep -rnE '[0-9]\.[0-9]+~?\\?%' docs/manual/fr/chapitres`) — dont **chaque occurrence** est
   lue et classée au Change Log (*juste*, *corrigée*, *hors epic*) : le relevé du 2026-12-10 trouve déjà des
   phrases de la TDFN hors des chapitres nommés (`plan-comptable.tex:434`, `rapports-comptables.tex:641`, `:555`),
   qu'une liste de fichiers aurait laissées. Une seule voix : noms d'écrans et de boutons lus dans le catalogue fr-CH, codes de refus et d'avertissement lus
   dans `errors.rs`, les modules de `kesh-core` qui les déclarent (`vat_lines.rs`, `vat_form.rs`, `vat_settings.rs`…) et les listes de codes du frontend, aucune phrase d'une story contredite par une autre, renvois
   `\S\ref` résolus. **Les taux s'écrivent « 8,1 % »** dans le texte neuf de l'epic — au `.tex`, `8,1~\%`, virgule et
   espace liante de LaTeX, forme du manuel existant (`ecritures-comptables.tex:53`, `:129`, `rapports-comptables.tex:779`)
   et celle qu'a gardée le commit qui applique la décision du mainteneur (`a7f177a2f`, `release/tva-81-83`) ; la règle
   « espace ordinaire, sans insécable » de C-0-27 vise la chaîne que rend le formateur (écran, PDF, messages), non le
   source LaTeX (C-9-12) ; un taux à point dans un texte de l'epic est corrigé, un taux à point dans un texte antérieur
   à l'epic entre à la liste de l'AC-1 (exclusion E1, P4). Chaque écart corrigé est listé au Change Log (fichier,
   phrase avant/après en une ligne).
8. **Limites écrites, chacune une fois et au même endroit** — une sous-section ou un paragraphe « Ce que Kesh ne fait
   pas en TDFN » du chapitre TVA (là où 86-2 et 86-5b l'ont posé ; à défaut, à la fin de `sec:parametres-tva`), qui
   dit, chacune en une ou deux phrases, et sans renvoi à un numéro de story :
   - **le taux net est annuel** : un changement de taux décidé par l'AFC en cours de période (art. 81 al. 2 OTVA)
     n'est pas modélisé — avec le **numéro de l'issue de limite** (AC-13) ;
   - **le taux forfaitaire n'est pas servi** : une année réglée au taux forfaitaire se saisit, mais son formulaire,
     son XML et son dépôt restent refusés (`method_not_served`) ; il viendra d'une version ultérieure (ex-86-6) — avec le
     numéro de l'issue (AC-14 bis) ;
   - **collectivités publiques et fondations** : la loi leur ouvre le taux forfaitaire ; Kesh ne le propose qu'aux
     associations (`org_type`) — avec le numéro de l'issue si elle est ouverte (AC-14), sinon sans numéro ;
   - **changement de méthode** : Kesh ne propose pas encore les écritures de transition (reprise de l'impôt
     préalable, dégrèvement ultérieur, art. 79 et 81 OTVA) — elles se passent à la main (numéro de l'issue, AC-14 bis) ; les **stocks** au
     changement de méthode restent à confirmer (`droit-tva.md` § 11.7) ; **débiteurs et créanciers** : la note de
     droit dit qu'ils se corrigent dans les deux sens (`droit-tva.md` § 4.2, art. 79 al. 4 et art. 81 OTVA) ; que
     rien ne soit à corriger en contre-prestations convenues n'est qu'une **lecture déduite** (C-0-10, « écrit comme
     tel au manuel ») : le manuel la présente comme telle (« selon notre lecture, à confirmer »), jamais comme un
     fait, et sans conseil de ne pas corriger ;
   - **l'écriture de décompte** (impôt TDFN dû au décompte) ne se passe pas encore depuis le décompte déposé :
     elle se saisit à la main (ex-86-7, epic « Comptabiliser et payer », #397) ;
   - **TDFN et contre-prestations reçues** : formulaire non servi (`consideration_not_served`) jusqu'à la prise en
     charge du reçu (C-0-11) ;
   - **les limites de la TDFN posées par les stories du formulaire et du dépôt** (notes de 86-5a1, 86-5a2, 86-5b) :
     pas de fichier XML pour une année antérieure à 2025 ; une correction saisie en TDFN ne se compte plus si l'année
     repasse en méthode effective ; le sens du 415 en TDFN, les numéros des chiffres du formulaire depuis 2025 et
     l'impôt sur les acquisitions au taux légal sont à confirmer (AC-9).
   **Chacune une seule fois** : ces dernières limites s'écrivent au moment du geste qu'elles bornent (formulaire,
   fichier XML, dépôt : `rapports-comptables.tex`, `:641` par 86-5a2 AC-15) ; le paragraphe des limites les
   reprend en **une ligne chacune avec un renvoi `\S\ref`** vers ce passage, sans les recopier en d'autres mots ; le
   relevé de ce qui est dit où se fait à T5 et se déclare au Change Log.
   Le manuel d'administration (`conformite-legale-suisse.tex`) renvoie à ce paragraphe au lieu de le recopier (AC-11).
9. **Les phrases « à confirmer »** du manuel (seuils, périodicités, chiffres du formulaire depuis 2025, 235 des
   diminutions, 415 en TDFN, 399, impôt sur les acquisitions) se relèvent par `grep -rni 'à confirmer'
   docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (sans la casse : « À confirmer avec votre
   fiduciaire », `:853` au relevé du 2026-12-10, échappe à la forme sensible à la casse) (et les chapitres de l'AC-7) et se classent, au Change
   Log, **chacune** dans l'un de ces trois cas, jamais « une à une » sans table : (i) une constante **à confirmer** de
   l'un des **deux** registres — `kesh_vat::droit::CONSTANTES_A_CONFIRMER` (AC-15) ou celui de `kesh-core`
   (`vat_settings.rs`, qui garde `PERIODICITES_TAUX_FORFAITAIRE`, `SEUIL_DECOMPTE_ANNUEL`, `SEUIL_LIBERATION`) :
   même valeur, même mot (« à confirmer ») ; (ii) un point de `droit-tva.md` § 11 **sans constante** (415 en TDFN et
   399 : § 11.5 ; stocks : § 11.7 ; durée avant la TDFN : § 11.2), nommé comme tel ; (iii) une phrase sans l'un ni
   l'autre : écart, corrigé. Aucune valeur écrite dans le manuel qui ne soit dans une constante ou dans un catalogue
   que la doc du registre nomme (« valeurs aussi écrites en toutes lettres »). Ligne au Change Log par écart.
10. **PDF contrôlé, aplati, non commité** : `scripts/mem-guard.sh make -C docs/manual fr` (ou `latexmk -xelatex` sous le
    même plafond : un `lualatex` emballé a déjà emporté des sessions, `CLAUDE.md` § *Plafonds mémoire*) sur le worktree,
    puis pour chaque phrase vérifiée des AC-7 à AC-9 et AC-11 :
    `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' ' | grep -F '<phrase>'` (et `admin-manual.pdf`
    pour l'AC-11) ; la compilation doit être sans erreur et sans renvoi non résolu (`??` absent du texte aplati) ; les
    PDF régénérés sont **remis à leur état commité** avant le commit (`git checkout -- docs/manual/fr/user-manual.pdf
    docs/manual/fr/admin-manual.pdf docs/manual/fr/marketing-brochure.pdf`), et les fichiers intermédiaires de LaTeX
    ne sont pas ajoutés (`git status --porcelain` relu avant le commit), conformément à la règle des fichiers communs.
    **Aucune figure neuve** n'est ajoutée au manuel par cette story (C-9-9). Résultat (phrases trouvées, nombre de `??` : 0) au Change Log.
11. **`conformite-legale-suisse.tex:57`** (ligne au relevé du 2026-12-10, § « Loi sur la TVA (LTVA) ») : si 86-5a2
    AC-15 l'a récrite, la vérifier (TDFN servie, taux forfaitaire non servi, renvoi au paragraphe des limites de
    l'AC-8) ; sinon la récrire ici dans ce sens. La phrase « Le décompte n'est pas rapproché du solde du compte de TVA
    due » est relue contre l'Epic 84 (concordance annuelle déposée) et récrite si l'Epic 84 l'a rendue fausse ; si
    elle sort du périmètre de l'Epic 86, l'écart entre à la liste de l'AC-1 (documentation, P3). Ligne avant/après au
    Change Log.
12. **`docs/api-external.md` relu d'un tenant** contre `crates/kesh-api/src/lib.rs` (routes et rôles), `errors.rs`
    (codes, `details`, `params`) et les sérialisations : la section des activités et taux nets (86-1b : `GET|POST
    /vat-activities`, `GET|PUT|DELETE /vat-activities/{id}`, `…/net-rates`, `…/net-rates/{year}`, la proposition et la
    confirmation `POST …/{id}/codes`, réponse `201 { codes, updatedCodes }`), `GET /vat-activities/shares?year=`
    (86-3, seule source des parts, C-0-19), `activityId` sur `vat-codes` ; les avertissements de saisie
    (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`, parts) ; les documents en TDFN (86-4a ; lignes existantes
    sur la TDFN, au relevé `:534`, `:542`, `:619`, `:645`, `:1162`) ; le formulaire, la concordance, le XML et les
    dépôts servis en TDFN (86-5a1, 86-5a2 : `suppliesPerActivity`, `method_not_served` restant pour `flat_rate`,
    `409 VAT_NET_RATE_FROZEN`). **Les codes et les routes se relèvent par un inventaire clos, non par une liste
    écrite ici** (une énumération omet la forme imprévue : le relevé du 2026-12-10 des fiches nomme déjà
    `VAT_ACTIVITY_NOT_FOUND`, `VAT_ACTIVITY_DUPLICATE`, `VAT_CODE_IN_USE` étendu au changement d'activité,
    `VAT_CODE_REQUIRED`, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, les raisons `sale_method_differs` et
    `expense_nature_account` de `VAT_DOCUMENT_NOT_CODED`, que la liste d'origine omettait) : (a) tout code ou motif
    ajouté entre la base de l'epic et la tête **dans le code de production** — `git diff <base>..HEAD -- crates/kesh-api/src
    crates/kesh-core/src crates/kesh-vat/src`, lignes `+` hors `mod tests` et fichiers `*tests*.rs`, portant une chaîne
    `"[A-Z][A-Z0-9_]+"` (codes de refus et d'avertissement : ils ne vivent pas tous dans `errors.rs`, les
    avertissements de saisie sont déclarés dans `kesh-core`, `vat_lines.rs`, `vat_form.rs`, `vat_settings.rs`…) ou une chaîne `"[a-z]+(_[a-z]+)+"` (motifs et
    raisons des `details` : `method_not_served` vit dans `kesh-core/src/accounting/vat_form.rs` et les services, non
    dans `errors.rs`) — est cherché dans `docs/api-external.md` (`grep -nF`), avec son statut HTTP, son
    `details`/`params` et sa condition ; les chaînes relevées qui ne sont ni un code ni un motif de l'API (clés de
    catalogue, noms de colonne) se classent « hors contrat » au Change Log, une ligne chacune ; (a bis) **un code
    existant dont la condition change** (`VAT_CODE_IN_USE` étendu au changement d'activité, `VAT_CODE_REQUIRED` étendu
    aux années au taux net, `400 VALIDATION_ERROR` qui nomme `activityId` sur `vat-codes`) n'a pas de ligne `+` portant
    son nom : il se relève par les mentions « ⚠️ » des notes de version des neuf fiches (AC-18) et par les sites
    `+` qui le **lèvent** (`grep -nE 'VatCodeInUse|ActivityRequired|VAT_CODE_REQUIRED|VAT_CODE_IN_USE|activityId'` sur le même diff : les noms
    de variante `VatCodeRequired` et autres sont posés par le développement, la recherche se tient donc aussi sur les
    chaînes de code ; le tri `hors mod tests` se fait à la main sur le résultat, un diff ne le sait pas), et sa
    condition neuve est écrite au guide ; (b) toute route ajoutée à `crates/kesh-api/src/lib.rs`
    (même diff) a sa ligne dans le guide, avec son rôle, **et** son sort pour une clé d'API (mutations fermées,
    `API_KEY_ADMIN_FORBIDDEN` ou `API_KEY_OPERATION_FORBIDDEN`, lectures ouvertes), recoupé à la liste des opérations
    réservées à l'interface web (`:82`) et aux encadrés des clés (`:86-98`) ; (c) tout champ de réponse neuf des
    sérialisations de l'epic est décrit. Un code, une route ou un champ sans trace au guide est un écart, corrigé ici
    (le guide, jamais le code pour coller au guide). Chaque changement de contrat (`b`) porte la mention « depuis la
    release de l'Epic 86 » (forme des encadrés existants, `:94`) ; les chaînes décimales restent à point (`"7.80"`,
    C-0-21) ; les taux affichés dans les exemples de messages sont à virgule. Écarts listés au Change Log. Il n'existe
    **pas** de description OpenAPI (`:3020`, « Pas de spécification OpenAPI ») : rien à y suivre.

### C. Limites, constantes, fiches sorties, notes de version

13. **Issue de limite du taux annuel vérifiée ouverte** : « TVA TDFN : le taux net est annuel ; un changement de taux
    décidé par l'AFC en cours de période (art. 81 al. 2 OTVA) n'est pas modélisé » (`enhancement`, P3, ouverte par
    86-1b tâche 9). Vérification par le mainteneur ou l'orchestrateur qui a l'accès (`gh issue view <N> --json state`
    : `OPEN`) ; son numéro est cité au manuel (AC-8) et à `docs/api-external.md` ; si elle n'a pas été ouverte, elle
    l'est maintenant (gabarit `feature_request.yml`), jamais par l'agent de développement s'il n'a pas l'accès. Elle
    ne compte pas au plafond (E3) et **reste ouverte** après l'epic.
14. **Issue de limite des collectivités publiques et des fondations** : prévue à l'ouverture par ex-86-6 (C-6-7),
    sortie de l'epic. Le manuel de l'Epic 86 la nomme comme limite (AC-8) : elle est donc ouverte maintenant si elle
    ne l'est pas (`enhancement`, P3 ; titre de la fiche ex-86-6, « Taux forfaitaires : collectivités publiques et
    fondations non modélisées »), et la fiche ex-86-6 reçoit son numéro (AC-17), pour ne pas la doubler (Q-9-2).
14 bis. **Issues des autres limites écrites au manuel** (« on trace toujours » : un point qu'on décide de ne pas
    traiter s'ouvre en issue, `CLAUDE.md` § *Priorités des défauts* ; Q-9-4) : à l'AC-8, deux limites n'ont ni issue
    ni epic receveur déclaré au dépôt — (a) **le taux forfaitaire n'est pas servi** (formulaire, XML, dépôt, ex-86-6 :
    `enhancement`, P3, titre « Taux forfaitaires : formulaire, fichier XML et dépôt non servis ») ; (b) **les
    écritures de transition de méthode et les stocks** (ex-86-8, proposée à l'Epic 87 : `enhancement`, P3, titre
    « TVA : écritures de transition de méthode (impôt préalable, dégrèvement, stocks) non proposées ») ; elles
    s'ouvrent maintenant si elles n'existent pas (même condition d'accès qu'à l'AC-13 ; les chercher d'abord, pas de
    doublon), leur numéro va au manuel (AC-8), aux notes de version (AC-18) et à la fiche sortie concernée (AC-17).
    **L'écriture de décompte** (ex-86-7) est tenue par l'epic « Comptabiliser et payer » et son issue (#397, lue au
    fichier d'epic) : aucune issue neuve, son numéro est cité. Aucune de ces issues ne compte au plafond (E3).
15. **Registre `CONSTANTES_A_CONFIRMER` de `kesh_vat::droit` relu** (`crates/kesh-vat/src/droit.rs`) : chaque entrée
    est une `pub const` du module dont le bloc de doc contigu dit **« à confirmer »**, nomme sa **source** (article de
    loi ou d'ordonnance, Info TVA, eCH-0217) et l'**état lu** (`droit-tva.md`, date), et a un **test de valeur** ; la
    `valeur` du registre égale la constante (forme `"a, b"` pour un tableau). Liste attendue à la sortie de l'epic
    (à recontrôler à T0, une ligne au Change Log par constante, test qui la garde cité) :
    | Constante | Story | Valeur attendue |
    |---|---|---|
    | `SEUIL_PART_ACTIVITE_PCT` | 86-1a | 10 |
    | `PERIODES_AVANT_CADUCITE` | 86-1a | 3 |
    | `SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES` | 86-1a | 502400000 |
    | `SEUIL_TDFN_IMPOT_CENTIMES` | 86-1a | 10800000 |
    | `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` | 86-1a | 3 |
    | `CHIFFRES_FORMULAIRE_SIMPLE` | 86-5a1 | `"200, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510, 900, 910"` |
    | `CHIFFRE_PAR_ACTIVITE` | 86-5a1 | 322 |
    | `DIMINUTIONS_SIMPLE_AU_235` | 86-5a1 | true |

    (Recompté le 2026-12-10 depuis les fiches : cinq constantes à 86-1a AC-6 — `SEUIL_PART_ACTIVITE_PCT`,
    `PERIODES_AVANT_CADUCITE`, `SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES`, `SEUIL_TDFN_IMPOT_CENTIMES`,
    `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` — plus trois à 86-5a1 AC-1 : **huit** ; périmètre : le registre de
    `kesh_vat::droit` seul.)

    Les constantes **confirmées** (`PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE`) n'y figurent
    pas et leur doc dit « Confirmée ». Toute constante ajoutée par une story de l'epic et absente de ce tableau est
    relevée (Change Log) et vérifiée de même ; toute constante du tableau absente du code est un écart de la story qui
    devait la poser (arrêt, l'orchestrateur décide). En plus : (a) aucune valeur de droit de la TDFN en second
    littéral en code de production (`grep -rnE '\b(5_?024_?000|108_?000|502_?400_?000|10_?800_?000)\b' crates/
    --include=*.rs` : seuls `droit.rs` et les tests ; même recherche sur `322` pris comme nombre
    entier seul (`grep -rnE '(^|[^0-9.])322([^0-9.]|$)' crates/kesh-core crates/kesh-api/src --include=*.rs` ; les
    identifiants d'entreprise de test du type `CHE-109.322.551` n'en sont pas) : aucun site hors de la constante et
    des tests) ; (b) le registre de `kesh-core`
    (`vat_settings.rs`) ne porte plus les noms passés et renvoie à `kesh_vat::droit` (86-1a AC-7) ; (c) si le
    mainteneur a confirmé une valeur depuis la conception (`droit-tva.md` § 11), la constante ne change pas dans
    cette story : le point entre à la liste de l'AC-1 (Q-9-3) ; (d) **le second registre** : `CONSTANTES_A_CONFIRMER`
    de `kesh-core` (`vat_settings.rs`) garde, après 86-1a AC-7, `PERIODICITES_TAUX_FORFAITAIRE`,
    `SEUIL_DECOMPTE_ANNUEL` et `SEUIL_LIBERATION` (et eux seuls, par ses tests de valeur et de balayage, restés
    verts) : leur doc dit « à confirmer », nomme source et état lu, et les phrases du manuel qui les citent
    (périodicités du taux forfaitaire, seuils du décompte annuel et de la libération) y renvoient (AC-9, cas (i)).
16. **Fiches sorties : statut et en-tête.** `86-6-taux-forfaitaires.md`, `86-7-ecriture-decompte-tdfn.md`,
    `86-8-transitions-methode.md` portent `Status: moved` et l'encadré de sortie (epic receveur, registre C-0-16,
    C-0-17, C-0-18) ; `sprint-status.yaml` les porte à `moved` (ou au statut équivalent que le registre emploie) et
    non à `backlog` ; aucune fiche de l'Epic 86 ne les cite autrement que « ex-86-6 (epic de suite) », « ex-86-7
    (epic “Comptabiliser et payer”) », « ex-86-8 (transitions, Epic 87) » (`grep -nP '(?<!ex-)\b86-(6|7|8)\b'` — la forme « ex-86-6 » est la bonne et ne se relève pas — sur
    `_bmad-output/implementation-artifacts/86-*.md` (hors `86-*-validation-prompt-*.md`) et le fichier d'epic, hors
    des trois fiches elles-mêmes, des Change Logs datés et des noms de fichier : chaque occurrence restante est
    corrigée ou justifiée au Change Log ; un relevé sans l'exclusion rend plus de cent occurrences presque toutes
    justes, et ne contrôle rien).
17. **Fiches sorties : reprises transmises.** Chaque fiche sortie reçoit, avant son « Dev Agent Record », une section
    **« Reprises transmises par l'Epic 86 »** qui liste, une ligne chacune avec son origine, les points des reprises
    croisées et du registre qui la visent — liste relevée à la rédaction, à compléter à T0 depuis
    `kesh-gate-logs/epic-tva/epic-86/reprises-croisees.md` et les Change Logs des fiches (tout point « ex-86-6 »,
    « ex-86-7 », « ex-86-8 » ou « 86-6 », « 86-7 », « 86-8 ») :
    - **ex-86-6** : la section des activités ne reçoit que `years` — lui ajouter `rules.flatRateAllowed` (86-2 P1) ;
      son AC-16 (équivalences `flat_rate` réservées aux associations) est tenue par 86-1b (C-1-13) et se réduit à ses
      tests (86-1 P1) ; la clé de colonne `vat-form-column-flat-rate` est posée par 86-5b, ses AC-20 et AC-21
      renvoient à `vatFormRateColumnLabels` et aux aides E2E `creerActiviteAvecTaux` / `reglerAnneeSimple` (paramètre
      `method`) (86-5b P1) ; la garde 409 de l'export a été retirée par 86-5a1 (86-5a P1), son AC-9 est à relire ;
      les avertissements des 10 % et de la caducité ne valent pas pour le taux forfaitaire (C-0-13) ; un seul
      formateur de taux (C-0-27, qui amende C-0-24) ; règle d'interface du 10.12 (C-0-22) ; numéro de l'issue des collectivités (AC-14)
      et de celle du taux forfaitaire non servi (AC-14 bis) ; ramener `PERIODICITES_TAUX_FORFAITAIRE` (`kesh-core`) et
      `PERIOD_MONTHS_FLAT_TAX_RATE` (`kesh-vat`, `checks.rs:65`) à une seule constante de `kesh_vat::droit` (86-1a,
      C-1-1) ; réemployer sans reprise ce que 86-5a1, 86-5a2 et 86-5b écrivent générique pour `flat_rate` (leurs
      D-5 : `variante_simple`, `isSimpleVatMethod`, `vatFormRateColumnLabels`, garde du taux net, doc de
      `MethodNotServed`) ; validation P2 non faite ;
    - **ex-86-7** : `vat_return_lines.amount` vaut 0 sur les lignes d'activité (86-5a P1) ; l'instantané TDFN est
      celui de 86-5a1 ; la garde « écriture de décompte non codable » revient d'abord à tva4b-1 (C-0-12) ; aucune
      passe de validation faite ;
    - **ex-86-8** : lister au dialogue des transitions les lignes dont le sens change avec la méthode (415 porté par
      une ligne de base en TDFN) (86-5a P1 ; 86-5a1 D-7) ; la route `GET /api/v1/vat-settings/years/{year}/transitions`
      se crée avec elle (fichier d'epic, § Routes) ; C-0-10, Q-0-3 ; stocks (`droit-tva.md` § 11.7) ; règle
      d'interface du 10.12 (C-0-22) pour son dialogue ; numéro de l'issue des transitions et des stocks (AC-14 bis) ;
      aucune passe de validation faite.
    Les renvois « 86-1 », « 86-4 », « 86-5a » de ces fiches ne sont **pas** réécrits (leur encadré de sortie donne la
    correspondance). **Remise** : pour chaque epic receveur, l'orchestrateur dépose une note hors dépôt, ou complète
    celle qui existe, avec le chemin de la fiche sur `epic/tva-6-tdfn`, son commit, et la liste ci-dessus — trois
    notes : `kesh-gate-logs/epic-tva/a-reprendre-tva4b.md` (ex-86-7, epic « Comptabiliser et payer »),
    `kesh-gate-logs/epic-tva/a-reprendre-epic-87.md` (ex-86-8, **et** le point de 87-1a C-1a-16 : en faisant passer
    `Received` à « servi », tenir compte de `RaisonNonServi::Received { au_taux_net }`, seule la forme
    `au_taux_net: false` devenant servie) et `kesh-gate-logs/epic-tva/a-reprendre-taux-forfaitaires.md` (ex-86-6,
    epic de suite sans clé encore) ; la remise est citée au Change Log. Les points « à transmettre à l'Epic 85 » des
    reprises croisées (85-1, 85-4a, 85-5) sont vérifiés présents dans `a-reprendre-epic-85.md` (section « Points que
    les fiches de l'Epic 86 … demandent » : les points **E86-12 à E86-28** au relevé du 2026-12-10 (le fichier les numérote
    `E86-n`, numéros uniques ; les points 1 à 18 des Epics 87 et 88 qui le précèdent ne sont pas de cet epic), chacun
    avec son origine entre parenthèses ; les E86-17, E86-24 et E86-27 se lisent avec l'annotation du E86-28 (C-0-27)), complétés sinon ;
    de même, l'état de `format_rate` (AC-6) est transmis à l'orchestrateur de l'Epic 83 si 83-6 est développée
    avant 86-5b.
18. **Notes de version de l'epic assemblées** dans le fichier d'epic, § « Notes de version » (le texte provisoire a
    été corrigé par l'orchestrateur après la validation P1, commit `a3ee8f672` : « servis en TDFN, le taux forfaitaire
    restant non servi » ; l'assemblage le remplace par les notes complètes), depuis les sections « Notes de version » des neuf fiches et de celle-ci — repérées **par leur titre**
    (`grep -n '^#\+ Notes de version'` sur chaque fiche, au dernier état : les numéros de ligne relevés le 2026-12-10
    se périment, 86-1a `:488`, 86-1b `:498`, 86-2 `:680`, 86-3 `:884`, 86-4a `:812`, 86-4b `:385`, 86-5a1 `:881`, 86-5a2
    `:510`, 86-5b `:1005`) —, **sans** celles des fiches sorties (elles partent avec leurs epics), dédoublonnées,
    en une seule voix, rangées *Ajouté / Modifié / Corrigé / Sécurité*, avec un paragraphe *Limites* qui reprend l'AC-8
    en une ligne par limite (numéros d'issue compris). **En tête**, deux avertissements :
    - ⚠️ **Sauvegarde complète avant la mise à jour** : la release porte une migration de cet epic
      (`20261218000001_vat_activities`, DDL seul, non breaking, `kesh_version_min_required` inchangé par elle ; les
      migrations des autres epics de la même release s'ajoutent à l'assemblage de la release) ; Kesh écrit sa
      sauvegarde `backup/pre-upgrade/` avant de migrer, et le retour à la version précédente passe par la sauvegarde
      d'avant la mise à jour (base, `.keshbackup` et dossier des documents) ;
    - ⚠️ **Changements de contrat de l'API** — la liste se **recompte** depuis les mentions « ⚠️ Changé (contrat de
      l'API) » et « ⚠️ » des notes des neuf fiches, non depuis cette énumération, qui en donne le contenu au relevé du
      2026-12-10 : formulaire, concordance, XML et dépôts servis en TDFN (`200` au lieu de `409 VAT_FORM_UNAVAILABLE`
      `method_not_served`, qui reste rendu pour le taux forfaitaire) ; factures, avoirs, soldes et factures
      fournisseur d'une année en TDFN ou au taux forfaitaire (contre-prestations convenues) écrits TVA comprise, sans
      ligne de TVA, et `400 VAT_CODE_REQUIRED` à la validation d'une ligne chiffrée sans code (86-4a) ; `POST` et
      `PUT /vat-codes` qui refusent une vente imposable valide en TDFN ou au taux forfaitaire sans activité
      (`400 VALIDATION_ERROR`, champ `activityId`) et `VAT_CODE_IN_USE` étendu au changement d'activité (86-1b) ;
      `409 VAT_NET_RATE_FROZEN` (86-5a2) ; en méthode effective, une ligne d'un code d'activité qui porte un
      avertissement bloquant (86-5a1) ; la colonne `Activité` ajoutée en dernière position du CSV des lignes comptées
      (86-5b) ; et le changement visible de l'affichage des taux à l'écran et au PDF du formulaire (« 8.10 % » →
      « 8,1 % », 86-5b P2). Le tableau « Contrat de l'API » du **fichier d'epic** (complété par l'orchestrateur après la
      validation P1, commit `a3ee8f672` : refus de `vat-codes` sans activité, `VAT_CODE_REQUIRED`, ligne d'activité
      en effective, colonne CSV ; la ligne « Refus neufs limités aux routes et champs neufs » devenue « Refus neufs des
      routes neuves ») est relu contre cette liste et la liste recomptée ; tout écart restant se corrige. Le commit `891e7323d` y a déjà
      porté `VAT_CODE_IN_USE` étendu au changement d'activité et corrigé la phrase sur la « description OpenAPI »
      (« Kesh n'a pas de description OpenAPI ») : la relecture le **constate** au lieu de le refaire.
    Le `CHANGELOG.md` n'est **pas** écrit. Les notes de cette fiche s'y fondent (section « Notes de version »
    ci-dessous).

### D. Dette retenue (complétée à T1)

19. *(Section vide à la rédaction.)* Une sous-section par issue retenue à l'AC-4 (au plus trois), chacune avec :
    l'entrée de la liste et son origine ; le défaut (au code, ligne citée) ; le critère d'acceptation ; le test écrit
    avant le code, qui rougit sans le correctif ; la mutation qui le prouve ; i18n (quatre locales), manuel, captures
    (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/epic-tva/epic-86/e869/`) et E2E si l'entrée
    touche un contrôle visible ; la ligne de notes de version. Section validée par une passe ciblée avant T2 (AC-4).

### E. Compteurs et transverses

20. **Compteurs recomptés depuis la source** (jamais incrémentés), après la reprise des têtes des Epics 84 et 85
    (C-0-1) et toute fusion :
    - `ls crates/kesh-db/migrations/*.sql | wc -l` égale les **deux** sites du total de
      `docs/migrations-idempotence-audit.md` (`## Table d'audit (N migrations)` et la ligne `Total`) et
      `grep -c '^| .20' docs/migrations-idempotence-audit.md` (le `.` est le
      guillemet inverse d'ouverture de la colonne du nom de fichier) ; la somme des trois compteurs de partition (`yes`,
      `tracked-by-sqlx`, `no`) égale le total ; la ligne de `20261218000001_vat_activities.sql` est **dans** le
      tableau, à sa place chronologique, après les migrations des Epics 84, 85, 87, 88 présentes dans la branche ;
    - la migration de l'epic est la dernière de la branche ou son ordre a été tranché à l'intégration (C-0-2 : renommée
      avant toute application persistante si un autre epic a pris une date postérieure, P8) ;
    - le squash `crates/kesh-db/test-schema/0001_schema_squash.sql` contient `vat_activities`, `vat_net_rates` et
      `vat_codes.activity_id`, et la garde `test_schema_guard.rs` est verte (gate) ;
    - `crates/kesh-db/migrations.sha384` est à jour (garde de son test verte) ; les tables neuves sont à l'inventaire
      du `.keshbackup` (test d'inventaire de la sauvegarde vert, liste close des absences admises inchangée) et à la liste
      de `migrations_fresh_install.rs` ; `published_migrations_keep_their_checksums` est vert (P8 : aucune migration
      publiée n'a été modifiée) ;
    - `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` est celui que la garde recompte (5173 au relevé du
      2026-12-10, avant l'epic) ; la garde de parité des catalogues est verte ;
    - P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relu, chaque site résolu par version ou
      gardé (aucun site neuf depuis 86-1a sans garde) ; P7 : la migration de l'epic (DDL seul) n'est pas au registre
      `POST_RESTORE_BACKFILLS` et `every_data_backfill_migration_is_triaged` est vert.
    Chiffres et commandes au Change Log, avec leur périmètre.
21. **Aucune issue fermée par un commit** (`<base>` = `75f6a73c5`, tête de `epic/tva-4-depots` d'où la branche est
    partie, pour les AC-12, AC-21 et AC-22) : `git log <base>..HEAD --format=%B | grep -niE
    '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'` vide sur toute la branche de l'epic (seuls des `refs #N`) ; les
    `closes #N` éventuels (AC-5, issues retenues si elles existaient déjà sur GitHub) ne s'écrivent que dans la PR de
    l'epic.
22. **Aucun nom propre dans les fichiers versionnés de l'epic** : ni nom de personne ou d'entreprise, ni nom de
    logiciel concurrent, ni chemin absolu d'un poste de travail, ni nom d'IA ou de modèle, ni ligne
    `Co-Authored-By`. La liste de ces termes **ne s'écrit pas dans un fichier versionné** (elle se désignerait
    elle-même) : l'orchestrateur la tient hors dépôt (`kesh-gate-logs/epic-tva/epic-86/termes-interdits.txt`, un terme
    par ligne, chemins de poste et mentions d'attribution compris) et la commande se joue ainsi :
    `git diff <base>..HEAD | grep -E '^\+' | grep -nEf <fichier des termes>`, vide, puis
    `git log <base>..HEAD --format=%B | grep -nEf <fichier des termes>`, vide ; commande (sans le contenu du fichier) et
    résultat au Change Log.

## Tasks / Subtasks

- [ ] **T0 — Étape 0** : lire au code les dépendances (§ Dépendances, D-1 à D-6), lignes citées au Change Log ;
  arrêt et « À reprendre de 86-x » si l'une manque ; trancher les points de format (AC-6) ; porter à la liste les
  points 2 et 3 du Contexte (AC-1) ; liste du mainteneur reçue ou non (AC-5).
- [ ] **T1 — Choix des issues (AC-1 à AC-5)** par l'orchestrateur : liste triée, exclusions, rangs, au plus trois
  retenues, écrit au Change Log ; section D complétée (AC-19) ; **passe de validation ciblée** de la section D ;
  aucun code avant.
- [ ] **T2 — Tests d'abord** pour chaque issue retenue (AC-19), mutations rouges puis rétablies.
- [ ] **T3 — Correctifs** des issues retenues ; i18n, manuel, captures, E2E selon AC-19.
- [ ] **T4 — Constantes de droit (AC-15)** : registre relu, tableau confirmé ligne à ligne, `grep` des seconds
  littéraux.
- [ ] **T5 — Manuel (AC-7 à AC-11)** : relecture d'un tenant, paragraphe des limites, phrases « à confirmer »,
  `conformite-legale-suisse.tex:57` ; PDF généré, aplati, contrôlé, puis remis à son état commité.
- [ ] **T6 — `docs/api-external.md` (AC-12)**.
- [ ] **T7 — Issues de limite (AC-13, AC-14, AC-14 bis)** : vérification ou ouverture par qui a l'accès ; numéros
  reportés au manuel, à `docs/api-external.md`, aux notes de version et aux fiches sorties concernées.
- [ ] **T8 — Fiches sorties (AC-16, AC-17)** : statut, renvois, section « Reprises transmises », notes de remise
  (trois notes hors dépôt, plus le complément de celle de l'Epic 85).
- [ ] **T9 — Notes de version (AC-18)** dans le fichier d'epic.
- [ ] **T10 — Compteurs et transverses (AC-20 à AC-22)**.
- [ ] **T11 — Gates de story** au dernier commit de code (§ Gates) ; puis **T12 — gates de fin d'epic**.

## Tests prescrits

Les tests de la dette retenue sont écrits à T1 (section D). Ceux que la story exige dès maintenant sont des
**gardes existantes** dont l'état vert se constate au gate, et que la relecture ne doit pas affaiblir :

| Garde | Fichier | Ce qu'elle tient |
|---|---|---|
| registre des constantes de droit (valeurs, noms `pub const {nom}:`, balayage « à confirmer ») | `crates/kesh-vat/src/droit.rs` (`mod tests`, 86-1a, 86-5a1) | AC-15 |
| registre de `kesh-core` et égalité des valeurs dérivées | `crates/kesh-core/src/accounting/vat_settings_tests.rs` | AC-15 (b) |
| `test_schema_guard` | `crates/kesh-db/tests/test_schema_guard.rs` | AC-20 (squash) |
| triage des backfills, fenêtre d'import | `crates/kesh-db/src/post_restore.rs` (tests) | AC-20 (P7) |
| parité des catalogues, `sitesTotal` | `frontend/src/lib/shared/i18n-keys.test.ts` | AC-6 (c), AC-20 |
| textes cohérents (dont G19, URL de version) | `crates/kesh-api/tests/textes_coherents.rs` | AC-7, AC-12 (aucune régression des gardes de texte) |

Si la relecture du manuel ou de l'API corrige un texte qu'une garde de texte lit, la garde reste verte **sans**
affaiblissement de son assertion ; un changement d'assertion se motive au Change Log.

## Gates

**De la story** (au dernier commit de code, `CLAUDE.md` § *Test Locally First*) : `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, **nextest complète** (base remise à zéro avant), gate
frontend (`npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`), E2E partiel des specs
touchées par la dette retenue (aucune si aucune issue retenue ne touche l'écran). Une story qui ne touche que la
documentation, au cas où aucune issue ne serait retenue, garde ce gate parce qu'elle précède la fin d'epic.

**De fin d'epic** (après cette story, sur la tête de la branche de l'epic, avant la PR) — prescrits ici, joués à T12 :
1. **`scripts/gate-ci.sh <base>`** : la commande de la CI en environnement fermé (`cargo test` un processus par
   binaire, `-j1 --test-threads=1`), chiffres déclarés tels qu'ils ont tourné ;
2. **E2E complet** (`npm run test:e2e`, montage de `CLAUDE.md`), jugé fichier par fichier contre la liste des échecs
   attendus de `docs/testing.md` § « Les échecs attendus » ;
3. **Recette de montée depuis la dernière image publiée** (`scripts/recette-montee.sh --image <dernière image publiée>
   …`, `docs/testing.md`) : la migration de l'epic s'applique ; la sauvegarde `backup/pre-upgrade/` est écrite
   **avant** la migration ; les écarts d'empreinte **propres à l'epic** se limitent aux tables neuves
   (`vat_activities`, `vat_net_rates`), à `vat_codes` (colonne `activity_id`, toutes à `NULL`) et à
   `_sqlx_migrations` ; **les autres écarts sont ceux des migrations de la branche que l'image de départ ne porte
   pas** — au relevé du 2026-12-10, la dernière image publiée (v0.26.0) ne porte aucune des six migrations
   `20261203000001` à `20261211000001` des Epics 81 à 84 et 88 (gels, `20261210000001_account_freezes`) : le journal liste les migrations appliquées, et chaque
   écart d'empreinte est rattaché à l'une d'elles, aucun n'est « inexpliqué » ; `kesh_version_min_required`
   inchangé **par la migration de l'epic** (la valeur lue après la montée égale celle que fixent, le cas échéant,
   les migrations antérieures de la branche) ; le binaire précédent refuse de démarrer sur la base migrée (migration inconnue, § *Migration breaking
   policy*) ; retour par le dump et import du `.keshbackup` de la version précédente à empreintes identiques ; un
   `.keshbackup` de la version de l'epic portant des activités et des taux nets se réimporte dans une installation
   neuve de la même version à empreintes identiques. Journal sous `kesh-gate-logs/epic-tva/epic-86/` ;
4. **revue du code d'intégration** des fusions (Epics 84, 85 repris par la branche) avant la PR (`CLAUDE.md`
   § *Fusions et fichiers communs*), interactions sans conflit de texte comprises.

**Revue** : la story passe la boucle de la § *Review Iteration Rule* (revue de code, puis passe ciblée sur la dernière
remédiation tant que celle-ci touche du code ; une passe qui ne rend aucun finding au-dessus de LOW clôt). Son prompt
**nomme le manuel** (`.tex` *et* PDF aplati, AC-10) et l'inventaire de l'AC-7, `docs/api-external.md` et l'inventaire
de l'AC-12 parmi ses axes, et exige la liste des axes exercés et non exercés ; il interdit les commandes qui écrivent.

Aucun de ces gates ne se déclare vert sans avoir tourné ; un gate non joué s'écrit « non joué » avec sa raison.

## Dev Notes

### État lu à la rédaction (2026-12-10, `epic/tva-6-tdfn`, tête `f119fb46b` ; aucun code de l'epic écrit)

- Migrations : 107 fichiers, dernière `20261211000001_vat_returns.sql` ; `docs/migrations-idempotence-audit.md` :
  « Table d'audit (107 migrations) », ligne `Total` à 107. La migration de l'epic (`20261218000001`) et celles des
  Epics 85 (`20261214000001`), « Comptabiliser et payer » (`20261215000001`) et 87 (`20261216000001`) n'y sont pas
  encore.
- `sitesTotal: 5173` (`frontend/src/lib/shared/i18n-keys.test.ts:1666`).
- Manuel : chapitre TVA dans `rapports-comptables.tex` (`sec:parametres-tva` `:494`, `sec:decompte-tva` `:521`,
  `sec:depot-tva` `:597`, `sec:codes-tva` `:701`, `sec:selecteur-code-tva` `:775`) ; saisie dans
  `ecritures-comptables.tex` (`sec:code-tva-lignes` `:111`, `sec:recodage-tva` `:494`) ; administration :
  `conformite-legale-suisse.tex:57` (phrase périmée, voir AC-11).
- `docs/api-external.md` : mentions existantes de la TDFN (Epics 81 à 83) aux lignes `:534`, `:542`, `:619`, `:645`,
  `:1162` ; aucune section des activités (posée par 86-1b).
- `crates/kesh-vat/src/droit.rs` : absent (posé par 86-1a) ; constantes de la TDFN encore dans
  `crates/kesh-core/src/accounting/vat_settings.rs:203-305`.
- `sprint-status.yaml` : `86-9-solde: backlog` (`:1675`).
- Fiches sorties : `86-6` `Status: moved` (P1 faite, P2 non faite), `86-7` et `86-8` `Status: moved` (aucune passe) ;
  aucune n'a de section « Reprises transmises ».

### Ce qui doit être préservé

- Le contrat de l'API tel que les stories l'ont livré : la relecture corrige la **documentation**, jamais le code
  pour coller à la documentation sans le dire ; un écart où c'est le code qui est faux entre à la liste de l'AC-1
  (bug, avec sa priorité) ou, s'il est dans le périmètre d'une story et trivial, se corrige ici hors plafond avec
  test (ligne au Change Log, passe ciblée).
- Les valeurs des constantes de droit (aucune modifiée par cette story, Q-9-3).
- Les PDF des manuels commités (non régénérés dans la branche).
- Les fiches sorties : seuls leur statut, une section ajoutée et la correction de renvois cassés ; ni leurs AC ni
  leurs choix.

### Pas de dérogation à la règle de splitting

Modules touchés hors dette retenue : documentation (`docs/manual/fr/`, `docs/api-external.md`), artefacts
(`_bmad-output/`). Avec la dette retenue, au plus trois issues filtrées par E1 et E4 (modules de l'epic, deux modules
métier au plus chacune) : le total reste sous cinq modules dans le cas attendu. Si l'AC-4 retenait un ensemble qui
porte la story au-delà, le signal se déclare (C-0-18) et la section D se développe dans un second temps avec sa
propre revue de code complète.

### Project Structure Notes

- Aucune migration, aucun fichier sous `crates/kesh-db/migrations/` ; aucun PDF commité ; aucun `CHANGELOG.md`.
- Fichiers hors dépôt : `kesh-gate-logs/epic-tva/epic-86/issues-a-ouvrir.md` (liste, orchestrateur),
  `kesh-gate-logs/epic-tva/a-reprendre-<epic>.md` (remises), `kesh-gate-logs/epic-tva/epic-86/e869/` (captures et
  journaux).

### References

- Conception : § 0 (signaler, jamais bloquer), § 1.4, § 2.3, § 12 « TVA-6 » ; `droit-tva.md` § 11 (points à
  confirmer), § 11.5, § 11.7.
- Registre : C-0-1, C-0-2, C-0-6, C-0-7, C-0-10, C-0-11, C-0-13, C-0-16 à C-0-27 ; C-1-13, C-2-18, Q-2-6, C-6-7.
- `CLAUDE.md` : § *Priorités des défauts* (story de solde, « on trace toujours », étiquette `bug`), § *Issue Tracking
  Rule* (mots-clés de fermeture), § *Review Iteration Rule* (le prompt nomme le manuel ; PDF aplati ; recompte),
  § *Migration breaking policy* (P5 à P8), § *Test Locally First*, § *Travailler à plusieurs développeurs* (fichiers
  communs, revue du code d'intégration).
- Modèle : `84-7-solde.md` (Epic 84).

## Dépendances (à recontrôler à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-1a à 86-5b | Les neuf stories `done`, fusionnées dans `epic/tva-6-tdfn` ; chacune a écrit ses « Notes de version » et son manuel (`.tex`) ; les LOW hors périmètre de leurs revues sont dans la liste de l'AC-1. Si l'une manque : arrêt, l'orchestrateur décide. |
| **D-2** | 86-1a | `kesh_vat::droit` et `CONSTANTES_A_CONFIRMER` (AC-6 de 86-1a), lecture par `kesh-core` sans second littéral (AC-7 de 86-1a) ; migration, squash, `sha384`, ligne d'audit. |
| **D-3** | 86-1b | Issue de limite du taux annuel ouverte (tâche 9) et son numéro ; section des activités de `docs/api-external.md`. |
| **D-4** | 86-5a1, 86-5a2 | Constantes `CHIFFRES_FORMULAIRE_SIMPLE`, `CHIFFRE_PAR_ACTIVITE`, `DIMINUTIONS_SIMPLE_AU_235` au registre ; 86-5a2 AC-15 (`conformite-legale-suisse.tex:57`) faite ou non (AC-11 s'adapte). |
| **D-5** | Epic 85 ; release des Epics 81 à 83 | Formateurs de taux de C-0-27 présents dans la branche (AC-6) : `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) et `formatSwissRate` (`frontend/src/lib/shared/utils/amount-format.ts`, absente de la base `75f6a73c5`, posée sur `release/tva-81-83` par `a7f177a2f`) ; sinon le point de format reste transmis et l'AC-6 se tient par le `grep` et la transmission seuls. |
| **D-6** | Epics 84, 85 (têtes reprises, C-0-1) | Migrations des autres epics présentes ou non : les compteurs de l'AC-20 se recomptent sur l'état réel de la branche. |

## Notes de version

- **Documentation** — Le manuel dit en un seul endroit ce que Kesh ne fait pas encore en TDFN (taux net annuel,
  taux forfaitaire non servi, collectivités publiques et fondations, écritures de transition et stocks, écriture de
  décompte, contre-prestations reçues), avec les issues qui les suivent.
- *(Les lignes des issues retenues à T1 s'ajoutent ici.)*

## Choix autonomes et questions produit

### Choix

- **C-9-1** — Le contenu « dette » se choisit **à la fin du développement** par une règle écrite (exclusions E1 à E5,
  ordre en cinq clés), appliquée et tracée par l'orchestrateur avant tout code, et validée par une passe ciblée de la
  section D. Motif : la fiche ne peut pas connaître la dette d'aujourd'hui ; une règle écrite rend le choix
  contestable. Alternative : laisser le choix libre à l'orchestrateur (non vérifiable). Réversible.
- **C-9-2** — Liste source unique hors dépôt (`issues-a-ouvrir.md`, patron de l'Epic 84), et non dans le dépôt :
  `CLAUDE.md` § *Issue Tracking Rule* interdit une liste de défauts versionnée en parallèle de GitHub ; la liste est
  une file d'attente de création, non un suivi. Alternative : ouvrir chaque point au fil de l'eau (pas d'accès GitHub
  pendant le développement en autonomie).
- **C-9-3** — Le plafond n'est pas un objectif : moins de trois retenues si moins de trois passent les exclusions.
- **C-9-4** — Les limites de l'epic s'écrivent **en un seul paragraphe** du chapitre TVA, que le manuel
  d'administration cite (AC-8, AC-11), plutôt que dispersées dans les fiches qui les ont posées. Motif : une seule
  voix ; les sorties de 86-6, 86-7 et 86-8 ont laissé les limites qu'elles devaient écrire sans propriétaire.
- **C-9-5** — Les PDF se génèrent pour le contrôle et ne se commitent pas (règle des fichiers communs) : contrôle
  aplati, puis remise à l'état commité.
- **C-9-6** — Les points de format hors de l'epic (formateurs de l'Epic 85, `format_rate` de `kesh-report`, catalogues antérieurs) sont transmis ou
  listés (E1) et ne consomment pas le plafond ; un défaut de format dans une clé de l'Epic 86 se corrige ici, hors
  plafond (défaut de l'epic lui-même).
- **C-9-7** — Sans liste du mainteneur avant T0, aucune issue « peu coûteuse » n'est prise ; elles ne comptent pas
  dans le plafond si elles arrivent (fichier d'epic).
- **C-9-8** — La remise des fiches sorties passe par une section dans la fiche (versionnée sur la branche) et une note
  hors dépôt pour l'orchestrateur receveur, sans écrire dans les branches des autres epics (on ne touche pas aux
  branches d'un autre).
- **C-9-9** — **Aucune figure neuve au manuel** dans cette story : les captures de la dette retenue vont aux journaux
  (`kesh-gate-logs/`), comme celles des stories de l'epic (C-2-11 de 86-2, qui réservait la possibilité d'une
  figure « à 86-9 si le mainteneur la veut » ; 86-3 de même). Alternative : une figure PNG de l'écran des activités
  ou du formulaire TDFN sous `docs/manual/fr/screenshots/` — non prise sans demande du mainteneur. Réversible : oui.
- **C-9-10** — **Les inventaires se font par recherche close, non par liste** (AC-7 : phrases de la TDFN du manuel ;
  AC-12 : codes, routes et champs du guide d'API ; AC-9 : phrases « à confirmer ») : motif, `CLAUDE.md` § *Inventorier
  les sites non résolus* — une énumération de formes laisse passer la forme imprévue (`plan-comptable.tex:434`,
  `VAT_ACTIVITY_NOT_FOUND`). Alternative : les listes nommées de la fiche d'origine (ouvertes). Réversible : oui.
- **C-9-11** — **Un P1 de dette n'attend pas le solde** (AC-3) : engagement 2 de la § *Priorités des défauts* ; il se
  corrige dans la story qui le porte, ou, arrivé ici, passe avant les autres entrées, et son exclusion se nomme.
  Alternative : le laisser au même ordre que les autres (la règle d'ordre le placerait déjà en tête, mais sans
  l'obligation de nommer l'exclusion). Réversible : oui.
- **C-9-12** — **Au manuel, le taux s'écrit `8,1~\%`** (virgule, espace liante de LaTeX) : C-0-27 fixe la chaîne
  que rend le formateur (« espace ordinaire, pas d'insécable » à l'écran, au PDF et dans les messages, où une
  insécable posait des problèmes d'encodage, point 27 de `a-reprendre-epic-85.md`) ; le source LaTeX n'est pas rendu par ce formateur, et le
  commit qui applique la décision du mainteneur (`a7f177a2f`) a gardé `8,1~\%` au manuel. Motif : ne pas récrire
  les taux existants du manuel ni laisser un « % » seul en début de ligne. Alternative : espace ordinaire au `.tex`
  (`8,1 \%`, coupure de ligne possible avant « % »), non prise sans décision du mainteneur. Réversible : oui.

### Questions produit

- **Q-9-1** — L'écran des codes TVA en panneau (règle du 10.12) doit-il être pris par le solde ? *Tranchée par la
  règle* : il entre à la liste et suit l'ordre de l'AC-3 ; c'est une refonte d'un écran de l'Epic 81 (neuf champs),
  probablement exclue par E4 et alors ouverte en issue (`enhancement`, P3). Suivi : à l'AC-4.
- **Q-9-2** — L'issue des collectivités publiques et des fondations, prévue par ex-86-6, s'ouvre-t-elle dès l'Epic 86 ?
  *Tranchée* : oui, puisque le manuel de l'Epic 86 nomme la limite (« on trace toujours ») ; ex-86-6 reçoit son
  numéro et ne la rouvre pas.
- **Q-9-3** — Si le mainteneur confirme une constante de droit avant le solde, la story la met-elle à jour ?
  *Tranchée* : non — une valeur de droit change par une story qui en mesure l'effet (formulaire, avertissements,
  manuel) ; le solde l'inscrit à la liste. Suivi : selon la réponse du mainteneur.
- **Q-9-4** — Les limites écrites au manuel sans issue ni epic receveur déclaré (taux forfaitaire non servi, transitions
  de méthode et stocks) appellent-elles une issue maintenant ? *Tranchée* : oui (AC-14 bis) — « on trace toujours »
  vaut pour un point qu'on décide de ne pas traiter, et une fiche `moved` n'est pas un suivi qui se retrouve à la
  recherche des issues ; la version d'origine de cette fiche répondait « non » pour les stocks, au motif que la fiche
  ex-86-8 les porte, et laissait aussi sans issue le taux forfaitaire (*validation P1*). Les limites tenues par un epic
  existant et son issue (écriture de décompte, #397) n'en reçoivent pas de neuve.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** — passe complète. Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 10 MEDIUM, 15 LOW.
  Origine : la fiche d'origine (aucun recyclage, première passe). MEDIUM : (M1) `format_rate` (`pdf.rs:2031`) décrit
  comme celui des factures alors qu'il sert le PDF du rapport TVA (retiré par 83-6) et celui du formulaire (basculé
  par 86-5b AC-26), avec risque de fonction sans appelant (`dead_code`) — reprise de 86-5b P4 non appliquée ; (M2) AC-9
  « une à une » inatteignable (399, 415, acquisitions n'ont pas de constante) et le second registre de `kesh-core`
  (`PERIODICITES_TAUX_FORFAITAIRE`, `SEUIL_DECOMPTE_ANNUEL`, `SEUIL_LIBERATION`) ignoré ; (M3) liste des limites de
  l'AC-8 incomplète au regard des notes de 86-5a1, 86-5a2 et 86-5b, et risque de doublon avec 86-5a2 AC-15 (`:641`) ;
  (M4) « débiteurs et créanciers n'ont rien à corriger » écrit comme un fait au manuel alors que `droit-tva.md` § 4.2
  dit qu'ils se corrigent dans les deux sens (C-0-10 : lecture déduite) ; (M5) liste des changements de contrat de
  l'AC-18 incomplète (refus de `vat-codes` sans activité, `VAT_CODE_REQUIRED`, colonne CSV, ligne d'activité en
  effective) et documents « en TDFN » sans le taux forfaitaire ; le tableau du fichier d'epic faux sur les refus neufs ;
  (M6) AC-12 : liste de codes ouverte (omet `VAT_ACTIVITY_NOT_FOUND` et d'autres), sort des routes pour une clé d'API
  non contrôlé, « description OpenAPI » inexistante (`api-external.md:3020`) ; (M7) AC-7 : liste de fichiers au lieu
  d'un inventaire clos (`plan-comptable.tex:434`, `rapports-comptables.tex:641` hors liste), `tracabilite-journal-d-audit`
  rangé à tort à l'administration ; (M8) gate de montée : écarts d'empreinte « limités aux tables neuves » faux, la
  dernière image publiée (v0.26.0) ne portant pas les six migrations des Epics 81 à 84 ; (M9) règle d'ordre sans traitement
  des P1 (engagement 2) ; (M10) limites écrites au manuel sans issue (taux forfaitaire non servi, transitions,
  stocks) contre « on trace toujours », Q-9-4 répondait « non ». LOW : numéros de ligne des notes de version périmés ;
  « au kickoff… de cette story » (AC-5) ; E1 ambigu pour une clé de catalogue antérieure et mention « Epic 85 » (AC-6) ;
  AC-6(c) « catalogue seulement » insuffisant (l'appelant passe le taux) ; AC-16 `grep` qui relève les formes justes
  « ex-86-x » ; AC-17 : trois notes de remise sans nom, transmissions manquantes (constante unique de périodicité,
  D-5 des fiches du formulaire, point 87-1a C-1a-16), « point 17 » seul ; AC-20 `grep -c` à guillemet inverse
  échappé (relevé nul), garde `322` bruyante (identifiants `CHE-109.322.551`), inventaire du `.keshbackup` et gardes
  de migration non nommés ; AC-21 et AC-22 sans `<base>` ni commande ; AC-10 `make fr` hors plafond mémoire et
  `git checkout` à joker ; la fiche fait silence sur les figures que C-2-11 et 86-3 lui laissaient (C-9-9) ; boucle de
  revue de la story non prescrite ; fichier `issues-a-ouvrir.md` inexistant (AC-1) et clôture de l'AC-4 énoncée « aucun
  MEDIUM restant ». Remédié : Contexte (point 3), AC-1, AC-3 (+ P1), AC-4 à AC-6, AC-7 à AC-10, AC-12, AC-14 bis (neuf),
  AC-15 (d, 322), AC-16 à AC-18, AC-20 à AC-22, tâches T7 et T8, § Gates (recette de montée, revue), C-9-9 à C-9-11
  (neufs), Q-9-4 (réponse changée). Valeurs greppées après patch : `format_rate`, « une à une », « 86-6 », « Epic 85 »,
  `:488`, `\b322\b`, « TDFN et en taux forfaitaire ». Statut : reste `drafted` (la passe a rendu dix MEDIUM ; une passe
  ciblée sur la remédiation — AC-6, AC-7 à AC-9, AC-12, AC-14 bis, AC-18, gate de montée, Q-9-4 — suit).
- 2026-12-10 — **Validation P1, complément** (registre C-0-27, reçu après le commit de la passe) : le formateur de taux
  à l'écran est `formatSwissRate`, au serveur `format_vat_rate`, **espace ordinaire**, pas d'insécable ; Contexte point 3,
  AC-6 (la recherche vise désormais le « % » écrit dans une clé et l'insécable, non l'espace ordinaire) et AC-7 (taux du
  manuel) réécrits en conséquence ; renvoi du registre étendu à C-0-27. Aucun décompte ajouté (reprise de décision).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée (remédiation de la P1 et son complément C-0-27,
  commits `41d5ea757` et `802400605`). Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW. Les trois
  MEDIUM viennent de la remédiation de la P1 (recyclage) : (M1) AC-7 prescrivait au manuel « espace ordinaire avant
  `\%`, sans insécable », contre le manuel existant (`8,1~\%`, `ecritures-comptables.tex:53`, `:129`,
  `rapports-comptables.tex:779`) et contre le commit qui applique la décision du mainteneur (`a7f177a2f`, qui garde
  `8,1~\%`) — remédié : `8,1~\%` au `.tex`, C-0-27 visant la chaîne du formateur (C-9-12, neuf) ; (M2) AC-12 :
  l'inventaire « clos » ne lisait que `errors.rs`, alors que les avertissements et les motifs (`method_not_served`,
  `kesh-core/src/accounting/vat_form.rs`) vivent dans `kesh-core`, et qu'un code existant dont la condition change
  (`VAT_CODE_IN_USE`, `VAT_CODE_REQUIRED`, `VALIDATION_ERROR` sur `activityId`) n'a aucune ligne `+` à son nom —
  remédié : diff des trois crates de production, codes et motifs, plus (a bis) pour les conditions étendues ; (M3)
  D-5 nommait encore les formateurs de 85-4a et 85-4b « (C-0-24) », et `formatSwissRate` n'est pas dans la base de la
  branche (`amount-format.ts` absent de `75f6a73c5`, posé sur `release/tva-81-83` par `a7f177a2f`) — remédié : D-5 et
  AC-6. LOW (remédiés) : AC-1 (`issues-a-ouvrir.md` créé depuis, sans les champs prescrits) ; Contexte point 3 et AC-6
  (points « 17, 24 et 26 » de `a-reprendre-epic-85.md` : le 17 est sans objet, le 28 annote) ; AC-17 (liste de points
  « 12 à 15, 17, 20 à 26 » qui omettait 16, 18, 19, 27, 28 ; numérotation non unique du fichier) ; AC-18 (le fichier
  d'epic corrigé depuis par `a3ee8f672`, il lui manque `VAT_CODE_IN_USE` étendu, et sa phrase sur une description
  OpenAPI inexistante) ; AC-9 (`grep` sensible à la casse, « À confirmer » `:853`) ; gate de montée (les six
  migrations comprennent celle de l'Epic 88, `20261210000001_account_freezes`) ; renvois au registre « C-0-24 »
  (Contexte, AC-17) ; AC-7 (avertissements lus dans `errors.rs` seul). Reprise croisée « Depuis 86-9 P1 » appliquée
  (fichiers créés, fichier d'epic complété) ; « C-2-19 caduque » (`reprises-croisees.md:188`) sans objet ici. Valeurs
  greppées après patch : `17, 24`, `C-0-24`, `insécable`, `Epics 81 à 84`, `OpenAPI`, `errors.rs`, `n'existe pas`,
  `Refus neufs`. Statut : reste `drafted` (la passe a rendu trois MEDIUM ; une passe ciblée sur cette remédiation —
  AC-6, AC-7, AC-12, AC-17, AC-18, D-5, C-9-12 — suit).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** — passe ciblée (remédiation de la P2, commit `435dde2af`). Décompte
  avant remédiation : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW. Remédiations de la P2 lues au code et jugées justes : `8,1~\%`
  au manuel (`ecritures-comptables.tex:53`, `:129`, `rapports-comptables.tex:779`, accord des fiches 86-2, 86-3, 86-4b,
  86-5b), C-9-12 (cohérent avec C-0-28 du registre), `formatSwissRate` absent de la base (`amount-format.ts` non
  versionné à `75f6a73c5`, présent à `a7f177a2f` sur `release/tva-81-83`), D-5, inventaire AC-12 (`"VAT_` : 13, 9 et 5
  occurrences dans `vat_lines.rs`, `vat_form.rs`, `vat_settings.rs` ; `method_not_served` `vat_form.rs:356`), les six
  migrations de `v0.26.0..HEAD` (dont `20261210000001_account_freezes`), `kesh-vat` présent. LOW (remédiés) : (L1) les
  points de `a-reprendre-epic-85.md` sont numérotés `E86-n`, numéros uniques, depuis la remédiation de la P2 (« points
  24, 26 et 28 », « numérotation non unique », « 12 à 28 ») — Contexte point 3, AC-6, AC-17 ; (L2) AC-18 : le fichier
  d'epic porte déjà `VAT_CODE_IN_USE` étendu et la phrase OpenAPI corrigée (`891e7323d`) — la relecture le constate ;
  (L3) AC-1 : le fichier `issues-a-ouvrir.md` compte quatre entrées avec champs, non « trois d'une ligne » ; (L4)
  AC-12 (a bis) : le nom de variante `VatCodeRequired` est une conjecture (aucune fiche ni aucun code ne le pose) —
  recherche aussi par les chaînes de code et `activityId`, tri `hors mod tests` à la main. Les quatre viennent de la
  remédiation de la P2 ou de l'état des fichiers voisins après elle (aucun de la fiche d'origine). Reprises croisées
  relues : rien de neuf pour 86-9. Valeurs greppées après patch : `points 24`, `le 17 `, `VatCodeRequired`, `trois
  entrées`, `non unique` (restes : entrées d'historique du Change Log, laissées). Signal de découpage : aucun.
  Statut : `ready-for-dev` (aucun finding au-dessus de LOW).
