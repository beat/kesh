# Epic 86 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; questions `Q-<story>-<k>` ; un numéro
en double se renumérote). Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le
décrit ; les questions produit sont tranchées comme le dirait la conception, et le développement suit cette réponse
en attendant celle du mainteneur.

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-6-tdfn`, partie de la tête de `epic/tva-4-depots`
  (`75f6a73c5`). Préparation seule (fiches et validations) ; au début du développement, la branche reprend la tête de
  l'Epic 84 terminé et celle de l'Epic 85 (`epic/tva-5-documents`), puis chaque fiche recontrôle à son étape 0 les
  lignes de code qu'elle cite. Alternative : partir de `epic/tva-5-documents` (identique à `75f6a73c5` au kickoff,
  sans fiche d'epic). Réversible : oui (rien n'est développé).
- **C-0-2** (kickoff) — **Une seule migration** (`20261218000001_vat_activities.sql` : `vat_activities`,
  `vat_net_rates`, `vat_codes.activity_id`), dans 86-1, comme la conception (§ 9.1, TVA-6.1). Horodatage pris au-delà
  des migrations attendues de l'Epic 85 ; à l'intégration, l'ordre se contrôle et la migration se renomme **avant**
  toute application persistante si l'Epic 85 a pris une date postérieure (P8). Toutes les valeurs d'énumération
  déclarées d'emblée (`method` : `net_tax_rate`, `flat_rate`).
- **C-0-3** (kickoff) — **Partage avec l'Epic 85** : l'Epic 85 code les documents ; 86-4 traite la date en TDFN ou en
  taux forfaitaire (facture comptabilisée TVA comprise contre le code d'activité, aucune ligne de TVA ; facture
  fournisseur sans impôt préalable). La fiche d'epic de l'Epic 85 n'existait pas au kickoff : 86-4 écrit ce qu'elle
  attend (section *Dépendances*) et se recontrôle à son étape 0 ; si l'Epic 85 couvre déjà la TDFN, 86-4 se réduit à
  ce qu'il laisse. Alternative : laisser la TDFN des documents à l'Epic 85 (conception 5.2, « TDFN … respectés à la
  date ») — écartée tant que sa fiche ne le dit pas, la conception plaçant aussi les documents en TDFN en 6.2.
- **C-0-4** (kickoff) — **Écriture de décompte en TDFN** (conception 6.3, « contre un compte choisi ») : la
  conception la branchait sur TVA-4.3, que l'Epic 84 a sorti dans un epic à part, accepté par le mainteneur
  (« Comptabiliser et payer »). 86-7 y branche la TDFN et le taux forfaitaire. **Si cet epic n'est pas dans la branche
  quand 86-7 se développe**, la story ne se développe pas seule (elle écrirait une seconde écriture de décompte) :
  l'orchestrateur la déplace dans l'epic « Comptabiliser et payer », dont la fiche couvre alors toutes les méthodes,
  et 86-9 le note. Alternative : écrire ici toute l'écriture de décompte (doublon de l'epic accepté).
- **C-0-5** (kickoff) — **Dix stories**, solde compris : 86-1, 86-2, 86-3, 86-4, 86-5a, 86-5b, 86-6, 86-7, 86-8,
  86-9. Epic de fonctionnalité nouvelle, dit au kickoff (§ *Travailler à plusieurs développeurs*) ; borne de dix de la
  TVA. Découpage serveur puis écran pour les activités (86-1, 86-2) et le formulaire (86-5a, 86-5b) ; 86-3, 86-6 et
  86-8, petites, portent serveur et écran. Aucune fiche ne se découpe davantage sans accord de l'orchestrateur.
- **C-0-6** (kickoff) — **Constantes de droit non confirmées dans `kesh-vat`**, module neuf `kesh_vat::droit` avec
  son registre `CONSTANTES_A_CONFIRMER` (nom, valeur, source, état lu), en centimes, centièmes de pour-cent ou
  nombres de périodes (la crate n'a aucune dépendance). Les constantes de la TDFN et du taux forfaitaire déjà écrites
  dans `kesh-core` (`SEUIL_TDFN_CHIFFRE_AFFAIRES`, `SEUIL_TDFN_IMPOT`, `PERIODES_MIN_EFFECTIVE_AVANT_TDFN`,
  `PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE`, `PERIODICITES_TAUX_FORFAITAIRE`) passent dans
  `kesh_vat::droit` : `kesh-core` les **lit** (conversion, jamais un second littéral), et un test garde l'égalité.
  Les constantes de la méthode effective restent où elles sont (hors périmètre). Le registre `CONSTANTES_A_CONFIRMER`
  de `kesh-core` renvoie aux noms passés dans `kesh-vat` (une seule liste vivante par constante). Motif : consigne
  du kickoff « en un seul endroit » ; aujourd'hui, la périodicité du taux forfaitaire est écrite trois fois et
  différemment (`PERIODICITES_TAUX_FORFAITAIRE` = toutes, `PERIOD_MONTHS_FLAT_TAX_RATE` = trimestre et année,
  avertissement `FLAT_RATE_PERIODICITY_UNCONFIRMED` hors annuel) — 86-6 les ramène à une seule.
- **C-0-7** (kickoff) — **Taux net annuel** (`vat_net_rates.year`, conception § 1.4). Le changement de taux décidé
  par l'AFC en cours de période (art. 81 al. 2 OTVA) n'est pas modélisé : limite écrite au manuel, issue ouverte par
  86-1. Alternative : `valid_from` dans l'année (écartée : hors conception, et le formulaire d'une période devrait
  scinder une activité).
- **C-0-8** (kickoff) — **`vat_net_rates.own_rate`** (booléen, vrai par défaut), colonne ajoutée au schéma de la
  conception : chaque activité codée dans une année porte le taux que l'AFC lui applique pour l'année — son taux
  propre, ou le taux d'une autre activité. Kesh ne déduit **aucun** taux d'une règle de droit qu'il ne connaît pas
  (activité sans taux propre). L'avertissement des 10 % (art. 86 al. 1 OTVA) vise une activité dont le taux n'est
  pas propre et dont la part de l'année passe le seuil ; celui de la caducité (art. 86 al. 4) vise un taux propre
  sous le seuil trois périodes fiscales de suite. Alternative : déduire le taux d'une activité sans taux propre (règle
  non lue dans `droit-tva.md`) ; ou ne pas pouvoir avertir des 10 % (conception § 1.4 l'exige).
- **C-0-9** (kickoff) — **Codes d'activité proposés** à la création d'une activité : `ACT<numéro>` au taux légal
  normal (suffixes `RED`, `HEB`), méthodes de validité {`net_tax_rate`, `flat_rate`}, et les équivalences avec le code
  de vente suisse de même catégorie (vers la méthode de l'activité, et l'inverse vers `effective`), proposées et
  confirmées. Le code court reste modifiable par l'utilisateur ; Kesh ne lit jamais le nom d'un code (genre,
  activité, catégorie). Un code par activité et par catégorie légale affichée : « un par taux net accordé »
  (`codes-tva-final.md`) dans le cas courant d'une seule catégorie. Alternative : codes `TDFN<rang>` (moins stables :
  le rang change si une activité se désactive).
- **C-0-10** (kickoff) — **Débiteurs et créanciers au changement de méthode** (art. 79 al. 4, art. 81 OTVA) : en
  convenu, rien n'est proposé (la créance et la dette ont été déclarées dans leur période, *déduit*, écrit comme tel
  au manuel) ; en reçu, l'Epic 87. 86-8 ne propose que la reprise de l'impôt préalable (effective → TDFN) et le
  dégrèvement ultérieur (TDFN → effective).
- **C-0-11** (kickoff) — Le formulaire d'une année en TDFN **et** en contre-prestations reçues reste non servi
  (`consideration_not_served`) jusqu'à l'Epic 87 ; l'ordre des contrôles de service (méthode, puis mode, puis
  inscription) reste celui de 83-1a, la méthode TDFN cessant seulement d'être un motif.

- **C-0-12** (orchestrateur, après les fiches) — **L'epic « Comptabiliser et payer » existe** : branche
  `epic/tva-4b-comptabiliser`, fichier `epic-tva4b-comptabiliser-payer.md`, fiches tva4b-x en cours d'écriture.
  86-7 s'aligne sur ses noms partagés ; la règle C-0-4 tient (si tva4b n'est pas dans la branche au développement de
  86-7, la story s'y déplace). La garde « écriture de décompte non codable » revient d'abord à tva4b-1 (même risque en
  méthode effective) ; 86-7 ne la pose que si tva4b-1 ne l'a pas fait.
- **C-0-13** (orchestrateur, arbitrage Q-3-5 / Q-6-2) — Les avertissements des 10 % et de la caducité (art. 86 OTVA)
  sont une règle de la **TDFN** : ils ne valent pas pour le taux forfaitaire. 86-3 s'aligne sur 86-6.
- **C-0-14** (orchestrateur) — **L'Epic 85 a sa fiche d'epic** (`epic-85-documents-codes.md`, fiches 85-1 à 85-8,
  migration `20261214000001`, antérieure à `20261218000001` : l'ordre de C-0-2 tient). 86-4 se recontrôle contre ses
  fiches (validation P1).

- **C-0-15** (orchestrateur, signal de splitting de 86-1 P1, et dérogations de 86-3, 86-4, 86-5a, 86-7, 86-8) —
  **Aucune fiche ne se découpe** : la borne de dix stories, solde compris, fixée au kickoff, l'interdit (un découpage
  porterait l'epic à onze stories ou plus). La dérogation à la règle de splitting est **acceptée** pour ces fiches,
  avec deux contreparties écrites dans chacune : (1) le développement se fait en **deux temps ordonnés**, chacun avec
  son commit et sa revue (la coupe proposée par la fiche : d'abord le domaine, la migration et les dépôts, puis les
  routes et l'écran) ; (2) si une passe de validation ou de revue voit un défaut **recyclé** (né d'une remédiation, ou
  revenu sous une autre forme), le découpage redevient la règle, et l'orchestrateur retire alors une autre story de
  l'epic (86-7, qui peut passer à l'epic « Comptabiliser et payer », C-0-4) pour rester dans la borne. Le motif de la
  dérogation, dans chaque fiche, est ce choix et non un argument sur les modules.

- **C-0-16** (orchestrateur, application de C-0-15 après la validation P2 ciblée de 86-1, deux défauts recyclés) —
  **86-1 se découpe** en 86-1a (droit, règles, migration, dépôts, sauvegarde) et 86-1b (routes, proposition et
  confirmation des codes, audit, `docs/api-external.md`), sur la coupe que la fiche écrivait. Pour tenir la borne de
  dix stories, **86-7 sort de l'epic** vers l'epic « Comptabiliser et payer » (`epic/tva-4b-comptabiliser`, C-0-4,
  C-0-12) : sa fiche reste sur la branche au statut `moved`, à reprendre par cet epic, qui couvre alors toutes les
  méthodes. Stories de l'epic : 86-1a, 86-1b, 86-2, 86-3, 86-4, 86-5a, 86-5b, 86-6, 86-8, 86-9 (dix).

- **C-0-17** (orchestrateur, application de C-0-15 après la validation P2 ciblée de 86-4, trois défauts recyclés) —
  **86-4 se découpe** en 86-4a (serveur : écritures des documents en TDFN, inventaire des chemins, API) et 86-4b
  (écran : avis, formulaires, i18n, manuel, captures, E2E). Pour tenir la borne de dix stories, **86-8 (transitions
  de méthode) sort de l'epic**, proposée à l'**Epic 87**, qui porte déjà la transition convenu ↔ reçu (conception 7.3) :
  toutes les écritures de transition au même endroit ; sa fiche reste sur la branche au statut `moved`. Si l'Epic 87
  ne la prend pas, elle ouvre un epic de suite de la TDFN (proposé au mainteneur). Stories de l'epic : 86-1a, 86-1b,
  86-2, 86-3, 86-4a, 86-4b, 86-5a, 86-5b, 86-6, 86-9 (dix). Alternative écartée : dépasser dix stories (borne du
  kickoff).

- **C-0-18** (orchestrateur, application de C-0-15 après la validation P2 ciblée de 86-5a, un défaut recyclé) —
  **86-5a se découpe** en 86-5a1 (calcul du formulaire TDFN, concordance de période, XML, instantané et sa conversion :
  le XML d'un brouillon se tire de l'instantané) et 86-5a2 (dépôts, brouillon périmé, rectificatif, concordance
  annuelle, gel du taux net `VAT_NET_RATE_FROZEN`). Pour tenir la borne, **86-6 (taux forfaitaires) sort de l'epic**
  vers un epic de suite (« Taux forfaitaires », proposé au mainteneur ; il peut recevoir aussi ex-86-8 si l'Epic 87 ne
  la prend pas) : sa fiche reste sur la branche au statut `moved`. Le taux forfaitaire reste donc non servi au
  formulaire (`method_not_served`) à la sortie de l'Epic 86 ; tout le reste de l'epic l'écrit générique (méthode lue
  du réglage, variante passée en paramètre) pour qu'il s'y branche sans reprise. Motif du choix de 86-6 plutôt qu'une
  autre : elle ne sert que les associations (`org_type`), et elle est la seule story sans laquelle la TDFN reste
  entière. **Fin de la cascade** : la borne est atteinte ; un signal de découpage ultérieur se déclare au Project Lead
  et ne fait plus sortir de story — la fiche concernée sépare alors strictement ses deux temps, chacun avec sa revue
  de code complète.
- **C-0-19** (orchestrateur, écart entre 86-5a Q-5a-7 et 86-5b C-5b-9) — Les avertissements des **parts** (10 %,
  caducité) ont une seule source : la route `GET /api/v1/vat-activities/shares` (86-3). Le formulaire ne les recopie
  pas ; l'écran du formulaire (86-5b) les lit par cette route. `VAT_NET_RATE_MISSING` reste au formulaire (bloquant).
- **C-0-20** (orchestrateur) — Les fiches de 86-1a, 86-1b, 86-4a, 86-4b, nées d'un découpage, reprennent une passe
  **complète** (P1) : ce sont des fiches neuves au sens de la boucle ; leur historique avant découpage reste à leur
  Change Log.

- **C-0-21** (décision du mainteneur, transmise à la reprise du 2026-12-10) — **Taux en français avec la virgule** :
  « 8,1 % » à l'écran, au PDF et au manuel (formatage existant réemployé) ; l'API garde ses chaînes décimales à point.
- **C-0-22** (décision du mainteneur, règle d'interface du 10.12) — Un formulaire de **quatre champs ou plus** s'ouvre
  dans un **panneau de la page**, plus dans une fenêtre ; une **fiche à historique** a sa **page entière** ; une
  **fenêtre de création rapide** reste permise, réduite aux champs indispensables. Appliquée aux fiches d'écran (86-2,
  86-3, 86-4b, 86-5b) par leur prochaine passe.
- **C-0-23** (orchestrateur, reprise) — Choix des fiches reportés ici : **C-1-17** (proposition des codes et règle du
  code d'activité en 86-1b), **C-1-18** (aucune activité effacée entre 86-1a et 86-1b), **C-1-19** (dérogation de
  86-1a au décompte par module métier : deux temps strictement séparés, revue de code complète par temps ; signal
  de découpage déclaré en P2 de 86-1a, sans sortie de story, C-0-18) ; **C-5b-14 à C-5b-17** et **Q-5b-5** (le 399 reste en méthode
  simple, à confirmer § 11.5), **Q-5b-6** ; le **signal de découpage de 86-3** (P2, P3) est tranché par C-0-18 sans
  découpage, et déclaré au Project Lead. Les autres choix restent dans leurs fiches (section « Choix autonomes »).

- **C-0-24** (orchestrateur, écart entre fiches sur C-0-21) — **Un seul formateur de taux, celui de l'Epic 85** :
  côté écran, `formatVatRate(d, locale)` de 85-4b (C-4b-12 de l'Epic 85 : le « % » et l'espace insécable vivent dans
  la fonction ; les gabarits reçoivent `{ $rate }` déjà formaté, « % » compris) ; côté serveur (PDF, messages), le
  formateur de 85-4a (C-4a-23 de l'Epic 85). Les fiches de l'Epic 86 n'écrivent **ni** `tauxCourt` + « % », **ni** clé
  de catalogue portant le « % », **ni** fonction serveur nouvelle (`decimal_separator`) : elles appellent ces
  formateurs ; l'alignement des gabarits existants du sélecteur est fait par 85-4b (86-2 ne le refait pas). Une part
  d'activité (pourcentage du chiffre d'affaires) s'affiche par le même formateur. Si l'Epic 85 n'est pas dans la
  branche au développement, la fiche concernée le recontrôle à son étape 0.

- **C-0-25** (orchestrateur, écart entre 86-4a C-4a-8 et 86-4b P4) — Un avertissement de taux net relu sur l'écriture
  d'un **solde** porte `line` = la position de la **première ligne de la facture soldée** dont le code est celui du
  groupe (règle de 85-4a AC-6 appliquée à la facture soldée), au lieu de retirer `line` : l'écran nomme toujours une
  ligne, sans second libellé. 86-4a l'écrit à son AC-11 ; 86-4b recopie `line`.
- **C-0-26** (orchestrateur, reprise) — Choix des fiches reportés : C-1b-1 à C-1b-4 (C-1b-2 corrigé :
  `vat_rates::categories_in_tx`), C-2-17, C-2-18, Q-2-6 (C-2-19 retiré au profit de C-0-24), C-4a-1 à C-4a-8 (dont
  C-4a-2 : équivalence de méthode au rang article, règle de l'Epic 85 changée, transmise), C-5b-18 à C-5b-20 (à relire
  contre C-0-24), Q-5a2-1. Les signaux de découpage déclarés pendant la reprise (86-1a P2, 86-1b P1, 86-3 P2-P3,
  86-4a P2, 86-4b P1-P4, 86-5a1 P1-P3, 86-5a2 P2, 86-5b P3) sont tranchés par C-0-18 : aucune sortie, deux temps stricts.

- **C-0-27** (décision du mainteneur du 2026-12-10, reprise par l'Epic 85, `epic-85-documents-codes.md`, commit
  `d496de432`) — **Amende C-0-21 et C-0-24.** Le formateur unique des taux à l'écran est `formatSwissRate(rate, locale)`
  (`frontend/src/lib/shared/utils/amount-format.ts`, déjà dans la release des Epics 81 à 83), et non un `formatVatRate`
  frontend ; au serveur et au PDF, `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) rend les mêmes chaînes.
  Forme : sans zéro final, « 8,1 % » en français et « 8.1 % » en allemand (**espace ordinaire**), « 8.1% » en italien
  et en anglais ; **pas d'espace insécable**. Les fiches de l'Epic 86 écrites sous C-0-24 (nom `formatVatRate`, espace
  insécable U+00A0, substitution à l'impression du PDF) se relisent à l'étape 0 du développement contre cette règle :
  seul le nom du formateur et l'espace changent, le principe (un seul formateur, aucun « % » écrit ailleurs) tient.

- **C-0-28** (orchestrateur) — Choix des fiches reportés après la reprise : C-2-20 ; C-4a-9 (amendé par C-0-25) ;
  C-5b-21 (amendé), C-5b-22 (retiré), C-5b-23 (récrit), C-5b-24 (neuf : un gabarit dont le taux peut manquer reçoit le taux déjà composé), Q-5b-7 (amendé) — tous à la règle C-0-27 ; C-9-9 à C-9-12 (C-9-12 : le manuel garde `8,1~\%` en LaTeX, C-0-27 vise
  la chaîne rendue par le formateur), Q-9-4 (« oui » : les limites sans epic receveur s'ouvrent en issue).

- **C-0-29** (coordination, 2026-12-10, point E86-24) — **Renommage seul, sans passe de plus** : le formateur frontend des
  taux est `formatSwissRate(rate, locale)` de la release (`a7f177a2f`, `frontend/src/lib/shared/utils/amount-format.ts`),
  non `formatVatRate`. Les mentions normatives de 86-2, 86-3 et 86-4b sont renommées (hors Change Log, qui garde
  l'historique, et hors des renvois à l'actuel `formatVatRate` de `products/product-helpers.ts:43`, fonction réelle que
  85-4b retire).

## Questions produit

- **Q-0-1** (kickoff) — Les **codes d'activité** au formulaire et sur la facture : le taux légal affiché vient de la
  catégorie du code (conception § 1.1), non de l'article. Une même activité qui vend à deux taux légaux a deux codes
  (même activité, deux catégories). *Réponse retenue en attendant* : oui, comme ci-dessus (C-0-9).
- **Q-0-2** (kickoff) — Les **diminutions de la contre-prestation en TDFN** (avoir, escompte, perte) : codées avec le
  code d'activité de la vente, au débit (règle du 2026-12-06 : une diminution hérite du code qu'elle diminue) ; elles
  réduisent le chiffre de l'activité. Leur report au chiffre 235 en TDFN depuis 2025 est **à confirmer**
  (`droit-tva.md` § 11.5) : constante nommée de 86-5a. *Réponse retenue en attendant* : comptées au 235 et déduites
  du chiffre de l'activité, comme en méthode effective.
- **Q-0-3** (kickoff) — La **période et le chiffre des corrections de transition** (effective → TDFN : reprise de
  l'impôt préalable sur la valeur résiduelle, art. 79 al. 3 OTVA ; TDFN → effective : dégrèvement ultérieur, art. 81
  al. 4-5) : *réponse retenue en attendant* — reprise datée du dernier jour de la dernière période en effective,
  codée en correction (chiffre 415) ; dégrèvement daté de la première période en effective, codé `DEGR` (410) ;
  constantes nommées de 86-8, à confirmer.
