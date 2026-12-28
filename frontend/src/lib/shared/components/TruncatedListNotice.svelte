<!--
@component
Dit qu'une liste de choix est coupée : « 20 résultats affichés sur 87 : … » (#998). Rien quand la liste
est entière, ou quand son `total` n'est pas connu.

`as="li"` à la fin d'une liste d'options (`role="presentation"` : ce n'est pas un choix), `p` ailleurs.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	type Props = {
		/** Le nombre d'éléments affichés. */
		shown: number;
		/** Le nombre d'éléments qui répondent à la recherche. */
		total: number | undefined;
		as?: 'li' | 'p';
		id?: string;
	};
	let { shown, total, as = 'p', id }: Props = $props();
</script>

{#if total !== undefined && total > shown}
	<svelte:element
		this={as}
		{id}
		role={as === 'li' ? 'presentation' : undefined}
		class="px-3 py-2 text-xs text-text-muted"
		data-testid="truncated-list-notice"
	>
		{i18nMsg(
			'common-list-truncated',
			'{ $shown } résultats affichés sur { $total } : précisez la recherche pour trouver les autres.',
			{ shown, total },
		)}
	</svelte:element>
{/if}
