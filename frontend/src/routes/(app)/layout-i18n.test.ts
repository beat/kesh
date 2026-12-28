// Story 58-4 (#861, AC3) — la coque `(app)` passe son placeholder de recherche et son pied de
// page par `i18nMsg`. `i18nMsg` est simulé par une marque allemande (`⟦clé⟧`, arguments
// substitués) : un texte resté en dur en français ne porterait pas la marque.
//
// Story 71-2a (#1788) : le rôle, « Langue », « Mode : », « Se déconnecter » et l'`aria-label`
// de la barre latérale passent aussi par `i18nMsg`.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';

const auth = vi.hoisted(() => ({
	state: {
		currentUser: { role: 'Consultation', username: 'x' } as { role: string; username: string } | null,
		isAuthenticated: true,
		logout: () => Promise.resolve(),
		logoutAndLeave: () => Promise.resolve(),
	},
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, _fallback: string, args?: Record<string, string | number>) =>
		`⟦${key}${args ? ' ' + JSON.stringify(args) : ''}⟧`,
	i18nLocale: { value: 'de-CH' },
	loadI18nMessages: vi.fn(),
}));
vi.mock('$lib/shared/utils/app-version.svelte', () => ({
	appVersion: { value: '9.9.9' },
}));
vi.mock('$lib/app/stores/mode.svelte', () => ({
	modeState: { value: 'guided' },
	toggleMode: vi.fn(),
	syncModeFromServer: vi.fn(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: auth.state,
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	onboardingState: { loaded: false, stepCompleted: 0, isDemo: false, isStub: false },
	i18nMsg: (key: string) => `⟦${key}⟧`,
}));
vi.mock('$lib/features/onboarding/onboarding-screens', () => ({
	showIncompleteBanner: () => false,
}));
vi.mock('$lib/app/stores/company-identity.svelte', () => ({
	companyIdentity: { name: '', load: vi.fn(), clear: vi.fn() },
}));
const comptes = vi.hoisted(() => ({ lire: vi.fn() }));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({ listBankAccounts: () => comptes.lire() }));
vi.mock('$lib/shared/utils/tab-title', () => ({ watchTabTitle: vi.fn() }));
vi.mock('$lib/features/admin-backup/backup-schedule.svelte', () => ({
	backupScheduleState: {},
	refreshBackupScheduleState: vi.fn(),
}));
vi.mock('$lib/features/exchange-rates/exchange-rates.api', () => ({
	acknowledgeNotices: vi.fn(),
	getNotices: vi.fn(() => Promise.resolve([])),
}));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: vi.fn(() => Promise.resolve({})),
}));
vi.mock('$app/state', () => ({ page: { url: { pathname: '/' } } }));
// Fusion de la 0.22.0 dans l'Epic 56 (revue d'intégration, F1 et F2-1) : la coque installe le module de *Retour*
// (56-2, `installReturnScroll`), qui s'abonne aux rappels de navigation ; elle ne monte que le dialogue de la garde
// des modifications non enregistrées (56-3), la garde elle-même étant posée par les pages.
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn(), afterNavigate: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: { info: vi.fn(), error: vi.fn(), success: vi.fn() } }));

import Layout from './+layout.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>contenu</p>' }));

describe('coque (app) — placeholder et pied de page traduits', () => {
	beforeEach(() => {
		document.body.innerHTML = '';
	});

	it('le placeholder de recherche passe par layout-search-placeholder', () => {
		const { container } = render(Layout, { props: { children } });
		const champ = container.querySelector<HTMLInputElement>('input[type="search"]');
		expect(champ?.getAttribute('placeholder')).toBe('⟦layout-search-placeholder⟧');
	});

	it('le pied de page passe par layout-footer-disclaimer, avec la version', () => {
		const { container } = render(Layout, { props: { children } });
		const pied = container.querySelector('footer');
		expect(pied?.textContent).toContain('⟦layout-footer-disclaimer {"version":"9.9.9"}⟧');
		expect(pied?.textContent).not.toContain('Logiciel libre');
		expect(pied?.textContent).not.toContain('fiduciaire');
	});
});

describe('coque (app) — rôle, menu utilisateur et barre latérale traduits (#1788)', () => {
	beforeEach(() => {
		document.body.innerHTML = '';
		comptes.lire.mockResolvedValue([]);
		auth.state.currentUser = { role: 'Consultation', username: 'x' };
	});

	function declencheur(): string {
		const { getByTestId } = render(Layout, { props: { children } });
		return getByTestId('user-menu-trigger').textContent ?? '';
	}

	it('le rôle Consultation passe par layout-role-consultation', () => {
		expect(declencheur()).toContain('⟦layout-role-consultation⟧');
	});

	it('le rôle Admin passe par layout-role-admin', () => {
		auth.state.currentUser = { role: 'Admin', username: 'x' };
		expect(declencheur()).toContain('⟦layout-role-admin⟧');
	});

	it('le rôle Comptable passe par layout-role-comptable', () => {
		auth.state.currentUser = { role: 'Comptable', username: 'x' };
		expect(declencheur()).toContain('⟦layout-role-comptable⟧');
	});

	it('sans utilisateur, le repli passe par layout-user-fallback', () => {
		auth.state.currentUser = null;
		expect(declencheur()).toContain('⟦layout-user-fallback⟧');
	});

	it('un rôle inconnu s’affiche brut', () => {
		auth.state.currentUser = { role: 'Auditeur', username: 'x' };
		const texte = declencheur();
		expect(texte).toContain('Auditeur');
		expect(texte).not.toContain('⟦layout-role');
	});

	it('l’aria-label de la barre latérale passe par layout-nav-label', () => {
		const { container } = render(Layout, { props: { children } });
		expect(container.querySelector('aside nav')?.getAttribute('aria-label')).toBe(
			'⟦layout-nav-label⟧',
		);
	});

	it('le menu ouvert : Langue, Mode et Se déconnecter passent par i18nMsg', async () => {
		auth.state.currentUser = { role: 'Admin', username: 'x' };
		const { getByTestId } = render(Layout, { props: { children } });
		const bouton = getByTestId('user-menu-trigger');
		bouton.focus();
		await fireEvent.pointerDown(bouton, { button: 0, ctrlKey: false, pointerType: 'mouse' });
		// Le menu s'ouvre à `pointerdown` (bits-ui) ; le contenu est rendu dans un portail du `body`.
		await waitFor(() => expect(bouton.getAttribute('aria-expanded')).toBe('true'));
		const menu = document.body.textContent ?? '';
		expect(menu).toContain('⟦layout-language-label⟧');
		expect(menu).toContain('⟦layout-logout⟧');
		expect(menu).toContain('⟦layout-mode-label {"mode":');
		expect(menu).not.toContain('Se déconnecter');
	});
});

describe('coque (app) — pages PayPal, Wise et Stripe au menu (#1888)', () => {
	const LIENS = ['paypal', 'wise', 'stripe'].map((p) => `nav-link-reconciliation-${p}`);
	const compte = (provider: string | null) => ({ provider, archived: false, closedOn: null });

	beforeEach(() => {
		document.body.innerHTML = '';
		comptes.lire.mockReset();
	});

	it('seules paraissent les pages dont un compte existe', async () => {
		auth.state.currentUser = { role: 'Comptable', username: 'x' };
		comptes.lire.mockResolvedValue([compte(null), compte('paypal')]);
		const r = render(Layout, { props: { children } });
		expect(await r.findByTestId(LIENS[0])).toBeTruthy();
		expect(r.queryByTestId(LIENS[1])).toBeNull();
		expect(r.queryByTestId(LIENS[2])).toBeNull();
		// Le lien voisin, sans prestataire, reste.
		expect(r.getByTestId('nav-link-reconciliation')).toBeTruthy();
	});

	it('comptes illisibles : les trois entrées restent', async () => {
		const erreur = vi.spyOn(console, 'error').mockImplementation(() => {});
		auth.state.currentUser = { role: 'Comptable', username: 'x' };
		comptes.lire.mockRejectedValue(new Error('réseau'));
		const r = render(Layout, { props: { children } });
		for (const id of LIENS) expect(await r.findByTestId(id)).toBeTruthy();
		erreur.mockRestore();
	});

	it('Consultation : aucune des trois, et les comptes ne sont pas lus', async () => {
		auth.state.currentUser = { role: 'Consultation', username: 'x' };
		const r = render(Layout, { props: { children } });
		await waitFor(() => expect(r.getByTestId('nav-link-reconciliation')).toBeTruthy());
		for (const id of LIENS) expect(r.queryByTestId(id)).toBeNull();
		expect(comptes.lire).not.toHaveBeenCalled();
	});
});
