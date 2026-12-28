/** « Supprimer le brouillon » d'un décompte : la fenêtre attend la réponse — #2328. */
import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';

const { deleteVatReturn } = vi.hoisted(() => ({ deleteVatReturn: vi.fn() }));
vi.mock('./vat-returns.api', () => ({ deleteVatReturn }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({ i18nMsg: (_k: string, fallback: string) => fallback }));

import { croix, verifierRetenue } from '$lib/features/reconciliation/close-gestures.test-helper';
import VatReturnDeleteDialog from './VatReturnDeleteDialog.svelte';
import type { VatReturnDetail } from './vat-returns.types';

afterEach(() => cleanup());

it('rien ne la ferme avant la réponse ; le refus s’y lit, puis la croix revient (mutation : une propriété retirée)', async () => {
	let refuser: (e: unknown) => void = () => {};
	deleteVatReturn.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
	const onCancel = vi.fn();
	const r = render(VatReturnDeleteDialog, {
		vatReturn: { id: 7, version: 2, kind: 'initial' } as unknown as VatReturnDetail,
		onCancel,
		onDeleted: vi.fn(),
		onConflict: vi.fn(),
	});
	await fireEvent.click(r.getByTestId('vat-returns-delete-confirm'));
	await verifierRetenue(() => r.queryByTestId('vat-returns-delete-dialog'), r.getByTestId('vat-returns-delete-cancel'));
	expect(onCancel).not.toHaveBeenCalled();
	refuser({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur.' });
	expect((await r.findByTestId('vat-returns-delete-error')).textContent).toBe('Refus du serveur.');
	await waitFor(() => expect(croix(r.getByTestId('vat-returns-delete-dialog'))).not.toBeNull());
});
