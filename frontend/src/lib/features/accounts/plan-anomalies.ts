import type { AccountResponse } from './accounts.types';
import type { BankLinks } from './group-proposals';

/** Un compte de groupe qui peut encore recevoir des écritures. */
export type PlanAnomaly =
	| { kind: 'bank'; id: number; number: string; name: string; bank: string }
	| { kind: 'postable'; id: number; number: string; name: string };

/**
 * #1706 — les groupes que Kesh ne laisse plus se former, mais qu'une base ou une sauvegarde
 * d'avant ces refus peut porter : un compte qui a un sous-compte **actif** et qui est désigné
 * par un compte bancaire (`links`), ou qui est resté postable. Rien n'est réparé d'office.
 */
export function planAnomalies(accounts: AccountResponse[], links: BankLinks): PlanAnomaly[] {
	const parents = new Set(accounts.filter((a) => a.active).map((a) => a.parentId));
	return accounts
		.filter((a) => parents.has(a.id))
		.flatMap(({ id, number, name, postable }): PlanAnomaly[] => {
			const bank = links.get(id);
			return [
				...(bank === undefined ? [] : [{ kind: 'bank' as const, id, number, name, bank }]),
				...(postable ? [{ kind: 'postable' as const, id, number, name }] : []),
			];
		});
}
