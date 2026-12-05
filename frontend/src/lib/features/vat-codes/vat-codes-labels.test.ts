/**
 * Story tva1-1b (#394, AC-2) — libellés de l'écran : genre, méthode, chiffre du
 * formulaire (tables littérales, gardées par G32 côté serveur), libellé d'un code
 * (clé résolue, texte libre), catégorie par l'assistant partagé.
 */
import { describe, it, expect, vi } from 'vitest';

const calls: Array<[string, string]> = [];
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		calls.push([k, fallback]);
		if (k === 'vat-code-std-tva') return 'Ventes au taux normal';
		if (k === 'vat-code-std-tva-description') return 'Livraisons et prestations au taux normal';
		return args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a])) : fallback;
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
	codeDescription,
	formBoxDisplay,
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
		// Story 81-1c (AC-13) : 235 ajouté, 383 retiré (chiffre déduit du taux).
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).toContain('235');
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).not.toContain('383');
		expect(formBoxLabel(383)).toBe('383');
	});

	it('libellé d’un code : clé du jeu résolue, texte libre tel quel', () => {
		expect(codeLabel({ label: 'vat-code-std-tva' })).toBe('Ventes au taux normal');
		expect(codeLabel({ label: 'Ma vente' })).toBe('Ma vente');
	});

	it('description d’un code du jeu ; aucune pour un texte libre (Story 81-1c, AC-13)', () => {
		expect(codeDescription({ label: 'vat-code-std-tva' })).toBe(
			'Livraisons et prestations au taux normal',
		);
		expect(codeDescription({ label: 'vat-code-std-inconnu' })).toBeNull();
		expect(codeDescription({ label: 'Ma vente' })).toBeNull();
	});

	it('chiffre affiché : posé, déduit à la date, déduit sans valeur (Story 81-1c, AC-13)', () => {
		expect(formBoxDisplay({ formBox: 220 })).toBe(`220 — ${VAT_CODE_FORM_BOX_LABELS['220'][1]}`);
		expect(formBoxDisplay({ formBox: null, atDate: { formBox: 303 } })).toBe(
			'déduit du taux (303 aujourd’hui)',
		);
		expect(formBoxDisplay({ formBox: null, atDate: { formBox: null } })).toBe(
			'chiffre déduit du taux à la date',
		);
		expect(formBoxDisplay({ formBox: null })).toBe('chiffre déduit du taux à la date');
	});

	it('catégorie : clé vat-category-, la catégorie pour repli', () => {
		calls.length = 0;
		expect(vatCategoryLabel('normal')).toBe('normal');
		expect(calls).toEqual([['vat-category-normal', 'normal']]);
	});
});
