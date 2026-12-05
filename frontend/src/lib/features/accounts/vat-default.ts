/**
 * Story 81-5b (AC-1) — le champ « Code TVA par défaut » de l'écran des comptes : options,
 * affichage et envoi, en fonctions pures (patron de `mirror.ts`).
 *
 * Le défaut **propose** un code à la saisie, il ne s'impose pas (conception § 1.2) ; le
 * serveur reste juge (81-4a : code inconnu ou inactif, compte de TVA).
 */

import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import {
	showVatCodeField,
	type VatRegistrationState,
} from '$lib/features/vat-codes/vat-code-visibility';
import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
import type { AccountResponse } from './accounts.types';

/** Une lecture à trois états : en vol, chargée, en échec. */
export type Lecture<T> = { etat: 'pending' } | { etat: 'loaded'; value: T } | { etat: 'failed' };

/**
 * Les options du `<select>` : les codes actifs, plus le code `current` (le défaut du compte
 * ouvert) s'il est inactif — le serveur l'admet tant qu'il est déjà le défaut du compte.
 * Calculées depuis le compte ouvert, **non depuis la valeur choisie** : sans quoi l'option
 * inactive disparaîtrait au premier autre choix, sans retour possible.
 */
export function vatDefaultOptions(codes: readonly VatCodeResponse[], current: number | null): VatCodeResponse[] {
	return codes.filter((c) => c.active || c.id === current);
}

/**
 * L'inscription, tirée de `GET /vat-settings` : une inscription de toute période suffit (le
 * défaut d'un compte n'est pas daté, C-5-25).
 */
export function registrationOf(settings: Lecture<Pick<VatSettingsResponse, 'registrations'>>): VatRegistrationState {
	switch (settings.etat) {
		case 'pending':
			return 'pending';
		case 'failed':
			return 'unknown';
		case 'loaded':
			return settings.value.registrations.length > 0 ? 'registered' : 'not_registered';
	}
}

/**
 * Le champ s'affiche si la liste des codes s'est chargée **et** que le prédicat partagé
 * (`showVatCodeField`, C-5-27) le veut. Liste en vol ou en échec : jamais (le sélecteur
 * n'aurait pas l'option du code posé, et un `null` pourrait partir, C-5-8).
 */
export function vatDefaultShown(
	codes: Lecture<readonly VatCodeResponse[]>,
	settings: Lecture<Pick<VatSettingsResponse, 'registrations'>>,
	current: number | null,
): boolean {
	if (codes.etat !== 'loaded') return false;
	return showVatCodeField({
		carriesCode: current !== null,
		hasActiveCode: codes.value.some((c) => c.active),
		registration: registrationOf(settings),
	});
}

/**
 * Le champ `defaultVatCodeId` d'une création : absent pour « Aucun » (`''`) ou champ masqué,
 * l'identifiant sinon.
 */
export function vatDefaultFieldForCreate(selected: string, shown: boolean): { defaultVatCodeId?: number } {
	return !shown || selected === '' ? {} : { defaultVatCodeId: Number(selected) };
}

/**
 * Le champ `defaultVatCodeId` d'un `PUT` : **absent** si le champ est masqué ou si la valeur
 * n'a pas changé (absent = inchangé côté serveur), `null` pour « Aucun », l'identifiant
 * sinon. Champ masqué : jamais la clé, quelle que soit la valeur — un échec de chargement
 * ne retire jamais un défaut (C-5-8, C-5-31).
 */
export function vatDefaultFieldForUpdate(
	account: Pick<AccountResponse, 'defaultVatCodeId'>,
	selected: string,
	shown: boolean,
): { defaultVatCodeId?: number | null } {
	if (!shown) return {};
	const defaultVatCodeId = selected === '' ? null : Number(selected);
	return defaultVatCodeId === (account.defaultVatCodeId ?? null) ? {} : { defaultVatCodeId };
}
