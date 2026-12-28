# Story 123-8 : sauvegarde et base de données

Status: review

Lot de huit issues, relues au code à `fb5b2a22a`. Ni migration, ni route, ni refus neuf, ni champ neuf dans une réponse de l'API, ni réglage de session SQL.

## Verdicts

| Issue | Verdict | Fichier de production |
|---|---|---|
| #911 | **corrigée en partie, l'issue reste ouverte** : la double copie d'une table est retirée ; toutes les tables restent en mémoire jusqu'à l'écriture | `kesh-db/src/backup.rs` |
| #725 | corrigée pour la sauvegarde automatique ; l'export et l'import restent sans délai | `kesh-api/src/auto_backup.rs` |
| #1291, #1380 | signalées au journal et à l'audit, un seul geste | `kesh-db/src/coherence_devises.rs`, `routes/admin.rs` |
| #669 | corrigée en partie, sans changer un réglage | `kesh-db/src/pool.rs`, `main.rs` |
| #934 | **sort du lot** : limite admise, et cas hors norme | — |
| #538 | **sort du lot** : conception | — |
| #546 | **sort du lot** : effacement de données | — |

## Gestes et tests

- **#911.** L'export lisait toute une table en mémoire, puis en gardait aussi le texte. Il lit maintenant ligne par ligne. Le contenu produit est le même, octet pour octet. Test de mesure, ignoré par défaut : `memoire_de_l_export_d_une_grosse_table` (200 000 lignes). Garde lexicale : `export_table_lit_ligne_par_ligne`. **Reste, et c'est le constat de l'issue** : le texte de toutes les tables est en mémoire jusqu'à l'écriture de l'archive. La mémoire croît donc toujours avec la base, et un conteneur trop étroit peut encore être arrêté. Remède : écrire chaque table au fil de l'instantané, ou par un fichier temporaire. L'import charge aussi l'archive entière.
- **#725.** Une écriture sans aucun progrès pendant 30 minutes est abandonnée, au plus tard après une heure : le tour est noté en échec et le verrou rendu. Une écriture lente mais qui avance n'est pas touchée ; le fichier se synchronise tous les 64 Mio, pour que la synchronisation finale reste courte. Une écriture bloquée ne peut pas être tuée : tant qu'elle vit, les tours suivants échouent sans rien écrire. Si elle finit plus tard, l'archive lisible est gardée, avec un avertissement ; seule l'illisible est supprimée. La rétention est bornée par le même délai. Si la base ne peut pas noter le succès, Kesh essaie une seconde fois ; en cas d'échec, l'archive est gardée et les anciennes sont quand même triées. Tests : `tour_fige_rend_le_verrou`, `tour_lent_n_est_pas_abandonne`, `etat_non_enregistre_garde_l_archive_et_la_retention`, `ecrivain_suivi_synchronise_au_fil_de_l_ecriture`, `travail_fige_avant_la_tache_rend_la_presence`, `enregistrement_en_deux_essais`.
  Limites :
  - Une archive dont l'état n'est pas noté compte dans la rétention comme les autres. Si l'état ne se note jamais, les reprises de chaque heure remplacent les anciennes archives, sauf la dernière complète connue. L'éviter demande une règle de rétention neuve : à décider.
  - Aux tours suivants, une archive non notée n'est plus protégée : avec une rétention de 1, une sauvegarde incomplète peut la remplacer (déjà vrai avant ce lot).
  - L'écran garde alors le statut du tour précédent, à côté d'une tentative plus récente.
  - Si chaque tour est abandonné puis finit, les archives s'ajoutent sans tri, jusqu'au contrôle d'espace libre.
  - La lecture de la base compte pour un seul pas : elle doit tenir en 30 minutes.
  - Le délai de la rétention n'a pas de test.
  - Le refus d'une archive dont une synchronisation intermédiaire a échoué n'est pas testé de bout en bout : le test unitaire prouve que l'erreur est notée, non que l'écriture la relit et refuse l'archive. De même, la pose de la présence avant la tâche ne se voit qu'à la lecture.
- **#1291, #1380.** Après une restauration, cinq contrôles cherchent les données multi-devises incohérentes : ligne en devise sur un compte en francs, ligne en francs sur un compte en devise, compte en devise sans le réglage multi-devises, compte de différences de change invalide (société, compte). Rien n'est refusé ni corrigé. Le constat va au journal du serveur et au détail d'audit `currency_inconsistencies` (`[]` : rien ; `null` : contrôle en échec). Reste : une ligne marquée « réévaluation » est crue sur sa marque ; aucune autre donnée ne dit si c'est une vraie réévaluation. Tests : `full_import_signale_les_incoherences_de_devise`, `incoherences_en_echec_rendent_null`.
- **#669.** L'issue se trompe sur le fuseau : la bibliothèque d'accès pose déjà `+00:00` à chaque connexion. Le mode strict vient bien du seul serveur. `create_pool`, que rien n'appelait et qui aurait remplacé le mode SQL, est retirée. Au démarrage, Kesh écrit un avertissement si le mode strict manque ou si `innodb_snapshot_isolation` est actif. Il ne règle rien. Tests : `les_ecarts_de_reglages_se_disent`, `les_reglages_se_lisent_et_le_fuseau_est_utc`.

## Hors du lot

- **#934.** Point 1 : aucun texte ne distingue les deux lignes ; *Importer quand même* les reprend. Point 2 : suppose un serveur sans mode strict, désormais signalé au démarrage.
- **#538.** Confirmé : `seed_demo` valide quatre transactions avant celle qui prend le verrou d'état. Recommandation : une seule transaction, le verrou `onboarding_state` en premier.
- **#546.** Confirmé : `repair_installation_in_tx` ne traite que les utilisateurs et les clés d'API. Recommandation : ne rien effacer maintenant ; une migration de données triée, avant toute migration qui touche une clé étrangère de ces tables.

## Questions à soumettre avant d'écrire

1. Export et import figés (#725) : aujourd'hui, ils attendent le verrou sans limite. Leur donner un délai demande un refus neuf sur ces deux routes. Le code existe déjà (`409 BACKUP_IN_PROGRESS`, celui de « Sauvegarder maintenant »).
2. Incohérences de devise (#1291, #1380) : les montrer à l'écran demande un champ neuf dans la réponse de la restauration.
3. Réglages de session (#669) : imposer ou non le mode strict et `innodb_snapshot_isolation=OFF`. Recommandation : non, tant que l'image de la base ne change pas de version ; sinon compléter le `sql_mode`, jamais le remplacer.

## Essais

- **Rouge, sans correctif** : 5 joués, 3 rouges, chacun pour la raison attendue. `tour_lent_n_est_pas_abandonne` et la mesure passent aussi sans correctif : le premier garde un comportement déjà juste.
- **Vert** : 276 joués, 275 verts. Le seul rouge, `une_installation_une_societe`, venait d'une phrase du manuel, reformulée ; `textes_coherents` rejoué en entier ensuite : 87 sur 87. Les commits n'ont pas été compilés un par un.
- **Remédiation de la relecture P1** : 245 joués, 244 verts. Le seul rouge, `tour_fige_rend_le_verrou`, attendait un mauvais nom de fichier ; test corrigé, puis `admin_auto_backup_e2e` rejoué en entier : 25 sur 25. Clippy vert sur tout le dépôt. Les tests ajoutés n'ont pas été vus rouges sur l'ancien code.
- **Passe ciblée, quatre LOW** : `admin_auto_backup_e2e` et `textes_coherents`, 112 joués, 112 verts. Clippy non rejoué.
- **Mémoire de l'export**, 200 000 lignes, 93 Mio de texte, au-dessus d'un repos de 8 Mio : 233 Mio avant, 102 Mio après. Même empreinte SHA-256 du contenu dans les deux états.
- **Sans rouge préalable** : les deux tests de `pool.rs`, la fonction étant neuve.
- **Non joués** : E2E, gate complet ; ils se jouent sur la fusion des lots.

## Notes de version

- L'export et la sauvegarde automatique demandent moins de mémoire sur une base qui a beaucoup de données. Le format du fichier ne change pas.
- Une sauvegarde automatique figée, par exemple sur un disque réseau qui ne répond plus, est abandonnée et notée en échec. Elle ne retient plus indéfiniment les exports et les imports. Si elle finit plus tard et qu'elle est lisible, Kesh la garde.
- Après une restauration, Kesh note au journal du serveur et au journal d'audit les données multi-devises incohérentes. Il ne refuse et ne corrige rien.
- Au démarrage, Kesh avertit dans son journal si le serveur de base de données n'est pas en mode strict.
