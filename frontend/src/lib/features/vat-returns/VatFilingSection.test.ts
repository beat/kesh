// Story 84-3b (AC-2) — la section, seule propriétaire de la liste de l'année : lue à chaque
// changement d'année et jamais au changement de période seule ; réponse tardive ignorée ; le
// décompte de la période lu quand la période change ; un geste réussi relit la liste puis le
// décompte ; rôle lu de la session (Lecteur : pas de bouton).

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	listVatReturns: vi.fn(),
	getVatReturn: vi.fn(),
	createVatReturn: vi.fn(),
	fileVatReturn: vi.fn(),
	deleteVatReturn: vi.fn(),
	downloadVatReturnXml: vi.fn(),
}));

vi.mock('./vat-returns.api', () => m);
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: h.traduireAvec({}), i18nLocale: () => 'fr-CH' };
});

import { authState } from '$lib/app/stores/auth.svelte';
import VatFilingSection from './VatFilingSection.svelte';
import { annee, decompte, differee, formServi } from './vat-returns.test-helper';
import type { VatReturnsOfYear } from './vat-returns.types';

function connecter(role: 'Admin' | 'Comptable' | 'Consultation') {
	authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 }, { broadcast: false });
}

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
	connecter('Comptable');
	m.listVatReturns.mockImplementation(async (y: number) => annee(y, 'quarterly', { 2: { status: 'draft', draftId: 7 } }));
	m.getVatReturn.mockImplementation(async (id: number) => decompte({ id }));
});

function rendre(year = 2025, period: number | null = 1) {
	return render(VatFilingSection, { year, period, formState: formServi() });
}

describe('VatFilingSection — lectures (AC-2)', () => {
	it('changer de période ne relit pas la liste ; le décompte de la période est lu', async () => {
		const r = rendre(2025, 1);
		await screen.findByTestId('vat-returns-overview');
		expect(m.listVatReturns).toHaveBeenCalledTimes(1);
		expect(m.getVatReturn).not.toHaveBeenCalled();
		await r.rerender({ year: 2025, period: 2, formState: formServi() });
		await screen.findByTestId('vat-returns-draft');
		expect(m.listVatReturns).toHaveBeenCalledTimes(1);
		expect(m.getVatReturn).toHaveBeenCalledWith(7);
	});

	it('deux changements d’année rapides, la première réponse arrivant la dernière : seule la seconde s’affiche', async () => {
		const a = differee<VatReturnsOfYear>();
		const b = differee<VatReturnsOfYear>();
		m.listVatReturns.mockReset();
		m.listVatReturns.mockImplementationOnce(() => a.promise).mockImplementationOnce(() => b.promise);
		const r = rendre(2024, 1);
		await r.rerender({ year: 2025, period: 1, formState: formServi() });
		b.resolve(annee(2025));
		await screen.findByTestId('vat-returns-overview');
		a.resolve(annee(2024, 'monthly'));
		await new Promise((x) => setTimeout(x, 0));
		expect(screen.getAllByTestId(/^vat-returns-overview-row-/)).toHaveLength(4);
		expect(screen.getByTestId('vat-returns-overview-row-1').textContent).toContain('2025');
	});

	it('un geste réussi relit la liste puis le décompte', async () => {
		m.listVatReturns.mockReset();
		m.listVatReturns
			.mockResolvedValueOnce(annee(2025))
			.mockResolvedValueOnce(annee(2025, 'quarterly', { 1: { status: 'draft', draftId: 11 } }));
		m.createVatReturn.mockResolvedValue(decompte({ id: 11 }));
		rendre(2025, 1);
		await fireEvent.click(await screen.findByTestId('vat-returns-prepare'));
		await waitFor(() => expect(m.listVatReturns).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(m.getVatReturn).toHaveBeenCalledWith(11));
		expect(await screen.findByTestId('vat-returns-draft')).toBeTruthy();
		expect(m.listVatReturns.mock.invocationCallOrder[1]).toBeLessThan(m.getVatReturn.mock.invocationCallOrder[0]);
	});

	it('Lecteur : la vue d’ensemble, pas de bouton Préparer', async () => {
		connecter('Consultation');
		rendre(2025, 1);
		await screen.findByTestId('vat-returns-overview');
		expect(screen.queryByTestId('vat-returns-prepare')).toBeNull();
		expect(screen.getByTestId('vat-returns-none-readonly')).toBeTruthy();
	});

	it('décompte disparu (404 à la lecture) : la liste se relit', async () => {
		m.getVatReturn.mockRejectedValueOnce({ status: 404, code: 'VAT_RETURN_NOT_FOUND', message: 'introuvable' });
		rendre(2025, 2);
		await waitFor(() => expect(m.listVatReturns).toHaveBeenCalledTimes(2));
	});
});
