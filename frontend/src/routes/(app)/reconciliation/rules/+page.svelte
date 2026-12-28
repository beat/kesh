<!--
  Story 8-5b FR47 — Page /reconciliation/rules : CRUD règles d'affectation.
-->
<script lang="ts">
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { Pagination } from '$lib/components/ui/pagination';
	import { onMount } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { Button } from '$lib/components/ui/button';
	import RulesList from '$lib/features/reconciliation/rules/RulesList.svelte';
	import RuleFormModal from '$lib/features/reconciliation/rules/RuleFormModal.svelte';
	import { listRules } from '$lib/features/reconciliation/rules/rules.api';
	import type { ReconciliationRule } from '$lib/features/reconciliation/rules/rules.types';

	// #2111 : ces mutations sont Comptable+ ; le masquage ne protège rien, le 403 du serveur fait foi.
	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	let rules = $state<ReconciliationRule[]>([]);
	// fx-filtre-comptes : exempté — passe les comptes à `RuleFormModal`, qui les propose
	// tous (la devise se juge à l'application de la règle), et à `RulesList` (libellés).
	let accounts = $state<AccountResponse[]>([]);
	let loading = $state(true);
	/** Le dernier refus de lecture des règles. */
	let loadError = $state<string | null>(null);
	/** L'échec de lecture des comptes, effacé seulement par leur lecture réussie : une page de règles ne les relit pas. */
	let accountsError = $state<string | null>(null);
	/**
	 * La page affichée est peut-être périmée : une relecture a été demandée, et aucune page n'est lue
	 * depuis. Une page suivante refusée n'y change rien.
	 */
	let rulesStale = $state(true);
	let showForm = $state(false);
	let editingRule = $state<ReconciliationRule | null>(null);

	/** La taille d'une page (#2327) : la liste s'arrêtait à la deux centième règle sans le dire. */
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
			res = await listRules(off / PAGE_SIZE + 1, PAGE_SIZE);
		} catch (err) {
			// L'échec d'une lecture dépassée ne dit rien de la liste affichée.
			if (mySeq !== seq) return;
			throw err;
		}
		if (mySeq !== seq) return;
		// La page demandée n'existe plus : lire la dernière qui reste.
		const last = Math.floor((res.total - 1) / PAGE_SIZE) * PAGE_SIZE;
		if (res.items.length === 0 && res.total > 0 && last < off) return readPage(last);
		rules = res.items;
		total = res.total;
		offset = off;
		rulesStale = false;
	}

	/** Change de page, la liste restant affichée ; un refus se dit au-dessus d'elle. */
	async function goTo(off: number): Promise<void> {
		loadError = null;
		try {
			await readPage(off);
		} catch (e: unknown) {
			loadError = errorMessageOf(e);
		}
	}

	/**
	 * La règle est archivée, désactivée ou réactivée : son état neuf se montre tout de suite, que la
	 * relecture réussisse ou non. La version est celle que le geste pose ; relue ensuite.
	 */
	async function handleActiveChanged(rule: ReconciliationRule, active: boolean): Promise<void> {
		rules = rules.map((r) => (r.id === rule.id ? { ...r, active, version: r.version + 1 } : r));
		rulesStale = true;
		loadError = null;
		try {
			await readPage(offset);
		} catch {
			loadError = active
				? i18nMsg(
						'reconciliation-rules-reactivated-reread-failed',
						'La règle est de nouveau active, mais la liste n’a pas pu être relue : rechargez la page.',
					)
				: i18nMsg(
						'reconciliation-rules-archived-reread-failed',
						'La règle est archivée, mais la liste n’a pas pu être relue : rechargez la page.',
					);
		}
	}

	async function loadAll() {
		loading = true;
		rulesStale = true;
		await Promise.all([goTo(offset), loadAccounts()]);
		loading = false;
	}

	async function loadAccounts(): Promise<void> {
		try {
			accounts = await fetchAccounts();
			accountsError = null;
		} catch (e: unknown) {
			accountsError = errorMessageOf(e);
		}
	}

	onMount(loadAll);

	function handleCreate() {
		editingRule = null;
		showForm = true;
	}

	function handleEdit(rule: ReconciliationRule) {
		editingRule = rule;
		showForm = true;
	}

	function handleSuccess() {
		showForm = false;
		editingRule = null;
		loadAll();
	}

	function handleCancel() {
		// #1373 : après un refus de version ou une réponse perdue, la règle rouverte doit être la règle relue.
		const modification = editingRule !== null;
		showForm = false;
		editingRule = null;
		if (modification) void loadAll();
	}
</script>

<svelte:head>
	<title
		>{i18nMsg('reconciliation-rules-page-title', "Règles d'affectation")} — Kesh</title
	>
</svelte:head>

<div class="space-y-4 p-6">
	<header class="flex items-center justify-between">
		<h1 class="text-xl font-bold">
			{i18nMsg('reconciliation-rules-page-title', "Règles d'affectation")}
		</h1>
		{#if canWrite && !showForm}
			<button
				type="button"
				class="rounded bg-primary px-3 py-2 text-sm text-white"
				onclick={handleCreate}
				data-testid="rules-create-button"
			>
				{i18nMsg('reconciliation-rules-actions-new', 'Nouvelle règle')}
			</button>
		{/if}
	</header>

	{#if loadError ?? accountsError}
		<div class="flex items-center gap-3">
			<p class="text-error" data-testid="rules-page-error">{loadError ?? accountsError}</p>
			<Button variant="outline" size="sm" onclick={loadAll} data-testid="rules-retry">
				{i18nMsg('reconciliation-retry', 'Réessayer')}
			</Button>
		</div>
	{/if}

	{#if showForm}
		<RuleFormModal
			rule={editingRule}
			{accounts}
			onSuccess={handleSuccess}
			onCancel={handleCancel}
		/>
	{/if}

	<!-- #1373 : pendant une relecture, la liste reste, avec le motif d'un refus. -->
	{#if loading && rules.length === 0}
		<p class="text-text-muted">
			{i18nMsg('reconciliation-rules-loading', 'Chargement…')}
		</p>
	{:else}
		<RulesList {rules} {accounts} {canWrite} stale={loading || rulesStale || accountsError !== null} onEdit={handleEdit} onRefresh={loadAll} onActiveChanged={handleActiveChanged} />
		{#if rules.length > 0}
			<Pagination
				{total}
				{offset}
				limit={PAGE_SIZE}
				count={total > 1
					? i18nMsg('reconciliation-rules-count-other', '{ $count } règles', { count: total })
					: i18nMsg('reconciliation-rules-count-one', '{ $count } règle', { count: total })}
				onoffset={(o) => void goTo(o)}
				data-testid="rules"
			/>
		{/if}
	{/if}
</div>
