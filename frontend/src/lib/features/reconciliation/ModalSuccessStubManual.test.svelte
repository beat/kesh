<!--
  Story 34-4, revue P1 (E1-3) — enveloppe de `ModalSuccessStub` qui la marque `data-modal="manual"` :
  `ReconciliationProposals.test.ts` distingue ainsi les trois modales remplacées.

  F1 de la relecture de l'Epic 125 : le bouton « fermer puis périmée » rejoue la fermeture après une issue
  inconnue, comme `ModalSuccessStubLink`.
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

<ModalSuccessStub {open} {onSuccess} {onOpenChange} {bankLedgerAccountId} modal="manual" />
{#if open}
	<button
		type="button"
		data-testid="stub-manual-close-then-stale"
		onclick={() => {
			onOpenChange?.(false);
			onStale?.();
		}}>fermer puis périmée</button
	>
{/if}
