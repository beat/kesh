# Epic 123 — Nos défauts, vague 3 : session, TVA, audit, rapprochement, comptes, messages et sauvegarde

*Composé le 2026-12-28.* Branche `epic/solde-v3`, posée sur l'Epic 122 (`epic/solde-v2`), lui-même sur l'Epic 121.

**Release** : après celle de l'Epic 122, jamais avec lui ; relu et testé en entier à part. **Aucune migration.** Aucune TVA due ne change. La 123-2 corrige trois points, accordés par le Project Lead : la part à 0 % d'un escompte ou d'une perte entre au décompte (#2186), le chiffre d'affaires de l'échéancier (#2262), et une facture sans TVA arrondie vers le bas se solde de nouveau. Ni CHANGELOG ni PDF dans les stories.

**État de la réunion** : les huit stories sont réunies ; la 123-2, la dernière, l'est depuis le 2026-12-29, et les Epics 124 à 126 la reprennent.

## ⚠️ Changement de l'API

À mettre en tête des notes de version. **Ces quatre points sont accordés par le Project Lead depuis le 2026-12-29** ; chacun est seul dans son commit.

- **#1057** : `GET /api/v1/audit-log` peut rendre `actorType: "mcp_key"`, valeur neuve, pour un geste d'un agent du serveur MCP. Il rendait `user`. La route est fermée aux clés d'API ; l'export CSV du journal nomme aussi ce type. La base ne change pas, et l'export de souveraineté garde `user`.
- **#1291, #1380** : le détail de l'entrée d'audit `admin.full_import` porte une clé de plus, `currency_inconsistencies` (`[]` : rien à signaler ; `null` : contrôle en échec). La réponse de la restauration ne change pas.
- **#954, second archivage** : `PUT /accounts/{id}/archive` sur un compte déjà archivé rend `200` et le compte tel quel, sans hausse de version, sans trace d'audit et sans demander `confirmDesignated` ; à une version périmée, `409 OPTIMISTIC_LOCK_CONFLICT`, jugé en premier. Il écrivait à chaque appel, et un compte désigné rendait `409 ACCOUNT_DESIGNATED_IN_SETTINGS`.
- **#954, course** : `PUT /company/invoice-settings` rend `400 INACTIVE_OR_INVALID_ACCOUNTS`, code neuf sur cette route, si le compte choisi est archivé pendant l'enregistrement. Il rendait `200` et désignait un compte archivé. Limite écrite au guide de l'API, comme demandé : un compte devenu non imputable, ou changé de type, au même instant passe encore.

Ajouts de la 123-2, sans rupture, accordés :

- **#1763** : route neuve `POST /vat-rates/{id}/change`, réservée à l'Administrateur en session.
- **#2262** : avis `VAT_CALENDAR_TURNOVER_UNRELIABLE` ; **#2186** : raison `untaxed_part_undecided` ; **#2257** : raison `validated_after`.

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
| 123-2 TVA, transitions et changements | #1763, #2186, #2257, #2262 | #2254, #2256 | — | — |
| 123-3 TVA, courses et bornes | #2021, #2142, #2148 | — | #2014 (test ajouté), #2022, #2023 | #2020, #2212 |
| 123-4 Audit et serveur MCP | #1057, #1130, #1132 | #759 (point 3 mesuré) | #1126 | #1347, #1840, #1841 |
| 123-5 Rapprochement | #1235 | #1038 | #838 (risque accepté) | #568, #827, #1034, #1842 |
| 123-6 Comptes désignés et numérotation | #939, #954, #1046, #1047, #1058, #1121 | — | — | #987, #1116 |
| 123-7 Réponses perdues et messages | #644, #1360, #1372, #1373, #2328 | #2275 | — | #1834 |
| 123-8 Sauvegarde et base | #725, #1291, #1380 | #669, #911 | — | #538, #546, #934 |

Soit **32 issues corrigées**, 7 en partie, 5 à fermer sur preuve ou comme risque accepté, 16 sorties : 60 issues.

**À ne pas fermer à la livraison**, sur réponse du Project Lead : #725 et #954, corrigées ici mais gardées ouvertes.

La 123-3 réunissait aussi les montages de test de #2145 et #2007. L'Epic 122 les corrige déjà ; ses montages sont gardés, et ces deux issues comptent chez lui.

**En partie, ce qui reste** :

- #2254 : les textes sont corrigés ; le changement de méthode lui-même va à un epic dédié ;
- #2256 : de même ; l'écriture proposée par Kesh à la fin de l'assujettissement va au même epic ;
- #669 : Kesh avertit au démarrage, il n'impose aucun réglage au serveur de base de données ;
- #759 : journaliser un appel jamais commencé, partager les connexions entre clés ;
- #1038 : l'avertissement dit que deux comptes bancaires partagent le même compte du grand livre ; Kesh ne sait toujours pas duquel vient le virement ;
- #2275 : le compte rendu d'un lot ne dit pas quelle facture a dépassé le délai, ce qui demande un champ d'API (écrit par la 126-2) ;
- #911 : le texte de toutes les tables reste en mémoire jusqu'à l'écriture de l'archive.

**Corrigées avec une limite** (123-6) :

- #939 : l'avis d'archivage ne nomme pas les lignes de brouillon, qu'aucune liste de l'API ne rend par compte ;
- #1047 : le changement de type n'avertit pas pour le compte des frais de rappel ;
- #954 : pendant l'enregistrement des réglages, seul l'archivage du compte est relu ; un compte devenu non imputable ou changé de type passe encore ;
- #1046, #1058, #1121 : un avis sous le format de numérotation, jamais un refus.

**Sorties, la raison** : #912 (limites à garder ou à lever), #1834 (prix datés, absents de cet arbre), #987 (refus ou avis neuf), #1116 (code rendu), #1347, #1840, #1841 (contrat du serveur MCP), #2020 et #2212 (refus neufs), #538 (conception), #546 (effacement de données), #934 (limite admise), #568 et #1034 (contrat de l'API), #827 (règle de candidature), #1842 (borne de date).

**#838, fermée comme risque accepté.** Texte de fermeture :

> Risque accepté, non corrigé. Un test de course montre que le cycle peut se former : deux annulations de rapprochement croisées sur deux comptes bancaires, deux clôtures de compte en attente, et des exercices dont les noms ne suivent pas l'ordre des dates. La base le rompt et Kesh rejoue le geste ; rien n'est écrit deux fois. Après trois essais, l'utilisateur verrait une erreur interne, sans rien d'écrit, et referait le geste. Changer l'ordre des verrous toucherait toutes les contre-passations : le remède coûterait plus que le risque.

## Réponses du Project Lead (2026-12-29)

**Accordées, écrites dans cet epic**

- **#1057** (`mcp_key`), **#1291 et #1380** (clé `currency_inconsistencies` ; journal et audit, sans écran), **#954** (les deux changements de l'API, limite écrite au guide).
- **#669** : avertir au démarrage, ne rien imposer.
- **#1763**, et les six points de TVA de la 123-2 (#2186, #2254, #2256, #2257, #2262).

**Accordées, écrites dans une story suivante**

| Issue | Réponse | Story |
|---|---|---|
| #725 | un délai, puis `409 BACKUP_IN_PROGRESS` ; l'issue reste ouverte | 126-2 |
| #538 | une seule transaction pour la démonstration | 126-2 |
| #2275 | `details.timeout` au lot de rappels | 126-2 |
| #2212 | plafond de la base déclarée ⚠️ | 126-3 |
| #827 | avertir au changement du compte lié | 126-4 |
| #1034 | avertir, à 5 jours au plus | 126-4 |
| #1842 | un jour de tolérance, factures clients | 126-4 |

**Accordée, pas encore écrite** : #1840, refus d'une version MCP en JSON-RPC (`-32600`), après essai d'un client réel. Aucune story ne la porte.

**Refusées**

- **#2020** : ne rien refuser, l'écrire au guide de l'API. Écrit par la 126-1.
- **#1116**, **#1347** : rien ne change.
- **#568** : à fermer sans changement.

**À fermer** : #838, #1841 ; #912, dont les limites sont écrites au manuel par la 127-3 ; #987, déjà corrigée depuis la v0.18.0 (preuve à la fiche 126-5).

**Avis jugés suffisants, rien de plus à écrire** : #1038, #1058.

**Reste ouverte sans changement** : #546.

**Encore sans réponse**

- **#725** : une règle de rétention pour une sauvegarde automatique dont l'état ne se note jamais en base. Recommandé, à part.
- **#2262** : une année dont la seule ligne codée est une diminution doit-elle compter « d'après les ventes codées » ? (question Q7 de la fiche 123-2.) Recommandé : non.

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
