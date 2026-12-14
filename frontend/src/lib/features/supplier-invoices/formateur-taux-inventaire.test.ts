/**
 * Story 85-7b (AC-13, AC-19, E86-24) — **un seul formateur de taux à l'écran** : aucune occurrence
 * de `formatVatRate` sous `features/supplier-invoices` ni sous `routes/(app)/supplier-invoices` ;
 * les taux passent par `formatSwissRate` et le gabarit `common-vat-rate`. Garde anti-silence : la
 * collecte lit au moins les fichiers de la ligne, du formulaire et de la fiche.
 */
import { describe, it, expect } from 'vitest';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ici = dirname(fileURLToPath(import.meta.url));
const RACINES = [ici, resolve(ici, '../../../routes/(app)/supplier-invoices')];

function sources(dossier: string): string[] {
	return readdirSync(dossier).flatMap((n) => {
		const p = join(dossier, n);
		if (statSync(p).isDirectory()) return sources(p);
		return /\.(ts|svelte)$/.test(n) && !n.endsWith('.test.ts') ? [p] : [];
	});
}

describe('inventaire du formateur de taux (AC-13)', () => {
	const fichiers = RACINES.flatMap(sources);

	it('la collecte ne passe pas à vide', () => {
		const noms = fichiers.map((f) => f.split('/').slice(-2).join('/'));
		expect(noms).toContain('supplier-invoices/SupplierInvoiceLine.svelte');
		expect(noms).toContain('supplier-invoices/SupplierInvoiceForm.svelte');
		expect(noms).toContain('[id]/+page.svelte');
	});

	it('aucune occurrence de `formatVatRate`', () => {
		const fautifs = fichiers.filter((f) => readFileSync(f, 'utf-8').includes('formatVatRate'));
		expect(fautifs).toEqual([]);
	});
});
