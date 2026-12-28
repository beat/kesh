<!--
@component
Dit qu'une liste de choix est coupée : « 20 résultats affichés sur 87 : … » (#998). Rien quand la liste
est entière, ou quand son `total` n'est pas connu.

À poser **sous** la zone qui défile, non dedans : la phrase se lit dès l'ouverture. L'`id` sert à
l'`aria-describedby` du champ, pour que le lecteur d'écran la dise aussi.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	type Props = {
		/** Le nombre d'éléments affichés. */
		shown: number;
		/** Le nombre d'éléments qui répondent à la recherche. */
		total: number | undefined;
		id: string;
	};
	let { shown, total, id }: Props = $props();
</script>

{#if total !== undefined && total > shown}
	<p {id} class="border-t border-border px-3 py-2 text-xs text-text-muted" data-testid="truncated-list-notice">
		{i18nMsg(
			'common-list-truncated',
			'{ $shown } résultats affichés sur { $total } : précisez la recherche pour trouver les autres.',
			{ shown, total },
		)}
	</p>
{/if}
