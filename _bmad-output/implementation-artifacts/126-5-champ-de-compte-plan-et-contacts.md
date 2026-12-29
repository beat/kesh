# Story 126-5 : champ de compte, plan comptable et contacts

Status: review

*Lot de dix issues, parti de `fc7cfeab2`, relues au code avant toute correction. Ni migration, ni route, ni champ, ni code d'erreur neufs. Kesh avertit, il ne bloque pas.*

## Issues

| Issue | Prio | Verdict |
|---|---|---|
| #276 | P3 | corrigé : le compte reste à l'actif, Kesh avertit à la pose du rôle |
| #1434 | P3 | corrigé : avis quand un compte et son parent sont de classes différentes |
| #987 | P3 | déjà corrigé depuis la v0.18.0, preuve ci-dessous |
| #998 | P3 | corrigé : la liste entière, défilante (comptes) |
| #2300 | P4 | corrigé pour les comptes ; les contacts l'étaient (Story 124-3) |
| #1185 | P4 | corrigé : tout tiret en vaut un autre |
| #1081 | P4 | déjà corrigé (`c5fd1f704`), test ajouté |
| #952 | P3 | corrigé pour le contact ; reste ouverte sur deux points |
| #1035 | P4 | corrigé, sauf une limite écrite |
| #1005 | P4 | corrigé |

## Le champ de compte (#998, #2300, #1185, #1081)

`AccountAutocomplete.svelte`, commun à toutes les saisies.

- **Ouverture** : au clic, à la frappe, à la flèche. Le seul focus (tabulation, renvoi sur un champ en erreur, ouverture d'une fenêtre) n'ouvre rien.
- **Liste** : tous les comptes qui répondent, sans plafond ; le cadre de 240 px défile. L'avis « 20 sur N » disparaît du champ de compte ; il reste aux listes de contacts et d'articles.
- **Champ déjà rempli** : le clic montre tous les comptes, amenés sur le compte choisi ; seule la liste défile, pas la page. La première flèche désigne ce compte, la suivante son voisin. Avant, la liste restait vide et il fallait effacer le champ.
- **Recherche** : trait d'union, demi-cadratin, cadratin et signe moins se valent, espaces autour compris, dans le nom et dans le libellé.
- **Inchangés** : ouvrir ne désigne rien (*Entrée* envoie le formulaire, #1165) ; *Échap* ferme la liste sans fermer la fenêtre ; les flèches frappées avant l'arrivée des comptes sont rejouées ; rôles `combobox` et `listbox`, `aria-controls`, `aria-activedescendant`.
- **#1081** : le cadre retient déjà le `mousedown` ; un clic sur la barre de défilement garde le focus et la saisie. Un test le tient.

Tests : `AccountAutocomplete.test.ts` (dont une liste de 400 comptes), `listes-coupees.test.ts`. Quinze autres fichiers de test ouvraient la liste par le focus : ils cliquent.

## Le plan comptable (#276, #1434)

- Règles écrites une fois : `lib/features/accounts/plan-warnings.ts`. La classe est le premier chiffre du numéro ; un numéro sans chiffre initial ne déclenche rien. Le **type** n'est pas comparé : les plans livrés portent quatre écarts de type voulus (6950, 7010, 8010, 8900) et aucun écart de classe ; un test lit les trois plans.
- Création et modification : un avis sous *Compte parent* et un sous *Rôle*. L'enregistrement reste possible.
- Regroupement de comptes : avertissement `otherClass` pour un groupe d'une autre classe que son parent, ou que ses comptes.
- Le bilan est inchangé.

Tests : `plan-warnings.test.ts`, `accounts-page.test.ts`, `group-proposals.test.ts`.

## Le contact et la QR-facture (#952)

Un signe hors du jeu de la QR-facture, dans le nom ou dans l'adresse, est montré sous le champ, relié à lui (`aria-describedby`). L'enregistrement reste possible. Le jeu est celui de `number-format-warnings.ts`, miroir de `est_caractere_qr`. Tests : `contacts-page.test.ts`, `number-format-warnings.test.ts`.

**#952 reste ouverte** : un corps d'API sans `address` rend le 422 d'Axum ; `country: null` devient `CH` sans avis. Les deux changent le contrat de l'API.

## Le numéro de carte (#1035)

- « no » est aussi le code de la Norvège : `carte no 4111 1111 1116 7006` contenait un IBAN norvégien valide, masqué, et passait. Un IBAN plus court que la suite de chiffres ne la masque plus, si cette suite entière a la forme d'une carte.
- **Un IBAN suisse n'est jamais refusé** : il a dix-neuf caractères après « CH », et une carte dix-neuf chiffres au plus. Un test le vérifie sur 20 000 IBAN suisses, sous cinq écritures, dont certains ont des chiffres en forme de carte.
- **Limite écrite** : quand l'IBAN couvre tout le numéro (`DK 3530 1113 3330 0000`), rien ne les distingue ; le texte passe. À l'inverse, un vrai IBAN norvégien ou belge suivi de chiffres qui, avec lui, passent tous les contrôles d'une carte est refusé.
- Écrit dans `card_number.rs`, `docs/api-external.md` et le manuel.

## La description d'un compte bancaire (#1005)

`maxlength` comptait en unités UTF-16 et coupait sans le dire un texte collé. Il est retiré des trois champs (création, modification, assistant). Au-delà de 60 caractères, comptés comme le serveur, l'envoi est refusé avec une phrase, et la saisie reste. Tests : `format.test.ts`, `bank-accounts-page.test.ts`, `onboarding-bank-step.test.ts`.

## Preuve pour #987

- `crates/kesh-db/src/repositories/company_invoice_settings.rs` : `role_candidate_rejection` écarte un compte lié à un compte bancaire, même archivé, par `bank_accounts::first_active_bank_account_linked_to` ; `complete_default_accounts_in_tx` l'applique à la mise en place (Story 36-19).
- Cause nommée : `DefaultInvoiceAccountCause::RoleAccountLinkedToBankAccount` (`crates/kesh-db/src/errors.rs`), rendue par l'assistant (`crates/kesh-api/src/routes/onboarding.rs`).
- Test : `finalize_refusal_names_the_setting_and_its_cause`, cas (c) (`crates/kesh-db/tests/company_invoice_settings_repository.rs`).
- Livré par `8b50fd195` (v0.18.0), présent dans cette branche ; le CHANGELOG de la 0.18.0 le dit.
- Rien n'a été changé ni rejoué.

## Specs E2E adaptées, à jouer à la réunion

- `reconciliation-split.spec.ts` : clic au lieu du focus ; la liste ne s'ouvre plus à l'ouverture de la fenêtre.
- `invoice-revenue-account.spec.ts` : le focus n'ouvre pas, le clic ouvre.
- `reconciliation-manual-entry.spec.ts`, `credit-card-statement.spec.ts` : clic au lieu du focus.
- `reconciliation-proposal-gap.spec.ts` : la liste se voit sans vider le champ.
- `bank-accounts-crud.spec.ts` : plus de `maxlength`.

## Captures à prendre

| Écran | État | Spec |
|---|---|---|
| Nouvelle écriture, compte | liste entière ouverte au clic sur un champ rempli, défilée au compte choisi | `account-info` ou `journal-entries` |
| Rapprochement, écart | liste ouverte, visible en entier | `reconciliation-proposal-gap` (`125-12-liste-compte-ecart`) |
| Éclater, 390 px | liste ouverte | `reconciliation-split` (`g390-liste-ouverte`) |
| Plan comptable, création et modification | avis de classe sous le parent, avis du rôle sur un actif | à ajouter (`accounts`) |
| Plan comptable, groupes | avertissement d'une autre classe | à ajouter (`accounts`) |
| Contact | avis sous le nom et sous l'adresse | à ajouter (`contacts`) |
| Compte bancaire | description de 61 caractères refusée | `bank-accounts-crud` |

## Essais joués

- Rouge écran, composants de `fc7cfeab2` et tests neufs, six fichiers : 27 échecs sur 462, tous sur les gestes de ce lot.
- Rouge Rust, règle de #1035 neutralisée : 1 échec sur 9 (`un_iban_plus_court_que_la_carte_ne_la_masque_pas`).
- Vert écran, trois passages : 94 fichiers et 2551 tests (écritures, rapprochement, factures) ; 78 fichiers, 1493 tests verts et 1 échec, le compteur i18n, relevé à 6833 ; puis 177 fichiers et 3931 tests, sans échec. Des fichiers sont communs aux passages.
- Vert Rust : `kesh-core`, module `card_number`, 9 sur 9 ; `kesh-i18n`, 46 sur 46.
- `npm run check` : 0 erreur (une erreur d'ordre de déclaration, au contact, corrigée puis rejouée). `lint-i18n-ownership` : vert.
- E2E non joués, captures non prises, PDF non régénéré : à la réunion.

## Notes de version

- Champ de compte : la liste montre tous les comptes et se fait défiler ; sur un champ rempli, elle s'ouvre sur le compte choisi. Elle s'ouvre au clic, à la frappe ou par les flèches, plus au simple passage dans le champ (refs #998, #2300).
- Champ de compte : un trait d'union retrouve un compte dont le nom porte un tiret long (refs #1185).
- Plan comptable : Kesh avertit quand un compte et son parent sont de classes différentes, et quand un rôle de fonds propres est posé sur un compte d'actif. Il enregistre quand même (refs #1434, #276).
- Contacts : Kesh montre les signes du nom ou de l'adresse que la QR-facture refusera (refs #952).
- Comptes bancaires : une description trop longue est refusée avec une phrase, au lieu d'être coupée sans le dire (refs #1005).
- ⚠️ API et écran : un nom ou une description de compte bancaire comme « carte no 4111… » est refusé même si son début forme un IBAN norvégien ou belge (`400 CARD_NUMBER_NOT_ALLOWED`). Un IBAN suisse n'est jamais refusé (refs #1035).
