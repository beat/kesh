import { test, expect } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import { commencer, connexionBaseNeuve, jouerJusquAuCompteBancaire } from './helpers/onboarding';

/**
 * Tests E2E — Flux d'onboarding Chemin B (Story 2.3)
 *
 * Prérequis backend (Story 6.4) : `KESH_TEST_MODE=true`. Chaque test repart du préréglage
 * `fresh` : `onboarding_state` ne revient pas en arrière dans un run. Le dernier rend la
 * base au préréglage de la suite.
 */

test.describe('Onboarding Path B', () => {
	test.beforeEach(async ({ page }) => {
		await connexionBaseNeuve(page);
	});

	test.afterEach(async ({ page }) => {
		await clearAuthStorage(page);
	});

	test.afterAll(async () => {
		await seedTestState('with-company');
	});

	test('flux complet Path B : langue → mode → production → org → accounting → coords → bank', async ({ page }) => {
		// KF-032 (#124) : ce test attend `incomplete-config-banner` après un compte bancaire
		// passé, mais la finalisation mène à l'étape 8 et la bannière ne paraît qu'aux étapes 6
		// et 7 (36-17, #1187). Avertir de l'absence de compte bancaire demande une décision produit.
		test.fixme(true, 'KF-032 (#124) — bannière config-incomplète jamais affichée après finalize');
		await jouerJusquAuCompteBancaire(page);
		await page.getByTestId('onboarding-skip-bank').click();
		await commencer(page);
		await expect(page.getByTestId('incomplete-config-banner')).toBeVisible();
	});

	test('flux Path B avec banque configurée → pas de bannière bleue', async ({ page }) => {
		await jouerJusquAuCompteBancaire(page, {
			mode: 'expert',
			orgType: 'association',
			nom: 'Mon Association',
		});
		await page.fill('#bank-name', 'Exemple Banque SA');
		await page.fill('#bank-iban', 'CH93 0076 2011 6238 5295 7');
		await page.getByTestId('onboarding-bank-save').click();

		await commencer(page);
		await expect(page.getByTestId('incomplete-config-banner')).toHaveCount(0);
	});

	test('fresh-install : bannière stub visible au départ, disparaît après coordonnées (#120)', async ({
		page,
	}) => {
		// Le préréglage `fresh` pose une société provisoire (is_stub=TRUE), comme le premier
		// démarrage sur une base vide : l'avis est là dès le début de l'assistant.
		await expect(page.getByTestId('onboarding-stub-notice')).toBeVisible();

		await jouerJusquAuCompteBancaire(page, { nom: 'Vraie Société SA' });

		// À l'étape bancaire, is_stub est repassé à FALSE : l'avis a disparu.
		await expect(page.getByTestId('onboarding-stub-notice')).toHaveCount(0);

		await page.getByTestId('onboarding-skip-bank').click();
		await commencer(page);
	});
});
