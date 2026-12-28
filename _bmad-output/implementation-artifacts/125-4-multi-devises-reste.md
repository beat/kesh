# Story 125-4 : multi-devises, reste (lot 5D)

Status: review

*Lot de l'epic de solde, parti de `epic/solde-v2` `b09db5f22`. Huit issues lues au code avant toute correction. Aucun montant calculé ne change. Ni migration, ni route, ni champ, ni code d'erreur neufs.*

## Issues

| Issue | Verdict |
|---|---|
| #1279 | corrigé (tests) |
| #1287 | déjà corrigé (Story 113-6b), test ajouté |
| #1292 | sorti : code d'erreur rendu par l'API, question posée |
| #1300 | corrigé (test) ; la moitié TVA n'a plus d'objet |
| #1304 | mesuré, code laissé |
| #1310 | corrigé : deux interruptions atteignables, hors des sites cités |
| #1322 | corrigé (écrans) ; côté serveur, pas une copie |
| #1379 | sorti : limite de fréquence et refus neufs, question posée |

## Gestes et tests

- **#1279.** Les courses « première ligne » et « lien bancaire » passaient sans les lectures verrouillantes : la première lecture ordinaire venait après l'attente, donc sur un état à jour. Le changement de devise s'y fait maintenant dans une transaction dont l'instantané est ouvert avant l'attente. La course « réglages de facturation » vérifie en plus que le changement attend les réglages sans tenir le compte. Preuve par retrait du verrou : les trois rougissent. Pour la troisième, le retrait échoue avant cette vérification ; une seconde mutation l'éprouve : le verrou des réglages pris après le compte, la lecture du compte est refusée (erreur 1205) et le test rougit.
- **#1287.** Le battement d'activité écrivait la session en la cherchant par son jeton ; un import, qui vide puis remplit la table des sessions, s'interbloquait avec lui. La Story 113-6b l'a fait passer par la clé primaire (`SET_IDLE_DEADLINE_SQL`). Le test `battement_pendant_un_import_attend_sans_interblocage` rend l'erreur 1213 si l'écriture repasse par le jeton. Il ne couvre que le battement, seul suspect nommé par l'issue ; les autres écritures pendant un import n'ont pas été éprouvées.
  Phrase proposée pour fermer l'issue : « Le battement d'activité, seul suspect nommé ici, ne s'interbloque plus avec un import depuis la Story 113-6b ; un test le tient. La requête victime du relevé d'origine n'a jamais été identifiée, et la déconnexion, le renouvellement et les révocations pendant un import n'ont pas été éprouvés : si l'erreur 1213 revient, ouvrir une nouvelle issue avec la requête en cause. »
- **#1300.** `balance_agee_inchangee` tournait sans facture : une facture ouverte de 73.00 CHF y est, et aucun autre montant. Le rapport de TVA par taux a été retiré par la Story 83-6 ; la lecture en CHF d'une ligne en devise pour le décompte est tenue par `une_ligne_en_devise_est_lue_en_chf` (`vat_form_repository.rs`).
- **#1304.** Mesure sur 200 000 lignes et 200 comptes, médiane de neuf : la balance entière prend 1796 ms avec les sommes en devise, 1498 ms sans, soit 298 ms ou 20 % de plus. Ses limites : la requête est une copie simplifiée de celle du rapport, et tous les comptes y sont en francs. Pour un compte du grand livre, 8 ms avec et 13 ms sans : l'écart est du bruit, aucun surcoût n'est établi. Code laissé : 0,3 s sur un tel volume ne vaut pas deux formes de la requête à garder égales. La mesure est reportée au commentaire de `trial_balance.rs`.
- **#1310.** Les sites cités sont corrigés (`purchase_invoice_totals`, Story 111-1) ou bornés : un avoir relit des lignes stockées en `DECIMAL(19,4)`, 200 au plus par facture. Deux autres sommes interrompaient la requête, montants de la requête non bornés : la conversion entre devises (solde du compte de conversion, écart de change) et la ventilation d'une transaction (`validate_split_balance`). La première rend le `400 VALIDATION_ERROR` d'un total trop grand, déjà rendu par `POST /journal-entries` ; la seconde, le refus de déséquilibre existant. Tests : `conversion_sommes_qui_debordent_rendent_400`, `validate_split_balance_somme_qui_deborde_est_un_desequilibre`.
- **#1322.** Une seule définition de `syncDerivedChf` (`syncRow` retirée), `usableFxAccount`, `rateIndicatorLabel` et `decimals`. `validate` de la conversion et `draft_to_new_entry` font deux passages opposés, dans deux crates : laissés. Aucun texte ne change à l'écran. `sitesTotal` : 6769 − 4 = 6765.

## Questions

### #1292 : quel refus rendre quand un compte tenu en devise est choisi là où Kesh n'écrit qu'en francs ?

**Ce qui se passe.** Certains gestes passent une écriture en francs seulement. Si le compte choisi est tenu en euros, Kesh refuse, et rien n'est écrit. Le refus est juste, sa phrase ne l'est pas : « Ligne 2 : le compte est tenu en devise, saisissez le montant en devise et le cours. » La personne n'a saisi aucune ligne, et ce geste n'a pas de champ pour un montant en devise.

**Où.** Quatre endroits : rapprocher à la main une transaction bancaire d'un compte ; ventiler une transaction sur plusieurs comptes ; accepter plusieurs propositions à la fois, quand l'une est une ventilation ; saisir un solde d'ouverture pour un compte PayPal ou Stripe tenu en devise, à sa création ou après.

**Qui le voit.** À l'écran, personne en usage normal : les deux fenêtres de rapprochement ne proposent aucun compte en devise, et la page des comptes bancaires n'affiche pas le solde d'ouverture pour un tel compte. Seul un programme qui utilise l'API reçoit ce refus. Ailleurs (factures, règlements, règles bancaires), Kesh rend déjà un refus plus clair, qui nomme le compte et sa devise.

- **(a) Rendre partout le refus clair**, avec le compte et sa devise. **Recommandé.** Prix : le code d'erreur change (`ACCOUNT_REQUIRES_CURRENCY` devient `ACCOUNT_IN_FOREIGN_CURRENCY`) ; un programme qui lit l'ancien code doit suivre, et la release l'annonce. Pour le solde d'ouverture, la phrase devrait aussi dire quoi faire : le saisir sur l'écran des soldes d'ouverture, qui accepte les devises.
- **(b) Garder.** Rien ne casse ; la phrase reste trompeuse pour ces programmes.

### #1379 : faut-il limiter le nombre de cours de change qu'une personne peut demander à l'AFC ?

**Ce qui se passe.** Kesh va chercher les cours sur le site de l'AFC, un mois ou un jour à la fois, toutes devises ensemble. Une seule demande part à la fois pour toute l'installation, et elle peut durer vingt secondes si l'AFC répond mal ; les autres attendent. La même période n'est pas redemandée avant quinze minutes, mais rien ne limite le nombre de périodes différentes : un programme en boucle pourrait faire attendre les autres sociétés et appeler l'AFC sans arrêt. Il lui faut un accès de comptable ou d'administrateur.

**Ce qui limite déjà le risque.** Kesh récupère seul les cours des exercices ouverts, 36 périodes au plus par passage. Une attente n'empêche jamais de tenir les comptes : le cours se saisit à la main.

**L'effet d'une limite à l'écran.** Les écrans demandent d'eux-mêmes un cours qui manque : écriture, conversion, soldes d'ouverture. La page des cours et la réévaluation ont un bouton. Une reprise de plusieurs années peut donc en demander beaucoup : 14 par exercice au plus (douze mois, l'ouverture, la clôture), soit 70 pour cinq ans, 140 pour dix. Les 30 par heure proposés par l'issue bloqueraient une reprise dès la troisième année. Au-delà de la limite, le formulaire dirait « Aucun cours n'est disponible pour ce mois : saisissez le cours ou le montant CHF », ce qui est faux : le cours existe. La page des cours afficherait « Trop de tentatives ».

- **(a) Garder. Recommandé.** Le risque est faible, et une limite assez large pour une reprise protège peu : 150 demandes de vingt secondes occupent encore la file cinquante minutes.
- **(b) Limiter à 150 demandes par heure**, par utilisateur ou par clé d'API : dix exercices (140) et une marge. Ne compter que les appels réellement faits à l'AFC, non les réponses déjà en mémoire. Ajouter aux formulaires un message exact : « Trop de cours demandés : réessayez plus tard, ou saisissez le cours. »
- **(c) Espacer la récupération automatique** à trois ou six heures, au lieu de quinze minutes après une connexion. Moins d'appels à l'AFC, mais une reprise se remplit moins vite, et une boucle n'est pas arrêtée.

L'issue propose aussi de refuser une demande quand trop d'autres attendent. À écarter : ce refus toucherait la personne qui arrive, non celle qui encombre la file.

## Essais

- **Rust, rouge** (verrous retirés, écriture de session par le jeton, sommes non bornées) : cinq tests en échec, ceux de #1279 (trois), #1287 et #1310 ; `balance_agee_inchangee` passe, il garde sans rien corriger. Ventilation, ancien code : le test neuf en échec, sur 7 joués.
- **Rust, ordre des verrous inversé** : 3 courses jouées, 1 en échec, celle des réglages de facturation, sur la vérification visée. Code de production remis à l'identique.
- **Rust, vert** : 118 joués, 118 passés, sur le code des commits `ab5ae6286` à `01eb75ec5` (cinq binaires de test et les tests d'équilibre de `kesh-core`) ; ventilation, 7 joués, 7 passés.
- **Écran** : 1180 tests joués, 1180 passés (écritures, soldes d'ouverture, garde des clés) ; `npm run check` 0 erreur, 32 avertissements ; `lint-i18n-ownership` passé.
- **Non joués** : clippy, parcours Playwright, suite complète. Aucune capture à prendre : rien ne change à l'écran.

## Notes de version

- Une conversion entre devises ou une ventilation envoyée à l'API avec des montants démesurés est refusée avec un message, au lieu d'interrompre la requête (#1310).
