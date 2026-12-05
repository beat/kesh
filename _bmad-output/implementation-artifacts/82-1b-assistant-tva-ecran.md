# Story 82-1b : Assistant de TVA côté serveur — l'écran

Status: drafted

<!-- Fille de `82-1-assistant-tva-serveur.md` (mère `split`, découpée à sa création le 2026-12-05, choix C-82-1-8).
     Les dépendances, le contexte, les choix C-82-1-1 à C-82-1-7 et les questions Q-82-1-1 à Q-82-1-3 sont dans la
     mère. Lignes citées vérifiées au `grep -nF` sur `epic/82-saisie-recodage` à `4b904e8f6` : elles valent **avant**
     81-5a, qui touchera les mêmes fichiers ; T0 les relit. -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Branche** : `story/82-1b-assistant-tva-ecran`, partie de `epic/82-saisie-recodage` **après la fusion de 82-1a et de
81-5a** (et donc de 81-1b, 81-2b, 81-4a, 81-4b) dans la branche de l'epic. **Issue** : refs #396 (b, c) — aucun
mot-clé de fermeture. **Migration** : aucune.

**Modules touchés : deux** — `frontend` (assistant, formulaire, pages, tests, E2E) et `kesh-i18n` (textes, quatre
locales). **Un troisième seulement si T0 constate que le montage E2E exige de changer le seed de test de `kesh-api`** (inscription TVA et année réglée de la société de démonstration, AC-9) : la story passe à trois modules, sous la borne ; le montage par l'API de 81-3 depuis la spec est préféré. Hors modules : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` et
`comptabilite-multi-devises.tex` (sans PDF : régénérés à la release). Aucun crate Rust touché hors catalogues.

## Dépendances

| Story | Ce que cette fiche en attend | État au 2026-12-05 |
|---|---|---|
| **82-1a** | `POST /api/v1/journal-entries/vat-assistant` (AC-3 : corps, réponse `lines[]` postable avec `part`, `subject`, `method`, `pricesIncludeVat`, `amountMode`, `codeSource`, `vatSource`, `warnings`), refus `VAT_ASSISTANT_*` (AC-4) et leurs messages i18n | fiche drafted |
| **81-5a** | `LineDraft.vat` (`LineVatDraft` : code, rôle, groupe, provenance, « choisi ») et `uid` attribué par le module au premier geste qui en a besoin (AC-7) ; la marque « choisi » qui soustrait une ligne à la proposition (AC-3) ; le texte du manuel sur l'assistant (AC-12, que cette fiche réécrit, AC-8) ; l'envoi de `vat` au `POST` ; l'état `vatCodes` (AC-1, chargé par `listVatCodes()` de 81-1b) et le statut TVA de la date (AC-2, `getVatStatus(entryDate)`) tenus par le formulaire ; le module `vat-lines.ts` (AC-4), qui réemploie `lineVatAmount` ; l'affichage de l'écart (AC-6) et des refus sous la ligne (AC-8) ; **`vat-entry-warnings.ts`** (AC-6 : table close des textes d'avertissement, clés `journal-entries-vat-warning-*`, **réemployée** par l'assistant, AC-3) ; **AC-9, que cette fiche remplace** (ci-dessous) | fiche drafted |
| **81-2b** | AC-3 : `VatPurchaseAssistant.svelte` charge les taux **à la date** (`vat-rates-at-date.svelte.ts`) — ce chargement **disparaît** avec le choix du taux | fiche drafted |
| **81-1b** | `frontend/src/lib/features/vat-codes/` (types `VatCode…`, `listVatCodes()`, libellés `vat-codes-labels.ts`) | fiche review |
| **81-3** | `VatStatusResponse.setting.pricesIncludeVat` et `.method` (`frontend/src/lib/features/vat-settings/vat-settings.types.ts:28-37`, `:58-64`) | fusionnée |
| **81-4b** | refus `VAT_*` rendus aussi par la route de 82-1a (`details.line` = rang dans `lines` de la réponse) | fiche drafted |

**Ce que cette fiche fait de 81-5a AC-9.** Elle le **remplace** : l'assistant ne pose plus de lignes non codées que le
formulaire coderait après coup ; il insère les lignes **déjà codées** rendues par la route. Disparaissent donc : la
proposition demandée à l'insertion pour la ligne de charge, le codage tardif repéré par `uid`, les règles de réponse
périmée de ce codage, le renoncement à coder quand `deductiblePct` < 100 (la route scinde). Restent, repris : la
confirmation de remplacement du brouillon (`JournalEntryForm.svelte:598-622`, modale `:1523-1545`), la remise à zéro des
séquences du module par `applyAssistant` (AC-7 de 81-5a ; les `uid` des lignes insérées sont attribués par ce module,
jamais par l'assistant), et l'absence de codage quand le compte d'impôt préalable désigné n'a pas le rôle
`VatRecoverable` — devenue le refus `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` affiché dans l'assistant. Les tests de l'AC-9
de 81-5a qui portent sur le codage tardif sont retirés (liste à T0, Change Log).

## Story

En tant qu'**utilisateur qui saisit un achat ou une vente à la main**,
je veux **un Assistant TVA, Achat ou Vente, où je choisis le compte, le code TVA (proposé), le montant de la pièce et sa
TVA facturée, et qui insère dans mon écriture les lignes codées que Kesh calcule**,
afin de **saisir la pièce telle qu'elle est** (TTC ou HT selon la convention de l'année, TVA facturée) et de ne plus
dépendre d'un calcul fait dans le navigateur.

## Acceptance Criteria

**AC-1 — L'Assistant TVA remplace l'assistant d'achat.** `VatPurchaseAssistant.svelte` (441 lignes) est remplacé par
`frontend/src/lib/features/journal-entries/VatAssistant.svelte`, monté au même endroit (`JournalEntryForm.svelte:993-1003`,
création seulement, `{#if !isEdit}`), titre « Assistant TVA », racine `data-testid="vat-assistant"`. **Le panneau reste
repliable** comme aujourd'hui (bouton d'ouverture nommé « Assistant TVA », `aria-expanded`, `aria-controls` ;
`VatPurchaseAssistant.svelte:241-257`) : le chargement des taux à l'ouverture (`ensureRates`) disparaît avec eux.
**Props** : celles d'aujourd'hui (`accounts`, `accountsLoadError`, `onApply`, `multiCurrency`, `entryDate`,
`lookupRate`), moins `recoverableAccountId` (AC-6), plus, tenus par le formulaire (C-82-1b-3), `vatCodes` et le statut TVA de
la date (types de 81-1b et de 81-3 : `VatStatusResponse | null`, `null` tant qu'il n'est pas lu ou s'il est illisible) ;
`onApply` rend `{ lines, description, journal }`. Il porte : un choix **Achat / Vente** (`vat-assistant-kind`, Achat
par défaut ; groupe de boutons radio nommé, étiquette du groupe « Assistant TVA ») ; le **compte** (« Compte de charge »
à l'achat, « Compte de produit » à la vente, `AccountAutocomplete`) ; le **code TVA** (sélecteur, option par défaut
« Proposé par le compte », puis les codes **actifs** de `vatCodes` du genre `purchase` à l'achat ou `sale` à la vente,
libellés par 81-1b ; **masqué** quand le statut connu est « non assujettie », où le code ne se choisit pas : AC-2) ; le
**montant** ; la **TVA facturée** (facultative) ; la **contrepartie** ; en multi-devises, le **cours** (AC-5) ; le
bouton « Insérer les lignes » (`vat-assistant-insert`). **Changer le genre** (Achat ↔ Vente) remet le sélecteur de code sur
« Proposé par le compte », vide la TVA facturée et le résultat affiché, et garde les comptes et le montant (un code d'achat
resté choisi sur une vente ferait refuser l'appel : `VAT_ASSISTANT_CODE_KIND_MISMATCH`). Le choix d'un **taux** et le
chargement de la liste des taux (`getVatRates`, `VatPurchaseAssistant.svelte:9`, `:72-81` ; le chargeur daté de 81-2b)
disparaissent.

**AC-2 — Le montant suit la convention de l'année.** Le libellé du montant se lit du statut de la date que tient le
formulaire (81-5a AC-2) : assujettie en méthode `effective` et `pricesIncludeVat` vrai → « Montant TTC » ; `effective` et
faux → « Montant HT » ; `net_tax_rate` ou `flat_rate` (TDFN, taux forfaitaire) → « Montant TVA comprise » ; non assujettie
→ « Montant ». Ces quatre libellés se tirent d'**une** fonction pure de `vat-assistant.ts`,
`amountLabelKind(subject, method, pricesIncludeVat)` → `'plain' | 'net' | 'gross' | 'vatIncluded'`, appliquée **au statut du
formulaire comme à la réponse** (`subject`, `method`, `pricesIncludeVat` de 82-1a AC-3) : `amountMode` seul (deux valeurs et
`null`) ne distingue ni « TTC » de « TVA comprise » ni « Montant » d'un statut inconnu *(validation P2, M-1)*. Le statut n'est
**connu** que s'il est lu **et** que sa `date` (`VatStatusResponse.date`, `vat-settings.types.ts:58-59`) est la date de
l'écriture : pendant la lecture du statut d'une nouvelle date, 81-5a garde celui de la précédente (81-5a AC-1), que l'assistant
tient alors pour inconnu. **Statut inconnu** (pas encore lu, illisible, ou d'une autre date) → « Montant », et la **réponse fait
foi** : aucun refus « convention changée » n'est opposé tant que le statut est inconnu (sinon une société assujettie dont le
statut ne se lit pas ne pourrait jamais insérer) ; les lignes sont insérées au mode que la réponse rend, le libellé du champ le
suit ensuite (même mécanisme que ci-dessous), et l'avis « Montant lu comme : {libellé} » (`vat-assistant-amount-read`,
variable `$label` = le libellé résolu, région `role="status"`) dit après l'insertion comment le montant a été lu. La TVA
facturée n'est offerte qu'en méthode `effective` ou statut inconnu (sinon masquée, et jamais envoyée).
Après l'appel, avec un statut **connu**, la réponse fait foi : si `amountLabelKind` de la réponse diffère de celui du
libellé affiché (statut changé entre-temps ; y compris `plain` contre `net`, société devenue non assujettie à la date, et
`gross` contre `vatIncluded`, passage en TDFN, où le montant se lit pareil mais où aucune ligne de TVA n'est rendue),
l'assistant n'insère rien, affiche l'avis « La convention de prix de l'année a changé : vérifiez le montant »
(sans variable), et **tient le genre rendu pour la date en cours** : le libellé du champ passe à ce genre et y reste jusqu'au prochain
changement de date ou de statut reçu du formulaire (sans quoi le clic suivant rendrait le même avis). Le montant se lit par la
lecture du journal (`readJournalAmount`, règles de la 36-3 : apostrophe des milliers admise, « 1.234 » ambigu, montant
qui s'arrondit à 0.00 refusé), messages existants (`journal-entry-form-amount-*`, `VatPurchaseAssistant.svelte:307-328`) ;
même lecture pour la TVA facturée (0.00 admis), ses refus sous son champ (`vat-assistant-invoiced-vat-ambiguous`,
`-unreadable`).

**AC-3 — L'insertion appelle la route, puis insère.** « Insérer les lignes » appelle `POST
/api/v1/journal-entries/vat-assistant` (client neuf `postVatAssistant` dans `journal-entries.api.ts`) avec `kind`,
`date` (date de l'écriture du formulaire), les deux comptes, `vatCodeId` (absent sur « Proposé par le compte »),
`amount` et `invoicedVat` normalisés (point décimal, sans apostrophe). Bouton désactivé (et motif affiché, patron
d'aujourd'hui `:189-202`, `:400-432`) tant que : un compte manque ou le montant est vide (motif
`vat-assistant-incomplete`), le montant n'est pas utilisable (messages de lecture, AC-2), les deux comptes
sont égaux (`-same-account`), la date n'est pas valide (`-date-invalid`), le cours en devise est illisible (AC-5,
`journal-entries-fx-rate-invalid`, existant), ou un appel est en vol (`aria-busy`, sans texte). La saisie figée désactive
déjà le bouton : l'assistant est monté dans le `<fieldset disabled>` du formulaire (`JournalEntryForm.svelte:946`), et
il ne reçoit **aucune** prop de phase *(validation P2, L-7)*. À la réponse `200` : les `lines` deviennent des `LineDraft`
(**sans `uid`** : l'identité de ligne est attribuée par le module de 81-5a au premier geste qui en a besoin, AC-7 de 81-5a,
et `applyAssistant` remet ses séquences à zéro ; un compteur propre à l'assistant doublerait des `uid` et adresserait une
proposition à la mauvaise ligne — *validation P2, M-3* ; `vat` recopié en `LineVatDraft` de 81-5a, code, rôle et groupe
de la réponse, marqué **choisi** et de provenance tirée de `codeSource`, C-82-1b-7 ; `debit` / `credit` en chaînes, la
valeur `"0.00"` du côté vide devenant `''`, patron d'aujourd'hui), le code
retenu s'affiche **sous le sélecteur, sans en changer la valeur** (le sélecteur reste sur « Proposé par le compte »,
afin qu'un changement de compte re-propose), avec sa source (« proposé par le compte », « équivalent pour la
méthode » ; rien pour un code saisi), et l'insertion passe par `handleAssistantApply` (confirmation de remplacement si
le brouillon n'est pas vierge, `:598-605`) ; le journal devient « Achats » à l'achat, « Ventes » à la vente
(`applyAssistant`, `:578-596`, gagne le journal dans son résultat) ; le libellé proposé (seulement si le libellé est
vide, comme aujourd'hui) : « Achat — {code} » / « Vente — {code} », `$code` = le code court (`code` de 81-1b) du
code retenu lu dans `vatCodes`, `#id` s'il n'y est pas (liste en échec) ; « Achat » / « Vente » sans code (clés
`-description-*` et `-kind-*`, AC-7).

**Réponse périmée.** Le jeton d'appel (patron `fxLookupToken`, `:145-162`) porte **l'instantané du corps de la requête**
(genre, date, comptes, code, montant, TVA facturée) **et** le cours de l'assistant ; une réponse n'insère rien si, à son
arrivée, l'un d'eux a changé, ou si un autre appel est parti entre-temps ; si la saisie s'est figée entre-temps, la
garde existante d'`applyAssistant` (`canWriteEntry(phase)`, `JournalEntryForm.svelte:586`) n'insère rien.
Les champs de l'assistant ne sont pas désactivés pendant l'appel (la réponse est courte) : c'est la comparaison qui
protège les montants, non l'espoir qu'on n'y touche pas.

**Avertissements.** Les `warnings` de la réponse s'affichent dans l'assistant après l'insertion, **par la table de
81-5a** (`vat-entry-warnings.ts`, AC-6 de 81-5a : `VAT_AMOUNT_DEVIATION` et `VAT_RATE_MISSING_AT_DATE`, un code inconnu
par son code ; « Ligne n » = `line` de l'avertissement tel quel : les lignes de la réponse remplacent toutes celles du
brouillon, dans leur ordre, si bien que le rang de la réponse **est** celui du formulaire — `formIndexOfServerLine`, qui
traduit le rang d'un corps envoyé où des lignes vides ont été sautées, ne s'applique pas ici, *validation P2, L-1*), jamais
par des textes propres à l'assistant : un seul jeu de phrases pour l'écran et pour l'envoi (DRY). `warnings` absent de la
réponse (82-1a l'omet quand il est vide) vaut liste vide. Ils s'effacent au prochain appel ou au prochain changement de la
saisie de l'assistant. Ils n'empêchent rien. L'écart de la TVA facturée
s'affiche donc deux fois, légitimement : une fois ici, à l'insertion, et sous la ligne par le calcul d'écart du formulaire
(81-5a AC-6a), qui le suit tant que les lignes existent (C-82-1b-5).

**Refus et erreurs.** Refus `400` : le message du serveur s'affiche tel quel dans l'assistant, sans rien insérer
(`VAT_ASSISTANT_*`, `VAT_CODE_*` et les refus de 81-4b). ⚠️ Ceux de 81-4b nomment une ligne (`details.line`, « Ligne 2 : … »)
qui est un rang des lignes **proposées**, jamais montrées : l'assistant n'en tire aucun rang ni aucun ancrage (le message
seul), et l'écart de lisibilité est une question à 82-1a (Q-82-1b-1). Toute autre réponse d'erreur (`403`, `404` d'un
compte disparu, `5xx`) : son message s'il en porte un, sinon l'avis générique ; erreur réseau : avis générique
(`-network-error`). Dans tous ces cas rien n'est inséré, la saisie de l'assistant reste.

**États et accessibilité.** Les refus, l'avis « convention changée » et les erreurs de lecture du montant s'affichent
dans une région `role="alert"` ; les avertissements et l'avis « Montant lu comme : {libellé} » (AC-2) dans une région `role="status"` ;
chaque champ porte son `<label>` associé, `aria-invalid` quand sa lecture est refusée et `aria-describedby` vers son
message ; le motif de désactivation du bouton est un texte visible relié au bouton par `aria-describedby` ; pendant l'appel
le bouton porte `aria-busy`. Le focus reste sur « Insérer les lignes » après un refus ; après une insertion, la
confirmation de remplacement garde le comportement de la 78-3 (focus initial sur « Annuler », retour sur
« Insérer les lignes », `JournalEntryForm.svelte:1523-1545`). Tout cela se teste (Vitest : rôles et attributs ; E2E : focus).

**AC-4 — Le calcul frontal retiré.** `frontend/src/lib/features/journal-entries/vat-purchase.ts` est **supprimé** :
`buildPurchaseVatLines` (`:77-103`), `purchaseVatEntry` (`:150-159`), `foreignPurchaseVatEntry` (`:189-245`) et
`round2` (`:48-50`) disparaissent sans remplaçant ; `lineVatAmount` (`:40-45`) **déménage** dans `vat-lines.ts` (le
module de 81-5a, qui l'emploie déjà) avec ses tests, et ses importeurs suivent
(`frontend/src/lib/features/supplier-invoices/supplier-invoice-form.ts:11` — la facture fournisseur garde son calcul
jusqu'à TVA-5.5 —, `vat-lines.ts`) ; `isDraftLineNonEmpty` (`:253-260`) déménage dans `form-helpers.ts`
(importeurs `JournalEntryForm.svelte:40` **et `fx-lines.test.ts:39`**) ; `readHtAmount` et `htAmountProblem`
(`:120-141`) deviennent la lecture des montants de l'assistant dans `vat-assistant.ts` (module neuf, fonctions pures :
lecture des montants, corps de la requête, conversion de la réponse en `LineDraft`, libellé). `vat-purchase.test.ts` et
`VatPurchaseAssistant.fx.test.ts` sont remplacés par `vat-assistant.test.ts` et `VatAssistant.test.ts` (le client
d'API simulé) ; **`fx-support.test.ts`** (`:5`, `:19`, `:216-238` : les cas de `foreignPurchaseVatEntry`, dont
« ligne CHF dérivée arrondie à 0.00 ») perd ce bloc, **porté** dans `vat-assistant.test.ts` sur la conversion de la
réponse (mêmes cas, mêmes montants attendus), et son commentaire d'en-tête ne cite plus `vat-purchase.ts`. Commentaires
qui citent l'ancien composant, à suivre : `AccountAutocomplete.test.ts:8`, `AccountAutocomplete.svelte:81`,
`test-stubs/VatAssistantStub.svelte:1`. **Les commentaires d'historique des compteurs** de `i18n-keys.test.ts` (`:993-995`,
`:1046` : ce que les stories 36-3 et 37-x ont ajouté à `sitesTotal`, `VatPurchaseAssistant.svelte` et
`vat-purchase-ht-below-centime` compris) sont des relevés datés : ils **restent tels quels** (`CLAUDE.md`, *Recompter
n'est pas réécrire l'historique*) ; seule une ligne neuve s'ajoute au-dessus de `sitesTotal` pour cette story (AC-7)
*(validation P2, M-6 : la P1 faisait réécrire `:995`)*. Contrôle : `grep -rnE "vat-purchase|VatPurchase"
frontend/src frontend/tests docs` ne rend plus que les trois clés `vat-purchase-replace-*` (C-82-1b-2), les commentaires
d'historique de `i18n-keys.test.ts` ci-dessus (et l'historique de même nature que T0 trouverait, listé au Change Log)
et, dans les fiches, leurs citations de l'existant ; `grep -rnF "lineVatAmount" frontend/src` ne rend que `vat-lines.ts`, ses tests,
`supplier-invoice-form.ts` et les usages de 81-5a.

**AC-5 — Devises (C-82-1-5).** En société multi-devises, les règles de 37-3b restent : la charge (ou le produit) et la
contrepartie ne peuvent être de deux devises différentes (message **existant** `journal-entries-vat-two-currencies`,
`VatPurchaseAssistant.svelte:403`, clé gardée ; son **texte** « La charge et la contrepartie… » serait faux sur une vente :
il devient « Le compte et la contrepartie sont dans deux devises différentes… » dans les quatre catalogues
(`fr-CH/messages.ftl:4559`) et dans le repli du composant — *validation P2, L-3*), le sélecteur de l'autre compte n'offre que CHF et la devise choisie
(`accountsForCurrencies`), le cours est proposé par `lookupRate` et modifiable (`vat-assistant-fx-rate`, validé par
`readRate` ; libellé **existant** `journal-entries-vat-fx-rate`, `:366`, gardé). Le **montant** reste dans la devise de la
pièce : le code ISO de la devise s'affiche à côté du champ (étiquette non traduite, remplace l'ancien libellé
`journal-entries-vat-ht-currency`, `:291`, qui annonçait « HT » à tort dans une année « TTC » ; la clé est retirée, AC-7).
La route reçoit les montants **dans la devise de la pièce** ; la conversion de sa réponse, dans `vat-assistant.ts`, reprend
la règle de `foreignPurchaseVatEntry` (`vat-purchase.ts:201-230`) **ligne par ligne selon la devise du compte de la ligne**
(non selon son rôle : la ligne de la part non déductible suit le compte principal) : une ligne sur un compte en devise
porte `foreign { amount, side, rate }` et son CHF `syncDerivedChf` ; une ligne sur un compte CHF — la ligne de TVA
toujours — reçoit `computeChf(montant, cours)` marquée `chfFromForeign`. Une ligne CHF qui s'arrondit à 0.00 : refus
`FX_LINE_ROUNDS_TO_ZERO` affiché **à l'insertion** (le calcul se fait au serveur : il ne s'annonce plus par avance sur
le bouton, écart assumé avec `VatPurchaseAssistant.svelte:408-415`), par `foreignProblemMessage` (`fx-refusals.ts:104-113`,
DRY, message `journal-entries-fx-rounds-to-zero`), rien n'est inséré. L'écart d'un centime des arrondis reste soldé par le
bouton de différence de change du formulaire.

**AC-6 — Le compte d'impôt préalable ne passe plus par les pages.** La route choisit le compte de TVA (C-82-1-4) :
la propriété `recoverableAccountId` du formulaire (`JournalEntryForm.svelte:112-113`, `:145`) et sa lecture par les
pages (`routes/(app)/journal-entries/+page.svelte:65`, `:205-206`, `:425` ; `[id]/+page.svelte:402`, `:425`, `:615`),
**avec les appels `getInvoiceSettings()` qui ne servaient qu'à cela** (`+page.svelte:204-206` ; `[id]/+page.svelte:420-427`,
où l'appel est l'un des quatre de `Promise.allSettled`), sont retirées **si** 81-5a ne les emploie plus ailleurs (T0 le
relit ; sinon elles restent et le Change Log le dit). Le refus `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` (`not_configured` :
« Désignez le compte d'impôt préalable [de TVA due] dans Administration → Facturation » ; `wrong_role` : « Le compte
désigné n'a pas le rôle de TVA attendu ») remplace l'avis `vat-purchase-config-required`
(`VatPurchaseAssistant.svelte:259-265`). **Le garde-fou « la charge ou la contrepartie n'est pas le compte d'impôt
préalable »** (`vat-purchase-recoverable-conflict`, `:425-432`) **disparaît de l'écran**, qui ne connaît plus ce compte :
c'est la route qui refuse (`VALIDATION_ERROR`, 82-1a AC-4), et son message s'affiche tel quel (C-82-1b-4, Q-82-1b-1).

**AC-7 — i18n, quatre locales, gardes.** Clés neuves, bloc propre à la story, dans
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : `vat-assistant-title`, `-kind-purchase`,
`-kind-sale`, `-account-purchase`, `-account-sale`, `-code`, `-code-proposed`, `-code-source-account`,
`-code-source-equivalence`, `-amount`, `-amount-net`, `-amount-gross`, `-amount-vat-included`, `-invoiced-vat`,
`-invoiced-vat-hint`, `-counterparty`, `-insert`, `-description-purchase`, `-description-sale`, `-mode-changed`, `-network-error`, `-same-account`,
`-amount-below-centime`, `-amount-read` (`$label`, AC-2), `-incomplete`, `-date-invalid` (motifs du bouton, AC-3)
(vingt-six clés par catalogue ; les trois dernières, *validation P2, M-2*). Variables : `-description-purchase` et
`-description-sale` (`$code`), `-amount-read` (`$label`), identiques dans les quatre locales. **Pas de clé neuve** pour les deux devises, le cours, l'arrondi à zéro
et les avertissements : `journal-entries-vat-two-currencies`, `journal-entries-vat-fx-rate`, `journal-entries-fx-rounds-to-zero`
et la table `journal-entries-vat-warning-*` de 81-5a sont **gardées et réemployées** (AC-3, AC-5). Les clés sont des
littéraux statiques, un site `i18nMsg` chacune (les quatre libellés du montant par une table de quatre littéraux, non par un
gabarit `vat-assistant-amount-${mode}`, sans quoi `sitesNonResolus` bouge) ; les textes DE, IT et EN suivent
`docs/i18n-glossaire.md` (TVA, code, compte de charge, compte de produit).
Retirées (plus aucun site) : les clés `vat-purchase-*` de `VatPurchaseAssistant.svelte` (`fr-CH/messages.ftl:427-440`) **et `journal-entries-vat-ht-currency`** (`fr-CH/messages.ftl:4558` ; site `VatPurchaseAssistant.svelte:291`, AC-5),
**sauf** `vat-purchase-replace-title`, `-message`, `-confirm` (`:441-443`), employées par la modale du formulaire
(`JournalEntryForm.svelte:1531-1545`) et gardées telles quelles (C-82-1b-2). Gardes : parité des catalogues ;
`frontend/src/lib/shared/i18n-keys.test.ts` — `sitesTotal` (`:1458`) **recompté** depuis la source après les
changements (jamais incrémenté de confiance), entrée `VatPurchaseAssistant.svelte  vat-category-` de
`SITES_GABARIT_ATTENDUS` (`:1700`) retirée — le site de gabarit `rateLabel` disparaît (`VatPurchaseAssistant.svelte:95`) :
`sitesGabarit` (`:1470`, 14 sur la branche avant 81-1b et 81-5a, qui en ajoutent chacune un) et le commentaire « Les N
sites de gabarit » (`:1688`) **recomptés** depuis la liste après les fusions ; le préfixe `vat-category-` reste déclaré
(`MOTIFS_DYNAMIQUES` `:1512`, `CARDINALITES` `:1608`), la page des taux l'emploie encore (`:1706`) *(validation P2, L-2)* ; `i18n-repli-divergent-actif.test.ts:231` (`vat-purchase-no-rates`) retirée ; `i18n-entrees-a-variables.test.ts`
(variables identiques) ; `npm run lint-i18n-ownership` vert ; `e2e-selecteurs-traduits.test.ts:177`
(`vat-purchase-assistant.spec.ts :: Valider`) suit le renommage de la spec ; `docs/i18n-glossaire.md:122` (cite `vat-purchase-charge-account`) est mis à jour (le terme « compte de charge » porte désormais `vat-assistant-account-purchase`) ; les commentaires d'historique de `i18n-keys.test.ts` (`:993-995`,
`:1046`) restent tels quels (AC-4). La spec renommée ne vise les contrôles de l'assistant que par `data-testid` (aucune
entrée neuve à l'allowlist de `e2e-selecteurs-traduits.test.ts`, hors le renommage ci-dessus et l'ouverture du panneau par
`/Assistant TVA/`, une regex que la garde ne relève pas).

**AC-8 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` : la mention de l'assistant à
`:21` (« L'assistant TVA achat applique la même règle à son montant HT… ») et le paragraphe « Remplacer le brouillon »
(`:47`) suivent le nouveau nom, et ce dernier ne dit plus que *Remplacer* « passe le journal à « Achats » » mais « à
« Achats » ou « Ventes » selon le genre » ; **le texte que 81-5a écrit sur l'assistant** dans sa sous-section *Code TVA
des lignes* (81-5a AC-12 : « ce que fait l'assistant TVA achat quand la colonne est là » — codage après coup, renoncement
sans rôle `VatRecoverable` ou à `deductiblePct` < 100) décrit l'AC-9 que cette fiche remplace : il est **réécrit** (les
lignes de l'assistant arrivent codées, et leur code ne suit plus le compte, C-82-1b-7) ou renvoie au paragraphe neuf
*(validation P2, M-5)* ; `annexes.tex:118` (« impôt préalable sur les achats via l'assistant de saisie ») ajoute la TVA
due des ventes saisies à la main ; un paragraphe neuf « L'Assistant TVA » : Achat ou Vente, code proposé, montant TTC ou
HT selon la convention de l'année (*Paramètres → TVA*), TVA facturée prise telle quelle et écart averti (exemple :
TTC 108.15, TVA facturée 8.15), part non déductible portée au compte de la charge, en TDFN ou au taux forfaitaire aucune
ligne de TVA, société non assujettie : deux lignes ; ce qu'il faut configurer (compte d'impôt préalable et de TVA due
désignés et de rôle TVA) ; un avoir se saisit au formulaire (C-82-1-7). `comptabilite-multi-devises.tex:241-243` : le
paragraphe « Achat avec TVA en devise » suit (montant dans la devise, TVA calculée par Kesh, conversion au même cours),
la capture `docs/manual/fr/screenshots/md-assistant-tva-usd.png` (fichier versionné, hors PDF) est **remplacée** par la capture du nouvel écran en devise (légende « L'Assistant TVA en devise : montant en USD et cours USD → CHF ») ; une phrase dit que, même en année « reçu », une écriture saisie à la main porte des lignes ordinaires (conception § 1.5 : seules les factures et leurs règlements passent par les comptes différés) ; en société multi-devises le montant est dans la devise de la pièce. **Aucun PDF commité** (régénérés à la release). Le prompt de revue nomme
le manuel (`CLAUDE.md`, § *Le prompt d'une passe doit NOMMER le manuel*).

**AC-9 — Tests et E2E.**
- Vitest : `vat-assistant.test.ts` (lecture des montants, corps de la requête, conversion de la réponse en `LineDraft`
  CHF et en devise, ligne CHF à zéro, libellé) ; `VatAssistant.test.ts` (client simulé : libellé du montant par
  statut (et statut inconnu — non lu, illisible, ou d'une autre date que celle de l'écriture — : insertion au mode rendu,
  aucun refus de convention, avis « Montant lu comme : … »), `amountLabelKind` sur les quatre genres (dont `gross` contre
  `vatIncluded` et `net` contre `plain` : avis), motifs `-incomplete` et `-date-invalid`, autre erreur HTTP (`404`) affichée,
  `warnings` absent, TVA facturée masquée hors effective, sélecteur de
  code masqué hors assujettissement et remis sur « Proposé » au changement de genre, bouton désactivé et motifs, insertion,
  refus affiché sans numéro de ligne, genre de libellé de la réponse divergent (avis, libellé tenu, second clic accepté), réponse ignorée après
  un changement de date, **de montant, de code, de TVA facturée, de compte ou de cours**, avertissements affichés par la table
  de 81-5a (dont `VAT_RATE_MISSING_AT_DATE`), rôles `alert` et `status`, `aria-invalid`, `aria-describedby`, `aria-busy`) ; `JournalEntryForm.assistant.test.ts`
  (`:27-29` : le stub `test-stubs/VatAssistantStub.svelte` remplace le nouveau composant, chemin du `vi.mock` suivi ; le
  stub rend aussi `journal`, « Achats » par défaut, et un second bouton `stub-vat-apply-sale` rend « Ventes ») reste
  vert, le journal « Ventes » ajouté par un test qui clique ce second bouton ; tests de 82-1b dans le formulaire : les lignes
  insérées portent leur code **choisi** (un changement de compte ou de date ne le repropose ni ne le retire, C-82-1b-7) et
  aucun `uid` posé par l'assistant (M-3) ; les tests de `lineVatAmount` et d'`isDraftLineNonEmpty`
  déménagent avec elles (`fx-lines.test.ts:39` suit) ; le bloc `foreignPurchaseVatEntry` de `fx-support.test.ts` est porté
  (AC-4).
- E2E : `frontend/tests/e2e/vat-purchase-assistant.spec.ts` renommée `vat-assistant.spec.ts` et réécrite : achat
  effective HT (trois lignes codées, enregistrée) ; achat TTC avec TVA facturée à 5 centimes d'écart (avertissement,
  ligne au montant facturé, enregistrée) ; vente (trois lignes, journal « Ventes ») ; « 1.234 » refusé ; la
  confirmation de remplacement et son focus (78-3, `:150`) ; compte d'impôt préalable non désigné (refus affiché, focus resté sur « Insérer les lignes ») ; société non assujettie (deux lignes, aucun sélecteur de code, libellé « Montant »)
  ; achat à code sans TVA (l'ancien cas « taux exempt », deux lignes) ; TDFN (deux lignes, libellé « Montant TVA comprise »)
  si le montage des réglages par l'API de 81-3 le permet (sinon Vitest seul, écrit au Dev Agent Record).
  Le montage de la société de démonstration pose inscription et année réglées (API de 81-3) ; T0 relit le seed E2E.
  `frontend/tests/e2e/fx-entries.spec.ts:305-316` suit : bouton d'ouverture `/Assistant TVA/` (non plus `/Assistant TVA achat/`), testids (`vat-assistant`,
  `vat-assistant-fx-rate`, `vat-assistant-insert`, sélecteur de code au lieu de `vat-purchase-rate`), **et les montants attendus**
  (le cas 5 suppose un HT de 12.29 USD : l'année de la société de démonstration y est réglée en HT, sinon TTC et chiffres
  recalculés). Les testids neufs des refus de lecture (`vat-assistant-amount-ambiguous`, `-unreadable`, `-below-centime`)
  remplacent les `vat-purchase-ht-*`.
- **Captures** (recette visuelle, thème clair, hors dépôt sous `kesh-gate-logs/`) : assistant Achat en HT, en TTC avec
  TVA facturée, Vente, refus du compte non désigné, avertissement d'écart, assistant en devise ; jointes au Dev Agent
  Record et au prompt de revue.

## Tasks / Subtasks

- [ ] **T0 — Relire au code les dépendances** : fusions de 82-1a et de 81-5a (et 81-1b, 81-2b) dans la branche de
  l'epic ; forme réelle de la réponse de la route ; noms réels de l'état `vatCodes`, du statut de la date, de `uid`, de
  `LineDraft.vat` et de `vat-lines.ts` dans le formulaire de 81-5a ; ce que 81-5a a écrit de l'AC-9 (tests à retirer,
  lignes) ; emploi restant de `recoverableAccountId` (AC-6) ; seed E2E (inscription TVA de la société de
  démonstration, codes installés par 81-1a) ; **le nom et la forme réels de `vat-entry-warnings.ts`** et de sa fonction de rendu (AC-3) ;
  la forme de `VatStatusResponse` à l'arrivée du statut dans le formulaire (état `null` ou illisible, statut gardé d'une
  date précédente : AC-2) ; l'attribution des `uid` et la forme de `LineVatDraft` (provenance, marque « choisi ») ; le
  texte que 81-5a a écrit au manuel sur l'assistant (AC-8) ; la
  liste des tests de 81-5a AC-9 à retirer ; `grep -rnE "vat-purchase|VatPurchase" frontend/src frontend/tests docs` (AC-4) ;
  toutes les lignes citées ici (elles valent avant 81-5a). Écarts au Change Log, lignes lues citées.
- [ ] **T1 — Fonctions pures** (AC-4, AC-5) : `vat-assistant.test.ts` rouge, puis `vat-assistant.ts` ; déménagement de
  `lineVatAmount` et d'`isDraftLineNonEmpty` avec leurs tests.
- [ ] **T2 — Composant et formulaire** (AC-1, AC-2, AC-3, AC-6) : `VatAssistant.test.ts` rouge, puis le composant, le
  client `postVatAssistant`, `applyAssistant` (journal), retrait de `VatPurchaseAssistant.svelte` et de `vat-purchase.ts`.
- [ ] **T3 — i18n** (AC-7) : clés, retraits, `sitesTotal` recompté.
- [ ] **T4 — Manuel** (AC-8).
- [ ] **T5 — E2E et captures** (AC-9).
- [ ] **T6 — Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; parité i18n (`cargo test -p
  kesh-i18n`) et G9 (`textes_coherents.rs`) ; E2E partiel (`vat-assistant.spec.ts`, `fx-entries.spec.ts`,
  `journal-entries.spec.ts`) au dernier commit de code. Ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code (avant 81-5a)

- `VatPurchaseAssistant.svelte` : props `:29-55` (`accounts`, `accountsLoadError`, `recoverableAccountId`, `onApply`,
  `multiCurrency`, `entryDate`, `lookupRate`) ; taux `:68-89` ; lecture du HT `:106-108` ; gardes `:110-119` ; devise
  `:121-187` ; `canInsert` `:189-202` ; `insert()` `:204-238` ; gabarit `:241-441`.
- `JournalEntryForm.svelte` : imports `:40`, `:43` ; prop `recoverableAccountId` `:112-113`, `:145` ;
  `pendingAssistant` `:575` ; `applyAssistant` `:578-596` (journal forcé à « Achats » `:591`) ; `handleAssistantApply`
  `:598-605` ; effet de gel `:613-615` ; `confirmAssistantReplace` `:617-620` ; montage `:993-1003` ; modale
  `:1523-1545`.
- `vat-purchase.ts` : voir AC-4 ; `fx-lines.ts` : `newForeign` `:80`, `foreignChf` `:117`, `syncDerivedChf` `:132`,
  `applyLookup` `:298`.
- Stub de test : `test-stubs/VatAssistantStub.svelte` (53-1a), mocké par `JournalEntryForm.assistant.test.ts:28`.
- Manuel : `ecritures-comptables.tex:21`, `:47` ; `comptabilite-multi-devises.tex:241-243`.

### Pièges

- **Les `uid` appartiennent au module de 81-5a** : `LineDraft.uid` est facultatif et attribué par le module du
  formulaire au premier geste qui en a besoin (AC-7 de 81-5a) ; l'assistant n'en pose aucun (un second compteur
  doublerait des identités) ; T0 relit l'attribution réelle et la remise à zéro par `applyAssistant`.
- **Un code inséré par l'assistant est « choisi »** (C-82-1b-7) : sans cette marque, la proposition de 81-5a (AC-3)
  reproposerait au changement de compte ou de date le code de la base, et laisserait la ligne de TVA sur l'ancien code —
  un groupe incohérent.
- **Ne pas recalculer à l'écran** ce que la route rend (montants, TVA, scission) : l'écran convertit seulement les
  devises (C-82-1-5). Toute arithmétique de TVA restante dans `journal-entries/` hors `vat-lines.ts` (81-5a) est un
  défaut de cette story.
- **Une réponse périmée n'insère rien** (jeton d'appel) — même faute que celle que 37-3b a évitée pour les cours.
- **Le formulaire juge encore** : les lignes insérées passent ensuite par l'écart de 81-5a (AC-6) et les refus du
  `POST` (81-4b) ; l'assistant n'ajoute aucun contrôle qu'il ne tienne de la route.
- **Une réponse n'insère que ce qu'on lui a demandé** : comparer l'instantané du corps (et le cours), non seulement la date
  (AC-3) ; sans cela un montant retapé pendant l'appel verrait les lignes de l'ancien insérées.
- **Statut inconnu n'est pas statut changé** (AC-2) : deux cas distincts, un seul refus.
- **Les clés de l'ancien composant ne sont pas toutes `vat-purchase-*`** : `journal-entries-vat-two-currencies`, `-vat-fx-rate`,
  `-vat-ht-currency`, `journal-entries-fx-rounds-to-zero` y sont employées (AC-5, AC-7).
- **Propagation** : greper `vat-purchase`, `VatPurchase`, `recoverableAccountId`, `Assistant TVA achat`, `journal-entries-vat-` sur
  `frontend/`, les catalogues, le manuel, `docs/` (dont `i18n-glossaire.md`) et les tests après chaque correctif.

### Project Structure Notes

Neufs : `VatAssistant.svelte`, `vat-assistant.ts`, `vat-assistant.test.ts`, `VatAssistant.test.ts`,
`tests/e2e/vat-assistant.spec.ts` (renommée). Supprimés : `VatPurchaseAssistant.svelte`, `vat-purchase.ts`,
`vat-purchase.test.ts`, `VatPurchaseAssistant.fx.test.ts`. Modifiés : `JournalEntryForm.svelte`, `form-helpers.ts`,
`vat-lines.ts` (81-5a), `journal-entries.api.ts`, `supplier-invoice-form.ts` (import), les deux pages d'écritures
(AC-6), `test-stubs/VatAssistantStub.svelte` (commentaire), `JournalEntryForm.assistant.test.ts`,
`AccountAutocomplete.svelte:81` (commentaire qui cite l'ancien composant), `fx-entries.spec.ts`, les tests de gardes
i18n, les quatre catalogues, trois chapitres du manuel (`ecritures-comptables.tex`, `comptabilite-multi-devises.tex`,
`annexes.tex`) et la capture `md-assistant-tva-usd.png`.

### Multi-société, RBAC, audit

L'écran ne lit que ce que la session autorise ; Consultation ne voit pas le formulaire de saisie (inchangé) ; aucun
audit (l'écriture enregistrée est auditée par le `POST`).

### References

- Conception (hors dépôt) § 1.3, § 1.4, § 3.1, § 12 (TVA-2.1). Fiches : mère `82-1-assistant-tva-serveur.md`,
  `82-1a-assistant-tva-route.md`, `81-5a-ligne-codee-formulaire.md` (AC-1, AC-2, AC-4, AC-6, AC-7, AC-9),
  `81-2b-taux-a-la-date-ecrans.md` (AC-3), `81-1b-codes-tva-ecran.md`. `CLAUDE.md` : *Recette visuelle*, *Test Locally
  First* (E2E), *Le prompt d'une passe doit NOMMER le manuel*.

## Notes de version

- **Assistant TVA** (écran de saisie d'une écriture) : l'assistant d'achat devient l'Assistant TVA, *Achat* ou
  *Vente* ; on y choisit un code TVA (proposé par le compte), on saisit le montant TTC ou HT selon la convention de
  l'année et la TVA facturée de la pièce ; les lignes insérées sont codées, et le calcul se fait au serveur.

## Choix autonomes et questions produit

Ceux de la mère (C-82-1-1 à C-82-1-7, Q-82-1-1 à Q-82-1-3). Propres à cette fille :

- **C-82-1b-1 — Insertion directe, sans aperçu dans l'assistant.** *Retenu* : la route est appelée à « Insérer les
  lignes » et ses lignes vont au formulaire, qui **est** l'aperçu (lignes modifiables, écart affiché, rien d'enregistré
  avant « Valider »). *Alternative* : un tableau d'aperçu dans l'assistant puis un second bouton (un clic et un écran de
  plus pour la même information). *Réversible* : oui.
- **C-82-1b-2 — Les clés de la modale gardent leur nom `vat-purchase-replace-*`.** *Retenu* : elles appartiennent au
  formulaire et ne changent pas de texte ; les renommer coûterait quatre catalogues et la garde des sélecteurs traduits
  pour rien. *Alternative* : `vat-assistant-replace-*`. *Réversible* : oui.
- **C-82-1b-3 — Le statut et les codes viennent du formulaire (81-5a), non d'un second chargement.** *Retenu* : props
  de l'assistant. *Alternative* : l'assistant appelle `getVatStatus` et `listVatCodes` lui-même (deux appels de plus par
  ouverture). *Réversible* : oui.
- **C-82-1b-4 — Aucun garde-fou de compte de TVA à l'écran.** *Contexte* : l'ancien assistant refusait de prendre le compte d'impôt préalable pour la charge ou la contrepartie (`vat-purchase-recoverable-conflict`) ; il le connaissait par la page. *Retenu* : l'écran ne connaît plus ce compte (AC-6) ; la route refuse (82-1a AC-4, `VALIDATION_ERROR`) et son message s'affiche. *Alternative* : relire les réglages de facturation dans le formulaire pour conserver le garde-fou (un appel et une propriété conservés pour un cas rare). *Réversible* : oui.
- **C-82-1b-5 — L'écart de la TVA facturée s'affiche à l'insertion et sous la ligne.** *Retenu* : l'assistant montre les avertissements de la réponse par la table de 81-5a, et le formulaire montre son propre écart tant que les lignes sont là (81-5a AC-6a) ; ce sont deux moments (confirmation à l'insertion, état durable ensuite), un seul jeu de phrases. *Alternative* : taire l'assistant et laisser le formulaire seul (les avertissements `VAT_RATE_MISSING_AT_DATE`, que le calcul d'écart du formulaire ne rend pas, se perdraient). *Réversible* : oui.
- **C-82-1b-6 — Le panneau reste repliable, le sélecteur de code se masque hors assujettissement.** *Retenu* : comportement d'aujourd'hui conservé (`aria-expanded`), et pas de code à choisir quand la société n'est pas assujettie à la date (la route ne code alors que par le défaut du compte, rang 3 de 81-4b). *Alternative* : toujours afficher le sélecteur et laisser la route refuser un code imposable. *Réversible* : oui.

- **C-82-1b-7 — Les codes des lignes insérées sont « choisis »** *(validation P2, M-4)*. *Contexte* : 81-5a distingue
  le code **proposé** (il suit son compte et sa date, se repropose, se retire) du code **choisi** (aucune proposition ne le
  touche, AC-3 de 81-5a) ; la fiche ne disait pas lequel portent les lignes de l'assistant. *Retenu* : choisi — les lignes
  forment un tout calculé pour une date (base, TVA, part non déductible d'un même groupe) ; un changement de compte ou de
  date au formulaire ne retouche pas le code (le serveur juge au `POST`, l'écart de 81-5a l'avertit, et l'on réinsère
  l'assistant) ; la provenance (`account`, `equivalence`) reste affichée pour information. *Alternative* : proposé (une
  proposition de la base laisserait la ligne de TVA sur l'ancien code, ou la retirerait seule). *Réversible* : oui.

**Questions produit** (la proposition est suivie en attendant) :

- **Q-82-1b-1** — Les refus de 81-4b rendus par la route de 82-1a (`controler_lignes`) nomment une ligne (« Ligne 2 : … ») qui est un rang des lignes **proposées**, que l'utilisateur ne voit pas, et le refus `VALIDATION_ERROR` « compte de TVA choisi comme charge ou contrepartie » n'a pas de code propre (message générique). *Proposition suivie* : l'écran affiche le message tel quel ; à 82-1a, selon l'orchestrateur, de rendre ces refus sans numéro de ligne (message de route) et de donner un code propre au refus du compte de TVA (finding de la validation P1 de 82-1b, rapporté, 82-1a non modifiée par cette passe).
- **Q-82-1b-2** *(validation P2, rapportée à 82-1a, non modifiée)* — 82-1a n'a qu'une clé
  `error-vat-assistant-tax-account-not-configured` pour les deux genres, alors que l'AC-6 de cette fiche cite un texte qui
  nomme le compte d'impôt préalable à l'achat et le compte de TVA due à la vente. *Proposition suivie* : l'écran affiche le
  message du serveur tel quel ; à 82-1a de dire le compte selon `kind` (deux clés, ou `details.kind` et une variable).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-05 — Fiche créée (`bmad-create-story`, non interactif), fille de 82-1 (C-82-1-8). Deux modules. Remplace
  l'AC-9 de 81-5a (assistant codé après coup) par l'insertion des lignes codées de la route de 82-1a, et retire le
  chargement daté des taux de l'assistant (81-2b AC-3). Choix C-82-1b-1 à C-82-1b-3. Lignes citées avant 81-5a : T0
  les relit.
- 2026-12-05 — **Validation P1** (revue adversariale, contexte frais ; axes : contrat consommé de 82-1a, remplacement de
  l'AC-9 de 81-5a, appelants de `vat-purchase.ts`, i18n et manuel, vente et TDFN, accessibilité ; rapport
  `82-1b-validate-p1.md`, hors dépôt). **Avant remédiation : 0 CRITICAL, 0 HIGH, 7 MEDIUM, 11 LOW.** Tous issus de la
  conception d'origine (aucun recyclage). MEDIUM remédiés : M-1 importeurs et tests oubliés de `vat-purchase.ts`
  (`fx-support.test.ts`, `fx-lines.test.ts:39`, commentaires, glossaire ; contrôle élargi) — AC-4, AC-9 ; M-2 statut
  inconnu qui bloquait toute insertion — AC-2 ; M-3 réponse périmée limitée à la date, aux genres et aux comptes —
  AC-3 (instantané du corps et du cours) ; M-4 clés dupliquées et orphelines (`journal-entries-vat-two-currencies`,
  `-vat-fx-rate`, `-vat-ht-currency`, `fx-rounds-to-zero`) et devise du montant perdue — AC-5, AC-7 ; M-5 refus de 81-4b
  nommant une ligne jamais montrée, et « avec la ligne nommée » intestable — AC-3, Q-82-1b-1 ; M-6 aucun état ni
  accessibilité spécifiés — AC-3 ; M-7 avertissements : second jeu de phrases, `VAT_RATE_MISSING_AT_DATE` non traité,
  double affichage de l'écart — AC-3, C-82-1b-5. LOW remédiés : changement de genre, sélecteur de code hors
  assujettissement, props, panneau repliable et nom du bouton de `fx-entries.spec.ts`, motif « cours illisible »,
  montants attendus de `fx-entries.spec.ts`, couverture E2E (non assujettie, code sans TVA, TDFN), seed E2E (troisième module
  éventuel), jetons de méthode, capture du manuel (chemin du PNG) et mode reçu, clés dynamiques, `getInvoiceSettings`
  des pages, garde-fou du compte de TVA disparu (C-82-1b-4). Lignes lues : `VatPurchaseAssistant.svelte:241-257`, `:366`,
  `:403`, `:411`; `fx-support.test.ts:5,19,216-238`; `fx-lines.test.ts:39`; `fx-entries.spec.ts:305-316`;
  `journal-entries/+page.svelte:204-206`; `[id]/+page.svelte:402-427`; `vat-settings.types.ts:9`; `fx-refusals.ts:104-113`.
  Statut : `drafted` (MEDIUM trouvés : une passe de plus requise).
- 2026-12-05 — **Validation P2** (revue adversariale, contexte frais ; rapport `82-1b-validate-p2.md`, hors dépôt).
  **Avant remédiation : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 11 LOW.** Trois MEDIUM viennent des remédiations de la P1
  (recyclage : M-1 de M-2, M-2 de M-6, M-6 de M-1), trois de la rédaction d'origine (M-3, M-4, M-5). MEDIUM remédiés :
  M-1 convention : `amountMode` seul ne distinguait ni TTC de TVA comprise ni « Montant » d'un inconnu, et un statut
  gardé d'une date précédente passait pour connu → `amountLabelKind(subject, method, pricesIncludeVat)` appliquée au
  statut et à la réponse, statut connu seulement à la date de l'écriture (AC-2) ; M-2 « Montant lu comme TTC » et les
  motifs du bouton sans clé → `-amount-read`, `-incomplete`, `-date-invalid` (vingt-six clés, AC-2, AC-3, AC-7) ; M-3
  « `uid` frais » contredisait 81-5a (AC-7 : `uid` attribué par le module) → aucun `uid` posé par l'assistant (AC-3,
  Pièges) ; M-4 provenance des codes insérés non dite (81-5a AC-3 les aurait reproposés) → C-82-1b-7, codes « choisis » ;
  M-5 manuel : le texte de 81-5a AC-12 sur le codage après coup et « journal à Achats » restaient → réécrits (AC-8,
  `annexes.tex:118` en plus) ; M-6 la P1 faisait réécrire des commentaires d'historique de `i18n-keys.test.ts` et le
  contrôle de l'AC-4 ne pouvait passer → historique laissé tel quel, contrôle borné (AC-4, AC-7). LOW remédiés : rang des
  avertissements (identité, non `formIndexOfServerLine`) et `warnings` absent ; `sitesGabarit` et « Les N sites de
  gabarit » recomptés ; texte de `journal-entries-vat-two-currencies` faux sur une vente ; autres statuts HTTP ; lignes
  citées (`:425-432`, `messages.ftl:4558`) ; saisie figée par le `<fieldset>` sans prop de phase ; stub à deux journaux ;
  `$code` du libellé ; testids de la TVA facturée ; allowlist des sélecteurs traduits. Rapporté à 82-1a (non modifiée) :
  Q-82-1b-2 (message du compte de TVA non désigné selon le genre). Signal de découpage déclaré (recyclage de trois
  MEDIUM) : deux modules, défauts de rédaction d'AC et non de périmètre, découpage non proposé — à l'orchestrateur.
  Lignes lues : `VatPurchaseAssistant.svelte:95`, `:403`, `:425-432` ; `JournalEntryForm.svelte:586`, `:946` ;
  `vat-settings.types.ts:58-59` ; `i18n-keys.test.ts:993-995`, `:1046`, `:1470`, `:1512`, `:1608`, `:1688`, `:1700`,
  `:1706` ; `fr-CH/messages.ftl:4558-4559` ; `ecritures-comptables.tex:47` ; `annexes.tex:118` ; 81-5a AC-3, AC-7, AC-12.
  Valeurs grepées après patch dans toute la fiche (`vingt-trois`, `uid` frais, `formIndexOfServerLine`, `lu comme TTC`,
  `:430-437`, `canWriteEntry`, `deux chapitres`, `amountMode`). Statut : `drafted` (MEDIUM trouvés : une passe P3 suit).
