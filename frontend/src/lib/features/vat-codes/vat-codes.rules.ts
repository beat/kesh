/**
 * Règles proposées par l'écran *Codes TVA* (Story tva1-1b, #394, AC-1) — **miroir exact**
 * du tableau de l'AC-4 de tva1-1a (`valider_code`, `VatCodeKind::form_boxes()`,
 * `crates/kesh-core/src/accounting/vat_codes.rs`), 200 compris.
 *
 * ⚠️ **Forme imposée : la garde G31 de `crates/kesh-api/tests/textes_coherents.rs` lit ce
 * fichier** et l'égale aux règles du serveur, dans les deux sens. `VAT_CODE_RULES` : la
 * déclaration en début de ligne, **une entrée par ligne** de la forme
 * `{ kind: '<genre>', formBox: <chiffre ou null>, category: '<required|forbidden>' },`,
 * fermée par `];`, sans commentaire dans le bloc. `CHIFFRES_NON_PROPOSES` et
 * `GENRES_A_PART_DEDUCTIBLE` : une liste **sur une ligne**. Toute autre forme fait échouer
 * la garde.
 *
 * Le serveur reste l'autorité : un refus montre son message.
 */

import type { VatCodeKind } from './vat-codes.types';

/** La catégorie de taux est exigée, ou interdite. */
export type CategoryRule = 'required' | 'forbidden';

/**
 * Une ligne du tableau : genre, chiffre (`null` : chiffre déduit du taux à la date — vente
 * imposable et, depuis la Story 81-1c, acquisition), catégorie.
 */
export type VatCodeRule = {
	kind: VatCodeKind;
	formBox: number | null;
	category: CategoryRule;
};

/**
 * Le tableau de l'AC-4 de tva1-1a, une entrée par couple genre-chiffre admis. Story 81-1c
 * (AC-10, AC-13) : 235 pour les ventes (catégorie exigée), l'acquisition sans chiffre fixe,
 * le 415 à catégorie exigée.
 */
export const VAT_CODE_RULES: readonly VatCodeRule[] = [
	{ kind: 'sale', formBox: null, category: 'required' },
	{ kind: 'sale', formBox: 200, category: 'forbidden' },
	{ kind: 'sale', formBox: 205, category: 'required' },
	{ kind: 'sale', formBox: 220, category: 'forbidden' },
	{ kind: 'sale', formBox: 221, category: 'forbidden' },
	{ kind: 'sale', formBox: 225, category: 'forbidden' },
	{ kind: 'sale', formBox: 230, category: 'forbidden' },
	{ kind: 'sale', formBox: 235, category: 'required' },
	{ kind: 'sale', formBox: 280, category: 'forbidden' },
	{ kind: 'purchase', formBox: 400, category: 'required' },
	{ kind: 'purchase', formBox: 405, category: 'required' },
	{ kind: 'acquisition', formBox: null, category: 'required' },
	{ kind: 'outside', formBox: 900, category: 'forbidden' },
	{ kind: 'outside', formBox: 910, category: 'forbidden' },
	{ kind: 'correction', formBox: 410, category: 'forbidden' },
	{ kind: 'correction', formBox: 415, category: 'required' },
	{ kind: 'correction', formBox: 420, category: 'forbidden' },
];

/**
 * Chiffres admis par le serveur que l'écran ne propose pas (choix C-1b-1) : 200 est le total
 * des contre-prestations, calculé par le décompte, qu'aucune ligne ne porte. Un code qui le
 * porte (posé par l'API) le montre toujours.
 */
export const CHIFFRES_NON_PROPOSES: readonly number[] = [200];

/** Les genres qui portent une part déductible autre que 100 (`valider_code`). */
export const GENRES_A_PART_DEDUCTIBLE: readonly VatCodeKind[] = ['purchase', 'acquisition'];

/** La règle d'un couple genre-chiffre, ou `undefined` s'il n'est pas admis. */
export function ruleOf(kind: VatCodeKind, formBox: number | null): VatCodeRule | undefined {
	return VAT_CODE_RULES.find((r) => r.kind === kind && r.formBox === formBox);
}

/** Le couple genre-chiffre est-il admis ? */
export function isFormBoxAllowed(kind: VatCodeKind, formBox: number | null): boolean {
	return ruleOf(kind, formBox) !== undefined;
}

/** Catégorie exigée ou interdite pour ce couple ; `null` s'il n'est pas admis. */
export function categoryRule(kind: VatCodeKind, formBox: number | null): CategoryRule | null {
	return ruleOf(kind, formBox)?.category ?? null;
}

/**
 * Les chiffres proposés pour un genre, dans l'ordre du tableau, sans ceux de
 * `CHIFFRES_NON_PROPOSES` — sauf la valeur courante, toujours montrée (même hors tableau).
 */
export function proposedFormBoxes(kind: VatCodeKind, current?: number | null): (number | null)[] {
	const proposes = VAT_CODE_RULES.filter(
		(r) =>
			r.kind === kind &&
			(r.formBox === null || !CHIFFRES_NON_PROPOSES.includes(r.formBox) || r.formBox === current),
	).map((r) => r.formBox);
	if (current !== undefined && !proposes.includes(current)) proposes.push(current);
	return proposes;
}

/** Le genre porte-t-il une part déductible ? */
export function hasDeductible(kind: VatCodeKind | ''): boolean {
	return kind !== '' && GENRES_A_PART_DEDUCTIBLE.includes(kind);
}
