<!--
  Story 34-4, revue P1 (E1-3) — enveloppe de `ModalSuccessStub` qui la marque `data-modal="link"` :
  `ReconciliationProposals.test.ts` distingue ainsi les trois modales remplacées.

  #839 : `stub-link-close-then-stale` rejoue la fermeture sur une ligne périmée, dans l'ordre de la
  modale (`onOpenChange(false); onStale();`).
-->
<script lang="ts">
	import ModalSuccessStub from './ModalSuccessStub.test.svelte';

	type Props = {
		open: boolean;
		onSuccess: () => void;
		onOpenChange?: (v: boolean) => void;
		onStale?: () => void;
		bankLedgerAccountId?: number | null;
	};
	let { open, onSuccess, onOpenChange, onStale, bankLedgerAccountId }: Props = $props();
</script>

<ModalSuccessStub {open} {onSuccess} {onOpenChange} {bankLedgerAccountId} modal="link" />
{#if open}
	<button
		type="button"
		data-testid="stub-link-close-then-stale"
		onclick={() => {
			onOpenChange?.(false);
			onStale?.();
		}}>fermer puis périmée</button
	>
{/if}
