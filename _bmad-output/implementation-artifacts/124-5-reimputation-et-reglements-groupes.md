# Story 124-5 : réimputation analytique et règlements groupés

Status: review

*Fiche du 2026-12-28. Code lu à `fb5b2a22a`. Huit issues. Ni migration, ni route, ni code d'erreur, ni champ d'API, ni règle comptable.*

## Issues

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #1218 | corrigée | les exercices ouverts intermédiaires sont verrouillés à leur date, non après coup | `journal_entries_modification.rs`, deux connexions |
| #1215 | corrigée | après un conflit de version, la fenêtre relit la facture, le dit, et redemande l'accusé s'il en faut un | `ProjectReassignDialog.test.ts`, `invoice-display-page.test.ts` |
| #1211 | corrigée | le fichier prend le nom que le serveur donne ; l'ancien nom sert de repli. Même défaut corrigé au grand livre, aux rapports classiques et à la balance âgée | `reports.api.test.ts` |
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
2. **#1217, une facture dont les lignes ne portent pas le compte de la facture.** L'API les réaligne, l'écran non : *Enregistrer* reste inactif. Options : un champ de réponse qui signale l'écart, ou un bouton toujours actif. *Recommandé : le champ, avec une phrase dans la fenêtre.* D'ici là : choisir un autre compte, puis revenir.
3. **#1241, le motif d'un refus ne nomme pas la facture du groupe.** Options : porter les factures du groupe dans la réponse, ou une phrase qui dit d'annuler le rapprochement du groupe. *Recommandé : la phrase, sans changement d'API.*
4. **#1260, `paymentBatchId` manque au refus d'un groupe.** L'ajouter, ou garder l'écart documenté. *Recommandé : l'ajouter ; c'est un champ de plus, déjà rendu pour une facture seule.*

## Essais joués

Essais ciblés seulement, sur l'arbre avant les commits.

- **Rouge, Rust** : 3 échecs attendus sur 3. Le test à deux connexions échoue par l'erreur 1213, « Deadlock found ».
- **Vert, Rust** : 13 sur 13, ces trois tests compris ; les dix autres couvrent l'exposition des périodes closes, la recherche d'un groupe et le lot de paiement. L'assertion de #1260 couvre un comportement déjà juste : non vue rouge.
- **Rouge, écran** : 7 échecs attendus sur 119.
- **Vert, écran** : 776 sur 777 (41 fichiers) ; le rouge était une réponse factice sans en-têtes, dans `reports.api.groupes.test.ts`. Corrigée, puis 889 sur 889 aux suites des rapports et de la page d'une facture.
- `npm run check` : 0 erreur, 32 avertissements ; `lint-i18n-ownership` vert. Passés avant la correction de cette réponse factice.
- Clippy, E2E et captures : non joués par lot.

## À jouer sur la réunion des lots

- `project-reassignment.spec.ts`.
- Captures : fenêtre *Changer le compte analytique* après un conflit de version, facture relue, puis relecture en échec.

## Notes de version

- **Corrigé** : changer le compte analytique d'une facture pendant qu'une écriture d'un autre exercice s'enregistre ne provoque plus de blocage entre les deux (#1218).
- **Corrigé** : si la facture a changé entre-temps, la fenêtre *Changer le compte analytique* la relit et le dit (#1215).
- **Corrigé** : les exports des rapports portent le nom de fichier donné par le serveur (#1211).
- **Corrigé** : dans la recherche des factures d'un règlement groupé, un nom à points comme « A.G. » trouve le bon contact (#1259).
