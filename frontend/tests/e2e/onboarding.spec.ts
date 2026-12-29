import { test, expect, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	choisirDemo,
	commencer,
	connexionBaseNeuve,
	jouerJusquAuCompteBancaire,
} from './helpers/onboarding';

/**
 * Tests E2E — Flux d'onboarding Chemin A (Story 2.2)
 *
 * Prérequis backend (Story 6.4) : `KESH_TEST_MODE=true`. Chaque test repart du préréglage
 * `fresh` (seul compte `changeme/changeme`, assistant à l'étape 0) : `onboarding_state` ne
 * revient pas en arrière dans un run. Le dernier rend la base au préréglage de la suite.
 */

test.beforeEach(async ({ page }) => {
	await connexionBaseNeuve(page);
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test.afterAll(async () => {
	await seedTestState('with-company');
});

/**
 * Le serveur n'accepte de réinitialiser une démonstration que lancé avec
 * `KESH_PRODUCTION_RESET` ; la recette de `docs/testing.md` ne le pose pas. Qui le pose au
 * serveur le pose aussi au runner : le test joue alors la vraie réinitialisation.
 */
const REINITIALISATION_ACTIVEE = ['1', 'true', 'yes', 'on'].includes(
	(process.env.KESH_PRODUCTION_RESET ?? '').trim().toLowerCase(),
);

const REINITIALISATION = '**/api/v1/onboarding/reset';

/** Fait dire à l'état de l'assistant que le réglage est posé : le bouton de la bannière se montre. */
async function simulerReglagePose(page: Page) {
	await page.route(/\/api\/v1\/onboarding\/(state|language|mode|seed-demo)$/, async (route) => {
		const reponse = await route.fetch();
		await route.fulfill({ response: reponse, json: { ...(await reponse.json()), resetEnabled: true } });
	});
}

async function etatServeur(page: Page): Promise<{ stepCompleted: number; isDemo: boolean }> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get('/api/v1/onboarding/state');
		expect(res.status()).toBe(200);
		return await res.json();
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Ouvre la confirmation de la bannière et la valide. */
async function demanderReinitialisation(page: Page) {
	await page.getByTestId('demo-banner-reset').click();
	await expect(page.getByTestId('demo-reset-dialog')).toContainText(
		'Toutes les données de démonstration',
	);
	await page.getByTestId('demo-reset-confirm').click();
}

test.describe('Onboarding Wizard', () => {
	test('étape 1 — choix de langue affiche 4 options', async ({ page }) => {
		await expect(page.locator('[data-testid^="onboarding-language-"]')).toHaveText([
			'Français',
			'Deutsch',
			'Italiano',
			'English',
		]);
	});

	test('flux complet : langue → mode → démo → bannière visible', async ({ page }) => {
		await page.getByTestId('onboarding-language-FR').click();
		await expect(page.getByTestId('onboarding-mode-guided')).toBeVisible();
		await expect(page.getByTestId('onboarding-mode-expert')).toBeVisible();
		await page.getByTestId('onboarding-mode-guided').click();
		await page.getByTestId('onboarding-path-demo').click();

		await expect(page).toHaveURL('/');
		await expect(page.getByTestId('demo-banner')).toContainText('Instance de démonstration');
	});

	test('bannière démo — reset redirige vers onboarding', async ({ page }) => {
		if (!REINITIALISATION_ACTIVEE) await simulerReglagePose(page);
		await choisirDemo(page);
		if (!REINITIALISATION_ACTIVEE) {
			// Réponse du serveur simulée : `onboarding_e2e.rs` couvre la vraie.
			await page.route(REINITIALISATION, (route) =>
				route.fulfill({
					json: { stepCompleted: 0, isDemo: false, uiMode: null, isStub: true, resetEnabled: true },
				}),
			);
		}

		await demanderReinitialisation(page);

		await expect(page).toHaveURL(/\/onboarding$/);
		await expect(page.getByTestId('onboarding-screen-0')).toBeVisible();
		if (REINITIALISATION_ACTIVEE) {
			expect(await etatServeur(page)).toMatchObject({ stepCompleted: 0, isDemo: false });
		}
	});

	test('bannière démo — réglage du serveur absent : pas de bouton, et le serveur refuse', async ({
		page,
	}) => {
		test.skip(REINITIALISATION_ACTIVEE, 'KESH_PRODUCTION_RESET est posé : le serveur accepte');
		await choisirDemo(page);

		await expect(page.getByTestId('demo-banner-reset')).toHaveCount(0);
		const ctx = await authedApiContext(page);
		try {
			const reponse = await ctx.post('/api/v1/onboarding/reset');
			expect(reponse.status()).toBe(403);
			expect((await reponse.json()).error.code).toBe('ONBOARDING_RESET_FORBIDDEN');
		} finally {
			await disposeContextSafe(ctx);
		}
		expect(await etatServeur(page)).toMatchObject({ stepCompleted: 3, isDemo: true });
	});
});

test.describe('Onboarding — Reprise après interruption', () => {
	test('F5 à étape 2 reprend à étape 2', async ({ page }) => {
		await page.getByTestId('onboarding-language-FR').click();
		await expect(page.getByTestId('onboarding-screen-1')).toBeVisible();

		await page.reload();

		await expect(page.getByTestId('onboarding-screen-1')).toBeVisible();
		await expect(page.getByTestId('onboarding-mode-guided')).toBeVisible();
	});
});

test.describe('Onboarding — Story 2.6: Invoice Settings Pre-fill (AC 5-6)', () => {
	/** La facture neuve est prête : les comptes de facturation sont déjà désignés. */
	async function factureNeuvePrete(page: Page) {
		await page.goto('/invoices/new');
		// Le bouton ne s'active qu'une fois les réglages lus : l'absence de l'avis se juge après.
		await expect(page.getByTestId('create-invoice-button')).toBeEnabled();
		await expect(page.getByTestId('invoice-config-warning')).toHaveCount(0);
	}

	test('AC 5: Path A (démo) — comptes de facturation pré-remplis automatiquement', async ({ page }) => {
		await choisirDemo(page);
		await factureNeuvePrete(page);
	});

	test('AC 6: Path B (production) — comptes de facturation pré-remplis après onboarding', async ({ page }) => {
		await jouerJusquAuCompteBancaire(page, { orgType: 'independant' });
		await page.getByTestId('onboarding-skip-bank').click();
		await commencer(page);
		await factureNeuvePrete(page);
	});
});
