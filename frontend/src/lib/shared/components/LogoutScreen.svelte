<!--
  Story 123-1 (#2321) — l'écran de « Se déconnecter ». Le layout racine le met à la place de
  toute la page dès le clic : plus aucune donnée comptable, plus aucune saisie possible. Il
  attend la réponse du serveur, puis dit si elle n'est pas venue. Il ne charge rien : il doit
  s'afficher même si le serveur est entièrement muet.

  `pointer-events-auto` : un menu ou un dialogue fermé avec la page peut laisser
  `pointer-events: none` sur `<body>` un instant.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { LOGOUT_UNCONFIRMED_URL } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	let { unconfirmed }: { unconfirmed: boolean } = $props();
</script>

<svelte:head>
	<!-- Le titre de la page quittée peut nommer un client ou une facture. -->
	<title>Kesh</title>
</svelte:head>

<main
	class="pointer-events-auto flex min-h-screen flex-col items-center justify-center gap-4 p-8 text-center"
	data-testid="logout-screen"
>
	<p class="max-w-md" role="status">
		{#if unconfirmed}
			<span data-testid="logout-screen-unconfirmed">
				{i18nMsg(
					'login-logout-unconfirmed',
					"Le serveur n'a pas confirmé la déconnexion : votre session peut être encore ouverte dans ce navigateur. Reconnectez-vous, puis déconnectez-vous de nouveau.",
				)}
			</span>
		{:else}
			{i18nMsg('logout-in-progress', 'Déconnexion en cours…')}
		{/if}
	</p>
	{#if unconfirmed}
		<Button
			variant="outline"
			onclick={() => window.location.replace(LOGOUT_UNCONFIRMED_URL)}
			data-testid="logout-screen-login"
		>
			{i18nMsg('logout-open-login', 'Ouvrir la page de connexion')}
		</Button>
	{/if}
</main>
