# Epic de solde, lot 1C : prestataires et comptes bancaires, écrans

Status: review

Frontend seulement : formulaire des comptes bancaires, pages PayPal, Wise et Stripe, menu, et les quatre catalogues. Ni migration, ni changement d'API, ni code d'erreur neuf.

`P` = `frontend/src/routes/(app)/bank-accounts/+page.svelte` ; `L` = `frontend/src/lib/features`.

## Issues et verdicts

Prémisses relues au code de `2e3df367f` : les onze sont vraies.

| Issue | Verdict | Geste | Essai |
|---|---|---|---|
| #1535 | corrigée | un libellé par prestataire dans l'état du formulaire | `bank-accounts-page-stripe.test.ts` (deux cas) |
| #1540 | corrigée | compte de versement et compte de frais **déduits** du choix et de la valeur enregistrée, jamais effacés | même fichier (deux cas), `provider-form.test.ts` |
| #1543 | corrigée | destination enregistrée qui n'est plus admise : nommée « (destination actuelle, non admise) » | même fichier, `provider-form.test.ts` |
| #1544 | corrigée | la destination enregistrée reste offerte après un autre choix | même fichier, `provider-form.test.ts` |
| #1537 | corrigée | « en devise » dit d'un solde en devise seulement ; quatorze catégories traduites, code brut pour une autre | `stripe-labels.test.ts` |
| #1545 | corrigée | même lien, sur les mêmes refus que l'import, au refus du lancement et à l'échec de la tâche | `ProviderDownloadDialog.test.ts` |
| #1546 | corrigée | un téléchargement, un import ou une acceptation efface les comptes rendus précédents | `stripe-page.test.ts` |
| #1624 | corrigée | phrase au dialogue d'annulation pour une ligne `CARD-…` ou `FEE-CARD-…` | `CancelReconciliationDialog.test.ts`, `bank-import-detail-page.test.ts` |
| #1625 | corrigée | codes de ligne et raisons de `WISE_CSV_INVALID` comparés à `kesh-import/src/wise.rs` (la revue l'était déjà) | `wise-labels.test.ts` |
| #1635 | corrigée | cas de rendu de `card_group_partly_posted` | `wise-page.test.ts` |
| #1888 | corrigée | le menu ne montre une page de prestataire que si un tel compte existe (charte NA5) | `provider-menu.test.ts`, `layout-i18n.test.ts`, deux specs E2E |

## Le modèle du formulaire (#1535, #1540, #1543, #1544)

`L/bank-accounts/provider-form.ts`, fonctions pures. Le formulaire garde ce que le compte **porte** (`formStored`) et ce que l'utilisateur a **choisi** ; le reste s'en déduit. L'effet qui vidait les champs au changement du compte du plan est retiré.

- Destination absente des comptes lus : jamais écartée.
- Destination lue mais non admise : gardée au compte du plan enregistré, comme le juge le serveur (`payout_is_unchanged`) ; écartée à un autre compte du plan ; rendue au retour.
- Conflit de version : un choix en conflit reste celui de la saisie.

## Choix à relire

- **#1888, compte clos.** Le fichier de l'Epic 119 proposait « clos compris ». La page d'un prestataire ne liste ni compte archivé ni compte clos : un compte clos seul mènerait à la page vide que l'issue décrit. L'entrée paraît donc pour un compte **ni archivé ni clos**. Lecture des comptes en échec : les trois entrées restent.
- **#1624.** Le serveur libère les lignes du paiement rapprochées de la **même écriture**, et la vue ne dit pas s'il y en a ; la phrase est donc conditionnelle. Elle ne paraît qu'au détail de l'import.

## Essais joués

- Sans le correctif : 6 cas rouges pour le formulaire (27 joués) ; pour les autres issues, 14 rouges sur 929, dont deux dus à une sonde : le cas `OVERFLOW` retiré du code fait rougir la garde de #1625. #1635 est un essai seul, vert d'emblée : la production était juste.
- Avec les correctifs : Vitest des fichiers touchés et des gardes i18n, 497 réussis (25 fichiers). `npm run check` : 0 erreur. `lint-i18n-ownership` : vert.
- Ni E2E ni capture au lot : ils se jouent sur la fusion des cinq lots. Specs adaptées, non jouées : `sidebar-navigation.spec.ts`, `stripe-import.spec.ts`.
- Compteurs recomptés : `sitesTotal` 5895 ; déclarations candidates 266.

## Relecture P1

Un MEDIUM, cinq LOW ; prémisses relues au code, toutes vraies, toutes corrigées en un seul lot.

| Constat | Geste | Essai |
|---|---|---|
| M1 | la phrase de l'annulation Wise ne parle que des lignes rapprochées de la même écriture (`provider_group_siblings`) ; quatre langues, manuel (R078) | `CancelReconciliationDialog.test.ts` |
| L1 | un compte de versement choisi, puis archivé, clos ou pris par un prestataire, reste affiché « (non admise) » et part tel quel : le serveur le refuse. Seule la devise du compte du plan écarte encore un choix. Une clé neuve, `bank-accounts-labels-payout-pick-refused` ; manuel (R146) | `provider-form.test.ts`, `bank-accounts-page-stripe.test.ts` (conflit de version) |
| L2 | l'acceptation efface les comptes rendus précédents | `stripe-page.test.ts` |
| L3 | essais du menu après relecture des comptes et du téléchargement PayPal | `bank-accounts-page-stripe.test.ts`, `paypal-page.test.ts` |
| L4 | allemand : « abzugleichen » | texte |
| L5 | deux commentaires ; `reload` n'est plus exporté | sans objet |

- Rouge du formulaire rejoué, avec journal : page de `2e3df367f`, essais de `a132bc4f4` : 6 rouges, 21 réussis (27).
- Rouge de la relecture : production de `a132bc4f4`, 13 rouges sur 124. Neuf portent sur M1, L1, L2 et L3 ; quatre ne tiennent qu'au champ `current` devenu `outside`. Les deux de L3 viennent de sondes : l'appel au menu retiré, la page PayPal qui rappelle `reload()`.
- Vert : 1800 cas (103 fichiers : fichiers touchés, dossiers voisins, gardes partagées). `npm run check` : 0 erreur. `lint-i18n-ownership` : vert. Ni E2E ni capture.
- `sitesTotal` : 5895 → 5896, contrôlé par la garde.
- Limite de L1 : si c'est la devise du compte **choisi** qui change pendant la saisie, le choix est encore écarté sans avis.

## Notes de version

- Comptes bancaires : changer de prestataire ne recopie plus le libellé d'un compte dans l'autre.
- Comptes bancaires : si vous changez le compte comptable lié puis le remettez, le compte de versement et le compte de frais reviennent.
- Comptes bancaires : un compte de versement qui n'est plus admis est affiché comme tel, et reste proposé après un autre choix. Un compte que vous venez de choisir n'est plus remplacé sans avis s'il cesse d'être admis.
- Page Stripe : les catégories s'affichent dans votre langue.
- Téléchargement PayPal et Stripe : si le refus vient d'un compte bancaire, la fenêtre mène à *Comptes bancaires*. L'ancien compte rendu d'import s'efface après un téléchargement.
- Annulation d'un paiement par carte Wise : la fenêtre prévient que les autres lignes du paiement, si elles sont rapprochées de la même écriture, reviennent à rapprocher.
- Menu : PayPal, Wise et Stripe n'apparaissent que si vous avez un compte ouvert de ce type.
