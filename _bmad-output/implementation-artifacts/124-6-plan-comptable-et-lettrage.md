# Story 124-6 : plan comptable, lettrage et écriture d'ouverture

Status: review

*Lot de huit issues P3, parti de `fb5b2a22a`, relues au code avant toute correction. Ni migration, ni route, ni champ, ni code d'erreur neufs. Kesh avertit, il ne bloque pas.*

## Issues

| Issue | Prio | Verdict |
|---|---|---|
| #602 | P3 | corrigé, création et dissolution d'un lettrage |
| #1591 | P3 | corrigé |
| #1706 | P3 | corrigé par un avis au plan comptable |
| #286 | P3 | corrigé par une marque dans la liste des produits |
| #1484 | P3 | sorti : lever un refus change le contrat de l'API |
| #1590 | P3 | sorti : refus neuf, règle à décider |
| #276 | P3 | sorti : présentation du bilan à décider |
| #1434 | P3 | sorti : règle à décider |

## Gestes et tests

- **#602.** Les deux lectures verrouillantes du lettrage forcent leur parcours : lignes par leur clé primaire, ou par l'index du lettrage pour la dissolution, puis en-têtes par leur clé primaire. Prédicats et ordre inchangés : les mêmes lignes sont jugées. L'issue ne visait que la création ; la dissolution avait le même défaut. Tests : `lettering_locks_only_the_headers_of_its_lines`, `dissolution_locks_only_the_headers_of_its_group`.
- **#1591.** La lecture des comptes d'une écriture force la clé primaire et l'ordre des identifiants. Prédicat inchangé. Test : `une_ecriture_ne_verrouille_que_les_comptes_de_ses_lignes` (création et modification).
- **Même défaut ailleurs** (relecture P1). Le geste des attributs de ligne et le recodage forcent `uq_jel_entry_order` pour leurs lignes (`line_attributes.rs`), la réévaluation force la clé primaire pour ses comptes (`fx_revaluation.rs`). Prédicats inchangés. Tests : `le_geste_ne_verrouille_que_les_lignes_de_ses_ecritures`, `la_passation_n_attend_pas_un_compte_sans_rapport`.
- **#602, demande annexe.** Le commentaire « Kesh n'est pas en production » de `reconciliation_cancel.rs` reste : il cite un arbitrage daté du 2026-09-25 et dit pourquoi aucun chemin n'existe, ce qui vaut toujours.
- **#1706.** Le plan comptable nomme, dans un avis, le groupe lié à un compte bancaire (compte lié ou compte de frais) et le groupe resté postable, et dit comment les corriger. Si la liste des comptes bancaires ne se lit pas, seul le second cas est signalé. Tests : `AccountPlanAnomalies.test.ts`, `accounts-page.test.ts`.
- **#286.** La liste des produits marque « Compte 3200 inutilisable » un article actif dont le compte est archivé, non postable ou d'un autre type : le jugement du formulaire de facture, exemption du compte par défaut comprise. La fiche reste sans marque (D-B2 de la 16-2b). La marque se voit page par page : aucun filtre n'est ajouté. Test : `products-page.test.ts`.
- **Manuel** (`.tex` seul) : `plan-comptable.tex`, `carnet-d-adresses.tex`.

## Mesures des plans (#602, #1591)

`EXPLAIN`, MariaDB de test, statistiques d'origine puis après `ANALYZE TABLE`.

| Lecture | Peu peuplée, avant | 20 000 écritures, 305 comptes, avant | Après, tous états |
|---|---|---|---|
| Lettrage, création | 1 écriture : en-têtes par société et date ; 3 et 4 écritures : tables entières selon le nombre de lignes visées | `range` et `eq_ref` sur `PRIMARY` | `range` et `eq_ref` sur `PRIMARY` |
| Lettrage, dissolution | 1 écriture : en-têtes par société et date ; 3 écritures : en-têtes en entier | `ref` sur `idx_jel_lettering`, `eq_ref` sur `PRIMARY` | identique à la base peuplée |
| Comptes d'une écriture | 4 comptes visés sur 5 : table entière, ou index de société | `range` sur `PRIMARY` | `range` sur `PRIMARY` |
| Lignes du geste « attributs » | 1 écriture sur 1, 2 sur 2 à 4, 3 sur 8 : clé primaire entière | `ref` sur `uq_jel_entry_order` (une écriture), `range` sur `idx_jel_entry` (plusieurs) | `ref` ou `range` sur `uq_jel_entry_order` |
| Comptes de la réévaluation | 4 comptes visés sur 5 ou 11 : table entière | `range` sur `PRIMARY` | `range` sur `PRIMARY` |

Pour les attributs, plusieurs écritures passent de `idx_jel_entry` à `uq_jel_entry_order` sur une base peuplée : les deux index commencent par l'écriture et rendent les mêmes lignes, l'en-tête de chacune est déjà tenu, et une écriture seule prenait déjà ce second index. Pour la réévaluation, une base peuplée prenait déjà ses verrous par identifiant ; le tri par numéro ne vaut que pour le résultat.

La lecture des comptes miroirs, dans la même fonction, garde le même plan partout (`idx_accounts_mirror`) : inchangée. Le plan sur l'installation de production n'a pas été lu.

## Questions

- **#1484 (produit).** Une règle d'affectation peut désigner un compte en devise, mais un compte déjà désigné ne peut ni recevoir ni changer de devise. Une règle désactivée ou supprimée bloque aussi. Options : (a) lever ce seul refus ; (b) le lever et avertir que la règle ne servira plus aux transactions en CHF ; (c) le garder et corriger le message. Recommandation : (b).
- **#1590 (règle comptable).** Modifier l'écriture d'ouverture accepte un compte de produits ou de charges, ce que la génération refuse. Options : (a) garder la limite, déjà au manuel ; (b) un avis à l'écran ; (c) un refus, qui demande une marque en base pour reconnaître cette écriture. Recommandation : (a), et (b) si la marque existe un jour.
- **#276 (présentation du bilan).** Un compte d'actif qui porte un rôle de fonds propres reste à l'actif. Options : (a) garder, et avertir quand on pose un tel rôle sur un actif ; (b) le présenter dans les capitaux propres, en négatif ; (c) refuser le rôle sur un actif. Recommandation : (a), le total du bilan étant juste.
- **#1434 (règle du plan).** Options : (a) ne rien contrôler ; (b) avertir quand la classe du numéro diffère de celle du parent ; (c) refuser. Exiger le même type est exclu : les trois plans livrés portent quatre écarts de type voulus (6950, 7010, 8010, 8900), et aucun écart de classe. Recommandation : (b).

## Essais

- Rust, sources d'origine remises : 3 tests neufs joués, 3 échecs pour la raison attendue (ligne étrangère verrouillée, erreur 1205). Avec la correction : 6 sur 6, les 3 neufs et 3 voisins.
- Vitest, les deux pages d'origine remises : 3 échecs sur 128, les 3 tests de page qui décrivent #1706 et #286. Avec la correction : 205 sur 205 (12 fichiers), garde `sitesTotal` à 6764 comprise.
- `npm run check` : 0 erreur, 32 avertissements, aucun dans les fichiers de la story. `lint-i18n-ownership` passé. `cargo fmt --all` passé.
- Après la relecture P1 (6 constats LOW, tous corrigés). Rust : 61 tests joués, 60 verts ; le dernier, neuf, échouait sur son montage (écritures identiques refusées comme doublons), vert une fois rejoué seul. Les deux tests neufs et la modification ajoutée au troisième n'ont pas été vus rouges sur l'ancien code : `EXPLAIN` montre l'ancien parcours entier avec les mêmes effectifs. Vitest sur les fichiers touchés, `check` et `lint-i18n-ownership` passés.
- Non joués, ils reviennent au lot fusionné : `clippy`, E2E, gate complet. Les PDF ne sont pas régénérés et aucune capture n'est prise.

## Notes de version

- Lettrage et écritures : sur une petite comptabilité, une opération ne fait plus attendre celles qui portent sur d'autres écritures ou d'autres comptes.
- Plan comptable : un avis nomme les comptes de groupe qui peuvent encore recevoir des écritures, et dit comment les corriger.
- Produits : la liste marque les articles dont le compte de produit est devenu inutilisable et ferait refuser une facture.
