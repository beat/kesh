// Story 81-5b (AC-1, C-5-26) — le prédicat unique des quatre rôles de TVA, miroir de
// `AccountRole::is_vat_account` (kesh-db).

import { describe, it, expect } from 'vitest';
import { ACCOUNT_ROLES } from '$lib/features/accounts/accounts.types';
import { isVatAccountRole } from './vat-lines';

describe('isVatAccountRole', () => {
	// Story 81-1c (AC-6) : les deux rôles de TVA étrangère s'y ajoutent.
	it('vrai pour les six rôles de TVA, faux pour les huit autres', () => {
		const vrais = ACCOUNT_ROLES.filter((r) => isVatAccountRole(r));
		expect(vrais).toEqual([
			'VatRecoverable',
			'VatPayable',
			'VatPayableDeferred',
			'VatRecoverableDeferred',
			'ForeignVatPayable',
			'ForeignVatRecoverable',
		]);
		expect(ACCOUNT_ROLES.length - vrais.length).toBe(8);
	});

	it('faux pour « Aucun » (null, ou la sentinelle vide) et pour une chaîne inconnue', () => {
		expect(isVatAccountRole(null)).toBe(false);
		expect(isVatAccountRole('')).toBe(false);
		expect(isVatAccountRole('VatSettlement')).toBe(false);
		expect(isVatAccountRole('vatpayable')).toBe(false);
	});
});
