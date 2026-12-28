# Story 125-10 : messages et petits composants (lot de 8 issues)

Status: review

*Lot 5J de l'Epic 125, parti de `af9bd05d3`. Ni migration, ni route, ni code d'erreur, ni champ d'API neuf. Les textes changent dans les quatre langues ensemble.*

| § | Issue | Verdict |
|---|---|---|
| 1 | #1871 | corrigée |
| 2 | #1774 | corrigée (compte archivé, et compte gelé, même geste) |
| 3 | #1768 | corrigée |
| 4 | #1790 | corrigée |
| 5 | #1829 | corrigée |
| 6 | #1202 | corrigée ; deux textes propres restent, voulus |
| 7 | #1704 | corrigée par le texte ; la règle ne change pas |
| 8 | #1707 | corrigée |

## § 1 — #1871 : un brouillon s'enregistre sans relire les réglages

**Défaut.** *Enregistrer* relisait les paramètres de facturation et refusait si le compte débiteurs ou le compte de produit par défaut avait changé depuis l'ouverture, ou si la lecture échouait.

**Preuve que le serveur garde le contrôle, dans tous les cas** (`crates/kesh-db/src/repositories/invoices.rs`) :
- la création, la modification et l'enregistrement d'une facture émise ailleurs (`create_external`, par `inserer_un_brouillon`) n'écrivent qu'un **brouillon** : aucune écriture au journal, aucun compte par défaut retenu ;
- le compte de produit choisi sur une ligne est contrôlé à ces trois gestes (`validate_line_revenue_accounts_in_tx`) ;
- `validate_invoice` relit les réglages dans sa transaction : comptes absents refusés (`ConfigurationRequired`), comptes désignés verrouillés et contrôlés (`lock_designated_accounts_in_tx`), compte de produit par défaut contrôlé de nouveau.

**Ce que le serveur ne garde pas** (relecture P1, L1). `validate_invoice` impute une ligne sans compte au compte par défaut du moment (`l.revenue_account_id.unwrap_or(default_revenue_account_id)`) et garde le code TVA enregistré (`l.vat_code_id`). Ses avertissements portent sur le statut TVA, le montant de TVA, le pays du client, l'autoliquidation et la TVA différée : aucun ne compare le code au compte. Le défaut changé pendant la saisie, la ligne finissait donc au nouveau compte avec le code proposé pour l'ancien, en silence.

**Geste** (`InvoiceForm.svelte`). Le contrôle et ses deux messages sont retirés. Une ligne **codée** et sans compte garde le compte par défaut que l'écran montrait, si les réglages, relus à l'envoi, en donnent un autre ; sinon elle reste sans compte. Une lecture en échec ne retient pas l'envoi. Une ligne sans code ne fait rien relire. L'attente des lectures de TVA en cours reste, et précède maintenant le contrôle du client : un client, un prix ou un fichier changé pendant cette attente est toujours contrôlé.

**Tests** (`InvoiceForm.test.ts`). Réglages illisibles ou changés : le brouillon part. Compte par défaut changé pendant la saisie : la ligne codée garde le compte affiché, la ligne sans code suit le défaut. Les cinq cas « tapé pendant l'attente » portent sur l'attente de la TVA.

## § 2 — #1774 : ouvrir le compte archivé que nomme un refus

**Geste.** Le motif affiché à la place de *Annuler* donne le numéro du compte : ce numéro devient un lien vers `/accounts?account=<numéro>`. Le plan comptable s'ouvre archivés affichés, amène la ligne à l'écran et la marque. Trois endroits, un composant (`shared/components/CancelBlockedMotive.svelte`) : règlement d'une facture client, règlement et annulation d'une facture fournisseur. Un compte **gelé** a le même lien.

L'issue supposait un identifiant de compte dans la réponse. Il n'est pas nécessaire : le numéro est unique par société (`uq_accounts_company_number`). L'API ne change pas. **À dire dans la PR** : c'est un écart à la lettre de l'issue.

La marque et les archivés affichés suivent l'adresse : *Plan comptable*, au menu, les retire sans remonter la page. Un numéro absent du plan comptable se dit (`accounts-target-missing`). La ligne d'un compte archivé visé garde un contour net : seul son contenu est estompé. Le manuel (`facturation.tex`, `factures-fournisseurs-et-paiements.tex`) dit que le numéro ouvre le plan comptable ; PDF à la release.

**Captures à prendre** : le motif et son lien (facture client, facture fournisseur) ; la ligne visée, active, puis archivée ; l'avis « introuvable ».

**Tests** : `InvoiceSettlements.test.ts` (lien pour les deux motifs, aucun pour les autres), `supplier-settlement-page.test.ts` (les deux motifs), `accounts-page.test.ts` (ouverture sur le compte, une seule lecture ; sans paramètre, rien ne change ; adresse vidée, case décochée, compte introuvable, contour).

## § 3 — #1768 : « TVA comprise » sur un solde sans TVA

**Geste** (`invoices/[id]/+page.svelte`). Un escompte ou une perte dont les parts de TVA sont lues et vides a sa confirmation : l'écriture ne porte pas de montant de TVA, mais les totaux de la période changent. L'avis sur une période déjà déclarée **reste** : au taux de la dette fiscale nette, les parts sont vides et le chiffre d'affaires déclaré change quand même. Parts absentes de la réponse : le texte « TVA comprise », par prudence.

**Test** : `invoice-write-off-page.test.ts`, escompte et perte.

## § 4 — #1790 : une phrase pour l'envoi d'e-mails non configuré

La fiche d'une facture prend `tooltip-smtp-not-configured`, comme les autres écrans ; `invoice-send-email-smtp-tooltip` est retirée. Texte français identique.

## § 5 — #1829 : l'encadré d'avertissement commun

`features/supplier-invoices/SupplierInvoiceNotice.svelte` devient `shared/components/WarningNotice.svelte`. Six écrans, aucun changement de rendu.

## § 6 — #1202 : un seul texte par refus de montant

- L'écriture manuelle, l'assistant TVA, la cellule du prix d'une facture client et le solde de départ d'un compte bancaire prennent `common-amount-ambiguous` et `common-amount-unreadable`. Au solde de départ, seul le cas ambigu change.
- Un champ à quatre décimales prend `common-amount-ambiguous-four` : le texte commun, et « pour trois décimales, ajoutez un zéro : 1.2340 ». Sans cela, un vrai prix à trois décimales (« 1.855 ») était refusé sans dire comment l'écrire. Les champs au centime gardent `common-amount-ambiguous`.
- Le texte commun « illisible » reprend « chiffres sans espace entre eux », que l'écriture manuelle était seule à dire.
- Le prix d'une ligne, client et fournisseur : `common-line-unit-price-ambiguous` et `-unreadable`, au lieu de deux paires ; mêmes conseils, « 1.2340 » et « sans espace entre eux ».
- L'éclatement : le montant ambigu a sa phrase, qui nomme la ligne (`common-line-amount-ambiguous`).

**Restent voulus** : `reconciliation-split-error-amount-unreadable`, qui dit « sans signe ni espace », règle de ce seul écran ; `bank-accounts-opening-error-amount-unreadable`, au solde de départ d'un compte bancaire.

**Tests** : `JournalEntryForm.a11y`, `VatAssistant`, `InvoiceForm`, `bank-accounts-page`, `TransactionSplitModal`, `split-i18n`, `i18n-entrees-a-variables`.

## § 7 — #1704 : « ne peut pas devenir un compte de groupe », dit d'un groupe

La garde refuse aussi un compte déjà groupe, et c'est voulu : un compte lié à un compte bancaire reçoit des écritures automatiques. Le texte dit maintenant « ne peut pas servir de compte de groupe », vrai dans les deux cas : à la création, au changement de parent, à la réactivation, et dans l'aide aux groupes.

**Tests** : `account_groups_e2e`, deux refus.

## § 8 — #1707 : réactiver sous un parent en devise

Le refus conseillait « Créez plutôt un compte voisin » pour un sous-compte qui existe déjà. Il nomme maintenant le sous-compte, dit qu'il reste archivé et renvoie au manuel, comme ses trois voisins (`reactivated_number`). Code et `details` inchangés ; `docs/api-external.md` le dit.

**Test** : `account_currency_e2e` (message exact, `details`, sous-compte resté archivé).

## Essais joués

- **Rouge**, sans les correctifs : écran, 12 échecs sur 332 (sept fichiers) ; Rust, 3 échecs sur 3. Le conseil du solde de départ (`bank-accounts-page`), ajouté ensuite, n'a pas été vu rouge.
- **Vert** : Rust, 98 sur 98 (les refus de compte et `textes_coherents`) ; écran, 6526 sur 6526 (288 fichiers).
- `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert. `sitesTotal` 6769 → 6757, clés du domaine fournisseur 636 → 634.
- **Relecture P1** (1 MEDIUM, 7 LOW) : rouge, 24 échecs sur 1105 (30 fichiers d'écran) avant les correctifs. Vert : la suite d'écran entière, 13036 sur 13039, les trois échecs venant de gardes à recompter ou d'une fonction refaite ; puis les dossiers touchés et les gardes, tous verts. `npm run check` : 0 erreur. `sitesTotal` 6757 → 6759. Rust : `textes_coherents`, 89 sur 89.
- **Non joués** : E2E (une attente de `reconciliation-split.spec.ts` adaptée), clippy, gate complet.

## Notes de version (à reprendre au CHANGELOG)

- Factures : un brouillon s'enregistre même si les paramètres de facturation ont changé depuis l'ouverture du formulaire, ou ne se lisent pas ; Kesh les contrôle à la validation.
- Annulations refusées pour un compte archivé ou gelé : le numéro du compte ouvre le plan comptable sur sa ligne.
- Factures : la confirmation d'annulation d'un solde sans TVA ne dit plus « TVA comprise ».
- Montants refusés : le même texte sur tous les écrans, avec l'exemple 1.25 ; un champ à quatre décimales dit aussi comment écrire trois décimales (1.2340).
- Plan comptable : le refus d'un groupe lié à un compte bancaire et le refus d'une réactivation sous un compte en devise disent ce qui est refusé.

## Angles morts

- Le dialogue d'annulation d'un rapprochement nomme aussi un compte archivé, sans lien : hors des trois endroits de l'issue.
- Compte de produit par défaut changé **entre l'enregistrement du brouillon et la validation** : une ligne sans compte suit le nouveau défaut avec le code TVA enregistré, sans avertissement. C'était déjà le cas avant ce lot ; le dire à la validation demande un avertissement de plus.
- Le compte gardé par une ligne codée peut avoir été archivé, ou être un groupe (admis seulement comme défaut) : le serveur refuse alors en nommant la ligne et le compte.
- Le texte « (défaut société) » et l'arrondi aux cinq centimes affichés restent ceux de l'ouverture du formulaire.
