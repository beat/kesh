# Epic 83 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-1** (ébauche) — La story 3.5 de la conception (« XML eCH-0217 2.0.0 ») est découpée en **83-5a** (la crate
  pure `kesh-vat`) et **83-5b** (la route `…/xml`). Motif : la route lit le formulaire calculé par la 3.1, qui
  dépend du modèle de TVA-1 ; la crate n'en dépend pas et peut partir tôt. Alternative : attendre TVA-1 pour toute la
  story ; écartée, la crate est indépendante. Réversible : la 3.5b reste au registre.
- **C-0-2** (ébauche) — Les commits de la 3.5a ne citent aucune issue : la conception n'en rattache aucune à la 3.5
  (colonne *Issues* : « — »). Le mainteneur pourra en ouvrir une ; les commits suivants la citeront en `refs`.
- **C-5a-1** (fiche) — `kesh-vat` n'est pas publiable (`publish = false`) : la conception la dit « comme
  `kesh-core` », non publié. Pas de `cargo publish --dry-run`, `ci.yml` inchangé. Alternative : la rendre publiable
  comme `kesh-import` ; écartée faute de demande. Réversible : la crate n'a aucune dépendance.
- **C-5a-2** (fiche) — Le « contact » demandé n'a pas d'élément dans eCH-0217 2.0.0 : seul `organisationName` (nom du
  registre IDE) entre dans le fichier ; le contact reste dans Kesh. Réversible si une version future de la norme
  l'ajoute.
- **C-5a-3** (fiche) — Licence des XSD non tranchée : ni les XSD ni l'exemple officiel ne sont versionnés ; les tests
  qui les lisent sont `#[ignore]` et prennent leur répertoire dans `KESH_ECH0217_DIR` ; ils se jouent au gate local
  et se consignent au journal. Réversible dès la réponse du mainteneur (copier les fichiers, retirer `#[ignore]`,
  ajouter le pas à la CI).
- **C-5a-4** (fiche) — Plusieurs lignes 383 de taux différents s'agrègent en une ligne au taux le plus élevé, base
  recalculée depuis l'impôt exact (écart inférieur au centime), avec un avertissement ; le prototype refusait. La
  conception demande l'agrégation sans dire comment. Réversible : une fonction.
- **C-5a-5** (validation P2, revue P1) — TVA-0006 sur un 500 fourni se contrôle sur les **seules lignes écrites**
  (ligne 383 agrégée), arrondi commercial au centime ou aux 5 centimes inférieurs ; un montant juste seulement sur
  les lignes d'origine est refusé. Hypothèse : c'est ce que l'AFC recalcule (norme § 6.2.2, § 7.5), non constaté
  au portail. Alternative écartée : admettre les deux calculs (plus lâche que l'AFC). Réversible : une ligne.
- **C-5a-6** (validation P1, P2) — TVA-0005 ne compte pas les acquisitions (texte du contrôle § 7.5, contre le
  tableau 27) : constante `TVA_0005_COUNTS_ACQUISITIONS = false`, point non confirmé.
- **C-5a-7** (revue P1, P2) — Les valeurs de l'exemple officiel ne vivent que dans les tests ignorés
  (`tests/xsd.rs`) ; les tests de CI emploient des valeurs inventées. Réversible dès la réponse sur la licence.
- **C-5a-8** (revue P3) — Limite acceptée : une ligne 383 d'entrée hors borne, agrégée avec une autre au même taux,
  est refusée deux fois (en entrée et en ligne écrite) ; sans effet sur l'acceptation.

- **C-0-3** (kickoff, 2026-12-06) — Stories restantes reprises de la conception (§ 12, TVA-3) et adaptées à ce
  qu'a construit l'Epic 81 : 83-1 (calcul et route `…/form`), 83-2 (écran, PDF, CSV, ancien rapport remplacé),
  83-3 (concordance), 83-4 (corrections 410/415/420 et part déductible), 83-5b (route `…/xml`), 83-6 (manuel et
  solde). La conception n'avait pas de story « manuel » : elle est jointe au solde, chaque story tenant son propre
  passage du manuel. Plafond de la story de solde : 3 issues. Réversible : le découpage préventif peut encore
  scinder une fiche (borne de l'epic : dix stories).
- **C-0-4** (kickoff) — Rattachement des issues selon la décision du mainteneur du 2026-12-06 : 83-1 ferme #390,
  #391 et #1605 (le formulaire lu au grand livre retire toute lecture du statut des documents ; la diminution de
  contre-prestation compte dans la période de son écriture) ; 83-3 ferme #392 ; 83-4 cite #393 (fermeture
  partielle : la scission à la saisie et les corrections au formulaire ; les factures fournisseur codées restent à
  l'Epic 85). Les commits portent `refs` ; la PR portera les `closes`.
- **C-0-5** (kickoff) — Les commentaires de code de `kesh-vat` gardent « fiche tva3-5a » (comme l'Epic 81 a gardé
  « tva1-… » dans son code) : la fiche renommée le dit en tête. Réversible : renvois textuels.

- **C-1-1** (fiche 83-1) — Le `:period` de la route est un **entier 1-based dans la périodicité de l'année** (1-12,
  1-4, 1-2, 1) ; une route de liste `GET /api/v1/vat-periods/{year}` rend les périodes, leurs bornes et leur état,
  pour que 83-2 ne recalcule rien. Alternatives : jetons `Q1`/`M03` (redondants avec la périodicité réglée) ; pas
  de liste (l'écran recalculerait). Réversible : forme d'URL, avant toute publication.
- **C-1-2** (fiche 83-1) — Les bornes d'une période se ramènent au premier et au dernier jour couverts par les
  inscriptions suisses (début ou fin d'assujettissement en cours de période) ; aucune couverture → période non
  disponible. Alternative : bornes calendaires toujours ; écartée (le XML porte les bornes de l'assujettissement).
  Réversible : une fonction.
- **C-1-3** (fiche 83-1) — Année non réglée, non assujettie, en TDFN, en taux forfaitaire ou en contre-prestations
  reçues : **refus nommé** `409 VAT_FORM_UNAVAILABLE` avec `reason`, non un formulaire vide (qui se lirait « rien à
  déclarer »). Réversible.
- **C-1-4** (fiche 83-1) — Règle des bases de vente : chiffres imposables (3xx) et 205 : crédit → 200, débit → 235,
  net → 3xx ; chiffres 220, 221, 225, 230, 280 : net au 200 et au chiffre ; codes de chiffre 235 : (débit − crédit)
  au 235, net au 3xx de leur catégorie, rien au 200. Motif : l'invariant de TVA-0005 (299 = Σ bases 3xx), testé en
  propriété ; la règle de la conception (« 235 = bases au débit des codes de vente ») le romprait pour une
  diminution d'exportation. Question Q-1-3.
- **C-1-5** (fiche 83-1) — Le 200 ne compte pas les codes `outside` (900, 910) : la conception écrit « codes `sale`
  et `outside` » mais n'énumère que des chiffres de vente, et le formulaire de l'AFC tient 900/910 à part.
- **C-1-6** (fiche 83-1) — `vat_base_amount` (positive) se signe par le côté de sa ligne de TVA et compte comme une
  base de cette ligne, avec ou sans ligne de base dans le groupe (81-4b admet les deux).
- **C-1-7** (fiche 83-1) — Acquisitions : ligne `tax` côté TVA due → 38x (impôt, base déclarée) ; côté impôt
  préalable → constante `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (400, à confirmer, Q-1-4), base déclarée ignorée ; la
  route rend une ligne par (chiffre, taux), **non agrégée** ; l'agrégation 383 et son avertissement restent à 83-5b
  (`merge_acquisitions`).
- **C-1-8** (fiche 83-1) — Une ligne dont le chiffre ne se résout pas, dont la catégorie n'a pas de taux à la date,
  ou qui porte une TVA sur un code sans taux n'est comptée nulle part : avertissement nommé, ligne listée sans
  contribution. Alternative : refus du formulaire ; écartée (la concordance 83-3 relève l'écart).
- **C-1-9** (fiche 83-1) — Taux par `find_for_category_at_date` (seul accès, #395), mémoïsé par (catégorie, date) ;
  pas de lecture groupée. Coût borné par le nombre de dates distinctes ; optimisable sans changer le résultat.
- **C-1-10** (fiche 83-1) — L'arrondi de 500/510 (`payableRounded`) se calcule une fois, dans `kesh-core`, par
  `kesh_vat::tax::round` : `kesh-core` dépend de `kesh-vat` (crate pure, sans dépendance). Alternative : arrondi
  recopié ; écartée (DRY).
- **C-1-11** (fiche 83-1) — « Provisoire » : période dont le dernier jour est postérieur ou égal à aujourd'hui
  (Zurich, horloge injectable) ; une période future est servie, provisoire et vide.
- **C-1-12** (fiche 83-1) — Trace `report.generated`, `report_type` `vat-form`, détails `year`, `period`,
  `period_start`, `period_end`, sans `fiscal_year_id` (variante neuve de `DetailsTrace`) ; la liste des périodes
  n'est pas tracée (lecture de réglage).
- **C-1-13** (fiche 83-1) — Exigences = celles du rapport de TVA (tous rôles, clés d'API) ; pas d'outil MCP
  (question 11 de la conception, non tranchée).
- **C-1-14** (fiche 83-1) — Pas de découpage : trois crates (`kesh-core`, `kesh-db`, `kesh-api`) et `docs/`.
- **C-1-15** (fiche 83-1) — 410 = débit − crédit ; 415 et 420 = crédit − débit, des lignes `tax` des codes
  `correction` (sens en constantes nommées, à confirmer) ; motif et part déductible au formulaire : 83-4.
- **C-1-16** (fiche 83-1) — L'ancienne route `GET /api/v1/reports/vat` et son export restent servis dans 83-1 ;
  leur retrait et le ⚠️ des notes de version sont dans 83-2.

## Questions produit

- **Q-5a-1** — Licence des XSD eCH-0217 et de l'exemple officiel : peut-on les versionner (test XSD en CI) ? En
  attendant, tests ignorés et `KESH_ECH0217_DIR` (C-5a-3).
- **Q-5a-2** — Les points non confirmés de la crate (constantes nommées) : périodicité du taux forfaitaire
  ({3, 12} mois), TVA-0005 sans les acquisitions, et le comportement du portail (TVA-0006 sur la ligne 383
  agrégée, import des types 2 et 3).
- **Q-1-1** (fiche 83-1) — Codes étrangers au 200/220/221 : la note sur la TVA étrangère (§ 5.2, ligne TVA-3.1)
  compte toute base codée au 200 et au `form_box` ; les consignes de l'epic et son § 7 excluent toute ligne non
  `CH`. Suivi : filtre `CH` pour tous les chiffres.
- **Q-1-2** (fiche 83-1) — Jusqu'à l'Epic 85, la validation d'une facture n'écrit pas de lignes codées : une vente
  facturée n'entre au formulaire qu'une fois recodée (Epic 82). Remplacer l'ancien rapport (83-2) dès cette
  release reste-t-il le choix du mainteneur ?
- **Q-1-3** (fiche 83-1) — Diminution d'une vente non imposable (exportation) : nette au 220 (choix C-1-4) ou au
  235 ?
- **Q-1-4** (fiche 83-1) — Impôt préalable des acquisitions : au 400 (constante, choix C-1-7) ou au 405 selon la
  nature de l'acquisition ?
- **Q-1-5** (fiche 83-1) — Contre-prestations reçues : refusées jusqu'à l'Epic 87, même pour une année sans ligne
  différée (choix C-1-3).
- **Q-1-6** (fiche 83-1) — Le 500 du XML (base × taux, `kesh-vat`) peut différer de quelques centimes de celui du
  formulaire (lignes de TVA passées) : 83-5b passe-t-il le 500 du grand livre (contrôlé par TVA-0006) ou laisse-t-il
  la crate le calculer ?
