// Story 84-3b (AC-1, AC-3, AC-7, AC-8, C-3b-8, C-3b-13, C-3b-14) — libellés des statuts et des
// genres (switch littéraux, valeur inconnue brute), notice réduite au repli (jamais le code brut),
// abréviation d'empreinte, montant au signe dit en lettres, condition d'écriture.

import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : fallback,
}));

import {
	VAT_RETURN_NOTICE_CODES,
	shortHash,
	vatReturnKindLabel,
	vatReturnNoticeLabel,
	vatReturnPayablePhrase,
	vatReturnStatusLabel,
} from './vat-returns-labels';
import { canWriteVatReturns } from './vat-returns-access';

afterEach(() => vi.restoreAllMocks());

describe('vatReturnStatusLabel', () => {
	it('les cinq statuts, et une valeur inconnue brute', () => {
		expect(vatReturnStatusLabel('none')).toBe('Non déposée');
		expect(vatReturnStatusLabel('draft')).toBe('Brouillon');
		expect(vatReturnStatusLabel('filed')).toBe('Déposée');
		expect(vatReturnStatusLabel('reopened')).toBe('Rouverte');
		expect(vatReturnStatusLabel('superseded')).toBe('Remplacée');
		expect(vatReturnStatusLabel('archived')).toBe('archived');
	});
});

describe('vatReturnKindLabel', () => {
	it('les trois genres, et un genre inconnu brut', () => {
		expect(vatReturnKindLabel('initial')).toBe('Décompte initial');
		expect(vatReturnKindLabel('correction')).toBe('Décompte rectificatif');
		expect(vatReturnKindLabel('annual')).toBe('Concordance annuelle');
		expect(vatReturnKindLabel('x')).toBe('x');
	});
});

describe('vatReturnNoticeLabel (C-3b-13)', () => {
	it('liste des codes vide ; toute notice prend la phrase générique et un console.warn, jamais le code', () => {
		expect(VAT_RETURN_NOTICE_CODES).toEqual([]);
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		const t = vatReturnNoticeLabel({ code: 'BOOKS_LOCK_COVERS_PERIOD', params: { periodEnd: '2025-06-30' } });
		expect(t).toContain('point à vérifier');
		expect(t).not.toContain('BOOKS_LOCK_COVERS_PERIOD');
		expect(warn).toHaveBeenCalledTimes(1);
	});
});

describe('shortHash (C-3b-14)', () => {
	it('plus de douze caractères : les douze premiers suivis de « … »', () => {
		expect(shortHash('abcdef0123456789')).toBe('abcdef012345…');
	});
	it('douze caractères et moins : inchangée', () => {
		expect(shortHash('abcdef012345')).toBe('abcdef012345');
		expect(shortHash('abc')).toBe('abc');
	});
});

describe('vatReturnPayablePhrase', () => {
	it('positif ou nul : à payer ; négatif : à recevoir, montant sans signe', () => {
		expect(vatReturnPayablePhrase('338.89')).toBe('338.89 à payer à l’AFC');
		expect(vatReturnPayablePhrase('0.00')).toBe('0.00 à payer à l’AFC');
		expect(vatReturnPayablePhrase('-0.00')).toBe('0.00 à payer à l’AFC');
		expect(vatReturnPayablePhrase('-1250.50')).toBe('1’250.50 à recevoir de l’AFC');
	});
});

describe('canWriteVatReturns', () => {
	it('Administrateur et Comptable ; ni Consultation ni absence de rôle', () => {
		expect(canWriteVatReturns('Admin')).toBe(true);
		expect(canWriteVatReturns('Comptable')).toBe(true);
		expect(canWriteVatReturns('Consultation')).toBe(false);
		expect(canWriteVatReturns(undefined)).toBe(false);
		expect(canWriteVatReturns(null)).toBe(false);
	});
});
