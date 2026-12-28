# Epic de solde, lot 1B : prestataires, réglages, acceptation et verrous

Status: review

Lot de dix issues, relues au code à `2e3df367f` (v0.31.0). Ni migration, ni route, ni code d'erreur neuf, ni changement d'écran.

## Verdicts

| Issue | Verdict | Fichier de production |
|---|---|---|
| #1851 | corrigée | `routes/provider_accept.rs`, `wise.rs`, `stripe.rs` |
| #1541 | corrigée | `routes/provider_accept.rs` |
| #1493 | **retirée, traitée dans un autre epic** | — |
| #1477 | corrigée | `routes/provider_accept.rs`, `repositories/provider_review.rs` |
| #1542 | corrigée | `repositories/bank_accounts.rs` |
| #1475 | corrigée | `entities/bank_account.rs`, `routes/bank_accounts.rs` |
| #1570, #1661 | corrigées, un seul geste | `kesh-reconciliation` : `provider_review.rs`, `paypal.rs`, `wise.rs`, `stripe.rs` |
| #1614 | corrigée | `routes/wise_imports.rs` |
| #1476 | **sort du lot** pour son point principal | — |

**#1476** : un compte bancaire qui a déjà servi à un lot de paiement peut devenir un compte PayPal. Le refuser, ou dater l'écriture autrement, est une décision de produit et une règle comptable. Seul le test manquant qu'elle signale (la garde de la devise du compte du plan, de CHF vers EUR et compte archivé) est écrit.

## Ordre des verrous

Aucun ordre neuf.

1. Verrous nommés des comptes bancaires, par identifiant croissant : ceux des transactions, et maintenant ceux des contreparties (#1851).
2. Écritures à rattacher, puis les lignes que prennent les écritures.
3. En dernier, la ligne des comptes bancaires en verrou **partagé**, par identifiant croissant (#1541) : la place qu'elle a déjà chez les autres écrivains (`recheck_open_locked_in_tx`).

## Gestes et tests

- **#1851.** Un retrait, une règle ou un paiement par carte vers une banque prend aussi le verrou des comptes bancaires de sa contrepartie. La réception de la banque et la proposition ne passent plus en même temps. Un compte lié à la contrepartie après la lecture préalable périme la proposition. Tests : `s1851_*` (trois, dont deux courses), `contreparties_declarees_au_moteur`. *Reste, connu et écrit au code* : le verrou nommé est rendu avant le commit.
- **#1541.** Après la dernière écriture, le lot relit sous verrou ses comptes bancaires autres que ceux du prestataire : la destination d'un versement, la banque d'un retrait. Prestataire, compte du plan, type, archivage ou clôture changés : tout est annulé et rejoué sur leur nouvel état, trois fois au plus, puis `409 OPTIMISTIC_LOCK_CONFLICT`. Un changement de nom ne compte pas : rien n'est refusé à tort. Test : `s1541_destination_changee_pendant_l_acceptation`. *Les réglages du compte de prestataire lui-même (compte de frais) sont l'objet de #1493, traitée ailleurs.*
- **#1477.** À l'acceptation, la vente doit être la seule de l'exercice à porter l'identifiant, et les deux moitiés d'une conversion doivent être seules possibles : la règle que la revue applique déjà. Motifs existants (`entry_changed`, `conversion_pair_changed`). Une vente contre-passée ou une transaction hors de l'exercice ne compte pas. Un cas ambigu se rattache à la main, comme avant. Tests : `s1477_*` (deux).
- **#1542.** Une carte de crédit n'est plus admise comme compte de versement : `reason: credit_card`, sous le code existant. L'acceptation l'a toujours refusée. Un réglage déjà posé ne se rejuge pas au `PUT` qui ne le change pas. Tests : `creer_un_solde_stripe_et_ses_refus`, `destination_devenue_inutilisable_…`, test unitaire de `destination_refusal`.
- **#1475.** Un champ inconnu de `paypal`, `wise` ou `stripe` est refusé (`400 VALIDATION_ERROR`) au lieu de vider le compte de frais. Le libellé se compare comme la base le compare : corriger une majuscule ou un accent reste possible sur un compte qui a des transactions. Test : `modifier_un_solde_paypal`.
- **#1570, #1661.** Un libellé trop long abrège son début ; l'identifiant reste entier (`label_keeping_tail`). Un libellé de 200 caractères ou moins ne change pas, et la lecture des identifiants dans les écritures déjà passées n'est pas touchée. Tests : `libelle_au_plafond_garde_l_identifiant` (PayPal, Wise), `s1570_libelle_au_plafond_l_ecriture_reste_reconnue`.
- **#1614.** Une coupe dans un séparateur n'en laisse pas de reste ; les deux devises d'une conversion, texte libre du fichier, sont bornées à 64 caractères. Le doublon se juge sur l'identifiant et le sens, non sur ce texte. Tests : trois tests unitaires de `wise_imports`.

## Essais

Règle du lot : seulement les tests ajoutés ou modifiés, et ceux qui couvrent la fonction corrigée.

- **Rouge, sans correctif** : premier essai, 6 joués, 6 rouges, chacun pour la raison attendue (seconde écriture, ancien compte de frais — test retiré avec #1493 —, versement vers un compte PayPal, vente ou paire ambiguë acceptée). Second essai, 18 joués, 8 rouges. L'un d'eux, `creer_un_solde_stripe_et_ses_refus`, l'était à cause de son montage, corrigé depuis : pour #1542, le rouge utile est celui de la revue (`destination_devenue_inutilisable_…`).
- **Vert, avec tous les correctifs** : 82 joués, 82 verts, sur le code du commit `3506603ec`. Après le resserrement de deux tests : 2 joués, 2 verts. Après le retrait de #1493 : 22 joués, 22 verts (acceptation PayPal, Wise et Stripe). Les commits intermédiaires n'ont pas été compilés un par un.
- Sans rouge préalable : `s1851_banque_liee_a_la_contrepartie_apres_le_prevol`, `contreparties_declarees_au_moteur`, `tete_vide_et_note_rognee_la_premiere` et le test de #1476 (couverture seule).
- **Non joués** : clippy, E2E, gate complet ; ils se jouent sur la fusion des lots.

## Notes de version

- Accepter une proposition PayPal, Wise ou Stripe pendant que vous rattachez l'autre côté du même virement ne crée plus de seconde écriture.
- Changer, clore ou archiver le compte de versement pendant l'acceptation d'un versement Stripe ne laisse plus passer d'écriture vers l'ancien réglage.
- Une vente ou une conversion devenue ambiguë depuis la revue n'est plus acceptée : relisez la revue.
- Une carte de crédit ne peut plus être le compte de versement d'un compte Stripe.
- Vous pouvez corriger les majuscules ou les accents du nom d'un compte de prestataire qui a déjà des transactions.
- API : dans `paypal`, `wise` et `stripe`, un champ mal orthographié est refusé au lieu d'être ignoré.
- Le libellé d'une écriture de prestataire garde toujours l'identifiant de la transaction, même très long.
