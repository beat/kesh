// #939 — les emplois d'un compte hors des paramètres de facturation.
import { beforeEach, describe, expect, it, vi } from 'vitest';

const api = vi.hoisted(() => ({ banks: vi.fn(), rules: vi.fn(), products: vi.fn() }));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: (archived: boolean, closed: boolean) => api.banks(archived, closed),
}));
vi.mock('$lib/features/reconciliation/rules/rules.api', () => ({
	listRules: (page: number, perPage: number, active: boolean) => api.rules(page, perPage, active),
}));
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: (q: { limit: number; offset: number }) => api.products(q),
}));

import { loadAccountUsages } from './account-usages';

const bank = (bankName: string, o: object = {}) => ({
	bankName,
	description: null,
	journalAccountId: null,
	closedOn: null,
	paypal: null,
	wise: null,
	stripe: null,
	...o,
});
const compte = { id: 7 };

beforeEach(() => {
	api.banks.mockReset().mockResolvedValue([]);
	api.rules.mockReset().mockResolvedValue({ items: [], total: 0 });
	api.products.mockReset().mockResolvedValue({ items: [], total: 0 });
});

describe('loadAccountUsages', () => {
	it('le compte lié, le compte de frais d’un prestataire, une règle et un article', async () => {
		api.banks.mockResolvedValue([
			bank('Banque A', { journalAccountId: 7 }),
			bank('PayPal', { paypal: { account: 'x', feeAccountId: 7 } }),
			bank('Banque B', { journalAccountId: 8 }),
			bank('Banque C', { journalAccountId: 7, closedOn: '2026-09-30' }),
		]);
		api.rules.mockResolvedValue({
			items: [
				{ label: 'Loyer', counterpartyAccountId: 7 },
				{ label: 'Autre', counterpartyAccountId: 8 },
			],
			total: 2,
		});
		api.products.mockResolvedValue({
			items: [
				{ name: 'Conseil', defaultRevenueAccountId: 7 },
				{ name: 'Sans compte', defaultRevenueAccountId: null },
			],
			total: 2,
		});
		expect(await loadAccountUsages(compte)).toEqual({
			bankAccounts: ['Banque A', 'PayPal'],
			closedBankAccounts: ['Banque C'],
			rules: ['Loyer'],
			products: ['Conseil'],
			incomplete: false,
		});
		expect(api.rules).toHaveBeenCalledWith(1, 200, true);
		// Un compte clos se rouvre : il est lu ; un compte archivé, non.
		expect(api.banks).toHaveBeenCalledWith(false, true);
	});

	it('le catalogue se lit page par page, même pour un compte devenu charge', async () => {
		api.products.mockImplementation(async ({ offset }: { offset: number }) => ({
			items: [{ name: `P${offset}`, defaultRevenueAccountId: 7 }],
			total: 150,
		}));
		const devenuCharge = { id: 7, accountType: 'Expense' };
		expect((await loadAccountUsages(devenuCharge)).products).toEqual(['P0', 'P100']);
	});

	it('une lecture en échec : les autres restent, et la liste se dit incomplète', async () => {
		api.banks.mockResolvedValue([bank('Banque A', { journalAccountId: 7 })]);
		api.rules.mockRejectedValue(new Error('réseau'));
		expect(await loadAccountUsages(compte)).toEqual({
			bankAccounts: ['Banque A'],
			closedBankAccounts: [],
			rules: [],
			products: [],
			incomplete: true,
		});
	});
});
