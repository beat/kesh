# Story 84-4a — Le décompte rectificatif, côté serveur

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-07, en autonomie, sur `epic/tva-4-depots` (tête 3d8c680f0 : kickoff
de l'Epic 84 ; Epics 81, 82, la partie « gels » de l'Epic 88 et quatre stories de l'Epic 83 fusionnées). Aucune fiche
sœur de l'Epic 84 n'existait à l'écriture : leurs types, fonctions et routes sont cités par les **noms partagés** du
fichier d'epic ; ce que cette story attend de chacune est à la section « Dépendances » et se recontrôle à l'étape 0 du
développement. Lignes citées : ce commit. Validation à lancer. -->

## Story

En tant qu'**assujetti à la TVA qui a déposé le décompte d'une période et y trouve une erreur**,
je veux que l'**Administrateur rouvre ce décompte avec un motif**, que j'écrive la correction **à sa vraie date dans
la période**, puis que je dépose un **décompte rectificatif de la période entière** qui remplace le précédent,
afin de corriger l'erreur hors du décompte ordinaire (art. 129 OTVA), en gardant chaque version déposée lisible avec
son XML, et en connaissant l'écart, chiffre par chiffre, entre l'ancienne et la nouvelle version.

## Contexte

- **Le droit** (`droit-tva.md` § 7) : une **erreur** ne se reporte pas dans le décompte suivant (art. 129 OTVA :
  « en dehors des décomptes ordinaires ») ; elle se corrige par un **décompte rectificatif** de la période
  (« Korrekturabrechnung », `typeOfSubmission = 2`), « rempli intégralement comme lors du premier dépôt, auquel il se
  substitue » ; on peut corriger une correction, « la dernière correction déposée fait alors foi » ; « rétroactivement
  jusqu'à 5 ans » (art. 72 al. 2 et art. 42 al. 1 LTVA, prescription relative de 5 ans dès la fin de la période
  fiscale, absolue de 10 ans, al. 6). La **concordance annuelle** (`typeOfSubmission = 3`, 84-5) « ne se corrige
  plus ». Un **ajustement** de contre-prestation (art. 41 LTVA) n'est pas une erreur : il s'écrit daté de la période où
  il est comptabilisé, sans réouverture (C-0-7).
- **La conception** (§ 4, ligne « Erreur trouvée en cours d'année » et « Erreur plus ancienne » ; § 6.1 « La
  réouverture ») : réouverture par l'**Administrateur**, avec **motif**, audit `vat_return.reopened` ; elle dégèle les
  écritures de la période, **et seulement elles** ; le dépôt suivant refige la période ; nouvelle version figée,
  l'ancienne passe `superseded` et reste lisible avec son XML et ses pièces. Le **delta** est « comptabilisé » par
  TVA-4.3 (« Comptabiliser et payer », hors de cet epic, C-0-3) : cette story le **calcule et l'expose** seulement.
- **Le fichier d'epic** fixe les noms : `vat_returns.kind` (`initial`, `correction`, `annual`), `revision` (numéro de
  version du décompte de la période, C-0-4 — **à ne pas confondre** avec `version`, le verrou optimiste),
  `status` (`draft`, `filed`, `reopened`, `superseded`), `supersedes_id`, `reopened_at`, `reopened_by`,
  `reopen_reason` ; refus `VAT_RETURN_NOT_REOPENABLE`, `VAT_RETURN_STALE`, `VAT_RETURN_IMMUTABLE` ; routes
  `POST /api/v1/vat-returns/{id}/reopen` et `POST /api/v1/vat-returns/{id}/corrections` ; audit `vat_return.reopened`.
  Le registre ajoute : introuvable ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` (C-0-10) ; ordre unique des
  verrous (C-0-8) ; `amount_due` `NULL` jusqu'à la confirmation (C-0-9). Les fiches sœurs ajoutent
  `VAT_RETURN_DRAFT_EXISTS` (84-1 C-1-12, 84-3a C-3a-4), que cette story réemploie.

### Le cycle de vie d'une période (ce que cette story ajoute en gras)

```
initial r1 : draft ──file──▶ filed ──**reopen**──▶ **reopened** ──(r2 filed)──▶ **superseded**
                                                     │
                       **corrections** ▼
correction r2 : draft ──file──▶ filed ──**reopen**──▶ reopened ──(r3 filed)──▶ superseded …
```

Invariant : par `(company_id, year, period)` hors concordance (`period ≥ 1`), **au plus une** version `filed`, **au
plus une** version `reopened`, **au plus un** brouillon ; une version `reopened` existe seulement si aucune version
`filed` n'existe pour la période ; la version `filed` (ou, pendant une réouverture, la version `reopened`) est celle de
plus haute `revision` parmi les non-brouillons.

## Critères d'acceptation

### La réouverture

**AC-1 — `POST /api/v1/vat-returns/{id}/reopen`.** Corps `{ "version": <i32>, "motif": "<texte>" }`. Route
d'**administration** (`admin_routes` de `crates/kesh-api/src/lib.rs:333`, à côté de
`/api/v1/fiscal-years/{id}/reopen`, `lib.rs:583`) : Administrateur seul, **fermée aux clés d'API**
(`ensure_not_pat`, `403 API_KEY_ADMIN_FORBIDDEN`, comme `reopen_fiscal_year`, `routes/fiscal_years.rs:556`). Société de
`current_user.company_id` ; un `id` inconnu ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` (C-0-10) **avant** le
contrôle du motif (anti-énumération, patron `fiscal_years.rs:558-563` ; un corps qui ne se lit pas du tout est rejeté
par l'extracteur, comme dans ce patron). Ordre des contrôles : rôle et clé d'API (`403`), existence (`404`), motif
(`400`), puis, en transaction, les verrous dans l'ordre de l'AC-13 (C-0-8), les états (`409`, AC-3 et AC-5), puis le
verrou optimiste (`409 OPTIMISTIC_LOCK_CONFLICT`).

**AC-2 — Le motif.** `trim()`, puis non vide (`400 VALIDATION_ERROR`, clé `error-vat-return-reopen-motif-empty`) et au
plus 500 scalaires Unicode (`chars().count()`, `400`, clé `error-vat-return-reopen-motif-too-long`) — mêmes bornes que
la réouverture d'exercice (`REOPEN_MOTIF_MAX`, `fiscal_years.rs:565-579`). Le motif enregistré est le motif *trimé*.

**AC-3 — Ce qui se rouvre : la dernière version déposée d'une période, et elle seule.** Se rouvre une version
`status = filed` de `kind ∈ {initial, correction}`. Tout autre cas → `409 VAT_RETURN_NOT_REOPENABLE` avec
`details: { reason, year, period, revision }`, `reason` dans la **liste fermée** (testée) :

| `reason` | Cas |
|---|---|
| `not_filed` | brouillon (`draft`) — un rectificatif en brouillon ne se rouvre pas, il se modifie ou se supprime |
| `already_reopened` | version déjà `reopened` (deuxième réouverture, concurrente ou non) |
| `superseded` | version remplacée par un rectificatif déposé — seule la dernière version déposée fait foi |
| `annual_not_correctable` | `kind = annual` : une concordance annuelle ne se corrige plus (art. 72 LTVA, page AFC) |
| `annual_reconciliation_filed` | une concordance annuelle (`kind = annual`, `status = filed`) est déposée pour l'année de la version (AC-5) |

**Priorité** (une seule raison par refus, testée) : `annual_not_correctable` d'abord (genre `annual`, quel que soit le
statut) ; puis, selon le statut, `not_filed`, `already_reopened`, `superseded` ; enfin, pour une version `filed`,
`annual_reconciliation_filed`. Les raisons se jugent par la route sur la ligne verrouillée ; le refus
`VAT_RETURN_NOT_REOPENABLE` de `mark_reopened_in_tx` (84-1) n'est qu'une défense.

Message traduit par `reason` (quatre locales), qui dit **quoi faire** (ex. `superseded` : « rouvrez la version
N, la dernière déposée »).

**AC-4 — L'effet de la réouverture.** Dans **une** transaction : `status` `filed → reopened`, `reopened_at` (horloge de
la requête, jamais l'heure système), `reopened_by` (utilisateur), `reopen_reason` (motif trimé), `version + 1` ;
**rien d'autre** ne change dans la ligne ni dans ses `vat_return_lines` et `vat_return_documents` (un décompte déposé ne
se réécrit jamais : figures, `xml_sha256`, `filed_at`, `filed_by` intacts — test qui compare la ligne avant et après,
colonne par colonne, hors les quatre colonnes nommées). Audit `vat_return.reopened`, entité `vat_return`, id de la
version, `details: { year, period, revision, kind, motif, notices: [codes] }`, acteur de la session. Réponse `200` :
le détail de la version (forme de `GET /{id}` de 84-3a) et `notices` (AC-6).

**AC-5 — Pas de réouverture après la concordance annuelle déposée.** Si une version `kind = annual`, `status = filed`
existe pour `(company_id, year)` de la version visée → `409 VAT_RETURN_NOT_REOPENABLE`, `reason:
annual_reconciliation_filed`, `details.annualReturnId`. Motif : une concordance déposée gèle toute l'année (84-2
C-2-8 : tous les genres gèlent) — rouvrir la période ne la dégèlerait pas —, et la concordance « ne se corrige plus »
(page AFC). Règle écrite au manuel et à `docs/api-external.md` : après la concordance, une erreur d'une période de
cette année ne se corrige plus dans Kesh par un rectificatif (Q-4a-2 : limite au regard de l'art. 72 al. 2 LTVA et de
la ligne « Erreur plus ancienne » de la conception § 4). Le contrôle se fait **sous le verrou de l'année** (AC-13), si
bien qu'une concordance déposée en même temps ne passe pas entre le contrôle et l'écriture.

**AC-6 — Ce que Kesh signale à la réouverture, sans bloquer.** `notices` (liste fermée testée, `[{ code, params }]`,
messages traduits), écrites aussi dans les `details` de l'audit :
- `BOOKS_LOCK_COVERS_PERIOD` (`params: { booksLockedThrough, periodEnd }`) : le verrou de période de la société
  (`companies.books_locked_through`) couvre encore une date de la période ; pour y écrire la correction, l'Administrateur
  le lève (`POST /api/v1/companies/current/books-lock/release`, motif) — Kesh ne le lève pas d'office (« le plus strict
  l'emporte », conception § 7.2) ;
- `FISCAL_YEAR_CLOSED_IN_PERIOD` (`params: { fiscalYearName }`) : l'exercice d'une date de la période est clos ; la
  correction exige sa réouverture ;
- `PRESCRIPTION_LIKELY` (`params: { year, prescribedFrom }`) : la période fiscale (année civile de `year`) est finie
  depuis plus de 5 ans au jour de Zurich (`prescribedFrom = 1er janvier de year + 6`) ; la créance est probablement
  prescrite (art. 42 al. 1 LTVA), sauf interruption que Kesh ne connaît pas (principe 5 de la conception : avertir,
  non refuser).

**AC-7 — Le dégel : la période rouverte et elle seule.** Le moteur des gels (84-2) ne compte comme gel
`Gel::VatReturnFrozen` ou `Gel::VatPeriodFiled` (84-2 C-2-1, qui remplacent `Gel::VatReturnFiled`) que les versions
**`status = filed`** (lecture `filed_freeze_facts_in_tx`, 84-2 AC-5) : une version `reopened`, `superseded` ou `draft`
ne gèle rien. Conséquences, chacune testée de bout en bout (`kesh-api/tests`) :
1. après réouverture du T1, le `PUT` et le `DELETE` d'une écriture **comptée** par la version rouverte passent (sous
   réserve des autres gels) ; une ligne codée **créée** datée du T1 passe ; le `PATCH …/line-attributes` (attributs de
   TVA) et le recodage d'une ligne du T1 passent ;
2. une écriture comptée par le décompte **déposé** du T2 (non rouvert) reste refusée (`409 VAT_RETURN_FROZEN`), et une
   ligne codée datée du T2 reste refusée (`409 VAT_PERIOD_FILED`) — « seulement elles » ;
3. un autre gel qui couvre le T1 (verrou de période, exercice clos, gel de compte) refuse toujours, avec **sa** cause
   (« le plus strict l'emporte ») ;
4. `GET /api/v1/journal-entries/{id}` d'une écriture du T1 rend une `editPermission` **sans** la cause du décompte
   déposé tant que la période est rouverte, et **avec** elle après le dépôt du rectificatif.

### Le brouillon rectificatif

**AC-8 — `POST /api/v1/vat-returns/{id}/corrections`.** Corps `{ "version": <i32> }` (verrou optimiste de la version
rouverte). Rôle : celui de la création d'un brouillon de 84-3a (`POST /`, Comptable ou Administrateur ; mêmes règles
de clé d'API que lui — Dépendances). **Ordre des contrôles**, chacun testé :
1. rôle (`403`) ; forme du corps (`400`) ; `{id}` inconnu ou d'une autre société → `404 VAT_RETURN_NOT_FOUND` (C-0-10) ;
2. transaction ; verrous dans l'ordre de l'AC-13 (C-0-8) ;
3. `{id}` n'est pas la version **rouverte** → `409 VAT_RETURN_NOT_CORRECTABLE`, `details: { reason: "not_reopened",
   status, kind, revision }` (liste fermée d'une raison, testée : brouillon, déposée, remplacée, concordance) ;
4. un brouillon existe déjà pour la période → `409 VAT_RETURN_DRAFT_EXISTS`, `details.existingId` — **le code et la
   variante d'`AppError` de 84-3a** (C-3a-4, 84-1 C-1-12), non un code propre au rectificatif ;
5. `version` du corps ≠ celle de la version rouverte → `409 OPTIMISTIC_LOCK_CONFLICT` (contrôlé par la route sur la
   ligne verrouillée : `create_draft_in_tx` de 84-1 ne prend pas la version de la version remplacée) ;
6. **exactement** les refus de la création de 84-3a, par le même chemin (AC-2 de 84-3a, étapes 3 et 6) : `409
   VAT_FORM_UNAVAILABLE`, `409 VAT_XML_FORM_NOT_FILEABLE`, `422 VAT_XML_REJECTED` ; la période étant déjà déposée, le
   refus `VAT_RETURN_PERIOD_NOT_ENDED` ne peut pas se produire (gardé par ce même chemin) ;
7. insertion par `create_draft_in_tx` (84-1, `kind = correction`, `supersedes_id`), audit, commit.

Effet : un brouillon `kind = correction`, `status = draft`, `revision = revision de la version rouverte + 1` (rendue par
`controler_creation` de 84-1), `supersedes_id = id de la version rouverte`, mêmes `year`, `period`, `period_start`,
`period_end` ; **instantané neuf** de la **période entière** (chiffres et lignes comptées tirés du grand livre
**maintenant**, sur la connexion de la transaction), en-tête du XML figé à la création (84-3a C-3a-1), `amount_due`
`NULL` (C-0-9), construit par **la même fonction** que le brouillon initial de 84-3a — aucun second constructeur (DRY ;
seuls `kind`, `revision`, `supersedes_id` diffèrent). Audit `vat_return.created`, `details` de 84-3a complétés de
`{ kind: "correction", revision, supersedesId }`. Réponse `201` : le détail du brouillon, avec son `delta` (AC-11). La
version rouverte n'est pas modifiée (pas même `version`).

**AC-9 — `POST /api/v1/vat-returns` (84-3a) ne crée pas de rectificatif.** `kind = correction` dans le corps de
`POST /` → `400 VALIDATION_ERROR` qui nomme `kind` et renvoie à `POST /{id}/corrections` ; un brouillon `initial` pour
une période qui a une version `filed`, `reopened` ou `superseded` reste refusé par 84-3a (`409
VAT_RETURN_ALREADY_FILED`, Dépendances). Test des deux.

**AC-10 — Le brouillon rectificatif suit le chemin commun.** Lecture (`GET /{id}`, `GET /{id}/lines`), XML
(`GET /{id}/xml`), refus du brouillon périmé et accusé (`VAT_RETURN_STALE`, `acknowledgeStale`, 84-3a C-3a-6) et suppression
(`DELETE /{id}`, brouillon seulement, audit `vat_return.draft_deleted`) sont **ceux de 84-3a**, sans branche propre au
rectificatif sauf le type du XML (AC-12) et le remplacement au dépôt (AC-14). Supprimer le brouillon rectificatif
laisse la période **rouverte** ; un nouveau `POST /{id}/corrections` sur la version rouverte repart d'un instantané
neuf avec la **même** `revision` (la révision d'un brouillon supprimé n'est jamais déposée : pas de trou dans les
révisions déposées). Test.

### Le delta par chiffre

**AC-11 — Calculé et exposé, non comptabilisé.** Une **fonction pure** de `kesh-core` (aucune I/O), dans le module de
84-1 (`crates/kesh-core/src/accounting/vat_returns.rs`), sur deux `InstantaneDecompte` (84-1 AC-5.4), calcule, entre les
chiffres de la version remplacée (`supersedes_id`) et ceux du rectificatif, `delta = rectificatif − remplacée`. C'est
**la seule** fonction de delta par chiffre de l'epic : `ecart_des_chiffres` de 84-3a (AC-10 de 84-3a) l'est ou la
délègue (C-4a-10, « À reprendre » de la validation) :
- `figures` : un élément par chiffre de l'**union** des chiffres des deux instantanés, dans l'ordre de
  `CHIFFRES_DU_FORMULAIRE` (`crates/kesh-core/src/accounting/vat_form.rs:109`) puis, pour un chiffre hors de cette
  liste, croissant ; un chiffre absent d'un côté vaut `0` ; `{ box, previous, current, delta }` ;
- `suppliesPerRate` et `acquisitions` : un élément par clé `(box, category, rate)` de l'union, `{ box, category, rate,
  previousBase, currentBase, deltaBase, previousTax, currentTax, deltaTax }` ;
- `totals` : `taxDue`, `inputTax`, `payable`, `payableRounded`, `acquisitionBase`, `acquisitionTax`, chacun
  `{ previous, current, delta }` (le montant **calculé** par Kesh est `payable`/`payableRounded`) ;
- `amountDue` : `{ previous, current, delta }` sur `amount_due`, le montant **confirmé** par l'utilisateur (84-6a,
  `PUT …/payment` ; signé, dû positif) ; `NULL` tant qu'il n'est pas confirmé (C-0-9) — donc toujours `null` côté
  brouillon — et `delta` `null` dès qu'un côté l'est.

Montants `Decimal` exacts (jamais de flottant), deux décimales, aucun arrondi intermédiaire. Exposé dans `GET /{id}`
d'une version `kind = correction` (brouillon ou déposée, ou remplacée) sous `delta: { supersededId, revision,
previousRevision, figures, suppliesPerRate, acquisitions, totals, amountDue }` ; `delta: null` pour `initial` et
`annual`. Calculé **à la lecture** depuis les deux instantanés (qui ne changent plus une fois déposés), **non stocké**
(aucune colonne : la migration de 84-1 ne la prévoit pas, et une valeur dérivée stockée pourrait diverger). La
fonction est **publique** pour que 84-5 (concordance annuelle, delta du grand livre contre les dernières versions
déposées) et la story « Comptabiliser et payer » la réemploient (DRY). Aucune écriture comptable n'est produite.

### Le XML du rectificatif

**AC-12 — `typeOfSubmission = 2`.** `GET /api/v1/vat-returns/{id}/xml` (84-3a) d'une version `kind = correction`, quel
que soit son statut, rend un XML eCH-0217 dont `generalInformation/typeOfSubmission` vaut `2`
(`SubmissionType::Corrective`, `crates/kesh-vat/src/model.rs:69`) et dont le contenu est le **décompte entier** de la
période tiré de l'instantané du rectificatif (comme le dit 83-5b, C-5b-4 : type 2 = contenu du type 1, seul le type
change) ; `kind = initial` → `1`. Test : à en-tête égal (même UID, même nom de société, même binaire), le XML d'un
rectificatif et celui de la version qu'il remplace ne diffèrent que par `typeOfSubmission`, `generationTime`,
`businessReferenceId` (qui porte l'id et le type, 84-3a C-3a-10) et les montants qui ont changé ;
chaque XML produit passe la validation de la crate `kesh-vat` (contrôles TVA-0003 à TVA-0007 de 83-5a) et, au gate
local, le XSD (comme 83-5b).

### Le dépôt du rectificatif

**AC-13 — L'ordre unique des verrous (C-0-8).** La réouverture (AC-4), la création d'un rectificatif (AC-8) et le
dépôt d'une version (`POST /{id}/file` de 84-3a) prennent, dans leur transaction et **dans cet ordre** : 1) la ligne
`companies` de la société (`SELECT id FROM companies WHERE id = ? FOR UPDATE`, sentinelle existante, patron
`verrouiller_societe`) ; 2) la ligne `vat_years (company_id, year)` (`FOR UPDATE` ; elle existe pour toute année dont
une période a un décompte — l'année non réglée est refusée à la création, et sa suppression est refusée dès qu'une
période est déposée, D-6 : son absence est un invariant rompu, `AppError::Internal`) ; 3) les lignes `vat_returns`
visées (`FOR UPDATE`, `id` croissant), puis la lecture de la concordance de l'année (AC-5) ; 4) s'il le faut, les
écritures (dépôt, 84-1 `lock_for_filing_in_tx`). Même ordre partout ; 84-3a et 84-5 s'y alignent (registre C-0-8). Les
deux routes neuves sont enveloppées dans `crate::retry::retry_app_on_deadlock` (`crates/kesh-api/src/retry.rs:40`),
opérations `vat_returns::reopen` et `vat_returns::create_correction`, le dépôt de 1 à 4 étant refait à chaque tentative.
Au registre `crates/kesh-api/tests/audit_route_registry.rs`, elles sont classées **`SansEcritureAuJournal`** (elles
n'écrivent pas au journal comptable, comme `fiscal_years::reopen_fiscal_year` et `accounts::unfreeze_account`,
`:604`, `:624`, qui sont pourtant enveloppées) et inscrites au doc-comment du module parmi les routes enveloppées sans
écriture au journal, opérations nommées (patron du paragraphe « Story 88-1a », `:407-412`) — C-4a-11.

**AC-14 — Au dépôt d'un rectificatif, la version remplacée passe `superseded`, dans la même transaction.** Le dépôt
(`POST /{id}/file` de 84-3a) d'un brouillon `kind = correction` fait, dans **sa** transaction : contrôle que la version
`supersedes_id` est toujours `reopened` (sinon `409 VAT_RETURN_NOT_CORRECTABLE`, `reason: not_reopened` — cas
impossible sous le verrou, gardé quand même) ; puis `mark_filed_in_tx` de 84-1, qui passe **d'abord** la version
remplacée `reopened → superseded` (`version + 1`), **puis** le brouillon `filed` (chemin commun de 84-3a : `filed_at`,
`filed_by`, `xml_sha256`, refus du périmé) — aucune seconde logique de remplacement dans cette story. **Rien d'autre**
ne change dans la version remplacée (`reopen_reason`, `reopened_at`, `reopened_by`, figures, lignes intacts ; ses pièces
ne sont ni retirées ni modifiées — 84-6a peut en ajouter et confirmer son paiement, sur une version `reopened` ou
`superseded`, hors de cette transaction). Audit `vat_return.filed` du rectificatif, `details` de 84-3a enrichis de
`{ kind: "correction", revision, supersededId, delta: { totals } }` (pas `amountDue` : `NULL` au dépôt, C-0-9) —
**pas** d'action d'audit neuve (le fichier d'epic n'en déclare pas). Si l'une des
deux écritures échoue, aucune ne reste (test par injection d'échec ou par refus du périmé : la version remplacée reste
`reopened`).

**AC-15 — Le regel.** Dès le dépôt du rectificatif, les écritures qu'il compte et les lignes codées datées de la
période sont de nouveau gelées (84-2 lit la version `filed`) ; les écritures comptées par la version remplacée et non
par le rectificatif (ex. une écriture supprimée ou dédatée pendant la réouverture, ou contre-passée et remplacée) ne
sont **plus** gelées par elle (version `superseded`). Tests de bout en bout : une écriture comptée par r1 et par r2 →
`409 VAT_RETURN_FROZEN` après le dépôt de r2 ; une écriture créée pendant la réouverture et comptée par r2 → refusée ;
une écriture datée d'une **autre** période, comptée par r1 seulement parce qu'elle y était datée avant d'être
dédatée pendant la réouverture, n'est plus gelée par r1 (elle l'est seulement par le décompte de sa nouvelle période
s'il est déposé).

### L'historique

**AC-16 — Les versions d'une période.** `GET /api/v1/vat-returns?year=Y&period=P` (filtre `period` **ajouté** à la
liste de 84-3a, entier `0..=12`, `400 VALIDATION_ERROR` sinon). Forme de la réponse : **celle de 84-3a** (AC-7 de 84-3a,
`{ year, periods, returns }`) ; avec `period`, `returns` ne porte que les versions de cette période et `periods` que
cette période (vide pour `0`) ; sans `period`, rien ne change au filtrage. `returns` rend **toutes** les versions,
brouillon compris, triées par période puis `revision` croissante ; la forme courte de 84-3a (`id, period, kind,
revision, status, amountDue, filedAt, createdAt, version`) est **complétée**, avec ou sans filtre (ajout de champs
seulement), de `filedBy`, `supersedesId`, `supersededById` (dérivé : l'id de la version dont `supersedes_id` vaut la
sienne, `null` sinon), `reopenedAt`, `reopenedBy`, `reopenReason`. `GET /{id}`,
`GET /{id}/lines` et `GET /{id}/xml` lisent une version **`superseded` ou `reopened`** comme une version `filed` (aucun
refus par statut ; test explicite par statut) : « l'ancienne reste lisible avec son XML et ses pièces ». Lecture
ouverte aux rôles de lecture des décomptes de 84-3a ; société de la session (une version d'une autre société → `404
VAT_RETURN_NOT_FOUND`).

### Transverse

**AC-17 — Concurrence (tests de bout en bout, deux requêtes réellement simultanées sur deux connexions, patron des
tests de rejeu existants).**
1. Deux réouvertures simultanées de la même version (même `version`) : une `200`, l'autre `409 VAT_RETURN_NOT_REOPENABLE`
   `already_reopened` (sérialisées par les verrous de l'AC-13, les états se jugent avant la version : AC-1), **une
   seule** entrée d'audit `vat_return.reopened`.
2. Réouverture pendant un rectificatif en brouillon : rouvrir la version `reopened` → `already_reopened` ; rouvrir le
   brouillon → `not_filed`.
3. Deux `POST /{id}/corrections` simultanés : un `201`, l'autre `409 VAT_RETURN_DRAFT_EXISTS` ; un seul brouillon en
   base.
4. Réouverture du T1 simultanée au dépôt d'une concordance de l'année (dès que 84-5 existe ; sinon test du seul
   contrôle AC-5, et ce cas porté à 84-5) : l'un des deux gagne, jamais les deux.
5. Invariant de l'en-tête (« au plus une version `filed` par période ») vérifié après chaque scénario.

**AC-18 — Multi-société.** Chaque route neuve et le filtre `period` sont scopés par `current_user.company_id` ; test
avec deux sociétés : rouvrir, créer un rectificatif, lire l'historique ou le delta d'une version de l'autre société →
`404 VAT_RETURN_NOT_FOUND` ; aucune fuite dans la liste. Les verrous de l'AC-13 se prennent sur les lignes `companies`
et `vat_years` **de la société**.

**AC-19 — RBAC et clés d'API.** Réouverture : Administrateur seul (Comptable → `403`, Lecteur → `403`, clé d'API de
tout rôle → `403 API_KEY_ADMIN_FORBIDDEN`) — ajoutée au bloc clos de `crates/kesh-api/tests/admin_pat_denied_e2e.rs`
(`:111-117`, à côté de `/api/v1/fiscal-years/1/reopen`). Rectificatif : rôles et clés de `POST /` de 84-3a. Historique
et delta : rôles de lecture de 84-3a.

**AC-20 — Audit et registres.** `vat_return.reopened` ajouté à `ACTIONS` de `crates/kesh-api/src/audit_labels.rs`
(ordre alphabétique, `:76`) avec son libellé dans les quatre locales ; les deux routes mutantes neuves inscrites au
registre `crates/kesh-api/tests/audit_route_registry.rs` (`Traced`, `SansEcritureAuJournal`, enveloppe déclarée au
doc-comment du module : AC-13), et les assertions de partition **recomptées depuis la source** (jamais `+2` de
confiance) ; le libellé du journal d'audit
montre le motif (test sur le rendu de `details`).

**AC-21 — Textes.** Codes et messages : `VAT_RETURN_NOT_REOPENABLE` (cinq raisons), `VAT_RETURN_NOT_CORRECTABLE` (une
raison, `not_reopened` ; `VAT_RETURN_DRAFT_EXISTS` et `VAT_RETURN_NOT_FOUND` réemploient les clés de 84-3a, sans
doublon), motif vide et trop long, trois `notices`, le libellé d'audit — **quatre locales** (`fr-CH`, `de-CH`, `it-CH`,
`en-CH` de `crates/kesh-i18n/locales/*/messages.ftl`, bloc propre à la story, commentaire `## Story 84-4a`) ; aucun nom
de code du jeu suisse en dur dans le code de production (les chiffres passent par `CHIFFRES_DU_FORMULAIRE` et les
instantanés). Aucun contrôle visible n'est ajouté (l'écran est 84-4b) : pas de capture d'écran.

**AC-22 — Documentation.** `docs/api-external.md` : dans la section des décomptes déposés de 84-3a, les deux routes, le
corps, les refus et leurs raisons, les `notices`, le filtre `period`, la forme de `delta`, la règle « pas de
réouverture après la concordance », le type 2 du XML, et la mention `(*depuis la release de l'Epic 84*)`. Manuel FR
(`.tex` seulement, **aucun PDF**) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, dans la section des
décomptes déposés de 84-3a/84-3b (voisine de `\subsection{Décompte TVA}`, `:521`), un paragraphe « Le décompte
rectificatif » (côté règles : qui rouvre, motif, ce qui se dégèle et seulement cela, le dépôt qui regèle, la version
remplacée lisible, le delta, l'erreur contre l'ajustement, la concordance qui ferme la porte, la prescription signalée ;
l'écran est décrit par 84-4b) ; `docs/manual/fr/chapitres/administration/securite.tex:70`, la liste des routes
d'administration fermées aux clés : « réouverture d'un décompte de TVA déposé ». Le PDF se contrôle à la release
(CLAUDE.md § « Le prompt d'une passe doit NOMMER le manuel »).

## Tâches

- [ ] **T0 — Étape 0 : recontrôler les Dépendances** au code de la branche (84-1, 84-2, 84-3a fusionnées ? noms réels ?)
  et écrire au Change Log, ligne lue citée, chaque écart et sa résolution. (tous AC)
- [ ] **T1 — Tests d'abord** (rouges sans le code) : `kesh-core` (delta), `kesh-db` (transitions), `kesh-api/tests`
  (`vat_returns_corrections_e2e.rs`, neuf). (AC-3, 4, 7, 8, 11, 14, 15, 17)
- [ ] **T2 — `kesh-core` : delta pur.** Fonction publique et ses types `Serialize` (camelCase) ; tests de table et de
  propriété (AC-11). (AC-11)
- [ ] **T3 — `kesh-db` : réemployer, ne pas refaire.** Le dépôt `vat_returns` de 84-1 livre `mark_reopened_in_tx`,
  `create_draft_in_tx` (`kind = correction`, `supersedes_id`, révision rendue par `controler_creation`) et
  `mark_filed_in_tx` (remplacement `reopened → superseded` puis dépôt) : aucune seconde fonction. Ajouts éventuels, dans
  ce seul fichier : le verrou de la ligne `vat_years` (AC-13) s'il n'existe pas déjà dans `vat_settings.rs`, et la
  lecture de la concordance déposée de l'année (AC-5). ⛔ Patch `kesh-db` → **nextest complète**. (AC-3, 4, 5, 8, 13, 14)
- [ ] **T4 — `kesh-api` : service et routes.** Handlers `reopen_vat_return` et `create_vat_return_correction` dans le
  module de routes de 84-3a ; montage (`admin_routes` pour reopen ; groupe de `POST /` pour corrections) ; `notices` ;
  filtre `period` ; `delta` au détail ; `AppError` neufs et leur rendu (`crates/kesh-api/src/errors.rs`, patron de
  `VatFormUnavailable`). (AC-1, 2, 6, 8, 9, 11, 16, 18, 19)
- [ ] **T5 — Gel : vérifier, ne pas refaire.** Lire la requête des faits de 84-2 (`filed_freeze_facts_in_tx` du dépôt
  `vat_returns`, appelée par `entry_gel_facts_in_tx`, `project_reassignment.rs:414`, et par les écrivains du journal) :
  elle ne retient que `status = 'filed'`. Si oui, seuls les tests AC-7/AC-15 ; sinon, corriger **à cet endroit
  seulement** et le dire au Change Log. (AC-7, 15)
- [ ] **T6 — XML type 2.** Vérifier la correspondance `kind → SubmissionType` de 84-3a ; tests AC-12. (AC-12)
- [ ] **T7 — Audit, registres, i18n.** (AC-20, 21)
- [ ] **T8 — Documentation.** `docs/api-external.md`, manuel FR `.tex`, `securite.tex`. (AC-22)
- [ ] **T9 — Gates** (consignes de l'epic) : `cargo fmt`, clippy workspace, nextest **complète** (place 2), gate
  frontend (`front.sh`, catalogues touchés), aucun E2E Playwright neuf (aucun écran) ; ne déclarer que ce qui a tourné.

## Dev Notes

### Ce qui existe, au code (lignes de 3d8c680f0)

- **Le moteur des gels** — `crates/kesh-core/src/accounting/freezes.rs` : `Gel::VatReturnFiled { period_start,
  period_end }` (`:190`), rang 2 (`:218`), code de cause `VAT_RETURN_FILED` (`:233`), verdicts (`:356-357` :
  `VatAttributes` refusé, `OtherAttributes` permis), `edit_permission` (`:406`), `writer_refusal` (`:441`),
  `GelFacts.vat_returns_filed: Vec<(NaiveDate, NaiveDate)>` « toujours vide jusqu'à TVA-4.1 » (`:461-473`),
  `gels_from_facts` (`:488`, boucle `:503`). Inerte en production : `refusal_of` rend `Invariant` s'il est construit
  (`crates/kesh-db/src/repositories/journal_entries.rs:1913-1945`) ; faits construits vides à
  `journal_entries.rs:2190` et `project_reassignment.rs:534` ; accroche unique déclarée
  `project_reassignment.rs:412` (« `vat_returns_filed` se remplit **ici**, et nulle part ailleurs »). **84-2** branche
  tout cela, en remplaçant `Gel::VatReturnFiled` par `Gel::VatReturnFrozen` (rang 2) et `Gel::VatPeriodFiled` (rang 3)
  (84-2 C-2-1) ; cette story **n'y ajoute rien** sauf si la requête de 84-2 ne filtrait pas `status = 'filed'` (T5).
- **L'accroche des réglages** — `crates/kesh-db/src/repositories/vat_settings.rs:147-170`, `year_has_filed_period`
  (rend `false`, marqueur `ACCROCHE-TVA-4`, garde `crates/kesh-db/tests/vat_settings_repository.rs:302`). Réécrite par
  84-1 ou 84-2. Attendu : une période **rouverte** ou **remplacée** compte comme déposée pour cette garde (Dépendances
  D-6).
- **Le modèle du geste de levée** — la réouverture d'exercice (`routes/fiscal_years.rs:549-579` : `ensure_not_pat`,
  404 d'abord, motif trimé, `REOPEN_MOTIF_MAX` 500) et la levée d'un gel de compte (Epic 88 :
  `routes/accounts.rs:1026-1068`, `unfreeze_account`, enveloppe `retry_app_on_deadlock("accounts::unfreeze")` ; dépôt
  `crates/kesh-db/src/repositories/accounts.rs:4562`, `unfreeze` : motif trimé et non vide, transaction, ligne prise
  `FOR UPDATE`, refus `IllegalStateTransition` qui disent quoi faire, audit `account.unfrozen` par
  `NewAuditLogEntry::par(acteur, …)`). Montage admin : `lib.rs:583-601` (exercice, verrou de période, gel de compte).
  Reprendre ces patrons, ne pas en inventer un.
- **Le formulaire** — `crates/kesh-api/src/services/formulaire_tva.rs:150` `formulaire_tva_et_entree` (instantané de
  lecture cohérent, `ContexteAcces`, `Lecture`) ; `FormulaireTva` (`crates/kesh-core/src/accounting/vat_form.rs:810`),
  `MontantDuChiffre` (`:749`), `LigneParTaux` (`:758`), `TotauxDuFormulaire` (`:771`), `CHIFFRES_DU_FORMULAIRE`
  (`:109`). Le brouillon de 84-3a fige un `FormulaireTva` ; le rectificatif passe par le même constructeur.
- **Le XML** — `crates/kesh-vat/src/model.rs:65-81` `SubmissionType::{FirstFiling, Corrective,
  AnnualReconciliation}` et `code()` ; écrivain `write` (`crates/kesh-vat/src/xml.rs:85`). La route du grand livre
  `…/vat-periods/{year}/{period}/xml` (83-5b) n'est **pas encore** sur cette branche (`lib.rs:1449-1460` : `periods`,
  `form`, `form/export`) ; le XML d'un décompte déposé est celui de l'**instantané** (`GET /vat-returns/{id}/xml`,
  84-3a), non du grand livre, mais il se produit par les fonctions pures de 83-5b (`vers_vat_return`, `Entete`), que
  84-3a exige (D-7).
- **Erreurs** — `OPTIMISTIC_LOCK_CONFLICT` (`crates/kesh-api/src/errors.rs:6327-6329`) ; refus de valeur par code
  (`errors.rs:8330-8360`, liste blanche de clés).
- **Clés d'API fermées** — `crates/kesh-api/tests/admin_pat_denied_e2e.rs:111-117` (bloc clos) ;
  `docs/manual/fr/chapitres/administration/securite.tex:70` (liste en prose des gestes réservés).

### Ce que la story change, et ce qu'elle préserve

- **Change** : deux routes neuves, un filtre de liste, un champ `delta` au détail, la branche « remplacer » du dépôt,
  trois transitions de statut (`filed → reopened`, `reopened → superseded`, création `correction`).
- **Préserve** : le dépôt d'une version `initial` (84-3a) se comporte exactement comme avant (test de non-régression :
  dépôt d'un T2 initial pendant que le T1 est rouvert) ; aucune ligne `vat_returns` déposée n'est réécrite hors des
  colonnes de statut, de réouverture et de `version` ; les refus de gel des autres périodes ; le XML d'un `initial`
  (type 1).

### Pièges

- **`revision` ≠ `version`** (C-0-4) : le corps porte `version` (verrou) ; la réponse porte les deux.
- **Pas de seconde table de décision** des gels : la seule règle neuve est « un statut autre que `filed` ne gèle pas »,
  et elle vit dans la requête des faits de 84-2.
- **Le motif ne s'interpole pas** dans un code d'erreur ni dans une clé i18n ; il va dans `reopen_reason` et dans les
  `details` de l'audit.
- **La période rouverte n'enlève pas la garde des réglages** (D-6) : changer la méthode d'une année dont une période a
  été déposée reste refusé (`VAT_YEAR_FILED`), même pendant la réouverture.
- **La version rouverte ne disparaît pas de l'échéancier** : la période « a été déposée » ; c'est 84-3b/84-4b qui
  affichent « rouverte ».
- **Ne pas lever le verrou de période d'office** (AC-6) : signaler seulement.
- **Horloge** : `state.horloge` (jour de Zurich) pour `reopened_at` et la prescription ; jamais `Utc::now()` direct.
- **Rejeu sur interblocage** : le dépôt `kesh-db` ouvre et conclut sa transaction à chaque tentative et refait tous ses
  contrôles (patron `accounts::unfreeze`).

### Tests prescrits (rouges sans le code)

`kesh-core` (module du delta) :
- delta à chiffres égaux → tous nuls ; un chiffre changé ; un chiffre présent d'un seul côté (vaut 0 de l'autre) ;
  ordre de `CHIFFRES_DU_FORMULAIRE` puis croissant ; clés `(box, category, rate)` d'une ventilation par taux présentes
  d'un seul côté ; `amountDue` absent d'un côté ; propriété : `previous + delta = current` pour chaque élément, et
  `delta(a, a) = 0`, `delta(a, b) = −delta(b, a)` (générateur de 83-1a, `vat_form_generateur.rs:40`).

`kesh-db` (tests `#[sqlx::test]` sur le squash) — seulement pour ce que cette story ajoute au dépôt (verrou de
`vat_years`, lecture de la concordance de l'année, T3) ; les transitions elles-mêmes sont testées par 84-1 (AC-12 de
84-1) et, de bout en bout, ci-dessous :
- réouverture : `filed → reopened` ; refus de chaque raison de AC-3, dans l'ordre de priorité ; colonnes intactes hors
  les quatre ; audit écrit ; verrou optimiste périmé.
- rectificatif : `revision + 1`, `supersedes_id`, instantané neuf ; `not_reopened` ; `VAT_RETURN_DRAFT_EXISTS`.
- dépôt d'un rectificatif : remplacée `superseded` dans la même transaction ; échec du dépôt (périmé) → remplacée
  reste `reopened` ; invariant « au plus une `filed` ».

`kesh-api/tests/vat_returns_corrections_e2e.rs` (neuf) : AC-1 (404 autre société avant le corps), AC-2, AC-3 (cinq
raisons), AC-4, AC-5, AC-6 (trois notices), AC-7 (quatre points), AC-8, AC-9, AC-10, AC-11 (delta au détail, `null`
pour `initial`), AC-12 (type 2 et diff des XML), AC-14, AC-15 (trois écritures), AC-16 (historique, lecture par
statut), AC-17 (cinq scénarios), AC-18, AC-19, AC-20 (audit et motif rendu).

### Mutations prescrites (chacune doit faire rougir au moins un test nommé au Change Log)

1. La requête des faits de gel retient aussi `status = 'reopened'` → AC-7 (1) rougit.
2. Elle retient aussi `superseded` → AC-15 (troisième écriture) rougit.
3. Le dépôt d'un rectificatif ne passe pas la remplacée à `superseded` (ou le fait hors de la transaction) → AC-14 et
   l'invariant rougissent.
4. `reopen` accepte une version `superseded` → AC-3 `superseded` rougit.
5. Le contrôle de la concordance (AC-5) est retiré → AC-5 rougit.
6. Le delta inverse le signe (`remplacée − rectificatif`) → test de propriété et AC-11 rougissent.
7. `kind = correction` rend `typeOfSubmission = 1` → AC-12 rougit.
8. Le rectificatif réemploie `revision` sans `+ 1` → AC-8 rougit (84-1 n'a pas d'unicité sur `revision` : seul le
   test le voit).
9. Les verrous de l'AC-13 sont retirés de `reopen` → AC-17 (1) ou (4) rougit (au moins par l'invariant ou l'audit
   double).
10. `POST /{id}/corrections` rend un code propre au lieu de `VAT_RETURN_DRAFT_EXISTS` → AC-17 (3) rougit.

### Inventaire des sites non résolus (classe : « un chemin qui fait foi d'une version qui ne fait plus foi »)

Ensemble clos des lecteurs de `vat_returns` qui choisissent **une** version par période, à inventorier au code à
l'étape 0 (`grep -rn "vat_returns" crates/ --include=*.rs`) et à classer chacun « résolu » (filtre `status = 'filed'`,
ou lecture de toutes les versions voulue) ou « angle mort assumé », au Change Log :
1. les faits du gel (84-2) — `filed` seul ;
2. `year_has_filed_period` (garde des réglages) — `filed`, `reopened`, `superseded` (D-6) ;
3. la liste et le statut de chaque période (84-3a/84-3b) — dernière version non brouillon ;
4. le refus d'un brouillon `initial` sur une période déjà déposée (84-3a) — `filed`, `reopened`, `superseded` ;
5. la concordance annuelle (84-5) — `filed` seul (la dernière version déposée de chaque période) ;
6. le `.keshbackup` et la restauration (84-1) — toutes les versions, statuts inclus ;
7. l'export de souveraineté, s'il exporte `vat_returns` — toutes les versions.
Un site non classé est un finding de revue.

### Dérogation à la règle de splitting

Non requise : la story touche quatre crates (`kesh-core` pour le delta, `kesh-db`, `kesh-api`, `kesh-i18n`) et la
documentation, soit cinq modules au plus ; elle est déjà le découpage « serveur » du kickoff (C-0-6).

### Références

- Conception `conception-finale.md` (hors dépôt) § 4, § 5, § 6.1, § 7.2, § 9.2, § 11 risque 5, § 12 TVA-4 (4.4).
- `droit-tva.md` (hors dépôt) § 7.1 à 7.3 (art. 72, 42 LTVA ; art. 129 OTVA ; pages AFC « Décompte de rectification »
  et « Concordance annuelle »).
- `_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md` (noms partagés ; ligne 84-4a).
- `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` (C-0-3, C-0-4, C-0-7).
- `_bmad-output/implementation-artifacts/83-5b-route-xml.md` C-5b-4 (type 2 = décompte entier).
- `_bmad-output/implementation-artifacts/88-2-le-plus-strict-l-emporte.md` et `epic-88-choix-autonomes.md` C-2-11.
- CLAUDE.md § Review Iteration Rule, § Priorités des défauts, § Migration breaking policy (aucune migration ici),
  § Test Locally First, § Travailler à plusieurs développeurs.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — 84-1 (schéma et dépôt), tel que sa fiche le prescrit.** Les colonnes du fichier d'epic, dont `kind`,
  `revision`, `status`, `supersedes_id`, `reopened_at`, `reopened_by`, `reopen_reason` (`VARCHAR(500)`), `version` ;
  l'unicité partielle `uq_vat_returns_slot (company_id, year, period, current_slot)` (au plus une version `filed` ou
  `reopened`, au plus un brouillon) et `UNIQUE (supersedes_id)` — non une unicité sur `revision` ; le module pur
  `kesh-core/src/accounting/vat_returns.rs` (`VatReturnStatus::peut_passer_a`, `controler_creation`,
  `InstantaneDecompte`) ; le dépôt `vat_returns.rs` : `mark_reopened_in_tx` (`Filed → Reopened`, motif non blanc),
  `create_draft_in_tx` (`kind = correction` avec `supersedes_id`), `lock_for_filing_in_tx` et `mark_filed_in_tx`
  (remplacement puis dépôt), `find_by_id`, `list_by_year`. Cette story les **appelle** sans les doubler. Écart à
  reprendre par 84-1 : `controler_creation` mappe une correction dont la version n'est pas rouverte sur
  `VAT_RETURN_NOT_REOPENABLE` ; cette story l'expose en `VAT_RETURN_NOT_CORRECTABLE` `not_reopened` (C-4a-2) — la
  route juge l'état sur la ligne verrouillée avant l'appel, le code du dépôt n'étant qu'une défense. Le `.keshbackup`
  emporte toutes les versions et tous les statuts.
- **D-2 — 84-2 (gel).** La lecture `filed_freeze_facts_in_tx` qui remplit `GelFacts.vat_returns_filed` et
  `GelFacts.vat_returns_counting` ne retient que `status = 'filed'` (84-2 AC-5), tous genres compris (C-2-8, dont
  découle l'AC-5) ; variantes `Gel::VatReturnFrozen` et `Gel::VatPeriodFiled` (C-2-1) ; codes `VAT_RETURN_FROZEN` et
  `VAT_PERIOD_FILED` sur tous les chemins ; cause montrée par `editPermission`. Si 84-2 retient d'autres statuts, T5
  corrige à son endroit unique.
- **D-3 — 84-3a (routes du dépôt).** Un module de routes `vat_returns` ; `POST /` (rôles, clés d'API, refus
  `VAT_RETURN_ALREADY_FILED` d'un `initial` sur une période qui a une version `filed`, `reopened` ou `superseded`) et
  **une seule fonction** qui construit un brouillon depuis le formulaire (paramétrable par `kind`, `revision`,
  `supersedes_id`) ; `GET /` (liste, filtre `year`), `GET /{id}`, `GET /{id}/lines`, `GET /{id}/xml` qui choisit
  `typeOfSubmission` par `kind` et **ne refuse aucun statut** ; `POST /{id}/file` (périmé, verrou de période proposé,
  audit `vat_return.filed`), qui appelle `mark_filed_in_tx` de 84-1 (remplacement compris) et que cette story étend
  du contrôle « remplacée toujours rouverte » et des `details` d'audit (AC-14) ;
  `DELETE /{id}` (brouillon seul). Écarts à reprendre par 84-3a : verrous dans l'ordre C-0-8 (sa C-3a-11 ne prend pas
  `vat_years`) ; `404 VAT_RETURN_NOT_FOUND` (C-0-10, au lieu de C-3a-15) ; `amount_due` `NULL` au dépôt (C-0-9, au lieu
  de C-3a-8) ; `ecart_des_chiffres` = la fonction de l'AC-11 ou sa délégation (C-4a-10).
- **D-4 — 84-5 (concordance).** Reprend l'ordre des verrous (AC-13, C-0-8) au dépôt d'une concordance et réemploie la
  fonction du delta (AC-11). Ce que la concordance fait d'une période `reopened` ou d'un brouillon rectificatif de
  l'année est **à 84-5 de le trancher** : la conception (§ 4, « Erreur trouvée à la clôture ») fait écrire les
  corrections à leur date « périodes rouvertes comme ci-dessus » puis déposer le seul delta — un refus de la
  concordance pendant une réouverture la contredirait. Cette story ne l'impose pas.
- **D-5 — 84-4b (écran).** Consomme AC-1, AC-8, AC-11, AC-16 tels quels ; les `notices` et les raisons de refus sont
  des listes fermées qu'il traduit par les clés serveur.
- **D-6 — Garde des réglages.** `year_has_filed_period` (accroche `vat_settings.rs:161`, réécrite par 84-1 ou 84-2)
  compte une période dont une version est `filed`, `reopened` ou `superseded`.
- **D-7 — Epic 83.** 83-1 (formulaire, déjà sur la branche) ; 83-5a (`kesh-vat`, déjà là) ; 83-5b est requise **par
  84-3a**, donc par cette story : le XML de l'instantané passe par ses fonctions pures (`vers_vat_return`, `Entete`,
  84-3a D-3 ; 84-1 « Dépendances ») ; la route XML du grand livre, elle, n'est pas appelée ici.

## Choix autonomes et questions produit

- **C-4a-1 — Corps `{ version, motif }`** (et non `reason`) : le mot `motif` est celui de toutes les levées de Kesh
  (`fiscal_years`, `books-lock/release`, `freeze/release`) ; la colonne reste `reopen_reason` (nom partagé).
  Alternative : `reason` ; écartée (incohérence de l'API). Réversible avant publication.
- **C-4a-2 — Code neuf `VAT_RETURN_NOT_CORRECTABLE`** (raison unique `not_reopened`), hors de la liste des noms
  partagés : `VAT_RETURN_NOT_REOPENABLE` dit autre chose (la version ne se rouvre pas). Le brouillon déjà présent
  réemploie `VAT_RETURN_DRAFT_EXISTS` de 84-1/84-3a (validation P1 : la fiche d'origine en faisait une raison
  `draft_exists` de ce code, ce qui doublait un code existant). Réversible avant publication.
- **C-4a-3 — Delta calculé à la lecture, non stocké** : aucune colonne prévue, instantanés immuables, aucune
  divergence possible. Alternative : colonne JSON ; écartée (migration P8 hors de 84-1, valeur dérivée).
- **C-4a-4 — Verrous** : remplacé par **C-0-8** du registre (société, puis `vat_years (company_id, year)`, puis les
  lignes `vat_returns`, puis les écritures), que l'AC-13 applique. La version d'origine prenait `vat_years` en premier.
- **C-4a-5 — Rectificatif réservé à `POST /{id}/corrections`** ; `POST /` refuse `kind = correction` (AC-9) : la
  correction naît toujours d'une version rouverte, avec `supersedes_id`.
- **C-4a-6 — Brouillon rectificatif supprimé : même `revision` au suivant** (AC-10) — les révisions déposées se
  suivent sans trou.
- **C-4a-7 — Pas d'action d'audit `vat_return.superseded`** : le remplacement s'écrit aux `details` de
  `vat_return.filed` du rectificatif (le fichier d'epic n'en déclare pas). Alternative : action neuve ; écartée pour
  rester dans les noms partagés.
- **C-4a-8 — Filtre `period` ajouté à `GET /`** pour l'historique, plutôt qu'une route `…/history` : additif, une seule
  liste.
- **C-4a-9 — Trois `notices` à la réouverture** (verrou de période, exercice clos, prescription probable) : signaler,
  jamais bloquer (principe 5 ; § 7.2 « le plus strict l'emporte »).
- **C-4a-10 — Une seule fonction de delta, dans `kesh-core`** (module de 84-1, sur deux `InstantaneDecompte`) : 84-3a
  (`ecart_des_chiffres`, AC-10 de 84-3a, prévue dans `services/depots_tva.rs`), 84-4a et 84-5 la partagent. Motif : DRY,
  fonction pure, et 84-5 lit les mêmes instantanés. Alternative : la garder dans le service de 84-3a ; écartée (une
  fonction pure du domaine dans `kesh-api`, et deux formes de delta). Réversible jusqu'au développement de 84-3a.
- **C-4a-11 — Classement au registre des routes : `SansEcritureAuJournal`** pour les deux routes neuves, enveloppées
  quand même (AC-13), comme `fiscal_years::reopen_fiscal_year` et `accounts::unfreeze_account` : `Rejouee` est réservé
  aux routes qui écrivent au journal comptable.
- **Q-4a-1 — Annuler une réouverture sans déposer.** La conception ne prévoit aucun geste qui regèle une période
  rouverte sans nouveau dépôt ; un Administrateur qui rouvre par erreur laisse la période dégelée jusqu'au dépôt d'un
  rectificatif. Proposition : un geste « annuler la réouverture » (Administrateur, motif), permis seulement si
  l'instantané recalculé égale celui de la version rouverte et qu'aucun brouillon rectificatif n'existe. **Suivi : hors
  de cette story**, à tracer en issue par l'orchestrateur (« on trace toujours ») ; le manuel dit la limite.
- **Q-4a-2 — Corrections après la concordance annuelle.** Kesh refuse la réouverture d'une période dont l'année porte
  une concordance déposée : une concordance déposée gèle toute l'année (84-2 C-2-8, tous genres), si bien que la
  réouverture d'une période ne dégèlerait rien, et l'AFC dit qu'« il n'est pas possible d'apporter de corrections à la
  concordance annuelle ». Or l'art. 72 al. 2 LTVA et la conception (§ 4, « Erreur plus ancienne : décompte rectificatif
  de la période, jusqu'à prescription ») admettent la correction d'une erreur plus ancienne, et l'AFC accepte des
  rectificatifs « rétroactivement jusqu'à 5 ans » (`droit-tva.md` § 7.3) ; après la concordance, Kesh ne la sert pas :
  elle passe par l'AFC hors de Kesh. **Suivi : refus**, limite écrite au manuel et aux notes de version ; **question au
  mainteneur** (servir un rectificatif après la concordance supposerait que la concordance ne gèle plus la période
  rouverte, décision de 84-2/84-5).
- **Q-4a-3 — Prescription.** Signalée (`PRESCRIPTION_LIKELY`, 5 ans dès la fin de l'année civile), jamais refusée :
  une interruption que Kesh ne connaît pas peut la prolonger (art. 42 LTVA). **Suivi : avertissement seul.**

## Notes de version (à assembler à la release)

- **Ajouté** — Le **décompte rectificatif** d'une période déposée : l'Administrateur rouvre la dernière version
  déposée, avec un motif inscrit au journal d'audit (`POST /api/v1/vat-returns/{id}/reopen`) ; la période et les
  écritures que cette version comptait sont dégelées, et elles seules ; un brouillon rectificatif de la période entière
  se prépare (`POST /api/v1/vat-returns/{id}/corrections`), son XML est en `typeOfSubmission = 2` ; à son dépôt, il
  remplace la version précédente, qui reste lisible avec son XML et ses pièces, et la période est de nouveau gelée.
  L'historique des versions d'une période se lit par `GET /api/v1/vat-returns?year=…&period=…`, et l'écart chiffre par
  chiffre entre deux versions est rendu au détail d'un rectificatif (`delta`), sans écriture comptable.
- ⚠️ **Limites** — une période dont l'année porte une concordance annuelle déposée ne se rouvre plus (`409
  VAT_RETURN_NOT_REOPENABLE`) ; une réouverture ne s'annule pas sans déposer de rectificatif (Q-4a-1) ; la prescription
  est signalée, non contrôlée ; la comptabilisation du delta suit avec « Comptabiliser et payer ».
- **Contrat de l'API** — ajouts seulement (deux routes, un filtre, des champs à la liste, un champ `delta`, codes
  `VAT_RETURN_NOT_REOPENABLE` et `VAT_RETURN_NOT_CORRECTABLE`).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-07 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 12 MEDIUM, 8 LOW**, tous de la
  fiche d'origine (aucun recyclage : première passe). Remédiés dans la fiche : ordre des verrous aligné sur C-0-8
  (société, `vat_years`, `vat_returns`, écritures ; AC-13, C-4a-4 remplacé) ; `404 VAT_RETURN_NOT_FOUND` (C-0-10 ;
  AC-1, AC-8, AC-16, AC-18) ; brouillon déjà présent → `VAT_RETURN_DRAFT_EXISTS` de 84-1/84-3a, `VAT_RETURN_NOT_CORRECTABLE`
  réduit à `not_reopened` (AC-8, AC-17, AC-21, C-4a-2) ; noms des gels de 84-2 (`Gel::VatReturnFrozen`,
  `Gel::VatPeriodFiled`, `filed_freeze_facts_in_tx` ; AC-7, T5, Dev Notes) ; Dépendances recalées sur les fiches
  écrites (D-1 : fonctions de 84-1 réemployées, unicité `current_slot` et non `revision` ; D-2 ; D-3 : écarts de 84-3a ;
  D-4 : 84-5 tranche les périodes rouvertes, conception § 4 ; D-7 : 83-5b requise par 84-3a) ; T3 « réemployer, ne pas
  refaire » ; une seule fonction de delta dans `kesh-core` sur `InstantaneDecompte` (AC-11, C-4a-10) ; registre des
  routes `SansEcritureAuJournal` et non `Rejouee` (AC-13, AC-20, C-4a-11) ; ordre des contrôles et refus de la création
  de 84-3a au rectificatif, verrou optimiste de la version rouverte par la route, `amount_due` `NULL` (AC-8) ; forme de
  la liste filtrée par période (AC-16) ; priorité des raisons de refus (AC-3) ; motif de l'AC-5 corrigé (84-2 C-2-8)
  et Q-4a-2 posée en question au mainteneur (art. 72 al. 2 LTVA, conception § 4). LOW remédiés : `amountDue` retiré
  de l'audit du dépôt et précisé (C-0-9) ; `totals` complétés ; diff des XML « à en-tête égal » ; AC-17 (1)
  déterministe ; pièces de 84-6a sur une version remplacée ; `403` en tête de l'ordre ; lignes `xml.rs:85` et
  `audit_labels.rs:76`. LOW non remédié : prescription absolue (10 ans) non distinguée de la relative (signalée au
  rapport). Statut : `drafted` (des MEDIUM ont été rendus : passe suivante requise).
