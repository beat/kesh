<!--
  Story 84-3b (AC-1, AC-2, C-3b-1, C-3b-3) — le dépôt dans l'écran du décompte : **seul
  propriétaire** de la liste de l'année (`GET /vat-returns?year=`), il rend la vue d'ensemble puis
  le panneau de la période choisie, hors de la branche du formulaire servi (un décompte déposé reste
  lisible même si le formulaire ne l'est plus).

  Lectures : la liste à chaque changement d'**année** (jamais au changement de période seule), et
  après chaque geste ; le décompte de la période (`currentReturnId`, `draftId`) quand la période
  change ou après un geste. Une réponse dont l'année ou la période n'est plus celle de l'état est
  ignorée (jetons de requête, patron `listSeq` d'`OpenItemsScreen`).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import VatFilingYearOverview from './VatFilingYearOverview.svelte';
	import VatFilingPanel from './VatFilingPanel.svelte';
	import VatAnnualReconciliation from './VatAnnualReconciliation.svelte';
	import { getVatReturn, listVatReturns } from './vat-returns.api';
	import { canWriteVatReturns } from './vat-returns-access';
	import type { VatFilingFormState, VatReturnDetail, VatReturnsOfYear } from './vat-returns.types';

	interface Props {
		year: number;
		period: number | null;
		formState: VatFilingFormState;
		onShowUncounted?: () => void;
	}

	let { year, period, formState, onShowUncounted }: Props = $props();

	let data = $state<VatReturnsOfYear | null>(null);
	let listError = $state<string | null>(null);
	/** Les décomptes lus, par identifiant. */
	let details = $state<Record<number, VatReturnDetail>>({});
	let detailError = $state<string | null>(null);

	let listSeq = 0;
	let detailSeq = 0;
	/** La clé des décomptes dont la dernière lecture a été lancée. */
	let lastDetailKey: string | null = null;

	const canWrite = $derived(canWriteVatReturns(authState.currentUser?.role));
	const shown = $derived(data !== null && data.year === year ? data : null);
	const filingPeriod = $derived(shown?.periods.find((p) => p.number === period) ?? null);
	const currentId = $derived(filingPeriod?.filing.currentReturnId ?? null);
	const draftId = $derived(filingPeriod?.filing.draftId ?? null);
	const detailKey = $derived(filingPeriod ? `${year}/${period}/${currentId}/${draftId}` : null);

	/** Lit la liste de l'année ; une réponse tardive (autre année, lecture plus récente) est ignorée. */
	async function loadList(y: number): Promise<boolean> {
		const seq = ++listSeq;
		listError = null;
		try {
			const r = await listVatReturns(y);
			if (seq !== listSeq || y !== year) return false;
			data = r;
			return true;
		} catch (e) {
			if (seq !== listSeq || y !== year) return false;
			listError = errorMessageOf(e);
			return false;
		}
	}

	/** Lit le décompte courant et le brouillon de la période ; réponse tardive ignorée. */
	function loadDetails(): void {
		const key = detailKey;
		lastDetailKey = key;
		const seq = ++detailSeq;
		detailError = null;
		const ids = [currentId, draftId].filter((x): x is number => x !== null);
		for (const id of ids) {
			getVatReturn(id).then(
				(d) => {
					if (seq !== detailSeq || detailKey !== key) return;
					details[id] = d;
				},
				(e: unknown) => {
					if (seq !== detailSeq || detailKey !== key) return;
					if (isApiError(e) && e.status === 404) {
						// Décompte disparu (supprimé dans un autre onglet) : la liste se relit.
						void reload();
						return;
					}
					detailError = errorMessageOf(e);
				},
			);
		}
	}

	/** Relit la liste de l'année, puis le décompte de la période. */
	async function reload(): Promise<void> {
		// Story 84-5 : un geste sur une période relit aussi la concordance annuelle.
		annualToken += 1;
		await reloadList();
	}

	/** Relit la liste et le décompte de la période, sans relire la concordance annuelle. */
	async function reloadList(): Promise<void> {
		const y = year;
		if (await loadList(y)) {
			details = {};
			loadDetails();
		}
	}

	/** Story 84-5 — le jeton de relecture de la concordance annuelle. */
	let annualToken = $state(0);

	function onUpdated(v: VatReturnDetail): void {
		details[v.id] = v;
	}

	/** L'année dont la liste a été demandée par l'effet (une mise à jour des propriétés à la même année ne relit rien). */
	let lastYear: number | null = null;

	// La liste : à chaque changement d'année, et seulement alors.
	$effect(() => {
		const y = year;
		untrack(() => {
			if (y === lastYear) return;
			lastYear = y;
			data = null;
			details = {};
			lastDetailKey = null;
			void loadList(y);
		});
	});

	// Le décompte : quand la période (ou ce que la liste en dit) change.
	$effect(() => {
		const key = detailKey;
		untrack(() => {
			if (key !== null && key !== lastDetailKey) loadDetails();
		});
	});
</script>

<div class="space-y-4" data-testid="vat-returns-section">
	{#if listError}
		<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-list-error">{listError}</p>
	{:else if shown}
		<VatFilingYearOverview data={shown} {period} />
		{#if filingPeriod}
			{#if detailError}
				<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-detail-error">{detailError}</p>
			{/if}
			{#key `${year}/${period}`}
				<VatFilingPanel
					{year}
					{filingPeriod}
					current={currentId !== null ? (details[currentId] ?? null) : null}
					draft={draftId !== null ? (details[draftId] ?? null) : null}
					{formState}
					{canWrite}
					{onUpdated}
					onStale={() => void reload()}
					{onShowUncounted}
				/>
			{/key}
		{/if}
		{#if shown.periodicity !== null}
			<!-- Story 84-5 (AC-21) — la concordance annuelle de l'année réglée, après le panneau de la période. -->
			<VatAnnualReconciliation {year} refreshToken={annualToken} onChanged={() => void reloadList()} />
		{/if}
	{:else}
		<p class="text-sm" data-testid="vat-returns-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{/if}
</div>
