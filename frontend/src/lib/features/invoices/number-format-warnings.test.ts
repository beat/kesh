// #1046, #1058, #1121 — les avis d'un format de numérotation admis.
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, _fallback: string, args?: Record<string, string | number>) =>
		args?.names ? `${key} : ${args.names}` : key,
}));

import { numberFormatWarnings, qrRefusedChars } from './number-format-warnings';

const K = 'invoices-format-warn-';
const year = (name: string, startDate: string, status: 'Open' | 'Closed' = 'Open') => ({
	name,
	startDate,
	status,
});
const Y2026 = year('2026', '2026-01-01');
const court = year('2026 bis', '2026-07-01');
const facture = { qr: true };

describe('qrRefusedChars (#952)', () => {
	it.each([
		['Müller & Söhne — « Łódź »', []],
		['Rene\u0301', []],
		['東京 東', ['東', '京']],
		['A\u200BB', ['U+200B']],
		['un…', ['…']],
	])('%s', (texte, attendu) => {
		expect(qrRefusedChars(texte)).toEqual(attendu);
	});
});

describe('numberFormatWarnings', () => {
	it('le format par défaut, des exercices ordinaires : aucun avis', () => {
		const years = [year('2025', '2025-01-01', 'Closed'), Y2026];
		expect(numberFormatWarnings('F-{YEAR}-{SEQ:04}', years, facture)).toEqual([]);
		expect(numberFormatWarnings('{FY}/{SEQ:06}', years, facture)).toEqual([]);
	});

	it('ni {YEAR} ni {FY} : le numéro reviendrait à chaque exercice, même sans exercice lu', () => {
		expect(numberFormatWarnings('FACT{SEQ}', [], facture)).toEqual([`${K}no-year`]);
		expect(numberFormatWarnings('AV{SEQ}', [], { qr: false })).toEqual([`${K}no-year`]);
	});

	it('sans compteur : aucun avis, l’écran le dit déjà', () => {
		expect(numberFormatWarnings('FACT', [], facture)).toEqual([]);
	});

	it('{YEAR} seul et deux exercices de la même année : nommés, sauf s’ils sont clos', () => {
		expect(numberFormatWarnings('F-{YEAR}-{SEQ}', [Y2026, court], facture)).toEqual([
			`${K}same-year : 2026, 2026 bis`,
		]);
		expect(numberFormatWarnings('F-{FY}-{SEQ}', [Y2026, court], facture)).toEqual([]);
		const clos = [Y2026, court].map((y) => ({ ...y, status: 'Closed' as const }));
		expect(numberFormatWarnings('F-{YEAR}-{SEQ}', clos, facture)).toEqual([]);
	});

	it('une tabulation : avis pour la facture, non pour l’avoir, qui n’a pas de QR', () => {
		expect(numberFormatWarnings('F\t{YEAR}-{SEQ}', [], facture)).toEqual([`${K}tab`]);
		expect(numberFormatWarnings('F\t{YEAR}-{SEQ}', [], { qr: false })).toEqual([]);
	});

	it('{FY} et un nom long ou à accolade : le numéro serait refusé', () => {
		// 50 caractères, le maximum de la colonne ; « F-- » et six chiffres : 59 octets, admis.
		const long = year('x'.repeat(50), '2026-01-01');
		expect(numberFormatWarnings('F-{FY}-{SEQ}', [long], facture)).toEqual([]);
		// Le même en lettres accentuées, deux octets chacune.
		const accents = year('é'.repeat(30), '2027-01-01');
		const accolade = year('Ex {2028}', '2028-01-01');
		expect(numberFormatWarnings('F-{FY}-{SEQ}', [long, accents, accolade], facture)).toEqual([
			`${K}year-name : ${accents.name}, ${accolade.name}`,
		]);
		// Sans {FY}, le nom n'entre pas dans le numéro.
		expect(numberFormatWarnings('F-{YEAR}-{SEQ}', [accolade], facture)).toEqual([]);
	});

	it('{FY} et un signe hors du jeu de la QR-facture : avis pour la facture seulement', () => {
		const points = year('2026…', '2026-01-01');
		const tiret = year('2027–2028', '2027-07-01');
		expect(numberFormatWarnings('{FY}/{SEQ}', [points, tiret], facture)).toEqual([
			`${K}year-qr : 2026…`,
		]);
		expect(numberFormatWarnings('{FY}/{SEQ}', [points], { qr: false })).toEqual([]);
	});
});
