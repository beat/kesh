// Epic de solde, lot 1C (#1888) — les pages des prestataires au menu : comptes ni archivés ni
// clos, lecture en échec, lecture dépassée.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

const listMock = vi.fn();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({ listBankAccounts: () => listMock() }));

import { providerMenu } from './provider-menu.svelte';

const compte = (o: Partial<BankAccountSummary>) =>
	({ provider: null, archived: false, closedOn: null, ...o }) as BankAccountSummary;
const vus = () => (['paypal', 'wise', 'stripe'] as const).filter((p) => providerMenu.shows(p));

describe('providerMenu', () => {
	beforeEach(() => {
		providerMenu.clear();
		listMock.mockReset();
	});

	it('avant la lecture : aucune entrée ; après : celles des comptes ouverts', async () => {
		expect(vus()).toEqual([]);
		listMock.mockResolvedValue([compte({}), compte({ provider: 'wise' })]);
		await providerMenu.load();
		expect(vus()).toEqual(['wise']);
	});

	it('un compte archivé ou clos ne montre pas sa page, qui serait vide', () => {
		providerMenu.set([
			compte({ provider: 'paypal', archived: true }),
			compte({ provider: 'stripe', closedOn: '2020-12-31' }),
		]);
		expect(vus()).toEqual([]);
	});

	it('lecture en échec : les trois restent', async () => {
		const erreur = vi.spyOn(console, 'error').mockImplementation(() => {});
		listMock.mockRejectedValue(new Error('réseau'));
		await providerMenu.load();
		expect(vus()).toEqual(['paypal', 'wise', 'stripe']);
		erreur.mockRestore();
	});

	it('une lecture partie avant `set` ne l’emporte pas', async () => {
		let rendre: (v: BankAccountSummary[]) => void = () => {};
		listMock.mockReturnValue(new Promise((r) => (rendre = r)));
		const lecture = providerMenu.load();
		providerMenu.set([compte({ provider: 'paypal' })]);
		rendre([]);
		await lecture;
		expect(vus()).toEqual(['paypal']);
	});
});
