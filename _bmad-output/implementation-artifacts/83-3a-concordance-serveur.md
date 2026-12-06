# Story 83-3a — La concordance réelle : calcul et route

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 en
validation, non développée). Fille de 83-3 (`83-3-concordance.md`, `split`), qui porte les choix C-3-1 à C-3-11 et
les questions Q-3-1 à Q-3-4 ; cette fiche les applique et en ajoute (C-3a-k). Validation à lancer. -->

## Story

En tant qu'**assujetti à la TVA qui tient ses livres dans Kesh, ou que son outil interroge par l'API**,
je veux **obtenir, pour une période de décompte, l'impôt du formulaire en regard du mouvement complet de mes comptes
de TVA due et d'impôt préalable, et chaque ligne d'écriture qui explique la différence**,
afin qu'**aucune TVA ne passe d'un membre à l'autre sans être nommée** (#392).

- Epic **83**, story **3.3** de la conception, partie serveur. Fiche mère : `83-3-concordance.md`.
- **Issues** : la PR de l'epic portera `closes #392` ; les commits de la story portent `refs #392`.
- **Aucune migration**, aucun écran, aucune clé i18n (l'écran est 83-3b, `83-3b-concordance-corrections-ecran.md`).
- **Contrat de l'API** : une route **neuve** en lecture, `GET /api/v1/vat-periods/{year}/{period}/concordance`.

## Critères d'acceptation

### Ce que l'on compare

**AC-1 — Les deux membres, lus séparément.**
- **Membre « formulaire »** : le `FormulaireTva` de la période, rendu par le service de 83-1b
  (`formulaire_tva_et_entree`, appelé tel quel — aucun chiffre recalculé — dans la transaction de lecture de l'AC-10).
  Ses deux totaux : `taxDue` (impôt dû : impôts 3xx et 38x côté TVA due) et `inputTax` (impôt préalable : 400 + 405 +
  410 − 415 − 420, acquisitions côté impôt préalable comprises).
- **Membre « grand livre »** : une **requête propre** de `kesh-db` (AC-8), qui ne partage **aucun filtre** avec celle
  du formulaire (C-3-2), réunion de **deux** clauses : (i) toutes les lignes, **codées ou non, quels que soient leur
  code, leur rôle de ligne et leur journal**, des comptes de rôle `VatPayable` ou `VatRecoverable` (rôles de compte
  **suisses**, comptes archivés compris) ; (ii) les lignes de code `CH` de rôle `base` ou `tax` posées sur **tout
  autre compte**, quel que soit son rôle — **toutes** les écritures de la société datées de la **période calendaire**,
  qu'elles touchent ou non un compte de TVA. Ses deux totaux : `ledger.taxDue = Σ (crédit − débit)` des lignes sur un
  compte `VatPayable`, `ledger.inputTax = Σ (débit − crédit)` des lignes sur un compte `VatRecoverable`.
- **Jamais lus par leur rôle de compte** (clause (i)) : les comptes `VatPayableDeferred`, `VatRecoverableDeferred`
  (C-3-6 ; mode reçu à l'Epic 87), `ForeignVatPayable`, `ForeignVatRecoverable` (C-3-7), `VatSettlement` (C-3-5) :
  leurs lignes **sans code**, ou d'un code étranger, ou de rôle différé, ne sont pas lues et n'entrent dans aucun
  total. Une ligne de code `CH` de rôle `base` ou `tax` posée sur l'un d'eux (refusée par l'API, possible par un
  changement de rôle du compte ou par SQL) **est** lue par la clause (ii) : si le formulaire la compte en impôt, elle
  est un écart `TAX_LINE_OFF_VAT_ACCOUNT` (AC-4) — l'exclure ferait d'une contribution du formulaire un invariant
  rompu (`500`). **Aucune table de document** n'est lue (`invoices`, `credit_notes`, `supplier_invoices`,
  règlements : aucune jointure, garde AC-12).

**AC-2 — L'explication ligne par ligne (C-3-3).** La fonction pure `concorder` (AC-9) calcule, pour **chaque** ligne
lue par le membre grand livre :
- `mouvementDue(l) = crédit − débit` si le compte est `VatPayable`, sinon 0 ;
  `mouvementPrealable(l) = débit − crédit` si le compte est `VatRecoverable`, sinon 0 ;
- `formuleDue(l)` et `formulePrealable(l)` : l'effet de **ses** contributions au formulaire (`form.lines[*].contributions`,
  appariées par `lineId`) sur les deux totaux, par la **même** fonction que les totaux de 83-1a (`effet_sur_les_totaux`, AC-3) ; 0 pour une
  ligne sans contribution ;
- la ligne est un **écart** si `mouvementDue(l) ≠ formuleDue(l)` ou `mouvementPrealable(l) ≠ formulePrealable(l)` ;
  ses effets : `effectTaxDue = mouvementDue − formuleDue`, `effectInputTax = mouvementPrealable − formulePrealable`.

**Invariant** (exact, `Decimal`, sans arrondi) : `difference.taxDue = ledger.taxDue − form.taxDue = Σ effectTaxDue` et
`difference.inputTax = ledger.inputTax − form.inputTax = Σ effectInputTax` sur les écarts. Il tient par
construction si — et seulement si — toute contribution « impôt » du formulaire vient d'une ligne lue par le membre
grand livre ; c'est vrai (toute ligne codée `CH` de rôle `base` ou `tax` des écritures de la période est lue, clause
(ii), **et** les deux membres sont lus dans le **même instantané**, AC-10) et c'est **vérifié** : une
contribution d'impôt dont le `lineId` est absent de la lecture, ou un résidu non nul, est un **invariant rompu** :
`tracing::error!` puis `AppError::Internal` (règle du `match` exhaustif de `CLAUDE.md`, § *Pattern batch* :
un bug structurel n'est pas un écart). Test de propriété (AC-13) sur la fonction pure **réelle de 83-1a**
(`calculer_formulaire`) et `concorder`.

**AC-3 — Un seul calcul de l'effet d'une contribution.** L'effet d'une contribution sur les totaux (impôt 3xx ou 38x
→ `taxDue` += montant ; 400, 405, 410 → `inputTax` += montant ; 415, 420 → `inputTax` −= montant ; base → aucun
effet) est **la** fonction pure publique de 83-1a, `effet_sur_les_totaux(&Contribution) -> (Decimal, Decimal)`
(`vat_form.rs`, 83-1a AC-10), dont les totaux du formulaire se servent eux-mêmes ; `concorder` l'appelle, **sans
seconde écriture** du « quel chiffre va dans quel total ». Étape 0 : vérifier au code qu'elle existe sous ce nom et
que `calculer_formulaire` s'en sert (sinon, l'y ramener par extraction, sans changer aucun chiffre ; tests de 83-1a
verts, inchangés ; consigné au Change Log). Aucun numéro de chiffre écrit en dur dans `vat_concordance.rs` : seules
les constantes `CHIFFRE_*` de 83-1a (AC-8 : `CHIFFRE_PREALABLE_CHARGES`, `CHIFFRE_PREALABLE_INVESTISSEMENTS`,
`CHIFFRE_DEGREVEMENT_ULTERIEUR`, `CHIFFRE_CORRECTION_PREALABLE`, `CHIFFRE_REDUCTION_DEDUCTION`,
`CHIFFRE_PREALABLE_DES_ACQUISITIONS`, ou les noms que son Dev Agent Record aura retenus) peuvent y paraître.

### Les genres d'écart (liste fermée, C-3-4)

**AC-4 — Classement d'une ligne en écart.** Chaque écart porte un `kind`, **un seul**, pris dans la liste fermée
`GenreEcartConcordance::ALL` (testée dans les deux sens contre sa forme JSON), dans cet ordre de décision :

| `kind` | Condition | Effets |
|---|---|---|
| `UNCODED_LINE_ON_VAT_ACCOUNT` | ligne **sans code** sur un compte `VatPayable` ou `VatRecoverable` | mouvement entier |
| `CODED_LINE_NOT_COUNTED` | ligne **codée** sur un compte `VatPayable` ou `VatRecoverable` (non un différé : ses lignes ne sont pas lues par leur rôle, AC-1), **sans** contribution d'impôt au formulaire ; `reason` (liste fermée, AC-5) | mouvement entier |
| `TAX_LINE_OFF_VAT_ACCOUNT` | ligne comptée en impôt au formulaire, sur un compte qui n'est ni `VatPayable` ni `VatRecoverable` (rôle retiré ou changé après coup, contre-passation d'une écriture dont le compte a changé de rôle, SQL direct) | − effet au formulaire |
| `TAX_LINE_ON_OTHER_SIDE` | ligne comptée en impôt au formulaire sur le compte de TVA **de l'autre côté** (TVA d'achat au crédit de la TVA due, TVA de vente sur l'impôt préalable — le rang 6 admet `VatPayable` **et** `VatRecoverable` pour tout code `CH`, `vat_lines.rs:494`) | les deux côtés |
| `TAX_AMOUNT_DEVIATION` | groupe dont la TVA s'écarte de base × taux (AC-6) | aucun (0, 0) |

Une ligne comptée du bon côté a, par la définition des chiffres (83-1a AC-6 à AC-8, AC-10), `mouvement = effet au
formulaire` : elle n'est jamais un écart. Une ligne qui serait un écart sans entrer dans l'un des quatre premiers
genres est un invariant rompu (AC-2), testé par un test pur qui force le cas (contribution d'effet faux injectée).
**Aucun** genre « écriture de décompte d'une autre période » (C-3-5 : Epic 84).

**AC-5 — Les motifs d'une ligne codée non comptée.** `reason` (liste fermée `MotifNonCompte::ALL`, testée dans les
deux sens), dans cet ordre : `foreign_code` (code d'une autre juridiction que `CH`) ; `deferred_role` (rôle de ligne
`base_deferred` ou `tax_deferred`) ; `base_role` (rôle `base` sur un compte de TVA, refusé par l'API, `VAT_BASE_LINE_ON_VAT_ACCOUNT`, `vat_lines.rs:524` ;
possible par un changement de rôle du compte) ; `form_warning` (ligne `tax` que le formulaire nomme dans un
avertissement **bloquant** — `formWarning` porte alors son code, lu par `CodeAvertissementFormulaire` de 83-1a, jamais
par une chaîne recopiée : `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`, `VAT_TAX_ON_UNTAXED_CODE`,
`VAT_FORM_LINE_OUTSIDE_REGISTRATION`, 83-1a AC-9 et AC-13 ; un avertissement non bloquant, qui laisse sa contribution
à la ligne, n'est jamais un motif ; si plusieurs avertissements bloquants nomment la ligne, le premier dans l'ordre de
`form.warnings`). Une ligne `tax` `CH` sans contribution et sans avertissement bloquant est un invariant rompu (83-1a
AC-9 et AC-13 garantissent l'une ou l'autre ; la ligne datée d'un jour non inscrit est ainsi un `form_warning` de
code `VAT_FORM_LINE_OUTSIDE_REGISTRATION` — c'est la forme que prend ici le motif `outside_registration` de la fiche
mère, C-3-8 ; C-3a-4).

**AC-6 — L'écart base × taux, réemployé de la saisie (C-3-9).** `kesh-core` rend publique la fonction
`avertissements_du_groupe` (`vat_lines.rs:534`, aujourd'hui privée ; ou un enveloppe publique de même nom de module,
au choix du développement — **une seule** comparaison base × taux dans le dépôt). Pour chaque groupe
`(entry_id, vat_group)` des lignes de code `CH` et de rôle `base` ou `tax` lues (membre grand livre), la concordance
construit les `LigneACoder` (débit, crédit, rôle et type du compte, `vat`), le `CodeLu` du code (`CodeDuFormulaire`
de 83-1a), le `StatutTva` de la date de l'écriture (`statut_a_la_date(inscriptions, [réglage de l'année], date)`,
`vat_settings.rs:541`) et le taux à la date (`TauxParDate`, converti en `TauxALaDate` de cette date, clé
`(Juridiction::CH, catégorie)`).
**Les taux des codes d'achat et de correction** : `taux_des_lignes` de 83-1b (son AC-6) ne lit un taux que pour les
codes de genre `sale` ou `acquisition` — le formulaire n'en lit pas d'autre —, alors que `avertissements_du_groupe`
compare **tout** code à catégorie (`IPM`, `COR`… en portent une) : sans leur taux, un groupe d'achat rendrait
`VAT_RATE_MISSING_AT_DATE` (ignoré ici) et **aucun** écart base × taux d'achat — ni celui de la part déductible
faussée ci-dessous, ni celui de 83-4a (son AC-7) — ne se verrait jamais. 83-3a, développée avant 83-4a (ordre de
l'epic), **élargit donc la lecture des taux à tout genre dont le code porte une catégorie** : un paramètre de genres
de `taux_des_lignes` (le formulaire garde `sale` et `acquisition` ; la concordance demande tous les genres), ou une
lecture sœur qui appelle le **même** lecteur mémoïsé `find_for_category_at_date_historique` — une seule lecture
datée des taux, au choix du développement (C-3a-5) ; le formulaire ne change d'aucun chiffre (sa fonction pure ne
consulte que ce qui sert ; tests de 83-1a et 83-1b verts, inchangés). 83-4a (sa tâche T4, « sinon ») le trouve fait.
Test `kesh-db` : la lecture élargie rend le taux d'un code d'achat et d'un code de correction à catégorie. Chaque
avertissement `VAT_AMOUNT_DEVIATION` rendu devient un écart `TAX_AMOUNT_DEVIATION` sur la ligne qu'il nomme, avec
`expected` et `found` ; `VAT_RATE_MISSING_AT_DATE` est ignoré ici (le formulaire l'avertit déjà, et la ligne de TVA
est alors un écart `CODED_LINE_NOT_COUNTED`, motif `form_warning`). Tests (purs et e2e) :
- une vente à **une base et deux lignes `tax`** du même côté dont la somme vaut base × taux → aucun écart ;
- un achat à **part déductible 60 %** (scission de 81-4b : part déductible codée sur `VatRecoverable`, part non
  déductible **sans code** sur la charge) → aucun écart (la part portée à la charge n'est ni sur un compte de TVA, ni
  codée) ; la même écriture dont la part déductible est faussée de 0,05 → un écart `TAX_AMOUNT_DEVIATION` ;
- deux lignes de base et une ligne `tax` : tolérance de deux centimes (un par ligne de base) ;
- une acquisition aux deux côtés de sens opposés → aucun écart ;
- une contre-passation d'une écriture codée (attributs recopiés, `journal_entries.rs:3307`) → aucun écart.

**AC-7 — Statut, comptes désignés, période.**
- `status` : `balanced` (aucun écart) ; `amount_deviations_only` (seulement des `TAX_AMOUNT_DEVIATION`) ;
  `discrepancies` (au moins un écart d'un autre genre). Liste fermée testée.
- `designatedAccountMismatches` (C-3-10) : pour la TVA due et l'impôt préalable, si
  `company_invoice_settings.default_vat_payable_account_id` (resp. `default_vat_recoverable_account_id`) est posé et
  n'est pas le compte **actif** qui porte le rôle `VatPayable` (resp. `VatRecoverable`), une entrée
  `{ side: "taxDue"|"inputTax", designatedAccountId, roleAccountId }` (`roleAccountId` `null` si aucun compte ne porte
  le rôle). Sans effet sur le statut ni les chiffres. Test e2e : compte désigné différent du compte de rôle → entrée ;
  identiques → liste vide.
- `period` : celui du formulaire, recopié (`provisional` compris).

### Lecture, calcul, route

**AC-8 — La lecture du grand livre (`kesh-db`).** `kesh-db/src/repositories/vat_concordance.rs` (neuf) :
`lignes_de_concordance(executor, company_id, du, au) -> Vec<LigneDeConcordance>` — **une** requête :
`journal_entry_lines` ⋈ `journal_entries` (`company_id` lié, `entry_date BETWEEN ? AND ?`) ⋈ `accounts` (numéro, nom,
type, rôle) ⟕ `vat_codes` (`company_id` lié à celui de l'écriture ; **aucun** filtre `active`), `WHERE accounts.role IN
(?, ?) OR (jel.vat_code_id IS NOT NULL AND vc.jurisdiction = ? AND jel.vat_role IN (?, ?))` — les deux rôles de
compte liés depuis `AccountRole::VatPayable.as_str()` et `AccountRole::VatRecoverable.as_str()`, la juridiction depuis
`Juridiction::CH`, les deux rôles de ligne depuis `VatLineRole::Base.as_str()` et `VatLineRole::Tax.as_str()` (comme
la lecture de 83-1b ; constantes, jamais de littéral dans le SQL : patron `FILTRE_SUISSE`,
`repositories/vat_settings.rs:41`) ; tri (date, numéro d'écriture, `entry_id`, `line_order`). Colonnes : `lineId`,
`entryId`, `entryNumber`, `entryDate`, `journal`, `description`, `accountId`, numéro, nom, type et rôle du compte,
`debit`, `credit`, `vat_code_id`, code court et juridiction du code, `vat_role`, `vat_group`, `vat_base_amount`. **Aucune
jointure** à une table de document. Et `comptes_designes_et_roles(executor, company_id)` (AC-7). Tests d'intégration
`kesh-db/tests/vat_concordance_repository.rs` : ligne sans code sur `VatPayable` lue ; ligne **sans code** sur
`ForeignVatPayable`, `VatPayableDeferred`, `VatSettlement` non lue ; ligne `CH` `tax` sur `VatPayableDeferred` (SQL
direct) **lue** (clause (ii)) ; ligne `CH` `base` sur un compte de produit lue ; ligne `CH` `base` d'une écriture qui
ne touche aucun compte de TVA lue ; ligne `DE` sur un compte de produit non lue ; ligne `DE` sur `VatPayable` lue
(rôle de compte) ; ligne `CH` de rôle `tax_deferred` sur un compte de produit non lue ; compte de rôle `VatPayable`
archivé lu ; autre société non lue ; bornes incluses ; ordre (deux exercices, même période).

**AC-9 — Le calcul pur (`kesh-core`).** `kesh-core/src/accounting/vat_concordance.rs` (neuf, sans I/O) : types
`LigneDeConcordance`, `EntreeConcordance` (le `FormulaireTva`, les lignes du grand livre, les codes de
l'`EntreeFormulaire` de 83-1a, les taux élargis de l'AC-6, le réglage et les inscriptions, les comptes désignés),
`ConcordanceTva`
(sérialisable, `camelCase`, montants en chaînes comme le formulaire) et
`concorder(&EntreeConcordance) -> Result<ConcordanceTva, InvariantConcordance>`. Ce que rend la route :
`{ period, status, form: { taxDue, inputTax }, ledger: { taxDue, inputTax, accounts: [{ side, accountId,
accountNumber, accountName, debit, credit }] }, difference: { taxDue, inputTax }, discrepancies: [{ kind, reason?,
formWarning?, lineId, entryId, entryNumber, entryDate, journal, description, accountId, accountNumber, accountName,
accountRole, vatCodeId?, vatCode?, vatJurisdiction?, vatRole?, vatGroup?, debit, credit, effectTaxDue,
effectInputTax, expected?, found? }], designatedAccountMismatches }` — `discrepancies` dans l'ordre de la lecture
(une ligne peut porter un écart de mouvement **et** un `TAX_AMOUNT_DEVIATION` : deux entrées, l'écart de mouvement
d'abord).

**AC-10 — Le service et la route.** `kesh-api` :
- service **non tracé** `concordance_tva(acces, lecture, year, period) -> Result<ConcordanceTva, AppError>` dans
  `services/` (fichier neuf `services/concordance_tva.rs`, ou à côté de `formulaire_tva` dans
  `services/formulaire_tva.rs` de 83-1b, au choix du développement) : exige `EXIGENCES_FORMULAIRE_TVA.affichage`
  (83-1b), puis **ouvre une seule transaction de lecture** sur le pool de `Lecture` (`lecture.pool().begin()`,
  refermée par `rollback` — patron `services/ecritures.rs:258`, « un instantané ») et y lit **tout** : le formulaire
  **et** son entrée par le service de 83-1b, les taux élargis (AC-6), le grand livre (AC-8) sur les bornes
  **calendaires** de la période, les comptes désignés (AC-7) ; puis appelle `concorder`. Sans cet instantané, une
  écriture passée entre la lecture du formulaire et celle du grand livre ferait un faux écart, ou un invariant rompu
  (`500`) si une ligne comptée au formulaire avait disparu entre les deux. `formulaire_tva_et_entree` de 83-1b lit
  « sur une seule connexion, prise une fois au pool » : si elle n'admet pas une connexion fournie, 83-3a en extrait
  le corps en `formulaire_tva_et_entree_sur(conn, …)` (nom au choix), dont les deux fonctions de 83-1b deviennent les
  enveloppes, **sans changer leur comportement** (tests de 83-1b verts, inchangés). Garde de source (patron
  `get_journal_entry_reads_in_one_transaction`, `services/ecritures.rs`, `mod tests`) : le corps de `concordance_tva`
  ouvre une transaction et ne lit pas `lecture.pool()` hors d'elle. Les refus du formulaire passent tels quels (C-3-8 :
  `409 VAT_FORM_UNAVAILABLE` et ses `reason`, `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR`) ; aucun code
  d'erreur neuf ;
- service tracé `concordance_tva_rapport(acces, lecture, year, period, usage)` dans `services/rapports.rs` (les types
  `DetailsTrace`, `Rapport::nouveau` et `tracer` y sont privés ; patron `formulaire_tva_rapport` de 83-1b, usage
  `Affichage` seul — la concordance n'a pas d'export) et route `GET /api/v1/vat-periods/{year}/{period}/concordance`
  dans `routes/vat_periods.rs` de 83-1b, montée à côté de `…/form` (routes authentifiées, tous rôles, clés d'API
  comprises ; société de `current_user.company_id` ; le handler passe par le service, jamais par `state.pool`) ;
  trace `report.generated`, `details_json` `{ "report_type": "vat-concordance", "year", "period", "period_start",
  "period_end" }` (bornes calendaires), par la variante de `DetailsTrace` de 83-1b dont le `report_type` est porté par
  la variante (83-1b, AC-6 et choix de sa validation P3). `crates/kesh-api/tests/services_motif.rs` : une ligne neuve
  à `TABLE_DES_TRACES` (`concordance_tva_affichage`, service `Svc::ConcordanceTva` neuf) et l'assertion des effectifs
  relevée d'une ligne et d'un couple — **recomptée à la source** après les lignes de 83-1b et de 83-2a
  (`grep -c 'num:' crates/kesh-api/tests/services_motif.rs`), jamais additionnée de confiance.
- Tests e2e : chaque refus hérité — `400 VALIDATION_ERROR`, `404 VAT_PERIOD_NOT_FOUND`, et `409 VAT_FORM_UNAVAILABLE`
  pour **chacune** de ses `reason` (`year_not_set` ; `not_registered` ; `method_not_served` en TDFN **et** en taux
  forfaitaire ; `consideration_not_served` en contre-prestations reçues) — rend le même corps que la route `…/form`
  et **n'écrit aucune trace** ; trace `report.generated` de ces détails (session, et clé d'API → `actor_type =
  'api_key'`) ; rôle Consultation admis.

### Les tests qui ferment #392

**AC-11 — Le test réécrit : `credit_note_vat_seen_by_concordance`** (`crates/kesh-api/tests/vat_concordance_e2e.rs` ;
commentaire de tête : « réécriture de `credit_note_excludes_vat_from_report`, `kesh-report/tests/vat_report_reconciliation.rs`,
qui gravait #392 »). Année 2026 réglée, trimestrielle, effective, convenue, inscription au 1.1.2026 ; comptes `2200`
(rôle `VatPayable`) désigné pour la TVA due. Une facture validée le 15.6.2026 (TVA 81,00 sans code, au crédit de
`2200`), puis son avoir daté du 1.7.2026 (`create_credit_note`, `credit_notes.rs:381` : 81,00 sans code, au débit de
`2200`). Assertions :
1. concordance du **T3** : `ledger.taxDue = −81.00`, `form.taxDue = 0.00`, `difference.taxDue = −81.00`, **un** écart
   `UNCODED_LINE_ON_VAT_ACCOUNT` dont le `lineId` est la ligne de TVA de l'écriture de l'avoir (`effectTaxDue =
   −81.00`), `status = discrepancies` — l'avoir est **vu** par le membre grand livre ;
2. concordance du **T2** : un écart `UNCODED_LINE_ON_VAT_ACCOUNT` de `+81.00` (la facture), statut `discrepancies` ;
   l'émission de l'avoir ne change pas la concordance du T2 (même JSON avant et après, hors trace) ;
3. **variante codée** — test **distinct**, sur une **autre société** (sans la facture ni l'avoir des assertions 1
   et 2, dont la ligne non codée rendrait le T2 `discrepancies`) : la même vente passée par une écriture codée (code
   de vente au taux normal, groupe base + TVA sur `2200`, journal Ventes, sans document) en juin, et sa
   contre-passation (`POST /journal-entries/{id}/reverse`) datée du 1.7.2026 — `/reverse` date l'écriture inverse du
   **jour** de l'horloge (`CancellationDating::Today`, `journal_entries.rs:3405`) : l'état du test porte une
   `HorlogeFixe` au 1.7.2026 (patron `crates/kesh-api/tests/vat_rate_at_date_e2e.rs:95`) → T2 et T3 `balanced`,
   `difference` nulle ; au T3, `form.taxDue = −81.00 = ledger.taxDue` (les deux membres voient la diminution, chacun
   par sa propre lecture).

**Preuve qu'il rougit sur l'ancien comportement** — l'ancien rapport **existe encore** quand 83-3a se développe : il
n'est retiré que par 83-6 (partie A, l'ex-83-2c, développée en dernier ; C-0-8) ; mais sa route ne rend pas la forme
de la concordance, si bien que la preuve passe par une **sonde de mutation**, jouée au développement, consignée au
Dev Agent Record et **non commitée** : restreindre
la lecture `lignes_de_concordance` aux écritures liées à une facture validée (le filtre de l'ancien rapport,
`INNER JOIN invoices i ON i.journal_entry_id = jel.entry_id … i.status = 'validated'`, `vat_report.rs:266-280` à la
tête de la fiche, `due_account_balance_sales_scope`) → les assertions 1 rougissent (l'avoir redevient invisible) ; la remise en état les ramène au vert.
**L'ancien test** : à l'étape 0, `credit_note_excludes_vat_from_report` existe encore
(`crates/kesh-report/tests/vat_report_reconciliation.rs:539`) ; 83-3a retire **cette seule fonction** (elle grave
le défaut ; C-3-1, et 83-6 le prévoit, sa table des dépendances) et le consigne au Change Log ; le reste du fichier,
et l'ancien rapport, restent à 83-6.
Seconde sonde : faire relire au membre grand livre `form.lines` au lieu de sa requête → l'assertion 1 rougit
(l'écriture non codée n'est plus vue).

**AC-12 — Les autres genres, un test chacun, et les gardes.** `vat_concordance_e2e.rs` :
- `TAX_LINE_OFF_VAT_ACCOUNT` : écriture codée de vente (TVA sur `2200`), puis rôle `VatPayable` **retiré** de `2200`
  et posé sur un autre compte (SQL direct, comme un changement de rôle après coup) → écart sur la ligne, effets
  `(−81.00, 0)` ; et la ligne n'est pas lue en « sans code » ;
- `TAX_LINE_ON_OTHER_SIDE` : TVA d'un code d'achat au **crédit** de `2200` (admis par le rang 6) → un écart, effets
  sur les deux côtés, et `difference` = somme des effets ;
- `CODED_LINE_NOT_COUNTED` : un code de vente sans catégorie (chiffre 220) portant une ligne `tax` sur `2200` → motif
  `form_warning`, `formWarning = VAT_TAX_ON_UNTAXED_CODE` ; une ligne `tax` d'un code de vente **imposable** sur
  `2200` datée d'avant l'inscription (période où l'inscription commence au 15 du mois ; posée par SQL direct, le
  rang 3 de la saisie la refusant — C-3a-3) → `VAT_FORM_LINE_OUTSIDE_REGISTRATION` ; une ligne de code `DE` posée par
  SQL sur `2200` → `foreign_code` ; une ligne `CH` de rôle `tax_deferred` posée par SQL sur `2200` → `deferred_role` ;
- **juridiction** (C-3-7, note § 5.2) : une vente et un achat `DE` sur `ForeignVatPayable` / `ForeignVatRecoverable`
  → la concordance est **identique** (JSON comparé) à celle de la même période sans elles ; et l'**écriture mixte** de
  la note internationale § 7 (exportation dont la base porte un code `CH` de chiffre 220 et dont la TVA étrangère
  porte un code `DE` sur `ForeignVatPayable`, dans la même écriture, montage de 83-1b AC-4) → aucun écart, la ligne
  `DE` n'est pas lue ;
- **#1605** : une écriture codée du journal Banque (vente au taux normal, TVA sur `2200`) → aucun écart ;
- **invariant** dans **chaque** test e2e : `difference = Σ effets`, côté par côté ;
- **garde « aucune jointure aux documents »** : un test de source qui lit `repositories/vat_concordance.rs` et
  le fichier de service de la concordance, **commentaires `//` et `///` retirés et tronqués au premier
  `#[cfg(test)]`** (un doc-comment qui dit « aucune jointure à `invoices` » ne doit pas la faire rougir), et échoue
  s'ils nomment `invoices`, `credit_notes`, `supplier_invoices`, `invoice_settlements` ou `journal_entry_id` (patron
  des gardes de source du dépôt, ex. `vat_rates_acces_garde.rs`), avec un témoin qui la fait rougir sur un texte
  fautif ;
- **garde « noms de codes »** : aucun `"TVA"`, `"IPM"`, `"DIMCP"` dans le code de production neuf (consignes de
  l'epic) ; les tests créent leurs codes ou les retrouvent par genre, chiffre, catégorie, juridiction.

**AC-13 — Propriétés (`kesh-core`).** Générateur : celui de 83-1a (`vat_form_tests.rs`, sa seule définition, rendue
visible au module de tests de la concordance par `pub(crate)` sous `#[cfg(test)]`, sans copie ; lignes codées tirées au hasard, tous genres et
chiffres, deux côtés, bases déclarées, deux versions du formulaire, jours inscrits ou non), **étendu** de lignes du
grand livre : lignes sans code sur `VatPayable` / `VatRecoverable`, lignes `tax` posées sur le compte de l'autre côté
ou hors compte de TVA (compte différé, étranger ou de décompte compris), lignes de rôle différé, lignes `DE` sur un
compte suisse. Pour tout tirage : `calculer_formulaire` (83-1a) puis `concorder` ; (a) `difference = Σ effets`
exactement, sur chaque côté ; (b) toute ligne lue dont le mouvement n'est pas égal à son effet au formulaire, sur
l'un des deux côtés — qu'elle soit sur un compte `VatPayable`/`VatRecoverable` ou non —, est listée **exactement une
fois** en écart de mouvement ; (c) aucune ligne comptée du bon côté n'est listée en écart de
mouvement ; (d) `concorder` ne rend jamais `Err` sur un tirage cohérent. Test pur nommé de l'invariant rompu
(contribution d'impôt dont la ligne manque à la lecture → `Err`).

**AC-14 — Documentation.** `docs/api-external.md` : la route ajoutée à la ligne du tableau des routes lisibles qu'a
écrite 83-1b (son AC-8 : `GET /vat-periods/{year}`, `…/form`), et sa section : paramètres, forme du résultat, genres d'écart et
motifs (listes fermées), invariant « différence = somme des effets », statut, refus hérités du formulaire, phrase
« la concordance lit tout le mouvement des comptes de rôle `VatPayable` et `VatRecoverable`, et les lignes codées
d'un code suisse posées sur tout autre compte ; les comptes différés (mode reçu) et de TVA étrangère n'entrent pas
dans ses totaux ; elle ne lit aucun document ». Aucune garde de textes ne rougit
(`textes_coherents.rs`).

## Tâches

- [ ] T0 — Étape 0 : relire au code ce que 83-1a et 83-1b ont livré (Dépendances, chaque ligne vérifiée et citée
  au Change Log) ; `grep -rn credit_note_excludes_vat_from_report crates/` (l'ancien rapport n'est retiré que par
  83-6, développée après : la fonction existe encore ; retirer **cette seule fonction**, et une aide du fichier
  qu'elle laisserait inutilisée, C-3-1 ; consigné au Change Log).
- [ ] T1 — `kesh-core` : réemploi d'`effet_sur_les_totaux` de 83-1a (AC-3) ; `avertissements_du_groupe` publique (AC-6) ;
  `vat_concordance.rs` : types, listes fermées (genres, motifs, statuts), `concorder` (AC-2, AC-4 à AC-7, AC-9) ;
  tests purs et propriétés (AC-13).
- [ ] T2 — `kesh-db` : `repositories/vat_concordance.rs` (AC-8), lecture élargie des taux (AC-6, C-3a-5), tests
  d'intégration.
- [ ] T3 — `kesh-api` : service `concordance_tva` en une transaction de lecture (et l'extraction de
  `formulaire_tva_et_entree` sur une connexion fournie si 83-1b ne l'offre pas), service tracé dans
  `services/rapports.rs`, handler (dans `routes/vat_periods.rs` de 83-1b), montage dans `lib.rs`, ligne de
  `TABLE_DES_TRACES` (`tests/services_motif.rs`) (AC-10).
- [ ] T4 — Tests e2e `crates/kesh-api/tests/vat_concordance_e2e.rs` (AC-10 à AC-12), sondes de mutation de l'AC-11
  jouées et consignées.
- [ ] T5 — `docs/api-external.md` (AC-14).
- [ ] T6 — Gates : nextest **complète** (touche `kesh-db`), gate frontend inchangé (pour la forme), pas d'E2E
  Playwright (aucun écran) ; compteurs recomptés (aucune migration : audit des migrations et squash inchangés,
  vérifiés).

## Dev Notes

### L'existant, lu au code (tête `7e80b426e`)

- **#392, l'ancien rapport** : `crates/kesh-report/src/vat_report.rs` — la « réconciliation » (`:211-242`,
  `due_account_balance_sales_scope` `:266`) relit le grand livre **avec le filtre du rapport** (lignes liées à une
  facture validée) ; un avoir, lié par `credit_notes.journal_entry_id`, est invisible des deux côtés. Le test qui le
  grave : `crates/kesh-report/tests/vat_report_reconciliation.rs:539` (`credit_note_excludes_vat_from_report`). Tout
  ceci est retiré par 83-6 (partie A, ex-83-2c, développée **après** 83-3a ; C-0-8) ; 83-3a n'en retire que la
  fonction `credit_note_excludes_vat_from_report` (C-3-1, AC-11).
- **Rôles de compte** : `AccountRole` (`kesh-core/src/chart_of_accounts/mod.rs:68`, quatorze rôles ; `VatPayable`,
  `VatRecoverable`, `VatSettlement` singletons, `:157-178` ; différés et étrangers non singletons). Côté base :
  `kesh_db::entities::account::AccountRole` (`entities/account.rs:90`, texte PascalCase dans `accounts.role`). La
  colonne générée `singleton_role` est `active`-aware : un compte archivé garde `role`, d'où la lecture
  `accounts.role IN (…)` (archivés compris) et le compte **actif** pour l'AC-7.
- **Contrôles de la saisie** (`kesh-core/src/accounting/vat_lines.rs`) : `est_compte_de_tva_suisse` (`:407`, différés
  compris), `est_cote_impot_prealable` (`:437`, rendue publique par 83-1a), `refus_de_ligne` (`:449` ; rang 6 `:494-525`
  : une ligne `tax` d'un code `CH` sur `VatPayable` **ou** `VatRecoverable`, quel que soit le genre — d'où le genre
  `TAX_LINE_ON_OTHER_SIDE`), `avertissements_du_groupe` (`:534-650` : côté par côté, tolérance `centime × n` bases,
  base déclarée comparée seule, part déductible du côté préalable via `tva_attendue` `:732`), `TauxALaDate` (`:652`,
  clé `(Juridiction, catégorie)`), `CodeLu` (`:119`). Les contre-passations recopient les attributs sans contrôle
  (`controle_tva_requis` `:384`).
- **Lecture des codes** : `code_lu` (`repositories/vat_lines.rs:44`).
- **Réglages** : `statut_a_la_date` (`kesh-core/.../vat_settings.rs:541`), `StatutTva` (`:528`), `ReglageAnnee`
  (`:326`) ; `vat_settings::load_for_company` (`kesh-db/.../vat_settings.rs:54`, inscriptions `CH`/`domestic`).
- **Comptes désignés** : `company_invoice_settings.default_vat_payable_account_id` /
  `default_vat_recoverable_account_id` (`entities/company_invoice_settings.rs:27`), lus par la validation d'une
  facture (`invoices.rs:2574`) et d'un avoir (`credit_notes.rs:575`, `:751`) ; colonnes **distinctes** du rôle du
  compte (à l'installation, les comptes de rôle sont verrouillés par `lock_vat_role_accounts_in_tx`,
  `company_invoice_settings.rs:2049`, qui ne lit ni n'écrit les réglages ; la fixture de test désigne un compte sans
  rôle, ci-dessous) et modifiables séparément : d'où l'AC-7.
- **Factures et avoirs non codés** jusqu'à l'Epic 85 (`kesh-db/tests/invoices_validate_vat.rs`) : leur TVA est une
  ligne sans code sur le compte désigné — l'AC-11 s'en sert.
- **Patron de rapport tracé** : `Rapport::afficher` (`services/rapports.rs:564`), `DetailsTrace` (`:438`), lecture sans
  trace qui rend directement (`:1119`) ; exigences `EXIGENCES_TVA` (`:170`) — 83-1b ajoute `EXIGENCES_FORMULAIRE_TVA`.
- **Routes** : `GET /vat-settings` montée `lib.rs:1366` (authentifiées, tous rôles) ; l'ancienne `GET /reports/vat`
  `lib.rs:1625` (retirée par 83-6) ; `POST /journal-entries/{id}/reverse` `lib.rs:723`.
- **Fixture** : `seed_accounting_company` (`kesh-db/src/test_fixtures.rs:104`) désigne le compte `2000` pour la TVA
  due **sans lui poser de rôle** : les tests e2e de 83-3a créent ou désignent un compte `2200` de rôle `VatPayable`
  (et `1171` `VatRecoverable`), ou suivent la fixture qu'emploient les tests e2e de 83-1b.

### Pièges

- **Aucun filtre partagé** (C-3-2) : relire `form.lines`, ou lire le grand livre avec la clause du formulaire
  (rôles de ligne `base` et `tax` seuls, filtre `CH` seul), referait #392. La sonde de mutation de l'AC-11 le prouve.
- **Un seul instantané** (AC-10) : formulaire, taux, grand livre et comptes désignés lus dans la **même**
  transaction ; deux lectures sur deux connexions feraient d'une écriture concurrente un faux écart ou un `500`.
- **Les taux d'achat** (AC-6) : l'entrée du formulaire n'en porte pas ; la concordance lit les siens par la lecture
  élargie, sans quoi la part déductible ne se contrôle jamais.
- **Les avertissements de la saisie ont un rang** (`ligne`, 1-based dans l'écriture) : la concordance doit renuméroter
  les lignes d'un groupe et revenir au `lineId` (table rang → `lineId` par écriture).
- **`avertissements_du_groupe` lit le statut** : hors méthode effective ou à une date non assujettie, un groupe sans
  ligne de TVA ne s'avertit pas ; c'est voulu (la saisie fait de même).
- **Une ligne, deux écarts possibles** : mouvement et base × taux (AC-9) ; ne pas fusionner.
- **Montants** : `Decimal` exacts ; aucun arrondi ; une ligne en devise compte par ses `debit`/`credit` (CHF).
- **Date du jour** : la concordance n'en lit pas (le `provisional` vient du formulaire) ; garde
  `date_du_jour_garde.rs` inchangée.
- **Ne pas confondre** `TauxALaDate` (saisie, une date) et `TauxParDate` (83-1a, par catégorie et date).

### Choix propres à 83-3a (à reporter au registre par union)

- **C-3a-1** — Les écarts se rangent dans l'ordre de la lecture (date, numéro, `entry_id`, `line_order`), l'écart de
  mouvement d'une ligne avant son écart base × taux. Réversible : un tri.
- **C-3a-2** — Le nom du test réécrit change (`credit_note_vat_seen_by_concordance`) : l'ancien nom décrit le défaut.
  Le commentaire de tête cite l'ancien nom et l'issue, pour la recherche. Alternative : garder le nom (il affirmerait
  le contraire de ce que le test vérifie).
- **C-3a-3** — Les e2e de l'AC-12 posent par SQL direct les états que l'API refuse (rôle de compte changé après coup,
  code `DE` sur `2200`, ligne de rôle différé sur `2200`, ligne `tax` d'un code imposable avant l'inscription, ligne
  `CH` sur un compte différé) : ce sont les chemins réels d'un tel état (changement de rôle ou de réglage après coup,
  restauration, contre-passation) que l'API ne peut pas fabriquer d'un geste.
- **C-3a-4** (validation P1) — Le motif `outside_registration` de la fiche mère (C-3-8) prend ici la forme
  `reason = form_warning`, `formWarning = VAT_FORM_LINE_OUTSIDE_REGISTRATION` : le formulaire (83-1a AC-13) nomme
  déjà la ligne par cet avertissement, et un motif propre en serait une seconde écriture. Seul un avertissement
  **bloquant** fait un motif. Réversible : un motif de plus à la liste fermée.
- **C-3a-5** (validation P1) — La concordance lit les taux de **tout** code `CH` à catégorie de ses groupes (achats et
  corrections compris), par la lecture datée de 83-1b élargie (paramètre de genres, ou lecture sœur sur le même
  lecteur mémoïsé) : sans eux, `avertissements_du_groupe` ne contrôle jamais un groupe d'achat. Le formulaire garde
  sa lecture (aucun chiffre ne change). Alternative : laisser 83-4a élargir (elle se développe après 83-3a : l'AC-6
  de 83-3a ne pourrait pas être vert). Réversible.
- **C-3a-6** (validation P1) — Les lectures de la concordance (formulaire et son entrée, taux, grand livre, comptes
  désignés) se font dans **une** transaction de lecture, refermée par `rollback` (patron `services/ecritures.rs:258`) ;
  si `formulaire_tva_et_entree` de 83-1b ne prend pas de connexion, son corps s'extrait sur une connexion fournie,
  sans changement de comportement. Alternative : deux lectures, et un « invariant rompu » qui deviendrait un écart
  (masquerait les vrais bugs structurels : écartée). Réversible.

### Splitting préventif

Modules : `kesh-core`, `kesh-db`, `kesh-api`, `docs/` — quatre, sous le seuil. Aucun paquet npm.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_concordance.rs`, `#[cfg(test)]`) | effets d'une contribution (chaque chiffre, base sans effet) ; chaque genre et chaque motif ; ordre de décision ; listes fermées ↔ JSON ; base × taux (une base deux TVA, deux bases une TVA, scission 60 %, acquisition, contre-passation) ; statut ×3 ; comptes désignés ; invariant rompu (deux cas) ; **propriétés** (a) à (d) |
| `kesh-db/tests/vat_concordance_repository.rs` | AC-8 (douze cas) ; lecture élargie des taux (AC-6) ; comptes désignés et rôles (actif, archivé, aucun) |
| `kesh-api/tests/vat_concordance_e2e.rs` | AC-11 (assertions 1 et 2 ; variante codée en test distinct, horloge fixe ; sondes consignées) ; AC-12 (chaque genre et chaque motif, `DE`, écriture mixte, #1605, invariant partout) ; AC-10 (chaque refus hérité, chaque `reason` comprise, sans trace ; trace session et clé d'API, Consultation) ; AC-7 (comptes désignés) ; gardes de source (documents, noms de codes, une transaction de lecture) |
| `kesh-api/tests/services_motif.rs` | une ligne de `TABLE_DES_TRACES` (concordance, affichage), effectifs recomptés |

## Dépendances

| Story | Ce que la fiche en attend exactement (à recontrôler à la validation et à l'étape 0) | État |
|---|---|---|
| **83-1a** (`83-1a-formulaire-effectif-calcul-pur.md`, fille de 83-1, `split`) | `kesh-core/src/accounting/vat_form.rs` (son AC-14) : `FormulaireTva` avec `totals.taxDue`, `totals.inputTax`, `lines[*]` (`lineId`, `contributions: [{ box, rate, part, amount }]`), `warnings[*]` (`code`, `lineId?`, `blocking`), `period` (bornes calendaires, `provisional`) ; `Contribution`, `PartContribution` ; `EntreeFormulaire` (`reglage`, `periode`, `inscriptions`, `lignes`, `codes: HashMap<i64, CodeDuFormulaire>` dont se tire un `CodeLu`, `taux: TauxParDate` par (catégorie, date), `aujourd_hui`) ; `calculer_formulaire` pure ; **`effet_sur_les_totaux`** (son AC-10) ; constantes `CHIFFRE_*` (son AC-8) ; `CodeAvertissementFormulaire::ALL` et `est_bloquant` (son AC-9) ; son AC-9 (toute ligne `tax` `CH` d'un jour inscrit a une contribution ou un avertissement bloquant) et son AC-13 (jour non inscrit → `VAT_FORM_LINE_OUTSIDE_REGISTRATION`) ; son AC-12 (Σ contributions = chiffre) ; `est_cote_impot_prealable` publique ; le générateur de propriétés de `vat_form_tests.rs` | drafted, en validation |
| **83-1b** (`83-1b-formulaire-effectif-lecture-routes.md`) | `kesh-api` : `services/formulaire_tva.rs` avec **`formulaire_tva_et_entree(acces, lecture, year, period) -> Result<(EntreeFormulaire, FormulaireTva), AppError>`** et son enveloppe `formulaire_tva` (son AC-6, livrés : 83-3a ne les recrée pas ; elle n'en extrait que le corps sur une connexion fournie s'il n'y est pas, AC-10, C-3a-6) ; `formulaire_tva_rapport` dans `services/rapports.rs` (patron du service tracé) ; `EXIGENCES_FORMULAIRE_TVA` ; la variante de `DetailsTrace` qui **porte son `report_type`** (`vat-form` ; 83-3a y met `vat-concordance`) ; `routes/vat_periods.rs` et le montage des routes `vat-periods` ; les refus `VAT_FORM_UNAVAILABLE` (quatre `reason`) et `VAT_PERIOD_NOT_FOUND` ; `kesh-db` : `repositories/vat_form.rs` (`taux_des_lignes`, restreinte aux genres `sale` et `acquisition` — **élargie par 83-3a**, AC-6, C-3a-5) et `find_for_category_at_date_historique` (`vat_rates.rs`) ; la ligne `TABLE_DES_TRACES` du formulaire (`tests/services_motif.rs`) ; la ligne du tableau des routes lisibles de `docs/api-external.md` (son AC-8) ; la fixture e2e d'une année réglée et d'une inscription (`vat_form_e2e.rs`) | drafted, en validation |
| **83-6** (partie A, ex-83-2c) | retire `GET /api/v1/reports/vat`, son export, `kesh-report/src/vat_report.rs` et le reste de `tests/vat_report_reconciliation.rs` — **après** 83-3a (développée en dernier, C-0-8) ; 83-3a en retire seulement `credit_note_excludes_vat_from_report` (AC-11) ; aucune story de l'epic ne dessine la concordance hors de 83-3b (C-3-1) | drafted |
| **83-4a** | ajoutera motifs et part déductible aux 410/415/420 ; la concordance lit leurs contributions par `effet_sur_les_totaux` sans changement ; son AC-7 (scission juste : aucun écart) s'écrit dans `vat_concordance_e2e.rs` et suppose la lecture élargie des taux de 83-3a (C-3a-5) ; la part déductible datée (Q-3-2) est son affaire | drafted |
| **83-3b** (`83-3b-concordance-corrections-ecran.md`, regroupée avec l'écran de 83-4, C-0-7) | lira `ConcordanceTva` telle que l'AC-9 la décrit (noms de champs et listes fermées = contrat) | drafted |
| 81-4b | `avertissements_du_groupe`, `tva_attendue`, rang 6, scission | done, fusionnée |
| 81-3, 81-1c | réglages, inscriptions, juridiction, rôles `Foreign*` | done, fusionnées |
| Epic 84 | ajoutera le genre « écriture de décompte d'une autre période » (C-3-5, Q-3-1) | à venir |
| Epic 87 | rapprochement des comptes différés (C-3-6) | à venir |

## Notes de version

- **Ajouté** — La concordance de la TVA : `GET /api/v1/vat-periods/{year}/{period}/concordance` compare l'impôt du
  formulaire au mouvement complet des comptes de TVA due et d'impôt préalable, et liste chaque ligne d'écriture qui
  explique la différence : TVA sans code sur un compte de TVA, TVA comptée hors d'un compte de TVA ou sur le compte de
  l'autre côté, ligne codée que le formulaire ne compte pas, TVA qui s'écarte de base × taux. La différence est
  toujours égale à la somme des écarts listés. Un avoir y est vu comme toute autre écriture (#392).
- **À savoir** — Tant que les factures et les avoirs ne sont pas codés (documents codés : à venir), leur TVA apparaît
  à la concordance comme « TVA sans code sur un compte de TVA » : elle n'entre pas au formulaire avant d'être
  recodée.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 14 AC, choix C-3a-1 à C-3a-3 (et C-3-1 à C-3-11 de la mère) ; quatre
  modules, pas de découpage supplémentaire.
- 2026-12-06 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 12 LOW** avant
  remédiation, tous de la conception d'origine de la fiche ou de la dérive des fiches voisines (aucun recyclage :
  première passe). Rapport : `kesh-gate-logs/epic-tva/epic-83/83-3a-validate-p1.md`. Remédié dans la fiche :
  HIGH — taux des codes d'achat et de correction absents de l'entrée du formulaire (83-1b les restreint à `sale` et
  `acquisition`) : la part déductible ne se contrôlait jamais (AC-6 élargit la lecture, C-3a-5) ; MEDIUM — lectures
  du formulaire et du grand livre hors d'un même instantané (AC-10, une transaction, C-3a-6) ; dépendances sur la
  fiche 83-1 découpée et ses numéros d'AC (83-1a, 83-1b ; `effet_sur_les_totaux`, `formulaire_tva_et_entree` et le
  `report_type` sont livrés par elles) ; retrait de l'ancien rapport passé à 83-6, développée après (T0, AC-11, Dev
  Notes, Dépendances) ; lecture du grand livre ambiguë (« des mêmes écritures », « jamais lus » : clauses (i) et (ii),
  ligne `CH` sur un compte différé lue) ; AC-11 contradictoire (variante codée sur une autre société, horloge fixe
  pour `/reverse`) ; service tracé sans place ni ligne de `TABLE_DES_TRACES`. LOW — lignes citées (`:41`, `:90`),
  rôles de ligne liés et non littéraux, `lock_vat_role_accounts_in_tx`, refus hérités par `reason` (TDFN, taux
  forfaitaire, reçu) et sans trace, avertissement **bloquant** seul motif, chemin SQL de la ligne avant inscription,
  écriture mixte § 7, propriété (b) étendue, générateur partagé, motif `outside_registration` (C-3a-4), garde de
  source sans commentaires, « compte de TVA suisse » précisé. Choix nouveaux C-3a-4 à C-3a-6. Incohérences
  signalées hors de cette fiche (83-1b, 83-4a, 83-6, fiche mère) : au rapport. Statut laissé `drafted`.
