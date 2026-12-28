/** Sens d'une flèche dans une liste de choix. */
export type Fleche = 'down' | 'up';

/**
 * Rang désigné après une flèche, dans une liste de `n` options ; `-1` : rien de désigné. Depuis
 * « rien », le premier vers le bas, le dernier vers le haut ; la liste ne boucle pas.
 */
export function apresFleche(rang: number, fleche: Fleche, n: number): number {
	if (n === 0) return -1;
	if (rang < 0) return fleche === 'down' ? 0 : n - 1;
	return fleche === 'down' ? Math.min(rang + 1, n - 1) : Math.max(rang - 1, 0);
}
