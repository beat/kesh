/**
 * #2342 — le lot de paiement **annulé** qui retient encore une facture fournisseur.
 *
 * Un lot annulé après le téléchargement de son fichier (ou dont l'état du fichier est inconnu)
 * garde ses lignes : le virement a pu partir. La facture ne porte que ses lots en cours et
 * confirmés ; ce cas se lit donc sur les lots eux-mêmes, au même critère que le serveur
 * (`HOLDING_BATCH_LINE_SQL`) : une ligne non libérée.
 */
import { readAllPages } from '$lib/shared/utils/read-all-pages';
import { getPaymentBatch, listPaymentBatches } from './payment-batches.api';

export interface CancelledBatchHold {
	batchId: number;
	/** Le lot a été annulé parce que son débit figure au relevé. */
	debitOnStatement: boolean;
	/** Un administrateur peut libérer la facture sur la fiche du lot (règle du serveur). */
	releasable: boolean;
}

/** Le lot annulé qui retient la facture, le plus récent d'abord ; `null` sans lot. Rejette si une lecture échoue. */
export async function findCancelledBatchHold(
	supplierInvoiceId: number,
): Promise<CancelledBatchHold | null> {
	const lots = await readAllPages((offset, limit) => listPaymentBatches({ offset, limit }));
	const candidats = lots
		.filter((b) => b.status === 'cancelled' && b.pain001FileState !== 'not_downloaded')
		// « Paiements refusés » libère toutes les lignes : inutile d'ouvrir ce lot.
		.filter((b) => b.cancelDeclaration !== 'payments_rejected')
		.sort((a, b) => b.id - a.id);
	for (const lot of candidats) {
		const { items } = await getPaymentBatch(lot.id);
		const ligne = items.find(
			(i) => i.supplierInvoiceId === supplierInvoiceId && i.releasedAt === null,
		);
		if (ligne) {
			return {
				batchId: lot.id,
				debitOnStatement: lot.cancelDeclaration === 'debit_on_statement',
				releasable: ligne.releasable,
			};
		}
	}
	return null;
}
