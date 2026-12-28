// #1047 — l'avis au changement de type d'un compte désigné aux paramètres de facturation.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import type { AccountResponse, AccountType } from './accounts.types';

const settings = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/invoices/invoices.api', () => ({ getInvoiceSettings: () => settings() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string>) =>
		fallback.replace('{ $settings }', args?.settings ?? ''),
}));

import AccountRetypeNotice from './AccountRetypeNotice.svelte';

const props = (type: AccountType) => ({
	account: { id: 1, accountType: 'Asset' } as AccountResponse,
	type,
	settingLabel: (code: string) => `libellé ${code}`,
});

describe('AccountRetypeNotice', () => {
	beforeEach(() => {
		settings.mockReset().mockResolvedValue({ defaultReceivableAccountId: 1 });
	});

	it('type inchangé : rien n’est lu ; type refusé : le réglage nommé ; retour : l’avis part', async () => {
		const { rerender } = render(AccountRetypeNotice, props('Asset'));
		expect(settings).not.toHaveBeenCalled();
		await rerender(props('Liability'));
		expect((await screen.findByTestId('account-retype-designated')).textContent).toContain(
			'libellé receivable',
		);
		await rerender(props('Asset'));
		expect(screen.queryByTestId('account-retype-designated')).toBeNull();
		await rerender(props('Expense'));
		expect(screen.getByTestId('account-retype-designated')).toBeTruthy();
		expect(settings).toHaveBeenCalledTimes(1);
	});

	it('un compte que rien ne désigne : aucun avis', async () => {
		settings.mockResolvedValue({ defaultReceivableAccountId: 2 });
		render(AccountRetypeNotice, props('Liability'));
		await waitFor(() => expect(settings).toHaveBeenCalled());
		expect(screen.queryByTestId('account-retype-designated')).toBeNull();
	});

	it('réglages illisibles : dit', async () => {
		settings.mockRejectedValue(new Error('réseau'));
		render(AccountRetypeNotice, props('Liability'));
		expect(await screen.findByTestId('account-retype-unknown')).toBeTruthy();
	});
});
