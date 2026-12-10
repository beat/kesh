# Story 85-8 : Solde de l'Epic 85

Status: drafted

*Epic 85 « Les documents codés » (TVA-5). Fiche **cadre**, écrite au kickoff : la dette réelle n'existe pas encore (aucun
code de l'epic n'est développé). Elle fixe le plafond, les sources de dette à relever en fin d'epic, les contrôles
d'un tenant et la forme des notes de version. Elle se **complète** quand 85-1 à 85-7b sont terminées (contenu retenu,
comme la 84-7), puis repasse une validation sur ce contenu avant le développement.*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'Epic 85 laissent dans leur périmètre, dans un plafond fixé d'avance, et
relire d'un tenant le manuel, le contrat de l'API et les notes de version de l'epic**,
afin que **l'epic entre dans `main` sans dette connue dans son périmètre, avec une documentation d'une seule voix**.

## Contexte

- Fichier d'epic, § « Story de solde — plafond » : **3 issues** de dette des stories de l'epic (LOW de revue hors
  périmètre, constats tracés pendant l'epic) ; le reste s'ouvre en issue (« on trace toujours » : on ne ferme jamais un
  défaut réel pour tenir le chiffre).
- § « Issues peu coûteuses des modules touchés » : liste demandée au mainteneur dans le message de début ; si elle
  arrive, cette story en prend une ou deux (P3, P4) parmi les factures, avoirs, articles et factures fournisseur, en
  plus du plafond, déclarées ici avant le développement.
- `CLAUDE.md` § *Priorités des défauts* (tarir la source, puis solder ; l'étiquette `bug` décrit un comportement faux
  visible) ; § *Travailler à plusieurs développeurs* (CHANGELOG assemblé à la release depuis les notes des fiches ; PDF
  des manuels non commités).

## Acceptance Criteria

1. **AC-1 — Contenu retenu** (à compléter en fin d'epic, avant la validation de contenu) : au plus **trois** entrées
   de dette des stories de l'epic, choisies par priorité (P1, puis P2, puis P3), chacune avec son origine (story, passe
   de revue, finding), son critère de fin testable et ses tests. Les entrées non retenues sont écrites dans un fichier
   d'issues à ouvrir (hors dépôt), une issue par problème, avec priorité et étiquette.
2. **AC-2 — Recoupements avec le mainteneur** : si l'Epic 70 (prix datés, `product_type`) ou l'Epic 101 (101-4, 101-5,
   101-6) sont entrés dans `main` avant la fin de l'epic, la branche les a repris et cette story vérifie : (a) la
   proposition « exclu » du type de produit devenue proposition de code (Q-4a-1) ; (b) le type de prix valant pour tous
   les prix datés d'un article ; (c) les dialogues de la fiche d'une facture (101-4) gardent l'effacement du message à
   l'ouverture avec les champs de code ; (d) l'acteur des clés d'API (101-6) sur les sites d'écriture neufs de l'epic
   (`audit_acteur_garde.rs`). Chaque écart est une entrée de dette (AC-1) ou une issue.
3. **AC-3 — Interface avec la story 8.3 de l'Epic 88** : la signature de la branche `gross` (85-3), le refus
   `PRICE_TYPE_NOT_SERVED` et la constante frontale *TTC non servi* (85-4b) sont relus contre la fiche 8.3 si elle
   existe ; un écart s'écrit au fichier d'epic et à la fiche 8.3 (par son propriétaire).
4. **AC-4 — Manuel FR d'un tenant** (`docs/manual/fr/` : facturation, articles, contacts, avoirs, solde, factures
   fournisseur, chapitre TVA) relu contre le code de l'epic ; **PDF contrôlé** (régénéré localement, non commité),
   aplati avant tout `grep` (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; les « à confirmer » (mention
   d'autoliquidation, chiffre 38x) sont signalés comme tels.
5. **AC-5 — `docs/api-external.md` d'un tenant** : chaque champ, refus et avertissement neuf de l'epic (fichier d'epic,
   § Contrat de l'API) est décrit une fois, au bon endroit, avec ⚠️ pour chaque changement de contrat ; recompte des
   codes neufs contre `errors.rs`.
6. **AC-6 — Notes de version assemblées** au fichier d'epic (§ « Notes de version ») depuis les notes des fiches : en
   tête, ⚠️ sauvegarde complète avant la mise à jour (migration) ; ⚠️ changements de contrat ; limite : documents des
   années en TDFN, taux forfaitaire, reçu non codés (Epics 86, 87) ; prix TTC non servis (Epic 88, story 8.3).
7. **AC-7 — Registre et statuts** : registre des choix complet (toutes les entrées `C-` et `Q-` des fiches reportées) ;
   `sprint-status.yaml` à jour ; compteurs recomptés à la source (`sitesTotal`, audit des migrations).

## Tâches

- [ ] T0 — En fin d'epic : relever la dette (rapports de revue `kesh-gate-logs/epic-tva/epic-85/`, Dev Agent Records,
      sections « à reprendre ailleurs »), retenir au plus trois entrées, compléter AC-1, repasser la validation.
- [ ] T1 — Dette retenue (tests d'abord).
- [ ] T2 — Recoupements, interface 8.3.
- [ ] T3 — Manuel, `docs/api-external.md`, notes de version, registre.

## Dépendances

- **Toutes les stories de l'epic** (85-1 à 85-7b), terminées et fusionnées dans la branche.

## Choix autonomes et questions produit

- **C-8-1** — Fiche cadre au kickoff, complétée en fin d'epic (comme la 84-7, écrite après les autres) : inventer de la
  dette avant le code serait faux.
- **C-8-2** — Plafond de 3 issues (registre C-0-12).

## Notes de version

*Sans objet propre : cette story assemble celles de l'epic.*

## Change Log

- 2026-12-10 — Fiche cadre créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute
  de place). Statut `drafted`.
