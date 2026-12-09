/**
 * Story 84-3b (AC-1) — types de l'écran du dépôt des décomptes de TVA : miroir des réponses de
 * `/api/v1/vat-returns` (Story 84-3a, AC-5, AC-7, AC-9, AC-10 ; sérialisation `camelCase`).
 *
 * Les montants sont des **chaînes décimales** : l'écran ne calcule rien. Les chiffres d'un
 * décompte (`figures`, `suppliesPerRate`, `acquisitions`, `totals`) ont **la même forme** que
 * ceux du formulaire de la période : leurs types se réemploient de `vat-form.types.ts`.
 * `revision` (affichée) ≠ `version` (verrou optimiste, envoyée dans les corps) — C-0-4.
 */

import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
import type {
	VatFormFigure,
	VatFormRateLine,
	VatFormTotals,
	VatFormUnavailableReason,
} from '$lib/features/vat-form/vat-form.types';

/** Statut d'une période (`filing.status`) ; une valeur inconnue (bundle périmé) reste une chaîne. */
export type VatFilingStatus = 'none' | 'draft' | 'filed' | 'reopened';

/** Statut d'un décompte (`VatReturnStatus`, 84-1). */
export type VatReturnStatus = 'draft' | 'filed' | 'reopened' | 'superseded';

/** Genre d'un décompte (`VatReturnKind`, 84-1). */
export type VatReturnKind = 'initial' | 'correction' | 'annual';

/** Le statut de dépôt d'une période (`StatutDepot`). */
export interface VatPeriodFiling {
	status: VatFilingStatus | string;
	currentReturnId: number | null;
	revision: number | null;
	filedAt: string | null;
	draftId: number | null;
}

/** Une période de l'année et son statut de dépôt. */
export interface VatFilingPeriod {
	number: number;
	calendarFrom: string;
	calendarTill: string;
	from: string | null;
	till: string | null;
	provisional: boolean;
	available: boolean;
	unavailableReason: VatFormUnavailableReason | null;
	filing: VatPeriodFiling;
}

/** Un décompte de la liste de l'année (`ResumeDuDepot`). */
export interface VatReturnSummary {
	id: number;
	period: number;
	kind: VatReturnKind | string;
	revision: number;
	status: VatReturnStatus | string;
	computedAmountDue: string;
	amountDue: string | null;
	filedAt: string | null;
	createdAt: string;
	version: number;
	// Story 84-4b (84-4a AC-16) — l'historique d'une période : champs livrés par 84-4a.
	filedBy?: number | null;
	/** Libellé de l'auteur du dépôt, rendu par le serveur ; `null` s'il a disparu (C-4b-10). */
	filedByLabel?: string | null;
	supersedesId?: number | null;
	/** La version déposée qui remplace celle-ci, `null` sinon. */
	supersededById?: number | null;
	reopenedAt?: string | null;
	reopenedBy?: number | null;
	reopenedByLabel?: string | null;
	reopenReason?: string | null;
}

/** `GET /api/v1/vat-returns?year=` (`DepotsDeLAnnee`). */
export interface VatReturnsOfYear {
	year: number;
	/** La périodicité de l'année ; `null` si l'année n'est pas réglée. */
	periodicity: VatPeriodicity | null;
	periods: VatFilingPeriod[];
	returns: VatReturnSummary[];
}

/** `GET /api/v1/vat-returns/{id}` (`DetailDuDepot`). */
export interface VatReturnDetail {
	id: number;
	year: number;
	period: number;
	periodStart: string;
	periodEnd: string;
	kind: VatReturnKind | string;
	revision: number;
	status: VatReturnStatus | string;
	method: string;
	periodicity: VatPeriodicity | string;
	consideration: string;
	roundPayableTo5ct: boolean;
	figures: VatFormFigure[];
	suppliesPerRate: VatFormRateLine[];
	acquisitions: VatFormRateLine[];
	totals: VatFormTotals;
	computedAmountDue: string;
	amountDue: string | null;
	xmlSha256: string | null;
	rfReference: string | null;
	filedAt: string | null;
	filedBy: number | null;
	filedByLabel: string | null;
	supersedesId: number | null;
	reopenedAt: string | null;
	reopenedBy: number | null;
	reopenedByLabel: string | null;
	reopenReason: string | null;
	version: number;
	createdAt: string;
	/** Story 84-4b (84-4a AC-11) — l'écart d'un rectificatif ; `null` (ou absent) sinon. */
	delta?: VatReturnDelta | null;
	/** Story 84-4b — les notices de la réponse d'un geste (réouverture, rectificatif) ; absentes à la lecture. */
	notices?: VatReturnNotice[];
}

/** Un chiffre des deux instantanés (`DeltaDuChiffre`, 84-4a AC-11) ; montants en chaînes. */
export interface VatReturnDeltaFigure {
	box: number;
	previous: string;
	current: string;
	delta: string;
}

/** Une ligne par taux des deux instantanés (`DeltaParTaux`). */
export interface VatReturnDeltaRate {
	box: number;
	category: string;
	rate: string;
	previousBase: string;
	currentBase: string;
	deltaBase: string;
	previousTax: string;
	currentTax: string;
	deltaTax: string;
}

/** Un total des deux instantanés (`DeltaDuTotal`). */
export interface VatReturnDeltaTotal {
	previous: string;
	current: string;
	delta: string;
}

/**
 * Le delta d'un rectificatif contre la version qu'il remplace (`DeltaDuDepot`, 84-4a AC-11).
 * **Aucun `amountDue`** (C-0-9, C-0-11, C-4b-12) ; l'écran n'en calcule rien (C-4b-3).
 */
export interface VatReturnDelta {
	/** La version comparée (= `supersedesId` du détail). */
	supersededId: number;
	revision: number;
	previousRevision: number;
	figures: VatReturnDeltaFigure[];
	suppliesPerRate: VatReturnDeltaRate[];
	acquisitions: VatReturnDeltaRate[];
	totals: {
		taxDue: VatReturnDeltaTotal;
		inputTax: VatReturnDeltaTotal;
		payable: VatReturnDeltaTotal;
		payableRounded: VatReturnDeltaTotal;
		acquisitionBase: VatReturnDeltaTotal;
		acquisitionTax: VatReturnDeltaTotal;
	};
}

/** Corps de `POST /api/v1/vat-returns/{id}/reopen` : `version` est le verrou optimiste (C-0-4). */
export interface ReopenVatReturnRequest {
	version: number;
	motif: string;
}

/** Une notice de la réponse d'un dépôt (`[{ code, params }]`, 84-4a, 84-5). */
export interface VatReturnNotice {
	code: string;
	params: Record<string, unknown>;
	/** Texte traduit par le serveur (C-4a-17) ; l'écran garde ses phrases (C-4b-8). */
	message?: string;
}

/** La proposition du verrou de période (`booksLock` de la réponse du dépôt). */
export interface VatBooksLock {
	current: string | null;
	proposedThrough: string | null;
	canAdvance: boolean;
}

/** `200` de `POST /api/v1/vat-returns/{id}/file`. */
export interface VatReturnFiled {
	vatReturn: VatReturnDetail;
	staleAcknowledged: boolean;
	booksLock: VatBooksLock;
	notices: VatReturnNotice[];
}

/** Un chiffre qui diffère entre le brouillon et le grand livre. */
export interface VatStaleFigure {
	box: number;
	snapshot: string;
	ledger: string;
}

/** Une ligne par taux qui diffère (`EcartParTaux`). */
export interface VatStaleRate {
	list: string;
	box: number;
	category: string;
	rate: string;
	snapshotBase: string;
	ledgerBase: string;
	snapshotTax: string;
	ledgerTax: string;
}

/** `details` de `409 VAT_RETURN_STALE` (`Ecarts` et `acknowledgeable`, C-0-20). */
export interface VatReturnStaleDetails {
	figures?: VatStaleFigure[];
	rates?: VatStaleRate[];
	linesAdded?: number;
	linesRemoved?: number;
	linesChanged?: number;
	lineIds?: { added: number[]; removed: number[]; changed: number[] };
	header?: { uid: boolean; organisationName: boolean };
	settingsChanged?: boolean;
	/** `{ code, reason? }` : refus du recalcul, ou `settings_changed` (non accusable). */
	reason?: { code: string; reason?: string };
	acknowledgeable?: boolean;
}

/**
 * L'état du formulaire de la période, reçu de l'écran du décompte (C-3b-3) : il décide du bouton
 * *Préparer le dépôt* (C-3b-9) ; le serveur reste juge.
 */
export interface VatFilingFormState {
	/** Le formulaire de la période est servi. */
	served: boolean;
	/** Le formulaire porte un avertissement bloquant. */
	blocking: boolean;
	/** La période n'est pas terminée. */
	provisional: boolean;
	/** Motif d'indisponibilité du formulaire (83-2b), ou `null`. */
	unavailableReason: string | null;
	/** Revue de code P1 (L2) — la lecture du formulaire a échoué (erreur réseau ou du serveur). */
	error?: boolean;
}
