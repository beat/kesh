import { expect, test, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Tests E2E — Story tva1-1b (#394, AC-4) : l'écran *Paramètres → Codes TVA*.
 *
 * Mode série (patron `backup-schedule.spec.ts`) : les étapes se suivent sur un même état.
 * La société du préréglage `with-company` ne porte pas le jeu suisse (C-1-18 de tva1-1a)
 * et ses quatre taux sont ceux de 2024 : la spec l'installe d'abord par l'écran.
 *
 * Sélecteurs par `data-testid` seulement (garde `e2e-selecteurs-traduits`) ; les nombres
 * des comptes rendus se lisent dans les listes, jamais dans un libellé traduit.
 */

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function ouvrirEcran(page: Page) {
	await login(page);
	await page.goto('/settings/vat-codes');
	await expect(page.getByTestId('vat-codes-new')).toBeVisible();
}

/** Le nombre d'éléments d'une liste du compte rendu (`data-count`, sans libellé traduit). */
async function nombre(page: Page, testId: string): Promise<number> {
	return Number(await page.getByTestId(testId).getAttribute('data-count'));
}

async function idDuCode(page: Page, code: string): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get('/api/v1/vat-codes?includeInactive=true');
		expect(res.ok()).toBeTruthy();
		const codes = (await res.json()) as { id: number; code: string }[];
		const trouve = codes.find((c) => c.code === code);
		expect(trouve, `code ${code}`).toBeTruthy();
		return trouve!.id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function installer(page: Page) {
	await page.getByTestId('vat-codes-install').click();
	await page.getByTestId('vat-codes-install-confirm').click();
	await expect(page.getByTestId('vat-codes-install-report')).toBeVisible();
}

test.describe('Codes TVA — écran Paramètres → Codes TVA', () => {
	test('la carte de Paramètres mène à l’écran ; le jeu suisse s’installe', async ({ page }) => {
		await login(page);
		await page.goto('/settings');
		await page.getByTestId('settings-vat-codes-manage-link').click();
		await expect(page).toHaveURL('/settings/vat-codes');
		await expect(page.getByTestId('vat-codes-new')).toBeVisible();

		await installer(page);
		expect(await nombre(page, 'vat-codes-report-codes-installed')).toBe(21);
		expect(await nombre(page, 'vat-codes-report-codes-skipped')).toBe(0);
		expect(await nombre(page, 'vat-codes-report-rates-installed')).toBe(4);
		expect(await nombre(page, 'vat-codes-report-rates-skipped')).toBe(0);
		await page.getByTestId('vat-codes-report-close').click();

		await expect(page.locator('[data-testid^="vat-codes-row-"]')).toHaveCount(21);
		await expect(page.getByTestId('vat-codes-row-VN')).toBeVisible();
		await expect(page.getByTestId('vat-codes-row-420')).toBeVisible();
	});

	test('créer, modifier, refuser un doublon, désactiver, supprimer', async ({ page }) => {
		await ouvrirEcran(page);

		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-code').fill('X0');
		await page.getByTestId('vat-codes-field-label').fill('Vente E2E');
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-dialog')).toBeHidden();
		await expect(page.getByTestId('vat-codes-row-X0')).toContainText('Vente E2E');

		await page.getByTestId('vat-codes-edit-X0').click();
		await page.getByTestId('vat-codes-field-label').fill('Vente E2E modifiée');
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-dialog')).toBeHidden();
		await expect(page.getByTestId('vat-codes-row-X0')).toContainText('Vente E2E modifiée');

		// Doublon : refusé par le serveur, son message est montré, rien n'est créé.
		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-code').fill('X0');
		await page.getByTestId('vat-codes-field-label').fill('Doublon');
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-form-error')).toContainText('X0');
		await page.keyboard.press('Escape');
		await expect(page.locator('[data-testid="vat-codes-row-X0"]')).toHaveCount(1);

		// Désactiver : la ligne quitte la liste, revient avec les inactifs.
		await page.getByTestId('vat-codes-toggle-X0').click();
		await expect(page.getByTestId('vat-codes-row-X0')).toBeHidden();
		await page.getByTestId('vat-codes-show-inactive').check();
		await expect(page.getByTestId('vat-codes-row-X0')).toBeVisible();

		// Supprimer, après confirmation.
		await page.getByTestId('vat-codes-delete-X0').click();
		await page.getByTestId('vat-codes-delete-confirm').click();
		await expect(page.getByTestId('vat-codes-row-X0')).toHaveCount(0);
	});

	test('un code employé : champs figés en lecture seule, pas de Supprimer', async ({ page }) => {
		await ouvrirEcran(page);
		const id220 = await idDuCode(page, '220');

		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-code').fill('X1');
		await page.getByTestId('vat-codes-field-label').fill('Vente avec équivalence');
		await page.getByTestId('vat-codes-field-kind').selectOption('sale');
		await page.getByTestId('vat-codes-field-category').selectOption('normal');
		await page.getByTestId('vat-codes-equivalence-flat_rate').selectOption(String(id220));
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-dialog')).toBeHidden();
		await expect(page.getByTestId('vat-codes-row-X1')).toBeVisible();

		await expect(page.getByTestId('vat-codes-in-use-220')).toBeVisible();
		await expect(page.getByTestId('vat-codes-delete-220')).toHaveCount(0);
		await page.getByTestId('vat-codes-edit-220').click();
		await expect(page.getByTestId('vat-codes-frozen-reason')).toBeVisible();
		for (const id of [
			'vat-codes-field-kind',
			'vat-codes-field-form-box',
			'vat-codes-method-effective',
			'vat-codes-method-net_tax_rate',
			'vat-codes-method-flat_rate',
		]) {
			await expect(page.getByTestId(id)).toBeDisabled();
		}
		await expect(page.getByTestId('vat-codes-field-label')).toBeEnabled();
		await page.keyboard.press('Escape');
	});

	test('réinstaller après la suppression de VN : VN seul installé, le reste ignoré', async ({
		page,
	}) => {
		await ouvrirEcran(page);
		await page.getByTestId('vat-codes-delete-VN').click();
		await page.getByTestId('vat-codes-delete-confirm').click();
		await expect(page.getByTestId('vat-codes-row-VN')).toHaveCount(0);

		await installer(page);
		expect(await nombre(page, 'vat-codes-report-codes-installed')).toBe(1);
		await expect(page.getByTestId('vat-codes-report-codes-installed').locator('dd')).toHaveText(
			'VN',
		);
		expect(await nombre(page, 'vat-codes-report-codes-skipped')).toBe(20);
		expect(await nombre(page, 'vat-codes-report-rates-installed')).toBe(0);
		expect(await nombre(page, 'vat-codes-report-rates-skipped')).toBe(4);
		await expect(page.getByTestId('vat-codes-report-skip-exists')).toHaveCount(4);
		await expect(page.getByTestId('vat-codes-report-skip-overlap')).toHaveCount(0);
		await page.getByTestId('vat-codes-report-close').click();
		await expect(page.getByTestId('vat-codes-row-VN')).toBeVisible();
	});

	test('un Comptable est redirigé et ne voit pas la carte', async ({ page }) => {
		const username = await createUser(page, 'Comptable');
		await login(page, username, USER_PASSWORD);
		await page.goto('/settings/vat-codes');
		await expect(page).toHaveURL('/');
		await page.goto('/settings');
		await expect(page.getByTestId('settings-vat-rates-manage-link')).toBeVisible();
		await expect(page.getByTestId('settings-vat-codes-manage-link')).toHaveCount(0);
	});
});
