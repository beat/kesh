# Story 125-9 : revues de la 0.17, second groupe (lot 5I)

Status: review

Huit issues P3 et P4 qui regroupent de petits constats, code lu à `af9bd05d3`. Ni migration, ni route, ni code d'erreur, ni champ d'API neufs. Le format de la sauvegarde ne change pas.

## Issues

| Issue | Prio | Verdict | Se ferme entière |
|---|---|---|---|
| #740 | P4 | corrigée ; B1 et A2 assumés, B2 déjà réglé | oui |
| #799 | P4 | corrigée ; 12 est au lot 4G | oui, une fois 4G réuni |
| #801 | P4 | corrigée ; points 1 et 2 sans suite, 8 déjà réglé | oui |
| #914 | P3 | corrigée : essais et garde | oui |
| #919 | P4 | partie serveur ; la partie navigateur reste ouverte, sans lot | non |
| #921 | P4 | une phrase de documentation ; B1-3 est une question | après la question |
| #923 | P4 | corrigée, sauf cinq restes sans lot | non |
| #788 | P4 | non traitée ; le point 3 reste ouvert, sans lot | non |

## #740 : l'écran de la sauvegarde automatique

- Une réponse illisible ou perdue à *Enregistrer* laisse le panneau en place, dit que le réglage a peut-être été enregistré et relit l'état (E2). Enregistrer de nouveau part alors de la version relue.
- *Recharger* en échec garde l'avis de conflit et son bouton (E3).
- L'alerte de lecture tombe dès qu'un état est relu ou enregistré (B3).
- Le bandeau et le panneau partagent un état daté au départ de chaque lecture : une lecture ancienne ne remplace plus une plus récente, ni dans le bandeau ni dans le formulaire, et un sondage en échec ne fait plus perdre la réussite du précédent (E4). La déconnexion l'oublie (E5).

**Assumés.** B1 : la version n'avance que si un réglage a changé ; le refus protège donc le réglage d'un autre administrateur, même quand la saisie est revenue à l'origine. A2 : 2049 et 2048 Mio se confondraient encore à deux décimales ; la mention « trop grande » compare des octets et reste juste.

**Tests.** Huit cas `#740` et `E4`, `E5` dans `AutoBackupSection.test.ts` et `BackupScheduleBanner.test.ts`.

## #799 : l'écran des prompts

- *Reprendre cette version* amène l'éditeur sous les yeux, y porte le focus et retire l'avis « saisie conservée », devenu faux (1, 3). Si une saisie n'est pas enregistrée, elle demande avant de la remplacer.
- Une saisie non enregistrée reste dans l'éditeur, avec l'avis, après *Approuver*, *Refuser*, *Retirer*, *Revenir au standard* et *Recharger* (1). L'AC-9 d'origine (32-10b) remettait l'éditeur à la version en vigueur après tout geste : c'est encore vrai sans saisie, et après un enregistrement.
- Une description à plusieurs lignes, écrite hors de Kesh, se lit sur une ligne et part telle qu'elle se lit (2).
- *Réessayer* n'est plus offert pour un prompt introuvable (4).
- Un rechargement en échec garde l'alerte à sa place ; la cause d'une relecture en échec va à la console (5, 6). Deux essais n'avaient pas de réponse prévue à la relecture : ils l'ont.
- Après une création dont la page ne s'ouvre pas, le formulaire est vidé (8).

**Laissés.** Double annonce de l'alerte (7), jamais observée ; 9 et 10 visent des scripts hors dépôt ; 11 était réglé ; 12 l'est au lot 4G.

**Tests.** Dix cas `#799` dans `McpPromptDetail.test.ts`, deux anciens refaits, un dans `McpPromptsList.test.ts`.

## #801 : l'écran du serveur MCP

- L'annonce d'une clé créée ne contient plus le secret, et un traducteur de page ne le change pas (3).
- Une lecture ancienne de la liste des clés n'en remplace plus une plus récente (3).
- L'aide de la politique de validation s'écrit une fois (4).
- Un octet IPv4 à zéro de tête n'est plus lu, comme au serveur ; la graphie en majuscules a son essai (5).
- Les deux essais de l'expiration jugent d'abord qu'aucun envoi n'est parti (6).
- La phrase de `documents:read` dit la date de l'import et la présence d'un QR-code lu, au manuel et à l'écran, dans les quatre langues (7).

**Laissés.** 1 : une ligne écrite a toujours une version d'au moins 1. 2 : le serveur juge le nom, l'écran ne refuse à tort qu'un nom de plus de 255 caractères dont certains sont invisibles. Dans 3 : quitter la page pendant la création perd le secret, la clé se révoque ; le statut « expirée » se juge à l'affichage.

## #914 : le verrou d'un compte

Trois essais dans `account_lock_session_reset_e2e.rs` : un verrou perdu se signale mais ne cache jamais l'erreur du geste ; après l'enregistrement, il ne change pas l'issue ; `main.rs` ne construit son pool qu'avec la remise à zéro de session.

## #919, #921, #923

- #919 : l'empreinte lue en base, présentée comme jeton, est refusée (`the_stored_digest_is_not_a_token`) ; un commentaire précisé. S-E3 est sans objet : une sauvegarde de la 0.14.0 est refusée. Restent ouverts, sans lot : la partie navigateur (B1 à B4, E1 à E7) et l'essai de l'effacement en échec au démarrage.
- #921 : la restauration à inventaire choisi dit qu'elle ignore un nom inconnu (B1-5). B1-4 était réglé. B1-2 est voulu : une tentative, un fichier, le manuel le dit. R2-1 est sans objet (un numéro de ligne dans une fiche). R2-2 n'a jamais été constaté. B1-3 est la question ci-dessous.
- #923, corrigé : le code d'un pays saisi se normalise à un seul endroit du serveur ; `ß` n'est plus pris pour « SS » ; l'avis du pays inconnu est rattaché au champ ; l'avis d'un contact juge le pays tel qu'il est stocké, comme celui de la société et comme le PDF ; un lot de paiement créé dont la liste ne se relit pas ne s'affiche plus comme un échec du lot.
- #923, déjà réglé : une entité inconnue refuse tout le fichier CAMT, même hors des éléments lus (`unknown_entity_in_an_unread_element_is_refused`), seul le commentaire du module le dit en plus ; `projectId` conditionnel (`docs/api-external.md`, § 10).
- #923, sans suite : « XK » refusé, décidé à #817 ; la tolérance d'un pays inchangé, comparée à la colonne brute même sur une adresse vide, n'accepte qu'une valeur déjà stockée ; une date non reconnue s'affiche telle quelle, choix écrit dans `swiss-date.ts` ; les « deux lignes vides » de `JournalEntryForm` sont deux lignes blanches dans la source, sans effet à l'écran.
- #923, reste ouvert, sans lot : `role="status"` et contraste de l'avis du pays ; nom et coût du crochet du pool.

## Question (#921, B1-3)

Au démarrage, Kesh croit une base neuve quand la table qui garde sa version manque. Si cette table a été supprimée à la main, ou perdue dans une restauration partielle, la base contient pourtant des données, et Kesh la met à jour sans sauvegarde. Aucune version publiée ne produit cet état : la migration qui crée la table est dans les 68 versions étiquetées.

- (a) Refuser de démarrer et demander de restaurer une sauvegarde, comme dans le cas inverse, déjà refusé et écrit au manuel. Recommandé, dans une story à part.
- (b) Laisser ainsi, limite écrite au manuel.

## Essais

- Vitest, sans les correctifs : 15 rouges sur 357, chacun sur un cas ajouté ou complété ici. Avec : 367 verts et 1 rouge, la garde i18n ; son compte de sites porté à 6763 (− 6, #801), elle seule repassée, 11 sur 11.
- Rust, sans les correctifs : `known_country_flag_817` rouge (retiré à la revue avec la fonction qu'il essayait ; le cas `ß` est passé à `malformed_countries_keep_the_shape_message_817`). L'empreinte refusée, l'entité hors élément lu et le crochet du pool étaient verts : ces essais figent un comportement juste.
- Rust, avec les correctifs : 92 sur 92 verts (verrou des comptes, import CAMT, adresse, traductions, garde du manuel MCP). Les deux essais du verrou perdu ont d'abord échoué sur un type mal écrit dans l'essai, corrigé.
- `npm run check` et `npm run lint-i18n-ownership` : verts.
- Non lancés : clippy, la suite complète et l'E2E. Aucune spec E2E ne change.

## Revue P1

Un MEDIUM (la saisie perdue de #799) et huit LOW, tous traités ici. La remédiation touche la production : elle appelle une passe ciblée.

- Sans les correctifs : 9 rouges sur 309 à Vitest, et `a_stored_unknown_country_reads_and_edits_817` rouge côté serveur.
- Avec : Vitest 524 verts et 2 rouges sur 526, le compte des clés `mcp-prompts-` ; porté de 94 à 96, ce dossier et la garde i18n repassés, 115 sur 115. Compte de sites : 6768 (+ 5).
- Rust : 475 sur 475 (adresses, contacts, société, MCP, import CAMT, traductions, textes cohérents). `npm run check` et `npm run lint-i18n-ownership` : verts.

## Captures à prendre

- *Administration → Serveur MCP* : clé créée, secret affiché ; formulaire d'une nouvelle clé (phrase de `documents:read`).
- *Administration → Prompts MCP*, un prompt : après *Reprendre cette version* ; la demande avant de remplacer une saisie ; saisie gardée après *Approuver* ; prompt introuvable, sans *Réessayer*.
- *Administration → Sauvegarde complète* : conflit gardé après un *Recharger* en échec ; réponse perdue à *Enregistrer*.
- *Lots de paiement* : lot créé, liste non relue.

## Notes de version

- Sauvegarde automatique : après un *Recharger* en échec, l'avis de conflit reste affiché ; une réponse perdue ou illisible à l'enregistrement ne fait plus disparaître le réglage, et l'écran dit qu'il a peut-être été enregistré.
- Prompts du serveur MCP : une saisie non enregistrée n'est plus perdue quand vous approuvez, refusez ou retirez une version ; *Reprendre cette version* demande avant de la remplacer, puis amène à l'éditeur ; *Réessayer* ne paraît plus pour un prompt introuvable.
- Serveur MCP : le secret d'une clé créée n'est plus lu d'office par un lecteur d'écran. La portée `documents:read` dit qu'elle ouvre aussi la date de l'import et la présence d'un QR-code.
- Lots de paiement : si la liste ne peut pas être relue après la création, l'écran le dit et propose de réessayer, au lieu de laisser croire que le lot a échoué.
