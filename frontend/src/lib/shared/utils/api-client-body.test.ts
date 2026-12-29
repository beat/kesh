// Story 123-1 — le corps d'une réponse qui s'interrompt (#2322), et l'annulation d'une
// requête par l'écran (#1246). Vraies `Response` à flux ; horloge simulée.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';

const sante = vi.hoisted(() => ({ setDegraded: vi.fn(), clearDegraded: vi.fn() }));
vi.mock('$lib/shared/utils/api-health.svelte', () => ({
	apiHealth: { isDegraded: false, ...sante },
	HEALTH_POLL_INTERVAL_MS: 5000,
}));

import { apiClient, LONG_OPERATION_TIMEOUT_MS } from './api-client';
import { isUnknownOutcome } from './unknown-outcome';

const URL_TEST = '/api/v1/supplier-invoices/5/pay';
const avancer = (ms: number) => vi.advanceTimersByTimeAsync(ms);

/** Suit l'issue d'un appel sans l'attendre. */
function suivre(p: Promise<unknown>) {
	const suivi: { etat: 'en attente' | 'rendu' | 'rejeté'; valeur?: unknown } = { etat: 'en attente' };
	p.then(
		(valeur) => Object.assign(suivi, { etat: 'rendu', valeur }),
		(valeur) => Object.assign(suivi, { etat: 'rejeté', valeur }),
	);
	return suivi;
}

/** Une réponse dont le test envoie le corps morceau par morceau. */
function reponseAFlux(status = 200) {
	let flux!: ReadableStreamDefaultController<Uint8Array<ArrayBuffer>>;
	const res = new Response(
		new ReadableStream<Uint8Array<ArrayBuffer>>({
			start: (c) => {
				flux = c;
			},
		}),
		{ status, headers: { 'content-type': 'application/json', 'x-essai': '1' } },
	);
	return {
		res,
		envoyer: (texte: string) => flux.enqueue(new TextEncoder().encode(texte)),
		finir: () => flux.close(),
		couper: () => flux.error(new TypeError('network error')),
	};
}

let mockFetch: ReturnType<typeof vi.fn>;

beforeEach(() => {
	vi.useFakeTimers();
	sante.setDegraded.mockClear();
	delete (window as unknown as { __KESH_RETRY_DELAYS?: readonly number[] }).__KESH_RETRY_DELAYS;
	mockFetch = vi.fn();
	vi.stubGlobal('fetch', mockFetch);
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllGlobals();
	vi.restoreAllMocks();
});

describe('corps de la réponse interrompu (#2322)', () => {
	// Chromium rend un flux vide pour une 204, là où Node rend `null` : sans ce montage, une
	// suppression aboutie paraissait échouer, et seule la suite du navigateur le montrait.
	it.each([
		['delete', () => apiClient.delete(URL_TEST)],
		['getBlob', () => apiClient.getBlob(URL_TEST)],
	])('%s : réponse 204 à flux vide, comme dans Chromium ⇒ réussite', async (_nom, appeler) => {
		const res = new Response(null, { status: 204 });
		Object.defineProperty(res, 'body', { value: new ReadableStream({ start: (c) => c.close() }) });
		mockFetch.mockResolvedValue(res);
		const suivi = suivre(appeler());
		await avancer(10);
		expect(suivi.etat).toBe('rendu');
		expect(sante.setDegraded).not.toHaveBeenCalled();
	});

	it.each([
		['post', () => apiClient.post(URL_TEST, {})],
		['getBlob', () => apiClient.getBlob(URL_TEST)],
	])('%s : en-têtes reçus, puis plus rien ⇒ TIMEOUT à 31 s, issue inconnue, bandeau', async (_nom, appeler) => {
		mockFetch.mockResolvedValue(reponseAFlux().res);
		const suivi = suivre(appeler());
		await avancer(30_999);
		expect(suivi.etat).toBe('en attente');
		await avancer(1);
		expect(suivi).toMatchObject({ etat: 'rejeté', valeur: { code: 'TIMEOUT', status: 0 } });
		expect(isUnknownOutcome(suivi.valeur)).toBe(true);
		expect(sante.setDegraded).toHaveBeenCalled();
		expect(mockFetch).toHaveBeenCalledTimes(1);
		// La connexion est abandonnée, non seulement l'attente.
		expect((mockFetch.mock.calls[0][1] as RequestInit).signal?.aborted).toBe(true);
	});

	it.each([
		['post', () => apiClient.post(URL_TEST, {})],
		['getBlob', () => apiClient.getBlob(URL_TEST)],
	])('%s : connexion coupée au milieu du corps ⇒ NETWORK_ERROR, non un succès', async (_nom, appeler) => {
		const r = reponseAFlux();
		mockFetch.mockResolvedValue(r.res);
		const suivi = suivre(appeler());
		r.envoyer('{"id":');
		await avancer(10);
		r.couper();
		await avancer(10);
		expect(suivi).toMatchObject({ etat: 'rejeté', valeur: { code: 'NETWORK_ERROR', status: 0 } });
	});

	it('opération longue : une heure pour les en-têtes, 30 s entre deux morceaux du corps', async () => {
		const r = reponseAFlux();
		let repondre!: (res: Response) => void;
		mockFetch.mockReturnValue(new Promise<Response>((ok) => (repondre = ok)));
		const suivi = suivre(
			apiClient.getBlob(URL_TEST, { timeoutMs: LONG_OPERATION_TIMEOUT_MS, retry: false }),
		);
		await avancer(LONG_OPERATION_TIMEOUT_MS - 1);
		expect(suivi.etat).toBe('en attente');
		repondre(r.res);
		await avancer(20_000);
		r.envoyer('PK');
		await avancer(30_999);
		expect(suivi.etat).toBe('en attente');
		await avancer(1);
		expect(suivi).toMatchObject({ etat: 'rejeté', valeur: { code: 'TIMEOUT' } });
	});

	it('réveil : la minuterie échue passe avant le morceau déjà reçu ⇒ rien n’est coupé', async () => {
		const r = reponseAFlux();
		mockFetch.mockResolvedValue(r.res);
		const suivi = suivre(apiClient.get(URL_TEST));
		await avancer(30_000);
		r.envoyer('{"a":1}');
		r.finir();
		await avancer(0);
		expect(suivi).toEqual({ etat: 'rendu', valeur: { a: 1 } });
		expect(vi.getTimerCount()).toBe(0);
	});

	it('un corps lent mais qui avance n’est pas coupé, même au-delà de 30 s', async () => {
		const r = reponseAFlux();
		mockFetch.mockResolvedValue(r.res);
		const suivi = suivre(apiClient.get(URL_TEST));
		for (const morceau of ['{"a"', ':1', ',"b":2']) {
			await avancer(20_000);
			r.envoyer(morceau);
		}
		await avancer(20_000);
		r.envoyer('}');
		r.finir();
		await avancer(0);
		expect(suivi).toEqual({ etat: 'rendu', valeur: { a: 1, b: 2 } });
		expect(vi.getTimerCount()).toBe(0);
	});

	it('getBlob rend le contenu, le statut et les en-têtes', async () => {
		const lecture = vi.spyOn(Response.prototype, 'blob');
		const r = reponseAFlux();
		mockFetch.mockResolvedValue(r.res);
		const appel = apiClient.getBlob(URL_TEST);
		r.envoyer('abc');
		r.finir();
		await avancer(0);
		const res = await appel;
		expect(res.status).toBe(200);
		expect(res.headers.get('x-essai')).toBe('1');
		// Le `Blob` de jsdom n'est pas celui que lit la `Response` de Node : on contrôle le contenu lu,
		// non sa relecture (constatée dans Chromium).
		expect((await (lecture.mock.results[0].value as Promise<Blob>)).size).toBe(3);
	});

	it('un 200 sans corps lisible reste un succès sans valeur', async () => {
		mockFetch.mockResolvedValue(new Response('', { status: 200 }));
		const suivi = suivre(apiClient.post(URL_TEST, {}));
		await avancer(0);
		expect(suivi).toEqual({ etat: 'rendu', valeur: undefined });
	});

	it('refus dont le corps s’interrompt : le statut reçu fait foi', async () => {
		mockFetch.mockResolvedValue(reponseAFlux(409).res);
		const suivi = suivre(apiClient.post(URL_TEST, {}));
		await avancer(31_000);
		expect(suivi).toMatchObject({ etat: 'rejeté', valeur: { status: 409 } });
	});
});

describe('annulation par l’écran (#1246)', () => {
	const ANNULEE = { etat: 'rejeté', valeur: { code: 'REQUEST_ABORTED', status: 0, message: '' } };
	/** `fetch` qui ne répond pas et rejette à l'abandon. */
	const muet = (_url: string, init: RequestInit) =>
		new Promise<Response>((_, rejeter) => {
			init.signal?.addEventListener('abort', () => rejeter(new DOMException('', 'AbortError')));
		});

	it('requête en vol : annulée au réseau, sans rejeu ni bandeau', async () => {
		mockFetch.mockImplementation(muet);
		const ecran = new AbortController();
		const suivi = suivre(apiClient.get(URL_TEST, { signal: ecran.signal }));
		await avancer(100);
		ecran.abort();
		await avancer(20_000);
		expect(suivi).toEqual(ANNULEE);
		expect((mockFetch.mock.calls[0][1] as RequestInit).signal?.aborted).toBe(true);
		expect(mockFetch).toHaveBeenCalledTimes(1);
		expect(sante.setDegraded).not.toHaveBeenCalled();
	});

	it('entre deux essais : l’attente s’arrête, aucun essai de plus', async () => {
		mockFetch.mockRejectedValue(new TypeError('Failed to fetch'));
		const ecran = new AbortController();
		const suivi = suivre(apiClient.get(URL_TEST, { signal: ecran.signal }));
		await avancer(100);
		ecran.abort();
		await avancer(0);
		expect(suivi).toEqual(ANNULEE);
		await avancer(20_000);
		expect(mockFetch).toHaveBeenCalledTimes(1);
	});

	it('déjà annulée : rien ne part', async () => {
		const suivi = suivre(apiClient.get(URL_TEST, { signal: AbortSignal.abort() }));
		await avancer(0);
		expect(suivi).toEqual(ANNULEE);
		expect(mockFetch).not.toHaveBeenCalled();
	});

	it('témoin : sans annulation, le délai dépassé reste un TIMEOUT', async () => {
		mockFetch.mockImplementation(muet);
		const suivi = suivre(
			apiClient.get(URL_TEST, { signal: new AbortController().signal, retry: false }),
		);
		await avancer(30_000);
		expect(suivi).toMatchObject({ etat: 'rejeté', valeur: { code: 'TIMEOUT' } });
		expect(sante.setDegraded).toHaveBeenCalled();
	});
});
