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

- **#2332** — L'e-mail parti, l'enregistrement en échec : `409 EMAIL_SENT_NOT_RECORDED` au lieu de `500`/`503`, trace d'audit `invoice.emailed` avec `recordFailed: true`, avis à l'écran qui reste affiché jusqu'à sa fermeture, fenêtre fermée, facture relue. Si la base ne répond plus du tout, la trace manque aussi : le journal du serveur la porte. Le marquage est rejoué sur interblocage, sans renvoyer l'e-mail, et la réponse se calcule avant l'envoi. Tests : `envoi_parti_mais_non_marque_est_un_409_avec_trace`, `marquage_rejoue_sur_interblocage_sans_renvoyer_l_e_mail`, et un cas de `invoice-send-email-unknown-page.test.ts`.
- **#725** — L'export et l'import complets attendent le verrou 30 secondes au plus, puis rendent `409 BACKUP_IN_PROGRESS`. Le délai ne couvre que l'attente : une opération qui a le verrou n'est jamais interrompue. Reste : `garde_hors_restauration` (récupération des cours) attend encore sans limite. Tests : `verrou_fige_export_et_import_rendent_409`, garde `gardes_possedes`.
- **#921** — Table `_kesh_version` absente : refus de démarrer **si** `_sqlx_migrations` porte, réussie, la migration qui la crée ou une migration postérieure. Sinon la base est neuve ou son installation s'est arrêtée avant cette migration, et Kesh démarre. Condition plus étroite que la lettre de la décision (« des migrations déjà appliquées ») : une installation interrompue doit pouvoir reprendre. Tests : base neuve, registre vide, installation interrompue, base restaurée avec sa table (toutes démarrent), base migrée sans la table, puis sans la table ni sa ligne au registre (refus) ; le binaire réel aussi (`base_migree_sans_table_de_version_refuse_de_demarrer`).
- **#538** — Le chargement de démonstration s'écrit en une seule transaction, l'état de l'assistant verrouillé et contrôlé en premier, rejouée sur interblocage. Tests : les `seed_demo_*` de `onboarding_audit_e2e.rs`.
- **#2275** — `details.timeout: true` sur la facture du lot dont l'envoi a dépassé 45 secondes, texte propre à l'écran ; tout autre échec garde la réserve d'une connexion coupée. Tests : `lot_serveur_muet_une_tentative_puis_les_autres_non_tentees`, `send_reminder_batch_smtp_failure_is_per_invoice`, `reminder-error-label.test.ts`.
- **#989** — Le test ne ferme le cycle qu'une fois la requête de la route en attente depuis 100 ms. Les motifs seuls ne suffisent pas : la requête qui verrouille M est aussi celle qui attend Y.
- **#2211** — Colonne `CLIENT` (`nom/pid`) et lignes `client` au relevé, par l'adresse et le port source. Limite : par le port publié d'un conteneur, MariaDB voit le port du relais de Docker ; `docs/testing.md` dit comment l'éviter. Test : cas 9 bis de `e2e-veille-pool.test.sh`.

## Essais joués

- **Rouge** (corrections neutralisées, 24 tests) : 13 échecs, au moins un pour chacune des #2332, #725, #921, #538 et #2275. À l'écran, 1 échec pour #2332 et 2 pour #2275 avec l'ancien code.
- **Vert**, au code de `40b256215` : 513 tests Rust sur 513 (envoi d'e-mails, sauvegarde automatique, assistant, démarrage, interblocages, version, gardes de textes et de catalogues).
- **Répétition**, même code : dix passages des tests de version et du test de #989, sans échec. Le défaut de #989 est intermittent et n'a pas été reproduit : son rouge n'a pas été vu.
- **Écran** : 152 tests sur 152 (9 fichiers) ; `npm run check` 0 erreur ; `lint-i18n-ownership` passé.
- **Veille du pool** : `scripts/tests/e2e-veille-pool.test.sh` passé (34 contrôles).
- Non joués : `clippy`, la suite complète, l'E2E et les captures (à l'assemblage).

## Revue de code P1

0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW ; toutes les prémisses confirmées au code, tout corrigé en un lot.

- M1 : avis durable (`notifyError`) et marquage rejoué sur interblocage. M2 : réserve « a pu partir » remise pour une connexion coupée, quatre langues. M3 : manuel, second import refusé après 30 secondes.
- L1 : condition élargie aux migrations postérieures. L2 : réponse calculée avant l'envoi (sans essai propre). L3 : cas du `COMMIT` perdu écrit à `EmailSentNotRecorded`. L4 : trois codes des rappels ajoutés au guide de l'API. L5 : commentaires. L6 : rapprochement par adresse et port.
- **Rouge** : 2 échecs Rust (L1, rejeu du marquage), 2 à l'écran (M1, M2), 3 contrôles de la veille (L6).
- **Vert** : 272 tests Rust sur 273 (envoi d'e-mails, version et démarrage, chargement de démonstration, gardes de textes) ; le 273e, la garde qui recense les fonctions rejouées, demandait d'y inscrire le marquage : inscrit, puis son fichier rejoué entier et passé. 185 à l'écran sur 185 ; veille du pool, 36 contrôles. `npm run check` et `clippy` non rejoués.

## Revue de code P2, ciblée

0 constat au-dessus de LOW ; 4 LOW de texte, corrigés : réserve de l'envoi seul (quatre langues, manuel), guide de l'API, second import au manuel, commentaire de `TableMissing`.

Ajout demandé à la suite de la remarque hors du diff : l'enregistrement d'un rappel envoyé, seul ou par lot, est rejoué sur interblocage (`record_reminder_email`) ; l'envoi reste hors du rejeu. Essai `enregistrement_d_un_rappel_rejoue_sans_renvoyer_l_e_mail`, rouge puis vert : un e-mail, un rappel et une trace par facture. Essais touchés : 190 sur 190.

## Captures à prendre

- Facture validée : avis durable « e-mail envoyé, non enregistré » (spec d'envoi d'e-mail, réponse `409` simulée).
- Rappels : compte rendu d'un lot avec un délai dépassé et une facture non tentée.
- Administration, sauvegarde : message « Une sauvegarde ou une restauration est déjà en cours » après 30 secondes.

## Notes de version

- ⚠️ **API** — `POST /invoices/{id}/send-email` : quand l'e-mail est parti mais que Kesh n'a pas pu l'enregistrer, la réponse est `409 EMAIL_SENT_NOT_RECORDED`, et non plus `500` ou `503`. Ne pas renvoyer. L'écran l'affiche jusqu'à ce qu'on ferme l'avis. (#2332)
- L'export et l'import complets répondent « Une sauvegarde ou une restauration est déjà en cours » (`409 BACKUP_IN_PROGRESS`) après 30 secondes d'attente ; ils attendaient sans limite. Ces routes sont réservées à une session d'administrateur, le guide de l'API externe ne les décrit pas. L'opération en cours n'est jamais interrompue. (#725)
- Kesh refuse de démarrer sur une base déjà installée dont la table de version a disparu, au lieu de la prendre pour une installation neuve. Restaurez alors une sauvegarde complète. (#921)
- Le chargement des données de démonstration s'écrit en entier ou pas du tout. (#538)
- Rappels par lot : le compte rendu dit qu'un envoi resté sans réponse a pu partir ; l'API le porte dans `details.timeout`. (#2275)
