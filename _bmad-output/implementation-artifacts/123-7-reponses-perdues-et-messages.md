# Story 123-7 : réponses perdues et messages d'erreur (lot 3G)

Status: review

*Frontend, catalogues et manuel. Ni Rust, ni migration, ni changement de l'API. Base : `fb5b2a22a`.*

## Story

En tant qu'utilisateur de Kesh, quand une réponse se perd ou qu'un geste échoue,
je veux un message qui dise ce que je dois vérifier,
afin de ne rien créer deux fois et de ne jamais rester devant un écran muet.

## Issues et verdicts

| Issue | Prio | Verdict |
|---|---|---|
| #2328 | P2 | corrigée |
| #2275 | P3 | corrigée en partie : le délai dépassé, facture par facture, demande un champ d'API |
| #644 | P3 | corrigée : dix sites muets, et une garde |
| #1360 | P3 | corrigée : seules les clés d'API créaient un doublon |
| #1372 | P3 | corrigée : clés MCP, personnes de contact, niveaux de rappel |
| #1373 | P4 | corrigée : seules les règles d'affectation étaient en défaut |
| #1834 | P3 | sortie du lot : les prix datés (70-1) ne sont pas dans cet arbre |

## Gestes et tests

### #2328 — le refus se perdait si la fenêtre se fermait pendant l'envoi

*Refiger le document*, *Créer un avoir* et *Annuler le rapprochement* retiennent Échap, le clic à côté, la croix et *Annuler* jusqu'à la réponse, comme les fenêtres de la 120-3. Une relecture du rapprochement après un refus ne retient pas la fenêtre.

Tests : `invoice-dialogs-reopen-page.test.ts` (deux fenêtres), `CancelReconciliationDialog-close-while-sending.test.ts`. Le clic à côté n'est prouvé que pour *Annuler le rapprochement* : la fiche facture emploie le même réglage.

Les fenêtres *Valider*, *Dévalider* et *Supprimer* émettent aussi une notification : leur refus ne se perd pas, elles restent telles quelles.

### #2275 — un lot dit « Échec » alors que le message a pu partir

Le libellé d'un envoi en échec est celui de l'envoi seul : le message a pu partir. Une facture que le lot n'a pas tentée (`details.skipped`, déjà rendu par le serveur) dit « Non envoyé ». Tests : `reminder-error-label.test.ts`.

**Reste** : le serveur sait quelle facture a dépassé le délai, mais ne le rend pas. L'ajout de `details: { "timeout": true }` change l'API : à décider.

### #644 — un échec imprévu sans message

Les dix sites passent par `errorMessageOf` (fonction commune). Sur la fiche facture, deux relectures posaient `errorMsg`, qui remplace toute la fiche : elles donnent maintenant une notification, et la fiche reste.

| Écran | Sites |
|---|---|
| fiche facture | lecture ; relecture après l'annulation d'un rapprochement ; relecture après un refus |
| modification d'une facture, fiche d'un avoir, fiche d'un lot, fiche fournisseur | lecture |
| rappels | aperçu, aperçu relu |
| paiements fournisseurs | relecture après la création d'un lot |

Garde `lib/shared/erreurs-sans-message.test.ts` : lit l'arbre de syntaxe de toutes les sources, avec sondes ; son inventaire est vide. Elle ne juge pas un `catch` qui fait autre chose (relecture, repli) ni un `catch {}` sans variable. Deux replis voulus ne disent rien : `reports/+page.ts` et `rate-lookup.ts`.

### #1360, #1372 — un second clic créait un doublon

La base refuse déjà le doublon par une clé unique pour : comptes, articles, projets, exercices, profils d'import, règles d'affectation, taux de TVA, prompts MCP. Un second clic y rend un refus lisible. Quatre écrans n'ont pas cette clé. Ils emploient `isSettlementOutcomeUnknown` (règle commune) : le formulaire reste ouvert, un avis renvoie à la liste, et la liste se relit. Kesh avertit, il ne bloque pas.

| Écran | Avis | En plus |
|---|---|---|
| clés d'API, clés MCP | la clé existe peut-être, son secret ne se réaffiche pas : la révoquer | — |
| personnes de contact, niveaux de rappel | vérifier la liste avant de recommencer | un double clic n'envoie qu'une fois |

Tests : `api-keys-page.test.ts`, `McpKeysSection.test.ts`, `ContactPersonsManager.test.ts`, `dunning-page.test.ts`.

### #1373 — une version périmée bouclait en refus

Écrans lus : plan comptable, articles, projets, exercices, profils, taux de TVA, niveaux de rappel, modèles d'e-mail, réglages de facturation. Ils relisent après un conflit ou disent de recharger. Seules les **règles d'affectation** gardaient la version périmée. La liste se relit après un conflit ou une réponse perdue, et reste affichée avec son message pendant la relecture ; *Annuler* une modification relit aussi. Test : `rules-page.test.ts`.

### #1834 — sortie du lot

Ni table, ni route, ni code des prix datés dans cet arbre : le défaut ne peut s'y corriger ni s'y éprouver. À traiter où l'Epic 70 est livré : si le jour a changé depuis l'ouverture, relire l'article avant l'envoi et avertir si le prix diffère.

## Même symptôme ailleurs, non traité

D'autres fenêtres ne retiennent pas la fermeture pendant l'envoi : `EntryDocuments`, `DeletePieceDialog`, `AttachPieceDialog`, `VatReturnDeleteDialog`, `VatReturnFileDialog`, `GroupSettlementModal`, `SettleInvoiceDialog`, `ExchangeRatesScreen`, `VatSettingsScreen`, et des dialogues de `settings/vat-codes`, `settings/fiscal-years`, `settings/email-templates`, `users`, `contacts`, `supplier-invoices/[id]`, `products`, `accounts`. Relevé par recherche de texte : aucune n'a été lue une à une, certaines notifient peut-être déjà leur refus.

## Essais

Vitest, arbre de la story avant découpage en commits :

- **avant les correctifs** : 110 fichiers, 29 tests rouges, 2379 verts, 1 ignoré ; les tests neufs des gestes corrigés y sont rouges (celui de l'aperçu d'un rappel l'était pour un mauvais repère, corrigé ensuite : son rouge n'est pas prouvé) ;
- **après** : les mêmes 110 fichiers (factures, avoirs, paiements, fournisseurs, rapprochement, rappels, clés, personnes de contact) : 2410 verts, 1 ignoré ;
- gardes partagées (`lib/shared`, `components/ui`) : 90 fichiers, 1373 verts, 1 rouge, le compte des appels traduits, porté de 6760 à 6767 ; `i18n-keys.test.ts` rejoué seul ensuite, vert ;
- `npm run check` : 0 erreur ; `npm run lint-i18n-ownership` : vert.

Pas d'E2E ni de Rust joués. La spec `invoice-dialog-reopen.spec.ts` ferme *Refiger* après le refus : elle reste valable à la lecture. Captures à prendre à l'intégration : compte-rendu d'un lot avec un échec et une facture non tentée ; avis d'une clé d'API, d'une clé MCP, d'une personne et d'un niveau créés sans réponse.

## Notes de version

- Les fenêtres *Refiger le document*, *Créer un avoir* et *Annuler le rapprochement* attendent la réponse de Kesh : un refus ne se perd plus.
- Le compte-rendu d'un lot de rappels dit qu'un message en échec a pu partir, et nomme « Non envoyé » les factures que le lot n'a pas tentées.
- Si Kesh ne confirme pas la création d'une clé d'API, d'une clé MCP, d'une personne de contact ou d'un niveau de rappel, il vous dit de vérifier la liste avant de recommencer.
- Une erreur imprévue affiche toujours un message sur les fiches des factures, des avoirs et des paiements, et dans les rappels.
- Une règle d'affectation modifiée entre-temps se relit seule : vous n'avez plus à recharger la page.
