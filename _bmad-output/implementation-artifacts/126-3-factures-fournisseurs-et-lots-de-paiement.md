# Story 126-3 : factures fournisseurs et lots de paiement (lot 6C)

Status: review

Onze issues P2 à P4, code lu à `fc7cfeab2`. Ni migration, ni route neuve. Deux ruptures d'API, #2337 et #2212, chacune dans son commit ; deux ajouts, #2319 et #1260.

## Issues

| Issue | Prio | Verdict | Commit |
|---|---|---|---|
| #2347 | P2 | corrigée | `fix(comptes bancaires)`, `docs(manuel)` |
| #2342 | P2 | corrigée, à l'écran | `fix(factures fournisseurs)` |
| #2319 | P2 | corrigée : avertir, sans translittérer | `fix(lots de paiement)` |
| #2337 | P2 | corrigée, ⚠️ rupture | `fix(factures fournisseurs)!` |
| #2336 | P2 | déjà corrigée par `75e0f2321` | aucun ici |
| #2343 | P2 | corrigée | `fix(lots de paiement)` |
| #2212 | P3 | corrigée, ⚠️ rupture | `fix(factures fournisseurs)!` |
| #1811 | P3 | corrigée : signalé, jamais refusé | `fix(import)` |
| #1260 | P4 | corrigée | `feat(réconciliation)` |
| #1258 | P4 | corrigée, sans index neuf | `perf(réconciliation)` |
| #2338 | P4 | corrigée | `fix(textes)` |

## #2347 : un compte archivé avec un lot en cours

L'archivage refuse, comme la clôture, un compte qui porte un lot ni confirmé ni annulé : `412 BANK_ACCOUNT_HAS_OPEN_PAYMENT_BATCHES`, le code de la clôture. Le compte bancaire se verrouille avant que ses lots soient comptés. Un compte archivé avant cette version, avec un lot en cours, n'est pas réparé.

**Tests.** `delete_bank_account_with_open_payment_batch_returns_412` ; `archiving_waits_for_a_batch_being_written_then_sees_it`, la course avec un lot en cours d'écriture.

## #2342 : une facture retenue par un lot annulé

Un lot annulé après le téléchargement de son fichier retient encore ses factures : la banque a pu les payer. La fiche d'une facture validée ou en brouillon le dit, avec un lien vers le lot. Le texte dépend du lot : téléchargé, état inconnu, ou débit déclaré au relevé (la fiche renvoie alors à la réconciliation). *Payer* reste offert.

L'avis se lit en haut de la fiche et au-dessus de *Payer*. Pendant la lecture des lots, la fiche dit au même endroit que le contrôle est en cours ; un échec s'y dit aussi. Si la ligne se libère, l'avis dit qu'un administrateur peut le faire sur la fiche du lot.

La fiche lit la liste des lots, puis chaque lot annulé qui a pu partir.

**Question ouverte.** Pour savoir quel lot retient une facture, l'écran lit les lots un par un ; avec beaucoup de lots annulés, cela fait autant de lectures. Deux choix :

- (a) garder cette lecture : rien ne change dans l'API ;
- (b) donner le lot dans la réponse de la facture, par un champ neuf : une seule lecture, et les clients de l'API le voient aussi.

Recommandation : (b), sans urgence.

**Tests.** Sept cas de `supplier-open-batch-page.test.ts`.

## #2319 : des signes que la banque n'admet pas

La création d'un lot rend `warnings[]` : le nom d'un fournisseur (une fois), la référence d'un virement ou le nom de la société, avec les signes en cause. Le lot est créé. L'écran les montre sous « Lot créé », et dit d'annuler le lot sans télécharger son fichier avant de corriger. Un lot déjà créé n'est pas jugé.

**Question ouverte.** L'avis disparaît quand on quitte la page de création, et la fiche du lot, d'où l'on télécharge le fichier, n'a pas ces données. Deux choix :

- (a) garder l'avis à la seule création ;
- (b) ajouter `warnings[]` à la lecture d'un lot, jugé sur les textes du moment, et l'afficher sur la fiche du lot avant le téléchargement.

Recommandation : (b).

**Tests.** `unsupported_characters_juge_le_texte_du_fichier`, `unsupported_characters_warn_without_blocking`, `un_nom_hors_de_l_alphabet_latin_avertit_sans_bloquer`, un cas de `payment-batches-page.test.ts`.

## #2337 : des refus qui nomment leur cause

⚠️ `SUPPLIER_INVOICE_LINE_NOT_POSITIVE`, `SUPPLIER_INVOICE_CONTACT_NOT_SUPPLIER` et `PROJECT_ARCHIVED` remplacent `ILLEGAL_STATE_TRANSITION`, toujours en `409`, à la saisie, à la modification, à la complétion d'un document et à la validation. `details` nomme la ligne, le contact ou le compte analytique. Une facture qui n'est pas dans le bon état garde `ILLEGAL_STATE_TRANSITION`, comme le compte analytique archivé d'une facture client ou d'une écriture.

**Question ouverte.** Une facture sans aucune ligne, que seule l'API peut envoyer, rend encore `409 ILLEGAL_STATE_TRANSITION` : la phrase de `SUPPLIER_INVOICE_LINE_NOT_POSITIVE` nomme une ligne, elle serait fausse ici. Deux choix :

- (a) laisser ;
- (b) rendre `400 VALIDATION_ERROR`, « Une facture doit contenir au moins une ligne », comme une facture client.

Recommandation : (b), une petite rupture à annoncer.

**Tests.** `each_refusal_names_its_cause`, sur la création, la modification, la complétion et la validation ; six essais du dépôt adaptés.

## #2343 : les gestes des lots selon le rôle

*Créer un lot*, *Confirmer le lot*, *Annuler le lot* et la date de règlement ne s'affichent plus à la Consultation, qui garde le téléchargement.

**Tests.** Trois rôles sur la liste, trois sur la fiche.

## #2212 : la base déclarée

⚠️ Au-delà de 1 000 000 000 000, `400 VALIDATION_ERROR`, « Ligne N : base déclarée trop élevée », avec les autres plafonds de ligne.

**Test.** `a_declared_base_above_the_cap_names_its_line`, sur les quatre chemins.

## #1811 : un QR-IBAN sans référence QR

La liste des documents à traiter le signale sous le badge, documents déjà importés compris. L'import accepte toujours le document, et la création de la facture le refuse toujours.

**Test.** Un cas de `import-page.test.ts`.

## #1260 : le lot nommé au règlement groupé

`details.paymentBatchId` accompagne `supplier_invoice_in_payment_batch`. Le second écart de l'issue, le sens de `supplierInvoiceId`, était déjà réglé.

**Tests.** `every_refusal_has_its_code_and_details` et l'essai du dépôt qui couvre un lot en cours.

## #1258 : la vue d'un règlement groupé

L'entrée d'audit se cherche par la transaction rapprochée de l'écriture, dont l'index existe, au lieu de parcourir le journal de la société. Aucune mesure sur une grande base.

**Tests.** Ceux de la vue et de l'annulation d'un groupe, inchangés.

## #2338 : quatre textes

L'exercice manquant se juge à la date de l'achat ; la remise en brouillon d'une facture annulée ne parle de la période de l'annulation que si sa date diffère (annulations d'avant la v0.21.0) ; le décompte calcule lui-même l'impôt sur les acquisitions ; le total hors du centime ne cite plus de version.

## Essais

- Rust, sans les correctifs : 4 essais rouges sur 4 joués, les quatre attendus (#2347, #2319, #2337, #2212). #1260 ne se compile pas sans son correctif : pas de rouge joué ; #1258 n'a pas d'essai neuf.
- Rust, avec, à `24a7c278d` : 716 sur 718. Les deux rouges venaient du texte de l'exercice manquant (#2338), qui prescrivait une réouverture sans en dire l'ordre ; texte repris, puis 254 sur 254 à `f6ddcef79` (`kesh-i18n`, `textes_coherents`, `i18n_cles_au_catalogue`, `supplier_invoice_draft_e2e`, `errors`).
- Écran, sans les correctifs : 4 rouges sur 13 (#2342), puis 4 sur 105 (#2319, #2343 et #1811). Avec : 1163 sur 1167, les quatre rouges étant des décomptes des gardes i18n ; relevés (`sitesTotal` 6828 → 6837), puis 453 sur 453 (gardes i18n et comptes bancaires).
- `npm run check` sans erreur, `lint-i18n-ownership` vert.
- Non joués : E2E, clippy, suite complète. PDF non régénérés. Captures à prendre à la clôture de l'epic.

## Revue P1

0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW. Corrigés : l'avis près de *Payer* (M1), le contrôle en cours (M2), les essais manquants (L1, L5, L6), l'issue par l'administrateur (L2). Laissés en question : l'avis sur la fiche du lot (L3), la facture sans ligne (L4).

Essais de la revue, seulement les fichiers touchés. Rouges : 4 sur 15 à l'écran, sans les correctifs ; la course d'archivage, avec les lots comptés avant le verrou (l'archivage passait, `200`). Verts : 246 en Rust (`bank_accounts_e2e`, `supplier_invoice_draft_e2e`, `textes_coherents`, `i18n_cles_au_catalogue`, `kesh-i18n`) ; à l'écran, 1170 sur 1171, la garde du nombre de clés relevée (645 → 647), puis 184 sur 184. L'essai du lot en deuxième page passait déjà : couverture ajoutée.

## Notes de version

- Un compte bancaire qui porte un lot de paiement ni confirmé ni annulé ne s'archive plus.
- La fiche d'une facture fournisseur nomme le lot annulé qui la retient, et prévient que la banque a pu la payer.
- À la création d'un lot, Kesh nomme les textes dont la banque peut refuser les signes (grec, cyrillique, émoji) ; l'API les rend dans `warnings[]`.
- ⚠️ Une facture fournisseur refusée pour une ligne nulle, un contact qui n'est plus fournisseur ou un compte analytique archivé rend un code propre à la cause, en `409` : `SUPPLIER_INVOICE_LINE_NOT_POSITIVE`, `SUPPLIER_INVOICE_CONTACT_NOT_SUPPLIER`, `PROJECT_ARCHIVED`. Avant : `ILLEGAL_STATE_TRANSITION`.
- ⚠️ La base déclarée d'une ligne (`declaredBaseAmount`) ne dépasse plus 1 000 000 000 000 : `400 VALIDATION_ERROR` au-delà.
- Les lots de paiement ne montrent plus à la Consultation les gestes qu'elle ne peut pas faire.
- La liste des documents à traiter signale un QR-IBAN sans référence QR.
- Le refus d'un règlement groupé à cause d'un lot de paiement nomme ce lot (`paymentBatchId`).
- Quatre messages des factures fournisseurs disent de nouveau ce que fait Kesh.
