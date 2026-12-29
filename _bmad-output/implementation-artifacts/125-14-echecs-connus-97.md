# Story 125-14 : les sept échecs connus de la suite Playwright (#97, KF-029)

Status: review

Code lu à `43a3d257a`. Ni migration, ni route, ni champ d'API, ni texte affiché ne change. Kesh ne reçoit que quatre repères de test (`data-testid`) sur la bannière de démonstration.

**Verdict : les sept tests étaient périmés. Aucun ne montrait un défaut de Kesh.**

## Causes et gestes

| Test (ligne d'avant) | Cause | Geste |
|---|---|---|
| `mode-expert:26` | le bouton « Mode » est devenu une entrée du menu utilisateur ; l'assertion d'origine acceptait les deux modes | la bascule passe par le menu ; le mode devient *Expert*, le serveur répond `204`, et le mode survit au rechargement sans la copie locale |
| `mode-expert:41` | le test posait `data-mode` à la main ; Ctrl+N lit le mode de l'application (`(app)/+layout.svelte`) | la bascule passe par le menu, puis Ctrl+N |
| `onboarding-path-b:65`, `:92`, `onboarding:150` | `#coord-address` n'existe plus : rue, NPA et localité sont des champs séparés ; la fin passe par la page « Configuration terminée » (36-17) | les vrais champs, puis *Commencer* |
| `onboarding:77` | aucune remise à zéro de la base, et connexion avec `admin` / `changeme`, qui n'existe dans aucun jeu d'essai | base neuve et son seul compte |
| `onboarding:57` | voir ci-dessous | réponse acceptée simulée, et un test neuf du vrai refus |

## La réinitialisation de la démonstration

Le serveur répond `403 ONBOARDING_RESET_FORBIDDEN` : la trace de l'échec le montre. Il n'accepte de réinitialiser une démonstration que lancé avec `KESH_PRODUCTION_RESET`, que la recette des essais ne pose pas. L'écran reste alors sur l'accueil et nomme le réglage, comme voulu (#1961, #1199).

- **Le test d'origine** garde ses assertions et vérifie en plus le premier écran de l'assistant. Sans le réglage, la réponse du serveur est simulée ; la vraie réinitialisation est couverte par `onboarding_e2e.rs`. Avec le réglage, posé au serveur et au runner, il joue la vraie.
- **Un test neuf** vérifie le vrai refus : code, message qui nomme le réglage, adresse et état du serveur inchangés.

## Ce qui a changé d'autre

- `helpers/onboarding.ts` porte les gestes communs de l'assistant ; `onboarding-fin.spec.ts` emploie les mêmes.
- Les trois specs n'ont plus de sélecteur sur un texte traduit : dix-sept lignes quittent la dette connue de `e2e-selecteurs-traduits.test.ts`.
- Chaque test repart de son préréglage, et chaque spec rend la base au préréglage `with-company`.
- Le test ignoré de la KF-032 (#124) reste ignoré ; ses gestes sont mis à jour, son sujet demande une décision produit.
- `docs/testing.md` et `docs/guide-developpeur.md` : plus aucun échec nommé n'est attendu.

## Question

Sur une installation ordinaire, `KESH_PRODUCTION_RESET` n'est pas posé : la bannière propose à l'Administrateur un bouton que le serveur refusera toujours. Ne montrer le bouton que si le réglage est posé demande que le serveur le dise à l'écran, donc un champ d'API. Recommandé, dans une story à part ; sinon, garder le message actuel, qui explique le refus.

## Essais

- E2E, `mode-expert`, `onboarding*` (sept specs) et `user-menu-mode`, chaque test joué deux fois, sans `KESH_PRODUCTION_RESET` : 50 verts, 2 ignorés (le même test de la KF-032, deux fois), aucun rouge. Les sept tests en font partie.
- E2E, `onboarding.spec.ts` seule, avec `KESH_PRODUCTION_RESET=true` au serveur et au runner : 6 verts, 1 ignoré (le test du refus). Le journal du serveur porte la vraie remise à zéro.
- Vitest, `e2e-selecteurs-traduits`, `DemoBanner`, `i18n-keys` : 18 verts sur 3 fichiers.
- `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert.
- Non joués : la suite Playwright complète, les langues autres que le français.

## Notes de version

Rien pour l'utilisateur.
