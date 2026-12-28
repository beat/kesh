import { i18nMsg } from './i18n.svelte';

/** Le nom traduit d'un journal (`Achats`, `Ventes`, `Banque`, `Caisse`, `OD`) ; un code inconnu, tel quel. */
export function journalLabel(j: string): string {
	return i18nMsg(`journal-${j.toLowerCase()}`, j);
}
