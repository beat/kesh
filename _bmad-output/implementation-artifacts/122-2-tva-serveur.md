# Story 122-2 : TVA et gels, serveur (lot 2B)

Status: review

*Fiche du 2026-12-28, base `f173cc39c`, branche `story/solde-2b`. Treize issues P3 et P4 triées sur le code de la base. Aucune migration, aucune route, aucun champ d'API ni code d'erreur neufs ; deux refus neufs (#2019, #2260), décidés par le mainteneur, sauf deux extensions à confirmer par le Project Lead (« Décisions du mainteneur »). Aucune règle de TVA, aucun montant et aucune case de formulaire ne changent.*

## Issues et verdicts

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #1999 | corrigée | Concordance : une ligne d'impôt dont le code ne se lit pas dans la société est nommée « sans code » au lieu d'une erreur 500 ; la ligne posée sur le compte d'une autre société est lue si son code est de la société. | `une_ligne_au_code_d_une_autre_societe_est_sans_code`, `ligne_sur_le_compte_d_une_autre_societe` |
| #2263 | corrigée | Échéancier : un acompte saisi remplace l'acompte légal de même numéro, non tous ; le lien « Saisir les acomptes » reste tant qu'il en manque un. | un test de `VatCalendarScreen.test.ts`, `t7_un_saisi_remplace_le_legal_de_son_numero`, `t26_trop_verse_et_rectificatif` |
| #2260 | corrigée | Le solde codé d'une facture client dont une part garde une TVA sur une base arrondie à 0.00 est refusé sans rien écrire, au lieu d'une erreur 500 (vente recodée) ou d'un `SALE_VAT_NOT_FOUND` trompeur (facture codée). | neuf tests de `vat_write_off_e2e.rs` : trois `solde_d_une_part_sans_base_refuse…`, `solde_sans_aucune_base_refuse_en_annee_servie`, `solde_sans_base_d_une_vente_non_codee_inchange`, `solde_d_une_part_sans_base_apres_un_exercice_clos`, `solde_d_une_part_sans_base_les_deux_autres_issues`, deux `solde_code_d_une_…` ; et `le_code_d_une_part_est_celui_de_son_taux` |
| #2016 | corrigée | `cancellable` et `cancelBlockedBy` annoncent `ACCOUNT_FROZEN` et le numéro du compte, dans l'ordre du refus. | `un_compte_gele_est_annonce_dans_l_ordre_du_socle`, `group_unreconciliation_announces_a_frozen_account`, `reverse_permis_annulation_depuis_la_fiche_refusee`, trois fichiers Vitest |
| #2017 | corrigée | L'aperçu de la réévaluation annonce chaque compte gelé que la passation écrirait. | `apercu_annonce_les_comptes_geles` |
| #2018 | corrigée | Postes ouverts : une écriture gelée complètement n'est ni lettrable à la main, ni proposée ; l'écran dit pourquoi. | `a_fully_frozen_entry_is_neither_letterable_nor_proposed`, `open-items-labels.test.ts` |
| #2004 | corrigée | Fichier XML : le montant refusé d'une ligne par taux nomme son ou ses chiffres. | `les_milliemes_sont_refuses_tous_reunis`, `une_base_declaree_a_quatre_decimales` |
| #2008 | corrigée | La règle des caractères XML n'est plus écrite qu'une fois (`kesh_vat::xml::xml_char`). | `xml_chars` et les tests du texte du 280, existants |
| #2003 | corrigée | La garde G34 compare les couples (code, règle) du source, non les seules règles. | `g34_une_regle_connue_sous_un_autre_code_se_voit` |
| #2005 | corrigée | Quatre commentaires nommaient encore l'ancien rapport de TVA. Le reste de l'issue était déjà fait : `parse_write_off_vat` a de nouveau un appelant (`routes/invoices.rs`). | — |
| #2001 | sort du lot | Attend la police incorporée (#943), décision du mainteneur. | — |
| #2002 | sort du lot | Demande un champ d'API neuf, jusque dans les décomptes déposés ; elle se ferme sans geste, décision du mainteneur. | — |
| #2019 | corrigée | Les soixante-cinq routes de TVA, lectures et écritures, refusent un paramètre inconnu et le nomment. | `les_routes_de_tva_refusent_un_parametre_inconnu`, `un_parametre_inconnu_ne_passe_pas_avant_les_droits`, `sans_requete_refuse_et_nomme_le_premier_parametre`, `t25_parametres_comme_vat_returns`, `list_vat_rates_query_param_companyid_refused` |

## Décisions du mainteneur (2026-12-28)

- **#2263 accordée telle qu'écrite.** Le critère AC-15 de la fiche 87-5a est annoté.
- **#2019 accordée.** Refus en `400 VALIDATION_ERROR`, message « paramètre « x » inconnu ». Accordée pour les routes de TVA en `/vat-…`. `GET /accounts/vat-defaults/proposals`, `POST /accounts/vat-defaults` et `POST /journal-entries/vat-assistant` : étendu au développement, à confirmer par le Project Lead.
- **#2260** : un refus net remplace le repli sans code du commit `8f6ed7357`. Condition : base arrondie de la part à 0.00 et TVA arrondie non nulle. Une base de 0.01 sous une TVA de 0.02 garde son code. Le cas où toutes les bases tombent à zéro : étendu au développement, à confirmer par le Project Lead.

## #2019 : les routes

« Toute route de TVA » : les soixante-cinq routes en `/vat-…` ou d'un module `routes::vat*`, relues dans `lib.rs`.

- Vingt lisent une requête : elle est typée, ou lue en paires ; un paramètre de plus est refusé.
- Quarante-cinq n'en lisent aucune : l'extracteur commun `SansRequete` (`extractors.rs`) refuse le premier paramètre reçu, avant le corps et avant toute écriture. Parmi elles, trois sont hors des fichiers `vat*.rs` : `GET /accounts/vat-defaults/proposals`, `POST /accounts/vat-defaults`, `POST /journal-entries/vat-assistant`.

Le test lit les routes dans `lib.rs` et les appelle toutes : une route neuve qui oublie la règle rougit.

Restent hors de la règle les gestes comptables qui portent de la TVA sans être une route de TVA (écritures, factures, attributs de ligne).

Appels existants relus : l'écran, les E2E, les scripts et le guide n'envoient que des paramètres lus ; aucun outil MCP n'appelle ces routes. Un seul test envoyait un paramètre non lu, avec celui de l'échéancier : `companyId` sur `vat-rates`, retourné.

L'export du formulaire rendait un `400` en texte pour `format` répété ; il est maintenant en JSON.

## Revue du 2026-12-28 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW

| Constat | Geste |
|---|---|
| L1, avertissement faux pour une vente recodée (#2260) | Le texte dit aussi le cas où les codes de la vente ne peuvent pas être repris. Quatre langues, manuel, guide. |
| L2, #2260 sur une facture codée | Corrigé avec #2260 : le même refus. |
| L3, lien perdu sur une liste mêlée (#2263) | Corrigé, test de la liste mêlée. |
| L4, gel levé pendant l'annulation d'une facture fournisseur (#2016) | Le lot de paiement est relu après le socle. L'ordre des refus ne change pas. Test `a_lifted_freeze_never_hides_the_payment_batch`. Couvre aussi le verrou de période et le décompte déposé. |
| L5, ordre de `blockers[]` (#2017) | Gel complet, verrou de période, gel des montants : l'ordre du refus. |
| L6, guide sans `ACCOUNT_FROZEN` (#2017) | Ajouté. |
| L7, dé-rapprochement groupé fournisseur (#2016) | Test `supplier_group_unreconciliation_announces_a_frozen_account`. |

## #2260 : le refus

- **Où** : là où le solde s'écrirait codé (`solde_tva::refuser_une_part_sans_base`), pour une vente recodée et pour une facture codée, même quand toutes les bases s'arrondissent à zéro. Un solde qui passait, avec ou sans code, passe de même : une vente non codée au même arrondi s'écrit toujours sans code.
- **Code** : `400 INVALID_INPUT`, celui des autres refus de valeur du solde (rien à solder, reste d'arrondi trop grand). Le message nomme la facture et le taux ; aucun champ neuf.
- **Ensuite** : l'encaissement du reste passe. L'avoir est refusé tant qu'un règlement existe (`409 CREDIT_NOTE_INVOICE_SETTLED`), et le cas suppose toujours un règlement partiel, car la base d'un solde entier ne tombe pas à zéro quand sa TVA ne l'est pas. Il faut donc d'abord annuler les règlements ; l'avoir passe alors. Le message le dit.
- **Cas limite** : le règlement partiel est dans un exercice clos. Il ne s'annule plus (`FISCAL_YEAR_CLOSED`), l'avoir reste donc refusé. Il reste l'encaissement, ou la réouverture de l'exercice, l'annulation du règlement puis l'avoir. Test `solde_d_une_part_sans_base_apres_un_exercice_clos`, qui joue les deux.
- **Divergence connue, année au taux net** (TDFN, contre-prestations convenues) : le solde s'y écrit sans code, mais les deux chemins ne jugent pas pareil une vente à TVA séparée.
  - Facture codée, une part sans base parmi d'autres : `400`. Avant, c'était déjà un refus (`409 SALE_VAT_NOT_FOUND`) : le gel se juge sur la version codée du solde, qui ne peut pas s'écrire.
  - Toutes les bases à zéro : `200`, sans code ni avertissement, comme avant.
  - Vente seulement recodée : `200`, sans code, comme avant.

  Déduit du code, sans test. Le code ne change pas.

### À dire au mainteneur

1. « Il existe un cas où l'avoir n'est pas possible : si le règlement partiel est dans un exercice clos, il ne s'annule plus, et l'avoir reste refusé tant qu'il existe. Il reste alors à encaisser le solde, ou à rouvrir l'exercice, annuler le règlement et faire l'avoir. Cet avoir annule toute la facture : l'argent déjà reçu doit ensuite être enregistré à nouveau. »
2. Même hors exercice clos, l'avoir ne convient donc pas à une vraie perte : il annule toute la vente. Deux autres issues existent, que le message ne dit pas :
   - **Retirer les codes TVA de l'écriture de vente**, puis solder. Le solde s'écrit alors sans code. Ce n'est pas possible si l'exercice de la vente, ou un exercice suivant, est clos, si la période est verrouillée, si la TVA de la période est déposée, ou si un compte de l'écriture est sous gel complet. La vente et le solde n'ont alors plus de code : le décompte de TVA ne les compte pas tant qu'ils ne sont pas codés à nouveau.
   - **Solder en reste d'arrondi**, si le reste est de moins de 5 centimes. La TVA n'est pas corrigée.

   Test `solde_d_une_part_sans_base_les_deux_autres_issues`, qui joue les deux.
3. Le message ne change pas. À lui de dire s'il doit nommer ces deux issues.

## Passe ciblée du 2026-12-28 : 2 MEDIUM, 5 LOW

| Constat | Geste |
|---|---|
| M1, toutes les bases à zéro : solde écrit sans code ni avertissement (#2260) | Refusé aussi, pour une facture codée ou une vente recodée, en année servie. Une vente non codée et une année non servie ne changent pas. |
| M2, routes sans requête (#2019) | Étendu à toutes les routes de TVA. |
| L1, l'issue conseillée peut manquer | Cas limite écrit ci-dessus et tenu par un test ; la règle ne change pas. |
| L2, issues jouées sur la seule vente recodée | Encaissement et avoir joués aussi sur la facture codée. |
| L3, conseil de `origin_not_coded` | « Codez ou vérifiez ensemble la vente et sa diminution. » Quatre langues. |
| L4, en-tête de `solde_tva.rs` | Dit le refus. |
| L5, phrase au-dessus de la liste mêlée (#2263) | « Acomptes non saisis : seule leur échéance légale est connue… » Quatre langues. |

## Seconde passe ciblée du 2026-12-28 : 0 au-dessus de LOW, 6 LOW

| Constat | Geste |
|---|---|
| L1, année au taux net : deux jugements (#2260) | Écrit ci-dessus ; le code ne change pas. |
| L2, l'avoir ne convient pas à une vraie perte (#2260) | « À dire au mainteneur », ci-dessus ; les deux autres issues sont jouées par un test. |
| L3, ordre des droits et formes de requête sans test (#2019) | Anonyme `401`, Consultation `403`, Administrateur `400` ; test unitaire de `SansRequete`. |
| L4, guide : où existe l'essai à blanc (#2019) | Les deux chemins sont nommés. |
| L5, exercice clos : issues non jouées (#2260) | Encaissement, puis réouverture, annulation et avoir joués. |
| L6, tableau et notes de version | Tests nommés ; les trois routes hors `/vat-…` nommées. |

Aucune ligne de production ne change.

## Verrous

Aucun verrou n'est ajouté ni déplacé (la relecture du lot de paiement, L4, est sans verrou : la facture, verrouillée d'abord, n'entre dans aucun lot entre-temps). Les lectures du gel de #2016, #2017 et #2018 sont en `Lecture::Conseil` : elles annoncent, le geste relit sous verrou et tranche. Chaque annonce passe par la fonction même du refus (`refuse_frozen`, `full_freezes_in_tx`).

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

### Après la revue

- **Rouge**, L4 et L5 retirés (`run/revue-p1-rouge.log`) : 3 tests, 2 échecs attendus ; le troisième (L7) garde un comportement déjà juste.
- **Vert** (`run/revue-p1-vert.log`) : 159 tests, 159 passés, avant #2019.
- **#2260, rouge**, refus retiré (`run/2260-rouge.log`) : 5 tests, 3 échecs attendus : `500` deux fois (vente recodée), `409 SALE_VAT_NOT_FOUND` (facture codée). Les deux autres gardent des soldes qui passaient déjà.
- **#2019 et #2260, vert** (`run/2019-2260-vert.log`) : 204 tests, 204 passés. Pas d'essai rouge à part pour #2019 : avant le correctif, les deux tests retournés attendaient `200` à la même requête.
- **Vitest** : rouge du lien (#2263) : 1 échec attendu sur 23 ; vert : 126 tests, 126 passés (calendrier, avertissements, compteurs de clés). `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert. Clippy, E2E et gate complet non joués.

### Après la passe ciblée

- **Rouge**, M1 et M2 retirés (`run/passe-rouge.log`) : 8 tests, 2 échecs attendus. M1 : le solde passait en `200`. M2 : le test tombait d'abord sur son propre comptage ; corrigé et rejoué seul (`run/passe-rouge-2019.log`), il échoue sur `POST /vat-rates?zzz=1`.
- **Vert** (`run/passe-vert.log`) : 180 tests, 179 passés ; l'échec est ce comptage. Rejoué après correction, avec tout le binaire `vat_calendar_e2e` (`run/passe-vert-2019.log`) : 13 sur 13. Entre les deux, seule la visibilité de `SansRequete` a changé (45 avertissements du compilateur en moins)
- **Vitest** (`run/passe-vitest.log`) : 129 tests, 129 passés. `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert. Clippy, E2E et gate complet non joués.

### Après la seconde passe ciblée

- **Vert** (`run/passe2-vert.log`) : 4 tests, 4 passés, ceux de L2, L3 et L5. Le reste des binaires, Clippy, E2E et gate complet non joués.

## Captures à prendre

- Fiche d'une facture client et d'une facture fournisseur, règlement dont un compte est gelé : l'avis à la place du bouton d'annulation.
- Détail d'un import bancaire, transaction rapprochée dont un compte est gelé : le même avis.
- Postes ouverts : une ligne sans case pour cause de gel complet.
- Réévaluation des comptes en devise : l'aperçu avec un compte gelé.
- Calendrier TVA : un acompte saisi et deux acomptes légaux, avec le lien « Saisir les acomptes ».

## Notes de version

⚠️ **Changement de l'API**

- Toutes les routes de TVA, lectures et écritures, refusent un paramètre de requête inconnu (`400 VALIDATION_ERROR`, qui le nomme) au lieu de l'ignorer : les routes en `/vat-…`, et `GET /accounts/vat-defaults/proposals`, `POST /accounts/vat-defaults`, `POST /journal-entries/vat-assistant`. Un `?dryRun=true` sur une route qui n'a pas d'essai à blanc n'enregistre plus rien (#2019).
- `GET /vat-calendar` : sous `instalments.source = "recorded"`, `items` garde les acomptes légaux non saisis, avec `amount` et `instalmentId` à `null`. La liste est donc mêlée (#2263).
- `POST /invoices/{id}/write-off` refuse (`400 INVALID_INPUT`) l'escompte ou la perte codé dont la base d'une part s'arrondit à zéro alors que sa TVA ne l'est pas, au lieu d'une erreur 500 ou d'un `409 SALE_VAT_NOT_FOUND`. Il y faut une ligne de moins d'un centime, à un taux propre à la société (#2260).

**Corrections**

- La concordance de la TVA s'affiche même si une ligne porte un code qui n'est pas de la société : cette ligne est signalée comme sans code (#1999).
- Le calendrier de la TVA garde les acomptes légaux que vous n'avez pas encore saisis (#2263).
- Kesh dit avant le clic qu'une annulation est empêchée par un compte gelé, et nomme ce compte (#2016).
- L'aperçu de la réévaluation des comptes en devise signale les comptes gelés (#2017).
- Dans les postes ouverts, une écriture sous gel complet n'a plus de case à cocher et n'est plus proposée au lettrage (#2018).
- Quand le fichier de TVA refuse un montant, le message nomme le chiffre du formulaire (#2004).
