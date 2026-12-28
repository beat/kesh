// Epic 125 (#837, #841) — ce que l'écran dit de la période d'un relevé, avant qu'il
// n'entre : déjà saisie à la main, ou hors des exercices de la société. Des
// avertissements seulement : rien n'est refusé. Les dates ISO se comparent comme des
// chaînes ; les bornes jointives se chevauchent, comme au serveur
// (`bank_imports::overlapping_statements`).

import { readAllPages } from '$lib/shared/utils/read-all-pages';
import { listBankImports } from './bank-import.api';
import type { BankImportResponse } from './bank-import.types';

/** L'origine d'un relevé saisi à la main (`BankImportSourceFormat::Manual`). */
const SAISI_A_LA_MAIN = 'MANUAL';

/** Les relevés saisis à la main du compte qui couvrent un jour au moins de `[from, to]`. */
export async function manualStatementsOver(
	accountId: number,
	from: string,
	to: string,
): Promise<BankImportResponse[]> {
	const imports = await readAllPages((offset, limit) => listBankImports(accountId, limit, offset));
	return imports
		.filter((i) => i.sourceFormat === SAISI_A_LA_MAIN && i.periodFrom <= to && i.periodTo >= from)
		.sort((a, b) => a.periodFrom.localeCompare(b.periodFrom));
}

/**
 * La fenêtre des exercices de la société (du premier jour du premier au dernier jour du
 * dernier), si `[from, to]` en sort ; `null` si la période y tient, ou sans exercice.
 */
export function fiscalYearsLeftBy(
	years: { startDate: string; endDate: string }[],
	from: string,
	to: string,
): { first: string; last: string } | null {
	if (years.length === 0) return null;
	const first = years.map((y) => y.startDate).reduce((a, b) => (b < a ? b : a));
	const last = years.map((y) => y.endDate).reduce((a, b) => (b > a ? b : a));
	return from < first || to > last ? { first, last } : null;
}
