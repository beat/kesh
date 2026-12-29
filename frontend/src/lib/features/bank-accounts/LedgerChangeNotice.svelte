<!--
  #827 — changer le compte du grand livre d'un compte bancaire : Kesh ne garde pas
  l'ancien, donc ce qui y est passé ne se retrouve plus à la réconciliation. L'avis
  s'affiche dès qu'un autre choix (« Non configuré » compris) remplace le compte
  enregistré. Il ne bloque rien.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	interface Props {
		/** Le compte enregistré ; `null` : aucun, rien à dire. */
		stored: number | null;
		/** Le compte choisi. */
		selected: number | null;
	}

	let { stored, selected }: Props = $props();
</script>

<!-- La région vive existe dès l'ouverture, vide ; seul son contenu apparaît. -->
<div role="status">
	{#if stored !== null && selected !== stored}
		<p
			class="mt-1 rounded border border-warning bg-warning-soft p-2 text-xs text-text"
			data-testid="ledger-change-notice"
		>
			{i18nMsg(
				'bank-accounts-ledger-change-notice',
				'Les paiements déjà passés sur l’ancien compte ne seront plus proposés à la réconciliation. Rapprochez d’abord les transactions en attente de ce compte bancaire.',
			)}
		</p>
	{/if}
</div>
