/**
 * Story 88-2 (AC-7) — ce que la fiche d'une écriture dit de ses **gels** :
 * la cause la plus stricte du geste « montants » (une phrase traduite, compte
 * et date en forme suisse), ce qui reste permis, et les autres gels en une
 * ligne (« Aussi : … »).
 *
 * ⚠️ Le serveur rend des **causes** structurées (`editPermission`), jamais une
 * phrase : la traduction se fait ici. `switch` exhaustif, comme
 * `blocker-messages.ts` : une cause neuve fait rougir le type-check.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/features/reports/reports.api';
import type { EditPermission, FreezeCause, ModificationBlocker } from './journal-entries.types';

/** La phrase d'une cause de gel ; une cause inconnue (bundle périmé) : `''`. */
export function freezeCauseLabel(cause: FreezeCause): string {
	const d = cause.details ?? {};
	const account = d.accountNumber ?? cause.label ?? '';
	const date = formatSwissDate(d.through ?? '');
	const name = d.fiscalYearName ?? cause.label ?? '';
	switch (cause.code) {
		case 'FISCAL_YEAR_CLOSED':
			return i18nMsg('journal-entries-freeze-fiscal-year-closed', 'L’exercice { $name } est clôturé.', {
				name
			});
		case 'LATER_FISCAL_YEAR_CLOSED':
			return i18nMsg(
				'journal-entries-freeze-later-fiscal-year-closed',
				'L’exercice postérieur { $name } est clôturé, et son bilan reprend cette écriture.',
				{ name }
			);
		case 'VAT_RETURN_FILED':
			return i18nMsg(
				'journal-entries-freeze-vat-return-filed',
				'Un décompte de TVA déposé couvre cette écriture.'
			);
		case 'ACCOUNT_FROZEN_FULL':
			return i18nMsg(
				'journal-entries-freeze-account-full',
				'Le compte { $account } est gelé complètement jusqu’au { $date }.',
				{ account, date }
			);
		case 'PERIOD_LOCKED':
			return i18nMsg(
				'journal-entries-freeze-period-locked',
				'La période est verrouillée jusqu’au { $date }.',
				{ date }
			);
		case 'ACCOUNT_FROZEN_AMOUNTS':
			return i18nMsg(
				'journal-entries-freeze-account-amounts',
				'Les montants du compte { $account } sont gelés jusqu’au { $date }.',
				{ account, date }
			);
		default: {
			const _exhaustif: never = cause.code;
			void _exhaustif;
			return '';
		}
	}
}

/** Ce que la fiche dit quand le geste « montants » est refusé. */
export interface EditPermissionNotice {
	/** La cause la plus stricte. */
	cause: string;
	/** Ce qui reste permis. */
	remaining: string;
	/** Les autres gels, en une ligne ; `null` s'il n'y en a pas. */
	others: string | null;
}

/**
 * La phrase de la fiche, ou `null` si le geste « montants » est permis (aucun
 * gel ne pèse sur l'écriture, ou `editPermission` absent d'un serveur plus
 * ancien).
 *
 * Ce qui reste permis : sous gel des montants (la cause la plus stricte), le
 * journal, le libellé et les comptes analytiques ; sous gel complet, gel
 * d'exercice ou verrou de période, l'écriture est en lecture seule (le `PUT`
 * refuse tout ; la contre-passation, elle, reste offerte selon `reversable`).
 */
export function editPermissionNotice(
	permission: EditPermission | undefined
): EditPermissionNotice | null {
	const cause = permission?.amounts.cause;
	if (!permission || permission.amounts.verdict === 'allowed' || !cause) return null;
	const remaining =
		cause.code === 'ACCOUNT_FROZEN_AMOUNTS'
			? i18nMsg(
					'journal-entries-freeze-remaining-attributes',
					'Seuls le journal, le libellé et les comptes analytiques restent modifiables : on n’y supprime ni ne déplace rien.'
				)
			: i18nMsg('journal-entries-freeze-remaining-read-only', 'L’écriture est en lecture seule.');
	const autres = permission.freezes
		.filter((g) => !(g.code === cause.code && g.label === cause.label))
		.map(freezeCauseLabel)
		.filter((t) => t !== '');
	return {
		cause: freezeCauseLabel(cause),
		remaining,
		others:
			autres.length === 0
				? null
				: `${i18nMsg('journal-entries-freeze-others', 'Aussi :')} ${autres.join(' ')}`
	};
}

/**
 * Le motif de `modificationBlockedBy` répète-t-il la cause de la phrase de
 * `editPermission` ? Oui quand les deux codes sont égaux (exercice clos,
 * exercice postérieur clos, verrou de période, gel complet) : seule la phrase
 * de `editPermission` s'affiche, elle dit en plus ce qui reste permis. Sinon
 * (une pièce et un gel des montants, p. ex.), les deux s'affichent.
 */
export function modificationReasonRepeatsNotice(
	blocker: ModificationBlocker | null,
	permission: EditPermission | undefined
): boolean {
	if (!blocker || !permission || permission.amounts.verdict === 'allowed') return false;
	return permission.amounts.cause?.code === blocker;
}
