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
const deleteRuleMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/reconciliation/rules/rules.api', () => ({
	listRules: (...a: unknown[]) => listRulesMock(...a),
	createRule: vi.fn(),
	updateRule: (...a: unknown[]) => updateRuleMock(...a),
	deleteRule: (...a: unknown[]) => deleteRuleMock(...a),
}));
const fetchAccountsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: () => fetchAccountsMock() }));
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
	fetchAccountsMock.mockReset().mockResolvedValue([]);
	updateRuleMock.mockReset().mockResolvedValue({});
	deleteRuleMock.mockReset().mockResolvedValue(undefined);
	// jsdom n'implémente pas `window.confirm`.
	vi.stubGlobal('confirm', () => true);
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
});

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

describe('règles d’affectation — archiver', () => {
	it('relecture refusée : la règle est montrée archivée, et le message dit qu’elle l’est (mutations : motif brut, règle laissée active)', async () => {
		listRulesMock.mockResolvedValueOnce(page(1)).mockRejectedValueOnce({ code: 'X', status: 500, message: 'Refus.' });
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('delete-button-1')!);
		const message = (await findByTestId('rules-page-error')).textContent;
		expect(message).toContain('La règle est archivée');
		expect(message).not.toContain('Refus.');
		expect(tid('rule-row-1')?.textContent).toContain('Archivée');
		expect(tid('delete-button-1')).toBeNull();
		// *Réactiver* part à la version que l'archivage a posée.
		await fireEvent.click(tid('toggle-active-button-1')!);
		expect(updateRuleMock).toHaveBeenCalledWith(1, { expectedVersion: 2, active: true });
	});

	it('archivage refusé : le motif du serveur, la règle reste active, sans relecture', async () => {
		listRulesMock.mockResolvedValueOnce(page(1));
		deleteRuleMock.mockRejectedValueOnce({ code: 'X', status: 404, message: 'Règle introuvable.' });
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('delete-button-1')!);
		expect((await findByTestId('rules-list-error')).textContent).toBe('Règle introuvable.');
		expect(tid('delete-button-1')).not.toBeNull();
		expect(listRulesMock).toHaveBeenCalledTimes(1);
	});

	it('page deux : la même page se relit, la règle archivée reste à l’écran', async () => {
		listRulesMock.mockResolvedValueOnce(page(1)).mockResolvedValue(page(51));
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('rules-next')!);
		await findByTestId('rule-row-51');
		await fireEvent.click(tid('delete-button-51')!);
		await vi.waitFor(() => expect(listRulesMock).toHaveBeenCalledTimes(3));
		expect(listRulesMock).toHaveBeenLastCalledWith(2, 50);
		expect(tid('rules-page-error')).toBeNull();
	});
});

describe('règles d’affectation — désactiver et réactiver', () => {
	it.each([
		['désactiver', true, 'La règle est archivée', 'Archivée'],
		['réactiver', false, 'La règle est de nouveau active', 'Active'],
	])('%s, relecture refusée : l’état neuf se montre, et le message le dit (mutations : motif brut, ancien état laissé)', async (_geste, avant, attendu, etat) => {
		const p = page(1);
		p.items[0].active = avant;
		listRulesMock.mockResolvedValueOnce(p).mockRejectedValueOnce({ code: 'X', status: 500, message: 'Refus.' });
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('toggle-active-button-1')!);
		const message = (await findByTestId('rules-page-error')).textContent;
		expect(message).toContain(attendu);
		expect(message).not.toContain('Refus.');
		expect(tid('rule-row-1')?.textContent).toContain(etat);
		expect(tid('delete-button-1') !== null).toBe(!avant);
		// Le geste suivant part à la version que le premier a posée.
		await fireEvent.click(tid('toggle-active-button-1')!);
		expect(updateRuleMock).toHaveBeenLastCalledWith(1, { expectedVersion: 2, active: avant });
	});
});

describe('règles d’affectation — ce qui manque reste dit d’une page à l’autre', () => {
	const PANNE = { code: 'X', status: 500, message: 'Comptes illisibles.' };

	it.each(['page suivante', 'archivage'])('comptes en échec, puis %s : l’avis reste et *Modifier* reste grisé ; *Réessayer* lit les comptes (mutation : l’avis effacé sans relire les comptes)', async (geste) => {
		listRulesMock.mockResolvedValueOnce(page(1)).mockResolvedValue(page(51));
		fetchAccountsMock.mockRejectedValueOnce(PANNE);
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		expect((await findByTestId('rules-page-error')).textContent).toBe('Comptes illisibles.');
		await fireEvent.click(tid(geste === 'archivage' ? 'delete-button-1' : 'rules-next')!);
		await findByTestId('rule-row-51');
		expect(tid('rules-page-error')?.textContent).toBe('Comptes illisibles.');
		expect(tid('edit-button-51')!.disabled).toBe(true);
		await fireEvent.click(tid('rules-retry')!);
		await vi.waitFor(() => expect(tid('rules-page-error')).toBeNull());
		expect(tid('edit-button-51')!.disabled).toBe(false);
	});

	it('page suivante pendant une relecture : *Modifier* reste grisé jusqu’à la page lue (mutation : l’état périmé levé par la relecture dépassée)', async () => {
		let relire!: (v: unknown) => void;
		let lire!: (v: unknown) => void;
		listRulesMock
			.mockResolvedValueOnce(page(1))
			.mockReturnValueOnce(new Promise((ok) => (relire = ok)))
			.mockReturnValueOnce(new Promise((ok) => (lire = ok)));
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('edit-button-1'));
		await fireEvent.click(await findByTestId('rule-form-cancel'));
		await fireEvent.click(tid('rules-next')!);
		relire(page(1));
		await new Promise((r) => setTimeout(r, 0));
		expect(tid('rule-row-1')).not.toBeNull();
		expect(tid('edit-button-1')!.disabled).toBe(true);
		lire(page(51));
		await findByTestId('rule-row-51');
		expect(tid('edit-button-51')!.disabled).toBe(false);
	});

	it('page suivante refusée : la page affichée est juste, *Modifier* reste actif', async () => {
		listRulesMock.mockResolvedValueOnce(page(1)).mockRejectedValueOnce({ code: 'X', status: 500, message: 'Refus.' });
		const { findByTestId } = render(Page);
		await findByTestId('rule-row-1');
		await fireEvent.click(tid('rules-next')!);
		await findByTestId('rules-page-error');
		expect(tid('edit-button-1')!.disabled).toBe(false);
	});
});
