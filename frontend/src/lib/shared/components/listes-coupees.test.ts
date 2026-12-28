/** #998 : une liste de choix coupée le dit, et ne le dit que si elle l'est. */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
const listContacts = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/contacts/contacts.api')>()),
	listContacts,
}));
const listProducts = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/products/products.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/products/products.api')>()),
	listProducts,
}));

import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
import ContactPicker from '$lib/components/invoices/ContactPicker.svelte';
import ProductPicker from '$lib/components/invoices/ProductPicker.svelte';

const comptes = (n: number) =>
	Array.from({ length: n }, (_, i) => ({ id: i + 1, number: String(1000 + i), name: `Compte ${i}`, active: true, postable: true, accountType: 'Asset' })) as never;
const avis = () => document.querySelector('[data-testid="truncated-list-notice"]');

afterEach(() => cleanup());

describe('compte de contrepartie', () => {
	it('vingt et un comptes : vingt montrés, l’avis est sous la liste, le champ y renvoie', async () => {
		const { getByRole, getAllByRole } = render(AccountAutocomplete, { accounts: comptes(21), value: null, onSelect: () => {} });
		await fireEvent.focus(getByRole('combobox'));
		expect(getAllByRole('option')).toHaveLength(20);
		expect(avis()?.textContent).toContain('20 résultats affichés sur 21');
		expect(getByRole('combobox').getAttribute('aria-describedby')).toBe(avis()!.id);
		expect(getByRole('listbox').contains(avis()), 'hors de la zone qui défile').toBe(false);
		// Un clic sur l'avis ne prend pas le focus : la liste et la saisie restent.
		expect(await fireEvent.mouseDown(avis()!)).toBe(false);
	});

	it('vingt comptes, ou une saisie qui en garde moins : aucun avis', async () => {
		const { getByRole, rerender } = render(AccountAutocomplete, { accounts: comptes(20), value: null, onSelect: () => {} });
		await fireEvent.focus(getByRole('combobox'));
		expect(avis()).toBeNull();
		await rerender({ accounts: comptes(21) });
		expect(avis()).not.toBeNull();
		await fireEvent.input(getByRole('combobox'), { target: { value: '1020' } });
		expect(avis()).toBeNull();
		expect(getByRole('combobox').getAttribute('aria-describedby')).toBeNull();
	});
});

describe('contacts et produits', () => {
	it.each([
		[51, true],
		[1, false],
	])('contacts, total %i', async (total, dit) => {
		listContacts.mockResolvedValue({ items: [{ id: 1, name: 'Client A' }], total });
		const { getByRole, findByRole } = render(ContactPicker, { selected: null, onSelect: () => {} } as never);
		// Le focus seul n'ouvre pas la liste des contacts (#2300).
		await fireEvent.click(getByRole('combobox'));
		await findByRole('option');
		expect(avis() !== null).toBe(dit);
		expect(getByRole('combobox').getAttribute('aria-describedby')).toBe(avis()?.id ?? null);
		expect(getByRole('listbox').contains(avis())).toBe(false);
	});

	it('contacts : l’avis s’ajoute à la description du champ, sans la remplacer (mutation : un seul des deux identifiants)', async () => {
		listContacts.mockResolvedValue({ items: [{ id: 1, name: 'Client A' }], total: 51 });
		const { getByRole, findByRole } = render(ContactPicker, { selected: null, onSelect: () => {}, 'aria-describedby': 'erreur-client' } as never);
		expect(getByRole('combobox').getAttribute('aria-describedby')).toBe('erreur-client');
		await fireEvent.click(getByRole('combobox'));
		await findByRole('option');
		expect(getByRole('combobox').getAttribute('aria-describedby')).toBe(`erreur-client ${avis()!.id}`);
	});

	it.each([
		[51, true],
		[1, false],
	])('produits, total %i', async (total, dit) => {
		listProducts.mockResolvedValue({ items: [{ id: 1, name: 'Article A', unitPrice: '1.0000', vatRate: '8.10' }], total });
		const { findByText, getByRole } = render(ProductPicker, { open: true, onOpenChange: () => {}, onSelect: () => {} });
		await findByText('Article A');
		expect(avis() !== null).toBe(dit);
		expect(getByRole('searchbox').getAttribute('aria-describedby')).toBe(avis()?.id ?? null);
		expect(avis()?.closest('.overflow-auto') ?? null).toBeNull();
	});

	it('produits : une recherche refusée après une liste coupée n’a plus d’avis', async () => {
		listProducts.mockResolvedValueOnce({ items: [{ id: 1, name: 'Article A', unitPrice: '1.0000', vatRate: '8.10' }], total: 51 });
		listProducts.mockRejectedValueOnce(new Error('panne'));
		const { findByText, getByRole } = render(ProductPicker, { open: true, onOpenChange: () => {}, onSelect: () => {} });
		await findByText('Article A');
		expect(avis()).not.toBeNull();
		await fireEvent.input(getByRole('searchbox'), { target: { value: 'x' } });
		await findByText('Aucun produit');
		expect(avis()).toBeNull();
		expect(getByRole('searchbox').getAttribute('aria-describedby')).toBeNull();
	});
});
