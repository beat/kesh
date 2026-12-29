# Epic 127 — Nos défauts, vague 7 : factures clients, écritures, grand livre, PDF et outillage

*Composé le 2026-12-29.* Branche `epic/solde-v7`, posée sur l'Epic 126 (`epic/solde-v6`), lui-même sur l'Epic 125.

**Release** : après celle de l'Epic 126, jamais avec lui ; relu et testé en entier à part. **Aucune migration.** Aucun montant ni aucune règle comptable ou de TVA ne change. Ni CHANGELOG ni PDF dans les stories.

**État de la réunion** : les trois stories sont réunies. Gate et E2E complets restent à jouer sur cette tête.

## ⚠️ Changement de l'API

À mettre en tête des notes de version. Accords du Project Lead du 2026-12-29, sauf ce qui est marqué « à montrer au Project Lead ».

- ⚠️ **#1211** : `GET /reports/project-expenses/export` et `GET /reports/project-return/export`, en `mode=cumulative` sur un compte analytique sans date de début : le nom du fichier ne porte plus qu'une fois la date de fin. Accordé.

### Ajouts, sans rupture

- **#2315** : `GET /invoices` porte `originalPdfMissing` et l'accepte comme filtre. Accordé.
- **#2316** : route neuve `DELETE /invoices/{id}/original-pdf`, pour une facture créée dans Kesh et jamais envoyée par e-mail. Accordée. **À montrer au Project Lead** : le code neuf `409 INVOICE_CREATED_AS_EXTERNAL`, pour une facture émise ailleurs ; un rappel envoyé par e-mail n'empêche pas le retrait ; le retrait passe aussi quand l'ancien PDF de Kesh est perdu ou altéré.

### Autres effets

- **#794**, serveur MCP : une demande de prompt sans nom, ou aux paramètres mal formés, entre au journal d'audit. **À montrer au Project Lead** : si ce journal ne peut pas s'écrire, elle rend l'erreur interne `-32603` au lieu de `-32602`, comme toute autre demande de prompt.
- **#1086** : en français, les textes que le serveur donne à l'écran portent une espace insécable à l'intérieur des guillemets.

## But

Écrire ce que le Project Lead a accordé sur les factures sans leur PDF d'origine et les comptes analytiques, et solder des défauts P2 à P4 des écritures, du grand livre, des PDF et de l'outillage de test.

## Règles

- Une issue est relue au code avant toute correction ; une prémisse fausse ou déjà réglée se ferme sur preuve.
- Une réponse du Project Lead autorise le geste qu'elle décrit, rien de plus. Tout autre refus, code, route ou champ neuf devient une question.
- Kesh avertit, il ne bloque pas, sauf décision écrite.
- Chaque rupture de l'API a son propre commit.
- Chaque story ne joue que les tests de ses corrections. Le gate complet et l'E2E complet se jouent une fois, sur la réunion.

## Stories réunies

| Story | Corrigées | En partie, l'issue reste ouverte | À fermer, avec l'explication de la fiche | Sorties |
|---|---|---|---|---|
| 127-1 Factures clients | #1119, #1190, #1241, #1928, #2036 (au manuel), #2140, #2315, #2316 | — | — | — |
| 127-2 Écritures, grand livre et PDF | #779, #1889, #2329, #2335, #2339, #2340, #2341, #2345 | #1211 | #2193 (mesurée : rien ne déborde, un essai le garde) | — |
| 127-3 Outillage, gardes et textes | #794, #1138, #1217, #2031, #2323 | #549, #1086, #2222 | #912 (limites écrites au manuel) | — |

Soit **21 issues corrigées**, 4 en partie, 2 à fermer sans correction, aucune sortie : 27 issues.

La 127-3 écrit aussi au manuel, sans issue, qu'une ligne sans compte garde son code TVA quand le compte de produit par défaut change.

**En partie, ce qui reste** :

- #1211 : gardée ouverte par le Project Lead ; seul le nom du fichier était accordé ;
- #549 : 42 fichiers de tests gardent leur propre copie du jeton ;
- #1086 : les textes que le serveur compose lui-même (erreurs, PDF, courriels, exports), les textes de repli et les autres langues ;
- #2222 : la garde ne lit que les catalogues (question).

**Corrigées avec une limite** :

- #2316 : un retrait pendant un envoi en cours passe ; ni le retrait ni le remplacement ne nomment l'original visé ; la piste d'audit se lit dans l'ordre des dates ;
- #1889 : le libellé d'une vente reste celui du modèle réglé (question) ;
- #794 : le point 7 est une question ;
- #2323 : la garde ne lit pas l'allemand, et laisse passer un nom en minuscules ou en début de phrase ; le manuel d'administration nomme encore des programmes tiers.

## Questions en attente du Project Lead

- **#2316** et **#794** : les points « à montrer » ci-dessus. Écrits.
- **#1889** : le libellé d'une vente est « 2026-F-2026-0006 » par défaut. Un défaut « Facture F-2026-0006 — nom du client », pour les nouvelles sociétés seulement, est recommandé, avec une prochaine migration.
- **#2222** : un nom de banque cité en exemple dans un manuel, un test ou un commentaire doit-il être fictif ? Garder la garde aux seuls catalogues est recommandé.
- **#794, point 7** : une proposition de prompt peut attendre jusqu'à 50 secondes le verrou de la société. Laisser ainsi est recommandé.

## À relire en premier

- **Retrait d'un PDF d'origine** (`invoice_original_pdf.rs`, 127-1) : quel ancien PDF de Kesh revient se lit dans la piste d'audit ; dans le doute, aucun. Une erreur montrerait un PDF d'autres montants.
- **Envoi du formulaire de facture** (`InvoiceForm.svelte`, 127-1) : tout se contrôle de nouveau après les attentes.
- **Chiffre de contrôle de la QR-facture** (`kesh-qrbill`, 127-1) : le calcul passe à `kesh-core` ; aucun résultat ne doit changer.
- **Grand livre en un instantané** (`general_ledger.rs`, 127-2) : page et export lisent par la même fonction.
- **PDF du grand livre et des dépenses** (`kesh-report`, 127-2) : sauts de page.
- **Gestes selon le rôle** (cadre et liste des écritures, 127-2) : Ctrl+N rendu au navigateur en Consultation.
- **Espaces insécables du dictionnaire** (`I18nBundle::all_messages`, 127-3) : tout texte français de l'écran y passe.
- **Harnais commun des tests** (`tests/common/harnais.rs`, 127-3) : 25 fichiers en dépendent.

## Captures à prendre avant la release

- Factures : pastille *Original manquant* et filtre *PDF d'origine*.
- Facture : *Retirer le PDF d'origine*, sa confirmation, puis l'avis quand aucun ancien PDF n'est repris.
- Facture : colonne « Total HT », au formulaire et sur la fiche.
- Facture, *Changer le compte analytique* : *Enregistrer* actif à l'ouverture, puis « Rien à changer ».
- Écritures : liste au rôle Consultation, liste vidée par un filtre, liste sur deux exercices.
- Fiche d'une contre-passation d'un autre exercice ; fiche d'une transition TVA, sans « Modifier les attributs ».
- Réévaluation des devises : numéros des écritures passées.
- Serveur MCP : introduction, « Ce que le filtre ne garantit pas », notice d'une clé neuve.

## Dépendances

La publication de l'Epic 126 : fichiers communs des factures, du rapprochement, des gardes et des catalogues.
