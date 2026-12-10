# Story 87-6 : Solde de l'Epic 87

Status: drafted

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception de la TVA opposable). Fiche écrite le
2026-12-10 en mode non interactif, en même temps que les fiches 87-1a à 87-5b, qui peuvent encore bouger (à la rédaction, seules
87-1a, 87-1b et 87-3b existent sur la branche) : cette fiche s'appuie sur les **noms partagés** du fichier d'epic
(`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à la section « Dépendances » ce qu'elle attend
de chacune, pour que la validation le recontrôle. Plafond du solde : **3 issues** de dette des stories de l'epic (fichier
d'epic, § « Story de solde — plafond »). Story déjà découpée au kickoff (C-0-9) : elle ne se découpe pas davantage. Elle part
de `epic/tva-7-recu` **une fois les stories 87-1a à 87-5b fusionnées dans la branche**, et après la reprise des branches des
Epics 85 et TVA-4b. Choix et questions sous « Choix autonomes et questions produit » (C-6-k, Q-6-k), à reporter au registre
par l'orchestrateur.*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'epic ont laissée dans leur périmètre — au plus trois issues, choisies par une
méthode écrite et contrôlable —, relire d'un tenant le manuel FR et le contrat de l'API contre le code de l'epic, assembler
ses notes de version, et réaligner l'epic sur les interfaces finales des Epics 85 et TVA-4b**,
afin que **l'epic entre dans `main` sans dette connue qu'on ait pu corriger à bon compte, avec une seule voix dans sa
documentation, ses refus et ses notes de version prêtes pour la release, et sans nom ni route qui ne correspondent plus à ce
que les deux epics voisins ont fusionné**.

## Contexte

- **Ligne du fichier d'epic** : « dette des stories de l'epic (plafond ci-dessous) ; manuel et `docs/api-external.md` relus
  d'un tenant ; notes de version assemblées ; réalignement final sur les Epics 85 et TVA-4b (noms, routes). Aucune
  migration. » Contrat de l'API **inchangé** par cette story (corrections de texte ; ajout éventuel d'un champ de `details`
  seulement).
- **Pas d'inventaire inventé.** La liste de la dette n'existe qu'à la fin des revues des neuf stories (constats LOW tracés
  « hors périmètre » dans leurs Change Log, issues proposées à l'orchestrateur, passes de revue de code). Cette fiche
  **ne nomme aucune issue** ; elle fixe la méthode de choix (AC-1 à AC-6) et son contrôle, que le développement applique à la
  liste réelle. Le plafond est un **maximum** : zéro, une, deux ou trois issues sont également valables si la liste ne
  contient rien qui satisfasse les critères (C-6-1) ; le solde ne fabrique pas de dette.
- **Issues « peu coûteuses » des modules touchés** (fichier d'epic) : aucune liste n'a été reçue au kickoff ; si
  l'orchestrateur en transmet une avant le développement, **une ou deux** entrées parmi les P3 et P4 des règlements, du
  rapprochement ou des écrans de TVA peuvent s'y ajouter ; elles **comptent dans le plafond de trois** (C-6-2) : un seul
  plafond, un seul contrôle.
- **Règle de dette du mainteneur** (`CLAUDE.md`, § *Priorités des défauts*, « Tarir la source, puis solder ») : un LOW de revue
  dans le périmètre d'une story se corrige **dans la story** (passe ciblée sur ce seul correctif) ; seul ce qui sort du
  périmètre s'ouvre en issue. La story de solde ne reprend que la dette que les stories n'ont **pas** absorbée et qui est
  restée tracée (issue proposée ou Change Log).
- **« On trace toujours »** : ce que le solde ne prend pas reste tracé (issue proposée à l'orchestrateur, jamais ouverte ni
  fermée par l'agent) ; aucune issue n'est fermée pour tenir un chiffre. **Cet epic ne ferme aucune issue** (colonne « Issues »
  du fichier d'epic : « — ») ; aucune PR ne porte de `closes` pour lui, sauf mention de l'orchestrateur.
- **Les documents de référence de cette relecture existent déjà en partie** : manuel `rapports-comptables.tex`
  (`\subsection{Paramètres TVA}` `:494`, `\subsection{Décompte TVA}` `:521`, concordance `:559`, concordance annuelle `:679`),
  `plan-comptable.tex:371-376`, `ecritures-comptables.tex:71-73` ; `docs/api-external.md` (lignes codées `:513-520`, assistant
  `:648`, décomptes déposés `:2639`, table des codes `:3087`). Les fiches 87-1a (AC-15, AC-16) et 87-1b (AC-11) en réécrivent
  des passages ; ce solde vérifie qu'ils ne se contredisent pas.

## Acceptance Criteria

### A. Dette de l'epic — au plus trois issues, méthode et contrôle

1. **Relevé de la dette, écrit dans la fiche** (Dev Notes § « Registre de la dette de l'epic », à remplir et signer à T1) :
   l'ensemble **clos** des constats de l'epic qui ne sont ni résolus ni absorbés, établi par quatre lectures (une ligne par
   constat : source, texte, sévérité, priorité, module, état) — (a) les « Change Log » et « Dev Agent Record » des fiches
   87-1a à 87-5b (sections « hors périmètre », « dette », « reporté », questions produit restées ouvertes) ; (b) les rapports
   de passes de revue de code des neuf stories (fichiers de passe de `kesh-gate-logs/epic-tva/epic-87/`) ; (c) le fichier
   `issues-a-ouvrir.md` du dossier de l'epic, tenu par l'orchestrateur ; (d) les `TODO`/`FIXME` neufs :
   `git diff 75f6a73c5..HEAD -- crates frontend | grep -nE '^\+.*(TODO|FIXME|XXX)'` (`75f6a73c5` = tête de `epic/tva-4-depots`
   au kickoff, C-0-1). **Inventorier les non-résolus, ne pas énumérer ce qui marche** (`CLAUDE.md`, § *Inventorier les sites
   non résolus*) ; le relevé comprend aussi les constats déjà devenus issues, par leur numéro.
2. **Critères d'éligibilité** (tous requis) : le constat (i) vient d'une story **de cet epic** (code, test, texte ou doc que
   l'epic a écrits ou modifiés) ; (ii) est **dans les modules de l'epic** (fichier d'epic, § « Fichiers communs ») ; (iii) se
   corrige **sans migration** (l'epic a la sienne, 87-5a, close) et sans route neuve ni changement de contrat de l'API ; (iv)
   tient dans **cette story** sans la faire dépasser cinq modules ni changer une règle métier (sinon, issue laissée ouverte) ;
   (v) est sans effet sur les comptes s'il n'est pas P1 — **un P1 d'epic ne se solde pas** : il se traite avant le tag, hors
   plafond, et se nomme à la rétrospective ; **les erreurs d'écriture de TVA en reçu (transfert, arrondi du dernier
   règlement, annulation) sont P1 par nature** (conception § 11, risque 6) et suivent cette voie, non celle du solde.
3. **Méthode de choix** (déterministe, écrite au Change Log avec la table complète) : classer les éligibles par (1) priorité
   (`P2` avant `P3` avant `P4`), (2) **effet visible pour l'utilisateur** d'abord (refus, texte, écran) avant dette de test,
   (3) coût estimé le plus bas, (4) numéro d'issue ou de constat le plus ancien. Retenir **les trois premiers** (au plus).
   Les autres restent tracés. Si une liste d'« issues peu coûteuses » a été transmise, elle entre dans le classement avec les
   mêmes critères.
4. **Contrôle du plafond** : le Change Log écrit, pour chaque entrée retenue, (a) sa ligne du relevé, (b) le critère
   d'éligibilité satisfait (i à v), (c) son rang, (d) le test qui rougit sans le correctif (« un patch vient avec son test »),
   (e) la mutation qui le prouve ; et la ligne **« retenues : N ≤ 3 »**. Contrôle mécanique : le nombre de numéros `C-6-<k>`
   de type « entrée retenue » du § Choix égale N, et N ≤ 3.
5. **Chaque entrée retenue est corrigée « tests d'abord »**, avec la passe ciblée de la règle du mainteneur (une lentille, sur
   ce seul correctif) ; un correctif qui touche la production rouvre la boucle de revue (`CLAUDE.md`, § *La passe ciblée*).
   La fiche **ne prescrit aucun correctif précis** : il vient de la liste réelle. Si à T1 aucune entrée ne satisfait les
   critères, la story se réduit aux volets B à D et le Change Log le dit (C-6-1).
6. **Ce qui n'est pas retenu est tracé** : une table « laissé ouvert » (constat, raison : non éligible ou hors plafond, issue
   proposée avec titre, label `bug` seulement si comportement faux visible, `technical-debt` ou `documentation` sinon,
   priorité). Aucune issue n'est ouverte ni fermée par l'agent.

### B. Documentation relue d'un tenant contre le code de l'epic

7. **Manuel FR relu** (`.tex` seulement, aucun PDF), contre le code et les catalogues fr-CH :
   `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` — `\subsection{Paramètres TVA}`, le sous-chapitre des
   contre-prestations reçues (87-1b, `sec:recu-tva`), la transition (87-3b, `sec:recu-transition`), la concordance (`:559`,
   le paragraphe « Ce que la concordance ne lit pas » réécrit par 87-3b), l'échéancier (87-4), les acomptes (87-5b) ; 
   `plan-comptable.tex` (rôles différés, 87-1a) ; `ecritures-comptables.tex` (phrase de `:71-73` sur la saisie manuelle en
   reçu, 87-1b) ; `facturation.tex`, `factures-fournisseurs-et-paiements.tex` (mention et règlements en reçu) ;
   `reconciliation-bancaire.tex` (transfert au rapprochement ; proposition d'acompte) ; `import-bancaire.tex` ;
   `administration/securite.tex` (rôles des routes neuves) ; `administration/sauvegarde-et-restauration.tex` (la table
   `vat_instalments` au `.keshbackup`) ; `administration/conformite-legale-suisse.tex`. **Une seule voix** : mêmes noms
   d'écrans et de boutons que l'interface (lus dans les catalogues, jamais retapés de mémoire), mêmes codes de refus que
   `errors.rs`, mêmes délais que le droit (60 jours, art. 71 et 86 LTVA ; acomptes art. 86a ; intérêt moratoire **non calculé**
   par Kesh, art. 87), aucune phrase d'une story contredite par une autre ; chaque énoncé du manuel se vérifie par un test ou
   une ligne de code citée au Change Log. `grep -nF` de contrôle : `version ultérieure`, `pas encore pris en charge`,
   `Ni les comptes de TVA différée` — chaque occurrence restante attribuée (vraie, ou corrigée). Écarts listés au Change Log
   (fichier, phrase avant et après en une ligne).
8. **Six pièges de cohérence à contrôler nommément**, une ligne du Change Log chacun : (a) **le mode se lit à la date de la
   pièce** (C-0-6) — une facture validée en convenu reste en convenu à son règlement en reçu (et l'inverse), la transition
   réglant les pièces ouvertes ; (b) **l'arrondi du prorata se règle au dernier règlement** (le solde différé revient à
   zéro) ; (c) **un code sans impôt** reclasse la base réglée sur le compte de la base (C-0-4) — le manuel ne promet pas une
   ligne de TVA qui n'existe pas ; (d) **une écriture de caisse ou de banque** reste en rôles ordinaires ; (e) **l'échéancier
   signale, ne calcule pas** l'intérêt moratoire, et le seuil de libération **avertit sans refuser** (Q-0-3) ; (f) **un
   acompte trop bas avertit sans bloquer** (Q-0-4 : 50 %, 35 % en TDFN).
9. **`docs/api-external.md` relu d'un tenant** contre `crates/kesh-api/src/lib.rs` (routes et rôles), `errors.rs` (codes,
   `details`, gabarits), `audit_labels.rs` et les sérialisations : chaque route de l'epic — `GET /api/v1/vat-calendar`,
   `GET` et `POST /api/v1/vat-transitions/{year}`, `GET`/`POST /api/v1/vat-instalments`, `PUT`/`DELETE
   /api/v1/vat-instalments/{id}`, et `deferredAccounts` sur `GET /api/v1/vat-settings` — y a son rôle (lecture : tous les
   rôles et clés `read` ; écriture : Comptable et Administrateur, clés `read-write` du même rang sauf décision contraire d'une
   fiche, `403 API_KEY_READ_ONLY` sinon), ses refus (`VAT_DEFERRED_ACCOUNT_MISSING`, `VAT_DEFERRED_ACCOUNT_AMBIGUOUS`,
   `VAT_TRANSITION_ALREADY_POSTED`, `VAT_INSTALMENT_PAID`, `VAT_INSTALMENT_NOT_FOUND`, plus ceux des fiches, avec leur
   `details`), ses entrées d'audit (`vat_transition.posted`, `vat_instalment.created|updated|deleted|paid|payment_cancelled`),
   et la cible « acompte » de la proposition `vat_liability` du rapprochement (champs, refus per-proposal en `failed[]`,
   pattern batch) ; **les passages que le reçu rend faux** : la phrase du mode reçu de l'assistant de TVA (`:648`, « saisissez
   l'achat ou la vente à la date du paiement »), le texte de `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (`:518`, `:3087`), la section
   « Valider une facture », « Émettre un avoir », « Le cycle d'une facture fournisseur », « Régler une facture » ; mention
   « *(depuis la release de l'Epic 87.)* » sur chaque ajout. Les termes qui doivent s'accorder dans les deux documents :
   *différé*, *transfert*, *transition*, *acompte*. Écarts listés au Change Log.
10. **Gardes de cohérence** : `crates/kesh-api/tests/textes_coherents.rs` (G19 : URL de dépôt au tag de la release, G28 : tables
    de `vat-settings-labels.ts`) et `dates_recues_garde.rs` restent verts ; toute phrase du manuel qui cite une clé i18n ou un
    nom d'écran est contrôlée par `grep -nF` contre les quatre catalogues, la liste des occurrences est au Change Log.

### C. Notes de version et réalignement

11. **Notes de version de l'epic assemblées** dans `_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`
    § « Notes de version » depuis les sections « Notes de version » des fiches 87-1a à 87-5b (et la section de celle-ci,
    s'il y a des entrées corrigées), **dédoublonnées**, en une seule voix, rangées *Ajouté / Modifié / Corrigé / Sécurité* ;
    **en tête, dans cet ordre** : ⚠️ sauvegarde complète avant la mise à jour (la migration `20261216000001_vat_instalments`,
    DDL seul, non breaking : `kesh_version_min_required` inchangé ; le retour passe par la sauvegarde, `CLAUDE.md` § *Migration
    breaking policy* P1) ; ⚠️ **changement de contrat de l'API pour les années réglées en contre-prestations reçues**
    (l'écriture d'une facture client, d'un avoir et d'une facture fournisseur validés, et celle d'un règlement ou d'un paiement ;
    refus `VAT_DEFERRED_ACCOUNT_*`) — **rien ne change en convenu** (le cas de toutes les sociétés à la mise à jour) ; routes
    neuves ; limites assumées (TDFN combinée au reçu : Epic 86 ; art. 107 OTVA : Epic 86 ; intérêt moratoire non calculé). Le
    `CHANGELOG.md` n'est **pas** écrit (assemblé à la release).
12. **Réalignement final sur l'Epic 85** (relu au code de la branche après la reprise) : noms de la fonction de génération des
    lignes codées où 87-1a branche `appliquer_mode_recu` ; ventilation des soldes par code (`write_off_vat`, 85-5) consommée
    par 87-2a ; `vat_code_id`, `prices_include_vat` des documents ; compte de TVA relu par l'avoir sur l'écriture de vente
    (85-1) — **en reçu, l'avoir d'une facture non réglée relit le compte différé** ; fin de l'émission de
    `VAT_DOCUMENT_NOT_CODED` avec `reason: "received"` et texte d'écran retiré (87-1b, AC-7) ; numérotation des stories (le
    fichier d'epic 87 et ses fiches citent « 85-4 » (ventilation par code), « 85-5 » (facture fournisseur), « 85-2, 85-3, 85-5 » ;
    les fiches de l'Epic 85 sont 85-1, 85-2, 85-3, 85-4a, 85-4b, 85-5 (diminutions codées, `write_off_vat`), 85-6, 85-7a, 85-7b,
    85-8 : **réaligner les renvois**). Un écart se corrige dans la fiche ou le code **de l'epic 87** ; un écart côté Epic 85 se
    trace en issue proposée (on ne touche pas à leur branche).
13. **Réalignement final sur l'Epic TVA-4b** : proposition `vat_liability` (cible « acompte », tva4b-4), compte de décompte
    (`VatSettlement`), écran du décompte et reste à payer (tva4b-5, 87-5b), `payment_entry_id` ; noms de routes et de refus ;
    **ordre des migrations** par horodatage : `20261214000001` (Epic 85), `20261215000001` (TVA-4b), `20261216000001` (87-5a),
    celle de l'Epic 86 si elle existe — l'ordre se contrôle par une montée sur une base peuplée par la dernière image publiée
    (recette de montée) ; compteurs recomptés **depuis la source** : `ls crates/kesh-db/migrations/*.sql | wc -l`,
    `docs/migrations-idempotence-audit.md` (en-tête, ligne « Total », trois partitions), squash `test-schema/`,
    `migrations.sha384`, inventaire du `.keshbackup` ; un écart se corrige à la fusion, **jamais** en modifiant une migration
    déjà appliquée (P8).

### D. Transverses

14. **Inventaire RBAC, multi-société et audit de l'epic**, table à compléter à T1 depuis `lib.rs`, `audit_labels.rs`,
    `admin_pat_denied_e2e.rs` et les fiches : une ligne par route de l'AC-9, avec (rôle de lecture, rôle d'écriture,
    scoping `company_id` par le dépôt, test d'isolation de société, action d'audit, ouverture aux clés d'API). Une ligne sans
    test d'isolation est un constat tracé (issue proposée, ou entrée du solde si elle satisfait les critères). Toute action
    d'audit de l'epic existe au registre `audit_labels.rs` et dans les quatre catalogues.
15. **i18n et compteurs** : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** par la garde, non additionné
    (valeur au kickoff : 5173 ; les neuf stories l'ont relevée) ; parité des quatre catalogues verte ; lint de propriété vert.
16. **Gates** : cette story touche surtout de la documentation ; si une entrée retenue touche du code, elle suit le gate de
    ce code ; **gate complet au dernier commit de code de l'epic** : `scripts/test-fast.sh --ci` ou `scripts/gate-ci.sh`
    (la CI lance `cargo test`, non nextest), `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`,
    `npm run build`, **E2E complet** (7 échecs attendus de la KF-029, `docs/testing.md`) ; chiffres déclarés tels qu'ils ont
    tourné. Jamais « rejoué au push ».

## Tasks / Subtasks

- [ ] **T0 — Étape 0 : dépendances lues au code** (§ Dépendances, D-1 à D-8), lignes citées au Change Log ; arrêt et « À
  reprendre de 87-x » si une fiche ou une fusion manque.
- [ ] **T1 — Relevé de la dette (AC-1)** : remplir la table du § Registre, classer (AC-3), signer ; compléter la table
  RBAC (AC-14).
- [ ] **T2 — Tests d'abord pour chaque entrée retenue (AC-4, AC-5)**, mutation rouge puis rétablie.
- [ ] **T3 — Corriger les entrées retenues**, passe ciblée (une lentille) sur chacune.
- [ ] **T4 — Manuel FR relu (AC-7, AC-8, AC-10)**, écarts listés.
- [ ] **T5 — `docs/api-external.md` relu (AC-9)**, écarts listés.
- [ ] **T6 — Notes de version (AC-11)** dans le fichier d'epic.
- [ ] **T7 — Réalignements (AC-12, AC-13)** et compteurs recomptés (AC-15).
- [ ] **T8 — Gates (AC-16)** au dernier commit de code.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

- **Pour chaque entrée retenue** : un test qui rougit sans le correctif (AC-4 d) ; la fiche n'en nomme aucun avant le relevé.
- **Contrôle mécanique du plafond** : un décompte écrit au Change Log (`retenues : N ≤ 3`), comparé au nombre d'entrées
  `C-6-<k>` de type « retenue ».
- **Gardes existantes** : `textes_coherents` (G19, G28), `dates_recues_garde`, parité des catalogues, `i18n-keys.test.ts`,
  `test_schema_guard` et les tests de migration restent verts (aucune migration ici : ils le disent).
- **Contrôle documentaire** (scripté une fois, lu à la main) : `grep -rnF` des trois chaînes de l'AC-7 sur `docs/manual/fr/` et
  `docs/api-external.md`, résultat au Change Log.

## Mutations prescrites

Une mutation par entrée retenue (AC-4 e) ; aucune prescrite d'avance. Pour le volet B : une phrase du manuel qui cite un
code de refus est faussée à la main (code inexistant) et le contrôle documentaire de l'AC-7 doit la relever, puis elle est
rétablie (preuve que le contrôle ne passe pas à vide).

## Dev Notes

### Registre de la dette de l'epic (à remplir et signer à T1)

| # | Source | Constat | Sévérité | Priorité | Module | État (issue n°, absorbé, ouvert) | Éligible (i–v) | Rang |
|---|---|---|---|---|---|---|---|---|
| — | *à relever* | | | | | | | |

Table « laissé ouvert » (AC-6) : même colonnes + raison + titre d'issue proposé + label.

### Inventaire RBAC / multi-société / audit (AC-14, à compléter à T1)

| Route | Lecture | Écriture | Scoping société | Test d'isolation | Audit | Clés d'API |
|---|---|---|---|---|---|---|
| `GET /vat-calendar?year=` (87-4) | tous | — | | | — | |
| `GET /vat-transitions/{year}` (87-3a) | tous | — | | | — | |
| `POST /vat-transitions/{year}` (87-3a) | — | Comptable, Administrateur (à confirmer) | | | `vat_transition.posted` | |
| `GET /vat-instalments` (87-5a) | tous | — | | | — | |
| `POST /vat-instalments` (87-5a) | — | à confirmer | | | `vat_instalment.created` | |
| `PUT`, `DELETE /vat-instalments/{id}` (87-5a) | — | à confirmer | | | `.updated`, `.deleted` | |
| cible « acompte » de `vat_liability` (TVA-4b, 87-5a) | rapprochement | rapprochement | | | `vat_instalment.paid`, `.payment_cancelled` | |
| `GET /vat-settings` : `deferredAccounts` (87-1a) | tous | — | | | — | |

### Ce qui est déjà acquis (ne pas refaire)

- Gels de l'Epic 88 et de l'Epic 84 : les chemins de règlement passent par `create_in_tx` ; l'inventaire fermé des sites de
  règlement est tenu par 87-2a et 87-2b : cette story **recontrôle** leur table (aucun site ajouté au code depuis, `grep -rn
  "create_in_tx\|settle_" crates/kesh-db/src/repositories/` relevé) sans la refaire.
- La fiche 87-6 ne crée ni route, ni migration, ni clé i18n sauf celles que porterait une entrée retenue.

### Sécurité, RBAC, multi-société

Aucune route neuve par cette story ; la table de l'AC-14 est un contrôle, non un changement. Toute entrée retenue qui touche
une lecture ou une écriture de données vérifie son scoping par société et le teste.

### Pas de dérogation à la règle de splitting

Volets : dette (au plus trois entrées, chacune dans le périmètre de son module), relecture de documentation, notes de
version, réalignement : aucune ne dépasse cinq modules ; la dette retenue suit la règle (iv) de l'AC-2.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — 87-1a** (lue) : `deferredAccounts` sur `GET /vat-settings` (AC-11), refus `VAT_DEFERRED_ACCOUNT_*` (AC-12), texte de
  `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (AC-13), `docs/api-external.md` (AC-15), manuel `plan-comptable.tex` (AC-16), mode de
  l'avoir à la date de l'avoir (AC-7) ; Q-1a-1 (levée de `ConsiderationNotServed` proposée à 87-3a), Q-1a-3 (code d'une ligne
  différée non modifiable par le geste « attributs de ligne » : issue à ouvrir au développement).
- **D-2 — 87-1b** (lue) : sous-chapitre `sec:recu-tva`, mention sur les pièces, phrase `ecritures-comptables.tex:71-73`,
  retrait du texte `received` de `VAT_DOCUMENT_NOT_CODED`.
- **D-3 — 87-2a, 87-2b** (pas encore écrites) : module `kesh_core::accounting::vat_received` (calcul du transfert), inventaire
  fermé des sites de règlement et de paiement, annulation avec transfert inversé, arrondi au dernier règlement, ventilation par
  code (Epic 85, 85-5 ; le fichier d'epic 87 cite « 85-4 » : voir AC-12), documentation de l'API et du manuel (règlements en reçu).
- **D-4 — 87-3a, 87-3b** : `GET`/`POST /vat-transitions/{year}`, bloc `deferred` de la concordance, levée de
  `ConsiderationNotServed`, restriction de `TRANSITION_ENTRIES_NOT_PROPOSED` ; 87-3b : panneau, bloc de concordance,
  `sec:recu-transition` (lue).
- **D-5 — 87-4** : `GET /vat-calendar?year=`, constantes nommées (60 jours, 180e et 240e jours, art. 71, 72, 86, 87), seuil de
  libération (Q-0-3), manuel (échéancier).
- **D-6 — 87-5a, 87-5b** : migration `vat_instalments` (P5 à P7, compteurs), routes des acomptes, cible « acompte »,
  avertissement de révocation (Q-0-4), reste à payer ; manuel (acomptes) ; `sauvegarde-et-restauration.tex`.
- **D-7 — Epic 85** (`epic/tva-5-documents`, fichier `epic-85-documents-codes.md`, fiches `85-*.md`) : noms et signatures
  (AC-12) ; migration `20261214000001_vat_documents.sql` ; fiches 85-4a, 85-4b, 85-5, 85-7a, 85-7b (texte de
  `VAT_DOCUMENT_NOT_CODED`).
- **D-8 — Epic TVA-4b** (`epic/tva-4b-comptabiliser`, fichier `epic-tva4b-comptabiliser-payer.md`, fiches `tva4b-*.md`) :
  proposition `vat_liability`, compte `VatSettlement`, écran du décompte (tva4b-5, `VatFilingPanel`,
  `VatAnnualReconciliation`), migration `20261215000001_vat_return_payment` ; **son solde (tva4b-7) relit aussi
  `rapports-comptables.tex` et `api-external.md`** : l'ordre des deux relectures se règle à l'intégration (le second arrivé
  garde les deux intentions, voir `CLAUDE.md` § *Travailler à plusieurs développeurs*).
- **D-9 — Epics 83, 84, 86, 88** : formulaire et concordance (83), gel et concordance annuelle (84), TDFN et art. 107 (86),
  gels et convention de prix (88) — aucune attente nouvelle ; les fusions peuvent avoir déplacé des lignes citées.

## Notes de version

*Assemblées par cette story dans le fichier d'epic (AC-11) ; cette section de la fiche ne porte que les entrées corrigées
retenues (aucune à la rédaction).*

## Choix autonomes et questions produit

### Choix

- **C-6-1** — Le plafond de trois est un maximum : sans constat éligible, la story se réduit à la documentation, au
  réalignement et aux notes de version ; elle ne fabrique pas de dette.
- **C-6-2** — Les issues « peu coûteuses » éventuellement transmises (une ou deux P3 ou P4) **comptent dans le plafond de trois**
  (un seul plafond, un seul contrôle), classées avec les mêmes critères.
- **C-6-3** — Une erreur d'écriture de TVA en reçu (transfert, arrondi, annulation) est P1 par nature : elle se traite avant le
  tag, hors plafond, et se nomme à la rétrospective.
- **C-6-4** — Le manuel et `docs/api-external.md` sont relus **contre le code et les catalogues**, pas contre les fiches ; un
  énoncé qu'aucune ligne de code ni aucun test ne soutient est corrigé ou retiré.
- **C-6-5** — Un écart côté Epic 85 ou TVA-4b se trace en issue proposée (on ne touche pas à leurs branches) ; un écart côté
  Epic 87 se corrige dans cet epic.
- **C-6-6** — Aucune clé i18n neuve ni route neuve par cette story, sauf celles qu'une entrée retenue imposerait.

### Questions produit

- **Q-6-1** — La relecture de `api-external.md` marque-t-elle « depuis la release de l'Epic 87 » ou « depuis la v0.X.0 » ?
  Proposé : **la release de l'Epic 87**, comme pour les Epics 81 et 82 ; remplacé par le numéro à la release (règle « on parle
  d'epics »).
- **Q-6-2** — Si l'Epic 87 sort **avant** l'Epic 85 ou TVA-4b (ordre des releases, « la première terminée sort la première »),
  le réalignement des AC-12 et AC-13 se déplace d'un epic à l'autre : proposé que le **second arrivé** le fasse, et que cette
  fiche l'écrive alors au Change Log.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`).
