/**
 * Story 82-3c (AC-6, AC-1 bis) — le compte rendu, générique : d'autres libellés (ceux de
 * l'appariement, 82-4b) passent en paramètres ; le rejeu n'apparaît que pour un refus
 * d'accusé et un appelant qui l'offre.
 */
import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import VatRecodingReport from './VatRecodingReport.svelte';
import { construireRapport, envoyerLots } from './vat-recoding-envoi';

const AUTRES = {
	reussies: (n: number) => `Écritures appariées : ${n}`,
	refusees: (n: number) => `rejetées : ${n}`,
	paireUnCote: (x: string) => `Paire ${x} incomplète.`,
};

describe('VatRecodingReport', () => {
	it('d’autres libellés, sans seconde copie du composant', () => {
		const rapport = construireRapport(
			{
				accepted: [{ entryId: 1, version: 2, lines: [] }],
				failed: [{ entryId: 2, errorCode: 'OPTIMISTIC_LOCK_CONFLICT', details: null }],
				erreurGlobale: null,
				reponsePerdue: false,
				lotsNonEnvoyes: false,
			},
			(id) => ({ numero: id + 10, date: '2024-01-01', partenaire: id === 1 ? { id: 9, numero: 19 } : null }),
		);
		render(VatRecodingReport, { rapport, libelles: AUTRES });
		expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures appariées : 1 · rejetées : 1');
		expect(screen.getByTestId('vat-recoding-report-refused-2').textContent).toContain('a changé depuis l’affichage');
		expect(screen.getByTestId('vat-recoding-report-pair-1').textContent).toBe('Paire 19 incomplète.');
		expect(screen.getByTestId('vat-recoding-report').getAttribute('aria-live')).toBe('polite');
		expect(screen.queryByTestId('vat-recoding-report-replay')).toBeNull();
	});

	it('rejeu : offert pour un refus d’accusé quand l’appelant le fournit', async () => {
		const rapport = construireRapport(
			{
				accepted: [],
				failed: [{ entryId: 3, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD', details: { entryCount: 1, fiscalYears: [], lockedThrough: null } }],
				erreurGlobale: null,
				reponsePerdue: false,
				lotsNonEnvoyes: false,
			},
			() => null,
		);
		const onRejouer = vi.fn();
		render(VatRecodingReport, { rapport, libelles: AUTRES, onRejouer });
		await fireEvent.click(screen.getByTestId('vat-recoding-report-replay'));
		expect(onRejouer).toHaveBeenCalledTimes(1);
	});
});

describe('envoyerLots', () => {
	it('les lots partent l’un après l’autre ; une réponse perdue arrête sans renvoi', async () => {
		const envoyer = vi
			.fn()
			.mockResolvedValueOnce({ accepted: [{ entryId: 1, version: 2, lines: [] }], failed: [] })
			.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: '' });
		const lot = { entries: [], acknowledgeClosedPeriods: false };
		const r = await envoyerLots([lot, lot, lot], envoyer);
		expect(envoyer).toHaveBeenCalledTimes(2);
		expect(r).toMatchObject({ reponsePerdue: true, erreurGlobale: null, lotsNonEnvoyes: true });
		expect(r.accepted).toHaveLength(1);
	});
});
