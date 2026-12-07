<!--
  Story 82-3c (AC-1, AC-1 bis, AC-5, AC-6) — l'écran « Recoder la TVA des écritures » : une
  **coque à onglets** qui tient la période (partagée), les codes par date (`CodesParDate`), la
  méthode de chaque année (`getVatSettings`, lue une fois), le dialogue d'accusé et le compte
  rendu, et rend l'onglet choisi dans l'URL (`?vue=`, `lignes` par défaut ; une valeur inconnue
  y retombe). La barre d'onglets ne s'affiche qu'à partir de deux onglets (C-82-3c-9) :
  82-4b y ajoute le sien par la table `onglets`.

  Après toute application, la coque **vide les résultats des autres onglets** (page et compte
  rendu) : un onglet ne montre jamais des lignes que l'autre vient de changer.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import type { VatYear } from '$lib/features/vat-settings/vat-settings.types';
	import type { VatMethod } from '$lib/features/vat-codes/vat-codes.types';
	import { CodesParDate } from './vat-recoding-codes.svelte';
	import {
		accuseDuRejeu,
		construireRapport,
		cumulerRapports,
		envoyerLots,
		type Rapport,
		type RefusRapporte,
	} from './vat-recoding-envoi';
	import type { ContexteRecodage, DemandeApplication, LibellesRapport, Onglet, Periode } from './vat-recoding-ecran';
	import VatRecodingAcknowledgeDialog from './VatRecodingAcknowledgeDialog.svelte';
	import VatRecodingReport from './VatRecodingReport.svelte';
	import VatRecodingLinesTab from './VatRecodingLinesTab.svelte';
	import VatPairingTab from './VatPairingTab.svelte';

	interface Props {
		/** Les onglets ; par défaut « Lignes sans code » et « Lignes de TVA à apparier » (82-4b). */
		onglets?: Onglet[];
	}

	const ONGLETS: Onglet[] = [
		{
			id: 'lignes',
			libelle: () => i18nMsg('vat-recoding-tab-lines', 'Lignes sans code'),
			composant: VatRecodingLinesTab,
		},
		// Story 82-4b (AC-1) — le second onglet, `?vue=appariement`.
		{
			id: 'appariement',
			libelle: () => i18nMsg('vat-recoding-pairing-tab', 'Lignes de TVA à apparier'),
			composant: VatPairingTab,
		},
	];

	let { onglets = ONGLETS }: Props = $props();

	// ── Période partagée : l'année civile en cours (C-82-3c-6) ─────────────────────────
	const annee = todayInZurich().slice(0, 4);
	const periode = $state<Periode>({ from: `${annee}-01-01`, to: `${annee}-12-31` });

	// ── Codes par date et méthode de l'année (C-82-3c-14, C-82-3c-15) ──────────────────
	const codes = new CodesParDate();
	let annees = $state<VatYear[]>([]);
	let reglagesLus = $state(false);

	onMount(() => {
		getVatSettings()
			.then((s) => (annees = s.years))
			.catch(() => (annees = []))
			.finally(() => (reglagesLus = true));
	});

	function methodeALaDate(date: string): VatMethod | null {
		const an = Number(date.slice(0, 4));
		return annees.find((y) => y.year === an)?.method ?? null;
	}

	// ── Onglet courant ─────────────────────────────────────────────────────────────────
	const actif = $derived.by(() => {
		const vue = page.url.searchParams.get('vue');
		return onglets.find((o) => o.id === vue) ?? onglets[0];
	});

	function choisir(o: Onglet) {
		const url = new URL(page.url);
		url.searchParams.set('vue', o.id);
		void goto(url, { noScroll: true, keepFocus: true });
	}

	function clavierOnglets(e: KeyboardEvent) {
		if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
		e.preventDefault();
		const i = onglets.findIndex((o) => o.id === actif.id);
		const j = (i + (e.key === 'ArrowRight' ? 1 : onglets.length - 1)) % onglets.length;
		choisir(onglets[j]);
		document.getElementById(`vat-recoding-tab-${onglets[j].id}`)?.focus();
	}

	// ── Envoi, accusé, compte rendu ────────────────────────────────────────────────────
	let envoiEnCours = $state(false);
	/** Le compte rendu de chaque onglet ; celui des autres est vidé après une application. */
	let rapports = $state<Record<string, { rapport: Rapport; libelles: LibellesRapport } | null>>({});
	/** Jeton de remise de chaque onglet : il change quand la coque vide ses résultats. */
	let remises = $state<Record<string, number>>({});
	/** La dernière demande de chaque onglet : son corps conservé sert au rejeu (C-82-3c-4). */
	const demandes = new Map<string, DemandeApplication>();

	type Dialogue = {
		nombre: number;
		borne: string | null;
		du: string | null;
		au: string | null;
		exercices: string[];
		repondre: (ok: boolean) => void;
	};
	let dialogue = $state<Dialogue | null>(null);

	function confirmer(d: Omit<Dialogue, 'repondre'>): Promise<boolean> {
		return new Promise((resolve) => {
			dialogue = {
				...d,
				repondre: (ok) => {
					dialogue = null;
					resolve(ok);
				},
			};
		});
	}

	/** Vide les résultats des onglets autres que `onglet`. */
	function viderLesAutres(onglet: string) {
		for (const o of onglets) {
			if (o.id === onglet) continue;
			rapports[o.id] = null;
			remises[o.id] = (remises[o.id] ?? 0) + 1;
		}
	}

	/**
	 * Envoie `lots` et pose le compte rendu ; `cumul` (rejeu) : le compte rendu de l'envoi que
	 * le rejeu complète et les écritures rejouées — le résultat s'y cumule (C-82-3c-27).
	 */
	async function executer(
		onglet: string,
		demande: DemandeApplication,
		lots: DemandeApplication['lots'],
		cumul?: { precedent: Rapport; rejouees: ReadonlySet<number> },
	) {
		envoiEnCours = true;
		try {
			const res = await envoyerLots(lots, demande.envoyer);
			const rapport = construireRapport(res, demande.info, demande.avertir);
			rapports[onglet] = {
				rapport: cumul ? cumulerRapports(cumul.precedent, rapport, cumul.rejouees) : rapport,
				libelles: demande.libelles,
			};
			viderLesAutres(onglet);
			await demande.relire();
		} finally {
			envoiEnCours = false;
		}
	}

	async function appliquer(onglet: string, demande: DemandeApplication): Promise<void> {
		if (envoiEnCours) return;
		let accuse = false;
		if (demande.accuse !== null) {
			const a = demande.accuse;
			accuse = await confirmer({ nombre: a.nombre, borne: a.borne, du: a.du, au: a.au, exercices: [] });
			if (!accuse) return;
		}
		demandes.set(onglet, demande);
		rapports[onglet] = null;
		await executer(
			onglet,
			demande,
			demande.lots.map((l) => ({ ...l, acknowledgeClosedPeriods: accuse })),
		);
	}

	/** Rejoue, avec l'accusé, les seules écritures refusées faute d'accusé, corps conservé. */
	async function rejouer(onglet: string) {
		const demande = demandes.get(onglet);
		const rapport = rapports[onglet]?.rapport;
		if (!demande || !rapport || envoiEnCours) return;
		const refus: RefusRapporte[] = rapport.refusees.filter((r) => r.rejouable);
		const ids = new Set(refus.map((r) => r.entryId));
		const dates = refus.map((r) => demande.info(r.entryId)?.date).filter((d): d is string => !!d).sort();
		const { exercices, borne } = accuseDuRejeu(refus);
		const ok = await confirmer({
			nombre: refus.length,
			borne,
			du: dates[0] ?? null,
			au: dates[dates.length - 1] ?? null,
			exercices,
		});
		if (!ok) return;
		const lots = demande.lots
			.map((l) => ({ entries: l.entries.filter((e) => ids.has(e.entryId)), acknowledgeClosedPeriods: true }))
			.filter((l) => l.entries.length > 0);
		await executer(onglet, demande, lots, { precedent: rapport, rejouees: ids });
	}

	const ctx: ContexteRecodage = {
		periode,
		codes,
		methodeALaDate,
		get reglagesLus() {
			return reglagesLus;
		},
		get envoiEnCours() {
			return envoiEnCours;
		},
		appliquer,
	};

	const montrerBarre = $derived(onglets.length >= 2);
	const rapportActif = $derived(rapports[actif.id] ?? null);
</script>

<div class="space-y-4" data-testid="vat-recoding-screen">
	<h1 class="text-2xl font-semibold">{i18nMsg('vat-recoding-title', 'Recoder la TVA des écritures')}</h1>

	{#if montrerBarre}
		<div role="tablist" class="flex gap-2 border-b" data-testid="vat-recoding-tabs">
			{#each onglets as o (o.id)}
				<button
					type="button"
					role="tab"
					id="vat-recoding-tab-{o.id}"
					aria-selected={o.id === actif.id}
					aria-controls="vat-recoding-panel-{o.id}"
					tabindex={o.id === actif.id ? 0 : -1}
					class={[
						'-mb-px border-b-2 px-3 py-2 text-sm',
						o.id === actif.id ? 'border-primary font-medium' : 'border-transparent',
					]}
					onclick={() => choisir(o)}
					onkeydown={clavierOnglets}
					data-testid="vat-recoding-tab-{o.id}"
				>
					{o.libelle()}
				</button>
			{/each}
		</div>
	{/if}

	<!-- Chaque onglet reste monté (sa page et sa sélection survivent au changement d'onglet) ;
	     seul l'actif est visible. -->
	{#each onglets as o (o.id)}
		<div
			id="vat-recoding-panel-{o.id}"
			role={montrerBarre ? 'tabpanel' : undefined}
			aria-labelledby={montrerBarre ? `vat-recoding-tab-${o.id}` : undefined}
			hidden={o.id !== actif.id}
			data-testid="vat-recoding-panel-{o.id}"
		>
			<o.composant {ctx} remise={remises[o.id] ?? 0} />
		</div>
	{/each}

	<!-- Région vivante toujours montée : le compte rendu qui y apparaît est annoncé (une
	     région insérée déjà remplie ne l'est en général pas). -->
	<div role="status" aria-live="polite" data-testid="vat-recoding-report-live">
		{#if rapportActif}
			<VatRecodingReport
				rapport={rapportActif.rapport}
				libelles={rapportActif.libelles}
				enCours={envoiEnCours}
				onRejouer={() => rejouer(actif.id)}
			/>
		{/if}
	</div>
</div>

{#if dialogue}
	<VatRecodingAcknowledgeDialog
		nombre={dialogue.nombre}
		borne={dialogue.borne}
		du={dialogue.du}
		au={dialogue.au}
		exercices={dialogue.exercices}
		onConfirmer={() => dialogue?.repondre(true)}
		onAnnuler={() => dialogue?.repondre(false)}
	/>
{/if}
