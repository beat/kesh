# Epic 125 — Nos défauts, vague 5 : TVA, outillage, imports, multi-devises, prestataires, pièces, rapports et revues de la 0.17

*Composé le 2026-12-28.* Branche `epic/solde-v5`, posée sur l'Epic 124 (`epic/solde-v4`), lui-même sur l'Epic 123.

**Release** : après celle de l'Epic 124, jamais avec lui ; relu et testé en entier à part. **Aucune migration.** Aucun montant ni aucune règle comptable ou de TVA ne change. Ni CHANGELOG ni PDF dans les stories.

**État de la réunion** : treize stories sont réunies, la 125-13 comprise. La tête de l'Epic 124 est reprise à `1c6e5a88b`, Epic 123 corrigé compris (sauvegarde automatique, réponses sans corps). Gate et E2E complets restent à jouer sur cette tête.

## ⚠️ Changement de l'API

À mettre dans les notes de version. **Accordé par le Project Lead le 2026-12-29.**

- **#923** : `addressCountryKnown`, sur la fiche d'un contact, rend `false` pour un code pays enregistré en minuscules (`ch`), comme pour tout code inconnu. Il rendait `true`. Kesh range les codes en majuscules : seule une donnée ancienne, ou posée en base à la main, est touchée. Le PDF refuse déjà ce code : l'avis dit maintenant la même chose que lui.

Sans changement de contrat, mais visible d'un client :

- **#1310** : une conversion entre devises ou une ventilation aux montants démesurés rend un refus existant, au lieu d'interrompre la requête.
- **#1494** : une facture modifiée pendant sa validation est jugée sur ses lignes relues ; le refus du PDF est celui qui existait.
- **#862, #1704, #1707** : le texte de quelques refus change (IBAN, numéro IDE, compte de groupe, réactivation d'un compte) ; les codes ne changent pas.

## But

Solder des défauts anciens, de toute origine : tests manquants, outillage de release, imports, écrans des rapports, et les constats laissés par les revues de la 0.17.

## Règles

- Une issue est relue au code avant toute correction ; une prémisse fausse ou déjà réglée se ferme sur preuve.
- Une issue qui demande une migration, une règle comptable ou de TVA, un changement du contrat de l'API ou une décision de produit sort de l'epic, et sa question va au Project Lead.
- Chaque story ne joue que les tests de ses corrections. Le gate complet et l'E2E complet se jouent une fois, sur la réunion.

## Stories réunies

| Story | Corrigées | En partie, l'issue reste ouverte | À fermer sans correction, avec l'explication de la fiche | Sorties |
|---|---|---|---|---|
| 125-1 Tests et avis de la TVA | #2143, #2144, #2146, #2147, #2149, #2151, #2154 | — | #2150 (une phrase au guide de l'API) | — |
| 125-2 Recette de montée et outillage | #1444, #1445, #1506 | #699, #1968 | #310, #1941 | #1446 |
| 125-3 Import de pièces et de relevés | #820, #837, #855, #856, #857, #860 | #841 | — | #858 |
| 125-4 Multi-devises, reste | #1279, #1300, #1310, #1322 | — | #1287, #1304 (mesuré) | #1292, #1379 |
| 125-5 Prestataires, reste | #1478, #1479, #1494, #1536, #1557, #1571 | — | #1617, #1621 (limite écrite au manuel) | — |
| 125-6 Pièces et PDF d'origine | #1497, #1730, #2314 | — | #1738 (mesuré) | #2286, #2315, #2316 |
| 125-7 Accueil, rapports et saisie | #937, #992, #995, #1728, #1729 | — | #1035 (limite écrite), #1070 | — |
| 125-8 Revues de la 0.17, premier groupe | #833, #836, #839, #843, #845, #862, #892 | #893 | — | — |
| 125-9 Revues de la 0.17, second groupe | #740, #799, #801, #914 | #919, #921, #923 | — | #788 |
| 125-10 Messages et petits composants | #1202, #1704, #1707, #1768, #1774, #1790, #1829 | — | #1871 | — |
| 125-11 Duplications du serveur | #1513, #1515, #1516, #1517, #1522, #1523, #1529 | #1520 | — | — |
| 125-12 Duplications et charte des écrans | #1519, #1527, #1528 | #1526, #1532, #2277, #2278, #2280 | — | — |
| 125-13 Présentation vue aux captures | sans issue : six défauts d'affichage | — | — | — |
| 125-14 Échecs connus de la suite Playwright | #97 | — | — | — |
| 125-15 Derniers points accordés | #1519, #1526, #1527, et trois points sans issue | — | — | — |

*La 125-14 et la 125-15, ajoutées le 2026-12-29, ne sont pas comptées dans les totaux ci-dessous.*

Soit **62 issues corrigées**, 13 en partie, 11 à fermer sans correction, 8 sorties : 94 issues.

**125-11** : aucun comportement, texte ni contrat d'API ne change, et rien n'entre dans les notes de version. Les copies laissées, et pourquoi, sont dans sa fiche.

**#1871 se ferme sans changement.** Le contrôle des réglages avant l'envoi d'une facture protège le code TVA d'une ligne sans compte. Il avait été retiré au début de la story ; il est rétabli. Le premier commit de la story (`c3d1f1f9a`) dit encore le contraire : ne pas le reprendre dans les notes de version.

**En partie, ce qui reste** :

- #699, #1968 : recréer le conteneur de développement, ce qui efface toutes ses bases ;
- #841 : la suite de deux relevés qui partagent un jour (accordée, écrite par la 126-4) ;
- #893 : le même fichier importé en même temps sur deux comptes (laissé ainsi, l'issue reste ouverte) ;
- #919 : la partie navigateur, et l'essai d'un effacement en échec au démarrage ;
- #921 : une base sans sa table de version (accordée, écrite par la 126-2) ;
- #1520 : des règles de pagination différentes d'une liste à l'autre (question) ;
- #1526 : rien n'a changé ; elle dépend d'une question ;
- #1532 : un composant d'onglets commun ;
- #2277 : l'erreur se calcule encore à la frappe (FO3), et une question ;
- #2278, #2280 : la mise en forme est faite, reste une question ;
- #923 : `role="status"` et contraste de l'avis du pays, nom et coût du crochet du pool.

**Sorties, la raison** : #1446 (demande des conteneurs), #858 et #2316 (route neuve), #2315 (champ et paramètre d'API), #1292 (code d'erreur rendu), #1379 (refus neuf), #2286 (effacement de fichiers), #788 (point 3, sans lot).

## Réponses du Project Lead (2026-12-29)

**Accordée, écrite dans cet epic** : #923, le changement de `addressCountryKnown`.

**Accordées, écrites dans une story suivante**

| Issue | Réponse | Story |
|---|---|---|
| #1292 | le refus nomme le compte et sa devise ⚠️ | 126-1 |
| #921 | refuser de démarrer sans table de version sur une base déjà migrée | 126-2 |
| #841 | **comparer** les soldes de deux relevés qui partagent un jour ; l'avertissement se confirme ⚠️ (cet epic recommandait de ne rien comparer) | 126-4 |
| #1035 | refuser aussi « carte no » suivi d'un numéro de carte, jamais un IBAN suisse ⚠️ ; l'issue, donnée « à fermer » ci-dessus, est donc corrigée | 126-5 |
| #2315 | une marque et un filtre « Original manquant » | 127-1 |
| #2316 | un bouton pour retirer un PDF d'origine | 127-1 |

**Accordée, pas encore écrite** : #2286, ne rien effacer du disque et le dire au manuel. La phrase manque au manuel.

**Refusées**

- **#858** : pas de bouton « Relire le code QR ».
- **#1871, en marge** : pas d'avertissement à la validation ; une phrase au manuel, écrite par la 127-3.

**À fermer** : #1287 (non reproduite), #1304, #1871 ; #1379, les demandes de cours ne se limitent pas.

**Reste ouverte sans changement** : #893.

**Encore sans réponse**

- **125-11, trouvé en route** : une transaction dont le rapprochement avait été rejeté garde la date du rejet quand une facture client, une facture fournisseur ou un versement groupé la rapproche ; les autres gestes l'effacent. L'effacer partout est recommandé.
- **#1520** : articles et factures refusent une page trop grande (`400`), les autres listes la ramènent au plafond. Ne rien changer et l'écrire au guide de l'API est recommandé.
- **#1519** : le règlement groupé écrit `1234.50`, le reste de Kesh `1’234.50`. L'aligner est recommandé ; #1519 se ferme dans les deux cas.
- **#1526** : donner aux fenêtres de contacts et de produits le pied gris des autres. Recommandé ; sinon, fermer l'issue.
- **#1527** : un compte archivé est atténué au bilan, pas au compte de résultat. L'atténuer aussi au résultat est recommandé ; #1527 se ferme dans les deux cas.
- **#2280** : la charte veut une page pour une saisie à plusieurs lignes. Garder la fenêtre jusqu'au chantier de la charte est recommandé.
- **125-13, postes ouverts** : le motif d'une ligne sans case ne se lit qu'au survol. Ajouter trois textes courts est recommandé.
- **125-14, bannière de démonstration** : le bouton de réinitialisation s'offre même quand le serveur le refuse toujours. Le masquer est recommandé ; il y faut un champ d'API.

**Repris ailleurs** : #2277 et #2278 passent à la release des loyers. **125-13, espace insécable** : la 127-3 l'écrit pour les guillemets du dictionnaire de l'écran, en français (#1086).

## À relire en premier

- **Règle de l'exercice proposé** (`defaultFiscalYearId`, 125-7) : celui du jour, sinon le dernier terminé, sinon le prochain. Elle vaut pour les rapports, les liens de compte et la revue des prestataires. La page des cours de change garde sa propre règle (sinon le plus récent des exercices multi-devises).
- **Lignes relues à la validation d'une facture** (`invoices.rs`, 125-5) : le contrôle du PDF se joue dans la transaction.
- **Analyse des imports hors du fil du serveur** (`util::hors_du_fil`, 125-3).
- **Rapports par compte analytique dans l'adresse** (`reports/+page.svelte`, 125-7).
- **Contrôles d'une proposition et écriture du lien** (`routes/reconciliation.rs`, `reconciliation_link.rs`, 125-11) : mêmes refus, dans le même ordre, sous les mêmes verrous.
- **Justificatifs d'une transition de TVA après une restauration** (`kesh-report/src/documents.rs`, 125-6) : un document n'est écarté que sur deux signes ensemble.
- **Issue inconnue d'un envoi au rapprochement** (`modal-guards.ts` et trois fenêtres) : après une coupure, la fenêtre le dit et la liste se relit à la fermeture.
- **Tableau des propositions sans cadre défilant** (`Table.Root scroll={false}`, 125-12) : avec le cadre, la liste ouverte sur la dernière ligne était coupée.

## Avant la release

- Jouer la recette de montée depuis une image publiée : son script a changé (125-2) et n'a pas encore tourné en vrai.
- Vérifier l'étape neuve de la CI, `scripts/tests-pdfium.sh`, au premier passage (125-1).
- Prendre les captures de la 125-12, listées dans sa fiche.

## Dépendances

La publication de l'Epic 124 : fichiers communs de la TVA, des comptes, du rapprochement, des rapports et des catalogues.
