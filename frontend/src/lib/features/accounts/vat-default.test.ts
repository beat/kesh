// Story 81-5b (AC-1) — le champ « Code TVA par défaut » : options, affichage, envoi.
//
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { describe, it, expect } from 'vitest';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
import {
	registrationOf,
	vatDefaultFieldForCreate,
	vatDefaultFieldForUpdate,
	vatDefaultOptions,
	vatDefaultShown,
	type Lecture,
} from './vat-default';

function code(id: number, active = true): VatCodeResponse {
	return {
		id,
		code: `C${id}`,
		label: `Code ${id}`,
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

const INSCRITE = { registrations: [{ id: 1 }], years: [], rules: [] } as unknown as VatSettingsResponse;
const NON_INSCRITE = { registrations: [], years: [], rules: [] } as unknown as VatSettingsResponse;

const loaded = <T>(value: T): Lecture<T> => ({ etat: 'loaded', value });
const PENDING = { etat: 'pending' } as const;
const FAILED = { etat: 'failed' } as const;

describe('vatDefaultOptions', () => {
	it('les codes actifs, plus le code inactif du compte ouvert (mutation : filtre sur la valeur choisie)', () => {
		const codes = [code(1), code(2, false), code(3, false)];
		expect(vatDefaultOptions(codes, null).map((c) => c.id)).toEqual([1]);
		expect(vatDefaultOptions(codes, 2).map((c) => c.id)).toEqual([1, 2]);
		expect(vatDefaultOptions(codes, 1).map((c) => c.id)).toEqual([1]);
	});
});

describe('registrationOf', () => {
	it('quatre valeurs : en vol, inscrite, non inscrite, illisible', () => {
		expect(registrationOf(PENDING)).toBe('pending');
		expect(registrationOf(loaded(INSCRITE))).toBe('registered');
		expect(registrationOf(loaded(NON_INSCRITE))).toBe('not_registered');
		expect(registrationOf(FAILED)).toBe('unknown');
	});
});

describe('vatDefaultShown — tableau de vérité', () => {
	const settings: [Lecture<VatSettingsResponse>, string][] = [
		[loaded(INSCRITE), 'registered'],
		[loaded(NON_INSCRITE), 'not_registered'],
		[FAILED, 'unknown'],
		[PENDING, 'pending'],
	];
	const codes = [code(1), code(2, false)];

	it.each(settings)('liste chargée, compte sans défaut (%s / %s)', (s, registration) => {
		const attendu = registration === 'registered' || registration === 'unknown';
		expect(vatDefaultShown(loaded(codes), s, null)).toBe(attendu);
	});

	it.each(settings)('liste chargée, compte qui porte un défaut : toujours affiché (%s / %s)', (s) => {
		expect(vatDefaultShown(loaded(codes), s, 2)).toBe(true);
	});

	it.each(settings)('liste en vol ou en échec : toujours masqué, défaut porté compris (%s / %s)', (s) => {
		for (const liste of [PENDING, FAILED] as const) {
			expect(vatDefaultShown(liste, s, null)).toBe(false);
			expect(vatDefaultShown(liste, s, 2)).toBe(false);
		}
	});

	it('liste chargée sans code actif, société inscrite : masqué', () => {
		expect(vatDefaultShown(loaded([code(2, false)]), loaded(INSCRITE), null)).toBe(false);
	});
});

describe('vatDefaultFieldForCreate', () => {
	it('la clé seulement si un code est choisi et le champ affiché (mutation : `shown` ignoré)', () => {
		expect(vatDefaultFieldForCreate('', true)).toEqual({});
		expect(vatDefaultFieldForCreate('7', true)).toEqual({ defaultVatCodeId: 7 });
		expect(vatDefaultFieldForCreate('7', false)).toEqual({});
	});
});

describe('vatDefaultFieldForUpdate', () => {
	it('absente si inchangée, null si retirée, l’identifiant si changée', () => {
		expect(vatDefaultFieldForUpdate({}, '', true)).toEqual({});
		expect(vatDefaultFieldForUpdate({ defaultVatCodeId: 7 }, '7', true)).toEqual({});
		expect(vatDefaultFieldForUpdate({ defaultVatCodeId: 7 }, '', true)).toEqual({ defaultVatCodeId: null });
		expect(vatDefaultFieldForUpdate({ defaultVatCodeId: 7 }, '8', true)).toEqual({ defaultVatCodeId: 8 });
		expect(vatDefaultFieldForUpdate({}, '8', true)).toEqual({ defaultVatCodeId: 8 });
	});

	it('champ masqué : jamais la clé, même vidée (mutation : un null part sur un échec de chargement, C-5-8)', () => {
		expect(vatDefaultFieldForUpdate({ defaultVatCodeId: 7 }, '', false)).toEqual({});
		expect(vatDefaultFieldForUpdate({}, '8', false)).toEqual({});
	});
});
