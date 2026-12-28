# Epic 124 — Nos défauts, vague 4 : listes, champs, réimputation, plan comptable, serveur MCP, gardes et E2E

*Composé le 2026-12-28.* Branche `epic/solde-v4`, posée sur l'Epic 123 (`epic/solde-v3`), lui-même sur les Epics 122 et 121.

**Release** : après celle de l'Epic 123, jamais avec lui ; relu et testé en entier à part. **Aucune migration, aucun changement de l'API.** Aucun montant ni aucune règle comptable ou de TVA ne change. Ni CHANGELOG ni PDF dans les stories.

**État de la réunion** : les sept stories de l'epic sont réunies (124-1, 124-2, 124-3, 124-5, 124-6, 124-7, 124-10). La 124-4 attend la release des loyers. Les duplications du serveur et des écrans (124-8 et 124-9) passent à l'Epic 125 (125-11 et 125-12).

## But

Solder des défauts anciens qui se voient à l'écran (liste coupée sans le dire, champ de choix muet pour un lecteur d'écran, réimputation après un conflit), la dette du serveur MCP, et celle des gardes et des E2E qui rougissent sans défaut.

## Règles

- Une issue est relue au code avant toute correction ; une prémisse fausse ou déjà réglée se ferme sur preuve.
- Une issue qui demande une migration, une règle comptable ou de TVA, un changement du contrat de l'API ou une décision de produit sort de l'epic, et sa question va au Project Lead.
- Chaque story ne joue que les tests de ses corrections. Le gate complet et l'E2E complet se jouent une fois, sur la réunion.

## Stories réunies

| Story | Corrigées | En partie, l'issue reste ouverte | Sans correctif de code | Sorties |
|---|---|---|---|---|
| 124-1 E2E instables | #1490, #1867, #2013, #2225 | #1791 | #478 (cause hors de Kesh), #498 et #1021 (cause non prouvée) | — |
| 124-2 Listes bornées et recherche | #1901, #2326, #2327 | #998 | — | #695, #913, #1525, #2079 |
| 124-3 Champs, adresses, accessibilité | #1239, #1935, #2245, #2247, #2300 | #952 | — | #1811, #2025 |
| 124-5 Réimputation et règlements groupés | #1211, #1215, #1218, #1259 | — | — | #1216, #1217, #1241, #1260 |
| 124-6 Plan comptable et lettrage | #286, #602, #1591, #1706 | — | — | #276, #1434, #1484, #1590 |
| 124-7 Dette du serveur MCP | #738, #749, #765, #768, #773, #781, #783, #786 | — | — | — |
| 124-10 API et gardes | #758, #1406, #2015 | #727 | #2191 (faite par la 123-4) | #1045, #2000, #2156 |

Soit **31 issues corrigées**, 4 en partie, 4 sans correctif, 17 sorties : 56 issues.

**En partie, ce qui reste** :

- #1791 : deux renvois à `/login` après une connexion acceptée, sans trace gardée ni cause prouvée ;
- #998 : la liste du champ de compte dit qu'elle est coupée ; elle ne montre toujours que vingt comptes ;
- #952 : un contact accepte toujours un caractère que la QR-facture refuse ;
- #727 : quatorze gardes lisent encore le code par leurs propres moyens (liste à la fiche 124-10).

**Corrigées avec une limite** :

- #1239 : *Entrée* sur un clavier virtuel n'a pas été vérifiée sur un appareil Android ;
- #749 : le total et la page viennent du même instant, sauf pour une recherche par mots ;
- #1211 : un rapport cumulé sans date de début garde un nom de fichier sans période.

## Raccords de la réunion

- Page des règles d'affectation : une règle archivée, désactivée ou réactivée montre son état neuf même si la relecture échoue, et le message le dit (même remède que la liste des profils bancaires, 124-2). Un échec de lecture des comptes reste dit d'une page à l'autre, et *Modifier* reste grisé tant que la page affichée n'est pas relue.
- Champ de contact : la description du champ porte à la fois son erreur (124-3) et l'avis de liste coupée (124-2).
- Capture des traces des tests de l'API (124-7) : déclarée une seule fois, le même fichier chargé deux fois étant refusé par clippy.
- Gardes et inventaires relevés après la dernière fusion.

## Story attendue

| Story | Issues du lot |
|---|---|
| 124-4 QR-facture et PDF, après la release des loyers | #943, #956, #1203, #1204, #1234, #1428, #2179, #2298 |

## Questions en attente du Project Lead

Le détail et les options sont dans la fiche de chaque story.

- **#998** : dérouler la liste entière des comptes au lieu de vingt. Recommandé.
- **#695** : atteindre les transactions au-delà de cinq cents par un curseur facultatif (date et `id`, ajout à l'API). Recommandé.
- **#2079** : une borne de longueur à la recherche des contacts. Recommandé : ne rien changer.
- **#913** : fermer sans changement. Recommandé.
- **#1525** : barres de pagination restantes et anti-rebond, une refonte à part.
- **#952** : avertir quand un contact porte un caractère que la QR-facture refuse. Recommandé.
- **#1811** : signaler, sans refuser, un QR-IBAN sans référence QR. Recommandé.
- **#2025** : contraindre le pays en base, avec une autre migration.
- **#1216** : garder la documentation. Recommandé.
- **#1217** : un champ de réponse qui signale l'écart (ajout à l'API), avec une phrase dans la fenêtre. Recommandé.
- **#1241** : compléter la phrase du refus, sans changement d'API. Recommandé.
- **#1260** : ajouter `paymentBatchId` au refus d'un règlement groupé (ajout à l'API). Recommandé.
- **#1211** : ne mettre que la date de fin au nom de fichier d'un rapport cumulé sans date de début (le nom reçu par un client de l'API change). Recommandé.
- **#1484** : lever le refus d'une devise sur un compte désigné par une règle, et avertir que la règle ne servira plus aux transactions en francs. Recommandé.
- **#1590** : garder la limite écrite au manuel. Recommandé.
- **#276** : garder à l'actif, et avertir quand un rôle de fonds propres est posé sur un compte d'actif. Recommandé.
- **#1434** : avertir quand la classe du numéro diffère de celle du parent. Recommandé.
- **#2000** : `404` en JSON pour toute route `/api/` absente, au lieu de `200` et de la page de l'application. Recommandé, rupture de l'API.
- **#2156** : `400 VALIDATION_ERROR` en JSON pour un corps refusé, au lieu de `422` en texte. Recommandé, rupture de l'API, à grouper avec #2000.
- **#1045** : `details.reason` et `field` typés, dans une story à part. Recommandé.

## À relire en premier

- **Verrous du lettrage et des écritures** (`letterings.rs`, `journal_entries.rs`, `line_attributes.rs`, `fx_revaluation.rs`, 124-6) : le parcours des lectures verrouillantes est forcé ; les prédicats ne changent pas.
- **Ordre des verrous d'exercice** (`journal_entries`, 124-5) : les exercices intermédiaires se verrouillent un par un, par date.
- **Issue d'un `COMMIT` perdu** (envois et prompts du serveur MCP, 124-7) : Kesh relit la base avant de répondre.
- **Total et page d'une seule vue** (124-7) : dix listes lisent dans une transaction.
- **Champs de contact et de compte** (`ContactPicker.svelte`, `AccountAutocomplete.svelte`, 124-2 et 124-3) : deux stories les changent ; clavier, lecteur d'écran et avis de liste coupée.
- **Balayeur commun des gardes** (`crates/kesh-db/tests/lexique/`, 124-10) : une vingtaine de gardes en dépendent.

## Dépendances

La publication de l'Epic 123 : fichiers communs des comptes, des règles d'affectation, du serveur MCP et des catalogues. Pour la 124-4, la release des loyers, qui change les mêmes fichiers de la QR-facture et des PDF.
