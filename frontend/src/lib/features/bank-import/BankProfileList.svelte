<!--
  Story 8-2 T6 — Liste des profils CSV bancaires.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { LINK_UNDERLINE_CLASS } from '$lib/shared/navigation/link-class';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { notifyError } from '$lib/shared/utils/notify';
	import { Pagination } from '$lib/components/ui/pagination';
	import { listBankProfiles, deleteBankProfile } from './bank-profile.api';
	import type { BankProfile } from './bank-profile.types';

	interface Props {
		/** #2112 : rôle Comptable+ ; sans lui, pas de *Supprimer*, et *Voir* au lieu d'*Éditer* (#2177 ; le 403 du serveur fait foi). */
		canWrite: boolean;
	}

	let { canWrite }: Props = $props();

	let profiles = $state<BankProfile[]>([]);
	let isLoading = $state(true);
	let errorMessage = $state<string | null>(null);

	/** La taille d'une page (#2326) : la liste s'arrêtait au cinquantième profil sans le dire. */
	const PAGE_SIZE = 50;
	let total = $state(0);
	let offset = $state(0);
	// Jeton : seule la dernière lecture demandée pose son résultat.
	let seq = 0;

	/** Lit la page de rang `off`, qui ne remplace la page affichée qu'une fois lue. */
	async function readPage(off: number): Promise<void> {
		const mySeq = ++seq;
		let res;
		try {
			res = await listBankProfiles(off / PAGE_SIZE + 1, PAGE_SIZE);
		} catch (err) {
			// L'échec d'une lecture dépassée ne dit rien de la liste affichée.
			if (mySeq !== seq) return;
			throw err;
		}
		if (mySeq !== seq) return;
		// Des profils supprimés ont vidé la page : lire la dernière qui reste.
		const last = Math.floor((res.total - 1) / PAGE_SIZE) * PAGE_SIZE;
		if (res.items.length === 0 && res.total > 0 && last < off) return readPage(last);
		profiles = res.items;
		total = res.total;
		offset = off;
	}

	/** Change de page ; un refus se notifie et la page affichée reste. */
	async function goTo(off: number): Promise<void> {
		try {
			await readPage(off);
		} catch (err) {
			notifyError(errorMessageOf(err));
		}
	}

	async function load(): Promise<void> {
		isLoading = true;
		try {
			await readPage(0);
		} catch (err) {
			// Story 28-2 (#520) : le message du refus se suffit — un préfixe
			// en dur n'était ni traduit, ni exact pour une panne réseau.
			errorMessage = errorMessageOf(err);
		} finally {
			isLoading = false;
		}
	}

	async function handleDelete(id: number): Promise<void> {
		if (!confirm(i18nMsg('bank-import-profile-labels-confirm-delete', 'Supprimer ce profil ?'))) {
			return;
		}
		// Story 28-2 (C-28-2-20) : sans `try/catch`, un refus devenait un rejet
		// non géré et rien ne s'affichait. Une notification, et non
		// `errorMessage`, qui remplacerait toute la liste pour un refus ponctuel.
		try {
			await deleteBankProfile(id);
		} catch (err) {
			notifyError(errorMessageOf(err));
			return;
		}
		// Le profil est supprimé : sa ligne part tout de suite, que la relecture réussisse ou non.
		profiles = profiles.filter((p) => p.id !== id);
		total -= 1;
		try {
			await readPage(offset);
		} catch {
			notifyError(
				i18nMsg(
					'bank-import-profile-list-deleted-reread-failed',
					'Le profil est supprimé, mais la liste n’a pas pu être relue : rechargez la page.',
				),
			);
		}
	}

	$effect(() => {
		void load();
	});
</script>

<section data-testid="bank-import-profile-list">
	{#if isLoading}
		<p class="text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if errorMessage}
		<p class="text-error">{errorMessage}</p>
	{:else if profiles.length === 0 && total === 0}
		<p class="text-text-muted">
			{i18nMsg('bank-import-profile-labels-no-profiles', 'Aucun profil bancaire configuré.')}
		</p>
	{:else}
		<table class="w-full table-auto text-sm">
			<thead>
				<tr>
					<th class="text-left">{i18nMsg('bank-import-profile-labels-bank-name', 'Banque')}</th>
					<th class="text-left">{i18nMsg('bank-import-profile-labels-filename-pattern', 'Pattern')}</th>
					<th class="text-left">{i18nMsg('bank-import-profile-labels-encoding', 'Encodage')}</th>
					<th class="text-left">
						<!-- L'en-tête de la colonne d'actions était VIDE : `axe` le relève en
						     `empty-table-header`, un lecteur d'écran annonçant une colonne sans
						     nom. Le libellé est masqué visuellement mais lu — même patron que
						     `ReconciliationProposals.svelte:238`. -->
						<span class="sr-only">
							{i18nMsg('bank-import-profile-labels-actions', 'Actions')}
						</span>
					</th>
				</tr>
			</thead>
			<tbody>
				{#each profiles as profile (profile.id)}
					<tr data-testid="bank-import-profile-list-row">
						<td>{profile.bankName}</td>
						<td><code>{profile.filenamePattern ?? '—'}</code></td>
						<td>{profile.encoding ?? 'auto'}</td>
						<td>
							<a
								href="/bank-import/profiles/{profile.id}"
								class={LINK_UNDERLINE_CLASS}
								data-testid="bank-import-profile-edit-link"
							>
								{canWrite
									? i18nMsg('bank-import-profile-labels-edit', 'Éditer')
									: i18nMsg('bank-import-profile-labels-view', 'Voir')}
							</a>
							{#if canWrite}
								<button
									type="button"
									onclick={() => handleDelete(profile.id)}
									data-testid="bank-import-profile-delete-button"
									class="ml-2 text-error"
								>
									{i18nMsg('bank-import-profile-labels-delete', 'Supprimer')}
								</button>
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
		<Pagination
			{total}
			{offset}
			limit={PAGE_SIZE}
			count={total > 1
				? i18nMsg('bank-import-profile-list-count-other', '{ $count } profils', { count: total })
				: i18nMsg('bank-import-profile-list-count-one', '{ $count } profil', { count: total })}
			onoffset={(o) => void goTo(o)}
			data-testid="bank-profiles"
		/>
	{/if}
</section>
