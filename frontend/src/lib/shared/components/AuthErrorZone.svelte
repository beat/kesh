<!--
@component
La zone d'erreur des écrans d'avant la connexion (connexion, installation, mot de passe oublié,
nouveau mot de passe ; #1528). Toujours dans la page, même vide : `aria-live` n'annonce que ce qui
change dans une zone déjà là. `icon` : `alert`, `rate` ou `network` ; toute autre valeur donne la croix.
-->
<script lang="ts">
	import { AlertTriangle, Clock, WifiOff, XCircle } from '@lucide/svelte';

	type Props = { id: string; message: string; icon: string | null; testId?: string };
	let { id, message, icon, testId }: Props = $props();

	const Icone = $derived(
		icon === 'alert' ? AlertTriangle : icon === 'rate' ? Clock : icon === 'network' ? WifiOff : XCircle,
	);
</script>

<div
	{id}
	class="rounded-md text-sm {message
		? 'mb-4 flex items-center gap-2 border border-error/30 bg-error/5 p-3 text-error'
		: ''}"
	role="alert"
	aria-live="polite"
>
	{#if message}
		<Icone class="h-4 w-4 flex-shrink-0" aria-hidden="true" />
		<span data-testid={testId}>{message}</span>
	{/if}
</div>
