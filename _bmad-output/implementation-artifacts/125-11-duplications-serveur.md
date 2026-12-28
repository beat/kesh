# Story 125-11 : duplications du serveur (lot de 8 issues)

Status: review

*Lot 4H de l'Epic 125, parti de `79385de6c`. Aucun changement de comportement, de texte, de règle ni de contrat de l'API ; ni migration, ni route, ni code d'erreur.*

| § | Issue | Verdict |
|---|---|---|
| 1 | #1515 | contrôles communs partagés |
| 2 | #1516 | écriture du lien partagée |
| 3 | #1517 | doublons et lignes à écrire partagés |
| 4 | #1520 | la seule vraie copie partagée ; une question |
| 5 | #1522 | société : partagé ; contacts : laissés |
| 6 | #1523 | journal des écritures : une requête au lieu de deux ; couche des services : laissée |
| 7 | #1529 | un site ; les autres laissés |
| 8 | #1513 | `/health` partagé ; `/auth/me` et `/auth/logout` laissés |

## § 1 — #1515 : les contrôles d'une proposition

Quatre aides dans `routes/reconciliation.rs`, appelées à la place des copies, au même rang :

| Aide | Appelée par | Refus |
|---|---|---|
| `pending_for_proposal` | facture client, facture fournisseur, TVA | `BANK_TRANSACTION_NOT_FOUND`, `RECONCILIATION_ALREADY_RECONCILED` |
| `strictly_pending_for_proposal` | éclatement, règle | `RECONCILIATION_TRANSACTION_NOT_PENDING` |
| `open_fiscal_year_for_proposal` | éclatement, règle, TVA | `RECONCILIATION_FISCAL_YEAR_CLOSED` |
| `link_for_proposal` | éclatement, règle, TVA | `RECONCILIATION_ALREADY_RECONCILED`, `race_during_update` |

L'éclatement prend aussi `active_bank_ledger_for_proposal`, que la règle et la TVA partageaient déjà.

**Verrous et rejeu** : aucune aide n'ouvre ni ne conclut de transaction, et l'ordre des appels est celui d'avant. Seul l'exercice est verrouillé, à la même place. Un refus reste un `FailedProposal`.

**Seul écart, au journal du serveur** : lors d'une panne de base, `site` désigne la ligne de l'aide. `context` nomme toujours l'appelant, sauf pour le compte de banque de l'éclatement, qui prend le contexte de l'aide partagée. Au lien de l'éclatement, le champ `error` commence maintenant par « Erreur SQLx : ». La réponse est la même.

**Laissé** : la garde du montant nul (huit lignes, deux fois).

## § 2 — #1516 : l'écriture du lien

- `post_manual_once` et `post_split_once` passent par `reconciliation::mark_reconciled_in_tx`, dont la requête est la leur. L'erreur de base reste `DbError::Sqlx` : un interblocage se reconnaît et se rejoue comme avant.
- Les deux rattachements (à un règlement, à une écriture) partagent `reconciliation_link::write_link`.
- `bank_account_closed_inventory` : 52 → 48 sites ; un inventaire clos (`APPELANTS_DU_LIEN`) y nomme les quinze appelants des aides de lien, prestataires compris, et l'endroit où chacun refuse un compte clos.

## § 3 — #1517 : les imports

`apply_duplicate_lines_choice` (CAMT et CSV) applique le choix sur les doublons et le note pour la trace. `rows_from_drafts` (CAMT, CSV et saisie à la main) écrit l'entête et les lignes. Le CSV mettait `statement_id` à vide ; son analyseur rend toujours vide, le résultat est le même.

## § 4 — #1520 : la pagination

Articles et factures refusent en `400` avec les mêmes messages : `routes::limits::limite` et `decalage` les servent tous deux. Les autres listes écrêtent en une ligne ; une aide coûterait autant qu'elle retire. Aucune borne ni défaut ne change.

## § 5 — #1522 : société et contacts

- **Société** : les cinq gestes de *Paramètres* passent par `save_company`, qui enregistre et trace. Les champs reportés viennent de `company_update_of`, déjà à l'assistant.
- **Contacts, laissés** : la validation est déjà commune. Réunir les corps de création et de modification demanderait `#[serde(flatten)]`, qui change les messages de refus d'un corps invalide.

## § 6 — #1523 : les rapports

`journal_report::generate` écrivait deux fois la même requête, à la clause du journal près. La clause n'est ajoutée que demandée : les deux requêtes envoyées sont celles d'avant, à l'indentation près. Les fonctions de `services/rapports.rs` sont minces, typées et déjà factorisées.

## § 7 — #1529 : l'arrondi au centime

- **Remplacé** : le message du montant minimum (`errors.rs`) prend `Money::round_to_centimes`. Un test tient l'égalité : mode, signe et échelle, sur douze valeurs.
- **Déjà réglés** : `company_invoice_settings.rs`, et l'écran (`toCentimeNumber` n'existe plus).
- **Laissés** : `fixed` (`reconciliation_group.rs`) arrondit à deux ou quatre décimales et complète l'échelle, ce n'est pas la même fonction ; `kesh-payment` n'a pas de dépendance interne, par choix ; `kesh-qrbill`, `kesh-i18n` et le pour-cent des projets, hors des sites de l'issue.

## § 8 — #1513 : `/health`, `/auth/me`, `/auth/logout`

- `applyHealthBody` pose les cinq réglages lus de `/health`, au démarrage et au ping de l'état dégradé. Restent propres à chacun : le démarrage lit le corps même en `503`, le ping l'ignore.
- `/auth/me` et `/auth/logout` : une ligne d'appel chacun, et des suites différentes (délai, forme contrôlée, abandon borné). Laissés.

## Essais joués

- **Avant** (base, sans changement Rust) : 500 sur 501. **Après** : 508 sur 509, les mêmes essais et huit de plus : rapprochement (lot, éclatement, règle, geste manuel, rattachements, TVA), rejeu sur interblocage, imports, relevé à la main, société, journal des écritures, gardes.
- **Le même échec avant et après**, étranger à ce lot : `arrondi_centime_garde`, famille 1, compte 14 précisions au lieu de 12 dans `kesh-report/src/pdf.rs`. À recompter sur la branche de l'epic.
- **Complément**, vert : 111 sur 111 (registre de l'audit, noms de fichiers, montant minimum, articles, exports, acteur des clés d'API).
- **Écran** : 81 sur 81 (six fichiers : `/health`, page racine, bandeau, session, clés de traduction) ; `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.
- **Après la relecture** (essais et commentaires seulement), vert : 18 sur 18 (inventaires du compte clos, import CSV forcé, doublons CAMT) ; écran 21 sur 21 (page racine, `/health`).
- **Non joués** : clippy, E2E, gate complet. L'égalité des requêtes et des refus tient aussi à la relecture du diff : une panne de base au milieu de chaque étape n'a pas d'essai propre.

## Notes de version

Rien de visible : aucune entrée au CHANGELOG.

## Différences trouvées entre copies, laissées

- `auto_match_rejected_at` : voir la première question.
- La règle et la TVA contrôlent que la transaction est en CHF ; la facture client, la facture fournisseur et l'éclatement non. Les imports bancaires refusent déjà une autre devise.
- La saisie à la main d'un relevé annule la transaction avant chaque refus ; le CAMT et le CSV la laissent s'annuler en sortant.
- `round_dp(2)`, l'arrondi au pair, reste à `transition_tva.rs`, `solde_tva.rs`, `invoices.rs` et au pour-cent d'`errors.rs`. Règle de montants : non touchée.

## Questions au mainteneur

1. **Rapprocher une transaction dont le rapprochement avait été rejeté.** L'éclatement, la règle, le geste manuel, la TVA et les rattachements effacent la date du rejet ; la facture client, la facture fournisseur et le versement groupé la gardent. Le lot refuse d'avance une transaction rejetée : l'écart ne se voit que si le rejet arrive pendant l'acceptation. L'API et l'export montrent cette date.
   - (a) Les trois l'effacent aussi, et partagent alors la même requête **[recommandé]**.
   - (b) Rien ne change.
2. **Une page demandée trop grande.** Articles et factures répondent `400` ; les autres listes ramènent la demande au plafond. Les défauts (20, 50, 100) et les plafonds (100 à 1000) diffèrent aussi.
   - (a) Rien ne change, et `docs/api-external.md` le dit **[recommandé]** : unifier changerait le contrat de l'API.
   - (b) Une seule règle pour toutes les listes, dans une story à part.
