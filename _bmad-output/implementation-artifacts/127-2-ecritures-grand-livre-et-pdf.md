# Story 127-2 : écritures, grand livre et PDF

Status: review

*Lot 6G de l'Epic 127, parti de `fc7cfeab2`. Ni migration, ni route, ni champ d'API. Les textes changent dans les quatre langues ensemble.*

## Issues

| § | Issue | Verdict |
|---|---|---|
| 1 | #2340 | corrigée |
| 2 | #2341 | corrigée |
| 3 | #1889 | corrigée, sauf le libellé de vente (question) |
| 4 | #2339 | corrigée |
| 5 | #2345 | corrigée, décision de Guy |
| 6 | #779 | corrigée |
| 7 | #2335 | corrigée |
| 8 | #2329 | corrigée |
| 9 | #2193 | mesurée : rien ne déborde, un essai le garde |
| 10 | #1211 | la part décidée est corrigée ; l'issue reste ouverte |

## 1. #2340 : la saisie et le rôle Consultation

« Nouvelle écriture », Ctrl+N et `?new=1` ne s'offrent plus qu'à l'Administrateur et au Comptable, comme au serveur. En Consultation, Ctrl+N est laissé au navigateur, sur toutes les pages, et le pied de page ne l'annonce plus.

## 2. #2341 : la liste vidée par un filtre

La liste dit « Aucune écriture ne correspond à ces filtres. » ; « Réinitialiser », au-dessus, les efface. Une borne de montant refusée n'est pas appliquée : elle ne compte pas comme un filtre. Le message suit la demande envoyée, non la saisie en cours.

Une adresse qui demande une page au-delà de la fin ouvre la dernière page.

## 3. #1889 : deux écritures n° 1

Dès que la société a plusieurs exercices, le nom de l'exercice est écrit sous le numéro. Le journal « OD » s'appelle « Opérations diverses » en français, partout où l'écran nomme un journal ; les trois autres langues le disaient déjà.

Le libellé d'une vente vient du modèle réglé dans les paramètres de facturation. En changer le défaut demande une migration : voir la question.

## 4. #2339 : l'écriture liée

La fiche lit l'écriture liée et en montre le numéro au journal, suivi de l'exercice s'il diffère. Si elle ne se lit pas, le lien reste, sans numéro.

Le panneau de réévaluation nommait les écritures passées par `#identifiant` : il lit chacune une fois et montre son numéro, ou « Écriture » si elle ne se lit pas.

## 5. #2345 : les attributs d'une transition TVA

Le bouton « Modifier les attributs » ne s'offre plus sur une écriture de transition TVA, même sous un exercice clos ou déjà contre-passée, ni sur sa contre-passation. Sur une contre-passation, il attend la lecture de l'écriture d'origine ; si elle échoue, il s'offre et le serveur juge, comme le dit le manuel. Les deux phrases qui ne servaient qu'à ce cas sont retirées. Rien ne change au serveur.

## 6. #779 : les lectures du grand livre

`generate` lit tout dans un instantané (`ReadSnapshot`), quel que soit le réglage du serveur. Les lignes sautées se lisent avec les seules colonnes du solde. Le décalage au-delà de la fin et le décalage négatif ont leur test. Les écritures du même jour et les trois exercices étaient déjà éprouvés.

## 7. #2335 : le PDF du grand livre

Les totaux d'un compte ne partent plus seuls sur la page suivante : « À reporter », le bandeau et « Report » les accompagnent. Une rupture d'exercice reste avec le mouvement qui la suit. Un compte sans mouvement tient entier sur une page.

## 8. #2329 : le PDF des dépenses d'un compte analytique

Le titre d'une section reste avec la ligne qui le suit.

## 9. #2193 : la fenêtre « Réévaluer les devises »

À 1440 × 900, avec un solde de 1'001'100 USD, la fenêtre ne défile pas en largeur ; le panneau, « Passer les écritures » et « Fermer » restent dedans. Aucun correctif : l'essai `fx-revaluation` garde la mesure. Le solde en devise porte les apostrophes des milliers. Une seule taille d'écran est mesurée.

## 10. #1211 : le nom d'un export cumulé

Sur un compte analytique sans date de début, le nom du fichier ne porte plus qu'une fois la date de fin. L'écran prend maintenant toujours le nom du serveur. Le changement est seul dans son commit.

## Essais joués

| Essai | Résultat |
|---|---|
| Vitest sans les correctifs (`journal-entries`, écran et fonctions) | 18 rouges, 1375 verts |
| Vitest avec (`shared`, `journal-entries`, `reports`) | 3336 verts, 161 fichiers |
| `npm run check`, `lint-i18n-ownership` | 0 erreur ; vert |
| Rust sans les correctifs, `kesh-report` | 5 rouges sur 208 |
| Rust avec, `kesh-report` | 207 verts sur 208, le dernier par une erreur de son essai ; essai corrigé, rejoué rouge sans et vert avec (158 verts, tout le PDF) |
| `project_reports_e2e` (2 tests) | 1 rouge sans, 2 verts avec |
| E2E `fx-revaluation` | 2 verts |

`clippy`, la suite complète et le PDF des manuels ne sont pas joués ici.

## Relecture du code, passe 1

1 MEDIUM et 7 LOW, tous corrigés dans la story : pied de page et raccourci selon le rôle, instantané, attente de l'écriture liée, essai rendu indépendant, message de liste vide, un seul geste pour effacer les filtres, textes en retard, numéros au panneau de réévaluation. Deux détails ajoutés : le solde en devise et la page au-delà de la fin.

| Essai de la relecture | Résultat |
|---|---|
| Vitest sans les corrections (5 fichiers) | 13 rouges, 271 verts |
| Vitest avec (`shared`, `fiscal-years`, `journal-entries`, cadre) | 2728 verts, 132 fichiers |
| `kesh-report`, une lecture rendue au pool | 1 rouge sur 16 |
| `kesh-report`, grand livre | 29 verts |
| E2E `fx-revaluation`, `mode-expert` | 4 verts |
| `npm run check`, `lint-i18n-ownership` | 0 erreur ; vert |

Passe ciblée sur ces corrections : 5 LOW, dont trois de ce lot, corrigés. Un numéro illisible se réessaie à la relecture de l'aperçu, quatre lectures au plus à la fois ; l'avis des gels attend l'origine d'une contre-passation ; deux commentaires recoupés. Essais : 3 rouges sans, 226 verts avec (5 fichiers).

## Captures à prendre

- Écritures, Consultation : liste sans « Nouvelle écriture ».
- Écritures : liste vidée par un filtre ; liste sur deux exercices.
- Fiche d'une contre-passation d'un autre exercice, avec « (Exercice 2025) ».
- Fiche d'une transition TVA, sans « Modifier les attributs ».

## Question

Le libellé d'une écriture de vente est « 2026-F-2026-0006 » par défaut. Faut-il un défaut « Facture F-2026-0006 — nom du client » (#1889) ?
(a) pour les nouvelles sociétés seulement ; (b) aussi pour celles qui ont gardé l'ancien défaut ; (c) laisser, le modèle se règle déjà aux paramètres.
Recommandation : (a), avec une migration du défaut, dans une autre story.

## Notes de version

- **Corrigé** — « Nouvelle écriture » et Ctrl+N ne s'offrent plus au rôle Consultation (#2340).
- **Corrigé** — Une liste d'écritures vidée par un filtre le dit (#2341).
- **Corrigé** — La liste des écritures montre l'exercice sous le numéro dès qu'il y en a plusieurs, et « OD » s'écrit « Opérations diverses » (#1889).
- **Corrigé** — La fiche d'une écriture contre-passée montre le numéro de l'écriture liée, et la réévaluation des devises celui des écritures passées, non leur identifiant (#2339).
- **Corrigé** — « Modifier les attributs » ne s'offre plus sur une écriture de transition TVA, que Kesh refusait de modifier (#2345).
- **Corrigé** — Le grand livre se lit d'un seul instantané : une écriture passée pendant la lecture ne fausse plus une page (#779).
- **Corrigé** — PDF du grand livre : les totaux d'un compte gardent son en-tête quand ils changent de page (#2335).
- **Corrigé** — PDF des dépenses par compte analytique : un titre ne reste plus seul au bas d'une page (#2329).
- ⚠️ **Modifié (API)** — `GET /reports/project-expenses/export` et `/reports/project-return/export`, en `mode=cumulative` sur un compte analytique sans date de début : le nom du fichier ne porte plus qu'une fois la date de fin (refs #1211).
