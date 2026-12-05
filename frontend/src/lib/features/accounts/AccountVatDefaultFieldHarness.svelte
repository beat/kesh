<script lang="ts">
	/**
	 * Banc de test de `AccountVatDefaultField` (Story 81-5b) : lie `value` comme le fait la
	 * page et expose un bouton qui bascule `disabled` (rôle de TVA choisi). Non utilisé en
	 * production.
	 */
	import AccountVatDefaultField from './AccountVatDefaultField.svelte';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

	let {
		codes,
		current = null,
		initial = '',
	}: { codes: VatCodeResponse[]; current?: number | null; initial?: string } = $props();
	// svelte-ignore state_referenced_locally
	let value = $state(initial);
	let disabled = $state(false);
</script>

<AccountVatDefaultField bind:value {codes} {current} {disabled} idPrefix="h" />
<output data-testid="h-state">{value}</output>
<button type="button" data-testid="h-vat-role" onclick={() => (disabled = !disabled)}>rôle</button>
