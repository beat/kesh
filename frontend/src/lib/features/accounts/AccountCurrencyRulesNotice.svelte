<!--
  #1484 — un compte que désigne une règle d'affectation peut recevoir une devise, ou en
  changer. La règle ne sert alors plus qu'aux transactions de cette devise (elle se rejuge
  à la revue et à l'acceptation) : l'écran le dit, règles nommées. Il ne bloque rien.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { names } from './account-usage-lines';
	import { rulesUsing } from './account-usages';

	interface Props {
		accountId: number;
		/** La devise enregistrée ; vide : CHF. */
		stored: string;
		/** La devise choisie ; vide : CHF. */
		selected: string;
	}

	let { accountId, stored, selected }: Props = $props();

	/** Les règles du compte ; `null` : pas encore lues ; `'unread'` : lecture en échec. */
	let rules = $state<string[] | 'unread' | null>(null);
	const posed = $derived(selected !== '' && selected !== stored);

	$effect(() => {
		if (!posed) return;
		const id = accountId;
		let current = true;
		rules = null;
		rulesUsing(id).then(
			(found) => {
				if (current) rules = found;
			},
			() => {
				if (current) rules = 'unread';
			},
		);
		return () => {
			current = false;
		};
	});

	const text = $derived.by(() => {
		if (!posed || rules === null) return '';
		if (rules === 'unread') {
			return i18nMsg(
				'accounts-currency-rules-unread',
				'Kesh n’a pas pu lire les règles d’affectation. Celles qui désignent ce compte ne serviront plus qu’aux transactions en { $currency }.',
				{ currency: selected },
			);
		}
		if (rules.length === 0) return '';
		return i18nMsg(
			'accounts-currency-rules-notice',
			'Règles d’affectation qui désignent ce compte : { $names }. Elles ne serviront plus qu’aux transactions en { $currency }.',
			{ names: names(rules), currency: selected },
		);
	});
</script>

<!-- La région vive existe d'abord, vide ; seul son contenu apparaît. -->
<div role="status">
	{#if text}
		<p
			class="rounded border border-warning bg-warning-soft p-2 text-xs text-text"
			data-testid="account-currency-rules-notice"
		>
			{text}
		</p>
	{/if}
</div>
