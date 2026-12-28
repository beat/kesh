# Story 125-12 : duplications d'écran et écarts à la charte (lot 4I)

Status: review

Huit issues, code lu à `79385de6c`. Rien ne change au serveur : ni migration, ni route, ni champ d'API. Aucun texte neuf.

## Issues

| Issue | Verdict | Se ferme entière |
|---|---|---|
| #1519 | corrigée : une seule règle des décimales | oui ; la notation du règlement groupé est une question |
| #1526 | sans changement | après la question |
| #1527 | corrigée pour les quatre sections semblables | oui |
| #1528 | corrigée pour la zone d'erreur | oui |
| #1532 | sort du lot | non |
| #2277 | mise en forme corrigée | après la question (fenêtre ou page) |
| #2278 | mise en forme corrigée | après la question (gestes de ligne) ; pagination : #695 |
| #2280 | mise en forme corrigée | après la question (fenêtre ou page) |

## #1519 : les montants

La règle « deux décimales, quatre s'il y a une fraction de centime » était écrite dans cinq fichiers : postes ouverts, factures, articles, soldes d'ouverture, graphiques de l'accueil. Elle l'est une fois, dans `amount-format.ts` (`exactDecimals`, `formatExact`). Aucun montant ne change. Une copie reste dans le tableau du formulaire de TVA, où elle choisit entre deux formats.

`formatChfExact` suit une autre règle (de deux à quatre décimales) et reste.

## #1526 : les fenêtres de confirmation

Trois blocs seulement sont les mêmes : archiver un contact, archiver un produit, conflit d'un produit. Les autres diffèrent par le pied, les verrous pendant l'envoi ou la description. Un composant pour trois blocs coûterait plus qu'il ne retire.

## #1527 : les rapports

`AccountBalancesSection.svelte` rend Actifs, Passifs, Produits et Charges, à plat ou groupés. Le bilan atténue les comptes archivés, le compte de résultat non : la différence est gardée et testée.

Restent à part : les fonds propres (sous-titres et lignes calculées), la balance, le journal et le grand livre (autres colonnes), la cellule de montant et le message vide (une à trois lignes).

## #1528 : les écrans voisins

`AuthErrorZone.svelte` sert la connexion, l'installation, le mot de passe oublié et le nouveau mot de passe. Textes, identifiants et icônes sont ceux d'avant ; un refus de saisie montre toujours un triangle à l'installation et une croix au nouveau mot de passe.

Restent à part : factures et échéancier (valeurs par défaut et branches différentes), envoi et rappel (textes et états différents), fenêtres du rapprochement (seuls les imports se ressemblent).

## #1532 : les onglets

Kesh n'a pas de composant d'onglets : quatre barres sont écrites à la main, avec quatre comportements. La charte prévoit `NavTabs`. Constat en passant : à l'écran des modèles d'e-mail, les langues non choisies ne s'atteignent pas au clavier (`tabindex="-1"`, sans flèches).

## #2277 : la fenêtre de règlement

- Champs et listes communs ; l'erreur s'affiche sous son champ, au lieu d'un bandeau.
- Le montant est à droite. À la sortie du champ, un montant clair prend deux décimales ; un montant ambigu ou trop précis reste tel que saisi. Le serveur reçoit donc `1250.00` là où il recevait `1250`, la même valeur.
- Le refus du serveur est un avis d'erreur, en tête de la fenêtre. Le bouton dit « Enregistrement… » pendant l'envoi (texte existant).
- *Enregistrer* reste inactif tant que la saisie est refusée, comme avant. La date relève de #1897.

## #2278 : les propositions de rapprochement

Tableau, étiquettes et liste vide communs ; couleurs de la charte. « Règle » et « Facture fournisseur » deviennent grises, comme l'étiquette de TVA. Le score garde ses trois couleurs. Le filet passe sous la dernière ligne d'une transaction, panneau et avertissement compris.

## #2280 : le règlement groupé

Les deux tableaux et le champ de recherche sont les composants communs. Le compte de l'écart garde son propre message d'erreur, qui porte un repère de test que le champ commun n'a pas.

## Questions

1. **#1519** : la fenêtre du règlement groupé écrit `1234.50`, le reste de Kesh `1’234.50`. L'aligner sur la charte (recommandé), ou garder la notation sans séparateur (D8) ?
2. **#1526** : les fenêtres de contacts et de produits n'ont pas le pied gris des autres. Les aligner, ce qui permettrait un composant pour huit fenêtres environ (recommandé), ou fermer l'issue ?
3. **#1527** : un compte archivé est atténué au bilan, pas au compte de résultat. L'atténuer aussi au résultat (recommandé), ou garder l'écart ?
4. **#2277, #2280** : la charte veut une page pour une saisie à plusieurs lignes. Garder les fenêtres jusqu'au chantier de la charte (recommandé), ou en faire des pages maintenant ?
5. **#2278** : chaque ligne a jusqu'à quatre boutons en texte. Les garder visibles (recommandé, ce sont des gestes rares), ou les réunir dans un menu ?

## Essais

- Vitest, dossiers des écrans touchés et composants communs, avant les commits : un premier passage de 5287 tests, dix échecs. Cinq venaient de la story (inventaires, compteur de textes, espacement et erreurs de la fenêtre) et ont été adaptés ; les fichiers concernés ont repassé (94 fichiers, 1940 tests), puis ceux des montants.
- **Trois gardes échouent déjà à `79385de6c`**, vérifié sur une copie de ce commit, et ne sont pas touchées ici : `gardes-assertions` (`BankProfileList.test.ts` cherche un nombre nu), `i18n-libelle-en-dur` (320 au lieu de 319, deux tests), `i18n-repli-divergent-actif` (96 textes `mcp-prompts` au lieu de 94).
- `npm run check` : 0 erreur. `npm run lint-i18n-ownership` : passé.
- Playwright, parcours touchés seulement, à `c92812602` : 136 passés, aucun échec. Depuis, un seul changement : la taille d'un libellé du règlement groupé, avec les tests de cette fenêtre rejoués.
- Ni gate complet ni E2E complet.

## Captures à prendre

Les parcours joués en ont déjà pris une partie : règlement (montant ambigu, refus du serveur), propositions avec règle, règlement groupé, rapports. Restent surtout les états d'erreur et d'envoi.

- Règlement d'une facture : fenêtre ouverte ; montant `1.250` (erreur sous le champ) ; date avant la facture ; refus du serveur ; envoi en cours.
- `/reconciliation` : liste avec une règle, une facture fournisseur et les trois scores ; ligne « déjà comptabilisée » ; panneau de l'écart ouvert ; échec partiel ; liste vide.
- Règlement groupé : résultats, factures imputées, compte de l'écart avec et sans erreur.
- `/reports` : bilan et compte de résultat, à plat et groupés, avec un compte archivé.
- Connexion refusée, installation refusée, mot de passe oublié sans réseau, nouveau mot de passe refusé.

## Notes de version

- La fenêtre de règlement d'une facture affiche l'erreur sous le champ concerné et complète le montant à deux décimales.
- La liste des propositions de rapprochement et le règlement groupé prennent la présentation des autres tableaux de Kesh.
