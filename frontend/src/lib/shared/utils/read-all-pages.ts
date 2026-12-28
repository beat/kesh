/**
 * Le nombre d'éléments demandés à chaque lecture. Le serveur peut en rendre moins : les contacts sont
 * plafonnés à cent par page. Le rang suivant part donc du nombre **reçu**.
 */
const PAGE_SIZE = 200;

/**
 * Lit une liste du serveur en entier, page après page (#2326) : pour un choix où une liste coupée
 * cacherait des éléments sans le dire.
 *
 * Les éléments sont gardés une seule fois par `id` : une modification faite ailleurs entre deux pages
 * décale les rangs, et une même clé deux fois arrêterait un `{#each}`. Un élément peut alors manquer
 * jusqu'à la relecture suivante. Un refus du serveur se propage.
 *
 * Les pages se lisent l'une après l'autre, sans borne : pour des listes de quelques centaines d'éléments.
 */
export async function readAllPages<T extends { id: number }>(
	read: (offset: number, limit: number) => Promise<{ items: T[]; total: number }>,
): Promise<T[]> {
	const byId = new Map<number, T>();
	let offset = 0;
	for (;;) {
		const { items, total } = await read(offset, PAGE_SIZE);
		for (const item of items) if (!byId.has(item.id)) byId.set(item.id, item);
		offset += items.length;
		// `!(offset < total)` : un `total` absent arrête aussi la lecture.
		if (items.length === 0 || !(offset < total)) return [...byId.values()];
	}
}
