/**
 * Les emplois d'un compte hors des paramètres de facturation (#939) : comptes bancaires, règles
 * d'affectation, articles. L'archivage avertit et laisse faire. Les paramètres, eux, sont nommés par
 * le serveur (`ACCOUNT_DESIGNATED_IN_SETTINGS`). Les brouillons ne sont pas cherchés : aucune liste de
 * l'API ne rend le compte de leurs lignes.
 */
import { listBankAccounts } from '$lib/features/bank-accounts/bank-accounts.api';
import { bankAccountName } from '$lib/features/bank-accounts/format';
import { listProducts } from '$lib/features/products/products.api';
import { listRules } from '$lib/features/reconciliation/rules/rules.api';
import type { AccountResponse } from './accounts.types';

export interface AccountUsages {
	/** Ouverts. */
	bankAccounts: string[];
	/** Clos : en lecture seule, mais ils se rouvrent. */
	closedBankAccounts: string[];
	rules: string[];
	products: string[];
	/** Une des lectures a échoué : les listes sont peut-être incomplètes. */
	incomplete: boolean;
}

/** Les plafonds de page du serveur (`MAX_LIST_LIMIT` des articles, `PER_PAGE_MAX` des règles). */
const PRODUCTS_PAGE = 100;
const RULES_PAGE = 200;

async function bankAccountsUsing(id: number): Promise<{ open: string[]; closed: string[] }> {
	const using = (await listBankAccounts(false, true)).filter((b) =>
		[
			b.journalAccountId,
			b.paypal?.feeAccountId,
			b.wise?.feeAccountId,
			b.stripe?.feeAccountId,
		].includes(id),
	);
	return {
		open: using.filter((b) => !b.closedOn).map(bankAccountName),
		closed: using.filter((b) => b.closedOn).map(bankAccountName),
	};
}

/** Les règles d'affectation actives dont `id` est la contrepartie. */
export async function rulesUsing(id: number): Promise<string[]> {
	const names: string[] = [];
	for (let page = 1; ; page++) {
		const res = await listRules(page, RULES_PAGE, true);
		names.push(...res.items.filter((r) => r.counterpartyAccountId === id).map((r) => r.label));
		if (res.items.length === 0 || page * RULES_PAGE >= res.total) return names;
	}
}

async function productsUsing(id: number): Promise<string[]> {
	const names: string[] = [];
	for (let offset = 0; ; offset += PRODUCTS_PAGE) {
		const res = await listProducts({ limit: PRODUCTS_PAGE, offset });
		names.push(...res.items.filter((p) => p.defaultRevenueAccountId === id).map((p) => p.name));
		if (res.items.length === 0 || offset + PRODUCTS_PAGE >= res.total) return names;
	}
}

/** Lit les emplois du compte ; une lecture qui échoue n'efface pas ce que les autres ont trouvé. */
export async function loadAccountUsages(
	account: Pick<AccountResponse, 'id'>,
): Promise<AccountUsages> {
	const [bankAccounts, rules, products] = await Promise.allSettled([
		bankAccountsUsing(account.id),
		rulesUsing(account.id),
		// Quel que soit le type : un compte de produit a pu en changer sans quitter ses articles.
		productsUsing(account.id),
	]);
	const names = (r: PromiseSettledResult<string[]>) => (r.status === 'fulfilled' ? r.value : []);
	return {
		bankAccounts: bankAccounts.status === 'fulfilled' ? bankAccounts.value.open : [],
		closedBankAccounts: bankAccounts.status === 'fulfilled' ? bankAccounts.value.closed : [],
		rules: names(rules),
		products: names(products),
		incomplete: [bankAccounts, rules, products].some((r) => r.status === 'rejected'),
	};
}
