/**
 * Story tva1-1b (#394, AC-1, AC-4) — l'écran *Paramètres → Codes TVA* : liste groupée par
 * genre, case des inactifs (filtre côté client sur une lecture unique), désactivation par
 * un `PUT` plein (clé de libellé brute), suppression avec la version, *Supprimer* absent
 * d'un code employé, *Installer le jeu suisse* et son compte rendu, catégories proposées
 * sans `exempt`.
 *
 * Le nom n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
 */
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		if (k === 'vat-code-std-vn') return 'Vente au taux normal';
		return args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a])) : fallback;
	},
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
const listMock = vi.fn();
const updateMock = vi.fn();
const deleteMock = vi.fn();
const installMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', async (orig) => {
	const vrai = await orig<typeof import('$lib/features/vat-codes/vat-codes.api')>();
	return {
		...vrai,
		listVatCodes: () => listMock(),
		createVatCode: vi.fn(),
		updateVatCode: (...a: unknown[]) => updateMock(...a),
		deleteVatCode: (...a: unknown[]) => deleteMock(...a),
		installSwissSet: () => installMock(),
	};
});
const ratesMock = vi.fn();
vi.mock('$lib/features/vat-rates/vat-rates.api', () => ({
	listVatRates: (h: boolean) => ratesMock(h),
}));
// Story tva1-2b (#395, AC-1, C-2-11) — l'installation du jeu suisse vide le cache des taux
// des formulaires, quelle qu'en soit l'issue.
const resetCacheMock = vi.fn();
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	resetVatRatesCache: () => resetCacheMock(),
}));

import { toast } from 'svelte-sonner';
import Page from './+page.svelte';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

function code(over: Partial<VatCodeResponse>): VatCodeResponse {
	return {
		id: 1,
		code: 'VN',
		label: 'vat-code-std-vn',
		kind: 'sale',
		formBox: null,
		rateCategory: 'normal',
		methods: ['effective'],
		deductiblePct: '100.00',
		active: true,
		version: 2,
		inUse: false,
		equivalences: [{ method: 'flat_rate', equivalentCodeId: 2 }],
		...over,
	};
}

const CODES = [
	code({}),
	code({
		id: 2,
		code: '220',
		label: 'vat-code-std-220',
		formBox: 220,
		rateCategory: null,
		methods: ['effective', 'net_tax_rate', 'flat_rate'],
		inUse: true,
		equivalences: [],
	}),
	code({
		id: 3,
		code: '400N',
		label: 'Mon impôt préalable',
		kind: 'purchase',
		formBox: 400,
		deductiblePct: '50.00',
		equivalences: [],
	}),
	code({ id: 4, code: 'OLD', label: 'Ancien', active: false, equivalences: [] }),
];

const q = (id: string) => document.querySelector(`[data-testid="${id}"]`) as HTMLElement | null;

beforeEach(() => {
	vi.resetAllMocks();
	listMock.mockResolvedValue(CODES);
	ratesMock.mockResolvedValue([
		{ category: 'normal' },
		{ category: 'normal' },
		{ category: 'Exempt' },
		{ category: 'reduced' },
	]);
});
afterEach(() => cleanup());

describe('écran des codes TVA', () => {
	it('lit la liste complète une fois, et les taux avec l’historique', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-VN')).not.toBeNull());
		expect(listMock).toHaveBeenCalledTimes(1);
		expect(ratesMock).toHaveBeenCalledWith(true);
	});

	it('groupe par genre, libellé du jeu résolu, « selon le taux » sans chiffre', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-VN')).not.toBeNull());
		expect(q('vat-codes-group-sale')).not.toBeNull();
		expect(q('vat-codes-group-purchase')).not.toBeNull();
		expect(q('vat-codes-group-outside')).toBeNull();
		const vn = q('vat-codes-row-VN')!.textContent!;
		expect(vn).toContain('Vente au taux normal');
		expect(vn).toContain('selon le taux');
		expect(q('vat-codes-row-400N')!.textContent).toContain('Mon impôt préalable');
	});

	it('les inactifs ne s’affichent qu’à la demande', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-VN')).not.toBeNull());
		expect(q('vat-codes-row-OLD')).toBeNull();
		await fireEvent.click(q('vat-codes-show-inactive')!);
		expect(q('vat-codes-row-OLD')).not.toBeNull();
		expect(listMock).toHaveBeenCalledTimes(1);
	});

	it('un code employé n’offre pas Supprimer', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-220')).not.toBeNull());
		expect(q('vat-codes-delete-220')).toBeNull();
		expect(q('vat-codes-delete-VN')).not.toBeNull();
	});

	it('désactiver : PUT plein, clé de libellé brute, équivalences et version reçues', async () => {
		updateMock.mockResolvedValue(code({ active: false }));
		render(Page);
		await waitFor(() => expect(q('vat-codes-toggle-VN')).not.toBeNull());
		await fireEvent.click(q('vat-codes-toggle-VN')!);
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock).toHaveBeenCalledWith(1, {
			code: 'VN',
			label: 'vat-code-std-vn',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100.00',
			active: false,
			equivalences: [{ method: 'flat_rate', equivalentCodeId: 2 }],
			version: 2,
		});
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
	});

	it('supprimer : confirmation, puis DELETE avec la version', async () => {
		deleteMock.mockResolvedValue(undefined);
		render(Page);
		await waitFor(() => expect(q('vat-codes-delete-VN')).not.toBeNull());
		await fireEvent.click(q('vat-codes-delete-VN')!);
		await waitFor(() => expect(q('vat-codes-delete-confirm')).not.toBeNull());
		await fireEvent.click(q('vat-codes-delete-confirm')!);
		await waitFor(() => expect(deleteMock).toHaveBeenCalledWith(1, 2));
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
	});

	it('installer le jeu suisse : confirmation, compte rendu détaillé, rechargement', async () => {
		installMock.mockResolvedValue({
			codesInstalled: ['VN'],
			codesSkipped: ['220', 'VR'],
			ratesInstalled: [],
			ratesSkipped: [
				{ category: 'normal', validFrom: '2018-01-01', reason: 'exists' },
				{ category: 'reduced', validFrom: '2018-01-01', reason: 'overlap' },
			],
		});
		render(Page);
		await waitFor(() => expect(q('vat-codes-install')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install')!);
		await waitFor(() => expect(q('vat-codes-install-confirm')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install-confirm')!);
		await waitFor(() => expect(q('vat-codes-install-report')).not.toBeNull());
		expect(q('vat-codes-report-codes-installed')!.textContent).toContain('VN');
		expect(q('vat-codes-report-codes-skipped')!.textContent).toContain('VR');
		expect(q('vat-codes-report-rates-installed')!.textContent).toContain('aucun');
		const skipped = q('vat-codes-report-rates-skipped')!.textContent!;
		expect(skipped).toContain('déjà présent');
		expect(skipped).toContain('un taux actif de la catégorie couvre déjà la période');
		expect(skipped).toContain('01.01.2018');
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		// tva1-2b (AC-1) : les formulaires rechargent leurs listes de taux.
		expect(resetCacheMock).toHaveBeenCalled();
	});

	it('installation refusée : le cache des taux est vidé aussi (tva1-2b, AC-1)', async () => {
		installMock.mockRejectedValue({ code: 'INTERNAL_ERROR', status: 500, message: 'Coupure.' });
		render(Page);
		await waitFor(() => expect(q('vat-codes-install')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install')!);
		await waitFor(() => expect(q('vat-codes-install-confirm')).not.toBeNull());
		await fireEvent.click(q('vat-codes-install-confirm')!);
		await waitFor(() => expect(toast.error).toHaveBeenCalled());
		expect(resetCacheMock).toHaveBeenCalled();
	});

	it('catégories proposées au dialogue : sans doublon ni exempt', async () => {
		render(Page);
		await waitFor(() => expect(q('vat-codes-new')).not.toBeNull());
		await fireEvent.click(q('vat-codes-new')!);
		await waitFor(() => expect(q('vat-codes-field-category')).not.toBeNull());
		const values = Array.from((q('vat-codes-field-category') as HTMLSelectElement).options).map(
			(o) => o.value,
		);
		expect(values).toEqual(['normal', 'reduced']);
	});

	it('échec de lecture des catégories : dit la cause au lieu de se taire (L-3)', async () => {
		ratesMock.mockRejectedValue({ code: 'X', message: 'taux illisibles', status: 500 });
		render(Page);
		await waitFor(() => expect(q('vat-codes-row-VN')).not.toBeNull());
		await waitFor(() => expect(toast.error).toHaveBeenCalledWith('taux illisibles'));
	});

	it('erreur de chargement montrée', async () => {
		listMock.mockRejectedValue({ code: 'X', message: 'panne', status: 500 });
		render(Page);
		await waitFor(() => expect(q('vat-codes-load-error')?.textContent).toContain('panne'));
	});
});
