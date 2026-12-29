// Story 14-3b — le sélecteur de SAISIE d'écriture ne doit proposer que les
// comptes actifs ET postables (le backend rejette désormais une ligne manuelle
// vers un compte non-postable). Pattern : mock i18n AVANT l'import du composant
// (hoisting Vitest), render via @testing-library/svelte (Svelte 5).
//
// Story 16-1b — les props opt-in `allowClear` / `markInvalid` /
// `requiredAccountType`. **Les tests d'ici sont orientés non-régression des
// consommateurs stricts** (`JournalEntryForm`, `VatAssistant`,
// `TransactionSplitModal`, `ManualMatchModal`) : le défaut de chaque prop doit
// préserver le comportement antérieur — à une exception près, voulue : depuis la
// Story 35-7 (#1000), un champ strict quitté jette son brouillon et réaffiche le
// compte retenu, au lieu de montrer un texte que la valeur contredit.
//
// Le mock i18n suit l'emplacement CANONIQUE (`shared/utils/i18n.svelte`, AC3).
// Il visait `features/onboarding/onboarding.svelte` jusqu'à la 16-1b — mock
// devenu mort après le déplacement de l'import, et invisible parce que
// `i18nMsg` retombe de toute façon sur son argument `fallback`.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { tick, type ComponentProps } from 'svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import AccountAutocomplete from './AccountAutocomplete.svelte';

function acc(
	partial: Partial<AccountResponse> & { id: number; number: string; name: string },
): AccountResponse {
	return {
		companyId: 1,
		accountType: 'Asset',
		active: true,
		role: null,
		postable: true,
		...partial,
	} as AccountResponse;
}

/**
 * Laisse les effets Svelte se propager après une interaction.
 *
 * ⚠️ Ce helper décrivait « `handleBlur` diffère de 150 ms » — **devenu faux** à la
 * refonte de la passe 2 : le `blur` est désormais **synchrone**. Le délai ne sert
 * plus qu'à laisser tourner les `$effect`, et il **masque** tout défaut de
 * timing : une opération asynchrone réintroduite dans `handleBlur` ne serait
 * plus détectée. Les tests qui éprouvent une séquence serrée (vider puis
 * enregistrer) ne doivent donc PAS l'utiliser.
 * (Commentaire périmé relevé en passe 3 de revue.)
 */
async function afterBlurDelay() {
	await new Promise((r) => setTimeout(r, 200));
}

const MARKER = /Compte invalide/;

describe('AccountAutocomplete — filtre postable (Story 14-3b)', () => {
	it('ne propose que les comptes actifs ET postables', async () => {
		const accounts = [
			acc({ id: 1, number: '1000', name: 'Caisse', active: true, postable: true }),
			acc({ id: 2, number: '2979', name: 'Résultat', active: true, postable: false }),
			acc({ id: 3, number: '9999', name: 'Archivé', active: false, postable: true }),
		];
		const { getByRole, getAllByRole, queryByText } = render(AccountAutocomplete, {
			accounts,
			value: null,
			onSelect: () => {},
		});

		// Clic → ouverture de la liste (#2300).
		await fireEvent.click(getByRole('combobox'));

		const options = getAllByRole('option');
		expect(options).toHaveLength(1);
		expect(queryByText('Caisse')).not.toBeNull(); // actif + postable → visible
		expect(queryByText('Résultat')).toBeNull(); // actif mais non-postable → masqué
		expect(queryByText('Archivé')).toBeNull(); // postable mais inactif → masqué
	});
});

describe('AccountAutocomplete — Échap (Story 85-4b, revue P1, L3)', () => {
	const accounts = [acc({ id: 1, number: '1000', name: 'Caisse' })];

	it('liste ouverte : Échap la ferme et est consommé (le panneau de page ne se ferme pas) ; liste fermée : laissé passer', async () => {
		const { getByRole, queryAllByRole } = render(AccountAutocomplete, { accounts, value: null, onSelect: () => {} });
		const champ = getByRole('combobox');
		await fireEvent.click(champ);
		expect(queryAllByRole('option')).toHaveLength(1);
		const ouvert = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
		champ.dispatchEvent(ouvert);
		await tick();
		expect(ouvert.defaultPrevented).toBe(true);
		expect(queryAllByRole('option')).toHaveLength(0);
		const ferme = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
		champ.dispatchEvent(ferme);
		expect(ferme.defaultPrevented).toBe(false);
	});

	// Revue P2, L-3 : une fenêtre bits-ui écoute `document` sans lire `defaultPrevented` ; liste
	// ouverte, Échap ne doit pas y parvenir. Liste fermée, il y parvient.
	it('liste ouverte : Échap ne remonte pas jusqu’au document ; liste fermée : il y remonte', async () => {
		const { getByRole } = render(AccountAutocomplete, { accounts, value: null, onSelect: () => {} });
		const champ = getByRole('combobox');
		const recus: string[] = [];
		const ecouteur = (e: KeyboardEvent) => recus.push(e.key);
		document.addEventListener('keydown', ecouteur);
		try {
			await fireEvent.click(champ);
			champ.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
			await tick();
			expect(recus).toEqual([]);
			champ.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
			expect(recus).toEqual(['Escape']);
		} finally {
			document.removeEventListener('keydown', ecouteur);
		}
	});
});

// Story 119-4 § 6 (#2230) — ce qui retient Échap : une liste AFFICHÉE ou un texte en cours.
describe('AccountAutocomplete — Échap sans liste affichée (#2230)', () => {
	const accounts = [acc({ id: 1, number: '1000', name: 'Caisse' })];

	/** Envoie Échap et dit s'il a été absorbé et s'il a atteint `document`. */
	async function echap(champ: HTMLElement) {
		let atteint = false;
		const ecouteur = () => (atteint = true);
		document.addEventListener('keydown', ecouteur);
		const e = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
		champ.dispatchEvent(e);
		document.removeEventListener('keydown', ecouteur);
		await tick();
		return { absorbe: e.defaultPrevented, atteint };
	}

	it('champ qui porte un compte, intact : le premier Échap passe', async () => {
		const { getByRole, queryAllByRole } = render(AccountAutocomplete, { accounts, value: 1, onSelect: () => {} });
		const champ = getByRole('combobox');
		await fireEvent.focus(champ);
		expect(queryAllByRole('option')).toHaveLength(0);
		expect(await echap(champ)).toEqual({ absorbe: false, atteint: true });
	});

	it('texte en cours sans correspondance : le premier Échap est absorbé, le second passe', async () => {
		const { getByRole, queryAllByRole } = render(AccountAutocomplete, { accounts, value: 1, onSelect: () => {} });
		const champ = getByRole('combobox');
		await fireEvent.click(champ);
		await fireEvent.input(champ, { target: { value: 'zzz' } });
		expect(queryAllByRole('option')).toHaveLength(0);
		expect(await echap(champ)).toEqual({ absorbe: true, atteint: false });
		expect(await echap(champ)).toEqual({ absorbe: false, atteint: true });
	});
});

describe('AccountAutocomplete — consommateurs stricts (Story 16-1b, AC13 ; Story 35-7)', () => {
	// Le compte 4400 est le témoin qui rend ce bloc discriminant : `Expense` ET
	// non-postable, donc invalide sur les DEUX critères. Sans lui, les tests
	// « aucun marqueur » passeraient aussi avec un marqueur inconditionnel.
	const accounts = [
		acc({ id: 1, number: '1000', name: 'Caisse' }),
		acc({ id: 44, number: '4400', name: 'Charges groupées', accountType: 'Expense', postable: false }),
	];

	it("sans `allowClear` : aucun bouton d'effacement", () => {
		const { queryByLabelText } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			onSelect: () => {},
		});
		expect(queryByLabelText(/Effacer le compte/)).toBeNull();
	});

	// Revue de code P2 de la 81-5a, M-2 : un libellé coupé par la largeur de la colonne se relit au survol.
	it('le champ porte le libellé complet du compte en `title`, et aucun `title` sans compte', () => {
		const avec = render(AccountAutocomplete, { accounts, value: 1, onSelect: () => {} });
		expect((avec.getByRole('combobox') as HTMLInputElement).title).toBe('1000 — Caisse');
		avec.unmount();
		const sans = render(AccountAutocomplete, { accounts, value: null, onSelect: () => {} });
		expect((sans.getByRole('combobox') as HTMLInputElement).hasAttribute('title')).toBe(false);
	});

	// Revue de code P3 de la 81-5a, L-3 : le `title` suit le compte choisi, non la frappe.
	it('pendant la frappe, le `title` reste le libellé du compte choisi ; sans compte, rien', async () => {
		const avec = render(AccountAutocomplete, { accounts, value: 1, onSelect: () => {} });
		const champ = avec.getByRole('combobox') as HTMLInputElement;
		await fireEvent.click(champ);
		await fireEvent.input(champ, { target: { value: '44' } });
		expect(champ.title).toBe('1000 — Caisse');
		avec.unmount();
		const sans = render(AccountAutocomplete, { accounts, value: null, onSelect: () => {} });
		const vide = sans.getByRole('combobox') as HTMLInputElement;
		await fireEvent.click(vide);
		await fireEvent.input(vide, { target: { value: '10' } });
		expect(vide.hasAttribute('title')).toBe(false);
	});

	it("sans `allowClear` : vider le champ puis le quitter ne nullifie rien (dette #271) et réaffiche le compte (Story 35-7)", async () => {
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, { accounts, value: 1, onSelect });

		const input = getByRole('combobox') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: '' } });
		await fireEvent.blur(input);
		await afterBlurDelay();

		expect(onSelect).not.toHaveBeenCalled();
		// Story 35-7 (#1000, AC1) : le champ ne contredit pas la valeur qui partira.
		expect(input.value).toBe('1000 — Caisse');
	});

	it('sans `allowClear` : un texte libre jamais choisi est jeté au `blur` (Story 35-7, AC1)', async () => {
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, { accounts, value: 1, onSelect });

		const input = getByRole('combobox') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: 'zzz' } });
		await fireEvent.blur(input);

		expect(input.value).toBe('1000 — Caisse');
		expect(onSelect).not.toHaveBeenCalled();
	});

	// Story 58-6 (#1084) : on FIXE le comportement, on ne le change pas (D2 de la 35-7). Tab ne
	// choisit rien : un numéro complet tapé, option désignée et liste ouverte, puis Tab, ne
	// sélectionne pas le compte ; le champ strict, quitté, jette le brouillon et réaffiche le compte
	// retenu. Faire choisir l'unique correspondance exacte serait une règle d'interface nouvelle.
	it('sans `allowClear` : un numéro complet tapé puis Tab ne choisit rien, le champ réaffiche le compte (Story 58-6, #1084)', async () => {
		const onSelect = vi.fn();
		const comptes = [...accounts, acc({ id: 69, number: '6900', name: 'Frais financiers', accountType: 'Expense' })];
		const { getByRole, queryAllByRole } = render(AccountAutocomplete, {
			accounts: comptes,
			value: 1,
			onSelect,
		});

		const input = getByRole('combobox') as HTMLInputElement;
		await fireEvent.click(input);
		await fireEvent.input(input, { target: { value: '6900' } });
		// Prémisse : la liste est ouverte et propose le compte, désigné par la saisie.
		const options = queryAllByRole('option');
		expect(options).toHaveLength(1);
		expect(options[0].textContent).toContain('6900');
		expect(options[0].getAttribute('aria-selected')).toBe('true');

		await fireEvent.keyDown(input, { key: 'Tab' });
		await fireEvent.blur(input);

		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('1000 — Caisse');
	});

	it('sans `allowClear`, valeur nulle : un texte libre est jeté au `blur`, le champ reste vide (Story 35-7, AC1)', async () => {
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, { accounts, value: null, onSelect });

		const input = getByRole('combobox') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: 'zzz' } });
		await fireEvent.blur(input);

		expect(input.value).toBe('');
		expect(onSelect).not.toHaveBeenCalled();
	});

	it('mode dégradé (`loadError`) : une saisie ne devient jamais un identifiant (89-8, #1938, AC1)', async () => {
		// Ancien test (35-7) : `expect(onSelect).toHaveBeenCalledWith(7)` — il encodait le
		// défaut #1938. Réécrit : plus aucun `onSelect` en mode dégradé.
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, {
			accounts: [],
			value: null,
			loadError: true,
			onSelect,
		});

		const input = getByRole('combobox') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: '7' } });
		await fireEvent.blur(input);

		expect(onSelect).not.toHaveBeenCalled();
	});

	it("sans `markInvalid` : AUCUN marqueur, même sur un compte `Expense` non-postable", () => {
		const { queryByText } = render(AccountAutocomplete, {
			accounts,
			value: 44,
			onSelect: () => {},
		});
		expect(queryByText(MARKER)).toBeNull();
	});
});

describe('AccountAutocomplete — `allowClear` (Story 16-1b, AC1 / AC1-bis)', () => {
	const accounts = [acc({ id: 1, number: '3000', name: 'Ventes', accountType: 'Revenue' })];

	it("le bouton d'effacement appelle `onSelect(null)` une seule fois", async () => {
		const onSelect = vi.fn();
		const { getByLabelText } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			allowClear: true,
			onSelect,
		});

		await fireEvent.click(getByLabelText(/Effacer le compte/));
		await afterBlurDelay();

		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(null);
	});

	it('vider le champ au clavier vaut effacement explicite, une seule fois', async () => {
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			allowClear: true,
			onSelect,
		});

		const input = getByRole('combobox');
		await fireEvent.input(input, { target: { value: '' } });
		await fireEvent.blur(input);
		await afterBlurDelay();

		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(null);
	});

	it("le bouton vide le champ même quand `value` est DÉJÀ null", async () => {
		// Sans ce cas : `onSelect(null)` ne change rien pour le parent, le `$effect`
		// ne se redéclenche pas, et le `preventDefault` du bouton a supprimé le
		// `blur` — le champ garderait un texte libre contredisant la valeur liée.
		// (Convergence Blind Hunter + Edge Case Hunter, passe 1 de revue.)
		const onSelect = vi.fn();
		const { getByRole, getByLabelText } = render(AccountAutocomplete, {
			accounts,
			value: null,
			allowClear: true,
			onSelect,
		});

		const input = getByRole('combobox') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: 'zzz introuvable' } });
		await fireEvent.click(getByLabelText(/Effacer le compte/));

		expect(input.value).toBe('');
		// Rien à notifier au parent : la valeur était déjà `null`.
		expect(onSelect).not.toHaveBeenCalled();
	});

	it("tabuler à travers un champ RENSEIGNÉ sans rien taper n'efface rien", async () => {
		// Le geste le plus banal d'un formulaire — et le plus dangereux si le
		// `blur` agit sans distinguer « l'utilisateur a édité » de « l'utilisateur
		// est passé ». Ce cas n'était couvert par AUCUN test : découvert en passe 2
		// par mutation (traiter un brouillon `null` comme une chaîne vide laissait
		// toute la suite verte).
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			allowClear: true,
			onSelect,
		});

		const input = getByRole('combobox') as HTMLInputElement;
		expect(input.value).toBe('3000 — Ventes');

		await fireEvent.focus(input);
		await fireEvent.blur(input);
		await afterBlurDelay();

		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('3000 — Ventes');
	});

	it("un `blur` SANS frappe n'efface rien, même si le compte n'est pas résoluble", async () => {
		// LE SECOND CHEMIN DE PERTE SILENCIEUSE (passe 2 de revue, Edge Case
		// Hunter). Tant que `fetchAccounts` n'a pas répondu, `accounts` est vide :
		// le libellé ne se résout pas et le champ paraît vide. L'ancienne
		// réconciliation y voyait un effacement volontaire et nullifiait la ligne
		// — sans le moindre geste destructif de l'utilisateur.
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, {
			accounts: [], // liste pas encore arrivée
			value: 42,
			allowClear: true,
			onSelect,
		});

		const input = getByRole('combobox');
		await fireEvent.focus(input);
		await fireEvent.blur(input);
		await afterBlurDelay();

		expect(onSelect).not.toHaveBeenCalled();
	});

	it("un champ vidé alors que le compte n'est PAS résoluble ne nullifie pas non plus", async () => {
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, {
			accounts: [],
			value: 42,
			allowClear: true,
			onSelect,
		});

		const input = getByRole('combobox');
		// L'utilisateur « efface » un champ qui était déjà vide à l'écran : ce
		// n'est pas une intention d'effacer un compte qu'il ne voit pas.
		await fireEvent.input(input, { target: { value: '' } });
		await fireEvent.blur(input);
		await afterBlurDelay();

		expect(onSelect).not.toHaveBeenCalled();
	});

	it("un texte libre jamais validé est restauré au `blur`, sans nullifier la valeur", async () => {
		const onSelect = vi.fn();
		const { getByRole } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			allowClear: true,
			onSelect,
		});

		const input = getByRole('combobox') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: 'zzz introuvable' } });
		await fireEvent.blur(input);
		await afterBlurDelay();

		// Le champ ne peut jamais afficher un texte qui contredit `value`.
		expect(input.value).toBe('3000 — Ventes');
		expect(onSelect).not.toHaveBeenCalled();
	});
});

// Story 58-5 (#1184) — le × (`absolute right-2`) ne se pose plus sur la fin d'un libellé long :
// quand il est affiché, le champ porte `pr-9` ; sans lui, la largeur du champ ne change pas. La
// condition d'affichage est une dérivée unique (`showClear`), partagée par le × et la classe.
// Mutations : poser `pr-9` inconditionnellement (rougit les trois cas « sans × ») ; ne jamais le
// poser (rougit « avec × »).
describe('AccountAutocomplete — place du × (Story 58-5, #1184)', () => {
	const accounts = [acc({ id: 1, number: '3000', name: 'Ventes', accountType: 'Revenue' })];

	it('avec le × : le champ porte pr-9', () => {
		const { getByRole, queryByLabelText } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			allowClear: true,
			onSelect: () => {},
		});
		expect(queryByLabelText(/Effacer le compte/)).not.toBeNull();
		expect(getByRole('combobox').classList.contains('pr-9')).toBe(true);
	});

	it('sans `allowClear` : ni ×, ni pr-9', () => {
		const { getByRole, queryByLabelText } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			onSelect: () => {},
		});
		expect(queryByLabelText(/Effacer le compte/)).toBeNull();
		expect(getByRole('combobox').classList.contains('pr-9')).toBe(false);
	});

	it('`allowClear`, valeur vide : ni ×, ni pr-9', () => {
		const { getByRole, queryByLabelText } = render(AccountAutocomplete, {
			accounts,
			value: null,
			allowClear: true,
			onSelect: () => {},
		});
		expect(queryByLabelText(/Effacer le compte/)).toBeNull();
		expect(getByRole('combobox').classList.contains('pr-9')).toBe(false);
	});

	it('`allowClear`, champ désactivé : ni ×, ni pr-9', () => {
		const { getByRole, queryByLabelText } = render(AccountAutocomplete, {
			accounts,
			value: 1,
			allowClear: true,
			disabled: true,
			onSelect: () => {},
		});
		expect(queryByLabelText(/Effacer le compte/)).toBeNull();
		expect(getByRole('combobox').classList.contains('pr-9')).toBe(false);
	});
});

describe('AccountAutocomplete — `requiredAccountType` filtre le dropdown (passe 2)', () => {
	const accounts = [
		acc({ id: 1, number: '3000', name: 'Ventes', accountType: 'Revenue' }),
		acc({ id: 2, number: '4000', name: 'Achats', accountType: 'Expense' }),
	];

	it('sans `requiredAccountType` : tous les comptes imputables sont proposés', async () => {
		const { getByRole, queryByText } = render(AccountAutocomplete, {
			accounts,
			value: null,
			onSelect: () => {},
		});
		await fireEvent.click(getByRole('combobox'));
		// Comportement des consommateurs existants : inchangé.
		expect(queryByText('Achats')).not.toBeNull();
	});

	it("avec `requiredAccountType` : un compte du mauvais type n'est PAS proposé", async () => {
		// Sinon l'interface conduit l'utilisateur dans l'état bloquant qu'elle
		// vient de créer : il sélectionne « 4000 — Achats », la ligne est
		// aussitôt marquée invalide et l'enregistrement se désactive.
		const { getByRole, queryByText } = render(AccountAutocomplete, {
			accounts,
			value: null,
			requiredAccountType: 'Revenue',
			onSelect: () => {},
		});
		await fireEvent.click(getByRole('combobox'));
		expect(queryByText('Ventes')).not.toBeNull();
		expect(queryByText('Achats')).toBeNull();
	});
});

describe('AccountAutocomplete — `markInvalid` (Story 16-1b, AC2)', () => {
	const archived = acc({
		id: 9,
		number: '3900',
		name: 'Ventes closes',
		accountType: 'Revenue',
		active: false,
	});
	const collective = acc({
		id: 8,
		number: '3800',
		name: 'Groupe produits',
		accountType: 'Revenue',
		postable: false,
	});
	const expense = acc({ id: 7, number: '4000', name: 'Achats', accountType: 'Expense' });
	const accounts = [archived, collective, expense];

	it('un compte archivé garde son libellé ET reçoit le marqueur', () => {
		const { getByRole, queryByText } = render(AccountAutocomplete, {
			accounts,
			value: 9,
			markInvalid: true,
			requiredAccountType: 'Revenue',
			onSelect: () => {},
		});

		// Le libellé est résolu sur la liste COMPLÈTE (D11) : il s'affiche.
		expect((getByRole('combobox') as HTMLInputElement).value).toBe('3900 — Ventes closes');
		expect(queryByText(MARKER)).not.toBeNull();
	});

	it("le message d'invalidité est LIÉ au champ (aria-describedby)", () => {
		// Sans le lien, un lecteur d'écran annonce « champ invalide » sans jamais
		// énoncer POURQUOI (WCAG 3.3.1). Le patch de la passe 1 était livré SANS
		// test — il était retirable sans qu'aucune assertion ne rougisse.
		const { getByRole, getByText } = render(AccountAutocomplete, {
			accounts,
			value: 9,
			markInvalid: true,
			requiredAccountType: 'Revenue',
			onSelect: () => {},
		});

		const input = getByRole('combobox');
		const describedBy = input.getAttribute('aria-describedby');
		expect(input.getAttribute('aria-invalid')).toBe('true');
		expect(describedBy).toBeTruthy();
		expect(getByText(MARKER).getAttribute('id')).toBe(describedBy);
	});

	it("sans invalidité, aucun `aria-describedby` pendant", () => {
		const { getByRole } = render(AccountAutocomplete, {
			accounts,
			value: 8,
			markInvalid: true,
			requiredAccountType: 'Revenue',
			postableExemptAccountId: 8,
			onSelect: () => {},
		});
		expect(getByRole('combobox').getAttribute('aria-describedby')).toBeNull();
	});

	it("un compte du mauvais type reçoit le marqueur", () => {
		const { queryByText } = render(AccountAutocomplete, {
			accounts,
			value: 7,
			markInvalid: true,
			requiredAccountType: 'Revenue',
			onSelect: () => {},
		});
		expect(queryByText(MARKER)).not.toBeNull();
	});

	it('un compte non-postable reçoit le marqueur…', () => {
		const { queryByText } = render(AccountAutocomplete, {
			accounts,
			value: 8,
			markInvalid: true,
			requiredAccountType: 'Revenue',
			onSelect: () => {},
		});
		expect(queryByText(MARKER)).not.toBeNull();
	});

	it("…SAUF s'il est le défaut société (exemption miroir de 16-1a D3-bis)", () => {
		const { queryByText } = render(AccountAutocomplete, {
			accounts,
			value: 8,
			markInvalid: true,
			requiredAccountType: 'Revenue',
			postableExemptAccountId: 8,
			onSelect: () => {},
		});
		// Le backend accepte ce cas : le frontend ne doit JAMAIS bloquer ce que
		// 16-1a accepte, sinon l'utilisateur est enfermé.
		expect(queryByText(MARKER)).toBeNull();
	});

	it("l'exemption ne couvre QUE `postable` : archivé reste marqué", () => {
		const { queryByText } = render(AccountAutocomplete, {
			accounts,
			value: 9,
			markInvalid: true,
			requiredAccountType: 'Revenue',
			postableExemptAccountId: 9,
			onSelect: () => {},
		});
		expect(queryByText(MARKER)).not.toBeNull();
	});
});

// ── Story 36-1 (#1095, #1165) — la touche Entrée ─────────────────────────────
//
// Deux principes (fiche, D1) : (i) tant qu'un brouillon est affiché, Entrée ne
// laisse jamais partir le formulaire englobant — elle résout le brouillon, et
// une seconde Entrée envoie ; (ii) une surbrillance ne vaut choix que si elle a
// été DÉSIGNÉE, par une saisie non blanche ou par une flèche.
//
// La soumission implicite d'un `<form>` n'existe pas dans jsdom : l'envoi se
// constate par la valeur rendue de `fireEvent.keyDown` — `false` quand
// `preventDefault` a été appelé (le navigateur n'enverrait rien), `true` sinon.
// Chaque cas porte la lettre de l'AC1 de la fiche qu'il prouve.
describe('AccountAutocomplete — Entrée (Story 36-1, #1095, #1165)', () => {
	const V3000 = acc({ id: 1, number: '3000', name: 'Ventes', accountType: 'Revenue' });
	const V3001 = acc({ id: 2, number: '3001', name: 'Prestations', accountType: 'Revenue' });
	const COMPTES = [V3000, V3001];
	const NO_MATCH = /Aucun compte ne correspond/;

	type Props = ComponentProps<typeof AccountAutocomplete>;

	/**
	 * Monte le champ et RÉINJECTE la valeur choisie, comme le fait un parent
	 * (fiche, AC1, V2-5) : sans cela, l'affichage retomberait sur la valeur de
	 * départ après un choix ou un effacement, et le test constaterait autre
	 * chose que ce que voit l'utilisateur.
	 */
	function monter(props: Partial<Omit<Props, 'onSelect'>> = {}) {
		const onSelect = vi.fn();
		let reinjecter: (p: Partial<Props>) => void = () => {};
		const r = render(AccountAutocomplete, {
			accounts: COMPTES,
			value: null,
			...props,
			onSelect: (id: number | null) => {
				onSelect(id);
				reinjecter({ value: id });
			},
		});
		reinjecter = r.rerender;
		const input = r.getByRole('combobox') as HTMLInputElement;
		return { ...r, input, onSelect };
	}

	const taper = (input: HTMLElement, v: string) => fireEvent.input(input, { target: { value: v } });
	const entree = (input: HTMLElement, init: KeyboardEventInit = {}) =>
		fireEvent.keyDown(input, { key: 'Enter', ...init });
	const touche = (input: HTMLElement, key: string) => fireEvent.keyDown(input, { key });

	/** Options portant `aria-selected="true"` — la désignation. */
	function designees(container: HTMLElement): HTMLElement[] {
		return Array.from(container.querySelectorAll('[role="option"][aria-selected="true"]'));
	}
	function statut(container: HTMLElement): HTMLElement {
		const el = container.querySelector('[role="status"]');
		if (!el) throw new Error('région role="status" absente');
		return el as HTMLElement;
	}

	it('a. texte sans correspondance, Entrée : rien ne part, le brouillon reste, le message est annoncé', async () => {
		const { input, onSelect, container, queryByText } = monter({ value: 1, allowClear: true });
		await taper(input, 'zzz');

		expect(await entree(input)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('zzz');
		const msg = queryByText(NO_MATCH);
		expect(msg).not.toBeNull();
		const region = statut(container);
		expect(region.contains(msg)).toBe(true);
		expect(region.id).not.toBe('');
		expect((input.getAttribute('aria-describedby') ?? '').split(' ')).toContain(region.id);
	});

	it('b. texte sans correspondance, Échap, Entrée : idem (liste fermée)', async () => {
		const { input, onSelect, queryByText } = monter({ value: 1, allowClear: true });
		await taper(input, 'zzz');
		await touche(input, 'Escape');

		expect(await entree(input)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('zzz');
		expect(queryByText(NO_MATCH)).not.toBeNull();
	});

	it('c. saisie qui correspond, Entrée : le premier compte désigné est choisi (non-régression)', async () => {
		const { input, onSelect } = monter();
		await taper(input, '300');

		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenLastCalledWith(1);
		expect(input.value).toBe('3000 — Ventes');

		await taper(input, '300');
		await touche(input, 'ArrowDown');
		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenLastCalledWith(2);
	});

	it('d. correspondance unique, Échap, Entrée : la liste se rouvre, rien n’est choisi ; une seconde Entrée choisit', async () => {
		const { input, onSelect, queryByRole } = monter();
		await taper(input, '3001');
		await touche(input, 'Escape');
		expect(queryByRole('listbox')).toBeNull();

		expect(await entree(input)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(queryByRole('listbox')).not.toBeNull();

		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(2);
	});

	it('e. allowClear : vidé, Échap, Entrée = effacement explicite, une fois', async () => {
		const { input, onSelect } = monter({ value: 1, allowClear: true });
		await taper(input, '');
		await touche(input, 'Escape');

		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(null);
		expect(input.value).toBe('');
	});

	it('f. strict : vidé, Échap, Entrée = brouillon jeté, compte retenu réaffiché', async () => {
		const { input, onSelect } = monter({ value: 1 });
		await taper(input, '');
		await touche(input, 'Escape');

		expect(await entree(input)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('3000 — Ventes');
	});

	it('g. non touché à valeur résolue : Entrée laisse partir le formulaire', async () => {
		const { input, onSelect } = monter({ value: 1, allowClear: true });
		await fireEvent.focus(input);

		expect(await entree(input)).toBe(true);
		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('3000 — Ventes');
	});

	describe('h. le message disparaît', () => {
		async function apresA() {
			const m = monter({ value: 1, allowClear: true });
			await taper(m.input, 'zzz');
			await entree(m.input);
			expect(m.queryByText(NO_MATCH)).not.toBeNull();
			return m;
		}
		function sansMessage(m: Awaited<ReturnType<typeof apresA>>) {
			expect(m.queryByText(NO_MATCH)).toBeNull();
			expect(statut(m.container).textContent?.trim()).toBe('');
		}

		it('à la frappe', async () => {
			const m = await apresA();
			await taper(m.input, 'zz');
			sansMessage(m);
		});

		it('au blur', async () => {
			const m = await apresA();
			await fireEvent.blur(m.input);
			sansMessage(m);
		});

		it('au bouton ×', async () => {
			const m = await apresA();
			await fireEvent.click(m.getByLabelText(/Effacer le compte/));
			expect(m.onSelect).toHaveBeenCalledWith(null);
			sansMessage(m);
		});

		// « Au choix d'un compte » : variante RETIRÉE (revue P1, E4). Tant que le
		// message s'affiche, `filtered` est vide : aucune option n'est cliquable
		// sans une frappe ou des comptes rechargés — deux déclencheurs couverts
		// ci-dessus et ci-dessous. La variante ne prouvait que « à la frappe ».

		it('retaper le texte refusé ne le fait pas reparaître sans nouvelle Entrée', async () => {
			const m = await apresA();
			await taper(m.input, 'zzzx');
			await taper(m.input, 'zzz');
			sansMessage(m);
		});

		it('quand les comptes rechargés rendent la saisie résoluble', async () => {
			const m = await apresA();
			m.rerender({
				accounts: [...COMPTES, acc({ id: 9, number: '3900', name: 'zzz Conseil', accountType: 'Revenue' })],
			});
			await tick();
			expect(m.input.value).toBe('zzz');
			sansMessage(m);
		});
	});

	it('i. mode dégradé : Entrée inchangée (l’événement suit son cours)', async () => {
		const { input } = monter({ value: null, loadError: true, accounts: [] });
		await taper(input, '7');
		expect(await entree(input)).toBe(true);
	});

	it('j. composition IME en cours : Entrée n’est pas interceptée, aucun message', async () => {
		const { input, queryByText } = monter({ value: 1, allowClear: true });
		await taper(input, 'zzz');
		expect(await entree(input, { isComposing: true })).toBe(true);
		expect(queryByText(NO_MATCH)).toBeNull();
	});

	it('j-bis. (revue P1, B3/E3 ; #1239) Entrée en keyCode 229 hors composition : rien choisi, et le brouillon ne laisse pas partir le formulaire', async () => {
		const { input, onSelect, queryByText } = monter({ value: null, allowClear: true });
		await taper(input, '300'); // désigne 3000 : sans la garde, E1 le choisirait
		expect(await entree(input, { keyCode: 229 } as KeyboardEventInit)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(queryByText(NO_MATCH)).toBeNull();
	});

	it('j-ter. (#1239) keyCode 229 sur un champ non touché : le formulaire part, comme une Entrée simple', async () => {
		const { input } = monter({ value: 1, allowClear: true });
		expect(await entree(input, { keyCode: 229 } as KeyboardEventInit)).toBe(true);
	});

	it('k. sans saisie, la première flèche bas désigne le PREMIER compte', async () => {
		const a = monter();
		await fireEvent.click(a.input);
		await touche(a.input, 'ArrowDown');
		expect(await entree(a.input)).toBe(false);
		expect(a.onSelect).toHaveBeenCalledWith(1);
		a.unmount();

		const b = monter({ value: 1, allowClear: true });
		await taper(b.input, '');
		await touche(b.input, 'ArrowDown');
		expect(await entree(b.input)).toBe(false);
		expect(b.onSelect).toHaveBeenCalledTimes(1);
		expect(b.onSelect).toHaveBeenCalledWith(1);
	});

	it('l. (#1165) ligne neuve, clic : liste sans désignation, Entrée ne choisit rien et laisse partir', async () => {
		const { input, onSelect, container, queryByRole } = monter({ value: null, allowClear: true });
		await fireEvent.click(input);
		expect(queryByRole('listbox')).not.toBeNull();
		expect(designees(container)).toHaveLength(0);

		expect(await entree(input)).toBe(true);
		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('');
	});

	it('m. comptes pas encore chargés : Entrée n’envoie rien et ne dit pas « aucun compte »', async () => {
		const { input, onSelect, queryByText } = monter({ value: null, accounts: [] });
		await taper(input, 'zzz');
		expect(await entree(input)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(queryByText(NO_MATCH)).toBeNull();
	});

	describe('m-bis. (revue P1, B2) aucun compte proposable : le brouillon est résolu, Entrée n’est pas bloquée', () => {
		it('plan comptable vide après chargement', async () => {
			const { input, onSelect, queryByText } = monter({ value: null, allowClear: true, accounts: [] });
			await taper(input, 'zzz');
			expect(await entree(input)).toBe(false);
			expect(input.value).toBe('');
			expect(queryByText(NO_MATCH)).toBeNull();
			// L'Entrée suivante laisse partir le formulaire : le champ montre ce qui part.
			expect(await entree(input)).toBe(true);
			expect(onSelect).not.toHaveBeenCalled();
		});

		it('aucun compte du type attendu (strict, valeur retenue réaffichée)', async () => {
			const ACTIF = acc({ id: 7, number: '1000', name: 'Caisse', accountType: 'Asset' });
			const { input, onSelect, queryByText } = monter({
				value: 7,
				accounts: [ACTIF],
				requiredAccountType: 'Revenue',
			});
			await taper(input, 'zzz');
			expect(await entree(input)).toBe(false);
			expect(input.value).toBe('1000 — Caisse');
			expect(queryByText(NO_MATCH)).toBeNull();
			expect(await entree(input)).toBe(true);
			expect(onSelect).not.toHaveBeenCalled();
		});
	});

	it('n. (#1165) allowClear : vidé, liste ouverte, Entrée = effacement, non le premier compte', async () => {
		const { input, onSelect } = monter({ value: 1, allowClear: true });
		await taper(input, '');
		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(null);
		expect(input.value).toBe('');
	});

	it('o. strict : vidé, liste ouverte, Entrée = compte retenu réaffiché', async () => {
		const { input, onSelect } = monter({ value: 1 });
		await taper(input, '');
		expect(await entree(input)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('3000 — Ventes');
	});

	// Revue P1, E2 : un brouillon d'ESPACES est blanc. Sans `trim()` (à l'index
	// ou à l'aiguillage d'E5), la liste ouverte désignerait le premier compte et
	// Entrée le choisirait — #1165 rouvert par une espace.
	it('n-bis. allowClear : des espaces seules, Entrée = effacement, non le premier compte', async () => {
		const { input, onSelect, container } = monter({ value: 1, allowClear: true });
		await taper(input, '  ');
		expect(designees(container)).toHaveLength(0);
		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(null);
		expect(input.value).toBe('');
	});

	it('o-bis. strict : des espaces seules, Entrée = compte retenu réaffiché', async () => {
		const { input, onSelect, container } = monter({ value: 1 });
		await taper(input, '  ');
		expect(designees(container)).toHaveLength(0);
		expect(await entree(input)).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(input.value).toBe('3000 — Ventes');
	});

	it('p. flèche haut depuis une liste fermée : ouvre la liste sur le DERNIER compte', async () => {
		const { input, onSelect, container, queryByRole } = monter({ value: 1, allowClear: true });
		await taper(input, '');
		await touche(input, 'Escape');
		await touche(input, 'ArrowUp');

		expect(queryByRole('listbox')).not.toBeNull();
		const options = Array.from(container.querySelectorAll('[role="option"]'));
		expect(designees(container)).toEqual([options[options.length - 1]]);
		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledWith(2);
	});

	it('q. liste arrivée sous un brouillon : la saisie désigne le premier compte', async () => {
		const { input, onSelect, container, rerender } = monter({ value: null, accounts: [] });
		await taper(input, '300');
		await touche(input, 'ArrowDown');
		rerender({ accounts: COMPTES });
		await tick();

		const d = designees(container);
		expect(d).toHaveLength(1);
		expect(d[0].textContent).toContain('3000');
		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledWith(1);
	});

	it('r. le bouton × annule la désignation', async () => {
		const { input, onSelect, container, queryByRole, getByLabelText } = monter({
			value: 1,
			allowClear: true,
		});
		await taper(input, '30');
		expect(designees(container)).toHaveLength(1);

		await fireEvent.click(getByLabelText(/Effacer le compte/));
		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(null);
		expect(queryByRole('listbox')).not.toBeNull();
		expect(designees(container)).toHaveLength(0);

		expect(await entree(input)).toBe(true);
		expect(onSelect).toHaveBeenCalledTimes(1);
	});

	it('s. la désignation se voit (fond primary plein), distincte du survol (border)', async () => {
		const { input, container } = monter();
		await fireEvent.click(input);
		const options = () => Array.from(container.querySelectorAll('[role="option"]'));

		for (const o of options()) {
			expect(o.classList.contains('bg-primary')).toBe(false);
			expect(o.classList.contains('text-primary-foreground')).toBe(false);
			expect(o.classList.contains('hover:bg-border')).toBe(true);
		}

		await touche(input, 'ArrowDown');
		const [premiere, ...autres] = options();
		expect(premiere.getAttribute('aria-selected')).toBe('true');
		expect(premiere.classList.contains('bg-primary')).toBe(true);
		expect(premiere.classList.contains('text-primary-foreground')).toBe(true);
		expect(premiere.classList.contains('hover:bg-border')).toBe(false);
		for (const o of autres) {
			expect(o.classList.contains('hover:bg-border')).toBe(true);
			expect(o.classList.contains('bg-primary')).toBe(false);
			expect(o.classList.contains('text-primary-foreground')).toBe(false);
		}
		for (const o of options()) expect(o.classList.contains('bg-accent')).toBe(false);
	});

	it('t. une frappe qui ne change pas la liste désigne quand même par la saisie', async () => {
		const { input, onSelect, container } = monter();
		await taper(input, '30');
		await touche(input, 'Escape');
		await taper(input, '300');

		const d = designees(container);
		expect(d).toHaveLength(1);
		expect(d[0].textContent).toContain('3000');
		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledTimes(1);
		expect(onSelect).toHaveBeenCalledWith(1);
	});

	it('u. Entrée maintenue : les répétitions n’envoient ni ne choisissent rien', async () => {
		const a = monter({ value: 1, allowClear: true });
		await taper(a.input, '');
		expect(await entree(a.input)).toBe(false);
		expect(a.onSelect).toHaveBeenCalledWith(null);
		expect(await entree(a.input, { repeat: true })).toBe(false);
		expect(a.onSelect).toHaveBeenCalledTimes(1);
		a.unmount();

		const b = monter({ value: 1, allowClear: true });
		await fireEvent.click(b.input);
		expect(await entree(b.input, { repeat: true })).toBe(false);
		expect(b.onSelect).not.toHaveBeenCalled();
	});

	it('v. les mêmes comptes dans un nouveau tableau ne défont pas la désignation', async () => {
		const { input, onSelect, container, rerender } = monter();
		await fireEvent.click(input);
		await touche(input, 'ArrowDown');
		await touche(input, 'ArrowDown');
		expect(designees(container)[0]?.textContent).toContain('3001');

		rerender({ accounts: [...COMPTES] });
		await tick();
		expect(designees(container)[0]?.textContent).toContain('3001');
		expect(await entree(input)).toBe(false);
		expect(onSelect).toHaveBeenCalledWith(2);
	});

	it('w. une valeur posée par le parent, même non résoluble, annule la désignation', async () => {
		const { input, onSelect, container, rerender } = monter();
		await fireEvent.click(input);
		await touche(input, 'ArrowDown');
		expect(designees(container)).toHaveLength(1);

		rerender({ value: 999 });
		await tick();
		expect(designees(container)).toHaveLength(0);
		expect(await entree(input)).toBe(true);
		expect(onSelect).not.toHaveBeenCalled();
	});

	it('x. la région de statut ne prend aucune place sans message', async () => {
		const { input, container } = monter({ value: 1, allowClear: true });
		expect(statut(container).children).toHaveLength(0);

		await taper(input, 'zzz');
		await entree(input);
		expect(statut(container).children).toHaveLength(1);
		expect(statut(container).children[0].tagName).toBe('P');
	});

	describe('y. (revue P1, E1) le libellé affiché, retapé, désigne son compte — pas de faux « aucun compte »', () => {
		it('libellé entier retapé : Entrée choisit ce compte, sans message', async () => {
			const { input, onSelect, container, queryByText } = monter({ value: 1, allowClear: true });
			await taper(input, '3000 — Ventes');
			expect(designees(container)[0]?.textContent).toContain('3000');
			expect(await entree(input)).toBe(false);
			expect(onSelect).toHaveBeenCalledTimes(1);
			expect(onSelect).toHaveBeenCalledWith(1);
			expect(queryByText(NO_MATCH)).toBeNull();
			expect(input.value).toBe('3000 — Ventes');
		});

		it('début de libellé contenant « — » : désigne le compte correspondant', async () => {
			const { input, onSelect, container } = monter();
			await taper(input, '3001 — Pr');
			expect(designees(container)[0]?.textContent).toContain('3001');
			expect(await entree(input)).toBe(false);
			expect(onSelect).toHaveBeenCalledWith(2);
		});

		it('champ non touché : le libellé affiché ne filtre pas la liste (seul un brouillon s’y compare)', async () => {
			const { input, queryAllByRole } = monter({ value: 1, allowClear: true });
			await fireEvent.click(input);
			expect(queryAllByRole('option')).toHaveLength(2);
		});
	});

	it('z. (revue P1, B1) le mode dégradé efface le message « aucun compte ne correspond »', async () => {
		const { input, rerender, queryByText } = monter({ value: 1, allowClear: true });
		await taper(input, 'zzz');
		await entree(input);
		expect(queryByText(NO_MATCH)).not.toBeNull();
		rerender({ loadError: true });
		await tick();
		expect(queryByText(NO_MATCH)).toBeNull();
	});

	it('x-bis. le bouton × se centre sur le seul champ, non sur le champ et son message', async () => {
		// Constaté aux captures de la story : centré (`top-1/2`) sur la racine, le ×
		// descendait sur le message affiché sous le champ. Son conteneur positionné
		// doit contenir le champ et AUCUN des messages (statut, invalidité).
		const { input, container, getByLabelText } = monter({ value: 1, allowClear: true });
		await taper(input, 'zzz');
		await entree(input);
		const cadre = getByLabelText(/Effacer le compte/).parentElement!;
		expect(cadre.classList.contains('relative')).toBe(true);
		expect(cadre.contains(input)).toBe(true);
		expect(cadre.contains(statut(container))).toBe(false);
	});
});

// ── Story 89-8 (#1938) — mode dégradé : lecture seule, message, « Réessayer » ──
describe('AccountAutocomplete — mode dégradé (Story 89-8, #1938)', () => {
	const V3000 = acc({ id: 1, number: '3000', name: 'Ventes', accountType: 'Revenue' });
	const COMPTES = [V3000];
	const MSG = /La liste des comptes n'a pas pu se charger : aucun compte ne peut être choisi et l'enregistrement est suspendu jusqu'à son chargement\./;
	const KEPT = /Le compte déjà choisi est conservé\./;
	type Props = ComponentProps<typeof AccountAutocomplete>;

	/** Monte le champ et réinjecte `value` comme un parent. */
	function monter(props: Partial<Omit<Props, 'onSelect'>> = {}) {
		const onSelect = vi.fn();
		let reinjecter: (p: Partial<Props>) => void = () => {};
		const r = render(AccountAutocomplete, {
			accounts: COMPTES,
			value: null,
			...props,
			onSelect: (id: number | null) => {
				onSelect(id);
				reinjecter({ value: id });
			},
		});
		reinjecter = r.rerender;
		const input = r.getByRole('combobox') as HTMLInputElement;
		return { ...r, input, onSelect };
	}

	for (const valeur of [null, 5]) {
		it(`AC1 : lecture seule, vide, aucun onSelect sur frappe forcée (value: ${valeur})`, async () => {
			const { input, onSelect } = monter({ value: valeur, loadError: true, accounts: [] });
			expect(input.readOnly).toBe(true);
			expect(input.value).toBe('');
			expect(input.placeholder).toBe('Liste des comptes indisponible');
			for (const v of ['abc', '7.5', '1e3', '3200', '0x10', '  12  ', '   ']) {
				await fireEvent.input(input, { target: { value: v } });
			}
			await fireEvent.blur(input);
			expect(onSelect).not.toHaveBeenCalled();
		});
	}

	it('AC2 : la valeur posée est gardée (focus, blur, ×, Échap, Entrée)', async () => {
		const { input, onSelect, queryByLabelText } = monter({
			value: 5,
			loadError: true,
			allowClear: true,
			accounts: [],
		});
		expect(queryByLabelText(/Effacer le compte/)).toBeNull();
		await fireEvent.focus(input);
		await fireEvent.keyDown(input, { key: 'Escape' });
		const suit = await fireEvent.keyDown(input, { key: 'Enter' });
		await fireEvent.blur(input);
		expect(suit).toBe(true);
		expect(onSelect).not.toHaveBeenCalled();
	});

	it('AC3 : le motif et « conservé » ; hors mode dégradé, rien', async () => {
		const sans = monter({ value: null, loadError: true });
		expect(sans.getByTestId('account-load-failed').closest('[role="status"]')!.textContent).toMatch(MSG);
		expect(sans.queryByText(KEPT)).toBeNull();
		sans.unmount();
		const avec = monter({ value: 5, loadError: true });
		const statut = avec.getByTestId('account-load-failed').closest('[role="status"]') as HTMLElement;
		expect(statut.textContent).toMatch(MSG);
		expect(statut.textContent).toMatch(KEPT);
		expect(avec.input.getAttribute('aria-describedby')).toContain(statut.id);
		expect(avec.input.getAttribute('aria-label')).toBe('Compte');
		avec.rerender({ loadError: false });
		await tick();
		expect(avec.input.readOnly).toBe(false);
		expect(avec.queryByTestId('account-load-failed')).toBeNull();
	});

	it('AC4a : « Réessayer » seulement avec onRetry, un clic = un appel', async () => {
		const sans = monter({ loadError: true });
		expect(sans.queryByRole('button', { name: 'Réessayer' })).toBeNull();
		sans.unmount();
		const onRetry = vi.fn();
		const { getByRole, queryByRole, rerender } = monter({ loadError: true, onRetry });
		await fireEvent.click(getByRole('button', { name: 'Réessayer' }));
		expect(onRetry).toHaveBeenCalledTimes(1);
		await rerender({ loadError: false });
		await tick();
		expect(queryByRole('button', { name: 'Réessayer' })).toBeNull();
	});

	it('AC4a : le focus du bouton passe au champ quand le chargement réussit', async () => {
		const { getByRole, input, rerender } = monter({ loadError: true, onRetry: () => {} });
		const bouton = getByRole('button', { name: 'Réessayer' });
		bouton.focus();
		expect(document.activeElement).toBe(bouton);
		await rerender({ loadError: false });
		await tick();
		await tick();
		expect(document.activeElement).toBe(input);
	});

	it("AC6 : aucun brouillon ne survit au changement de mode", async () => {
		const { input, rerender } = monter({ value: 1, allowClear: true });
		await fireEvent.input(input, { target: { value: 'zzz' } });
		expect(input.value).toBe('zzz');
		await rerender({ loadError: true });
		await tick();
		expect(input.value).toBe('');
		await rerender({ loadError: false });
		await tick();
		expect(input.value).toBe('3000 — Ventes');
	});

	it('AC7a : bouton natif, juste après le champ, hors de la région de statut', async () => {
		const { getByRole, getByTestId, input, container } = monter({ loadError: true, onRetry: () => {} });
		const bouton = getByRole('button', { name: 'Réessayer' }) as HTMLButtonElement;
		expect(bouton.tagName).toBe('BUTTON');
		expect(bouton.type).toBe('button');
		expect(bouton.tabIndex).toBeGreaterThanOrEqual(0);
		const statut = getByTestId('account-load-failed').closest('[role="status"]')!;
		expect(statut.contains(bouton)).toBe(false);
		// Ordre du DOM : champ, puis région de statut, puis bouton (aucun autre contrôle entre).
		const focalisables = Array.from(
			container.querySelectorAll('input, button, [tabindex]'),
		);
		expect(focalisables).toEqual([input, bouton]);
		input.focus();
		expect(document.activeElement).toBe(input);
	});
});

// ── Story 114-5 (#1168, #1238, #1186, #1170) ───────────────────────────────

describe('AccountAutocomplete — listes de choix (Story 114-5)', () => {
	const COMPTES = [
		acc({ id: 1, number: '1000', name: 'Caisse' }),
		acc({ id: 2, number: '1010', name: 'Poste' }),
		acc({ id: 3, number: '1020', name: 'Banque' }),
		acc({ id: 4, number: '1030', name: 'Banque 2' }),
	];
	type Props = ComponentProps<typeof AccountAutocomplete>;
	function monter(props: Partial<Omit<Props, 'onSelect'>> = {}) {
		const r = render(AccountAutocomplete, {
			accounts: COMPTES,
			value: null,
			...props,
			onSelect: () => {},
		});
		const input = r.getByRole('combobox') as HTMLInputElement;
		return { ...r, input };
	}
	const taper = (input: HTMLElement, v: string) => fireEvent.input(input, { target: { value: v } });
	const touche = (input: HTMLElement, key: string) => fireEvent.keyDown(input, { key });

	describe('T2 (#1168) — aria-controls et aria-activedescendant sur le champ', () => {
		it('saisie puis flèche : les deux attributs désignent la liste et l’option présentes', async () => {
			const { input, getByRole, container } = monter();
			await fireEvent.click(input);
			// Focalisé, rien de désigné : pas d'option active.
			expect(input.hasAttribute('aria-activedescendant')).toBe(false);
			await taper(input, '10');
			await touche(input, 'ArrowDown');
			const listbox = getByRole('listbox');
			expect(listbox.id).not.toBe('');
			expect(input.getAttribute('aria-controls')).toBe(listbox.id);
			const designee = container.querySelector('[role="option"][aria-selected="true"]');
			expect(designee).not.toBeNull();
			// L'id se lit sur l'option, non sur l'attribut du champ.
			expect(designee!.id).not.toBe('');
			expect(input.getAttribute('aria-activedescendant')).toBe(designee!.id);
			expect(document.getElementById(designee!.id)).toBe(designee);
			expect(listbox.contains(designee)).toBe(true);
			// #1935 : `aria-expanded` exige le rôle, et suit la liste rendue.
			expect(input.getAttribute('role')).toBe('combobox');
			expect(input.getAttribute('aria-expanded')).toBe('true');

			await touche(input, 'Escape');
			expect(container.querySelector('[role="listbox"]')).toBeNull();
			expect(input.hasAttribute('aria-controls')).toBe(false);
			expect(input.hasAttribute('aria-activedescendant')).toBe(false);
		});

		it('champ ouvert mais liste non rendue (aucun compte ne répond) : aucun aria-controls', async () => {
			// La garde est `listeVisible`, non `open` : un aria-controls vers une liste absente
			// désignerait un élément qui n'existe pas.
			const { input, container } = monter();
			await fireEvent.click(input);
			await taper(input, 'zzzz-aucun-compte');
			await touche(input, 'ArrowDown');
			expect(input.getAttribute('aria-expanded')).toBe('false');
			expect(container.querySelector('[role="listbox"]')).toBeNull();
			expect(input.hasAttribute('aria-controls')).toBe(false);
			expect(input.hasAttribute('aria-activedescendant')).toBe(false);
		});
	});

	describe('#1238 — l’option désignée défile dans la vue', () => {
		let scrollSpy: ReturnType<typeof vi.fn>;
		beforeEach(() => {
			scrollSpy = vi.fn();
			Element.prototype.scrollIntoView = scrollSpy as unknown as Element['scrollIntoView'];
		});
		afterEach(() => {
			delete (Element.prototype as Partial<Element>).scrollIntoView;
		});

		it('trois flèches vers le bas : scrollIntoView({ block: nearest }) sur l’option désignée', async () => {
			const { input, container } = monter();
			await fireEvent.click(input);
			await touche(input, 'ArrowDown');
			await touche(input, 'ArrowDown');
			await touche(input, 'ArrowDown');
			await tick();
			const designee = container.querySelector('[role="option"][aria-selected="true"]');
			expect(designee).not.toBeNull();
			expect(scrollSpy).toHaveBeenLastCalledWith({ block: 'nearest' });
			expect(scrollSpy.mock.contexts.at(-1)).toBe(designee);
		});

		it('clic sans désignation : aucun défilement (garde -1)', async () => {
			const { input } = monter({ value: 1 });
			await fireEvent.click(input);
			await tick();
			expect(scrollSpy).not.toHaveBeenCalled();
		});
	});

	describe('#1186 — « aucun compte ne correspond » disparaît sans compte proposable', () => {
		it('comptes retirés après le message : il disparaît', async () => {
			const { input, queryByTestId, rerender } = monter();
			await fireEvent.click(input);
			await taper(input, 'zzz');
			await touche(input, 'Enter');
			expect(queryByTestId('account-no-match')).not.toBeNull();
			await rerender({ accounts: [] });
			await tick();
			expect(queryByTestId('account-no-match')).toBeNull();
		});
	});

	describe('#1170 — « Chargement… » tant que la liste est vide', () => {
		it('(1) valeur posée, liste vide : « Chargement… », puis le libellé avec la liste', async () => {
			const { input, rerender } = monter({ value: 1, accounts: [] });
			expect(input.placeholder).toBe('Chargement…');
			expect(input.value).toBe('');
			await rerender({ accounts: COMPTES });
			await tick();
			expect(input.value).toBe('1000 — Caisse');
			expect(input.placeholder).toBe('Compte');
		});

		it('(2) la prop placeholder est éclipsée pendant le chargement', () => {
			const { input } = monter({ value: 1, accounts: [], placeholder: 'X' });
			expect(input.placeholder).toBe('Chargement…');
		});

		it('(3) sans valeur, liste vide : le placeholder par défaut', () => {
			const { input } = monter({ value: null, accounts: [] });
			expect(input.placeholder).toBe('Compte');
		});

		it('(4) en erreur de chargement : « Liste des comptes indisponible »', () => {
			const { input } = monter({ value: 1, accounts: [], loadError: true });
			expect(input.placeholder).toBe('Liste des comptes indisponible');
		});
	});
});

// #2247 — les clés de `FormField`, étalées sur le champ, et le nom donné par le `<label for>`.
describe('AccountAutocomplete — sous FormField (#2247)', () => {
	const COMPTES = [acc({ id: 1, number: '1000', name: 'Caisse', active: true, postable: true })];
	const commun = { accounts: COMPTES, onSelect: () => {} };

	it('erreur, aide et caractère obligatoire sont reliés au champ', () => {
		const { getByRole } = render(AccountAutocomplete, {
			...commun,
			value: null,
			id: 'c',
			'aria-describedby': 'c-help c-error',
			'aria-invalid': 'true',
			'aria-required': 'true',
		});
		const input = getByRole('combobox');
		expect(input.getAttribute('aria-describedby')).toBe('c-help c-error');
		expect(input.getAttribute('aria-invalid')).toBe('true');
		expect(input.getAttribute('aria-required')).toBe('true');
	});

	it('se composent avec `describedBy` et le marqueur de compte inutilisable', () => {
		const { getByRole, getByText } = render(AccountAutocomplete, {
			...commun,
			accounts: [acc({ id: 1, number: '1000', name: 'Caisse', active: false, postable: true })],
			value: 1,
			markInvalid: true,
			describedBy: 'aide',
			'aria-describedby': 'c-error',
		});
		const input = getByRole('combobox');
		expect(input.getAttribute('aria-describedby')).toBe(`aide c-error ${getByText(MARKER).id}`);
		expect(input.getAttribute('aria-invalid')).toBe('true');
	});

	it('sans ces clés : aucun attribut', () => {
		const { getByRole } = render(AccountAutocomplete, { ...commun, value: null });
		for (const a of ['aria-describedby', 'aria-invalid', 'aria-required']) {
			expect(getByRole('combobox').hasAttribute(a)).toBe(false);
		}
	});

	it('avec un `id`, le libellé de l’écran nomme le champ ; sans `id`, « Compte »', () => {
		const label = document.createElement('label');
		label.htmlFor = 'form-compte';
		label.textContent = 'Compte de produit';
		document.body.append(label);
		try {
			const a = render(AccountAutocomplete, { ...commun, value: null, id: 'form-compte' });
			expect(a.getByRole('combobox', { name: 'Compte de produit' })).toBeTruthy();
			a.unmount();
			const b = render(AccountAutocomplete, { ...commun, value: null });
			expect(b.getByRole('combobox', { name: 'Compte' })).toBeTruthy();
		} finally {
			label.remove();
		}
	});
});

// Relecture P1 du lot 4C (M1, L1).
describe('AccountAutocomplete — flèche et Entrée avant l’arrivée des comptes', () => {
	const COMPTES = [
		acc({ id: 1, number: '1000', name: 'Caisse', active: true, postable: true }),
		acc({ id: 2, number: '1020', name: 'Banque', active: true, postable: true }),
	];
	async function monter(accounts: AccountResponse[]) {
		const onSelect = vi.fn();
		const r = render(AccountAutocomplete, { accounts, value: null, onSelect });
		const input = r.getByRole('combobox');
		await fireEvent.click(input);
		return { ...r, input, onSelect };
	}

	it('une Entrée ferme sans envoyer, la suivante envoie : personne n’est bloqué', async () => {
		const { input, onSelect } = await monter([]);
		await fireEvent.keyDown(input, { key: 'ArrowDown' });
		expect(await fireEvent.keyDown(input, { key: 'Enter' })).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		expect(await fireEvent.keyDown(input, { key: 'Enter' })).toBe(true);
	});

	it('les flèches frappées avant la liste comptent à son arrivée', async () => {
		const { input, container, rerender, onSelect } = await monter([]);
		await fireEvent.keyDown(input, { key: 'ArrowDown' });
		await fireEvent.keyDown(input, { key: 'ArrowDown' });
		await rerender({ accounts: COMPTES });
		await tick();
		expect(container.querySelector('[aria-selected="true"]')?.textContent).toContain('1020');
		expect(await fireEvent.keyDown(input, { key: 'Enter' })).toBe(false);
		expect(onSelect).toHaveBeenCalledWith(2);
	});

	it('(L1) keyCode 229 sur un compte désigné à la flèche : le formulaire ne part pas', async () => {
		const { input, onSelect } = await monter(COMPTES);
		await fireEvent.keyDown(input, { key: 'ArrowDown' });
		expect(await fireEvent.keyDown(input, { key: 'Enter', keyCode: 229 })).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
	});
});

// ── #998, #1081, #1185, #2300 ──────────────────────────────────────────────

/** `n` comptes imputables, de 1000 en 1000 + n − 1 ; l'identifiant est le numéro. */
const plan = (n: number) =>
	Array.from({ length: n }, (_, i) => acc({ id: 1000 + i, number: String(1000 + i), name: `Compte ${i}` }));

function monterPlan(props: Partial<ComponentProps<typeof AccountAutocomplete>> = {}) {
	const onSelect = vi.fn();
	const r = render(AccountAutocomplete, { accounts: plan(400), value: null, onSelect, ...props });
	const input = r.getByRole('combobox') as HTMLInputElement;
	const designee = () => r.container.querySelector('[aria-selected="true"]')?.textContent ?? null;
	return { ...r, input, onSelect, designee };
}

describe('AccountAutocomplete — la liste ne s’ouvre pas au seul focus (#2300)', () => {
	it('focus seul : liste fermée, avec ou sans compte ; Entrée laisse partir', async () => {
		for (const value of [null, 1005]) {
			const { input, queryByRole, onSelect, unmount } = monterPlan({ value });
			await fireEvent.focus(input);
			expect(queryByRole('listbox')).toBeNull();
			expect(input.getAttribute('aria-expanded')).toBe('false');
			expect(input.hasAttribute('aria-controls')).toBe(false);
			expect(await fireEvent.keyDown(input, { key: 'Enter' })).toBe(true);
			expect(onSelect).not.toHaveBeenCalled();
			unmount();
		}
	});

	it('au clic, à la flèche et à la frappe, elle s’ouvre', async () => {
		const a = monterPlan();
		await fireEvent.click(a.input);
		expect(a.input.getAttribute('aria-expanded')).toBe('true');
		expect(a.designee()).toBeNull();
		a.unmount();

		const b = monterPlan();
		await fireEvent.focus(b.input);
		await fireEvent.keyDown(b.input, { key: 'ArrowDown' });
		expect(b.designee()).toContain('1000');
		b.unmount();

		const c = monterPlan();
		await fireEvent.focus(c.input);
		await fireEvent.input(c.input, { target: { value: '1012' } });
		expect(c.designee()).toContain('1012');
	});

	it('un clic dans le champ ouvert garde l’option désignée ; fermé par Échap, il rouvre', async () => {
		const { input, designee, queryByRole } = monterPlan();
		await fireEvent.keyDown(input, { key: 'ArrowDown' });
		await fireEvent.click(input);
		expect(designee()).toContain('1000');
		await fireEvent.keyDown(input, { key: 'Escape' });
		expect(queryByRole('listbox')).toBeNull();
		await fireEvent.click(input);
		expect(queryByRole('listbox')).not.toBeNull();
		expect(designee()).toBeNull();
	});

	it('mode dégradé : un clic n’arme pas une liste qui surgirait au retour des comptes', async () => {
		const { input, rerender, queryByRole } = monterPlan({ loadError: true, accounts: [] });
		await fireEvent.click(input);
		await rerender({ loadError: false, accounts: plan(3) });
		await tick();
		expect(queryByRole('listbox')).toBeNull();
	});
});

describe('AccountAutocomplete — la liste entière, défilante (#998, #1081)', () => {
	it('400 comptes : tous dans la liste, aucun avis de liste coupée ; de même sur « compte »', async () => {
		const { input, getAllByRole, queryByTestId } = monterPlan();
		await fireEvent.click(input);
		expect(getAllByRole('option')).toHaveLength(400);
		expect(getAllByRole('option').some((o) => o.hasAttribute('aria-current'))).toBe(false);
		expect(queryByTestId('truncated-list-notice')).toBeNull();
		expect(input.hasAttribute('aria-describedby')).toBe(false);
		await fireEvent.input(input, { target: { value: 'compte' } });
		expect(getAllByRole('option')).toHaveLength(400);
	});

	it('champ qui porte un compte : la liste s’ouvre sur lui, et la flèche en part', async () => {
		const offset = vi
			.spyOn(HTMLElement.prototype, 'offsetTop', 'get')
			.mockImplementation(function (this: HTMLElement) {
				return this.textContent?.includes('1250') ? 9000 : 0;
			});
		try {
			const { input, getByRole, getAllByRole, designee, onSelect } = monterPlan({ value: 1250 });
			await fireEvent.click(input);
			await tick();
			expect(getAllByRole('option')).toHaveLength(400);
			expect(getByRole('listbox').scrollTop).toBe(9000);
			expect(designee(), 'ouvrir n’est pas désigner').toBeNull();
			const marques = getAllByRole('option').filter((o) => o.getAttribute('aria-current') === 'true');
			expect(marques).toHaveLength(1);
			expect(marques[0].textContent).toContain('1250');
			expect(marques[0].classList.contains('font-semibold')).toBe(true);
			expect(marques[0].querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
			await fireEvent.keyDown(input, { key: 'ArrowDown' });
			expect(designee()).toContain('1250');
			await fireEvent.keyDown(input, { key: 'ArrowDown' });
			expect(designee()).toContain('1251');
			await fireEvent.keyDown(input, { key: 'Enter' });
			expect(onSelect).toHaveBeenCalledWith(1251);
		} finally {
			offset.mockRestore();
		}
	});

	it('un appui sur la barre de défilement (la liste même) garde le focus, donc le texte tapé (#1081)', async () => {
		const { input, getByRole } = monterPlan();
		await fireEvent.input(input, { target: { value: '10' } });
		expect(await fireEvent.mouseDown(getByRole('listbox'))).toBe(false);
	});
});

describe('AccountAutocomplete — les tirets se valent (#1185)', () => {
	const comptes = [
		acc({ id: 1, number: '3200', name: 'Honoraires' }),
		acc({ id: 2, number: '4400', name: 'Sous-traitance' }),
		acc({ id: 3, number: '1020', name: 'Banque — épargne' }),
	];
	it.each([
		['3200 - Honoraires', 1],
		['3200-hon', 1],
		['3200 – Honoraires', 1],
		['3200 — Honoraires', 1],
		['3200 -', 1],
		['4400 - sous-traitance', 2],
		['sous-tr', 2],
		['1020 - Banque - épargne', 3],
		['banque - ép', 3],
	])('« %s » désigne son compte', async (texte, id) => {
		const { input, getAllByRole, onSelect } = monterPlan({ accounts: comptes });
		await fireEvent.input(input, { target: { value: texte } });
		expect(getAllByRole('option')).toHaveLength(1);
		await fireEvent.keyDown(input, { key: 'Enter' });
		expect(onSelect).toHaveBeenCalledWith(id);
	});

	it('un texte sans rapport ne correspond toujours à rien', async () => {
		const { input, queryAllByRole } = monterPlan({ accounts: comptes });
		await fireEvent.input(input, { target: { value: '3200 - Loyers' } });
		expect(queryAllByRole('option')).toHaveLength(0);
	});
});
