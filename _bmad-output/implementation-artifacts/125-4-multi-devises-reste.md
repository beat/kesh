# Story 125-4 : multi-devises, reste (lot 5D)

Status: review

*Lot de l'epic de solde, parti de `epic/solde-v2` `b09db5f22`. Huit issues lues au code avant toute correction. Aucun montant calculé ne change. Ni migration, ni route, ni champ, ni code d'erreur neufs.*

## Issues

| Issue | Verdict |
|---|---|
| #1279 | corrigé (tests) |
| #1287 | déjà corrigé (Story 113-6b), test ajouté |
| #1292 | sorti : code d'erreur rendu par l'API, question posée |
| #1300 | corrigé (test) ; la moitié TVA n'a plus d'objet |
| #1304 | mesuré, code laissé |
| #1310 | corrigé : deux interruptions atteignables, hors des sites cités |
| #1322 | corrigé (écrans) ; côté serveur, pas une copie |
| #1379 | sorti : limite de fréquence et refus neufs, question posée |

## Gestes et tests

- **#1279.** Les courses « première ligne » et « lien bancaire » passaient sans les lectures verrouillantes : la première lecture ordinaire venait après l'attente, donc sur un état à jour. Le changement de devise s'y fait maintenant dans une transaction dont l'instantané est ouvert avant l'attente. La course « réglages de facturation » vérifie en plus que le changement attend les réglages sans tenir le compte. Preuve par retrait du verrou : les trois rougissent.
- **#1287.** Le battement d'activité écrivait la session en la cherchant par son jeton ; un import, qui vide puis remplit la table des sessions, s'interbloquait avec lui. La Story 113-6b l'a fait passer par la clé primaire (`SET_IDLE_DEADLINE_SQL`). Le test `battement_pendant_un_import_attend_sans_interblocage` rend l'erreur 1213 si l'écriture repasse par le jeton. Il ne couvre que le battement, seul suspect nommé par l'issue ; les autres écritures pendant un import n'ont pas été éprouvées.
- **#1300.** `balance_agee_inchangee` tournait sans facture : une facture ouverte de 73.00 CHF y est, et aucun autre montant. Le rapport de TVA par taux a été retiré par la Story 83-6 ; la lecture en CHF d'une ligne en devise pour le décompte est tenue par `une_ligne_en_devise_est_lue_en_chf` (`vat_form_repository.rs`).
- **#1304.** Mesure sur 200 000 lignes et 200 comptes, médiane de neuf : la balance entière prend 1796 ms avec les sommes en devise, 1498 ms sans, soit environ 1,5 µs par ligne ; pour un compte du grand livre, aucun surcoût visible (8 ms avec, 13 ms sans, dans le bruit). Le gain ne vaut pas deux formes de la requête, à garder égales.
- **#1310.** Les sites cités sont corrigés (`purchase_invoice_totals`, Story 111-1) ou bornés : un avoir relit des lignes stockées en `DECIMAL(19,4)`, 200 au plus par facture. Deux autres sommes interrompaient la requête, montants de la requête non bornés : la conversion entre devises (solde du compte de conversion, écart de change) et la ventilation d'une transaction (`validate_split_balance`). La première rend le `400 VALIDATION_ERROR` d'un total trop grand, déjà rendu par `POST /journal-entries` ; la seconde, le refus de déséquilibre existant. Tests : `conversion_sommes_qui_debordent_rendent_400`, `validate_split_balance_somme_qui_deborde_est_un_desequilibre`.
- **#1322.** Une seule définition de `syncDerivedChf` (`syncRow` retirée), `usableFxAccount`, `rateIndicatorLabel` et `decimals`. `validate` de la conversion et `draft_to_new_entry` font deux passages opposés, dans deux crates : laissés. Aucun texte ne change à l'écran. `sitesTotal` : 6769 − 4 = 6765.

## Questions

- **#1292** — une contrepartie en devise à `POST /reconciliation/manual`, `/split` et dans une ventilation acceptée par lot rend `ACCOUNT_REQUIRES_CURRENCY`, « Ligne N ». (a) Rendre `ACCOUNT_IN_FOREIGN_CURRENCY` avec le compte et sa devise, comme les factures, les règlements et les règles : **recommandé** ; un client de l'API qui lit l'ancien code devra suivre. (b) Garder : les deux dialogues ne proposent déjà aucun compte en devise, seul un client de l'API voit ce refus.
- **#1379** — `POST /exchange-rates/fetch` n'est freiné que par unité (mois ou jour), quinze minutes. (a) Limite par utilisateur ou clé d'API, `429` au-delà : **recommandé**, sur le modèle des limites existantes, le nombre étant à fixer. (b) Seulement espacer la récupération automatique. (c) Garder.

## Essais

- **Rust, rouge** (verrous retirés, écriture de session par le jeton, sommes non bornées) : cinq tests en échec, ceux de #1279 (trois), #1287 et #1310 ; `balance_agee_inchangee` passe, il garde sans rien corriger. Ventilation, ancien code : le test neuf en échec, sur 7 joués.
- **Rust, vert** : 118 joués, 118 passés, sur le code des commits `ab5ae6286` à `01eb75ec5` (cinq binaires de test et les tests d'équilibre de `kesh-core`) ; ventilation, 7 joués, 7 passés.
- **Écran** : 1180 tests joués, 1180 passés (écritures, soldes d'ouverture, garde des clés) ; `npm run check` 0 erreur, 32 avertissements ; `lint-i18n-ownership` passé.
- **Non joués** : clippy, parcours Playwright, suite complète. Aucune capture à prendre : rien ne change à l'écran.

## Notes de version

- Une conversion entre devises ou une ventilation envoyée à l'API avec des montants démesurés est refusée avec un message, au lieu d'interrompre la requête (#1310).
