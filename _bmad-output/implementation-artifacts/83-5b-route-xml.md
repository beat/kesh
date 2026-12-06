# Story 83-5b — La route `…/xml` : le décompte de TVA au format eCH-0217 2.0.0

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 40f1fe303 ; 83-1a,
83-1b, 83-2a, 83-2b, 83-4a en fiches non validées, non développées ; 83-5a done). Lignes citées : ce commit. Les
types et fonctions des fiches sœurs sont cités par leur nom de fiche ; ce que cette story en attend est à la section
« Dépendances », et se recontrôle à l'étape 0 du développement. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui tient ses livres dans Kesh**,
je veux **télécharger, pour une période, le fichier XML de mon décompte que le portail de l'AFC importe
(eCH-0217 2.0.0), rempli depuis le formulaire que Kesh tire du grand livre**,
afin de **déposer le décompte sans ressaisir les chiffres, en sachant avant le dépôt ce que l'AFC refuserait et ce
que son portail signalera à tort**.

- Epic **83** (« Le décompte tiré du grand livre, et son XML », TVA-3 de la conception), seconde moitié de la story
  **3.5** de la conception (découpage C-0-1 : 83-5a la crate pure, done ; 83-5b la route). Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`.
- **Crates et modules touchés** (règle de splitting préventif, au plus cinq) : `kesh-api` (service, route, erreurs,
  tests), `kesh-i18n` (catalogues des quatre locales), `frontend/src/lib/features/vat-form/` (un bouton et ce qu'il
  affiche), `docs/` (`api-external.md`, `manual/fr/user-manual.tex`). **Quatre modules** (cinq si l'on compte les
  deux documents à part) : sous le seuil ou au seuil, sans découpage. `kesh-vat`, `kesh-core` et `kesh-db` ne sont
  **pas** modifiées (C-5b-1).
- **Aucune issue rattachée** (C-0-2) : les commits portent `refs` des seules issues qu'ils touchent, s'il y en a.
- **Aucune migration.** **Contrat de l'API** : une route neuve, en lecture (aucun changement d'une route existante).
- **Écran** : dans cette story, mais **réduit à son minimum** (un bouton *XML*, une case « rectificatif », l'affichage
  du compte rendu) dans l'écran du décompte de 83-2b, à la place réservée par son AC-10 (C-5b-2). Le chapitre du
  manuel est achevé par 83-6 ; cette story y écrit la sous-section du fichier XML.

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt), § 4, § 5, § 9.2, § 12 (TVA-3, ligne 3.5) ; fiche 83-5a.

1. **Le XML se remplit depuis le formulaire calculé** (§ 3.1, § 5) : aucun recalcul d'un chiffre hors du calcul de
   83-1a (`calculer_formulaire`), lu par le service non tracé de 83-1b (`formulaire_tva_et_entree`).
2. **`generalInformation`** (§ 5) : période, `typeOfSubmission` 1, 2 ou 3, `formOfReporting`, `businessReferenceId`,
   `sendingApplication`, `generationTime` ; `effectiveReportingMethod` seule dans cet epic (TDFN : Epic 86).
3. **Les types de dépôt** (§ 4) : 1 premier dépôt ; 2 décompte rectificatif de la période **entière**, qui remplace
   le précédent ; 3 concordance annuelle, **delta** de la dernière version déposée de chaque période contre le grand
   livre de l'année — elle exige les dépôts figés (Epic 84, TVA-4).
4. **L'arrondi** (§ 5) : deux décimales sans arrondi intermédiaire ; arrondi aux 5 centimes de 500/510 seulement,
   **facultatif** (`round_payable_to_5ct`, « confirmé au dépôt »).
5. **Les remarques du portail** (§ 5) : une seule ligne 383 (agrégée, avertissement si des taux différents sont
   réunis) ; le **faux avertissement d'écart sur 500/510**, que « l'écran de dépôt et le manuel disent » ; l'import
   des types 2 et 3 n'est confirmé par aucune page de l'AFC (le PDF de Kesh sert alors de modèle à une saisie
   manuelle).
6. **Validation XSD** (§ 5, décision du mainteneur du 2026-12-06) : licence des XSD ouverte — un **test de forme**
   tourne en CI, la **validation XSD** (tests `#[ignore]`, `KESH_ECH0217_DIR`) au gate local, consignée au journal,
   avec une sonde négative. Aucun XSD ni exemple officiel dans le dépôt.
7. **Contrat** (§ 9.2) : `GET /api/v1/vat-periods/:year/:period/xml` ; `docs/api-external.md` suit.

## Décisions de la fiche (C-5b-k : registre tenu par l'orchestrateur, recopié ici)

- **C-5b-1 — Ni `kesh-vat`, ni `kesh-core`, ni `kesh-db` ne changent.** La conversion du formulaire en
  `kesh_vat::VatReturn` est une fonction pure de `kesh-api` (`services/vat_xml.rs`, testée sans base). Motif : la
  crate est done et revue ; `kesh-core` porte le calcul (83-1a), pas la mise en forme d'un fichier ; une sixième
  crate franchirait le seuil de splitting. Réversible : la fonction se déplace sans changer son contrat.
- **C-5b-2 — L'écran est dans la story, réduit au minimum** : bouton *XML*, case *Décompte rectificatif* (type 2),
  compte rendu (avertissements, remarques, refus) sous les boutons d'export. Pas de sélecteur d'arrondi à l'écran (le
  réglage de l'année gouverne ; l'API admet un paramètre). Alternative : renvoyer l'écran à 83-6 ; écartée — l'epic
  n'ajoute plus de story et 83-6 est une story de manuel et de solde ; un fichier XML sans bouton n'atteint pas
  l'utilisateur. Réversible.
- **C-5b-3 — Q-1-6 tranchée : 500/510 du XML calculé par la crate** (`payable_tax: None`), jamais le 500 du grand
  livre. Motif : le XML ne porte que bases et taux ; l'AFC recalcule l'impôt (base × taux) et TVA-0006 refuse un 500
  qui s'en écarte de plus que l'arrondi — passer le 500 du grand livre ferait refuser tout décompte dont une ligne de
  TVA s'écarte d'un centime de base × taux. Kesh **compare** les deux et, s'ils diffèrent, rend l'avertissement non
  bloquant `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` (`ledger`, `xml`, `difference`), que l'écran affiche et le manuel
  explique (l'écart se lit à la concordance, 83-3). Les deux montants sont comparés **au même arrondi** (AC-8), par
  la conversion publique de 83-1a (son AC-10), sans seconde écriture.
  Alternative : refuser au-delà d'un seuil ; écartée (aucune source pour un seuil ; l'écart est réel et se corrige
  par écriture). Question Q-5b-1.
- **C-5b-4 — Types servis : 1 et 2 ; le type 3 refusé jusqu'à l'Epic 84.** Le type 2 est un décompte **entier** de
  la période (conception § 4) : son contenu est celui du type 1, seul `typeOfSubmission` change ; Kesh ne sait pas
  encore si un premier dépôt a eu lieu (TVA-0004 renvoyé, 83-5a) et ne le contrôle pas. Le type 3 est un **delta**
  contre les versions déposées, que Kesh ne conserve pas avant l'Epic 84 : `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`
  (`reason: needs_filed_returns`). Alternative : servir le type 3 comme le grand livre de l'année entière ; écartée
  (ce ne serait pas un delta : le portail le compterait deux fois). Question Q-5b-2.
- **C-5b-5 — Période du fichier : les bornes assujetties** (`period.from`/`period.till` de 83-1a, son AC-14 : noms
  exacts, `Option<NaiveDate>`). Elles sont toujours renseignées pour un formulaire servi (83-1b refuse
  `not_registered` avant, précondition de `calculer_formulaire`) ; un `None` est un invariant rompu → `AppError::Internal`
  (500, journalisé), jamais un repli silencieux sur les bornes calendaires. Une inscription commencée le 15 avril donne
  `reportingPeriodFrom` 15.04 : TVA-0003 avertit,
  ce qui est voulu (l'AFC admet la dérogation, 83-5a AC-6). Alternative : bornes calendaires ; écartée (le fichier
  déclarerait des jours non assujettis). Question Q-5b-3.
- **C-5b-6 — Période provisoire : servie, avec l'avertissement `VAT_XML_PERIOD_PROVISIONAL`** et le suffixe
  `-provisoire` du nom de fichier (clé de 83-2a). Alternative : refus ; écartée pour l'essai et la démonstration,
  question Q-5b-4.
- **C-5b-7 — UID : `vat_registrations.vat_number` de l'inscription suisse qui couvre le dernier jour assujetti de la
  période** (`period.till`), choisi par les fonctions **partagées** de 83-2a (C-2-7, C-2-19) :
  `inscriptions_suisses(acces, lecture)` puis `numero_tva_a_la_date(&inscriptions, period.till)`
  (`services/formulaire_tva.rs`) — aucune seconde lecture ni second prédicat de couverture ; un `None` (aucune
  inscription ne couvre `till`, que 83-1a définit comme un jour couvert) est un invariant rompu → `AppError::Internal`.
  `organisationName` : `companies.name`. `companies.ide_number` n'est pas lu (Q-5b-5).
- **C-5b-8 — `sendingApplication`** : `manufacturer` et `product` = `Kesh` (constantes nommées), `productVersion` =
  `env!("CARGO_PKG_VERSION")` de `kesh-api` (même source que `/health`, `main.rs:153`). Un test garde la longueur
  (≤ 10, XSD).
- **C-5b-9 — `businessReferenceId` déterministe** : `kesh-<from>_<till>-<type>` (bornes de C-5b-5, `AAAA-MM-JJ`,
  type 1 ou 2), 28 caractères ; deux téléchargements de la même demande portent la même référence. L'Epic 84 pourra
  y mettre l'identifiant du dépôt. Réversible.
- **C-5b-10 — Chiffres facultatifs nuls omis** : 205, 220, 221, 225, 230, 235, 280, 400, 405, 410, 415, 420, 900,
  910 s'écrivent si non nuls (D13 de 83-5a : `Some(0)` s'écrirait `0.00`). 200 s'écrit toujours (obligatoire).
  Alternative : tout écrire ; écartée (le formulaire papier laisse les cases vides). Réversible.
- **C-5b-11 — Texte du chiffre 280** : les **libellés** (`vat_codes.label`) distincts des codes des lignes qui
  contribuent au 280, triés, joints par `; `, réduits à 50 caractères (coupe sur une frontière de caractère, `…`
  final) ; aucune description d'écriture (elles peuvent nommer des clients). Vide si 280 = 0 (élément omis, C-5b-10).
  Le libellé se lit dans l'entrée que rend `formulaire_tva_et_entree` (83-1b) : `EntreeFormulaire.codes[vatCodeId]
  .label` (`CodeDuFormulaire`, 83-1a C-1a-11) — le formulaire ne porte que le code court (`vatCode`). Les caractères
  que XML 1.0 n'admet pas (contrôle de la crate, règle `xml_char`, `checks.rs:276`) sont retirés du texte composé, pour qu'un libellé
  saisi ne fasse pas refuser le fichier.
- **C-5b-12 — Lignes 3xx de même taux cumulées** avant l'appel à la crate (la norme veut une ligne par taux, § 3.2 ;
  le formulaire de 83-1a groupe par (chiffre, taux)) ; les acquisitions passent **non agrégées** :
  `generate` les agrège elle-même (83-5a D8) et rend `PORTAL_383_MIXED_RATES`.
- **C-5b-13 — Le compte rendu d'un téléchargement réussi voyage dans un en-tête** `Kesh-Vat-Xml-Report` (JSON
  encodé en pourcent, UTF-8) : le corps reste le fichier, nu. Alternative : corps JSON portant le XML en chaîne ;
  écartée (le fichier ne se télécharge plus tel quel par une clé d'API, et le corps n'est plus le document).
  Réversible.
- **C-5b-14 — Messages traduits côté serveur** (`kesh-i18n`, langue de l'installation, `errors::t_args`), une clé
  par code de constatation de la crate et de Kesh ; l'écran affiche le message rendu, sans seconde table de
  traduction. Le repli français de la crate (`Finding::message`) ne sert qu'à défaut de clé.
- **C-5b-15 — Trace : `report.exported`**, `details_json` `{ "report_type": "vat-form", "format": "xml", "year",
  "period", "period_start", "period_end", "submission_type", "rounding", "payable_tax" }` (snake_case, mêmes clés
  que l'export de 83-2a plus trois, **au même sens** : `period_start`/`period_end` sont les bornes **calendaires**,
  `calendarFrom`/`calendarTill`, comme 83-1b AC-7 et 83-2a AC-3 — non les bornes du fichier), écrite **après** une
  génération réussie ; aucun refus tracé. Pas d'action
  d'audit neuve (ni libellé, ni compteur de `securite.tex`). `FormatExport` n'est **pas** étendu (C-5b-16).
- **C-5b-16 — `FormatExport` reste `Pdf | Csv`** : un variant `Xml` imposerait un bras à huit `match` d'export de
  rapports qui ne savent pas écrire de XML. La trace passe par une fonction d'audit dédiée, dans le module des
  traces de rapport (`services/rapports.rs`, à côté de `emit_report_audit`, `:1347`), appelée par le service XML
  après le rendu — même règle que `Rapport::exporter` (`:573`) : la trace suit un rendu réussi.
- **C-5b-17 — Exigences** : celles de l'export du formulaire (`EXIGENCES_FORMULAIRE_TVA.export`, 83-1b et 83-2a :
  tous rôles, clés d'API admises, jamais servi au MCP). Générer un fichier ne dépose rien ni ne change aucun état ;
  le dépôt (Epic 84) aura ses propres exigences. Question Q-5b-6.
- **C-5b-18** *(validation P1)* — **Nom du fichier aux bornes du fichier** (assujetties, C-5b-5), alors que le PDF et
  le CSV de 83-2a prennent les bornes calendaires (C-2-5) : le nom dit la période que le fichier déclare. Pour une
  période entièrement couverte, les deux coïncident. Alternative : bornes calendaires comme 83-2a ; écartée (un fichier
  `…2025-04-01_2025-06-30.xml` qui déclare du 15.04 au 30.06 tromperait au dépôt). Réversible.
- **C-5b-19** *(validation P1)* — **Clé de message par (code, règle)** : la crate rend sous un même code des
  constatations aux paramètres différents (`FORM` : règles `length`, `xml_char`, `period_order`, `amount_bound`,
  `max_lines` ; `TVA-0003` : `month_bounds`, `duration` ; `ACTIVITY_ID` : sans règle, `unknown_technical_id`,
  `technical_rate` ; relevé `grep -n '"rule"' crates/kesh-vat/src/checks.rs crates/kesh-vat/src/lib.rs`, dix sites
  à la tête). La clé est `vat-xml-finding-<code>` sans paramètre
  `rule`, `vat-xml-finding-<code>-<rule>` sinon (kebab), et une clé de repli `vat-xml-finding-<code>` existe pour
  chaque code (règle inconnue → repli, puis `Finding::message`). Alternative : une clé par code avec `select` Fluent
  sur `$rule` ; écartée (la garde des variables ne se vérifie plus clé par clé). Réversible.
- **C-5b-20** *(validation P1)* — **En-tête borné à 4 096 octets** : un mandataire inverse refuse couramment une
  réponse dont les en-têtes dépassent 4 ou 8 Kio (réponse 502). La valeur encodée de `Kesh-Vat-Xml-Report` dans le
  pire cas (tous les avertissements possibles réunis, locale la plus longue) est mesurée par un test et bornée à
  4 096 octets ; au-delà, les `message` des avertissements (non des remarques) sont omis de l'en-tête et l'écran
  affiche le code avec un message générique — le fichier n'est jamais refusé pour la taille de son compte rendu.
  Alternative : corps JSON portant le XML ; écartée par C-5b-13. Réversible.

## Critères d'acceptation

### La route

**AC-1 — `GET /api/v1/vat-periods/{year}/{period}/xml`.** Montée à côté des routes de 83-1b et 83-2a
(`routes/vat_periods.rs`, routes authentifiées de `lib.rs`, au voisinage de `/api/v1/vat-settings`, `lib.rs:1366`) ;
société de `current_user.company_id` (aucun identifiant de société dans la requête). Paramètres de requête
(camelCase), tous facultatifs :
- `submissionType` : `1` (défaut) ou `2` ; `3` → `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, `details:
  { submissionType: 3, reason: "needs_filed_returns" }` (C-5b-4) ; toute autre valeur → `400 VALIDATION_ERROR` qui
  nomme `submissionType` ;
- `rounding` : `cent` ou `fiveCents` ; absent → réglage de l'année (`round_payable_to_5ct` : `fiveCents` si vrai,
  sinon `cent`) ; autre valeur → `400 VALIDATION_ERROR` qui nomme `rounding`.

**Ordre des contrôles** : forme des paramètres (`400`) ; type 3 (`409`) ; puis **exactement** les refus de
`…/form` (83-1b AC-2 : `400` sur `year`, `409 VAT_FORM_UNAVAILABLE` et sa `reason`, `404 VAT_PERIOD_NOT_FOUND`),
obtenus en appelant le service **non tracé** `formulaire_tva_et_entree` de 83-1b — aucun contrôle recopié ; avertissement
bloquant du formulaire (AC-3) ; refus de la conversion et de la crate (AC-5) ; succès (AC-4). Aucun refus n'écrit de
trace. Tests e2e : chaque refus ; `submissionType=3` sur une année non réglée → `409
VAT_XML_SUBMISSION_TYPE_NOT_SERVED` (le paramètre passe d'abord, comme le format de 83-2a) ; `submissionType=x` →
`400`.

**AC-2 — Le service, autour d'un seul calcul.** `kesh-api/src/services/vat_xml.rs` (neuf) :
`xml_tva(acces, lecture, trace, demande) -> Result<XmlTva, AppError>`. Il **exige** `EXIGENCES_FORMULAIRE_TVA.export`
(C-5b-17), appelle **`formulaire_tva_et_entree`** (83-1b : il rend l'entrée, dont les libellés des codes du texte du
280, C-5b-11, et le formulaire ; `formulaire_tva`, qui jette l'entrée, ne suffit pas) et lit, dans la couche de
services (jamais dans le handler, règle de la 32-3) : la société (`companies::find_by_id`,
`kesh-db/src/repositories/companies.rs:110`), les inscriptions suisses par `inscriptions_suisses` de 83-2a (C-5b-7),
et l'instant de l'horloge (`lecture.horloge().maintenant()`, `services/poignees.rs:67` ;
`kesh-core/src/horloge.rs:35`). **Le réglage de l'année n'est pas relu** : la forme (`consideration`) et l'arrondi
de l'année (`roundPayableTo5ct`) sont ceux que porte le `FormulaireTva` rendu (83-1a AC-14), c'est-à-dire ceux sous
lesquels il a été calculé — une seconde lecture, sur une autre connexion, pourrait les contredire. **Aucun
chiffre n'est recalculé** : tout montant du XML est un champ de `FormulaireTva` (AC-6). `XmlTva` porte le fichier,
son nom, et le compte rendu (AC-4). Le handler n'assemble que la réponse.

### Ce qui bloque, ce qui avertit

**AC-3 — Refus d'un formulaire non déposable.** Si `FormulaireTva.warnings` porte **au moins un** avertissement
`blocking: true` (83-1a AC-9 : `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`, `VAT_TAX_ON_UNTAXED_CODE`,
`VAT_FORM_LINE_OUTSIDE_REGISTRATION`) : **`409 VAT_XML_FORM_NOT_FILEABLE`**, `details: { warnings: [{ code, title,
lineId, count }] }` — une entrée par code, avec son titre traduit (`cle_du_titre_d_avertissement` et les titres de
83-2a, réemployés : aucune seconde table), le premier `lineId` **renseigné** (ordre des `lines`) ou `null` si aucun
avertissement de ce code n'en porte (`lineId` est facultatif : `VAT_FORM_BOX_UNRESOLVED` sans `lineId` quand le solde
déborde, 83-1a C-1a-7) et le nombre d'avertissements de ce code —, message traduit qui renvoie au détail de l'écran
du décompte. Les avertissements **non bloquants** (dont ceux de 83-4a, `VAT_FORM_CORRECTION_NEGATIVE` et
`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`, Q-4-2) ne bloquent pas : ils sont comptés au compte rendu (AC-4,
`formWarnings`). Le test lit le drapeau `blocking`, jamais une liste de codes recopiée (une liste close qui s'allonge
reste couverte). Tests : e2e, une ligne `tax` hors des jours inscrits → `409` qui la nomme ; une écriture d'un code
`DE` à côté d'écritures `CH` → `200`, sans avertissement (la lecture de 83-1b filtre `CH` ; l'avertissement
`VAT_FORM_FOREIGN_LINE_IGNORED` ne naît que d'un appelant fautif de la fonction pure) ; unitaire, un avertissement bloquant sans `lineId` → entrée à `lineId: null`.

**AC-4 — Succès : le fichier et son compte rendu.** `200`, corps = `Declaration::xml` (octets UTF-8 sans BOM, tels
que la crate les écrit) ; `Content-Type: application/xml; charset=utf-8` ; `Content-Disposition` par
`crate::util::build_content_disposition` (`util.rs:120`) ; nom par la fonction à deux dates de 83-2a (AC-2 de 83-2a :
`kesh-<slug>-<société>-<from>_<till>[-provisoire].<ext>`), extension `xml`, bornes de C-5b-5 (choix C-5b-18 : le
PDF et le CSV prennent les bornes calendaires), et pour le type 2 le
suffixe `-rectificatif` (clé neuve `vat-xml-filename-corrective`, traduite ; ordre : `…[-provisoire][-rectificatif]
.xml`). En-tête **`Kesh-Vat-Xml-Report`** (C-5b-13) : JSON encodé en pourcent (RFC 3986, UTF-8), objet
`{ submissionType, rounding, payableTax, ledgerPayable, warnings: [{ code, message, params }], notices: [{ code,
message, params }], formWarnings: { <code>: <nombre> } }` — `payableTax` celui du XML (`Declaration::payable_tax`),
`ledgerPayable` celui du formulaire au même arrondi (AC-8), montants en chaînes à deux décimales ; `params` en objet
(`Finding::params`, paires nommées) ; `message` traduit (AC-9). `notices` porte **toujours**
`PORTAL_500_510_FALSE_DIFFERENCE` (83-5a D9). `warnings` réunit, dans cet ordre, ceux de la crate
(`Declaration::warnings` : `TVA-0003`, `PORTAL_383_MIXED_RATES`) et ceux de Kesh (`VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`,
`VAT_XML_PERIOD_PROVISIONAL`). Test unitaire : codage et décodage de l'en-tête aller-retour, caractères non ASCII
compris ; aucun octet hors de l'ASCII visible dans la valeur. L'en-tête reste borné : `formWarnings` est un
décompte par code, jamais la liste des lignes ; et sa valeur encodée tient en **4 096 octets** (C-5b-20) — test
unitaire du pire cas (tous les avertissements de la crate et de Kesh réunis, deux lignes TVA-0003, la remarque,
`formWarnings` à tous les codes de `CodeAvertissementFormulaire::ALL`, messages de la locale la plus longue des
quatre), longueur assertée, et test du repli (messages omis au-delà de la borne).

**AC-5 — Refus de la conversion et de la crate : tous réunis.** La conversion (AC-6) ne s'arrête pas à la première
erreur ; ses refus et ceux de `kesh_vat::generate` (`crates/kesh-vat/src/lib.rs:165`, qui les réunit déjà) forment
**une** réponse **`422 VAT_XML_REJECTED`**, `details: { errors: [{ code, message, params }], warnings: [...] }`. Si la
conversion refuse, `generate` n'est pas appelée (elle n'aurait pas d'entrée), mais **toutes** les erreurs de
conversion sont rendues. Codes de Kesh (préfixe `KESH_`, pour ne jamais se confondre avec un code de la crate) :
`KESH_AMOUNT_NOT_IN_CENTS` (`element`, `value` : un chiffre du formulaire porte des fractions de centime, que le
XML ne peut pas écrire — **cas atteignable** : une écriture manuelle admet quatre décimales
(`kesh-core/src/accounting/balance.rs:406`, `valid_four_decimal_places`) et la base déclarée aussi
(`routes/journal_entries.rs:895`, refus au-delà de quatre) ; #687 ne vaut que pour les lignes de facture fournisseur.
Le chiffre n'est **jamais arrondi** : arrondir les bases 3xx séparément du 200 et du 289 ferait rougir TVA-0005
(`checks.rs:363`, comparaison au centime de 200 − 289 et de Σ bases) ou déclarerait un montant que le grand livre ne
porte pas. Le refus est jugé sur les **chiffres agrégés** (deux lignes à 0,005 font un chiffre au centime, admis) ; son
message renvoie au détail des lignes de l'écran du décompte, où se lisent les montants à quatre décimales ; Q-1-6 de
83-1a), `KESH_RATE_NOT_IN_HUNDREDTHS` (`rate`), `KESH_UID_FORMAT` (`value`). Codes de la crate : tous ceux de
`FindingCode` (`crates/kesh-vat/src/checks.rs:159`). Tests e2e : (1) une inscription dont le numéro a un chiffre de
contrôle faux (posé par SQL direct, l'API le refusant — `CheNumber`, `kesh-core/src/types/che_number.rs:1` ; patron
C-3a-3) **et** une ligne d'**acquisition** d'une catégorie de test à un taux non publié (le chiffre 38x d'une
acquisition ne dépend pas de la catégorie, `vat_chiffres.rs:159` ; une **vente** d'une catégorie hors table ne se
résout pas, `VAT_FORM_BOX_UNRESOLVED` bloquant, et rendrait le `409` de l'AC-3, non ce refus) rendent **les deux**
refus (`UID_CHECK_DIGIT`, `TVA-0007`) dans la même réponse, messages traduits ; aucune trace ; (2) une vente saisie par
l'API avec une base déclarée `100.0050` (ligne `tax` sans ligne `base`) → `422` dont les refus
`KESH_AMOUNT_NOT_IN_CENTS` nomment `totalConsideration` (200) et la base du taux, tous rendus, sans appel de la crate.

### Le remplissage

**AC-6 — Du formulaire à `VatReturn`, sans recalcul.** Fonction pure `vers_vat_return(&FormulaireTva, &Entete) ->
Result<VatReturn, Vec<ConstatKesh>>` (noms au choix du développement, au Dev Agent Record), `Entete` portant UID,
nom, instant, type, forme, application, référence, texte du 280. Correspondance :

| XML (`kesh-vat`) | Source |
|---|---|
| `uid` | C-5b-7, `Uid::parse` (`uid.rs:22`) ; échec → `KESH_UID_FORMAT` |
| `organisation_name` | `companies.name` (`entities/company.rs:139`) |
| `generation_time` | horloge injectable, `Timestamp::from_unix_seconds` (`date.rs:104`) ; jamais `Utc::now()` (garde `date_du_jour_garde.rs`) |
| `reporting_period_from/till` | C-5b-5 |
| `type_of_submission` | paramètre (AC-1) |
| `form_of_reporting` | `FormulaireTva.consideration` (83-1a AC-14, type `VatConsideration` de `kesh-core/src/accounting/vat_settings.rs:166` ; jamais une seconde lecture de `vat_years.consideration`, chaîne en base, `entities/vat_settings.rs:69`) : `agreed` → `Agreed` ; `received` → `Received`, `match` exhaustif (inatteignable aujourd'hui : 83-1b refuse le mode reçu, Epic 87) |
| `business_reference_id`, `sending_application` | C-5b-9, C-5b-8 |
| `total_consideration` (200) et 220, 221, 225, 230, 235 | `figures` (C-5b-10) |
| `various_deduction` (280) | `figures` 280 et le texte de C-5b-11 |
| `gross_or_net` | `Net` (les bases de Kesh sont hors taxe ; méthode effective seule) |
| `opted` (205) | `figures` 205 |
| `supplies_per_tax_rate` | `suppliesPerRate` : `(rate, base)`, cumulées par taux (C-5b-12), taux décroissant |
| `acquisition_tax` | `acquisitions` : `(rate, base)`, **non agrégées** (C-5b-12) |
| 400, 405, 410, 415, 420 | `figures` (sens de 83-1a AC-8 et 83-4a, C-4-6 ; un chiffre négatif passe tel quel, Q-4-3) |
| `payable_tax` | `None` (C-5b-3) |
| `other_flows` (900, 910) | `figures` |

Conversion des montants : `Decimal` → `Amount` **exacte** (centimes ; un reste sous le centime → `KESH_AMOUNT_NOT_IN_
CENTS`) ; taux `Decimal` → `TaxRate::from_hundredths` (`amount.rs:100`) exacte (`KESH_RATE_NOT_IN_HUNDREDTHS`
sinon). `corrections` et `nonDeductible` de 83-4a ne sont **pas** lus (absents d'eCH-0217). Tests unitaires (sans
base) : chaque ligne du tableau ; zéros omis et 200 à zéro écrit ; deux lignes 3xx de même taux cumulées ;
acquisitions passées une à une ; millièmes refusés, et deux millièmes rendent deux refus ; taux à trois décimales
refusé ; 280 : libellés distincts, tri, coupe à 50 caractères sur un caractère multioctet, `…` ; `productVersion`
(`env!("CARGO_PKG_VERSION")`) ≤ 10 caractères ; `businessReferenceId` ≤ 50. **Invariant** : pour un formulaire sans
avertissement bloquant dont la conversion réussit, `TurnoverComputation::taxable_turnover_cents` (`model.rs:141`)
égale la somme des bases `supplies_per_tax_rate` (TVA-0005 ne refuse donc jamais un formulaire juste : les chiffres
convertis sont **exactement** ceux du formulaire, sans arrondi, et 83-1a garantit 299 = Σ bases 3xx en exact) —
test de propriété sur les formulaires du **générateur de 83-1a** (`kesh_core::accounting::vat_form_generateur`, sous
la feature `test-support`, activée dans les `[dev-dependencies]` de `kesh-api` : `kesh-core = { path =
"../kesh-core", features = ["test-support"] }`, patron `crates/kesh-api/Cargo.toml:157`), au moins 2000 jeux,
graine et jeu fautif imprimés à l'échec ; les jeux que la conversion refuse (`KESH_AMOUNT_NOT_IN_CENTS`) sont comptés
et le test asserte qu'il en reste au moins la moitié de convertis (sans quoi la propriété passerait à vide).

**AC-7 — Options de la crate.** `Options { rounding, business_checks: true }` (`lib.rs:106`) — `business_checks`
n'est **jamais** faux dans le code de production (garde : `grep -n "business_checks: false" crates/kesh-api/src`
vide, au Dev Agent Record). `rounding` : AC-1 (`Rounding::Cent` ou `FiveCentsInFavour`, `tax.rs:78`).

**AC-8 — 500 du XML contre 500 du grand livre (Q-1-6, C-5b-3).** `ledgerPayable` = `kesh_vat::tax::round`
(`tax.rs:92`) de l'impôt exact du formulaire (`totals.payable`, quatre décimales) **avec l'arrondi de la demande** (il
peut différer de `totals.payableRounded`, calculé à l'arrondi de l'année, si `rounding` est passé). La conversion
`Decimal` → `ExactAmount` → `round` → `Decimal` est **celle de 83-1a** (son AC-10 : `mantisse × 10^(12 − échelle)`,
bras `Overflow`), appelée comme fonction publique de `vat_form.rs` (nom au choix de 83-1a, par exemple
`arrondir_solde(Decimal, Rounding) -> Result<Decimal, Overflow>`) — **aucune seconde écriture** de la conversion ; si
83-1a la livre privée, l'étape 0 (T0) l'écrit au Change Log et la rend publique sans changer son comportement. Un
`Overflow` ici est inatteignable pour un formulaire sans avertissement bloquant (83-1a l'a déjà rendu bloquant) :
`AppError::Internal`. Si `ledgerPayable ≠ payableTax` : avertissement
`VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` (`ledger`, `xml`, `difference = xml − ledger`, chaînes signées à deux
décimales), non bloquant. Tests e2e : une vente dont la ligne de TVA est passée un centime au-dessus de base × taux →
avertissement, `difference` = −0.01 ; ligne juste → aucun avertissement ; même écart sous `fiveCents` → comparaison
au même arrondi. Le cas Q-1-8 (diminution post-2024 d'une vente de 2023) produit cet avertissement : test qui le
constate, sans trancher Q-1-8.

**AC-9 — Messages traduits.** Une clé par code, dans les **quatre** catalogues (`crates/kesh-i18n/locales/{fr,de,it,
en}-CH/messages.ftl`), bloc `# Story 83-5b` : `vat-xml-finding-<code en kebab>` (repli) pour chaque `FindingCode`
de la crate (douze) et chaque code de Kesh (`KESH_*`, `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`,
`VAT_XML_PERIOD_PROVISIONAL`), plus `vat-xml-finding-<code>-<règle>` pour chaque valeur du paramètre `rule` que la
crate émet (C-5b-19 : dix sites, neuf couples (code, règle) distincts à la tête), aux variables de ses `params` ;
messages d'erreur des trois variantes neuves d'`AppError` (`error-vat-xml-*`) ; `vat-xml-filename-corrective`. La clé
de repli d'un code de la crate se choisit par un `match` **exhaustif sans joker** sur `FindingCode` (un code ajouté à
la crate ne compile pas sans sa clé) ; une règle inconnue retombe sur le repli du code (jamais d'erreur) ; les
paramètres passent par `t_args` (`errors.rs:86`). Garde neuve au tableau d'en-tête de
`crates/kesh-api/tests/textes_coherents.rs` (numéro suivant le dernier, G33 étant les libellés du formulaire de
83-2a) — chaque clé dans les quatre catalogues ; pour chaque (code, règle) **provoqué**, les variables de la clé sont
un sous-ensemble des `params` rendus ; aucune clé `vat-xml-finding-*` orpheline. Les constatations se provoquent par
des appels **directs** à `kesh_vat::generate` sur des `VatReturn` construits (test unitaire de `services/vat_xml.rs`),
non par la route : `DUPLICATE_RATE` (Kesh cumule par taux, C-5b-12), `TVA-0006` (`payable_tax: None`, C-5b-3),
`ACTIVITY_ID` et `SIMPLE_METHOD_BEFORE_2025` (méthode simple, Epic 86) ne s'atteignent pas par la route ; le test
asserte que chaque variante de `FindingCode` et chaque couple (code, règle) du relevé a été provoqué (inventaire clos,
sans quoi la garde passerait à vide). `CALCULATION_OVERFLOW` est exempté de l'inventaire si aucune entrée construite ne l'atteint (les calculs de la crate
sont en `i128`) : le Dev Agent Record le dit, ligne lue citée. Le texte français
de `PORTAL_500_510_FALSE_DIFFERENCE` reprend le sens de `PORTAL_500_510_NOTICE` (`checks.rs:153`).

**AC-10 — Trace et exigences** (C-5b-15, C-5b-16, C-5b-17). Un téléchargement réussi écrit **une** trace
`report.exported` aux détails de C-5b-15 ; une clé d'API écrit `actor_type = 'api_key'` ; le rôle Consultation est
admis ; aucun refus n'écrit de trace ; jamais servi au MCP (aucun outil). Tests e2e : session et clé d'API ;
Consultation ; refus `409`, `422`, `400` sans trace. `tests/services_motif.rs` : une ligne neuve
`formulaire_tva_export_xml` à `TABLE_DES_TRACES` (83-2a y inscrit les exports PDF et CSV, ses lignes 21 et 22, son
AC-3), service `Svc::FormulaireTva`, usage neuf `Usg::Xml` (`format` → `"xml"`), demande sans paramètre (type 1, arrondi
de l'année), `details` de C-5b-15 ; numéro et effectifs **recomptés à la source** à l'étape 0 (`grep -cE '^        num:
[0-9]+,' crates/kesh-api/tests/services_motif.rs`, l'assertion de `table_des_traces_par_la_route` et son message, le
commentaire de tête) — l'ordre de développement de 83-2a, 83-5b et 83-6 (qui retire les lignes de l'ancien rapport)
décide du numéro ; rien ne s'additionne de confiance.

**AC-11 — Ce que le fichier contient : test de forme en CI** (`crates/kesh-api/tests/vat_xml_e2e.rs`). Le XML rendu
par la route, lu par `quick-xml` (dev-dépendance de `kesh-api`, `"0.42"` comme `crates/kesh-core/Cargo.toml:17` — le
workspace ne la déclare pas —, déjà au `Cargo.lock`) : bien formé ; déclaration UTF-8 ; racine `VATDeclaration`, espace de noms
`http://www.ech.ch/xmlns/eCH-0217/2` (`kesh_vat::xml::NAMESPACE`, `xml.rs:13`) ; `uid` = numéro de l'inscription ;
`organisationName` = nom de la société ; bornes ; `typeOfSubmission` 1 puis 2 ; `formOfReporting` 1 ;
`generationTime` = l'instant d'une horloge arrêtée posée par `common::horloge::avec_horloge(state, instant)`
(`crates/kesh-api/tests/common/horloge.rs:15`, comme 83-1b AC-1 — **jamais** la variable `KESH_TEST_INSTANT`, dont la
garde `date_du_jour_garde.rs:349` tient le littéral à ses sites, ni `Utc::now()`) ; `productVersion` = version
du workspace ; **au plus un** `acquisitionTax` ; montants à deux décimales ; chiffres nuls absents (C-5b-10) ; un
code `DE` de fixture ne change pas un octet du XML hors `generationTime` (comparaison avec et sans). Et **500/510
recalculé depuis le XML relu** (formules de la norme, § 6.2.3, sans appeler le code de calcul de la crate — patron du
test de D9 de 83-5a) égale `payableTax` de l'en-tête. Et, pour la ligne 383 (Q-2-6 de 83-2a) : acquisitions à
**un seul taux** → la base de l'unique `acquisitionTax` relu égale `totals.acquisitionBase` du formulaire (le total
des acquisitions du PDF), aucune base n'étant arrondie ; à **plusieurs taux** → elle égale l'impôt exact total divisé
par le taux le plus élevé, arrondi au centime (règle de `merge_acquisitions`, `crates/kesh-vat/src/tax.rs:264`,
recalculée dans le test), **différente** de `totals.acquisitionBase`, et l'en-tête porte `PORTAL_383_MIXED_RATES` —
écart à dire au manuel (AC-15) et à 83-2a (rapport de validation). Scénarios : ventes à deux taux ; diminution (235) ; 205 ;
exportation (220) ; acquisitions à deux taux (une ligne 383, `PORTAL_383_MIXED_RATES`) ; 410/415 ; 900 ; arrondi
`fiveCents` (année et paramètre) ; type 2 ; période provisoire ; inscription commencée en cours de période (TVA-0003
à l'en-tête).

**AC-12 — Validation XSD au gate local** (`crates/kesh-api/tests/vat_xml_xsd.rs`, tests `#[ignore]`, base de test
comme les autres e2e). Chaque XML des scénarios de l'AC-11, **produit par la route**, est écrit dans
`CARGO_TARGET_TMPDIR` et validé contre le XSD de `KESH_ECH0217_DIR` par le script de 83-5a
(`crates/kesh-vat/tests/xsd/validate.py`, lancé par `python3 -I`, chemin relatif à `CARGO_MANIFEST_DIR` : **aucune
copie** du script) ; le test **asserte le nombre** de fichiers validés. **Sonde négative** : un XML de la route
altéré (un montant à trois décimales) est refusé, et la sortie du validateur nomme l'élément. Sans la variable, ou
sans `python3` avec lxml, le test **échoue** en le disant (un test ignoré qu'on lance ne passe jamais à vide). Joué au
gate local : `KESH_ECH0217_DIR=<copie locale> cargo nextest run -E 'binary(vat_xml_xsd)' --run-ignored only`
(ou `cargo test --test vat_xml_xsd -- --ignored`), sortie au journal de gate et au Dev Agent Record.

### L'écran (minimal, C-5b-2)

**AC-13 — Bouton *XML* et case *Décompte rectificatif*.** Dans `VatFormScreen.svelte` (83-2b), à la place réservée
par son AC-10 (commentaire repère), à côté de *PDF* et *CSV* : un bouton *XML* (`vat-form-export-xml`) et une case
*Décompte rectificatif* (`vat-form-xml-corrective`, aide `vat-form-xml-corrective-help` : « Remplace un décompte déjà
déposé pour cette période ; le fichier porte la période entière. »). Le bouton appelle
`…/xml?submissionType=1|2` par `apiClient.getBlob` (`frontend/src/lib/shared/utils/api-client.ts:655`), enregistre
le fichier sous le nom du serveur (`parseContentDispositionFilename`, `triggerDownload`,
`lib/shared/utils/download.ts:26`, `:65`), puis lit `Kesh-Vat-Xml-Report` et affiche, sous les boutons, un compte rendu
(`role="status"`) : les avertissements (messages rendus par le serveur), puis **toujours** la remarque du portail
sur 500/510 ; un écart `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER` s'affiche en tête. Refus : `409 VAT_XML_FORM_NOT_FILEABLE`
→ message et renvoi aux lignes non comptées de l'écran (section de 83-2b) ; `422 VAT_XML_REJECTED` → la liste
**entière** des refus (`role="alert"`) ; autres erreurs → message commun (`lib/shared/utils/error-message.ts`).
Bouton désactivé pendant le chargement et quand le formulaire porte un avertissement bloquant (avec la raison en
infobulle accessible). Clés neuves `vat-form-export-xml`, `vat-form-xml-corrective`, `vat-form-xml-corrective-help`,
`vat-form-xml-report-title`, `vat-form-xml-not-fileable` (bloc `# Story 83-5b`) ; `sitesTotal` de
`i18n-keys.test.ts` **recompté** depuis la source par le test lui-même, commentaire daté. Tests Vitest
(`VatFormScreen.test.ts`) : URL et paramètre selon la case ; nom du serveur ; compte rendu décodé (non ASCII
compris) ; remarque toujours présente ; 422 à deux refus listés ; 409 ; bouton désactivé (chargement, bloquant).
**E2E Playwright** : la spec de l'écran du décompte (83-2b) reçoit un cas *XML* — téléchargement
(`page.waitForEvent('download')`), nom en `.xml`, remarque du portail visible. **Captures** (règle de la recette
visuelle) : bouton au repos, compte rendu après téléchargement, refus `422`, refus « non déposable » — thème clair,
base de démonstration, hors dépôt (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de revue.

### Documentation

**AC-14 — `docs/api-external.md`.** Dans la section des routes du décompte (posée par 83-1b, complétée par 83-2a) :
la route, ses paramètres, l'ordre des contrôles, les refus (`400`, `404`, `409 VAT_FORM_UNAVAILABLE`, `409
VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, `409 VAT_XML_FORM_NOT_FILEABLE`, `422 VAT_XML_REJECTED` et la liste des codes),
l'en-tête `Kesh-Vat-Xml-Report` (forme, codage), le nom du fichier, la trace, ce que le type 2 signifie et pourquoi
le type 3 attend l'Epic 84, le faux écart 500/510 du portail, l'écart possible entre 500 du grand livre et 500 du
XML (C-5b-3). La ligne du tableau des ressources lisibles (posée par 83-1b, à côté de `:243`) cite la route. Aucune
garde de textes ne rougit (G25, G26 et la garde de l'AC-9).

**AC-15 — Manuel utilisateur FR** (`docs/manual/fr/user-manual.tex`, section du décompte réécrite par 83-2b,
`sec:decompte-tva`, C-2-16) : sous-section « Le fichier XML pour le portail de l'AFC » — télécharger, rectificatif,
ce que Kesh refuse et pourquoi (dont un chiffre à fractions de centime, et comment retrouver ses lignes), **le faux
avertissement d'écart du portail sur 500/510** (texte de la remarque), la ligne 383 unique (à plusieurs taux, sa base
n'est plus le total des acquisitions du PDF, mais l'impôt rapporté au taux le plus élevé), l'écart possible entre le grand livre et le fichier et où le lire (concordance), le type 3 renvoyé
à une version ultérieure, la période provisoire, et que l'import des types 2 et 3 n'est confirmé par aucune page de
l'AFC (le PDF sert alors de modèle de saisie). Le `.tex` seul change : **aucun PDF commité** (régénérés à la
release). `pdftotext` du PDF régénéré localement, aplati, grepé sur trois phrases de la sous-section, au Dev Agent
Record (sans commiter le PDF). 83-6 achève le chapitre et les autres langues.

### Gates

**AC-16 — Gates.** `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` ;
**nextest complète** (profil `ci`, base remise à zéro, `nextest.sh`) au dernier commit de code ; tests ignorés de
l'AC-12 joués avec la copie locale des XSD, sortie au journal ; gate frontend (`front.sh`) ; E2E partiel de la spec
touchée (`e2e.sh`) ; garde `date_du_jour_garde.rs` verte (aucun `Utc::now()` neuf) ; `textes_coherents` vert. Ne
déclarer que ce qui a tourné, avec ses chiffres.

## Tâches

- [ ] T0 — Étape 0 : relire les types **livrés** par 83-1a, 83-1b, 83-2a, 83-2b et 83-4a contre la section
  « Dépendances » ; tout écart au Change Log, ligne lue citée (noms de champs de `FormulaireTva`, bornes assujetties,
  service non tracé, exigences, fonction de nom de fichier, variante de trace, place réservée de l'écran,
  `inscriptions_suisses`/`numero_tva_a_la_date`/`cle_du_titre_d_avertissement`, conversion publique du solde de 83-1a,
  feature `test-support`, numéro de la ligne de `TABLE_DES_TRACES`).
- [ ] T1 — Tests d'abord : unitaires de la conversion (AC-6) et de l'en-tête (AC-4) ; e2e de l'AC-1 à l'AC-11
  (rouges) ; tests ignorés de l'AC-12.
- [ ] T2 — `kesh-api` : `kesh-vat` aux dépendances de `crates/kesh-api/Cargo.toml` (sans modifier `kesh-vat`),
  `quick-xml` en dev-dépendance, `kesh-core` avec la feature `test-support` en dev-dépendance (générateur, AC-6) ; `services/vat_xml.rs` (service, conversion, compte rendu, comparaison 500) ;
  fonction d'audit (C-5b-16) ; variantes d'`AppError` (`VatXmlSubmissionTypeNotServed`, `VatXmlFormNotFileable`,
  `VatXmlRejected`) avec leur statut et `details` ; handler `export_vat_xml` dans `routes/vat_periods.rs` ; montage
  dans `lib.rs`.
- [ ] T3 — `kesh-i18n` : clés de l'AC-9 et de l'AC-13, quatre catalogues ; garde de textes (AC-9).
- [ ] T4 — Frontend : bouton, case, compte rendu (AC-13), tests Vitest, cas E2E, captures.
- [ ] T5 — `docs/api-external.md` (AC-14), manuel FR (AC-15).
- [ ] T6 — Gates (AC-16), tests XSD au gate local, journal.

## Dev Notes

### Ce que la crate offre (83-5a, done)

- `generate(&VatReturn, &Options) -> Result<Declaration, Rejection>` (`crates/kesh-vat/src/lib.rs:165`) : contrôles de
  forme, contrôles métier, agrégation 383, 500/510 ; **réunit tous** les refus. `Declaration { xml, payable_tax,
  warnings, notices }` (`:127`), `Rejection { errors, warnings }` (`:140`).
- Modèle : `VatReturn` (`model.rs:15`), `GeneralInformation` (`:31`), `SendingApplication` (`:54`),
  `SubmissionType` (`:65`), `FormOfReporting` (`:87`), `TurnoverComputation` (`:106`), `VariousDeduction` (`:148`),
  `EffectiveMethod` (`:185`), `RatedTurnover` (`:231`), `OtherFlowsOfFunds` (`:288`).
- `Finding { code: FindingCode, message, params: Vec<(&'static str, String)> }` (`checks.rs:217`) ; `FindingCode`
  (`:159`, douze codes, `as_str` `:188`) ; `PORTAL_500_510_NOTICE` (`:153`).
- `tax::round`, `Rounding`, `UNITS_PER_CENT`, `ExactAmount::from_units` (`tax.rs:92`, `:78`, `:19`, `:35`).
- `Uid::parse` (`uid.rs:22`), `Timestamp::from_unix_seconds` (`date.rs:104`), `Date::new` (`date.rs:31`).
- Les points non confirmés sont des constantes de la crate ; cette story n'en ajoute aucun.

### Code existant à réemployer, sans dupliquer

- Horloge : `Lecture::horloge()` (`services/poignees.rs:67`), `Horloge::maintenant` (`kesh-core/src/horloge.rs:35`) ;
  `state.horloge` (`lib.rs:128`). Garde de la date du jour : `tests/date_du_jour_garde.rs`.
- Export : `build_content_disposition` (`util.rs:120`), `slugify` (`util.rs:39`), `slugify_max` (`:53`) ; la
  fonction de nom à deux dates de 83-2a (issue de `build_filename`, `routes/reports.rs:1186`) ; patron de handler
  `export_vat_report` (`routes/reports.rs:1031-1080`, span `report_export`, `report_type = "vat-form"`,
  `format = "xml"`).
- Trace : `emit_report_audit` (`services/rapports.rs:1347`, snake_case), `Auteur` (`:479` et suivantes : `cle_api`,
  `detail`), règle « la trace suit le rendu » (`Rapport::exporter`, `:573`). `DetailsTrace` (`:438`) n'est pas
  étendu par cette story si la fonction d'audit dédiée suffit (C-5b-16).
- Erreurs traduites : `errors::t` (`errors.rs:78`), `t_args` (`:86`, marques d'isolation BiDi retirées).
- Numéro TVA et titres des avertissements : `inscriptions_suisses`, `numero_tva_a_la_date`,
  `cle_du_titre_d_avertissement` (`services/formulaire_tva.rs`, posés par 83-2a, C-2-19) — aucune seconde écriture.
- Entités : `VatRegistration.vat_number` (`kesh-db/src/entities/vat_settings.rs:29`, forme normalisée `CHE` + 9
  chiffres, juridiction `:34`) ; `VatYear.consideration` et `round_payable_to_5ct` (`:69`, `:73`) ne sont **pas** lus
  ici (ceux du `FormulaireTva` font foi, AC-2) ; `Company.name`
  (`entities/company.rs:139`), `VatCode.label` (`entities/vat_code.rs:32`).
- Montants en base : `DECIMAL(19,4)` (`20260412000001_journal_entries.sql:42`, `vat_base_amount`
  `20261204000001_journal_lines_vat.sql:75`), quatre décimales admises à la saisie manuelle et à la base déclarée
  (AC-5) — d'où le refus `KESH_AMOUNT_NOT_IN_CENTS` plutôt qu'un arrondi muet.
- Validateur XSD : `crates/kesh-vat/tests/xsd/validate.py` (lxml, réseau coupé, codes de sortie 0/1/2). La branche
  `xmllint` de 83-5a n'a jamais tourné sur la station ; cette story n'emploie que lxml.
- Frontend : `apiClient.getBlob` rend la `Response` brute (en-têtes lisibles) ; `download.ts`.

### Pièges

- **Ne rien recalculer** : un chiffre qui ne vient pas de `FormulaireTva` est un défaut (principe 1 de l'epic). Le
  seul calcul de cette story est la comparaison de l'AC-8, qui ne change pas le fichier.
- **Jamais `business_checks: false`** hors des tests de la crate.
- **Codes par nom** : aucun nom de code du jeu suisse (`TVA`, `IPM`…) dans le code de production ; les tests créent
  leurs codes par genre, chiffre, catégorie, juridiction (consignes de l'epic).
- **Pas de seconde agrégation 383** : la crate agrège ; agréger avant ferait disparaître son avertissement.
- **En-tête HTTP** : valeur ASCII seulement — encoder en pourcent, jamais du JSON brut (des libellés accentués
  casseraient la réponse) ; borner sa taille (`formWarnings` décompté).
- **Mot-clé de fermeture** : aucun dans les commits (consignes) ; aucune issue rattachée.
- **Données réelles** : aucun UID, nom ou montant tiré de données réelles ou du prototype dans les tests ; UID
  fictifs de la plage `CHE10000…` à chiffre de contrôle calculé (comme 83-5a AC-9).

### Splitting préventif

Quatre modules (`kesh-api`, `kesh-i18n`, `frontend/…/vat-form`, `docs/`), sous le seuil ; la règle métier est
celle de 83-1a et de 83-5a, cette story les relie. Pas de découpage ; l'écran est réduit au minimum (C-5b-2) pour
tenir la story.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-api` `services/vat_xml.rs` (`#[cfg(test)]`) | conversion ligne à ligne (AC-6) ; zéros omis, 200 écrit ; cumul par taux ; acquisitions non agrégées ; millièmes et taux à trois décimales refusés, refus réunis ; 280 (tri, coupe multioctet) ; longueurs de `productVersion` et de la référence ; invariant TVA-0005 (générateur de 83-1a) ; en-tête aller-retour et borne de 4 096 octets (pire cas, repli) ; avertissement bloquant sans `lineId` ; clé de chaque `FindingCode` et de chaque (code, règle), provoqués par `generate` directement (inventaire clos) |
| `kesh-api/tests/vat_xml_e2e.rs` | refus et ordre (AC-1, AC-3, AC-5 : UID et taux d'acquisition non publié réunis ; base déclarée à quatre décimales) ; 383 à un et à plusieurs taux contre `acquisitionBase` (AC-11) ; en-têtes, nom (provisoire, rectificatif) ; forme du XML et 500 relu (AC-11) ; `DE` sans effet ; écart grand livre (AC-8) ; arrondi année et paramètre ; type 3 refusé ; trace (session, clé d'API), Consultation, refus non tracés (AC-10) ; messages traduits (deux sens : chaque code provoqué a sa clé) |
| `kesh-api/tests/vat_xml_xsd.rs` (`#[ignore]`) | scénarios de l'AC-11 valides contre le XSD, nombre asserté ; sonde négative nommée ; échec sans variable ou sans lxml |
| `textes_coherents.rs` | garde des clés `vat-xml-finding-*` (AC-9) |
| `VatFormScreen.test.ts` | AC-13 |
| E2E Playwright (spec du décompte, 83-2b) | téléchargement XML, remarque du portail |

### References

- Conception (hors dépôt) § 4, § 5, § 9.2, § 12 (3.5) ; fiche `83-5a-crate-kesh-vat.md` (API publique, D8 à D10, D13
  à D15) ; fiches `83-1a-…` (AC-9, AC-10, AC-14), `83-1b-…` (AC-2, AC-6, AC-7), `83-2a-…` (AC-1 à AC-3), `83-2b-…`
  (AC-10), `83-4a-…` (AC-6, « Dépendances ») ; registre `epic-83-choix-autonomes.md` (C-0-1, C-1-7, C-1-10, C-1-19,
  Q-1-6, Q-1-8, Q-4-2, Q-4-3).

## Dépendances

| Story | Ce que cette fiche en attend exactement | État |
|---|---|---|
| 83-5a | l'API publique décrite ci-dessus, inchangée | done |
| 83-1a | `FormulaireTva` (`kesh-core/src/accounting/vat_form.rs`), sérialisable, avec : `period { year, number, periodicity, calendarFrom, calendarTill, from, till, provisional }` (`from`/`till` les bornes assujetties, `Option`), `consideration` (`VatConsideration`), `roundPayableTo5ct`, `figures` (liste fixe `CHIFFRES_DU_FORMULAIRE`, 200 … 910, `Decimal`), `suppliesPerRate` (`box`, `category`, `rate: Decimal`, `base`, `tax`), `acquisitions` (une ligne par (chiffre, taux), **non agrégée**), `totals.payable` (exact signé, quatre décimales), `payableRounded` et `acquisitionBase`, `lines` (avec `contributions` par chiffre et `vatCodeId`), `warnings` (`code`, `lineId` **facultatif**, `blocking`) ; `EntreeFormulaire.codes` (`CodeDuFormulaire.label`, C-1a-11) ; invariant 299 = Σ bases 3xx ; la conversion du solde de son AC-10, **publique** (AC-8) ; le générateur `vat_form_generateur` sous la feature `test-support` (C-1a-9) ; constantes `CHIFFRE_*` ; `kesh-core` dépend de `kesh-vat` | drafted |
| 83-1b | service **non tracé** `formulaire_tva_et_entree(acces, lecture, year: i32, period: &str) -> Result<(EntreeFormulaire, FormulaireTva), AppError>` (et son enveloppe `formulaire_tva`), qui porte les refus `400`/`404`/`409 VAT_FORM_UNAVAILABLE` et exige lui-même l'affichage ; `EXIGENCES_FORMULAIRE_TVA` (affichage, export) ; `routes/vat_periods.rs` et son montage ; année du chemin (`annee_du_chemin`) ; section de `api-external.md` | drafted |
| 83-2a | fonction de nom de fichier à deux dates (slug `vat-form-filename`, suffixe provisoire), réemployable avec l'extension `xml` ; `inscriptions_suisses`, `numero_tva_a_la_date`, `cle_du_titre_d_avertissement` et les titres traduits (C-2-19) ; aides d'export partagées (`validate_format` non employée ici) ; trace d'export du formulaire (clés snake_case, bornes calendaires) et ses lignes 21 et 22 de `TABLE_DES_TRACES` | drafted |
| 83-2b | `VatFormScreen.svelte` et sa place réservée *XML* (AC-10) ; section des lignes non comptées ; spec E2E de l'écran ; section `sec:decompte-tva` du manuel | drafted |
| 83-4a | `figures` 410, 415, 420 au sens confirmé (C-4-6) ; avertissements neufs **non bloquants** (`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`, `VAT_FORM_CORRECTION_NEGATIVE`, `blocking: false`) ; `corrections` et `nonDeductible` présents mais ignorés ici | drafted |
| 83-3 | aucune dépendance de code ; le manuel renvoie à la concordance pour l'écart de C-5b-3 | drafted |
| 83-6 | achève le chapitre du manuel (et les langues) | à écrire |

Si une fiche livrée diverge (noms, champs), le développement suit le code livré et l'écrit au Change Log (T0).

## Notes de version

*(à assembler à la release)*

- **Ajouté** — Le décompte de TVA se télécharge au format XML que le portail de l'AFC importe (eCH-0217 2.0.0) :
  `GET /api/v1/vat-periods/{year}/{period}/xml` et bouton *XML* de l'écran du décompte. Le fichier se remplit depuis
  le formulaire tiré du grand livre ; Kesh refuse un formulaire qui laisse des lignes non comptées, réunit tous les
  refus de l'AFC qu'il sait contrôler (TVA-0005 à TVA-0007, chiffre de contrôle de l'UID) et dit les avertissements
  (période inhabituelle, ligne 383 unique, écart entre l'impôt du grand livre et celui du fichier, période en cours).
  Décompte rectificatif (type 2) servi ; concordance annuelle (type 3) à venir avec les décomptes déposés.
- **À savoir** — Le portail de l'AFC affiche à l'import un avertissement d'écart sur le chiffre 500 ou 510 : il est
  connu et faux ; le manuel l'explique.

## Questions produit (au registre par l'orchestrateur)

- **Q-5b-1** — 500 du XML (base × taux) et 500 du grand livre (lignes passées) : la fiche passe celui de la crate et
  avertit de l'écart (C-5b-3). Le mainteneur veut-il un seuil au-delà duquel le fichier est refusé, ou une écriture
  d'ajustement proposée ?
- **Q-5b-2** — Types servis : 1 et 2 ; 3 refusé jusqu'à l'Epic 84 (C-5b-4). Le type 2 sans contrôle qu'un premier
  dépôt existe convient-il ?
- **Q-5b-3** — Bornes du fichier : assujetties (C-5b-5), d'où un TVA-0003 quand l'inscription commence en cours de
  période. Bornes calendaires préférées ?
- **Q-5b-4** — Période en cours : fichier servi avec avertissement (C-5b-6), ou refus ?
- **Q-5b-5** — UID tiré de l'inscription TVA ; `companies.ide_number` ignoré. Faut-il avertir quand les deux
  diffèrent ?
- **Q-5b-6** — Tous rôles (C-5b-17), comme les autres exports du décompte ; restreindre le XML au Comptable ?
- **Q-5b-7** — Q-1-8 (diminution post-2024 d'une vente de 2023) reste ouverte : la fiche la rend visible par
  l'avertissement d'écart, sans la trancher. À trancher avant le développement de 83-5b, comme le registre le
  demande.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`, bmad-create-story en autonomie) : 16 AC, choix C-5b-1 à C-5b-17, questions
  Q-5b-1 à Q-5b-7 ; Q-1-6 tranchée par C-5b-3 ; écran minimal dans la story (C-5b-2) ; quatre modules, sans
  découpage. Validation à lancer.
- 2026-12-06 — **Validation P1** (passe complète, modèle A ; fiche relue contre la conception, les fiches 83-1a,
  83-1b, 83-2a, 83-2b, 83-4a et le code de la tête `8b9957951`) : **0 CRITICAL, 0 HIGH, 12 MEDIUM, 10 LOW** avant
  remédiation, tous remédiés dans la fiche ; aucun recyclage (première passe ; cinq MEDIUM sont des reprises des
  remédiations de 83-1 P4/P5 et de 83-2a P1, les autres de la conception d'origine). MEDIUM : (1) `period.registeredFrom/Till`
  → `period.from`/`period.till` (83-1a AC-14), `None` = invariant rompu (C-5b-5) ; (2) `formulaire_tva` →
  `formulaire_tva_et_entree`, le libellé du 280 vivant dans l'entrée (C-5b-11, AC-2) ; (3) refus 409 : `lineId`
  facultatif (`null`), titre traduit par `cle_du_titre_d_avertissement` de 83-2a (AC-3) ; (4) UID par
  `inscriptions_suisses`/`numero_tva_a_la_date` de 83-2a, non par une seconde lecture (C-5b-7) ; (5) forme et arrondi
  de l'année lus au `FormulaireTva`, non relus (`vat_years.consideration` est une chaîne) (AC-2, AC-6) ; (6)
  `KESH_AMOUNT_NOT_IN_CENTS` : la prémisse « lignes au centime depuis #687 » était fausse (quatre décimales admises à
  la saisie manuelle et à la base déclarée) — cas atteignable, test e2e ajouté, aucun arrondi (TVA-0005 compare au
  centime) (AC-5) ; (7) arrondi du 500 du grand livre par la conversion publique de 83-1a AC-10, sans seconde écriture
  (AC-8) ; (8) `generationTime` par `avec_horloge`, jamais `KESH_TEST_INSTANT` (AC-11) ; (9) test TVA-0007 par une
  **acquisition** de catégorie de test (une vente hors table rend le 409 bloquant) (AC-5) ; (10) clés de message par
  (code, règle), constatations provoquées par `generate` directement, inventaire clos (C-5b-19, AC-9) ; (11) en-tête
  borné à 4 096 octets, test du pire cas et repli (C-5b-20, AC-4) ; (12) générateur de 83-1a employé par la feature
  `test-support` en dev-dépendance (AC-6, T2). LOW : `quick-xml` non déclaré au workspace ; `period_start`/`period_end`
  calendaires dans la trace ; ligne de `TABLE_DES_TRACES` rendue certaine (`Usg::Xml`, recompte) ; nom du fichier aux
  bornes du fichier déclaré (C-5b-18) ; test de la ligne 383 contre `totals.acquisitionBase` (un taux : égal ;
  plusieurs : différent, Q-2-6) et manuel ; nom `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` ; caractères non XML retirés du
  texte du 280 ; test `DE` sans avertissement par la route ; garde neuve plutôt qu'extension de G33 ; T0 complété.
  Choix neufs C-5b-18 à C-5b-20 (à reporter au registre). Incohérences des fiches sœurs au rapport
  (`kesh-gate-logs/epic-tva/epic-83/83-5b-validate-p1.md`). Statut laissé à `drafted` (MEDIUM rendus : une passe de
  plus est nécessaire).
