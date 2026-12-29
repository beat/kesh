// Story 119-4 § 10 (#1418) — *Éclater* ne se ferme pas pendant l'envoi : ni Échap, ni clic à côté, ni croix.
// L'envoi terminé en erreur, elle se ferme de nouveau. Données inventées.

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { ReconciliationProposal } from './reconciliation.types';
import { GESTES_DE_FERMETURE } from './close-gestures.test-helper';

const splitTransaction = vi.hoisted(() => vi.fn());
vi.mock('./reconciliation.api', () => ({
	splitTransaction,
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: async () => [] }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import TransactionSplitModal from './TransactionSplitModal.svelte';

const PROPOSITION: ReconciliationProposal = {
	bankTransactionId: 42,
	transaction: {
		bookingDate: '2026-05-15',
		valueDate: '2026-05-15',
		amount: '-150.00',
		currency: 'CHF',
		counterpartyName: 'Atelier Vermeil',
	},
	candidates: [],
	notice: null,
	alreadyBooked: null,
};

function compte(id: number, number: string): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType: 'Expense',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00Z',
		updatedAt: '2026-01-01T00:00:00Z',
	};
}

/** Choisit le seul compte proposé dans `racine`, avec le vrai champ. */
async function choisir(racine: ParentNode) {
	const champ = racine.querySelector('input[aria-autocomplete="list"]') as HTMLInputElement;
	await fireEvent.click(champ);
	const option = await waitFor(() => {
		const o = racine.querySelector<HTMLElement>('[role="option"]');
		expect(o).not.toBeNull();
		return o as HTMLElement;
	});
	await fireEvent.mouseDown(option);
	await waitFor(() => expect(champ.value).toContain('6900'));
}

const croix = () => document.querySelector('[data-slot="dialog-close"], [data-dialog-close]');

describe('TransactionSplitModal — fermeture pendant l’envoi (#1418)', () => {
	it.each(GESTES_DE_FERMETURE)('envoi retenu : %s et la croix sans effet ; envoi en erreur : la fenêtre se ferme de nouveau', async (_nom, geste) => {
		let refuser: (e: unknown) => void = () => {};
		splitTransaction.mockReset();
		splitTransaction.mockImplementation(() => new Promise((_, rej) => (refuser = rej)));
		const onOpenChange = vi.fn();
		const onSuccess = vi.fn();
		const r = render(TransactionSplitModal, {
			open: true,
			onOpenChange,
			proposal: PROPOSITION,
			onSuccess,
			bankAccountId: 17,
			accounts: [compte(6900, '6900')],
		});
		const fenetre = await r.findByTestId('transaction-split-modal');
		expect(croix()).not.toBeNull();
		for (const i of [0, 1]) {
			await choisir(r.getByTestId(`split-row-${i}`));
			await fireEvent.input(r.getByTestId(`split-amount-${i}`), { target: { value: '75.00' } });
		}
		await fireEvent.click(r.getByTestId('split-submit'));
		await waitFor(() => expect(splitTransaction).toHaveBeenCalledTimes(1));

		await waitFor(() => expect(croix()).toBeNull());
		await geste(fenetre);
		expect(onOpenChange).not.toHaveBeenCalled();

		refuser({ code: 'VALIDATION_ERROR', status: 400, message: 'panne d’essai' });
		await waitFor(() => expect(fenetre.textContent).toContain('panne d’essai'));
		await waitFor(() => expect(croix()).not.toBeNull());
		await geste(fenetre);
		await waitFor(() => expect(onOpenChange).toHaveBeenCalledWith(false));
		expect(onSuccess).not.toHaveBeenCalled();
	});

	it.each([
		['délai dépassé', { code: 'TIMEOUT', status: 0, message: 'délai' }, 1],
		['500', { code: 'INTERNAL', status: 500, message: 'panne' }, 1],
		['refus certain', { code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' }, 0],
	])('%s : la liste du parent n’est relue, à la fermeture, que si l’issue est inconnue', async (_nom, rejet, relectures) => {
		splitTransaction.mockReset();
		splitTransaction.mockRejectedValue(rejet);
		const onStale = vi.fn();
		const r = render(TransactionSplitModal, {
			open: true,
			onOpenChange: vi.fn(),
			proposal: PROPOSITION,
			onSuccess: vi.fn(),
			onStale,
			bankAccountId: 17,
			accounts: [compte(6900, '6900')],
		});
		for (const i of [0, 1]) {
			await choisir(await r.findByTestId(`split-row-${i}`));
			await fireEvent.input(r.getByTestId(`split-amount-${i}`), { target: { value: '75.00' } });
		}
		await fireEvent.click(r.getByTestId('split-submit'));
		const texte = relectures ? 'Kesh n’a pas confirmé l’enregistrement' : 'Refus du serveur.';
		expect((await r.findByTestId('split-error')).textContent).toContain(texte);
		expect(onStale).not.toHaveBeenCalled();
		await waitFor(() => expect((r.getByTestId('split-cancel') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(r.getByTestId('split-cancel'));
		expect(onStale).toHaveBeenCalledTimes(relectures);
	});
});
