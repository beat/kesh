/**
 * Les prestataires dont le menu montre la page (Svelte 5 runes) — #1888, charte NA5 : « PayPal,
 * Wise, Stripe seulement si un tel compte existe ».
 *
 * Une entrée paraît quand un compte bancaire **ni archivé ni clos** porte ce prestataire : ce sont
 * les comptes que sa page propose. Le layout `(app)` lit les comptes au montage (`load`), la page
 * *Comptes bancaires* rend sa liste après chaque relecture (`set`), le démontage vide (`clear`).
 *
 * Pendant la première lecture, aucune entrée ; si elle **échoue**, les trois paraissent : un menu
 * ne cache pas une page qui a peut-être des comptes. Une lecture tardive ne l'emporte jamais sur
 * un `set()` ou un `clear()` survenu pendant son vol (numéro de séquence).
 */
import { listBankAccounts, type BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

type MenuProvider = NonNullable<BankAccountSummary['provider']>;

let _providers = $state<ReadonlySet<MenuProvider> | 'pending' | 'unknown'>('pending');
// Un `let` ordinaire, pas un `$state` : un `$effect` qui appelle `load()` en dépendrait.
let seq = 0;

function providersOf(accounts: readonly BankAccountSummary[]): ReadonlySet<MenuProvider> {
	return new Set(
		accounts.flatMap((a) => (a.provider !== null && !a.archived && a.closedOn === null ? [a.provider] : [])),
	);
}

export const providerMenu = {
	/** L'entrée de menu de ce prestataire est-elle montrée ? */
	shows(provider: MenuProvider): boolean {
		if (_providers === 'pending') return false;
		return _providers === 'unknown' || _providers.has(provider);
	},

	/** Lit les comptes bancaires. Ne propage jamais d'erreur. */
	async load(): Promise<void> {
		const mine = ++seq;
		try {
			const accounts = await listBankAccounts();
			if (mine === seq) _providers = providersOf(accounts);
		} catch (err) {
			if (mine !== seq) return;
			_providers = 'unknown';
			console.error('provider menu: lecture des comptes bancaires impossible', err);
		}
	},

	/** Pose la liste que l'écran vient de lire. Une lecture en vol devient sans effet. */
	set(accounts: readonly BankAccountSummary[]): void {
		seq++;
		_providers = providersOf(accounts);
	},

	/** Oublie tout (démontage du layout). Une lecture en vol devient sans effet. */
	clear(): void {
		seq++;
		_providers = 'pending';
	},
};
