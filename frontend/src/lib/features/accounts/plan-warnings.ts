import type { AccountRole, AccountType } from './accounts.types';

/** Les rôles que le bilan range sous « Capitaux propres » (Story 14-3c). */
const ROLES_FONDS_PROPRES: readonly AccountRole[] = [
	'EquityCapital',
	'EquityOther',
	'RetainedEarnings',
	'CurrentYearResult',
];

/**
 * #276 — un rôle de fonds propres sur un compte de type « Actif » : permis, mais le bilan laisse
 * ce compte à l'actif. L'écran le dit à la pose du rôle.
 */
export function equityRoleOnAsset(type: AccountType, role: AccountRole | null): boolean {
	return type === 'Asset' && role !== null && ROLES_FONDS_PROPRES.includes(role);
}

/**
 * #1434 — un compte et son parent dont les numéros ne commencent pas par le même chiffre : permis,
 * mais signalé. Le type n'est pas comparé, les plans livrés portant des écarts de type voulus
 * (6950, 7010, 8010, 8900). Faux tant qu'un des deux numéros ne commence pas par un chiffre.
 */
export function otherClass(number: string, parentNumber: string): boolean {
	const classe = (n: string) => /^\s*(\d)/.exec(n)?.[1];
	const a = classe(number);
	const b = classe(parentNumber);
	return a !== undefined && b !== undefined && a !== b;
}
