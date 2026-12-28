import { describe, it, expect, vi } from 'vitest';
import { readAllPages } from './read-all-pages';

const suite = (n: number) => Array.from({ length: n }, (_, i) => ({ id: i + 1 }));

describe('readAllPages (#2326)', () => {
	it('lit jusqu’au dernier élément', async () => {
		const tous = suite(401);
		const lire = vi.fn(async (offset: number, limit: number) => ({ items: tous.slice(offset, offset + limit), total: 401 }));
		expect(await readAllPages(lire)).toHaveLength(401);
		expect(lire.mock.calls).toEqual([[0, 200, 1], [200, 200, 2], [400, 200, 3]]);
	});

	it('le serveur rend cent éléments pour deux cents demandés : aucun ne manque', async () => {
		const tous = suite(250);
		const lire = vi.fn(async (offset: number, _limit: number) => ({ items: tous.slice(offset, offset + 100), total: 250 }));
		expect((await readAllPages(lire)).map((e) => e.id)).toEqual(tous.map((e) => e.id));
		expect(lire.mock.calls.map((c) => c[0])).toEqual([0, 100, 200]);
	});

	it('une route qui compte en pages, plafonnée à cent : aucun ne manque', async () => {
		const tous = suite(250);
		const lus = await readAllPages(async (_offset, limit, page) => {
			const n = Math.min(limit, 100);
			return { items: tous.slice((page - 1) * n, page * n), total: 250 };
		});
		expect(lus.map((e) => e.id)).toEqual(tous.map((e) => e.id));
	});

	it('un élément lu deux fois n’est gardé qu’une fois, une page vide arrête', async () => {
		const lire = vi
			.fn()
			.mockResolvedValueOnce({ items: [{ id: 1 }, { id: 2 }], total: 5 })
			.mockResolvedValueOnce({ items: [{ id: 2 }, { id: 3 }], total: 5 })
			.mockResolvedValueOnce({ items: [], total: 5 });
		expect((await readAllPages(lire)).map((e) => e.id)).toEqual([1, 2, 3]);
	});

	it('un total absent arrête, un refus se propage', async () => {
		expect(await readAllPages(async () => ({ items: suite(1) }) as never)).toHaveLength(1);
		await expect(readAllPages(async () => Promise.reject(new Error('non')))).rejects.toThrow('non');
	});
});
