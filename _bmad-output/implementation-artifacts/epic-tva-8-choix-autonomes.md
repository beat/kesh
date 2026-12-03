# Epic TVA-8 — registre des choix autonomes

Mis à jour **par union** (jamais par écrasement) ; entrées `C-<story>-<k>` ; un numéro en double se renumérote.

## Kickoff

**C-kickoff-1 — Découpage de la partie « gels » en trois stories.**
Contexte : la conception place en 8.1 la colonne, la pose, la levée et le refus, et en 8.2 la fonction unique. Le
refus touche kesh-core, kesh-db (trois dépôts d'écriture), kesh-api (erreurs, lots), le frontend et la doc : plus de
cinq modules. Option retenue : 8.1 scindée en tva8-1a (bornes, pose, levée, écran ; la migration) et tva8-1b (refus
sur tous les chemins, inventaire) ; tva8-2 garde la fonction unique et la cause affichée. Alternatives écartées : une
story 8.1 unique (règle de splitting préventif) ; fusionner 8.1b et 8.2 (même raison). Réversible : oui (découpage).

**C-kickoff-2 — Le geste « attributs de ligne » reste à TVA-2.**
Contexte : la conception le place en 2.2 (« socle du recodage et du gel des montants »), TVA-8.1 en dépendant. Option
retenue : TVA-8 ne l'écrit pas ; il fournit la fonction de décision qu'il appellera, et, d'ici là, le `PUT` d'une
écriture dont ni la date, ni les comptes, ni les montants ne changent reste permis sous gel des montants. Alternative
écartée : écrire le `PATCH` ici (doublon avec TVA-2.2). Réversible : oui.

**C-kickoff-3 — Une seule branche d'epic, stories en branches `story/tva8-…` dans le même worktree.**
Contexte : les trois stories s'enchaînent (1a → 1b → 2). Option retenue : un worktree, une branche par story partie
de la branche d'epic et fusionnée en `--no-ff`. Réversible : oui.

## tva8-1a

**C-1a-1 — Le gel se pose sur tout compte, l'écran ne l'offre que pour un compte imputable.** Contexte : un compte
non imputable ne porte aucune ligne ; refuser côté serveur ajouterait un code et un cas (un compte peut redevenir
imputable). Option retenue : aucune garde d'état au serveur (archivé compris), action d'écran réservée aux comptes
imputables. Réversible : oui.

**C-1a-2 — La borne doit être strictement passée, pour la pose comme pour le recul.** Contexte : la contre-passation
du jour doit rester permise (conception § 7.1) ; même motif que `BOOKS_LOCK_BOUND_NOT_PAST`. Réversible : oui.

**C-1a-3 — La pose et la levée font avancer la `version` du compte**, comme l'archivage et la réactivation (validation
P1). Réversible : oui.

**C-1a-4 — Une restauration qui recule une borne s'écrit à l'audit** (`account.freeze_restored`, par compte, apparié
par numéro), sur le modèle de `books.restored` du verrou de période (validation P1). Réversible : oui.

**C-1a-5 — `frozenFullThrough` et `frozenAmountsThrough` absents de la réponse quand ils sont vides** (convention de
l'Epic 37 pour les champs additifs nullables du compte ; validation P1). Réversible : oui.

**C-1a-6 — L'audit de la pose et de la levée porte l'acteur réel** (utilisateur ou clé d'API, `Acteur`), la pose
étant ouverte aux clés `read-write` (validation P1, garde `audit_acteur_garde.rs`).

## tva8-1b

**C-1b-1 — Le lettrage système n'est pas refusé par le gel.** Contexte : la contre-passation lettre l'écriture
d'origine avec la sienne (`Origin::Reversal`, `Mode::System`), et un règlement lettre la ligne de créance de la
facture ; la conception permet la contre-passation datée après la borne. Refuser ce lettrage rendrait impossibles la
contre-passation d'une écriture gelée et le règlement d'une facture dont la créance est gelée. Option retenue : le gel
complet refuse le lettrage **manuel** seul. Alternative écartée : refuser tout lettrage d'une ligne gelée
complètement (lettre de la table § 7.2, « autres attributs refusés »). Réversible : oui. → Question produit Q1.

**C-1b-2 — Un `PUT` identique sur une écriture gelée complètement est refusé, non un no-op.** Contexte : « lecture
seule » ; un `200` laisserait croire qu'une modification a été acceptée. Sous gel des montants, le no-op reste un
no-op. Réversible : oui.

**C-1b-3 — Rang du lettrage manuel** : à la création d'un groupe, rang 4 ter ; à la dissolution, dernier refus, par une
étape ajoutée à `manual_dissolution_step` (que partage `find_group_detail`) (validation P1).

**C-1b-4 — La réaffectation juge le gel complet avant `refuse_if_exposed`** : un refus l'emporte sur un accusé
(validation P1).

**C-1b-5 — Lecture des bornes par une fonction dédiée, scopée par société** ; `validate_lines_accounts_in_tx` n'est
pas étendue (validation P1 : sinon, à la création, le gel complet se jugerait avant le contrôle d'appartenance).

## Issues à ouvrir (demandées à l'orchestrateur, pas d'accès GitHub ici)

- *(tva8-1b, validation P1)* Les prédictions de lecture `SettlementCancelBlocker`, `blockers[]` de l'aperçu de
  réévaluation et `manually_letterable` n'annoncent pas `ACCOUNT_FROZEN` : à traiter par tva8-2 ou ici, sinon une
  issue par prédiction (AC-9 bis de tva8-1b).

## tva8-2

**C-2-1 — Une seule ligne pour les deux gels d'exercice** dans la table (exercice clos, exercice postérieur clos :
même verdict, même levée) ; six causes, trois gestes (validation P1).

**C-2-2 — Pour les écrivains du journal, tout verdict autre que `Allowed` est un refus** : ils n'ont aucun canal
d'accusé ; l'accusé n'existe que pour les gestes d'attributs qui le portent déjà (réaffectation analytique, 36-16a)
(validation P1).

**C-2-3 — Le lettrage manuel ne lit que les gels de compte, et seulement `Refused`** : sa règle de période (au moins une
ligne ouverte) reste la sienne ; appliquer `OtherAttributes` aux gels de période l'aurait durci (validation P1).

**C-2-4 — `modificationBlockedBy` reçoit une quatorzième valeur, `ACCOUNT_FROZEN_FULL`** (avant `PERIOD_LOCKED`) ; le
gel des montants n'est pas un motif de lecture seule (validation P1).

**C-2-5 — La cause d'un gel est structurée `{ code, label, details }`**, pour que l'écran forme la date en forme suisse
(validation P1).

**C-2-6 — `editPermission` sur le seul `GET` détail d'une écriture**, absent de la sortie MCP (inchangée) (validation P1).

**C-2-7 — La réaffectation garde son rang et sa source d'accusé** (l'exposition aux périodes closes) ; le gel complet
s'y ajoute par la fonction (validation P1).

## Questions produit

**Q1 (tva8-1b)** — Sous gel complet, le lettrage automatique d'un règlement ou d'une contre-passation qui touche une
ligne gelée est permis (C-1b-1) ; seul le lettrage manuel est refusé. La table § 7.2 de la conception dit « autres
attributs refusés ». Proposition retenue en attendant : permis, pour que régler une facture ancienne et contre-passer
une écriture gelée restent possibles.
