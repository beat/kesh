# Epic 122 — Nos défauts P3 et P4, vague 2 : rapports, TVA, revues des prestataires et pièces

*Composé le 2026-12-28.* Branche `epic/solde-v2`, posée sur l'Epic 121 (`epic/solde-v1`), lui-même sur l'Epic 120.

**Release** : après celle de l'Epic 121, jamais avec lui ; relu et testé en entier à part. **Ni migration, ni route, ni champ, ni code d'erreur neufs dans les quatre stories réunies ; aucun montant ni règle comptable changés.** La 122-2 n'est pas encore réunie : ce paragraphe est à relire avec elle. Ni CHANGELOG ni PDF dans les stories.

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
| 122-2 TVA et gels, serveur | *à fixer à la réunion* |
| 122-3 TVA, écrans | #2027, #2028, #2029, #2188, #2246, #2261 |
| 122-4 Prestataires, revues et tests | #1564, #1572, #1573, #1574, #1592, #1619, #1620, #1628, #1632, #1633, #1673 |
| 122-5 Pièces, PDF d'origine, gardes et textes | #1695, #1868, #2012, #2041, #2312, #2313 |

Soit **32 issues corrigées** sans la 122-2.

**Déjà réglées, à fermer sur preuve** : #1309 (Story 120-6a), #2153 (Epic 87).

**En partie, à laisser ouvertes** : #2030 (motif borné à l'écran, non au serveur) et #2187 (le blocage nomme la période, sans lien vers les décomptes).

**Sorties de l'epic** : #1618 (réponse à deux annulations simultanées : décision de produit), #2026 (calcul du serveur, bases de développement seulement). #2007 et #2145, sorties de la 122-3 comme tests du serveur : à revoir avec la 122-2.

## Ce qui change pour un client de l'API

- `GET /invoices/{id}/pdf` et `POST /invoices/{id}/send-email` rendent `409 INVOICE_PDF_INTEGRITY` au lieu de `500` quand le fichier du PDF est altéré (#2313).
- Un compte lié à un compte bancaire **archivé** ne change plus vers un type que ce compte n'admet pas, et ne se désigne plus comme compte débiteurs ou créanciers : refus existants, étendus aux comptes archivés (#1695).

## À relire en premier

- **Identifiants Wise** (`wise_ids_in`, 122-4). Ce qui est lu dans un libellé décide si une transaction est déjà comptabilisée, donc si une seconde écriture est possible.
- **Acceptation des prestataires** (`provider_accept.rs`). La fin commune des écritures (122-4) passe sous les verrous rendus après le commit (121-2).
- **Adresse des rapports** (`reports/+page.svelte`, 122-1). L'écriture de l'adresse attend la fin d'une navigation, et le lien *Rapports* est annulé quand le Bilan est affiché.

## Dépendances

La publication de l'Epic 121 : fichiers communs des prestataires, des écritures et des catalogues.
