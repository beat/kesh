<!--
@component
#1706 — l'avis du plan comptable qui nomme les groupes à corriger ({@link planAnomalies}). Il
n'empêche rien. Les comptes bancaires se lisent ici, clos et archivés compris ; leur lecture en
échec n'ôte que les lignes qui les concernent.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { Notice } from '$lib/components/ui/notice';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { listBankAccounts } from '$lib/features/bank-accounts/bank-accounts.api';
	import type { AccountResponse } from './accounts.types';
	import { bankLinkedAccounts, type BankLinks } from './group-proposals';
	import { planAnomalies } from './plan-anomalies';

	// fx-filtre-comptes : exempté — aucun choix de compte ici : l'avis nomme des groupes du plan.
	let { accounts }: { accounts: AccountResponse[] } = $props();

	let links = $state.raw<BankLinks>(new Map());
	onMount(async () => {
		try {
			links = bankLinkedAccounts(await listBankAccounts(true, true));
		} catch {
			// Les groupes restés postables se voient sans cette liste.
		}
	});

	let anomalies = $derived(planAnomalies(accounts, links));
</script>

{#if anomalies.length > 0}
	<div class="mb-4">
		<Notice tone="attention" data-testid="accounts-plan-anomalies">
			{i18nMsg('accounts-anomalies-intro', "Un compte de groupe ne reçoit pas d'écritures, mais ces groupes le peuvent encore :")}
			<!-- `Notice` rend un paragraphe : des lignes, non une liste `<ul>`. -->
			{#each anomalies as a (`${a.kind}-${a.id}`)}
				<span class="mt-1 block" data-testid="accounts-plan-anomaly">
					{#if a.kind === 'bank'}
						{i18nMsg(
							'accounts-anomalies-bank',
							'{ $number } { $name } est employé par le compte bancaire « { $bank } », comme compte lié ou compte de frais. Déplacez ses sous-comptes sous un autre compte.',
							{ number: a.number, name: a.name, bank: a.bank }
						)}
					{:else}
						{i18nMsg(
							'accounts-anomalies-postable',
							'{ $number } { $name } est resté postable. Décochez « Postable », ou déplacez ses sous-comptes.',
							{ number: a.number, name: a.name }
						)}
					{/if}
				</span>
			{/each}
		</Notice>
	</div>
{/if}
