<!--
  Story 36-16a (#1167) — « Changer le compte analytique », le dialogue PARTAGÉ
  des trois gestes de réimputation : une facture client (36-16a), une facture
  fournisseur (36-16b), les lignes d'une écriture (36-16c).

  Contrat (fiche 36-16a, D12) :
  - `rows` : une rangée par objet à réimputer — une pour une facture (`id` = la
    facture), une par ligne pour une écriture (`id` = la ligne) ;
  - `projects` : les comptes analytiques, archivés compris (la page les charge) ;
  - `submit(choices, acknowledge)` : l'appel de l'API, fourni par la page, qui
    REPREND l'objet rendu (version comprise) ; il rejette avec l'erreur de l'API ;
  - `reread()` : au conflit de version (`409 OPTIMISTIC_LOCK_CONFLICT`, Story 124-5, #1215),
    la page relit la pièce et met `rows` à jour ; elle rejette si la lecture échoue. Le
    dialogue reste ouvert, garde le choix, redemande l'accusé d'une période close et dit
    l'état relu : le choix est déjà enregistré, ou un autre compte a été mis, ou ni l'un ni l'autre ;
  - `onDone()` : le dialogue est fini — enregistré ou abandonné. La page le monte
    à l'ouverture et le démonte ici.

  *Enregistrer* reste actif même si le choix est le compte actuel (#1217) : une ligne
  d'écriture peut porter un autre compte que la pièce, et cet envoi la réaligne. Si rien ne
  diverge, le serveur n'écrit rien.

  Les refus de période close (`details { entryCount, fiscalYears, lockedThrough }`) :
  - `409 PROJECT_REASSIGNMENT_CLOSED_PERIOD` — avertissement et *Confirmer*, qui
    renvoie avec l'accusé ;
  - `403 PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY` — le message de l'API,
    sans *Confirmer* : le dialogue ne cache pas la période close au Comptable.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import type { ProjectResponse } from './projects.types';

	export type ReassignRow = { id: number; label: string; currentProjectId: number | null };
	export type ReassignChoice = { id: number; projectId: number | null };

	type Props = {
		rows: ReassignRow[];
		projects: ProjectResponse[];
		submit: (choices: ReassignChoice[], acknowledge: boolean) => Promise<void>;
		reread: () => Promise<void>;
		onDone: () => void;
	};

	let { rows, projects, submit, reread, onDone }: Props = $props();

	type Warning = { entryCount: number; fiscalYears: string[]; lockedThrough: string | null };

	// Le choix de chaque rangée, initialisé à son compte actuel (copie à
	// l'ouverture : le dialogue est monté à chaque ouverture).
	let choices = $state<Record<number, number | null>>(
		Object.fromEntries(untrack(() => rows).map((r) => [r.id, r.currentProjectId])),
	);
	let submitting = $state(false);
	let errorMsg = $state('');
	let warning = $state<Warning | null>(null);

	let changed = $derived(rows.some((r) => choices[r.id] !== r.currentProjectId));

	/**
	 * Les comptes proposés à une rangée : les non archivés, plus son actuel et le choix fait,
	 * même archivés. Sans le choix, un compte archivé pendant un conflit viderait le champ.
	 */
	function optionsFor(row: ReassignRow): ProjectResponse[] {
		return projects.filter((p) => !p.archived || p.id === row.currentProjectId || p.id === choices[row.id]);
	}

	function label(p: ProjectResponse): string {
		const name = `${p.code} — ${p.name}`;
		return p.archived
			? i18nMsg('projects-reassign-archived', `${name} (archivé)`, { name })
			: name;
	}

	/** Le compte d'une rangée, en toutes lettres ; `#id` si la liste ne le connaît pas. */
	function accountName(id: number | null): string {
		if (id === null) return i18nMsg('projects-reassign-none', '— Aucun');
		const p = projects.find((x) => x.id === id);
		return p ? label(p) : `#${id}`;
	}

	function readWarning(details: Record<string, unknown> | undefined): Warning {
		return {
			entryCount: Number(details?.entryCount ?? 0),
			fiscalYears: Array.isArray(details?.fiscalYears) ? (details.fiscalYears as string[]) : [],
			lockedThrough: typeof details?.lockedThrough === 'string' ? details.lockedThrough : null,
		};
	}

	/** Relit la pièce après un conflit de version, et rend la phrase à montrer. */
	async function rereadAfterConflict(): Promise<string> {
		const avant = rows;
		try {
			await reread();
		} catch {
			return i18nMsg(
				'projects-reassign-conflict-reread-failed',
				'La pièce a changé entre-temps, et elle n’a pas pu être relue : rechargez la page.',
			);
		}
		// Une rangée que l'utilisateur n'a pas touchée suit la valeur relue ; une rangée
		// touchée dont le compte a changé ailleurs est nommée.
		const remplacees: string[] = [];
		for (const r of rows) {
			const ancienne = avant.find((a) => a.id === r.id);
			if (!ancienne || choices[r.id] === ancienne.currentProjectId) {
				choices[r.id] = r.currentProjectId;
			} else if (
				r.currentProjectId !== ancienne.currentProjectId &&
				r.currentProjectId !== choices[r.id]
			) {
				const nom = accountName(r.currentProjectId);
				remplacees.push(rows.length > 1 ? `${r.label} : ${nom}` : nom);
			}
		}
		// `changed` est faux : le choix est déjà enregistré (réponse perdue, ou même choix ailleurs).
		if (!changed) {
			return i18nMsg(
				'projects-reassign-conflict-already-saved',
				'La pièce a changé entre-temps. Elle porte déjà le compte choisi : il n’y a rien à enregistrer.',
			);
		}
		if (remplacees.length > 0) {
			const name = remplacees.join(', ');
			return i18nMsg(
				'projects-reassign-conflict-other-account',
				'La pièce a changé entre-temps. Son compte analytique est maintenant « { $name } ». Enregistrez de nouveau pour le remplacer par votre choix.',
				{ name },
			);
		}
		return i18nMsg(
			'projects-reassign-conflict-reread',
			'La pièce a changé entre-temps. Elle a été relue : vérifiez votre choix, puis enregistrez de nouveau.',
		);
	}

	async function send(acknowledge: boolean) {
		// La garde vit ici aussi : un bouton désactivé n'arrête pas tous les clics
		// (patron de `WriteOffDialog.handleConfirm`).
		if (submitting) return;
		submitting = true;
		errorMsg = '';
		try {
			await submit(
				rows.map((r) => ({ id: r.id, projectId: choices[r.id] ?? null })),
				acknowledge,
			);
			onDone();
		} catch (err) {
			if (isApiError(err) && err.code === 'PROJECT_REASSIGNMENT_CLOSED_PERIOD') {
				warning = readWarning(err.details);
			} else if (isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				warning = null;
				errorMsg = await rereadAfterConflict();
			} else {
				warning = null;
				errorMsg = isApiError(err)
					? err.message
					: i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			submitting = false;
		}
	}

	function selectValue(e: Event): number | null {
		const v = (e.currentTarget as HTMLSelectElement).value;
		return v === '' ? null : Number(v);
	}
</script>

<Dialog.Root open={true} onOpenChange={(o) => !o && !submitting && onDone()}>
	<Dialog.Content
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('projects-reassign-title', 'Changer le compte analytique')}
			</Dialog.Title>
		</Dialog.Header>

		<p class="text-sm">
			{i18nMsg(
				'projects-reassign-body',
				'La pièce et toutes ses écritures passent au compte analytique choisi. Les montants, les comptes, les dates, les numéros, le lettrage et le rapprochement ne changent pas.',
			)}
		</p>

		<div class="mt-2 space-y-3">
			{#each rows as row (row.id)}
				<div>
					<label class="mb-1 block text-sm font-medium" for="project-reassign-{row.id}">
						{row.label}
					</label>
					<select
						id="project-reassign-{row.id}"
						value={choices[row.id] === null ? '' : String(choices[row.id])}
						onchange={(e) => {
							choices[row.id] = selectValue(e);
							warning = null;
							errorMsg = '';
						}}
						disabled={submitting}
						data-testid="project-reassign-select-{row.id}"
						class="w-full h-9 rounded-md border border-input bg-background px-2 text-sm"
					>
						<option value="">{i18nMsg('projects-reassign-none', '— Aucun')}</option>
						{#each optionsFor(row) as p (p.id)}
							<option value={String(p.id)}>{label(p)}</option>
						{/each}
					</select>
				</div>
			{/each}
		</div>

		{#if warning}
			<div
				class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm space-y-1"
				role="alert"
				data-testid="project-reassign-warning"
			>
				<p class="font-medium">
					{i18nMsg('projects-reassign-warning-title', 'Exercice clos ou période verrouillée')}
				</p>
				<!-- Deux clés plates : le dictionnaire du frontend résout sans arguments,
				     un sélecteur Fluent y tomberait toujours sur sa branche `other`. -->
				<p data-testid="project-reassign-warning-entries">
					{warning.entryCount === 1
						? i18nMsg(
								'projects-reassign-warning-entries-one',
								"Une écriture d'une période close changera de compte analytique.",
							)
						: i18nMsg(
								'projects-reassign-warning-entries-other',
								`${warning.entryCount} écritures d'une période close changeront de compte analytique.`,
								{ entryCount: warning.entryCount },
							)}
				</p>
				{#if warning.fiscalYears.length > 0}
					<p data-testid="project-reassign-warning-fiscal-years">
						{i18nMsg(
							'projects-reassign-warning-fiscal-years',
							`Exercice clos : ${warning.fiscalYears.join(', ')}.`,
							{ names: warning.fiscalYears.join(', ') },
						)}
					</p>
				{/if}
				{#if warning.lockedThrough}
					<p data-testid="project-reassign-warning-locked">
						{i18nMsg(
							'projects-reassign-warning-locked',
							`Écritures verrouillées jusqu'au ${formatSwissDate(warning.lockedThrough)}.`,
							{ date: formatSwissDate(warning.lockedThrough) },
						)}
					</p>
				{/if}
				<p>
					{i18nMsg(
						'projects-reassign-warning-reports',
						'Les rapports analytiques de cette période changeront.',
					)}
				</p>
			</div>
		{/if}

		{#if errorMsg}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="project-reassign-error"
			>
				{errorMsg}
			</div>
		{/if}

		<Dialog.Footer>
			<Button variant="outline" onclick={onDone} disabled={submitting}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			{#if warning}
				<Button
					onclick={() => send(true)}
					disabled={submitting}
					data-testid="project-reassign-confirm"
				>
					{i18nMsg('projects-reassign-confirm', 'Confirmer')}
				</Button>
			{:else}
				<Button
					onclick={() => send(false)}
					disabled={submitting}
					data-testid="project-reassign-save"
				>
					{i18nMsg('projects-reassign-save', 'Enregistrer')}
				</Button>
			{/if}
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
