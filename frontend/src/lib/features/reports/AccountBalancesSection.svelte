<!--
@component
Une section « N° · Intitulé · Solde » du bilan ou du compte de résultat (Actifs, Passifs, Produits,
Charges) : titre, tableau, total (#1527). Avec `groupedRows`, les lignes groupées ; sans, une ligne
par compte. Les Capitaux propres n'y passent pas : ils ont des sous-titres de rôle et deux lignes
calculées.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import AccountCurrencyBalance from './AccountCurrencyBalance.svelte';
	import AccountLink from './AccountLink.svelte';
	import AccountInfo from './AccountInfo.svelte';
	import GroupedReportRows, { BALANCE_COLUMNS } from './GroupedReportRows.svelte';
	import MirrorOfNote from './MirrorOfNote.svelte';
	import { formatReportAmount } from './reports.api';
	import type { AccountBalance, BalanceSheetDto, GroupedRow, SubtotalPosition } from './reports.types';

	interface Props {
		title: string;
		rows: readonly AccountBalance[];
		/** Les lignes groupées de la section ; `null` : la vue à plat. */
		groupedRows: GroupedRow[] | null;
		subtotalPosition: SubtotalPosition;
		period: BalanceSheetDto['period'];
		totalLabel: string;
		total: string;
		onToggleGroup: (row: GroupedRow) => void;
		/** Atténue les comptes archivés et les nomme : le bilan le fait, le compte de résultat non. */
		dimArchived?: boolean;
	}
	let {
		title,
		rows,
		groupedRows,
		subtotalPosition,
		period,
		totalLabel,
		total,
		onToggleGroup,
		dimArchived = false,
	}: Props = $props();
</script>

<div>
	<h3 class="text-lg font-semibold">{title}</h3>
	<table class="mt-2 w-full border-collapse">
		<thead>
			<tr class="border-b bg-gray-50 text-left text-sm">
				<th class="px-2 py-1">{i18nMsg('reports-column-account-number', 'N° de compte')}</th>
				<th class="px-2 py-1">{i18nMsg('reports-column-account-name', 'Intitulé')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('reports-column-balance', 'Solde')}</th>
			</tr>
		</thead>
		<tbody>
			{#if groupedRows}
				<GroupedReportRows
					rows={groupedRows}
					{subtotalPosition}
					columns={BALANCE_COLUMNS}
					{period}
					archivedBadge={dimArchived}
					onToggle={onToggleGroup}
				/>
			{:else}
				{#each rows as a (a.accountId)}
					<tr class:opacity-60={dimArchived && !a.active} data-testid="report-row-{a.accountNumber}">
						<td class="px-2 py-1 font-mono">
							<AccountLink accountId={a.accountId} number={a.accountNumber} from={period.startDate} to={period.endDate} />{' '}<AccountInfo accountId={a.accountId} number={a.accountNumber} name={a.accountName} date={period.endDate} testId="account-info-{a.accountNumber}" />
						</td>
						<td class="px-2 py-1">{a.accountName}{#if dimArchived && !a.active}<span class="ml-1 rounded bg-gray-200 px-1 text-xs">{i18nMsg('reports-archived-label', 'archivé')}</span>{/if}<AccountCurrencyBalance account={a} /><MirrorOfNote account={a} from={period.startDate} to={period.endDate} /></td>
						<td class="px-2 py-1 text-right font-mono">{formatReportAmount(a.balance)}</td>
					</tr>
				{/each}
			{/if}
		</tbody>
		<tfoot>
			<tr class="border-t border-text-muted font-semibold">
				<td colspan="2" class="px-2 py-1">{totalLabel}</td>
				<td class="px-2 py-1 text-right font-mono">{formatReportAmount(total)}</td>
			</tr>
		</tfoot>
	</table>
</div>
