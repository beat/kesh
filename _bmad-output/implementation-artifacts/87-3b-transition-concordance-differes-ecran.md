# Story 87-3b : Transition et concordance des comptes différés, l'écran

Status: drafted

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception de la TVA opposable). Fiche écrite le
2026-12-10 en mode non interactif, à partir de `epic/tva-7-recu` (tête `061a2389e`), **avant** que la fiche sœur 87-3a
(serveur) ne soit écrite : les formes de réponse de la route de transition et du bloc de concordance sont donc des
**interfaces attendues**, nommées à la section « Dépendances » et à recontrôler à la validation et à l'étape 0 (T0). Story
déjà découpée au kickoff : elle ne se découpe pas davantage (frontend seul). Choix et questions produit sous C-3b-k et
Q-3b-k, à reporter au registre par l'orchestrateur.*

## Story

En tant que **comptable d'une société qui change de mode de décompte (convenu ↔ reçu) en début d'année**,
je veux **voir, quand le mode de l'année change, la proposition d'écriture de transition de l'art. 106 OTVA — pièce par
pièce, créances et dettes ouvertes au 31 décembre —, la confirmer en un geste et suivre le lien vers l'écriture ; et voir à
l'écran de concordance si le solde des comptes différés correspond aux créances et dettes ouvertes**,
afin de **ne pas oublier la correction du changement de mode, de la contrôler avant de la passer, et de repérer un écart des
comptes différés avant de déposer le décompte**.

- Epic **87**, partie écran de la story **7.3** de la conception (§ 2.3, § 3.2, § 12 TVA-7). Serveur : fiche sœur
  `87-3a-transition-concordance-differes-serveur.md` (nom à relire à l'étape 0).
- **Issues** : commits `refs` seulement ; aucune issue fermée.
- **Aucune migration, aucune route neuve, aucun Rust** : cette story lit et écrit par les routes de 87-3a. Modules : écran
  des réglages (`features/vat-settings/`), dossier de fonctionnalité neuf `features/vat-transitions/`, écran du décompte et
  concordance (`features/vat-form/`), catalogues i18n, manuel FR, E2E : **quatre zones**, sous la borne de cinq modules ;
  aucune dérogation.

## Contexte

- **La transition est « toujours proposée, jamais passée seule »** (conception § 2.3, § 0 ; consignes de l'epic : Kesh
  propose, l'utilisateur confirme). Droit : art. 106 OTVA (`droit-tva.md` § 2) — du convenu au reçu, la période suivante
  fait l'inverse du reçu au convenu : créances ouvertes imposées, impôt préalable des dettes ouvertes déduit, et
  réciproquement ; en TDFN, art. 107 (Epic 86, point d'entrée laissé par 87-3a). Écriture **datée du 1er janvier** de la
  première année du nouveau mode, **une seule fois** par année et par sens (C-0-7) ; refus
  `409 VAT_TRANSITION_ALREADY_POSTED` ; audit `vat_transition.posted` (fichier d'epic, noms partagés).
- **Routes attendues (fichier d'epic)** : `GET /api/v1/vat-transitions/{year}` (corrections proposées) et
  `POST /api/v1/vat-transitions/{year}` (confirmation). Formes à recontrôler (D-1).
- **Ce qui existe à l'écran et se réemploie (DRY)** :
  - le **patron « aperçu puis confirmation »** : `lib/features/fiscal-years/RevaluationPanel.svelte` (réévaluation de fin
    d'exercice, 37-5) — aperçu lu sans effet, tableau par compte, refus de la passation affichés sous le tableau, bouton
    de passation désactivé tant qu'un refus est connu, lien vers les écritures passées ; client
    `fiscal-years.api.ts:64-77` (`previewRevaluation`, `postRevaluation`) ;
  - l'**écran des réglages** `features/vat-settings/VatSettingsScreen.svelte` (années `:448-486`, dialogue d'année et
    simulation `:243-247`) ;
  - l'**écran du décompte** `features/vat-form/VatFormScreen.svelte` : bloc d'une période `{:else if list && periodInfo …}`
    (`:547`), refus d'une période `vat-form-unavailable` (`:595-606`), section de concordance montée `:646` ;
  - la **concordance** `features/vat-form/VatConcordanceSection.svelte` (83-3b, 265 lignes) avec son client
    `vat-concordance.api.ts` et ses types `vat-concordance.types.ts` (`VatConcordance` : `period`, `status`, `form`,
    `ledger`, `difference`, `discrepancies`, `designatedAccountMismatches`) ; somme décimale `sumAmounts`
    (`vat-form-sum.ts`) ; lien d'écriture `EntryLink` (`lib/shared/navigation/`) ; formateur `formatReportAmount` ;
  - le droit d'écrire un décompte : `canWriteVatReturns` (`features/vat-returns/vat-returns-access.ts:10`, Administrateur
    et Comptable), à réemployer pour le geste de confirmation si 87-3a retient les mêmes rôles (D-1).
- **Deux avertissements d'Epic 81 touchent cette story** : `TRANSITION_ENTRIES_NOT_PROPOSED`
  (`vat_settings.rs:692`, libellé `vat-settings-warning-transition-entries-not-proposed`, `vat-settings-labels.ts:42` :
  « Kesh ne propose pas encore les écritures de transition du changement de méthode ou de mode »), affiché à la simulation
  d'un changement de mode : **faux dès que cette story est livrée pour le mode** ; et `CONSIDERATION_TOO_SHORT`
  (changement avant une période complète, art. 39 al. 3), non touché.
- **Le formulaire d'une année en reçu est aujourd'hui refusé** (`MotifFormulaireIndisponible::ConsiderationNotServed`,
  `vat_form.rs:337`, `:407`) ; 87-1a en propose la levée à 87-3a (Q-1a-1). Cette story ne dépend pas de la levée : le
  panneau de transition se monte **hors** de la branche « formulaire affiché » (AC-4), pour fonctionner même sur une
  période refusée (cas typique de la première période d'une année en reçu).
- **La concordance en reçu** (conception § 3.2) : « le solde des comptes différés rapproché des créances et dettes
  ouvertes » ; la section actuelle ne lit pas les comptes différés (manuel `rapports-comptables.tex:579`) ; ses lignes à
  rôle différé sont aujourd'hui rendues par le motif `deferred_role` (`vat-concordance.types.ts`, `ConcordanceReason`).

## Critères d'acceptation

### A. Le panneau de transition

1. **AC-1 — Dossier, client et types.** Dossier neuf `frontend/src/lib/features/vat-transitions/` (clés `vat-transitions-*`,
   règle de propriété) : `vat-transitions.api.ts` (`getVatTransition(year)`, `postVatTransition(year, body)`),
   `vat-transitions.types.ts` (miroir de la réponse de 87-3a, champs recopiés tels quels, listes fermées avec repli
   `string`), `vat-transitions-labels.ts` (sens, statuts, genre de pièce, refus), `VatTransitionPanel.svelte`. Les montants
   sont des **chaînes décimales**, jamais converties en `number` pour calculer.
2. **AC-2 — Lecture et états.** `VatTransitionPanel` (props `year`, `context: 'settings' | 'return'`)
   (`data-testid="vat-transition-panel"`) lit `GET /vat-transitions/{year}` à son montage et à chaque changement de `year`
   (jeton de la dernière requête : une réponse tardive d'une autre année est ignorée — test à deux requêtes en vol). États :
   *chargement* (`role="status"`) ; *erreur* (message d'erreur commun, **le reste de l'écran reste lisible**) ;
   `not_applicable` ; `proposed` ; `posted`.
   - `not_applicable` : dans les réglages (`context: 'settings'`), une phrase « Aucune transition à passer pour *année* :
     le mode ne change pas (ou l'année précédente n'est pas réglée). » ; dans le décompte (`context: 'return'`), **rien**
     (aucun bruit sur un décompte ordinaire).
   - `posted` : « La transition de *sens* au 1er janvier *année* est déjà passée. » avec le lien vers l'écriture
     (`EntryLink`, `entryId`) et la date ; **aucun bouton de confirmation** ; une phrase dit comment l'annuler (contre-passer
     l'écriture, ordinaire — C-0-7) avec le même lien.
   - `proposed` : voir AC-3.
3. **AC-3 — L'aperçu pièce par pièce.** En `proposed`, le panneau montre : le **sens** (« du convenu au reçu » / « du reçu au
   convenu », libellé de `direction`), la **date de l'écriture** (1er janvier de l'année, format suisse), une phrase d'aide
   (« Au changement de mode, la TVA des créances et des dettes ouvertes au 31 décembre se corrige : Kesh la reporte sur les
   comptes de TVA différée (ou l'en retire). L'écriture ci-dessous n'est passée que si vous la confirmez. »), puis un
   **tableau** : type de pièce (facture, avoir, facture fournisseur), numéro (lien vers la pièce), date, reste dû, code TVA,
   base, TVA corrigée ; **pied** : les totaux (TVA due, impôt préalable) **égaux** aux totaux de la réponse (somme décimale
   `sumAmounts` ; le test compare le pied calculé aux totaux de la réponse). **Aucune pagination** (le pied est la somme de
   toutes les lignes ; test de 1 500 lignes simulées, pied exact). Une liste vide (aucune créance ni dette ouverte) :
   « Aucune créance ni dette ouverte au 31 décembre : l'écriture ne porterait aucun montant » **et le bouton de
   confirmation n'est pas offert** (aucune écriture à vide). Le numéro de pièce et tout texte de serveur sont rendus comme
   **texte** (jamais en HTML ; test avec `<b>x</b>`).
4. **AC-4 — Où le panneau se monte : inventaire fermé.**
   | # | Site | Contexte | Résolution |
   |---|---|---|---|
   | 1 | `VatSettingsScreen.svelte`, sous le tableau des années : une ligne d'action *Voir la transition* sur chaque ligne d'année dont le mode **diffère** de celui de la ligne de l'année civile précédente (indication d'affichage ; le serveur reste juge, `not_applicable` est lisible) ; le clic ouvre le panneau de **cette** année sous le tableau | `settings` | monté, une balise |
   | 2 | `VatSettingsScreen.svelte`, **après l'enregistrement** d'une année dont le mode a changé par rapport à l'année précédente : le panneau s'ouvre de lui-même sur cette année, avec un message qui dit que la transition est à passer (le dialogue se ferme avant) | `settings` | monté (même balise, `year` posé par l'enregistrement) |
   | 3 | `VatFormScreen.svelte`, **première période de l'année** (`period === 1`, quel que soit le nombre de périodes) : panneau monté dans le bloc `{:else if list && periodInfo && year !== null && period !== null}` (`:547`), **avant** `{#if unavailable}` (`:595`), donc visible même quand le formulaire est refusé | `return` | monté, une balise |
   | 4 | autres périodes de l'année, autres écrans (rapports, journal, tableau de bord) | — | **angle mort assumé** : la transition est une opération du début d'année ; un rappel sur le tableau de bord est une question produit (Q-3b-2) |
   | 5 | API / clés API | — | hors périmètre : les routes sont celles de 87-3a, leur ouverture aux clés est décidée là |
   T0 relit `VatFormScreen.svelte` (la position de `{#if unavailable}` peut avoir bougé : Epics 84-6b, TVA-4b) et nomme la ligne exacte au Change Log.
5. **AC-5 — La confirmation.** Le bouton *Passer l'écriture de transition* (`data-testid="vat-transition-confirm"`) n'est offert
   qu'à ceux qui peuvent écrire (`canWriteVatReturns`, ou la règle de 87-3a si elle diffère — le serveur reste juge ; un
   rôle sans droit lit l'aperçu et voit la phrase « Seul un Comptable ou un Administrateur peut passer cette écriture. »).
   Il ouvre un **dialogue de confirmation** (composant `Dialog` du dépôt) qui rappelle le sens, la date, le nombre de pièces
   et les totaux, et dit que l'écriture est **définitive pour l'année** (elle ne se passe qu'une fois ; elle s'annule par
   contre-passation). Confirmé : `POST /vat-transitions/{year}` ; pendant l'appel, le bouton est inactif (pas de double
   envoi, test) ; succès → l'état passe à `posted` avec le lien vers l'écriture, notification de succès. **Le corps envoyé**
   est celui de 87-3a (D-1) : s'il porte une empreinte de l'aperçu (version ou hash des pièces), l'écran renvoie **celle de
   l'aperçu affiché** et, sur le refus de péremption que 87-3a définirait, **relit** l'aperçu et dit « Les créances ou
   dettes ont changé depuis l'aperçu : vérifiez-le de nouveau ».
6. **AC-6 — Les refus et le rejeu.** Le panneau traduit chaque refus par un texte et laisse le bouton disponible
   (sauf `posted`) :
   - `409 VAT_TRANSITION_ALREADY_POSTED` : **relit** l'état, passe à `posted`, dit « Cette transition vient d'être passée »
     avec le lien vers l'écriture (`details.entryId` si 87-3a le porte) — test : aperçu `proposed`, confirmation rendant
     409, état final `posted` sans bouton ;
   - les refus des gels et verrous existants — `409 VAT_PERIOD_FILED` (le 1er janvier tombe dans une période déposée :
     la réouvrir d'abord, lien vers l'écran du décompte), verrou de période, exercice clos, `ACCOUNT_FROZEN`
     (compte différé ou de TVA gelé), `VAT_DEFERRED_ACCOUNT_MISSING` / `…_AMBIGUOUS` (87-1a) — s'affichent par le message
     d'erreur commun du serveur, **suivis** du lien utile : plan comptable (`/accounts`) pour les refus de compte différé,
     *Paramètres → TVA* (`/settings/vat`, Administrateur) pour les refus de compte différé, écran du décompte pour la
     période déposée ; **un refus inconnu** s'affiche par le message du serveur, sans planter ;
   - une erreur réseau ou `500` : message d'erreur, aucun changement d'état (l'issue est **inconnue** : le panneau
     relit l'aperçu avant de laisser rejouer, pour ne pas passer deux fois ; patron des issues inconnues de la fiche de
     facture, `invoice-create-unknown-outcome`). Test : un POST en échec réseau, puis la relecture rend `posted` → pas de
     second POST.
7. **AC-7 — Le texte d'avertissement des réglages.** Si 87-3a restreint `TRANSITION_ENTRIES_NOT_PROPOSED` aux seuls
   changements qu'elle ne sert pas (méthode, art. 107), le **texte** du libellé
   (`vat-settings-warning-transition-entries-not-proposed`, quatre locales) cesse de citer le mode : « Kesh ne propose pas
   encore les écritures de transition du changement de méthode. » ; sinon, le libellé reste et le désaccord se signale au
   Change Log et à l'orchestrateur (D-2, Q-3b-1). Le test G28 (`textes_coherents.rs`) lit ce fichier : la forme du
   tableau ne change pas (une entrée par ligne, clé littérale).

### B. L'écart des comptes différés à la concordance

8. **AC-8 — Le bloc « Comptes différés » de la concordance.** Composant neuf `VatDeferredConcordance.svelte` dans
   `features/vat-form/` (clés `vat-form-concordance-deferred-*`, règle du dossier), monté dans `VatConcordanceSection.svelte`
   par **un import et une balise**, à la suite du résumé, et rendu **seulement si la réponse de la concordance porte le bloc
   des comptes différés** (interface de 87-3a, D-1 : un champ `deferred` de `VatConcordance`, absent pour une année en
   convenu). Il montre, pour chaque côté (TVA due sur créances ouvertes ; impôt préalable sur dettes ouvertes) : le **solde
   des comptes différés** (grand livre), le **total attendu des pièces ouvertes** (calculé par le serveur), la **différence**
   (celle de la réponse, jamais recalculée ; signe affiché tel quel), et une phrase de statut (concorde / écart à examiner).
   Les comptes lus se listent par `AccountLink`. Sous le résumé, la **liste des pièces en écart** (si la réponse la porte) :
   type, numéro (lien), date, reste dû, TVA différée attendue, TVA différée trouvée, écart ; pied = somme des écarts (égale à
   la différence ; somme décimale) ; une pièce inconnue ou un genre inconnu s'affiche par son code brut sans planter. Aucune
   pagination (même parti que 83-3b, C-3b-7), texte rendu comme texte.
9. **AC-9 — Rien de recopié.** L'écran ne calcule **ni** le solde attendu **ni** l'écart : tout vient de la réponse. Les
   lignes à rôle différé de la liste des écarts existante (motif `deferred_role`) gardent le rendu de 83-3b, **sauf** si
   87-3a les retire ou les renomme (D-1) : T0 aligne les libellés et le dit au Change Log. Une réponse **sans** le bloc pour
   une année en reçu (serveur plus ancien) n'affiche rien et ne plante pas (test).
10. **AC-10 — Le lien avec la transition.** Quand l'écart des comptes différés d'une période de la première année d'un
    nouveau mode est non nul **et** que la transition de l'année n'est pas passée (la réponse de 87-3a le dit, ou la lecture
    de `getVatTransition(year)` par `VatDeferredConcordance`, une seule), le bloc ajoute : « Cet écart peut venir de la
    transition du changement de mode, qui n'est pas passée » avec un lien vers le panneau de transition de l'année (ancre
    de l'écran du décompte, période 1). Aucun lien sinon. Test : écart + transition `proposed` → phrase et lien ;
    écart + `posted` → ni l'un ni l'autre.

### C. i18n, manuel, captures, tests

11. **AC-11 — i18n quatre locales.** Clés neuves en fr-CH, de-CH, it-CH et en-CH (`crates/kesh-i18n/locales/*/messages.ftl`) :
    familles `vat-transitions-*` et `vat-form-concordance-deferred-*`, blocs propres à la story ; repli français à l'appel ;
    pluriels par la règle i18n du dépôt (nombre de pièces) ; libellé de l'AC-7 modifié dans les quatre. `sitesTotal` de
    `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la garde après la fusion (valeur à l'écriture : 5173),
    jamais additionné ; lint de propriété vert (`npm run lint-i18n-ownership`).
12. **AC-12 — Manuel FR** (`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, **`.tex` seulement**, aucun PDF) :
    (a) sous le sous-chapitre des contre-prestations reçues posé par 87-1b (étiquettes `sec:recu-*`), un
    `\subsubsection{Changer de mode de décompte}\label{sec:recu-transition}` : ce que fait la transition (art. 106 OTVA), où
    la voir (réglages et première période), l'aperçu pièce par pièce, la confirmation, l'écriture du 1er janvier, qu'elle ne
    se passe qu'une fois, comment l'annuler, les refus (période déposée, comptes différés) et leur remède ; (b) le paragraphe
    « Ce que la concordance ne lit pas » (`:579` : « Ni les comptes de TVA différée … ») est **réécrit** : en reçu, un bloc
    rapproche le solde des comptes différés des créances et dettes ouvertes ; (c) `\paragraph{…}` du bloc des comptes
    différés avec sa capture ; (d) renvoi depuis `\subsection{Paramètres TVA}` (`:494`). T0 relit 87-1b pour ne pas
    dupliquer son sous-chapitre.
13. **AC-13 — Captures d'écran** (thème clair seulement, base de démonstration, hors du dépôt, `kesh-gate-logs/`) : panneau
    `proposed` aux réglages ; panneau à la première période, formulaire affiché et formulaire refusé ; dialogue de
    confirmation ; état `posted` ; `not_applicable` aux réglages ; refus `VAT_PERIOD_FILED` ; bloc des comptes différés de la
    concordance (concorde, écart, écart avec la phrase de transition).
14. **AC-14 — `docs/api-external.md`** : aucun changement de contrat de cette story (écran seul) ; les routes de transition
    et le bloc de concordance sont documentés par 87-3a. T0 le contrôle.
15. **AC-15 — Multi-société, RBAC, audit.** Lectures scopées à la société par les routes de 87-3a ; l'aperçu se lit par
    tout rôle qui lit le décompte ; la confirmation n'est offerte qu'aux rôles qui écrivent ; **l'audit de l'écriture est
    celui de 87-3a** (`vat_transition.posted`), l'écran n'en écrit aucun. Test E2E d'isolation : la transition d'une société B
    n'apparaît pas pour la société A.

## Tâches

- **T0 — Étape 0 (recontrôle des interfaces, avant toute ligne).** Lire sur la branche d'intégration : la fiche et le code
  de **87-3a** (forme exacte de `GET` et `POST /vat-transitions/{year}` : `direction`, `status`, `corrections[]`,
  `totals`, `entryId`, empreinte éventuelle ; rôles ; codes de refus ; bloc `deferred` de la concordance et sa place ;
  sort du motif `deferred_role` ; restriction de `TRANSITION_ENTRIES_NOT_PROPOSED` ; levée de `ConsiderationNotServed`) ;
  **87-1b** (même `VatSettingsScreen.svelte`, sous-chapitre du manuel) ; **87-1a** (`deferredAccounts`, refus) ; l'Epic 84
  (`VatFormScreen.svelte` et gels : `VAT_PERIOD_FILED`) ; l'Epic TVA-4b (`tva4b-5` retouche `VatFilingPanel`, `VatAnnualReconciliation`
  : aucun fichier commun attendu hors `VatFormScreen`). Écrire au Change Log chaque écart et sa conséquence.
- **T1 — Tests d'abord** (rouges sans le code) : états du panneau, aperçu, pied, confirmation, refus, rejeu, bloc de
  concordance, sites.
- **T2 — Dossier `vat-transitions/`** (client, types, libellés) et `VatTransitionPanel.svelte`.
- **T3 — Montage aux trois sites de l'AC-4** (réglages ligne et après enregistrement ; décompte période 1).
- **T4 — `VatDeferredConcordance.svelte`** et son montage dans `VatConcordanceSection.svelte`.
- **T5 — Libellé de l'AC-7**, i18n quatre locales, `sitesTotal` recompté.
- **T6 — Manuel FR** (`.tex`), captures.
- **T7 — Gates** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; fmt et clippy du
  workspace en pré-vol (le test G28 `textes_coherents.rs` lit `vat-settings-labels.ts` : `cargo nextest run -E
  'binary(textes_coherents)'` ciblé quand le libellé de l'AC-7 change) ; **E2E complet au dernier commit de code**.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

- `VatTransitionPanel.test.ts` : (a) `proposed` → tableau, pied = totaux de la réponse, bouton offert ; (b) `proposed`
  sans pièce → phrase « aucune créance », **pas de bouton** ; (c) `posted` → lien d'écriture, aucun bouton ; (d)
  `not_applicable` → phrase en `settings`, **rien** en `return` ; (e) deux requêtes en vol (années différentes), la
  première résolue après la seconde, l'état montre la seconde ; (f) confirmation : dialogue puis `POST`, bouton inactif
  pendant l'appel (un seul POST), état `posted` ; (g) 409 `VAT_TRANSITION_ALREADY_POSTED` → relecture, `posted` ; (h)
  refus de période déposée → message + lien vers le décompte, bouton disponible ; (i) échec réseau → relecture avant tout
  second POST ; (j) rôle sans droit (Consultant/lecteur) → aperçu lisible, bouton absent, phrase d'explication ; (k)
  1 500 lignes, pied exact ; (l) numéro `<b>x</b>` rendu littéralement ; (m) lecture en erreur : message, reste de l'écran
  intact.
- `VatSettingsScreen.test.ts` (étendu) : action *Voir la transition* présente sur une ligne dont le mode diffère de l'année
  précédente, absente sinon ; ouverture du panneau de l'année ; après enregistrement d'un mode changé, le panneau s'ouvre ;
  non-régression du reste de l'écran.
- `VatFormScreen.test.ts` (étendu) : période 1 → panneau monté, **période 2 → pas de panneau** ; période 1 **refusée**
  (`consideration_not_served`) → panneau monté malgré le refus ; formulaire en erreur → panneau monté.
- `VatDeferredConcordance.test.ts` : (a) bloc absent pour une réponse sans `deferred` ; (b) concorde ; (c) écart, pied =
  différence ; (d) écart avec transition `proposed` → phrase et lien, avec `posted` → rien ; (e) genre inconnu → code brut ;
  (f) 1 500 lignes ; (g) texte non HTML ; (h) une réponse tardive d'une autre période est ignorée (héritée de la section).
- Libellé de l'AC-7 : test des quatre catalogues ; test G28 Rust vert (forme du tableau).
- E2E `frontend/tests/e2e/vat-transition.spec.ts` (neuf, données créées par l'API dans la spec) : année Y−1 en convenu, Y en
  reçu, une facture validée datée de Y−1 et ouverte ; aux réglages : panneau `proposed` → confirmer → lien vers
  l'écriture du 1er janvier ; rechargement → `posted` ; la même transition rejouée par l'API → 409 ; concordance de la
  période 1 → bloc des comptes différés sans écart ; isolation de société (AC-15).

## Mutations prescrites (chacune rougit au moins un test nommé, relevée au Change Log)

1. Le panneau offre la confirmation en `posted` → test (c) rouge.
2. Le panneau se monte à toute période (condition `period === 1` retirée) → test de `VatFormScreen` rouge.
3. Le panneau se monte dans la seule branche « formulaire affiché » → test « période 1 refusée » rouge.
4. Le bouton reste actif pendant l'appel → test (f) rouge.
5. Le 409 `ALREADY_POSTED` n'est pas relu → test (g) rouge.
6. L'échec réseau autorise un second POST sans relecture → test (i) rouge.
7. Le pied est un flottant (`Number`) au lieu de la somme décimale → test (k) rouge.
8. Le bloc de concordance recalcule l'écart au lieu de lire la réponse → test (c) rouge sur une réponse dont l'écart n'est
   pas la différence naïve.
9. Le bloc s'affiche sans `deferred` → test (a) rouge.

## Dev Notes

### Ce qui existe et se réemploie (DRY)

- Aperçu puis confirmation : `RevaluationPanel.svelte` (jeton de lecture, refus sous le tableau, bouton conditionné) ;
  `fiscal-years.api.ts:64-77`. Ne pas copier le composant : en tirer, à T0, ce qui se partage (jeton de lecture, rendu
  d'un refus) s'il s'extrait sans toucher à 37-5 ; sinon, le patron seul.
- Somme décimale : `sumAmounts` (`vat-form-sum.ts`). Montants : `formatReportAmount`. Date : `formatSwissDate`
  (`lib/shared/utils/swiss-date`). Lien d'écriture : `EntryLink`. Lien de compte : `AccountLink`.
- Droit d'écrire : `canWriteVatReturns` (`vat-returns-access.ts:10`).
- Erreurs : `isApiError`, `errorMessageOf`.

### Pièges

- Le panneau de la première période doit se monter **avant** `{#if unavailable}` : un décompte d'une année en reçu est
  aujourd'hui refusé (`ConsiderationNotServed`) et la transition y est justement attendue.
- « Première période » = `period === 1`, **quelle que soit la périodicité** (mensuelle, trimestrielle, semestrielle,
  annuelle) : ne jamais écrire 1 comme janvier.
- La ligne d'action des réglages compare le mode de l'année à celui de l'année civile précédente : **indication
  d'affichage seulement** ; l'écran ne décide pas si une transition est due (le serveur répond `not_applicable`).
- Une écriture passée une fois ne se repropose plus : après `posted`, l'aperçu ne montre plus de bouton même si le mode
  est ensuite changé de nouveau (87-3a dit alors `not_applicable` ou un autre sens).
- Aucun nom de code TVA en dur : le code d'une ligne de l'aperçu vient de la réponse (genre, chiffre, juridiction).

### Sécurité, RBAC, multi-société

Aucune route neuve ; toute lecture et écriture passe par les routes de 87-3a, scopées à la société. Aucun `@html`. Le
bouton de confirmation est une commodité d'écran : le serveur refuse tout rôle sans droit.

### Pas de dérogation à la règle de splitting

Zones : réglages, décompte/concordance, dossier neuf, manuel : quatre ; composants petits montés par une balise.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — 87-3a (sœur, pas encore écrite à la rédaction de cette fiche)** : (a) `GET /api/v1/vat-transitions/{year}` :
  `{ year, direction (agreed_to_received | received_to_agreed | repli string), status (not_applicable | proposed |
  posted), entryDate, entryId?, corrections[] { documentKind, documentId, number, date, openAmount, vatCode (genre,
  chiffre, juridiction), base, tax }, totals { taxDue, inputTax } }` — **noms à confirmer** ; (b) `POST
  /api/v1/vat-transitions/{year}` : corps (confirmation, éventuelle empreinte de l'aperçu), succès `{ entryId }`, refus
  `409 VAT_TRANSITION_ALREADY_POSTED` (avec `details.entryId`), refus de péremption si une empreinte existe ; (c) rôles du
  POST (attendus : Administrateur et Comptable, comme `canWriteVatReturns`) ; (d) bloc `deferred` de
  `GET …/concordance` : par côté, solde des comptes différés, total attendu des pièces ouvertes, différence, comptes lus,
  liste des pièces en écart, et un indicateur « transition de l'année passée » (ou la lecture seule de la route de
  transition suffit, AC-10) ; (e) sort du motif `deferred_role` de la liste des écarts existante ; (f) restriction (ou non)
  de `TRANSITION_ENTRIES_NOT_PROPOSED` (AC-7) ; (g) **levée de `ConsiderationNotServed`** (Q-1a-1, proposée à 87-3a) — sans
  elle l'écran du décompte d'une année en reçu reste refusé, le panneau se montre quand même (AC-4, site 3) mais le bloc
  de concordance de l'AC-8 n'est pas atteignable depuis l'écran du décompte (l'API le sert) ; (h) point d'entrée nommé de
  l'art. 107 OTVA pour l'Epic 86 (aucun écran ici).
- **D-2 — 87-1b (sœur)** : même `VatSettingsScreen.svelte` (balises distinctes sous le tableau des années ; zone
  « transition » à cette story, zone « comptes différés » à 87-1b) ; sous-chapitre du manuel `sec:recu-tva` posé par
  87-1b, auquel cette story ajoute `sec:recu-transition` ; libellé d'avertissement (AC-7).
- **D-3 — 87-1a** : refus `VAT_DEFERRED_ACCOUNT_MISSING` / `…_AMBIGUOUS` (`details.accountRole`, `details.accountIds`) que la
  confirmation peut rendre ; mode lu à la date de la pièce (C-0-6) : les lignes de la transition sont des lignes
  `tax_deferred` datées d'une année en convenu (admises, AC-2 de 87-1a).
- **D-4 — Epic 84** : `VatFormScreen.svelte` (état de la branche `list && periodInfo`), gel `409 VAT_PERIOD_FILED` rendu par la
  confirmation (le 1er janvier dans une période déposée).
- **D-5 — Epic 83** : `VatConcordanceSection.svelte`, `vat-concordance.types.ts`, `VatConcordance` (extension par le champ
  `deferred`) ; clé de propriété `vat-form-concordance-*`.
- **D-6 — Epic 85, Epic TVA-4b** : aucun fichier commun attendu ; TVA-4b retouche `VatFilingPanel` et
  `VatAnnualReconciliation`, non touchés ici.
- **D-7 — Epic 86 (TDFN)** : l'art. 107 OTVA et les transitions de méthode ne sont pas servis ici ; le libellé de l'AC-7 le
  dit.

## Notes de version

- **Changement de mode de décompte** : aux réglages de TVA et à la première période de l'année, Kesh **propose** l'écriture
  de transition (art. 106 OTVA) sur les créances et dettes ouvertes au 31 décembre, pièce par pièce ; vous la confirmez, elle
  se passe au 1er janvier, **une seule fois**. Rien ne se passe sans votre confirmation.
- **Concordance en reçu** : un bloc rapproche le solde des comptes de TVA différée des créances et dettes ouvertes.
- (⚠️ les écritures de validation et de règlement des années en reçu — changement de contrat de l'epic — sont portées par
  87-1a, 87-2a et 87-2b ; la route de transition par 87-3a.)

## Choix autonomes et questions produit

### Choix

- **C-3b-1** — La transition se montre à **deux endroits** (réglages, première période du décompte), par **un seul
  composant** ; elle ne se montre pas ailleurs.
- **C-3b-2** — Le panneau de la première période est monté **hors** de la branche « formulaire affiché », parce que le
  formulaire d'une année en reçu est refusé tant que `ConsiderationNotServed` n'est pas levé.
- **C-3b-3** — Aucune confirmation sans pièce ouverte (une écriture à vide ne s'offre pas).
- **C-3b-4** — Une issue **inconnue** de la confirmation (réseau, 500) relit l'état avant tout rejeu : la transition ne se
  passe pas deux fois par un double clic ou un rejeu.
- **C-3b-5** — Le bloc des comptes différés de la concordance ne calcule rien : solde, attendu et écart viennent de la
  réponse (patron de 83-3b, la différence n'est jamais recalculée).
- **C-3b-6** — Pas de pagination de l'aperçu ni de la liste d'écarts (le pied est la somme de toutes les lignes ; même
  parti que 83-3b C-3b-7).
- **C-3b-7** — Dossier neuf `features/vat-transitions/` plutôt que `features/vat-settings/` : la transition sert aussi
  l'écran du décompte ; clés `vat-transitions-*`.
- **C-3b-8** — E2E `vat-transition.spec.ts`, données par l'API.

### Questions produit

- **Q-3b-1** — L'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` à la simulation d'un changement de mode : proposé qu'il ne
  vise plus que la méthode (87-3a, côté serveur) et que le texte suive (AC-7) ; à confirmer par l'orchestrateur dans la
  fiche 87-3a.
- **Q-3b-2** — Un rappel « transition à passer » au tableau de bord ou sur l'écran de saisie de janvier ? Proposé : non
  (périmètre) ; à relever à la rétrospective si l'usage montre des oublis.
- **Q-3b-3** — Annuler une transition passée : proposé par contre-passation ordinaire (lien vers l'écriture) ; un geste
  « annuler » dédié, qui remettrait la proposition, serait une story suivante (rouvrirait `VAT_TRANSITION_ALREADY_POSTED`).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), interfaces de 87-3a attendues (non encore écrite).
