/** Story 115-2b (#1609) — ce que la page ne montre pas d'elle-même : elle ne rend aucun geste sur un brouillon. */
import { describe, expect, it } from 'vitest';
import { originalPdfState } from './original-pdf';

describe('originalPdfState', () => {
	it('aucun geste sur un brouillon, même après un 410 (mutation : condition de statut retirée)', () => {
		const brouillon = { status: 'draft', pdfOrigin: 'external', pdfFrozenAt: '2026-03-02T09:00:00', emailedAt: null } as const;
		expect(originalPdfState(brouillon, true).gestures).toEqual([]);
		expect(originalPdfState({ ...brouillon, status: 'validated' }, true).gestures).toEqual(['replace', 'reattach', 'remove']);
	});

	it('« Retirer » : un original d’une facture de Kesh, jamais envoyée (#2316)', () => {
		const f = { status: 'validated', pdfOrigin: 'external', pdfFrozenAt: '2026-03-02T09:00:00', emailedAt: null } as const;
		const externe = { totalInclVat: '1', vatTotal: '0', paymentReference: null, totalDifference: '0', vatDifference: '0' };
		const offert = (p: object) => originalPdfState({ ...f, ...p }, false).gestures.includes('remove');
		expect(offert({})).toBe(true);
		expect(offert({ status: 'cancelled' })).toBe(true);
		expect(offert({ pdfFrozenAt: null })).toBe(true);
		expect(offert({ pdfOrigin: 'kesh' })).toBe(false);
		expect(offert({ emailedAt: '2026-03-03T09:00:00' })).toBe(false);
		expect(offert({ external: externe })).toBe(false);
		expect(offert({ status: 'draft' })).toBe(false);
	});
});
