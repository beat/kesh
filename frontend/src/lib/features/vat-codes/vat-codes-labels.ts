/**
 * Libellés de l'écran *Codes TVA* (Story tva1-1b, #394, AC-2) — patron de
 * `bank-import/manual-statement-reason-label.ts`.
 *
 * ⚠️ **Forme imposée : la garde G32 de `crates/kesh-api/tests/textes_coherents.rs` lit ce
 * fichier** et égale les clés de chaque table, dans les deux sens, aux ensembles fermés du
 * serveur : `VatCodeKind::ALL`, `VatMethod::ALL`, les chiffres de `form_boxes()` (200
 * compris). Un seul objet par table, `export const … = {` … `};`, **une entrée par ligne**,
 * clé littérale en début de ligne, repli compris, **aucun commentaire dans le bloc**. Le
 * suffixe de clé d'une valeur à trait bas s'écrit à tirets (`net_tax_rate` →
 * `net-tax-rate`).
 *
 * Exportées aussi pour `i18n-keys.test.ts` (cardinalités des familles `vat-codes-kind-`,
 * `vat-codes-method-`, `vat-codes-box-` de `MOTIFS_DYNAMIQUES`) : toute entrée ajoutée ici
 * l'est aussi dans `MOTIFS_DYNAMIQUES` et dans les quatre catalogues.
 *
 * Les chiffres sont libellés d'après l'objet des chiffres de l'eCH-0217.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { SwissSetSkipReason } from './vat-codes.types';

/** Genre → `[suffixe de clé, repli français]`. */
export const VAT_CODE_KIND_LABELS: Record<string, [string, string]> = {
	sale: ['sale', 'Ventes'],
	purchase: ['purchase', 'Impôt préalable'],
	acquisition: ['acquisition', 'Acquisitions'],
	outside: ['outside', 'Hors champ'],
	correction: ['correction', 'Corrections'],
};

/** Méthode → `[suffixe de clé, repli français]`. */
export const VAT_CODE_METHOD_LABELS: Record<string, [string, string]> = {
	effective: ['effective', 'Méthode effective'],
	net_tax_rate: ['net-tax-rate', 'Taux de la dette fiscale nette (TDFN)'],
	flat_rate: ['flat-rate', 'Taux forfaitaires'],
};

/** Chiffre du formulaire → `[suffixe de clé, repli français]`. */
export const VAT_CODE_FORM_BOX_LABELS: Record<string, [string, string]> = {
	200: ['200', 'Total des contre-prestations'],
	205: ['205', 'Prestations pour lesquelles il a été opté'],
	220: ['220', 'Prestations exonérées (exportations, art. 23 LTVA)'],
	221: ['221', "Prestations fournies à l'étranger"],
	225: ['225', 'Procédure de déclaration'],
	230: ['230', 'Prestations exclues'],
	280: ['280', 'Divers'],
	383: ['383', 'Impôt sur les acquisitions'],
	400: ['400', 'Impôt préalable sur le matériel et les prestations'],
	405: ['405', 'Impôt préalable sur les investissements'],
	410: ['410', "Dégrèvement ultérieur de l'impôt préalable"],
	415: ['415', "Corrections de l'impôt préalable"],
	420: ['420', "Réductions de la déduction de l'impôt préalable"],
	900: ['900', 'Subventions'],
	910: ['910', 'Dons, dividendes, dédommagements'],
};

/** Libellé traduit d'un genre ; le genre brut s'il est inconnu. */
export function kindLabel(kind: string): string {
	const entry = VAT_CODE_KIND_LABELS[kind];
	if (entry) return i18nMsg(`vat-codes-kind-${entry[0]}`, entry[1]);
	return kind;
}

/** Libellé traduit d'une méthode ; la méthode brute si elle est inconnue. */
export function methodLabel(method: string): string {
	const entry = VAT_CODE_METHOD_LABELS[method];
	if (entry) return i18nMsg(`vat-codes-method-${entry[0]}`, entry[1]);
	return method;
}

/** Objet traduit d'un chiffre du formulaire ; le chiffre seul s'il est inconnu. */
export function formBoxLabel(formBox: number): string {
	const entry = VAT_CODE_FORM_BOX_LABELS[String(formBox)];
	if (entry) return i18nMsg(`vat-codes-box-${entry[0]}`, entry[1]);
	return String(formBox);
}

/**
 * Libellé d'un code : la clé du jeu (`vat-code-std-…`) résolue, un texte libre tel quel.
 * ⚠️ **Le seul site de l'écran** — liste et préremplissage du dialogue l'emploient : la clé
 * vient de la colonne `vat_codes.label`, ce site est à l'inventaire des non résolus de
 * `i18n-keys.test.ts`.
 */
export function codeLabel(c: { label: string }): string {
	return i18nMsg(c.label, c.label);
}

/** Raison d'un taux ignoré par l'installation du jeu ; la raison brute si elle est inconnue. */
export function skipReasonLabel(reason: SwissSetSkipReason | string): string {
	if (reason === 'exists') return i18nMsg('vat-codes-report-reason-exists', 'déjà présent');
	if (reason === 'overlap') {
		return i18nMsg(
			'vat-codes-report-reason-overlap',
			'un taux actif de la catégorie couvre déjà la période',
		);
	}
	return reason;
}
