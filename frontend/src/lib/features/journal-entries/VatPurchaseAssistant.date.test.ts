// Story tva1-2b (#395, AC-3, AC-7) — l'assistant TVA achat propose les taux de la DATE de
// l'écriture : chargés à l'ouverture du panneau, rechargés quand `entryDate` change et
// devient valide ; une `entryDate` vidée pendant l'édition ne change pas la liste ; une liste
// datée vide dit qu'aucun taux n'est en vigueur à cette date (et non « aucun taux
// configuré ») ; un échec de chargement garde la phrase d'aujourd'hui ; le taux choisi qui
// n'est plus dans la nouvelle liste reste montré, marqué, et l'insertion permise.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, screen, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ ?\$(\w+) ?\}/g, (_m: string, k: string) => String(args?.[k] ?? ''))
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ ?\$(\w+) ?\}/g, (_m: string, k: string) => String(args?.[k] ?? ''))
}));
const getVatRatesMock = vi.fn();
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: (date?: string) => getVatRatesMock(date)
}));

import VatPurchaseAssistant from './VatPurchaseAssistant.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

function account(id: number, number: string, extra: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...extra
	};
}
const ACCOUNTS = [account(4, '4000', { accountType: 'Expense' }), account(20, '1020'), account(9, '1170')];

const R = (id: number, rate: string) => ({ id, rate, label: 'Normal', category: 'normal' });
const LISTE_2023 = [R(7, '7.70')];
const LISTE_2026 = [R(1, '8.10')];
const NONE_AT_DATE = /Aucun taux de TVA en vigueur au/;
const NO_RATES = 'Aucun taux de TVA configuré — voir Paramètres → Taux de TVA.';

function monter(entryDate: string) {
	return render(VatPurchaseAssistant, {
		props: {
			accounts: ACCOUNTS,
			accountsLoadError: false,
			recoverableAccountId: 9,
			onApply: vi.fn(),
			entryDate
		}
	});
}
async function ouvrir() {
	await fireEvent.click(screen.getByRole('button', { name: /Assistant TVA achat/ }));
}
async function pickIn(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}
/** Choisit un taux dans la liste bits-ui (ouverture au clavier, choix sur `pointerup`). */
async function choisirTaux(texte: string) {
	const trigger = screen.getByTestId('vat-purchase-rate');
	await fireEvent.click(trigger);
	await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
	const option = await waitFor(() => {
		const o = Array.from(document.querySelectorAll('[role="option"]')).find((e) =>
			(e.textContent ?? '').includes(texte)
		);
		if (!o) throw new Error(`taux ${texte} absent`);
		return o as HTMLElement;
	});
	await fireEvent.pointerUp(option, { button: 0, pointerType: 'mouse' });
}
const inserer = () => screen.getByRole('button', { name: 'Insérer les lignes' }) as HTMLButtonElement;

beforeEach(() => {
	getVatRatesMock.mockReset();
	getVatRatesMock.mockImplementation(async (d?: string) =>
		d && d < '2024-01-01' ? LISTE_2023 : LISTE_2026
	);
});

describe('VatPurchaseAssistant — taux à la date de l’écriture (tva1-2b, #395)', () => {
	it('panneau fermé : aucun chargement ; ouvert : la liste de la date de l’écriture', async () => {
		monter('2023-05-10');
		expect(getVatRatesMock).not.toHaveBeenCalled();
		await ouvrir();
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalledWith('2023-05-10'));
	});

	it('date changée, panneau ouvert : la liste se recharge à la nouvelle date', async () => {
		const r = monter('2023-05-10');
		await ouvrir();
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalledWith('2023-05-10'));
		await r.rerender({ entryDate: '2026-03-15' });
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalledWith('2026-03-15'));
	});

	it('une `entryDate` vidée pendant l’édition ne change pas la liste (pas de liste par défaut)', async () => {
		const r = monter('2023-05-10');
		await ouvrir();
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalledTimes(1));
		await r.rerender({ entryDate: '' });
		await new Promise((res) => setTimeout(res, 20));
		expect(getVatRatesMock).toHaveBeenCalledTimes(1);
		expect(getVatRatesMock).not.toHaveBeenCalledWith(undefined);
	});

	it('sans date valide au premier chargement : la liste par défaut', async () => {
		monter('');
		await ouvrir();
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalledWith(undefined));
	});

	it('liste vide à la date : la phrase datée, jamais « aucun taux configuré »', async () => {
		getVatRatesMock.mockResolvedValue([]);
		monter('2015-05-10');
		await ouvrir();
		await waitFor(() => expect(screen.getByText(NONE_AT_DATE)).toBeTruthy());
		expect(screen.getByText(NONE_AT_DATE).textContent).toContain('10.05.2015');
		expect(screen.queryByText(NO_RATES)).toBeNull();
	});

	it('échec de chargement avec une date : « aucun taux configuré », jamais la phrase datée', async () => {
		getVatRatesMock.mockRejectedValue(new Error('réseau'));
		monter('2023-05-10');
		await ouvrir();
		await waitFor(() => expect(screen.getByText(NO_RATES)).toBeTruthy());
		expect(screen.queryByText(NONE_AT_DATE)).toBeNull();
	});

	it('taux choisi absent de la nouvelle liste : montré, marqué, insertion permise', async () => {
		const r = monter('2023-05-10');
		await ouvrir();
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalled());
		await choisirTaux('7.70');
		await pickIn(0, '4000');
		await pickIn(1, '1020');
		await fireEvent.input(screen.getByPlaceholderText('0.00'), { target: { value: '100' } });
		expect(inserer().disabled).toBe(false);
		await r.rerender({ entryDate: '2026-03-15' });
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalledWith('2026-03-15'));
		await waitFor(() =>
			expect(screen.getByTestId('vat-purchase-rate').textContent).toContain(
				'7.70% (non valide au 15.03.2026)'
			)
		);
		expect(screen.getByTestId('vat-purchase-rate').textContent).not.toContain('Choisir un taux');
		expect(inserer().disabled).toBe(false);
	});

	it('liste vide à la date avec un taux choisi gardé : phrase datée et insertion permise', async () => {
		const r = monter('2023-05-10');
		await ouvrir();
		await waitFor(() => expect(getVatRatesMock).toHaveBeenCalled());
		await choisirTaux('7.70');
		await pickIn(0, '4000');
		await pickIn(1, '1020');
		await fireEvent.input(screen.getByPlaceholderText('0.00'), { target: { value: '100' } });
		getVatRatesMock.mockResolvedValue([]);
		await r.rerender({ entryDate: '2015-05-10' });
		await waitFor(() => expect(screen.getByText(NONE_AT_DATE)).toBeTruthy());
		expect(screen.getByTestId('vat-purchase-rate').textContent).toContain(
			'7.70% (non valide au 10.05.2015)'
		);
		expect(inserer().disabled).toBe(false);
	});
});
