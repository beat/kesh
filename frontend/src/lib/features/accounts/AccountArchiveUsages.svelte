<!--
@component
L'avis du dialogue d'archivage (#939) : ce qui emploie encore le compte, hors des paramètres de
facturation. Il informe et ne bloque rien ; il dit que la recherche est en cours, puis se tait si
rien n'emploie le compte. La recherche est celle de l'ouverture : la page la lance et la passe.
-->
<script lang="ts">
	import { Notice } from '$lib/components/ui/notice';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { AccountUsages } from './account-usages';
	import { activeUsageLines, closedBankLine, incompleteLine } from './account-usage-lines';

	let { search }: { search: Promise<AccountUsages> } = $props();
</script>

{#await search}
	<p class="mt-2 text-sm text-text-muted" role="status" data-testid="account-archive-usages-loading">
		{i18nMsg('accounts-archive-usages-loading', 'Kesh cherche ce qui emploie encore ce compte…')}
	</p>
{:then usages}
	{@const active = activeUsageLines(usages)}
	{@const closed = closedBankLine(usages)}
	{#if active.length > 0 || closed}
		<div class="mt-2">
			<Notice tone="attention" data-testid="account-archive-usages">
				{#if active.length > 0}
					<span class="block">{i18nMsg('accounts-archive-usages-intro', 'Ce compte sert encore :')}</span>
					{#each active as line (line.kind)}
						<span class="block" data-testid={`account-archive-usages-${line.kind}`}>{line.text}</span>
					{/each}
					<span class="block" data-testid="account-archive-usages-effect">
						{i18nMsg('accounts-archive-usages-effect', 'Choisissez-y un autre compte : toute écriture sur un compte archivé est refusée.')}
					</span>
				{/if}
				{#if closed}
					<span class="block" data-testid="account-archive-usages-closed-banks">{closed.text}</span>
				{/if}
			</Notice>
		</div>
	{/if}
	{#if usages.incomplete}
		<p class="mt-2 text-sm text-text-muted" role="status" data-testid="account-archive-usages-incomplete">
			{incompleteLine()}
		</p>
	{/if}
{/await}
