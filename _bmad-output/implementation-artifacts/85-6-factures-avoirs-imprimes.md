# Story 85-6 : Factures et avoirs imprimés — pied et mentions

Status: drafted

Epic 85 « Les documents codés » (TVA-5). Aucune migration. Le PDF de la facture et de l'avoir montre le pied décidé et
les mentions de TVA que le code de chaque ligne appelle.

## Story

En tant que **comptable**,
je veux **que la facture et l'avoir imprimés montrent le net, la TVA par taux (avec sa base) et le brut, et portent la
mention légale qu'appelle le code d'une ligne (exportation, prestation à l'étranger, exonérée, exclue)**,
afin que **le document remis au client soit conforme (art. 26 LTVA) et prouve l'exonération ou le lieu de la
prestation, sans que je l'écrive à la main**.

## Contexte

- Droit : art. 26 LTVA (mentions de la facture : taux et montant de TVA ; exonération) ; plan des factures, point 3
  (mentions par code), point 2 (numéro TVA du client), point 1 (pays), point 7 (une facture importée garde son PDF
  d'origine : hors périmètre) ; décision du 2026-12-06 (pied : net, TVA par taux, brut).
- PDF : `crates/kesh-qrbill/src/pdf.rs` — récapitulatif `recap_lines` (`pdf.rs:2152` : sous-total HT, une ligne
  « TVA x % » par taux sans sa base, arrondi, total), réserve de hauteur `plancher_des_lignes` (~l. 752) et contrôle
  de capacité (Epic 49), `generate_credit_note_pdf` (`:232`) ; données `InvoicePdfData` (`types.rs:120`, `vat_lines`
  issues de `vat_breakdown_by_rate`, commentaire l. ~149), `InvoiceVatLinePdf` (`types.rs:224`), `QrBillI18n`
  (`:237`). Assemblage : `crates/kesh-api/src/routes/invoice_pdf_service.rs`, `invoice_pdf.rs`,
  `issued_invoice_pdf.rs` (PDF figé, `invoices.pdf_language`, `pdf_frozen_at`).
- Registre : C-0-9 (langue des mentions = langue du document) ; 85-3 (`pied`, et AC-8 : le service d'assemblage est déjà
  branché sur `pied` — montant de la QR = `Pied.total`, récapitulatif tiré de `par_taux` filtré aux taux > 0,
  capacité calculée sur le pied — **sans changer `InvoicePdfData`**) ; 85-4a (codes des lignes, `supply_country`,
  `customer_vat_number`, AC-12) ; `vat_registrations.vat_number` (numéro `CHE-…-TVA` de l'inscription, conception § 2.1).
- **Ce que le code est, lu pour cette fiche** (worktree de l'epic) :
  - il n'existe **pas de PDF de brouillon** : `render_document` refuse `status != "validated"`
    (`invoice_pdf_service.rs`, `AppError::InvoiceNotValidated`). La facture se rend par `issued_invoice_pdf::get_or_freeze`
    (figée **au premier téléchargement ou envoi**, non à la validation : une facture validée jamais téléchargée n'a pas
    de PDF figé), `refreeze` (fichier figé perdu) la rend de nouveau. **Rappel** : jamais figé, régénéré à chaque envoi
    (`PdfDocument::Reminder`, #502). **Avoir** : jamais figé (`rendu_avant_apres.rs`, en-tête), rendu à chaque demande
    par `credit_notes::get_credit_note_pdf`.
  - **langue** : facture et rappel dans la langue du **client** (`client_language`, repli `instance_language`), non
    dans `pdf_language` — celle-ci n'est que l'estampille de la langue du PDF figé ; l'**avoir** se rend dans
    `state.config.locale`, la langue de l'installation (`credit_notes.rs`, `build_i18n(&state.i18n,
    state.config.locale)`).
  - capacité : 8 lignes imprimées sans récapitulatif (première ligne à 159 mm, pas de 5 mm, plancher
    `SEP_Y` 105 + 15 + `4,5 n + 1` mm pour un récapitulatif de `n` lignes) ; chaque ligne de récapitulatif en plus coûte
    près d'une ligne de tableau. `controler_les_lignes(lignes, vat_lines, rounding)` (public, pur) est appelé à la
    validation par `controler_la_capacite_du_pdf`, **avant** d'attribuer un numéro ; le rendu garde le même plancher
    (`TooManyLines`) ; l'en-tête a sa propre garde (`HeaderOverflow`, colonne gauche seulement, `pdf.rs` l. 682).
  - `InvoicePdfData` est construit en une cinquantaine de sites (`kesh-qrbill` : `pdf.rs` tests, `lignes_du_recap`,
    `tests/{golden_test,specimen,rendu_avant_apres}.rs`, `examples/capture_qr_facture.rs` ; `kesh-api` :
    `invoice_pdf_service.rs`, `credit_notes.rs`, `email_test/specimen.rs`, `qr_decode.rs`).

## Acceptance Criteria

### Le pied

1. **AC-1** — `InvoicePdfData` porte le `Pied` de 85-3 (`kesh_core::accounting::pied`, dont `kesh-qrbill` dépend déjà) à
   la place de `subtotal_ht` et `vat_lines` ; `InvoiceVatLinePdf`, `vat_lines_pdf` (`invoice_pdf_service.rs`) et le
   commentaire de `types.rs` (calcul « par `vat_breakdown_by_rate` ») sont **retirés** : plus aucun calcul ni
   agrégation de TVA dans `kesh-qrbill` ni dans l'assemblage, le pied est construit **une fois** par l'appelant (facture,
   rappel, avoir, spécimen de l'e-mail) par `pied(..., règle de la pièce, ArrondiPied::Fige(rounding_amount))`. La QR
   porte `Pied.total` (inchangé : 85-3 AC-8). Les ~50 sites de construction se mettent à jour par **un constructeur
   de test unique** par crate (pas de copie de la structure dans chaque test : DRY).
2. **AC-2** — Le **pied imprimé**, dans cet ordre : *Net*, une ligne par taux strictement positif *TVA x,x % sur CHF
   base : CHF montant* (`TauxPied.net`, `TauxPied.tva`), *Brut*, *Arrondi* (si non nul **au centime**, règle actuelle de
   `recap_lines`), puis le *Total* gras existant. **Il ne s'imprime que s'il existe un taux > 0 ou un arrondi non nul**
   (comportement actuel : société non assujettie, document entièrement à 0 % — exportation, prestation à l'étranger —,
   total rond : le seul *Total*, sans *Net* ni *Brut* qui le répéteraient). Les libellés se bornent à
   `PIED_LIBELLE_MAX_CHARS` caractères (la garde de capacité ne surveille que l'ordonnée, comme `REMINDER_LABEL_MAX_CHARS`).
3. **AC-3** — **Aucun montant d'une pièce existante ne change** : sur une pièce `per_line` (toute pièce d'avant
   l'epic), les montants imprimés — total, TVA par taux, arrondi, QR — sont **égaux au centime** à ceux du rendu d'avant
   (la base par taux et le brut sont des lignes ajoutées) ; test avec **pour oracle les nombres extraits du texte du
   rendu d'avant** (références figées de `tests/fixtures/avant-0.20.0/` et totaux d'or), non un recalcul par `pied`.
   Un **PDF figé** n'est jamais réécrit (`get_or_freeze` le sert tel quel) : seuls suivent le format neuf une première
   génération, une régénération `refreeze`, un **rappel** (toujours régénéré) et un **avoir** (jamais figé). Une facture
   validée avant l'epic et jamais téléchargée prend donc le format neuf à son premier téléchargement (manuel, AC-14).

### Capacité

4. **AC-4** — La réserve de hauteur compte **le pied (n lignes) et les lignes de mentions** : `plancher_des_lignes` reçoit
   `lignes_du_pied` et `lignes_de_mentions` ; le dessin et la réserve lisent **les mêmes deux listes** (fonctions pures
   `lignes_du_pied` et `lignes_de_mentions`, motif de `recap_lines`). `controler_les_lignes` change de signature
   (`pied` et mentions, au lieu de `vat_lines`) et `controler_la_capacite_du_pdf` calcule les mentions **de la même
   fonction** que le rendu, depuis les codes des lignes et le client **tel que la validation le figera** (85-4a AC-12 :
   `address_country` et `vat_number` du contact) ; la validation refuse comme aujourd'hui (`InvoiceLinesDoNotFitPdf`).
   Test aux limites : une ligne de plus que la place = refus, à la place exacte = accepté, **avec** et **sans**
   mention, avec un et deux taux ; oracle : le rendu lui-même (`TooManyLines`), comme `49-4a`.
5. **AC-5** — **Aucune facture déjà validée ne devient inimprimable** (C-6-4). Le format du pied est choisi par **une
   fonction pure unique** (`format_du_pied`) : *complet* (AC-2) ; *compact* — le récapitulatif d'avant (*Sous-total*,
   *TVA x %*, *Arrondi*, mêmes montants) — **seulement** pour une pièce dont aucune ligne ne porte de code **et** dont
   le format complet ne tiendrait pas sur la page alors que l'ancien tenait (une pièce d'avant l'epic, validée sous l'ancien
   contrôle). Une pièce codée est contrôlée à la validation en format complet : elle ne tombe jamais en compact. Tests :
   pièce non codée à la limite de l'ancienne capacité → rendue en compact, mêmes montants ; pièce codée à la limite →
   refusée à la validation.
6. **AC-6** — Le **rappel** (`PdfDocument::Reminder`) reprend le pied et les mentions de sa facture (même construction) ;
   la limite de capacité du rappel d'une facture qui remplit sa page (manuel, décision du 2026-11-20) reste telle,
   et le manuel la dit à jour avec le pied neuf. L'**avoir** n'a pas de QR : sa capacité est la page entière.

### Les mentions

7. **AC-7** — Les **mentions** se déterminent **par le chiffre (`form_box`) et le genre du code de chaque ligne**, jamais
   par son nom, par **une table unique** de `kesh-core` : `fn mention_du_chiffre(genre: VatCodeKind, chiffre: u16) ->
   Option<MentionTva>` (`MentionTva` : `Exoneree`, `ALetranger`, `Exclue`, `ProcedureDeDeclaration`), **totale** sur les
   chiffres fixes de `VatCodeKind::form_boxes()` des genres `Sale` et `Outside` :
   - 220 → *Exportation ou prestation exonérée de la TVA suisse (art. 23 LTVA)* — ce chiffre porte deux codes du jeu
     (exportation de biens ; autres prestations exonérées, dont l'art. 107 LTVA) : l'article cité est celui de
     l'exonération, le texte reste **marqué « à confirmer » au manuel** (Q-6-2) ;
   - 221 → *Prestation fournie à l'étranger, non soumise à la TVA suisse* ;
   - 225 → *Transfert selon la procédure de déclaration (art. 38 LTVA)* ;
   - 230 → *Prestation exclue du champ de l'impôt (art. 21 LTVA)* ;
   - **205, 235, 280, 900, 910 et l'absence de chiffre** (code imposable, chiffre déduit du taux) → `None`, **écrit
     comme tel** : le test énumère les chiffres de `form_boxes()` et exige pour chacun une entrée ou un `None`
     déclaré (un chiffre neuf, au jeu de l'Epic 86 par exemple, rougit le test au lieu de se taire).
   Une **catégorie** n'est imprimée qu'**une fois**, sous le *Total* (C-6-1), dans l'ordre 220, 221, 225, 230 ; le texte
   est tiré de la clé de catalogue de la mention, **présente dans `I18N_KEYS`** (test : toute clé de la table y figure).
   Ligne sans code : aucune mention.
8. **AC-8** — **Quand les mentions s'impriment** (C-6-5) : seulement si la société est **assujettie à la date de la
   facture** (`statut_a_la_date`, 81-1c — l'inscription qui couvre le jour **et** son année réglée), **quelle que soit la
   méthode** (une facture en TDFN ou en forfaitaire garde ses lignes codées, 85-4a C-0-4, et ses mentions). Une date
   non assujettie : ni mention ni *N° TVA* (la société n'a pas à citer une exonération d'une TVA qu'elle ne perçoit pas).
   La date lue est celle de la facture (`invoice_date`), l'inscription celle qui la couvre.
9. **AC-9** — **Autoliquidation** : en plus de la mention 221, *Autoliquidation par le destinataire (reverse charge)*
   si le **pays figé** de la facture (`supply_country`) est un État de l'Union européenne **et** que le **numéro TVA
   figé** du client (`customer_vat_number`) existe. Liste des États de l'UE : constante nommée et datée
   `ETATS_DE_L_UE` de `kesh-core`, en **codes ISO 3166-1 alpha-2** (`GR`, non `EL` ; vingt-sept États, hors
   Royaume-Uni), corrigée en un endroit (C-6-3). **Pays inconnu (`NULL`) ou numéro absent : pas d'autoliquidation**
   (on n'affirme que ce dont on est sûr). Le texte est marqué « à confirmer » (Q-6-1). Pays et numéro se lisent sur la
   **facture** (figés, 85-4a AC-12) ; pour un **avoir**, sur **la facture d'origine** (l'avoir ne porte ni pays ni
   numéro : il reprend ceux de sa facture, le client d'un avoir étant celui de la facture).

### Client, société, langue

10. **AC-10** — **Numéro TVA du client** : `N° TVA : …` (`customer_vat_number` figé de la facture, sinon celui de la
    facture d'origine pour un avoir) dans le **bloc de droite** (`build_meta_lines`, sous *N° client*), et non sous
    l'adresse : la colonne gauche est surveillée par `HeaderOverflow`, et une ligne de plus la ferait déborder sur des
    documents qui tenaient. Aucune ligne pour un pays (déjà dans l'adresse). Il n'existe pas de PDF de brouillon : aucun
    cas « numéro du contact du moment ».
11. **AC-11** — **Numéro TVA de la société** (art. 26 al. 2 let. a LTVA : l'identification de l'assujetti, avec la
    mention TVA) : si la société est assujettie à la date de la facture, la ligne *IDE* de l'émetteur devient la ligne
    *N° TVA* portant le numéro de l'inscription qui couvre ce jour (`vat_registrations.vat_number`, forme
    `CHE-…-TVA`), **sans ligne de plus** (même nombre de lignes d'identité, même garde) ; non assujettie : l'*IDE*
    comme aujourd'hui. L'`EnteteSociete` de `entete_de_la_societe` (garde statique `entete_lue_dans_la_seule_fonction_partagee`)
    reste la seule lecture : le numéro de l'inscription s'y ajoute, pour la facture, l'avoir et le spécimen (C-6-6).
12. **AC-12** — **Langue** : mentions et libellés du pied dans la langue du document — pour la facture et le rappel, celle
    du client (`client_language`, repli `instance_language`) ; pour l'**avoir**, celle de son rendu actuel,
    `state.config.locale` (la langue de l'installation), **inchangée** par cette story (C-6-7 : le client peut recevoir
    un avoir dans une autre langue que sa facture, défaut existant, à tracer en issue, hors périmètre).

### i18n, manuel, captures, tests

13. **AC-13** — i18n quatre locales : libellés du pied (*Net*, *Brut*, *TVA … sur … base*), de *N° TVA*, quatre
    mentions et l'autoliquidation, dans `kesh-i18n/locales/*/messages.ftl` **et** dans `I18N_KEYS`/`DEFAULT_EN`
    (`kesh-qrbill/src/types.rs`) **à la même position** : le test `specimen.rs` exige que `invoice-pdf-specimen` soit
    **la dernière** clé — les clés neuves s'insèrent **avant** elle (ou le test et le spécimen se mettent à jour
    ensemble, ce que la fiche choisit : avant) ; garde de couverture des clés et test d'appariement positionnel
    (`pdf.rs`, AC8) verts ; `sitesTotal` recompté.
14. **AC-14** — Manuel FR (`.tex`, jamais le PDF), chapitre de la facturation (« Le PDF et sa QR-facture » et PDF figé) :
    le pied et sa lecture, chaque mention et sa condition (chiffre du code, assujettissement à la date),
    autoliquidation « à confirmer », numéro TVA du client et de la société, ce qu'un PDF figé garde et ce que prend le
    format neuf (rappel, avoir, facture non encore téléchargée, régénération), limite de capacité à jour.
15. **AC-15** — Captures (pages rendues en PNG, hors dépôt, `kesh-gate-logs/epic-tva/epic-85/e856/`) : facture à deux
    taux avec pied ; exportation (mention, sans pied) ; prestation à l'étranger à un client UE avec numéro TVA
    (autoliquidation) ; avoir ; pièce ancienne en format compact.
16. **AC-16** — Tests (le texte extrait du PDF par la voie des tests existants — `texte_pdf` / `pdftotext` aplati —,
    non une comparaison d'octets) : pied (net, base par taux, brut, total) ; chaque mention selon le chiffre ; mention
    **absente** pour 205, 235, 280, 900, 910 et pour un code imposable ; mention **absente** à une date non assujettie ;
    autoliquidation seulement avec numéro **et** pays UE (pays inconnu, pays hors UE, numéro absent : non) ; avoir (pays et
    numéro de la facture d'origine ; mêmes mentions) ; rappel ; aucune mention sans code ; langue (quatre locales sur
    une mention) ; capacité aux limites (AC-4, AC-5) ; PDF figé servi tel quel (empreinte inchangée après le
    changement de format). **Tests existants** : `tests/rendu_avant_apres.rs` (empreintes figées) et
    `tests/golden_test.rs` **rougissent** sur le pied d'une pièce à TVA — les références se **recapturent** pour les seules
    pièces dont le pied change, **les pièces sans TVA et sans arrondi restant à l'empreinte d'avant** (preuve que le
    format n'a pas bougé là où il ne doit pas), la décision écrite au Dev Agent Record. **Mutations** : (M1) mention
    choisie par nom de code → test d'un code renommé rouge ; (M2) TVA recalculée dans `kesh-qrbill` → test de parité avec
    `pied` rouge ; (M3) mention imprimée à une date non assujettie → rouge ; (M4) pied compact retiré → test de la pièce
    ancienne à la limite rouge ; (M5) autoliquidation sans le pays → rouge.

## Tâches

- [ ] T1 — Tests d'abord (AC-16) ; **inventaire clos** des constructeurs de `InvoicePdfData` (`grep -rn "InvoicePdfData {"`) et
  des lecteurs de `subtotal_ht`/`vat_lines` au Dev Agent Record.
- [ ] T2 — `kesh-core` : `mention_du_chiffre`, `ETATS_DE_L_UE`, mentions du document (une fonction pure : codes, pays,
  numéro, statut → liste).
- [ ] T3 — `InvoicePdfData` porte le `Pied` ; assemblage (facture, rappel, avoir, spécimen) ; retrait de `vat_lines_pdf`.
- [ ] T4 — Rendu : pied, mentions, format compact, réserve, `controler_les_lignes`/`controler_la_capacite_du_pdf`,
  numéro TVA du client et de la société.
- [ ] T5 — i18n (clés avant `invoice-pdf-specimen`), manuel, captures, recapture des références.

## Dépendances

- **85-3** (`pied`, `Pied`, `TauxPied`, `ArrondiPied::Fige` ; son AC-8 branche déjà le service sur `pied` **avec les
  champs actuels** de `InvoicePdfData` : cette story les remplace), **85-4a** (codes des lignes, `supply_country`,
  `customer_vat_number`, `vatNumber`, AC-12), **85-5** (avoir codé : codes hérités de la facture, règle de la facture).
  Epic 49 (capacité du PDF) ; Epic 81 (`statut_a_la_date`, `vat_registrations`).

## Dev Notes

- Modules : `kesh-qrbill` (rendu, types), `kesh-api` (assemblage ; le PDF figé n'est **pas modifié**), `kesh-core`
  (table chiffre → mention, liste UE), `kesh-i18n`, manuel. Quatre crates et le manuel : sous la borne de cinq
  modules ; pas de dérogation.
- **Aucune écriture** : la story ne touche ni `journal_entries::create_in_tx`, ni migration, ni route d'écriture, ni
  RBAC (lecture du PDF, routes existantes) ; le gel des Epics 84 et 88 n'est pas concerné. Multi-société : les
  lectures (inscription, contact, facture d'origine) sont scopées par `company_id` comme le reste du service.
- Aucun contrôle de l'API externe ni contrat d'API neuf : `docs/api-external.md` n'est pas modifié (le PDF est servi
  par les mêmes routes) ; un mot au manuel suffit.
- Recoupement : #957 (PDF figés, partie paiement) n'est pas traité ici. Importées : le PDF d'origine reste la pièce
  (plan, point 7) — aucune mention n'y est écrite.

## Choix autonomes et questions produit

- **C-6-1** — Une mention par catégorie présente, **sous le Total**, plutôt qu'à chaque ligne : lisible, et l'art. 26
  n'exige pas la répétition. Réversible (rendu seul).
- **C-6-2** — Langue des mentions = langue du document (registre C-0-9) ; voir AC-12 pour l'avoir.
- **C-6-3** — Liste des États de l'UE en constante nommée et datée (`kesh-core`), codes ISO alpha-2, corrigée en un endroit.
- **C-6-4** — *Pied compact pour une pièce ancienne qui ne tiendrait pas en format complet* (AC-5). Contexte : le pied
  complet ajoute au moins une ligne (*Brut*) ; une facture validée avant l'epic et jamais téléchargée n'a pas de PDF
  figé et se rend au format neuf ; sans repli, une pièce validée sous l'ancien contrôle de capacité pourrait ne plus
  se rendre (`TooManyLines`), donc ne plus s'envoyer — un défaut pire que le pied abrégé. Option retenue : repli sur
  l'ancien récapitulatif (mêmes montants, aucun calcul neuf) pour les seules pièces non codées. Alternatives écartées :
  refuser le rendu (inimprimable) ; imposer le format complet en réduisant le pas des lignes (change tous les PDF).
  Réversible (une fonction pure) ; sans effet sur une pièce codée, contrôlée à la validation.
- **C-6-5** — *Mentions seulement à une date assujettie* (AC-8). Contexte : les lignes d'une pièce non assujettie peuvent
  porter un code (85-4a, « posé sans effet ») ; imprimer « art. 21 LTVA » ou une exonération pour une société qui ne perçoit
  pas la TVA serait faux. Retenu : statut TVA à la date de la facture, quelle que soit la méthode (TDFN et forfaitaire
  comprises : la facture y porte les mentions de l'art. 26). Alternative écartée : toujours imprimer d'après le code.
- **C-6-6** — *Numéro TVA de la société à la place de l'IDE* (AC-11) : l'art. 26 al. 2 let. a LTVA veut l'identification
  de l'assujetti avec la mention TVA ; la ligne existante change de contenu, sans ligne de plus. Retenu : numéro de
  l'inscription qui couvre le jour. Alternative écartée : les deux lignes (un cran de hauteur à l'en-tête, risque de
  `HeaderOverflow` sur des documents existants). Réversible.
- **C-6-7** — *L'avoir garde sa langue de rendu actuelle* (la langue de l'installation) : la cohérence avec la langue du
  client est un défaut existant, plus large que les mentions ; **issue à ouvrir** (« on trace toujours »), non traité ici.
- **Q-6-1** — Texte exact de la mention d'autoliquidation (directive, art. 226, point 11a : non relu à la source, cité de
  mémoire dans la note de TVA internationale) : tranché provisoirement par le texte d'AC-9, marqué « à confirmer » au
  manuel ; clé de catalogue corrigeable sans migration.
- **Q-6-2** — Texte du chiffre 220 : il porte l'exportation (art. 23 al. 2 ch. 1) **et** les autres prestations exonérées
  (art. 23, 107 LTVA, d'après la liste des codes) ; l'article 107 n'est pas cité (non relu) : tranché par une formule
  générique « exonérée de la TVA suisse (art. 23 LTVA) », marquée « à confirmer » au manuel.

## Notes de version

- La facture et l'avoir imprimés montrent le net, la TVA par taux avec sa base et le brut, la mention d'exonération,
  de prestation à l'étranger, d'exclusion ou de procédure de déclaration qu'appelle le code d'une ligne (pour une société
  assujettie à la date), l'autoliquidation d'un client de l'UE qui a un numéro TVA (texte à confirmer), le numéro TVA du
  client et celui de la société. Les PDF figés ne changent pas ; une facture validée mais jamais téléchargée, un rappel et
  un avoir prennent le format neuf ; ⚠️ une pièce ancienne qui ne tiendrait pas se rend avec l'ancien récapitulatif.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — **Validation P1** : 0 CRITICAL, 3 HIGH, 7 MEDIUM, 3 LOW avant remédiation. Passe complète, modèle A.
  HIGH : (1) la réserve de hauteur et `controler_les_lignes` ne comptaient pas le pied neuf ni les mentions : une
  facture validée avant l'epic et jamais téléchargée (PDF non figé) pouvait devenir inimprimable — AC-4, AC-5, C-6-4 ;
  (2) mentions et *N° TVA* imprimés d'après le seul code, y compris à une date non assujettie — AC-8, C-6-5 ;
  (3) AC-5/AC-2 supposaient un PDF de brouillon, qui n'existe pas (`render_document` refuse un brouillon) — retiré,
  contexte corrigé. MEDIUM : numéro TVA de la société absent (art. 26 al. 2 let. a) — AC-11, C-6-6 ; avoir : pays et
  numéro à lire sur la facture d'origine — AC-9, AC-10 ; langue de l'avoir (`config.locale`, non celle du client) lue
  et déclarée — AC-12, C-6-7 ; numéro du client placé dans le bloc de droite (garde `HeaderOverflow`) — AC-10 ; table
  des mentions totale avec ses `None` déclarés (205, 235, 280, 900, 910), UE en ISO alpha-2 — AC-7, AC-9 ; clés
  i18n : `I18N_KEYS`/`DEFAULT_EN` positionnels et `invoice-pdf-specimen` dernière clé — AC-13 ; tests existants
  (`rendu_avant_apres`, `golden_test`) à recapturer, ~50 constructeurs de `InvoicePdfData`, rappel/avoir/spécimen non
  couverts — AC-1, AC-6, AC-16. LOW : pied d'un document tout à 0 % (rien à répéter) — AC-2 ; décompte des modules ;
  tâches trop grossières. Remédié en totalité, valeurs recherchées dans toute la fiche (`vat_lines`, `subtotal_ht`,
  `brouillon`, `pdf_language`). Des findings au-dessus de LOW : statut laissé `drafted`, passe P2 à suivre.
