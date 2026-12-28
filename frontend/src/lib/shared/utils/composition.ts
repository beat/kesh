/**
 * *Entrée* d'une saisie composée (accents morts, écritures asiatiques) : elle valide le mot, pas
 * le champ. Commun aux listes de choix à texte tapé.
 *
 * `isComposing` : composition en cours, l'événement suit son cours. `keyCode === 229` hors
 * composition : l'*Entrée* de fin de composition sous WebKit, et certains claviers virtuels
 * (#1239). Là, le navigateur peut envoyer le formulaire : si un choix est en cours (`retenir` :
 * texte tapé, option désignée, réponse attendue), l'envoi est empêché, sans rien choisir.
 *
 * Rend `true` quand l'appelant doit s'arrêter là.
 */
export function entreeDeComposition(e: KeyboardEvent, retenir: boolean): boolean {
	if (e.isComposing) return true;
	if (e.keyCode !== 229) return false;
	if (retenir) e.preventDefault();
	return true;
}
