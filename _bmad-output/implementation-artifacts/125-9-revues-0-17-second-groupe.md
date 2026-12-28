# Story 125-9 : revues de la 0.17, second groupe (lot 5I)

Status: review

Huit issues P3 et P4 qui regroupent de petits constats, code lu à `af9bd05d3`. Ni migration, ni route, ni code d'erreur, ni champ d'API neufs. Le format de la sauvegarde ne change pas.

## Issues

| Issue | Prio | Verdict | Se ferme entière |
|---|---|---|---|
| #740 | P4 | corrigée ; B1 et A2 assumés, B2 déjà réglé | oui |
| #799 | P4 | corrigée ; le point 1 laisse une question | après la question |
| #801 | P4 | corrigée ; points 1 et 2 sans suite, 8 déjà réglé | oui |
| #914 | P3 | corrigée : essais et garde | oui |
| #919 | P4 | partie serveur ; la partie navigateur est au lot 3A | non |
| #921 | P4 | une phrase de documentation ; B1-3 est une question | non |
| #923 | P4 | corrigée en partie ; deux points chez d'autres lots | non |
| #788 | P4 | laissée au lot 2A (grand livre) | non |

## #740 : l'écran de la sauvegarde automatique

- Une réponse illisible à *Enregistrer* laisse le panneau en place et montre l'échec (E2).
- *Recharger* en échec garde l'avis de conflit et son bouton (E3).
- L'alerte de lecture tombe dès qu'un état est relu ou enregistré (B3).
- Le bandeau et le panneau partagent un état daté au départ de chaque lecture : une lecture ancienne ne remplace plus une plus récente, et un sondage en échec ne fait plus perdre la réussite du précédent (E4). La déconnexion l'oublie (E5).

**Assumés.** B1 : la version n'avance que si un réglage a changé ; le refus protège donc le réglage d'un autre administrateur, même quand la saisie est revenue à l'origine. A2 : 2049 et 2048 Mio se confondraient encore à deux décimales ; la mention « trop grande » compare des octets et reste juste.

**Tests.** Sept cas `#740` et `E4`, `E5` dans `AutoBackupSection.test.ts` et `BackupScheduleBanner.test.ts`.

## #799 : l'écran des prompts

- *Reprendre cette version* amène l'éditeur sous les yeux, y porte le focus et retire l'avis « saisie conservée », devenu faux (1, 3).
- Une description à plusieurs lignes, écrite hors de Kesh, se lit sur une ligne et part telle qu'elle se lit (2).
- *Réessayer* n'est plus offert pour un prompt introuvable (4).
- Un rechargement en échec garde l'alerte à sa place ; la cause d'une relecture en échec va à la console (5, 6). Deux essais n'avaient pas de réponse prévue à la relecture : ils l'ont.
- Après une création dont la page ne s'ouvre pas, le formulaire est vidé (8).

**Laissés.** Double annonce de l'alerte (7), jamais observée ; 9 et 10 visent des scripts hors dépôt ; 11 était réglé ; 12 l'est au lot 4G. **Question** : confirmer avant que *Reprendre* remplace une saisie non enregistrée.

**Tests.** Quatre cas `#799` dans `McpPromptDetail.test.ts`, un dans `McpPromptsList.test.ts`.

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

- #919 : l'empreinte lue en base, présentée comme jeton, est refusée (`the_stored_digest_is_not_a_token`) ; un commentaire précisé. S-E3 est sans objet : une sauvegarde de la 0.14.0 est refusée. Restent la partie navigateur et l'essai de l'effacement en échec au démarrage.
- #921 : la restauration à inventaire choisi dit qu'elle ignore un nom inconnu (B1-5). B1-4 était réglé. **Question** B1-3 : croire ou non `FreshInstall` sans lire les migrations déjà passées.
- #923 : le code d'un pays se normalise à un seul endroit ; `ß` n'est plus pris pour « SS ». L'avis du pays inconnu est rattaché au champ. Une entité inconnue refuse tout le fichier CAMT, même hors des éléments lus : c'est écrit et essayé. Restent la relecture en échec après la création d'un lot de paiement (lot 3G) et les lignes vides de l'écriture manuelle (lots 4J et 5D).

## Essais

- Vitest, sans les correctifs : 15 rouges sur 357, chacun sur un cas ajouté ou complété ici. Avec : 368 verts dans 21 fichiers, garde i18n comprise ; elle a demandé un nouveau compte de sites, 6763 (− 6, #801).
- Rust, sans les correctifs : `known_country_flag_817` rouge. L'empreinte refusée, l'entité hors élément lu et le crochet du pool étaient verts : ces essais figent un comportement juste.
- Rust, avec les correctifs : 92 sur 92 verts (verrou des comptes, import CAMT, adresse, traductions, garde du manuel MCP). Les deux essais du verrou perdu ont d'abord échoué sur un type mal écrit dans l'essai, corrigé.
- `npm run check` et `npm run lint-i18n-ownership` : verts.
- Non lancés : clippy, la suite complète et l'E2E. Aucune spec E2E ne change.

## Captures à prendre

- *Administration → Serveur MCP* : clé créée, secret affiché ; formulaire d'une nouvelle clé (phrase de `documents:read`).
- *Administration → Prompts MCP*, un prompt : après *Reprendre cette version* ; prompt introuvable, sans *Réessayer*.
- *Administration → Sauvegarde complète* : conflit gardé après un *Recharger* en échec.

## Notes de version

- Sauvegarde automatique : après un *Recharger* en échec, l'avis de conflit reste affiché ; une réponse illisible du serveur ne fait plus disparaître le réglage.
- Prompts du serveur MCP : *Reprendre cette version* amène à l'éditeur ; *Réessayer* ne paraît plus pour un prompt introuvable.
- Serveur MCP : le secret d'une clé créée n'est plus lu d'office par un lecteur d'écran. La portée `documents:read` dit qu'elle ouvre aussi la date de l'import et la présence d'un QR-code.
