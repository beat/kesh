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

## Questions produit

- **Q-5a-1** — Licence des XSD eCH-0217 et de l'exemple officiel : peut-on les versionner (test XSD en CI) ? En
  attendant, tests ignorés et `KESH_ECH0217_DIR` (C-5a-3).
- **Q-5a-2** — Les points non confirmés de la crate (constantes nommées) : périodicité du taux forfaitaire
  ({3, 12} mois), TVA-0005 sans les acquisitions, et le comportement du portail (TVA-0006 sur la ligne 383
  agrégée, import des types 2 et 3).
