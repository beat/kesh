<!--
  Epic 125 — les avis sur la période d'un relevé à enregistrer, à l'aperçu d'un fichier et à
  la vérification d'une saisie. Aucun ne bloque.

  - #837 : la période est déjà couverte, en tout ou en partie, par un relevé saisi à la main
    du même compte (`checkManual`, aperçu d'un fichier seulement : la vérification d'une
    saisie signale déjà tout chevauchement). Une lecture en cours ou en échec se dit ;
  - #841 : la période sort des exercices de la société, signe d'une année mal lue ou mal
    saisie. Une lecture en échec se tait : l'enregistrement a ses propres contrôles.

  Monté avec l'aperçu et démonté avec lui : la période ne change pas sous le composant.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
	import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { BankImportResponse } from './bank-import.types';
	import { fiscalYearsLeftBy, manualStatementsOver } from './statement-period';

	interface Props {
		accountId: number;
		/** Premier et dernier jour du relevé, `AAAA-MM-JJ`. */
		from: string;
		to: string;
		checkManual?: boolean;
	}
	let { accountId, from, to, checkManual = false }: Props = $props();

	/** `null` : la lecture n'a pas encore répondu. */
	let manual = $state<BankImportResponse[] | null>(null);
	let manualUnknown = $state(false);
	let years = $state<FiscalYearResponse[]>([]);
	const left = $derived(fiscalYearsLeftBy(years, from, to));

	onMount(() => {
		if (checkManual) {
			manualStatementsOver(accountId, from, to).then(
				(found) => (manual = found),
				() => (manualUnknown = true),
			);
		}
		listFiscalYears().then(
			(lus) => (years = lus),
			() => {},
		);
	});
</script>

{#if manual && manual.length > 0}
	<div
		class="mt-4 rounded border border-warning bg-warning-soft p-3 text-sm"
		role="status"
		data-testid="statement-notice-manual-overlap"
	>
		<p>
			{i18nMsg(
				'bank-import-warnings-manual-overlap',
				'Cette période est déjà saisie à la main, en tout ou en partie : les mêmes mouvements pourraient entrer deux fois. Importez à partir du lendemain de la dernière période saisie, ou supprimez d’abord le relevé saisi.',
			)}
		</p>
		<ul class="mt-1 list-disc pl-5">
			{#each manual as releve (releve.id)}
				<li>
					<a class="underline" href="/bank-import/{releve.id}"
						>{formatSwissDate(releve.periodFrom)} → {formatSwissDate(releve.periodTo)}</a
					>
				</li>
			{/each}
		</ul>
	</div>
{:else if manualUnknown}
	<p
		class="mt-4 rounded border border-border bg-surface p-3 text-sm"
		role="status"
		data-testid="statement-notice-manual-unknown"
	>
		{i18nMsg(
			'bank-import-warnings-manual-overlap-unknown',
			'Kesh n’a pas pu vérifier si cette période est déjà saisie à la main.',
		)}
	</p>
{:else if checkManual && manual === null}
	<p class="mt-4 text-sm text-text-muted" role="status" data-testid="statement-notice-manual-checking">
		{i18nMsg('bank-import-warnings-manual-overlap-checking', 'Vérification de la période…')}
	</p>
{/if}
{#if left}
	<p
		class="mt-4 rounded border border-warning bg-warning-soft p-3 text-sm"
		role="status"
		data-testid="statement-notice-outside-years"
	>
		{i18nMsg(
			'bank-import-warnings-outside-fiscal-years',
			'Vérifiez les dates : le relevé va du { $from } au { $to }, hors, en tout ou en partie, des exercices de la société (du { $first } au { $last }).',
			{
				from: formatSwissDate(from),
				to: formatSwissDate(to),
				first: formatSwissDate(left.first),
				last: formatSwissDate(left.last),
			},
		)}
	</p>
{/if}
