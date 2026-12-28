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

`logout()` attend dix secondes au plus et rend `true` si le serveur a confirmé. Sinon (silence, coupure ou refus), la session de l'onglet se ferme et *Se déconnecter* mène à `/login?reason=logout_unconfirmed`, qui dit que la session peut être encore ouverte dans ce navigateur.

**Sûreté.** Les cookies ne s'effacent pas depuis la page. L'écran ne prétend donc pas que la session est fermée. Sur cette page, `hydrate()` n'envoie rien, comme après une fermeture pour inactivité : sans cela, `/me` rendrait aussitôt la session quittée. Une coupure du réseau, muette jusqu'ici, est dite aussi.

*Tests* : `auth.svelte.test.ts` (silence, coupure, 500, aucune requête sur la page), `login-page.test.ts`, E2E `auth.spec.ts`.

## § 2 — #2322 : le corps d'une réponse qui s'interrompt

Le délai reprend pour chaque morceau du corps attendu, et non sur le corps entier : un long téléchargement qui avance n'est pas coupé. Interrompu, l'appel jette `TIMEOUT` ou `NETWORK_ERROR`, que les écrans traitent déjà en réponse perdue. `getBlob` lit le corps lui-même : tous les téléchargements en profitent.

**Trouvé en corrigeant.** Une connexion coupée au milieu du corps passait pour un succès sans valeur (`undefined`) : corrigé du même geste. Un 200 au corps vide ou non JSON reste un succès sans valeur. Un refus (4xx, 5xx) dont le corps s'interrompt garde son statut.

**Vérifié dans Chromium** (serveur d'essai, corps muet puis coupé, `json()` et `blob()`) : le navigateur remplace l'erreur du flux par « TypeError: Failed to fetch ». L'erreur se note donc à part (`lostBodies`).

**Limite.** Un appel au délai allongé (une heure pour une sauvegarde complète) garde ce délai entre deux morceaux.

*Tests* : `api-client-body.test.ts`.

## § 3 — #904 : un onglet inactif ferme la session d'un onglet actif

Un onglet privé de `localStorage` dit chaque activité aux autres par un `BroadcastChannel` (`kesh:session`). L'onglet qui la reçoit la note comme la sienne. Elle ne ranime pas une session échue, ne recule rien, n'est jamais dans le futur : la session ne vit pas plus longtemps que l'activité réelle, que le serveur connaît déjà par le battement.

*Tests* : `session-idle.svelte.test.ts`.

## § 4 et § 5 — #1180 et #1182 : le compte rendu d'une restauration et les autres onglets

La diffusion `auth-change` porte sa cause : `login`, `logout` ou `expired`. Sous maintien de restauration :

- **`expired`** : l'onglet garde l'identité affichée, il ne relit rien. Sa propre session est déjà morte au serveur, et le maintien reste borné par la durée d'inactivité ;
- **`logout`** : rien ne change, une déconnexion voulue efface l'identité partout ;
- **`login`** : le maintien est levé pendant la lecture du compte rendu. Pendant l'import, il reste : le lever rouvrirait la perte du compte rendu (KF-056).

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
- **Non joués** : l'E2E ajouté à `auth.spec.ts` (serveur muet à la déconnexion), la capture de l'avis de la page de connexion, le gate complet et les PDF, à faire sur l'arbre fusionné.

## Notes de version

- *Se déconnecter* n'attend plus sans fin un serveur qui ne répond pas. Après dix secondes, la page de connexion s'affiche et dit que la déconnexion n'est pas confirmée (#2321).
- Une réponse du serveur qui s'interrompt en route ne bloque plus l'écran, et ne passe plus pour un succès : Kesh dit que l'issue du geste n'est pas connue (#2322).
- Un onglet resté inactif ne ferme plus la session d'un onglet où l'on travaille, même si le navigateur refuse le stockage local à ce dernier (#904).
- Le compte rendu d'une restauration garde son menu quand la session expire dans un autre onglet (#1180).
