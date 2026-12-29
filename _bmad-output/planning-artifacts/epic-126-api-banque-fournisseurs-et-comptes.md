# Epic 126 — Nos défauts, vague 6 : refus de l'API, envois, sauvegarde, factures fournisseurs, rapprochement et comptes

*Composé le 2026-12-29.* Branche `epic/solde-v6`, posée sur l'Epic 125 (`epic/solde-v5`), lui-même sur l'Epic 124.

**Release** : après celle de l'Epic 125, jamais avec lui ; relu et testé en entier à part. **Aucune migration.** Aucun montant ni aucune règle comptable ou de TVA ne change. Ni CHANGELOG ni PDF dans les stories.

**État de la réunion** : les cinq stories sont réunies. Gate et E2E complets restent à jouer sur cette tête.

## ⚠️ Changement de l'API

À mettre en tête des notes de version. Accords du Project Lead du 2026-12-29, sauf ce qui est marqué « à montrer au Project Lead ».

- ⚠️ **#2156** : un corps JSON refusé rend partout `400 VALIDATION_ERROR`, en JSON et dans la langue de l'installation. Une partie des routes rendait un texte en `400`, `413`, `415` ou `422`. Accordé pour un corps invalide. **À montrer au Project Lead** : le corps trop gros (`413`) et le `Content-Type` absent (`415`) deviennent aussi `400`.
- ⚠️ **#2156, corps facultatif** : `POST /invoices/{id}/validate`, `POST /journal-entries/{id}/reverse` et `POST /reconciliation/transactions/{id}/cancel` refusent un corps non vide qui n'est pas du JSON. Il était tenu pour absent, et le geste se faisait. **À montrer au Project Lead** : refus neuf, seul dans son commit (`4d2c207bb`).
- ⚠️ **#2000** : une route inexistante sous `/api/` rend `404 NOT_FOUND` en JSON, au lieu de la page de l'application en `200` ou d'un `405`. Accordé.
- ⚠️ **#1292** : un compte en devise choisi pour un rapprochement manuel ou ventilé, ou pour un solde d'ouverture bancaire, est refusé en `400 ACCOUNT_IN_FOREIGN_CURRENCY`, au lieu d'`ACCOUNT_REQUIRES_CURRENCY` ou de `FX_MULTIPLE_CURRENCIES`. Accordé.
- ⚠️ **#2332** : `POST /invoices/{id}/send-email` rend `409 EMAIL_SENT_NOT_RECORDED` quand l'e-mail est parti sans que Kesh ait pu l'enregistrer, au lieu de `500` ou `503`. Accordé.
- ⚠️ **#725** : l'export et l'import complets rendent `409 BACKUP_IN_PROGRESS` après 30 secondes d'attente ; ils attendaient sans limite. Routes réservées à une session d'administrateur. Accordé.
- ⚠️ **#2337** : une facture fournisseur refusée rend un code propre à la cause, toujours en `409` : `SUPPLIER_INVOICE_LINE_NOT_POSITIVE`, `SUPPLIER_INVOICE_CONTACT_NOT_SUPPLIER`, `PROJECT_ARCHIVED`, au lieu d'`ILLEGAL_STATE_TRANSITION`. Accordé.
- ⚠️ **#2212** : `declaredBaseAmount` ne dépasse plus 1 000 000 000 000 : `400 VALIDATION_ERROR`, qui nomme la ligne. Accordé.
- ⚠️ **#2347** : `DELETE /bank-accounts/{id}` refuse un compte qui porte un lot de paiement ni confirmé ni annulé, `412 BANK_ACCOUNT_HAS_OPEN_PAYMENT_BATCHES`. Accordé.
- ⚠️ **#841** : `POST /bank-imports/manual` compare aussi le solde de départ à un relevé qui finit le jour même. Il peut rendre `422 BANK_STATEMENT_OPENING_BALANCE_GAP` là où il enregistrait ; `confirmOpeningBalanceGap` le lève. Accordé.
- ⚠️ **#1484** : `PUT /accounts/{id}` donne une devise à un compte désigné par une règle d'affectation. `ACCOUNT_CURRENCY_IN_USE` ne rend plus `details.site = reconciliationRule`. Accordé.
- ⚠️ **#1035** : un nom ou une description de compte bancaire comme « carte no 4111… » est refusé même si son début forme un IBAN norvégien ou belge (`400 CARD_NUMBER_NOT_ALLOWED`). Jamais un IBAN suisse. Accordé. **À montrer au Project Lead**, deux effets : un compte déjà enregistré avec un tel texte est refusé à sa prochaine modification ; un vrai IBAN danois, finlandais, féroïen ou groenlandais, écrit avec une espace après le code du pays et suivi de trois chiffres, peut l'être aussi dans un cas très rare.

### Ajouts, sans rupture, accordés

- **#1045** : `INVOICE_NOT_PDF_READY` porte `details { reason, field }`.
- **#2275** : `details.timeout` sur la facture d'un lot de rappels dont l'envoi a dépassé 45 secondes.
- **#2319** : `POST /payment-batches` rend `warnings[]`, les textes que la banque peut refuser.
- **#1260** : le refus d'un règlement groupé fournisseur porte `paymentBatchId`.
- **#1034** : `alreadyBooked.fullyMatchedCount`, un virement déjà rapproché de ses deux côtés.

### Autre effet

- **#921** : Kesh refuse de démarrer sur une base déjà installée dont la table de version a disparu. Accordé. **À montrer au Project Lead** : la condition écrite est plus étroite que la sienne. Kesh refuse seulement si la migration qui crée cette table, ou une plus récente, est notée réussie ; une installation neuve interrompue plus tôt peut donc reprendre.

## But

Écrire ce que le Project Lead a accordé sur les questions des Epics 122 à 125, et solder des défauts P2 à P4 des envois, des factures fournisseurs, du rapprochement et du champ de compte.

## Règles

- Une issue est relue au code avant toute correction ; une prémisse fausse ou déjà réglée se ferme sur preuve.
- Une réponse du Project Lead autorise le geste qu'elle décrit, rien de plus. Tout autre refus, code, route ou champ neuf devient une question.
- Kesh avertit, il ne bloque pas, sauf décision écrite.
- Chaque rupture de l'API a son propre commit.
- Chaque story ne joue que les tests de ses corrections. Le gate complet et l'E2E complet se jouent une fois, sur la réunion.

## Stories réunies

| Story | Corrigées | En partie, l'issue reste ouverte | À fermer, avec l'explication de la fiche | Sorties |
|---|---|---|---|---|
| 126-1 API, refus et codes | #1045, #1292, #2000, #2156 | — | #2020 (refusée ; écrite au guide de l'API) | — |
| 126-2 Envois, démarrage, sauvegarde et démonstration | #538, #921, #989, #2211, #2275, #2332 | #725 | — | — |
| 126-3 Factures fournisseurs et lots de paiement | #1258, #1260, #1811, #2212, #2319, #2337, #2338, #2342, #2343, #2347 | — | #2336 (déjà réglée) | — |
| 126-4 Rapprochement et banque | #579, #841, #1034, #1181, #1413, #1484, #1759, #1842 | #827 | #2344 (déjà réglée) | — |
| 126-5 Champ de compte, plan comptable et contacts | #276, #998, #1005, #1035, #1185, #1434, #2300 | #952 | #987, #1081 (déjà réglées) | — |

Soit **35 issues corrigées**, 3 en partie, 5 à fermer sans correction, aucune sortie : 43 issues.

**En partie, ce qui reste** :

- #725 : la récupération des cours de change attend encore sans limite, et la règle de rétention des sauvegardes automatiques est une question ;
- #827 : retrouver les paiements passés sur l'ancien compte, ce qui demanderait une migration ;
- #952 : `country: null` devient `CH` sans avis. Le corps sans `address`, second point de la fiche, rend maintenant `400` par #2156.

**Corrigées avec une limite** :

- #2347 : un compte archivé avant cette version, avec un lot en cours, n'est pas réparé ;
- #989 : le défaut est intermittent, son échec n'a pas été reproduit ;
- #1258 : aucune mesure sur une grande base ;
- #2211 : à travers le port publié d'un conteneur, l'outil ne nomme pas le processus.

## Questions en attente du Project Lead

- **#2156**, **#1035** et **#921** : les points « à montrer » ci-dessus. Écrits.
- **#2342** : donner dans la réponse de la facture le lot annulé qui la retient, au lieu de lire les lots un par un. Recommandé, sans urgence, champ d'API additif.
- **#2319** : rendre aussi `warnings[]` à la lecture d'un lot, pour montrer l'avis avant le téléchargement. Recommandé, champ d'API additif.
- **#2337** : une facture fournisseur sans aucune ligne, que seule l'API peut envoyer, rend encore `409 ILLEGAL_STATE_TRANSITION`. Rendre `400 VALIDATION_ERROR`, comme une facture client, est recommandé ; petite rupture.
- **#579** : ajouter `bankAccountId` au refus d'un règlement unitaire. Recommandé, champ d'API additif.
- **#987, ce qui reste** : le plan comptable pose encore un rôle débiteurs ou créanciers sur un compte lié à une banque, sans rien dire. Aucun compte n'est désigné à tort. Avertir à l'écran est recommandé.
- **#2347, en marge** : un lot annulé parce que son débit figure au relevé n'empêche pas d'archiver le compte ; ses factures ne se règlent alors plus par le rapprochement de ce compte. Avertir à l'archivage est recommandé.

## À relire en premier

- **Lecture des corps JSON** (`extractors.rs`, 126-1) : un seul extracteur pour toutes les routes, et un autre pour les cinq qui lisent des octets ; une garde tient la liste.
- **Repli des routes** (`lib.rs`, 126-1) : `/api` sort de l'application ; `/mcp` non servi reste indiscernable d'une route absente.
- **Envoi d'une facture par e-mail** (`invoice_email.rs`, 126-2) : le marquage et l'enregistrement d'un rappel sont rejoués sur interblocage, jamais l'envoi.
- **Refus de démarrer** (`version.rs`, 126-2) : une erreur ici arrête une installation. Base neuve, installation interrompue et base restaurée doivent démarrer.
- **Démonstration en une transaction** (`kesh-seed`, 126-2) : l'état de l'assistant est verrouillé en premier.
- **Archivage d'un compte bancaire** (126-3) : le compte se verrouille avant le décompte de ses lots.
- **Relevé précédent** (saisie d'un relevé, 126-4) : plusieurs relevés peuvent finir le même jour.
- **Annulations** (126-4, #1759) : la datation du jour disparaît de sept fonctions.
- **Champ de compte** (`AccountAutocomplete.svelte`, 126-4 et 126-5) : deux stories le changent ; il sert à toutes les saisies. Liste entière, ouverture au clic, cadre défilant de l'éclatement.

## Captures à prendre avant la release

- Facture client : avis durable « e-mail envoyé, non enregistré » ; règlement et solde à la date de la veille, refus de l'avant-veille.
- Rappels : compte rendu d'un lot avec un délai dépassé et une facture non tentée.
- Sauvegarde : « Une sauvegarde ou une restauration est déjà en cours ».
- Facture fournisseur : avis du lot annulé en haut et au-dessus de *Payer*, contrôle en cours.
- Lots de paiement : avis des signes à la création ; liste et fiche au rôle Consultation.
- Documents à traiter : QR-IBAN sans référence QR.
- Compte bancaire : avis au changement du compte lié, message de *Délier*, description de 61 caractères refusée.
- Plan comptable : avis des règles d'affectation au changement de devise, avis de classe et de rôle, groupe d'une autre classe.
- Réconciliation : virement déjà rapproché de ses deux côtés, confirmation de *Rejeter*, liste ouverte au panneau de l'écart.
- Éclatement : dix lignes, liste ouverte sur la dernière ; de même à 390 px.
- Nouvelle écriture : liste entière des comptes, ouverte sur le compte choisi.
- Contact : avis sous le nom et sous l'adresse.

## Dépendances

La publication de l'Epic 125 : fichiers communs du rapprochement, des comptes, des factures et des catalogues.
