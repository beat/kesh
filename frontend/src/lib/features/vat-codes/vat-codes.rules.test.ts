/**
 * Story tva1-1b (#394, AC-1) — règles proposées par l'écran, miroir de l'AC-4 de tva1-1a.
 * Le miroir exact du serveur est gardé par G31 (`crates/kesh-api/tests/textes_coherents.rs`) ;
 * ici, l'usage qu'en fait le dialogue.
 */
import { describe, it, expect } from 'vitest';
import {
	VAT_CODE_RULES,
	CHIFFRES_NON_PROPOSES,
	GENRES_A_PART_DEDUCTIBLE,
	categoryRule,
	proposedFormBoxes,
	hasDeductible,
	isFormBoxAllowed,
} from './vat-codes.rules';

describe('règles des codes TVA', () => {
	it('la table porte 200 (miroir exact) et la vente sans chiffre', () => {
		expect(VAT_CODE_RULES).toContainEqual({ kind: 'sale', formBox: 200, category: 'forbidden' });
		expect(VAT_CODE_RULES).toContainEqual({ kind: 'sale', formBox: null, category: 'required' });
		expect(CHIFFRES_NON_PROPOSES).toEqual([200]);
	});

	it('200 n’est pas proposé, sauf comme valeur courante', () => {
		expect(proposedFormBoxes('sale')).toEqual([null, 205, 220, 221, 225, 230, 235, 280]);
		expect(proposedFormBoxes('sale', 200)).toContain(200);
		expect(proposedFormBoxes('purchase')).toEqual([400, 405]);
		// Story 81-1c (AC-13) : l'acquisition n'a aucun chiffre proposé (déduit du taux).
		expect(proposedFormBoxes('acquisition')).toEqual([null]);
		expect(proposedFormBoxes('outside')).toEqual([900, 910]);
		expect(proposedFormBoxes('correction')).toEqual([410, 415, 420]);
	});

	// Story 81-1c (AC-13) — acquisition sans chiffre, 235 et 415 à catégorie exigée.
	it('acquisition sans chiffre, 235 et 415 à catégorie exigée', () => {
		expect(VAT_CODE_RULES).toContainEqual({ kind: 'acquisition', formBox: null, category: 'required' });
		expect(isFormBoxAllowed('acquisition', null)).toBe(true);
		expect(isFormBoxAllowed('acquisition', 383)).toBe(false);
		expect(categoryRule('sale', 235)).toBe('required');
		expect(categoryRule('correction', 415)).toBe('required');
		expect(categoryRule('correction', 410)).toBe('forbidden');
		expect(categoryRule('correction', 420)).toBe('forbidden');
	});

	it('une valeur courante hors table est montrée aussi', () => {
		expect(proposedFormBoxes('purchase', 999)).toEqual([400, 405, 999]);
	});

	it('catégorie exigée ou interdite selon le genre et le chiffre', () => {
		expect(categoryRule('sale', null)).toBe('required');
		expect(categoryRule('sale', 205)).toBe('required');
		expect(categoryRule('sale', 220)).toBe('forbidden');
		expect(categoryRule('purchase', 400)).toBe('required');
		expect(categoryRule('outside', 900)).toBe('forbidden');
		expect(categoryRule('purchase', null)).toBeNull();
	});

	it('chiffres admis', () => {
		expect(isFormBoxAllowed('sale', null)).toBe(true);
		expect(isFormBoxAllowed('sale', 200)).toBe(true);
		expect(isFormBoxAllowed('purchase', null)).toBe(false);
		expect(isFormBoxAllowed('purchase', 220)).toBe(false);
	});

	it('part déductible : impôt préalable et acquisitions seulement', () => {
		expect(GENRES_A_PART_DEDUCTIBLE).toEqual(['purchase', 'acquisition']);
		expect(hasDeductible('purchase')).toBe(true);
		expect(hasDeductible('acquisition')).toBe(true);
		expect(hasDeductible('sale')).toBe(false);
		expect(hasDeductible('correction')).toBe(false);
	});
});
