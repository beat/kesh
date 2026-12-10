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

**Type de release** : `c` — aucune migration (la colonne d'affichage est posée par l'Epic 85, C-0-12). Aucun changement d'un comportement existant de l'API : la valeur `gross`
de `priceType`, refusée par l'Epic 85 (`400 PRICE_TYPE_NOT_SERVED`) jusqu'à 88-3a2, devient acceptée ; les pièces
existantes (`vat_rounding = per_line`) et les lignes HT gardent exactement leurs montants.

**Réalignement sur l'Epic 85** (fichier `epic-85-documents-codes.md` de la branche `epic/tva-5-documents`, lu le
2026-12-10, après le kickoff de ce reste) : l'Epic 85 pose les colonnes de type de prix et la règle d'arrondi figée sur
la pièce, livre la fonction pure du pied (branche `net`) et déclare la branche `gross`, que la story 8.3 implémente
(son § *Interface avec l'Epic 88, story 8.3*). Ce fichier suit ses noms (C-0-3, C-0-5 récrits).

## Principes retenus

1. **Le type de prix décide qui supporte un changement de taux** (décision du 2026-12-06) : **sur chaque article**, un
   prix « HT » ou « TTC » ; prix HT fixe, le client paie davantage ; prix TTC fixe, le vendeur absorbe. Aucun second
   réglage « qui supporte ».
2. **La ligne garde le prix tel qu'il est saisi** (`price_type` de la ligne, `net` ou `gross`, Epic 85). Le type
   d'une ligne vient de l'article ; une ligne libre prend `gross` si la convention de l'année est « prix TVA comprise »
   (`vat_years.prices_include_vat`), sinon `net` — à l'écran ; l'API garde `net` quand `priceType` est absent (C-0-9) ; la ligne reste modifiable tant que la pièce est en brouillon
   (C-0-4).
3. **Le pied de facture** (fonction pure de l'Epic 85, 85-3) : TVA **ajoutée** au net pour les lignes HT, **extraite**
   du brut (brut × taux ÷ (100 + taux)) pour les lignes TTC ; il montre toujours le net, la TVA par taux et le brut ;
   arrondi au centime **par taux** pour une pièce neuve (`vat_rounding = per_rate`, Epic 85), **par ligne** pour une
   pièce existante (`per_line`, montants inchangés) ; puis le total à payer aux 5 centimes par le réglage existant
   (`round_to_5_centimes`, compte des différences d'arrondi). 8.3 implémente la **branche `gross`** déclarée par 85-3,
   avec sa signature telle quelle (C-0-5).
4. **La base comptable** des lignes TTC d'un taux est le brut moins la TVA extraite de ce taux, répartie sur les bases
   par (compte, code) au plus fort reste (`repartir_au_plus_fort_reste` de 85-3, C-3a-4) ; base + TVA = brut exactement ; la validation écrit les lignes codées de l'Epic 85 avec ces
   bases.
5. **Affichage et stockage sont indépendants** : la société règle l'affichage (HT ou TTC) à l'écran et sur les
   factures (plan, point 13, seconde moitié — C-0-8) ; le type par défaut des articles neufs est posé par l'Epic 85
   (`default_product_price_type`).
6. **Reporté** : plusieurs types de prix par article, listes de prix (B2B HT, B2C TTC) — hors de cet epic, issue
   ouverte au solde si elle n'existe pas.
7. **Le manuel et le guide de l'API disent ce que fait le code**, rien de plus : 88-4 relit d'un tenant le chapitre
   TVA des deux manuels et `docs/api-external.md` contre le code des Epics 81 à 87 et TVA-4b, et complète ce qui manque.
   **#1692 est déjà soldée par l'Epic 83** (story 83-6 : le manuel dit ce que le décompte ne lit pas) : 88-4 ne la
   refait pas, elle relit seulement ce qui manque encore.

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Colonnes posées par l'Epic 85** (migration `20261214000001_vat_documents.sql`, 85-2 ; recontrôlées à l'étape 0
de 88-3a1 et 88-3a2) : `products.price_type`, `invoice_lines.price_type`, `credit_note_lines.price_type` (`net`, `gross`) ;
`invoices.vat_rounding`, `credit_notes.vat_rounding` (`per_line`, `per_rate`) ; `company_invoice_settings.default_product_price_type`.
`invoices.prices_include_vat` n'est pas créée (le type est sur chaque ligne). **Colonne d'affichage** : `company_invoice_settings.price_display` (`net`, `gross`), posée par l'Epic 85 à sa
demande (C-0-12) ; aucune migration dans ce reste.

**Calcul** (88-3a1 ; consommateurs et API : 88-3a2) : la branche `gross` de la fonction pure du pied (85-3, `kesh-core`), réemployée par le total, le
PDF, la QR-facture, `{amount}` des e-mails, l'échéancier des paiements et la validation — un seul calcul du montant
dû (le test de parité entre `kesh-core` et l'expression SQL de `kesh-db`, branchée par 85-3 sur la règle d'arrondi,
reste la garde) ; levée de `400 PRICE_TYPE_NOT_SERVED`.

**Refus et avertissements** : aucun refus neuf attendu ; une ligne TTC dont le code n'a pas de taux (exonéré, hors
champ) a un brut égal au net (aucune TVA à extraire). Les fiches précisent.

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 88-3a1 — Prix TVA comprise : le calcul pur | branche `gross` du pied de 85-3 (`kesh-core`) : TVA extraite par ligne (`per_line`) ou par taux (`per_rate`), sous-groupes HT et TTC d'un taux, répartition par code au plus fort reste (`repartir_au_plus_fort_reste`, part exacte sur `brut_gross(code)`) ; vecteurs `gross` de `pied-vecteurs.json` ; mutations du calcul. Issue du découpage de 88-3a (C-0-15) | — | non | Epic 85 (85-2, 85-3) |
| 88-3a2 — Prix TVA comprise : validation, API, MCP et réglage | bases des lignes codées à la validation (répartition entre comptes, une base par ligne en `per_line`) ; miroir SQL et parité des calculs du montant dû ; `total_amount` au net ; factures client et avoirs ; à l'API, une ligne sans `priceType` reste `net` (la convention de l'année est appliquée par l'écran, C-0-9) ; levée de `PRICE_TYPE_NOT_SERVED` ; `is_no_op_change` (type de prix seul) ; serveur MCP (`typePrix`) ; réglage d'affichage HT ou TTC (lecture, écriture ; colonne posée par 85-2, C-0-12) ; inventaire des sites ; `docs/api-external.md` ; notes de version. Issue du découpage de 88-3a (C-0-15) | — | non | 88-3a1 ; Epic 85 (85-2, 85-3, 85-4a, 85-5) |
| 88-3b — Prix TVA comprise : les écrans | article : type de prix HT ou TTC (formulaire en panneau de la page, C-0-11) ; facture : type par ligne ; avoir : fiche et confirmation (pas de formulaire de lignes) ; rappel au PDF ; pied net / TVA par taux / brut, total arrondi ; réglages de la société : affichage HT ou TTC (le type par défaut des articles neufs est l'écran de l'Epic 85, 85-4b) ; écran et PDF selon l'affichage ; PDF de la facture ; manuel ; captures ; E2E | — | non | 88-3a1 (vecteurs), 88-3a2 (API) |
| 88-4 — Manuel et guide de l'API de la TVA | chapitre TVA complet du manuel utilisateur et du manuel d'administration (codes, réglages par année, saisie codée, recodage, décompte et XML, dépôt et corrections, pièces, comptabiliser et payer, documents codés, TDFN, reçu, échéancier, acomptes, gels, prix TTC) ; section TVA de `docs/api-external.md` (routes, codes d'erreur, contrats changés) ; relu contre le code, ligne citée ; #1692 non refaite ; taux en « 8,1 % » et règle d'interface du 10.12 décrits ; guide de rédaction du manuel (`docs/manual/guide-de-redaction.md`) | refs #1692 (déjà soldée par l'Epic 83) | non | Epics 81 à 87, TVA-4b |
| 88-5 — Solde | dette des stories du reste de l'epic (plafond ci-dessous) ; issue « listes de prix » ouverte si absente ; notes de version assemblées | — | non | toutes |

**Cinq stories**, solde compris (la conception en prévoyait trois pour ce reste ; 8.3 découpée serveur puis écran au
kickoff, puis la story serveur découpée en calcul pur (88-3a1) et validation, API, MCP et réglage (88-3a2) après sa
validation, C-0-15). Epic de correction et d'amélioration : sous la borne de six. La 88-4 dépend des 88-3a1, 88-3a2 et
88-3b (prix TTC au manuel et au guide) ; la 88-5 de toutes.

**Ordre de développement** : 88-3a1, 88-3a2 puis 88-3b après la reprise de l'Epic 85 dans cette branche ; 88-4 en dernier, quand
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
  validation (88-3a2 lui fournit la base des lignes TTC) ; factures fournisseur (convention de l'année, 85-5 : hors de
  ce reste, la conception place la saisie TTC des factures fournisseur dans 5.5).
- **Epic 86** (TDFN) : en TDFN, la facture affiche le taux légal et se comptabilise TVA comprise sans ligne de TVA ; le
  calcul de 88-3a1 reste celui du pied de facture (net, TVA, brut affichés), la comptabilisation est celle de l'Epic 86.
- **Epic 87** (reçu) : le calcul ne change pas ; les rôles différés sont posés par 87-1a.
- **Partie « gels » de l'Epic 88** : aucune interaction (88-3a1 et 88-3a2 ne touchent pas les gels).

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-core/src/accounting/pied.rs`, `pied-vecteurs.json` (vecteurs partagés avec le Vitest de 85-4b) | 88-3a1 | 85 (85-3, 85-4b) |
| `crates/kesh-core/src/accounting/vat.rs` (calcul du montant dû) et son miroir SQL dans `kesh-db` | 88-3a1 (calcul), 88-3a2 (miroir) | 85 ; 54 ; 70 (récurrentes) ; ventes externes par API |
| `crates/kesh-db/src/repositories/{invoices,credit_notes,products}.rs`, routes des factures, avoirs, articles | 88-3a2 | 85, 87 ; 67, 70, 72 |
| `crates/kesh-qrbill/` (PDF et QR-facture : montants), modèles d'e-mail (`{amount}`) | 88-3a2, 88-3b | 85 |
| `frontend/…/invoices/InvoiceForm.svelte`, formulaire d'avoir, articles, réglages de la société | 88-3b | 85, 87 ; 70, 72 |
| `docs/manual/fr/user-manual.tex`, `admin-manual.tex`, `docs/api-external.md` | 88-4 (et toutes) | tous ; PDF régénérés à la release seulement |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | 88-3a2, 88-3b | tous : un bloc par story |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* En tête : prix saisis TVA comprise par article ;
aucune facture HT existante ne change de montant.

## Décisions du mainteneur et du décideur TVA

- Prix HT ou TTC par article ; TVA ajoutée ou extraite au pied ; arrondi au centime, puis aux 5 centimes ; listes de
  prix reportées (2026-12-06) ; conception générique ; signaler, jamais bloquer, sauf certitude.

## Choix du kickoff (orchestrateur)

Au registre `_bmad-output/implementation-artifacts/epic-88-reste-choix-autonomes.md` : C-0-1 à C-0-15, questions Q-0-1
à Q-0-3.
