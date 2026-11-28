/**
 * Epic 56 — les liens de compte. Bloc `56-1` : le grand livre d'un compte ouvert sur une écriture (D4, D11).
 *
 * ⚠️ Ce que seul un E2E constate : que la ligne surlignée est réellement amenée dans la fenêtre après la fin
 * de la navigation de SvelteKit (son `scrollTo(0, 0)` ne défait pas le centrage), que le Retour du navigateur
 * la rétablit, et que la fenêtre de 500 lignes autour de l'écriture vient bien du serveur (`focusEntryId`).
 *
 * Données (preset `with-company`) : un compte de charge neuf, sans autre ligne, et **620 écritures** sur lui,
 * créées par l'API, toutes datées du premier jour de l'exercice (l'ordre des lignes est alors celui des
 * écritures) ; une écriture de plus sur deux autres comptes. Identifiants lus par l'API, jamais codés en dur.
 * Captures (thème clair) dans `KESH_CAPTURES_DIR` quand il est posé.
 */

import { expect, test, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createJournalEntryViaApi } from './helpers/api-fixtures';

const N = 620;

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function capture(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/56-1-${nom}.png`, fullPage: false });
}

interface Montage {
	accountId: number;
	from: string;
	to: string;
	/** L'écriture de la 401ᵉ ligne du compte (rang 400). */
	entry401: number;
	/** Une écriture sur deux autres comptes. */
	elsewhere: number;
}

/** Le compte de 620 lignes, et les écritures visées. */
async function monter(page: Page): Promise<Montage> {
	const ctx = await authedApiContext(page);
	try {
		const fys: Array<{ startDate: string; endDate: string }> = await (await ctx.get('/api/v1/fiscal-years')).json();
		const fy = fys.sort((x, y) => y.startDate.localeCompare(x.startDate))[0];
		const accounts: Array<{ id: number; number: string }> = await (
			await ctx.get('/api/v1/accounts?includeArchived=true')
		).json();
		const bank = accounts.find((a) => /^10[0-9]{2}$/.test(a.number))!;
		const used = new Set(accounts.map((a) => a.number));
		const number = Array.from({ length: 100 }, (_, i) => String(6900 + i)).find((n) => !used.has(n))!;
		const created = await ctx.post('/api/v1/accounts', {
			data: { number, name: 'Charge E2E 56-1', accountType: 'Expense' },
		});
		expect(created.ok(), `compte : ${created.status()}`).toBeTruthy();
		const accountId = ((await created.json()) as { id: number }).id;
		const t0 = Date.now();
		for (let i = 0; i < N; i += 10) {
			await Promise.all(
				Array.from({ length: Math.min(10, N - i) }, (_, k) =>
					ctx
						.post('/api/v1/journal-entries', {
							data: {
								entryDate: fy.startDate,
								journal: 'OD',
								description: `E2E 56-1 n° ${i + k + 1}`,
								lines: [
									{ accountId, debit: '1.00', credit: '0.00' },
									{ accountId: bank.id, debit: '0.00', credit: '1.00' },
								],
							},
						})
						.then((r) => expect(r.ok(), `écriture : ${r.status()}`).toBeTruthy()),
				),
			);
		}
		console.log(`56-1 : ${N} écritures créées en ${Date.now() - t0} ms`);
		// La 401ᵉ ligne, lue par l'API dans l'ordre du grand livre.
		const gl = await (
			await ctx.get(
				`/api/v1/reports/general-ledger?from=${fy.startDate}&to=${fy.endDate}&accountIds=${accountId}&offset=400&limit=1`,
			)
		).json();
		const entry401 = gl.sections[0].lines[0].entryId as number;
		const elsewhere = await createJournalEntryViaApi(page, 'E2E 56-1 — ailleurs', '3.00');
		return { accountId, from: fy.startDate, to: fy.endDate, entry401, elsewhere };
	} finally {
		await disposeContextSafe(ctx);
	}
}

const href = (m: Montage, entryId: number) =>
	`/reports?tab=general-ledger&accountId=${m.accountId}&from=${m.from}&to=${m.to}&entryId=${entryId}`;

test.describe('56-1', () => {
	test('l’écriture surlignée est amenée à l’écran ; la fenêtre autour d’elle ; Retour la rétablit', async ({ page }) => {
		test.setTimeout(180_000);
		await page.setViewportSize({ width: 1280, height: 420 });
		await login(page);
		const m = await monter(page);

		// 1. L'adresse d'une écriture : la ligne surlignée, dans la fenêtre, la page défilée.
		await page.goto(href(m, m.entry401));
		const ligne = page.getByTestId('ledger-line-highlighted').first();
		await expect(ligne).toHaveAttribute('aria-current', 'true', { timeout: 15000 });
		await expect(ligne).toBeInViewport();
		expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
		await expect(page.getByTestId(`ledger-window-range-${m.accountId}`)).toContainText(`Lignes 151 à ${N} sur ${N}`);
		await expect(page.getByTestId(`ledger-load-next-${m.accountId}`)).toHaveCount(0);
		await capture(page, '1-ligne-surlignee-au-centre');
		const axe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).include('[data-testid="general-ledger"]').analyze();
		expect(axe.violations).toEqual([]);

		// 2. Rechargement : de nouveau surlignée et dans la fenêtre.
		await page.reload();
		await expect(page.getByTestId('ledger-line-highlighted').first()).toBeInViewport({ timeout: 15000 });

		// 3. Charger les 150 précédentes : le bouton disparaît, le focus va à la première ligne chargée.
		const precedentes = page.getByTestId(`ledger-load-previous-${m.accountId}`);
		await expect(precedentes).toContainText('Charger les 150 précédentes');
		await precedentes.scrollIntoViewIfNeeded();
		await capture(page, '2-bouton-precedentes');
		await precedentes.click();
		await expect(precedentes).toHaveCount(0);
		await expect(page.getByTestId(`ledger-window-range-${m.accountId}`)).toContainText(`Lignes 1 à ${N} sur ${N}`);
		await expect(page.locator('tr[data-line-id]:focus')).toHaveCount(1);
		await capture(page, '3-toutes-les-lignes-chargees');

		// 4. AC-8 — un lien de compte de la ligne surlignée, puis Retour : surlignée, dans la fenêtre.
		await page.goto(href(m, m.entry401));
		const surlignee = page.getByTestId('ledger-line-highlighted').first();
		await expect(surlignee).toBeInViewport({ timeout: 15000 });
		await surlignee.locator('[data-testid^="ledger-counterpart-"] a').first().click();
		await expect(page).not.toHaveURL(/entryId=/);
		await page.goBack();
		await expect(page).toHaveURL(/entryId=/);
		await expect(page.getByTestId('ledger-line-highlighted').first()).toHaveAttribute('aria-current', 'true', { timeout: 15000 });
		await expect(page.getByTestId('ledger-line-highlighted').first()).toBeInViewport();

		// 5. Une écriture sans ligne sur ce compte : l'avis « absente ».
		await page.goto(href(m, m.elsewhere));
		await expect(page.getByTestId('ledger-entry-not-shown')).toBeVisible({ timeout: 15000 });
		await capture(page, '4-avis-absente');
	});
});
