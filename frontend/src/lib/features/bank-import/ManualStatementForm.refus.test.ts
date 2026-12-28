// #845 (P3-P1, P3-P2) — l'avis « la situation du compte a changé dans Kesh » : absent d'un
// compte occupé (409), et retiré par une modification du relevé ou par la vérification suivante.
// Montage repris de `ManualStatementForm.test.ts`.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';
import { tick } from 'svelte';

vi.mock('./bank-import.api', () => ({
	previewManualStatement: vi.fn(),
	createManualStatement: vi.fn(),
	listBankImports: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import * as api from './bank-import.api';
import ManualStatementForm from './ManualStatementForm.svelte';
import type { ManualStatementPreviewResponse } from './bank-import.types';

const mockApi = vi.mocked(api);

const ACCOUNTS = [{ id: 3, bankName: 'Banque Exemple', description: null, iban: 'CH9300762011623852957' }];

function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

async function flush(): Promise<void> {
	for (let i = 0; i < 3; i++) {
		await new Promise((r) => setTimeout(r, 0));
		await tick();
	}
}

function previewOk(o: Partial<ManualStatementPreviewResponse['warnings']> = {}): ManualStatementPreviewResponse {
	return {
		totalCredits: '50.00',
		totalDebits: '130.00',
		computedClosingBalance: '920.00',
		transactionCount: 2,
		warnings: {
			duplicateFile: null,
			duplicateLines: [],
			openingBalanceGap: null,
			overlappingStatements: [],
			...o,
		},
	};
}

const q = (c: HTMLElement, id: string) => c.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const qa = (c: HTMLElement, id: string) => Array.from(c.querySelectorAll<HTMLElement>(`[data-testid="${id}"]`));

async function type(el: Element | null, value: string): Promise<void> {
	if (!el) throw new Error('champ introuvable');
	await fireEvent.input(el, { target: { value } });
}

/** Remplit l'entête et les lignes (une ligne par tableau [date, libellé, débit, crédit]). */
async function fill(
	c: HTMLElement,
	o: { opening?: string; closing?: string; lines?: [string, string, string, string][] } = {},
): Promise<void> {
	const select = q(c, 'bank-import-manual-account') as HTMLSelectElement;
	select.value = '3';
	await fireEvent.change(select);
	await type(q(c, 'bank-import-manual-period-from'), '2026-09-01');
	await type(q(c, 'bank-import-manual-period-to'), '2026-09-30');
	await type(q(c, 'bank-import-manual-opening-balance'), o.opening ?? '1000');
	await type(q(c, 'bank-import-manual-closing-balance'), o.closing ?? '920');
	const lines = o.lines ?? [
		['2026-09-03', 'Assurance', '130', ''],
		['2026-09-15', 'Virement reçu', '', '50'],
	];
	for (let i = 0; i < lines.length; i++) {
		if (i > 0) await fireEvent.click(q(c, 'bank-import-manual-add-line')!);
		const [date, details, debit, credit] = lines[i];
		await type(qa(c, 'bank-import-manual-line-booking-date')[i], date);
		await type(qa(c, 'bank-import-manual-line-details')[i], details);
		await type(qa(c, 'bank-import-manual-line-debit')[i], debit);
		await type(qa(c, 'bank-import-manual-line-credit')[i], credit);
	}
	await flush();
}

const saveDisabled = (c: HTMLElement) => (q(c, 'bank-import-manual-save') as HTMLButtonElement).disabled;

beforeEach(() => {
	mockApi.previewManualStatement.mockReset();
	mockApi.createManualStatement.mockReset();
	mockApi.listBankImports.mockReset();
});

afterEach(() => cleanup());

const verifier = async (c: HTMLElement) => {
	await fireEvent.click(q(c, 'bank-import-manual-verify')!);
	await flush();
};
const avis = (c: HTMLElement) => q(c, 'bank-import-manual-preview-outdated-server');

/** Un relevé vérifié, puis refusé à l'enregistrement par `refus`. */
async function refuse(refus: unknown): Promise<HTMLElement> {
	mockApi.previewManualStatement.mockResolvedValue(previewOk());
	mockApi.createManualStatement.mockRejectedValueOnce(refus);
	const { container } = render(ManualStatementForm, { props: { bankAccounts: ACCOUNTS } });
	await fill(container);
	await verifier(container);
	expect(saveDisabled(container)).toBe(false);
	await fireEvent.click(q(container, 'bank-import-manual-save')!);
	await flush();
	return container;
}
const DOUBLON = {
	status: 422,
	code: 'BANK_IMPORT_DUPLICATE_FILE',
	message: 'refus traduit',
	details: { existingImportId: 4, existingFilename: 'f' },
};

describe('ManualStatementForm — l’avis « la situation du compte a changé »', () => {
	it('absent d’un 409 RECONCILIATION_ACCOUNT_LOCKED : rien n’a changé, le compte est occupé', async () => {
		const c = await refuse({
			status: 409,
			code: 'RECONCILIATION_ACCOUNT_LOCKED',
			message: 'Réessayez dans quelques secondes.',
			details: { bankAccountId: 3, retryAfterSeconds: 5 },
		});
		expect(q(c, 'bank-import-manual-error')).not.toBeNull();
		expect(avis(c)).toBeNull();
	});

	it('retiré quand le relevé change : l’avis « le relevé a changé » prend sa place', async () => {
		const c = await refuse(DOUBLON);
		expect(avis(c)).not.toBeNull();
		await type(qa(c, 'bank-import-manual-line-details')[0], 'Autre libellé');
		await flush();
		expect(avis(c)).toBeNull();
	});

	it('retiré par la vérification suivante', async () => {
		const c = await refuse(DOUBLON);
		expect(avis(c)).not.toBeNull();
		await verifier(c);
		expect(avis(c)).toBeNull();
		expect(q(c, 'bank-import-manual-preview-ok')).not.toBeNull();
	});
});
