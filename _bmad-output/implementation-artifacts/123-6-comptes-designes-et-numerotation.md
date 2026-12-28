# Story 123-6 : comptes désignés et numérotation des factures

Status: review

*Lot de défauts P3 et P4, parti de `fb5b2a22a`. Huit issues lues au code avant toute correction. Ni migration, ni route, ni champ, ni code d'erreur neufs. Règle suivie : avertir, jamais bloquer ; un format de numérotation déjà employé continue de fonctionner.*

## Issues

| Issue | Prio | Verdict |
|---|---|---|
| #939 | P3 | corrigé à l'écran, sauf les brouillons |
| #954 | P3 | focus corrigé à l'écran ; course et second archivage : deux commits serveur isolés, **à soumettre** (`7f0c5dc4d`, `360eca90c`) |
| #1047 | P3 | corrigé à l'écran, sauf le compte des frais de rappel |
| #1058 | P3 | corrigé par un avis ; règle ou compteur : à décider |
| #1121 | P3 | corrigé par un avis ; borne du serveur inchangée |
| #1046 | P3 | prémisse en partie périmée ; le reste corrigé par un avis |
| #987 | P3 | en partie déjà corrigé ; le reste sorti : refus neuf |
| #1116 | P4 | sorti : change le code rendu |

## Gestes et tests

- **#939.** Le dialogue d'archivage nomme les comptes bancaires (compte lié ou de frais), les règles d'affectation actives et les articles qui emploient le compte : cinq noms, puis le nombre restant. Si une lecture échoue, il le dit. *Archiver* reste permis. Les brouillons ne sont pas nommés : aucune liste de l'API ne rend le compte de leurs lignes. Tests : `account-usages.test.ts`, `accounts-page.test.ts`.
- **#1047.** Le dialogue de modification avertit dès que le type choisi ne convient plus à un réglage qui désigne le compte. Le compte des frais de rappel n'est pas couvert : lire ces réglages crée leurs valeurs par défaut. Tests : `designated-types.test.ts`, `AccountRetypeNotice.test.ts`.
- **#1058, #1121, #1046.** Sous le format des factures et celui des avoirs, un avis dit : un format sans année ni exercice, dont les numéros se répéteront ; deux exercices de la même année ; un exercice ouvert dont le nom donne un numéro trop long ou refusé ; pour les factures, un caractère que la QR-facture n'admet pas. L'enregistrement reste permis. Le tiret « – » cité par #1046 n'est plus en cause : le format le refuse, et la QR-facture l'admet depuis #942. Tests : `number-format-warnings.test.ts`, `settings-invoicing-page.test.ts`.
- **#954, focus.** Quand l'archivage demande une confirmation, le focus va à *Annuler* : une seconde frappe réflexe n'archive plus. Test : `accounts-page.test.ts`.
- **#954, course (serveur, à soumettre).** L'enregistrement des réglages relit sous verrou que le compte choisi est encore actif ; sinon, `400 INACTIVE_OR_INVALID_ACCOUNTS`, le refus que la route rend déjà hors course. Test : `update_refuses_an_account_archived_in_the_meantime`.
- **#954, second archivage (serveur, à soumettre).** Archiver un compte déjà archivé le rend tel quel, sans hausse de version ni seconde trace d'audit ; à une version périmée, conflit de version. Test : `archiving_twice_writes_nothing_more`.
- **Manuel** (`.tex` seul) : `plan-comptable.tex`, `facturation.tex`.

## Sorties du lot

- **#987.** La finalisation et les réglages refusent déjà un compte lié à une banque. Reste la pose du rôle depuis le plan comptable. Options : (a) refus typé ; (b) avis à l'écran ; (c) ne rien faire. Recommandation : (b), selon la règle « avertir, jamais bloquer ».
- **#1116.** Options : (a) comparer la version avant de juger le format, ce qui rend `409 OPTIMISTIC_LOCK_CONFLICT` au lieu de `400` sur ce cas ; (b) recharger l'écran sur ce refus. Recommandation : (a), le code existe et l'écran le traite.
- **#1058, suite.** Options : (a) garder l'avis ; (b) exiger `{YEAR}` ou `{FY}` ; (c) un compteur par société. Recommandation : (a). (b) refuserait des formats employés, (c) demande une migration.

## Essais

- **Rust, rouge** : les deux correctifs serveur neutralisés, les deux tests neufs échouent. L'un voit les réglages accepter un compte archivé ; l'autre voit le second archivage repasser par la question sur la désignation.
- **Rust, vert** : 28 verts sur 28, soit tout `accounts_designated_archive_e2e` et le test neuf des réglages.
- **Front** : Vitest, 462 verts sur 462 (29 fichiers : comptes, réglages de facturation, avis de format, garde des clés, inventaire de `Notice`). Un passage plus large sur `lib/shared`, `lib/components/ui` et les inventaires avait 2 rouges sur 1521 : la garde des clés (6760 → 6774) et l'inventaire de `Notice`, mis à jour puis verts ci-dessus.
- `npm run check` : 0 erreur, avant le renommage de cinq clés de texte. `lint-i18n-ownership` : vert.
- Ces essais ont tourné sur l'arbre final avant le découpage en commits ; le contenu commité est identique. Les commits intermédiaires n'ont pas été essayés un à un ; le compte des clés n'est juste qu'à partir du troisième.
- Les tests d'écran n'ont pas été vus rouges sans leur correctif.
- **Non joués** : clippy, gate complet, E2E, captures.

## Notes de version

- Plan comptable : avant d'archiver un compte, Kesh nomme les comptes bancaires, les règles d'affectation et les articles qui l'emploient encore.
- Plan comptable : quand un changement de type ne convient plus à un réglage qui désigne le compte, Kesh l'annonce avant l'enregistrement.
- Plan comptable : quand l'archivage demande une confirmation, une seconde frappe sur Entrée n'archive plus le compte.
- Réglages de facturation : Kesh avertit quand le format des factures ou des avoirs peut répéter un numéro d'un exercice à l'autre, ou donner un numéro refusé. Le format reste enregistrable.
