/**
 * Epic de solde, lot 1C (#1535, #1540, #1543, #1544) — l'état des champs de prestataire du
 * formulaire des comptes bancaires, **un seul modèle** hors du composant.
 *
 * Le formulaire ne garde que deux choses : ce que le compte modifié **porte** (valeur enregistrée)
 * et ce que l'utilisateur a **choisi**. Le compte de frais et le compte de versement affichés et
 * envoyés en sont **déduits** : un changement du compte du plan peut écarter une valeur, jamais
 * l'effacer ; revenir au compte du plan d'origine la rend. Le libellé est tenu **par prestataire** :
 * cocher une autre case ne le fait pas passer d'un champ à l'autre.
 */
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountSummary } from './bank-accounts.api';
import { payoutAccountCandidates, type ConfigurableProvider } from './provider';

/** Les libellés de compte saisis, un par prestataire. */
export type ProviderLabels = Record<ConfigurableProvider, string>;

/** Aucun libellé saisi. */
export function emptyProviderLabels(): ProviderLabels {
	return { paypal: '', wise: '', stripe: '' };
}

/** Un choix de l'utilisateur (`{ id: null }` : « Non configuré ») ; `null` : champ non touché. */
export type PickedId = { id: number | null } | null;

/**
 * La valeur d'un champ qui dépend du compte du plan : le choix de l'utilisateur, à défaut la
 * valeur enregistrée. Si elle n'est pas admise (`admitted`) : la valeur enregistrée quand le
 * compte du plan est celui du compte enregistré (`atStoredLedger`), sinon rien.
 */
export function effectiveId(
	picked: PickedId,
	stored: number | null,
	atStoredLedger: boolean,
	admitted: (id: number) => boolean,
): number | null {
	const wanted = picked === null ? stored : picked.id;
	if (wanted === null || admitted(wanted)) return wanted;
	return atStoredLedger ? stored : null;
}

/** Ce qui détermine le compte de versement d'un compte Stripe. */
export interface PayoutSituation {
	picked: PickedId;
	/** La destination enregistrée du compte modifié ; `null` à la création. */
	stored: number | null;
	/** Le compte du plan est celui du compte enregistré : le serveur ne rejuge pas la destination gardée. */
	atStoredLedger: boolean;
	/** Tous les comptes bancaires lus, archivés et clos compris si leur lecture a réussi. */
	bankAccounts: readonly BankAccountSummary[];
	accounts: readonly AccountResponse[];
	/** La devise du compte du plan choisi (`null` = CHF). */
	ledgerCurrency: string | null;
	selfId: number | null;
}

/**
 * La destination enregistrée quand elle n'est pas parmi les comptes admis, à nommer dans la liste :
 * `missing` (dans aucun compte lu) ou `refused` (lue, mais plus admise : devenue compte Stripe ou
 * PayPal, compte du plan d'une autre devise).
 */
export type CurrentPayout =
	| { kind: 'missing'; id: number }
	| { kind: 'refused'; id: number; account: BankAccountSummary };

/** Le compte de versement affiché et envoyé, et ce qu'offre sa liste. */
export interface PayoutChoice {
	value: number | null;
	candidates: BankAccountSummary[];
	current: CurrentPayout | null;
}

/**
 * Le compte de versement et sa liste. Une destination absente des comptes lus n'est jamais
 * écartée (on ne retire pas ce qu'on ne voit pas) ; une destination archivée ou close n'est
 * gardée qu'au compte du plan enregistré, comme le juge le serveur (`payout_is_unchanged`). La
 * destination enregistrée reste offerte après qu'on en a choisi une autre.
 */
export function payoutChoice(s: PayoutSituation): PayoutChoice {
	const candidates = payoutAccountCandidates(
		s.bankAccounts,
		s.accounts,
		s.ledgerCurrency,
		s.selfId,
		s.atStoredLedger ? s.stored : null,
	);
	const known = (id: number) => s.bankAccounts.find((b) => b.id === id);
	const isCandidate = (id: number) => candidates.some((b) => b.id === id);
	const value = effectiveId(
		s.picked,
		s.stored,
		s.atStoredLedger,
		// Comptes du plan pas encore lus : les devises sont inconnues, rien ne s'écarte.
		(id) => s.accounts.length === 0 || known(id) === undefined || isCandidate(id),
	);
	let current: CurrentPayout | null = null;
	// À défaut de destination enregistrée hors liste, la valeur choisie que les comptes relus n'ont plus.
	const id = s.stored !== null && !isCandidate(s.stored) ? s.stored : value;
	if (id !== null && !isCandidate(id)) {
		const account = known(id);
		if (account === undefined) current = { kind: 'missing', id };
		else if (s.atStoredLedger || id === value) current = { kind: 'refused', id, account };
	}
	return { value, candidates, current };
}
