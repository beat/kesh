<script lang="ts">
	/**
	 * Story 81-5b (AC-1) — le champ « Code TVA par défaut » du dialogue d'un compte, en
	 * création et en modification (patron d'`AccountMirrorField`) : un `<select>` **natif**,
	 * l'option *Aucun* et les codes de `vatDefaultOptions` (actifs, plus le code inactif du
	 * compte ouvert, qui reste choisi). Désactivé, avec une phrase, quand le rôle choisi est
	 * un rôle de TVA : la valeur est alors vidée, et un retour à un autre rôle ne la restaure
	 * pas (C-5-28).
	 *
	 * Le parent ne le rend que si le champ est affiché (`vatDefaultShown`) ; un refus du
	 * serveur s'affiche au pied du formulaire, non ici (le refus ne nomme pas de champ
	 * structuré).
	 */
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { codeLabel } from '$lib/features/vat-codes/vat-codes-labels';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { vatDefaultOptions } from './vat-default';

	interface Props {
		/** La valeur du `<select>` : `''` pour « Aucun », l'identifiant en texte sinon. */
		value: string;
		/** Tous les codes de la société, actifs et inactifs. */
		codes: VatCodeResponse[];
		/** Le défaut du compte ouvert, `null` à la création ou sans défaut. */
		current: number | null;
		/** Rôle de TVA choisi : le champ est désactivé et vidé. */
		disabled: boolean;
		/** Préfixe des `id` et `data-testid` (`account-create` / `account-edit`). */
		idPrefix: string;
	}

	let { value = $bindable(), codes, current, disabled, idPrefix }: Props = $props();

	let options = $derived(vatDefaultOptions(codes, current));

	// Un rôle de TVA vide le champ (le compte de TVA ne porte jamais de défaut, conception
	// § 1.2) ; le serveur juge l'état résultant, rôle et `null` ensemble.
	$effect(() => {
		if (disabled && value !== '') value = '';
	});

	const SELECT_CLASS =
		'mt-1 w-full rounded-md border border-border bg-white px-3 py-2 text-sm disabled:bg-surface-alt disabled:text-text-muted';
</script>

<div>
	<label for="{idPrefix}-vat-default" class="text-sm font-medium text-text">
		{i18nMsg('accounts-vat-default-label', 'Code TVA par défaut')}
	</label>
	<select
		id="{idPrefix}-vat-default"
		class={SELECT_CLASS}
		bind:value
		{disabled}
		aria-describedby={disabled ? `${idPrefix}-vat-default-hint` : undefined}
		data-testid="{idPrefix}-dialog-vat-default"
	>
		<option value="">{i18nMsg('accounts-vat-default-none', 'Aucun')}</option>
		{#each options as c (c.id)}
			<option value={String(c.id)}>{c.code} — {codeLabel(c)}</option>
		{/each}
	</select>
	{#if disabled}
		<p
			id="{idPrefix}-vat-default-hint"
			class="mt-1 text-xs text-text-muted"
			data-testid="{idPrefix}-dialog-vat-default-hint"
		>
			{i18nMsg('accounts-vat-default-vat-account-hint', 'Un compte de TVA ne porte pas de code TVA par défaut.')}
		</p>
	{/if}
</div>
