# Epic 123 — Nos défauts, vague 3 : session, TVA, audit, rapprochement, comptes, messages et sauvegarde

*Composé le 2026-12-28.* Branche `epic/solde-v3`, posée sur l'Epic 122 (`epic/solde-v2`), lui-même sur l'Epic 121.

**Release** : après celle de l'Epic 122, jamais avec lui ; relu et testé en entier à part. **Aucune migration.** Aucun montant ni aucune règle comptable ne change. Ni CHANGELOG ni PDF dans les stories.

**État de la réunion** : sept stories sur huit sont réunies (123-1 et 123-3 à 123-8). La 123-2 suit ; sa ligne se complète à sa fusion.

## ⚠️ Changement de l'API

À mettre en tête des notes de version. **Ces quatre points attendent l'accord du Project Lead** ; chacun est seul dans son commit.

- **#1057** : `GET /api/v1/audit-log` peut rendre `actorType: "mcp_key"`, valeur neuve, pour un geste d'un agent du serveur MCP. Il rendait `user`. La route est fermée aux clés d'API ; l'export CSV du journal nomme aussi ce type. La base ne change pas, et l'export de souveraineté garde `user`.
- **#1291, #1380** : le détail de l'entrée d'audit `admin.full_import` porte une clé de plus, `currency_inconsistencies` (`[]` : rien à signaler ; `null` : contrôle en échec). La réponse de la restauration ne change pas.
- **#954, second archivage** : `PUT /accounts/{id}/archive` sur un compte déjà archivé rend `200` et le compte tel quel, sans hausse de version, sans trace d'audit et sans demander `confirmDesignated` ; à une version périmée, `409 OPTIMISTIC_LOCK_CONFLICT`, jugé en premier. Il écrivait à chaque appel, et un compte désigné rendait `409 ACCOUNT_DESIGNATED_IN_SETTINGS`.
- **#954, course** : `PUT /company/invoice-settings` rend `400 INACTIVE_OR_INVALID_ACCOUNTS`, code neuf sur cette route, si le compte choisi est archivé pendant l'enregistrement. Il rendait `200` et désignait un compte archivé.

Sans changement de contrat, mais visible d'un client :

- **#2021** : `PUT /vat-codes/{id}` et `PUT /vat-activities/{id}` attendent une écriture en cours qui emploie le code ou l'activité, puis rendent le refus existant (`409 VAT_CODE_IN_USE`, `409 VAT_ACTIVITY_IN_USE`). Une écriture dont le code change pendant son enregistrement est rejouée par le serveur, puis enregistrée ou refusée par le code `VAT_*` habituel.

## But

Solder des défauts anciens, de toute origine : courses entre deux gestes, traces d'audit, sauvegardes figées, session, messages. Il suit l'Epic 122, qui prend les rapports, la TVA et les pièces.

## Règles

- Une issue est relue au code avant toute correction ; une prémisse fausse ou déjà réglée se ferme sur preuve.
- Une issue qui demande une migration, une règle comptable ou de TVA, un changement du contrat de l'API ou une décision de produit sort de l'epic, et sa question va au Project Lead.
- Chaque story ne joue que les tests de ses corrections. Le gate complet et l'E2E complet se jouent une fois, sur la réunion.
- Les mises à jour de bibliothèques (123-9, 123-10) ont leur propre branche et leur propre PR : elles n'entrent pas ici.

## Stories réunies

| Story | Corrigées | En partie, l'issue reste ouverte | Sans défaut ou déjà réglées, à fermer sur preuve | Sorties |
|---|---|---|---|---|
| 123-1 Session et requêtes | #904, #1180, #1182, #1193, #1246, #2321, #2322 | — | — | #912 |
| 123-3 TVA, courses et bornes | #2021, #2142, #2148 | — | #2014 (test ajouté), #2022, #2023 | #2020, #2212 |
| 123-4 Audit et serveur MCP | #1057, #1130, #1132 | #759 (point 3 mesuré) | #1126 | #1347, #1840, #1841 |
| 123-5 Rapprochement | #1235 | #1038 | #838 (risque accepté) | #568, #827, #1034, #1842 |
| 123-6 Comptes désignés et numérotation | #939, #954, #1046, #1047, #1058, #1121 | — | — | #987, #1116 |
| 123-7 Réponses perdues et messages | #644, #1360, #1372, #1373, #2328 | #2275 | — | #1834 |
| 123-8 Sauvegarde et base | #725, #1291, #1380 | #669, #911 | — | #538, #546, #934 |

Soit **28 issues corrigées**, 5 en partie, 5 à fermer sur preuve ou comme risque accepté, 16 sorties : 54 issues.

La 123-3 réunissait aussi les montages de test de #2145 et #2007. L'Epic 122 les corrige déjà ; ses montages sont gardés, et ces deux issues comptent chez lui.

**En partie, ce qui reste** :

- #669 : Kesh avertit au démarrage, il n'impose aucun réglage au serveur de base de données ;
- #759 : journaliser un appel jamais commencé, partager les connexions entre clés ;
- #1038 : l'avertissement dit que deux comptes bancaires partagent le même compte du grand livre ; Kesh ne sait toujours pas duquel vient le virement ;
- #2275 : le compte rendu d'un lot ne dit pas quelle facture a dépassé le délai, ce qui demande un champ d'API ;
- #911 : le texte de toutes les tables reste en mémoire jusqu'à l'écriture de l'archive.

**Corrigées avec une limite** (123-6) :

- #939 : l'avis d'archivage ne nomme pas les lignes de brouillon, qu'aucune liste de l'API ne rend par compte ;
- #1047 : le changement de type n'avertit pas pour le compte des frais de rappel ;
- #954 : pendant l'enregistrement des réglages, seul l'archivage du compte est relu ; un compte devenu non imputable ou changé de type passe encore ;
- #1046, #1058, #1121 : un avis sous le format de numérotation, jamais un refus.

**Sorties, la raison** : #912 (limites à garder ou à lever), #1834 (prix datés, absents de cet arbre), #987 (refus ou avis neuf), #1116 (code rendu), #1347, #1840, #1841 (contrat du serveur MCP), #2020 et #2212 (refus neufs), #538 (conception), #546 (effacement de données), #934 (limite admise), #568 et #1034 (contrat de l'API), #827 (règle de candidature), #1842 (borne de date).

**#838, fermée comme risque accepté.** Texte de fermeture :

> Risque accepté, non corrigé. Un test de course montre que le cycle peut se former : deux annulations de rapprochement croisées sur deux comptes bancaires, deux clôtures de compte en attente, et des exercices dont les noms ne suivent pas l'ordre des dates. La base le rompt et Kesh rejoue le geste ; rien n'est écrit deux fois. Après trois essais, l'utilisateur verrait une erreur interne, sans rien d'écrit, et referait le geste. Changer l'ordre des verrous toucherait toutes les contre-passations : le remède coûterait plus que le risque.

## Story attendue

| Story | Issues du lot |
|---|---|
| 123-2 TVA, transitions et changements de méthode | #1763, #2186, #2254, #2256, #2257, #2262 |

## Questions en attente du Project Lead

Stories réunies :

- **#912** : garder les limites de l'avertissement avant fermeture, écrites au manuel d'administration, et fermer. Recommandé.
- **#1057** : la valeur `mcp_key` au journal d'audit. Écrite, retirable seule.
- **#1291, #1380** : la clé `currency_inconsistencies`. Écrite. Recommandation : rester au journal et à l'audit, sans champ dans la réponse de la restauration.
- **#2020** : refuser `1_000.50` partout, comme les cours de change. Recommandé, refus neuf.
- **#2212** : plafonner la base déclarée à 1 000 000 000 000, avec un message par ligne. Recommandé, refus neuf : des bases plus grandes sont acceptées aujourd'hui.
- **#1840** : rendre le refus d'une version MCP non servie en JSON-RPC (`-32600`). Recommandé, après un essai du repli d'un client réel.
- **#1841** : ne rien changer à l'`id` des erreurs. Recommandé.
- **#1347** : `limit` et `offset` facultatifs sur les lignes de `kesh_facture`. Recommandé.
- **#725** : un délai pour un export ou un import figé. Recommandé, dans une story à part.
- **Rétention des sauvegardes** : si l'état d'une sauvegarde automatique ne se note jamais, les reprises de chaque heure remplacent les anciennes archives, sauf la dernière complète connue. L'éviter demande une règle neuve.
- **#669** : ne pas imposer de réglage au serveur tant que la version de MariaDB ne change pas. Recommandé.
- **#538** : une seule transaction pour la démonstration, le verrou en premier. Recommandé.
- **#546** : ne rien effacer maintenant. Recommandé.
- **#568** : annoncer d'avance qu'un règlement ne s'annule plus quand un exercice postérieur est clos (valeur neuve `LATER_FISCAL_YEAR_CLOSED`). Recommandé.
- **#827** : avertir au moment de relier un compte bancaire à un autre compte du grand livre. Recommandé.
- **#1842** : un jour de tolérance partout avant la date de la facture. Recommandé.
- **#1034** : avertir pour un virement déjà rapproché des deux côtés, à 5 jours au plus (champ d'API additif). Recommandé.
- **#1038** : s'en tenir à l'avertissement. Recommandé.
- **#954** : les deux changements de l'API ci-dessus. Écrits, retirables séparément.
- **#2275** : rendre `details: { "timeout": true }` pour une facture du lot dont l'envoi a dépassé le délai (champ d'API additif). À décider.
- **#987** : un avis à l'écran quand un rôle est posé sur un compte lié à une banque. Recommandé, plutôt qu'un refus.
- **#1116** : juger la version avant le format, ce qui rend `409 OPTIMISTIC_LOCK_CONFLICT` au lieu de `400`. Recommandé.
- **#1058** : garder l'avis, sans exiger `{YEAR}` ou `{FY}` ni compteur par société. Recommandé.

Story attendue :

- **123-2** : #1763 est accordée ; #2186, #2254, #2256, #2257 et #2262 sont des questions de TVA.

## À relire en premier

- **Départ d'un onglet** (`auth.svelte.ts`, 123-1) : la déconnexion, la fermeture pour inactivité et l'arrivée d'un autre utilisateur remplacent la page entière ; une connexion ou une identité relue sous un autre nom fait quitter la page.
- **Corps d'une réponse** (`api-client.ts`, `withBodyDeadline`, 123-1) : le délai vaut entre deux morceaux, pour toutes les requêtes et tous les téléchargements ; un corps interrompu est une réponse perdue, non un succès.
- **Rejeu d'une écriture dont le code TVA a changé** (`retry.rs`, `abandonner_pour_rejeu`, 123-3) : la transaction s'annule et rend un interblocage. Toute route qui écrit une écriture codée doit donc être rejouée ; le registre des routes le tient.
- **Numérotation des écritures** (`journal_entry_number_sequences.rs`, 123-3) : la dernière écriture n'est plus verrouillée ; deux limites, sans doublon, sont écrites au commentaire.
- **Sauvegarde automatique abandonnée** (`auto_backup.rs`, 123-8) : verrou rendu, archive tardive gardée si elle est lisible.
- **Archivage d'un compte** (`accounts.rs`, `archive_guarded`, et `accounts/+page.svelte`, 123-6) : version jugée d'abord sur un compte déjà archivé ; la réponse tardive d'un premier compte ne touche plus la fenêtre d'un second.
- **Fenêtres retenues pendant l'envoi** (123-7) : *Paramètres TVA*, *Régler des factures*, la réévaluation et la page des comptes attendent la réponse de Kesh. Une réponse interrompue est abandonnée après 30 s environ et rend la fenêtre (123-1).
- **Acteur passé entier** (123-4) : 53 fichiers touchés, sans autre effet que l'auteur des traces.

## Dépendances

La publication de l'Epic 122 : fichiers communs de la TVA, du journal d'audit, des écritures et des catalogues.
