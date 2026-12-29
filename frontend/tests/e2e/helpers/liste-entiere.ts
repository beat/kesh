import { expect, type Locator } from '@playwright/test';

/**
 * Ouvre la liste d'un champ à suggestions et exige qu'elle se voie en entier : `ratio: 1` compte ce
 * que coupe un cadre défilant, comme celui de `ui/table` (Story 125-12). `vider` efface le texte pour que
 * toutes les options paraissent. Capture, puis ferme la liste.
 */
export async function expectListeEntiere(champ: Locator, capture: string, vider = false): Promise<void> {
	const page = champ.page();
	const avant = page.viewportSize();
	await page.setViewportSize({ width: 1280, height: 1000 });
	await champ.click();
	if (vider) await champ.fill('');
	await expect(champ).toHaveAttribute('aria-controls', /.+/);
	const id = await champ.getAttribute('aria-controls');
	const liste = page.locator(`[id="${id}"]`);
	await expect(liste).toBeVisible();
	await page.screenshot({ path: capture });
	await expect(liste).toBeInViewport({ ratio: 1 });
	await champ.press('Escape');
	await expect(liste).toHaveCount(0);
	if (avant) await page.setViewportSize(avant);
}
