/**
 * Le dialogue partagé « Changer le compte analytique » — Story 36-16a (#1167, T11).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import ProjectReassignDialog from './ProjectReassignDialog.svelte';
import type { ProjectResponse } from './projects.types';

function projet(id: number, code: string, archived = false): ProjectResponse {
	return {
		id,
		parentId: null,
		code,
		name: `Compte ${code}`,
		description: null,
		archived,
		startDate: null,
		endDate: null,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
	};
}

const projects = [projet(11, 'P'), projet(12, 'Q'), projet(13, 'ARCH', true)];

const rows = [
	{ id: 7, label: 'Ligne 1', currentProjectId: 11 },
	{ id: 8, label: 'Ligne 2', currentProjectId: 13 },
];

function open(submit = vi.fn(async () => {}), onDone = vi.fn()) {
	const r = render(ProjectReassignDialog, {
		props: { rows, projects, submit, onDone, reread: vi.fn(async () => {}) },
	});
	return { r, submit, onDone };
}

afterEach(() => cleanup());

describe('ProjectReassignDialog', () => {
	it('Enregistrer envoie aussi le compte actuel, pour réaligner une ligne divergente (#1217 ; mutation : bouton inactif sans changement)', async () => {
		const { r, submit, onDone } = open();
		const save = r.getByTestId('project-reassign-save') as HTMLButtonElement;
		expect(save.disabled).toBe(false);
		await fireEvent.click(save);
		await waitFor(() => expect(onDone).toHaveBeenCalledTimes(1));
		expect(submit).toHaveBeenCalledWith(
			[
				{ id: 7, projectId: 11 },
				{ id: 8, projectId: 13 },
			],
			false,
		);
	});

	it('deux rangées : `submit` reçoit chacune avec son `id`, sans accusé (mutation : `id` perdu)', async () => {
		const { r, submit, onDone } = open();
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), {
			target: { value: '12' },
		});
		await fireEvent.change(r.getByTestId('project-reassign-select-8'), {
			target: { value: '' },
		});
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() => expect(onDone).toHaveBeenCalledTimes(1));
		expect(submit).toHaveBeenCalledWith(
			[
				{ id: 7, projectId: 12 },
				{ id: 8, projectId: null },
			],
			false,
		);
	});

	it('le compte archivé n’est proposé qu’à la rangée qui le porte (mutation : archivés partout)', () => {
		const { r } = open();
		const values = (testId: string) =>
			Array.from((r.getByTestId(testId) as HTMLSelectElement).options).map((o) => o.value);
		expect(values('project-reassign-select-7')).toEqual(['', '11', '12']);
		expect(values('project-reassign-select-8')).toEqual(['', '11', '12', '13']);
	});

	it('409 : avertissement nommant l’exercice et la date du verrou, puis Confirmer renvoie avec l’accusé (mutation : accusé non renvoyé)', async () => {
		const submit = vi
			.fn()
			.mockRejectedValueOnce({
				code: 'PROJECT_REASSIGNMENT_CLOSED_PERIOD',
				status: 409,
				message: 'Confirmez.',
				details: { entryCount: 3, fiscalYears: ['Exercice 2025'], lockedThrough: '2026-03-31' },
			})
			.mockResolvedValueOnce(undefined);
		const onDone = vi.fn();
		const { r } = open(submit, onDone);
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), {
			target: { value: '12' },
		});
		await fireEvent.click(r.getByTestId('project-reassign-save'));

		const warning = await r.findByTestId('project-reassign-warning');
		expect(r.getByTestId('project-reassign-warning-entries').textContent?.trim()).toMatch(/^3 écritures/);
		expect(r.getByTestId('project-reassign-warning-fiscal-years').textContent).toContain(
			'Exercice 2025',
		);
		expect(r.getByTestId('project-reassign-warning-locked').textContent).toContain('31.03.2026');
		expect(onDone).not.toHaveBeenCalled();

		await fireEvent.click(r.getByTestId('project-reassign-confirm'));
		await waitFor(() => expect(onDone).toHaveBeenCalledTimes(1));
		expect(submit).toHaveBeenCalledTimes(2);
		expect(submit.mock.calls[1][1]).toBe(true);
	});

	it('409 sur une seule écriture : la clé plate du singulier (mutation : toujours le pluriel)', async () => {
		const submit = vi.fn().mockRejectedValueOnce({
			code: 'PROJECT_REASSIGNMENT_CLOSED_PERIOD',
			status: 409,
			message: 'Confirmez.',
			details: { entryCount: 1, fiscalYears: ['Exercice 2025'], lockedThrough: null },
		});
		const { r } = open(submit);
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), {
			target: { value: '12' },
		});
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		const entries = await r.findByTestId('project-reassign-warning-entries');
		expect(entries.textContent).toContain('Une écriture');
		expect(r.queryByTestId('project-reassign-warning-locked')).toBeNull();
	});

	it('403 : le message de l’API, sans Confirmer (mutation : Confirmer montré sur 403)', async () => {
		const submit = vi.fn().mockRejectedValueOnce({
			code: 'PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY',
			status: 403,
			message: 'Seul un Administrateur connecté à l’interface web…',
			details: { entryCount: 1, fiscalYears: [], lockedThrough: '2026-03-31' },
		});
		const { r, onDone } = open(submit);
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), {
			target: { value: '12' },
		});
		await fireEvent.click(r.getByTestId('project-reassign-save'));

		const error = await r.findByTestId('project-reassign-error');
		expect(error.textContent).toContain('Seul un Administrateur');
		expect(r.queryByTestId('project-reassign-confirm')).toBeNull();
		expect(r.queryByTestId('project-reassign-warning')).toBeNull();
		expect(onDone).not.toHaveBeenCalled();
	});

	// Story 43-6 (#823) — facture réglée en groupe : aucun code neuf à l'écran,
	// le message traduit par le serveur s'affiche tel quel.
	it('409 règlement groupé : le message de l’API, sans avertissement ni Confirmer (mutation : traité comme la période close)', async () => {
		const submit = vi.fn().mockRejectedValueOnce({
			code: 'PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT',
			status: 409,
			message: 'Cette facture est réglée par un règlement groupé : son compte analytique ne se change pas…',
			details: { invoiceId: 7, journalEntryId: 42 },
		});
		const { r, onDone } = open(submit);
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), {
			target: { value: '12' },
		});
		await fireEvent.click(r.getByTestId('project-reassign-save'));

		const error = await r.findByTestId('project-reassign-error');
		expect(error.textContent).toContain('réglée par un règlement groupé');
		expect(r.queryByTestId('project-reassign-confirm')).toBeNull();
		expect(r.queryByTestId('project-reassign-warning')).toBeNull();
		expect(onDone).not.toHaveBeenCalled();
	});

	// Story 124-5 (#1215) — conflit de version : la pièce est relue, le dialogue le dit.
	const conflit = () => ({
		code: 'OPTIMISTIC_LOCK_CONFLICT',
		message: 'Version périmée',
		status: 409,
	});

	it('409 de version : relit, le dit, garde le choix, et se renvoie (mutation : pas de relecture)', async () => {
		const submit = vi.fn(async () => {});
		submit.mockRejectedValueOnce(conflit());
		const onDone = vi.fn();
		const reread = vi.fn(async () => {});
		const r = render(ProjectReassignDialog, { props: { rows, projects, submit, onDone, reread } });
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), { target: { value: '12' } });
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() =>
			expect(r.getByTestId('project-reassign-error').textContent).toContain('Elle a été relue'),
		);
		expect(reread).toHaveBeenCalledTimes(1);
		expect(onDone).not.toHaveBeenCalled();
		expect((r.getByTestId('project-reassign-select-7') as HTMLSelectElement).value).toBe('12');
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() => expect(onDone).toHaveBeenCalledTimes(1));
		expect(submit).toHaveBeenLastCalledWith(expect.anything(), false);
	});

	it('409 de version, relecture en échec : le dialogue le dit (mutation : « relue » annoncé à tort)', async () => {
		const submit = vi.fn(async () => {
			throw conflit();
		});
		const reread = vi.fn(async () => {
			throw new Error('réseau');
		});
		const r = render(ProjectReassignDialog, {
			props: { rows, projects, submit, onDone: vi.fn(), reread },
		});
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), { target: { value: '12' } });
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() =>
			expect(r.getByTestId('project-reassign-error').textContent).toContain('rechargez la page'),
		);
	});

	it('409 de version après l’accusé : l’avertissement tombe, l’envoi suivant repart sans accusé (mutation : accusé gardé)', async () => {
		const submit = vi.fn(async () => {});
		submit
			.mockRejectedValueOnce({
				code: 'PROJECT_REASSIGNMENT_CLOSED_PERIOD',
				message: 'Période close',
				status: 409,
				details: { entryCount: 1, fiscalYears: ['2025'], lockedThrough: null },
			})
			.mockRejectedValueOnce(conflit());
		const reread = vi.fn(async () => {});
		const r = render(ProjectReassignDialog, {
			props: { rows, projects, submit, onDone: vi.fn(), reread },
		});
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), { target: { value: '12' } });
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await fireEvent.click(await r.findByTestId('project-reassign-confirm'));
		// Sans la relecture, le message de l'API s'affichait et rien n'était relu : rouge.
		await waitFor(() =>
			expect(r.getByTestId('project-reassign-error').textContent).toContain('Elle a été relue'),
		);
		expect(reread).toHaveBeenCalledTimes(1);
		expect(r.queryByTestId('project-reassign-confirm')).toBeNull();
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() => expect(submit).toHaveBeenCalledTimes(3));
		expect(submit).toHaveBeenLastCalledWith(expect.anything(), false);
	});

	it('409 de version : une rangée non touchée prend la valeur relue (mutation : ancien compte renvoyé)', async () => {
		const submit = vi.fn(async () => {});
		submit.mockRejectedValueOnce(conflit());
		const r = render(ProjectReassignDialog, {
			props: {
				rows,
				projects,
				submit,
				onDone: vi.fn(),
				reread: async () => {
					await r.rerender({ rows: [rows[0], { ...rows[1], currentProjectId: 12 }] });
				},
			},
		});
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), { target: { value: '' } });
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() => expect(r.getByTestId('project-reassign-error')).toBeTruthy());
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() => expect(submit).toHaveBeenCalledTimes(2));
		expect(submit).toHaveBeenLastCalledWith(
			[
				{ id: 7, projectId: null },
				{ id: 8, projectId: 12 },
			],
			false,
		);
	});

	// Relecture P1, M3 — le message dit l'état relu.
	const enConflit = async (relu: number | null, choix: string) => {
		const submit = vi.fn(async () => {});
		submit.mockRejectedValueOnce(conflit());
		const r = render(ProjectReassignDialog, {
			props: {
				rows: [rows[0]],
				projects,
				submit,
				onDone: vi.fn(),
				reread: async () => {
					await r.rerender({ rows: [{ ...rows[0], currentProjectId: relu }] });
				},
			},
		});
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), { target: { value: choix } });
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() => expect(r.getByTestId('project-reassign-error')).toBeTruthy());
		return r;
	};
	const message = (r: Awaited<ReturnType<typeof enConflit>>) =>
		r.getByTestId('project-reassign-error').textContent;
	const enregistrer = (r: Awaited<ReturnType<typeof enConflit>>) =>
		r.getByTestId('project-reassign-save') as HTMLButtonElement;

	it('409 de version, le choix est déjà enregistré : l’avis le dit (mutation : « enregistrez de nouveau »)', async () => {
		const r = await enConflit(12, '12');
		expect(message(r)).toContain('Elle porte déjà le compte choisi');
		expect(message(r)).not.toContain('nregistrez de nouveau');
		expect(message(r)).not.toContain('rien à enregistrer');
		// Le bouton reste actif : une ligne d'écriture peut encore diverger (#1217).
		expect(enregistrer(r).disabled).toBe(false);
	});

	it('409 de version, un autre compte a été mis : il est nommé (mutation : compte tu)', async () => {
		const r = await enConflit(12, '');
		expect(message(r)).toContain('« Q — Compte Q »');
		expect(enregistrer(r).disabled).toBe(false);
	});

	it('409 de version, le compte a été retiré : « — Aucun » (mutation : null non nommé)', async () => {
		const r = await enConflit(null, '12');
		expect(message(r)).toContain('« — Aucun »');
	});

	it('409 de version, le compte choisi a été archivé entre-temps : il reste affiché (mutation : champ vide)', async () => {
		const submit = vi.fn(async () => {});
		submit.mockRejectedValueOnce(conflit());
		const r = render(ProjectReassignDialog, {
			props: {
				rows: [rows[0]],
				projects,
				submit,
				onDone: vi.fn(),
				reread: async () => {
					await r.rerender({
						rows: [{ ...rows[0], currentProjectId: 14 }],
						projects: [projet(11, 'P'), projet(12, 'Q', true), projet(14, 'X')],
					});
				},
			},
		});
		await fireEvent.change(r.getByTestId('project-reassign-select-7'), { target: { value: '12' } });
		await fireEvent.click(r.getByTestId('project-reassign-save'));
		await waitFor(() => expect(message(r)).toContain('« X — Compte X »'));
		const champ = r.getByTestId('project-reassign-select-7') as HTMLSelectElement;
		expect(champ.value).toBe('12');
		expect(champ.selectedOptions[0].textContent).toContain('(archivé)');
	});
});
