// #1706 — le plan comptable nomme les groupes d'avant les refus de la v0.20.0.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from './accounts.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
const banks = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: (a?: boolean, c?: boolean) => banks.list(a, c),
}));

import AccountPlanAnomalies from './AccountPlanAnomalies.svelte';

function acc(id: number, number: string, extra: Partial<AccountResponse> = {}): AccountResponse {
	return { id, number, name: `Compte ${number}`, parentId: null, active: true, postable: true, ...extra } as AccountResponse;
}
const SAIN = [acc(1, '10', { postable: false }), acc(2, '1000', { parentId: 1 })];
const lien = (journalAccountId: number) => ({ id: 7, bankName: 'Banque X', description: null, journalAccountId });

beforeEach(() => {
	vi.clearAllMocks();
	banks.list.mockResolvedValue([]);
});

describe('avis des groupes à corriger (#1706)', () => {
	it('un plan sain ne montre rien, même si un sous-compte est lié à une banque', async () => {
		banks.list.mockResolvedValue([lien(2)]);
		render(AccountPlanAnomalies, { accounts: SAIN });
		await waitFor(() => expect(banks.list).toHaveBeenCalledWith(true, true));
		await new Promise((r) => setTimeout(r));
		expect(screen.queryByTestId('accounts-plan-anomalies')).toBeNull();
	});

	it('nomme le groupe lié à un compte bancaire, avec ce compte', async () => {
		banks.list.mockResolvedValue([lien(1)]);
		render(AccountPlanAnomalies, { accounts: SAIN });
		const avis = await screen.findByTestId('accounts-plan-anomalies');
		expect(avis.textContent).toContain('10 Compte 10 est employé par le compte bancaire « Banque X », comme compte lié ou compte de frais. Déplacez ses sous-comptes');
		expect(screen.getAllByTestId('accounts-plan-anomaly')).toHaveLength(1);
	});

	it('nomme de même le groupe employé comme compte de frais', async () => {
		banks.list.mockResolvedValue([{ ...lien(2), stripe: { feeAccountId: 1 } }]);
		render(AccountPlanAnomalies, { accounts: SAIN });
		expect((await screen.findByTestId('accounts-plan-anomaly')).textContent).toContain('compte lié ou compte de frais');
	});

	it('nomme le groupe resté postable, même si les comptes bancaires ne se lisent pas', async () => {
		banks.list.mockRejectedValue(new Error('réseau'));
		render(AccountPlanAnomalies, { accounts: [acc(1, '10'), acc(2, '1000', { parentId: 1 })] });
		expect((await screen.findByTestId('accounts-plan-anomalies')).textContent).toContain('10 Compte 10 est resté postable');
	});

	it('un sous-compte archivé ne fait pas un groupe', async () => {
		render(AccountPlanAnomalies, { accounts: [acc(1, '10'), acc(2, '1000', { parentId: 1, active: false })] });
		await waitFor(() => expect(banks.list).toHaveBeenCalled());
		expect(screen.queryByTestId('accounts-plan-anomalies')).toBeNull();
	});
});
