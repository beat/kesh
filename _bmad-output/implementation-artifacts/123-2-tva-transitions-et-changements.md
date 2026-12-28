# Story 123-2 : TVA, transitions et changements de méthode

Status: done

*Fiche écrite le 2026-12-28, code lu à `fb5b2a22a`. Une issue corrigée (#1763) ; cinq décrites pour décision, parce que leur
correction changerait ce que Kesh calcule, déclare ou écrit : elle attend la réponse du mainteneur et du décideur TVA.
Aucune migration.*

## Story

En tant qu'Administrateur d'une société assujettie,
je veux qu'un changement de taux se fasse en entier ou pas du tout,
afin qu'un refus ou une coupure ne laisse pas une période sans taux.

## Issues et verdicts

| Issue | Verdict | Geste |
|---|---|---|
| #1763 | corrigée | route `POST /api/v1/vat-rates/{id}/change`, un seul appel depuis l'écran |
| #2262 | vraie, en attente | questions Q1 et Q2 |
| #2186 | vraie en partie, en attente | question Q3 ; déjà réglée pour une facture codée (C-5-21) |
| #2254 | vraie, hors du lot | question Q4 ; epic dédié (C-0-19, fiche 86-8) |
| #2256 | vraie, en attente | question Q5 |
| #2257 | cas 1 déjà traité ; cas 2 et 3 en attente | question Q6 |

## #1763 — Changer un taux, tout ou rien

**Défaut.** L'écran *Taux de TVA* clôturait l'ancien taux par un `PUT`, puis créait le nouveau par un `POST`. Si le second
appel échouait, l'ancien taux restait clos et rien ne le remplaçait.

**Correctif.**

- `POST /api/v1/vat-rates/{id}/change` `{ rate, validFrom, version }` → `201 { closed, created }`. Clôture et création dans
  une seule transaction, sous le verrou de la société.
- Mêmes contrôles et mêmes refus que `PUT` puis `POST` : la route appelle les fonctions des deux routes existantes
  (`modifier_dans`, `creer_dans`), dont le comportement ne change pas. Aucun code d'erreur neuf.
- Deux entrées d'audit, `vat_rate.updated` et `vat_rate.created`, sous l'acteur de la requête.
- Réservée à l'Administrateur en session, comme les autres mutations des taux : une clé d'API est refusée.
- L'appel rejoué avec la même version est refusé (`409`), sans doublon.
- L'écran n'envoie qu'un appel. Sur une coupure ou un délai, il dit que le taux a peut-être été changé, et relit la liste.
  Trois textes « ancien taux clôturé, nouveau non créé » retirés dans les quatre langues, un ajouté.

**Tests.** `vat_rates_e2e` : `changer_un_taux_clot_et_cree_puis_le_rejeu_est_refuse`,
`un_changement_refuse_laisse_l_ancien_taux_ouvert` (six refus),
`changer_un_taux_est_reserve_a_l_administrateur_de_la_societe` ; `vat_return_freezes_e2e` : `les_taux_figes_par_http`
(refus `VAT_RATE_FROZEN`) ; `dates_bornes_e2e` : `c_tva_changement`. Écran : `vat-rates-page.test.ts`. E2E ajouté à
`vat-rates-form.spec.ts`, non joué. Inventaires des routes, des clés d'API, des dates et compte du manuel mis à jour.

## Questions

Les articles cités le sont d'après le registre et l'issue ; ils n'ont pas été relus ici. Les montants sont inventés.

**Q1 — Une vente codée par sa seule ligne de TVA compte-t-elle dans le chiffre d'affaires de l'échéancier ? (#2262)**
Ventes codées : 90 000 en lignes de base, plus une vente dont seule la ligne de TVA est codée (TVA 972.00, base déclarée
12 000). Kesh montre 90 000 ; le chiffre réel est 102 000. L'avis « sous le seuil » est retenu si cette vente crédite un
compte de produit, car il lit aussi le mouvement des produits. Règle du registre : C-4-5 ne compte que les lignes de base ;
Q-0-3 demande les prestations non exclues, hors TVA, sur les contre-prestations convenues (art. 10 al. 2bis LTVA).

- (a) Compter la base déclarée d'une ligne de TVA de vente dont le groupe n'a ni ligne de base ni ligne différée. La part
  taxée d'un escompte codé, écrite de cette façon au débit, diminuerait alors aussi le chiffre.
- (b) Garder le calcul et la limite écrite au manuel.

Recommandation : (a), conforme à Q-0-3 ; le règlement d'une vente en reçu n'est pas compté deux fois.

**Q2 — Que faire du virement des produits au 31 décembre ? (#2262)** Société sans vente codée : 120 000 de produits, virés
au résultat le 31.12. Le mouvement devient nul, Kesh ne montre aucun chiffre et n'avertit pas. Kesh n'a aucune marque pour
reconnaître une écriture de clôture.

- (a) Écarter du mouvement une écriture du dernier jour de l'exercice qui solde des comptes de produits contre un compte
  de bilan. Risque : une vraie correction de ce jour, de même forme, serait écartée.
- (b) Garder le calcul et avertir quand une telle écriture existe.
- (c) Garder la limite du manuel.

Recommandation : (b), qui ne devine pas le sens d'une écriture.

**Q3 — Faut-il coder les deux parts restantes d'un escompte ou d'une perte ? (#2186)**
Cas 1 : facture sans code de 1000 à 8,1 %, 500 à 2,6 % et 200 à 0 %, dont l'écriture de vente a été recodée ; escompte de
179.40. La part à 0 %, 20.00, reste sans code : les chiffres 200 et 220 sont trop élevés de 20. Pour une facture codée, la
règle C-5-21 écrit déjà cette part. Cas 2 : facture de 1081.00 à 8,1 %, réglée de 1080.95, escompte de 0.05 : la TVA
corrigée s'arrondit à 0.00, et 0.05 manque au chiffre 235. La TVA due est exacte dans les deux cas.

- (a) Étendre C-5-21 aux deux cas.
- (b) L'étendre au cas 1 seulement.
- (c) Ne rien changer.

Recommandation : (b). Le cas 2 reste sous 7 centimes de base à 8,1 % et sous 20 centimes à 2,6 %, et une base imposable
sans ligne de TVA ferait paraître un avertissement de TVA oubliée.

**Q4 — Quand traiter le changement de méthode ? (#2254)** Facture de 1081.00 de décembre 2027 en méthode effective et
contre-prestations reçues ; 2028 en TDFN ; encaissement en janvier 2028 : refusé, et les 81.00 ne sont déclarés que par le
contournement du manuel. Achat de 1081.00 de 2025, contre-passé en 2026 en TDFN : les 81.00 déduits ne sont repris nulle
part. Le registre renvoie ces cas à un epic dédié (C-0-19 ; art. 79, 81 et 107 OTVA ; fiche 86-8).

- (a) L'epic dédié, les factures ouvertes d'abord, puis l'impôt préalable et les stocks.
- (b) D'ici là, un avertissement à la contre-passation d'une ligne codée d'une année d'une autre méthode.

Recommandation : (a), le chiffre et la période de chaque correction étant confirmés avant le code ; (b) seulement si
l'epic n'est pas proche.

**Q5 — Que devient la TVA en attente à la fin de l'assujettissement ? (#2256)** Facture de 1081.00 en contre-prestations
reçues, ouverte au 30.6.2027, dernier jour assujetti ; encaissée le 15.8 : refusée. Aucune règle au registre, aucun article
vérifié.

- (a) Kesh propose, au dernier jour assujetti, une écriture qui porte la TVA des pièces ouvertes (81.00) au dernier
  décompte, comme la transition reçu → convenu ; les règlements suivants s'enregistrent alors sans TVA.
- (b) Garder le contournement du manuel (règlement par compte interne avant le dernier décompte).
- (c) Admettre le règlement après la fin, sans TVA, avec un avertissement : les 81.00 ne seraient jamais déclarés.

Recommandation : (a) ; (b) d'ici là ; jamais (c). À décider aussi : la perte d'une créance jamais encaissée après la fin.

**Q6 — Faut-il avertir dans les deux cas restants d'une transition ? (#2257)** Cas 1 : Kesh avertit déjà, et la règle
Q-7b-1 est confirmée. Cas 2 : transition reçu → convenu de 2028 confirmée, puis validation d'une facture de 1081.00 datée de
2027 : 81.00 restent au compte différé jusqu'au règlement ; Kesh avertit. Dans le sens convenu → reçu, la pièce garde sa TVA
à la période de sa date. Cas 3 : transition de 2028 sans aucune pièce, puis annulation d'un encaissement de 2027 : aucun
avis, mais la transition redevient « à passer » avec la pièce, et la confirmer déclare les 81.00 en 2028/1 (tests
`transition_vide_puis_encaissement_annule` et `transition_vide_puis_paiement_annule`).

- (a) Garder ; la concordance signale la transition à passer.
- (b) Avertir à l'annulation dès qu'une transition de l'année suivante est à passer. Une confirmation vide ne laisse
  aucune trace : l'avis paraîtrait aussi avant toute première confirmation.

Recommandation : (a). Aucune TVA n'est perdue.

## Essais joués

- **Rouge.** Serveur : la clôture et la création remises dans deux transactions, `un_changement_refuse_laisse_l_ancien_taux_ouvert`
  échoue (l'ancien taux reste clos au 01.01.2030). Écran : la page d'avant, 5 échecs sur 26 dans `vat-rates-page.test.ts`.
- **Vert, serveur.** 71 essais sur 71 : `vat_rates_e2e`, les gardes des routes, des clés d'API et des dates en entier, les
  essais `c_tva_*` de `dates_bornes_e2e` et `les_taux_figes_par_http`.
- **Vert, écran.** `npm run check` : 0 erreur ; `npm run lint-i18n-ownership` : réussi ; `src/lib/shared`, `vat-rates` et `auth`,
  1233 essais sur 1234, le dernier (un sélecteur de l'E2E neuf, figé sur un texte) corrigé puis rejoué avec la page et la
  garde des textes, 40 sur 40.
- **Non joués** : la suite complète, `clippy`, les essais de bout en bout. Aucune capture prise.

## Notes de version

- *Paramètres → Taux de TVA* : *Changer le taux* se fait en entier ou pas du tout. Si le nouveau taux est refusé, l'ancien
  reste en vigueur. Si la réponse se perd, Kesh le dit, et recommencer ne crée pas de doublon.
- API : `POST /api/v1/vat-rates/{id}/change`, réservée à l'Administrateur en session. Les routes existantes ne changent pas.
