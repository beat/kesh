// Story 119-4 (§ 8 à § 10) — les gestes qui ferment une fenêtre, pour les tests de
// `*-close-while-sending.test.ts`.

import { expect } from 'vitest';
import { fireEvent, waitFor } from '@testing-library/svelte';

/**
 * bits-ui inscrit la couche de la fenêtre dans `bitsDismissableLayers` par un minuteur, après l'ouverture.
 * Un clic tiré avant ne ferme rien, et l'absence de fermeture ne prouverait rien. Un test qui finit avant
 * laisse le minuteur inscrire la couche d'une fenêtre démontée : le test suivant en compte deux.
 */
async function coucheInscrite(): Promise<void> {
	await waitFor(() =>
		expect(
			(globalThis as unknown as { bitsDismissableLayers: Map<unknown, unknown> })
				.bitsDismissableLayers.size,
		).toBe(1),
	);
}

/** Un appui de souris hors de la fenêtre, que bits-ui traite après 10 ms. */
async function clicACote(): Promise<void> {
	await coucheInscrite();
	await fireEvent(
		document.body,
		new MouseEvent('pointerdown', { bubbles: true, button: 0, clientX: 5, clientY: 5 }),
	);
	await new Promise((r) => setTimeout(r, 50));
}

async function echap(fenetre: HTMLElement): Promise<void> {
	await coucheInscrite();
	await fireEvent.keyDown(fenetre, { key: 'Escape' });
}

export const GESTES_DE_FERMETURE: [string, (fenetre: HTMLElement) => Promise<void>][] = [
	['Échap', echap],
	['clic à côté', clicACote],
];

/**
 * Oublie les couches des fenêtres que les tests précédents du fichier ont démontées, une fois passé le
 * minuteur qui les inscrit. À appeler avant de monter la page.
 */
export async function oublierCouches(): Promise<void> {
	await new Promise((r) => setTimeout(r, 50));
	(globalThis as unknown as { bitsDismissableLayers?: Map<unknown, unknown> }).bitsDismissableLayers?.clear();
}

/** La croix, ou un *Annuler* posé par `Dialog.Close`, s'il est actif. */
export const croix = (fenetre: HTMLElement) =>
	fenetre.querySelector<HTMLElement>('[data-slot="dialog-close"]:not([disabled])');

/**
 * #2328 — pendant l'envoi, ni Échap, ni un clic à côté, ni la croix, ni *Annuler* ne ferment la
 * fenêtre. À appeler l'envoi en vol ; `annuler` est le bouton de renoncement de la fenêtre.
 */
export async function verifierRetenue(
	fenetre: () => HTMLElement | null,
	annuler: HTMLElement,
): Promise<void> {
	await waitFor(() => expect((annuler as HTMLButtonElement).disabled).toBe(true));
	for (const [nom, geste] of GESTES_DE_FERMETURE) {
		const ouverte = fenetre();
		expect(ouverte, `la fenêtre est ouverte avant : ${nom}`).not.toBeNull();
		await geste(ouverte as HTMLElement);
		expect(fenetre(), `${nom} ne ferme pas pendant l'envoi`).not.toBeNull();
	}
	expect(croix(fenetre() as HTMLElement), 'pas de croix pendant l’envoi').toBeNull();
}
