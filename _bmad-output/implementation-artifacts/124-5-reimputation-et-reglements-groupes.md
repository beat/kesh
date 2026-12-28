# Story 124-5 : réimputation analytique et règlements groupés

Status: review

*Fiche du 2026-12-28. Code lu à `fb5b2a22a`. Huit issues. Ni migration, ni route, ni code d'erreur, ni champ d'API, ni règle comptable.*

## Issues

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #1218 | corrigée | les exercices ouverts intermédiaires sont verrouillés à leur date, non après coup | `journal_entries_modification.rs`, deux connexions |
| #1215 | corrigée | après un conflit de version, la fenêtre relit la facture, dit l'état relu (compte déjà enregistré, autre compte nommé, ou « vérifiez votre choix ») et redemande l'accusé s'il en faut un | `ProjectReassignDialog.test.ts`, `invoice-display-page.test.ts` |
| #1211 | corrigée | le fichier prend le nom que le serveur donne ; l'ancien nom sert de repli, et reste pour un rapport cumulé sans date de début (question 5). Même défaut corrigé au grand livre, aux rapports classiques et à la balance âgée | `reports.api.test.ts`, `reports-page-url.test.ts` |
| #1259 | corrigée | « A.G. » se cherche par `LIKE` : le terme se coupe comme l'index, ponctuation comprise | `reconciliation_group_candidates.rs`, dépôt et unitaire |
| #1216 | question | le guide de l'API dit pour quel état vaut l'accusé | — |
| #1217 | question | — | — |
| #1241 | question | — | — |
| #1260 | question pour `paymentBatchId` ; `supplierInvoiceId` déjà juste | le guide décrit l'écart et ne se trompe plus sur la facture nommée | `reconciliation_group_e2e.rs`, assertion ajoutée |

## L'ordre des verrous (#1218)

Exercices A, B, C, D par date ; la pièce a des écritures dans A et C ; B est ouvert, D est clos.

- **Avant** : A, C, puis B et D par la recherche de l'exercice postérieur clos. B venait après C.
- **Après** : A, B, C, D, un par un. La recherche ne trouve que des lignes déjà tenues.

Les mêmes exercices qu'avant sont verrouillés, et les statuts se lisent toujours sous le verrou : rien n'est plus permissif.

Autres écrivains, relus, tous croissants par date : modification et suppression d'une écriture, clôture, réouverture, exercices d'un paiement de TVA, activation des devises, documents d'une écriture, attributs d'une ligne (même fonction, donc corrigée aussi), lettrage. Restent la contre-passation et les annulations, exceptions déjà documentées et rejouées.

## Questions

1. **#1216, l'accusé d'une période close.** Un champ de requête facultatif, l'empreinte des écritures vues, refuserait un état changé ; ou la documentation suffit. *Recommandé : la documentation, déjà écrite.* Le geste est réservé à l'Administrateur et l'audit nomme les écritures changées.
2. **#1217, une facture dont les lignes ne portent pas le compte de la facture.** L'API les réaligne, l'écran non : *Enregistrer* reste inactif. Options : un champ de réponse qui signale l'écart (l'API change), ou un bouton toujours actif (elle ne change pas). *Recommandé : le champ, avec une phrase dans la fenêtre.* D'ici là : choisir un autre compte, puis revenir.
3. **#1241, le motif d'un refus de contre-passer un règlement.** Côté client, l'écran ne nomme aucune facture, groupe ou non : seul l'identifiant du règlement sort. Côté fournisseur, il n'en nomme qu'une, la plus petite du groupe. Options : porter les factures dans la réponse (l'API change), ou compléter la phrase. L'API donne le même code pour un règlement seul et pour un groupe : la phrase doit donc valoir pour les deux, par exemple « annulez le règlement depuis la fiche de la facture, ou son rapprochement s'il règle un groupe ». *Recommandé : la phrase, sans changement d'API.*
4. **#1260, `paymentBatchId` manque au refus d'un groupe.** L'ajouter, ou garder l'écart documenté. *Recommandé : l'ajouter ; c'est un champ de plus, déjà rendu pour une facture seule.*
5. **#1211, le nom donné par le serveur à un rapport cumulé sans date de début.** Il porte deux fois la date de fin (`…-2026-12-28_2026-12-28`) : une période d'un jour, fausse. L'écran garde donc son nom sans période. Un client de l'API reçoit toujours le nom faux. Options : ne mettre que la date de fin dans le nom du serveur (le `Content-Disposition` change), ou laisser. *Recommandé : la date de fin seule.*

## Essais joués

Essais ciblés seulement, sur l'arbre avant les commits.

- **Rouge, Rust** : 3 échecs attendus sur 3. Le test à deux connexions échoue par l'erreur 1213, « Deadlock found ».
- **Vert, Rust** : 13 sur 13, ces trois tests compris ; les dix autres couvrent l'exposition des périodes closes, la recherche d'un groupe et le lot de paiement. L'assertion de #1260 couvre un comportement déjà juste : non vue rouge.
- **Rouge, écran** : 7 échecs attendus sur 119.
- **Vert, écran** : 776 sur 777 (41 fichiers) ; le rouge était une réponse factice sans en-têtes, dans `reports.api.groupes.test.ts`. Corrigée, puis 889 sur 889 aux suites des rapports et de la page d'une facture.
- `npm run check` : 0 erreur, 32 avertissements ; `lint-i18n-ownership` vert. Passés avant la correction de cette réponse factice.
- Clippy, E2E et captures : non joués par lot.

## Relecture P1

Trois MEDIUM et cinq LOW, tous confirmés au code et corrigés.

- **M1** : le manuel citait l'ancien message du conflit de version.
- **M2** : le nom d'un rapport cumulé sans date de début portait une fausse période. Corrigé à l'écran ; question 5 pour le serveur.
- **M3** : la fenêtre dit l'état relu. Compte déjà enregistré : rien à enregistrer. Autre compte mis entre-temps : il est nommé.
- **L1** : question #1241 récrite. **L2** : langue du nom de fichier dite dans la note de version. **L3** : note de version de #1218 retirée.
- **L4** : le test « 409 après l'accusé » passait sans le correctif ; il exige maintenant la relecture.
- **L5** : `_` fait partie du mot pour l'index ; doc et commentaires accordés, essai en base.

Essais, joués sur l'arbre avant les commits :

- **Rouge** : la production de `67fd7054d` sous les nouveaux tests rend 7 échecs sur 206 (M2, M3) ; deux d'entre eux ne rougissent que parce que le paramètre manque. La fenêtre de `fb5b2a22a` rend 7 échecs sur 14, dont celui de l'accusé (L4). La liste des comptes relue après un conflit : test non vu rouge.
- **Vert, écran** : 1147 sur 1147 (59 fichiers), gardes des textes comprises ; `npm run check` : 0 erreur, 32 avertissements ; `lint-i18n-ownership` vert.
- **Vert, Rust** : 142 sur 142 (`textes_coherents`, `kesh-i18n`, recherche d'un groupe).

## À jouer sur la réunion des lots

- `project-reassignment.spec.ts`.
- Captures : fenêtre *Changer le compte analytique* après un conflit de version, facture relue ; compte déjà enregistré ; autre compte nommé ; relecture en échec.

## Notes de version

#1218 n'en a pas : l'interblocage était déjà rejoué par le serveur, l'utilisateur ne le voyait pas.

- **Corrigé** : si la facture a changé entre-temps, la fenêtre *Changer le compte analytique* la relit et dit son compte actuel s'il a changé (#1215).
- **Corrigé** : les exports des rapports portent le nom de fichier donné par le serveur, avec la période. Ce nom est dans la langue de la comptabilité, non dans celle de l'écran (#1211).
- **Corrigé** : dans la recherche des factures d'un règlement groupé, un nom à points comme « A.G. » trouve le bon contact (#1259).
