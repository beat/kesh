# Story 123-1 : session et requêtes du navigateur (lot de 8 issues)

Status: review

*Code lu et corrigé depuis `fb5b2a22a` (branche `story/solde-3a`). Frontend, catalogues et manuel : ni Rust, ni migration, ni changement d'API.*

## Story

En tant qu'utilisateur de Kesh,
je veux qu'un serveur qui se tait ne bloque ni ma déconnexion ni mes gestes, et qu'un onglet ne ferme pas la session d'un autre,
afin de toujours savoir où j'en suis.

## Issues et verdicts

| § | Issue | Prio | Verdict | Fichier de production |
|---|---|---|---|---|
| 1 | #2321 | P2 | corrigée | `stores/auth.svelte.ts`, `routes/login/+page.svelte`, quatre catalogues |
| 2 | #2322 | P2 | corrigée | `shared/utils/api-client.ts` |
| 3 | #904 | P3 | corrigée | `stores/session-idle.svelte.ts` |
| 4 | #1180 | P4 | corrigée | `stores/auth.svelte.ts` |
| 5 | #1182 | P4 | corrigée | `stores/auth.svelte.ts` |
| 6 | #1193 | P4 | corrigée | `stores/auth.svelte.ts`, `AdminRestorePanel.svelte` |
| 7 | #1246 | P4 | corrigée | `shared/utils/api-client.ts`, recherche du règlement groupé |
| 8 | #912 | P4 | sort du lot | — (question ci-dessous) |

## § 1 — #2321 : la déconnexion attend sans fin

Dès le clic, `LogoutScreen` remplace toute la page (« Déconnexion en cours… ») : plus de donnée comptable, plus de saisie, un second clic sans effet. `logout()` attend dix secondes au plus et rend `true` si le serveur a confirmé. Sinon (silence, coupure ou refus), la session de l'onglet se ferme et l'avis s'affiche **dans la page déjà chargée** : la session peut être encore ouverte dans ce navigateur.

La requête n'est pas coupée par ce délai : confirmée même tard, Kesh va à `/login` et le dit aux autres onglets. L'avis porte deux boutons, « Réessayer » (une déconnexion de plus, qui remplace la précédente) et « Ouvrir la page de connexion ». L'adresse devient `/login?reason=logout_unconfirmed` sans rien charger : recharger garde l'avis et ne ramène pas les comptes. « Se reconnecter », après une restauration, suit le même chemin.

**Session neuve dans un autre onglet.** La connexion s'annonce aux autres onglets (`auth-change`). L'onglet qui se déconnecte coupe alors sa requête, dont la réponse effacerait les cookies neufs, et retire « Réessayer », qui fermerait cette session.

**Ce qu'on perd, à dessein.** Rien ne repart seul. Si le serveur est en panne et que l'utilisateur s'en va sans lire l'avis, ou choisit « Ouvrir la page de connexion », qui abandonne la requête, la session vit jusqu'à sa durée d'inactivité, tenue par le serveur. Jusque-là, la personne suivante sur ce navigateur ouvre la session en tapant l'adresse, et son travail la prolonge. Une session « Rester connecté » n'a pas de durée d'inactivité : elle vit jusqu'à sa durée maximale (30 jours par défaut). Une boucle d'essais fermait ce cas, mais mettait elle-même en danger une session neuve : retirée.

**Limites.**

- Recharger pendant les dix premières secondes, avant l'avis, abandonne la requête : la page revient si la session vit encore.
- *Retour* pendant l'avis remet l'adresse de la page d'avant, l'écran restant celui de l'avis : recharger alors ramène les comptes si la session vit.
- Sans `BroadcastChannel`, une connexion faite ailleurs ne retire pas « Réessayer » et ne coupe pas la requête en vol, dont la réponse tardive efface les cookies de la session neuve. Avec lui, la même fenêtre dure quelques millisecondes, entre la réponse de la connexion et son annonce. Il faut alors se reconnecter.
- Après une connexion faite ailleurs, l'avis garde son texte, qui propose encore de se reconnecter puis de se déconnecter : le suivre ferme la session neuve. Accepté, sans danger pour les données.

**Sûreté.** Les cookies ne s'effacent pas depuis la page. L'écran ne prétend donc pas que la session est fermée. Sur `/login?reason=logout_unconfirmed`, `hydrate()` n'envoie rien, comme après une fermeture pour inactivité : sans cela, `/me` rendrait aussitôt la session quittée. Une coupure du réseau, muette jusqu'ici, est dite aussi. L'onglet qui part ne renouvelle plus la session, n'envoie plus d'activité et ne reprend pas l'identité d'un autre onglet.

**Fermeture pour inactivité.** Le même écran remplace la page à l'échéance, avant toute réponse du serveur. Un serveur muet ne laisse donc plus les chiffres affichés.

**Les autres onglets.** À l'annonce d'une déconnexion ou d'une session expirée, un onglet relit `/me`. L'identité perdue, il quitte aussi sa page, même si une seconde annonce arrive pendant le renouvellement. Il reste si la session vit encore, si une session neuve du même utilisateur s'annonce entre-temps, ou s'il lit le compte rendu d'une restauration. Si `/me` ne répond pas, il garde sa page : rien ne prouve que la session est morte.

**Un autre utilisateur prend la place** (poste partagé). Une page montre les données d'un utilisateur et d'un seul. Si `/me` ou un renouvellement rend un autre nom, l'onglet la quitte pour l'accueil du nouveau venu, et la requête en cours n'est pas rejouée. Le même utilisateur qui se reconnecte ailleurs garde sa page et sa saisie. Exception : l'import d'une restauration en cours. Pendant la lecture du compte rendu, une connexion lève déjà le maintien (§ 5) : sous un autre nom, l'onglet quitte donc aussi le compte rendu. *Limite* : avant l'annonce, ou sans `BroadcastChannel`, l'onglet ne l'apprend qu'au renouvellement suivant ; d'ici là, une requête part avec les cookies du moment.

**« Votre session est fermée »** ne s'affiche que si le serveur l'a confirmé à cet onglet. Un onglet qui part sur l'annonce d'un autre montre « Déconnexion en cours… ».

*Tests* : `auth.svelte.test.ts`, `session-idle.svelte.test.ts`, `root-layout-session.test.ts`, `login-page.test.ts`, E2E `auth.spec.ts`.

## § 2 — #2322 : le corps d'une réponse qui s'interrompt

Le délai reprend pour chaque morceau du corps attendu, et non sur le corps entier : un long téléchargement qui avance n'est pas coupé. Interrompu, l'appel jette `TIMEOUT` ou `NETWORK_ERROR`, que les écrans traitent déjà en réponse perdue. `getBlob` lit le corps lui-même : tous les téléchargements en profitent.

**Trouvé en corrigeant.** Une connexion coupée au milieu du corps passait pour un succès sans valeur (`undefined`) : corrigé du même geste. Un 200 au corps vide ou non JSON reste un succès sans valeur. Un refus (4xx, 5xx) dont le corps s'interrompt garde son statut.

**Vérifié dans Chromium** (serveur d'essai, corps muet puis coupé, `json()` et `blob()`) : le navigateur remplace l'erreur du flux par « TypeError: Failed to fetch ». L'erreur se note donc à part (`lostBodies`).

**Opérations longues.** L'heure d'une sauvegarde complète ne vaut que jusqu'aux en-têtes : l'archive est alors assemblée. Ensuite, 30 secondes au plus entre deux morceaux, plus une de sursis : au réveil d'une veille, la minuterie échue peut passer avant un morceau déjà reçu.

**Renouvellement de la session.** La relecture de `/me` est abandonnée à 30 secondes, corps compris. Le renouvellement lui-même reste sans échéance, à dessein (Story 120-5b).

**Mémoire d'un gros export**, mesurée dans Chromium, avec et sans le flux : le contenu est gardé au même endroit (processus du navigateur, 618 Mo pour 600 Mo, 1 223 Mo pour 1 200 Mo). La page occupe 125 Mo de plus pendant le transfert, quelle que soit la taille. Le transfert demande cinq fois plus de temps de calcul (6,6 s contre 1,3 s pour 1,2 Go en local) : sans effet sur un réseau ordinaire. À 2,4 Go, l'essai échoue de la même façon avec et sans le flux. Les téléchargements gardent donc le délai entre morceaux. Firefox et Safari ne sont pas mesurés.

*Tests* : `api-client-body.test.ts`.

## § 3 — #904 : un onglet inactif ferme la session d'un onglet actif

Un onglet privé de `localStorage` dit chaque activité aux autres par un `BroadcastChannel` (`kesh:session`). L'onglet qui la reçoit la note comme la sienne. Elle ne ranime pas une session échue, ne recule rien, n'est jamais dans le futur : la session ne vit pas plus longtemps que l'activité réelle, que le serveur connaît déjà par le battement. C'est l'heure de l'activité qui compte, non celle de la réception : un onglet gelé reçoit ses messages au réveil.

**Limite.** Si, au réveil d'un onglet gelé, la minuterie passe avant les messages, il ferme encore la session.

*Tests* : `session-idle.svelte.test.ts`.

## § 4 et § 5 — #1180 et #1182 : le compte rendu d'une restauration et les autres onglets

La diffusion `auth-change` porte sa cause : `login`, `logout` ou `expired`. Sous maintien de restauration :

- **`expired`** : l'onglet garde l'identité affichée, il ne relit rien. Sa propre session est déjà morte au serveur, et le maintien reste borné par la durée d'inactivité ;
- **`logout`** : rien ne change, une déconnexion voulue efface l'identité partout ;
- **`login`** : le maintien est levé pendant la lecture du compte rendu. Pendant l'import, il reste : le lever rouvrirait la perte du compte rendu (KF-056). Le maintien levé, le panneau ne termine plus la session neuve, ni à la fin de la lecture ni en quittant l'écran : il reprend son suivi d'inactivité.

Un message sans cause, venu d'un onglet resté sur l'ancienne version, est traité comme avant.

## § 6 — #1193 : un panneau ne lève que son maintien

Le maintien porte un jeton de propriétaire. `releaseRestoreHold` et `shortenRestoreHold` n'agissent que sur le leur. `logout()` et `clearSession()` le lèvent toujours.

## § 7 — #1246 : annuler une requête

`CallOptions.signal` : annulée, la requête s'arrête au réseau et jette `REQUEST_ABORTED`, sans rejeu ni bandeau. Réservé aux lectures. La recherche des factures d'un règlement groupé l'emploie. Aucun écran n'affiche ce code : `createLatestRequest` ignore toute réponse d'une requête annulée.

## § 8 — #912 : question au Project Lead

Trois limites de l'avertissement avant fermeture : aucun avis sans `localStorage` ; bouton hors de portée de Tab sous un dialogue ; avis en retard dans un onglet caché. Les deux dernières sont sans effet : toute touche prolonge déjà la session, et un onglet caché ne se lit pas.

- **(a)** Garder ces limites, écrites au manuel d'administration, et clore l'issue. *Recommandé.*
- **(b)** Avertir aussi sans `localStorage` : chaque onglet dirait alors son activité à tous les autres, stockage ou non.

## Essais

Le 2026-12-28, sur les fichiers de production de cette story (contrôles ciblés seulement) :

- **Rouge**, fichiers de production ramenés à `fb5b2a22a` : 20 tests en échec, au moins un pour chacune des sept issues. Les témoins (déconnexion voulue ailleurs, import en cours, délai dépassé sans annulation) passent, comme attendu.
- **Vert**, treize fichiers de tests : 434 passés sur 437. Les trois échecs venaient des tests : deux attentes sur l'ancienne signature de `logout()`, une relecture de `Blob` propre à jsdom. Corrigés, les deux fichiers concernés rejoués : 68 sur 68.
- `npm run check` : 0 erreur, 32 avertissements, tous dans des fichiers non touchés. `lint-i18n-ownership` : vert. `sitesTotal` : 6760 + 1 = 6761, contrôlé par la garde.

Après la relecture P1 (0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW, tous vérifiés au code et corrigés en un lot) :

- **Rouge**, production d'avant ce lot (le passage du signal retiré exprès) : 18 tests en échec sur 330.
- **Vert**, 61 fichiers ciblés : 1088 passés sur 1089. L'échec venait d'un test resté sur l'ancien appel ; corrigé, les deux fichiers retouchés rejoués : 119 sur 119.
- `npm run check` : 0 erreur, 32 avertissements, fichiers non touchés. `lint-i18n-ownership` : vert. `sitesTotal` : 6764.
- **E2E** `auth.spec.ts` : 12 sur 12, déconnexion muette et serveur entièrement muet compris. Capture de l'avis relue.

Après la passe ciblée (3 MEDIUM, 6 LOW, tous vérifiés au code et corrigés en un lot) :

- **Rouge**, production d'avant ce lot : 25 tests en échec sur 212.
- **Vert**, 60 fichiers ciblés : 1001 passés sur 1015. Les 14 échecs, dans `session-idle.svelte.test.ts`, venaient du sursis au réveil : 13 anciens tests attendaient une fermeture immédiate, un nouveau était mal minuté. Adaptés, les quatre fichiers des magasins rejoués : 183 sur 183.
- `npm run check` : 0 erreur (avant la retouche de ce seul fichier de tests). `lint-i18n-ownership` : vert. `sitesTotal` : 6768.
- **E2E** `auth.spec.ts` : 14 sur 14. Capture de l'avis relue.

Après la deuxième passe ciblée (2 MEDIUM, 4 LOW ; version simple : la boucle d'essais et le sursis au réveil sont retirés) :

- **Rouge**, production d'avant ce lot : 27 tests en échec sur 183, dont les 13 anciens tests d'inactivité remis à leur forme d'origine. Le remplacement de l'adresse, retiré seul : 1 échec.
- **Vert**, 79 fichiers ciblés : 1465 passés sur 1466. L'échec, un sélecteur E2E figé sur un libellé français, est corrigé et sa garde rejouée : 3 sur 3.
- `npm run check` : 0 erreur. `lint-i18n-ownership` : vert. `sitesTotal` : 6768, inchangé.
- **E2E** `auth.spec.ts` et `session-idle-warning.spec.ts` : 17 sur 19 au premier passage. Un test supposait que la requête en vol ne reviendrait pas ; il est scindé. L'autre échec, une connexion de 4,8 s sur une station chargée, ne s'est pas reproduit. Second passage : 20 sur 20. Capture de l'avis relue.

Après la dernière passe ciblée (1 MEDIUM antérieur au lot, 4 LOW de textes) :

- **Rouge**, production d'avant ce commit : 2 tests, un autre utilisateur annoncé et un autre utilisateur rendu par un renouvellement.
- **Vert**, 83 fichiers ciblés : 1502 sur 1502, au troisième passage. Le premier a montré un défaut du correctif (deux annonces rapprochées : l'onglet qui partait reprenait une identité), corrigé. Trois anciens tests simulaient un autre utilisateur sans connexion : adaptés.
- `npm run check` : 0 erreur. **E2E** `auth.spec.ts` et `session-idle-warning.spec.ts` : 20 sur 20. Le changement d'utilisateur n'a pas d'E2E.
- **Non joués** : la suite E2E complète, le gate complet et les PDF, à faire sur l'arbre fusionné.

## Notes de version

- *Se déconnecter* retire aussitôt la page de l'écran et n'attend plus sans fin un serveur qui ne répond pas. Après dix secondes, Kesh dit que la déconnexion n'est pas confirmée et propose de réessayer (#2321).
- Après une déconnexion, les autres onglets de Kesh du même navigateur quittent aussi leur page ; si quelqu'un d'autre s'y connecte, ils passent à son accueil. À la fermeture pour inactivité, la page disparaît même si le serveur ne répond pas.
- Une réponse du serveur qui s'interrompt en route ne bloque plus l'écran, et ne passe plus pour un succès : Kesh dit que l'issue du geste n'est pas connue (#2322).
- Un onglet resté inactif ne ferme plus la session d'un onglet où l'on travaille, même si le navigateur refuse le stockage local à ce dernier (#904).
- Le compte rendu d'une restauration garde son menu quand la session expire dans un autre onglet (#1180).
