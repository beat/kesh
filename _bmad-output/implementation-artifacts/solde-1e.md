# Solde, lot 1E : multi-devises, écrans

Status: review

*Fiche du 2026-12-28. Code lu à `2e3df367f`. Douze issues P3 et P4. Écrans et textes seulement : ni migration, ni route, ni code d'erreur, ni règle comptable.*

## Issues

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #1314 | corrigée | l'écriture ou la conversion abandonnée pendant l'attente d'un cours le dit (avis et message au pied) | `JournalEntryForm.fx.test.ts`, `ConversionAssistant.test.ts` (AC-9 b) |
| #1315 | corrigée | le refus d'un solde de départ s'efface quand on corrige sa ligne | `opening-balances-page.test.ts` |
| #1317 | corrigée | quitter une écriture modifiée demande confirmation, par la garde partagée `guardUnsavedChanges` | `JournalEntryForm.unsaved.test.ts` |
| #1306 | corrigée | la ligne en devise du grand livre se place par une constante nommée ; aucun changement à l'écran | `GeneralLedgerView.test.ts` |
| #1485 | corrigée | la liste des comptes d'une règle dit la devise du compte | `RuleFormModal.test.ts` |
| #1318 | corrigée | la page Conversion renvoie le rôle Consultation aux écritures | `conversion-page-guard.test.ts` |
| #1312 | corrigée | un refus de cours offre *Récupérer le mois*, *Reprendre le cours attendu*, *Garder mon cours* ; aucun n'envoie seul, car la différence de change peut bouger | `ConversionAssistant.test.ts` |
| #1930 | corrigée | dialogue de correction, condition et cinq clés retirés | tests du dialogue retirés, `textes_coherents.rs` |
| #1286 | corrigée | « AFC corrigé : 0.8850 » sur une ligne, la date sur la suivante | `ExchangeRatesScreen.test.ts` |
| #1316 | corrigée | « Cours, ligne 2 (numéro et nom du compte) » ; soldes de départ, cours de change et colonnes de la conversion de même | les quatre fichiers de ces écrans |
| #1320 | corrigée | en société mono-devise, le message dit que le multi-devises n'est pas activé ; cas écrit au guide de l'API | `fx-support.test.ts` |
| #1324 | corrigée | tests manquants : date changée juste avant l'envoi, ligne retirée, cours d'une ligne relue, rang d'un frais refusé, liste des comptes en échec | `JournalEntryForm.fx.test.ts`, `ConversionAssistant.test.ts`, `conversion-page.test.ts` |

## Essais joués

- Rouge : production du départ remise sous les tests neufs, 23 échecs attendus sur 249 ; les trois tests de #1317 rouges sans la garde ; quatre mutations pour #1324, 5 échecs sur 41. #1306 et l'erreur de chargement de la page Conversion (#1324) couvrent un comportement déjà juste : non vus rouges.
- Vert : 761 sur 761 (27 fichiers : ceux touchés et les gardes i18n) à `52e95964f` ; les soldes de départ rejoués après la correction d'un type de test. Un commentaire seul a changé depuis (`afdd09870`).
- `npm run check`, `npm run lint-i18n-ownership` : 0 erreur ; la première passe en rendait une, un type dans un test de #1315, corrigée.
- Rust : `textes_coherents` : 81 sur 82 à `52e95964f` ; le rouge, un numéro de compte cité dans un commentaire, corrigé, ce test rejoué seul est vert.
- E2E et captures : non joués par lot ; ils se jouent sur la réunion des lots.

## À jouer sur la réunion des lots

- `fx-entries.spec.ts` : test « 4 bis » neuf (#1317, #1316).
- `exchange-rates.spec.ts` : mention sur une ligne et date dessous (#1286).
- Captures : saisie en devise (message au pied, dialogue de sortie) ; Conversion (refus de cours et ses boutons, conversion abandonnée) ; Cours de change (case corrigée) ; règle d'affectation (liste des comptes) ; grand livre d'un compte en devise.

## Limites

- L'assistant Conversion n'a pas de garde de saisie non enregistrée : hors de #1317.
- *Annuler* du formulaire d'écriture perd la saisie sans demander, comme avant ; le manuel le dit.

## Notes de version

- Une écriture ou une conversion que Kesh n'enregistre pas, parce qu'un cours a changé entre-temps, le dit.
- Quitter une écriture en cours de saisie demande confirmation.
- L'assistant Conversion propose quoi faire quand un cours est refusé, et n'est plus ouvert au rôle Consultation.
- Le refus d'un solde de départ s'efface quand vous corrigez sa ligne.
- La mention d'un cours corrigé par l'AFC tient sur une ligne.
- Les règles d'affectation montrent la devise des comptes.
- Les champs « Cours » et « CHF » ont un nom distinct pour les lecteurs d'écran.
