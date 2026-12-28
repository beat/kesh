/**
 * *Paramètres TVA* : la saisie envoyée est celle qui a été confirmée — #2328.
 *
 * L'enregistrement part en deux appels, la simulation puis le réel. Fermer la fenêtre, ou en ouvrir
 * une autre, entre les deux faisait dire « enregistrés » sans rien enregistrer, ou supprimait une
 * autre ligne sans confirmation.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const { api, toast } = vi.hoisted(() => ({
	api: {
		getVatSettings: vi.fn(),
		getVatStatus: vi.fn(),
		createRegistration: vi.fn(),
		updateRegistration: vi.fn(),
		deleteRegistration: vi.fn(),
		putYear: vi.fn(),
		deleteYear: vi.fn(),
	},
	toast: { success: vi.fn(), error: vi.fn() },
}));
vi.mock('./vat-settings.api', () => api);
vi.mock('svelte-sonner', () => ({ toast }));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: vi.fn(async () => ({ company: { ideNumber: null } })),
}));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({
	listVatActivities: vi.fn(async () => []),
	listNetRates: vi.fn(async () => []),
	getVatActivityShares: vi.fn(async () => []),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn(async () => []) }));

import { verifierRetenue } from '$lib/features/reconciliation/close-gestures.test-helper';
import VatSettingsScreen from './VatSettingsScreen.svelte';

const annee = (year: number) => ({
	year,
	method: 'effective',
	periodicity: 'quarterly',
	consideration: 'agreed',
	receivedAuthorizedOn: null,
	afcReference: null,
	pricesIncludeVat: false,
	roundPayableTo5ct: false,
	version: 0,
	registration: 'full',
});

beforeEach(() => {
	vi.clearAllMocks();
	api.getVatSettings.mockResolvedValue({
		registrations: [
			{
				id: 1,
				registeredFrom: '2031-01-01',
				registeredTo: null,
				vatNumber: 'CHE109322551',
				vatNumberFormatted: 'CHE-109.322.551',
				version: 0,
			},
		],
		years: [annee(2031), annee(2032)],
		rules: {
			periodicitiesByMethod: { effective: ['monthly', 'quarterly', 'yearly'], net_tax_rate: ['yearly'], flat_rate: ['yearly'] },
			flatRateAllowed: false,
		},
	});
	api.getVatStatus.mockResolvedValue({ date: '2031-06-15', subject: false, reason: 'not_registered', registration: null, setting: null });
});
afterEach(() => cleanup());

/** Un premier appel (la simulation) qui attend, puis des réponses sans avertissement. */
function simulationEnVol(mock: ReturnType<typeof vi.fn>) {
	let repondre: (v: unknown) => void = () => {};
	mock.mockReturnValueOnce(new Promise((ok) => (repondre = ok))).mockResolvedValue({ warnings: [] });
	return () => repondre({ warnings: [] });
}

describe('Paramètres TVA — pendant l’envoi (#2328)', () => {
	it('inscription : rien ne ferme la fenêtre pendant la simulation ; « enregistrés » suit l’appel réel (mutation : une propriété retirée)', async () => {
		const repondre = simulationEnVol(api.updateRegistration);
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-registration-edit'));
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await verifierRetenue(() => screen.queryByTestId('vat-settings-dialog'), screen.getByTestId('vat-settings-cancel'));
		repondre();
		await waitFor(() => expect(toast.success).toHaveBeenCalledTimes(1));
		expect(api.updateRegistration.mock.calls.map((c) => c[2])).toEqual([true, false]);
	});

	it.each(['simulation', 'appel réel'])('année, %s : Échap dans un champ ne ferme pas le panneau ; champs et boutons grisés, le refus s’y lit (mutations : garde d’Échap, `fieldset`)', async (appel) => {
		let refuser: (e: unknown) => void = () => {};
		const enVol = new Promise((_, rej) => (refuser = rej));
		if (appel === 'appel réel') api.putYear.mockResolvedValueOnce({ warnings: [] });
		api.putYear.mockReturnValueOnce(enVol);
		render(VatSettingsScreen);
		await fireEvent.click((await screen.findAllByTestId('vat-settings-year-edit'))[0]);
		const champ = screen.getByTestId('vat-settings-year-periodicity-select');
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(appel === 'simulation' ? 1 : 2));
		await fireEvent.keyDown(champ, { key: 'Escape' });
		const panneau = screen.getByTestId('vat-settings-year-panel');
		expect(champ.matches(':disabled')).toBe(true);
		for (const b of screen.getAllByTestId('vat-settings-year-delete'))
			expect((b as HTMLButtonElement).disabled).toBe(true);
		refuser({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' });
		await waitFor(() => expect(panneau.textContent).toContain('Refus du serveur.'));
		expect(champ.matches(':disabled')).toBe(false);
		await fireEvent.keyDown(champ, { key: 'Escape' });
		expect(screen.queryByTestId('vat-settings-year-panel')).toBeNull();
		expect(toast.success).not.toHaveBeenCalled();
	});

	it('inscription : les champs sont grisés pendant l’envoi (mutation : `fieldset` retiré)', async () => {
		const repondre = simulationEnVol(api.updateRegistration);
		render(VatSettingsScreen);
		await fireEvent.click(await screen.findByTestId('vat-settings-registration-edit'));
		const champ = screen.getByTestId('vat-settings-registration-number');
		expect(champ.matches(':disabled')).toBe(false);
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		expect(champ.matches(':disabled')).toBe(true);
		repondre();
		await waitFor(() => expect(toast.success).toHaveBeenCalledTimes(1));
	});

	it('année : *Supprimer* une autre ligne est grisé pendant la simulation, l’année s’enregistre (mutation : boutons laissés actifs)', async () => {
		const repondre = simulationEnVol(api.putYear);
		render(VatSettingsScreen);
		await fireEvent.click((await screen.findAllByTestId('vat-settings-year-edit'))[0]);
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		for (const id of ['registration-new', 'registration-edit', 'registration-delete', 'year-new', 'year-edit', 'year-delete'])
			for (const b of screen.getAllByTestId(`vat-settings-${id}`))
				expect((b as HTMLButtonElement).disabled, id).toBe(true);
		repondre();
		await waitFor(() => expect(toast.success).toHaveBeenCalledTimes(1));
		expect(api.putYear.mock.calls.map((c) => [c[0], c[2]])).toEqual([[2031, true], [2031, false]]);
	});

	it('une autre saisie ouverte malgré tout pendant la simulation : ni suppression, ni enregistrement, ni « enregistrés » (mutation : réponse non ignorée)', async () => {
		const repondre = simulationEnVol(api.putYear);
		render(VatSettingsScreen);
		await fireEvent.click((await screen.findAllByTestId('vat-settings-year-edit'))[0]);
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		// `fireEvent` atteint le gestionnaire d'un bouton grisé, ce qu'un vrai clic ne fait pas.
		await fireEvent.click(screen.getAllByTestId('vat-settings-year-delete')[1]);
		repondre();
		await waitFor(() =>
			expect((screen.getByTestId('vat-settings-submit') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(api.deleteYear).not.toHaveBeenCalled();
		expect(api.putYear).toHaveBeenCalledTimes(1);
		expect(toast.success).not.toHaveBeenCalled();
	});

	it('année : la saisie changée pendant la simulation ne part pas ; le réel est ce qui a été simulé (mutation : corps relu au second appel)', async () => {
		const repondre = simulationEnVol(api.putYear);
		render(VatSettingsScreen);
		await fireEvent.click((await screen.findAllByTestId('vat-settings-year-edit'))[0]);
		await fireEvent.click(screen.getByTestId('vat-settings-submit'));
		await fireEvent.change(screen.getByTestId('vat-settings-year-periodicity-select'), { target: { value: 'monthly' } });
		repondre();
		await waitFor(() => expect(api.putYear).toHaveBeenCalledTimes(2));
		expect(api.putYear.mock.calls[1][1]).toEqual(api.putYear.mock.calls[0][1]);
	});
});
