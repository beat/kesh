<!--
@component
L'avis du dialogue de modification (#1047) : le type choisi ne convient plus à un réglage de
facturation qui désigne ce compte. Il informe et ne bloque rien. Les réglages ne sont lus qu'au
premier changement de type.
-->
<script lang="ts">
	import { Notice } from '$lib/components/ui/notice';
	import { getInvoiceSettings } from '$lib/features/invoices/invoices.api';
	import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { AccountResponse, AccountType } from './accounts.types';
	import { settingsRefusingType } from './designated-types';

	interface Props {
		account: AccountResponse;
		/** Le type choisi dans le formulaire. */
		type: AccountType;
		/** Le libellé d'un réglage, celui de l'écran des paramètres. */
		settingLabel: (code: string) => string;
	}
	let { account, type, settingLabel }: Props = $props();

	let settings = $state<InvoiceSettingsResponse | null>(null);
	let failed = $state(false);
	let asked = false;
	let changed = $derived(type !== account.accountType);
	let refusing = $derived(
		settings && changed ? settingsRefusingType(settings, account.id, type) : [],
	);

	$effect(() => {
		if (!changed || asked) return;
		asked = true;
		getInvoiceSettings().then(
			(s) => (settings = s),
			() => (failed = true),
		);
	});
</script>

{#if refusing.length > 0}
	<Notice tone="attention" data-testid="account-retype-designated">
		{i18nMsg(
			'accounts-retype-designated',
			'Les paramètres de facturation désignent ce compte : { $settings }. Avec ce type, Kesh peut refuser les pièces et les règlements qui l’emploient. Désignez-y un autre compte, ou gardez le type.',
			{ settings: refusing.map(settingLabel).join(', ') },
		)}
	</Notice>
{:else if failed && changed}
	<p class="text-sm text-text-muted" role="status" data-testid="account-retype-unknown">
		{i18nMsg('accounts-retype-unknown', "Kesh n'a pas pu lire les paramètres de facturation : ils désignent peut-être ce compte.")}
	</p>
{/if}
