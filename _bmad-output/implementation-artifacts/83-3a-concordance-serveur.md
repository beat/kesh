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
- **Membre « formulaire »** : le `FormulaireTva` de la période, rendu par le service de 83-1 (`formulaire_tva`,
  appelé tel quel — aucun chiffre recalculé). Ses deux totaux : `taxDue` (impôt dû : impôts 3xx et 38x côté TVA due)
  et `inputTax` (impôt préalable : 400 + 405 + 410 − 415 − 420, acquisitions côté impôt préalable comprises).
- **Membre « grand livre »** : une **requête propre** de `kesh-db` (AC-8), qui ne partage **aucun filtre** avec celle
  du formulaire (C-3-2) : toutes les lignes, **codées ou non, quels que soient leur code, leur rôle de ligne et leur
  journal**, des comptes de rôle `VatPayable` ou `VatRecoverable` (rôles de compte **suisses**, comptes archivés
  compris), des écritures de la société datées de la **période calendaire** ; plus les lignes de code `CH` (rôle
  `base` ou `tax`) des mêmes écritures hors de ces comptes. Ses deux totaux : `ledger.taxDue = Σ (crédit − débit)` des
  lignes sur un compte `VatPayable`, `ledger.inputTax = Σ (débit − crédit)` des lignes sur un compte
  `VatRecoverable`.
- **Jamais lus** : les comptes `VatPayableDeferred`, `VatRecoverableDeferred` (C-3-6 ; mode reçu à l'Epic 87),
  `ForeignVatPayable`, `ForeignVatRecoverable` (C-3-7), `VatSettlement` (C-3-5), et **aucune table de document**
  (`invoices`, `credit_notes`, `supplier_invoices`, règlements : aucune jointure, garde AC-12).

**AC-2 — L'explication ligne par ligne (C-3-3).** La fonction pure `concorder` (AC-9) calcule, pour **chaque** ligne
lue par le membre grand livre :
- `mouvementDue(l) = crédit − débit` si le compte est `VatPayable`, sinon 0 ;
  `mouvementPrealable(l) = débit − crédit` si le compte est `VatRecoverable`, sinon 0 ;
- `formuleDue(l)` et `formulePrealable(l)` : l'effet de **ses** contributions au formulaire (`form.lines[*].contributions`,
  appariées par `lineId`) sur les deux totaux, par la **même** fonction que les totaux de 83-1 (AC-3) ; 0 pour une
  ligne sans contribution ;
- la ligne est un **écart** si `mouvementDue(l) ≠ formuleDue(l)` ou `mouvementPrealable(l) ≠ formulePrealable(l)` ;
  ses effets : `effectTaxDue = mouvementDue − formuleDue`, `effectInputTax = mouvementPrealable − formulePrealable`.

**Invariant** (exact, `Decimal`, sans arrondi) : `difference.taxDue = ledger.taxDue − form.taxDue = Σ effectTaxDue` et
`difference.inputTax = ledger.inputTax − form.inputTax = Σ effectInputTax` sur les écarts. Il tient par
construction si — et seulement si — toute contribution « impôt » du formulaire vient d'une ligne lue par le membre
grand livre ; c'est vrai (toute ligne codée `CH` des écritures de la période est lue) et c'est **vérifié** : une
contribution d'impôt dont le `lineId` est absent de la lecture, ou un résidu non nul, est un **invariant rompu** :
`tracing::error!` puis `AppError::Internal` (règle du `match` exhaustif de `CLAUDE.md`, § *Pattern batch* :
un bug structurel n'est pas un écart). Test de propriété (AC-13) sur la fonction pure **réelle de 83-1** et `concorder`.

**AC-3 — Un seul calcul de l'effet d'une contribution.** L'effet d'une contribution sur les totaux (impôt 3xx ou 38x
→ `taxDue` += montant ; 400, 405, 410 → `inputTax` += montant ; 415, 420 → `inputTax` −= montant ; base → aucun
effet) est **une** fonction pure de `kesh-core` (`effet_sur_les_totaux(&Contribution) -> (Decimal, Decimal)`,
`vat_form.rs`), dont les totaux du formulaire de 83-1 se servent aussi. Si 83-1 a calculé ses totaux autrement,
83-3a extrait cette fonction et y ramène le calcul des totaux, sans changer aucun chiffre (les tests de 83-1 restent
verts, inchangés). Aucun numéro de chiffre 3xx écrit en dur : le côté se lit au genre de la contribution
(`part`, présence du taux : 3xx et 38x portent un taux) et aux constantes nommées de 83-1 (400, 405, 410, 415, 420,
`CHIFFRE_PREALABLE_DES_ACQUISITIONS`).

### Les genres d'écart (liste fermée, C-3-4)

**AC-4 — Classement d'une ligne en écart.** Chaque écart porte un `kind`, **un seul**, pris dans la liste fermée
`GenreEcartConcordance::ALL` (testée dans les deux sens contre sa forme JSON), dans cet ordre de décision :

| `kind` | Condition | Effets |
|---|---|---|
| `UNCODED_LINE_ON_VAT_ACCOUNT` | ligne **sans code** sur un compte `VatPayable` ou `VatRecoverable` | mouvement entier |
| `CODED_LINE_NOT_COUNTED` | ligne **codée** sur un compte de TVA suisse, **sans** contribution d'impôt au formulaire ; `reason` (liste fermée, AC-5) | mouvement entier |
| `TAX_LINE_OFF_VAT_ACCOUNT` | ligne comptée en impôt au formulaire, sur un compte qui n'est ni `VatPayable` ni `VatRecoverable` (rôle retiré ou changé après coup, contre-passation d'une écriture dont le compte a changé de rôle, SQL direct) | − effet au formulaire |
| `TAX_LINE_ON_OTHER_SIDE` | ligne comptée en impôt au formulaire sur le compte de TVA **de l'autre côté** (TVA d'achat au crédit de la TVA due, TVA de vente sur l'impôt préalable — le rang 6 admet `VatPayable` **et** `VatRecoverable` pour tout code `CH`, `vat_lines.rs:494`) | les deux côtés |
| `TAX_AMOUNT_DEVIATION` | groupe dont la TVA s'écarte de base × taux (AC-6) | aucun (0, 0) |

Une ligne comptée du bon côté a, par la définition des chiffres (83-1 AC-8 à AC-10), `mouvement = effet au
formulaire` : elle n'est jamais un écart. Une ligne qui serait un écart sans entrer dans l'un des quatre premiers
genres est un invariant rompu (AC-2), testé par un test pur qui force le cas (contribution d'effet faux injectée).
**Aucun** genre « écriture de décompte d'une autre période » (C-3-5 : Epic 84).

**AC-5 — Les motifs d'une ligne codée non comptée.** `reason` (liste fermée `MotifNonCompte::ALL`, testée dans les
deux sens), dans cet ordre : `foreign_code` (code d'une autre juridiction que `CH`) ; `deferred_role` (rôle de ligne
`base_deferred` ou `tax_deferred`) ; `base_role` (rôle `base` sur un compte de TVA, refusé par l'API, `VAT_BASE_LINE_ON_VAT_ACCOUNT`, `vat_lines.rs:524` ;
possible par un changement de rôle du compte) ; `form_warning` (ligne `tax` que le formulaire nomme dans un
avertissement — `formWarning` porte alors son code : `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`,
`VAT_TAX_ON_UNTAXED_CODE`, `VAT_FORM_LINE_OUTSIDE_REGISTRATION`, 83-1 AC-10 bis et AC-13 bis). Une ligne `tax` `CH`
sans contribution et sans avertissement est un invariant rompu (83-1 AC-10 bis garantit l'une ou l'autre).

**AC-6 — L'écart base × taux, réemployé de la saisie (C-3-9).** `kesh-core` rend publique la fonction
`avertissements_du_groupe` (`vat_lines.rs:534`, aujourd'hui privée ; ou un enveloppe publique de même nom de module,
au choix du développement — **une seule** comparaison base × taux dans le dépôt). Pour chaque groupe
`(entry_id, vat_group)` des lignes de code `CH` et de rôle `base` ou `tax` lues (membre grand livre), la concordance
construit les `LigneACoder` (débit, crédit, rôle et type du compte, `vat`), le `CodeLu` du code (`CodeDuFormulaire`
de 83-1), le `StatutTva` de la date de l'écriture (`statut_a_la_date(inscriptions, [réglage de l'année], date)`,
`vat_settings.rs:541`) et le taux à la date (`TauxParDate` de 83-1, converti en `TauxALaDate` de cette date) ; chaque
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
(?, ?) OR (jel.vat_code_id IS NOT NULL AND vc.jurisdiction = ? AND jel.vat_role IN ('base','tax'))` — les deux rôles
liés depuis `AccountRole::VatPayable.as_str()` et `AccountRole::VatRecoverable.as_str()`, la juridiction depuis
`Juridiction::CH` (constantes, jamais de littéral dans le SQL : patron `FILTRE_SUISSE`,
`repositories/vat_settings.rs:40`) ; tri (date, numéro d'écriture, `entry_id`, `line_order`). Colonnes : `lineId`,
`entryId`, `entryNumber`, `entryDate`, `journal`, `description`, `accountId`, numéro, nom, type et rôle du compte,
`debit`, `credit`, `vat_code_id`, code court et juridiction du code, `vat_role`, `vat_group`, `vat_base_amount`. **Aucune
jointure** à une table de document. Et `comptes_designes_et_roles(executor, company_id)` (AC-7). Tests d'intégration
`kesh-db/tests/vat_concordance_repository.rs` : ligne sans code sur `VatPayable` lue ; ligne sur `ForeignVatPayable`,
`VatPayableDeferred`, `VatSettlement` non lue ; ligne `CH` `base` sur un compte de produit lue ; ligne `DE` sur un
compte de produit non lue ; ligne `DE` sur `VatPayable` lue (rôle de compte) ; compte de rôle `VatPayable` archivé
lu ; autre société non lue ; bornes incluses ; ordre (deux exercices, même période).

**AC-9 — Le calcul pur (`kesh-core`).** `kesh-core/src/accounting/vat_concordance.rs` (neuf, sans I/O) : types
`LigneDeConcordance`, `EntreeConcordance` (le `FormulaireTva`, les lignes du grand livre, les codes et taux de
l'`EntreeFormulaire` de 83-1, le réglage et les inscriptions, les comptes désignés), `ConcordanceTva`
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
  `services/` : exige `EXIGENCES_FORMULAIRE_TVA.affichage` (83-1), obtient le formulaire **et** son entrée par le
  service de 83-1 (Dépendances : `formulaire_tva_et_entree`), lit le grand livre (AC-8) sur les bornes
  **calendaires** de la période, appelle `concorder`. Les refus du formulaire passent tels quels (C-3-8 :
  `409 VAT_FORM_UNAVAILABLE` et ses `reason`, `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR`) ; aucun code
  d'erreur neuf ;
- service tracé et route `GET /api/v1/vat-periods/{year}/{period}/concordance`, montée à côté de `…/form` (routes
  authentifiées, tous rôles, clés d'API comprises ; société de `current_user.company_id`) ; trace
  `report.generated`, `details_json` `{ "report_type": "vat-concordance", "year", "period", "period_start",
  "period_end" }`, par la variante de `DetailsTrace` qu'ajoute 83-1 (Dépendances).
- Tests e2e : les trois refus hérités (un par code) ; trace `report.generated` de ces détails (session, et clé
  d'API → `actor_type = 'api_key'`) ; rôle Consultation admis.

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
3. **variante codée** : la même vente passée par une écriture codée (code de vente au taux normal, groupe base + TVA
   sur `2200`, journal Ventes, sans document) en juin, et sa contre-passation (`POST /journal-entries/{id}/reverse`)
   datée du 1.7.2026 → T2 et T3 `balanced`, `difference` nulle ; au T3, `form.taxDue = −81.00 = ledger.taxDue` (les
   deux membres voient la diminution, chacun par sa propre lecture).

**Preuve qu'il rougit sur l'ancien comportement** (l'ancien rapport n'existe plus quand 83-3a se développe : 83-2 l'a
retiré) — **sonde de mutation**, jouée au développement, consignée au Dev Agent Record et **non commitée** : restreindre
la lecture `lignes_de_concordance` aux écritures liées à une facture validée (le filtre de l'ancien rapport,
`INNER JOIN invoices i ON i.journal_entry_id = jel.entry_id … i.status = 'validated'`, `vat_report.rs:266-280` à la
tête de la fiche, `due_account_balance_sales_scope`) → les assertions 1 rougissent (l'avoir redevient invisible) ; la remise en état les ramène au vert.
Seconde sonde : faire relire au membre grand livre `form.lines` au lieu de sa requête → l'assertion 1 rougit
(l'écriture non codée n'est plus vue).

**AC-12 — Les autres genres, un test chacun, et les gardes.** `vat_concordance_e2e.rs` :
- `TAX_LINE_OFF_VAT_ACCOUNT` : écriture codée de vente (TVA sur `2200`), puis rôle `VatPayable` **retiré** de `2200`
  et posé sur un autre compte (SQL direct, comme un changement de rôle après coup) → écart sur la ligne, effets
  `(−81.00, 0)` ; et la ligne n'est pas lue en « sans code » ;
- `TAX_LINE_ON_OTHER_SIDE` : TVA d'un code d'achat au **crédit** de `2200` (admis par le rang 6) → un écart, effets
  sur les deux côtés, et `difference` = somme des effets ;
- `CODED_LINE_NOT_COUNTED` : un code de vente sans catégorie (chiffre 220) portant une ligne `tax` sur `2200` → motif
  `form_warning`, `formWarning = VAT_TAX_ON_UNTAXED_CODE` ; une ligne `tax` codée avant l'inscription (période où
  l'inscription commence au 15 du mois) → `VAT_FORM_LINE_OUTSIDE_REGISTRATION` ; une ligne de code `DE` posée par SQL
  sur `2200` → `foreign_code` ;
- **juridiction** (C-3-7, note § 5.2) : une vente et un achat `DE` sur `ForeignVatPayable` / `ForeignVatRecoverable`
  → la concordance est **identique** (JSON comparé) à celle de la même période sans elles ;
- **#1605** : une écriture codée du journal Banque (vente au taux normal, TVA sur `2200`) → aucun écart ;
- **invariant** dans **chaque** test e2e : `difference = Σ effets`, côté par côté ;
- **garde « aucune jointure aux documents »** : un test de source qui lit `repositories/vat_concordance.rs` et
  `services/…concordance…` et échoue s'ils nomment `invoices`, `credit_notes`, `supplier_invoices`,
  `invoice_settlements` ou `journal_entry_id` (patron des gardes de source du dépôt, ex.
  `vat_rates_acces_garde.rs`) ;
- **garde « noms de codes »** : aucun `"TVA"`, `"IPM"`, `"DIMCP"` dans le code de production neuf (consignes de
  l'epic) ; les tests créent leurs codes ou les retrouvent par genre, chiffre, catégorie, juridiction.

**AC-13 — Propriétés (`kesh-core`).** Générateur : celui de 83-1 (lignes codées tirées au hasard, tous genres et
chiffres, deux côtés, bases déclarées, deux versions du formulaire, jours inscrits ou non), **étendu** de lignes du
grand livre : lignes sans code sur `VatPayable` / `VatRecoverable`, lignes `tax` posées sur le compte de l'autre côté
ou hors compte de TVA, lignes de rôle différé, lignes `DE` sur un compte suisse. Pour tout tirage :
`calculer_formulaire` (83-1) puis `concorder` ; (a) `difference = Σ effets` exactement, sur chaque côté ; (b) toute
ligne lue sur un compte `VatPayable`/`VatRecoverable` dont le mouvement n'est pas égal à son effet au formulaire est
listée **exactement une fois** en écart de mouvement ; (c) aucune ligne comptée du bon côté n'est listée en écart de
mouvement ; (d) `concorder` ne rend jamais `Err` sur un tirage cohérent. Test pur nommé de l'invariant rompu
(contribution d'impôt dont la ligne manque à la lecture → `Err`).

**AC-14 — Documentation.** `docs/api-external.md` : la route ajoutée à la ligne du tableau des routes lisibles qu'a
écrite 83-1 (`GET /vat-periods/{year}`, `…/form`), et sa section : paramètres, forme du résultat, genres d'écart et
motifs (listes fermées), invariant « différence = somme des effets », statut, refus hérités du formulaire, phrase
« la concordance ne lit que les comptes de rôle `VatPayable` et `VatRecoverable` ; les comptes différés (mode reçu)
et de TVA étrangère n'y entrent pas ; elle ne lit aucun document ». Aucune garde de textes ne rougit
(`textes_coherents.rs`).

## Tâches

- [ ] T0 — Étape 0 : relire au code ce que 83-1 et 83-2 ont livré (Dépendances, chaque ligne vérifiée et citée au
  Change Log) ; `grep -rn credit_note_excludes_vat_from_report crates/` (doit être vide après 83-2 ; sinon, retirer la
  seule fonction, C-3-1).
- [ ] T1 — `kesh-core` : `effet_sur_les_totaux` (AC-3) ; `avertissements_du_groupe` publique (AC-6) ;
  `vat_concordance.rs` : types, listes fermées (genres, motifs, statuts), `concorder` (AC-2, AC-4 à AC-7, AC-9) ;
  tests purs et propriétés (AC-13).
- [ ] T2 — `kesh-db` : `repositories/vat_concordance.rs` (AC-8), tests d'intégration.
- [ ] T3 — `kesh-api` : service `concordance_tva`, service tracé, handler (dans `routes/vat_periods.rs` de 83-1),
  montage dans `lib.rs` (AC-10).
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
  ceci est retiré par 83-2 ; 83-3a ne le touche pas (C-3-1).
- **Rôles de compte** : `AccountRole` (`kesh-core/src/chart_of_accounts/mod.rs:68`, quatorze rôles ; `VatPayable`,
  `VatRecoverable`, `VatSettlement` singletons, `:157-178` ; différés et étrangers non singletons). Côté base :
  `kesh_db::entities::account::AccountRole` (`entities/account.rs:70`, texte PascalCase dans `accounts.role`). La
  colonne générée `singleton_role` est `active`-aware : un compte archivé garde `role`, d'où la lecture
  `accounts.role IN (…)` (archivés compris) et le compte **actif** pour l'AC-7.
- **Contrôles de la saisie** (`kesh-core/src/accounting/vat_lines.rs`) : `est_compte_de_tva_suisse` (`:407`, différés
  compris), `est_cote_impot_prealable` (`:437`, rendue publique par 83-1), `refus_de_ligne` (`:449` ; rang 6 `:494-525`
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
  facture (`invoices.rs:2574`) et d'un avoir (`credit_notes.rs:575`, `:751`) ; posés depuis les rôles à l'installation
  (`lock_vat_role_accounts_in_tx`, `company_invoice_settings.rs:2049`) mais modifiables séparément ensuite : d'où
  l'AC-7.
- **Factures et avoirs non codés** jusqu'à l'Epic 85 (`kesh-db/tests/invoices_validate_vat.rs`) : leur TVA est une
  ligne sans code sur le compte désigné — l'AC-11 s'en sert.
- **Patron de rapport tracé** : `Rapport::afficher` (`services/rapports.rs:564`), `DetailsTrace` (`:438`), lecture sans
  trace qui rend directement (`:1119`) ; exigences `EXIGENCES_TVA` (`:170`) — 83-1 ajoute `EXIGENCES_FORMULAIRE_TVA`.
- **Routes** : `GET /vat-settings` montée `lib.rs:1366` (authentifiées, tous rôles) ; l'ancienne `GET /reports/vat`
  `lib.rs:1625` (retirée par 83-2) ; `POST /journal-entries/{id}/reverse` `lib.rs:723`.
- **Fixture** : `seed_accounting_company` (`kesh-db/src/test_fixtures.rs:104`) désigne le compte `2000` pour la TVA
  due **sans lui poser de rôle** : les tests e2e de 83-3a créent ou désignent un compte `2200` de rôle `VatPayable`
  (et `1171` `VatRecoverable`), ou suivent la fixture qu'emploient les tests e2e de 83-1.

### Pièges

- **Aucun filtre partagé** (C-3-2) : relire `form.lines`, ou lire le grand livre avec la clause du formulaire
  (`vat_role IN ('base','tax')` seule, filtre `CH` seul), referait #392. La sonde de mutation de l'AC-11 le prouve.
- **Les avertissements de la saisie ont un rang** (`ligne`, 1-based dans l'écriture) : la concordance doit renuméroter
  les lignes d'un groupe et revenir au `lineId` (table rang → `lineId` par écriture).
- **`avertissements_du_groupe` lit le statut** : hors méthode effective ou à une date non assujettie, un groupe sans
  ligne de TVA ne s'avertit pas ; c'est voulu (la saisie fait de même).
- **Une ligne, deux écarts possibles** : mouvement et base × taux (AC-9) ; ne pas fusionner.
- **Montants** : `Decimal` exacts ; aucun arrondi ; une ligne en devise compte par ses `debit`/`credit` (CHF).
- **Date du jour** : la concordance n'en lit pas (le `provisional` vient du formulaire) ; garde
  `date_du_jour_garde.rs` inchangée.
- **Ne pas confondre** `TauxALaDate` (saisie, une date) et `TauxParDate` (83-1, par catégorie et date).

### Choix propres à 83-3a (à reporter au registre par union)

- **C-3a-1** — Les écarts se rangent dans l'ordre de la lecture (date, numéro, `entry_id`, `line_order`), l'écart de
  mouvement d'une ligne avant son écart base × taux. Réversible : un tri.
- **C-3a-2** — Le nom du test réécrit change (`credit_note_vat_seen_by_concordance`) : l'ancien nom décrit le défaut.
  Le commentaire de tête cite l'ancien nom et l'issue, pour la recherche. Alternative : garder le nom (il affirmerait
  le contraire de ce que le test vérifie).
- **C-3a-3** — Les e2e de l'AC-12 posent par SQL direct les états que l'API refuse (rôle de compte changé après coup,
  code `DE` sur `2200`) : ce sont les chemins réels d'un tel état (changement de rôle, restauration, contre-passation)
  que l'API ne peut pas fabriquer d'un geste.

### Splitting préventif

Modules : `kesh-core`, `kesh-db`, `kesh-api`, `docs/` — quatre, sous le seuil. Aucun paquet npm.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_concordance.rs`, `#[cfg(test)]`) | effets d'une contribution (chaque chiffre, base sans effet) ; chaque genre et chaque motif ; ordre de décision ; listes fermées ↔ JSON ; base × taux (une base deux TVA, deux bases une TVA, scission 60 %, acquisition, contre-passation) ; statut ×3 ; comptes désignés ; invariant rompu (deux cas) ; **propriétés** (a) à (d) |
| `kesh-db/tests/vat_concordance_repository.rs` | AC-8 (neuf cas) ; comptes désignés et rôles (actif, archivé, aucun) |
| `kesh-api/tests/vat_concordance_e2e.rs` | AC-11 (trois assertions, sondes consignées) ; AC-12 (chaque genre, `DE`, #1605, invariant partout) ; AC-10 (refus hérités ×3, trace session et clé d'API, Consultation) ; AC-7 (comptes désignés) ; gardes de source (documents, noms de codes) |

## Dépendances

| Story | Ce que la fiche en attend exactement (à recontrôler à la validation et à l'étape 0) | État |
|---|---|---|
| **83-1** | (1) `kesh-core/src/accounting/vat_form.rs` : `FormulaireTva` avec `totals.taxDue`, `totals.inputTax`, `lines[*]` (`lineId`, `contributions: [{ box, rate, part, amount }]`), `warnings[*]` (`code`, `lineId`), `period` (bornes calendaires, `provisional`) ; `EntreeFormulaire` (réglage, inscriptions, codes `CodeDuFormulaire` qui portent ou construisent un `CodeLu`, taux `TauxParDate` par (catégorie, date)) ; `calculer_formulaire` pure ; constantes nommées 400, 405, 410, 415, 420 et `CHIFFRE_PREALABLE_DES_ACQUISITIONS` ; (2) l'AC-10 bis de 83-1 (toute ligne `tax` `CH` a une contribution ou un avertissement) et l'AC-13 (Σ contributions = chiffre) ; (3) `kesh-api` : `formulaire_tva(acces, lecture, year, period)` dans `services/`, et **une variante qui rend aussi l'entrée** — `formulaire_tva_et_entree(…) -> Result<(EntreeFormulaire, FormulaireTva), AppError>`, dont `formulaire_tva` est l'enveloppe ; si 83-1 ne l'a pas, 83-3a la crée par extraction, sans changer le comportement de `formulaire_tva` ; (4) `EXIGENCES_FORMULAIRE_TVA` ; (5) la variante de `DetailsTrace` du formulaire **paramétrée par son `report_type`** (sinon 83-3a lui ajoute ce champ, `vat-form` gardé pour le formulaire) ; (6) `routes/vat_periods.rs` et le montage des routes `vat-periods` ; (7) les refus `VAT_FORM_UNAVAILABLE`, `VAT_PERIOD_NOT_FOUND` ; (8) la fixture e2e d'une année réglée et d'une inscription | drafted, validation P1 faite |
| **83-2** | retire `GET /api/v1/reports/vat`, son export, `kesh-report/src/vat_report.rs` et `tests/vat_report_reconciliation.rs` (donc l'ancien `credit_note_excludes_vat_from_report`) ; **ne dessine aucune concordance** (C-3-1) | backlog |
| **83-4** | ajoutera motifs et part déductible aux 410/415/420 ; la concordance lit leurs contributions par `effet_sur_les_totaux` sans changement ; la part déductible datée (Q-3-2) est son affaire | backlog |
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
