# Story 124-1 : E2E instables

Status: review

*Fiche écrite le 2026-12-28, code lu à `fb5b2a22a`. Huit issues : quatre corrigées, une en partie, trois sans correctif de code.
Aucun délai allongé, aucune nouvelle tentative ajoutée. Ni migration, ni changement d'API, ni changement de l'application.*

## Story

En tant que développeur de Kesh,
je veux que la suite E2E ne rougisse que pour un défaut,
afin de lire un rouge sans le rejouer à la main.

## Issues et verdicts

Les journaux cités sont sous `kesh-gate-logs/`, hors du dépôt.

| Issue | Verdict | Geste |
|---|---|---|
| #2225 (KF-077) | corrigée | `clearAuthStorage` quitte l'application avant d'effacer les cookies |
| #2013 (KF-069) | corrigée, même cause | même geste |
| #1867 (KF-068) | corrigée | le test attend la ligne avant de la lire |
| #1490 (KF-073) | corrigée | `argon2` et `blake2` optimisés dans le profil de développement |
| #1791 (KF-074) | en partie | hypothèse de l'issue écartée ; un cas dû à la lenteur ; les autres sans cause prouvée |
| #478 (KF-053) | cause prouvée, hors de Kesh | documentée, avec la façon de la reconnaître et de l'éviter |
| #498 (KF-054) | cause non prouvée | aucun correctif |
| #1021 (KF-059) | sans doute réglée par #1666, non prouvé | aucun correctif de plus |

## #2225 et #2013 — `goto('/login')` interrompu

**Cause.** L'aide effaçait les cookies pendant que l'application était ouverte. Sa requête suivante rendait 401, le
renouvellement échouait, et l'application allait d'elle-même à `/login?reason=session_expired`, en même temps que le
`page.goto('/login')` du test. Vu dans treize journaux de suites, sur quatre specs : neuf portent « interrupted by another
navigation », cinq la variante `net::ERR_ABORTED`, un les deux. L'issue en cite une cinquième (`diminutions-codees`). L'erreur
part chaque fois du `login` qui suit `clearAuthStorage`, dans l'`afterEach` ou dans le corps du test
(`epic-tva/epic-86/e863b/e2e-p1/e2e.log:14`, `vat-activities.spec.ts:359`).

**Correctif.** `clearAuthStorage` va à `about:blank`, puis efface les cookies. Le contournement local de
`supplier-invoice-vat-codes.spec.ts` et le nettoyage de trois clés `localStorage` qui n'existent plus sont retirés. Tous les
appels ont été relus : chacun navigue ensuite, ou ferme la page.

**Tests.** `helpers/test-state.test.ts`, trois tests : l'ordre des gestes, la page déjà fermée, et la page
ouverte qui ne se quitte pas (l'erreur remonte). Le mécanisme a aussi été
rejoué dans Chromium sur une page réduite : 12 navigations interrompues sur 20 avec l'ancienne aide, aucune sur 20 avec la nouvelle.
Il n'a pas été rejoué dans Kesh.

## #1867 — cellules du groupe 19 vides

**Cause.** Le test attendait l'envoi de la requête, puis lisait les cellules par `allInnerTexts()`, qui n'attend rien. Le
journal du rouge (`s74-5/revue/final-e2e.log:95-108`) montre une liste vide (`Array []`) : la ligne n'était pas affichée. Ce n'est pas un reste d'un autre test.

**Correctif.** `cellules()` attend la ligne. Même lecture trop tôt possible sur la liste des comptes de
`bank-account-journal-link.spec.ts` et `reconciliation-rules.spec.ts` (deux fois) : l'attente y est ajoutée.

## #1490 — connexion lente

**Cause.** Dans les 36 connexions des traces gardées, la réponse prend 0,53 à 0,75 s ; c'est le calcul d'Argon2 sans optimisation. Sur un
poste chargé, il s'allonge d'autant.

**Correctif.** `opt-level = 3` pour `argon2` et `blake2` dans le profil de développement. Le binaire publié ne change pas.
Mesuré dans le journal du serveur, de l'ouverture de `/login` à la connexion acceptée : médiane 1,02 à 1,04 s dans les suites d'avant,
0,38 s dans l'essai de cette story (75 connexions).

## #1791 — renvoi à `/login` après `seedTestState`

- « unknown/inactive user » n'est pas un indice : chaque suite complète porte cette ligne deux fois, vertes comprises.
  Elle vient des tests de mauvais identifiants.
- L'amorçage n'est pas en course avec la connexion : il répond une fois les utilisateurs insérés, sous un verrou.
- Un cas du 2026-11-16 s'explique par la lenteur : sur un poste chargé, aucune connexion n'aboutit en 5 s (#1490)
  (`s37-4/final3/e2e.log:618`, `e2e-backend.log:670-673`).
- **Reste ouvert** : le 2026-12-03, deux fois (`s742/e2e-partiel/e2e.log:185` et `e2e-backend.log:120-123` ;
  `fix-1437-1440-v0231/e2e/e2e.log:1304` et `e2e-backend.log:1415-1418`), le serveur a accepté la connexion en une seconde et la page est restée sur
  `/login`. Aucune trace gardée ; cause non prouvée.

## #478 — page « Erreur 500 »

Chromium coupe ses requêtes (`net::ERR_NETWORK_CHANGED`) quand une interface réseau du poste change, même sur
`127.0.0.1`. Une trace du 2026-12-09 (`epic-tva/release/reltva/main-bank-import/test-results/`) porte 21 fichiers
coupés, juste après l'arrêt d'un conteneur. Le 2026-12-03, les six pages de connexion restées sans suite
(`fix-1437-1440-v0231/e2e/e2e-backend.log:82, 321, 853, 1333, 1377, 1659`) tombent à moins de deux secondes d'un départ ou d'un
arrêt de conteneur, lu au journal du système.
`docs/testing.md` dit comment la reconnaître et l'éviter. Pas de rechargement automatique : il cacherait une vraie panne.

## #498 — « Créer » désactivé

Aucune trace, aucune occurrence dans les suites complètes gardées depuis le 2026-11-17. La fenêtre où cela se produisait est devenue un
panneau de la page (Story 85-4b). La lecture du code ne montre pas de cause. Aujourd'hui, un échec de lecture du plan
comptable garde aussi le bouton désactivé, mais l'écran le dit.

## #1021 — verrou tenu deux minutes

Une requête abandonnée laissait une transaction ouverte et ses verrous sur une connexion rendue au pool. Cela correspond au
relevé de l'issue, et c'est corrigé depuis le 2026-12-25 (#1666, `kesh_db::pool`, test `pool_requete_abandonnee`). Aucun
« Lock wait timeout » dans les journaux d'E2E gardés. Que ce soit bien la cause de ce jour-là n'est pas prouvé.

## Documentation

`docs/testing.md` § *Les échecs attendus* : causes de la KF-053, de la KF-068, de la KF-069, de la KF-073 et de la KF-077 ;
le compte attendu revient à sept, plus zéro à deux. `CLAUDE.md` : la KF-077 n'est plus attendue.

## Tests joués

- `helpers/test-state.test.ts` : 2 rouges sur 5 avec l'ancienne aide, 5 verts sur 5 avec la nouvelle.
- E2E ciblé, une fois, à `878bd4f51` : 54 verts, aucun rouge (10 fichiers, dont `diminutions-codees`,
  `supplier-invoice-vat-codes`, `vat-assistant`, `vat-activities`, `reports-balance-groupes`, `products`).
- `npm run check` et `npm run lint-i18n-ownership` : verts (0 erreur, 32 avertissements, tous hors des fichiers touchés).
- Relecture P1 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, corrigés. Rejoué ensuite : `helpers/test-state.test.ts` (6 verts),
  `npm run check` (0 erreur) et l'E2E `homepage-charts` (31 verts, avec une attente ajoutée avant la lecture des exercices).
- Le rouge de #1867 n'a pas été rejoué : il est lu dans un journal du 2026-12-03.

La suite E2E complète reste à jouer à la réunion des lots. Les défauts étant intermittents, un passage vert ne prouve pas
leur disparition : la preuve est le mécanisme, reproduit puis supprimé.

## Notes de version

Aucune : rien ne change pour l'utilisateur.
