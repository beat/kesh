/** État d'onboarding retourné par l'API. */
export interface OnboardingState {
	stepCompleted: number;
	isDemo: boolean;
	uiMode: 'guided' | 'expert' | null;
	/** `true` tant que la company courante est un placeholder (bootstrap DB vide
	 * ou wizard avant complétion). Sert au nudge de renommage non-bloquant. */
	isStub: boolean;
	/** `true` si `KESH_PRODUCTION_RESET` est posé au serveur ; sinon la réinitialisation d'une
	 * démonstration y est refusée et la bannière n'en montre pas le bouton. Absent : non. */
	resetEnabled?: boolean;
}
