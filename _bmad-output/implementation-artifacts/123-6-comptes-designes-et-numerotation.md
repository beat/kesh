# Story 123-6 : comptes désignés et numérotation des factures

Status: review

*Lot de défauts P3 et P4, parti de `fb5b2a22a`. Huit issues lues au code avant toute correction. Ni migration, ni route, ni champ neufs ; un code existant, neuf sur la route des réglages (#954, à soumettre). Règle suivie : avertir, jamais bloquer ; un format de numérotation déjà employé continue de fonctionner.*

## Issues

| Issue | Prio | Verdict |
|---|---|---|
| #939 | P3 | corrigé à l'écran, sauf les brouillons |
| #954 | P3 | focus corrigé à l'écran ; course et second archivage : deux commits serveur isolés, **accordés le 29.12** (`7f0c5dc4d`, `360eca90c`) |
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
- **#954, course (serveur, accordée le 29.12).** Limite écrite au guide de l'API : un compte devenu non imputable ou changé de type au même instant passe encore. L'enregistrement des réglages relit sous verrou que le compte choisi est encore actif ; sinon, `400 INACTIVE_OR_INVALID_ACCOUNTS`. Ce code existe ailleurs dans l'API, mais il est neuf sur cette route : hors course, elle rend `400 VALIDATION_ERROR`, qui nomme le réglage. Avant, la course rendait `200` et le réglage désignait un compte archivé. Test : `update_refuses_an_account_archived_in_the_meantime`.
- **#954, second archivage (serveur, accordé le 29.12).** Archiver un compte déjà archivé le rend tel quel, sans hausse de version ni seconde trace d'audit, et sans demander de confirmation s'il est désigné ; à une version périmée, `409 OPTIMISTIC_LOCK_CONFLICT`, jugé en premier. La route est ouverte aux clés d'API `read-write`. Test : `archiving_twice_writes_nothing_more`.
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

## Relecture P1

Passe sur `fb5b2a22a..5154c9736` : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 8 LOW, vérifiés au code.

- **M1, M2, L7** : textes corrigés ci-dessus, au guide de l'API (`docs/api-external.md`, ordre des refus) et au commentaire de la route.
- **L1** : les comptes bancaires clos sont nommés, car un compte clos se rouvre.
- **L2** : les articles sont lus quel que soit le type du compte, qui a pu changer.
- **L3** : le second clic d'un double clic ne confirme plus l'archivage. Le navigateur compte les clics rapprochés (`detail`) : aucun délai n'est ajouté.
- **L4** : la fenêtre dit que la recherche des emplois est en cours. *Archiver* reste permis pendant ce temps.
- **L5** : si les exercices sont illisibles, la page des réglages le dit.
- **L6, limite** : le compte des frais de rappel n'a pas d'avis au changement de type.
- **L8, limite, à dire à Guy avec les deux commits serveur** : entre le contrôle de la route et le verrou, un compte devenu non imputable ou changé de type passe encore ; seul l'archivage est relu.

Essais de la relecture, écran seul (le Rust n'a changé que d'un commentaire) :

- **Rouge** : les cinq tests neufs ou modifiés échouent sans les correctifs. Un sixième tombe à la suite de l'un d'eux, qui laisse son réglage au suivant.
- **Vert** : passage sur 115 fichiers, 1791 verts et 17 rouges, tous dans `accounts-page.test.ts`, dont le mock ne rendait rien hors de son bloc. Mock corrigé, ce fichier seul rejoué : 64 verts sur 64. `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.

## Passe ciblée

Sur `fb3e0b29a` : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW, vérifiés au code et corrigés.

- **C1** : un compte bancaire clos est en lecture seule. Il est nommé à part, « (clos) », avec sa propre phrase, sans le conseil d'y choisir un autre compte.
- **C6** : *Annuler* reste actif pendant l'envoi. La réponse tardive d'un premier compte ne change plus rien à la fenêtre ouverte sur un second : ni question, ni erreur, ni fermeture. Avant, *Archiver quand même* aurait archivé le second d'après la question du premier.
- **C2** : si l'archivage part avant la fin de la recherche, un message dit ensuite ce qu'elle a trouvé, ou qu'elle est incomplète. La recherche est lancée par la page à l'ouverture de la fenêtre.
- **C3** : l'avis d'exercices illisibles demande de recharger la page, et ne paraît que si un des deux formats emploie `{YEAR}` ou `{FY}`.
- **C4, C5** : tests resserrés (fin de recherche attendue, compte transmis vérifié, réglages remis avant chaque test).

Essais : **rouge** sans les correctifs, 8 échecs sur 157, les tests neufs ou modifiés. **Vert** : 735 sur 736 (51 fichiers) ; le dernier était le compteur des clés (6776 → 6778), mis à jour puis rejoué seul : 11 verts sur 11. `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.

## Seconde passe ciblée

Sur `411b9d48d` : rien au-dessus de LOW, 3 LOW corrigés.

- **D1** : si l'archivage reste sans réponse sûre alors que sa fenêtre est refermée ou rouverte pour un autre compte, la liste est relue : elle montre si le compte est archivé.
- **D2** : le message d'après l'archivage reste jusqu'à sa fermeture. Son titre est affirmatif quand des emplois sont trouvés, et il reprend le conseil d'y choisir un autre compte.
- **D3** : tests ajoutés, archivage refusé pendant la recherche, et refus d'un premier compte (miroir, version) après l'ouverture d'un second. Ils passaient déjà : ils gardent un code juste.

Essais : **rouge** sans le correctif de la page, 2 échecs (D1, D2) ; **vert**, 800 sur 800 (52 fichiers). `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.

## Notes de version

- Plan comptable : avant d'archiver un compte, Kesh nomme les comptes bancaires, les règles d'affectation et les articles qui l'emploient encore ; si l'archivage part avant la fin de la recherche, un message le dit ensuite. Un compte bancaire clos est signalé à part.
- Plan comptable : après *Annuler*, la réponse tardive d'un archivage ne touche plus la fenêtre ouverte pour un autre compte.
- Plan comptable : quand un changement de type ne convient plus à un réglage qui désigne le compte, Kesh l'annonce avant l'enregistrement.
- Plan comptable : quand l'archivage demande une confirmation, une seconde frappe sur Entrée ou un double clic n'archive plus le compte.
- Plan comptable et API : archiver un compte déjà archivé n'écrit plus rien, ni version ni trace au journal d'audit. *(Sous réserve de l'accord sur les commits serveur.)*
- Réglages de facturation : Kesh refuse un compte archivé par quelqu'un d'autre pendant l'enregistrement. *(Même réserve.)*
- Réglages de facturation : Kesh avertit quand le format des factures ou des avoirs peut répéter un numéro d'un exercice à l'autre, ou donner un numéro refusé. Le format reste enregistrable.
