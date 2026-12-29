// Story 15-5b (AC14, choix C14) — test Vitest de la page des règles
// d'affectation : un échec de chargement rejeté en `ApiError` (objet simple,
// pas une instance d'`Error`) s'affiche par son message, non par
// « [object Object] ».
//
// ⛔ `isApiError` n'est PAS mocké — il exige `code` ET `status`.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));

const listRulesMock = vi.fn();
const updateRuleMock = vi.fn();
vi.mock('$lib/features/reconciliation/rules/rules.api', () => ({
	listRules: (...args: unknown[]) => listRulesMock(...args),
	createRule: vi.fn(),
	updateRule: (...args: unknown[]) => updateRuleMock(...args),
	deleteRule: vi.fn(),
}));

const fetchAccountsMock = vi.fn();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: () => fetchAccountsMock(),
}));

import Page from './+page.svelte';

describe('page des règles — échec de chargement lisible (Story 15-5b, AC14)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it("affiche le message d'un ApiError, pas « [object Object] »", async () => {
		listRulesMock.mockRejectedValueOnce({
			code: 'FORBIDDEN',
			status: 403,
			message: 'Accès refusé.',
		});
		fetchAccountsMock.mockResolvedValueOnce([]);
		const { findByTestId } = render(Page);
		const error = await findByTestId('rules-page-error');
		expect(error.textContent).toBe('Accès refusé.');
	});
});

// #1373 — une version périmée ne boucle pas : la liste se relit, et le geste suivant part à la version relue.
describe('page des règles — règle changée entre-temps, réponse perdue (#1373)', () => {
	const regle = (version: number) => ({
		id: 1,
		label: 'Loyer',
		matchType: 'counterparty_contains',
		matchValue: 'GERANCE',
		counterpartyAccountId: 10,
		priority: 100,
		active: true,
		defaultProjectId: null,
		providerType: null,
		counterpartyEmail: null,
		direction: null,
		appliedCount: 0,
		lastAppliedAt: null,
		version,
		createdAt: '2026-10-08T00:00:00',
		updatedAt: '2026-10-08T00:00:00',
	});
	const conflit = { code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'Règle modifiée entre-temps.' };
	const perdue = { code: 'NETWORK_ERROR', status: 0, message: 'Connexion perdue.' };

	beforeEach(() => {
		vi.resetAllMocks();
		fetchAccountsMock.mockResolvedValue([]);
		listRulesMock.mockResolvedValueOnce({ items: [regle(3)] }).mockResolvedValue({ items: [regle(4)] });
	});

	it.each([
		['409 de version', conflit],
		['réponse perdue', perdue],
	])('désactiver, %s : le message reste, la liste se relit, le geste suivant part à la version 4 (mutations : relecture retirée, liste démontée pendant la relecture)', async (_nom, rejet) => {
		updateRuleMock.mockRejectedValueOnce(rejet).mockResolvedValue(undefined);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-active-button-1'));
		await waitFor(() => expect(listRulesMock).toHaveBeenCalledTimes(2));
		await waitFor(() =>
			expect((r.getByTestId('toggle-active-button-1') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(r.getByTestId('rules-list-error').textContent).toBe(rejet.message);
		await fireEvent.click(r.getByTestId('toggle-active-button-1'));
		await waitFor(() => expect(updateRuleMock).toHaveBeenCalledTimes(2));
		expect(updateRuleMock.mock.calls[1][1]).toEqual({ expectedVersion: 4, active: false });
	});

	it('refus certain (400) : le message, sans relecture', async () => {
		updateRuleMock.mockRejectedValueOnce({ code: 'ACCOUNT_NOT_POSTABLE', status: 400, message: 'Refusé.' });
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-active-button-1'));
		expect((await r.findByTestId('rules-list-error')).textContent).toBe('Refusé.');
		expect(listRulesMock).toHaveBeenCalledTimes(1);
	});

	it('modifier : après *Annuler*, la règle rouverte part à la version relue (mutation : relecture retirée de l’annulation)', async () => {
		updateRuleMock.mockRejectedValueOnce(conflit).mockResolvedValue(undefined);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('edit-button-1'));
		await fireEvent.submit(await r.findByTestId('rule-form-modal'));
		expect((await r.findByTestId('rule-form-error')).textContent).toContain('modifiée entre-temps');
		await fireEvent.click(r.getByTestId('rule-form-cancel'));
		await waitFor(() => expect(listRulesMock).toHaveBeenCalledTimes(2));
		await new Promise((done) => setTimeout(done, 0));
		await fireEvent.click(await r.findByTestId('edit-button-1'));
		await fireEvent.submit(await r.findByTestId('rule-form-modal'));
		await waitFor(() => expect(updateRuleMock).toHaveBeenCalledTimes(2));
		expect(updateRuleMock.mock.calls[1][1]).toMatchObject({ expectedVersion: 4 });
	});

	it.each(['aboutit', 'échoue'])('modifier : *Modifier* reste grisé jusqu’à la version relue ; la relecture %s (mutation : bouton laissé actif)', async (issue) => {
		let finir: (v: unknown) => void = () => {};
		let echouer: (e: unknown) => void = () => {};
		listRulesMock.mockReset();
		listRulesMock
			.mockResolvedValueOnce({ items: [regle(3)] })
			.mockReturnValueOnce(new Promise((ok, ko) => ((finir = ok), (echouer = ko))));
		const r = render(Page);
		const bouton = () => r.getByTestId('edit-button-1') as HTMLButtonElement;
		await fireEvent.click(await r.findByTestId('edit-button-1'));
		await fireEvent.click(await r.findByTestId('rule-form-cancel'));
		await waitFor(() => expect(listRulesMock).toHaveBeenCalledTimes(2));
		expect(bouton().disabled).toBe(true);
		if (issue === 'aboutit') {
			finir({ items: [regle(4)] });
			await waitFor(() => expect(bouton().disabled).toBe(false));
		} else {
			echouer(perdue);
			expect((await r.findByTestId('rules-page-error')).textContent).toBe('Connexion perdue.');
			expect(bouton().disabled).toBe(true);
			// L'issue est dite : *Réessayer* relit, et *Modifier* revient.
			listRulesMock.mockResolvedValueOnce({ items: [regle(4)] });
			await fireEvent.click(r.getByTestId('rules-retry'));
			await waitFor(() => expect(bouton().disabled).toBe(false));
			expect(r.queryByTestId('rules-page-error')).toBeNull();
		}
	});
});
