import { test, expect, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

/**
 * Tests E2E — Mode Guidé/Expert (Story 2.5)
 * Prérequis backend (Story 6.4) : `KESH_TEST_MODE=true`.
 *
 * Le mode est un réglage de l'installation, enregistré au serveur : chaque test repart du
 * préréglage (mode guidé), et le dernier rend la base dans cet état.
 */

test.beforeEach(async ({ page }) => {
	await seedTestState('with-company');
	await page.goto('/login');
	await page.fill('#username', 'changeme');
	await page.fill('#password', 'changeme');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
	await expect(page.locator('html')).toHaveAttribute('data-mode', 'guided');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test.afterAll(async () => {
	await seedTestState('with-company');
});

/** La bascule par le menu utilisateur, enregistrée au serveur. */
async function basculerEnExpert(page: Page) {
	await page.getByTestId('user-menu-trigger').click();
	const [reponse] = await Promise.all([
		page.waitForResponse(
			(r) => r.url().endsWith('/api/v1/profile/mode') && r.request().method() === 'PUT',
		),
		page.getByTestId('user-menu-mode').click(),
	]);
	expect(reponse.status()).toBe(204);
	await expect(page.locator('html')).toHaveAttribute('data-mode', 'expert');
}

test.describe('Mode toggle', () => {
	test('toggle mode changes data-mode attribute on html', async ({ page }) => {
		await basculerEnExpert(page);

		// Sans la copie locale, le rechargement rend le mode enregistré au serveur.
		await page.evaluate(() => localStorage.removeItem('kesh-mode'));
		await page.reload();
		await expect(page.locator('html')).toHaveAttribute('data-mode', 'expert');
	});
});

test.describe('Ctrl+N shortcut (Expert mode)', () => {
	test('Ctrl+N navigates to journal-entries in Expert mode', async ({ page }) => {
		// Le raccourci lit le mode de l'application, non l'attribut `data-mode` de la page.
		await basculerEnExpert(page);
		await expect(page.getByTestId('user-menu-mode')).toHaveCount(0);

		await page.keyboard.press('Control+n');

		await expect(page).toHaveURL(/\/journal-entries/);
	});
});
