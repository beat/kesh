# Story 125-2 : recette de montée et outillage (lot 5B)

Status: review

Huit issues P3, code lu à `af9bd05d3`. Aucun changement du produit : ni migration, ni route, ni texte affiché.

## Issues

| Issue | Prio | Verdict | Commit |
|---|---|---|---|
| #1444 | P3 | corrigée | 56ab6b2eb |
| #1445 | P3 | corrigée | 56ab6b2eb |
| #1506 | P3 | corrigée | 56ab6b2eb |
| #310 | P3 | le cas décrit n'existe plus ; montage des tests renforcé | 223c77100 |
| #699 | P3 | corrigée dans le fichier versionné, effet après recréation du conteneur | 89826c3d7 |
| #1968 | P3 | mesure écrite, plafond gardé ; recréation du conteneur au Project Lead | 89826c3d7 |
| #1941 | P3 | déjà corrigée | — |
| #1446 | P3 | sort du lot | — |

## Recette de montée : rappels (#1444)

Le peuplement enregistre un rappel papier sur F8. `invoice_reminders`, `company_dunning_settings` et `dunning_levels` rejoignent les tables comparées, à la montée, au retour et à l'import. Les numérotations y étaient déjà.

## Recette de montée : les gestes d'après (#1445)

Le binaire neuf valide F3, émet un avoir sur F4 et encaisse F1 en phase 2, avant le crochet `--apres` ; l'image précédente fait de même en phase 4, sur la même base restaurée. Dix tables doivent être égales, identifiants compris. Cinq colonnes sont tues par leur nom (`created_at`, `updated_at`, `pdf_storage_path`, `pdf_sha256`, `pdf_frozen_at`), et la ligne de F8 dans `invoices`. `paid_at` est comparée et relue. Aucune option ne tolère un écart.

**Limites.** Trois gestes seulement ; ni la réponse de l'API, ni `audit_log`, ni les PDF nés des gestes ne sont comparés ; pas de rejeu après l'import, dont les compteurs d'identifiants peuvent différer.

## Recette de montée : ce qui est comparé (#1506)

`HORS_TABLES` nomme les tables non comparées. Le test exige que les deux listes couvrent les tables du schéma sans doublon : une migration qui crée une table doit choisir. Le commentaire remplacé avait déjà oublié `vat_activities` et `vat_net_rates`. Quinze tables de pièces sont en outre nommées par le test. Un avoir, une facture fournisseur et chaque PDF figé ont leur scénario.

## Base partagée des tests (#310)

Après un gate complet, la base partagée ne porte plus ni facture ni écriture : le cas de l'issue est clos par les nettoyages faits depuis. Un test en échec pouvait encore laisser une facture liée ; le montage de `journal_entries::tests` l'efface et écrit leur nombre. Un avoir ou une facture fournisseur restés liés bloquent encore. Test : `le_montage_efface_une_facture_liee_laissee_par_un_autre_test`.

## Conteneur de développement (#699, #1968)

Le montage des droits porte `create_host_path: false` : un dossier disparu empêche le démarrage, au lieu d'un dossier vide. Le refus n'est pas éprouvé ; `docker compose config` ne montre pas l'option (il omet la valeur fausse). Un `up` après un changement du compose recrée le conteneur et efface toutes ses bases : ce sera le cas du prochain.

Mesure de cinq semaines sur deux serveurs aux mêmes options d'annulation (plus `--innodb-purge-threads=32`, `--max-connections=400` et un tampon de 1 ou 2 Go) : `ibdata1` sous 1,3 Go, tmpfs occupé à 82 % au plus en marche ordinaire. Le plafond reste à 8 Go. Il reste à recréer `kesh-mariadb-dev`.

## Sortie du lot (#1446)

La reprise d'une migration interrompue demande des conteneurs. L'issue reste ouverte. Le manuel garde sa consigne : ne pas reprendre le schéma à la main, revenir par la sauvegarde.

## Annonces

- Le plafond de 8 Go du serveur de développement est gardé : à 6 Go, l'occupation relevée en marche ordinaire ne tiendrait pas.
- #1446 reste ouverte et le manuel ne change pas.
- Aucune option ne déclare un écart voulu des gestes : elle s'écrira au premier cas.

## Recette à jouer avant la release

Avec les binaires construits, depuis la racine du dépôt, image 0.31.0 déjà tirée ; six migrations depuis la v0.31.0 :

```sh
flock /tmp/station-heavy.lock flock "$GATE_LOGS/.gate.lock" scripts/mem-guard.sh scripts/recette-montee.sh \
  --image gcorbaz/kesh:0.31.0 --binaire target/debug/kesh-api --static frontend/build \
  --port-api 3197 --port-base 3398 --migrations-attendues 6 \
  --diff-attendu migrations,invoices,journal_entry_lines,vat_codes,api --import
```

S'y ajoute `--apres` avec le crochet de la release.

## Relecture P1 (1 HIGH, 2 MEDIUM, 7 LOW)

- **H1** : les gestes passent avant le crochet, qui peut donc écrire dans les livres. S26d joue un tel crochet.
- **M1** : colonnes tues par leur nom, `paid_at` de F1 dans l'état relu ; S26f lit les requêtes au journal du factice, S26c' joue F1 non marquée payée.
- **M2** : factices sans sous-processus ; présence et colonnes des tables lues en une requête par empreinte ; S10 et S19 passés en partie 2. Seul retrait : S26a jouait trois tables en trois recettes, il joue les dix en une et exige leurs dix noms.
- **L1** : ce même S26a rougit si une table quitte `TABLES_GESTES`. **L2** : l'échec de `ecarts` est relevé (S27).
- **L3 à L7** : écrits au montage des tests, au compose, à `docs/testing.md` et ci-dessus.

## Passe ciblée (4 LOW)

- **C1** : avant tout effacement, le montage de `journal_entries::tests` refuse un serveur non local ou une base autre que `kesh`, `kesh_*` ou `_sqlx_test*`, jugés sur la connexion ouverte. Un tunnel vers une base réelle nommée `kesh` passerait encore. Le commentaire dit que le nombre effacé ne se voit qu'avec `--no-capture`.
- **C2** : « un `up` après un changement du compose recrée le conteneur et efface toutes ses bases », écrit aux quatre endroits où la commande se tape ; le simple `up -d` entre dans l'interdit fait aux agents.
- **C3** : S27 a un témoin, deux empreintes différentes, qui exige le code 0 et le nom de la table.
- **C4** : la documentation dit qu'un contrôle de nombre du crochet compare les empreintes, non la base.

## Essais

- Rouge : script d'origine contre le nouveau test, partie 1, 14 assertions en échec ; script amputé d'une table, des lectures d'avoir et de fournisseur et de cinq contrôles de PDF figés, 9 en échec. Test de #310 sans le correctif : `fk_invoices_journal_entry`.
- Vert, au commit `223c77100` : 70 tests de `kesh-db` (module `journal_entries`, les trois parties du test de la recette, droits de développement), 70 passés. Parties de la recette : 253, 263 et 370 s, sous le délai de 600 s.
- Relecture P1, trois parties lancées ensemble, station chargée. Réel : 287, 295 et 390 s avant ; 110, 114 et 125 s après. Processeur : 249, 288 et 390 s avant ; 87, 109 et 119 s après.
- Relecture P1, rouge : gestes après le crochet, `paid_at` tue, une table retirée des gestes, échec d'`ecarts` non relevé : S26d, S26f, S26a et S27 échouent, chacun pour sa cause.
- Relecture P1, vert : 69 tests de `kesh-db` (module `journal_entries`, les trois parties), 69 passés ; seul un commentaire du script a changé ensuite.
- Passe ciblée, vert : 66 tests de `kesh-db` (module `journal_entries`, partie 1 en 124 s), 66 passés ; `fmt` et clippy du workspace. Rouge : `ecarts` définie sous une autre forme, seul le témoin de S27 échoue.
- **La recette elle-même n'est pas jouée** : à faire avant la release, avec une image publiée. `shellcheck` n'est pas installé : seul `bash -n` a tourné.

## Notes de version

Aucune : outillage de développement et de release.

## Recette de montée jouée le 2026-12-29

- De l'image publiée 0.31.0 à l'ensemble des Epics 121 à 125 (code de `43a3d257a`), avec `--import` : code 0, six migrations. Montée, refus de l'image précédente, retour par le dump avec les mêmes écritures, import du `.keshbackup` : verts.
- Un premier passage s'arrêtait en phase 6 : le dessin des PDF diffère, montants alignés à droite (120-6b, à dessein). Rejoué avec `--rendus-changes` : cinq paires, mêmes mots, même bulletin de versement. La commande ci-dessus demande donc cette option tant que l'on part d'une version sans la 120-6b.
- Le crochet `--apres` n'a pas été joué.
