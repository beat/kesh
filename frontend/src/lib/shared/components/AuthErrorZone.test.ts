import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import AuthErrorZone from './AuthErrorZone.svelte';

afterEach(() => cleanup());

describe('AuthErrorZone (#1528)', () => {
	// MUTATION : ne monter la zone qu'avec un message ; un lecteur d'écran ne l'annoncerait plus.
	it('sans message : la zone est là, vide, prête à annoncer', () => {
		const { getByRole } = render(AuthErrorZone, { id: 'zone', message: '', icon: null });
		const zone = getByRole('alert');
		expect(zone.id).toBe('zone');
		expect(zone.getAttribute('aria-live')).toBe('polite');
		expect(zone.children.length).toBe(0);
	});

	it.each([
		['alert', 'lucide-triangle-alert'],
		['rate', 'lucide-clock'],
		['network', 'lucide-wifi-off'],
		['server', 'lucide-circle-x'],
		[null, 'lucide-circle-x'],
	])('icône « %s » : %s', (icon, classe) => {
		const { getByTestId, container } = render(AuthErrorZone, { id: 'z', message: 'Refus', icon, testId: 'refus' });
		expect(getByTestId('refus').textContent).toBe('Refus');
		const svg = container.querySelector('svg');
		expect(svg?.classList.contains(classe)).toBe(true);
		expect(svg?.getAttribute('aria-hidden')).toBe('true');
	});
});
