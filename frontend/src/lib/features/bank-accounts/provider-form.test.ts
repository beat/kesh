// Epic de solde, lot 1C (#1535, #1540, #1543, #1544) — le modèle des champs de prestataire du
// formulaire des comptes bancaires, seul.
import { describe, expect, it } from 'vitest';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountSummary } from './bank-accounts.api';
import { effectiveId, payoutChoice, type PayoutSituation } from './provider-form';

const seul = (id: number) => (x: number) => x === id;

describe('effectiveId', () => {
	it('le choix d’abord, à défaut la valeur enregistrée ; « Non configuré » est un choix', () => {
		expect(effectiveId(null, 4, true, () => true)).toBe(4);
		expect(effectiveId({ id: 6 }, 4, true, () => true)).toBe(6);
		expect(effectiveId({ id: null }, 4, true, () => true)).toBeNull();
	});
	it('non admise : la valeur enregistrée au compte du plan enregistré, rien ailleurs', () => {
		expect(effectiveId(null, 4, true, () => false)).toBe(4);
		expect(effectiveId(null, 4, false, () => false)).toBeNull();
		expect(effectiveId({ id: 6 }, 4, true, seul(4))).toBe(4);
		expect(effectiveId({ id: 6 }, 4, false, seul(4))).toBeNull();
	});
});

const CHF = { id: 20, currency: null } as unknown as AccountResponse;
const EUR = { id: 22, currency: 'EUR' } as unknown as AccountResponse;
const compte = (id: number, o: Partial<BankAccountSummary> = {}) =>
	({
		id,
		bankName: `Banque ${id}`,
		description: null,
		accountKind: 'bank',
		provider: null,
		archived: false,
		closedOn: null,
		journalAccountId: EUR.id,
		...o,
	}) as unknown as BankAccountSummary;

const situation = (o: Partial<PayoutSituation>): PayoutSituation => ({
	picked: null,
	stored: 4,
	atStoredLedger: true,
	bankAccounts: [compte(4), compte(6)],
	accounts: [CHF, EUR],
	ledgerCurrency: 'EUR',
	selfId: 2,
	...o,
});

describe('payoutChoice', () => {
	it('destination admise : dans la liste, aucune option à part', () => {
		const c = payoutChoice(situation({}));
		expect(c.value).toBe(4);
		expect(c.candidates.map((b) => b.id)).toEqual([4, 6]);
		expect(c.current).toBeNull();
	});
	it.each([
		['devenue compte Stripe', { provider: 'stripe' as const }],
		['compte du plan d’une autre devise', { journalAccountId: CHF.id }],
	])('%s : gardée, nommée « refused », encore offerte après un autre choix', (_nom, o) => {
		const bankAccounts = [compte(4, o), compte(6)];
		expect(payoutChoice(situation({ bankAccounts }))).toMatchObject({ value: 4, current: { kind: 'refused', id: 4 } });
		expect(payoutChoice(situation({ bankAccounts, picked: { id: 6 } }))).toMatchObject({
			value: 6,
			current: { kind: 'refused', id: 4 },
		});
		// Compte du plan changé : le serveur la rejugerait, elle n'est plus offerte.
		expect(payoutChoice(situation({ bankAccounts, atStoredLedger: false }))).toMatchObject({ value: null, current: null });
	});
	it('absente des comptes lus : jamais écartée, même compte du plan changé', () => {
		const bankAccounts = [compte(6)];
		for (const atStoredLedger of [true, false]) {
			expect(payoutChoice(situation({ bankAccounts, atStoredLedger }))).toMatchObject({
				value: 4,
				current: { kind: 'missing', id: 4 },
			});
		}
	});
	it('comptes du plan pas encore lus : rien ne s’écarte', () => {
		expect(payoutChoice(situation({ accounts: [], atStoredLedger: false })).value).toBe(4);
	});
	it('création : le choix écarté par la devise revient avec elle', () => {
		const s = { stored: null, atStoredLedger: false, picked: { id: 6 } };
		expect(payoutChoice(situation({ ...s, ledgerCurrency: null })).value).toBeNull();
		expect(payoutChoice(situation(s)).value).toBe(6);
	});
});
