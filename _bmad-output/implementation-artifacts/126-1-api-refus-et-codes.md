# Story 126-1 : API, refus et codes (lot 6A)

Status: review

*Lot de l'Epic 126, parti de `epic/solde-v5` `fc7cfeab2`. Cinq issues, chacune avec la décision du Project Lead. Ni migration, ni règle comptable ou de TVA, aucun montant ne change. Quatre ruptures de l'API, chacune dans son propre commit.*

## Issues

| Issue | Verdict |
|---|---|
| #2156 | corrigé, **rupture** : un corps JSON refusé rend partout `400 VALIDATION_ERROR` |
| #2000 | corrigé, **rupture** : une route inexistante sous `/api/` rend `404 NOT_FOUND` en JSON |
| #1292 | corrigé, **rupture** : `ACCOUNT_IN_FOREIGN_CURRENCY`, qui nomme le compte |
| #1045 | corrigé, ajout : `details { reason, field }` d'un PDF refusé |
| #2020 | refusé par le Project Lead : comportement gardé, écrit au guide de l'API |

## Gestes et tests

- **#2156.** Un seul extracteur, `crate::extractors::Json`, remplace celui d'axum dans toutes les routes : même code, même forme, message dans la langue de l'installation qui nomme le champ quand Kesh le connaît. Les copies locales (réconciliation, essai d'e-mail) ont disparu. La garde `corps_json_garde.rs` refuse tout retour à l'extracteur d'axum dans une route. L'écran garde sa lecture d'un `422` sans JSON, en défense. Un second commit apprend à la garde des comptes cités (`textes_coherents.rs`) que 9999, dernière année admise, n'est pas un compte.
- **#2156, corps aplatis** (défaut trouvé au gate de l'epic). Cinq corps reçus aplatissent leurs champs (`#[serde(flatten)]`) : modification d'un code TVA, modification d'une facture fournisseur, saisie d'une écriture, création et modification d'une inscription à la TVA. serde y perdait le chemin, et le refus ne nommait plus le champ. Un seul désérialiseur, `extractors::champs_aplatis`, le garde ; la garde l'exige de tout corps aplati. Les autres `flatten` sont des réponses, ou le ramassage des champs inconnus de `line-attributes`, qui ne perd aucun chemin.
- **#2156, corps en octets.** Cinq routes lisent leur corps en octets : validation d'une facture, contre-passation, annulation d'un rapprochement, téléchargements PayPal et Stripe. Elles passent par `CorpsBrut` : un corps trop gros y rend le même `400` JSON. Sans `Content-Type`, elles acceptent toujours le corps ; le guide le dit. La garde tient leur liste, close, et refuse tout autre chemin vers l'extracteur d'axum. Le journal ne porte plus la valeur refusée.
- **#2156, refus neuf, seul dans son commit** (« un corps facultatif illisible est refusé ») : sur les trois premières de ces routes, un corps non vide qui n'est pas du JSON est refusé, et rien n'est écrit. Avant, un `{"acknowledgeVatStatus": false` tronqué validait la facture sans rendre la main. Un corps absent ou vide reste admis. Le Project Lead peut retirer ce commit seul.
- **#2000.** Le repli qui sert l'application ne reçoit plus les chemins `/api` et `/api/…`. `/mcp` n'est pas touché. L'essai de `password_recovery_e2e.rs`, qui s'appuyait sur l'ancien repli, est adapté.
- **#1292.** Rapprochement manuel, ventilation, et ventilation acceptée dans un lot : le compte en devise est refusé avant l'écriture, avec `details { accountId, currency }`. Solde d'ouverture d'un compte bancaire lié à un compte en devise, à la création ou après : même code, et la phrase envoie à l'écran « Soldes de départ », qui accepte les devises. Le contrôle central des lignes en devise reste derrière, en filet. La phrase ne porte pas le numéro du compte : `details.accountId` le désigne, et l'écran ne propose aucun compte en devise dans ces fenêtres ; laissé ainsi. Le commentaire faux d'`opening_line` est corrigé.
- **#1045.** `RaisonRefusPdf` (seize raisons) et `CHAMPS_DU_REFUS_PDF` (seize champs, sous leur nom dans l'API) sont des listes closes ; `refus_pdf_contrat.rs` les compare aux deux tableaux du guide. Les noms internes de la QR-facture ne sortent pas. Le lot de rappels porte les mêmes champs, à côté de `message`.
- **#2020.** Le guide dit que « 1_000.50 » est lu 1000.50, et que quelques champs plus stricts le refusent. Un test fixe cette lecture.

## Essais

- **Rust, rouge** (sources d'avant, essais neufs) : 243 joués, 32 en échec, sur les refus visés de #2156, #2000, #1292 et #1045. #2020 n'a pas de rouge : rien ne change.
- **Rust, vert** : 1800 joués, 1800 passés (`kesh-api` : bibliothèque et dix-sept binaires de test). Les autres essais adaptés par #2156 ont tourné avant son commit : 1341 joués, 1340 passés ; le seul échec, un cas d'essai mal choisi, est corrigé et repassé.
- **Relecture P1, rouge** : 223 joués, 6 en échec, tous attendus (corps trop gros, corps illisible sur les trois routes, liste des corps en octets, valeur au journal). **Vert** : 1631 joués, 1631 passés (bibliothèque et huit binaires).
- **Corps aplatis, rouge** (mécanisme neutralisé) : 22 joués, 6 en échec, un par corps et l'essai du gate. **Vert** : 1414 joués, 1414 passés (bibliothèque et neuf binaires).
- **Revue ciblée du correctif** : 0 au-dessus de LOW dans le code ; 1 MEDIUM au guide de l’API (un `422` périmé sur le type d’un champ de `vat`, corrigé, chemin cité éprouvé), la garde n’admet plus que `champs_aplatis` et dit ses angles morts.
- **Écran** : 384 joués, 384 passés (dix fichiers qui lisent ces refus) ; `npm run check` 0 erreur, 32 avertissements ; `lint-i18n-ownership` passé.
- **Non joués** : clippy, parcours Playwright, suite complète. Aucune capture à prendre : aucun écran ne change.

## Notes de version

- ⚠️ **API** : un corps JSON refusé (illisible, champ absent ou d'un autre type, `Content-Type` absent, corps trop gros) rend partout `400 VALIDATION_ERROR`, en JSON et dans la langue de l'installation. Une partie des routes rendait un texte anglais en `422`, `400`, `415` ou `413` (#2156).
- ⚠️ **API** : `POST /invoices/{id}/validate`, `POST /journal-entries/{id}/reverse` et `POST /reconciliation/transactions/{id}/cancel` refusent un corps non vide qui n'est pas du JSON (`400 VALIDATION_ERROR`), au lieu de le tenir pour absent. Sans corps, rien ne change (#2156).
- ⚠️ **API** : une route inexistante sous `/api/` rend `404 NOT_FOUND`, en JSON, au lieu de la page de l'application en `200` ou d'un `405` (#2000).
- ⚠️ **API** : un compte tenu en devise choisi pour un rapprochement manuel ou ventilé, ou pour le solde d'ouverture d'un compte bancaire, est refusé en `ACCOUNT_IN_FOREIGN_CURRENCY` (`details.accountId`, `details.currency`), au lieu d'`ACCOUNT_REQUIRES_CURRENCY` ou de `FX_MULTIPLE_CURRENCIES` (#1292).
- **API** : le refus d'un PDF (`INVOICE_NOT_PDF_READY`) dit sa raison et le champ à corriger, `details { reason, field }`, lisibles par un programme (#1045).
