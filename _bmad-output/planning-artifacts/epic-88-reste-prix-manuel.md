# Epic 88 (reste) — Prix saisis TVA comprise, manuel et guide de l'API de la TVA, solde

*Kickoff du 2026-12-10.* Reste de l'Epic 88 (TVA-8 de la conception), après sa partie « gels » (88-1a, 88-1b, 88-2 :
`planning-artifacts/epic-88-gels.md`, livrée et partie dans la release des Epics 81 à 83). Branche `epic/tva-8-reste`,
partie de la tête de `epic/tva-4-depots` (`75f6a73c5`). **L'Epic 88 est la dernière exception à « un epic = une
release »** (comme l'Epic 36) : ses gels sont sortis avec les Epics 81 à 83, ce reste sort après les epics dont il
dépend. Le registre de la partie « gels » (`epic-88-choix-autonomes.md`) n'est pas touché : ce reste a le sien
(`epic-88-reste-choix-autonomes.md`), pour qu'aucune fusion avec la branche de release ne mêle les deux.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0, § 1.6, § 2.1
(`vat_years.prices_include_vat`, convention de saisie), § 9, § 12 section *TVA-8* (lignes 8.3, 8.4, 8.5) — ; le plan
des factures (`plan-factures-tva.md`, **points 12 à 15** : prix HT ou TTC par article, affichage, pied de facture,
arrondi, listes de prix reportées) ; `droit-tva.md` § 1.2 (« prix TTC ou HT » n'est pas un réglage légal : la facture
montre net, TVA par taux et brut, art. 26 LTVA). Les fiches recopient ce qu'elles en retiennent : elles font foi pour le
développement.

**Type de release** : `c` si les colonnes de prix sont posées par l'Epic 85 comme convenu (aucune migration ici), sans
changement d'un comportement existant de l'API : les factures et avoirs aux prix HT gardent exactement leurs montants ;
seules les lignes saisies TVA comprise (neuves) suivent le calcul de la TVA extraite. ⚠️ Si l'Epic 85 ne pose pas les
colonnes attendues, 88-3a porte une migration (DDL seul, non breaking) et la release devient `b` (C-0-3).

## Principes retenus

1. **Le type de prix décide qui supporte un changement de taux** (décision du 2026-12-06) : **sur chaque article**, un
   prix « HT » ou « TTC » ; prix HT fixe, le client paie davantage ; prix TTC fixe, le vendeur absorbe. Aucun second
   réglage « qui supporte ».
2. **La ligne garde le prix tel qu'il est saisi.** Le type d'une ligne vient de l'article ; une ligne libre (sans
   article) prend le défaut du document, recopié à sa création depuis la convention de l'année
   (`vat_years.prices_include_vat`) ; la ligne reste modifiable tant que la pièce est en brouillon (C-0-4).
3. **Le pied de facture** : TVA **ajoutée** au net pour une ligne HT, **extraite** du brut (brut × taux ÷ (100 + taux),
   `vat_from_gross` existant) pour une ligne TTC ; il montre toujours le net, la TVA par taux et le brut ; arrondi au
   centime, puis le total à payer aux 5 centimes par le réglage existant (`round_to_5_centimes`, Story 25-4-c4-a,
   compte des différences d'arrondi existant). La règle d'arrondi exacte est C-0-5 (Q-0-1).
4. **La base comptable** d'une ligne TTC est son brut moins la TVA extraite (la base absorbe l'arrondi : base + TVA =
   brut exactement, comme `vat_from_gross` le documente) ; la validation écrit des lignes codées (Epic 85) avec cette
   base.
5. **Affichage et stockage sont indépendants** : la société règle l'affichage (HT ou TTC) à l'écran et sur les
   factures, et le type par défaut des articles neufs (plan, point 13).
6. **Reporté** : plusieurs types de prix par article, listes de prix (B2B HT, B2C TTC) — hors de cet epic, issue
   ouverte au solde si elle n'existe pas.
7. **Le manuel et le guide de l'API disent ce que fait le code**, rien de plus : 88-4 relit d'un tenant le chapitre
   TVA des deux manuels et `docs/api-external.md` contre le code des Epics 81 à 87 et TVA-4b, et complète ce qui manque.
   **#1692 est déjà soldée par l'Epic 83** (story 83-6 : le manuel dit ce que le décompte ne lit pas) : 88-4 ne la
   refait pas, elle relit seulement ce qui manque encore.

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Colonnes attendues de l'Epic 85** (déclarées au kickoff, recontrôlées à l'étape 0 de 88-3a ; C-0-3) :
`products.prices_include_vat` (type de prix de l'article : vrai = TTC), `invoice_lines.prices_include_vat` et
`credit_note_lines.prices_include_vat` (type de la ligne, figé à la saisie), `invoices.prices_include_vat` (défaut du
document, conception § 1.6), et, dans les réglages de la société, le type par défaut des articles neufs et le mode
d'affichage (plan, point 13). Si l'Epic 85 les nomme autrement, 88-3a suit ses noms et l'écrit.

**Calcul** (88-3a) : un module pur de `kesh-core` (près de `crates/kesh-core/src/accounting/vat.rs` :
`line_vat_amount`, `vat_from_gross`, `invoice_total_ttc_rounded`), réemployé par le calcul du total, le PDF, la
QR-facture, `{amount}` des e-mails, l'échéancier des paiements et la validation — un seul calcul du montant dû (le
test de parité existant entre `kesh-core` et l'expression SQL de `kesh-db` reste la garde).

**Refus et avertissements** : aucun refus neuf attendu ; une ligne TTC dont le code n'a pas de taux (exonéré, hors
champ) a un brut égal au net (aucune TVA à extraire). Les fiches précisent.

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 88-3a — Prix TVA comprise : le calcul et la validation, côté serveur | type de la ligne (article, sinon défaut du document) ; TVA extraite des lignes TTC, ajoutée aux lignes HT ; pied par taux ; arrondi (C-0-5) ; total arrondi aux 5 centimes ; base des lignes codées à la validation ; factures client et avoirs ; API (champs de type de prix lus et écrits), `docs/api-external.md` ; parité des calculs du montant dû | — | non (colonnes de l'Epic 85 ; sinon C-0-3) | Epic 85 (85-2, 85-3) |
| 88-3b — Prix TVA comprise : les écrans | article : type de prix HT ou TTC ; facture et avoir : type par ligne, pied net / TVA par taux / brut, total arrondi ; réglages de la société : type par défaut des articles neufs et affichage HT ou TTC (s'ils ne sont pas déjà livrés par l'Epic 85) ; PDF de la facture ; manuel ; captures ; E2E | — | non | 88-3a |
| 88-4 — Manuel et guide de l'API de la TVA | chapitre TVA complet du manuel utilisateur et du manuel d'administration (codes, réglages par année, saisie codée, recodage, décompte et XML, dépôt et corrections, pièces, comptabiliser et payer, documents codés, TDFN, reçu, échéancier, acomptes, gels, prix TTC) ; section TVA de `docs/api-external.md` (routes, codes d'erreur, contrats changés) ; relu contre le code, ligne citée ; #1692 non refaite | refs #1692 (déjà soldée par l'Epic 83) | non | Epics 81 à 87, TVA-4b |
| 88-5 — Solde | dette des stories du reste de l'epic (plafond ci-dessous) ; issue « listes de prix » ouverte si absente ; notes de version assemblées | — | non | toutes |

**Quatre stories**, solde compris (la conception en prévoyait trois pour ce reste ; 8.3 découpée serveur puis écran au
kickoff). Epic de correction et d'amélioration : sous la borne de six.

**Ordre de développement** : 88-3a et 88-3b après la reprise de l'Epic 85 dans cette branche ; 88-4 en dernier, quand
les Epics 85, 86, 87 et TVA-4b sont fusionnés dans la branche de release qui les porte (sa fiche est une liste de
contrôle par epic, prête dès maintenant) ; 88-5.

## Story de solde — plafond

**Plafond : 3 issues** (celui que le kickoff de la partie « gels » a fixé pour la 8.5). Les LOW de revue dans le
périmètre se corrigent dans la story ; le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff (pas d'accès à GitHub pour ce travail) ; demandée au mainteneur. Si elle arrive, 88-5 en
prend une parmi les P3 et P4 des factures, des articles ou du manuel de la TVA.

## Interfaces avec les autres epics

- **Epic 85** : colonnes de type de prix et réglages de la société (ci-dessus) ; génération des lignes codées à la
  validation (88-3a lui fournit la base des lignes TTC) ; factures fournisseur (convention de l'année, 85-5 : hors de
  ce reste, la conception place la saisie TTC des factures fournisseur dans 5.5).
- **Epic 86** (TDFN) : en TDFN, la facture affiche le taux légal et se comptabilise TVA comprise sans ligne de TVA ; le
  calcul de 88-3a reste celui du pied de facture (net, TVA, brut affichés), la comptabilisation est celle de l'Epic 86.
- **Epic 87** (reçu) : le calcul ne change pas ; les rôles différés sont posés par 87-1a.
- **Partie « gels » de l'Epic 88** : aucune interaction (88-3a ne touche pas les gels).

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-core/src/accounting/vat.rs` (calcul du montant dû) et son miroir SQL dans `kesh-db` | 88-3a | 85 ; 54 ; 70 (récurrentes) ; ventes externes par API |
| `crates/kesh-db/src/repositories/{invoices,credit_notes,products}.rs`, routes des factures, avoirs, articles | 88-3a | 85, 87 ; 67, 70, 72 |
| `crates/kesh-qrbill/` (PDF et QR-facture : montants), modèles d'e-mail (`{amount}`) | 88-3a, 88-3b | 85 |
| `frontend/…/invoices/InvoiceForm.svelte`, formulaire d'avoir, articles, réglages de la société | 88-3b | 85, 87 ; 70, 72 |
| `docs/manual/fr/user-manual.tex`, `admin-manual.tex`, `docs/api-external.md` | 88-4 (et toutes) | tous ; PDF régénérés à la release seulement |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | 88-3a, 88-3b | tous : un bloc par story |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* En tête : prix saisis TVA comprise par article ;
aucune facture HT existante ne change de montant.

## Décisions du mainteneur et du décideur TVA

- Prix HT ou TTC par article ; TVA ajoutée ou extraite au pied ; arrondi au centime, puis aux 5 centimes ; listes de
  prix reportées (2026-12-06) ; conception générique ; signaler, jamais bloquer, sauf certitude.

## Choix du kickoff (orchestrateur)

Au registre `_bmad-output/implementation-artifacts/epic-88-reste-choix-autonomes.md` : C-0-1 à C-0-7, questions Q-0-1
à Q-0-3.
