// #1484 — poser ou changer la devise d'un compte désigné par une règle : l'écran avertit.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
const rulesUsingMock = vi.hoisted(() => vi.fn<(id: number) => Promise<string[]>>());
vi.mock('./account-usages', () => ({ rulesUsing: rulesUsingMock }));

import AccountCurrencyRulesNotice from './AccountCurrencyRulesNotice.svelte';

const ID = 'account-currency-rules-notice';
const monter = (stored: string, selected: string) =>
	render(AccountCurrencyRulesNotice, { props: { accountId: 42, stored, selected } });

beforeEach(() => {
	rulesUsingMock.mockReset();
	rulesUsingMock.mockResolvedValue(['Hébergement', 'Boutique']);
});

describe('AccountCurrencyRulesNotice', () => {
	it.each([
		['', 'USD'],
		['USD', 'EUR'],
	])('de « %s » à « %s » : les règles sont nommées, avec la devise choisie', async (stored, selected) => {
		const r = monter(stored, selected);
		expect((await r.findByTestId(ID)).textContent?.trim()).toBe(
			`Règles d’affectation qui désignent ce compte : Hébergement, Boutique. Elles ne serviront plus qu’aux transactions en ${selected}.`,
		);
		expect(rulesUsingMock).toHaveBeenCalledWith(42);
	});

	it.each([
		['USD', 'USD'],
		['USD', ''],
		['', ''],
	])('de « %s » à « %s » : rien n’est lu ni dit', (stored, selected) => {
		const r = monter(stored, selected);
		expect(rulesUsingMock).not.toHaveBeenCalled();
		expect(r.queryByTestId(ID)).toBeNull();
	});

	it('aucune règle : rien à dire', async () => {
		rulesUsingMock.mockResolvedValue([]);
		const r = monter('', 'USD');
		await waitFor(() => expect(rulesUsingMock).toHaveBeenCalled());
		await Promise.resolve();
		expect(r.queryByTestId(ID)).toBeNull();
	});

	it('lecture en échec : l’avis le dit', async () => {
		rulesUsingMock.mockRejectedValue(new Error('réseau'));
		const r = monter('', 'USD');
		expect((await r.findByTestId(ID)).textContent).toContain('n’a pas pu lire les règles');
	});
});
