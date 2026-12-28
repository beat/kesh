/** #773, point 6 — l'adresse d'un envoi : des chiffres décimaux, rien d'autre. */
import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';

const page = vi.hoisted(() => ({ params: { id: '' } }));
vi.mock('$app/state', () => ({ page }));
vi.mock('$lib/features/mcp-sends/mcp-sends.api', async (original) => ({
	...(await original<typeof import('$lib/features/mcp-sends/mcp-sends.api')>()),
	getMcpSend: vi.fn(() => new Promise(() => {})),
}));

import { getMcpSend } from '$lib/features/mcp-sends/mcp-sends.api';
import Page from './+page.svelte';

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

it('un numéro non canonique n’interroge pas le serveur', () => {
	for (const id of ['1e3', '0x1A', ' 5 ']) {
		page.params.id = id;
		render(Page);
		cleanup();
	}
	expect(getMcpSend).not.toHaveBeenCalled();
	page.params.id = '12';
	render(Page);
	expect(getMcpSend).toHaveBeenCalledWith(12);
});
