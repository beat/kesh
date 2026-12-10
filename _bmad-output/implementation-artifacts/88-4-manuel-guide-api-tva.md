# Story 88-4 : Manuel et guide de l'API de la TVA

Status: ready-for-dev

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.4 ; registre C-0-6).
**Documentation seule** : aucune migration, aucun code de production. Une **liste de contrôle par epic** (81, 82, 83,
84, TVA-4b, 85, 86, 87, 88) : pour chaque fonction visible, la section du manuel qui la décrit et la section de
`docs/api-external.md` qui en donne le contrat — vérifiée contre le code, ligne citée. **refs #1692** (déjà soldée par
l'Epic 83, story 83-6 : relue, non refaite). **PDF contrôlés à la release seulement** (AC-8) ; aucun PDF commité, aucune
compilation de LaTeX par la story. Texte neuf selon `docs/manual/guide-de-redaction.md` (AC-13) ; taux en « 8,1 % » et
vocabulaire d'interface de la règle du 2026-12-10 (AC-12).

## Story

En tant qu'**assujetti qui tient sa TVA dans Kesh, et qu'intégrateur de son API**,
je veux **un chapitre de la TVA, dans le manuel utilisateur et le manuel d'administration, et une section TVA du guide
de l'API, qui disent exactement ce que fait le code des Epics 81 à 88 — ni plus, ni moins**,
afin que **je puisse configurer, saisir, déclarer, corriger, comptabiliser et payer ma TVA sans découvrir à mes dépens
un écart entre le produit et sa documentation**.

## Contexte

- Fichier d'epic, principe 7 : « Le manuel et le guide de l'API disent ce que fait le code, rien de plus : 88-4 relit
  d'un tenant le chapitre TVA des deux manuels et `docs/api-external.md` contre le code des Epics 81 à 87 et TVA-4b,
  et complète ce qui manque. #1692 est déjà soldée par l'Epic 83 (story 83-6) : 88-4 ne la refait pas. »
- Registre : **C-0-1** (88-4 se développe sur la branche qui porte **tous** les epics de la TVA, sinon le manuel
  décrirait du code absent) ; **C-0-6** (liste de contrôle par epic, chaque point vérifié au code).
- Conception § 12, ligne 8.4 : « chapitre complet du manuel utilisateur et du manuel d'administration ;
  `docs/api-external.md` » ; § 9.2 (contrats changés par epic).
- **`docs/manual/guide-de-redaction.md`** (ISO 24495-1 : seuils de 25 mots, trois parties par section, un terme par
  notion, aucune version ni numéro d'issue dans le corps d'un chapitre) : le prompt de développement et celui de chaque
  revue de cette story le citent (guide, point 11).
- `CLAUDE.md` : § *Le prompt d'une passe doit NOMMER le manuel* (PDF aplati avant de greper :
  `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; § *Inventorier les sites NON RÉSOLUS* ; § *Synchroniser TOUTES les
  docs avant tout push* (4-bis : macro de version et PDF à la release).

### #1692 — ce qui l'a soldée (relu, rien à refaire)

- Commit `ed41aa3a5` « docs(e836) : ce que le décompte TVA ne lit pas, au manuel » (« refs #1692 »), story 83-6,
  partie C (solde, issue proposée par le mainteneur dans le plafond ; registre de l'Epic 83, C-6-15).
- Texte, sur `release/tva-81-83` : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:528`,
  `\paragraph{Ce que le décompte ne lit pas.}` (lignes sans code TVA, autre juridiction, rôles différés, jour non
  couvert par une inscription, base d'un achat ou d'une correction, aucun document, « seulement de leurs écritures,
  et une fois codées ») ; et `:582`, `\paragraph{Ce que la concordance ne lit pas.}`.
- ⚠️ **Ce commit n'est pas sur cette branche** : `epic/tva-8-reste` part de `75f6a73c5` (`epic/tva-4-depots` d'alors),
  qui avait repris `epic/tva-3-xml` jusqu'à la fusion de 83-5b (`c66827d75`), **avant** 83-6. `grep -rn 'Ce que le
  décompte ne lit pas' docs/manual/fr/` y rend zéro au 2026-12-10. *(Relevé de la validation P1, même jour :
  `epic/tva-4-depots`, depuis, a fusionné `release/tva-81-83` (`3e90e2b42`, Epics 81 à 83 publiés) : `ed41aa3a5` y est,
  48 commits d'avance sur cette branche ; le manuel y porte les paragraphes `rapports-comptables.tex:528`, `:532`,
  `:582`.)* 88-4 les trouve à la reprise de la branche de release (C-0-1) ; **tout numéro de ligne du recensement ci-après
  se relit à cette reprise**, il ne vaut que pour l'état lu.
- Ce que 88-4 en fait : **relire** le paragraphe contre le code des Epics 84 à 88 et le compléter s'il est devenu
  faux, sans rouvrir l'issue. Cas certains : il dit que le décompte ne lit « aucun document » (vrai après l'Epic 85 :
  le décompte lit les écritures codées que les documents écrivent ; à dire) ; il exclut les rôles différés (vrai ;
  l'Epic 87 transfère au règlement, à dire) ; le paragraphe « Les périodes indisponibles »
  (`release/tva-81-83:…/rapports-comptables.tex:532`) et toute phrase disant que Kesh ne produit pas le décompte d'une
  année en TDFN ou en taux forfaitaire (la première version de `ed41aa3a5` en portait une) deviennent fausses avec
  l'Epic 86.

### Recensement — ce que la documentation dit déjà (2026-12-10)

Deux bases lues, parce qu'aucune branche ne porte encore tout : **`release/tva-81-83`** (Epics 81, 82, 83 complets,
gels de l'Epic 88, 83-6 comprise) et **cette branche** (`epic/tva-8-reste` = `epic/tva-4-depots` : Epic 84, 84-1 à
84-5 fusionnées ; 83 sans 83-6). Lignes de cette branche sauf mention.

| Epic | Fonction visible | Manuel (section, ligne) | `docs/api-external.md` (ligne) |
|---|---|---|---|
| 81 | codes TVA, jeu suisse, chiffres datés, juridiction | `rapports-comptables.tex:701` `sec:codes-tva` (`:602` sur release) | ressources `/vat-codes` (18 mentions) |
| 81 | taux à la date du document | `facturation.tex:154` `sec:prix-taux-ligne` ; `carnet-d-adresses.tex:80` (article) | `:886` « Le taux de TVA à la date du document » |
| 81 | réglages par année (assujettissement, méthode, périodicité, mode, convention de prix) | `rapports-comptables.tex:494` `sec:parametres-tva` | `/vat-settings` (17 mentions) |
| 81 | ligne codée (`vat`), code par défaut d'un compte | `ecritures-comptables.tex:111` `sec:code-tva-lignes` ; `plan-comptable.tex:50` `sec:code-tva-defaut` | `:513` ; `:1802` |
| 82 | assistant de TVA de la saisie | `ecritures-comptables.tex:27` (paragraphe « L'Assistant TVA », sans étiquette : `sec:assistant-tva` à poser, AC-4) | `:608` |
| 82 | attributs de ligne | `ecritures-comptables.tex:437` `sec:modifier-attributs` | `:561` |
| 82 | codes par défaut proposés | `plan-comptable.tex:397` | `:1815` |
| 82 | recodage, appariement | `ecritures-comptables.tex:494` `sec:recodage-tva` | `:1859`, `:1939` |
| 82 | code à l'acceptation (rapprochement, prestataires) | `import-bancaire.tex:653` `sec:tva-acceptation`, `:454`, `:578`, `:647` | `:1149` |
| 83 | formulaire tiré du grand livre, détail, PDF/CSV | `rapports-comptables.tex:521` `sec:decompte-tva` | `/vat-periods` (13 ; 18 sur release) |
| 83 | concordance, corrections d'impôt préalable | `rapports-comptables.tex:559` | `concordance` (40) |
| 83 | XML eCH-0217 | `rapports-comptables.tex:583`, `:613` | `/xml` (14) |
| 83 | ancien rapport retiré | release seulement (83-6) | ⚠️ cette branche mentionne encore `reports/vat` (2 mentions) |
| 84 | dépôt, gel des décomptes déposés | `rapports-comptables.tex:597` `sec:depot-tva` ; `ecritures-comptables.tex:254-257`, `:339-354` (tableau des gels) ; `securite.tex:113`, `:125` | `:2639` ; `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` (9 chacun) |
| 84 | rectificatif, réouverture | `rapports-comptables.tex:643`, `:649` | `:2759` |
| 84 | concordance annuelle | `rapports-comptables.tex:679` `sec:concordance-tva` | `annual` (20) |
| 84 | pièces du dépôt (84-6a/b, non fusionnées) | — | — |
| 88 (gels) | gel de compte, le plus strict l'emporte | `plan-comptable.tex:295` `sec:gel-compte` ; `ecritures-comptables.tex:402` | `:2018` ; `ACCOUNT_FROZEN` (36) |

**Écarts déjà relevés** (chacun avec sa ligne lue ; **propriétaire** = la story qui doit l'avoir corrigé avant 88-4 :
88-4 les **relit à la reprise** et ne corrige que ce qui reste, sans refaire le travail d'une story de solde) :

1. `administration/conformite-legale-suisse.tex:57` (cette branche) : « La méthode effective (taux réels) est seule
   supportée ; le taux de la dette fiscale nette (TDFN) ne l'est pas » ; `:85` : « Le format de décompte officiel AFC
   (e-décompte ESTV) … restent hors périmètre à ce stade ». Propriétaires : **83-6** (sa fiche, `:328`, traite `conformite-legale-suisse.tex:67` et `:85` — XML — et `:57`
   — « Le décompte n'est pas rapproché du solde du compte de TVA due ») ; **86-9** pour la TDFN (story nommée au fichier
   de l'Epic 86, `:133`, fiche pas encore écrite au 2026-12-10). Sur `epic/tva-4-depots`, `:131` dit « Kesh ne garde pas les décomptes
   déposés » et `:132` « Il ne gère ni le taux de la dette fiscale nette, ni les taux forfaitaires, ni les
   contre-prestations reçues » : propriétaires **84-7** (conservation, fiche 84-7 `:202`), **86-9**, **87-6**.
2. `administration/securite.tex:113`, `:125` (et `:70`, `:77`) : « depuis la version qui introduit leur dépôt » — à
   remplacer par la version publiée **au moment de la release** (le numéro n'est connu qu'au tag) : 88-4 laisse une
   marque cherchable (`% VERSION-A-POSER`) et la liste des sites au Dev Agent Record ; la reprise du numéro se fait à la
   préparation de la release (CLAUDE.md, 4-bis).
3. `administration/le-serveur-mcp.tex:182` : « Les rapports de TVA … ne sont pas servis à l'agent ». Au 2026-12-10,
   `grep -rniE 'tva|vat' crates/kesh-api/src/mcp/outils/mod.rs crates/kesh-api/src/mcp/outils/rapports.rs` rend zéro :
   la phrase est vraie sur cette branche. Propriétaire : **83-6** (sa fiche, `:345`, la réécrit). 88-4 la relit contre
   les outils MCP au développement (Q-4-1).
4. `docs/api-external.md:2636-2637` (cette branche) : commentaire HTML « 83-2 : retirer la phrase suivante avec l'ancien
   rapport » et phrase « L'ancien rapport `GET /reports/vat` reste servi jusqu'à la story qui le remplace » ; la route est
   encore montée (`crates/kesh-api/src/lib.rs:1780-1783`). Propriétaire : **83-6**. 88-4 vérifie à la reprise que la
   route, le commentaire et la phrase ont disparu et que la rupture n'est écrite **qu'une fois** (AC-6).
5. `#1692` : paragraphes de `rapports-comptables.tex:528, 532, 582` (sur `epic/tva-4-depots`) à compléter si un epic
   ultérieur les rend faux (ci-dessus).
6. `administration/securite.tex:70` : l'énumération des routes réservées à l'Administrateur, qu'une clé d'API ne peut pas
   atteindre, nomme « taux de TVA, … codes TVA et installation du jeu suisse » mais **pas** les mutations des réglages de
   TVA par année (`POST` et `PUT`/`DELETE …/vat-settings/registrations`, `PUT`/`DELETE …/vat-settings/years/{year}`,
   groupe Administrateur : `crates/kesh-api/src/lib.rs:378-391`) ; `docs/api-external.md:2158-2160` les nomme. À ajouter
   (88-4 relève ainsi, route par route, le rôle de chaque route de la TVA au groupe de `lib.rs` qui la monte).
7. Phrases de **limite** que des epics rendent fausses (classe à clore, AC-2) : `ecritures-comptables.tex:639`
   (« compte de TVA différée : pas encore pris en charge par Kesh », Epic 87) ; `docs/api-external.md:3087`
   (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`, Epic 87) ; `conformite-legale-suisse.tex:132` ; `ecritures-comptables.tex:71-73` ;
   et, **hors du périmètre des deux manuels mais à lister pour la préparation de la release** (CLAUDE.md, liste de
   contrôle 2, 3 et 4) : `marketing-brochure.tex:70-71` et `:244-245` (« une entreprise assujettie à la TVA ne peut pas
   encore y tenir ses livres »), `website/index.html:111` et `:184`, `README.md:59`, `website/roadmap.html:54`. 88-4 ne
   les réécrit pas (promesse du produit : décision du mainteneur à la release) ; elle les liste au Dev Agent Record.

## Acceptance Criteria

1. **AC-1 — Étape 0 : la base.** 88-4 se développe sur la branche qui porte les Epics 81 à 88 et TVA-4b (C-0-1) ; le
   Change Log cite le SHA et, pour chaque epic, le commit de fusion qui le prouve (`git log --merges --oneline`). Un epic
   absent de la branche n'est pas documenté par 88-4 (sa liste reste ouverte, écrite comme telle) ; le manuel ne décrit
   jamais du code absent. À l'étape 0, le Change Log dit aussi, pour chaque ligne du recensement et chaque écart (1 à 7),
   si le numéro de ligne cité tient encore sur la base reprise.
2. **AC-2 — Une table de contrôle par epic** au Dev Agent Record : une ligne par fonction visible (route, écran, refus,
   avertissement, réglage, changement de contrat) avec (a) le site du code qui la réalise (fichier:ligne lue), (b) la
   section du manuel (utilisateur ou administration, fichier:ligne), (c) la section de `docs/api-external.md`
   (ligne), (d) le verdict : **dit vrai**, **corrigé**, **ajouté**, ou **angle mort assumé** (motivé). La table part
   du recensement ci-dessus et des listes « ce que chaque epic doit avoir écrit » (AC-3) ; elle est **close** : toute
   fonction trouvée au code sans ligne (routes de `crates/kesh-api/src/lib.rs` sous `/api/v1/vat-*` et les routes de TVA des autres ressources, codes
   d'erreur et d'avertissement de la TVA (sources closes : AC-6), écrans de
   `frontend/src/routes/(app)/vat/` et `settings/{vat,vat-codes,vat-rates}/`) y entre. **Une colonne (e) donne le rôle**
   de chaque route (groupe de `lib.rs` qui la monte : tous rôles, Comptable, Administrateur ; clé d'API `read`,
   `read-write`, `403 API_KEY_ADMIN_FORBIDDEN`), recopié au manuel d'administration (AC-5) et à
   `docs/api-external.md`. La classe des **phrases de limite** est inventoriée sur les deux manuels (`docs/manual/fr/chapitres/`) et
   `docs/api-external.md` par un motif **large**, non par quatre formes *(élargi à la validation P2 : les quatre formes de
   la P1 rendaient 7 lignes et manquaient `rapports-comptables.tex:557` « Ce que Kesh ne fait pas encore », `:641`
   « Limites », `:529` « Les périodes indisponibles », `api-external.md:894` « à venir avec les documents codés »,
   `:2804` « tant que Kesh ne sert pas encore »)* : `grep -rniE "pas encore|hors (du )?périmètre|ne gère (pas|ni)|seule
   supportée|ne sert pas|n'est pas servi|ne sont pas servis|version ultérieure|à venir|pas pris en charge|non pris en
   charge|ne fait pas|_NOT_SUPPORTED|_NOT_SERVED|Limites"` (171 lignes au 2026-12-10 : 86 au manuel utilisateur, 39 au manuel d'administration, 46 au guide de l'API). Est classée **toute ligne rendue
   qui nomme la TVA** (`-iE 'tva|vat|décompte|taux|assujetti|contre-prestation'` sur la ligne) **ou qui tombe dans une
   section de la table d'AC-2** : **vraie au code** (ligne qui montre l'absence), **corrigée**, ou **hors TVA** ; le
   compte va au Dev Agent Record. Les messages affichés pour un code de la TVA (catalogues i18n) se relisent par le même
   motif ; un message faux est un écart de code (AC-11, Dev Notes).
3. **AC-3 — Ce que chaque epic doit avoir écrit** (88-4 relit, ne réécrit que l'écart) :
   - **81** : codes et jeu suisse (installation, chiffres datés, juridiction, sélecteur unique) ; taux à la date
     (factures, articles, avoirs) ; réglages par année et contrôles ; ligne codée ; défaut des comptes ; refus et
     avertissements de la ligne codée ; changement de contrat « taux non valide à la date » (400).
   - **82** : assistant de TVA ; attributs de ligne (`PATCH …/line-attributes`) ; défauts proposés ; recodage ;
     appariement ; code à l'acceptation et règles des prestataires.
   - **83** : formulaire par période, détail par chiffre, PDF/CSV, concordance, corrections 410/415/420, part non
     déductible, XML ; ⚠️ retrait de `GET /api/v1/reports/vat` (rupture, sans dépréciation) ; #1692 (paragraphes cités).
   - **84** : dépôt, gel (`VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`), rectificatif et réouverture (Administrateur, motif),
     concordance annuelle, pièces du dépôt (84-6a/b), routes `/api/v1/vat-returns…`.
   - **TVA-4b** : écriture de décompte (`…/settlement`), référence RF et montant (`…/payment`, proposition lue au PDF du
     portail), paiement proposé au rapprochement (`vat_liability`), écriture de décompte dans la concordance et comme
     pièce ; `closes #397` porté par sa PR (non par 88-4).
   - **85** : code et type de prix des articles et des lignes ; proposition ; `VAT_CODE_REQUIRED` ; écriture codée des
     documents ; années non servies (`VAT_DOCUMENT_NOT_CODED`) ; pied (`footer`, `vatRounding`) ; avoir et solde sur le
     compte de la vente (`SALE_VAT_NOT_FOUND`) ; diminutions codées ; PDF (pied, mentions, numéro TVA du client, pays) ;
     factures fournisseur codées (TVA facturée, `pricesIncludeVat`, acquisitions, TVA d'importation) ; `vatNumber`.
   - **86** : activités et taux nets ; saisie en TDFN ; documents en TDFN ; formulaire, XML et dépôt TDFN ; taux
     forfaitaires ; écriture de décompte TDFN ; transitions de méthode.
   - **87** : reçu (validation en rôles différés, transfert au règlement et au paiement, transition convenu ↔ reçu,
     concordance des comptes différés) ; échéancier (remise, paiement, décompte annuel, corrections, acomptes,
     intérêt moratoire signalé) ; acomptes.
   - **88** : gels (déjà écrits : `sec:gel-compte`, le plus strict l'emporte) ; prix TTC (88-3a2 : `docs/api-external.md` ;
     88-3b : chapitre du manuel).
4. **AC-4 — Le chapitre de la TVA, lisible d'un tenant.** Le manuel utilisateur garde ses sections là où elles sont
   (aucun déplacement de chapitre : les renvois `\ref` et les gardes de textes en dépendent), mais la section
   `sec:parametres-tva` est précédée d'un **plan de lecture** (sous-section « La TVA dans Kesh, dans l'ordre », ci-dessous) qui renvoie, par
   `\S\ref{…}`, à chaque section du parcours : réglages et codes → saisie codée → documents → décompte et XML → dépôt,
   corrections, concordance annuelle → comptabiliser et payer → échéancier et acomptes → gels → TDFN et taux
   forfaitaires → reçu → prix TTC. Le plan de lecture est une **sous-section neuve** (`\subsection{La TVA dans Kesh, dans l'ordre}`, étiquette
   `sec:tva-dans-l-ordre`, placée juste avant `sec:parametres-tva`), non un `\paragraph` : le guide de rédaction veut un
   concept par section, en trois parties (concept, mise en œuvre — une phrase —, règles et limites). Il porte **un
   tableau étape → étiquette** au Dev Agent Record, chaque étiquette écrite en toutes lettres : le plan ne dit « le
   décompte » ou « l'échéancier » que par l'étiquette qui le désigne. Étiquettes **connues au 2026-12-10** :
   `sec:parametres-tva` (`rapports-comptables.tex:494`), `sec:codes-tva` (`:701`), `sec:code-tva-lignes`
   (`ecritures-comptables.tex:111`), `sec:code-tva-defaut` (`plan-comptable.tex:50`), `sec:modifier-attributs`,
   `sec:recodage-tva`, `sec:tva-acceptation` (`import-bancaire.tex:653`), `sec:decompte-tva` (`:521`),
   `sec:decompte-tva-concordance` (`:559`), `sec:decompte-tva-xml` (`:583`), `sec:depot-tva` (`:597`),
   `sec:decompte-tva-corriger` (`:643`), `sec:concordance-tva` (`:679`), `sec:gel-compte`
   (`plan-comptable.tex:295`), `sec:prix-taux-ligne` (`facturation.tex:154`). **Sans étiquette** : l'assistant de la
   saisie (paragraphe « L'Assistant TVA », `ecritures-comptables.tex:27`) — 88-4 y pose `\phantomsection\label{sec:assistant-tva}` (le paragraphe n'a pas de compteur : sans
   `\phantomsection`, le lien mène au début de la sous-section englobante ; `\S\ref` en donne le numéro).
   **À poser par d'autres stories, à relever à la reprise** : l'échéancier de la TVA (`sec:echeancier-tva`, fiche 87-4
   AC-19 ; **à ne pas confondre** avec `sec:echeancier`, l'échéancier des paiements d'une facture,
   `facturation.tex:727`), les acomptes, le reçu, la TDFN et les taux forfaitaires, le chapitre des prix HT ou TTC
   (88-3b : sa sous-section « Prix HT ou TTC d'une ligne », après `sec:prix-taux-ligne` dans `facturation.tex`, porte l'étiquette **`sec:prix-ht-ttc-ligne`**, nommée par la fiche 88-3b, AC-12 ; le plan la cite sous ce nom), la comptabilisation du décompte et son paiement (TVA-4b), les documents codés (Epic 85) ; une étiquette qui
   n'existe pas à la reprise est écrite au Dev Agent Record et la ligne du plan reste ouverte. **Contrôle sans
   compilation** : `\ref`/`\S\ref` de chaque fichier touché ⊆ `\label` de `docs/manual/fr/` (deux `grep -oE` triés, `comm
   -23` vide) ; le PDF se contrôle à la release (AC-8).
5. **AC-5 — Le manuel d'administration.** `conformite-legale-suisse.tex` (sous-section LTVA) dit ce que Kesh couvre et
   ne couvre pas **au jour de la release** : méthodes servies, XML eCH-0217, décomptes déposés gardés et figés,
   conservation (XML, PDF du portail, pièces ; la loi : 10 ans, 20 ans pour les pièces d'immeubles, art. 70 al. 2 et 3
   LTVA, `droit-tva.md` § 8 — une phrase qui dit la loi cite l'article, une phrase qui dit Kesh cite le code), **chaque phrase sous la forme de
   ce que le code fait** (« Kesh garde… », « Kesh refuse… », « Kesh ne dépose rien lui-même ») et jamais d'un jugement de
   conformité (« conforme », « opposable », « garanti ») ; la partie « ce que Kesh ne fait pas » est écrite (dépôt au
   portail, signature, conservation légale hors de Kesh). Les écarts 1 à 3 et 6 du recensement sont **relus à la
   reprise** : corrigés là où leur propriétaire ne l'a pas fait (le Change Log dit lequel). L'écart 2 (version) se pose
   à la préparation de la release (marque `% VERSION-A-POSER`, AC-13). `securite.tex` : rôle de chaque route de la TVA,
   tiré de la colonne (e) d'AC-2, et gels, relus. `le-serveur-mcp.tex:182` relu contre les outils MCP (écart 3).
   `sauvegarde-et-restauration.tex` : tables de la TVA du `.keshbackup` relues contre l'inventaire de
   `crates/kesh-db/src/backup.rs` (au 2026-12-10 : `vat_return_documents`, `vat_return_lines`, `vat_returns`,
   `vat_code_equivalences`, `vat_codes`, `vat_years`, `vat_registrations`, `vat_rates` ; les tables des Epics 85 à 87
   à relever à la reprise).
6. **AC-6 — `docs/api-external.md`.** Une section « TVA » (ou l'ensemble des sections existantes, reliées par un index
   en tête de la première) couvre : routes par epic, champs neufs, **tous** les codes d'erreur et d'avertissement de la
   TVA, et **chaque changement de contrat** de la conception § 9.2 (huit lignes, TVA-1 à TVA-8, plus ceux de 88-3a2 :
   `priceType` `gross` accepté, `PRICE_TYPE_NOT_SERVED` retiré, `priceDisplay`) avec sa release ; **⚠️ en tête des seules lignes que
   § 9.2 marque ⚠️** (ruptures et corrections de comportement), les ajouts portant leur seule mention de release — ceux
   de 88-3a2 sont des ajouts, sans ⚠️ (fiche 88-3a2, AC-12). La rupture
   de l'Epic 83 (route retirée) y est **une seule fois**, au bon endroit (`grep -c 'reports/vat'` : une section, aucun
   commentaire HTML de retrait).
   **Le contrôle d'égalité des codes, décidable** (le motif `"(VAT|ACCOUNT_FROZEN|PRICE_TYPE|SALE_VAT)[A-Z_]*"` appliqué
   tel quel à `errors.rs` et à `docs/api-external.md` ne fait pas égaler deux listes : au 2026-12-10 il rend 33 littéraux
   d'un côté et 4 de l'autre ; sur `crates/*/src` 78 contre 64, dont des préfixes — `VAT_`, `VAT_FORM_` —, des chaînes de
   test, et il manque tout code sans préfixe `VAT` : `UNCODED_LINE_ON_VAT_ACCOUNT`) :
   - **côté code** *(récrit à la validation P2 : la liste de fichiers de la P1 n'était pas close — elle omettait les
     routes `contrepartie_tva.rs`, `vat_recoding.rs`, `vat_periods.rs`, `kesh-db/src/repositories/vat_recoding.rs`, le
     crate `kesh-vat`, et les `code()` de `vat_settings.rs:785` et `vat_annual.rs:180`, qui renvoient un tableau
     `CODES` et non une `pub const` ; des codes de la TVA sans `VAT` — `ANNUAL_RECONCILIATION_FILED`,
     `BOOKS_LOCK_COVERS_PERIOD`, `PRESCRIPTION_LIKELY`, `LINE_ATTRIBUTES_CLOSED_PERIOD` — y échappaient)*, l'ensemble
     **C** rendu par une commande, non par une liste de fichiers : tout littéral `"[A-Z][A-Z0-9]*(_[A-Z0-9]+)+"` du code
     hors tests de `crates/*/src` (fichiers `*_tests.rs`, `tests.rs` et répertoires `tests/` exclus, chaque fichier lu
     jusqu'à son premier `#[cfg(test)]`), **pris (a)** dans tout fichier dont le chemin répond à
     `-iE 'vat|tva|freez|contrepartie'`, **et (b)** ailleurs, les seuls littéraux des **lignes** qui contiennent `VAT`,
     `ACCOUNT_FROZEN` ou `PRICE_TYPE` (une règle par fichier prend les deux `errors.rs` en entier : 473 littéraux et
     158 écarts, au lieu de 146 et 36 — mesuré à la validation P3). **Contrôle de clôture de C** *(ajouté à la validation
     P4 : la règle par ligne laisse hors de C tout code de la TVA dont la ligne ne nomme aucun des trois marqueurs, par
     exemple `LINE_ATTRIBUTES_CLOSED_PERIOD`, `errors.rs:3028`, que la règle par fichier de la P2 prenait)* : l'ensemble
     **D** = les codes du guide cités sur une ligne qui nomme `TVA` ou `VAT` (`grep -E 'TVA|VAT' docs/api-external.md`,
     puis les codes de la ligne), **émis par le code** (littéral de `crates/*/src` hors tests, même commande sans les filtres
     (a) et (b)), **et absents de C** : chaque élément est classé *hors TVA* (code générique : `NOT_FOUND`,
     `OPTIMISTIC_LOCK_CONFLICT`…) ou *de la TVA* — il entre alors dans C, et son marqueur s'ajoute à la règle (b) ;
     |D| = 31 au 2026-12-10, dont les trois `LINE_ATTRIBUTES_*` de la TVA (marqueur `LINE_ATTRIBUTES` ; les 28 autres relus à la validation P5 : *hors TVA* — comptes, écritures, PDF, prestataires de paiement, change, arrondi). **Angle mort assumé** *(validation P5)* : D ne clôt C que pour les codes cités sur une ligne qui nomme `TVA` ou `VAT` ; un code de la TVA cité ailleurs, sans marqueur, échappe à C et à D. Il se relève par **une seule commande** (codes de G émis par le code, hors de C et de D : 210 au 2026-12-10, relus, aucun de la TVA), rejouée à l'étape 0 ; un code de la TVA qu'elle montrerait entre dans C comme ceux de D, au Dev Agent Record ;
   - **côté guide**, l'ensemble **G** : tout code entre accents graves de `docs/api-external.md` **entier**
     (`` grep -oE '`[A-Z][A-Z0-9]*(_[A-Z0-9]+)+`' ``), non le seul § 10 : avertissements et notices vivent aussi dans
     des tableaux du § 7 (au 2026-12-10 : `:654-662`, `:925-929`, `:1234-1240`, `:1336-1338`, `:1639-1654`,
     `:1897-1903`, `:1976-1984`, `:2802-2806`) et dans une liste en prose (`:2609`, « liste fermée ») ;
   - la comparaison se fait **dans les deux sens** (`LC_ALL=C sort -u`, puis `comm`) : **C \ G**, chaque élément classé
     au Dev Agent Record *documenté* (ajouté au guide, ligne) ou *non émis* (constante interne, nom de case, clé, action
     d'audit, variable d'environnement : motif et ligne lue) ; **G \ C**, restreint aux codes de G qui contiennent
     `VAT`, `ACCOUNT_FROZEN` ou `PRICE_TYPE` (les codes de D, une fois classés *de la TVA*, y entrent), comparé à **tous** les littéraux du code hors tests
     (même commande sans les filtres (a) et (b)), chaque élément classé *code retiré* (la ligne du guide s'efface) ou
     *faute de frappe* (corrigée). Le total des écarts non classés est nul. Ce classement est le « compte des non
     résolus » de l'inventaire ci-dessous. Les commandes exactes et leurs sorties vont au Change Log. Constat de départ
     au 2026-12-10, à refaire sur la base reprise : |C| = 146, |G| = 372, |C \ G| = **36** — dont
     `VAT_TAX_ON_UNTAXED_CODE`, `VAT_FORM_DECLARED_BASE_IGNORED`, `VAT_FORM_BOX_UNRESOLVED`,
     `VAT_FORM_FOREIGN_LINE_IGNORED`, `VAT_FORM_LINE_OUTSIDE_REGISTRATION` (`kesh-core/src/accounting/vat_form.rs:588-598`),
     `VAT_RETURN_KIND_MISMATCH`, `VAT_RETURN_PERIOD_MISMATCH`, `VAT_RETURN_REOPEN_REASON_REQUIRED` (`kesh-core/src/accounting/vat_returns.rs:168`,
     `:174`, `:182`), les codes des contrôles de réglages (`EXEMPTION_THRESHOLD`, `MID_YEAR_CHANGE`,
     `NET_TAX_RATE_TOO_EARLY`…, `vat_settings.rs`) et des constantes internes (`SEUIL_TDFN_IMPOT`,
     `CARGO_PKG_VERSION`) ; |G \ C| restreint = 0. Les trois codes `VAT_RETURN_*` sont des constantes de
     `crates/kesh-core/src/accounting/vat_returns.rs` (lignes citées) ; leur code vient de `RefusDecompte::as_str` (`vat_returns.rs:235-244`) et leur conversion en `409` est `vat_return_db_refusal` (`crates/kesh-api/src/errors.rs:2347`, `details` vides `:2355`) ; `errors.rs:9545`, `:9577`, `:9602` sont le test de ce bras (module de test ouvert à `:9510`), non la conversion *(corrigé à la validation P5)*.
7. **AC-7 — Chaque phrase vérifiée.** Toute phrase ajoutée ou corrigée cite au Change Log la ligne de code qui la
   fonde ; une phrase qu'aucune ligne ne fonde n'entre pas. Aucun nom de code du jeu suisse présenté comme une règle
   du code quand le code passe par le genre et le chiffre ; les exemples peuvent nommer des codes. Aucun nom de
   logiciel, de banque ni d'entreprise tiers (guide de rédaction, point 14). **Aucune promesse au-delà du code** : une
   phrase qui dit ce que Kesh fait cite la ligne qui le fait ; une phrase qui dit ce que Kesh ne fait pas cite la
   ligne qui montre l'absence (route absente de `lib.rs`, refus, outil MCP absent) ; aucune phrase de conformité ou
   d'opposabilité : `grep -niE 'conforme|conformité|opposable|garanti|valable devant'` sur les lignes ajoutées ou
   corrigées (`git diff -U0`) ne rend que des titres existants ou des renvois à un article de loi, chacun motivé au
   Change Log. Aucun chemin de station, aucun nom
   de personne.
8. **AC-8 — PDF à la release seulement.** Aucun PDF commité dans la branche, aucune compilation de LaTeX par la story :
   le **contrôle du PDF** (compilation `latexmk -xelatex` dans un répertoire temporaire hors du dépôt, sans erreur ni
   renvoi indéfini ; `pdftotext` aplati, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, et `grep -F` des phrases clés de
   chaque epic) se fait **à la préparation de la release**, où les PDF se régénèrent (CLAUDE.md, 4-bis). 88-4 y prépare :
   la **liste des phrases clés** (au Dev Agent Record, une par epic, relevée au `.tex`), la liste des renvois
   (AC-4, contrôle sans compilation) et la marque `% VERSION-A-POSER`.
9. **AC-9 — Gardes de textes.** Les gardes de `crates/kesh-api/tests/textes_coherents.rs` (G28, G31, G32, G33 et toute
   garde du manuel ou des catalogues touchés) et `crates/kesh-api/tests/mcp_matrice_manuel.rs` restent vertes ; une
   règle numérotée du manuel (`% R…`) modifiée garde son numéro et sa garde.
10. **AC-10 — Autres langues.** Les manuels DE, IT, EN ne sont pas traduits par 88-4 (convention du dépôt : « à
    traduire » noté) ; la liste des sections TVA à traduire est écrite au Dev Agent Record pour la release.
11. **AC-11 — Issues.** Aucune issue fermée par 88-4. `refs #1692` dans les commits. Un écart trouvé qui exige du code
    n'est pas corrigé ici : il s'ouvre en issue (texte prêt au Dev Agent Record, ouverture par l'orchestrateur) ou va à
    88-5 si l'on est dans le plafond.

12. **AC-12 — Décisions du mainteneur du 2026-12-10 (registre C-0-10, C-0-11).**
    - **Taux en « 8,1 % » en français** (virgule décimale, espace insécable avant `\%` : `8,1~\%`) dans tout texte
      ajouté **et** dans les phrases relues : au 2026-12-10, dix sites écrivent « 8.1\% », « 3.8\% », « 2.6\% »
      (`grep -rnoE '[0-9]+\.[0-9]+ ?(\\,|~)?\\?%' docs/manual/fr/chapitres` : `carnet-d-adresses.tex:94` ×3,
      `ecritures-comptables.tex:101`, `rapports-comptables.tex:535` ×3 et `:847` ×3 — taux historiques « 7.7\% », « 3.7\% », « 2.5\% ») ; ils se
      réécrivent et le même `grep` rend zéro à la fin. Les exemples **de code et de JSON** du guide de l'API gardent le
      point (`"8.1"`) ; le texte courant du guide dit « 8,1 % » (`docs/api-external.md:888` le fait déjà).
    - **Règle d'interface** décrite telle que le code la fait, **écran par écran**, sans chapitre à part : pour chaque
      formulaire ou fiche de la TVA qu'elle décrit (codes, réglages, taux, dépôt, rectificatif, comptabiliser et payer,
      échéancier, acomptes, prix HT ou TTC, article, facture), la phrase dit *panneau de la page*, *page entière* ou
      *fenêtre* selon ce que le frontal fait — vérifié à la route et au composant, ligne citée —, et le mot ne passe pas
      d'un écran à l'autre. Un écran qui contredit la règle (formulaire de quatre champs ou plus resté dans une fenêtre)
      se décrit tel qu'il est et s'ouvre en issue (AC-11), il ne s'écrit pas comme conforme.
13. **AC-13 — Guide de rédaction** (`docs/manual/guide-de-redaction.md`). Tout texte neuf : phrases de 25 mots au plus,
    trois parties par section neuve (`\keshconcept`, `\keshmiseenoeuvre`, `\keshregles`), un terme du glossaire par
    notion, libellés d'écran exacts du catalogue fr-CH en `\emph{…}`, **aucun numéro d'issue ni version dans le corps** :
    une version va à l'annexe `sec:evolutions-par-version` (`annexes.tex:71`) — l'entrée de chaque epic de la TVA y est
    ajoutée à la préparation de la release — ; le manuel d'administration garde sa forme actuelle « depuis la
    version X » dans `securite.tex` et `conformite-legale-suisse.tex` (chapitres non réécrits). Mesure :
    `python3 -I scripts/langage-clair.py mesure|glossaire|structure <chapitre> --lignes A-B` sur les lignes ajoutées
    (`structure` sur chaque sous-section neuve : trois parties dans l'ordre, ni `\paragraph` ni `\subsubsection`), relevé au Dev
    Agent Record. Aucun nouveau chapitre : `docs/manual/chapitres.txt` ne change pas (garde G29).

### Tests prescrits (AC-14)

- Documentation seule, **aucun test neuf de comportement**. Les « tests » sont :
  - la table d'AC-2 (close, chaque ligne vérifiée) ;
  - l'égalité des codes, **dans les deux sens et classée** (AC-6 : commandes, résultat et classement au Change Log) ;
  - le contrôle des renvois sans compilation (AC-4) ; le `grep` des taux (AC-12) ; l'inventaire des phrases de limite
    (AC-2) ; la compilation et le PDF aplati sont **à la release** (AC-8) ;
  - les gardes existantes (AC-9) au gate de la story (`cargo nextest run -E 'binary(textes_coherents) | binary(mcp_matrice_manuel)'`,
    plus le gate complet de fin d'epic).
- **Mutation de contrôle** (une, pour prouver que le contrôle d'AC-6 mord) : retirer une ligne de code d'erreur du § 10
  dans un brouillon local → la comparaison des deux listes rend la différence ; brouillon jeté. Une seconde pour AC-4 :
  un `\ref` vers une étiquette inexistante dans un brouillon → le contrôle des renvois le nomme.

## Tâches

- [ ] T0 — Base et fusions (AC-1) ; relecture de 83-6 et de #1692 (paragraphes `:528`, `:582` sur la base).
- [ ] T1 — Table de contrôle, epic par epic, dans l'ordre 81, 82, 83, 84, TVA-4b, 85, 86, 87, 88 (AC-2, AC-3).
- [ ] T2 — Manuel utilisateur : écarts, plan de lecture, taux et vocabulaire d'interface (AC-4, AC-7, AC-12, AC-13).
- [ ] T3 — Manuel d'administration (AC-5).
- [ ] T4 — `docs/api-external.md` (AC-6).
- [ ] T5 — Gardes, liste des traductions, phrases clés et marques pour la release (AC-8 à AC-10, AC-12, AC-13) ; le
  PDF lui-même se contrôle à la release.

## Inventaire des sites non résolus (à clore au développement)

*(Sources ajoutées à la validation P1 : les constantes de code de `kesh-core` et les `code()` de `kesh-db`, AC-6 ; les
phrases de limite, AC-2 ; les taux écrits « 8.1\% », AC-12. Validation P2 : les codes se prennent par commande sur tout
`crates/*/src` et sur le guide entier, et les phrases de limite par un motif large — AC-6, AC-2.)*

La classe à fermer : **une fonction de TVA visible sans documentation juste**. L'ensemble clos des sources de
fonctions visibles : routes `/api/v1/vat-*` et routes de TVA sous `/api/v1/journal-entries`, `/api/v1/accounts`,
`/api/v1/invoices`, `/api/v1/credit-notes`, `/api/v1/products`, `/api/v1/supplier-invoices`, `/api/v1/reconciliation`
(`crates/kesh-api/src/lib.rs`) ; codes d'erreur et d'avertissement de la TVA (sources closes d'AC-6) ; écrans sous `frontend/src/routes/(app)/vat/`, `settings/vat*`, et les écrans de documents
touchés par les Epics 85, 87, 88. Chaque élément : **documenté** (ligne), ou **angle mort assumé** (motif écrit). Le
compte des non résolus s'écrit au Dev Agent Record ; il doit être nul ou entièrement motivé.

## Dépendances

- **Tous les epics de la TVA fusionnés** dans la branche de développement (C-0-1) : 81, 82, 83 (83-6 comprise),
  84 (84-6a, 84-6b, 84-7 comprises), TVA-4b, 85, 86, 87, la partie « gels » de l'Epic 88, 88-3a1, 88-3a2, 88-3b.
- Ce que 88-4 attend de chacun (et que la validation recontrôle sur leurs fiches) : que leur story de solde ait relu
  « manuel et `docs/api-external.md` d'un tenant » (85-8, 86-9, 87-6, tva4b-7, 84-7, 83-6) — 88-4 ne remplace pas ces
  relectures, elle relit l'ensemble ; que chaque changement de contrat soit écrit dans `docs/api-external.md` par la
  story qui le fait (85-4a AC-13, 88-3a2 AC-12, etc.) ; que les écrans neufs aient leurs captures (référencées par le
  manuel).
- **88-3a** (découpée en 88-3a1, calcul pur, et 88-3a2, validation, API, MCP et réglage : fiche 88-3a1, C-0-15 ; la section `docs/api-external.md` d'AC-17 est celle de **88-3a2**) : section `docs/api-external.md` des prix TTC (AC-12 de 88-3a2, l'AC-17 de l'ancienne fiche) et `priceDisplay`. **88-3b** : section
  « Prix HT ou TTC d'une ligne » de `facturation.tex`, catalogue, réglages, PDF.
- **88-5** : reçoit les écarts qui exigent du code (AC-11) dans son plafond, sinon ils vont en issue.

## Dev Notes

- **Modules** : `docs/` seulement (`docs/manual/fr/chapitres/{utilisateur,administration}/*.tex`,
  `docs/api-external.md`). Aucun fichier de code ; aucun catalogue i18n (un texte d'écran faux trouvé par 88-4 est un
  écart de code : AC-11).
- **Lire le code, pas les fiches** : une fiche décrit une intention ; seule la ligne de code fonde une phrase (AC-7).
- **PDF** : aucun commit de `*.pdf` (règle du dépôt pour les branches `epic/…` et `story/…`) ; macro de version et
  PDF à la release (CLAUDE.md 4-bis).
- **Audit, RBAC, multi-société** : documentés tels que le code les fait (rôles de chaque route de la TVA au manuel
  d'administration, `securite.tex`) ; rien à changer.
- **Captures** : aucun contrôle visible neuf ; les captures référencées par le manuel viennent des stories qui ont
  livré les écrans. Une capture manquante (`_placeholder.png`, `% TODO capture`) dans le chapitre TVA est listée au
  Dev Agent Record.
- Le prompt de revue de 88-4 nomme le manuel et exige le contrôle du PDF aplati (CLAUDE.md).

## Choix autonomes et questions produit

- **C-4-1** — Base de lecture : la branche qui porte tous les epics (C-0-1) ; le recensement de cette fiche, fait sur
  deux branches partielles, n'est qu'un point de départ.
- **C-4-2** *(précisé à la validation P1)* — Aucun déplacement de section : un plan de lecture par renvois, **sous-section
  neuve** `sec:tva-dans-l-ordre` juste avant `sec:parametres-tva` (un concept par section, guide de rédaction), au lieu
  d'un chapitre réécrit (les renvois
  et les gardes de textes tiennent aux étiquettes).
- **C-4-3** — #1692 relue et complétée si un epic ultérieur rend ses phrases fausses, sans être rouverte ni refaite.
- **C-4-4** — Un écart qui exige du code ne se corrige pas dans 88-4 (story de documentation) : issue ou 88-5.
- **C-4-5** — Traductions DE/IT/EN hors périmètre, listées pour la release.
- **Q-4-1** — Le serveur MCP doit-il exposer le formulaire et les décomptes déposés (conception, question 11) ?
  Tranché pour 88-4 : la documentation dit ce que le code fait au jour de la story ; la question reste au mainteneur.
- **Q-4-2** — Faut-il un chapitre « TVA » à part dans le manuel utilisateur ? Tranché : **non** (C-4-2) ; un plan de
  lecture en sous-section, avant `sec:parametres-tva` (un `\paragraph` ne porte pas trois parties).
- **C-4-6** *(validation P1)* — Le **PDF** ne se compile pas dans la story : contrôle des renvois au `grep` (AC-4), PDF
  à la release (AC-8) ; le numéro de version des phrases « depuis la version qui introduit… » se pose à la préparation
  de la release (écart 2).
- **C-4-7** *(validation P1)* — Les écarts du recensement relèvent de la story de solde qui les possède ; 88-4 relit et ne
  corrige que le reste (écarts 1 à 3, 6).
- **C-4-9** *(validation P2)* — Les codes d'erreur se comparent par **commande** (ensembles C et G d'AC-6), non par une
  liste de fichiers : une liste de fichiers se périme à chaque route ajoutée, la commande non ; le prix est un tri à la
  main des constantes internes (*non émis*), une trentaine au 2026-12-10 ; le contrôle de clôture de C (l'ensemble D, AC-6) en ajoute 31 à classer, pour la plupart *hors TVA*, et son angle mort une commande de relevé (AC-6, validation P5).
- **C-4-10** *(validation P2)* — Un changement de contrat porte ⚠️ s'il est marqué ⚠️ à la conception § 9.2 ; un ajout
  (dont les trois de 88-3a2) porte sa seule mention de release, comme le décide la fiche 88-3a2 (AC-12).
- **C-4-11** *(validation P4)* — 88-3a est découpée (88-3a1 : calcul pur ; 88-3a2 : validation, API, MCP, réglage ; fiche
  88-3a1, C-0-15) : partout où cette fiche écrit « 88-3a » pour `docs/api-external.md` (AC-6, AC-17 de 88-3a, Dépendances),
  lire **88-3a2**, qui porte les AC-6 à AC-17, AC-19 et AC-20 de l'ancienne fiche, renumérotés AC-1 à AC-14 (la section du guide y est l'AC-12) ; 88-4 relit la section du guide telle que la livre
  88-3a2.
- **C-4-8** *(validation P1)* — Brochure, site et README (promesse « TVA complète ») : listés au Dev Agent Record pour la
  release, non réécrits par 88-4 (écart 7) ; la décision d'annoncer la TVA complète est celle du mainteneur.

## Notes de version

- Le manuel utilisateur, le manuel d'administration et le guide de l'API décrivent la TVA de bout en bout (codes,
  réglages, saisie, documents, décompte et XML, dépôt et corrections, comptabiliser et payer, échéancier et acomptes,
  gels, TDFN, reçu, prix TTC). Aucun changement de comportement.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif). Recensement fait sur `release/tva-81-83` et sur
  `epic/tva-8-reste` (tête `5a341ac41`). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B). Décompte avant remédiation : **0 CRITICAL, 1 HIGH, 7 MEDIUM,
  3 LOW**, tous de la fiche d'origine (aucune passe précédente : pas de recyclage). HIGH : le contrôle d'égalité des codes
  d'AC-6 ne pouvait pas égaler deux listes (33 littéraux contre 4 sur `errors.rs` et le guide ; codes définis hors de
  `errors.rs` — `freezes.rs:250-251`, `kesh-db/src/errors.rs:1540`, `vat_form.rs:590-596` — ; codes sans préfixe
  `VAT`) : récrit en deux sens, sources closes, écarts classés. MEDIUM : décisions du mainteneur du 2026-12-10 absentes
  (dix sites « 8.1\% » ; vocabulaire d'interface) → AC-12 ; base de lecture périmée et écarts 1 à 3 déjà confiés à 83-6,
  84-7, 86-9, 87-6 → propriétaires nommés, relecture seule ; AC-8 contredisait « PDF à la release seulement » → récrit,
  contrôle des renvois au `grep` ; guide de rédaction non cité (trois parties, 25 mots, versions hors du corps) et plan
  de lecture en `\paragraph` → AC-13, sous-section ; classe des phrases de limite et RBAC non inventoriées
  (`ecritures-comptables.tex:639`, `api-external.md:3087`, brochure, site) → AC-2, écart 7 ; AC-4 sans étiquettes
  (assistant sans `\label`, `sec:echeancier` ≠ `sec:echeancier-tva`) → liste d'étiquettes ; promesse au-delà du code
  (conformité) → AC-5, AC-7. LOW : `securite.tex:70` omet les mutations de `vat-settings` (écart 6) ; ligne de
  l'assistant fausse au recensement ; coquille d'AC-2. Remédié ; sources lues : `lib.rs:378-391`, `:1780-1783`,
  `securite.tex:70, :113, :125`, `conformite-legale-suisse.tex:57, :85, :131`, `ecritures-comptables.tex:27, :639`,
  `le-serveur-mcp.tex:182`, `annexes.tex:71`, `facturation.tex:727`. Statut : `drafted` (un HIGH et sept MEDIUM
  remédiés : passe suivante requise).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A), lentille : la remédiation de la P1 (`481d25510`).
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW** ; les trois MEDIUM viennent de la remédiation de
  la P1 (recyclage). MEDIUM : (1) AC-6, sources « closes » non closes des deux côtés — côté code, routes
  `contrepartie_tva.rs`, `vat_recoding.rs`, `vat_periods.rs`, `kesh-db/src/repositories/vat_recoding.rs`, crate
  `kesh-vat`, `code()` de `vat_settings.rs:785` et `vat_annual.rs:180` omis, d'où `ANNUAL_RECONCILIATION_FILED`,
  `BOOKS_LOCK_COVERS_PERIOD`, `PRESCRIPTION_LIKELY`, `LINE_ATTRIBUTES_CLOSED_PERIOD` hors de la comparaison ; côté guide,
  huit tableaux d'avertissements du § 7 hors du § 10 et de la note ¹ᵉ, et la « table » de la note ¹ᵉ est une liste en
  prose (`api-external.md:2609`) → ensembles C et G par commande, deux sens, constat recalculé (|C \ G| = 36,
  |G \ C| restreint = 0), C-4-9 ; (2) AC-6, « ⚠️ en tête » étendu par la P1 aux ajouts de 88-3a, contraire à la fiche
  88-3a (AC-17 : « Aucun ⚠️ de rupture ») et à la conception § 9.2 (ajouts sans ⚠️) → ⚠️ réservé aux lignes marquées,
  C-4-10 ; (3) AC-2, phrases de limite inventoriées par quatre formes (7 lignes), qui manquaient
  `rapports-comptables.tex:557`, `:641`, `:529`, `api-external.md:894`, `:2804` → motif large (134 lignes), classement
  des lignes qui nomment la TVA. LOW : AC-12, « trois autres lignes » pour `:847` ×3 ; recensement `facturation.tex:153`
  pour `:154` ; écart 1, lignes de la fiche 83-6 confondues avec celles du manuel (sa fiche `:328`) et 86-9 sans fiche
  (fichier de l'Epic 86, `:133`) ; AC-5, 20 ans des pièces d'immeubles (art. 70 al. 3) et règle des phrases qui disent
  la loi ; AC-7, mots interdits rendus contrôlables (`grep` sur le diff, « conformité » ajouté) ; AC-13, `structure`
  ajouté ; AC-4, `\phantomsection` pour l'étiquette de l'assistant. Tout remédié ; valeurs grepées dans la fiche
  (`¹ᵉ`, `pub const`, `sources closes`, `⚠️ en tête`, `:153`, `trois autres lignes`). Vérifié juste, sans finding :
  taux et règle d'interface (AC-12 ; `api-external.md:888`, `grep` des taux rejoué : dix occurrences), étiquettes
  d'AC-4 (toutes relues au `\label`), propriétaires 83-6 (`:328`, `:345`), 84-7 (`:202`), 87-6 (`:107-109`, `:163`),
  AC-8, guide de rédaction (§ 5, § 11, § 13, § 14). Reprises croisées : aucune entrée ne vise 88-4 (la ligne
  « Toutes » porte sur la migration, sans objet pour une story de documentation). Statut : `drafted` (trois MEDIUM
  remédiés : passe suivante requise).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C), lentille : la remédiation de la P2 (`4e59e2a60`).
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, tous recyclés de la P2 sauf le LOW 2. MEDIUM :
  (1) AC-6, règle (b) de la P2 écrite « partout ailleurs s'il contient `VAT`, `ACCOUNT_FROZEN` ou `PRICE_TYPE` » : appliquée
  par fichier, elle prend les deux `errors.rs` en entier (473 littéraux, 158 écarts non classés, `crates/kesh-api/src/errors.rs`
  333 littéraux) au lieu des 146 et 36 du constat ; relancée par ligne (`grep -E 'VAT|ACCOUNT_FROZEN|PRICE_TYPE'` sur chaque
  fichier hors tests, puis le littéral sur la ligne), la commande rend **|C| = 146, |G| = 372, |C \ G| = 36, |G \ C|
  restreint = 0**, constat confirmé ; AC-6 écrit la règle par ligne. LOW : (2) AC-2, « 134 lignes » ne se reproduit pas :
  même motif, `docs/manual/fr/chapitres/utilisateur` 86, `administration` 39, `docs/api-external.md` 46, soit **171** ;
  corrigé (la mention de P2 en historique n'est pas réécrite). (3) Reprises croisées : la ligne « 88-3b : nommer
  l'étiquette de sa sous-section « Prix HT ou TTC d'une ligne » (88-4 P1) » vise 88-3b mais porte sur le plan de lecture
  de 88-4 ; la P2 avait écrit « aucune entrée ne vise 88-4 » ; corrigé à AC-4 (étiquette nommée par 88-3b, reprise à la
  relecture de 88-3b). Valeurs grepées dans la fiche (`134`, `171`, `146`, `36`, `158`, `ce qui prend`, `partout ailleurs`) :
  seuls l'historique P2 (`134 lignes`, ligne 443) garde l'ancienne valeur, à dessein. Vérifié juste, sans finding : taux
  « 8,1 % » (dix sites relus, `grep` rejoué), étiquettes d'AC-4 (quinze, relues au `\label`), `sec:echeancier` à
  `facturation.tex:727`, `annexes.tex:71`. Les lignes `lib.rs:378-391` et `api-external.md:2158-2160` ne sont pas relues
  dans cette passe (reportées à la passe suivante, lentille sur les écarts 1 à 7). Statut : `drafted` (un MEDIUM remédié : passe suivante requise).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B), lentille : la remédiation de la P3 (`a72ea2a19`).
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW**. MEDIUM (recyclé de la remédiation de la P3) :
  (1) AC-6, la règle (b) par ligne, juste pour les chiffres (rejouée : |C| = 146, |G| = 372, |C \ G| = 36,
  |G \ C| restreint = 0 ; par fichier : 473 et 158, confirmés), laisse hors de C les codes de la TVA dont la ligne ne nomme
  aucun marqueur — `LINE_ATTRIBUTES_CLOSED_PERIOD`, `_ADMIN_ONLY`, `LINE_ATTRIBUTES_UNKNOWN_LINE` (`errors.rs:3009, 3028`),
  que le guide documente (`api-external.md:604, 1934, 3048`) — sans qu'aucune comparaison les voie (le G \ C restreint les
  exclut aussi) : ajout du contrôle de clôture de C, l'ensemble D (31 codes du guide cités sur une ligne TVA, émis hors de C,
  à classer). LOW : (2) AC-4, reprise croisée « citer `sec:prix-ht-ttc-ligne` » non appliquée (la fiche 88-3b la pose à son
  AC-12) : étiquette écrite ; (3) AC-6, « ou qui sont dans C » vide pour G \ C, et `vat_returns.rs:168, 174, 182` sans
  chemin (c'est `kesh-core/src/accounting/vat_returns.rs`) : corrigés ; (4) 88-3a découpée en 88-3a1 et 88-3a2 (fiche
  88-3a1, C-0-15) : les renvois d'AC-17 deviennent ceux de 88-3a2, C-4-11. Vérifié juste, sans finding : AC-2 (86 + 39 + 46 =
  171, recompté), taux (dix sites, `grep` rejoué ; `api-external.md:888` dit « 8,1 % »), `lib.rs:378-391` et
  `api-external.md:2158-2160` (écart 6, relus : cinq mutations, groupe Administrateur), `securite.tex:70`, `sec:echeancier`
  `facturation.tex:727`, `annexes.tex:71`, règle d'interface (AC-12). Valeurs grepées dans la fiche (`146`, `473`, `158`,
  `88-3a`, `sec:prix-ht-ttc-ligne`, `vat_returns.rs`, `ou qui sont dans C`) : aucun résidu. Statut : `drafted` (un MEDIUM
  remédié : passe suivante requise).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A), lentille : la remédiation de la P4 (`56a77b4d1`) et la
  propagation de C-4-11 posée depuis dans la fiche (renvois « 88-3a » → « 88-3a2 » d'AC-3, AC-6, Dépendances, C-4-10 :
  relus justes, AC-12 de 88-3a2 = ancien AC-17, « Aucun ⚠️ de rupture », `88-3a2:211-217`). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**, tous trois recyclés de la P4. Rejoué : |C| = 146, |G| = 372, |C \ G| = 36,
  |D| = 31, les trois `LINE_ATTRIBUTES_*` dans D (`errors.rs:3009`, `:3028` ; guide `:604`, `:3048-3049`). LOW : (1) AC-6,
  `errors.rs:9545`, `:9577`, `:9602` donnés pour la conversion des `VAT_RETURN_*` sont dans le module de test
  (`#[cfg(test)]` à `errors.rs:9510`) : la conversion est `vat_return_db_refusal` (`errors.rs:2347`, `:2355`), le code
  `RefusDecompte::as_str` (`vat_returns.rs:235-244`) — corrigé ; (2) AC-6, D ne clôt C que pour les lignes du guide qui
  nomment `TVA` ou `VAT` : résidu relevé par une commande (codes de G émis hors de C et de D : 210, relus, aucun de la
  TVA ; les 28 de D hors `LINE_ATTRIBUTES_*` relus *hors TVA*), écrit en angle mort assumé, rejoué à l'étape 0 ; C-4-9
  complété ; (3) Dépendances « (AC-17) » et C-4-11 « AC-6 à AC-17 » : AC-12 de 88-3a2 et AC-19, AC-20 ajoutés
  (`88-3a2:28`, `:436`). Vérifié juste : `sec:prix-ht-ttc-ligne` (88-3b AC-12, `88-3b:259-260`, après
  `sec:prix-taux-ligne`, `facturation.tex:154`) ; reprises croisées de 88-4 appliquées ; taux « 8,1 % » et règle
  d'interface (AC-12) inchangés. Valeurs grepées dans la fiche (`9545`, `(AC-17)`, `AC-6 à AC-17`, `210`, `clôture de C`) :
  aucun résidu hors historique. Statut : `ready-for-dev` (aucun finding au-dessus de LOW).
