<!--
@component
L'avis du dialogue d'archivage (#939) : ce qui emploie encore le compte, hors des paramètres de
facturation. Il informe et ne bloque rien ; il dit que la recherche est en cours, puis se tait si rien n'emploie
le compte.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { Notice } from '$lib/components/ui/notice';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { AccountResponse } from './accounts.types';
	import { loadAccountUsages, type AccountUsages } from './account-usages';

	let { account }: { account: AccountResponse } = $props();

	/** Au-delà, le nombre des autres : la fenêtre reste lisible. */
	const SHOWN = 5;

	let usages = $state<AccountUsages | null>(null);
	let used = $derived(
		usages !== null &&
			usages.bankAccounts.length + usages.rules.length + usages.products.length > 0,
	);

	onMount(async () => {
		usages = await loadAccountUsages(account);
	});

	function names(list: string[]): string {
		const shown = list.slice(0, SHOWN).join(', ');
		return list.length > SHOWN
			? i18nMsg('accounts-archive-usages-more', '{ $names } et { $count } de plus', {
					names: shown,
					count: list.length - SHOWN,
				})
			: shown;
	}
</script>

{#if usages === null}
	<p class="mt-2 text-sm text-text-muted" role="status" data-testid="account-archive-usages-loading">
		{i18nMsg('accounts-archive-usages-loading', 'Kesh cherche ce qui emploie encore ce compte…')}
	</p>
{:else if used}
	<div class="mt-2">
		<Notice tone="attention" data-testid="account-archive-usages">
			<span class="block">{i18nMsg('accounts-archive-usages-intro', 'Ce compte sert encore :')}</span>
			{#if usages.bankAccounts.length > 0}
				<span class="block" data-testid="account-archive-usages-banks">
					{i18nMsg('accounts-archive-usages-banks', 'Comptes bancaires : { $names }', { names: names(usages.bankAccounts) })}
				</span>
			{/if}
			{#if usages.rules.length > 0}
				<span class="block" data-testid="account-archive-usages-rules">
					{i18nMsg('accounts-archive-usages-rules', "Règles d'affectation : { $names }", { names: names(usages.rules) })}
				</span>
			{/if}
			{#if usages.products.length > 0}
				<span class="block" data-testid="account-archive-usages-products">
					{i18nMsg('accounts-archive-usages-products', 'Articles : { $names }', { names: names(usages.products) })}
				</span>
			{/if}
			<span class="block">
				{i18nMsg('accounts-archive-usages-effect', 'Choisissez-y un autre compte : toute écriture sur un compte archivé est refusée.')}
			</span>
		</Notice>
	</div>
{/if}
{#if usages?.incomplete}
	<p class="mt-2 text-sm text-text-muted" role="status" data-testid="account-archive-usages-incomplete">
		{i18nMsg('accounts-archive-usages-incomplete', "Kesh n'a pas pu lire tous les articles, règles d'affectation et comptes bancaires : ce compte y sert peut-être encore.")}
	</p>
{/if}
