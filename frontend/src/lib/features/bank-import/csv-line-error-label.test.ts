// Story 26-1 (AC3-bis) — tests du mapping code d'erreur de ligne CSV → libellé.
import { describe, expect, it, vi } from 'vitest';
import { catalogueDe } from '$lib/shared/i18n-repli-catalogue';

// i18nMsg rend la clé demandée : le test vérifie la clé, pas le repli.
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string) => `[${key}]`,
}));

import { CSV_LINE_ERROR_LABELS, csvLineErrorLabel } from './csv-line-error-label';

describe('csvLineErrorLabel', () => {
	it('rend la clé de chaque code connu', () => {
		const attendu: Record<string, string> = {
			INVALID_DATE: 'bank-import-csv-errors-invalid-date',
			INVALID_AMOUNT: 'bank-import-csv-errors-invalid-amount',
			AMBIGUOUS_DEBIT_CREDIT: 'bank-import-csv-errors-ambiguous-debit-credit',
			EMPTY_MANDATORY_FIELD: 'bank-import-csv-errors-empty-mandatory-field',
			ROW_TOO_SHORT: 'bank-import-csv-errors-row-too-short',
			AMOUNT_SIGN_MISMATCH: 'bank-import-csv-errors-amount-sign-mismatch',
			INVALID_CURRENCY: 'bank-import-csv-errors-invalid-currency',
		};
		expect(Object.keys(CSV_LINE_ERROR_LABELS).sort()).toEqual(Object.keys(attendu).sort());
		for (const [code, cle] of Object.entries(attendu)) {
			expect(csvLineErrorLabel(code)).toBe(`[${cle}]`);
		}
	});

	it('rend le code brut pour un code inconnu', () => {
		expect(csvLineErrorLabel('SOMETHING_NEW')).toBe('SOMETHING_NEW');
	});

	// #845 (P1-E5) : la table porte les replis hors de portée des gardes par site d'appel.
	it('chaque repli est la valeur du catalogue français', () => {
		const fr = catalogueDe('../crates/kesh-i18n/locales', 'fr-CH');
		expect(Object.keys(CSV_LINE_ERROR_LABELS).length).toBeGreaterThan(0);
		for (const [suffixe, repli] of Object.values(CSV_LINE_ERROR_LABELS)) {
			expect(repli, suffixe).toBe(fr.get(`bank-import-csv-errors-${suffixe}`));
		}
	});
});
