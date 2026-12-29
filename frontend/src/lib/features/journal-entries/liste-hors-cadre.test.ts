// @vitest-environment jsdom
// #1181 — la liste d'un champ de compte ne se rogne pas au bord d'un cadre défilant.
import { afterEach, describe, expect, it, vi } from 'vitest';
import { listeHorsCadre } from './liste-hors-cadre';

/** Un cadre (100 à 400), un champ à `haut`, une liste de 200 dont le repère est en (50, 20). */
function monter(haut: number, marque = true) {
	document.body.innerHTML = `<div id="cadre"${marque ? ' data-liste-hors-cadre' : ''}><div id="champ"><div id="liste"></div></div></div>`;
	const el = (id: string) => document.getElementById(id)!;
	const pose = { haut };
	el('cadre').getBoundingClientRect = () => new DOMRect(50, 100, 600, 300);
	el('champ').getBoundingClientRect = () => new DOMRect(60, pose.haut, 250, 30);
	el('liste').getBoundingClientRect = () => new DOMRect(50, 20, 250, 200);
	return { liste: el('liste'), pose };
}

describe('listeHorsCadre (#1181)', () => {
	afterEach(() => vi.unstubAllGlobals());

	it('sous le champ, dans le repère du dialogue, et suit le défilement', () => {
		vi.stubGlobal('innerHeight', 720);
		const { liste, pose } = monter(150);
		const { destroy } = listeHorsCadre(liste);
		expect(liste.style.position).toBe('fixed');
		expect(liste.style.width).toBe('250px');
		expect(liste.style.left).toBe('10px');
		expect(liste.style.top).toBe(`${150 + 30 + 4 - 20}px`);

		pose.haut = 120;
		window.dispatchEvent(new Event('scroll'));
		expect(liste.style.top).toBe(`${120 + 30 + 4 - 20}px`);
		pose.haut = 10;
		window.dispatchEvent(new Event('scroll'));
		expect(liste.style.visibility).toBe('hidden');

		destroy?.();
		pose.haut = 150;
		window.dispatchEvent(new Event('scroll'));
		expect(liste.style.visibility).toBe('hidden');
	});

	it('au-dessus du champ quand la place manque dessous', () => {
		vi.stubGlobal('innerHeight', 500);
		const { liste } = monter(350);
		listeHorsCadre(liste).destroy?.();
		expect(liste.style.top).toBe(`${350 - 4 - 200 - 20}px`);
	});

	it('ne fait rien hors d’un cadre marqué', () => {
		const { liste } = monter(150, false);
		listeHorsCadre(liste);
		expect(liste.getAttribute('style')).toBeNull();
	});
});
