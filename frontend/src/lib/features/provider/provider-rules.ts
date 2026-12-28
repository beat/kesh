/**
 * Story 39-11d2 (AC-2) — lecture **commune** des règles d'affectation pour
 * les pages des prestataires (PayPal, Wise) : la revue ne sert que `ruleId`,
 * l'écran en montre le libellé. Sortie de la page PayPal (38-11d, revue P1
 * L9) pour servir aux deux pages ; hors de `rules.api.ts`, que les tests des
 * pages simulent en entier.
 */
import { readAllPages } from '$lib/shared/utils/read-all-pages';
import { listRules } from '$lib/features/reconciliation/rules/rules.api';

/**
 * Toutes les règles, page par page : leur identifiant et leur libellé. Un refus
 * du serveur se propage (l'appelant lit au mieux). La route compte en pages, et en
 * sert deux cents : le rang est un multiple exact de `limit`.
 */
export async function listAllRules(): Promise<{ id: number; label: string }[]> {
	return readAllPages((offset, limit) => listRules(Math.floor(offset / limit) + 1, limit));
}

/** Les libellés des règles par identifiant, lus au mieux : une carte vide si la lecture échoue. */
export async function ruleLabelsById(): Promise<Map<number, string>> {
	try {
		return new Map((await listAllRules()).map((r) => [r.id, r.label]));
	} catch {
		return new Map();
	}
}
