// Story 28-2 (#520, AC9 — A3 et `handleDelete`) — la liste des profils
// bancaires affiche le message d'un refus, sans préfixe ni « [object Object] » ;
// un refus de suppression est notifié, et la liste reste affichée.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

const { listMock, deleteMock, notifyErrorMock } = vi.hoisted(() => ({
	listMock: vi.fn(),
	deleteMock: vi.fn(),
	notifyErrorMock: vi.fn(),
}));

vi.mock('./bank-profile.api', () => ({
	listBankProfiles: (...a: unknown[]) => listMock(...a),
	deleteBankProfile: (id: number) => deleteMock(id),
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: notifyErrorMock }));

import BankProfileList from './BankProfileList.svelte';

const PROFIL = {
	id: 3,
	bankName: 'Banque Test',
	filenamePattern: null,
	encoding: null,
};

describe('BankProfileList — erreurs (Story 28-2, A3)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		vi.spyOn(console, 'error').mockImplementation(() => {});
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('chargement refusé par une ApiError → son message, sans préfixe', async () => {
		listMock.mockRejectedValue({ code: 'FORBIDDEN', message: 'Accès refusé.', status: 403 });
		const { findByText, container } = render(BankProfileList, { canWrite: true });
		expect(await findByText('Accès refusé.')).toBeTruthy();
		expect(container.textContent).not.toContain('[object Object]');
		expect(container.textContent).not.toContain('Erreur chargement profils');
	});

	it('chargement en échec imprévu → le générique', async () => {
		listMock.mockRejectedValue(new Error('boom'));
		const { findByText, container } = render(BankProfileList, { canWrite: true });
		expect(await findByText('Erreur inattendue.')).toBeTruthy();
		expect(container.textContent).not.toContain('boom');
	});

	it('suppression refusée → notifyError avec le message, la liste reste affichée', async () => {
		listMock.mockResolvedValue({ items: [PROFIL], total: 1 });
		deleteMock.mockRejectedValue({ code: 'CONFLICT', message: 'Profil utilisé par un import.', status: 409 });
		// jsdom n'implémente pas `window.confirm` (patron `RulesList.test.ts`).
		vi.stubGlobal('confirm', () => true);
		const { findByTestId, findAllByTestId } = render(BankProfileList, { canWrite: true });
		await fireEvent.click(await findByTestId('bank-import-profile-delete-button'));
		await vi.waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith('Profil utilisé par un import.'));
		expect(deleteMock).toHaveBeenCalledWith(3);
		expect(await findAllByTestId('bank-import-profile-list-row')).toHaveLength(1);
	});
});

// Story 108-3 (#2112, D-orch-3) — sans droit d'écriture : pas de *Supprimer*, mais *Éditer* (lecture du détail) et la colonne restent.
describe('BankProfileList — canWrite (Story 108-3, #2112)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		listMock.mockResolvedValue({ items: [PROFIL, { ...PROFIL, id: 4 }], total: 2 });
	});
	afterEach(() => cleanup());

	it('canWrite true : Éditer et Supprimer sur chaque ligne, 4 colonnes (M4)', async () => {
		const { findAllByTestId, container } = render(BankProfileList, { canWrite: true });
		expect((await findAllByTestId('bank-import-profile-edit-link')).length).toBe(2);
		expect(container.querySelectorAll('[data-testid="bank-import-profile-delete-button"]').length).toBe(2);
		expect(container.querySelectorAll('thead th').length).toBe(4);
		for (const tr of container.querySelectorAll('tbody tr')) expect(tr.querySelectorAll('td').length).toBe(4);
	});

	it('canWrite false : Éditer présent (sonde), Supprimer absent, 4 colonnes (M4, M19)', async () => {
		const { findAllByTestId, container } = render(BankProfileList, { canWrite: false });
		expect((await findAllByTestId('bank-import-profile-edit-link')).length).toBe(2);
		expect(container.querySelectorAll('[data-testid="bank-import-profile-delete-button"]').length).toBe(0);
		expect(container.querySelectorAll('thead th').length).toBe(4);
		for (const tr of container.querySelectorAll('tbody tr')) expect(tr.querySelectorAll('td').length).toBe(4);
	});
});

// #2326 — la liste s'arrêtait au cinquantième profil sans le dire.
describe('BankProfileList — pages (#2326)', () => {
	const page = (premier: number, total: number) => ({ items: [{ ...PROFIL, id: premier, bankName: `Banque ${premier}` }], total });
	const tid = (id: string) => document.querySelector<HTMLButtonElement>(`[data-testid="${id}"]`);
	beforeEach(() => {
		vi.resetAllMocks();
		vi.stubGlobal('confirm', () => true);
	});
	afterEach(() => {
		cleanup();
		vi.unstubAllGlobals();
	});

	it('le cinquante et unième profil s’atteint par Suivant', async () => {
		listMock.mockResolvedValueOnce(page(1, 51)).mockResolvedValueOnce(page(51, 51));
		const { findByText } = render(BankProfileList, { canWrite: true });
		await findByText('Banque 1');
		expect(tid('bank-profiles-count')?.textContent).toContain('profils');
		await fireEvent.click(tid('bank-profiles-next')!);
		await findByText('Banque 51');
		expect(listMock.mock.calls).toEqual([[1, 50], [2, 50]]);
	});

	it('une page refusée se notifie, la page affichée reste', async () => {
		listMock.mockResolvedValueOnce(page(1, 51)).mockRejectedValueOnce({ code: 'X', message: 'Refus.', status: 500 });
		const { findByText } = render(BankProfileList, { canWrite: true });
		await findByText('Banque 1');
		await fireEvent.click(tid('bank-profiles-next')!);
		await vi.waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith('Refus.'));
		expect(await findByText('Banque 1')).toBeTruthy();
		expect(tid('bank-profiles-prev')!.disabled).toBe(true);
	});

	it('la dernière page vidée par une suppression : la précédente se lit', async () => {
		listMock
			.mockResolvedValueOnce(page(1, 51))
			.mockResolvedValueOnce(page(51, 51))
			.mockResolvedValueOnce({ items: [], total: 50 })
			.mockResolvedValueOnce(page(1, 50));
		const { findByText } = render(BankProfileList, { canWrite: true });
		await findByText('Banque 1');
		await fireEvent.click(tid('bank-profiles-next')!);
		await findByText('Banque 51');
		await fireEvent.click(tid('bank-import-profile-delete-button')!);
		await findByText('Banque 1');
		expect(listMock.mock.calls.map((c) => c[0])).toEqual([1, 2, 2, 1]);
	});

	it('relecture refusée après une suppression : la ligne part, le reste demeure, et l’avis dit que le profil est supprimé', async () => {
		const deux = { items: [page(1, 51).items[0], page(2, 51).items[0]], total: 51 };
		listMock.mockResolvedValueOnce(deux).mockRejectedValueOnce({ code: 'X', message: 'Refus.', status: 500 });
		const { findByText, queryByText } = render(BankProfileList, { canWrite: true });
		await findByText('Banque 1');
		await fireEvent.click(tid('bank-import-profile-delete-button')!);
		await vi.waitFor(() => expect(notifyErrorMock).toHaveBeenCalledTimes(1));
		expect(notifyErrorMock.mock.calls[0][0]).toContain('Le profil est supprimé');
		await findByText('Banque 2');
		expect(queryByText('Banque 1')).toBeNull();
		expect(tid('bank-profiles-count')?.textContent).toContain('50');
	});

	it('dernière page vidée et relecture refusée : la pagination reste, pas « aucun profil »', async () => {
		listMock
			.mockResolvedValueOnce(page(1, 51))
			.mockResolvedValueOnce(page(51, 51))
			.mockRejectedValueOnce({ code: 'X', message: 'Refus.', status: 500 });
		const { findByText, queryByText } = render(BankProfileList, { canWrite: true });
		await findByText('Banque 1');
		await fireEvent.click(tid('bank-profiles-next')!);
		await findByText('Banque 51');
		await fireEvent.click(tid('bank-import-profile-delete-button')!);
		await vi.waitFor(() => expect(notifyErrorMock).toHaveBeenCalledTimes(1));
		expect(queryByText('Banque 51')).toBeNull();
		expect(queryByText('Aucun profil bancaire configuré.')).toBeNull();
		expect(tid('bank-profiles-prev')!.disabled).toBe(false);
	});

	it('l’échec d’une lecture dépassée ne se dit pas', async () => {
		let refuser!: (e: unknown) => void;
		listMock
			.mockResolvedValueOnce(page(1, 51))
			.mockReturnValueOnce(new Promise((_, ko) => (refuser = ko)))
			.mockResolvedValueOnce(page(51, 51));
		const { findByText } = render(BankProfileList, { canWrite: true });
		await findByText('Banque 1');
		await fireEvent.click(tid('bank-profiles-next')!);
		await fireEvent.click(tid('bank-profiles-next')!);
		await findByText('Banque 51');
		refuser({ code: 'X', message: 'Refus.', status: 500 });
		await new Promise((r) => setTimeout(r, 0));
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});
});
