/** #2327 : la liste des règles s'arrêtait à la deux centième sans le dire ; elle se parcourt par pages de cinquante. */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));
const listRulesMock = vi.hoisted(() => vi.fn());
const updateRuleMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/reconciliation/rules/rules.api', () => ({
	listRules: (...a: unknown[]) => listRulesMock(...a),
	createRule: vi.fn(),
	updateRule: (...a: unknown[]) => updateRuleMock(...a),
	deleteRule: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: async () => [] }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/fiscal-years/fiscal-years.api')>()),
	listFiscalYears: vi.fn(async () => []),
}));

import Page from './+page.svelte';

const page = (id: number, total = 201) => ({
	items: [
		{ id, label: `Règle ${id}`, matchType: 'iban_exact', matchValue: 'X', counterpartyAccountId: 10, priority: 1, active: true, appliedCount: 0, version: 1 },
	],
	total,
});
const tid = (id: string) => document.querySelector<HTMLButtonElement>(`[data-testid="${id}"]`);

beforeEach(() => {
	listRulesMock.mockReset();
	updateRuleMock.mockReset().mockResolvedValue({});
});
afterEach(() => cleanup());

describe('règles d’affectation — pages (#2327)', () => {
	it('dit le total et passe à la page suivante', async () => {
		listRulesMock.mockResolvedValueOnce(page(1)).mockResolvedValueOnce(page(51));
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		expect(tid('rules-count')?.textContent).toBe('201 règles');
		await fireEvent.click(tid('rules-next')!);
		await findByTestId('rule-row-51');
		expect(listRulesMock.mock.calls).toEqual([[1, 50], [2, 50]]);
	});

	it('une règle désactivée page deux : la page deux se relit', async () => {
		listRulesMock.mockResolvedValueOnce(page(1)).mockResolvedValue(page(51));
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('rules-next')!);
		await findByTestId('rule-row-51');
		await fireEvent.click(tid('toggle-active-button-51')!);
		await vi.waitFor(() => expect(listRulesMock).toHaveBeenCalledTimes(3));
		expect(listRulesMock).toHaveBeenLastCalledWith(2, 50);
	});

	it('une page refusée se dit, la page affichée reste', async () => {
		listRulesMock.mockResolvedValueOnce(page(1)).mockRejectedValueOnce({ code: 'X', status: 500, message: 'Refus.' });
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('rules-next')!);
		expect((await findByTestId('rules-page-error')).textContent).toBe('Refus.');
		expect(tid('rule-row-1')).not.toBeNull();
	});

	it('l’échec d’une lecture dépassée ne se dit pas', async () => {
		let refuser!: (e: unknown) => void;
		listRulesMock
			.mockResolvedValueOnce(page(1))
			.mockReturnValueOnce(new Promise((_, ko) => (refuser = ko)))
			.mockResolvedValueOnce(page(51));
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('rules-next')!);
		await fireEvent.click(tid('rules-next')!);
		await findByTestId('rule-row-51');
		refuser({ code: 'X', status: 500, message: 'Refus.' });
		await new Promise((r) => setTimeout(r, 0));
		expect(tid('rules-page-error')).toBeNull();
	});
});
