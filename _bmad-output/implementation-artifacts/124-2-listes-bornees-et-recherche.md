# Story 124-2 : listes bornées et recherche (lot de 8 issues)

Status: review

*Fiche courte de l'Epic 124. Ni migration, ni changement de l'API, ni règle comptable ou de TVA.*

## Story

En tant qu'utilisateur de Kesh,
je veux qu'une liste coupée le dise, et que je puisse en atteindre la suite,
afin de ne pas croire qu'un profil, une règle ou un compte manque.

## Issues

| Issue | Prio | Verdict | Geste | Test |
|---|---|---|---|---|
| #2326 | P3 | corrigée | Profils bancaires par pages de cinquante, avec leur nombre ; le choix du profil à l'import les lit tous (`readAllPages`) ; ordre stable à dates de modification égales | `BankProfileList.test.ts`, `BankImportUpload.test.ts`, `read-all-pages.test.ts`, `list_by_company_pages_stables_a_dates_egales` |
| #2327 | P3 | corrigée | Règles d'affectation par pages de cinquante, avec leur nombre | `rules-page-pagination.test.ts` |
| #998 | P3 | corrigée en partie | La liste du champ de compte dit combien de comptes elle montre, et sur combien, sous la zone qui défile, donc dès l'ouverture ; le champ y renvoie (`aria-describedby`) | `listes-coupees.test.ts` |
| #1901 | P3 | corrigée | Réserve bornée à `MAX_GROUP_PROPOSALS + 1` ; le refus ne change pas | `refus_de_forme` (existant, 101 propositions) |
| #1525 | P3 | sort | `Pagination` existe et sert désormais à sept écrans ; les barres restantes et l'anti-rebond sont une refonte à part | |
| #695 | P3 | sort | L'écran dit déjà la coupure ; atteindre la 501e transaction demande un paramètre d'API | |
| #2079 | P3 | sort | Reste la seule recherche des contacts ; un refus 400 neuf change le contrat de l'API | |
| #913 | P4 | sort | Rien n'est coupé ; borner ou paginer la composition d'un lot est un choix d'interface | |

## Même défaut ailleurs, corrigé

- Sélecteurs de contact et d'article : cinquante résultats au plus ; un avis le dit sous la liste (`TruncatedListNotice`).
- Fournisseur d'une facture fournisseur (création et modification d'un brouillon) : l'écran en demandait deux cents, le serveur en rend cent au plus, dans un choix sans recherche ; le cent unième ne pouvait pas être choisi. Tous sont lus.
- Contacts homonymes : `id` en second critère de tri, pour qu'aucun ne se perde entre deux pages.

## Questions

1. **#998** : dérouler tous les comptes au lieu de vingt ? Le champ sert aussi aux écritures, aux factures, aux articles et aux assistants. Options : (a) garder vingt et l'avis ; (b) liste entière défilante ; (c) comptes les plus employés d'abord. Recommandation : (b), sans règle à inventer.
2. **#695** : atteindre les transactions au-delà de cinq cents ? Options : (a) laisser l'avis ; (b) pagination par curseur (date et `id`) ; (c) filtre par période. Recommandation : (b), paramètre facultatif, sans effet sur les appels existants.
3. **#2079**, prémisse à moitié périmée : les factures et l'échéancier refusent déjà plus de cent caractères (`services/factures.rs`, `RECHERCHE_MAX`), comme les articles ; les factures fournisseur, plus de 128. **Seule la recherche des contacts n'est pas bornée** (`services/carnet.rs`). Cent caractères, refus 400 au-delà, là aussi ? Effet sur nos écrans : la recherche de doublon à la création d'un contact et les propositions de fournisseur composent leur terme à partir d'un nom, qui peut dépasser cent caractères, et avalent l'erreur ; l'avertissement de doublon disparaîtrait donc sans rien dire, et le choix du client dirait « Aucun contact ». Options : (a) borner, **en coupant d'abord à cent caractères les termes que nos écrans composent** ; (b) laisser. Recommandation : (a), les deux gestes ensemble, daté au guide de l'API.
4. **#913** : options : (a) fermer sans changement ; (b) paginer la composition. Recommandation : (a), dix mille factures ouvertes font cinquante lectures (durée non mesurée), loin des volumes visés.

## Angles morts

- Un élément modifié ailleurs pendant une lecture en plusieurs pages peut manquer jusqu'à la relecture suivante.
- Les fournisseurs se lisent par pages de cent, l'une après l'autre et sans borne, avant d'afficher le formulaire : cinq mille fournisseurs font cinquante requêtes, puis un choix de cinq mille lignes sans recherche. Le vrai remède est un choix avec recherche, à part.
- Un champ de compte placé bas dans la page (compte de produit d'une ligne de facture) ouvre une liste qui dépasse la fenêtre, comme avant : l'avis, sous la liste, demande alors de faire défiler la page.

## Notes de version

- Les profils bancaires et les règles d'affectation s'affichent par pages de cinquante, avec leur nombre : au-delà de cinquante profils ou de deux cents règles, la fin de la liste manquait sans que Kesh le dise.
- À l'import d'un relevé, tous les profils bancaires sont proposés.
- À la saisie d'une facture fournisseur, tous les fournisseurs sont proposés, même au-delà de cent.
- Le choix d'un compte, d'un contact ou d'un article dit quand sa liste est coupée, et sur combien de résultats.

## Essais joués

- **Rouge** (écrans d'origine, tests neufs) : Vitest, sept fichiers, 12 échecs sur 93, tous des tests neufs ; nextest, `list_by_company_pages_stables_a_dates_egales` rouge sans `id` au tri. Non vus rouges : `read-all-pages.test.ts` (module neuf) et #1901 (contrat inchangé).
- **Vert** : nextest ciblé, 5 sur 5 ; Vitest, 31 fichiers, 385 sur 386, le seul échec étant le compteur `sitesTotal` (6760 attendu, 6766 lus) ; compteur corrigé, `i18n-keys.test.ts` rejoué vert au commit `6cfe12fa1`.
- `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.
- **Après la relecture P1** (3 MEDIUM, 6 LOW, tous traités ; L-3 par une limite écrite) :
  - rouge : Vitest, 9 échecs sur 52, tous des tests neufs ; nextest, `test_list_pages_stables_entre_homonymes` sans `id` au tri rend un homonyme deux fois et en perd un ;
  - vert : nextest ciblé, 2 sur 2 ; Vitest, 75 fichiers, 1331 sur 1331 ; `npm run check`, 0 erreur ; `lint-i18n-ownership` vert ;
  - au navigateur : l'avis se voit à l'ouverture sous les listes de comptes, de contacts et d'articles, et la dernière option désignée au clavier reste entière au-dessus de lui (comptes et contacts). La spec de captures n'est pas allée à son terme : le compte de produit d'une ligne de facture, le cent unième fournisseur et la pagination des règles et des profils n'ont pas été vus au navigateur, seulement par Vitest.
- Non joués : clippy, E2E du dépôt, gate complet (sur l'arbre fusionné).
