/**
 * Story 84-3b (AC-1, AC-3, AC-7, AC-8) — les libellés des décomptes de TVA déposés, traduits par
 * `i18nMsg` (repli français égal à la valeur fr-CH).
 *
 * **`switch` littéraux, sans clé composée** (C-3b-8) : aucun site de gabarit neuf ; une valeur
 * inconnue (bundle périmé) s'affiche brute. Patron de `freezeCauseLabel`.
 *
 * `vatReturnNoticeLabel` est **réduit au repli** ici (C-3b-13) : 84-4b et 84-5 y ajoutent leurs cas
 * et leurs codes dans `VAT_RETURN_NOTICE_CODES`, sans récrire la fonction ni la clé du repli.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatReportAmount } from '$lib/features/reports/reports.api';
import type { VatReturnNotice } from './vat-returns.types';

/**
 * Le libellé d'un statut : celui d'une période (`none`, `draft`, `filed`, `reopened`) ou d'une
 * version (`superseded`, pour l'historique de 84-4b) ; une valeur inconnue, brute.
 */
export function vatReturnStatusLabel(status: string): string {
	switch (status) {
		case 'none':
			return i18nMsg('vat-returns-status-none', 'Non déposée');
		case 'draft':
			return i18nMsg('vat-returns-status-draft', 'Brouillon');
		case 'filed':
			return i18nMsg('vat-returns-status-filed', 'Déposée');
		case 'reopened':
			return i18nMsg('vat-returns-status-reopened', 'Rouverte');
		case 'superseded':
			return i18nMsg('vat-returns-status-superseded', 'Remplacée');
		default:
			return status;
	}
}

/** Le libellé d'un genre de décompte (`initial`, `correction`, `annual`) ; inconnu, brut. */
export function vatReturnKindLabel(kind: string): string {
	switch (kind) {
		case 'initial':
			return i18nMsg('vat-returns-kind-initial', 'Décompte initial');
		case 'correction':
			return i18nMsg('vat-returns-kind-correction', 'Décompte rectificatif');
		case 'annual':
			return i18nMsg('vat-returns-kind-annual', 'Concordance annuelle');
		default:
			return kind;
	}
}

/**
 * Les codes de notice dont `vatReturnNoticeLabel` a un libellé propre. **Vide ici** (C-3b-13) :
 * 84-4b y ajoute ses cinq codes, 84-5 le sien.
 */
export const VAT_RETURN_NOTICE_CODES: readonly string[] = ['PERIOD_REOPENED'];

/**
 * Story 84-5 — les numéros de période d'un paramètre `periods` : nombres (`[2, 3]`) ou objets
 * (`[{ period: 2, … }]`) ; toute autre valeur est ignorée.
 */
export function periodNumbersOf(value: unknown): number[] {
	if (!Array.isArray(value)) return [];
	const out: number[] = [];
	for (const v of value) {
		if (typeof v === 'number') out.push(v);
		else if (v && typeof v === 'object' && typeof (v as { period?: unknown }).period === 'number')
			out.push((v as { period: number }).period);
	}
	return out;
}

/**
 * La phrase d'une notice de la réponse d'un dépôt (`[{ code, params }]`). Un code sans cas prend
 * la phrase générique `vat-returns-notice-unknown` et un `console.warn` — jamais le code brut
 * (C-3b-13). Story 84-5 (arbitrage A7) : `PERIOD_REOPENED`, à la création et au dépôt d'une
 * concordance annuelle.
 */
export function vatReturnNoticeLabel(notice: VatReturnNotice): string {
	switch (notice.code) {
		case 'PERIOD_REOPENED':
			return i18nMsg(
				'vat-returns-notice-period-reopened',
				'Périodes rouvertes ({ $periods }) : elles sont regelées au dépôt de la concordance annuelle ; leurs corrections sont déclarées par elle.',
				{ periods: periodNumbersOf(notice.params?.periods).join(', ') },
			);
		default:
			console.warn('[vatReturnNoticeLabel] notice sans libellé :', notice.code);
			return i18nMsg(
				'vat-returns-notice-unknown',
				'Kesh signale un point à vérifier sur ce dépôt ; le journal d’audit en garde le détail.',
			);
	}
}

/**
 * Le montant d'un instantané (`totals.payableRounded`, signé), au signe dit en toutes lettres :
 * « … à payer à l'AFC » (positif ou nul), « … à recevoir de l'AFC » (négatif). Aucun calcul :
 * seul le signe de la chaîne est lu.
 */
export function vatReturnPayablePhrase(payableRounded: string): string {
	const brut = payableRounded.trim();
	const negatif = brut.startsWith('-') && !/^-0+(?:\.0+)?$/.test(brut);
	const amount = formatReportAmount(brut.replace(/^-/, ''));
	return negatif
		? i18nMsg('vat-returns-amount-receivable', '{ $amount } à recevoir de l’AFC', { amount })
		: i18nMsg('vat-returns-amount-payable', '{ $amount } à payer à l’AFC', { amount });
}

/** Longueur de l'abréviation d'une empreinte. */
const SHORT_HASH_LENGTH = 12;

/**
 * L'abréviation d'une empreinte (C-3b-14) : ses douze premiers caractères suivis de « … » si elle
 * est plus longue, inchangée sinon. L'empreinte entière va en `title` et au lecteur d'écran.
 * Réemployée par 84-6b.
 */
export function shortHash(value: string): string {
	return value.length > SHORT_HASH_LENGTH ? `${value.slice(0, SHORT_HASH_LENGTH)}…` : value;
}
