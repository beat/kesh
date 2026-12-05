/**
 * Story tva1-1b (#394, AC-2) — libellés de l'écran : genre, méthode, chiffre du
 * formulaire (tables littérales, gardées par G32 côté serveur), libellé d'un code
 * (clé résolue, texte libre), catégorie par l'assistant partagé.
 */
import { describe, it, expect, vi } from 'vitest';

const calls: Array<[string, string]> = [];
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string) => {
		calls.push([k, fallback]);
		return k === 'vat-code-std-vn' ? 'Vente au taux normal' : fallback;
	},
}));

import {
	VAT_CODE_KIND_LABELS,
	VAT_CODE_METHOD_LABELS,
	VAT_CODE_FORM_BOX_LABELS,
	kindLabel,
	methodLabel,
	formBoxLabel,
	codeLabel,
} from './vat-codes-labels';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';

describe('libellés de l’écran des codes TVA', () => {
	it('genre, méthode et chiffre par leur famille de clés', () => {
		calls.length = 0;
		expect(kindLabel('purchase')).toBe('Impôt préalable');
		expect(methodLabel('net_tax_rate')).toBe(VAT_CODE_METHOD_LABELS.net_tax_rate[1]);
		expect(formBoxLabel(220)).toBe(VAT_CODE_FORM_BOX_LABELS['220'][1]);
		expect(calls.map((c) => c[0])).toEqual([
			'vat-codes-kind-purchase',
			'vat-codes-method-net-tax-rate',
			'vat-codes-box-220',
		]);
	});

	it('valeur inconnue : rendue brute, sans clé', () => {
		calls.length = 0;
		expect(kindLabel('autre')).toBe('autre');
		expect(formBoxLabel(999)).toBe('999');
		expect(calls).toEqual([]);
	});

	it('tables : les cinq genres, les trois méthodes, les quinze chiffres (200 compris)', () => {
		expect(Object.keys(VAT_CODE_KIND_LABELS)).toEqual([
			'sale',
			'purchase',
			'acquisition',
			'outside',
			'correction',
		]);
		expect(Object.keys(VAT_CODE_METHOD_LABELS)).toEqual(['effective', 'net_tax_rate', 'flat_rate']);
		expect(VAT_CODE_METHOD_LABELS.flat_rate[0]).toBe('flat-rate');
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).toContain('200');
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).toHaveLength(15);
	});

	it('libellé d’un code : clé du jeu résolue, texte libre tel quel', () => {
		expect(codeLabel({ label: 'vat-code-std-vn' })).toBe('Vente au taux normal');
		expect(codeLabel({ label: 'Ma vente' })).toBe('Ma vente');
	});

	it('catégorie : clé vat-category-, la catégorie pour repli', () => {
		calls.length = 0;
		expect(vatCategoryLabel('normal')).toBe('normal');
		expect(calls).toEqual([['vat-category-normal', 'normal']]);
	});
});
