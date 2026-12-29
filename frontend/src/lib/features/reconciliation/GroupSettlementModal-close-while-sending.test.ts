/**
 * « Régler des factures » : la fenêtre attend la réponse — #2328.
 *
 * Le refus et l'issue inconnue ne se lisent que dans la fenêtre : fermée pendant l'envoi, elle les perdait.
 */
import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';

vi.mock('./reconciliation.api', () => ({
	getGroupCandidates: vi.fn(),
	acceptProposals: vi.fn(),
	getLinkCandidates: vi.fn(),
	linkTransaction: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: vi.fn(async () => ({ differenceRoundingThreshold: '1.00' })),
	getInvoice: vi.fn(),
	settleInvoice: vi.fn(),
	writeOffInvoice: vi.fn(),
}));
vi.mock('$lib/features/dunning/dunning.api', () => ({ getDunningSettings: vi.fn(async () => ({})) }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn(), warning: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH',
}));

import * as api from './reconciliation.api';
import { croix, verifierRetenue } from './close-gestures.test-helper';
import GroupSettlementModal from './GroupSettlementModal.svelte';

const mockApi = vi.mocked(api);
const candidate = (id: number, amount: string) => ({
	kind: 'invoice' as const,
	id,
	number: `F-${id}`,
	contactName: 'Exemple SA',
	date: '2026-10-01',
	dueDate: '2026-10-31',
	totalTtc: amount,
	amountDue: amount,
	amountDueRaw: `${amount}00`,
});

afterEach(() => cleanup());

async function ouvrirEtEnvoyer() {
	mockApi.getGroupCandidates.mockImplementation(async (_tx, q = {}) => ({
		direction: 'client',
		transactionAmount: '800.00',
		maxDifference: '5.00',
		candidates: [candidate(12, '500.00'), candidate(15, '300.00')].filter((c) => !q.exclude?.includes(c.id)),
		hasMore: false,
	}));
	const onOpenChange = vi.fn();
	const onStale = vi.fn();
	const onSuccess = vi.fn();
	const r = render(GroupSettlementModal, {
		open: true,
		onOpenChange,
		bankAccountId: 17,
		proposal: {
			bankTransactionId: 41,
			transaction: {
				bookingDate: '2026-11-10',
				valueDate: '2026-11-10',
				amount: '800.00',
				currency: 'CHF',
				counterpartyName: null,
			},
			candidates: [],
			notice: null,
			alreadyBooked: null,
		},
		accounts: [],
		bankLedgerAccountId: 1020,
		onSuccess,
		onStale,
		onSettledInBackground: vi.fn(),
	});
	for (const n of [1, 2]) {
		await fireEvent.click((await r.findAllByTestId('group-add'))[0]);
		await waitFor(() => expect(r.getAllByTestId('group-imputed-row')).toHaveLength(n));
		await waitFor(() => expect(r.queryAllByTestId('group-add')).toHaveLength(2 - n));
	}
	const envoyer = r.getByTestId('group-submit') as HTMLButtonElement;
	await waitFor(() => expect(envoyer.disabled).toBe(false));
	let refuser!: (e: unknown) => void;
	mockApi.acceptProposals.mockImplementation(() => new Promise((_, rej) => (refuser = rej)));
	await fireEvent.click(envoyer);
	return { r, onOpenChange, onStale, onSuccess, refuser: (e: unknown) => refuser(e) };
}

it('rien ne ferme la fenêtre pendant l’envoi ; le refus s’y lit, puis la croix revient (mutation : une propriété retirée)', async () => {
	const { r, onOpenChange, refuser } = await ouvrirEtEnvoyer();
	await verifierRetenue(() => r.queryByTestId('group-settlement-modal'), r.getByTestId('group-cancel'));
	expect(onOpenChange).not.toHaveBeenCalled();
	refuser({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' });
	const fenetre = r.getByTestId('group-settlement-modal');
	await waitFor(() => expect(fenetre.textContent).toContain('Refus du serveur.'));
	await waitFor(() => expect(croix(fenetre)).not.toBeNull());
});

it.each([
	['délai dépassé', { code: 'TIMEOUT', status: 0, message: 'Le serveur ne répond pas. Réessayez.' }],
	['erreur du serveur', { code: 'INTERNAL_ERROR', status: 500, message: 'Erreur interne.' }],
])('%s : la fenêtre dit que le règlement a pu passer, et sa fermeture fait relire la liste (mutations : message du serveur, relecture retirée)', async (_nom, rejet) => {
	const { r, onOpenChange, onStale, onSuccess, refuser } = await ouvrirEtEnvoyer();
	refuser(rejet);
	await waitFor(() =>
		expect(r.getByTestId('group-settlement-modal').textContent).toContain('Kesh ne peut pas confirmer ce qui a été enregistré'),
	);
	expect(r.getByTestId('group-settlement-modal').textContent).not.toContain(rejet.message);
	expect(onStale).not.toHaveBeenCalled();
	await waitFor(() => expect((r.getByTestId('group-cancel') as HTMLButtonElement).disabled).toBe(false));
	await fireEvent.click(r.getByTestId('group-cancel'));
	expect(onStale).toHaveBeenCalledTimes(1);
	expect(onSuccess).not.toHaveBeenCalled();
	expect(onOpenChange).toHaveBeenCalledWith(false);
});

it('refus certain (400) : la fermeture ne fait rien relire', async () => {
	const { r, onStale, refuser } = await ouvrirEtEnvoyer();
	refuser({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' });
	await waitFor(() => expect((r.getByTestId('group-cancel') as HTMLButtonElement).disabled).toBe(false));
	await fireEvent.click(r.getByTestId('group-cancel'));
	expect(onStale).not.toHaveBeenCalled();
});
