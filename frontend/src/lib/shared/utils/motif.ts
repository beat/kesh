/**
 * Le motif d'une levée (gel d'un compte, verrou des livres), inscrit au journal d'audit : 500
 * caractères au plus, comme celui des réouvertures. Compté en caractères Unicode, blancs de bord ôtés.
 */
import { i18nMsg } from './i18n.svelte';

const MOTIF_MAX = 500;

/** Le refus à afficher sous le champ d'un motif trop long, ou `null`. */
export function erreurMotifTropLong(motif: string): string | null {
	return [...motif.trim()].length > MOTIF_MAX
		? i18nMsg('common-motif-too-long', 'Le motif est trop long (500 caractères au plus).')
		: null;
}
