import { test, expect, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

/**
 * Tests E2E — Authentification & Accessibilité (Story 1.11)
 *
 * Ces tests nécessitent un backend Kesh fonctionnel sur localhost
 * avec `KESH_TEST_MODE=true` (cf. Story 6.4).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	// Clear localStorage after each test to prevent token bleed to next test
	await clearAuthStorage(page);
});

test.describe('Login', () => {
	test('login réussi → redirection accueil, affichage header/sidebar', async ({ page }) => {
		await page.goto('/login');

		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');

		// Redirection vers l'accueil
		await expect(page).toHaveURL('/');

		// Header visible avec logo Kesh
		await expect(page.locator('header')).toBeVisible();
		await expect(page.locator('header').getByText('Kesh')).toBeVisible();

		// Sidebar navigation visible
		await expect(page.locator('nav[aria-label="Navigation principale"]')).toBeVisible();
	});

	test('login échoué → message d\'erreur affiché', async ({ page }) => {
		await page.goto('/login');

		await page.fill('#username', 'wrong');
		await page.fill('#password', 'wrong');
		await page.click('button[type="submit"]');

		// Rester sur la page login
		await expect(page).toHaveURL(/\/login/);

		// Message d'erreur visible
		await expect(page.locator('#login-error')).toContainText('Identifiant ou mot de passe incorrect');
	});

	test('accès page protégée sans auth → redirect login', async ({ page }) => {
		// Tenter d'accéder à l'accueil sans être connecté
		await page.goto('/');

		// Doit être redirigé vers /login
		await expect(page).toHaveURL(/\/login/);
	});

	// Story 119-5 (#1714) — le lien ouvert sans session se retrouve après la connexion.
	test('lien ouvert sans session → connexion → la page du lien', async ({ page }) => {
		await page.goto('/reports?tab=journals');
		await expect(page).toHaveURL(/\/login\?next=/);

		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');

		await expect(page).toHaveURL(/\/reports\?tab=journals/);
		await expect(page.locator('#reports-tab-journals')).toHaveAttribute('aria-selected', 'true');
	});

	// Une page gardée par rôle, et une page sans chargement propre : la garde de connexion passe la première.
	for (const lien of ['/settings/dunning', '/contacts?archived=1']) {
		test(`lien ouvert sans session, ${lien} → la page du lien`, async ({ page }) => {
			await page.goto(lien);
			await expect(page).toHaveURL(`/login?next=${encodeURIComponent(lien)}`);
			await page.fill('#username', 'admin');
			await page.fill('#password', 'admin123');
			await page.click('button[type="submit"]');
			await expect(page).toHaveURL(new RegExp(`${lien.split('?')[0]}(\\?|$)`));
		});
	}

	// Une adresse d'un autre site n'est jamais suivie : l'accueil de Kesh.
	test('/login?next=//autre-site → accueil de Kesh', async ({ page }) => {
		await page.goto('/login?next=//site.example/x');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');
	});

	test('raccourci Ctrl+S déclenche l\'événement kesh:save', async ({ page }) => {
		// Se connecter d'abord
		await page.goto('/login');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');

		// Attacher le listener AVANT de presser la touche (évite la race condition)
		await page.evaluate(() => {
			(window as unknown as Record<string, boolean>).__keshSaveFired = false;
			window.addEventListener('kesh:save', () => {
				(window as unknown as Record<string, boolean>).__keshSaveFired = true;
			}, { once: true });
		});

		// Presser Ctrl+S
		await page.keyboard.press('Control+s');

		// Vérifier que l'événement a été déclenché
		const eventFired = await page.evaluate(
			() => (window as unknown as Record<string, boolean>).__keshSaveFired,
		);
		expect(eventFired).toBe(true);
	});
});

// Story 123-1 (#2321) — « Se déconnecter » et le serveur qui se tait.
test.describe('Déconnexion', () => {
	async function connexion(page: Page) {
		await page.goto('/login');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');
	}
	async function seDeconnecter(page: Page) {
		await page.getByTestId('user-menu-trigger').click();
		await page.getByTestId('user-menu-logout').click();
	}

	for (const [nom, motif] of [
		['déconnexion muette', '**/api/v1/auth/logout'],
		['serveur entièrement muet', '**/*'],
	]) {
		test(`${nom} → avis sur place, sans aucune donnée ; le serveur revenu, la session est fermée`, async ({
			page,
		}) => {
			test.setTimeout(60_000);
			await connexion(page);
			await page.goto('/accounts');
			await expect(page.getByTestId('account-table')).toBeVisible();

			await page.route(motif, () => {});
			await seDeconnecter(page);

			// Dès le clic, l'écran d'attente remplace la page.
			await expect(page.getByTestId('logout-screen')).toBeVisible();
			await expect(page.getByTestId('account-table')).toHaveCount(0);
			await expect(page.getByTestId('user-menu-trigger')).toHaveCount(0);

			await expect(page.getByTestId('logout-screen-unconfirmed')).toBeVisible({ timeout: 15_000 });
			await expect(page.getByTestId('logout-screen-retrying')).toBeVisible();
			if (process.env.KESH_CAPTURES_DIR) {
				await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/deconnexion-non-confirmee.png` });
			}
			// Un essai muet de plus : l'avis reste.
			await page.waitForTimeout(6_000);
			await expect(page.getByTestId('logout-screen-unconfirmed')).toBeVisible();

			// Le serveur revient : un nouvel essai aboutit seul.
			await page.unrouteAll({ behavior: 'ignoreErrors' });
			await expect(page).toHaveURL('/login', { timeout: 40_000 });
			await page.goto('/accounts');
			await expect(page).toHaveURL(/\/login\?next=/);
		});
	}

	test('l’autre onglet quitte aussi ses données', async ({ page, context }) => {
		await connexion(page);
		const autre = await context.newPage();
		await autre.goto('/accounts');
		await expect(autre.getByTestId('account-table')).toBeVisible();
		await seDeconnecter(page);
		await expect(page).toHaveURL('/login');
		await expect(autre).toHaveURL('/login');
		await expect(autre.getByTestId('account-table')).toHaveCount(0);
	});

	test('connexion dans un autre onglet pendant les essais → la session neuve reste', async ({
		page,
		context,
	}) => {
		test.setTimeout(60_000);
		await connexion(page);
		await page.route('**/api/v1/auth/logout', () => {});
		await seDeconnecter(page);
		await expect(page.getByTestId('logout-screen-unconfirmed')).toBeVisible({ timeout: 15_000 });

		const autre = await context.newPage();
		await autre.goto('/login?reason=logout_unconfirmed');
		await autre.fill('#username', 'admin');
		await autre.fill('#password', 'admin123');
		await autre.click('button[type="submit"]');
		await expect(autre).toHaveURL('/');
		await expect(page.getByTestId('logout-screen-retrying')).toHaveCount(0);

		await page.unrouteAll({ behavior: 'ignoreErrors' });
		await page.waitForTimeout(7_000);
		await autre.goto('/accounts');
		await expect(autre.getByTestId('account-table')).toBeVisible();
	});
});

test.describe('Accessibilité', () => {
	test('page login — axe-core sans violations', async ({ page }) => {
		await page.goto('/login');
		// Story 17-4e (T-E4) — anti-flake : attendre l'hydratation SvelteKit
		// (CSR pur, ssr=false) avant l'analyse. Sans ce wait, axe peut analyser
		// le shell SPA nu (aucun landmark <main> encore rendu) → faux
		// « landmark-one-main » selon le timing machine.
		await page.locator('main').waitFor();

		const results = await new AxeBuilder({ page }).analyze();

		expect(results.violations).toEqual([]);
	});

	test('layout principal — axe-core sans violations', async ({ page }) => {
		// Se connecter d'abord
		await page.goto('/login');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');

		const results = await new AxeBuilder({ page }).analyze();

		expect(results.violations).toEqual([]);
	});
});
