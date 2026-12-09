/**
 * Story 84-3b — fixtures des tests de l'écran du dépôt : une année et ses périodes avec leur statut
 * de dépôt, le détail d'un décompte (chiffres de l'instantané **différents** de ceux du formulaire de
 * `vat-form.test-helper.ts`), les erreurs simulées et un `i18nMsg` simulé par son repli.
 * ⚠️ Module de test.
 */

import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
import { chiffres } from '$lib/features/vat-form/vat-form.test-helper';
import type {
	VatFilingFormState,
	VatFilingPeriod,
	VatPeriodFiling,
	VatReturnDetail,
	VatReturnsOfYear,
} from './vat-returns.types';

/** Un statut de dépôt ; `none` par défaut. */
export function filing(p: Partial<VatPeriodFiling> = {}): VatPeriodFiling {
	return { status: 'none', currentReturnId: null, revision: null, filedAt: null, draftId: null, ...p };
}

/** Une période de la liste de l'année. */
export function periodeDeDepot(
	number: number,
	f: Partial<VatPeriodFiling> = {},
	p: Partial<VatFilingPeriod> = {},
): VatFilingPeriod {
	return {
		number,
		calendarFrom: '2025-01-01',
		calendarTill: '2025-03-31',
		from: '2025-01-01',
		till: '2025-03-31',
		provisional: false,
		available: true,
		unavailableReason: null,
		filing: filing(f),
		...p,
	};
}

/** Le nombre de périodes d'une périodicité. */
const NOMBRE: Record<VatPeriodicity, number> = { monthly: 12, quarterly: 4, half_yearly: 2, yearly: 1 };

/** Une année : `n` périodes de la périodicité, statuts donnés par numéro. */
export function annee(
	year: number,
	periodicity: VatPeriodicity = 'quarterly',
	statuts: Record<number, Partial<VatPeriodFiling>> = {},
): VatReturnsOfYear {
	return {
		year,
		periodicity,
		periods: Array.from({ length: NOMBRE[periodicity] }, (_, i) => periodeDeDepot(i + 1, statuts[i + 1] ?? {})),
		returns: [],
	};
}

/** Le détail d'un décompte : un brouillon initial de 2025, 2e trimestre, par défaut. */
export function decompte(p: Partial<VatReturnDetail> = {}): VatReturnDetail {
	return {
		id: 7,
		year: 2025,
		period: 2,
		periodStart: '2025-04-01',
		periodEnd: '2025-06-30',
		kind: 'initial',
		revision: 1,
		status: 'draft',
		method: 'effective',
		periodicity: 'quarterly',
		consideration: 'agreed',
		roundPayableTo5ct: false,
		figures: chiffres({ 200: '4321.00', 299: '4321.00', 400: '11.11', 500: '338.89' }),
		suppliesPerRate: [{ box: 303, category: 'normal', rate: '8.10', base: '4321.00', tax: '350.00' }],
		acquisitions: [],
		totals: {
			taxDue: '350.00',
			inputTax: '11.11',
			payable: '338.89',
			payableRounded: '338.89',
			acquisitionBase: '0.00',
			acquisitionTax: '0.00',
		},
		computedAmountDue: '338.89',
		amountDue: null,
		xmlSha256: null,
		rfReference: null,
		filedAt: null,
		filedBy: null,
		filedByLabel: null,
		supersedesId: null,
		reopenedAt: null,
		reopenedBy: null,
		reopenedByLabel: null,
		reopenReason: null,
		version: 0,
		createdAt: '2025-07-03T08:15:00',
		...p,
	};
}

/** Une version déposée (id 8, révision 1). */
export function depose(p: Partial<VatReturnDetail> = {}): VatReturnDetail {
	return decompte({
		id: 8,
		status: 'filed',
		filedAt: '2025-07-10T09:30:00',
		filedBy: 1,
		filedByLabel: 'admin',
		xmlSha256: 'abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789',
		version: 1,
		...p,
	});
}

/** L'état d'un formulaire servi, période terminée, sans bloquant. */
export function formServi(p: Partial<VatFilingFormState> = {}): VatFilingFormState {
	return { served: true, blocking: false, provisional: false, unavailableReason: null, ...p };
}

/** Une erreur de l'API simulée (`isApiError` n'est pas mocké). */
export function erreur(status: number, code: string, details?: Record<string, unknown>, message?: string) {
	return { status, code, message: message ?? `refus ${code}`, details };
}

/** `i18nMsg` simulé : la table donnée, sinon le repli, variables `{ $x }` substituées. */
export function traduireAvec(messages: Record<string, string>) {
	return (key: string, fallback: string, args?: Record<string, unknown>) => {
		const raw = messages[key] ?? fallback;
		return args ? raw.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : raw;
	};
}

/** Une promesse dont on décide la résolution (réponses tardives). */
export { differee } from '$lib/features/vat-form/vat-form.test-helper';
