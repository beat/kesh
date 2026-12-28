# Story 124-3 : champs de contact et de compte, adresses, accessibilité

Status: review

Frontend seulement. Ni migration, ni changement d'API, et un seul texte neuf, dans les quatre langues : `settings-company-address-country`.

## Issues et verdicts

Prémisses relues au code de `fb5b2a22a`.

| Issue | Verdict | Geste | Essai |
|---|---|---|---|
| #1935 | corrigée | le champ de compte porte `role="combobox"` ; `aria-expanded` suit la liste réellement rendue | `AccountAutocomplete.test.ts` ; exclusions axe retirées de deux specs E2E |
| #2247 | corrigée | le champ de compte reçoit telles quelles les clés de `FormField` ; le libellé de l'écran le nomme | `AccountAutocomplete.test.ts`, `GroupSettlementModal.test.ts`, `VatReturnSettlementPanel.test.ts` |
| #2245 | corrigée au composant et dans la facture | le champ de contact reçoit les mêmes clés ; la facture y relie son refus (client absent ou non choisi) | `ContactPicker.test.ts`, `InvoiceForm.test.ts` |
| #2300 | corrigée | la liste des contacts s'ouvre à la frappe, au clic ou à la flèche, non au focus | `ContactPicker.test.ts` |
| #1239 | corrigée, non vérifiée sur Android | *Entrée* en `keyCode` 229 hors composition n'envoie plus le formulaire tant qu'un choix est en cours (texte non choisi, option désignée, réponse attendue), panneau de création d'un fournisseur compris | `ContactPicker.test.ts`, `AccountAutocomplete.test.ts`, `VatCodeSelect.test.ts`, `SupplierCreatePanel.test.ts` |
| #952 | en partie | le pays se lit sous l'adresse de la société | `settings-page.test.ts` |
| #1811 | sortie | refus neuf à décider | aucun |
| #2025 | sortie | migration | aucun |

## Les deux champs à liste (#1935, #2245, #2247, #2300, #1239)

- **Un seul geste** : `<ContactPicker {...control} />` et `<AccountAutocomplete {...control} />`, comme `<Input {...control} />` (charte, FO1 et AC3). Pour le compte, ces clés s'ajoutent à ce que le champ dit déjà (`describedBy`, compte inutilisable, liste en échec).
- **Nom du champ de compte** : un `aria-label` l'emporte sur `<label for>`. Le repli « Compte » n'est donc posé que sans `id`. Les champs de la fiche d'article et de l'écart d'un rapprochement s'annoncent par leur libellé.
- **Erreurs reliées au champ** : compte d'arrondi du décompte TVA, compte de l'écart d'un groupe.
- **Clavier** : la première flèche désigne le premier contact, *Entrée* le choisit ; sur un champ non touché, *Entrée* envoie. Un texte gardé dans la facture rouvre ses propositions au retour dans le champ, comme avant.
- **Recherche en cours** (contacts) : *Entrée* ne choisit rien et n'envoie rien ; les flèches frappées avant la réponse sont rejouées à son arrivée (`lib/shared/utils/designation.ts`), sauf la répétition d'une touche maintenue. Recherche en échec ou sans résultat : une *Entrée* ferme la liste, la suivante envoie le formulaire, une flèche relance. Sans réponse : *Échap* ferme et rend *Entrée* au formulaire.
- **Comptes** : la liste est locale ; le seul trou était la flèche frappée avant l'arrivée des comptes, traité de même. Sous un texte tapé, la saisie désigne le premier compte à l'arrivée de la liste, comme avant (test *q* de la Story 36-1) : les flèches frappées avant l'arrivée y sont ignorées, alors que les contacts les rejouent, à partir du premier. **Codes TVA** : liste locale, « aucun code » toujours présent, pas de trou.
- **Entrée 229** : règle écrite une fois, `lib/shared/utils/composition.ts`, commune aux trois listes (code TVA compris).

## E2E

Le champ de compte et le sélecteur de code TVA sont désormais tous deux des `combobox`. Les huit specs qui les distinguaient par `:not([role="combobox"])` visent `input[data-testid="account-autocomplete"]`. Celles qui visent `input[aria-autocomplete="list"]` le trouvent toujours. Les exclusions axe de `products-vat-disabled` et `account-field-load-failure` sont retirées.

## Ce qui reste

- #2245 : les filtres de liste (factures, échéancier) n'ont pas d'erreur de champ à relier.
- #2245, #2247 : les écrans de baux ne sont pas dans cette branche ; ils étaleront les clés à leur intégration.
- #952 : un contact accepte toujours un caractère que la QR-facture refuse ; un corps sans `address` rend le 422 d'Axum ; `country: null` devient toujours `CH` sans avis (`address_input.rs`). L'assistant, lui, refuse déjà (Story 48-13, #1226).
- Le champ de compte s'ouvre toujours au focus : même geste que #2300, question posée.

## Essais joués

- Rouge, composants d'avant et tests neufs : six fichiers, 100 échecs sur 458. Dans `AccountAutocomplete.test.ts`, presque tous viennent du rôle, que les tests cherchent désormais ; les échecs propres à #2300, #2245, #1239 et #952 se lisent dans les autres fichiers.
- Vert, 95 fichiers : 2736 réussis, 69 échecs dans sept fichiers. Tous venaient des tests : liste ouverte au seul focus, compteur i18n, pays attendu `CH` pour `SU`. Tests adaptés, ces sept fichiers rejoués parmi douze : **571 réussis, aucun échec**.
- `npm run check` : 0 erreur. `lint-i18n-ownership` : vert.
- E2E non joués, captures non prises : à la fusion des lots.

## Relecture P1

1 MEDIUM, 5 LOW, corrigés en un lot : *Entrée* pendant une recherche en vol (M1) ; garde 229 étendue (L1, L5) ; pays lu avec l'adresse, avant les champs de modification (L2) ; texte à variable, ponctuation propre à chaque langue (L3) ; restes dits ci-dessus et refus de la facture relié au champ (L4).

- Rouge, composants de `49d7f9c39` et tests de la relecture : six fichiers, 12 échecs sur 489, tous des tests neufs ou complétés.
- Vert, 47 fichiers : 1363 réussis, 1 échec (test *q* de la Story 36-1, une flèche sous un texte tapé). Correction dans le champ de compte, puis ses fichiers de test rejoués : 9 fichiers, 429 réussis, aucun échec.
- `npm run check` et `lint-i18n-ownership` : verts, rejoués après cette correction. Tests Rust des catalogues non joués.

## Passe ciblée

3 LOW : après *Échap* pendant la recherche, une flèche désigne de nouveau le premier contact (C1) ; « Chargement… » et « Aucun contact » sont annoncés par une région `role="status"` permanente (C2) ; différence contacts et comptes dite ci-dessus, code inchangé (C3). Test ajouté pour le refus « client absent » relié au champ.

- Rouge, `ContactPicker` de `f7ad7e5f0` : 2 échecs sur 52 (C1, C2). Vert, 46 fichiers : 1103 réussis, aucun échec. `check` et `lint-i18n-ownership` : verts.

## Notes de version

- La liste des contacts ne s'ouvre plus dès que le curseur arrive dans le champ : elle s'ouvre au clic, à la frappe ou à la flèche, et ne cache plus les messages d'erreur voisins.
- Les lecteurs d'écran annoncent le champ de compte comme une liste de choix, avec son libellé et son erreur.
- *Administration → Paramètres* affiche le pays de la société sous son adresse.
