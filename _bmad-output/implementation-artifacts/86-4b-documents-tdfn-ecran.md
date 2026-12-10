# Story 86-4b : Les documents en TDFN et au taux forfaitaire — écran

Status: drafted

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception, story 6.2, partie écran). Fiche issue du **découpage de
la story 86-4** (registre, **C-0-17**, 2026-12-10), après sa validation P2 ciblée qui a relevé trois défauts recyclés
(contrepartie (2) de C-0-15). Elle porte ce que l'utilisateur voit des documents en TDFN et au taux forfaitaire : avis
des formulaires, sélecteur de code, dialogues d'avoir et de solde, avertissements, i18n de l'écran, manuel, captures,
E2E. **Elle dépend de 86-4a** (serveur : écritures, refus, avertissements, champs `saleForm` et
`saleHasActivityCode`, PDF, API) et ne commence qu'après la clôture de sa revue de code. L'historique des passes de
86-4 reste dans sa fiche (`86-4-documents-tdfn.md`, statut `split`). Les choix gardent leur numéro d'origine (C-4-k,
Q-4-k), à reporter au registre par l'orchestrateur. **Elle se développe après la fin de l'Epic 85** : ses lignes « au
code » décrivent la branche d'aujourd'hui ; l'étape 0 les recontrôle.*

## Story

En tant que **Comptable ou Administrateur** d'une société dont l'année est réglée au **taux de la dette fiscale
nette** (TDFN) ou au **taux forfaitaire**,
je veux **que les formulaires de facture, d'avoir, de solde et de facture fournisseur me disent que l'année se
comptabilise TVA comprise, sans ligne de TVA ni impôt préalable, et me proposent le code d'activité**,
afin que **l'absence de ligne de TVA ne me paraisse pas une erreur et que chaque vente compte à son activité au
décompte TDFN**.

## Contexte

- Ce que le serveur écrit, refuse et avertit est fixé par **86-4a** (règle « au taux net », AC-2 ; écritures,
  AC-3 à AC-18 ; forme de la vente, AC-13 ; champs `saleForm` et `saleHasActivityCode`, AC-22). 86-4b ne change
  aucune écriture : elle les montre.
- **Conception § 1.4** : la facture affiche le taux légal et se comptabilise TVA comprise, sans ligne de TVA ; le
  taux forfaitaire suit la même mécanique. **Droit** (`droit-tva.md` § 1, 1.2) : aucun impôt préalable en TDFN.
- **Registre** : **Q-0-1** (le taux affiché vient de la catégorie du code), **C-0-11** (reçu non servi jusqu'à
  l'Epic 87 : aucun avis en reçu), **C-0-15** et **C-0-17** (découpage de 86-4).
- **Epic 85** (lecture seule) : sélecteur de code sur la ligne de facture et d'article (85-4b), dialogues d'avoir et de
  solde (85-5), formulaire de facture fournisseur codé (85-7b), affichage des avertissements de document ; l'avertissement
  `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 reste le message des années non servies (reçu).
- **Sœurs** : **86-2** (écran des activités : le sélecteur montre les codes d'activité ; section du manuel où renvoyer).

## Correspondance des critères (86-4 → 86-4b)

| Ancien AC (86-4) | Nouvel AC (86-4b) | Remarque |
|---|---|---|
| AC-22 (a) | AC-1 | avis des formulaires |
| AC-22 (b) | AC-2 | sélecteur (la règle de proposition est à 86-4a AC-9) |
| AC-22 (c), part écran | AC-3 | dialogue du solde (les champs servis sont à 86-4a AC-22) |
| AC-22 (d) | AC-4 | avertissements affichés (rendus par 86-4a AC-11, AC-13, AC-14) |
| AC-24, part écran | AC-5 | clés de l'avis et du dialogue (messages serveur : 86-4a AC-24) |
| AC-25 | AC-6 | manuel FR |
| AC-1 à AC-21, AC-23, AC-26 | — | 86-4a (AC-26 devenu 86-4a AC-25) |

## Acceptance Criteria

1. **AC-1 — Avis des formulaires** (ancien AC-22 (a)). Formulaire de facture, d'avoir (dialogue), de solde (dialogue)
   et de facture fournisseur : à une date d'une année au taux net (règle de 86-4a AC-2), un avis informatif unique
   (composant `VatMethodNotice.svelte` dans `frontend/src/lib/features/vat-settings/`, lisant
   `GET /api/v1/vat-settings/status?date=`, `vat-settings.api.ts:35`) dit « Année au taux de la dette fiscale nette
   (ou : au taux forfaitaire) : la facture affiche le taux légal et se comptabilise TVA comprise, sans ligne de TVA »
   (facture, avoir, solde) ou « … : aucun impôt préalable ; la TVA facturée entre dans la charge » (facture
   fournisseur) ; aucun avis en effective, hors assujettissement ou en reçu (l'avertissement `VAT_DOCUMENT_NOT_CODED`
   de l'Epic 85 y reste) ; erreur de lecture du statut : aucun avis.
2. **AC-2 — Sélecteur** (ancien AC-22 (b)). Le sélecteur de code de la ligne (composant unique de l'Epic 81/82, ligne
   de facture et d'article de 85-4b) **propose et montre** le code d'activité proposé par le serveur (règle de
   86-4a AC-9 : équivalence de méthode aux rangs « article » et « compte ») ; aucune seconde règle de proposition côté
   écran.
3. **AC-3 — Dialogue du solde** (ancien AC-22 (c), part écran ; C-4-13). Le dialogue du solde dit « sans correction de
   TVA » au lieu de la ventilation de TVA **quand la vente est au taux net et porte un code d'activité** (cas (a) et
   (c) de 86-4a AC-13), lu sur les champs `saleForm` (`"net_rate"`) et `saleHasActivityCode` (`true`) de la fiche de
   la facture validée (86-4a AC-22) ; sinon la ventilation de 85-5. L'écran ne déduit jamais la forme de la date de la
   facture.
4. **AC-4 — Avertissements** (ancien AC-22 (d)). Les avertissements de taux net de 86-3 (`VAT_NET_RATE_MISSING`,
   `VAT_NET_RATE_METHOD_MISMATCH`) et `VAT_DOCUMENT_NOT_CODED` (raisons `sale_method_differs`,
   `expense_nature_account`), rendus par la validation, l'avoir et le solde (86-4a), s'affichent comme les autres
   avertissements de document (Epic 85). Aucun écran neuf.
5. **AC-5 — i18n de l'écran** (ancien AC-24, part écran). Clés de l'avis (deux textes : vente, facture fournisseur ;
   méthode TDFN ou taux forfaitaire) et du dialogue de solde (« sans correction de TVA »), et libellés des deux
   raisons neuves s'ils sont rendus côté écran, quatre locales (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`),
   bloc propre à la story (86-4b) ; `sitesTotal` de `i18n-keys.test.ts` **recompté** depuis la source ; `npm run
   lint-i18n-ownership` vert.
6. **AC-6 — Manuel FR** (ancien AC-25 ; `.tex` seul, aucun PDF) : `chapitres/utilisateur/facturation.tex`,
   sous-section neuve `\subsection{Facturer en TDFN ou au taux forfaitaire}\label{sec:facturer-tdfn}` après « Valider
   une facture » (`:230`) : taux légal affiché, écriture TVA comprise sans ligne de TVA, code d'activité proposé,
   ligne sans code refusée, avoir et solde (diminutions au débit, code de la vente), avoir ou solde dont la vente est
   d'une autre forme (contre-passation sans code, avertissement, règle à confirmer, Q-4-2), documents déjà validés
   inchangés ; `factures-fournisseurs-et-paiements.tex`, « Saisir une facture fournisseur » (`:10`) : aucun impôt
   préalable, TVA facturée dans la charge, TVA d'importation en charge ; renvoi au chapitre TVA
   (`rapports-comptables.tex`, section des activités écrite par 86-2). Tout compteur de ces fichiers recompté. Le
   manuel décrit ce que 86-4a écrit (vérifié contre son code et ses tests, non contre cette fiche seule).

## Tasks / Subtasks

- [ ] **T0 — Étape 0 (recontrôle)** : 86-4a est fusionnée dans la branche de l'epic et sa revue de code est close ;
  lire ce qu'ont livré 86-4a (champs `saleForm`, `saleHasActivityCode`, enveloppe des avertissements, textes des
  refus), 85-4b (sélecteur, affichage des avertissements), 85-5 (dialogues d'avoir et de solde, composants extraits ou
  non de `routes/(app)/invoices/[id]/+page.svelte`), 85-7b (formulaire de facture fournisseur), 86-2 (sélecteur et
  codes d'activité, section du manuel) ; citer au Change Log les lignes lues.
- [ ] **T1 — Frontend, tests d'abord** (AC-1 à AC-5) : `VatMethodNotice.svelte` et son test Vitest ; branchement dans
  `components/invoices/InvoiceForm.svelte`, le dialogue d'avoir et de solde (`routes/(app)/invoices/[id]/+page.svelte`,
  ou les composants que 85-4b/85-5 en extraient), `features/supplier-invoices/SupplierInvoiceForm.svelte` ; texte du
  dialogue de solde ; avertissements. Catalogues quatre locales, `sitesTotal` recompté.
- [ ] **T2 — E2E** (Tests prescrits, Playwright) : `invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts`.
- [ ] **T3 — Manuel et captures** (AC-6, Captures) : `.tex` seuls ; captures hors dépôt (`kesh-gate-logs/`), thème
  clair.
- [ ] **T4 — Gates** au dernier commit de code (Gates).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Vitest** : `VatMethodNotice.test.ts` (TDFN, taux forfaitaire, effective, non assujetti, reçu, erreur de lecture :
aucun avis), textes du dialogue de solde (`saleForm`/`saleHasActivityCode` : « sans correction de TVA » ou
ventilation), avertissements affichés.

**E2E Playwright** :
- `invoice-tdfn.spec.ts` : année TDFN et activité posées par l'API (86-1b) → article au code de vente suisse → la
  ligne de facture propose le code d'activité (visible) → validation → `GET` de l'écriture : aucune ligne de TVA, base
  TVA comprise → le PDF se télécharge → avoir (avis visible) → solde d'escompte d'une seconde facture (« sans
  correction de TVA ») ;
- `supplier-invoice-tdfn.spec.ts` : avis visible, validation, écriture sans impôt préalable.

*(Tests kesh-core, kesh-db, kesh-api et garde de l'AC-19 : 86-4a.)*

## Mutations prescrites

Aucune mutation n'est prescrite à l'écran (86-4 n'en prescrivait que pour les règles serveur, toutes à 86-4a).

## Dev Notes

### État du code lu (worktree `e86-epic`, branche `epic/tva-6-tdfn`, tête `403b05fe3`, sur `75f6a73c5`)

⚠️ **Ni l'Epic 85 ni 86-4a ne sont dans la branche** : l'étape 0 relit leurs composants.

- **Écran** : `GET /api/v1/vat-settings/status?date=` (`frontend/src/lib/features/vat-settings/vat-settings.api.ts:35`) ;
  formulaires `frontend/src/lib/components/invoices/InvoiceForm.svelte`,
  `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte` ; E2E voisins `invoices.spec.ts`,
  `credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`.

### Ce qui doit être préservé

- Effective, non assujetti, reçu : aucun avis, écrans de l'Epic 85 inchangés (specs voisines vertes sans
  modification).
- Le dialogue de solde garde la ventilation de 85-5 pour une vente à TVA séparée, ou au taux net sans code
  d'activité.

### Règle de splitting — décompte après le découpage

Modules touchés, au décompte qu'emploie l'epic (packages, catalogues i18n, `docs/` ; même règle que la fiche 86-1) :
`frontend`, catalogues i18n, `docs/` (manuel) — **trois** (au décompte fin des modules du frontend :
`features/vat-settings`, `components/invoices`, `routes/(app)/invoices`, `features/supplier-invoices`, plus les
catalogues — cinq). Seuil de cinq tenu : la section « Dérogation » de 86-4 est **retirée** ici (C-4-10).

### Sécurité

Aucune route, aucun rôle, aucun champ d'entrée neuf ; l'écran lit le statut TVA et la fiche de facture déjà filtrés
par la société (86-4a AC-25).

### Dépendances (à recontrôler à l'étape 0)

| Story | Ce que 86-4b attend | Si absent à l'étape 0 |
|---|---|---|
| **86-4a** | écritures, refus et avertissements rendus (enveloppe de l'Epic 85) ; champs `saleForm` et `saleHasActivityCode` de la fiche d'une facture validée (86-4a AC-22) ; proposition du code d'activité (86-4a AC-9) | bloquant |
| 85-2 | colonnes de code des lignes (lues par les formulaires) | bloquant |
| 85-4b | sélecteur de code sur la ligne de facture et d'article, filtré par la méthode de la date du document, avertissements de document affichés | AC-2 étend le filtre aux codes d'activité |
| 85-5 | dialogues d'avoir et de solde, ventilation de TVA du solde | AC-1 et AC-3 s'y posent |
| 85-7b | formulaire de facture fournisseur codé | AC-1 y pose l'avis |
| 86-1b | routes qui posent activité, codes et équivalences (montage E2E) | E2E à monter autrement, à dire au Change Log |
| 86-2 | le sélecteur montre les codes d'activité ; section du manuel où renvoyer (activités) | renvoi du manuel à l'endroit livré |
| 86-3 | avertissements de taux net (codes, `details`) | AC-4 sans ces deux codes, à dire |

**Ex-86-7** (epic « Comptabiliser et payer ») et **ex-86-8** (transitions de méthode, Epic 87) : aucune attente.

### Project Structure Notes

- Fichiers touchés : `frontend/src/lib/features/vat-settings/VatMethodNotice.svelte` (neuf) et son test,
  formulaires et dialogues ; `crates/kesh-i18n/locales/*/messages.ftl` (clés de l'écran) ;
  `frontend/tests/e2e/{invoice-tdfn,supplier-invoice-tdfn}.spec.ts` (neufs) ;
  `docs/manual/fr/chapitres/utilisateur/{facturation,factures-fournisseurs-et-paiements}.tex`.
- Fichiers communs du kickoff : formulaires des documents (**85**, 88), catalogues i18n et `sitesTotal`, manuel.

### Captures d'écran (thème clair, base de démonstration, hors dépôt)

Formulaire de facture en TDFN (avis, code d'activité proposé sur la ligne) ; même formulaire en effective (aucun
avis) ; fiche de la facture validée et son écriture (aucune ligne de TVA) ; PDF (taux légal) ; dialogue d'avoir en
TDFN, et avec `VAT_DOCUMENT_NOT_CODED` (`sale_method_differs`) ; dialogue de solde sur un compte de nature de charge
(`expense_nature_account`) ; dialogue de solde « sans correction de TVA » ; formulaire de facture fournisseur en TDFN
(avis) ; avertissement `VAT_NET_RATE_MISSING` à la validation. Jointes au Dev Agent Record et au prompt de la revue de
code.

### Gates (pour le développement, au dernier commit de code)

`cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` (les catalogues sont dans
`crates/kesh-i18n`), gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), **E2E partiel** :
`invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts` et les specs touchées (`invoices.spec.ts`,
`credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`, specs fournisseur de l'Epic 85).
Pas de nextest complète (aucun fichier de `crates/kesh-db/`) ; si l'étape 0 en fait toucher un, elle redevient
obligatoire. `scripts/gate-ci.sh` et l'E2E complet : fin d'epic. Ne déclarer que ce qui a tourné.

### References

- Conception (hors dépôt) § 1.4, § 1.6, § 12 TVA-6 ; `droit-tva.md` § 1, 1.2.
- `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` ;
  `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` (C-0-11, C-0-15, C-0-17, Q-0-1).
- Fiche d'origine : `86-4-documents-tdfn.md` (statut `split`) ; fiche serveur : `86-4a-documents-tdfn-serveur.md`.
- Epic 85 (lecture seule) : `epic-85-documents-codes.md`.

## Notes de version

- Les formulaires de facture, d'avoir, de solde et de facture fournisseur d'une année au taux de la dette fiscale
  nette ou au taux forfaitaire affichent un avis : la facture se comptabilise TVA comprise, sans ligne de TVA (ou :
  aucun impôt préalable, la TVA facturée entre dans la charge) ; la ligne de facture propose le code d'activité.
- Le dialogue de solde d'une facture au taux net à code d'activité dit « sans correction de TVA ».
- Le manuel utilisateur décrit la facturation en TDFN ou au taux forfaitaire.

*(Les notes du contrat de l'API — écritures, refus, avertissements, champs — sont à 86-4a.)*

## Choix autonomes et questions produit

*(Numéros d'origine de 86-4. Ici : C-4-9 ; communs avec 86-4a : C-4-10 (mis à jour) et C-4-13 (part écran). Les
autres choix et les questions Q-4-1 à Q-4-5 sont à 86-4a ; Q-4-2 est citée par le manuel, AC-6.)*

### Choix

- **C-4-9** — **Avis informatif unique** `VatMethodNotice.svelte` sur les formulaires (AC-1) : sans lui, l'absence de
  ligne de TVA paraît une erreur. Aucun mot TDFN sur le document remis au client.
- **C-4-10** — **Règle de splitting** (mise à jour au découpage, C-0-17 ; commun avec 86-4a). *Texte d'origine* :
  dérogation, motif **C-0-15** du registre (borne de dix stories) ; deux contreparties : développement en deux temps
  ordonnés (serveur, puis écran, E2E et manuel), chacun avec son commit et sa revue ; découpage rétabli si un défaut
  recyclé apparaît. *Après le découpage* : 86-4b est le second temps, qui commence après la revue de 86-4a ; trois
  modules (Dev Notes) : la dérogation est levée ici.
- **C-4-13** — **Forme de la vente exposée à l'écran** (commun avec 86-4a, qui sert les champs, AC-22) : le dialogue
  de solde lit `saleForm` et `saleHasActivityCode` de la fiche de facture (AC-3) au lieu de relire l'écriture côté
  écran ou de déduire la forme de la méthode de la date de la facture (fausse pour une facture validée avant 86-4a).
  Réversible : oui.

### Questions produit

Aucune propre à l'écran (Q-4-1 à Q-4-5 : 86-4a).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — **Découpage (C-0-17)** — fiche née du découpage de la story 86-4 (`86-4-documents-tdfn.md`, dont le
  Change Log garde l'historique entier, non réécrit ici). Historique résumé de 86-4 : fiche créée (mode non
  interactif) ; **validation P1** (passe complète) : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW, remédiés ; **validation P2
  ciblée** sur la remédiation de la P1 : 0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW, remédiés, **trois MEDIUM recyclés**
  (nés des remédiations H1 et M4 de la P1) — contrepartie (2) de C-0-15, découpage décidé par l'orchestrateur
  (C-0-17). Cette fiche reçoit la partie écran : ancien AC-22 (a), (b), (c) part écran, (d), AC-24 part écran, AC-25
  (table « Correspondance des critères » : 6 AC), Vitest, E2E Playwright, captures, choix C-4-9, et C-4-10, C-4-13
  (communs avec 86-4a). Aucune mutation (toutes à 86-4a). Dépend de 86-4a. Renvois précisés : 86-1 → 86-1b (montage
  E2E) ; ex-86-7 et ex-86-8 dits. Section « Dérogation » retirée (trois modules, C-4-10). Aucune passe de validation
  propre à 86-4b encore. Statut `drafted`.
