// Story 81-5b (AC-1, C-5-27) — le tableau de vérité du prédicat partagé.

import { describe, it, expect } from 'vitest';
import { showVatCodeField, type VatRegistrationState } from './vat-code-visibility';

const REGISTRATIONS: VatRegistrationState[] = ['registered', 'not_registered', 'unknown', 'pending'];

describe('showVatCodeField', () => {
	it.each(REGISTRATIONS)('code porté : affiché quelle que soit l’inscription (%s), code actif ou non', (registration) => {
		expect(showVatCodeField({ carriesCode: true, hasActiveCode: true, registration })).toBe(true);
		expect(showVatCodeField({ carriesCode: true, hasActiveCode: false, registration })).toBe(true);
	});

	it.each([
		['registered', true],
		['unknown', true],
		['not_registered', false],
		['pending', false],
	] as const)('sans code porté, avec un code actif, inscription %s → %s', (registration, attendu) => {
		expect(showVatCodeField({ carriesCode: false, hasActiveCode: true, registration })).toBe(attendu);
	});

	it.each(REGISTRATIONS)('sans code porté ni code actif : masqué (%s)', (registration) => {
		expect(showVatCodeField({ carriesCode: false, hasActiveCode: false, registration })).toBe(false);
	});
});
