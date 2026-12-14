/**
 * Story 85-7b (AC-11, AC-14, AC-19) — la fiche codée en fonctions pures : les totaux lus au serveur,
 * et la lecture d'un refus de validation (dialogue resté ouvert ou fermé, lignes listées).
 */
import { describe, it, expect } from 'vitest';
import { estNonNul, lireRefusDeValidation, totauxDeLaFiche } from './supplier-invoice-detail-vat';

const ligne = (over: Record<string, unknown> = {}) => ({
	position: 0,
	description: 'x',
	quantity: '1.0000',
	unitPrice: '100.0000',
	vatRate: '8.10',
	lineTotal: '100.00',
	expenseAccountId: 40,
	vatCodeId: 21,
	lineNet: '100.00',
	lineVat: '8.10',
	lineGross: '108.10',
	deductibleVat: '4.05',
	nonDeductibleVat: '4.05',
	acquisitionTax: '0.00',
	...over,
});

const refus = (code: string, details: unknown, message = 'refus du serveur') => ({ code, status: 400, message, details });

describe('totauxDeLaFiche — Σ des montants lus au serveur (AC-11)', () => {
	it('somme net, TVA et parts ; un champ absent compte zéro', () => {
		const t = totauxDeLaFiche([
			ligne(),
			ligne({ position: 1, lineNet: '1000.00', lineVat: '0.00', deductibleVat: '81.00', nonDeductibleVat: '0.00', acquisitionTax: '81.00' }),
			{ ...ligne({ position: 2 }), lineNet: undefined, lineVat: null },
		]);
		expect(t.net).toBe('1100.00');
		expect(t.vat).toBe('8.10');
		expect(t.deductibleVat).toBe('89.10');
		expect(t.nonDeductibleVat).toBe('8.10');
		expect(t.acquisitionTax).toBe('81.00');
	});
	it('estNonNul : « 0.00 » et absent ne le sont pas', () => {
		expect(estNonNul('0.00')).toBe(false);
		expect(estNonNul(null)).toBe(false);
		expect(estNonNul('4.05')).toBe(true);
	});
});

describe('lireRefusDeValidation (AC-14)', () => {
	const lignes = [ligne({ vatRate: '8.1', vatCodeId: 3 }), ligne({ position: 1, vatRate: '2.60', vatCodeId: 4 })];

	it('VAT_CODE_REQUIRED : dialogue ouvert, lignes listées avec le code proposé', () => {
		const r = lireRefusDeValidation(
			refus('VAT_CODE_REQUIRED', {
				lines: [
					{ position: 1, proposedVatCodeId: 21, proposedSource: 'account' },
					{ position: 2, proposedVatCodeId: null, proposedSource: null },
				],
			}),
			lignes,
		);
		expect(r?.keepOpen).toBe(true);
		expect(r?.missing).toEqual([
			{ position: 1, proposedVatCodeId: 21 },
			{ position: 2, proposedVatCodeId: null },
		]);
	});

	it('VAT_PERIOD_FILED : dialogue fermé (message au bandeau)', () => {
		const r = lireRefusDeValidation({ ...refus('VAT_PERIOD_FILED', {}), status: 409 }, lignes);
		expect(r?.keepOpen).toBe(false);
	});

	it('refus à ligne nommée (`details.line`) : ouvert, la ligne nommée', () => {
		// Revue P1 L4 : `SUPPLIER_LINE_VAT_NOT_ALLOWED` (brouillon antérieur « sans impôt préalable » + TVA).
		for (const code of ['SUPPLIER_LINE_VAT_CODE_KIND', 'VAT_CODE_INACTIVE', 'VAT_ACQUISITION_RATE_MISSING', 'SUPPLIER_LINE_VAT_NOT_ALLOWED']) {
			const r = lireRefusDeValidation(refus(code, { line: 2 }), lignes);
			expect(r?.keepOpen, code).toBe(true);
			expect(r?.refusedLine).toBe(2);
		}
	});

	it('VAT_RATE_NOT_VALID_AT_DATE : les lignes dont le taux figure, par valeur décimale (8.1 ∈ ["8.10"])', () => {
		const r = lireRefusDeValidation(refus('VAT_RATE_NOT_VALID_AT_DATE', { date: '2026-06-15', rates: ['8.10'], basis: 'documentDate' }), lignes);
		expect(r?.keepOpen).toBe(true);
		expect(r?.rateLines).toEqual([1]);
	});

	it('autre refus et erreur hors API : fermé ou `null`', () => {
		expect(lireRefusDeValidation(refus('CONFIGURATION_REQUIRED', null), lignes)?.keepOpen).toBe(false);
		expect(lireRefusDeValidation(new Error('réseau'), lignes)).toBeNull();
	});
});
