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
- #998 : la liste du champ de compte dit qu'elle est coupée ; elle ne montre toujours que vingt comptes (liste entière : 126-5) ;
- #952 : un contact accepte toujours un caractère que la QR-facture refuse (avis : 126-5) ;
- #727 : quatorze gardes lisent encore le code par leurs propres moyens (liste à la fiche 124-10).

**Corrigées avec une limite** :

- #1239 : *Entrée* sur un clavier virtuel n'a pas été vérifiée sur un appareil Android ;
- #749 : le total et la page viennent du même instant, sauf pour une recherche par mots ;
- #1211 : un rapport cumulé sans date de début garde un nom de fichier sans période (nom du serveur : 127-2). **Reste ouverte** sur réponse du Project Lead : ne pas la fermer à la livraison.

## Raccords de la réunion

- Page des règles d'affectation : une règle archivée, désactivée ou réactivée montre son état neuf même si la relecture échoue, et le message le dit (même remède que la liste des profils bancaires, 124-2). Un échec de lecture des comptes reste dit d'une page à l'autre, et *Modifier* reste grisé tant que la page affichée n'est pas relue.
- Champ de contact : la description du champ porte à la fois son erreur (124-3) et l'avis de liste coupée (124-2).
- Capture des traces des tests de l'API (124-7) : déclarée une seule fois, le même fichier chargé deux fois étant refusé par clippy.
- Gardes et inventaires relevés après la dernière fusion.

## Story attendue

| Story | Issues du lot |
|---|---|
| 124-4 QR-facture et PDF, après la release des loyers | #943, #956, #1203, #1204, #1234, #1428, #2179, #2298 |

## Réponses du Project Lead (2026-12-29)

**Accordées, écrites dans une story suivante**

| Issue | Réponse | Story |
|---|---|---|
| #2000 | `404` en JSON pour toute route `/api/` absente ⚠️ | 126-1 |
| #2156 | `400 VALIDATION_ERROR` en JSON pour un corps refusé ⚠️ | 126-1 |
| #1045 | `details.reason` et `field` | 126-1 |
| #1260 | `paymentBatchId` au refus d'un règlement groupé | 126-3 |
| #1811 | signaler un QR-IBAN sans référence QR, sans refuser | 126-3 |
| #1484 | lever le refus et avertir ⚠️ | 126-4 |
| #276 | garder à l'actif et avertir à la pose du rôle | 126-5 |
| #1434 | avertir d'une classe différente de celle du parent | 126-5 |
| #998 | la liste entière des comptes, défilante | 126-5 |
| #952 | avertir, contacts seulement ; l'issue reste ouverte | 126-5 |
| #2300 | le champ de compte s'ouvre comme celui de contact : clic, frappe ou flèche, jamais au seul focus | 126-5 |
| #1241 | compléter la phrase du refus | 127-1 |
| #1211 | la date de fin écrite une fois ⚠️ ; l'issue reste ouverte | 127-2 |

**Accordée pour plus tard** : #2025, avec une prochaine migration.

**Refusées**

- **#1217** : pas de champ d'écart ; un bouton toujours actif à la place. Écrit par la 127-3.
- **#695** : pas de curseur, rien ne change.

**La documentation suffit** : #1216, #1590.

**À fermer** : #913. **Reste ouverte sans changement** : #2079.

**Sans question posée** : #1525 (barres de pagination restantes et anti-rebond), une refonte à part.

## À relire en premier

- **Verrous du lettrage et des écritures** (`letterings.rs`, `journal_entries.rs`, `line_attributes.rs`, `fx_revaluation.rs`, 124-6) : le parcours des lectures verrouillantes est forcé ; les prédicats ne changent pas.
- **Ordre des verrous d'exercice** (`journal_entries`, 124-5) : les exercices intermédiaires se verrouillent un par un, par date.
- **Issue d'un `COMMIT` perdu** (envois et prompts du serveur MCP, 124-7) : Kesh relit la base avant de répondre.
- **Total et page d'une seule vue** (124-7) : dix listes lisent dans une transaction.
- **Champs de contact et de compte** (`ContactPicker.svelte`, `AccountAutocomplete.svelte`, 124-2 et 124-3) : deux stories les changent ; clavier, lecteur d'écran et avis de liste coupée.
- **Balayeur commun des gardes** (`crates/kesh-db/tests/lexique/`, 124-10) : une vingtaine de gardes en dépendent.

## Dépendances

La publication de l'Epic 123 : fichiers communs des comptes, des règles d'affectation, du serveur MCP et des catalogues. Pour la 124-4, la release des loyers, qui change les mêmes fichiers de la QR-facture et des PDF.
