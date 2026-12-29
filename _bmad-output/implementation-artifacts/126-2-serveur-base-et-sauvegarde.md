# Story 126-2 : envoi d'e-mails, démarrage, sauvegarde et données de démonstration (lot 6B)

Status: review

*Sept issues, code lu à `fc7cfeab2` (branche `epic/solde-v5`). Ni migration, ni règle comptable ou de TVA. Une rupture de l'API externe (#2332), marquée ⚠️, dans son propre commit.*

## Story

En tant qu'utilisateur ou administrateur de Kesh,
je veux que Kesh dise juste ce qui est parti, ce qui est enregistré et ce qui est refusé,
afin de ne pas envoyer deux fois, ni travailler sur une base incomplète.

| Issue | Prio | Fichier principal | Verdict |
|---|---|---|---|
| #2332 | P2 | `routes/invoice_email.rs`, `errors.rs`, page de la facture | corrigée ⚠️ |
| #725 | P3 | `routes/admin.rs` | corrigée **en partie** (l'attente) ; reste ouverte |
| #921 | P2 | `kesh-db/src/version.rs` | corrigée |
| #538 | P3 | `kesh-seed/src/lib.rs` | corrigée |
| #2275 | P3 | `routes/invoice_email.rs`, `reminder-error-label.ts` | corrigée |
| #989 | P3 | `rejeu_interblocage_e2e.rs` | corrigée (test seulement) |
| #2211 | P3 | `scripts/e2e-veille-pool.sh` | corrigée (outillage), avec une limite écrite |

## Geste et test par issue

- **#2332** — L'e-mail parti, l'enregistrement en échec : `409 EMAIL_SENT_NOT_RECORDED` au lieu de `500`/`503`, trace d'audit `invoice.emailed` avec `recordFailed: true`, avertissement à l'écran, fenêtre fermée, facture relue. Si la base ne répond plus du tout, la trace manque aussi : le journal du serveur la porte. Tests : `envoi_parti_mais_non_marque_est_un_409_avec_trace`, et un cas de `invoice-send-email-unknown-page.test.ts`.
- **#725** — L'export et l'import complets attendent le verrou 30 secondes au plus, puis rendent `409 BACKUP_IN_PROGRESS`. Le délai ne couvre que l'attente : une opération qui a le verrou n'est jamais interrompue. Reste : `garde_hors_restauration` (récupération des cours) attend encore sans limite. Tests : `verrou_fige_export_et_import_rendent_409`, garde `gardes_possedes`.
- **#921** — Table `_kesh_version` absente : refus de démarrer **si** `_sqlx_migrations` porte, réussie, la migration qui la crée. Sinon la base est neuve ou son installation s'est arrêtée avant cette migration, et Kesh démarre. Condition plus étroite que la lettre de la décision (« des migrations déjà appliquées ») : une installation interrompue doit pouvoir reprendre. Tests : base neuve, registre vide, installation interrompue, base restaurée avec sa table (toutes démarrent), base migrée sans la table (refus) ; le binaire réel aussi (`base_migree_sans_table_de_version_refuse_de_demarrer`).
- **#538** — Le chargement de démonstration s'écrit en une seule transaction, l'état de l'assistant verrouillé et contrôlé en premier, rejouée sur interblocage. Tests : les `seed_demo_*` de `onboarding_audit_e2e.rs`.
- **#2275** — `details.timeout: true` sur la facture du lot dont l'envoi a dépassé 45 secondes, texte propre à l'écran ; un échec ordinaire ne dit plus « a pu partir ». Tests : `lot_serveur_muet_une_tentative_puis_les_autres_non_tentees`, `send_reminder_batch_smtp_failure_is_per_invoice`, `reminder-error-label.test.ts`.
- **#989** — Le test ne ferme le cycle qu'une fois la requête de la route en attente depuis 100 ms. Les motifs seuls ne suffisent pas : la requête qui verrouille M est aussi celle qui attend Y.
- **#2211** — Colonne `CLIENT` (`nom/pid`) et lignes `client` au relevé, par le port source. Limite : par le port publié d'un conteneur, MariaDB voit le port du relais de Docker ; `docs/testing.md` dit comment l'éviter. Test : cas 9 bis de `e2e-veille-pool.test.sh`.

## Essais joués

- **Rouge** (corrections neutralisées, 24 tests) : 13 échecs, au moins un pour chacune des #2332, #725, #921, #538 et #2275. À l'écran, 1 échec pour #2332 et 2 pour #2275 avec l'ancien code.
- **Vert**, au code de `40b256215` : 513 tests Rust sur 513 (envoi d'e-mails, sauvegarde automatique, assistant, démarrage, interblocages, version, gardes de textes et de catalogues).
- **Répétition**, même code : dix passages des tests de version et du test de #989, sans échec. Le défaut de #989 est intermittent et n'a pas été reproduit : son rouge n'a pas été vu.
- **Écran** : 152 tests sur 152 (9 fichiers) ; `npm run check` 0 erreur ; `lint-i18n-ownership` passé.
- **Veille du pool** : `scripts/tests/e2e-veille-pool.test.sh` passé (34 contrôles).
- Non joués : `clippy`, la suite complète, l'E2E et les captures (à l'assemblage).

## Captures à prendre

- Facture validée : avertissement « e-mail envoyé, non enregistré » (spec d'envoi d'e-mail, réponse `409` simulée).
- Rappels : compte rendu d'un lot avec un délai dépassé et une facture non tentée.
- Administration, sauvegarde : message « Une sauvegarde ou une restauration est déjà en cours » après 30 secondes.

## Notes de version

- ⚠️ **API** — `POST /invoices/{id}/send-email` : quand l'e-mail est parti mais que Kesh n'a pas pu l'enregistrer, la réponse est `409 EMAIL_SENT_NOT_RECORDED`, et non plus `500` ou `503`. Ne pas renvoyer. L'écran l'affiche en avertissement. (#2332)
- L'export et l'import complets répondent « Une sauvegarde ou une restauration est déjà en cours » (`409 BACKUP_IN_PROGRESS`) après 30 secondes d'attente ; ils attendaient sans limite. Ces routes sont réservées à une session d'administrateur, le guide de l'API externe ne les décrit pas. L'opération en cours n'est jamais interrompue. (#725)
- Kesh refuse de démarrer sur une base déjà installée dont la table de version a disparu, au lieu de la prendre pour une installation neuve. Restaurez alors une sauvegarde complète. (#921)
- Le chargement des données de démonstration s'écrit en entier ou pas du tout. (#538)
- Rappels par lot : le compte rendu dit qu'un envoi resté sans réponse a pu partir ; l'API le porte dans `details.timeout`. (#2275)
