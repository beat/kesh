# Story tva4b-7 : Solde de l'Epic TVA-4b « Comptabiliser et payer le décompte de TVA »

Status: ready-for-dev

*Epic TVA-4b (clés provisoires `tva4b-…`, numéro d'epic à attribuer ; issue #397). Fiche écrite le 2026-12-10 en mode
non interactif, en même temps que les fiches tva4b-1 à tva4b-6, qui peuvent encore bouger : cette fiche s'appuie sur
les **noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`) et écrit
à la section « Dépendances » ce qu'elle attend de chacune, pour que la validation le recontrôle. Plafond du solde :
**2 issues** de dette des stories de l'epic (fichier d'epic, § « Story de solde — plafond »). Story déjà découpée au
kickoff (C-0-10) : elle ne se découpe pas davantage. Elle part de `epic/tva-4b-comptabiliser` **une fois les stories
tva4b-1 à tva4b-6 fusionnées dans la branche**. Les choix sont sous « Choix autonomes et questions produit » (`C-7-k`,
`Q-7-k`), à reporter au registre par l'orchestrateur. Réalignée à la validation P1 sur les fiches sœurs telles
qu'elles sont à la tête `88a3a5692` (tva4b-2 et tva4b-3 `ready-for-dev`, tva4b-1, tva4b-4, tva4b-5, tva4b-6
`drafted`) : routes, rôles, codes, sections du manuel et propriétaires sont ceux de ces fiches (§ Dépendances).*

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
  l'orchestrateur en transmet une avant le développement, la story **en prend une** (fichier d'epic : « tva4b-7 en
  prend une »), la première de la liste au classement de l'AC-3 parmi celles qui satisfont l'AC-2, parmi les P3 et P4
  du rapprochement bancaire ou des écrans de TVA ; elle occupe l'une des deux places du plafond (C-7-2).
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
   « dette », « reporté ») ; (b) les rapports de passes de validation et de revue de code des six stories (dossier
   `kesh-gate-logs/epic-tva/epic-84b/`, fichiers `tva4b-<n>-validate-p*.md`, `tva4b-<n>-review-p*.md` et leurs
   résumés sous `done/`), sections « À reprendre ailleurs » comprises ; (c) les entrées du fichier
   `kesh-gate-logs/epic-tva/epic-84b/issues-a-ouvrir.md` (quatre au 2026-12-10 : MOD-97 de `kesh-qrbill`, annulation
   à l'écran d'une version passée, test de l'invariant « deux décomptes sur une écriture », et le taux « 8.1\% » du
   `carnet-d-adresses.tex:94` hors des chapitres relus, que l'AC-7 trace ; le développement **recompte** les entrées du
   fichier à T1, ce nombre n'étant qu'un relevé daté) ; (d) les `TODO`/`FIXME`
   neufs de l'epic : `git diff <point de départ de la branche>..HEAD -- crates frontend | grep -nE '^\+.*(TODO|FIXME|XXX)'`
   (le point de départ est `75f6a73c5`, tête de `epic/tva-4-depots` au kickoff, C-0-1 du registre) ; la branche
   reprend `epic/tva-4-depots` (84-6a, 84-6b, 84-7 : C-0-1), donc ce diff porte aussi des lignes de l'Epic 84 :
   chaque occurrence s'attribue à son commit (`git log -S'<texte>' --format='%h %s'`) et celles d'un commit hors des
   stories `tva4b-*` sortent du relevé par le critère (i) de l'AC-2, en le disant. **Inventorier
   les non-résolus, ne pas énumérer ce qui marche** (CLAUDE.md, § *Inventorier les sites non résolus*) : le relevé
   comprend aussi les constats déjà devenus issues, par leur numéro.
2. **Critères d'éligibilité** (tous requis) : le constat (i) vient d'une story **de cet epic** (code, test, texte ou
   doc que l'epic a écrits ou modifiés) — **ou**, pour la seule place réservée de C-7-2, figure à la liste d'« issues
   peu coûteuses » transmise par le mainteneur (une telle issue précède l'epic : elle ne peut satisfaire (i) au sens
   strict, et sans cette exception la place réservée ne serait jamais occupée) ; (ii) est **dans le périmètre des modules de l'epic** (fichier d'epic,
   § « Fichiers communs ») ; (iii) se corrige sans migration, sans route neuve ni changement de contrat de l'API ;
   (iv) tient dans **cette story** sans la faire dépasser cinq modules ni changer une règle métier (sinon, issue
   laissée ouverte) ; (v) est sans effet sur les comptes s'il n'est pas P1 (un P1 d'epic ne se solde pas : il se
   traite avant le tag, hors de ce plafond, et se nomme à la rétrospective).
3. **Méthode de choix** (déterministe, écrite au Change Log avec la table complète) : classer les éligibles par
   (1) priorité (`P2` avant `P3` avant `P4`), (2) **effet visible pour l'utilisateur** d'abord (refus, texte, écran)
   avant dette de test, (3) coût estimé le plus bas, (4) numéro d'issue le plus ancien. Retenir **les deux premiers**
   (au plus). Les autres restent tracés. Si une liste d'« issues peu coûteuses » a été transmise, **elle ne se mêle
   pas à ce classement** (C-7-2) : son premier éligible, classé par les mêmes quatre critères parmi les seules issues de
   la liste, prend l'une des deux places ; l'autre va au premier du classement ci-dessus, hors liste. Si la liste est absente ou si aucune de ses issues n'est éligible, les deux places vont au classement ci-dessus (C-7-2).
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

7. **Manuel FR relu** (`.tex` seulement, aucun PDF), **ensemble clos des sites**, chacun avec la story qui l'écrit
   (§ Dépendances) — `docs/manual/fr/chapitres/utilisateur/` :
   - `rapports-comptables.tex` : `sec:decompte-tva` (`:521` au relevé) ; `sec:decompte-tva-concordance` (`:559`,
     « Concordance » : le sixième genre `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` et le paragraphe « L'écriture de décompte »,
     tva4b-2 AC-11 (a), l'écran par tva4b-6 AC-16) ; `sec:depot-tva` (`:597`, renvoi de tva4b-5) ;
     `sec:decompte-tva-corriger` (`:643`) ; `sec:concordance-tva` (`:679`) ; **`sec:decompte-tva-comptabiliser`**
     (« Comptabiliser le décompte », écrite par tva4b-1 AC-23, complétée par tva4b-5 AC-16, qui en retire la mention
     « par l'API ») ; **`sec:decompte-tva-payer`** (« Payer le décompte », tva4b-5 AC-16 : référence RF et montant,
     statut, échéance, intérêt) ; `sec:journal-justificatifs` (`:486`, les pièces du décompte comme justificatifs de
     l'écriture de décompte, tva4b-2 AC-11 (b)) ;
   - `reconciliation-bancaire.tex` : **`sec:matching-tva`** (« Le paiement d'un décompte de TVA », tva4b-6 AC-16) et
     la phrase de `sec:annuler-rapprochement` (`:269`, tva4b-6) ;
   - `ecritures-comptables.tex` : l'écriture de décompte reconnue sur sa fiche, propriété, justificatifs (tva4b-6
     AC-16) ; `plan-comptable.tex` (compte de décompte, rôle `VatSettlement` : relecture, aucune story ne l'écrit) ;
   - `docs/manual/fr/chapitres/administration/` : `securite.tex` — `:107` (compteurs des routes tracées : tva4b-1
     AC-16, recomptés par la garde `le_manuel_dit_le_compte_du_registre` après la fusion de tva4b-1 et tva4b-3, et de toute autre story de l'epic qui trace une route : tva4b-4 déclare n'en
     ajouter aucune, une reprise croisée dit le contraire, le compte se refait donc à la source) et
     **`:113`** (« Les décomptes de TVA déposés » : rôles et actions d'audit) : **tva4b-1 et tva4b-3 en sont les propriétaires désignés
     (reprise croisée) ; si, après la fusion, les cinq routes neuves et leurs actions d'audit n'y sont pas, cette story
     les y écrit** (C-7-12), sans doubler une phrase déjà là : `GET …/settlement` tous rôles et
     clés ; `POST`/`DELETE …/settlement` et `PUT …/payment` Comptable et Administrateur, clé `read-write` du même rang,
     clé `read` → `403 API_KEY_READ_ONLY` ; `GET …/payment/proposal` Comptable et Administrateur, clés `read` admises,
     Consultation → `403` (C-3-13) ; actions `vat_return.settled`, `vat_return.settlement_cancelled`,
     `vat_return.payment_set`, `vat_return.paid`, `vat_return.payment_cancelled` ; `sauvegarde-et-restauration.tex` —
     **le `.keshbackup` emporte du neuf** (C-0-11) : la table `vat_return_settlement_cancellations` et la colonne
     `vat_returns.payment_entry_id` (tva4b-1 AC-3 : absences admises, `TABLES_TO_TRUNCATE`, export ; une sauvegarde
     d'avant la migration se réimporte, historique vide), tva4b-2 n'ajoutant rien (tva4b-2 AC-8) : si le chapitre
     énumère les tables ou les données des décomptes, il les nomme, sinon une ligne au Change Log le constate ;
     `conformite-legale-suisse.tex` (conservation de l'écriture et de sa pièce).
   - **Phrases rendues fausses par l'epic** (inventaire des non-résolus, C-7-11), relevées au 2026-12-10 ; tva4b-1 en est
     le propriétaire désigné (reprise croisée), cette story le **filet** : elle ne récrit que ce qui subsiste après la
     fusion, sans doubler un texte que tva4b-1 a déjà écrit : `rapports-comptables.tex:677` (« L'écart n'est pas comptabilisé par Kesh : l'écriture de
     décompte viendra avec la comptabilisation du décompte ») et `:697` (« Kesh ne la comptabilise pas », concordance
     annuelle) ; le développement refait le relevé à T4 (`grep -rniE "comptabilis|écriture de décompte|ne (la )?paie"
     docs/manual/fr`) et corrige chaque phrase périmée encore présente après la fusion des six stories.

   **Décisions du mainteneur du 2026-12-10** (registre C-0-17, C-0-18), appliquées à la relecture : (1) **les taux
   s'écrivent « 8,1 % » en français** (virgule décimale) dans les chapitres relus ; relevé à T4 par
   `grep -nE '[0-9]\.[0-9]+[~ ]?\\%' docs/manual/fr/chapitres/utilisateur/{rapports-comptables,reconciliation-bancaire,ecritures-comptables,plan-comptable}.tex`
   (guillemets simples : le motif cherche la barre oblique inverse de `\%` ; il rend trois lignes au 2026-12-10, et un
   relevé qui rend zéro ligne est suspect, non une preuve)
   — au 2026-12-10 : `ecritures-comptables.tex:101` (« 8.1\% »), `rapports-comptables.tex:535` (« 8.1\%, 3.8\%, 2.6\% »), `rapports-comptables.tex:847` (« 7.7\%, 3.7\% et
   2.5\% ») — et corrigé aux sites relus ; ce qui reste hors de ces chapitres se trace au Change Log (relevé par `grep -rnE '[0-9]\.[0-9]+[~ ]?\\%' docs/manual/fr --include=*.tex` ; au 2026-12-10 : `carnet-d-adresses.tex:94`, « 2.6\%, 3.8\%, 8.1\% », non relu ici, et déjà tracé à l'entrée 4 du fichier des issues à ouvrir : un texte du manuel, jamais un code) ; (2) **le manuel
   décrit chaque écran de l'epic dans son conteneur réel** : panneau de la page (formulaire de quatre champs ou plus),
   dialogue (simple confirmation, création rapide réduite aux champs indispensables), page entière (fiche à historique),
   tel que les fiches tva4b-5 et tva4b-6 le prévoient (C-0-18) — jamais une « fenêtre » là où l'écran a un panneau.

   **Une seule voix** : mêmes noms d'écrans et de boutons que l'interface (lus dans les catalogues fr-CH, jamais
   retapés de mémoire), mêmes codes de refus que `errors.rs`, mêmes montants et mêmes délais que le **code de
   l'échéance** (tva4b-3 AC-21 à AC-23, C-0-13 : 60 jours après la fin de la période, art. 86 al. 1 LTVA ; fin
   février en périodicité annuelle ; aucune échéance pour une concordance annuelle ; 60 jours après le dépôt pour un
   remboursement, Q-3-5 ; aucune échéance pour un montant nul, statut `nothing_due` ; un rectificatif prend l'échéance
   de sa période, et paraît d'emblée en retard s'il est déposé après elle ; intérêt moratoire, art. 87, et intérêt rémunératoire, art. 88 al. 4, jamais calculés par
   Kesh) — un « 60 jours » sans ces cas est un écart, non une référence ; aucune phrase d'une story contredite par une
   autre ; chaque énoncé du manuel se vérifie par un test ou une ligne de code citée au Change Log. Chaque écart
   corrigé est listé au Change Log (fichier, phrase avant et après en une ligne).
8. **Les sept pièges de cohérence à contrôler nommément**, une ligne du Change Log chacun : (a) la **date de
   l'écriture** (fin de période proposée, déplacée par un verrou ou un gel — `VAT_SETTLEMENT_DATE_MOVED` —, choix
   possible, avertissement hors période `VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD`, aucune date proposable
   `409 VAT_SETTLEMENT_DATE_UNAVAILABLE` : C-0-8, tva4b-1 AC-9 et AC-12) ; (b) **l'écart d'arrondi** aux 5 centimes
   et le compte choisi, refus `400 VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING` sans compte (C-0-7) ; (c) **TDFN et taux
   forfaitaire** : l'écriture de décompte « non prise en charge pour l'instant » (`409
   VAT_SETTLEMENT_METHOD_NOT_SERVED`, C-0-6) — le manuel ne promet pas ce que l'Epic 86 branchera —, mais le
   **paiement** d'un tel décompte déposé et confirmé se propose comme un autre (C-4-11) : le manuel ne dit pas qu'il ne
   se paie pas ; (d) le **paiement proposé, jamais rapproché d'office** (principe 1, C-0-9), référence RF facultative
   (un remboursement se propose par son montant, tva4b-4) ; (e) **annuler la comptabilisation** par contre-passation
   datée de l'écriture, refusée si le paiement est rapproché (`409 VAT_SETTLEMENT_PAID`) ou si une version plus
   récente de la période est comptabilisée (`409 VAT_SETTLEMENT_LATER_VERSION_SETTLED`), et soumise aux gels (C-0-5,
   tva4b-1 AC-13) ; (f) **la concordance et l'écriture de décompte** (C-0-11, tva4b-2) : l'écriture de décompte datée
   dans sa période et une comptabilisation annulée avec son inverse sont exclues de la comparaison et nommées à part
   (`settlementEntries`, états `live`, `cancelled`, `reversal`), une écriture datée d'une autre période est un écart
   (`SETTLEMENT_ENTRY_OF_OTHER_PERIOD`) ; (g) **l'échéance du paiement** et ses cas (AC-7, tva4b-3 AC-21 à AC-23),
   statut `open`, `paid`, `overdue`, `nothing_due`.
9. **`docs/api-external.md` relu d'un tenant**, ensemble clos des sites (relevés au 2026-12-10, recontrôlés à T5),
   contre `crates/kesh-api/src/lib.rs` (routes et rôles), `errors.rs` (codes, `details`, gabarits de message),
   `audit_labels.rs` et les sérialisations : ligne de tableau « Décomptes de TVA déposés » (`:247`) ; § « Les
   décomptes déposés — `/api/v1/vat-returns` » (`:2639` et suivants : « Comptabiliser un décompte », tva4b-1 AC-18 ;
   « Référence de paiement et montant », « La proposition », « Échéance et statut du paiement », tva4b-3 AC-20) ;
   § concordance (`:2577-2633`, tva4b-2 AC-10 (a)) ; § « Les justificatifs d'une écriture » (`:1676`, tva4b-2 AC-10
   (b)) et le paragraphe `hasDocuments` (`:330`, tva4b-2 AC-10 (c)) ; énumérations des motifs de propriété et des
   types de pièce (`:481`, `:693-694`, `:794`, `:909`, `:929` : `OWNED_BY_VAT_RETURN`, `vatReturn`, tva4b-1 AC-18) ;
   § « Accepter des propositions de rapprochement » (`:1121`, sous-section « Payer un décompte de TVA par le
   rapprochement », tva4b-4 AC-20) et § « Annuler un rapprochement bancaire » (`:1348`) ; **§ 10 « Gestion des
   erreurs », table des codes** (`:3077` et suivantes) : **au 2026-12-10, aucune fiche sœur n'y inscrit ses codes neufs** (reprise croisée : elles peuvent l'absorber) ; cette
   story y ajoute toute ligne manquante (C-7-10). Chaque route de l'epic y a :
   - son **rôle**, route par route : `GET …/settlement` — tous les rôles, clés `read` et `read-write` ;
     `POST`/`DELETE …/settlement` et `PUT …/payment` — Comptable et Administrateur, clé `read-write` du même rang, clé
     `read` → `403 API_KEY_READ_ONLY`, Consultation → `403` ; **`GET …/payment/proposal` — Comptable et
     Administrateur seulement, clés `read` et `read-write` admises, Consultation → `403`** (tva4b-3 AC-13, C-3-13) ;
   - ses **refus et avertissements**, liste close à recontrôler contre `errors.rs` à T5 : les huit codes du fichier
     d'epic (`VAT_RETURN_NOT_FILED`, `VAT_RETURN_ALREADY_SETTLED`, `VAT_RETURN_NOT_SETTLED`, `VAT_SETTLEMENT_PAID`,
     `VAT_RETURN_PAID`, `VAT_SETTLEMENT_METHOD_NOT_SERVED`, `VAT_RF_REFERENCE_INVALID`,
     `VAT_SETTLEMENT_ACCOUNT_MISSING`) ; les six de tva4b-1 (C-1-13 : `VAT_SETTLEMENT_LATER_VERSION_SETTLED`,
     `VAT_SETTLEMENT_NOTHING_TO_POST`, `VAT_SETTLEMENT_PROPOSAL_CHANGED` — y compris le cas d'une date devenue
     proposable après le `GET`, tva4b-1 AC-14 —, `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING`,
     `VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID` et ses `reason`, `VAT_SETTLEMENT_DATE_UNAVAILABLE`) et le motif
     `OWNED_BY_VAT_RETURN` (AC-19, AC-20 de tva4b-1) ; les `blockers` et `cancelBlockedBy` de la proposition (tva4b-1 AC-11,
     qui reprennent des codes de refus ci-dessus) ; les avertissements de la proposition de tva4b-1
     (`warnings[].code`, AC-11 : `VAT_SETTLEMENT_DATE_MOVED`, `VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD`,
     `VAT_SETTLEMENT_LINES_MISMATCH`, `VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED`, `VAT_SETTLEMENT_AFTER_ANNUAL`,
     `VAT_SETTLEMENT_NON_VAT_ACCOUNT`) ; les `notices` de tva4b-3 (`VAT_AMOUNT_DUE_DIFFERS`,
     `VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL`, `VAT_RF_REFERENCE_MISSING`, `VAT_PAYMENT_NO_PORTAL_PDF`,
     `VAT_PAYMENT_DOCUMENT_UNREADABLE`) ; les trois codes de `failed[]` de tva4b-4 (C-4-10 : `VAT_PAYMENT_NOT_CONFIRMED`,
     `VAT_RETURN_NOTHING_DUE`, `VAT_LIABILITY_NO_LONGER_MATCHES`, aucun refus HTTP neuf) ; le genre d'écart
     `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` de tva4b-2 (valeur de liste, non un refus) ; les refus de forme des trois routes
     `…/settlement`, uniformément `400 VALIDATION_ERROR` en JSON (C-1-17 de tva4b-1, code existant : la doc le dit pour
     ces routes) ; chacun avec son `details` ou ses
     `params` ;
   - ses **entrées d'audit** (`vat_return.settled`, `…settlement_cancelled`, `…payment_set`, `…paid`,
     `…payment_cancelled`, `vatLiabilityTarget` de la trace d'annulation) ;
   - pour le rapprochement, la sorte `vat_liability` aux noms de tva4b-4 (`candidateType: "vat_liability"` et objet
     `vatLiability`, acceptation `{ type: "vat_liability", bankTransactionId, target: { kind, id } }`, annulation
     `kind: "vat_liability"`, sens paiement ou remboursement, `amountGap`) et ses refus per-proposal en `failed[]`
     (pattern batch) ;
   - mention « *(depuis la release de l'Epic TVA-4b.)* » sur chaque ajout.

   **Phrases rendues fausses par l'epic** (C-7-11), relevées au 2026-12-10 : `:2678` (« `amountDue` (toujours `null`
   dans cette release) », récrite par tva4b-3 AC-20), `:2861` (« le delta n'est pas
   comptabilisé ») et `:2972-2973` (« la comptabilisation et le paiement de la différence … ne sont pas faits par
   Kesh »), `:2861` a tva4b-1 pour propriétaire désigné, `:2972-2973` a tva4b-1 pour sa partie comptabilisation et tva4b-4 pour sa partie paiement (reprises croisées) : cette story les récrit si elles
   subsistent après la fusion, sans doubler un texte déjà écrit ; le `:2678` est celui dont tva4b-3 est propriétaire (son AC-20) : si la phrase subsiste après la fusion, cette story la récrit aussi. Les trois termes qui doivent s'accorder dans les deux documents : *proposition*, *comptabiliser*, *payé*.
   Écarts listés au Change Log.
10. **Garde de cohérence manuel ↔ catalogue** : si la garde `crates/kesh-api/tests/textes_coherents.rs` (G19 : URL au
    tag de la release) ou une autre garde de textes couvre les chapitres touchés, elle reste verte ; toute phrase du
    manuel qui cite une clé i18n ou un nom d'écran est contrôlée par `grep -nF` contre les quatre catalogues et la
    liste des occurrences est au Change Log.

### C. Notes de version, clés, transverses

11. **Notes de version de l'epic assemblées** dans `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`
    § « Notes de version » depuis les sections « Notes de version » des fiches tva4b-1 à tva4b-6 (et la section de
    celle-ci, s'il y a des entrées corrigées), **dédoublonnées**, en une seule voix, rangées *Ajouté / Modifié /
    Corrigé / Sécurité* (le « Changé » de tva4b-3 se range sous *Modifié* ; les puces sans rubrique de tva4b-4 et
    tva4b-6 sous la leur) ; **en tête** (alignée sur le « Type de release » du fichier d'epic, nuancé le 2026-12-10, qu'elle recopie sans le contredire) : ⚠️ sauvegarde complète avant la mise à jour (la migration
    `20261215000001_vat_return_payment`, DDL seul, non breaking — une colonne `vat_returns.payment_entry_id` et la
    table d'historique `vat_return_settlement_cancellations`, C-0-11 — : `kesh_version_min_required` inchangé ; la
    version précédente ne démarre pas sur une base migrée et le retour passe par la sauvegarde, CLAUDE.md § *Migration
    breaking policy* P1) ; le contrat de l'API, **tel que les fiches le décrivent et non « aucun changement »** :
    routes neuves ; refus neufs limités aux objets neufs (`409 OWNED_BY_VAT_RETURN` sur l'écriture de décompte, tva4b-1) ;
    champs jusqu'ici toujours nuls qui se remplissent — `amountDue` et `rfReference` du détail par la confirmation
    (`null` avant, tva4b-3), `settlementEntryId` par la comptabilisation (tva4b-1) — ; champs
    ajoutés (`paymentEntryId`, `paymentDueDate`, `paymentStatus`, `interestFrom`, `vatSettlement`, `settlementEntries`,
    `settledVatReturn`) ; **valeurs neuves dans des listes fermées** — motif de blocage `OWNED_BY_VAT_RETURN`, genre d'écart `SETTLEMENT_ENTRY_OF_OTHER_PERIOD`,
    genre de justificatif `vatReturnDocument`, type de pièce et `nature` `vatReturn` (outil MCP `kesh_postes_ouverts`
    compris), `candidateType`/`type`/`kind` `vat_liability` — qu'un client strict doit accepter (tva4b-1, tva4b-2,
    tva4b-4) ; la limite assumée (TDFN et taux forfaitaire : écriture de décompte jusqu'à l'Epic 86, paiement servi ;
    paiement groupé non proposé, Q-0-3). Le `CHANGELOG.md` n'est **pas** écrit (assemblé à la release). Le paragraphe « Notes de version » du fichier d'epic (aujourd'hui un renvoi au « Type de release » : « à assembler à
    la release ») est remplacé par l'assemblage, dont la tête ne peut ni taire ni contredire ce « Type de release ».
12. **`closes #397`** : le texte de la PR (titre ou corps) est préparé dans le Dev Agent Record — **sans** être
    ouvert : l'agent n'ouvre aucune PR (consignes) ; le développement le remet à l'orchestrateur. Contrôle : le grep
    du CLAUDE.md ne rend aucune ligne sur la branche.
13. **Clés provisoires** : si le numéro d'epic `N` est attribué entre-temps (message du mainteneur), renommer
    `tva4b-…` en `N-…` dans les noms de fiches, les clés de `_bmad-output/implementation-artifacts/sprint-status.yaml`
    (bloc `epic-tva4b` : un seul bloc touché), le registre (`epic-tva4b-choix-autonomes.md`) et le fichier d'epic ;
    **le nom de la migration `20261215000001_vat_return_payment.sql` ne change pas** (P8). Contrôle : `grep -rnF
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
- [ ] **T4 — Relecture du manuel FR (AC-7, AC-8, AC-10)** : une table « énoncé → preuve » au Change Log ; `securite.tex:113` complété (C-7-12) ; phrases périmées relevées et corrigées (C-7-11).
- [ ] **T5 — Relecture de `docs/api-external.md` (AC-9)**, table des codes complétée (C-7-10), et de l'audit, du RBAC, du multi-société (AC-15).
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

### Ce que la fiche a lu au code (worktree `e84b-epic`, branche `epic/tva-4b-comptabiliser`, tête `61cf2ecb7` à la rédaction, `88a3a5692` à la validation P1)

- Fichier d'epic et registre du kickoff lus (noms partagés, C-0-1 à C-0-10, Q-0-1 à Q-0-4). Aucune fiche sœur n'était
  commitée à la rédaction. *Validation P1 (tête `88a3a5692`)* : registre jusqu'à C-0-15 relu ; fiches tva4b-1 à
  tva4b-6 relues au `grep -nF` pour leurs routes, rôles, codes, sections du manuel et notes de version ; noms
  réalignés aux AC-7 à AC-11 et au § Dépendances ; T0 les recontrôle à la tête de développement.
- *Validation P1* : manuel relu au code — `rapports-comptables.tex:486` (`sec:journal-justificatifs`), `:677` et
  `:697` (phrases que l'epic rend fausses) ; `reconciliation-bancaire.tex:10` (`sec:algorithme-matching`), `:269`
  (`sec:annuler-rapprochement`) ; `administration/securite.tex:107` et `:113` (décomptes déposés : rôles et audit de
  l'Epic 84, aucune route de cet epic) ; `administration/sauvegarde-et-restauration.tex` (aucune occurrence de
  « décompte »). `docs/api-external.md:330`, `:481`, `:693`, `:1676`, `:2678`, `:2861`, `:2972-2973`, § 10 « Gestion
  des erreurs » `:3030` (codes `VAT_RETURN_*` de l'Epic 84 à `:3077-3084`, aucun code de cet epic).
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

Aucune demandée. Modules touchés : documentation (`docs/`, fichier d'epic), les catalogues (`kesh-i18n`, si la
relecture de l'AC-14 corrige un libellé), tests et un module de code **au plus par entrée retenue** (deux au
maximum) : cinq modules au plus, aucune règle métier changée, aucune migration. *Jugé à la validation P1* : le volet
B grossit (tables des codes, `securite.tex:113`, phrases périmées, C-7-10 à C-7-12) mais reste de la documentation
dans `docs/` ; aucun découpage ne s'impose. Une entrée qui porterait la story au-delà de cinq modules n'est pas
éligible (AC-2 (iv)) : elle reste en issue, et le Change Log le dit.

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
| **D-1** | tva4b-1 | Routes `GET`/`POST`/`DELETE /api/v1/vat-returns/{id}/settlement` montées dans `lib.rs` (AC-11 à AC-13, AC-17 : `GET` tous rôles, `EXIGENCE_LIRE_DEPOT` ; `POST`/`DELETE` Comptable et Administrateur, `EXIGENCE_DEPOSER`) ; codes du fichier d'epic qui la concernent (`VAT_RETURN_NOT_FILED`, `VAT_RETURN_ALREADY_SETTLED`, `VAT_RETURN_NOT_SETTLED`, `VAT_SETTLEMENT_PAID`, `VAT_SETTLEMENT_METHOD_NOT_SERVED`, `400 VAT_SETTLEMENT_ACCOUNT_MISSING`), les **six codes neufs de C-1-13** (`VAT_SETTLEMENT_LATER_VERSION_SETTLED`, `VAT_SETTLEMENT_NOTHING_TO_POST`, `VAT_SETTLEMENT_PROPOSAL_CHANGED`, `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING`, `VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID`, `VAT_SETTLEMENT_DATE_UNAVAILABLE`), les six avertissements de la proposition (AC-11) et `409 OWNED_BY_VAT_RETURN` (AC-19, AC-20), dans `errors.rs` avec leurs gabarits ; `DocumentKind::VatReturn` (`vatReturn`, sortie MCP comprise) ; audit `vat_return.settled` et `…settlement_cancelled` ; migration `20261215000001_vat_return_payment.sql` (colonne `payment_entry_id` **et** table `vat_return_settlement_cancellations`, C-0-11), sa ligne d'audit d'idempotence et ses sites de sauvegarde et d'export (AC-3) ; sections « Comptabiliser un décompte » de `docs/api-external.md` (AC-18) et `sec:decompte-tva-comptabiliser` du manuel (AC-23) ; compteurs de `securite.tex:107` (AC-16) ; dans la fiche, la **règle exacte du delta** (AC-8) et ses cas, que le manuel reprend sans la contredire. |
| **D-2** | tva4b-2 | La concordance (83-3a) exclut l'écriture de décompte datée dans la période de son décompte et la comptabilisation annulée avec son inverse (`settlementEntries`, états `live`, `cancelled`, `reversal`, lus de `vat_return_settlement_cancellations`), et liste celle d'une autre période comme écart `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` (champ `settledVatReturn`) ; `GET /journal-entries/:id/documents` rend les pièces du dépôt pour l'écriture de décompte (genre `vatReturnDocument`, `vatReturnId`, `documentKind`) ; `docs/api-external.md` (AC-10) et manuel (AC-11 : `sec:decompte-tva-concordance`, `sec:journal-justificatifs`) ; constat écrit (AC-8) : **cette story-là** n'ajoute rien au `.keshbackup` — la table et la colonne neuves y entrent par tva4b-1 —, aller-retour éprouvé. |
| **D-3** | tva4b-3 | `PUT …/payment` (corps `{ version, rfReference?, amountDue }`, Comptable et Administrateur, clé `read` → `403 API_KEY_READ_ONLY`) et `GET …/payment/proposal` (**Comptable et Administrateur seulement, clés `read` admises, Consultation → `403`**, AC-13, C-3-13) montés ; codes `VAT_RF_REFERENCE_INVALID`, `VAT_RETURN_PAID` ; `notices` (`VAT_AMOUNT_DUE_DIFFERS`, `VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL`, `VAT_RF_REFERENCE_MISSING`, et à la proposition `VAT_PAYMENT_NO_PORTAL_PDF`, `VAT_PAYMENT_DOCUMENT_UNREADABLE`) : écart au montant calculé signalé, jamais refusé ; `paymentDueDate`, `paymentStatus` (`open`, `paid`, `overdue`, `nothing_due`), `interestFrom` au détail (C-0-13, AC-21 à AC-23) ; audit `vat_return.payment_set` ; texte de la proposition lu du PDF du portail : **proposition, jamais écriture** ; `docs/api-external.md` (AC-20). Aucun `.tex` du **manuel utilisateur** (C-3-12 : le paragraphe et ses faits remis à tva4b-5) ; au manuel d'administration, `securite.tex:107` (compteurs que lit la garde `le_manuel_dit_le_compte_du_registre`) et `:113` (ses deux routes et son action d'audit), AC-10, C-3-12 révisé. |
| **D-4** | tva4b-4 | Sorte de proposition `vat_liability` dans les routes de réconciliation existantes (`candidateType`, objet `vatLiability`, acceptation `type: "vat_liability"` avec `target: { kind, id }`, sens, score, `amountGap`), acceptation écrivant banque ↔ compte de décompte et posant `payment_entry_id`, annulation (`kind: "vat_liability"`) qui le retire, refus per-proposal en `failed[]` dont les **trois codes de C-4-10** (`VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_LIABILITY_NO_LONGER_MATCHES`) ; paiement servi quelle que soit la méthode (C-4-11) ; audit `vat_return.paid` et `vat_return.payment_cancelled` (`vatLiabilityTarget`) ; cible générique pour les acomptes (Epic 87) ; `docs/api-external.md` (AC-20). Ni manuel ni capture (AC-21). |
| **D-5** | tva4b-5 | Écran du décompte déposé : boutons et libellés de *Comptabiliser*, du panneau *Paiement*, de l'annulation (clés `vat-returns-*` des quatre catalogues) ; manuel : `sec:decompte-tva-comptabiliser` complétée et **`sec:decompte-tva-payer`** ajoutée (AC-16, renvois depuis `sec:depot-tva`, `sec:decompte-tva-corriger`, `sec:concordance-tva`) ; captures (AC-18) et E2E des écrans, figures retenues au dossier des figures du chapitre (le manuel renvoie à celles qu'elle livre) ; aide E2E `settleVatReturnViaApi` ; conteneurs des écrans conformes à C-0-18 (panneau de la page pour un formulaire de quatre champs ou plus, dialogue pour une confirmation). |
| **D-6** | tva4b-6 | Proposition `vat_liability` à l'écran de rapprochement (libellés des codes de `failed[]` compris), fiche d'écriture (« écriture de décompte de la période … », champ `vatSettlement`), écart de concordance à l'écran ; manuel (AC-16) : **`sec:matching-tva`** et la phrase de `sec:annuler-rapprochement` dans `reconciliation-bancaire.tex`, `sec:decompte-tva-concordance` de `rapports-comptables.tex`, `ecritures-comptables.tex` ; captures (AC-17) et E2E ; conteneurs des écrans conformes à C-0-18. |
| **D-7** | Epic 84 | 84-3b (écran du décompte), 84-6a (pièces `portal_pdf`) et 84-6b (panneau des pièces, `sec:pieces-depot-tva`) **fusionnés** dans la branche à T0 ; si l'un manque, la relecture d'un tenant n'a de sens que sur la branche entière : arrêt, l'orchestrateur décide. Sa section de `docs/api-external.md` est relue avec celle de cet epic ; ses notes de version (`:133` du fichier d'epic 84) servent de **patron** à l'assemblage (AC-11), non de contenu : elles restent dans leur fichier. |
| **D-8** | Epic 83, 86, 87, 88 | 83-3a (concordance) lue ; Epic 88 : `edit_permission` inchangé (aucun geste neuf ne le contourne) ; Epic 86 : le refus `VAT_SETTLEMENT_METHOD_NOT_SERVED` est encore en vigueur (sinon, manuel et notes de version se corrigent) ; Epic 87 : si `vat_instalments` est déjà dans la branche, la relecture s'étend à la phrase sur les acomptes ; sinon le manuel ne les promet pas. |
| **D-9** | sprint-status | Les six clés `tva4b-1-…` à `tva4b-6-…` et `epic-tva4b` présentes (bloc relevé aux lignes 1659-1667 à la validation P1) ; la clé de cette story (`tva4b-7-solde`, ligne 1666) y a été ajoutée par l'orchestrateur ; cette fiche ne touche pas le bloc hors du renommage de l'AC-13. |

## Notes de version

- **Corrigé** — *(selon les entrées retenues à T1 ; une ligne par entrée, au registre de la dette)*. Si aucune
  entrée n'est retenue : aucune ligne de cette rubrique.
- **Modifié** — Documentation : le manuel utilisateur et le contrat de l'API relus d'un tenant contre le code de l'epic :
  comptabiliser un décompte, payer, rapprocher.

## Choix autonomes et questions produit

### Choix

- **C-7-1** — La fiche **ne nomme aucune issue** et fixe une méthode de choix (AC-1 à AC-4) : la liste de la dette
  n'existe qu'à la fin des revues ; nommer d'avance fabriquerait de la dette. Le plafond de 2 est un maximum, pas une
  cible : si rien d'éligible n'existe, la story se réduit à la documentation. Alternative écartée : recopier le
  contenu de l'Epic 84 (autre epic, autre dette). Réversible.
- **C-7-2** — Les « issues peu coûteuses » du fichier d'epic, si une liste arrive : la story **en prend une**, comme
  le dit le fichier d'epic — la première de la liste au classement de l'AC-3 parmi celles qui satisfont l'AC-2 —, qui
  occupe **l'une des deux places** du plafond ; l'autre place va au premier constat de dette du relevé ; sans liste, ou
  si aucune n'est éligible, les deux places vont au relevé. *(Précisé à la validation P1 : la première rédaction
  rangeait ces issues dans le classement commun, où leur priorité P3/P4 les aurait laissées derrière toute dette P2
  ou P3, contre « en prend une » du fichier d'epic.)* Alternative : place réservée en plus du plafond (dépasserait le
  plafond fixé au kickoff).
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

- **C-7-10** — *(Validation P1.)* **Table des codes de `docs/api-external.md` (§ 10)** : aucune fiche sœur n'y inscrit
  ses codes neufs (tva4b-1 AC-18, tva4b-2 AC-10, tva4b-3 AC-20, tva4b-4 AC-20 ne la nomment pas). Cette story est le
  filet : elle y ajoute toute ligne manquante après la fusion des six stories (code, statut HTTP ou `failed[]`, route,
  `details`, mention de la release), liste close de l'AC-9 ; le manque est aussi signalé aux fiches sœurs (rapport de
  validation), qui peuvent l'absorber d'abord. Alternative : laisser la table sans les codes (contrat incomplet pour
  un intégrateur). Réversible.
- **C-7-11** — *(Validation P1.)* **Phrases que l'epic rend fausses** : `rapports-comptables.tex:677` et `:697`,
  `docs/api-external.md:2861` et `:2972-2973` disent que Kesh ne comptabilise pas le delta ni la différence de la
  concordance ; tva4b-1 en est le propriétaire désigné (reprise croisée ; pour `:2972-2973`, sa partie comptabilisation, tva4b-4 sa partie paiement), cette story le filet : elle les corrige si
  elles subsistent, après un relevé refait au code (AC-7, AC-9) ; inventaire des non-résolus, non énumération de ce qui marche. Réversible.
- **C-7-12** — *(Validation P1.)* **`securite.tex:113`** (rôles et audit des décomptes déposés) : tva4b-1 et tva4b-3 en sont
  les propriétaires désignés (reprise croisée) ; cette story, filet, y écrit les cinq routes et les cinq actions d'audit
  qui manquent après la fusion (AC-7), aux rôles de
  l'AC-9 (dont `GET …/payment/proposal` réservé à Comptable et Administrateur, C-3-13). Alternative : laisser le
  manuel d'administration muet sur ces routes (le chapitre de sécurité énumère sinon tous les rangs des décomptes).

- **C-7-13** — *(Validation P2.)* **Place réservée aux « issues peu coûteuses »** : une telle issue précède l'epic, donc
  ne satisfait pas le critère (i) de l'AC-2 (« vient d'une story de cet epic ») ; l'AC-2 l'en exempte pour la seule place
  de C-7-2, et l'AC-3 la classe à part (première de la liste, mêmes quatre critères), au lieu de la mêler au classement
  commun. Alternative : l'écarter de l'éligibilité (la place réservée ne serait jamais occupée, contre « tva4b-7 en
  prend une » du fichier d'epic). Réversible.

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
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle A) : 0 CRITICAL, 0 HIGH, 8 MEDIUM, 8 LOW, tous de la
  fiche d'origine (écrite avant ses sœurs et avant C-0-11), aucun recyclage. Remédié : (M1) rôles de `GET
  …/payment/proposal` — Comptable et Administrateur, clés `read` admises, Consultation `403` (C-3-13) — à l'AC-9 et
  D-3 ; (M2) liste close des codes à l'AC-9 et D-1/D-3/D-4 (huit du fichier d'epic, six de C-1-13 dont
  `PROPOSAL_CHANGED` sur date devenue proposable, `OWNED_BY_VAT_RETURN`, avertissements de tva4b-1, `notices` de
  tva4b-3, trois de C-4-10, genre de tva4b-2) ; (M3) phrases que l'epic rend fausses (`rapports-comptables.tex:677`,
  `:697`, `api-external.md:2861`, `:2972-2973`) inventoriées, C-7-11 ; (M4) C-0-11 : le `.keshbackup` emporte la
  table `vat_return_settlement_cancellations` et la colonne neuve (AC-7, D-1, D-2), piège (f) de la concordance à
  l'AC-8 ; (M5) tête des notes de version (AC-11) : `amountDue`/`rfReference` renseignés, `OWNED_BY_VAT_RETURN`,
  valeurs neuves de listes fermées, au lieu de « aucun changement » ; (M6) sites du manuel nommés avec leur story
  (`sec:decompte-tva-comptabiliser`, `sec:decompte-tva-payer`, `sec:matching-tva`, `sec:annuler-rapprochement`,
  `sec:decompte-tva-concordance`, `sec:journal-justificatifs`) et `securite.tex:113` à compléter, C-7-12 ; (M7) sites
  de `docs/api-external.md` complétés (`:330`, `:481`, `:693`, `:794`, `:909`, `:929`, `:1676`, `:2577`) et table des
  codes du § 10, que nulle fiche ne remplit, C-7-10 ; (M8) délais : « 60 jours » remplacé par les règles de
  l'échéance de tva4b-3 (fin février en annuel, aucune pour une concordance, dépôt + 60 jours pour un remboursement),
  piège (g). LOW remédiés : pièges (a), (b), (c) — paiement TDFN servi, C-4-11 —, (e) complétés ; sources (b), (c) de
  l'AC-1 nommées ; TODO de l'Epic 84 écartés du diff (AC-1 (d)) ; C-7-2 alignée sur « en prend une » du fichier
  d'epic ; rubriques des notes de version normalisées ; modules du splitting (`kesh-i18n`) ; D-7 « patron » et non
  « base » ; Dev Notes et D-9 relus à la tête `88a3a5692`. Splitting jugé : aucun découpage (documentation seule en
  plus, ≤ 5 modules). Statut laissé à `drafted` (MEDIUM remédiés : une passe de plus requise). Rapport :
  `kesh-gate-logs/epic-tva/epic-84b/tva4b-7-validate-p1.md`.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle B, lentille : la remédiation de la P1) : 0 CRITICAL, 0 HIGH,
  4 MEDIUM, 4 LOW. MEDIUM : (M1) AC-3 mêlait encore les « issues peu coûteuses » au classement commun et l'AC-2 (i) les
  excluait par construction — **recyclé de la remédiation P1 (L5/C-7-2)**, propagation incomplète : AC-2 exemptée pour la
  place réservée, AC-3 réécrite, C-7-13 ; (M2) AC-11 citait un fichier d'epic qui disait « aucun changement », faux
  depuis sa nuance du 2026-12-10, et omettait `settlementEntryId` rempli et le motif `OWNED_BY_VAT_RETURN` des valeurs
  neuves de listes fermées — **recyclé de la remédiation P1 (M5)**, le fichier d'epic ayant changé ensuite : tête alignée
  sur son « Type de release » ; (M3) décisions du mainteneur du 2026-12-10 (C-0-17 « 8,1 % », C-0-18 règle d'interface)
  absentes de la relecture du manuel, alors que `ecritures-comptables.tex:101` et `rapports-comptables.tex:847` écrivent
  les taux au point — **fiche d'origine** (décision postérieure à la P1) : clause ajoutée à l'AC-7 ; (M4) C-7-11/C-7-12 et
  l'AC-7 disaient qu'aucune fiche sœur n'écrit les phrases périmées ni `securite.tex:113`, contre les reprises croisées
  qui en chargent tva4b-1 et tva4b-3 (risque de double écriture) — **recyclé de la remédiation P1 (M3, M6)** : cette
  story devient le filet, sans doubler. LOW remédiés : cas manquants de l'échéance à l'AC-7 (montant nul, `nothing_due` ;
  rectificatif à l'échéance de sa période) ; `blockers` et `cancelBlockedBy` de la proposition à la liste close de
  l'AC-9 ; rubrique « Documentation » des notes de version rangée sous *Modifié* ; conteneur des écrans (panneau,
  dialogue, page) au relevé du manuel. Reprises croisées de cette fiche (lignes rôles, six codes, codes de tva4b-4,
  filet du § 10, tête des notes) vérifiées appliquées ou appliquées ici. Splitting : aucun signal (recyclage de
  rédaction, sévérité 8 MEDIUM puis 4 MEDIUM). Statut laissé à `drafted` (MEDIUM remédiés : une passe de plus requise).
  Rapport : `kesh-gate-logs/epic-tva/epic-84b/tva4b-7-validate-p2.md`.
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, lentille : la remédiation de la P2) : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 3 LOW avant remédiation. MEDIUM : (M1) le relevé des taux de l'AC-7 omettait `rapports-comptables.tex:535`
  (« 8.1\%, 3.8\%, 2.6\% », relevé par la grep que la fiche prescrit) — **recyclé de la remédiation P2 (M3)** : site
  ajouté au relevé ; `carnet-d-adresses.tex:94` (« 8.1\% », hors des quatre chapitres) tracé à l'AC-7. LOW : (L1) le
  `:2678` récrit par tva4b-3 (sa l. 313) n'était couvert par aucun filet — ajouté à l'AC-9 ; (L2) l'AC-3 ne reprenait pas
  le repli de C-7-2 (liste absente ou sans éligible : les deux places au classement) — ajouté ; (L3) l'AC-7 disait
  « tel que tva4b-5 et tva4b-6 l'ont livré » pour des fiches non développées — « le prévoient (C-0-18) ». Reprise croisée
  nouvelle appliquée (`api-external.md:2972-2973` : partie paiement à tva4b-4, partie comptabilisation à tva4b-1) à
  l'AC-9 et à C-7-11. Contrôles : compteur `C-7-<k> — Entrée retenue` = 0 ; `:677`, `:697`, `:2678`, `:2861`, `:2972-2973`,
  `securite.tex:113`, `ecritures-comptables.tex:101`, `rapports-comptables.tex:535`/`:847` relus par `sed` ; ancres
  `C-0-11`, `C-0-13`, `C-0-17`, `C-0-18`, `C-1-13`, `C-3-13`, `C-4-10`, `C-4-11` et codes de l'AC-9 retrouvés dans les
  fiches sœurs. Axes non exercés : compilation et tests (interdits) ; gardes `textes_coherents.rs` et catalogues
  (non relus ici) ; § 10 de `docs/api-external.md` (table non relue) ; étiquettes `sec:` des chapitres (non relues).
  Splitting : aucun signal (un MEDIUM recyclé, sur un relevé). Statut laissé à `drafted` (MEDIUM remédié : une passe de
  plus requise). Rapport : `kesh-gate-logs/epic-tva/epic-84b/tva4b-7-validate-p3.md`.
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle A, lentille : la remédiation de la P3, commit `114663763`) :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW avant remédiation. MEDIUM : (M1) la commande de relevé des taux de l'AC-7,
  `grep -nE "[0-9]\.[0-9]+~?\\?%" …` entre guillemets doubles, devient pour `grep` le motif `\?` (point d'interrogation
  littéral) et **ne rend aucune ligne** sur les quatre chapitres (relancée : code de sortie 1), alors que la P3 la disait
  « rendue par la grep prescrite » — relevé muet à T4 ; **recyclé de la remédiation P2 (M3)**, non vu en P3 : motif
  récrit entre guillemets simples (`'[0-9]\.[0-9]+[~ ]?\\%'`), relancé, il rend les trois lignes citées
  (`ecritures-comptables.tex:101`, `rapports-comptables.tex:535`, `:847`) ; la commande du relevé hors chapitres est
  écrite (`grep -rnE … docs/manual/fr --include=*.tex`, rend en plus `carnet-d-adresses.tex:94`). LOW : (L1) citation de
  `carnet-d-adresses.tex:94` réduite à « 8.1\% » alors que la ligne porte « 2.6\%, 3.8\%, 8.1\% » — corrigée ; (L2) AC-9 :
  « contrôle seulement » pour `:2678` contredisait le filet ajouté en P3 — retiré ; (L3) « sa l. 313 » de tva4b-3 :
  la phrase est à sa l. 318 (AC-20) — ancre remplacée par « son AC-20 » ; (L4) reprise croisée appliquée : D-3 disait
  « Aucun `.tex` (C-3-12) », périmé (tva4b-3 AC-10 touche `securite.tex:107` et `:113`) — D-3 récrite ; reprise
  croisée « refus de forme des routes `…/settlement` en `400 VALIDATION_ERROR` » (C-1-17 de tva4b-1) ajoutée à la liste
  de l'AC-9 ; (L5) D-5 et D-6 attendent les conteneurs conformes à C-0-18, que l'AC-7 suppose. Vérifié sans défaut : site
  `rapports-comptables.tex:535` (lu) ; `:2678` (lu) ; repli de C-7-2 à l'AC-3 cohérent avec C-7-2 ; « le prévoient
  (C-0-18) » ; `:2972-2973` partagé tva4b-1 / tva4b-4 conforme à tva4b-1 l. 394-398. Valeurs grepées dans la fiche
  (`\\?%`, `sa l. 313`, `contrôle seulement`, « Aucun `.tex` ») : seule l'entrée P3 du Change Log les garde (relevé daté,
  non réécrit). Axes non exercés : compilation et tests (interdits) ; gardes `textes_coherents.rs`, catalogues i18n ;
  table du § 10 de `docs/api-external.md` ; étiquettes `sec:`. Splitting : aucun signal (un MEDIUM recyclé, sur une
  commande). Statut laissé à `drafted` (MEDIUM remédié : une passe de plus requise). Rapport :
  `kesh-gate-logs/epic-tva/epic-84b/tva4b-7-validate-p4.md`.
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle B, lentille : la remédiation de la P4, commit `dfa430cdb`) :
  0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW avant remédiation, tous de rédactions antérieures (aucun recyclage au-dessus de
  LOW). Contrôles exécutés : la commande de relevé des taux entre guillemets simples rend exactement trois lignes sur
  les quatre chapitres (`ecritures-comptables.tex:101`, `rapports-comptables.tex:535`, `:847`) et quatre sur
  `docs/manual/fr` (+ `carnet-d-adresses.tex:94`) ; aucune autre graphie du taux au point (`\,`, `~`, espace, sans
  barre oblique) dans les `.tex` ni les `.ftl` fr-CH ; ancres du manuel (`:521`, `:559`, `:597`, `:643`, `:679`, `:486`)
  et de `docs/api-external.md` (`:247`, `:330`, `:1121`, `:1348`, `:1676`, `:2639`, `:2678`, `:2861`, `:2972-2973`,
  `:3030`, `:3077`) relues ; C-1-17 de tva4b-1 (l. 832), C-0-17 et C-0-18 du registre, AC-20 de tva4b-3 (l. 312 et
  suivantes) retrouvés. LOW remédiés : (L1) AC-1 (c) disait « trois » entrées au fichier des issues à ouvrir, il en porte
  quatre depuis la trace de la P3 (« 8.1\% » du carnet d'adresses) — relevé daté recompté, avec l'ordre de recompter à T1 ;
  (L2) la trace « hors chapitres » de l'AC-7 ne disait pas qu'elle est déjà l'entrée 4 de ce fichier — ajouté ; (L3) AC-7
  nomme tva4b-1 et tva4b-3 pour les compteurs de `securite.tex:107` alors que tva4b-4 déclare n'ajouter aucune route et
  qu'une reprise croisée dit le contraire — formulation rendue indépendante (compte refait à la source). Aucun MEDIUM :
  statut passé à `ready-for-dev`. Splitting : aucun signal. Rapport : `kesh-gate-logs/epic-tva/epic-84b/tva4b-7-validate-p5.md`.
