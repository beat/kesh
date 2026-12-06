<!-- Story 53-1a — remplaçant de test de `VatPurchaseAssistant` : un bouton qui rend un résultat fixe.
     Story 81-5a (revue de code P1, M-1) : un test peut poser d'autres lignes dans
     `globalThis.__vatAssistantStubLines` (l'insertion de l'assistant sur ses propres comptes). -->
<script lang="ts">
	let { onApply }: { onApply: (r: { lines: unknown[]; description: string }) => void } = $props();

	const PAR_DEFAUT = [
		{ accountId: 1, debit: '50.00', credit: '', projectId: null },
		{ accountId: 2, debit: '', credit: '50.00', projectId: null }
	];
</script>

<button
	type="button"
	data-testid="stub-vat-apply"
	onclick={() =>
		onApply({
			lines:
				(globalThis as { __vatAssistantStubLines?: unknown[] }).__vatAssistantStubLines ?? PAR_DEFAUT,
			description: 'Assistant'
		})}>apply</button
>
