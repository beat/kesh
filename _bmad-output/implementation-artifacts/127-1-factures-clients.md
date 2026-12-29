# Story 127-1 : factures clients

Status: review

*Fiche du 2026-12-29. Code lu à `fc7cfeab2`. Huit issues, décisions du mainteneur du 2026-12-29 pour #2315, #2316 et #1241. Ni migration, ni règle comptable. Une route, un code d'erreur, deux ajouts à la liste des factures ; aucun contrat existant ne change.*

## Issues

| Issue | Verdict | Geste | Test |
|---|---|---|---|
| #2315 | corrigée | la liste marque les factures sans leur PDF d'origine (*Original manquant*) et les filtre ; API : `originalPdfMissing` en réponse et en paramètre de `GET /invoices` | `invoice_external_e2e.rs`, `invoices-list-page.test.ts` |
| #2316 | corrigée | *Retirer le PDF d'origine* : `DELETE /invoices/{id}/original-pdf` | `invoice_original_pdf_e2e.rs`, `invoice_external_e2e.rs`, `invoice-original-pdf-page.test.ts` |
| #1241 | corrigée | la phrase du refus dit aussi d'annuler d'abord le rapprochement ; code inchangé | gardes des clés et des replis |
| #1190 | corrigée | tout le formulaire se contrôle de nouveau après les attentes de l'envoi | `InvoiceForm.test.ts` |
| #1928 | corrigée | en-tête « Total HT », au formulaire et à la fiche | garde des clés |
| #2036 | corrigée par le manuel | la largeur minimale de 1280 px est un choix ; le manuel nomme aussi la fenêtre étroite et la tablette | — |
| #1119 | corrigée | l'écran admet `{SEQ:+4}`, comme le serveur ; un refus au serveur serait neuf | `invoice-number-format.test.ts` |
| #2140 | corrigée | `kesh-qrbill` emploie le calcul de `kesh-core` | parité avec l'ancienne copie, 900 IBAN et six formes invalides |

## Retirer un PDF d'origine (#2316)

- **Pour qui** : une facture créée dans Kesh, validée ou annulée, que Kesh n'a pas envoyée. Comptable, Administrateur ou clé `read-write`. Créée comme émise ailleurs : `409 INVOICE_CREATED_AS_EXTERNAL`, code neuf d'une route neuve.
- **Gels** : ceux du remplacement (exercice clos ou postérieur clos, période verrouillée, compte gelé).
- **Le PDF retiré** devient une pièce de l'écriture. Aucun fichier n'est effacé, aucune pièce déjà jointe n'est touchée.
- **Le PDF de Kesh revient**, avec sa date, s'il en avait figé un. La ligne de la facture ne le garde pas : il se lit dans la trace d'audit de ce dépôt (`oldPdfSha256`, `oldPdfOrigin`), reconnue à la date du dépôt. Si l'original en a remplacé un autre, on remonte à ses dépôts. Une dévalidation l'oublie. Dans le doute, rien n'est repris et Kesh en produit un.
- **PDF de Kesh perdu ou altéré** : le retrait passe et le dit (`keshPdfLost`). Le téléchargement refuse et *Refiger* répare (facture validée), après avoir écarté un fichier altéré ; Kesh n'en refait pas un en silence.
- **Réglée ou rappelée** : le retrait est permis. Un rappel envoyé par e-mail n'est pas un envoi de la facture : il ne l'empêche pas (écrit au manuel et au guide API).
- **Original détaché par une correction** : le retrait rend la facture à Kesh, qui produit son PDF.
- **Trace** : `invoice.original_pdf_removed`, dans la même transaction.
- **Limite** : si la piste d'audit manque, Kesh ne retrouve pas son ancien PDF et en produit un neuf ; l'ancien reste parmi les pièces.

- **Limite, envoi en cours (L1)** : `emailed_at` se pose après l'envoi. Un retrait entre les deux passe : l'original est parti chez le client, et la fiche montre le PDF de Kesh. L'original reste parmi les pièces. Le remplacement a la même limite.
- **Limite, original non nommé (L2)** : ni le retrait ni le remplacement ne nomment l'original visé. Une page ouverte sur un original peut retirer celui qu'un collègue vient de joindre ; il reste parmi les pièces.

- **Limite, horloge** : la piste d'audit se lit dans l'ordre des dates. Si l'horloge du serveur recule entre un dépôt et la dévalidation qui le suit, le retrait peut rendre le PDF d'avant la correction.

## Relecture P1

2 MEDIUM, 7 LOW. Prémisses lues au code.

- **M1**, corrigé : après une restauration, le retrait pouvait rendre un PDF d'autres montants. Vu rouge.
- **M2**, corrigé : le refus sur un PDF de Kesh perdu est retiré, avec ses deux textes.
- **L1**, **L2** : limites ci-dessus. **L3** : fiche, manuel, guide API.
- **L4** : table des erreurs du guide complétée pour `DELETE`. `INVOICE_PDF_INTEGRITY` n'y entre plus : le retrait ne le rend plus.
- **L5** : les quatre messages de gel disent aussi « ni ne se retire », dans les quatre langues.
- **L6**, corrigé : l'envoi attend tant que des lectures de codes ou de propositions partent. La liste des taux n'est pas attendue : l'écran ne juge pas un taux pendant son chargement, décision antérieure tenue par un test ; le serveur juge.
- **L7** : essais ajoutés — piste restaurée, doute, PDF de Kesh perdu et altéré, facture réglée, rappelée, redépôts successifs, 50 pièces, deux retraits simultanés.

## Passe ciblée P2

3 LOW, corrigés : l'écran dit quand Kesh n'a pas repris d'ancien PDF (deux phrases, facture annulée comprise) ; le guide dit d'écarter un fichier altéré avant de refiger ; la limite de l'horloge est écrite ci-dessus.

## Essais joués

Essais ciblés, sur l'arbre avant les commits.

- **Rouge, écran** : quatre fichiers d'avant sous les nouveaux tests, 8 échecs attendus sur 307 (#1190, #1119, #2315, #2316).
- **Vert, écran** : 3007 passés, 1 ignoré (factures, écritures, composants communs, garde des clés) ; puis gardes de `lib/shared` et factures, 1772 sur 1774. Les deux rouges étaient des comptes à relever (`i18n-libelle-en-dur.test.ts`) ; relevés, 57 sur 57 sur ce fichier et la garde des écrans.
- `npm run check` : 0 erreur, 32 avertissements ; `lint-i18n-ownership` vert.
- **Mutations, Rust** : quatre, posées ensemble (dévalidation qui n'oublie pas l'ancien PDF, filtre sans effet, facture émise ailleurs admise, gel jugé comme « joindre ») : 4 échecs sur 6, chacun sur le test prévu.
- **Vert, Rust** : 630 joués, 627 passés ; les 3 rouges étaient les comptes du registre des routes et du manuel. Corrigés, puis 179 sur 179 (`invoice_original_pdf_e2e`, `invoice_external_e2e`, `audit_route_registry`, `textes_coherents`, `invoice_amount_due_parity`).
- **E2E** : `invoice-original-pdf.spec.ts`, 2 sur 2.
- #1241, #1928 et #2036 : textes, sans test vu rouge. #2140 : parité, comportement inchangé.

Après la relecture P1 :

- **Rouge, Rust** : `invoice_original_pdf_e2e` sur la production d'avant, 7 échecs sur 40, dont la piste restaurée (l'autre PDF revenait) et le doute. Les essais « réglée ou rappelée », redépôts, 50 pièces et retraits simultanés passaient déjà : ils couvrent, ils ne corrigent rien.
- **Rouge, écran** : 2 échecs sur 83 (date changée pendant l'envoi, PDF de Kesh perdu).
- **Vert, Rust** : 166 sur 166 (`invoice_original_pdf_e2e`, `invoice_external_e2e`, `journal_entry_documents_e2e`, `textes_coherents`).
- **Vert, écran** : 2708 passés, 1 ignoré ; `npm run check` et `lint-i18n-ownership` verts. E2E non rejoué.

Non joués : clippy, suites complètes, captures, PDF du manuel.

## Notes de version

- La liste des factures marque celles qui attendent leur PDF d'origine, et un filtre les retrouve. API : `GET /invoices` porte `originalPdfMissing` et l'accepte comme filtre (#2315).
- Un PDF d'origine joint par erreur à une facture de Kesh se retire, tant que Kesh n'a pas envoyé la facture. La facture reprend le PDF que Kesh avait produit ; le PDF retiré reste parmi les pièces de l'écriture. API : `DELETE /invoices/{id}/original-pdf` (#2316).
- Contre-passer l'écriture d'un règlement client : le refus dit d'annuler le règlement depuis la facture, après un éventuel rapprochement (#1241).
- Une quantité ou une description changée pendant l'enregistrement d'une facture est contrôlée avant l'envoi (#1190).
- La colonne des montants de ligne d'une facture s'appelle « Total HT » (#1928).
- Le format de numéro `{SEQ:+4}` est accepté à l'écran comme au serveur (#1119).
