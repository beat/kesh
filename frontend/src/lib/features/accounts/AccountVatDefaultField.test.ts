// Story 81-5b (AC-1) — le champ « Code TVA par défaut » : `<select>` natif, *Aucun* et les
// codes actifs, le code inactif du compte ouvert gardé, désactivé et vidé sur un rôle de TVA.
//
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import Harness from './AccountVatDefaultFieldHarness.svelte';

function code(id: number, active = true): VatCodeResponse {
	return {
		id,
		code: `C${id}`,
		label: `Libellé ${id}`,
		kind: 'sale',
		formBox: null,
		rateCategory: 'normal',
		methods: ['effective'],
		deductiblePct: '100.00',
		active,
		version: 1,
		inUse: false,
		equivalences: [],
	};
}

const CODES = [code(1), code(2, false), code(3)];

describe('AccountVatDefaultField', () => {
	it('« Aucun » puis les codes actifs, chaque option nommée par le code et son libellé', async () => {
		render(Harness, { codes: CODES });
		const select = (await screen.findByTestId('h-dialog-vat-default')) as HTMLSelectElement;
		expect(select.id).toBe('h-vat-default');
		expect(Array.from(select.options).map((o) => o.value)).toEqual(['', '1', '3']);
		expect(select.options[0].textContent?.trim()).toBe('Aucun');
		expect(select.options[1].textContent?.trim()).toBe('C1 — Libellé 1');
	});

	it('le code inactif du compte ouvert reste offert après un autre choix (mutation : options tirées de `value`)', async () => {
		render(Harness, { codes: CODES, current: 2, initial: '2' });
		const select = (await screen.findByTestId('h-dialog-vat-default')) as HTMLSelectElement;
		expect(select.value).toBe('2');
		await fireEvent.change(select, { target: { value: '1' } });
		expect(screen.getByTestId('h-state').textContent).toBe('1');
		expect(Array.from(select.options).map((o) => o.value)).toEqual(['', '1', '2', '3']);
		await fireEvent.change(select, { target: { value: '2' } });
		expect(screen.getByTestId('h-state').textContent).toBe('2');
	});

	it('rôle de TVA : désactivé, vidé, la phrase affichée ; retour à un autre rôle : vide (mutation : valeur gardée)', async () => {
		render(Harness, { codes: CODES, initial: '1' });
		const select = (await screen.findByTestId('h-dialog-vat-default')) as HTMLSelectElement;
		expect(screen.queryByTestId('h-dialog-vat-default-hint')).toBeNull();
		await fireEvent.click(screen.getByTestId('h-vat-role'));
		await waitFor(() => expect(screen.getByTestId('h-state').textContent).toBe(''));
		expect(select.disabled).toBe(true);
		expect(screen.getByTestId('h-dialog-vat-default-hint').textContent?.trim()).toBe(
			'Un compte de TVA ne porte pas de code TVA par défaut.',
		);
		await fireEvent.click(screen.getByTestId('h-vat-role'));
		await waitFor(() => expect(select.disabled).toBe(false));
		expect(screen.getByTestId('h-state').textContent).toBe('');
		expect(screen.queryByTestId('h-dialog-vat-default-hint')).toBeNull();
	});
});
