/**
 * Story 36-18a (#1050, #1159, #1172, #1174 ; D3, C-36-18-3) — les messages communs d'un
 * montant saisi. #1202 : ceux de l'écriture manuelle, de l'assistant TVA, du prix unitaire
 * d'une facture client et de l'éclatement en sont aussi, sans texte à eux.
 *
 * Une seule définition des textes (DRY), à côté du lecteur (`balance.ts`), qui n'importe
 * pas l'i18n — ses tests n'ont ainsi pas à la simuler. Les clés `common-*` sont globales
 * (`frontend/scripts/lint-i18n-ownership.js`).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/**
 * Le message d'un montant `ambiguous` (« 1.250 ») ou `unreadable` (« 12'34 »). `max`
 * est le nombre de décimales du champ : 4 pour l'écriture, les soldes de départ et les
 * factures, 2 pour le règlement et l'éclatement (au centime). À 4, un montant ambigu peut avoir
 * trois vraies décimales : le message dit comment l'écrire (« 1.2340 »).
 */
export function amountEntryMessage(problem: 'ambiguous' | 'unreadable', max: 2 | 4): string {
	if (problem === 'ambiguous' && max === 4) {
		return i18nMsg(
			'common-amount-ambiguous-four',
			"Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1'250 pour mille deux cent cinquante, ou 1.25 pour un franc vingt-cinq ; pour trois décimales, ajoutez un zéro : 1.2340.",
		);
	}
	if (problem === 'ambiguous') {
		return i18nMsg(
			'common-amount-ambiguous',
			"Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1'250 pour mille deux cent cinquante, ou 1.25 pour un franc vingt-cinq.",
		);
	}
	return i18nMsg(
		'common-amount-unreadable',
		"Montant illisible : chiffres sans espace entre eux, apostrophe des milliers (1'250), point ou virgule décimale, { $max } décimales au plus.",
		{ max },
	);
}

/**
 * #1202 — le refus du prix unitaire de la ligne `line` (1-based) d'une facture, client ou
 * fournisseur : il nomme la ligne, parce qu'il paraît loin du champ.
 */
export function unitPriceLineMessage(problem: 'ambiguous' | 'unreadable', line: number): string {
	if (problem === 'ambiguous') {
		return i18nMsg(
			'common-line-unit-price-ambiguous',
			"Ligne { $line } : prix unitaire ambigu — écrivez 1'250 pour mille deux cent cinquante francs, ou 1.25 pour un franc vingt-cinq ; pour trois décimales, ajoutez un zéro : 1.2340.",
			{ line },
		);
	}
	return i18nMsg(
		'common-line-unit-price-unreadable',
		"Ligne { $line } : prix unitaire illisible — chiffres sans espace entre eux, apostrophe des milliers (1'250), point ou virgule décimale, quatre décimales au plus.",
		{ line },
	);
}
