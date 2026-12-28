<!--
  #1774 — le motif qui empêche une annulation, affiché à la place du bouton. Quand il porte sur un
  compte (archivé ou gelé), son numéro ouvre le plan comptable sur la ligne de ce compte, là où il se
  réactive ou se dégèle ; tout autre motif reste un texte.
-->
<script lang="ts" generics="C extends string">
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';

	let {
		code,
		label,
		message,
	}: {
		code: C;
		/** Ce que le serveur nomme : ici, le numéro du compte ; sinon une borne ou une période. */
		label: string | null;
		/** Le texte du motif pour une étiquette (`null` : sans elle). */
		message: (code: C, label: string | null) => string;
	} = $props();

	const compte = $derived(code === 'ACCOUNT_ARCHIVED' || code === 'ACCOUNT_FROZEN' ? label : null);
</script>

{#if compte}{message(code, null)} (<a class={LINK_CLASS} href="/accounts?account={encodeURIComponent(compte)}">{compte}</a>){:else}{message(code, label)}{/if}
