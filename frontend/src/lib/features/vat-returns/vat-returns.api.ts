/**
 * Story 84-3b (AC-1, AC-6) — client de `/api/v1/vat-returns` (routes de 84-3a).
 *
 * Les gestes qui écrivent passent `{ retry: false }` (aucun rejeu sur une coupure) ; le XML d'un
 * décompte se lit **toujours** depuis le décompte (`…/vat-returns/{id}/xml`), jamais depuis le
 * formulaire du grand livre (Q-3b-1) : c'est l'instantané qui fait foi. Le fichier s'enregistre
 * sous le nom du serveur ; son compte rendu se décode par la fonction de 83-5b.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';
import {
	VAT_XML_REPORT_HEADER,
	decodeVatXmlReport,
	type VatXmlReport,
} from '$lib/features/vat-form/vat-xml.api';
import type {
	ReopenVatReturnRequest,
	VatReturnDetail,
	VatReturnFiled,
	VatReturnsOfYear,
} from './vat-returns.types';

const BASE = '/api/v1/vat-returns';

/** Repli du nom du fichier XML d'un décompte si l'en-tête manque. */
export const VAT_RETURN_XML_FALLBACK_FILENAME = 'kesh-vat-return.xml';

/** L'adresse du XML d'un décompte (seul site, AC-6). */
export function vatReturnXmlUrl(id: number): string {
	return `${BASE}/${id}/xml`;
}

/** Les périodes de l'année, leur statut de dépôt, et les décomptes. */
export function listVatReturns(year: number): Promise<VatReturnsOfYear> {
	return apiClient.get<VatReturnsOfYear>(`${BASE}?year=${year}`);
}

/** Le détail d'un décompte. */
export function getVatReturn(id: number): Promise<VatReturnDetail> {
	return apiClient.get<VatReturnDetail>(`${BASE}/${id}`);
}

/** Prépare le brouillon d'une période terminée (arrondi = réglage de l'année, C-3b-10). */
export function createVatReturn(year: number, period: number): Promise<VatReturnDetail> {
	return apiClient.post<VatReturnDetail>(BASE, { year, period }, { retry: false });
}

/** « J'ai déposé ce décompte » ; `acknowledgeStale` seulement après l'accusé explicite (C-3b-6). */
export function fileVatReturn(id: number, version: number, acknowledgeStale: boolean): Promise<VatReturnFiled> {
	const body = acknowledgeStale ? { version, acknowledgeStale: true } : { version };
	return apiClient.post<VatReturnFiled>(`${BASE}/${id}/file`, body, { retry: false });
}

/**
 * Story 84-4b (AC-12) — les versions d'une période (`?year=&period=`, 84-4a AC-16), dans l'ordre
 * servi (révision croissante).
 */
export function listVatReturnsOfPeriod(year: number, period: number): Promise<VatReturnsOfYear> {
	return apiClient.get<VatReturnsOfYear>(`${BASE}?year=${year}&period=${period}`);
}

/**
 * Story 84-4b (AC-3) — rouvre la dernière version déposée d'une période (Administrateur). Corps
 * `{ version, motif }` : `version` est le verrou optimiste (jamais `revision`, C-0-4), le motif
 * part **trimé**. Réponse : le détail et ses `notices`.
 */
export function reopenVatReturn(id: number, req: ReopenVatReturnRequest): Promise<VatReturnDetail> {
	return apiClient.post<VatReturnDetail>(
		`${BASE}/${id}/reopen`,
		{ version: req.version, motif: req.motif.trim() },
		{ retry: false },
	);
}

/**
 * Story 84-4b (AC-6) — le brouillon rectificatif d'une version rouverte (`201` : détail, `delta`,
 * `notices`).
 */
export function createVatReturnCorrection(id: number, version: number): Promise<VatReturnDetail> {
	return apiClient.post<VatReturnDetail>(`${BASE}/${id}/corrections`, { version }, { retry: false });
}

/** Supprime un brouillon (`204`). */
export function deleteVatReturn(id: number, version: number): Promise<void> {
	return apiClient.delete<void>(`${BASE}/${id}`, { version });
}

/**
 * Télécharge le XML de l'instantané sous le nom du serveur ; rend son compte rendu (avec
 * `matchesFiledSha256`), décodé par la fonction de 83-5b.
 */
export async function downloadVatReturnXml(id: number): Promise<VatXmlReport | null> {
	const response = await apiClient.getBlob(vatReturnXmlUrl(id), { retry: false });
	const blob = await response.blob();
	const filename =
		parseContentDispositionFilename(response.headers.get('Content-Disposition')) ?? VAT_RETURN_XML_FALLBACK_FILENAME;
	triggerDownload(blob, filename);
	return decodeVatXmlReport(response.headers.get(VAT_XML_REPORT_HEADER));
}
