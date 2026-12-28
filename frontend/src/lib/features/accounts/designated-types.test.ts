// #1047 — le type qu'un réglage de facturation attend du compte qu'il désigne.
import { describe, expect, it } from 'vitest';
import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';
import { settingsRefusingType } from './designated-types';

const settings = {
	defaultReceivableAccountId: 1,
	defaultRevenueAccountId: 2,
	defaultVatPayableAccountId: 3,
	defaultVatRecoverableAccountId: 1,
	defaultVatDecompteAccountId: 3,
	defaultPayableAccountId: 4,
	defaultRoundingAccountId: 5,
	defaultDiscountAccountId: 5,
	defaultBankFeesAccountId: null,
	defaultBadDebtAccountId: 6,
} as InvoiceSettingsResponse;

describe('settingsRefusingType', () => {
	it.each([
		[1, 'Liability', ['receivable', 'vatRecoverable']],
		[1, 'Asset', []],
		[2, 'Expense', ['revenue']],
		[3, 'Asset', ['vatPayable', 'vatDecompte']],
		[4, 'Asset', ['payable']],
		[4, 'Liability', []],
		// Un écart est un résultat : charge et produit conviennent tous deux.
		[5, 'Revenue', []],
		[5, 'Asset', ['rounding', 'discount']],
		[6, 'Liability', ['badDebt']],
		[99, 'Asset', []],
	] as const)('compte %i en %s : %j', (id, type, codes) => {
		expect(settingsRefusingType(settings, id, type)).toEqual(codes);
	});
});
