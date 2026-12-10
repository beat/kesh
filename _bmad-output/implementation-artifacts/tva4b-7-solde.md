# Story tva4b-7 : Solde de l'Epic TVA-4b « Comptabiliser et payer le décompte de TVA »

Status: drafted

*Epic TVA-4b (clés provisoires `tva4b-…`, numéro d'epic à attribuer ; issue #397). Fiche écrite le 2026-12-10 en mode
non interactif, en même temps que les fiches tva4b-1 à tva4b-6, qui peuvent encore bouger : cette fiche s'appuie sur
les **noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`) et écrit
à la section « Dépendances » ce qu'elle attend de chacune, pour que la validation le recontrôle. Plafond du solde :
**2 issues** de dette des stories de l'epic (fichier d'epic, § « Story de solde — plafond »). Story déjà découpée au
kickoff (C-0-10) : elle ne se découpe pas davantage. Elle part de `epic/tva-4b-comptabiliser` **une fois les stories
tva4b-1 à tva4b-6 fusionnées dans la branche**. Les choix sont sous « Choix autonomes et questions produit » (`C-7-k`,
`Q-7-k`), à reporter au registre par l'orchestrateur.*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'epic ont laissée dans leur périmètre — au plus deux issues, choisies
par une méthode écrite et contrôlable — et relire d'un tenant le manuel FR et le contrat de l'API de l'epic contre
son code, puis assembler ses notes de version**,
afin que **l'epic entre dans `main` sans dette connue qu'on ait pu corriger à bon compte, avec une seule voix dans sa
documentation, ses refus et ses notes de version prêtes pour la release, et que #397 se ferme à la fusion de la PR**.

## Contexte

- **Ligne du fichier d'epic** : « dette des stories (plafond ci-dessous) ; manuel et `docs/api-external.md` relus
  d'un tenant ; notes de version assemblées ». Aucune migration, aucune route neuve : contrat de l'API **inchangé**
  (corrections de texte, ajouts éventuels d'un champ de `details` seulement).
- **Pas d'inventaire inventé.** La liste de la dette n'existe qu'à la fin des revues des six stories (constats LOW
  tracés « hors périmètre » dans leurs Change Log, issues proposées à l'orchestrateur, passes de revue de code). Cette
  fiche **ne nomme aucune issue** ; elle fixe la méthode de choix (AC-1 à AC-4) et son contrôle, que le développement
  applique à la liste réelle. Le plafond est un maximum : zéro, une ou deux issues sont des issuables également
  valables si la liste ne contient rien qui satisfasse les critères (C-7-1).
- **Issues « peu coûteuses » des modules touchés** (§ du fichier d'epic) : aucune liste n'a été reçue ; si
  l'orchestrateur en transmet une avant le développement, **une** entrée parmi les P3 et P4 du rapprochement bancaire
  ou des écrans de TVA peut occuper l'une des deux places (elle compte dans le plafond ; C-7-2).
- **Règle de dette du mainteneur** (CLAUDE.md, § *Priorités des défauts*, « Tarir la source, puis solder ») : un LOW de
  revue dans le périmètre d'une story se corrige **dans la story** (une passe ciblée sur ce seul correctif) ; seul ce
  qui sort du périmètre s'ouvre en issue. La story de solde ne reprend donc que la dette que les stories n'ont **pas**
  absorbée et qui est restée **ouverte en issue ou au Change Log**.
- **« On trace toujours »** : ce que le solde ne prend pas reste tracé (issue proposée à l'orchestrateur, jamais
  ouverte ni fermée par l'agent) ; aucune issue n'est fermée pour tenir le chiffre.
- **Clôture de #397** : portée par le **titre ou le corps de la PR** (`closes #397`), **jamais** par un message de
  commit ; les commits ne portent que `refs #397`. Le développement vérifie, avant la PR, par le grep du CLAUDE.md
  (`git log origin/main..HEAD --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'`), qu'aucun
  commit n'en porte.
- **Clés provisoires** : si le numéro d'epic est attribué avant ou pendant cette story, elle renomme les clés
  `tva4b-…` (AC-13).

## Acceptance Criteria

### A. Dette de l'epic — au plus deux issues, méthode et contrôle

1. **Relevé de la dette, écrit dans la fiche** (Dev Notes § « Registre de la dette de l'epic », à remplir et signer à
   T1) : l'ensemble **clos** des constats de l'epic qui ne sont ni résolus ni absorbés, établi par quatre lectures
   (liste exhaustive, une ligne par constat : source, texte, sévérité, priorité, module, état) —
   (a) les « Change Log » et « Dev Agent Record » des fiches tva4b-1 à tva4b-6 (sections « hors périmètre », « L1… »,
   « dette », « reporté ») ; (b) les rapports de passes de revue de code des six stories (fichiers de passe de
   `kesh-gate-logs/…` de l'epic) ; (c) les entrées « issues à ouvrir » du dossier de l'epic ; (d) les `TODO`/`FIXME`
   neufs de l'epic : `git diff <point de départ de la branche>..HEAD -- crates frontend | grep -nE '^\+.*(TODO|FIXME|XXX)'`
   (le point de départ est `75f6a73c5`, tête de `epic/tva-4-depots` au kickoff, C-0-1 du registre). **Inventorier
   les non-résolus, ne pas énumérer ce qui marche** (CLAUDE.md, § *Inventorier les sites non résolus*) : le relevé
   comprend aussi les constats déjà devenus issues, par leur numéro.
2. **Critères d'éligibilité** (tous requis) : le constat (i) vient d'une story **de cet epic** (code, test, texte ou
   doc que l'epic a écrits ou modifiés) ; (ii) est **dans le périmètre des modules de l'epic** (fichier d'epic,
   § « Fichiers communs ») ; (iii) se corrige sans migration, sans route neuve ni changement de contrat de l'API ;
   (iv) tient dans **cette story** sans la faire dépasser cinq modules ni changer une règle métier (sinon, issue
   laissée ouverte) ; (v) est sans effet sur les comptes s'il n'est pas P1 (un P1 d'epic ne se solde pas : il se
   traite avant le tag, hors de ce plafond, et se nomme à la rétrospective).
3. **Méthode de choix** (déterministe, écrite au Change Log avec la table complète) : classer les éligibles par
   (1) priorité (`P2` avant `P3` avant `P4`), (2) **effet visible pour l'utilisateur** d'abord (refus, texte, écran)
   avant dette de test, (3) coût estimé le plus bas, (4) numéro d'issue le plus ancien. Retenir **les deux premiers**
   (au plus). Les autres restent tracés. Si une liste d'« issues peu coûteuses » a été transmise, elle entre dans le
   classement avec les mêmes critères.
4. **Contrôle du plafond** : le Change Log écrit, pour chaque entrée retenue, (a) sa ligne du relevé, (b) le critère
   d'éligibilité qu'elle satisfait (i à v), (c) son rang dans le classement, (d) le test qui rougit sans le correctif
   (« un patch vient avec son test »), (e) la mutation qui le prouve ; et la ligne **« retenues : N ≤ 2 »**. Un
   contrôle mécanique : le nombre de numéros `C-7-<k>` de type « entrée retenue » du § Choix égale N, et N ≤ 2.
5. **Chaque entrée retenue est corrigée « tests d'abord »**, avec la passe ciblée de la règle du mainteneur (une
   lentille, sur ce seul correctif) ; un correctif qui touche la production rouvre la boucle de revue (CLAUDE.md,
   § *La passe ciblée*). La fiche **ne prescrit aucun correctif précis** : il vient de la liste réelle. Si, à T1,
   aucune entrée ne satisfait les critères, la story se réduit au volet B (documentation) et le Change Log le dit
   (C-7-1) ; le solde ne fabrique pas de dette.
6. **Ce qui n'est pas retenu est tracé** : une table « laissé ouvert » (constat, raison : non éligible ou hors
   plafond, issue proposée à l'orchestrateur avec titre, label `bug` seulement si comportement faux visible,
   `technical-debt` ou `documentation` sinon, priorité). Aucune issue n'est ouverte ni fermée par l'agent.

### B. Documentation relue d'un tenant contre le code de l'epic

7. **Manuel FR relu** (`.tex` seulement, aucun PDF) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
   sous-section `sec:decompte-tva` (ligne 521 au relevé) et ses sous-sections `sec:decompte-tva-corriger`,
   `sec:concordance-tva`, **et la section neuve de l'epic** (comptabiliser, payer, rapprocher, écrite par tva4b-5 et
   tva4b-6) ; `reconciliation-bancaire.tex` (proposition de paiement d'un décompte) ; `ecritures-comptables.tex`
   (écriture de décompte : propriété, contre-passation, justificatifs) ; `plan-comptable.tex` (compte de décompte,
   rôle `VatSettlement`) ; `administration/securite.tex` (rôles des routes neuves) ; `administration/
   sauvegarde-et-restauration.tex` (rien de neuf à emporter, vérifié par tva4b-2 : la phrase est confirmée) ;
   `administration/conformite-legale-suisse.tex` (conservation de l'écriture et de sa pièce). **Une seule voix** :
   mêmes noms d'écrans et de boutons que l'interface (lus dans les catalogues fr-CH, jamais retapés de mémoire),
   mêmes codes de refus que `errors.rs`, mêmes montants et mêmes délais que le droit (60 jours, art. 86 al. 1 LTVA ;
   intérêt moratoire non calculé par Kesh, art. 87), aucune phrase d'une story contredite par une autre ; chaque
   énoncé du manuel se vérifie par un test ou une ligne de code citée au Change Log. Chaque écart corrigé est listé
   au Change Log (fichier, phrase avant et après en une ligne).
8. **Les cinq pièges de cohérence à contrôler nommément**, une ligne du Change Log chacun : (a) la **date de
   l'écriture** (fin de période, choix possible, avertissement hors période : C-0-8) ; (b) **l'écart d'arrondi** aux
   5 centimes et le compte choisi (C-0-7) ; (c) **TDFN et taux forfaitaire** : « non pris en charge pour l'instant »
   (`409 VAT_SETTLEMENT_METHOD_NOT_SERVED`, C-0-6) — le manuel ne promet pas ce que l'Epic 86 branchera ; (d) le
   **paiement proposé, jamais rapproché d'office** (principe 1, C-0-9) ; (e) **annuler la comptabilisation** par
   contre-passation, refusé si le paiement est rapproché (C-0-5, `409 VAT_SETTLEMENT_PAID`).
9. **`docs/api-external.md` relu d'un tenant** : ligne de tableau « Décomptes de TVA déposés » (`:247`), § « Les
   décomptes déposés — `/api/v1/vat-returns` » (`:2639` et suivants), table des codes (`:3077-3090` et voisines),
   § « Annuler un rapprochement bancaire » (`:1348`) et § « Accepter des propositions de rapprochement » (`:1121`),
   contre `crates/kesh-api/src/lib.rs` (routes et rôles), `errors.rs` (codes, `details`, gabarits de message),
   `audit_labels.rs` et les sérialisations. Chaque route de l'epic (`GET`/`POST`/`DELETE …/settlement`, `GET …/payment/
   proposal`, `PUT …/payment`) y a : son rôle (lecture : tous les rôles et clés `read` ; écriture : Comptable et
   Administrateur, clés `read-write` du même rang, `403 API_KEY_READ_ONLY` sinon), ses refus (les huit codes du fichier
   d'epic plus ceux que les fiches ont ajoutés, avec leur `details`), ses entrées d'audit (`vat_return.settled`,
   `…settlement_cancelled`, `…payment_set`, `…paid`, `…payment_cancelled`), la sorte de proposition `vat_liability`
   du rapprochement (champs, sens paiement ou remboursement) et ses refus per-proposal en `failed[]` (pattern batch) ;
   mention « *(depuis la release de l'Epic TVA-4b.)* » sur chaque ajout. Les trois termes qui doivent s'accorder dans
   les deux documents : *proposition*, *comptabiliser*, *payé*. Écarts listés au Change Log.
10. **Garde de cohérence manuel ↔ catalogue** : si la garde `crates/kesh-api/tests/textes_coherents.rs` (G19 : URL au
    tag de la release) ou une autre garde de textes couvre les chapitres touchés, elle reste verte ; toute phrase du
    manuel qui cite une clé i18n ou un nom d'écran est contrôlée par `grep -nF` contre les quatre catalogues et la
    liste des occurrences est au Change Log.

### C. Notes de version, clés, transverses

11. **Notes de version de l'epic assemblées** dans `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`
    § « Notes de version » depuis les sections « Notes de version » des fiches tva4b-1 à tva4b-6 (et la section de
    celle-ci, s'il y a des entrées corrigées), **dédoublonnées**, en une seule voix, rangées *Ajouté / Modifié /
    Corrigé / Sécurité* ; **en tête** : ⚠️ sauvegarde complète avant la mise à jour (la migration
    `20261214000001_vat_return_payment`, DDL seul, non breaking : `kesh_version_min_required` inchangé ; le retour à
    la version précédente passe par la sauvegarde, CLAUDE.md § *Migration breaking policy* P1) ; « routes neuves,
    aucun changement d'un comportement existant de l'API » ; la limite assumée (TDFN et taux forfaitaire jusqu'à
    l'Epic 86 ; paiement groupé non proposé, Q-0-3). Le `CHANGELOG.md` n'est **pas** écrit (assemblé à la release).
12. **`closes #397`** : le texte de la PR (titre ou corps) est préparé dans le Dev Agent Record — **sans** être
    ouvert : l'agent n'ouvre aucune PR (consignes) ; le développement le remet à l'orchestrateur. Contrôle : le grep
    du CLAUDE.md ne rend aucune ligne sur la branche.
13. **Clés provisoires** : si le numéro d'epic `N` est attribué entre-temps (message du mainteneur), renommer
    `tva4b-…` en `N-…` dans les noms de fiches, les clés de `_bmad-output/implementation-artifacts/sprint-status.yaml`
    (bloc `epic-tva4b` : un seul bloc touché), le registre (`epic-tva4b-choix-autonomes.md`) et le fichier d'epic ;
    **le nom de la migration `20261214000001_vat_return_payment.sql` ne change pas** (P8). Contrôle : `grep -rnF
    'tva4b' _bmad-output docs crates frontend` ne rend plus que des occurrences historiques annotées. Sans numéro
    attribué : rien à renommer, une ligne au Change Log.
14. **i18n, quatre locales** : cette story n'ajoute de clé que si un correctif retenu (AC-5) en exige ; si oui, les
    quatre catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) et la garde de parité
    verte ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** par la garde, non additionné.
    Sinon : aucune clé neuve, écrit au Change Log. La relecture des textes du manuel (AC-7) s'accompagne de celle des
    quatre catalogues pour les clés de l'epic (libellés d'écran et messages de refus) : tournures homogènes (« comptabiliser »,
    « décompte de TVA », « écriture de décompte »), écarts corrigés dans les quatre langues ou tracés.
15. **RBAC, multi-société, audit** : aucune route neuve. Contrôle de relecture : chaque route de l'epic a, dans son
    handler, la garde de rôle documentée à l'AC-9 et un `company_id` de session dans chaque requête ; chaque geste
    qui écrit a son entrée d'audit au registre `audit_route_registry.rs` (partition recomptée si une ligne a bougé).
    Tout écart est un constat au relevé (AC-1), non une correction silencieuse.
16. **Captures d'écran** : cette story ne crée ni ne modifie de contrôle visible, **sauf** si un correctif retenu en
    touche un : captures alors de chaque état touché (thème clair, base de démonstration, hors dépôt sous
    `kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de revue. Sinon, une ligne : « aucun contrôle
    visible ». Les captures des stories tva4b-5 et tva4b-6 sont relues contre le manuel (les figures qu'il cite
    existent et montrent l'état décrit).
17. **Pas de PDF, pas de `CHANGELOG.md`, aucune migration** ; les PDF des manuels se régénèrent à la release.

## Tasks / Subtasks

- [ ] **T0 — Étape 0 : dépendances lues au code** (§ Dépendances, D-1 à D-9) : lignes citées au Change Log ; arrêt et
  « À reprendre de tva4b-x » si l'une manque. Relever les noms réels (routes, codes, clés) qui s'écartent des noms
  partagés du fichier d'epic.
- [ ] **T1 — Relevé de la dette (AC-1 à AC-3)** : remplir et signer le § « Registre de la dette de l'epic » ; classer ;
  écrire la méthode appliquée et les deux retenues (au plus) au Change Log ; table « laissé ouvert » (AC-6).
- [ ] **T2 — Tests d'abord** pour chaque entrée retenue (AC-4, AC-5) : le test rouge est commité avant le correctif.
- [ ] **T3 — Correctifs retenus** (au plus deux) ; mutation relevée pour chacun ; passe ciblée.
- [ ] **T4 — Relecture du manuel FR (AC-7, AC-8, AC-10)** : une table « énoncé → preuve » au Change Log.
- [ ] **T5 — Relecture de `docs/api-external.md` (AC-9)** et de l'audit, du RBAC, du multi-société (AC-15).
- [ ] **T6 — Catalogues relus (AC-14)**, `sitesTotal` recompté si besoin.
- [ ] **T7 — Notes de version assemblées (AC-11)** dans le fichier d'epic.
- [ ] **T8 — Texte de la PR et grep des mots-clés de fermeture (AC-12)** ; renommage des clés si le numéro d'epic est
  attribué (AC-13).
- [ ] **T9 — Gates** au dernier commit de code (s'il y en a un : un correctif retenu) : nextest complète, gate
  frontend, E2E partiel des specs touchées ; **au gate d'epic** (dernier commit de l'epic, après cette story) :
  `gate-ci.sh` et E2E complet, chiffres déclarés tels qu'ils ont tourné (CLAUDE.md : « ne déclarer que ce qui a
  tourné »). Si la story ne touche que de la documentation, les gates de code ne se rejouent pas pour elle et le
  Change Log le dit.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

| Test | Fichier | Rougit sans |
|---|---|---|
| un test par entrée retenue (**au plus deux**), nommé d'après le constat, écrit à T2 | à fixer à T1 selon le module du constat | le correctif de l'entrée (mutation M-7-k) |
| `la_dette_retenue_ne_depasse_pas_le_plafond` — contrôle mécanique du Change Log et du § Choix : le nombre d'entrées « retenue » ≤ 2 | revue (pas de test de code) : commande de contrôle ci-dessous | un troisième `C-7-<k>` « entrée retenue » |
| garde d'absence de mot-clé de fermeture dans les commits | commande du CLAUDE.md (AC-12), au Change Log | un message de commit portant `closes #…` |
| gardes de textes existantes (`textes_coherents.rs`, parité des catalogues, `i18n-keys.test.ts`) | existantes | un texte du manuel ou un catalogue incohérent |

Contrôle du plafond (à lancer et à coller au Change Log) : `grep -cE '^- \*\*C-7-[0-9]+\*\* — Entrée retenue'
_bmad-output/implementation-artifacts/tva4b-7-solde.md` doit rendre **un nombre ≤ 2** une fois les entrées inscrites
(la ligne type est donnée au § Choix).

## Mutations prescrites

Une mutation par entrée retenue (M-7-k), de la forme « rétablir le comportement fautif » → le test de l'entrée
rougit ; relevée au Change Log avec le nom du test. Aucune mutation prescrite d'avance : elles dépendent du choix.

## Dev Notes

### Ce que la fiche a lu au code (worktree `e84b-epic`, branche `epic/tva-4b-comptabiliser`, tête `61cf2ecb7`)

- Fichier d'epic et registre du kickoff lus (noms partagés, C-0-1 à C-0-10, Q-0-1 à Q-0-4). Aucune fiche sœur n'est
  encore commitée à la rédaction : tout nom ci-dessous est un **nom partagé** à recontrôler (T0).
- Manuel : `rapports-comptables.tex` — `sec:decompte-tva` :521, `sec:decompte-tva-concordance` :559,
  `sec:decompte-tva-xml` :583, `sec:decompte-tva-corriger` :643, `sec:concordance-tva` :679, `sec:codes-tva` :701.
  Chapitres voisins : `reconciliation-bancaire.tex`, `ecritures-comptables.tex`, `plan-comptable.tex`.
- `docs/api-external.md` : ligne « Décomptes de TVA déposés » :247, § `/api/v1/vat-returns` :2639, § annulation d'un
  rapprochement :1348, § acceptation de propositions :1121, table des codes `VAT_RETURN_*` autour de :3077.
- Fichier d'epic de l'Epic 84 : § « Notes de version » :133 — le format de tête (trois avertissements, trois lignes)
  est le patron de l'assemblage de cette story.
- **Modèle** : la fiche `84-7-solde.md` (même rôle dans l'Epic 84). Différence voulue : celle-ci ne nomme aucune
  issue et fixe une méthode, parce que la liste de la dette n'existe pas encore (AC-1).

### Registre de la dette de l'epic (AC-1 — à remplir et signer à T1)

| # | Source (fiche, passe, issue) | Constat | Sév. | Prio. | Module | Éligible (i à v) | Rang | Décision |
|---|---|---|---|---|---|---|---|---|
| *(vide jusqu'à T1)* | | | | | | | | retenue / laissée ouverte (raison) |

Le relevé est **clos** : chaque ligne se justifie par sa source ; une ligne absente de la table ne se solde pas.
Aucune ligne n'est inventée par la fiche.

### Ce qui doit être préservé

- Les gels et gardes existantes (`edit_permission`, `PERIOD_LOCKED`, `ACCOUNT_FROZEN`, `VAT_RETURN_FROZEN`…) : le
  solde ne les touche pas ; un correctif retenu ne contourne aucun verrou (« ne refais pas les gels »).
- Le contrat de l'API de l'epic : un correctif ne renomme ni ne retire aucun code ; il peut préciser un message ou
  ajouter un champ de `details` (ajout seul).
- La règle « un appariement propose, il ne crée jamais » : le paiement reste proposé, jamais rapproché d'office ; la
  relecture du manuel (AC-8 d) le vérifie, et tout constat contraire est un P1 d'epic hors plafond.

### Sécurité, RBAC, multi-société

Contrôle de relecture seulement (AC-15). Aucun texte ne nomme une personne ni une entreprise ; aucun chemin absolu.

### Dérogation à la règle de splitting

Aucune demandée. Modules touchés : documentation (`docs/`, fichier d'epic), tests et un module de code **au plus par
entrée retenue** (deux au maximum). Moins de cinq modules ; aucune règle métier changée ; aucune migration.

### Project Structure Notes

- Aucun fichier sous `crates/kesh-db/migrations/` ; aucun PDF ; aucun `CHANGELOG.md`.
- Un bloc par epic dans `sprint-status.yaml` et dans les catalogues ; `sitesTotal` recompté, non additionné.

### References

- `CLAUDE.md` : § *Priorités des défauts* (« Tarir la source, puis solder », « On trace toujours », étiquette `bug`),
  § *Review Iteration Rule* (passe ciblée, « Inventorier les sites non résolus », « Recompter ses propres comptes
  rendus », le manuel nommé aux prompts), § *Issue Tracking Rule* (mots-clés de fermeture sur la PR seule),
  § *Travailler à plusieurs développeurs* (notes de version assemblées à la release, PDF jamais commités en branche
  d'epic), § *Migration breaking policy*.
- Fichier d'epic et registre de l'epic ; conception § 6.3, droit-tva.md § 6 ; fiche `84-7-solde.md` (modèle).

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | tva4b-1 | Routes `GET`/`POST`/`DELETE /api/v1/vat-returns/{id}/settlement` montées dans `lib.rs` avec leurs rôles (lecture : tous ; écriture : Comptable et Administrateur) ; codes `VAT_RETURN_NOT_FILED`, `VAT_RETURN_ALREADY_SETTLED`, `VAT_RETURN_NOT_SETTLED`, `VAT_SETTLEMENT_PAID`, `VAT_SETTLEMENT_METHOD_NOT_SERVED`, `VAT_SETTLEMENT_ACCOUNT_MISSING` dans `errors.rs` avec leurs gabarits de message ; `DocumentKind::VatReturn` ; audit `vat_return.settled` et `…settlement_cancelled` ; migration `20261214000001_vat_return_payment.sql` et sa ligne d'audit d'idempotence ; dans la fiche, la **règle exacte du delta** et ses cas, que le manuel reprend sans la contredire. |
| **D-2** | tva4b-2 | La concordance (83-3a) exclut l'écriture de décompte de la période du mouvement comparé et liste celle d'une autre période comme écart ; `GET /journal-entries/:id/documents` rend les pièces du dépôt pour l'écriture de décompte ; constat écrit : le `.keshbackup` n'emporte rien de neuf (la phrase du manuel d'administration en dépend). |
| **D-3** | tva4b-3 | `PUT …/payment` et `GET …/payment/proposal` montés (rôles, `{ version, rfReference, amountDue }`), codes `VAT_RF_REFERENCE_INVALID`, `VAT_RETURN_PAID`, signalement de l'écart au montant calculé (chiffres 500/510), audit `vat_return.payment_set` ; texte de la proposition lu du PDF du portail : **proposition, jamais écriture**. |
| **D-4** | tva4b-4 | Sorte de proposition `vat_liability` dans les routes de réconciliation existantes (forme JSON, sens, score), acceptation écrivant banque ↔ compte de décompte et posant `payment_entry_id`, annulation qui le retire, refus per-proposal en `failed[]` ; audit `vat_return.paid` et `vat_return.payment_cancelled` ; cible générique pour les acomptes (Epic 87). |
| **D-5** | tva4b-5 | Écran du décompte déposé : boutons et libellés de *Comptabiliser*, du panneau *Paiement*, de l'annulation (clés des quatre catalogues) ; section du manuel utilisateur sous `sec:decompte-tva` ; captures et E2E des écrans, au chemin que la fiche indiquera (le manuel renvoie aux figures qu'elle livre). |
| **D-6** | tva4b-6 | Proposition `vat_liability` à l'écran de rapprochement, fiche d'écriture (« écriture de décompte de la période … »), écart de concordance à l'écran ; sections du manuel `reconciliation-bancaire.tex` et `rapports-comptables.tex` ; captures et E2E. |
| **D-7** | Epic 84 | 84-3b (écran du décompte), 84-6a (pièces `portal_pdf`) et 84-6b (panneau des pièces) **fusionnés** dans la branche à T0 ; si l'un manque, la relecture d'un tenant n'a de sens que sur la branche entière : arrêt, l'orchestrateur décide. Sa section de `docs/api-external.md` et ses notes de version (`:133` du fichier d'epic 84) sont la base d'assemblage (AC-11). |
| **D-8** | Epic 83, 86, 87, 88 | 83-3a (concordance) lue ; Epic 88 : `edit_permission` inchangé (aucun geste neuf ne le contourne) ; Epic 86 : le refus `VAT_SETTLEMENT_METHOD_NOT_SERVED` est encore en vigueur (sinon, manuel et notes de version se corrigent) ; Epic 87 : si `vat_instalments` est déjà dans la branche, la relecture s'étend à la phrase sur les acomptes ; sinon le manuel ne les promet pas. |
| **D-9** | sprint-status | Les six clés `tva4b-1-…` à `tva4b-6-…` et `epic-tva4b` présentes (bloc relevé aux lignes 1659-1665) ; la clé de cette story (`tva4b-7-solde`) est ajoutée par l'orchestrateur, non par cette fiche. |

## Notes de version

- **Corrigé** — *(selon les entrées retenues à T1 ; une ligne par entrée, au registre de la dette)*. Si aucune
  entrée n'est retenue : aucune ligne de cette rubrique.
- **Documentation** — Le manuel utilisateur et le contrat de l'API relus d'un tenant contre le code de l'epic :
  comptabiliser un décompte, payer, rapprocher.

## Choix autonomes et questions produit

### Choix

- **C-7-1** — La fiche **ne nomme aucune issue** et fixe une méthode de choix (AC-1 à AC-4) : la liste de la dette
  n'existe qu'à la fin des revues ; nommer d'avance fabriquerait de la dette. Le plafond de 2 est un maximum, pas une
  cible : si rien d'éligible n'existe, la story se réduit à la documentation. Alternative écartée : recopier le
  contenu de l'Epic 84 (autre epic, autre dette). Réversible.
- **C-7-2** — Les « issues peu coûteuses » du fichier d'epic, si une liste arrive, **entrent dans le classement** avec
  les mêmes critères et comptent dans le plafond ; sans liste, aucune n'est prise. Alternative : place réservée en
  plus du plafond (dépasserait le plafond fixé au kickoff).
- **C-7-3** — Ordre de classement : priorité, puis effet visible, puis coût, puis ancienneté (AC-3). Motif : une
  règle déterministe se contrôle ; elle privilégie ce que l'utilisateur voit (refus, texte) sur la dette de test, en
  accord avec « le nombre de bugs baisse » (engagement 1). Alternative : coût d'abord (favoriserait des riens).
- **C-7-4** — Un P1 trouvé au relevé **sort du plafond** et se traite avant le tag (engagement 2 du CLAUDE.md :
  aucun P1 ne passe d'un epic à l'autre) ; le solde ne le range pas parmi les deux.
- **C-7-5** — Le contrôle du plafond est **mécanique** (grep du nombre d'entrées retenues, AC-4), non déclaratif :
  les comptes rendus ont été, à l'Epic 16, le lieu du défaut (CLAUDE.md, « Recompter ses propres comptes rendus »).
  Ligne type d'une entrée retenue, au § Choix de la fiche après T1 : `- **C-7-<k>** — Entrée retenue : <issue ou
  référence du relevé> …`.
- **C-7-6** — Le texte de la PR (`closes #397`) est **préparé** et remis, jamais ouvert par l'agent ; le mot-clé ne
  se porte qu'à la PR (CLAUDE.md, § Issue Tracking Rule). Alternative : un commit « closes » (ferme trop tôt).
- **C-7-7** — Le renommage des clés provisoires est conditionné à l'attribution du numéro d'epic ; il ne touche ni le
  nom de la migration (P8) ni les noms d'audit ou de routes (aucun ne contient la clé provisoire).
- **C-7-8** — Une story de **documentation et de solde** n'ajoute aucune clé i18n d'office : un correctif retenu qui
  en exige une les ajoute aux quatre locales (AC-14).
- **C-7-9** — Les gates complets (`gate-ci.sh`, E2E complet) se jouent **au gate d'epic**, au dernier commit de code
  de l'epic, non pour une story qui ne change que de la documentation ; la fiche l'écrit pour que le Change Log
  déclare seulement ce qui a tourné.

### Questions produit

- **Q-7-1** — Si la relecture trouve une promesse du manuel ou une phrase de l'API que le code **ne tient pas**
  (par exemple un montant ou un délai), faut-il corriger le texte ou le code ? *Tranchée comme la conception* : le
  texte, dans cette story (le code de l'epic a été revu) ; si c'est le code qui est faux (écriture, solde, compte),
  c'est un P1 d'epic, hors plafond (C-7-4), signalé à l'orchestrateur. Suivi : non.
- **Q-7-2** — Le calcul de l'intérêt moratoire (art. 87 LTVA) doit-il entrer dans l'écran ? *Tranchée* (Q-0-4 du
  registre) : non ; Kesh signale le retard et la date de départ, l'AFC facture ; l'échéancier est l'Epic 87. Le
  manuel ne laisse pas croire que Kesh le calcule. Suivi : non.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (statut `drafted`), mode non interactif, ancrée sur le fichier d'epic et le registre du
  kickoff (`61cf2ecb7`) ; fiches sœurs tva4b-1 à tva4b-6 non encore commitées : leurs noms sont ceux du fichier
  d'epic, à recontrôler à la validation et à T0.
