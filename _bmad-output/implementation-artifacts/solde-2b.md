# Lot 2B de l'epic de solde : TVA et gels, côté serveur

Status: review

*Fiche du 2026-12-28, base `f173cc39c`, branche `story/solde-2b`. Treize issues P3 et P4 triées sur le code de la base. Aucune migration, aucune route, aucun champ d'API ni code d'erreur neufs. Aucune règle de TVA, aucun montant et aucune case de formulaire ne changent.*

## Issues et verdicts

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #1999 | corrigée | Concordance : une ligne d'impôt dont le code ne se lit pas dans la société est nommée « sans code » au lieu d'une erreur 500 ; la ligne posée sur le compte d'une autre société est lue si son code est de la société. | `une_ligne_au_code_d_une_autre_societe_est_sans_code`, `ligne_sur_le_compte_d_une_autre_societe` |
| #2263 | corrigée | Échéancier : un acompte saisi remplace l'acompte légal de même numéro, non tous. | `t7_un_saisi_remplace_le_legal_de_son_numero`, `t26_trop_verse_et_rectificatif` |
| #2260 | corrigée | Solde d'une facture recodée dont une part a une base nulle au prorata : le repli sans code et son avertissement, au lieu d'une erreur 500. Montants inchangés. | `solde_d_une_part_sans_base_repli_en_annee_servie`, `le_code_d_une_part_est_celui_de_son_taux` |
| #2016 | corrigée | `cancellable` et `cancelBlockedBy` annoncent `ACCOUNT_FROZEN` et le numéro du compte, dans l'ordre du refus. | `un_compte_gele_est_annonce_dans_l_ordre_du_socle`, `group_unreconciliation_announces_a_frozen_account`, `reverse_permis_annulation_depuis_la_fiche_refusee`, trois fichiers Vitest |
| #2017 | corrigée | L'aperçu de la réévaluation annonce chaque compte gelé que la passation écrirait. | `apercu_annonce_les_comptes_geles` |
| #2018 | corrigée | Postes ouverts : une écriture gelée complètement n'est ni lettrable à la main, ni proposée ; l'écran dit pourquoi. | `a_fully_frozen_entry_is_neither_letterable_nor_proposed`, `open-items-labels.test.ts` |
| #2004 | corrigée | Fichier XML : le montant refusé d'une ligne par taux nomme son ou ses chiffres. | `les_milliemes_sont_refuses_tous_reunis`, `une_base_declaree_a_quatre_decimales` |
| #2008 | corrigée | La règle des caractères XML n'est plus écrite qu'une fois (`kesh_vat::xml::xml_char`). | `xml_chars` et les tests du texte du 280, existants |
| #2003 | corrigée | La garde G34 compare les couples (code, règle) du source, non les seules règles. | `g34_une_regle_connue_sous_un_autre_code_se_voit` |
| #2005 | corrigée | Quatre commentaires nommaient encore l'ancien rapport de TVA. Le reste de l'issue était déjà fait : `parse_write_off_vat` a de nouveau un appelant (`routes/invoices.rs`). | — |
| #2001 | sort du lot | Le remède est une police incorporée (#943). | — |
| #2002 | sort du lot | Demande un champ d'API neuf, jusque dans les décomptes déposés. | — |
| #2019 | sort du lot | Ignorer un paramètre inconnu est documenté et testé ; le refuser serait un refus neuf. | — |

## Verrous

Aucun verrou n'est ajouté ni déplacé. Les lectures du gel de #2016, #2017 et #2018 sont en `Lecture::Conseil` : elles annoncent, le geste relit sous verrou et tranche. Chaque annonce passe par la fonction même du refus (`refuse_frozen`, `full_freezes_in_tx`).

## Décisions de développement

- **Dé-rapprochement groupé** : ce geste refuse lui-même tous les motifs annoncés, sans `details`. Le compte gelé fait exception : le socle le refuse avec les `details` que le guide de l'API promet.
- **Refus au clic** : le message du serveur reste affiché pour un compte gelé, parce qu'il nomme aussi la borne.
- **#2004** : le fichier cumule par taux les ventes de plusieurs chiffres ; tous sont nommés (« 303, 313 »).
- **Retour en brouillon** d'une facture : toujours refusé au clic seulement ; le manuel et le guide le disent.

## Textes

Quatre clés neuves dans les quatre langues : `settlement-cancel-blocked-account-frozen`, `reconciliation-cancel-blocked-account-frozen`, `supplier-invoices-cancel-blocked-account-frozen`, `open-items-no-checkbox-frozen`. Guide de l'API et manuel utilisateur mis à jour. Deux phrases fausses y sont corrigées : l'annulation d'un solde dans une période de TVA déposée est annoncée d'avance depuis la v0.29.0.

## Essais

Essais ciblés, sans gate complet ni E2E : ils se jouent sur la réunion des lots.

- **Rouge**, corrections retirées (huit fichiers de production) : 19 tests, **12 échecs**, un au moins par défaut de comportement corrigé (#1999, #2263, #2260, #2016, #2017, #2018, #2004). Les sept autres passent, dont les gardes G34 (#2003, à sa propre sonde).
- **Vert**, corrections en place, avant les commits : 278 tests, 277 passés, un échec : `solde_d_une_part_sans_base_repli_en_annee_servie` attendait les deux lignes de TVA dans l'ordre inverse (montants justes). Attente corrigée ; test rejoué seul : 1 passé.
- **Vitest**, fichiers touchés : 1172 tests, deux échecs, les deux compteurs de clés, recomptés (6734 → 6738 et 634 → 636) ; les deux fichiers rejoués : 15 passés.
- `npm run check` : 0 erreur. `npm run lint-i18n-ownership` : vert. `cargo fmt --all -- --check` : vert. Clippy non joué.

## Captures à prendre

- Fiche d'une facture client et d'une facture fournisseur, règlement dont un compte est gelé : l'avis à la place du bouton d'annulation.
- Détail d'un import bancaire, transaction rapprochée dont un compte est gelé : le même avis.
- Postes ouverts : une ligne sans case pour cause de gel complet.
- Réévaluation des comptes en devise : l'aperçu avec un compte gelé.
- Calendrier TVA : un acompte saisi et deux acomptes légaux.

## Notes de version

- La concordance de la TVA s'affiche même si une ligne porte un code qui n'est pas de la société : cette ligne est signalée comme sans code (#1999).
- Le calendrier de la TVA garde les acomptes légaux que vous n'avez pas encore saisis (#2263).
- Solder le reste d'une facture dont une ligne vaut moins d'un centime n'échoue plus (#2260).
- Kesh dit avant le clic qu'une annulation est empêchée par un compte gelé, et nomme ce compte (#2016).
- L'aperçu de la réévaluation des comptes en devise signale les comptes gelés (#2017).
- Dans les postes ouverts, une écriture sous gel complet n'a plus de case à cocher et n'est plus proposée au lettrage (#2018).
- Quand le fichier de TVA refuse un montant, le message nomme le chiffre du formulaire (#2004).
