// Story 37-5 (AC-6, AC-9) — le composant de la réévaluation, en ses deux modes :
// relectures de l'aperçu (sélection et cours modifiés seulement, aucune
// relecture à sélection vide), récupération du cours du jour, passation, liens.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ''))
			: fallback,
	i18nLocale: () => 'fr-CH'
}));

const previewMock = vi.fn();
const postMock = vi.fn();
const fetchMock = vi.fn();
vi.mock('./fiscal-years.api', () => ({
	previewRevaluation: (...a: unknown[]) => previewMock(...a),
	postRevaluation: (...a: unknown[]) => postMock(...a)
}));
vi.mock('$lib/features/exchange-rates/exchange-rates.api', () => ({
	fetchRates: (...a: unknown[]) => fetchMock(...a)
}));

const entryMock = vi.fn();
vi.mock('$lib/features/journal-entries/journal-entries.api', () => ({
	getJournalEntry: (id: number) => entryMock(id)
}));

// Story 56-4 (AC-8) — la garde des modifications non enregistrées : `beforeNavigate` capturé, chaque
// navigation simulée passée à tous les rappels.
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void> }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {},
	goto: vi.fn(async () => {})
}));

import RevaluationPanel from './RevaluationPanel.svelte';
import { line, preview, rate } from './revaluation.test-fixtures';
import { authState } from '$lib/app/stores/auth.svelte';
import {
	resetUnsavedChangesForTests,
	unsavedChanges
} from '$lib/shared/navigation/unsaved-changes.svelte';

const fallback = rate({
	rate: '0.8846000000',
	rateKind: 'month',
	rateDate: '2024-12-01',
	defaultKind: 'month',
	defaultRate: '0.8846000000',
	sourceDate: null
});

function deux() {
	return preview({
		rates: [rate(), rate({ currency: 'EUR', rate: '0.9400000000', defaultRate: '0.9400000000' })],
		lines: [
			line(),
			line({
				accountId: 11,
				accountNumber: '1030',
				accountName: 'Wise EUR',
				currency: 'EUR',
				delta: '-0.60',
				fxAccountsOrigin: 'own',
				counterpartAccountId: 51,
				counterpartAccountNumber: '6842',
				counterpartAccountName: 'Pertes PayPal'
			})
		]
	});
}

beforeEach(() => {
	previewMock.mockReset();
	postMock.mockReset();
	fetchMock.mockReset();
	entryMock.mockReset();
	entryMock.mockImplementation((id: number) => Promise.resolve({ id, entryNumber: id - 70 }));
	nav.before.length = 0;
	resetUnsavedChangesForTests();
});

describe('RevaluationPanel — écran complet', () => {
	it('colonnes, lien vers le grand livre, réévaluations déjà passées et leurs écritures', async () => {
		previewMock.mockResolvedValue(
			preview({
				lines: [
					line({
						previousRevaluationTotal: '31.93',
						previousEntryIds: [77],
						delta: '1.19',
						revaluationTotalAfter: '33.12'
					})
				]
			})
		);
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const link = await screen.findByTestId('revaluation-ledger-10');
		const href = new URL(link.getAttribute('href') ?? '', 'http://x');
		expect(href.pathname).toBe('/reports');
		expect(href.searchParams.get('tab')).toBe('general-ledger');
		expect(href.searchParams.get('accountId')).toBe('10');
		expect(href.searchParams.get('from')).toBe('2024-01-01');
		expect(href.searchParams.get('to')).toBe('2024-12-31');
		expect(screen.getByTestId('revaluation-previous-entry-77').getAttribute('href')).toBe(
			'/journal-entries/77'
		);
		expect(screen.getByTestId('revaluation-after-10').textContent).toMatch(/33\.12/);
		expect(screen.getByTestId('revaluation-delta-10').textContent).toMatch(/1\.19/);
		expect(screen.getByTestId('revaluation-entry-10').textContent).toMatch(
			/Contrepartie : 6950 Gains de change \(réglage de la société\)/
		);
		expect(screen.getByTestId('revaluation-rate-source-USD').textContent).toMatch(/AFC/);
		expect(previewMock).toHaveBeenCalledWith(1, {});
	});

	it('écritures déjà passées : leur numéro, lu une fois ; illisible, le lien sans numéro, puis un nouvel essai (#2339)', async () => {
		previewMock.mockResolvedValue(preview({ lines: [line({ previousEntryIds: [77, 78] })] }));
		entryMock.mockImplementation((id: number) =>
			id === 77 ? Promise.resolve({ id, entryNumber: 12 }) : Promise.reject(new Error('réseau'))
		);
		postMock.mockResolvedValue({ entryIds: [77] });
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		await waitFor(() =>
			expect(screen.getByTestId('revaluation-previous-entry-77').textContent).toBe('Écriture n° 12')
		);
		expect(screen.getByTestId('revaluation-previous-entry-78').textContent).toBe('Écriture');
		entryMock.mockImplementation((id: number) => Promise.resolve({ id, entryNumber: id - 65 }));
		await fireEvent.click(screen.getByTestId('revaluation-submit'));
		await waitFor(() =>
			expect(screen.getByTestId('revaluation-previous-entry-78').textContent).toBe('Écriture n° 13')
		);
		expect(entryMock.mock.calls).toEqual([[77], [78], [78]]);
	});

	it('beaucoup d’écritures passées : quatre lectures au plus à la fois, toutes lues (#2339)', async () => {
		const ids = Array.from({ length: 10 }, (_, i) => 80 + i);
		previewMock.mockResolvedValue(preview({ lines: [line({ previousEntryIds: ids })] }));
		let enCours = 0;
		let maximum = 0;
		entryMock.mockImplementation(async (id: number) => {
			maximum = Math.max(maximum, ++enCours);
			await new Promise((r) => setTimeout(r, 0));
			enCours--;
			return { id, entryNumber: id - 70 };
		});
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		await waitFor(() =>
			expect(screen.getByTestId('revaluation-previous-entry-89').textContent).toBe('Écriture n° 19')
		);
		expect(maximum).toBe(4);
		expect(entryMock).toHaveBeenCalledTimes(10);
	});

	it('le solde en devise porte l’apostrophe des milliers', async () => {
		previewMock.mockResolvedValue(preview({ lines: [line({ deviseNet: '1001100.0000' })] }));
		const { container } = render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		await screen.findByTestId('revaluation-delta-10');
		expect(container.textContent).toContain('1\u2019001\u2019100.00 USD');
	});

	// Story 94-10 (#1953, AC-4) — les colonnes CHF (`chf`) au-dessus de mille : apostrophe, jamais l'espace fine.
	it('les montants CHF de plus de mille s’écrivent avec l’apostrophe des milliers', async () => {
		previewMock.mockResolvedValue(
			preview({
				lines: [line({ delta: '1031.93', revaluationTotalAfter: '12031.93', previousRevaluationTotal: '11000.00' })]
			})
		);
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const delta = (await screen.findByTestId('revaluation-delta-10')).textContent ?? '';
		const apres = screen.getByTestId('revaluation-after-10').textContent ?? '';
		expect(delta).toContain('1\u2019031.93\u00a0CHF');
		expect(apres).toContain('12\u2019031.93\u00a0CHF');
		expect(delta + apres).not.toContain(String.fromCharCode(0x202f));
	});

	it('décocher relit avec la sélection, sans perdre les cours modifiés ; la dernière case ne relit pas', async () => {
		previewMock.mockResolvedValueOnce(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		previewMock.mockResolvedValue(deux());
		await fireEvent.change(champ, { target: { value: '0.95' } });
		await waitFor(() =>
			expect(previewMock).toHaveBeenLastCalledWith(1, { accountIds: [10, 11], rates: { USD: '0.95' } })
		);
		await fireEvent.click(screen.getByTestId('revaluation-select-11'));
		await waitFor(() =>
			expect(previewMock).toHaveBeenLastCalledWith(1, { accountIds: [10], rates: { USD: '0.95' } })
		);
		const appels = previewMock.mock.calls.length;
		await fireEvent.click(screen.getByTestId('revaluation-select-10'));
		expect(previewMock.mock.calls.length).toBe(appels);
		expect((screen.getByTestId('revaluation-submit') as HTMLButtonElement).disabled).toBe(true);
		// Le cours modifié est resté au champ, et le cours retenu s'affiche dessous.
		expect((screen.getByTestId('revaluation-rate-input-USD') as HTMLInputElement).value).toBe('0.95');
		expect(screen.getByTestId('revaluation-rate-default-USD').textContent).toMatch(
			/ne vaut que pour cette passation/
		);
	});

	it('un blocker désactive « Passer les écritures » ; décoché et relu sans blocker, il se réactive', async () => {
		previewMock.mockResolvedValueOnce(
			preview({
				...deux(),
				blockers: [{ code: 'FX_ACCOUNT_INVALID', message: 'Compte de différence invalide', details: {} }]
			})
		);
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		expect(await screen.findByTestId('revaluation-blocker-FX_ACCOUNT_INVALID')).toBeTruthy();
		expect((screen.getByTestId('revaluation-submit') as HTMLButtonElement).disabled).toBe(true);
		previewMock.mockResolvedValueOnce(deux());
		await fireEvent.click(screen.getByTestId('revaluation-select-11'));
		await waitFor(() =>
			expect((screen.getByTestId('revaluation-submit') as HTMLButtonElement).disabled).toBe(false)
		);
	});

	it('la passation envoie les cours affichés des devises cochées, puis montre les liens', async () => {
		previewMock.mockResolvedValue(deux());
		postMock.mockResolvedValue({ entryIds: [91, 92] });
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		await fireEvent.click(await screen.findByTestId('revaluation-submit'));
		await waitFor(() =>
			expect(postMock).toHaveBeenCalledWith(1, {
				accountIds: [10, 11],
				rates: { USD: '0.9119300000', EUR: '0.9400000000' }
			})
		);
		// #2339 — le numéro au journal, non l'identifiant.
		const passees = await screen.findByTestId('revaluation-posted');
		await waitFor(() => expect(passees.textContent).toMatch(/Écriture n° 21\s*Écriture n° 22/));
		expect(passees.querySelector('a')?.getAttribute('href')).toBe('/journal-entries/91');
	});

	it('sélection vide (devise sans cours) : le cours récupéré recharge l\u2019aperçu entier (37-5-CR-P2-1)', async () => {
		const sans = rate({ rate: null, rateKind: null, rateDate: null, defaultKind: null, defaultRate: null, defaultSource: null, sourceDate: null });
		previewMock.mockResolvedValueOnce(
			preview({ rates: [sans], lines: [line({ reason: 'RATE_UNAVAILABLE', selectable: false, selected: false, delta: null, rate: null, targetChf: null })] })
		);
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		fetchMock.mockResolvedValue({});
		previewMock.mockResolvedValueOnce(preview());
		await fireEvent.click(await screen.findByTestId('revaluation-fetch-day-USD'));
		await waitFor(() =>
			expect((screen.getByTestId('revaluation-select-10') as HTMLInputElement).disabled).toBe(false)
		);
		expect(previewMock).toHaveBeenLastCalledWith(1, {});
	});

	it('repli mensuel : signalé, « Récupérer le cours du 31.12.2024 », puis aperçu relu au cours du jour', async () => {
		previewMock.mockResolvedValueOnce(preview({ rates: [fallback] }));
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		expect((await screen.findByTestId('revaluation-rate-kind-USD')).textContent).toMatch(
			/cours du jour de clôture indisponible/
		);
		fetchMock.mockResolvedValue({});
		previewMock.mockResolvedValueOnce(preview());
		await fireEvent.click(screen.getByTestId('revaluation-fetch-day-USD'));
		expect(fetchMock).toHaveBeenCalledWith({ date: '2024-12-31' });
		await waitFor(() =>
			expect((screen.getByTestId('revaluation-rate-input-USD') as HTMLInputElement).value).toBe(
				'0.9119300000'
			)
		);
		// La relecture porte la sélection, et aucun cours (le champ n'était pas modifié).
		expect(previewMock).toHaveBeenLastCalledWith(1, { accountIds: [10], rates: {} });
	});

	it('un 404 RATE_NOT_PUBLISHED de la récupération laisse le repli affiché', async () => {
		previewMock.mockResolvedValueOnce(preview({ rates: [fallback] }));
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		fetchMock.mockRejectedValue({ code: 'RATE_NOT_PUBLISHED', status: 404, message: 'x' });
		await fireEvent.click(await screen.findByTestId('revaluation-fetch-day-USD'));
		expect((await screen.findByTestId('revaluation-fetch-error-USD')).textContent).toMatch(
			/Pas encore publié/
		);
		expect(screen.getByTestId('revaluation-rate-kind-USD').textContent).toMatch(/cours mensuel/);
		expect(previewMock).toHaveBeenCalledTimes(1);
	});

	it('date de fin non passée : pas de bouton du jour, le message', async () => {
		previewMock.mockResolvedValueOnce(preview({ rates: [fallback] }));
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2024-12-31' });
		expect(await screen.findByTestId('revaluation-day-not-published-USD')).toBeTruthy();
		expect(screen.queryByTestId('revaluation-fetch-day-USD')).toBeNull();
	});

	it('genre month sans cours mensuel : ni bouton du jour, « Récupérer le mois »', async () => {
		const sans = rate({ rate: null, rateKind: null, rateDate: null, defaultKind: null, defaultRate: null, defaultSource: null, sourceDate: null });
		previewMock.mockResolvedValueOnce(
			preview({ closingRateKind: 'month', rates: [sans], lines: [line({ reason: 'RATE_UNAVAILABLE', selectable: false, selected: false, delta: null, rate: null, targetChf: null })] })
		);
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-06-01' });
		expect(await screen.findByTestId('revaluation-fetch-month-USD')).toBeTruthy();
		expect(screen.queryByTestId('revaluation-fetch-day-USD')).toBeNull();
		expect(screen.getByTestId('revaluation-rate-missing-USD')).toBeTruthy();
	});

	it('compte non imputable à solde : avis qui dit quoi faire, case désactivée (37-5-CR-P2-D1)', async () => {
		previewMock.mockResolvedValueOnce(
			preview({ lines: [line({ reason: 'ACCOUNT_NOT_POSTABLE', selectable: false, selected: false })] })
		);
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const avis = await screen.findByTestId('revaluation-not-postable-10');
		expect(avis.textContent).toMatch(/rendez-le imputable pour le réévaluer/);
		expect((screen.getByTestId('revaluation-select-10') as HTMLInputElement).disabled).toBe(true);
	});

	it('devise sans cours retenu : aucun champ de cours (le cours tapé ne partirait jamais) (37-5-CR-P1-1)', async () => {
		const sans = rate({ currency: 'EUR', rate: null, rateKind: null, rateDate: null, defaultKind: null, defaultRate: null, defaultSource: null, sourceDate: null });
		previewMock.mockResolvedValueOnce(
			preview({
				rates: [rate(), sans],
				lines: [
					line(),
					line({ accountId: 11, accountNumber: '1030', currency: 'EUR', reason: 'RATE_UNAVAILABLE', selectable: false, selected: false, delta: null, rate: null, targetChf: null })
				]
			})
		);
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		expect(await screen.findByTestId('revaluation-rate-input-USD')).toBeTruthy();
		expect(screen.queryByTestId('revaluation-rate-input-EUR')).toBeNull();
		expect(screen.getByTestId('revaluation-rate-value-EUR').textContent).toMatch(/—/);
		expect(screen.getByTestId('revaluation-rate-missing-EUR')).toBeTruthy();
	});

	it('« Passer les écritures » attend la relecture en cours (37-5-CR-P1-2)', async () => {
		previewMock.mockResolvedValueOnce(deux());
		postMock.mockResolvedValue({ entryIds: [1] });
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		let relire: (p: unknown) => void = () => {};
		previewMock.mockImplementationOnce(() => new Promise((r) => (relire = r)));
		await fireEvent.change(champ, { target: { value: '0.95' } });
		const bouton = screen.getByTestId('revaluation-submit') as HTMLButtonElement;
		await waitFor(() => expect(bouton.disabled).toBe(true));
		await fireEvent.click(bouton);
		expect(postMock).not.toHaveBeenCalled();
		previewMock.mockResolvedValue(deux());
		relire(deux());
		await waitFor(() => expect(bouton.disabled).toBe(false));
	});

	it('une relecture échouée après la passation se dit, l’aperçu restant affiché (37-5-CR-P1-4)', async () => {
		previewMock.mockResolvedValueOnce(deux());
		postMock.mockResolvedValue({ entryIds: [7] });
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		previewMock.mockRejectedValueOnce(new Error('réseau'));
		await fireEvent.click(await screen.findByTestId('revaluation-submit'));
		expect((await screen.findByTestId('revaluation-error')).textContent?.trim()).not.toBe('');
		expect(screen.getByTestId('revaluation-panel')).toBeTruthy();
	});

	it('source brute d’une autre valeur (A30) : « cours saisi (ecb) »', async () => {
		previewMock.mockResolvedValueOnce(preview({ rates: [rate({ defaultSource: 'ecb', sourceDate: null })] }));
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		expect((await screen.findByTestId('revaluation-rate-source-USD')).textContent).toMatch(
			/cours saisi \(ecb\)/
		);
	});
});

describe('RevaluationPanel — avis de K9', () => {
	it('lecture seule ; « Réévaluer » passe les écritures montrées (présélection, cours affichés)', async () => {
		previewMock.mockResolvedValue(deux());
		postMock.mockResolvedValue({ entryIds: [5] });
		const onPosted = vi.fn();
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'notice', onPosted, today: '2025-01-15' });
		expect(await screen.findByTestId('revaluation-rate-value-USD')).toBeTruthy();
		expect(screen.queryByTestId('revaluation-rate-input-USD')).toBeNull();
		expect(screen.queryByTestId('revaluation-select-10')).toBeNull();
		const bouton = screen.getByTestId('revaluation-submit');
		expect(bouton.textContent).toMatch(/Réévaluer/);
		await fireEvent.click(bouton);
		await waitFor(() =>
			expect(postMock).toHaveBeenCalledWith(1, {
				accountIds: [10, 11],
				rates: { USD: '0.9119300000', EUR: '0.9400000000' }
			})
		);
		expect(onPosted).toHaveBeenCalledWith([5]);
		// L'avis resté monté relit l'aperçu, sans sélection ni cours (37-5-CR-P1-3).
		await waitFor(() => expect(previewMock).toHaveBeenCalledTimes(2));
		expect(previewMock).toHaveBeenLastCalledWith(1, {});
	});

	it('repli mensuel dans l’avis : signalé et récupérable, puis aperçu et contrôles relus', async () => {
		previewMock.mockResolvedValueOnce(preview({ rates: [fallback] }));
		const onRatesFetched = vi.fn();
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'notice', onRatesFetched, today: '2025-01-15' });
		expect((await screen.findByTestId('revaluation-rate-kind-USD')).textContent).toMatch(/indisponible/);
		fetchMock.mockResolvedValue({});
		previewMock.mockResolvedValueOnce(preview());
		await fireEvent.click(screen.getByTestId('revaluation-fetch-day-USD'));
		await waitFor(() => expect(onRatesFetched).toHaveBeenCalled());
		expect(previewMock).toHaveBeenLastCalledWith(1, {});
	});
});

describe('RevaluationPanel — le compte, par AccountLink (Story 56-4, AC-4)', () => {
	it('le lien garde son texte, sa classe et son `data-testid`, et gagne le titre (mutation : pas de titre)', async () => {
		previewMock.mockResolvedValue(preview());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const a = await screen.findByTestId('revaluation-ledger-10');
		expect(a.tagName).toBe('A');
		expect(a.textContent).toBe('1020 PayPal USD');
		expect(a.getAttribute('class')).toBe('underline');
		expect(a.getAttribute('title')).toBe('Voir le détail dans le grand livre');
		expect(a.getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=10&from=2024-01-01&to=2024-12-31'
		);
	});
});

describe('RevaluationPanel — un cours ou une case modifiés demandent confirmation (Story 56-4, AC-8)', () => {
	/** Une navigation simulée (le lien X3), passée à tous les rappels ; rend son `cancel`. */
	function naviguer(type = 'link') {
		const n = {
			type,
			to: { url: new URL('http://localhost/reports?tab=general-ledger&accountId=10') },
			cancel: vi.fn()
		};
		for (const fn of [...nav.before]) fn(n);
		return n.cancel;
	}

	beforeEach(() => {
		authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
	});

	it('aperçu chargé, rien changé : le lien part', async () => {
		previewMock.mockResolvedValue(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		await screen.findByTestId('revaluation-rate-input-USD');
		expect(naviguer()).not.toHaveBeenCalled();
		expect(unsavedChanges.pending).toBeNull();
	});

	it('un cours modifié retient le lien, le dialogue est demandé ; remis à sa valeur, le lien part (mutation : garde absente)', async () => {
		previewMock.mockResolvedValue(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		await fireEvent.change(champ, { target: { value: '0.95' } });
		expect(naviguer()).toHaveBeenCalled();
		expect(unsavedChanges.pending).not.toBeNull();
		resetUnsavedChangesForTests();
		await fireEvent.change(champ, { target: { value: '0.9119300000' } });
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('une case décochée retient ; recochée, le lien part (mutation : cases hors de la garde)', async () => {
		previewMock.mockResolvedValue(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const caseCompte = await screen.findByTestId('revaluation-select-11');
		await fireEvent.click(caseCompte);
		expect(naviguer('popstate')).toHaveBeenCalled();
		resetUnsavedChangesForTests();
		await fireEvent.click(caseCompte);
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('un cours tapé, le champ gardant le focus (sans `change`), retient le *Retour* ; effacé à sa valeur, il part (revue P1, R1-1 ; mutation : saleté lue au seul `change`)', async () => {
		previewMock.mockResolvedValue(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		await fireEvent.input(champ, { target: { value: '0.95' } });
		expect(naviguer('popstate')).toHaveBeenCalled();
		expect(unsavedChanges.pending).not.toBeNull();
		resetUnsavedChangesForTests();
		await fireEvent.input(champ, { target: { value: '0.9119300000' } });
		expect(naviguer('popstate')).not.toHaveBeenCalled();
		// La frappe seule ne relit pas l'aperçu : la relecture reste au `change`.
		expect(previewMock).toHaveBeenCalledTimes(1);
	});

	// Story 56-4, suite de la revue P2 (R2-5) — un cours effacé est une saisie, comme un cours tapé.
	it('un cours effacé, le champ gardant le focus, retient le *Retour* ; retapé à sa valeur, il part (mutation : champ vide hors de la garde)', async () => {
		previewMock.mockResolvedValue(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		await fireEvent.input(champ, { target: { value: '' } });
		expect(naviguer('popstate')).toHaveBeenCalled();
		expect(unsavedChanges.pending).not.toBeNull();
		resetUnsavedChangesForTests();
		await fireEvent.input(champ, { target: { value: '0.9119300000' } });
		expect(naviguer('popstate')).not.toHaveBeenCalled();
	});

	it('un cours effacé reste vide à la relecture de l’aperçu, retient toujours, et « Passer les écritures » attend un cours (mutation : cours par défaut remis au champ)', async () => {
		previewMock.mockResolvedValue(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		await fireEvent.change(champ, { target: { value: '' } });
		// La relecture part (sélection non vide), sans le cours vide.
		await waitFor(() => expect(previewMock).toHaveBeenCalledTimes(2));
		expect(previewMock).toHaveBeenLastCalledWith(1, { accountIds: [10, 11], rates: {} });
		await waitFor(() => expect(screen.getByTestId('revaluation-panel')).toBeTruthy());
		await new Promise((r) => setTimeout(r, 0));
		expect((screen.getByTestId('revaluation-rate-input-USD') as HTMLInputElement).value).toBe('');
		expect(naviguer()).toHaveBeenCalled();
		expect((screen.getByTestId('revaluation-submit') as HTMLButtonElement).disabled).toBe(true);
		// Le motif est dit sous le champ (S89-3).
		expect(screen.getByTestId('revaluation-rate-empty-USD').textContent).toMatch(/Cours vide/);
		// Le compte USD décoché : le cours vide ne compte plus, la passation se réactive, l'avis part (S89b-1).
		resetUnsavedChangesForTests();
		await fireEvent.click(screen.getByTestId('revaluation-select-10'));
		await waitFor(() =>
			expect((screen.getByTestId('revaluation-submit') as HTMLButtonElement).disabled).toBe(false)
		);
		expect(screen.queryByTestId('revaluation-rate-empty-USD')).toBeNull();
	});

	// Passe ciblée des suites (S89-2) — la récupération répond au champ vide : il reprend le cours récupéré.
	it('un cours effacé, puis « Récupérer le cours » : le champ reprend le cours récupéré, la garde tombe (mutation : champ vidé gardé « modifié »)', async () => {
		previewMock.mockResolvedValueOnce(preview({ rates: [fallback] }));
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		previewMock.mockResolvedValueOnce(preview({ rates: [fallback] }));
		await fireEvent.change(champ, { target: { value: '' } });
		await waitFor(() => expect(previewMock).toHaveBeenCalledTimes(2));
		expect(naviguer()).toHaveBeenCalled();
		resetUnsavedChangesForTests();
		fetchMock.mockResolvedValue({});
		previewMock.mockResolvedValueOnce(preview());
		await fireEvent.click(screen.getByTestId('revaluation-fetch-day-USD'));
		await waitFor(() =>
			expect((screen.getByTestId('revaluation-rate-input-USD') as HTMLInputElement).value).toBe(
				'0.9119300000'
			)
		);
		expect(screen.queryByTestId('revaluation-rate-empty-USD')).toBeNull();
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it.each([
		['aboutit', false],
		['échoue', true],
	])('délai dépassé : l’avis dit que les écritures ont pu passer, l’aperçu se relit (la relecture %s), les cours saisis restent (mutations : message du serveur, relecture retirée)', async (_nom, echec) => {
		previewMock.mockResolvedValue(deux());
		postMock.mockRejectedValueOnce({ code: 'TIMEOUT', status: 0, message: 'Réessayez.' });
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		await fireEvent.change(champ, { target: { value: '0.95' } });
		const envoyer = screen.getByTestId('revaluation-submit') as HTMLButtonElement;
		await waitFor(() => expect(envoyer.disabled).toBe(false));
		const lectures = previewMock.mock.calls.length;
		if (echec) previewMock.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: 'Réseau.' });
		await fireEvent.click(envoyer);
		await waitFor(() => expect(previewMock).toHaveBeenCalledTimes(lectures + 1));
		await waitFor(() => expect(envoyer.disabled).toBe(false));
		const avis = screen.getByTestId('revaluation-post-error').textContent;
		expect(avis).toContain('Kesh n’a pas confirmé l’enregistrement : il a peut-être abouti.');
		expect(champ.value).toBe('0.95');
	});

	it('refus certain (400) : le message du serveur, sans relecture', async () => {
		previewMock.mockResolvedValue(deux());
		postMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' });
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		await fireEvent.click(await screen.findByTestId('revaluation-submit'));
		expect((await screen.findByTestId('revaluation-post-error')).textContent).toBe('Refus du serveur.');
		expect(previewMock).toHaveBeenCalledTimes(1);
	});

	it('la réévaluation passée fait tomber la garde, même si la relecture qui suit échoue (mutation : référence non reprise après la passation)', async () => {
		previewMock.mockResolvedValue(deux());
		postMock.mockResolvedValue({ entryIds: [91] });
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'full', today: '2025-01-15' });
		const champ = (await screen.findByTestId('revaluation-rate-input-USD')) as HTMLInputElement;
		await fireEvent.change(champ, { target: { value: '0.95' } });
		await fireEvent.click(screen.getByTestId('revaluation-select-11'));
		await waitFor(() =>
			expect((screen.getByTestId('revaluation-submit') as HTMLButtonElement).disabled).toBe(false)
		);
		// La relecture d'après la passation échoue : `load()` ne remet rien à zéro, seule la reprise
		// de la référence dans `submit` fait tomber la garde (revue P1, R1-2).
		previewMock.mockRejectedValueOnce(new Error('réseau'));
		await fireEvent.click(screen.getByTestId('revaluation-submit'));
		await screen.findByTestId('revaluation-posted');
		await screen.findByTestId('revaluation-error');
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('mode `notice` (K9, lecture) : aucune garde', async () => {
		previewMock.mockResolvedValue(deux());
		render(RevaluationPanel, { fiscalYearId: 1, mode: 'notice', today: '2025-01-15' });
		await screen.findByTestId('revaluation-panel');
		expect(nav.before).toHaveLength(0);
		expect(naviguer()).not.toHaveBeenCalled();
	});
});
