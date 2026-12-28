/**
 * « Annuler le rapprochement » : la fenêtre attend la réponse — #2328.
 *
 * Un refus ne se lit que dans la fenêtre : fermée pendant l'envoi, elle le perdait.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';

vi.mock('./reconciliation.api', () => ({
	getReconciliationTransaction: vi.fn(),
	cancelReconciliation: vi.fn(),
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
}));

import * as api from './reconciliation.api';
import CancelReconciliationDialog from './CancelReconciliationDialog.svelte';
import { GESTES_DE_FERMETURE } from './close-gestures.test-helper';
import type { ReconciliationTransactionResponse } from './reconciliation.types';

const mockApi = vi.mocked(api);
const VUE = {
	id: 42,
	status: 'reconciled',
	kind: 'entry',
	cancellable: true,
	unlinkOnly: false,
	reversalDate: '2026-03-14',
	reversalFiscalYearName: '2026',
} as unknown as ReconciliationTransactionResponse;

beforeEach(() => {
	vi.clearAllMocks();
	mockApi.getReconciliationTransaction.mockResolvedValue(VUE);
});
afterEach(() => cleanup());

const croix = (fenetre: HTMLElement) => fenetre.querySelector('[data-slot="dialog-close"]');

async function monter() {
	const onClose = vi.fn();
	const r = render(CancelReconciliationDialog, {
		bankTransactionId: 42,
		open: true,
		onClose,
		onSuccess: vi.fn(),
	});
	const confirmer = await r.findByTestId('reconciliation-cancel-submit');
	return { r, onClose, confirmer, fenetre: r.getByTestId('reconciliation-cancel-dialog') };
}

describe('CancelReconciliationDialog — la fenêtre pendant l’envoi (#2328)', () => {
	it.each(GESTES_DE_FERMETURE)(
		'%s ne ferme pas pendant l’envoi ; le refus se lit ; il ferme ensuite (mutations : comportement laissé à « close », croix laissée)',
		async (_nom, geste) => {
			let refuser: (e: unknown) => void = () => {};
			mockApi.cancelReconciliation.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
			const { r, onClose, confirmer, fenetre } = await monter();
			expect(croix(fenetre)).not.toBeNull();
			await fireEvent.click(confirmer);
			await waitFor(() => expect((confirmer as HTMLButtonElement).disabled).toBe(true));
			await geste(fenetre);
			expect(onClose).not.toHaveBeenCalled();
			expect(croix(fenetre)).toBeNull();

			refuser({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' });
			expect((await r.findByTestId('reconciliation-cancel-error')).textContent).toContain('Refus du serveur.');
			await waitFor(() => expect(croix(fenetre)).not.toBeNull());
			await geste(fenetre);
			await waitFor(() => expect(onClose).toHaveBeenCalledTimes(1));
		},
	);

	it('décision changée : la relecture qui suit le refus ne retient pas la fenêtre (mutation : retenue jusqu’à la fin de la relecture)', async () => {
		mockApi.cancelReconciliation.mockRejectedValueOnce({
			code: 'RECONCILIATION_CANCEL_CHANGED',
			status: 409,
			message: 'La décision a changé.',
		});
		const { onClose, confirmer, fenetre } = await monter();
		mockApi.getReconciliationTransaction.mockReturnValue(new Promise(() => {}));
		await fireEvent.click(confirmer);
		await waitFor(() => expect(mockApi.getReconciliationTransaction).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(croix(fenetre)).not.toBeNull());
		await GESTES_DE_FERMETURE[0][1](fenetre);
		await waitFor(() => expect(onClose).toHaveBeenCalledTimes(1));
	});
});
