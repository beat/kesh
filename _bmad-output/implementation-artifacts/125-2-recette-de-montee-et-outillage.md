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
| #1968 | P3 | mesure écrite ; recréation et plafond au Project Lead | 89826c3d7 |
| #1941 | P3 | déjà corrigée | — |
| #1446 | P3 | sort du lot | — |

## Recette de montée : rappels (#1444)

Le peuplement enregistre un rappel papier sur F8. `invoice_reminders`, `company_dunning_settings` et `dunning_levels` rejoignent les tables comparées, à la montée, au retour et à l'import. Les numérotations y étaient déjà.

## Recette de montée : les gestes d'après (#1445)

Le binaire neuf valide F3, émet un avoir sur F4 et encaisse F1 en fin de phase 2 ; l'image précédente fait de même en phase 4, sur la même base restaurée. Dix tables doivent être égales, identifiants compris, hors instants, colonnes `pdf…` et ligne de F8. Aucune option ne tolère un écart.

**Limites.** Trois gestes seulement ; pas de rejeu après l'import, dont les compteurs d'identifiants peuvent différer.

## Recette de montée : ce qui est comparé (#1506)

`HORS_TABLES` nomme les tables non comparées. Le test exige que les deux listes couvrent les tables du schéma sans doublon : une migration qui crée une table doit choisir. Le commentaire remplacé avait déjà oublié `vat_activities` et `vat_net_rates`. Quinze tables de pièces sont en outre nommées par le test. Un avoir, une facture fournisseur et chaque PDF figé ont leur scénario.

## Base partagée des tests (#310)

Après un gate complet, la base partagée ne porte plus ni facture ni écriture : le cas de l'issue est clos par les nettoyages faits depuis. Un test en échec pouvait encore laisser une facture liée ; le montage de `journal_entries::tests` l'efface. Test : `le_montage_efface_une_facture_liee_laissee_par_un_autre_test`.

## Conteneur de développement (#699, #1968)

Le montage des droits porte `create_host_path: false` : un dossier disparu empêche le démarrage, au lieu d'un dossier vide. Lu par `docker compose config` ; le refus lui-même n'est pas exercé.

Mesure de cinq semaines sur deux serveurs aux mêmes options : `ibdata1` sous 1,3 Go, tmpfs occupé à 82 % au plus en marche ordinaire. Recommandation : garder 8 Go.

## Sortie du lot (#1446)

La reprise d'une migration interrompue demande des conteneurs et une décision. Recommandation : garder la consigne actuelle du manuel (ne pas reprendre le schéma à la main, revenir par la sauvegarde) et fermer l'issue.

## Essais

- Rouge : script d'origine contre le nouveau test, partie 1, 14 assertions en échec ; script amputé d'une table, des lectures d'avoir et de fournisseur et de cinq contrôles de PDF figés, 9 en échec. Test de #310 sans le correctif : `fk_invoices_journal_entry`.
- Vert, au commit `223c77100` : 70 tests de `kesh-db` (module `journal_entries`, les trois parties du test de la recette, droits de développement), 70 passés. Parties de la recette : 253, 263 et 370 s, sous le délai de 600 s.
- **La recette elle-même n'est pas jouée** : à faire avant la release, avec une image publiée. `shellcheck` n'est pas installé : seul `bash -n` a tourné.

## Notes de version

Aucune : outillage de développement et de release.
