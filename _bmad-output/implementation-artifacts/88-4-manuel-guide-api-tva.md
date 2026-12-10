# Story 88-4 : Manuel et guide de l'API de la TVA

Status: drafted

Epic 88 (reste) « Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde » (TVA-8.4 ; registre C-0-6).
**Documentation seule** : aucune migration, aucun code de production. Une **liste de contrôle par epic** (81, 82, 83,
84, TVA-4b, 85, 86, 87, 88) : pour chaque fonction visible, la section du manuel qui la décrit et la section de
`docs/api-external.md` qui en donne le contrat — vérifiée contre le code, ligne citée. **refs #1692** (déjà soldée par
l'Epic 83, story 83-6 : relue, non refaite). PDF contrôlés à la release seulement ; aucun PDF commité.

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
- ⚠️ **Ce commit n'est pas sur cette branche** : `epic/tva-8-reste` part de `epic/tva-4-depots`, qui a repris
  `epic/tva-3-xml` jusqu'à la fusion de 83-5b (`c66827d75`), **avant** 83-6. `grep -rn 'Ce que le décompte ne lit
  pas' docs/manual/fr/` y rend zéro au 2026-12-10. 88-4 le trouve à la reprise de la branche de release (C-0-1).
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
| 81 | taux à la date du document | `facturation.tex:153` `sec:prix-taux-ligne` ; `carnet-d-adresses.tex:80` (article) | `:886` « Le taux de TVA à la date du document » |
| 81 | réglages par année (assujettissement, méthode, périodicité, mode, convention de prix) | `rapports-comptables.tex:494` `sec:parametres-tva` | `/vat-settings` (17 mentions) |
| 81 | ligne codée (`vat`), code par défaut d'un compte | `ecritures-comptables.tex:111` `sec:code-tva-lignes` ; `plan-comptable.tex:50` `sec:code-tva-defaut` | `:513` ; `:1802` |
| 82 | assistant de TVA de la saisie | `ecritures-comptables.tex:111` (à vérifier : section de l'assistant) | `:608` |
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

**Écarts déjà relevés** (à corriger par 88-4, chacun avec sa ligne lue) :

1. `administration/conformite-legale-suisse.tex:57` (cette branche) : « La méthode effective (taux réels) est seule
   supportée ; le taux de la dette fiscale nette (TDFN) ne l'est pas » — faux après l'Epic 86 ;
   `:85` : « Le format de décompte officiel AFC (e-décompte ESTV) … restent hors périmètre à ce stade » — faux depuis
   83-5b (XML eCH-0217). Sur `release/tva-81-83`, le fichier est restructuré ; sa ligne `:131` dit « Kesh ne garde pas
   les décomptes déposés » — faux depuis l'Epic 84.
2. `administration/securite.tex:113`, `:125` : « depuis la version qui introduit leur dépôt » — à remplacer par la
   version publiée (release).
3. `administration/le-serveur-mcp.tex:182` : « Les rapports de TVA … ne sont pas servis à l'agent » — à vérifier
   contre les outils MCP au moment de 88-4 (conception, question 11 : non tranchée).
4. `docs/api-external.md` : mentions de `reports/vat` sur cette branche (retirées par 83-6 sur release) ; à relire après
   la reprise.
5. `#1692` : paragraphes de `release/tva-81-83:…/rapports-comptables.tex:528, 582` à compléter (ci-dessus).

## Acceptance Criteria

1. **AC-1 — Étape 0 : la base.** 88-4 se développe sur la branche qui porte les Epics 81 à 88 et TVA-4b (C-0-1) ; le
   Change Log cite le SHA et, pour chaque epic, le commit de fusion qui le prouve (`git log --merges --oneline`). Un epic
   absent de la branche n'est pas documenté par 88-4 (sa liste reste ouverte, écrite comme telle) ; le manuel ne décrit
   jamais du code absent.
2. **AC-2 — Une table de contrôle par epic** au Dev Agent Record : une ligne par fonction visible (route, écran, refus,
   avertissement, réglage, changement de contrat) avec (a) le site du code qui la réalise (fichier:ligne lue), (b) la
   section du manuel (utilisateur ou administration, fichier:ligne), (c) la section de `docs/api-external.md`
   (ligne), (d) le verdict : **dit vrai**, **corrigé**, **ajouté**, ou **angle mort assumé** (motivé). La table part
   du recensement ci-dessus et des listes « ce que chaque epic doit avoir écrit » (AC-3) ; elle est **close** : toute
   fonction trouvée au code sans ligne (routes de `crates/kesh-api/src/lib.rs` sous `/api/v1/vat-*`, `…/vat-*`, codes
   d'erreur `VAT_*`, `ACCOUNT_FROZEN`, `PRICE_TYPE_*` de `crates/kesh-api/src/errors.rs`, écrans de
   `frontend/src/routes/(app)/vat/` et `settings/{vat,vat-codes,vat-rates}/`) y entre.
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
   - **88** : gels (déjà écrits : `sec:gel-compte`, le plus strict l'emporte) ; prix TTC (88-3a : `docs/api-external.md` ;
     88-3b : chapitre du manuel).
4. **AC-4 — Le chapitre de la TVA, lisible d'un tenant.** Le manuel utilisateur garde ses sections là où elles sont
   (aucun déplacement de chapitre : les renvois `\ref` et les gardes de textes en dépendent), mais la section
   `sec:parametres-tva` reçoit un **plan de lecture** (paragraphe « La TVA dans Kesh, dans l'ordre ») qui renvoie, par
   `\S\ref{…}`, à chaque section du parcours : réglages et codes → saisie codée → documents → décompte et XML → dépôt,
   corrections, concordance annuelle → comptabiliser et payer → échéancier et acomptes → gels → TDFN et taux
   forfaitaires → reçu → prix TTC. Chaque renvoi pointe vers une étiquette existante (compilation sans
   `undefined reference` : au contrôle du PDF, AC-8).
5. **AC-5 — Le manuel d'administration.** `conformite-legale-suisse.tex` (sous-section LTVA) dit ce que Kesh couvre et
   ne couvre pas au jour de la release : méthodes servies, XML eCH-0217, décomptes déposés gardés et figés, conservation
   (XML, PDF du portail, pièces, art. 70 LTVA, 10 ans, `droit-tva.md` § 8) ; les écarts 1 et 2 du recensement corrigés ;
   `securite.tex` (rôles des routes de la TVA, gels) relu ; `le-serveur-mcp.tex:182` relu contre les outils MCP (écart
   3) ; `sauvegarde-et-restauration.tex` : tables de la TVA dans le `.keshbackup` relues contre l'inventaire de
   `crates/kesh-db/src/backup.rs`.
6. **AC-6 — `docs/api-external.md`.** Une section « TVA » (ou l'ensemble des sections existantes, reliées par un index
   en tête de la première) couvre : routes par epic, champs neufs, **tous** les codes d'erreur et avertissements de la
   TVA au § 10 (un par ligne, sans doublon ni manque contre `errors.rs` : `grep -oE '"(VAT|ACCOUNT_FROZEN|PRICE_TYPE|SALE_VAT)[A-Z_]*"'`
   des deux côtés, listes égales), et **chaque changement de contrat** de la conception § 9.2 avec sa release (⚠️ en
   tête). La rupture de l'Epic 83 (route retirée) y est une seule fois, au bon endroit.
7. **AC-7 — Chaque phrase vérifiée.** Toute phrase ajoutée ou corrigée cite au Change Log la ligne de code qui la
   fonde ; une phrase qu'aucune ligne ne fonde n'entre pas. Aucun nom de code du jeu suisse présenté comme une règle
   du code quand le code passe par le genre et le chiffre ; les exemples peuvent nommer des codes. Aucun nom de
   logiciel tiers.
8. **AC-8 — PDF à la release seulement.** Aucun PDF commité dans la branche ; le **contrôle du PDF** (compilation
   `latexmk -xelatex` dans un répertoire temporaire hors du dépôt, sans erreur ni renvoi indéfini ; `pdftotext` aplati
   et grep des phrases clés de chaque epic) est fait par 88-4 et **refait à la release**, où les PDF se régénèrent
   (CLAUDE.md 4-bis). Liste des phrases clés au Dev Agent Record.
9. **AC-9 — Gardes de textes.** Les gardes de `crates/kesh-api/tests/textes_coherents.rs` (G28, G31, G32, G33 et toute
   garde du manuel ou des catalogues touchés) et `crates/kesh-api/tests/mcp_matrice_manuel.rs` restent vertes ; une
   règle numérotée du manuel (`% R…`) modifiée garde son numéro et sa garde.
10. **AC-10 — Autres langues.** Les manuels DE, IT, EN ne sont pas traduits par 88-4 (convention du dépôt : « à
    traduire » noté) ; la liste des sections TVA à traduire est écrite au Dev Agent Record pour la release.
11. **AC-11 — Issues.** Aucune issue fermée par 88-4. `refs #1692` dans les commits. Un écart trouvé qui exige du code
    n'est pas corrigé ici : il s'ouvre en issue (texte prêt au Dev Agent Record, ouverture par l'orchestrateur) ou va à
    88-5 si l'on est dans le plafond.

### Tests prescrits (AC-12)

- Documentation seule, **aucun test neuf de comportement**. Les « tests » sont :
  - la table d'AC-2 (close, chaque ligne vérifiée) ;
  - l'égalité des codes d'erreur entre `errors.rs` et `docs/api-external.md` § 10 (AC-6 : commande et résultat au
    Change Log) ;
  - la compilation du manuel hors du dépôt et le grep du PDF aplati (AC-8) ;
  - les gardes existantes (AC-9) au gate de la story (`cargo nextest run -E 'binary(textes_coherents) | binary(mcp_matrice_manuel)'`,
    plus le gate complet de fin d'epic).
- **Mutation de contrôle** (une, pour prouver que le contrôle d'AC-6 mord) : retirer une ligne de code d'erreur du § 10
  dans un brouillon local → la comparaison des deux listes rend la différence ; brouillon jeté.

## Tâches

- [ ] T0 — Base et fusions (AC-1) ; relecture de 83-6 et de #1692 (paragraphes `:528`, `:582` sur la base).
- [ ] T1 — Table de contrôle, epic par epic, dans l'ordre 81, 82, 83, 84, TVA-4b, 85, 86, 87, 88 (AC-2, AC-3).
- [ ] T2 — Manuel utilisateur : écarts, plan de lecture (AC-4, AC-7).
- [ ] T3 — Manuel d'administration (AC-5).
- [ ] T4 — `docs/api-external.md` (AC-6).
- [ ] T5 — Contrôle du PDF hors dépôt, gardes, liste des traductions (AC-8 à AC-10).

## Inventaire des sites non résolus (à clore au développement)

La classe à fermer : **une fonction de TVA visible sans documentation juste**. L'ensemble clos des sources de
fonctions visibles : routes `/api/v1/vat-*` et routes de TVA sous `/api/v1/journal-entries`, `/api/v1/accounts`,
`/api/v1/invoices`, `/api/v1/credit-notes`, `/api/v1/products`, `/api/v1/supplier-invoices`, `/api/v1/reconciliation`
(`crates/kesh-api/src/lib.rs`) ; codes d'erreur et d'avertissement de la TVA (`errors.rs` et constantes
d'avertissement) ; écrans sous `frontend/src/routes/(app)/vat/`, `settings/vat*`, et les écrans de documents
touchés par les Epics 85, 87, 88. Chaque élément : **documenté** (ligne), ou **angle mort assumé** (motif écrit). Le
compte des non résolus s'écrit au Dev Agent Record ; il doit être nul ou entièrement motivé.

## Dépendances

- **Tous les epics de la TVA fusionnés** dans la branche de développement (C-0-1) : 81, 82, 83 (83-6 comprise),
  84 (84-6a, 84-6b, 84-7 comprises), TVA-4b, 85, 86, 87, la partie « gels » de l'Epic 88, 88-3a, 88-3b.
- Ce que 88-4 attend de chacun (et que la validation recontrôle sur leurs fiches) : que leur story de solde ait relu
  « manuel et `docs/api-external.md` d'un tenant » (85-8, 86-9, 87-6, tva4b-7, 84-7, 83-6) — 88-4 ne remplace pas ces
  relectures, elle relit l'ensemble ; que chaque changement de contrat soit écrit dans `docs/api-external.md` par la
  story qui le fait (85-4a AC-13, 88-3a AC-17, etc.) ; que les écrans neufs aient leurs captures (référencées par le
  manuel).
- **88-3a** : section `docs/api-external.md` des prix TTC (AC-17) et `priceDisplay`. **88-3b** : section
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
- **C-4-2** — Aucun déplacement de section : un plan de lecture par renvois au lieu d'un chapitre réécrit (les renvois
  et les gardes de textes tiennent aux étiquettes).
- **C-4-3** — #1692 relue et complétée si un epic ultérieur rend ses phrases fausses, sans être rouverte ni refaite.
- **C-4-4** — Un écart qui exige du code ne se corrige pas dans 88-4 (story de documentation) : issue ou 88-5.
- **C-4-5** — Traductions DE/IT/EN hors périmètre, listées pour la release.
- **Q-4-1** — Le serveur MCP doit-il exposer le formulaire et les décomptes déposés (conception, question 11) ?
  Tranché pour 88-4 : la documentation dit ce que le code fait au jour de la story ; la question reste au mainteneur.
- **Q-4-2** — Faut-il un chapitre « TVA » à part dans le manuel utilisateur ? Tranché : **non** (C-4-2) ; un plan de
  lecture dans `sec:parametres-tva`.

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
