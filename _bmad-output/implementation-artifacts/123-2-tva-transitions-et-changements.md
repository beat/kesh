# Story 123-2 : TVA, transitions et changements de méthode

Status: done

*Fiche écrite le 2026-12-28, code lu à `fb5b2a22a`. #1763 corrigée d'abord ; les cinq autres décrites en questions, puis
traitées le 2026-12-29 sur l'accord du mainteneur : « T1 à T6 : oui. Pour T4 : la phrase "ce chiffre n'est pas fiable" ».
Aucune migration, aucun refus neuf. Ce qui est fait : section « Points accordés ».*

## Story

En tant qu'Administrateur d'une société assujettie,
je veux qu'un changement de taux se fasse en entier ou pas du tout,
afin qu'un refus ou une coupure ne laisse pas une période sans taux.

## Issues et verdicts

| Issue | Verdict | Geste |
|---|---|---|
| #1763 | corrigée | route `POST /api/v1/vat-rates/{id}/change`, un seul appel depuis l'écran |
| #2262 | corrigée | T3 (Q1) et T4 (Q2) ; un cas laissé, nommé ci-dessous |
| #2186 | corrigée pour la part à 0 % | T5 (Q3), commit seul ; la part dont la TVA s'arrondit à zéro reste telle quelle |
| #2254 | textes corrigés, reste ouverte | T1 (Q4) ; le changement de méthode lui-même va à un epic dédié (C-0-19, fiche 86-8) |
| #2256 | textes corrigés, reste ouverte | T2 (Q5) ; l'écriture proposée par Kesh va au même epic |
| #2257 | cas 2 corrigé ; cas 1 et 3 déjà traités | T6 (Q6) |

## #1763 — Changer un taux, tout ou rien

**Défaut.** L'écran *Taux de TVA* clôturait l'ancien taux par un `PUT`, puis créait le nouveau par un `POST`. Si le second
appel échouait, l'ancien taux restait clos et rien ne le remplaçait.

**Correctif.**

- `POST /api/v1/vat-rates/{id}/change` `{ rate, validFrom, version }` → `201 { closed, created }`. Clôture et création dans
  une seule transaction, sous le verrou de la société.
- Mêmes contrôles et mêmes refus que `PUT` puis `POST` : la route appelle les fonctions des deux routes existantes
  (`modifier_dans`, `creer_dans`), dont le comportement ne change pas. Aucun code d'erreur neuf.
- Deux entrées d'audit, `vat_rate.updated` et `vat_rate.created`, sous l'acteur de la requête.
- Un taux désactivé se change aussi, par l'API seulement : il reste désactivé, le nouveau taux est actif. Dit au guide de l'API.
- Réservée à l'Administrateur en session, comme les autres mutations des taux : une clé d'API est refusée.
- L'appel rejoué avec la même version est refusé (`409`), sans doublon.
- L'écran n'envoie qu'un appel. Sur une coupure ou un délai, il dit que le taux a peut-être été changé, et relit la liste.
  Trois textes « ancien taux clôturé, nouveau non créé » retirés dans les quatre langues, un ajouté.

**Tests.** `vat_rates_e2e` : `changer_un_taux_clot_et_cree_puis_le_rejeu_est_refuse`,
`un_changement_refuse_laisse_l_ancien_taux_ouvert` (six refus),
`changer_un_taux_est_reserve_a_l_administrateur_de_la_societe`,
`changer_un_taux_desactive_le_laisse_desactive` ; `vat_return_freezes_e2e` : `les_taux_figes_par_http`
(refus `VAT_RATE_FROZEN`) ; `dates_bornes_e2e` : `c_tva_changement`. Écran : `vat-rates-page.test.ts`. E2E ajouté à
`vat-rates-form.spec.ts`, non joué. Inventaires des routes, des clés d'API, des dates et compte du manuel mis à jour.

## Points accordés (2026-12-29)

- **T1 (#2254), textes.** Le message de refus et les manuels distinguent, au passage à la TDFN, les contre-prestations
  convenues des reçues.
- **T2 (#2256), textes.** Les factures client ouvertes se déclarent au dernier décompte. Pour une facture fournisseur ouverte,
  plus aucune consigne sur l'impôt préalable : le manuel et le guide de l'API renvoient à l'AFC.
- **T3 (#2262).** Une vente dont seule la ligne de TVA porte un code compte par la base que cette ligne déclare. Kesh la
  distingue du règlement d'une vente en contre-prestations reçues par l'écriture : celle du règlement porte aussi une ligne de TVA
  différée. Le choix entre « ventes codées » et « comptes de produits », les escomptes et les pertes ne changent pas. En TDFN et
  au forfait, l'écran dit que le chiffre est TVA comprise.
- **T4 (#2262).** Dans une année **sans vente codée**, une écriture du dernier jour de l'exercice qui solde des comptes de
  produits donne « ce chiffre n'est pas fiable » (`VAT_CALENDAR_TURNOVER_UNRELIABLE`), et l'avis « sous le seuil » ne paraît pas.
  *Laissé, hors de l'accord* : l'exemple 2 de Q2 (ventes codées **et** ventes sans code) ; limite dite au manuel.
- **T5 (#2186).** La part à 0 % d'un escompte ou d'une perte sur une facture codée après coup s'écrit en base, au débit du compte
  du solde, sous le code de la vente, comme pour une facture codée dès le départ. Sur un compte de charge, avis `untaxed_part`,
  comme elle. Si la vente porte deux codes à 0 %, une ligne à 0 % sans code, ou un code désactivé depuis, Kesh ne devine pas :
  avis `untaxed_part_undecided` (raison neuve). La TVA due ne change pas. Commit seul, qui se retire seul.
- **T6 (#2257).** Une pièce de l'ancienne année, client ou fournisseur, validée après la confirmation du passage aux
  contre-prestations reçues, est signalée avec le remède du sens inverse. Aucun montant ne change.

*Non ajouté*, parce que recommandé en Q1 mais absent de l'accord : la réserve sur le mode de calcul de l'AFC dans l'avis « sous le
seuil ».

### Reprise de la relecture (2026-12-29)

- **Arrondi aux 5 centimes (H-1).** Une facture toute ou presque toute à 0 %, au total arrondi vers le bas, ne se soldait pas (erreur
  500). Défaut d'avant pour une facture codée dès le départ, étendu par T5 à la facture recodée. La base se borne au débit du
  compte du solde, dans la formule commune ; les écritures qui passaient et la TVA due ne changent pas.
- **Avis de T6 (M-1).** Il distingue la facture payée avant le passage (rien à corriger) de celle qui était encore ouverte.
  Payée en partie avant le passage : l'avis fait d'abord saisir ces paiements, que Kesh refuse une fois la transition confirmée de nouveau.
- **Avis de T5 (M-2, L-1, L-2).** Il dit de faire d'abord réactiver un code désactivé, et « au plus de ce montant ». Quand aucune ligne à
  0 % ne porte de code, il n'y a rien à diminuer : aucun avis, et les textes le disent.
- **Échéancier (L-3).** « Seuil atteint » et « ce chiffre n'est pas fiable » ne paraissent jamais ensemble : si le chiffre lu atteint
  déjà le seuil, seul le premier reste, car l'écriture de fin d'exercice diminue en principe ce chiffre.
  *Contre-exemple, très rare* : une clôture partielle qui solde un compte de diminution et laisse le compte principal ; le chiffre lu
  est alors trop haut, et « seuil atteint » peut paraître à tort.
- **Guide de l'API (L-6).** Ligne `ACCOUNT_FROZEN` réparée.
- **Question ouverte (L-4) : Q7.**

**Q7 — Une année dont la seule ligne codée est une diminution doit-elle compter « d'après les ventes codées » ? (#2262)**

*Problème.* Une seule base de vente codée, même au débit, fait passer l'année aux « ventes codées ».
*Exemple.* 2026 sans vente codée, produits de 120 000 ; en 2026, perte de 50.00 sur une exportation de 2025 codée. Kesh affiche −50.00 au
lieu de 120 000, et ne peut plus dire « ce chiffre n'est pas fiable ». Si les produits ont été soldés, l'avis « sous le seuil » peut
paraître à tort. Existait déjà pour une facture codée ou un avoir ; T5 ajoute un cas.

- (a) Ne passer aux « ventes codées » que si l'année porte une base de vente au crédit, hors contre-passation.
- (b) Ne rien changer.

*Recommandation : (a).* Non codé : cela change le choix entre « ventes codées » et « comptes de produits », que l'accord de T3 laisse
tel quel.

## Questions

*Relevé du 2026-12-28, laissé tel quel ; la réponse est à la section précédente.*

Montants inventés. Les textes de loi ont été relus en ligne le 2026-12-28 ; phrases et versions sont à la section
« Textes consultés ». « Le décideur TVA » a déjà confirmé certaines règles ; chaque question dit lesquelles.

**Q1 — Une vente saisie avec sa seule ligne de TVA doit-elle compter dans le chiffre d'affaires de l'échéancier ? (#2262)**

*Problème.* Pour comparer le chiffre d'affaires au seuil de 100 000, Kesh additionne les lignes de vente qui portent un code
TVA. Une vente dont seule la ligne de TVA porte le code n'est pas comptée.
*Exemple.* Ventes codées 90 000, plus une vente de 12 000 dont seule la TVA (972.00) est codée. Kesh affiche 90 000 ; le chiffre
juste est 102 000. Seuls deux points sont touchés : le montant affiché, et l'avis « vous êtes passé sous le seuil » d'une
société inscrite, donné à tort si les comptes de produits sont eux aussi sous 100 000 (voir Q2). L'avis « seuil atteint » ne
vise que les sociétés non inscrites, qui n'ont pas de vente codée.
*Déjà décidé.* Compter hors TVA et selon les factures émises, par approximation, sans jamais bloquer : réponse provisoire du
registre (Q-0-3), non confirmée par le décideur TVA. La loi va dans ce sens (art. 10 al. 2bis LTVA).

- (a) Compter le montant hors TVA que cette ligne déclare. Ne changer ni le choix entre « ventes codées » et « comptes de
  produits », ni le traitement des escomptes et des pertes : en
  méthode effective, leur part à 0 % baisse déjà le chiffre, leur part soumise à la TVA non ; en TDFN, tout l'escompte le baisse.
- (b) Garder le calcul, avec la limite écrite au manuel.

*Recommandation : (a).* Le chiffre devient juste dans l'exemple. La part soumise à la TVA d'un escompte est écrite, elle aussi, par
une seule ligne de TVA : la laisser de côté garde un chiffre un peu trop haut, qui retient l'avis « sous le seuil » au lieu de le
donner à tort. Je n'ai trouvé aucun texte qui dise si un escompte réduit ce chiffre. Une année où une telle vente
serait la seule codée garde le chiffre de ses comptes de produits.
*À confirmer en même temps.* Pour **sortir** de l'assujettissement, l'AFC calcule le chiffre selon le mode choisi par
l'assujetti, factures ou paiements (Info TVA 02, ch. 6.2) ; Kesh le calcule toujours selon les factures. Exemple, hors TVA : 98 000
facturés et 103 000 encaissés, mode « paiements reçus » : Kesh annonce une baisse sous le seuil, le calcul de l'AFC non. Je
recommande de garder le calcul de la loi et d'ajouter cette réserve au texte de l'avis.
*Même question en TDFN.* Les ventes s'y écrivent TVA comprise, et Kesh n'en retire pas la TVA : 107 000 facturés s'affichent 107 000,
pour 98 982 hors TVA à 8,1 %. La loi veut le chiffre hors TVA. Dans cet exemple, la société est
sous le seuil et pourrait demander sa sortie, mais Kesh ne le lui dit pas. Kesh ne connaît pas toujours le taux de chaque vente : je recommande de
le dire à côté du chiffre et au manuel, sans recalculer.

**Q2 — Que faire quand les produits sont virés au bilan le 31 décembre ? (#2262)**

*Problème.* Une écriture de clôture remet les comptes de produits à zéro. Kesh lit alors zéro et se trompe d'avis.
*Exemple 1.* Société non inscrite, 120 000 de ventes, virées le 31.12 : Kesh n'affiche aucun chiffre et ne dit pas que le seuil
est atteint. *Exemple 2.* Société inscrite, 90 000 de ventes codées et 40 000 sans code : après le virement, Kesh annonce à tort
un passage sous le seuil.
*Déjà décidé.* Rien. Kesh n'a pas de marque pour une écriture de clôture : (a) et (b) doivent toutes deux la reconnaître à sa
forme (dernier jour de l'exercice, elle solde des comptes de produits contre un compte de bilan).

- (a) L'écarter du calcul.
- (b) Garder le calcul, dire « des comptes de produits ont été soldés le 31.12, ce chiffre n'est pas fiable », et ne pas donner
  l'avis « sous le seuil ».
- (c) Garder la limite du manuel.

*Recommandation : (b).* Si Kesh reconnaît mal l'écriture, (b) montre un avis de trop, alors que (a) donne un chiffre faux.

**Q3 — Un escompte sur une vente sans TVA doit-il diminuer le chiffre d'affaires déclaré, quand la facture n'avait pas de code ? (#2186)**

*Problème.* Une vieille facture sans code TVA, dont l'écriture a été codée après coup, reçoit un escompte. Kesh code la part
soumise à la TVA, mais pas la part à 0 %.
*Exemple.* Facture de 1000 à 8,1 %, 500 à 2,6 % et 200 à l'exportation, soit 1794.00 ; escompte de 10 %, 179.40. Les 20.00 de
la part exportée restent sans code : les chiffres 200 (total des ventes) et 220 (exportations) sont trop élevés de 20.00. La
TVA due est juste.
*Déjà décidé.* Pour une facture codée dès l'origine, Kesh code déjà cette part (C-5-21, décision du coordinateur du 2026-12-14,
non soumise au décideur TVA), sauf si l'escompte est passé sur un compte de charge : là, il avertit seulement.

- (a) Appliquer la même règle à la facture codée après coup, avec la même exception. Si la vente porte deux codes à 0 %
  (exportation et vente exclue, par exemple), ne pas deviner la répartition : avertir.
- (b) Ne rien changer.

*Recommandation : (a).* Deux factures identiques donneraient la même déclaration. L'enjeu est la justesse du formulaire, non
l'impôt.
*Laissé tel quel, sauf avis contraire.* Un escompte de quelques centimes dont la TVA s'arrondit à zéro (facture de 1081.00 payée
1080.95) n'est pas déduit du chiffre d'affaires : au plus 0.06 à 8,1 % et 0.19 à 2,6 %, sans effet sur la TVA. Trop peu pour une
règle de plus.

**Q4 — Quand traiter le changement de méthode, et confirmez-vous le traitement des factures ouvertes ? (#2254)**

*Problème.* Au passage de la méthode effective au taux de la dette fiscale nette (TDFN), Kesh refuse d'encaisser une facture
restée ouverte, et ne corrige pas les pièces de l'ancienne méthode.
*Déjà décidé.* Ces cas iront dans un epic à part (C-0-19). Restent sa date et ses règles.

| Cas inventé | Kesh aujourd'hui | Ce que disent les textes |
|---|---|---|
| Facture de 1081.00 de décembre 2027, paiements reçus dans les deux méthodes ; TDFN dès 2028 ; payée en janvier 2028 | paiement refusé ; le manuel fait régler la facture au 31.12, ce qui déclare 81.00 | aucune correction au passage : le paiement se déclare en 2028 au taux de la dette fiscale nette (à 6,2 % : 67.02) |
| Facture fournisseur de 1081.00 ouverte au même passage, payée en 2028 | paiement refusé ; le geste du manuel déduit 81.00 en 2027 | aucune déduction pour une facture payée après le passage |
| Mêmes factures, mais la société passe aussi des paiements reçus aux factures émises | paiement refusé ; le geste du manuel déclare et déduit 81.00 en 2027 | **le geste est juste** : TVA des factures client ouvertes déclarée au taux légal, impôt des factures fournisseur ouvertes déduit, dans la dernière période effective |
| La société passe à l'inverse des factures émises aux paiements reçus | non traité | la TVA déclarée et l'impôt déduit des factures ouvertes s'annulent dans la dernière période effective |
| Machines et stocks encore présents au passage | écriture à la main | impôt déduit à rendre sur la valeur restante : chiffre 415, dernière période effective ; au retour : chiffre 410, première période effective |
| Achat de 1081.00 de 2025, annulé en 2026 en TDFN | 81.00 non repris ; Kesh le dit au dépôt et demande de confirmer | à corriger quand l'annulation est comptabilisée ; chiffre du formulaire TDFN non trouvé |
| Avoir en TDFN sur une vente de l'ancienne méthode | diminution non déclarée ; Kesh avertit | chiffre 235 ; taux à appliquer non trouvé |

**Point à regarder d'abord.** Le geste du manuel (régler au 31 décembre par un compte interne) est faux si la société reste aux
paiements reçus, juste si elle passe aux factures émises (art. 79 al. 4 let. b OTVA ; Info TVA 12, ch. 2.2.4). Jusqu'ici, Kesh le
conseillait sans distinguer, au manuel mais aussi dans son message de refus (quatre langues), au guide de l'API et au manuel
d'administration. Les textes corrigés sont prêts, dans deux commits à part qui se retirent ensemble (`18de13514`, puis `2bd569c18`) et
attendent votre réponse. Ils disent aussi de ne pas payer deux fois un fournisseur : si la banque a exécuté le lot, il s'annule avec le
motif « Le débit de ce lot figure sur mon relevé », et la facture reste retenue. L'impôt sur les acquisitions d'une facture
fournisseur payée après le passage est à voir avec l'AFC : règle non cherchée.

- (a) Ouvrir l'epic sans attendre, factures ouvertes d'abord, et corriger dès maintenant tous ces textes.
- (b) Le garder pour plus tard, et corriger seulement ces textes.

*Recommandation : (a) si une société doit changer de méthode au 1er janvier prochain, (b) sinon.* Dans les deux cas, corriger les
textes : une société qui reste aux paiements reçus et suit le conseil déclare 81.00 au lieu de 67.02, et déduit un impôt qu'elle ne
peut pas déduire. L'epic doit aussi
fournir le décompte TDFN selon les paiements reçus, que Kesh ne sait pas encore faire. Un avis dès l'annulation d'un achat de
l'ancienne méthode avancerait seulement ce que Kesh dit déjà au dépôt : à voir dans l'epic. Les deux « non trouvé » sont à demander
à l'AFC.

**Q5 — Que devient la TVA des factures encore ouvertes quand la société cesse d'être assujettie ? (#2256)**

*Problème.* Selon les paiements reçus, la TVA d'une facture n'est due qu'au paiement. Si la société n'est plus assujettie ce
jour-là, Kesh refuse le paiement.
*Exemple.* Activité cessée le 30.6.2027 ; facture client de 1081.00 ouverte, payée le 15.8 : refusée.
*Déjà écrit au registre, à confirmer.* (1) La TVA des factures client ouvertes se déclare au dernier décompte (Q-2a-3).
(2) Si une telle facture n'est ensuite jamais payée, la correction est due en principe, mais aucune période de Kesh ne peut la
porter (Q-6a1-2, réponse provisoire).
*Ce que disent les textes.* En TDFN, (1) est écrit en toutes lettres (art. 82 al. 1 OTVA). En méthode effective, je n'ai trouvé
aucun texte pour la fin de l'assujettissement ; l'AFC applique la même solution à la faillite (Info TVA concernant le secteur 26,
ch. 4.2). Pour les **factures fournisseur** ouvertes, aucun texte trouvé ne donne la déduction de l'impôt préalable, que la loi lie au
paiement (art. 40 al. 2 LTVA) ; or le manuel fait aussi régler ces factures, ce qui déduit cet impôt. Rien trouvé sur (2).

- (a) Kesh propose, au dernier jour assujetti, l'écriture qui déclare la TVA des factures client ouvertes (81.00 ; en TDFN à
  6,2 % : 67.02). Leur paiement s'enregistre ensuite sans TVA.
- (b) Garder le geste du manuel pour les factures client : les régler par un compte interne avant le dernier décompte. En méthode
  effective, même résultat, à la main. En TDFN, le geste ne sert pas : Kesh le refuse pour une facture de l'ancienne méthode, et n'a pas de décompte selon les
  paiements reçus. Le manuel le dit.
- (c) Accepter le paiement après la fin, sans TVA, avec un avis : les 81.00 ne seraient jamais déclarés.

*Recommandation : confirmer (1), faire (a) dans l'epic de Q4, garder (b) d'ici là, écarter (c).* Pour les factures fournisseur,
ne plus conseiller le geste : le manuel dirait « à faire vérifier » (texte prêt, mêmes commits que Q4). Poser cette question et (2) à
l'AFC.

**Q6 — Faut-il un avis de plus quand une facture est validée après le changement de mode ? (#2257)**

*Problème.* Une facture de l'ancienne année, validée après que le passage « factures émises ↔ paiements reçus » a été confirmé,
n'entre pas dans ce passage.
*Déjà réglé.* Un encaissement annulé après le passage : Kesh avertit, règle Q-7b-1 confirmée par le décideur TVA le 2026-12-26. Un
passage confirmé sans aucune facture, puis un encaissement annulé : la concordance le signale, et une nouvelle confirmation déclare
la TVA à la bonne période.
*Exemple 1, passage aux factures émises en 2028.* Facture de 1081.00 de 2027 validée après : les 81.00 sont déclarés au paiement, et
non à la première période de 2028 (art. 106 al. 1 OTVA). Kesh avertit déjà si le passage a écrit quelque chose, et le manuel donne
le remède : annuler le passage et le confirmer de nouveau, possible seulement si aucune facture reprise n'est réglée, soldée ou annulée
depuis ; sinon, « faites vérifier ».
*Exemple 2, passage aux paiements reçus en 2028.* Même facture : les 81.00 sont déclarés en 2027, et ne sont pas retirés à la première
période de 2028 pour être déclarés au paiement (art. 106 al. 2 OTVA). La TVA est payée trop tôt, une seule fois. Kesh ne dit rien.

- (a) Ajouter l'avis à l'exemple 2, avec le même remède et la même limite.
- (b) Ne rien ajouter, et compléter le manuel.

*Recommandation : (a).* L'exemple 1 avertit déjà pour un écart de même nature. L'avis ne change aucun montant. Le reste demeure.

## Textes consultés

Relus le 2026-12-28. LTVA (RS 641.20) : versions du 1.1.2025 et du 31.3.2025, la plus récente que j'aie pu ouvrir,
identiques pour les art. 10, 14, 40 et 41. OTVA (RS 641.201) : versions du
1.1.2025 et du 1.1.2027, identiques pour les art. 79, 81, 82, 106 et 107, à un renvoi corrigé près. Publications de l'AFC : version
allemande en ligne (« Stand ab » entre parenthèses) ; les phrases françaises en sont une traduction.

| Texte | Phrase utile |
|---|---|
| LTVA 10 al. 2bis | « Le chiffre d'affaires se calcule sur la base des contre-prestations convenues (hors impôt). » |
| LTVA 14 al. 5 | annonce possible « au plus tôt pour la fin de la période fiscale au cours de laquelle le montant déterminant cesse d'être atteint » |
| LTVA 40 al. 2 | selon les contre-prestations reçues, « la dette d'impôt naît au moment de l'encaissement de la contre-prestation » |
| LTVA 41 al. 1 | « le chiffre d'affaires imposable doit être adapté au moment de la comptabilisation de la correction ou de l'encaissement effectif de la contre-prestation corrigée » |
| LTVA 41 al. 2 | « l'impôt préalable déduit doit être adapté au moment de la comptabilisation ou du règlement effectif de la contre-prestation corrigée » |
| OTVA 79 al. 3 | l'impôt préalable « doit être remboursé à l'AFC à concurrence de leur valeur résiduelle » ; déclaration « au cours de la période de décompte précédant le changement » |
| OTVA 79 al. 4, 81 al. 5 | débiteurs et créanciers ne se corrigent que si le mode change « en même temps » que la méthode |
| OTVA 79 al. 4 let. b | effective → TDFN, reçu → convenu, « dans la période de décompte précédant le changement » : « déclarer l'impôt, au taux légal, sur les postes débiteurs » et « déduire à titre d'impôt préalable l'impôt grevant les postes créanciers » |
| OTVA 81 al. 4 | déduction « dans la période de décompte suivant le changement à concurrence de leur valeur résiduelle » |
| OTVA 82 al. 1 | fin de l'assujettissement en TDFN : « en cas de décompte selon les contre-prestations reçues également les postes débiteurs, doivent être décomptés aux taux de la dette fiscale nette autorisés » |
| OTVA 106 al. 1 let. a | reçu → convenu : « décompter l'impôt sur les postes débiteurs existant au moment de ce passage », dans la période suivante |
| OTVA 106 al. 2 let. a | convenu → reçu : « déduire les postes débiteurs existant au moment de ce passage des contre-prestations reçues durant cette période de décompte » |
| OTVA 107 | mêmes corrections en TDFN, aux taux de la dette fiscale nette, quand seul le mode change |
| Info TVA 02, ch. 2.1 (1.1.2023) | la limite se calcule selon les contre-prestations convenues, sans la TVA |
| Info TVA 02, ch. 6.2 (1.1.2025) | pour la sortie : « anhand der von der steuerpflichtigen Person gewählten Abrechnungsart (vereinnahmt oder vereinbart) » |
| Info TVA 12, ch. 2.2.3 et 3.2.3 (1.1.2025) | valeur restante : chiffre 415 au dernier décompte effectif ; chiffre 410 au premier décompte effectif au retour |
| Info TVA 12, ch. 2.2.4 (1.1.2025) | effective → TDFN, reçu → reçu : « Keine Korrekturen. Alle nach dem Umstellungsdatum vereinnahmten Entgelte sind mit den bewilligten SSS abzurechnen » ; pas de déduction pour une facture payée après ; convenu → convenu : aucune correction non plus |
| Info TVA 12, ch. 18.1.3 (11.5.2026) et 18.1.4 (1.1.2025) | 235 : diminutions de contre-prestations qui doivent avoir été comprises au chiffre 200 « in dieser oder einer früheren Abrechnung » ; les cas du 415 n'incluent pas un achat annulé |
| Info TVA 15, ch. 1.3 (11.5.2026) | 220 : montants compris dans le 200 ; 235 : diminutions des prestations imposables |
| Info TVA concernant le secteur 26 (offices des poursuites et des faillites), ch. 4.2 (28.12.2017) | faillite en reçu : passage au convenu, les débiteurs ouverts se déclarent ; pas de déduction pour les créanciers non payés, à cause de l'insolvabilité |

**Non trouvé** : si un escompte ou une perte réduit le chiffre d'affaires du seuil ; le sort des factures client et fournisseur ouvertes
à la fin de l'assujettissement en méthode effective et contre-prestations reçues ; la perte constatée après cette fin ; le chiffre
TDFN d'un achat de l'ancienne méthode annulé ; le taux d'un avoir en TDFN sur une vente de l'ancienne méthode ; le cas d'une
facture de l'ancienne année écrite après le passage (l'art. 106 ne vise que les postes « existant au moment de ce passage »).

## Essais joués

- **Rouge.** Serveur : la clôture et la création remises dans deux transactions, `un_changement_refuse_laisse_l_ancien_taux_ouvert`
  échoue (l'ancien taux reste clos au 01.01.2030). Écran : la page d'avant, 5 échecs sur 26 dans `vat-rates-page.test.ts`.
- **Vert, serveur.** 71 essais sur 71 : `vat_rates_e2e`, les gardes des routes, des clés d'API et des dates en entier, les
  essais `c_tva_*` de `dates_bornes_e2e` et `les_taux_figes_par_http`.
- **Vert, écran.** `npm run check` : 0 erreur ; `npm run lint-i18n-ownership` : réussi ; `src/lib/shared`, `vat-rates` et `auth`,
  1233 essais sur 1234, le dernier (un sélecteur de l'E2E neuf, figé sur un texte) corrigé puis rejoué avec la page et la
  garde des textes, 40 sur 40.
- **Après la relecture P1.** `vat_rates_e2e` et `textes_coherents` en entier : 110 essais sur 110. Le code de production n'a pas changé.
- **Textes de Q4 et Q5, premier commit.** Serveur : `textes_coherents` et les essais du passage à la TDFN et de la fin de
  l'assujettissement, 94 sur 94. Écran : `src/lib/shared` et `reconciliation`, `npm run check` et la garde des textes, réussis.
- **Après la seconde passe ciblée.** Essai neuf `en_tdfn_un_lot_execute_annule_garde_la_facture_retenue` : lot téléchargé, confirmation
  refusée en TDFN et contre-prestations reçues, annulation avec le motif du débit au relevé ; la libération et un autre lot sont
  refusés, l'écriture banque se rattache. Serveur : `textes_coherents` et les essais choisis des transitions et des lots, 108 sur 108.
  Écran : `src/lib/shared` et `reconciliation`, 2115 sur 2115.
- **T3 à T6, rouge.** Le correctif de T5 absent, ceux de T3, T4 et T6 neutralisés : 9 échecs sur 44, tous attendus
  (`t14c_vente_codee_par_sa_seule_ligne_de_tva`, `t23d_produits_soldes_en_fin_d_exercice`,
  `l_echeancier_compte_la_base_une_seule_fois`, `convenu_vers_recu_piece_validee_apres_la_confirmation`, quatre `s2186_*` et
  `t7_quater_annee_en_contre_prestations_recues_servie`). Le cinquième `s2186_*` (part taxée arrondie à zéro, avoir), témoin de
  ce qui ne change pas, est vert avant comme après.
- **T3 à T6, vert, serveur.** 300 essais sur 300 : `vat_write_off_e2e`, `diminutions_codees_e2e`, `vat_calendar_e2e`,
  `textes_coherents` et `vat_rates_acces_garde` en entier, et les essais choisis des transitions, du solde et de l'échéancier.
- **T1 à T6, vert, écran.** `vat-calendar`, `invoices` et `src/lib/shared` : 1762 essais sur 1762 ; `npm run check` : 0 erreur ; garde des textes réussie.
- **Reprise de la relecture, rouge.** Arrondi actif : facture recodée, facture codée dès le départ et deux codes à 0 %, trois erreurs
  500 ; les deux avis ensemble (`t5b_notice_du_chiffre_non_fiable`) ; deux textes à l'écran. Une part taxée et une part à 0 %,
  arrondi actif : vert avant comme après, la borne n'y joue pas.
- **Reprise de la relecture, vert.** Serveur : 310 sur 310, `invoice_write_off` en entier compris. Écran : 1762 sur 1762,
  `npm run check` 0 erreur, garde des textes réussie.
- **Après la passe ciblée P2** (textes seuls). `textes_coherents` en entier, vert ; écran, `invoices` et `src/lib/shared` : 1731 sur 1731 ;
  garde des textes réussie.
- **Non joués** : la suite complète, `clippy`, les essais de bout en bout. Aucune capture prise.

## Notes de version

- *Paramètres → Taux de TVA* : *Changer le taux* se fait en entier ou pas du tout. Si le nouveau taux est refusé, l'ancien
  reste en vigueur. Si la réponse se perd, Kesh le dit, et recommencer ne crée pas de doublon.
- API : `POST /api/v1/vat-rates/{id}/change`, réservée à l'Administrateur en session. Les routes existantes ne changent pas.
- Passage à la TDFN ou au taux forfaitaire avec des factures ouvertes : le message de
  refus et le manuel distinguent les contre-prestations convenues des reçues, et disent comment ne pas payer deux fois un fournisseur
  dont la banque a déjà exécuté le lot. À la fin de l'assujettissement, le manuel dit quand régler
  par compte interne une facture client ; pour l'impôt préalable d'une facture fournisseur, il renvoie à l'AFC.
- *Échéancier TVA* : une vente dont seule la ligne de TVA porte un code compte dans le chiffre d'affaires approché. Quand des
  produits ont été soldés en fin d'exercice dans une année sans vente codée, Kesh dit que ce chiffre n'est pas fiable et ne donne
  plus l'avis « sous le seuil ». En TDFN et au taux forfaitaire, l'écran dit que le chiffre est TVA comprise.
- Escompte ou perte sur une facture dont l'écriture a été codée après coup : la part à 0 % diminue aussi le chiffre d'affaires
  déclaré, sous le code de la vente. Quand Kesh ne peut pas la coder, il le dit. La TVA due ne change pas ; les écritures déjà
  passées non plus.
- Une facture sans TVA dont le total est arrondi vers le bas aux 5 centimes se solde de nouveau en escompte ou en perte, au lieu
  d'une erreur.
- Facture de l'ancienne année validée après le passage aux contre-prestations reçues : Kesh avertit, et dit quoi faire selon
  qu'elle était déjà payée ou encore ouverte ce jour-là.
- API : avis `VAT_CALENDAR_TURNOVER_UNRELIABLE` ; raison `untaxed_part_undecided` de `VAT_DOCUMENT_NOT_CODED` ; raison
  `validated_after` de `VAT_TRANSITION_TO_RECONFIRM`.
