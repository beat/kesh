/**
 * Story tva1-1b (#394, AC-4) — client API des codes TVA : routes, corps, et le `PUT`
 * d'un code reçu qui renvoie ses valeurs telles quelles (clé de libellé brute, part
 * déductible en chaîne, équivalences, version).
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const get = vi.fn();
const post = vi.fn();
const put = vi.fn();
const del = vi.fn();
vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: {
		get: (...a: unknown[]) => get(...a),
		post: (...a: unknown[]) => post(...a),
		put: (...a: unknown[]) => put(...a),
		delete: (...a: unknown[]) => del(...a),
	},
}));

import {
	listVatCodes,
	createVatCode,
	updateVatCode,
	deleteVatCode,
	installSwissSet,
	payloadOf,
} from './vat-codes.api';
import type { VatCodeResponse } from './vat-codes.types';

const VN: VatCodeResponse = {
	id: 7,
	code: 'VN',
	label: 'vat-code-std-vn',
	kind: 'sale',
	formBox: null,
	rateCategory: 'normal',
	methods: ['effective'],
	deductiblePct: '100.00',
	active: true,
	version: 3,
	inUse: true,
	equivalences: [{ method: 'flat_rate', equivalentCodeId: 12 }],
};

beforeEach(() => {
	vi.resetAllMocks();
});

describe('client API des codes TVA', () => {
	it('liste tous les codes, inactifs compris, en une lecture', async () => {
		get.mockResolvedValue([]);
		await listVatCodes();
		expect(get).toHaveBeenCalledWith('/api/v1/vat-codes?includeInactive=true');
	});

	it('crée par POST et modifie par PUT avec la version', async () => {
		const p = payloadOf(VN);
		await createVatCode(p);
		expect(post).toHaveBeenCalledWith('/api/v1/vat-codes', p);
		await updateVatCode(7, { ...p, version: 3 });
		expect(put).toHaveBeenCalledWith('/api/v1/vat-codes/7', { ...p, version: 3 });
	});

	it('supprime par DELETE avec le corps { version }', async () => {
		await deleteVatCode(7, 3);
		expect(del).toHaveBeenCalledWith('/api/v1/vat-codes/7', { version: 3 });
	});

	it('installe le jeu suisse par POST sans corps', async () => {
		await installSwissSet();
		expect(post).toHaveBeenCalledWith('/api/v1/vat-codes/swiss-set');
	});

	it('payloadOf renvoie les valeurs reçues telles quelles — label brut, part en chaîne', () => {
		expect(payloadOf(VN)).toEqual({
			code: 'VN',
			label: 'vat-code-std-vn',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100.00',
			active: true,
			equivalences: [{ method: 'flat_rate', equivalentCodeId: 12 }],
		});
	});

	it('désactiver : PUT plein, label brut (jamais traduit), équivalences et version reçues', async () => {
		put.mockResolvedValue({ ...VN, active: false, version: 4 });
		await updateVatCode(VN.id, { ...payloadOf(VN), active: false, version: VN.version });
		expect(put).toHaveBeenCalledWith('/api/v1/vat-codes/7', {
			code: 'VN',
			label: 'vat-code-std-vn',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100.00',
			active: false,
			equivalences: [{ method: 'flat_rate', equivalentCodeId: 12 }],
			version: 3,
		});
	});
});
