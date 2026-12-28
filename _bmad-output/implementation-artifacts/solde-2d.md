# Epic de solde, lot 2D : prestataires, revue Wise et Stripe, tests

Status: review

Lot de douze issues, relues au code à `f173cc39c`. Aucune n'était réglée par la vague 1. Ni migration, ni route, ni code d'erreur neuf.

## Verdicts

| Issue | Verdict | Fichier |
|---|---|---|
| #1564 | corrigée | `kesh-reconciliation/src/provider_review.rs` |
| #1592 | corrigée | `kesh-reconciliation/src/stripe.rs` |
| #1632, #1633 | corrigées, même fonction | `kesh-reconciliation/src/wise.rs` |
| #1673 | corrigée | `kesh-api/src/routes/wise.rs`, un texte en quatre langues |
| #1619 | corrigée (doublon de code) | `routes/provider_accept.rs`, `routes/wise.rs` |
| #1620 | corrigée (coût d'une lecture) | `routes/wise.rs` |
| #1573 | corrigée (test) | `kesh-db/src/repositories/reconciliation_link.rs` |
| #1572, #1574 | corrigées (tests) | `tests/paypal_reconciliation_e2e.rs` |
| #1628 | corrigée (test) | `tests/stripe_reconciliation_e2e.rs` |
| #1618 | **sort du lot** | — |

**#1618** : deux annulations simultanées de la même écriture. La réponse à donner à la perdante (409 ou réussite) est une décision de produit et de contrat d'API. Relire sous verrou les comptes des autres lignes prendrait plusieurs verrous partagés, ce que l'ordre écrit à l'étape (6 bis) de `cancel_in_tx` exclut. À étudier à part.

## Gestes et tests

- **#1564.** Défaut latent : une transaction déjà comptabilisée recevait encore une proposition de règle si le prestataire admet le genre « Autre » au rattachement. Aucun des trois ne le fait aujourd'hui ; rien ne change à l'écran. Test : `s1564_…`.
- **#1592.** Une écriture qui ne nomme qu'un versement (`po_…`), comme des frais rendus saisis à la main, n'est plus un écart « Vente sans charge ». Il faut une charge (`ch_…`, `py_…`). Test : `s1592_…`.
- **#1632.** Un identifiant sans tiret avant le premier chiffre (`TRANSFER123`, `CARD_123`) est lu, pour les quatre genres connus, en majuscules seulement, avec ou sans `FEE-`. `MP3`, un IBAN ou « Salle12 » ne le sont pas. Le genre se compare séparateur compris : le mot « Transfer2 » ne lève la prudence pour aucun virement, à tiret ou non. Test : `s1632_…`.
- **#1633.** Dans un libellé écrit par l'acceptation, le nom de la contrepartie n'est plus lu : « Transfer-2 GmbH » ne désigne pas `TRANSFER-2`. Y sont encore lus un identifiant seul après ` · ` et tout mot déjà en majuscules (« Atelier (TRANSFER-9) ») : le doute penche vers la prudence. Un libellé dont le type est abrégé est lu en entier, comme avant. Tests : `s1633_…` et `identifiants_d_un_libelle`, où `conversion_order-12`, en minuscules dans le nom, n'est plus lu.
- **#1673.** Un paiement par carte groupé dont le compte de frais est archivé, non imputable, d'un autre type que charge ou égal au compte du solde était proposé, puis refusé. Il est « À examiner », sous le motif existant `fee_account_missing`. La revue emploie le jugement même de l'acceptation (`judge_counterparty`). L'acceptation garde ses refus. Test : `s1673_…` (quatre cas).
- **#1619.** `post_provider_entry` est la fin commune de `write_provider_entry` et du paiement groupé : libellé, exercice, écriture, avertissements de TVA. Comportement inchangé. L'inventaire des appels d'écriture passe de 35 à 34.
- **#1620.** La revue Wise relisait toutes les transactions des comptes pour trouver l'origine des frais. Cette seconde lecture ne porte plus que sur les origines cherchées, et disparaît s'il n'en manque pas. La première, celle du chargement commun de la revue, reste. Couvert par `frais_sans_origine_sur_le_meme_compte` et `ecarts` ; le gain n'est pas mesuré.
- **#1573.** Le nombre de `?` est comparé au nombre de valeurs liées, pour chaque mode, genre et usage. L'ordre des valeurs reste aux tests contre la base. Le mode cité par l'issue n'existe plus ; sa lecture par page est couverte.
- **#1572, #1574, #1628.** Trois chaînes sans test, justes : paiement en devise détaché, jamais réécrit ; conversion à deux écritures annulée d'un seul côté ; versement Stripe rattaché par la revue Wise.

## Angles morts assumés

- Un frais Wise isolé, PayPal ou Stripe dont le compte de frais est inutilisable reste proposé, puis refusé : #1673 ne porte que sur le paiement groupé.
- Un nom de contrepartie en majuscules qui a la forme d'un identifiant (« TRANSFER-2 GMBH ») est encore lu : l'autre transaction reste retenue par prudence. De même un nom fait d'un seul identifiant, quelle que soit la casse (« Transfer-2 ») : à montant égal, l'autre virement peut passer à tort pour « déjà comptabilisé ».
- Un identifiant ajouté à la main **en minuscules, dans** le nom écrit par l'acceptation n'est plus lu : sa transaction n'est pas reconnue, et une règle peut l'écrire une seconde fois. En majuscules, ou seul après ` · `, il est lu.

## Essais

Règle du lot : seulement les tests ajoutés ou modifiés, et ceux qui couvrent la fonction corrigée.

- **Rouge, sans correctif** : 11 joués, 7 rouges. Six pour la raison attendue (#1564, #1592, #1632, #1633, #1673 et `identifiants_d_un_libelle`) ; `s1574_…` attendait un mauvais motif de refus, corrigé dans le test.
- **Vert** : au commit `9f7194a9a`, 266 joués, 264 verts. Les deux rouges étaient des tests à accorder (`identifiants_d_un_libelle`, l'inventaire des appels d'écriture). Au commit `74f395d11` : 28 joués, 28 verts (module Wise et inventaire).
- **Relecture P1** (0/0/0/5, les cinq corrigés) : rouge sur les tests de lecture des identifiants, 24 joués, 3 rouges, chacun pour la raison attendue ; vert au commit `eef83c0f6`, 154 joués, 154 verts (`kesh-reconciliation` entier, trois tests du paiement groupé).
- **Front** : 2 fichiers Vitest, 65 tests verts ; `npm run check` sans erreur ; `lint-i18n-ownership` vert.
- Sans rouge préalable : #1572, #1574, #1628 (comportement déjà juste), #1573, #1619, #1620. Les commits intermédiaires n'ont pas été compilés un par un.
- **Non joués** : clippy, E2E Playwright, gate complet ; ils se jouent sur la fusion des lots.

## Notes de version

- Revue Stripe : des frais saisis à la main avec l'identifiant d'un versement ne sont plus signalés comme une vente sans charge.
- Revue Wise : un identifiant sans tiret est reconnu au libellé, et le nom d'une contrepartie qui ressemble à un identifiant n'empêche plus de proposer une autre transaction.
- Revue Wise : un paiement par carte dont le compte de frais est archivé ou inutilisable est « À examiner », au lieu d'être proposé puis refusé.
