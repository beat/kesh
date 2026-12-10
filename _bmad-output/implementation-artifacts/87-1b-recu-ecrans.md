# Story 87-1b : Reçu, les écrans

Status: drafted

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception de la TVA opposable). Fiche écrite le
2026-12-10 en mode non interactif, à partir de `epic/tva-7-recu` (tête `061a2389e`). Les attentes envers les fiches sœurs
(87-1a, 87-3b) et envers les Epics 83, 84, 85, 86 et TVA-4b sont à la section « Dépendances » et se recontrôlent à
l'étape 0 (T0). Story déjà découpée au kickoff : elle ne se découpe pas davantage (frontend seul). Les choix sont sous « Choix autonomes et questions produit » (C-1b-k, Q-1b-k), à reporter au registre
par l'orchestrateur.*

## Story

En tant qu'**assujetti qui règle sa TVA selon les contre-prestations reçues**,
je veux **voir, aux réglages de TVA, sur quels comptes différés Kesh écrira (et être averti avant la première validation
s'il en manque ou s'il y en a plusieurs), et lire sur chaque facture, avoir ou facture fournisseur d'une année en reçu que
la TVA est due au paiement, avec le refus de validation qui dit quoi faire**,
afin de **ne découvrir ni un compte absent ni une écriture « différée » inattendue au moment de valider, et de comprendre
d'un coup d'œil pourquoi le décompte ne compte pas encore cette pièce**.

- Epic **87**, partie écran de la story **7.1** de la conception (§ 1.5, § 12 TVA-7). Serveur : fiche sœur
  `87-1a-recu-validation-differee-serveur.md` (nom attendu ; à relire à l'étape 0).
- **Issues** : commits `refs` seulement ; aucune issue fermée par cette story.
- **Aucune migration, aucune route neuve, aucune action d'audit, aucun Rust** (lecture seule) : 87-1a expose déjà
  `deferredAccounts` sur `GET /api/v1/vat-settings` (87-1a, AC-11) ; cette story le lit.
- Modules touchés : `frontend/src/lib/features/vat-settings/` (écran des réglages, composants neufs), les pages de facture,
  d'avoir et de facture fournisseur et leurs formulaires (un import et une balise chacun), catalogues i18n, manuel FR,
  E2E. **Quatre zones** (réglages, factures client et avoirs, factures fournisseur, manuel) : sous la borne de cinq
  modules ; aucune dérogation.

## Contexte

- **L'écran des réglages existe (Epic 81, 81-3)** : `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte`
  (664 lignes), monté par `routes/(app)/settings/vat/+page.svelte` ; il liste les années (`:448-486`), ouvre un dialogue
  d'année où le mode se choisit (`yConsideration`, `:98`, `:577-584`), montre la date d'autorisation seulement en reçu
  (`showsAuthorization`, `:587`) et rend les avertissements de la **simulation** (`dryRun`, `:243-247`, groupés par
  nature, `:619-625`). `GET /api/v1/vat-settings` (tous rôles) rend `registrations`, `years[]`, `rules`
  (`crates/kesh-api/src/routes/vat_settings.rs:141-145`) ; `GET /api/v1/vat-settings/status?date=` rend le statut à une
  date, réglage de l'année compris (`:150-157`) — client `getVatStatus` (`vat-settings.api.ts:34`).
- **L'avertissement « reçu sans date d'autorisation » existe déjà** : `RECEIVED_NOT_AUTHORIZED`
  (`crates/kesh-core/src/accounting/vat_settings.rs:1083`, libellé `vat-settings-warning-received-not-authorized`,
  `vat-settings-labels.ts:46`, catalogue fr-CH `messages.ftl:5395`). **Il n'est pas refait** (AC-4 : test de non-régression
  seulement). L'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` (`vat_settings.rs:692`) relève de 87-3a et 87-3b.
- **Les rôles différés existent (Epic 81)** : `VatPayableDeferred`, `VatRecoverableDeferred`, non singletons
  (`crates/kesh-db/src/entities/account.rs:111-118`, `:137`, `:204-205`). Un compte ne porte pas de juridiction (seul le
  code TVA en porte une, `vat_code.rs:47`) : « de juridiction suisse » de C-0-3 se lit donc comme « rôle sans variante
  étrangère » (les rôles étrangers sont `ForeignVat*`, rôles distincts). Le choix du compte est **celui du serveur**
  (87-1a, règle C-0-3) ; l'écran n'en recopie pas la règle (DRY).
- **Le symétrique de la lecture d'un statut à la date d'une pièce existe** : `getVatStatus(date)` est employé par le
  formulaire d'écriture (`lib/features/journal-entries/vat-entry.svelte.ts:60`, séquence par date, réponse périmée
  ignorée) et par la fiche d'écriture (`routes/(app)/journal-entries/[id]/+page.svelte:454`). La mention des pièces le
  réemploie (une lecture par date, séquence de requête) au lieu d'ajouter une route.
- **Ce que l'Epic 85 prévoit pour une année en reçu** : jusqu'à 87-1a, une pièce d'une année en reçu s'écrit sans code et
  la réponse porte `VAT_DOCUMENT_NOT_CODED` avec `details.reason = "received"` (fiche 85-4a, AC-8 ; 85-7a, AC-10) ;
  l'écran 85-4b / 85-7b le montre (« le décompte ne la comptera pas avant l'epic concerné »). 87-1a retire ce cas : cette
  story retire aussi **le texte** de la variante `received` (AC-6).
- **Le PDF émis ne porte pas la mention** (AC-5) : le mode de décompte est un choix de comptabilité interne, que la
  facture n'a pas à dire — l'art. 26 LTVA fixe les mentions de la facture (`droit-tva.md` § 1.2 : seules ces mentions sont
  « dues », avec le taux légal) et l'art. 39 LTVA (`droit-tva.md` § 2) règle le décompte, pas la pièce ; la conception
  (§ 1.5, § 1.6) n'en demande aucune sur le document. Le PDF est en outre **figé** à l'émission (Epic 85-6) : y inscrire
  un mode qui peut changer d'année en année l'ancrerait à tort. La mention vit donc à l'écran seulement.
- **Le décompte en reçu est aujourd'hui refusé par le formulaire** : `MotifFormulaireIndisponible::ConsiderationNotServed`
  (`crates/kesh-core/src/accounting/vat_form.rs:337`, `:407`) ; le texte affiché dit « pas encore pris en charge »
  (`errors.rs:2773`). Ce n'est pas l'affaire de cette story, mais la mention de ses pièces ne doit pas promettre un
  décompte que l'écran refuse encore : voir D-6 (Dépendances).

## Critères d'acceptation

### A. Les comptes différés, aux réglages

1. **AC-1 — Le bloc « Comptes différés ».** Un composant neuf `VatDeferredAccounts.svelte`
   (`data-testid="vat-deferred-accounts"`), dans `lib/features/vat-settings/`, monté dans `VatSettingsScreen.svelte` **par
   un import et une balise**, sous le tableau des années, **seulement si au moins une année réglée est en reçu**
   (`years.some(y => y.consideration === 'received')`). Il montre, pour chacun des deux rôles, le libellé du rôle (clés
   `account-role-vat-payable-deferred` et `account-role-vat-recoverable-deferred` s'ils existent au catalogue des comptes —
   `accountRoleKey`, `accounts.types.ts:55` ; sinon clés `vat-settings-deferred-role-*`, T0 tranche) et l'état du compte
   retenu (AC-2). Il lit `deferredAccounts` de la réponse de `GET /api/v1/vat-settings` ; **aucune règle de choix n'est
   recopiée à l'écran** (ni filtre sur `role`, `active`, `postable`) : l'état (`ok`, `missing`, `ambiguous`) est celui du
   serveur.
2. **AC-1 bis — La lecture de 87-1a (AC-11 de 87-1a) et la résolution des numéros.** Forme de 87-1a :
   `deferredAccounts: { payable: { status: 'ok'|'missing'|'ambiguous', accountIds: number[] }, recoverable: { … } }`,
   pour la société de l'utilisateur, **quel que soit le réglage des années** (c'est à cet écran de décider quand
   l'afficher). La réponse ne porte que des **identifiants** : les numéros et noms se résolvent par la liste des comptes
   existante (`fetchAccounts(true)`, `lib/features/accounts/accounts.api.ts:11`, archivés compris), lue **seulement** si
   un état est `ok` ou `ambiguous` ; un identifiant introuvable ou une lecture en échec → la ligne s'affiche sans numéro
   (« compte n° ? ») sans planter (même parti que 83-3b, AC-5). Le type `DeferredAccountsState` s'ajoute à
   `vat-settings.types.ts`. T0 relit le champ au code de 87-1a ; tout écart de nom ou de forme se dit au Change Log.
3. **AC-2 — Trois états par rôle, dits en texte (jamais par la couleur seule).**
   - **un seul compte** (`status === 'ok'`) : « TVA due sur créances ouvertes : *n° nom* » avec un lien vers le compte
     (`AccountLink`, `lib/features/reports/`, même patron que les liens de compte de 83-3b) ;
   - **aucun** (`status === 'missing'`) : avertissement (`role="status"`, pas `alert` : rien ne bloque) « Aucun compte actif
     imputable ne porte le rôle … : la validation d'une pièce de l'année sera refusée (`VAT_DEFERRED_ACCOUNT_MISSING`).
     Posez ce rôle sur un compte du plan comptable. » avec le lien vers le plan comptable (`/accounts`) ;
   - **plusieurs** (`status === 'ambiguous'`) : avertissement « Plusieurs comptes portent le rôle … (liste : *n° nom*, …) : Kesh ne
     sait pas lequel utiliser, la validation sera refusée (`VAT_DEFERRED_ACCOUNT_AMBIGUOUS`). Gardez un seul compte actif
     imputable avec ce rôle. » avec la liste (`accountIds` résolus, liens) et le lien vers le plan comptable.
   Les deux rôles se jugent **indépendamment** (une facture client n'exige que le rôle de TVA due, une facture
   fournisseur que celui de l'impôt préalable) : un seul état d'avertissement n'éteint pas l'autre. Aucun refus
   d'enregistrer le réglage d'année : **signaler, jamais bloquer** (le refus vient de la validation, certitude).
4. **AC-3 — Avant l'enregistrement, dans le dialogue d'année.** Quand `yConsideration === 'received'` dans le dialogue
   (`VatSettingsScreen.svelte:577-584`), le même composant s'affiche **sous le sélecteur de mode** en variante compacte
   (`compact`), pour que l'Administrateur voie l'état **avant** d'enregistrer la première année en reçu (où le bloc de
   l'AC-1 n'existe pas encore). Un seul composant, deux emplacements (DRY). La variante compacte n'affiche que les
   états avertissants (un compte retenu sans histoire n'ajoute pas de bruit au dialogue) et la ligne « un compte par
   rôle suffit ».
5. **AC-4 — La date d'autorisation de l'AFC : rien de neuf.** L'avertissement `RECEIVED_NOT_AUTHORIZED` reste celui de la
   simulation (inchangé) ; cette story n'ajoute ni second avertissement ni badge au tableau. **Test de non-régression** :
   une simulation en reçu sans date rend toujours la ligne `data-code="RECEIVED_NOT_AUTHORIZED"` ; avec une date, aucune
   (cas déjà couvert à `VatSettingsScreen.test.ts`, T0 le localise et n'en recopie pas). Écrit au Change Log : « vérifié,
   déjà fait par l'Epic 81 ».
6. **AC-4 bis — Lecture seule et rôles.** Le bloc se montre à tout rôle qui voit l'écran (la page est réservée à
   l'Administrateur ; `GET /vat-settings` l'est à tous). Les liens vers le plan comptable pour un rôle sans droit de
   modification de compte restent des liens (la page des comptes s'ouvre en lecture) : aucun geste d'écriture dans
   cette story.

### B. La mention sur les pièces

7. **AC-5 — Le composant de mention.** `VatReceivedNotice.svelte` (`data-testid="vat-received-notice"`), dans
   `lib/features/vat-settings/` (clés `vat-settings-received-notice-*`, règle de propriété de la lint i18n), props `date:
   string | null` (date de la pièce, `AAAA-MM-JJ`). Il lit `getVatStatus(date)` **une fois par date** (séquence de
   requête : une réponse tardive d'une date abandonnée est ignorée ; patron de `VatEntry.loadStatus`,
   `vat-entry.svelte.ts:55-72`, **réemployé**, non recopié : si sa forme est trop liée au formulaire d'écriture, T0 en tire
   une petite fonction commune et le dit). Il affiche **seulement si** `status.subject === true` **et**
   `status.setting?.consideration === 'received'` : « TVA due au paiement (contre-prestations reçues) » et une ligne
   d'aide « La TVA de cette pièce sera comptée au décompte quand elle sera payée, non à sa date. » Aucun affichage
   (ni erreur ni vide) pour : date nulle ou invalide, société non assujettie à la date (`subject === false`), année en
   convenu, **échec de la lecture** (la mention est une aide : rien à signaler, rien qui bloque la pièce — test). Aucune
   couleur seule : texte et icône à `aria-hidden`.
8. **AC-6 — Les sites de montage : inventaire fermé.** Chaque site monte `<VatReceivedNotice date={…} />` par **un import
   et une balise**, près de la date de la pièce :
   | # | Site | Date lue | Résolution |
   |---|---|---|---|
   | 1 | `routes/(app)/invoices/[id]/+page.svelte` (fiche d'une facture, brouillon et validée) | date de la facture | monté |
   | 2 | `lib/components/invoices/InvoiceForm.svelte` (création et modification, champ `invoice-date`, `:1048`) | valeur courante du champ | monté, relit à chaque changement de date |
   | 3 | `routes/(app)/credit-notes/[id]/+page.svelte` (fiche d'un avoir, date `credit-note-date`, `:163`) | date de l'avoir | monté |
   | 4 | dialogue de confirmation de création d'un avoir de `invoices/[id]/+page.svelte` (`confirmCreateCreditNote`, `:145-157`, avoir daté du jour) | `todayLocal()` | monté dans le dialogue |
   | 5 | `routes/(app)/supplier-invoices/[id]/+page.svelte` (fiche) | date de la facture fournisseur | monté |
   | 6 | `lib/features/supplier-invoices/SupplierInvoiceForm.svelte` (création, modification, **complétion d'une pièce importée** : même composant, T0 vérifie la page `supplier-invoices/import`) | valeur courante du champ de date | monté |
   | 7 | liste des factures et des factures fournisseur | — | **angle mort assumé** : une mention par ligne alourdit la liste et coûterait une lecture par pièce ; la fiche de la pièce la porte |
   | 8 | rapports, grand livre, journal | — | angle mort assumé : l'écriture n'est pas une pièce ; l'écran d'écriture montre déjà ses rôles différés (Epic 81) |
   | 9 | PDF émis, QR-facture, relances | — | **hors périmètre, voulu** (voir Contexte) |
   T0 relit le dépôt (`grep -rn "invoice-date\|credit-note-date"` sur les pages et composants) et ajoute au tableau tout
   site de date de pièce oublié ; un site ajouté au code après cette fiche doit être résolu ou écrit en angle mort.
9. **AC-7 — Le texte de `VAT_DOCUMENT_NOT_CODED` pour `received`.** Une fois 87-1a livrée, la validation d'une pièce
   en reçu n'émet plus `VAT_DOCUMENT_NOT_CODED` avec `reason: "received"`. L'écran retire de son libellé la variante
   `received` (clé et repli de 85-4b / 85-7b : T0 donne le nom exact) et **garde un repli sûr** pour un serveur plus
   ancien : une raison inconnue s'affiche par son code brut sans planter (test). Rien d'autre ne change au composant
   d'avertissement de l'Epic 85.
10. **AC-8 — Les refus de validation.** `400 VAT_DEFERRED_ACCOUNT_MISSING` et `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS`
    (87-1a, C-0-3), rendus à la **validation** d'une facture, d'un avoir ou d'une facture fournisseur, s'affichent par le
    message d'erreur commun (le serveur le localise et nomme le rôle : `error-vat-deferred-account-missing` /
    `-ambiguous`, clés de 87-1a, AC-12 ; `details.accountRole`, `details.accountIds` ; `lib/shared/utils/error-message.ts`) **suivi de deux liens** : le plan comptable (`/accounts`) et, pour
    l'Administrateur seul, *Paramètres → TVA* (`/settings/vat`, où l'AC-1 montre la liste). Composant neuf
    `VatDeferredRefusalLinks.svelte`, monté **par une balise** dans les sites de validation : fiche de facture
    (`invoices/[id]/+page.svelte`, dialogue de validation), fiche d'avoir (validation éventuelle), fiche de facture
    fournisseur (`supplier-invoices/[id]/+page.svelte`, validation). Il ne s'affiche **que** pour ces deux codes
    (`isApiError(err) && err.code ∈ {…}`), jamais pour un autre refus. **Inventaire des sites de validation** : T0
    énumère par `grep -rn "validate\|valider" ` les chemins qui valident une pièce côté écran (facture, avoir, facture
    fournisseur, lot s'il existe ; la validation depuis une pièce importée) et chacun est monté ou écrit en angle mort.
    Test par site monté : un refus MISSING rend le message et les deux liens ; un autre refus, aucun lien.
11. **AC-9 — Aucun calcul, aucun `@html`.** L'écran ne calcule aucun montant ni aucun compte ; tout texte de serveur
    (libellé de compte, message) est rendu comme **texte** (jamais en HTML) : test avec un nom de compte `<b>x</b>`.

### C. i18n, manuel, captures, tests

12. **AC-10 — i18n quatre locales.** Clés neuves en fr-CH, de-CH, it-CH et en-CH
    (`crates/kesh-i18n/locales/*/messages.ftl`), bloc propre à la story, préfixe `vat-settings-` (lint de propriété :
    tous les composants neufs vivent dans `features/vat-settings/`) ; repli français à l'appel ; aucune clé en doublon.
    `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la garde après la fusion, jamais
    additionné de confiance (valeur à l'écriture de cette fiche : 5173, `i18n-keys.test.ts:1666`). Test de cohérence des
    quatre catalogues (`npm run test:unit`).
13. **AC-11 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` : après
    `\subsection{Paramètres TVA}` (`:494`), un `\subsubsection{Les contre-prestations reçues}\label{sec:recu-tva}` qui
    dit, en clair : ce que change le mode (la TVA naît au paiement, art. 39 al. 2 LTVA ; l'écriture de validation passe par
    deux comptes « différés » ; le décompte compte la TVA au règlement), les **deux comptes** à désigner par leur rôle et
    ce que Kesh dit s'il en manque ou s'il y en a plusieurs, la **mention** sur les pièces, le refus de validation et son
    remède, l'autorisation de l'AFC (à demander ; Kesh avertit sans la date, ne bloque pas). Les autres stories de l'epic
    ajoutent leurs paragraphes sous le même sous-chapitre (étiquettes `sec:recu-*`). Une phrase de renvoi dans
    `facturation.tex` et `factures-fournisseurs-et-paiements.tex`. **Reprise de 87-1a (AC-16 de 87-1a)** : le chapitre
    TVA, les écrans, la mention sur les pièces et la phrase de `ecritures-comptables.tex:71-73` (« une écriture saisie à la
    main … porte des lignes ordinaires ») sont à cette story ; le chapitre `plan-comptable.tex:371-376` est à 87-1a. Au
    Dev Agent Record : `grep -n "version ultérieure\|pas encore pris en charge" docs/manual/fr/` relevé, chaque site
    attribué. **Seul le `.tex` change** : aucun PDF commité (règle des
    branches d'epic). Le prompt de revue nomme le manuel et exige le contrôle du PDF régénéré à la release.
14. **AC-12 — Captures d'écran** (thème clair seulement, base de démonstration, hors du dépôt, `kesh-gate-logs/`) de chaque
    état touché : bloc au vert (un compte par rôle) ; avertissement « aucun » ; avertissement « plusieurs » ; dialogue
    d'année en reçu avec la variante compacte ; mention sur une fiche de facture, d'avoir et de facture fournisseur d'une
    année en reçu ; absence de mention en convenu ; refus de validation avec ses deux liens.
15. **AC-13 — Tests.** Voir « Tests prescrits » : Vitest pour chaque composant (états, séquences, erreurs de lecture,
    texte non HTML), Vitest des pages montées, E2E Playwright d'un parcours réel.
16. **AC-14 — `docs/api-external.md`.** Aucun changement de contrat de cette story (écran seul) : `deferredAccounts` et
    les deux refus sont documentés par 87-1a (AC-15 de 87-1a). T0 le contrôle et n'écrit rien en double.
17. **AC-15 — Multi-société, RBAC, audit.** Toute lecture est scopée à la société de l'utilisateur par les routes
    existantes ; la mention est visible à tout rôle qui voit la pièce ; l'écran des réglages reste réservé à
    l'Administrateur ; **aucun geste d'écriture, donc aucune action d'audit neuve**. Test E2E d'isolation : une société B
    avec un compte différé n'apparaît pas dans le bloc de la société A (le test Rust de 87-1a couvre la route).

## Tâches

- **T0 — Étape 0 (recontrôle des interfaces, avant toute ligne).** Lire sur la branche d'intégration : la fiche et le
  code de 87-1a (nom exact du champ ou de la route des comptes différés ; codes et messages de refus ; fonction de choix
  du compte ; retrait du cas `received` de `VAT_DOCUMENT_NOT_CODED`) ; les fiches et le code de l'Epic 85 (85-4b, 85-7b :
  noms des composants d'avertissement, pages réellement modifiées, `VAT_DOCUMENT_NOT_CODED`) ; l'Epic TVA-4b (aucun
  recouvrement attendu : `tva4b-5` touche l'écran du décompte, pas les pièces) ; l'état de `ConsiderationNotServed` (D-6).
  Écrire au Change Log chaque écart et sa conséquence. Relever les sites de l'AC-6 et de l'AC-8 par `grep -nF` (lignes
  citées).
- **T1 — Tests d'abord** (tous rouges sans le code) : états du bloc, mention, refus, sites, E2E ébauché.
- **T2 — `VatDeferredAccounts.svelte`** + types (`deferredAccounts` dans `vat-settings.types.ts`) + montage aux deux
  emplacements (écran, dialogue).
- **T3 — `VatReceivedNotice.svelte`** + lecture du statut par date + montage aux sites de l'AC-6.
- **T4 — `VatDeferredRefusalLinks.svelte`** + montage aux sites de validation de l'AC-8.
- **T5 — Texte de `VAT_DOCUMENT_NOT_CODED` pour `received`** (AC-7).
- **T6 — i18n quatre locales**, `sitesTotal` recompté, lint de propriété.
- **T7 — Manuel FR** (`.tex`), **captures**, `docs/api-external.md` si l'AC-1 bis est posé ici.
- **T8 — Gates** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; aucun Rust
  touché (fmt et clippy du workspace en pré-vol quand même) ; **E2E complet au dernier commit de code** (jamais
  « rejoué au push »).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

- `VatDeferredAccounts.test.ts` : (a) un compte par rôle → deux lignes avec lien ; (b) liste vide d'un rôle → avertissement
  « aucun » avec le code `VAT_DEFERRED_ACCOUNT_MISSING` nommé et lien `/accounts`, l'autre rôle intact ; (c) deux comptes →
  « plusieurs », liste des deux, code `AMBIGUOUS` nommé ; (d) bloc absent quand aucune année n'est en reçu ; (e)
  variante `compact` : états OK silencieux, avertissements affichés ; (f) nom de compte `<b>x</b>` rendu littéralement ;
  (g) jamais d'attribut `disabled` posé sur le bouton d'enregistrement de l'année par cet état (rien ne bloque).
- `VatSettingsScreen.test.ts` (étendu) : le bloc paraît avec une année en reçu et pas sans ; le dialogue en reçu montre la
  variante compacte ; non-régression de `RECEIVED_NOT_AUTHORIZED` (AC-4).
- `VatReceivedNotice.test.ts` : (a) assujetti en reçu → mention ; (b) assujetti en convenu → rien ; (c) non assujetti
  → rien ; (d) lecture en échec → rien, **sans erreur remontée** ; (e) date changée : deux requêtes en vol, la première
  résolue **après** la seconde, l'état montre la seconde ; (f) date nulle → aucune requête.
- Un test par page montée (sites 1 à 6 de l'AC-6) : la balise est rendue avec la date de la pièce ; le site 2 relit au
  changement du champ de date.
- `VatDeferredRefusalLinks.test.ts` et un test par site de validation : refus MISSING et AMBIGUOUS → message + liens ; un
  autre code → pas de lien ; l'Administrateur voit le lien vers les réglages, un Comptable non.
- Texte `VAT_DOCUMENT_NOT_CODED` : raison `received` retirée, raison inconnue → code brut sans planter.
- E2E `frontend/tests/e2e/vat-received-screens.spec.ts` (neuf) : sur une société de test, régler l'année en reçu →
  bloc avec avertissement « aucun » ; poser le rôle sur un compte → l'avertissement disparaît ; ouvrir une facture
  brouillon datée de l'année → mention ; valider sans compte différé (si le rôle est retiré) → refus avec liens.
## Mutations prescrites (chacune rougit au moins un test nommé, relevée au Change Log)

1. `VatReceivedNotice` affiche aussi en convenu → test (b) rouge.
2. `VatReceivedNotice` affiche malgré un échec de lecture ou propage l'erreur → test (d) rouge.
3. Une réponse tardive est acceptée (séquence retirée) → test (e) rouge.
4. `VatDeferredAccounts` traite « plusieurs » comme « un » (premier élément) → test (c) rouge.
5. Un état d'un rôle éteint l'avertissement de l'autre → test (b) rouge.
6. `VatDeferredRefusalLinks` s'affiche pour tout refus → test « autre code » rouge.
7. Nom de compte rendu en HTML → test (f) rouge.

## Dev Notes

### Ce qui existe et se réemploie (DRY)

- Statut à une date : `getVatStatus` (`vat-settings.api.ts:34`), `VatStatusResponse` (`vat-settings.types.ts`,
  `setting.consideration`), séquence : `vat-entry.svelte.ts:55-72`.
- Libellé de mode : `considerationLabel` (`vat-settings-labels.ts`). Lien de compte : `AccountLink`
  (`lib/features/reports/`). Message d'erreur : `errorMessageOf`, `isApiError`.
- Avertissement de simulation : `RECEIVED_NOT_AUTHORIZED` (`vat-settings-labels.ts:46`) — non touché.
- Refus des réglages : `VAT_SETTINGS_REFUSAL_LABELS` est couplé par le test G28 aux listes closes de `kesh-core`
  (`vat-settings-labels.ts:1-14`) : **les deux refus neufs n'y entrent pas** (ils ne sont pas des refus de réglage) ;
  leur texte vient du serveur (87-1a), un petit tableau local sert de repli si le serveur n'envoie pas de message.

### Pièges

- Ne pas filtrer les comptes à l'écran (`role === 'VatPayableDeferred' && active && postable`) : c'est recopier la règle
  C-0-3, qui divergerait de la validation à la première évolution du choix (une désignation explicite viendrait par
  migration, Q-0-2).
- La mention lit le **réglage de l'année de la date de la pièce**, comme la validation (C-0-6 : mode lu à la date de la
  pièce). Une facture dont la date change d'année change de mention.
- La complétion d'une pièce importée n'a pas toujours de date (champ vide : `date` nulle → aucune mention, aucune requête).
- Ne pas confondre `subject === false` (non assujettie à cette date) avec `year_not_set` : seule `subject === true` avec
  un réglage en reçu affiche.

### Sécurité, RBAC, multi-société

Lecture seule ; toutes les routes lues sont déjà scopées et ouvertes à tout rôle. Aucun `@html`. Aucune donnée d'une autre
société dans la réponse (test).

### Pas de dérogation à la règle de splitting

Zones touchées : réglages, pièces client, pièces fournisseur, manuel/catalogues : quatre, composants neufs petits et
montés par une balise.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — 87-1a** (fiche lue au 2026-12-10) : (a) **AC-11** `deferredAccounts` sur `GET /api/v1/vat-settings`, forme de
  l'AC-1 bis, résultat de `choisir_compte_differe` (la **fonction même** de la validation) ; (b) **AC-12** `400
  VAT_DEFERRED_ACCOUNT_MISSING` et `…_AMBIGUOUS` (`details.accountRole`, `details.accountIds`) sur `POST
  /invoices/{id}/validate`, `POST /credit-notes`, `POST /supplier-invoices/{id}/validate`, **messages localisés par le
  serveur** (clés `error-vat-deferred-account-missing`/`-ambiguous`) ; (c) une pièce d'une année en reçu n'émet plus
  `VAT_DOCUMENT_NOT_CODED` (`reason: "received"`) ; (d) **AC-16** : 87-1a réécrit seulement le paragraphe de
  `plan-comptable.tex`, le reste du manuel est à cette story ; (e) **mode de l'avoir lu à la date de l'avoir** (AC-7 de
  87-1a) : la mention du site 3 (fiche d'avoir) lit donc la date de l'avoir, comme le serveur. Si (a) ou (b) manque au
  code à l'étape 0, la story est bloquée.
- **D-2 — 87-3b (sœur)** : même fichier `VatSettingsScreen.svelte` (87-3b y monte le panneau de transition au changement
  de mode) : deux balises distinctes, sous le tableau des années ; l'ordre de fusion décide qui rebase ; compteurs i18n
  recomptés. 87-1b ne touche pas la zone « transition ».
- **D-3 — Epic 85** : composants d'avertissement et pages (85-4b : `InvoiceForm.svelte`, `invoices/[id]/+page.svelte`,
  fiche d'avoir ; 85-7b : `SupplierInvoiceForm.svelte`, `supplier-invoices/[id]/+page.svelte`) ; le texte du
  `VAT_DOCUMENT_NOT_CODED` (clé exacte) ; reprise de la branche avant le développement. **Conflit prévisible** : 85-4b et
  85-7b réécrivent ces mêmes fichiers (balises du code, du pied, des avertissements) : le second arrivé garde les deux
  intentions.
- **D-4 — Epic 83 / 84** : aucun fichier commun ; la mention annonce un décompte qui compte la TVA au règlement — vrai
  quand D-6 est levée.
- **D-5 — Epic TVA-4b** : aucun.
- **D-6 — Levée de `ConsiderationNotServed`** (`vat_form.rs:337`, `:407`) : 87-1a ne la lève pas et propose qu'elle aille
  à **87-3a** (Q-1a-1, avec la concordance des comptes différés) ; le fichier d'epic ne la nomme dans aucune ligne.
  Tant qu'elle n'est pas levée, un décompte d'une année en reçu s'affiche « pas encore pris en charge ». Cette story
  **n'en dépend pas pour son code**, mais le texte d'aide de la mention n'est vrai qu'une fois la levée faite ; le manuel
  (AC-11) ne promet le décompte en reçu qu'à cette condition (T0 relit 87-3a). À confirmer par l'orchestrateur.
- **D-7 — Epic 86 (TDFN combinée au reçu)** : la mention vaut pour le mode (`consideration`), indépendamment de la méthode ;
  aucun changement attendu.

## Notes de version

- **Aux réglages de TVA**, une année en contre-prestations reçues montre les comptes différés retenus et avertit s'il en
  manque ou s'il y en a plusieurs (sans rien bloquer).
- **Sur les factures, avoirs et factures fournisseur** d'une année en reçu, une mention « TVA due au paiement
  (contre-prestations reçues) » s'affiche à l'écran ; les PDF émis ne la portent pas.
- (⚠️ le changement de contrat de l'epic en reçu — écritures de validation et de règlement — est porté par 87-1a et 87-2.)

## Choix autonomes et questions produit

### Choix

- **C-1b-1** — Les comptes différés se lisent par le champ **`deferredAccounts` de la réponse des réglages** (87-1a,
  AC-11), calculé par la fonction de la validation ; les numéros se résolvent par la liste des comptes (la réponse ne
  porte que des identifiants). Alternative écartée : filtrer la liste des comptes à l'écran (recopie de la règle C-0-3).
- **C-1b-2** — La mention d'une pièce lit `getVatStatus(date)` (route existante, tous rôles) plutôt qu'un champ de plus sur
  chaque document : une seule lecture à la date réellement saisie, sans changer le contrat des factures.
- **C-1b-3** — La mention n'est **pas** sur le PDF émis (mode de décompte interne ; art. 26 LTVA ; PDF figé) — voir Contexte.
- **C-1b-4** — L'état des comptes différés **n'empêche jamais** d'enregistrer le réglage d'une année ; il avertit (signaler,
  jamais bloquer) ; le seul refus est celui de la validation, qui est une certitude (C-0-3).
- **C-1b-5** — La date d'autorisation de l'AFC n'est pas retraitée : l'Epic 81 avertit déjà à l'enregistrement ; pas de
  badge supplémentaire au tableau.
- **C-1b-6** — Aucune mention dans les listes (une lecture par ligne) ni aux rapports ; la fiche de la pièce suffit.
- **C-1b-7** — Composants dans `features/vat-settings/`, clés `vat-settings-*` (règle de propriété de la lint), montés dans
  les pages par une balise.
- **C-1b-8** — Nom de fichier E2E : `vat-received-screens.spec.ts` (un seul fichier pour la story).

### Questions produit

- **Q-1b-1** — Faut-il, comme le fait la saisie manuelle en reçu (`docs/api-external.md:648`), avertir à l'écran de saisie
  d'une écriture que la TVA se compte à la date de l'écriture ? Proposé : **non ici** (hors périmètre 87-1b) ; relevé pour
  87-2a, qui change cette règle.
- **Q-1b-2** — La mention doit-elle nommer l'année ou le décompte (« décompte de l'année 2027 ») ? Proposé : non, texte
  court ; la date de la pièce est déjà à l'écran.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`).
