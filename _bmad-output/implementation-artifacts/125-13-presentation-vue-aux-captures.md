# Story 125-13 : présentation vue aux captures (lot 5K)

Status: review

Neuf défauts d'affichage, vus sur les captures des Epics 121 et 122. Code lu à `b86b42756`. Rien ne change au serveur : ni migration, ni route, ni champ d'API. Aucune issue n'est ouverte pour eux.

## Défauts

| N° | Défaut | Verdict |
|---|---|---|
| 1 | boutons, avis et aperçu collés au bloc du dessus | corrigé, quatre formulaires |
| 2 | « + + Ajouter une ligne » | corrigé, quatre langues |
| 3 | titre de fenêtre sur plusieurs lignes, trop serré | corrigé pour toutes les fenêtres |
| 4 | balance en PDF, intitulés coupés à 22 caractères | limite voulue, rien à faire |
| 5 | postes ouverts, motif d'une ligne sans case au survol seulement | question |
| 6 | coupure de ligne après « | question : le défaut est dans tout le catalogue |
| 7 | assistant TVA, montant refusé aligné à gauche | corrigé, trois champs |
| 8 | verrou de période, date du bloc *Déverrouiller* | corrigé, quatre langues et manuel |
| 9 | Wise, ligne « ↳ » sans libellé | corrigé, quatre langues |

## 1. L'espacement perdu

`space-y` donne la marge du bas aux enfants du formulaire, avec une règle de poids nul. La classe `m-0` du `<fieldset>` l'emporte et remet cette marge à zéro. Elle ne sert à rien d'autre : la feuille de base a déjà retiré la marge du navigateur.

Preuve, mesurée dans la même page du navigateur, sans `m-0` puis en la remettant à la main :

| Bloc | Sans `m-0` | Avec `m-0` |
|---|---|---|
| écriture (`journal-entry-fields`) | 24 px | 0 |
| conversion (`conversion-fields`) | 24 px | 0 |
| facture (`invoice-fields`) | 24 px | 0 |
| facture fournisseur (`supplier-invoice-entry`) | 16 px | 0 |
| facture fournisseur, prix de la pièce | 16 px | 0 |

Les deux formulaires de facture avaient le même défaut. `ReportSelector` et `BankProfileForm` gardent `m-0` : leur parent n'emploie pas `space-y`.

## 2. Le signe doublé

Le bouton de l'écriture a une icône, et son texte commençait par « + ». Le texte perd son signe. L'éclatement d'une transaction et *Nouvelle activité* commencent aussi par « + », mais sans icône : ils ne changent pas. Les autres boutons à icône `Plus` n'ont pas de signe dans leur texte.

## 3. Les titres

`leading-none` devient `leading-snug` dans le titre commun des fenêtres et dans celui des modifications non enregistrées. Un titre d'une ligne prend quelques pixels de plus.

## 7. Le montant refusé

L'alignement à droite et la bordure rouge s'excluaient. Le montant, la TVA facturée et le cours gardent maintenant l'alignement.

## 8. La date du déverrouillage

Au serveur (`unlock_books`), cette date est la nouvelle borne du verrou. Elle est refusée au-delà de la borne actuelle, et une date vide retire le verrou. Le champ s'appelle donc « Reculer le verrou jusqu'au », avec l'aide « Laissez la date vide pour retirer le verrou. » Le manuel le dit aussi. L'avis d'un motif trop long s'écrit sous le motif sans décaler la date ni le bouton : leurs trois bords bas sont au même pixel.

## 9. La seconde ligne du groupe Wise

C'est la part du même paiement prise sur le solde d'une autre devise. Elle dit « part du solde en USD », comme la ligne voisine dit « frais ». Le même libellé suit l'identifiant dans les propositions. Les autres prestataires n'ont pas ces lignes.

## Questions

- **5** : écrire le motif en clair sous le tiret d'une ligne sans case demande un texte court, qui n'existe pas au catalogue ; les phrases actuelles sont trop longues pour cette colonne. Ajouter trois textes courts (« lettrée », « suit sa pièce », « compte gelé ») est recommandé ; sinon, garder le survol.
- **6** : le catalogue français a 372 « et 372 », tous avec un espace ordinaire, et presque tous les signes doubles aussi (2459, contre 29 avec un espace insécable). Corriger le seul message vu créerait deux usages. Recommandé : une story à part, qui passe tout le catalogue et les textes de repli à l'espace insécable, avec une garde.

## Essais

Joués sur ces fichiers, avant le commit ; seuls la fiche et le suivi ont été écrits ensuite.

- Vitest, dossiers touchés : 181 fichiers, 3650 tests verts et 2 rouges (compteur de textes, garde des boutons rouges). Les deux sont corrigés, puis rejoués avec *Paramètres* : 189 tests verts sur 4 fichiers. Le lot entier n'a pas été rejoué.
- Les tests ajoutés aux points 7, 8 et 9 échouent sur l'ancien code (quatre rouges). Les points 1, 2 et 3 se voient aux captures.
- `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.
- Gardes des textes et des catalogues (`textes_coherents`, `i18n_cles_au_catalogue`, `kesh-i18n`) : 139 sur 139.
- E2E : `vat-assistant`, `fx-entries` et `wise-import` : 26 verts.
- Non joués : le gate et l'E2E complets, la compilation du manuel, les écrans en allemand, italien et anglais.

## Captures

`epic-solde/4i/captures/125-13-*`, hors du dépôt : écriture, conversion, factures client et fournisseur, deux dialogues de sortie, assistant TVA (deux), verrou de période, groupe Wise. Les états d'avant sont dans `epic-solde/captures/`.

### Suite des captures des Epics 123 à 125 (2026-12-29)

- Réconciliation : espace après le tiret entre le fournisseur et sa facture ; les actions passées à la ligne ne sont plus en retrait ; une facture déjà payée le dit (« Cette facture est déjà payée. », quatre langues) au lieu de « n'est pas éligible ».
- Bilan : un compte archivé porte le mot « archivé », comme à la balance.
- Facturation : « Compte produit (Produit) » au lieu de « (Revenue) » en français.
- Rappels : l'échéancier prévisionnel n'a plus de puce devant « 1. rappel ».
- Laissés : décalage de 4 px des filtres du journal d'audit, place du champ *Frais* d'un niveau de rappel, forme de l'avis « sans réponse » des clés d'API et des personnes de contact.
- Essais : `npm run check` sans erreur ; Vitest ciblé (`lib/shared`, réconciliation) 2228 réussis, 0 échec ; au passage précédent, rapports, plan comptable, facturation et rappels verts. Aucun essai de navigateur relancé pour ces points.

## Notes de version

- *Paramètres*, verrou de période : le bloc *Déverrouiller* dit que sa date recule le verrou, et qu'une date vide le retire.
- Wise : dans un paiement par carte pris sur plusieurs soldes, chaque ligne dit de quel solde elle vient.
- Écritures, conversions et factures : l'espace entre les champs et les boutons est rétabli, et le bouton *Ajouter une ligne* n'a plus deux signes « + ».
- Réconciliation : une facture déjà payée est refusée avec ce motif.
- Bilan : un compte archivé porte le mot « archivé ».
