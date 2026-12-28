// Epic 125 (#837, #841) — la période d'un relevé : déjà saisie à la main, ou hors des exercices.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';

vi.mock('./bank-import.api', () => ({ listBankImports: vi.fn() }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, repli: string, args?: Record<string, string | number>) =>
		repli.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args?.[n] ?? '')),
}));

import { listBankImports } from './bank-import.api';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import StatementPeriodNotices from './StatementPeriodNotices.svelte';
import { fiscalYearsLeftBy, manualStatementsOver } from './statement-period';

const releve = (id: number, periodFrom: string, periodTo: string, sourceFormat = 'MANUAL') => ({
	id,
	periodFrom,
	periodTo,
	sourceFormat,
});
const servir = (items: ReturnType<typeof releve>[]) =>
	vi.mocked(listBankImports).mockImplementation((async (_c: number, _l: number, offset = 0) => ({
		// Le serveur plafonne une page à cent relevés.
		items: items.slice(offset, offset + 100),
		total: items.length,
	})) as never);
const exercice = (startDate: string, endDate: string) => ({ startDate, endDate });

beforeEach(() => {
	servir([]);
	vi.mocked(listFiscalYears).mockResolvedValue([exercice('2026-01-01', '2026-12-31')] as never);
});
afterEach(() => cleanup());

describe('manualStatementsOver (#837)', () => {
	it('rend les relevés saisis qui touchent la période, bornes jointives comprises, par date', async () => {
		servir([
			releve(1, '2026-03-31', '2026-04-10'),
			releve(2, '2026-02-01', '2026-03-01'),
			releve(3, '2026-04-01', '2026-04-30'),
			releve(4, '2026-01-01', '2026-02-28'),
			releve(5, '2026-03-05', '2026-03-06', 'CSV'),
		]);
		const trouves = await manualStatementsOver(7, '2026-03-01', '2026-03-31');
		expect(trouves.map((r) => r.id)).toEqual([2, 1]);
		expect(vi.mocked(listBankImports).mock.lastCall?.[0]).toBe(7);
	});

	it('cherche au-delà de la première page', async () => {
		servir([
			...Array.from({ length: 150 }, (_, i) => releve(i + 1, '2020-01-01', '2020-01-31', 'CSV')),
			releve(900, '2026-03-01', '2026-03-31'),
		]);
		expect((await manualStatementsOver(7, '2026-03-15', '2026-04-15')).map((r) => r.id)).toEqual([900]);
	});
});

describe('fiscalYearsLeftBy (#841)', () => {
	const ans = [exercice('2026-01-01', '2026-12-31'), exercice('2025-01-01', '2025-12-31')];
	it.each([
		['2025-01-01', '2026-12-31', null],
		['2024-12-31', '2025-01-31', { first: '2025-01-01', last: '2026-12-31' }],
		['2026-12-01', '2027-01-01', { first: '2025-01-01', last: '2026-12-31' }],
	])('%s → %s', (from, to, attendu) => {
		expect(fiscalYearsLeftBy(ans, from, to)).toEqual(attendu);
	});
	it('sans exercice, rien à dire', () => {
		expect(fiscalYearsLeftBy([], '1026-01-01', '1026-01-31')).toBeNull();
	});
});

describe('StatementPeriodNotices', () => {
	const monter = (over: Record<string, unknown> = {}) =>
		render(StatementPeriodNotices, {
			accountId: 7,
			from: '2026-03-01',
			to: '2026-03-31',
			checkManual: true,
			...over,
		});

	it('nomme chaque relevé saisi, avec un lien vers lui', async () => {
		servir([releve(12, '2026-03-01', '2026-03-15')]);
		const { findByTestId, queryByTestId } = monter();
		const avis = await findByTestId('statement-notice-manual-overlap');
		expect(avis.querySelector('a')?.getAttribute('href')).toBe('/bank-import/12');
		expect(avis.querySelector('a')?.textContent).toBe('01.03.2026 → 15.03.2026');
		expect(queryByTestId('statement-notice-outside-years')).toBeNull();
	});

	it('dit que la vérification est en cours, puis se tait si rien n’est saisi à la main', async () => {
		let repondre!: (v: unknown) => void;
		vi.mocked(listBankImports).mockReturnValue(new Promise((r) => (repondre = r)) as never);
		const { getByTestId, container } = monter();
		expect(getByTestId('statement-notice-manual-checking').textContent?.trim()).toBe(
			'Vérification de la période…',
		);
		repondre({ items: [], total: 0 });
		await vi.waitFor(() => expect(container.querySelector('[data-testid]')).toBeNull());
	});

	it('dit que la vérification n’a pas pu se faire', async () => {
		vi.mocked(listBankImports).mockRejectedValue(new Error('panne'));
		expect(await monter().findByTestId('statement-notice-manual-unknown')).toBeTruthy();
	});

	it('signale une année hors des exercices, avec les deux périodes', async () => {
		const avis = await monter({ from: '1026-03-01', to: '1026-03-31' }).findByTestId(
			'statement-notice-outside-years',
		);
		expect(avis.textContent?.trim()).toBe(
			'Vérifiez les dates : le relevé va du 01.03.1026 au 31.03.1026, hors, en tout ou en partie, des exercices de la société (du 01.01.2026 au 31.12.2026).',
		);
	});

	it('à la vérification d’une saisie, ne lit pas la liste des relevés', async () => {
		const { container } = monter({ checkManual: false });
		await vi.waitFor(() => expect(listFiscalYears).toHaveBeenCalled());
		expect(container.querySelector('[data-testid]')).toBeNull();
	});

	it('une lecture des exercices en échec se tait', async () => {
		vi.mocked(listFiscalYears).mockRejectedValue(new Error('panne'));
		const { container } = monter({ checkManual: false });
		await vi.waitFor(() => expect(listFiscalYears).toHaveBeenCalled());
		await Promise.resolve();
		expect(container.querySelector('[data-testid]')).toBeNull();
	});
});
