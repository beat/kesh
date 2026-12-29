/**
 * #1181 — la liste d'un champ de compte placé dans un cadre qui défile
 * (`[data-liste-hors-cadre]`). En `absolute`, elle serait rognée au bord du cadre : elle passe en
 * `fixed`, sous le champ, ou au-dessus s'il n'y a plus la place dessous, et suit le défilement.
 * Hors d'un tel cadre, l'action ne fait rien.
 *
 * Le repère d'un élément `fixed` est la fenêtre du dialogue (elle porte une transformation), non
 * l'écran : la position se calcule donc par différence avec la place réelle de la liste.
 */
const ECART = 4;

export function listeHorsCadre(liste: HTMLElement): { destroy?: () => void } {
	const champ = liste.parentElement;
	const cadre = champ?.closest<HTMLElement>('[data-liste-hors-cadre]');
	if (!champ || !cadre) return {};

	function placer() {
		const c = champ!.getBoundingClientRect();
		const bord = cadre!.getBoundingClientRect();
		Object.assign(liste.style, {
			position: 'fixed',
			margin: '0',
			left: '0px',
			top: '0px',
			width: `${c.width}px`,
			// Champ sorti du cadre par le défilement : sa liste ne flotte pas sur le reste.
			visibility: c.bottom < bord.top || c.top > bord.bottom ? 'hidden' : 'visible',
		});
		const l = liste.getBoundingClientRect();
		const dessous = c.bottom + ECART;
		const dessus = c.top - ECART - l.height;
		const y = dessous + l.height > window.innerHeight && dessus >= 0 ? dessus : dessous;
		liste.style.left = `${c.left - l.left}px`;
		liste.style.top = `${y - l.top}px`;
	}

	placer();
	// La hauteur change avec la saisie ; le dialogue bouge pendant son ouverture.
	const taille = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(placer);
	taille?.observe(liste);
	taille?.observe(champ);
	window.addEventListener('scroll', placer, true);
	window.addEventListener('resize', placer);
	window.addEventListener('animationend', placer, true);
	return {
		destroy() {
			taille?.disconnect();
			window.removeEventListener('scroll', placer, true);
			window.removeEventListener('resize', placer);
			window.removeEventListener('animationend', placer, true);
		},
	};
}
