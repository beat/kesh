import { expect, type Page } from '@playwright/test';
import { seedTestState } from './test-state';

/**
 * L'assistant de configuration joué à l'interface (#97), partagé par les specs `onboarding*`.
 * Sélecteurs par `id` et `data-testid` seulement : aucun libellé traduit.
 */

/** Base neuve (préréglage `fresh`), connexion de son seul compte, assistant affiché. */
export async function connexionBaseNeuve(page: Page): Promise<void> {
	await seedTestState('fresh');
	await page.goto('/login');
	await page.fill('#username', 'changeme');
	await page.fill('#password', 'changeme');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL(/\/onboarding$/);
	await expect(page.getByTestId('onboarding-screen-0')).toBeVisible();
}

/** Langue, mode, puis données de démonstration : l'application s'ouvre avec sa bannière. */
export async function choisirDemo(page: Page): Promise<void> {
	await page.getByTestId('onboarding-language-FR').click();
	await page.getByTestId('onboarding-mode-guided').click();
	await page.getByTestId('onboarding-path-demo').click();
	await expect(page).toHaveURL('/');
	await expect(page.getByTestId('demo-banner')).toBeVisible();
}

export interface ChoixProduction {
	mode?: 'guided' | 'expert';
	orgType?: 'independant' | 'association' | 'pme';
	nom?: string;
}

/** Le chemin production, de la langue aux coordonnées : l'étape du compte bancaire est prête. */
export async function jouerJusquAuCompteBancaire(
	page: Page,
	{ mode = 'guided', orgType = 'pme', nom = 'Exemple Conseil Sàrl' }: ChoixProduction = {},
): Promise<void> {
	await page.getByTestId('onboarding-language-FR').click();
	await page.getByTestId(`onboarding-mode-${mode}`).click();
	await page.getByTestId('onboarding-path-production').click();
	await page.getByTestId(`onboarding-org-type-${orgType}`).click();
	await page.getByTestId('onboarding-accounting-lang-FR').click();
	await expect(page.getByTestId('onboarding-screen-5')).toBeVisible();
	await page.fill('#coord-name', nom);
	await page.fill('#coord-street', 'Rue du Lac');
	await page.fill('#coord-npa', '1003');
	await page.fill('#coord-city', 'Lausanne');
	await page.getByTestId('onboarding-coordinates-submit').click();
	await expect(page.getByTestId('onboarding-screen-6')).toBeVisible();
	// La liste des comptes liables chargée : l'envoi est permis (Story 34-1).
	await expect(page.getByTestId('onboarding-bank-save')).toBeEnabled();
}

/** La page « Configuration terminée », puis *Commencer* : l'application est ouverte. */
export async function commencer(page: Page): Promise<void> {
	await expect(page.getByTestId('onboarding-screen-done')).toBeVisible();
	await page.getByTestId('onboarding-done-start').click();
	await expect(page).toHaveURL('/');
	await expect(page.getByTestId('nav-group-quotidien')).toBeVisible();
}
