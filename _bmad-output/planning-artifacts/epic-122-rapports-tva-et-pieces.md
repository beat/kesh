# Epic 122 — Nos défauts P3 et P4, vague 2 : rapports, TVA, revues des prestataires et pièces

*Composé le 2026-12-28.* Branche `epic/solde-v2`, posée sur l'Epic 121 (`epic/solde-v1`), lui-même sur l'Epic 120.

**Release** : après celle de l'Epic 121, jamais avec lui ; relu et testé en entier à part. **Ni migration, ni route, ni champ, ni code d'erreur neufs ; aucun montant ni règle comptable changés.** Deux refus neufs (#2019, #2260) et une liste de réponse qui change (#2263), acceptés par le Project Lead le 2026-12-28, leurs deux extensions le 2026-12-29 (ci-dessous) ; deux refus existants étendus aux comptes bancaires archivés (#1695, sa décision du 2026-11-26, écrite dans l'issue). Ni CHANGELOG ni PDF dans les stories.

## ⚠️ Changement de l'API

Accepté par le Project Lead les 2026-12-28 et 2026-12-29 ; à mettre en tête des notes de version :

- **#2019** : les soixante-cinq routes de TVA, lectures et écritures, refusent un paramètre de requête inconnu et le nomment (`400 VALIDATION_ERROR`) ; rien n'est écrit. Ce sont les routes en `/vat-…`, et `GET /accounts/vat-defaults/proposals`, `POST /accounts/vat-defaults`, `POST /journal-entries/vat-assistant`. Il était ignoré : un `?dryRun=true` sur une route sans essai à blanc enregistrait pour de bon. Accepté pour les routes en `/vat-…` ; les trois autres routes nommées ici, étendues au développement : accordées le 2026-12-29.
- **#2260** : `POST /invoices/{id}/write-off` refuse (`400 INVALID_INPUT`) le solde codé dont la base d'une part s'arrondit à 0.00 alors que sa TVA arrondie n'est pas 0.00, même quand toutes les bases y tombent. Il rendait une erreur 500 ou un `409 SALE_VAT_NOT_FOUND`, ou, toutes les bases à zéro, passait sans code ni avertissement. Accepté pour une part à base 0.00 et TVA non nulle ; le cas où toutes les bases tombent à zéro, étendu au développement : accordé le 2026-12-29. Rien n'est écrit. Le reste s'encaisse toujours ; un avoir demande d'annuler d'abord les règlements de la facture, sinon il est refusé (`409 CREDIT_NOTE_INVOICE_SETTLED`). Un règlement d'un exercice clos ne s'annule plus : il reste l'encaissement, ou la réouverture de l'exercice. Les autres issues et la divergence au taux net sont dans la fiche 122-2, « À dire au mainteneur ».
- **#2263** : `GET /vat-calendar`, sous `instalments.source = "recorded"`, garde dans `items` les acomptes légaux pas encore saisis, `amount` et `instalmentId` à `null`.

### Autres effets pour un client de l'API

- `GET /invoices/{id}/pdf` et `POST /invoices/{id}/send-email` rendent `409 INVOICE_PDF_INTEGRITY` au lieu de `500` quand le fichier du PDF est altéré (#2313). Accordé le 2026-12-29, à condition que le message convienne aussi à un PDF d'origine : il a son texte propre (`error-invoice-pdf-integrity-original`).
- Un compte lié à un compte bancaire **archivé** ne change plus vers un type que ce compte n'admet pas, et ne se désigne plus comme compte débiteurs ou créanciers : refus existants, étendus aux comptes archivés (#1695).
- Les lectures qui annoncent une annulation empêchée (`cancelBlockedBy`) et l'aperçu de la réévaluation nomment aussi un compte gelé, `ACCOUNT_FROZEN` (#2016, #2017) ; une écriture sous gel complet n'est plus rendue lettrable à la main (#2018).

## But

Solder les défauts nés de nos epics dans les rapports, la TVA, la revue Wise et Stripe, et les pièces. Il suit l'Epic 121, qui prend les prestataires et les multi-devises.

## Règles

- Une issue est relue au code avant toute correction ; une prémisse fausse ou déjà réglée se ferme sur preuve.
- Une issue qui demande une migration, une règle comptable ou une décision de produit sort de l'epic.
- Chaque story ne joue que les tests de ses corrections. Le gate complet et l'E2E complet se jouent une fois, sur la réunion des cinq.

## Stories

| Story | Issues corrigées |
|---|---|
| 122-1 Rapports et leurs PDF | #1639, #1643, #1644, #1716, #1720, #1722, #1723, #1732, #1734 |
| 122-2 TVA et gels, serveur | #1999, #2003, #2004, #2005, #2008, #2016, #2017, #2018, #2019, #2260, #2263 |
| 122-3 TVA, écrans | #2007, #2145 (tests du serveur, faits à la réunion), #2027, #2028, #2029, #2188, #2246, #2261 |
| 122-4 Prestataires, revues et tests | #1564, #1572, #1573, #1574, #1592, #1619, #1620, #1628, #1632, #1633, #1673 |
| 122-5 Pièces, PDF d'origine, gardes et textes | #1695, #1868, #2012, #2041, #2312, #2313 |

Soit **45 issues corrigées**.

**Déjà réglées, à fermer sur preuve** :

- #1309, par la Story 120-6a : un nom s'abrège à sa largeur mesurée. Test `a_plat_un_nom_large_ne_recouvre_pas_le_montant` (`kesh-report/src/pdf.rs`).
- #2153, par l'Epic 87 : le serveur rend `vatReturn` à `null` pour un acompte, et le type de l'écran dit `| null`, avec `periodStart` et `periodEnd`. Un `kind` inconnu se rend neutre à l'écran ; le serveur le refuse toujours comme un corps invalide, à dessein (`reconciliation_vat.rs`).

**En partie, à laisser ouvertes** : #2030 (motif borné à l'écran, non au serveur) et #2187 (le blocage nomme la période, sans lien vers les décomptes).

**Sorties de l'epic** :

- #1618 : la réponse à deux annulations simultanées est une décision de produit. Reste ouverte.
- #2001 : attend la police incorporée (#943). Reste ouverte.
- #2026 : calcul du serveur, bases de développement seulement. Reste ouverte.
- #2002 : demande un champ d'API neuf. À fermer sans changement, sur décision.

## Réponses du Project Lead (2026-12-29)

- **#2019**, trois routes de plus : accordée. Écrite.
- **#2313**, `409 INVOICE_PDF_INTEGRITY` : accordée, avec un message propre au PDF d'origine. Écrits.
- **#2260**, toutes les bases à zéro : accordée. Écrite.
- **#2260**, nommer deux autres issues dans le message : refusé, le message reste court. Les deux issues vont au manuel. **À écrire** : le manuel ne les dit pas encore (retirer les codes TVA de la vente puis solder ; solder en reste d'arrondi, sous 5 centimes).

## À relire en premier

- **Refus du solde sans base** (`solde_tva.rs`, 122-2). Il ne vaut que pour l'écriture codée ; un solde non codé au même arrondi passe toujours.
- **Paramètres refusés** (`SansRequete`, 122-2). Les appels des écrans, des E2E, des tests et des scripts, ceux des quatre autres stories compris, ont été relus à la réunion : tous n'envoient que des paramètres lus.
- **Identifiants Wise** (`wise_ids_in`, 122-4). Ce qui est lu dans un libellé décide si une transaction est déjà comptabilisée, donc si une seconde écriture est possible.
- **Acceptation des prestataires** (`provider_accept.rs`). La fin commune des écritures (122-4) passe sous les verrous rendus après le commit (121-2).
- **Adresse des rapports** (`reports/+page.svelte`, 122-1). L'écriture de l'adresse attend la fin d'une navigation, elle suit le rapport affiché après une demande en échec, et le lien *Rapports* est annulé quand le Bilan est affiché.

## Dépendances

La publication de l'Epic 121 : fichiers communs des prestataires, des écritures et des catalogues.
