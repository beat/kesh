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
| #644 | P3 | corrigée : dix sites muets, les cinq gestes d'un lot de paiement, et une garde |
| #1360 | P3 | corrigée : seules les clés d'API créaient un doublon |
| #1372 | P3 | corrigée : clés MCP, personnes de contact, niveaux de rappel |
| #1373 | P4 | corrigée : règles d'affectation, et *Désactiver* un taux de TVA |
| #1834 | P3 | sortie du lot : les prix datés (70-1) ne sont pas dans cet arbre |

## Gestes et tests

### #2328 — le refus se perdait si la fenêtre se fermait pendant l'envoi

*Refiger le document*, *Créer un avoir* et *Annuler le rapprochement* retiennent Échap, le clic à côté, la croix et *Annuler* jusqu'à la réponse, comme les fenêtres de la 120-3. Une relecture du rapprochement après un refus ne retient pas la fenêtre.

Tests : `invoice-dialogs-reopen-page.test.ts` (deux fenêtres), `CancelReconciliationDialog-close-while-sending.test.ts`. Le clic à côté n'est prouvé que pour *Annuler le rapprochement* : la fiche facture emploie le même réglage.

Depuis la relecture P1, retiennent aussi leur fermeture : *Régler des factures* (refus et issue inconnue perdus), *Paramètres TVA*, *Valider*, *Repasser en brouillon* et *Supprimer* une facture fournisseur, *Clôturer* et *Rouvrir* un exercice.

**Paramètres TVA** : l'enregistrement part en deux appels, la simulation puis le réel, et le second relisait l'écran. Fermer entre les deux faisait dire « enregistrés » sans rien enregistrer ; ouvrir *Supprimer* sur une autre ligne la supprimait sans confirmation. La saisie est maintenant figée au premier appel, étape des avertissements comprise ; les autres boutons de la page sont grisés pendant l'envoi d'une année ; si la saisie ouverte a tout de même changé, rien ne s'enregistre. Depuis la passe ciblée, Échap ne ferme plus le panneau d'une année pendant l'envoi, et ses champs comme ceux de l'inscription sont grisés. Test : `VatSettingsScreen-close-while-sending.test.ts`.

**Régler des factures** : sans réponse sûre, la fenêtre dit que Kesh ne peut pas confirmer ce qui a été enregistré, et sa fermeture fait relire la liste.

**Limite de la retenue** : dans la branche de ce lot, le délai de 30 secondes s'arrêtait à l'arrivée des en-têtes. La story 123-1 (#2322), réunie depuis, l'étend au corps de la réponse, dans `api-client.ts` : cette limite est levée. Reste : *Régler des factures* est aussi retenue pendant la relecture qui suit certains refus, jusqu'à environ 164 secondes, réseau coupé.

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

Sur la fiche d'un lot, *Confirmer*, *Annuler*, *Télécharger*, *Libérer* et *Annuler un lot téléchargé* passaient par une fonction commune, elle-même muette : elle emploie aussi `errorMessageOf`.

Garde `lib/shared/erreurs-sans-message.test.ts` : lit l'arbre de syntaxe de toutes les sources, avec sondes, et suit la fonction du même fichier qu'un `catch` appelle. Son inventaire, refait à la relecture P1, a rendu ces cinq gestes et rien d'autre ; il est vide. Ses angles morts sont dans son en-tête : `catch {}` sans variable, fonction importée ou passée par son nom, geste sans rapport à côté d'une chaîne muette, `else` qui ne dit rien, `console` seul, ternaire au repli vide. Deux replis voulus ne disent rien : `reports/+page.ts` et `rate-lookup.ts`.

### #1360, #1372 — un second clic créait un doublon

La base refuse déjà le doublon par une clé unique pour : comptes, articles, projets, exercices, profils d'import, règles d'affectation, taux de TVA, prompts MCP. Un second clic y rend un refus lisible. Quatre écrans n'ont pas cette clé. Ils emploient `isSettlementOutcomeUnknown` (règle commune) : un avis demande d'attendre une minute, de recharger la page et de vérifier la liste ; la liste se relit, et l'avis reste si cette relecture échoue aussi. Le formulaire reste ouvert, sauf celui des clés d'API, qui masquait *Révoquer*. Kesh avertit, il ne bloque pas.

| Écran | Avis | En plus |
|---|---|---|
| clés d'API, clés MCP | la clé existe peut-être, son secret ne se réaffiche pas : la révoquer | — |
| personnes de contact, niveaux de rappel | attendre, recharger, vérifier la liste | un double clic n'envoie qu'une fois |

Tests : `api-keys-page.test.ts`, `McpKeysSection.test.ts`, `ContactPersonsManager.test.ts`, `dunning-page.test.ts`.

### #1373 — une version périmée bouclait en refus

Écrans lus : plan comptable, articles, projets, exercices, profils, taux de TVA, niveaux de rappel, modèles d'e-mail, réglages de facturation. Deux gardaient la version périmée : les **règles d'affectation** et *Désactiver* un **taux de TVA** (vu à la relecture P1 ; la liste se relit et la confirmation se ferme, aussi sur une réponse perdue, qui se dit « Kesh n'a pas confirmé » et non « a échoué »). La liste se relit après un conflit ou une réponse perdue, et reste affichée avec son message pendant la relecture ; *Annuler* une modification relit aussi. La fenêtre d'une règle garde la saisie et dit comment reprendre : noter, *Annuler*, rouvrir ; *Modifier* reste grisé jusqu'à la liste relue, et tant que la relecture a échoué ; *Réessayer* la relance. Tests : `rules-page.test.ts`, `RuleFormModal.test.ts`, `vat-rates-page.test.ts`.

### #1834 — sortie du lot

Ni table, ni route, ni code des prix datés dans cet arbre : le défaut ne peut s'y corriger ni s'y éprouver. À traiter où l'Epic 70 est livré : si le jour a changé depuis l'ouverture, relire l'article avant l'envoi et avertir si le prix diffère.

## Même symptôme ailleurs, non traité

Classement de la relecture P1, chaque fenêtre lue :

| Effet d'une fermeture pendant l'envoi | Fenêtres |
|---|---|
| refus perdu : corrigé ensuite, la fenêtre attend la réponse | *Réévaluer les devises*, `VatReturnDeleteDialog`, exercices (créer, renommer), modèles d'e-mail (rétablir), utilisateurs (créer, réinitialiser le mot de passe) |
| refus perdu : corrigé à la réunion de l'epic | comptes : *Créer*, *Modifier* et la confirmation d'un changement de type |
| a sa propre règle | comptes : *Archiver*, à la story 123-6 (sans réponse sûre, la liste se relit) |
| refus dit hors de la fenêtre : rien à faire | `SettleInvoiceDialog`, codes TVA, `ExchangeRatesScreen`, articles, contacts, utilisateurs (modifier, désactiver) |
| retiennent déjà, ou n'envoient rien | `DeletePieceDialog`, `AttachPieceDialog`, `VatReturnFileDialog`, `EntryDocuments` |

`SettleInvoiceDialog` touche l'argent mais reste telle quelle : la story 119-3 permet exprès dans l'échéancier, d'y fermer par Échap et d'ouvrir une autre facture pendant l'envoi. Sur la fiche d'une facture, dont cette story ne parle pas, rien ne se perd non plus : le refus se notifie, et l'issue inconnue laisse un avis sur la page.

*Réévaluer les devises* passe des écritures, et son refus se lit dans `RevaluationPanel`. Le panneau signale maintenant l'envoi à la fenêtre qui le porte (`onPostingChange`) : celle des exercices, et *Préparer la clôture*, où le même panneau paraît dans l'avis des comptes non réévalués et où « Créer l'exercice suivant » est grisé pendant l'envoi. La fenêtre se libère dès la réponse, sans attendre la relecture de l'aperçu. Sans réponse sûre, le panneau dit que l'enregistrement a peut-être abouti et relit l'aperçu, cours saisis gardés.

Le test des modèles d'e-mail qui fermait la fenêtre par Échap pendant la restauration change de niveau sans la fermer : la protection qu'il prouve reste.

## Essais

Vitest, arbre de la story avant découpage en commits :

- **avant les correctifs** : 110 fichiers, 29 tests rouges, 2379 verts, 1 ignoré ; les tests neufs des gestes corrigés y sont rouges (celui de l'aperçu d'un rappel l'était pour un mauvais repère, corrigé ensuite : son rouge n'est pas prouvé) ;
- **après** : les mêmes 110 fichiers (factures, avoirs, paiements, fournisseurs, rapprochement, rappels, clés, personnes de contact) : 2410 verts, 1 ignoré ;
- gardes partagées (`lib/shared`, `components/ui`) : 90 fichiers, 1373 verts, 1 rouge, le compte des appels traduits, porté de 6760 à 6767 ; `i18n-keys.test.ts` rejoué seul ensuite, vert ;
- `npm run check` : 0 erreur ; `npm run lint-i18n-ownership` : vert.

Relecture P1, corrections :

- **avant** : 148 fichiers, 26 tests rouges, 3160 verts, 1 ignoré. Deux rouges ne prouvaient rien (montage du test) : rejoués dans des fichiers à part, rouges pour la bonne raison ;
- **sans les retenues de fermeture** (facture fournisseur, exercices, *Paramètres TVA*) : 8 tests rouges, chacun sur le défaut visé ;
- **après** : 149 fichiers, 3185 verts, 1 ignoré ; clés traduites et inventaires d'écran : 25 fichiers, 288 verts ; `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.

Autres fenêtres, puis passe ciblée (deux commits) :

- **avant**, autres fenêtres : 65 fichiers, 8 tests rouges, 946 verts ;
- **avant**, passe ciblée, autres fenêtres corrigées : 134 fichiers, 12 rouges, 2773 verts. Onze sont les tests neufs, chacun sur le défaut visé ; le douzième fermait la restauration d'un modèle par Échap, geste désormais retenu : il est adapté ;
- **après** : 134 fichiers, 2784 verts, 1 rouge, le numéro de ligne d'un libellé de taux dans `i18n-keys.test.ts`, porté de 70 à 71 ; ce fichier rejoué seul, vert ; `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.

Passe finale : 21 fichiers ; **avant**, 8 tests rouges, 368 verts ; **après**, 376 verts ; `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.

Pas d'E2E ni de Rust joués. La spec `invoice-dialog-reopen.spec.ts` ferme *Refiger* après le refus : elle reste valable à la lecture. Captures à prendre à l'intégration : compte-rendu d'un lot avec un échec et une facture non tentée ; avis d'une clé d'API, d'une clé MCP, d'une personne et d'un niveau créés sans réponse.

## Notes de version

- Les fenêtres *Refiger le document*, *Créer un avoir* et *Annuler le rapprochement* attendent la réponse de Kesh : un refus ne se perd plus.
- Le compte-rendu d'un lot de rappels dit qu'un message en échec a pu partir, et nomme « Non envoyé » les factures que le lot n'a pas tentées.
- Si Kesh ne confirme pas la création d'une clé d'API, d'une clé MCP, d'une personne de contact ou d'un niveau de rappel, il vous dit d'attendre une minute, de recharger la page et de vérifier la liste avant de recommencer.
- Une erreur imprévue affiche toujours un message sur les fiches des factures, des avoirs et des paiements, et dans les rappels.
- Une règle d'affectation modifiée entre-temps se relit seule dans la liste. Si vous étiez en train de la modifier, Kesh vous dit de noter votre saisie, d'annuler et de rouvrir la règle.
- *Paramètres TVA* : fermer la fenêtre pendant l'enregistrement ne peut plus annoncer un enregistrement qui n'a pas eu lieu, ni toucher une autre ligne. Les champs sont grisés pendant l'envoi.
- *Régler des factures* : sans réponse sûre, Kesh le dit, et relit la liste à la fermeture.
- *Régler des factures*, les gestes d'une facture fournisseur, la clôture et la réouverture d'un exercice attendent aussi la réponse de Kesh.
- La réévaluation des devises, la création et le renommage d'un exercice, la suppression d'un brouillon de décompte TVA, la restauration d'un modèle d'e-mail, la création d'un utilisateur, la réinitialisation de son mot de passe, la création et la modification d'un compte du plan comptable attendent aussi la réponse de Kesh.
- Désactiver un taux de TVA modifié entre-temps relit la liste au lieu d'être refusé en boucle.

## Change Log

- Relecture P1 (indépendante) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 6 LOW, tous vérifiés au code et corrigés en un lot.
- Autres fenêtres du même symptôme, dans un commit à part.
- Passe ciblée sur la relecture P1 : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW. Sept points corrigés, avec leurs tests ; la limite du délai (L5) est écrite ci-dessus, le lot 3A la lève.
- Passe finale : 0 CRITICAL, 0 HIGH, 1 MEDIUM (une consigne du manuel), 6 LOW, corrigés en un commit avec leurs tests.
- Revu à la réunion avec le lot 3A : le manuel de la réconciliation (*La perte sur débiteur*) dit qu'une réponse interrompue est abandonnée après 30 s environ.
- 2026-12-29 — Suite navigateur complète : deux scénarios de la 48-14 (`reconciliation-group.spec.ts`) fermaient la fenêtre du règlement groupé par Échap pendant l'envoi, ce que cette story empêche (issue inconnue qui se perdrait). Remplacés par un scénario qui prouve le comportement actuel : la fenêtre reste, se ferme au succès, la liste est relue, un seul envoi. Les garde-fous de la 48-14 restent couverts par les tests de `GroupSettlementModal` et de `ReconciliationProposals`. Rejoué avec les specs voisines : 89 passés, 6 ignorés, aucun échec.
