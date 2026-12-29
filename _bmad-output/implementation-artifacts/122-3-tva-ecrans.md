# Story 122-3 : TVA, écrans (lot 2C)

Status: review

Base : `f173cc39c`. Écrans et catalogues seulement : ni Rust, ni migration, ni changement d'API. Aucune règle de TVA ni aucun montant ne change. `F` = `frontend/src/lib/features`.

| Issue | Prio | Verdict |
|---|---|---|
| #2261 | P3 | corrigée, quatre points |
| #2028, #2029 | P4 | corrigées (même geste) |
| #2027 | P4 | corrigée |
| #2030 | P4 | en partie : corrigée à l'écran ; la borne du serveur sort du lot |
| #2188 | P3 | corrigée |
| #2246 | P3 | corrigée pour le composant ; les écrans de baux ne sont pas dans cet arbre |
| #2153 | P4 | déjà corrigée par l'Epic 87 ; commentaire du type mis à jour |
| #2187 | P2 | en partie : blocage annoncé (`3d809959e`) ; le lien vers les décomptes manque |
| #2007, #2145 | P3, P4 | corrigées à la réunion des lots, tests seulement : `vat_form_export_e2e.rs` importe `common::tva` ; `vat_return_settlement_e2e.rs` emploie `common::decompte_tva` |
| #2026 | P4 | sort du lot : calcul du serveur, bases de développement seulement |

## Geste et test par issue

- **#2261**
  1. Revenir à la date affichée après l'échec d'une autre efface l'échec, sans relire (`vat-codes-at-date.svelte.ts`). Une relecture échouée à la même date le garde. Le chargeur des taux relit toujours : il n'a pas ce défaut.
  2. *Réessayer* du dialogue des attributs de ligne relit la liste de la date de l'écriture.
  3. `codesPourLaDate` retire le taux d'une autre date, pour le seul sélecteur : écriture, assistant TVA, facture client, facture fournisseur. Les calculs lisent toujours la liste d'origine.
  4. Le tableau « Parts des activités » se relit après tout enregistrement ou suppression d'un taux ou d'une activité.
  - Tests : `vat-codes-at-date.test.ts` (2), `LineAttributesDialog.test.ts`, `JournalEntryForm.vat.test.ts`, `VatActivitiesSection.test.ts`. `vat-code-select.test.ts` tient `codesPourLaDate` ; l'assistant et les deux factures ont leur test depuis la relecture P1.
- **#2028, #2029** (`F/vat-recoding`). Un onglet dont l'affichage a échoué n'est plus dit périmé. Une page reçue après l'application de l'autre onglet est ignorée. La phrase « relancez l'affichage » est dans une région vivante, hors des panneaux : elle est annoncée à l'ouverture de l'onglet. Tests : `VatPairingTab.test.ts` (2 neufs, 1 adapté).
- **#2027** (`vat-assistant.ts`, `VatAssistant.svelte`). Au-delà de 1'000'000'000'000.00, borne du serveur, le refus paraît sous le montant ou la TVA facturée, dans la langue de l'utilisateur. Tests : `vat-assistant.test.ts`, `VatAssistant.test.ts`.
- **#2030** (`lib/shared/utils/motif.ts`, levée d'un gel, déverrouillage des livres). 500 caractères au plus, comme les réouvertures ; refus sous le champ, bouton inactif. Tests : `AccountFreezeDialogs.test.ts`, `settings-page.test.ts`.
- **#2188** (`VatFormBoxDetail.svelte`). Sous le détail des chiffres 200 et 235, une phrase donne l'excédent reporté et le montant du décompte. Elle ne paraît que si l'écart entre le chiffre et ses lignes est positif et le même aux deux chiffres. Test : `VatFormBoxDetail.test.ts`, avec contre-preuves.
- **#2246** (`VatCodeSelect.svelte`). Le sélecteur reçoit les attributs de `FormField` : identifiant, description, erreur, obligation. Test : `VatCodeSelect.test.ts`.

## Manuel

`rapports-comptables.tex` (détail d'un chiffre), `plan-comptable.tex` et `ecritures-comptables.tex` (motif de 500 caractères au plus). PDF non régénérés.

## Reste ouvert

- #2030, à laisser ouverte : le serveur accepte encore, par l'API, un motif de plus de 500 caractères au déverrouillage des livres et à la levée d'un gel. Le manuel dit 500 : vrai à l'écran seulement. Un refus neuf est à décider.
- #2246 : raccorder les écrans de baux quand les deux branches seront réunies.
- #2187, à laisser ouverte : le blocage nomme la période et dit de rouvrir le décompte, mais le lien vers les décomptes que l'issue demande n'existe pas.

## Relecture P1 : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW

Chaque constat a été vérifié au code ; aucun n'est réfuté.

- **M1**, corrigé : le sélecteur de l'assistant TVA n'affiche plus le taux d'une autre date.
- **M2**, corrigé : revenir à la date affichée pendant la lecture d'une autre ne relit rien ; la réponse tardive est ignorée. Exception : si la dernière lecture de cette date a échoué, elle est relue.
- **L1, L2** : #2030 et #2187 restent en partie ouvertes, voir ci-dessus.
- **L3**, corrigé dans les deux onglets : un échec reçu après l'application de l'autre onglet est ignoré. Passe ciblée, corrigée à la réunion des lots : un ancien refus de borne s'efface lui aussi.
- **L4**, corrigé : commentaire de `JournalEntryForm.svelte`.
- **L5**, corrigé pour les tests des deux factures ; les captures des états neufs manquent toujours.

## Notes de version (à reprendre au CHANGELOG)

- Écritures et factures : le sélecteur de code TVA n'affiche plus le taux d'une autre date pendant une lecture ou après un échec.
- Écritures : revenir à la date déjà lue après un échec de lecture efface l'avis d'erreur.
- Attributs d'une ligne : *Réessayer* relit les codes TVA à la date de l'écriture.
- Paramètres → TVA : le tableau « Parts des activités » se met à jour après l'enregistrement d'un taux ou d'une activité.
- Recoder la TVA : l'onglet à relancer le dit à son ouverture, et n'affiche plus de résultats dépassés.
- Assistant TVA : un montant trop grand est refusé sous le champ.
- Levée d'un gel, déverrouillage des livres : le motif compte 500 caractères au plus.
- Décompte TVA : le détail des chiffres 200 et 235 montre l'excédent reporté quand le chiffre 235 s'arrête à zéro.

## Essais

- **Rouge**, correctifs retirés : 14 échecs sur 492 tests (11 fichiers), un au moins par issue corrigée. Celui du sélecteur (#2261, point 3) échouait au montage du test, non sur le défaut : montage corrigé, puis revu rouge pour la bonne raison (« 8,1 % » affiché).
- **Vert** : 253 fichiers des dossiers touchés et de `lib/shared`, 5 473 tests passés sur 5 475. Les deux échecs, ce même montage et le compteur `sitesTotal` (6734 → 6738), sont corrigés et rejoués : 13 fichiers, 322 tests verts.
- `npm run check` : 0 erreur. `lint-i18n-ownership` : vert.
- Catalogues (`cargo nextest -p kesh-i18n`) : 46 tests verts.
- **Relecture P1**, rouge : 5 échecs sur 159 (5 fichiers), un par test neuf ; pour les deux factures, l'appel de `codesPourLaDate` a été retiré le temps de l'essai. Vert : 89 fichiers, 2 199 tests (codes TVA, écritures, recodage, factures client et fournisseur). `npm run check` : 0 erreur.
- N'ont pas tourné : E2E, `npm run build`, construction du manuel, captures, suite Vitest entière.
