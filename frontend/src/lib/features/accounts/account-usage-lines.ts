/**
 * Les phrases qui nomment les emplois d'un compte à archiver (#939) : celles de la fenêtre, et du
 * message d'après quand l'archivage est parti avant la fin de la recherche.
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { AccountUsages } from './account-usages';

/** Au-delà, le nombre des autres : la fenêtre reste lisible. */
const SHOWN = 5;

export function names(list: string[]): string {
	const shown = list.slice(0, SHOWN).join(', ');
	return list.length > SHOWN
		? i18nMsg('accounts-archive-usages-more', '{ $names } et { $count } de plus', {
				names: shown,
				count: list.length - SHOWN,
			})
		: shown;
}

export interface UsageLine {
	kind: 'banks' | 'rules' | 'products' | 'closed-banks';
	text: string;
}

/** Les emplois à changer : un autre compte s'y choisit. */
export function activeUsageLines(usages: AccountUsages): UsageLine[] {
	const lines: UsageLine[] = [];
	if (usages.bankAccounts.length > 0) {
		lines.push({
			kind: 'banks',
			text: i18nMsg('accounts-archive-usages-banks', 'Comptes bancaires : { $names }', { names: names(usages.bankAccounts) }),
		});
	}
	if (usages.rules.length > 0) {
		lines.push({
			kind: 'rules',
			text: i18nMsg('accounts-archive-usages-rules', "Règles d'affectation : { $names }", { names: names(usages.rules) }),
		});
	}
	if (usages.products.length > 0) {
		lines.push({
			kind: 'products',
			text: i18nMsg('accounts-archive-usages-products', 'Articles : { $names }', { names: names(usages.products) }),
		});
	}
	return lines;
}

/** Les comptes bancaires clos : en lecture seule, un autre compte ne peut y être choisi. */
export function closedBankLine(usages: AccountUsages): UsageLine | null {
	if (usages.closedBankAccounts.length === 0) return null;
	return {
		kind: 'closed-banks',
		text: i18nMsg(
			'accounts-archive-usages-closed-banks',
			'Comptes bancaires (clos) : { $names }. Si vous en rouvrez un, Kesh refusera ses écritures sur ce compte tant que celui-ci est archivé.',
			{ names: names(usages.closedBankAccounts) },
		),
	};
}

/** Le conseil qui suit les emplois à changer. */
export function effectLine(): string {
	return i18nMsg(
		'accounts-archive-usages-effect',
		'Choisissez-y un autre compte : toute écriture sur un compte archivé est refusée.',
	);
}

/** Le texte d'une recherche dont une lecture a échoué. */
export function incompleteLine(): string {
	return i18nMsg(
		'accounts-archive-usages-incomplete',
		"Kesh n'a pas pu lire tous les articles, règles d'affectation et comptes bancaires : ce compte y sert peut-être encore.",
	);
}

/** Tout ce que la recherche a trouvé, en un texte ; vide s'il n'y a rien à dire. */
export function usagesText(usages: AccountUsages): string {
	const active = activeUsageLines(usages);
	return [
		...active.map((l) => `${l.text}.`),
		active.length > 0 ? effectLine() : '',
		closedBankLine(usages)?.text ?? '',
		usages.incomplete ? incompleteLine() : '',
	]
		.filter((t) => t !== '')
		.join(' ');
}
