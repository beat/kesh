# Epic 85 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous suivent la conception de la TVA opposable et les décisions du décideur TVA ; les questions
produit sont tranchées comme le dirait la conception, et le développement suit la décision écrite en attendant une
réponse éventuelle.

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-5-documents` partie de la tête de `epic/tva-4-depots`
  (`75f6a73c5`), Epic 84 en cours ; fiches seulement. La branche reprend la tête de `epic/tva-4-depots` (ou de la
  branche de release qui la contiendra) avant le premier développement, pour s'appuyer sur le gel des décomptes
  déposés (84-2) et la migration `20261211000001`. Motif : une seule charge lourde sur la station.
- **C-0-2** (kickoff) — **Une seule migration** pour tout l'epic (85-2), au lieu de trois (conception § 9.1 : 5.2, 5.3,
  5.5). Motif : principe 7 (toutes les valeurs déclarées dès la première migration) ; un squash, un `sha384`, une ligne
  d'audit ; précédent C-0-2 de l'Epic 84. Réversible avant la fusion de 85-2 seulement (P8).
- **C-0-3** (kickoff) — **Dix stories**, solde compris (85-1, 85-2, 85-3, 85-4a, 85-4b, 85-5, 85-6, 85-7a, 85-7b,
  85-8) : 5.1 → 85-1 ; schéma commun → 85-2 ; pied de document → 85-3 (calcul) et 85-6 (impression) ; 5.2 → 85-4a et
  85-4b ; 5.3 et 5.4 → 85-5 (diminutions codées : avoirs et soldes, mêmes règles d'héritage, mêmes dépôts) ; 5.5 →
  85-7a et 85-7b ; 5.6 → 85-8. Les points 1 à 5, 8 à 10 et 12 à 14 du plan des factures sont répartis dans ces
  stories ; 6, 7, 11 et 15 restent dehors.
- **C-0-4** (kickoff) — **Années non servies** : une facture, un avoir ou un solde daté d'une année en TDFN, en taux
  forfaitaire ou en contre-prestations reçues garde l'écriture actuelle (lignes sans code), avec l'avertissement
  `VAT_DOCUMENT_NOT_CODED` ; une date non assujettie aussi, sans avertissement (aucun code n'y est requis, les codes
  imposables y sont refusés). Motif : la conception confie ces cas aux stories 6.2 (Epic 86) et 7.1 (Epic 87) ; les
  refuser bloquerait des utilisateurs ; les coder en méthode effective écrirait des lignes de TVA que le contrôle de
  l'Epic 81 refuse en TDFN, et compterait la TVA à la date de la facture en reçu. Le formulaire et la concordance
  montrent ce qui reste à coder. Réversible : les Epics 86 et 87 remplacent la branche.
- **C-0-5** (kickoff) — `invoices.prices_include_vat` (conception § 1.6) **n'est pas créée** : la décision du
  2026-12-06 porte le type HT ou TTC sur l'article et sur chaque ligne (`price_type`), et la ligne garde le type
  saisi. `vat_years.prices_include_vat` garde son rôle de convention de saisie de l'année pour l'assistant de
  l'Epic 82 et devient le défaut de `supplier_invoices.prices_include_vat` (une facture fournisseur n'a pas
  d'article). Le type par défaut des articles neufs est un réglage de la société
  (`company_invoice_settings.default_product_price_type`, plan point 13).
- **C-0-6** (kickoff) — **Arrondi par taux, figé sur la pièce** : `invoices.vat_rounding` et `credit_notes.vat_rounding`
  (`per_line`, `per_rate`). Les pièces existantes restent `per_line` (DC7, arrondi par ligne) : leurs totaux sont
  dérivés des lignes à chaque lecture (`INVOICE_TTC_DERIVED_SQL`), et changer la règle pour elles changerait en silence
  le montant de factures émises, leur reste dû et leur QR. Les pièces créées après l'epic prennent `per_rate` (décision
  du 2026-12-06 : centime par taux, puis 5 centimes). Un avoir reprend la règle de sa facture (une contre-passation
  annule exactement).
- **C-0-7** (kickoff) — **Le type `gross` est déclaré, non servi** : il entre dans les contraintes de la migration
  (aucune migration en 8.3), mais l'article et la ligne le refusent (`400 PRICE_TYPE_NOT_SERVED`) et l'écran ne montre
  pas le sélecteur tant que la story 8.3 de l'Epic 88 n'est pas livrée. Motif : l'extraction de la TVA d'un prix TTC et
  sa répartition sur les bases, avec leur arrondi, sont à la story 8.3 (« ne pas dupliquer ») ; accepter `gross` sans
  ce calcul écrirait des montants faux. Précédent : `VAT_XML_SUBMISSION_TYPE_NOT_SERVED` (Epic 83, levé par l'Epic 84).
  Interface au fichier d'epic.
- **C-0-8** (kickoff) — **`VAT_CODE_REQUIRED` à la validation, non au brouillon** : un brouillon accepte une ligne sans
  code et reçoit le code proposé (saisi → article → compte, avec l'équivalence de méthode) ; la validation d'un document
  daté d'une année assujettie en méthode effective refuse toute ligne chiffrée encore sans code (une telle ligne ne
  compterait pas au décompte : certitude). Un taux à 0 % sans code est le cas ambigu de la conception (#394), traité de
  même. Motif : signaler au brouillon, ne refuser que ce qui fausserait le décompte.
- **C-0-9** (kickoff) — **Langue des mentions** : la décision « le PDF est dans la langue de la comptabilité » vise les
  PDF que Kesh établit pour la TVA (décompte, Epic 83, Q-2-1). La facture et l'avoir gardent leur langue de document
  (`pdf_language`, comportement existant) et leurs mentions de TVA s'écrivent dans cette langue : une facture mêlant deux
  langues serait illisible pour son destinataire, et la mention est un élément de la facture (art. 26 LTVA). À
  signaler au décideur dans le rapport de l'epic ; réversible par une fiche (85-6).
- **C-0-10** (kickoff) — **#391 n'est pas fermée par l'epic** : le mainteneur l'a fermée par l'Epic 83 (2026-12-06) ;
  85-5 la cite (`refs #391`). **#1198** (correction de TVA d'un escompte ou d'une perte sur le compte de la vente),
  sortie de la 53-2 avec #525, est fermée par 85-1.
- **C-0-11** (kickoff) — **Numéro TVA du contact** : colonne neuve `contacts.vat_number` (numéro d'un autre pays, ou
  numéro TVA suisse écrit en entier), à côté de `ide_number` (IDE suisse, existant). Contrôle de forme seulement pour
  un numéro suisse (`CHE-…` avec suffixe TVA/MWST/IVA), libre sinon (majuscules, sans espaces) ; aucune vérification
  VIES (plan point 2 : plus tard). Recopié sur la facture à la validation (`customer_vat_number`), avec le pays
  (`supply_country`, tiré du pays du contact, ou de l'adresse de livraison si Kesh en porte une — à vérifier à la
  fiche).
- **C-0-12** (kickoff) — **Plafond du solde : 3 issues** ; liste des issues peu coûteuses demandée au mainteneur.

## Questions produit

*(Aucune au kickoff : les points ouverts sont tranchés ci-dessus ou par les décisions rappelées au fichier d'epic. Les
fiches ajoutent les leurs, numérotées `Q-<story>-<k>`.)*
