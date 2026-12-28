<!--
  Story 123-1 (#2321) — l'écran d'un onglet qui quitte Kesh : « Se déconnecter », session fermée
  pour inactivité, ou fermée depuis un autre onglet. Le layout racine le met à la place de toute
  la page : plus aucune donnée comptable, plus aucune saisie possible. Il ne charge rien : il
  doit s'afficher même si le serveur est entièrement muet.

  `pointer-events-auto` : un menu ou un dialogue fermé avec la page peut laisser
  `pointer-events: none` sur `<body>` un instant.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
</script>

<svelte:head>
	<!-- Le titre de la page quittée peut nommer un client ou une facture. -->
	<title>Kesh</title>
</svelte:head>

<main
	class="pointer-events-auto flex min-h-screen flex-col items-center justify-center gap-4 p-8 text-center"
	data-testid="logout-screen"
	data-state={authState.leaving}
>
	<div class="flex max-w-md flex-col gap-2" role="status">
		{#if authState.leaving === 'unconfirmed'}
			<p data-testid="logout-screen-unconfirmed">
				{i18nMsg(
					'login-logout-unconfirmed',
					"Le serveur n'a pas confirmé la déconnexion : votre session peut être encore ouverte dans ce navigateur. Reconnectez-vous, puis déconnectez-vous de nouveau.",
				)}
			</p>
		{:else if authState.leaving === 'idle' && authState.idleMinutes === 1}
			<p>{i18nMsg('login-session-idle-one', "Session fermée après 1 minute d'inactivité.")}</p>
		{:else if authState.leaving === 'idle' && authState.idleMinutes !== null}
			<p>
				{i18nMsg('login-session-idle', "Session fermée après { $minutes } minutes d'inactivité.", {
					minutes: authState.idleMinutes,
				})}
			</p>
		{:else if authState.leaving === 'confirmed'}
			<p>{i18nMsg('logout-session-closed', 'Votre session est fermée.')}</p>
		{:else}
			<!-- Rien ne prouve encore que la session est fermée. -->
			<p>{i18nMsg('logout-in-progress', 'Déconnexion en cours…')}</p>
		{/if}
	</div>
	{#if authState.leaving !== 'waiting'}
		<div class="flex flex-wrap justify-center gap-2">
			{#if authState.canRetryLogout}
				<Button onclick={() => authState.logoutAndLeave()} data-testid="logout-screen-retry">
					{i18nMsg('logout-retry', 'Réessayer')}
				</Button>
			{/if}
			<Button
				variant="outline"
				onclick={() => window.location.replace(authState.leaveUrl)}
				data-testid="logout-screen-login"
			>
				{i18nMsg('logout-open-login', 'Ouvrir la page de connexion')}
			</Button>
		</div>
	{/if}
</main>
