// @vitest-environment node
/**
 * Story 85-4b (AC-18, AC-17) — **l'écriture des taux**, contrôlée sur les quatre catalogues et
 * sur le code :
 *
 * - le nombre s'écrit par `formatSwissRate` (virgule en français, point ailleurs, sans zéro
 *   final), le « % » est posé par le **gabarit** de chaque locale : `{ $rate } %` en français et en
 *   allemand (espace ordinaire), `{ $rate }%` en italien et en anglais ;
 * - la chaîne complète (`common-vat-rate`) égale celle du serveur (`format_vat_rate`, 85-4a AC-6) :
 *   mêmes vecteurs que `vat_lines_documents_tests.rs::format_vat_rate_rend_les_chaines_de_l_ecran` ;
 * - aucune clé de l'inventaire n'écrit un taux en dur ;
 * - aucun `formatVatRate` n'existe plus sous `frontend/src` (un seul formateur, C-4b-12).
 */
import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { formatSwissRate } from '$lib/shared/utils/amount-format';

const ici = dirname(fileURLToPath(import.meta.url));
const RACINE_FTL = resolve(ici, '../../../../crates/kesh-i18n/locales');
const RACINE_SRC = resolve(ici, '../..');
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;
type Locale = (typeof LOCALES)[number];

/** Les espaces insécables (U+00A0, U+202F), par leur point de code : la garde G1 en interdit la graphie. */
const INSECABLES = [0xa0, 0x202f].map((p) => String.fromCharCode(p));

function catalogue(locale: Locale): Map<string, string> {
	const texte = readFileSync(join(RACINE_FTL, locale, 'messages.ftl'), 'utf-8');
	const m = new Map<string, string>();
	for (const ligne of texte.split('\n')) {
		const r = /^([a-z0-9-]+) = (.*)$/.exec(ligne);
		if (r) m.set(r[1], r[2]);
	}
	return m;
}
const CATALOGUES = Object.fromEntries(LOCALES.map((l) => [l, catalogue(l)])) as Record<Locale, Map<string, string>>;

/** L'inventaire de l'AC-18 : chaque clé, et les variables qui portent un taux. */
const INVENTAIRE: Record<string, string[]> = {
	'common-vat-rate': ['rate'],
	'common-vat-rate-option-not-valid-at-date': ['rate'],
	'invoice-line-vat-rate-not-valid-at-date-error': ['rate'],
	'product-form-vat-disabled-help': ['rate'],
	'product-vat-exempt': ['rate'],
	'product-vat-reduced': ['rate'],
	'product-vat-special': ['rate'],
	'product-vat-normal': ['rate'],
	'product-vat-normal-2018': ['rate'],
	'product-vat-special-2018': ['rate'],
	'product-vat-reduced-2018': ['rate'],
	'vat-codes-select-option': ['rate'],
	'vat-codes-select-option-no-box': ['rate'],
	'vat-codes-select-option-foreign': ['rate'],
	'invoices-footer-vat': ['rate'],
	'invoices-warning-rate-from-code': ['sent', 'applied'],
	'invoices-warning-proposal-not-applied': ['rate', 'sent'],
	'invoices-warning-proposal-not-applied-no-rate': ['sent'],
	'invoice-line-vat-proposal-not-applied': ['rate'],
};

const AVEC_ESPACE: readonly Locale[] = ['fr-CH', 'de-CH'];

describe('écriture des taux — gabarits des quatre catalogues (AC-18)', () => {
	for (const [cle, variables] of Object.entries(INVENTAIRE)) {
		for (const locale of LOCALES) {
			it(`${cle} (${locale}) : « % » du gabarit, aucun taux en dur`, () => {
				const g = CATALOGUES[locale].get(cle);
				expect(g, `${cle} absente de ${locale}`).toBeDefined();
				for (const v of variables) {
					const espace = `{ $${v} } %`;
					const colle = `{ $${v} }%`;
					if (AVEC_ESPACE.includes(locale)) {
						expect(g).toContain(espace);
						expect(g).not.toContain(colle);
					} else {
						expect(g).toContain(colle);
						expect(g).not.toContain(espace);
					}
				}
				expect(g).not.toMatch(/\d+[.,]\d+\s?%/);
				for (const c of INSECABLES) expect(g).not.toContain(c);
			});
		}
	}
});

describe('écriture des taux — la chaîne complète, par locale (table commune d’85-4a)', () => {
	// Les mêmes cas que `format_vat_rate_rend_les_chaines_de_l_ecran` (`kesh-core`).
	const CAS: [string, Locale, string][] = [
		['8.10', 'fr-CH', '8,1 %'],
		['8.10', 'de-CH', '8.1 %'],
		['2.60', 'it-CH', '2.6%'],
		['8.10', 'en-CH', '8.1%'],
		['3.75', 'fr-CH', '3,75 %'],
		['0.00', 'fr-CH', '0 %'],
		['100.00', 'de-CH', '100 %'],
		['8', 'it-CH', '8%'],
		['0', 'en-CH', '0%'],
		['2.6', 'de-CH', '2.6 %'],
		['8.1000', 'fr-CH', '8,1 %'],
	];
	it.each(CAS)('%s en %s → « %s »', (taux, locale, attendu) => {
		const gabarit = CATALOGUES[locale].get('common-vat-rate') as string;
		expect(gabarit.replace('{ $rate }', formatSwissRate(taux, locale))).toBe(attendu);
	});
});

describe('écriture des taux — un seul formateur (C-4b-12)', () => {
	function fichiers(dir: string): string[] {
		return readdirSync(dir).flatMap((n) => {
			const p = join(dir, n);
			if (statSync(p).isDirectory()) return fichiers(p);
			return /\.(ts|svelte)$/.test(n) ? [p] : [];
		});
	}
	it('aucun `formatVatRate` sous `frontend/src` (ce fichier excepté)', () => {
		const ceFichier = fileURLToPath(import.meta.url);
		const porteurs = fichiers(RACINE_SRC).filter(
			(f) => f !== ceFichier && readFileSync(f, 'utf-8').includes('formatVatRate'),
		);
		expect(porteurs).toEqual([]);
	});

	it('la ligne de texte du type de prix unique est aux quatre catalogues', () => {
		for (const locale of LOCALES) expect(CATALOGUES[locale].has('products-price-type-net-only'), locale).toBe(true);
	});
});
