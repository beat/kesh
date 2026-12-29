// #839 — la section des écritures : les refus d'une course, une réponse tardive, le plafond de
// chaque liste, le nom du journal, et la liste du parent relue à la fermeture.
// Montage repris de `LinkSettlementModal.test.ts`.

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type {
	EntryCandidate,
	LinkCandidate,
	ReconciliationProposal,
} from './reconciliation.types';

vi.mock('./reconciliation.api', () => ({
	getLinkCandidates: vi.fn(),
	linkTransaction: vi.fn(),
	// Story v017-3a (#671, AC-13) — la section « écritures ».
	getEntryCandidates: vi.fn(),
	linkEntry: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) =>
		key.startsWith('journal-') ? `⟦${key}⟧` : args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));

import * as api from './reconciliation.api';
import LinkSettlementModal from './LinkSettlementModal.svelte';

const mockApi = vi.mocked(api);

function proposal(
	bankTransactionId = 42,
	bookingDate = '2026-06-18',
	valueDate: string | null = '2026-06-18',
	amount = '100.03',
): ReconciliationProposal {
	return {
		bankTransactionId,
		transaction: {
			bookingDate,
			valueDate,
			amount,
			currency: 'CHF',
			counterpartyName: 'Dubarde SàRL',
		},
		candidates: [],
		notice: null,
		alreadyBooked: null,
	};
}

function candidate(settlementId: number, gap: string): LinkCandidate {
	return {
		settlementId,
		invoiceId: 9,
		invoiceNumber: `F-2026-00${settlementId}`,
		contactName: 'Dubarde SàRL',
		settledOn: '2026-06-20',
		amount: '100.00',
		gap,
		daysApart: 2,
		journalEntryId: 200 + settlementId,
	};
}

/** Story v017-3a — une écriture candidate. */
function entry(
	journalEntryId: number,
	cancelBlockedBy: EntryCandidate['cancelBlockedBy'] = null,
	cancelBlockedLabel: string | null = null,
	amount = '100.03',
): EntryCandidate {
	return {
		journalEntryId,
		entryNumber: 1000 + journalEntryId,
		fiscalYearId: 3,
		entryDate: '2026-06-17',
		journal: 'Banque',
		description: `Écriture ${journalEntryId}`,
		amount,
		daysApart: 1,
		cancelBlockedBy,
		cancelBlockedLabel,
		unlinkOnly: false,
	};
}

function mount(p: ReconciliationProposal = proposal()) {
	const onSuccess = vi.fn();
	const onOpenChange = vi.fn();
	const onStale = vi.fn();
	return {
		onSuccess,
		onOpenChange,
		onStale,
		...render(LinkSettlementModal, {
			open: true,
			onOpenChange,
			proposal: p,
			onSuccess,
			onStale,
		}),
	};
}

/** Un plafond du serveur, lu dans le dépôt des candidates : l'écran en recopie la valeur. */
function plafondServeur(nom: string): number {
	const src = readFileSync(
		resolve(process.cwd(), '../crates/kesh-db/src/repositories/reconciliation_link.rs'),
		'utf-8',
	);
	return Number(new RegExp(`pub const ${nom}: i64 = (\\d+);`).exec(src)?.[1]);
}

const PRISE = {
	code: 'RECONCILIATION_TRANSACTION_NOT_PENDING',
	status: 404,
	message: 'Transaction déjà réconciliée.',
};

describe('LinkSettlementModal — les écritures (#839)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getLinkCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [] });
		mockApi.getEntryCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [entry(7)] });
	});

	it.each([
		['NOT_FOUND', 'Ressource introuvable.'],
		['RECONCILIATION_TRANSACTION_NOT_PENDING', 'Transaction déjà réconciliée.'],
	])('%s au rattachement d’une écriture : les deux listes sont relues', async (code, message) => {
		mockApi.linkEntry.mockRejectedValue({ code, message, status: 404 });
		const v = mount();
		await fireEvent.click(await v.findByTestId('entry-candidate-radio'));
		mockApi.getEntryCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [] });
		await fireEvent.click(v.getByTestId('link-submit'));
		expect((await v.findByTestId('link-error')).textContent).toContain(message);
		await v.findByTestId('link-empty');
		expect(mockApi.linkEntry).toHaveBeenCalledWith(42, 7);
		expect(mockApi.getLinkCandidates).toHaveBeenCalledTimes(2);
		expect(mockApi.getEntryCandidates).toHaveBeenCalledTimes(2);
	});

	it('un refus tardif n’atteint pas la transaction ouverte entre-temps', async () => {
		let refuser!: (e: unknown) => void;
		mockApi.linkEntry.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
		const v = mount();
		await fireEvent.click(await v.findByTestId('entry-candidate-radio'));
		await fireEvent.click(v.getByTestId('link-submit'));
		await v.rerender({ proposal: proposal(43) });
		await waitFor(() => expect(mockApi.getEntryCandidates).toHaveBeenLastCalledWith(43));
		const lectures = mockApi.getEntryCandidates.mock.calls.length;
		refuser(PRISE);
		await v.findByTestId('entry-candidate-radio');
		await new Promise((r) => setTimeout(r, 0));
		expect(v.queryByTestId('link-error')).toBeNull();
		expect(mockApi.getEntryCandidates.mock.calls.length).toBe(lectures);
	});

	it('transaction rapprochée ailleurs : la liste du parent est relue à la fermeture, pas avant', async () => {
		mockApi.linkEntry.mockRejectedValue(PRISE);
		const v = mount();
		await fireEvent.click(await v.findByTestId('entry-candidate-radio'));
		await fireEvent.click(v.getByTestId('link-submit'));
		await v.findByTestId('link-error');
		expect(v.onStale).not.toHaveBeenCalled();
		await waitFor(() =>
			expect((v.getByTestId('link-cancel') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onOpenChange).toHaveBeenCalledWith(false);
		expect(v.onStale).toHaveBeenCalledTimes(1);
	});

	it('ouverture refusée, la transaction est rapprochée ailleurs : la liste du parent est relue à la fermeture', async () => {
		mockApi.getLinkCandidates.mockRejectedValue(PRISE);
		mockApi.getEntryCandidates.mockRejectedValue(PRISE);
		const v = mount();
		await v.findByText(PRISE.message);
		expect(v.onStale).not.toHaveBeenCalled();
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onStale).toHaveBeenCalledTimes(1);
	});

	it('écriture prise, puis relecture qui trouve la transaction rapprochée : la liste du parent est relue', async () => {
		mockApi.linkEntry.mockRejectedValue({
			code: 'RECONCILIATION_ENTRY_NOT_LINKABLE',
			status: 409,
			message: 'Écriture déjà rattachée.',
		});
		const v = mount();
		await fireEvent.click(await v.findByTestId('entry-candidate-radio'));
		mockApi.getEntryCandidates.mockRejectedValue(PRISE);
		await fireEvent.click(v.getByTestId('link-submit'));
		await v.findByText(PRISE.message);
		await waitFor(() =>
			expect((v.getByTestId('link-cancel') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onStale).toHaveBeenCalledTimes(1);
	});

	it('ouverture refusée, la transaction n’existe plus : la liste du parent est relue à la fermeture', async () => {
		mockApi.getEntryCandidates.mockRejectedValue({
			code: 'NOT_FOUND',
			status: 404,
			message: 'Ressource introuvable.',
		});
		const v = mount();
		await v.findByText('Ressource introuvable.');
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onStale).toHaveBeenCalledTimes(1);
	});

	it('NOT_FOUND à l’envoi, la transaction attend toujours : le parent ne relit rien', async () => {
		mockApi.linkEntry.mockRejectedValue({ code: 'NOT_FOUND', status: 404, message: 'Écriture introuvable.' });
		const v = mount();
		await fireEvent.click(await v.findByTestId('entry-candidate-radio'));
		await fireEvent.click(v.getByTestId('link-submit'));
		await v.findByText('Écriture introuvable.');
		await waitFor(() =>
			expect((v.getByTestId('link-cancel') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onStale).not.toHaveBeenCalled();
	});

	it('lecture en panne : le parent ne relit rien', async () => {
		mockApi.getEntryCandidates.mockRejectedValue({ code: 'PANNE', status: 500, message: 'En panne.' });
		const v = mount();
		await v.findByText('En panne.');
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onStale).not.toHaveBeenCalled();
	});

	it.each([
		['délai dépassé', { code: 'TIMEOUT', status: 0, message: 'délai' }],
		['500', { code: 'INTERNAL', status: 500, message: 'panne' }],
		['hors ApiError', new Error('boom')],
	])('issue inconnue à l’envoi (%s) : le dit, et la liste du parent est relue à la fermeture', async (_nom, rejet) => {
		mockApi.linkEntry.mockRejectedValue(rejet);
		const v = mount();
		await fireEvent.click(await v.findByTestId('entry-candidate-radio'));
		await fireEvent.click(v.getByTestId('link-submit'));
		expect((await v.findByTestId('link-error')).textContent).toContain('Kesh n’a pas confirmé l’enregistrement');
		expect(v.onStale).not.toHaveBeenCalled();
		await waitFor(() =>
			expect((v.getByTestId('link-cancel') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onStale).toHaveBeenCalledTimes(1);
	});

	it('refus certain à l’envoi : son texte, et le parent ne relit rien', async () => {
		mockApi.linkEntry.mockRejectedValue({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' });
		const v = mount();
		await fireEvent.click(await v.findByTestId('entry-candidate-radio'));
		await fireEvent.click(v.getByTestId('link-submit'));
		expect((await v.findByTestId('link-error')).textContent).toContain('Refus du serveur.');
		await waitFor(() =>
			expect((v.getByTestId('link-cancel') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onStale).not.toHaveBeenCalled();
	});

	it('fermée sans refus : le parent ne relit rien', async () => {
		const v = mount();
		await v.findByTestId('entry-candidate-radio');
		await fireEvent.click(v.getByTestId('link-cancel'));
		expect(v.onOpenChange).toHaveBeenCalledWith(false);
		expect(v.onStale).not.toHaveBeenCalled();
	});

	// Le nombre de lignes vient du serveur : un plafond changé là-bas seulement fait rougir ici.
	it('une liste au plafond du serveur dit qu’il peut en exister d’autres ; une ligne de moins, non', async () => {
		const reglements = plafondServeur('LINK_CANDIDATES_LIMIT');
		const ecritures = plafondServeur('ENTRY_CANDIDATES_LIMIT');
		expect(reglements).toBeGreaterThan(1);
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: Array.from({ length: reglements - 1 }, (_, i) => candidate(i + 1, '0.00')),
		});
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: Array.from({ length: ecritures }, (_, i) => entry(i + 1)),
		});
		const v = mount();
		expect((await v.findByTestId('link-entries-capped')).textContent).toContain(
			`au plus ${ecritures} lignes`,
		);
		expect(v.queryByTestId('link-settlements-capped')).toBeNull();
		v.unmount();

		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: Array.from({ length: reglements }, (_, i) => candidate(i + 1, '0.00')),
		});
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: Array.from({ length: ecritures - 1 }, (_, i) => entry(i + 1)),
		});
		const w = mount();
		expect((await w.findByTestId('link-settlements-capped')).textContent).toContain(
			`au plus ${reglements} lignes`,
		);
		expect(w.queryByTestId('link-entries-capped')).toBeNull();
	});

	it('le journal s’affiche par son nom traduit', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [{ ...entry(7), journal: 'Achats' }],
		});
		const v = mount();
		expect((await v.findByTestId('entry-candidate-row')).textContent).toContain('⟦journal-achats⟧');
	});
});
