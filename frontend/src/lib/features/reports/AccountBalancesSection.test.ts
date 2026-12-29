import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import AccountBalancesSection from './AccountBalancesSection.svelte';
import type { AccountBalance } from './reports.types';

afterEach(() => cleanup());

const compte = (accountId: number, active: boolean) =>
	({ accountId, accountNumber: `10${accountId}`, accountName: `Compte ${accountId}`, active, balance: '1234.5' }) as unknown as AccountBalance;

function section(dimArchived?: boolean) {
	return render(AccountBalancesSection, {
		title: 'Actifs',
		rows: [compte(1, true), compte(2, false)],
		groupedRows: null,
		subtotalPosition: 'header',
		period: { fiscalYearId: 1, startDate: '2026-01-01', endDate: '2026-12-31' },
		totalLabel: 'Total actifs',
		total: '2469',
		onToggleGroup: vi.fn(),
		dimArchived,
	});
}

describe('AccountBalancesSection (#1527)', () => {
	it('titre, une ligne par compte et total', () => {
		const { getByRole, getByTestId, container } = section();
		expect(getByRole('heading', { level: 3 }).textContent).toBe('Actifs');
		expect(getByTestId('report-row-101').textContent).toContain('1’234.50');
		expect(container.querySelector('tfoot')?.textContent).toMatch(/Total actifs.*2’469\.00/s);
	});

	// MUTATION : atténuer partout, ou nulle part. Le bilan atténue un compte archivé, le résultat non.
	it.each([
		[true, true],
		[undefined, false],
	])('dimArchived %s : le compte archivé est atténué = %s, le compte actif jamais', (dim, attendu) => {
		const { getByTestId } = section(dim);
		expect(getByTestId('report-row-102').classList.contains('opacity-60')).toBe(attendu);
		expect(getByTestId('report-row-101').classList.contains('opacity-60')).toBe(false);
	});
});
