/**
 * Les avis d'un format de numérotation accepté, mais qui fera refuser une pièce plus tard (#1046,
 * #1058, #1121). Ils n'empêchent jamais d'enregistrer : un format déjà employé continue de servir.
 */
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { MAX_RENDERED_LEN, SEQ_RE, previewInvoiceNumber, utf8Length } from './invoice-number-format';

/** Le jeu de la QR-facture, miroir de `est_caractere_qr` (`kesh-qrbill`), sur le texte composé (NFC). */
const QR_REFUSED_RE =
	/[^\u0020-\u007E\u00A0-\u017F\u0218-\u021B\u20AC\u2018\u2019\u201C\u201D\u2010\u2011\u2013\u2014\u2212]/u;

/**
 * Les signes de `texte` que la QR-facture refuse, chacun une fois (#952). Un signe invisible se
 * montre par son code (`U+200B`).
 */
export function qrRefusedChars(texte: string): string[] {
	const refuses = [...texte.normalize('NFC')].filter((c) => QR_REFUSED_RE.test(c));
	return [...new Set(refuses)].map((c) =>
		/[\p{C}\p{Z}\p{M}]/u.test(c) ? `U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}` : c,
	);
}

/** Un rang assez grand pour que l'avis vienne avant le refus. */
const LARGE_RANK = 999_999;

type Year = Pick<FiscalYearResponse, 'name' | 'startDate' | 'status'>;

const startYear = (y: Year): number => Number(y.startDate.slice(0, 4));

/** Les exercices dont un ouvert au moins commence la même année civile qu'un autre. */
function sameYearNames(years: readonly Year[]): string[] {
	return years
		.filter((y) => {
			const twins = years.filter((o) => startYear(o) === startYear(y));
			return twins.length > 1 && twins.some((o) => o.status === 'Open');
		})
		.map((y) => y.name);
}

/**
 * Les avis de `format`, qui doit être valide ou toléré ; aucun sans compteur, l'écran le dit déjà.
 * `qr` : la pièce porte une QR-facture (une facture, non un avoir).
 */
export function numberFormatWarnings(
	format: string,
	years: readonly Year[],
	{ qr }: { qr: boolean },
): string[] {
	if (!SEQ_RE.test(format)) return [];
	const warnings: string[] = [];
	const fy = format.includes('{FY}');
	if (!fy && !format.includes('{YEAR}')) {
		warnings.push(
			i18nMsg(
				'invoices-format-warn-no-year',
				"Le compteur repart à 1 à chaque exercice : sans {YEAR} ni {FY}, le même numéro reviendrait et Kesh refuserait la pièce.",
			),
		);
	} else if (!fy) {
		const names = sameYearNames(years);
		if (names.length > 0) {
			warnings.push(
				i18nMsg(
					'invoices-format-warn-same-year',
					"Ces exercices commencent la même année : { $names }. Avec {YEAR} seul, leurs numéros se répéteraient et Kesh refuserait la pièce. Ajoutez {FY}.",
					{ names: names.join(', ') },
				),
			);
		}
	}
	if (qr && format.includes('\t')) {
		warnings.push(
			i18nMsg(
				'invoices-format-warn-tab',
				'Le format contient une tabulation, que la QR-facture refuse : le PDF de la facture ne pourrait pas être produit.',
			),
		);
	}
	if (!fy) return warnings;

	const open = years.filter((y) => y.status === 'Open');
	const refused = open.filter(
		(y) =>
			/[{}]/.test(y.name) ||
			utf8Length(previewInvoiceNumber(format, startYear(y), y.name, LARGE_RANK)) > MAX_RENDERED_LEN,
	);
	if (refused.length > 0) {
		warnings.push(
			i18nMsg(
				'invoices-format-warn-year-name',
				"Avec {FY}, le nom de ces exercices donnerait un numéro que Kesh refuse (plus de { $max } octets, ou une accolade) : { $names }.",
				{ max: MAX_RENDERED_LEN, names: refused.map((y) => y.name).join(', ') },
			),
		);
	}
	const notQr = qr ? open.filter((y) => QR_REFUSED_RE.test(y.name.normalize('NFC'))) : [];
	if (notQr.length > 0) {
		warnings.push(
			i18nMsg(
				'invoices-format-warn-year-qr',
				'Avec {FY}, le nom de ces exercices contient un signe que la QR-facture refuse : { $names }. Le PDF de la facture ne pourrait pas être produit.',
				{ names: notQr.map((y) => y.name).join(', ') },
			),
		);
	}
	return warnings;
}
