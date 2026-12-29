<!--
  ContactPicker (Story 5.1) : combobox cherchable de contacts actifs.
  Implémentation simple (input + dropdown positionné), debounce 300ms.

  Story v0190-correction (#1162) : le champ ne montre jamais un client autre
  que celui que le parent enregistrera. Le texte tapé est un BROUILLON, jeté au
  départ du champ ; *Entrée* ne laisse partir le formulaire englobant que sur un
  champ non touché ; une surbrillance ne vaut choix que DÉSIGNÉE (par la saisie
  ou par une flèche). Règle reprise d'`AccountAutocomplete` (Story 36-1), avec
  ses différences : liste servie par le serveur (anti-rebond, réponse attendue
  avant qu'*Entrée* ne désigne), pas d'effacement (la facture exige un client).

  #2300 : la liste s'ouvre à la frappe, au clic ou à la flèche, non au seul focus.
  Le focus posé sur le premier champ en erreur laisse ainsi lire les erreurs
  suivantes. Un brouillon gardé (D4) ne fait pas exception : au retour, il reste
  affiché, et le même geste, ou *Entrée*, rouvre ses propositions.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { listContacts } from '$lib/features/contacts/contacts.api';
	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import { Input } from '$lib/components/ui/input';
	// Couplage transverse assumé (fiche v0190-correction, D3) : une seule source
	// des classes de désignation et de survol pour les deux sélecteurs à texte tapé.
	import {
		CLASSE_DESIGNEE,
		CLASSE_SURVOL
	} from '$lib/features/journal-entries/account-autocomplete-classes';
	import { entreeDeComposition } from '$lib/shared/utils/composition';
	import { apresFleche, type Fleche } from '$lib/shared/utils/designation';
	import { onMount, untrack } from 'svelte';
	import TruncatedListNotice from '$lib/shared/components/TruncatedListNotice.svelte';

	type Props = {
		selected: ContactResponse | null;
		onSelect: (c: ContactResponse) => void;
		/** Par défaut « Rechercher un contact… », choisi au rendu : il suit la langue. */
		placeholder?: string;
		/**
		 * D4 (C-v0190c-22, décision de Guy du 2026-11-17) — un brouillon NON BLANC
		 * survit au départ du champ : l'utilisateur doit pouvoir revenir choisir.
		 * Réservé à un consommateur qui BLOQUE son envoi tant qu'un brouillon est
		 * affiché (`onDraftChange`) : le formulaire de facture. **Défaut `false`** :
		 * les filtres des listes gardent D1 (brouillon jeté au départ du champ).
		 */
		keepDraftOnBlur?: boolean;
		/**
		 * Appelé à chaque changement de l'état « un texte tapé et non choisi est
		 * affiché » (brouillon non blanc) : le parent l'apprend par ce rappel, jamais
		 * par le DOM.
		 */
		onDraftChange?: (unresolved: boolean) => void;
		/**
		 * Story 71-4 (#1232) — l'`id` du champ de saisie, pour que le `<label for>` du
		 * parent le désigne. Distinct des ids ARIA internes (`$props.id()` ci-dessous).
		 */
		id?: string;
		/**
		 * Les clés que `FormField` donne à son contrôle (#2245), à étaler telles quelles :
		 * `<ContactPicker {...control} …/>`. Absentes : aucun attribut.
		 */
		'aria-describedby'?: string;
		'aria-invalid'?: 'true';
		'aria-required'?: 'true';
	};
	let {
		selected,
		onSelect,
		placeholder = undefined,
		keepDraftOnBlur = false,
		onDraftChange = undefined,
		id = undefined,
		'aria-describedby': ariaDescribedby = undefined,
		'aria-invalid': ariaInvalid = undefined,
		'aria-required': ariaRequired = undefined
	}: Props = $props();

	// ID unique par instance pour le pattern combobox ARIA (les IDs doivent
	// exister au premier render). On utilise le rune `$props.id()` de Svelte 5,
	// unique par instance et stable en hydration. NE PAS utiliser
	// `crypto.randomUUID()` : cette API n'est disponible qu'en contexte
	// sécurisé (HTTPS ou http://localhost) et lève `TypeError: crypto.randomUUID
	// is not a function` sur un déploiement HTTP LAN (cf. NAS Synology), ce qui
	// crashe au rendu toute page consommant ce composant (#145).
	const instanceId = $props.id();
	const listboxId = `contact-picker-list-${instanceId}`;
	/** Phrase « liste coupée », sous la liste (#998). */
	const truncatedMsgId = `contact-picker-truncated-${instanceId}`;
	const optionId = (contactId: number) => `contact-picker-opt-${instanceId}-${contactId}`;

	/**
	 * Texte en cours de frappe ; `null` = aucune édition (D1). Le champ montre le
	 * brouillon s'il existe, sinon le client retenu : une fois quitté, il ne peut
	 * plus contredire ce que le parent enregistrera.
	 */
	let draft = $state<string | null>(null);
	const query = $derived(draft ?? selected?.name ?? '');

	let open = $state(false);
	let loading = $state(false);
	/**
	 * Vrai de la frappe à la réponse de la recherche lancée pour le brouillon
	 * ACTUEL (D2, C-v0190c-12) : couvre l'anti-rebond, où `loading` est encore faux.
	 */
	let pending = $state(false);
	let results = $state<ContactResponse[]>([]);
	/** Le nombre de contacts qui répondent à la recherche ; la liste n'en lit que cinquante. */
	let resultsTotal = $state<number | undefined>();
	/**
	 * Option désignée ; `-1` = aucune (D3). Invariant : `≥ 0` seulement si une
	 * option a été désignée — par la saisie (brouillon non blanc, à l'arrivée de
	 * la réponse de sa recherche, liste ouverte) ou par une flèche. Liste fermée,
	 * il vaut `-1` : c'est ce qui fait partir les flèches du premier / du dernier.
	 */
	let highlighted = $state(-1);
	let inputEl: HTMLInputElement | null = $state(null);
	let debounceHandle: ReturnType<typeof setTimeout> | null = null;
	let searchSeq = 0;
	/**
	 * Flèches frappées avant la réponse de la recherche attendue : rejouées à son arrivée,
	 * comme si elle avait été immédiate. Une frappe, *Échap* ou un abandon les oublie.
	 */
	let fleches: Fleche[] = [];
	/**
	 * *Échap* a annulé la désignation par la saisie : la réponse attendue ne désigne plus le
	 * premier d'elle-même. Levé par une frappe, *Entrée*, un abandon ou une recherche neuve.
	 */
	let saisieAnnulee = false;

	/** Une recherche pour la saisie affichée est encore attendue. */
	const searching = $derived(pending || loading);
	/** Ce qui décrit le champ : l'erreur ou l'aide de `FormField` (#2245), et l'avis de liste coupée (#998). */
	const descriptions = $derived(
		[
			ariaDescribedby,
			open && !searching && resultsTotal !== undefined && resultsTotal > results.length
				? truncatedMsgId
				: undefined
		]
			.filter(Boolean)
			.join(' ') || undefined
	);
	/** Ce que dit la liste ouverte quand elle n'a rien à montrer : à l'écran et au lecteur d'écran. */
	const etat = $derived.by(() => {
		if (!open) return '';
		if (searching) return i18nMsg('common-loading', 'Chargement…');
		return results.length === 0 ? i18nMsg('invoice-contact-picker-empty', 'Aucun contact') : '';
	});

	// #1238 — l'option désignée reste visible dans la liste bornée (`max-h-64`).
	// Rien quand rien n'est désigné. `?.` sur la méthode : jsdom n'a pas
	// `scrollIntoView`.
	$effect(() => {
		const c = open && !searching && highlighted >= 0 ? results[highlighted] : undefined;
		if (!c) return;
		document.getElementById(optionId(c.id))?.scrollIntoView?.({ block: 'nearest' });
	});

	/**
	 * Abandon de la recherche en vol et de l'anti-rebond : la réponse tardive
	 * est ignorée (`searchSeq`), « Chargement… » ne survit pas, la liste d'une
	 * recherche abandonnée n'est plus proposée. Commun au `blur`, au choix, au
	 * brouillon blanc jeté par *Entrée* et au changement de client.
	 * ⚠️ *Échap* ne l'appelle PAS (validation P8-1, P8-2) : il ferme la liste et
	 * laisse la recherche aboutir, sans désignation puisque la liste est fermée.
	 */
	function abandonSearch() {
		if (debounceHandle) {
			clearTimeout(debounceHandle);
			debounceHandle = null;
		}
		searchSeq++;
		fleches = [];
		saisieAnnulee = false;
		pending = false;
		loading = false;
		results = [];
	}

	/**
	 * Réinitialisation commune (revue P1, B4) : recherche abandonnée, brouillon
	 * jeté, liste fermée, rien de désigné. Au `blur` (sauf D4), au choix, au
	 * brouillon blanc jeté par *Entrée* et au changement de client.
	 */
	function reinitialiser() {
		abandonSearch();
		draft = null;
		open = false;
		highlighted = -1;
	}

	/** Un texte tapé et non choisi est affiché (brouillon non blanc). */
	const unresolved = $derived(draft !== null && draft.trim() !== '');
	$effect(() => {
		const u = unresolved;
		untrack(() => onDraftChange?.(u));
	});

	// Un client changé par le parent (choix, 409 rechargé, *Réinitialiser* d'un
	// filtre) jette le brouillon et purge la liste : le champ montre le nouveau
	// client, et aucune désignation de l'ancienne liste ne survit (D1, V2-5,
	// P3-1). L'effet ne suit que l'identifiant ; le reste est lu sans suivi.
	const selectedId = $derived(selected?.id ?? null);
	let lastSelectedId: number | null | undefined = undefined;
	$effect(() => {
		const id = selectedId;
		untrack(() => {
			if (lastSelectedId === undefined) {
				lastSelectedId = id;
				return;
			}
			if (id === lastSelectedId) return;
			lastSelectedId = id;
			reinitialiser();
		});
	});

	/**
	 * Recherche. `parFleche` : relance par une flèche sur une liste vide (D3, P6-1) ;
	 * les `fleches` partent alors de « rien de désigné », même sous un brouillon.
	 */
	async function runSearch(q: string, parFleche = false) {
		const seq = ++searchSeq;
		loading = true;
		let items: ContactResponse[];
		let total: number | undefined;
		try {
			const r = await listContacts({ search: q, limit: 50, includeArchived: false });
			if (seq !== searchSeq) return;
			items = r.items;
			total = r.total;
		} catch {
			if (seq !== searchSeq) return;
			// Un échec vaut réponse (V2-4) : « Aucun contact », sans attente fantôme.
			items = [];
		} finally {
			if (seq === searchSeq) {
				loading = false;
				pending = false;
			}
		}
		results = items;
		resultsTotal = total;
		// Une réponse arrivée liste fermée (*Échap*) ne désigne rien (P6-4, P7-1).
		let h = -1;
		if (open && items.length > 0) {
			// Désignation par la saisie, sur le brouillon COURANT (V2-4) ; la
			// recherche du focus (aucun brouillon) ne désigne rien (P5-2).
			if (!parFleche && !saisieAnnulee && draft !== null && draft.trim() !== '') h = 0;
			for (const f of fleches) h = apresFleche(h, f, items.length);
		}
		fleches = [];
		highlighted = h;
	}

	function onInput(e: Event) {
		draft = (e.target as HTMLInputElement).value;
		open = true;
		// Toute frappe invalide la recherche en vol et la désignation (V1-1, V2-2) :
		// *Entrée* n'agit qu'une fois arrivée la réponse pour le texte affiché.
		searchSeq++;
		fleches = [];
		saisieAnnulee = false;
		pending = true;
		highlighted = -1;
		if (debounceHandle) clearTimeout(debounceHandle);
		debounceHandle = setTimeout(() => {
			debounceHandle = null;
			runSearch((draft ?? '').trim());
		}, 300);
	}

	/** Choix : l'état est nettoyé AVANT `onSelect`, donc avant le rendu du parent (A5). */
	function pick(c: ContactResponse) {
		reinitialiser();
		onSelect(c);
	}

	function onArrow(e: KeyboardEvent, direction: Fleche) {
		e.preventDefault();
		open = true;
		// Pendant la recherche, la flèche ouvre sans rien désigner (V2-2) ; elle est rejouée
		// à la réponse, sauf une répétition de la touche maintenue.
		if (searching) {
			highlighted = -1;
			if (!e.repeat) fleches.push(direction);
			return;
		}
		if (results.length === 0) {
			// Touche maintenue (#1240) : la liste s'ouvre, sans relancer une requête
			// par répétition ; seul l'appui simple relance.
			if (e.repeat) return;
			// Relance avec le texte de la frappe, non `''` d'office (P4-2).
			fleches = [direction];
			runSearch((draft ?? '').trim(), true);
			return;
		}
		highlighted = apresFleche(highlighted, direction, results.length);
	}

	/**
	 * *Entrée* (D2) : (1) option désignée, liste ouverte, recherche terminée →
	 * elle est choisie ; (2) un brouillon est affiché → jamais d'envoi : blanc, il
	 * est jeté ; sinon la liste s'ouvre et, recherche terminée, le premier est
	 * désigné ; (3) champ non touché, mais liste ouverte sur une recherche en cours →
	 * rien : l'utilisateur choisissait. *Échap* ferme et rend *Entrée* à l'envoi. Liste
	 * ouverte et vide (aucun contact, ou recherche en échec) → elle se ferme, l'*Entrée*
	 * suivante envoie ; (4) sinon le formulaire part avec le client affiché.
	 */
	function onEnter(e: KeyboardEvent) {
		// Composition IME : cette Entrée valide le mot composé, pas le champ
		// (`keyCode === 229` : WebKit et claviers virtuels, #1239).
		if (entreeDeComposition(e, draft !== null || (open && (searching || highlighted >= 0)))) return;
		// Touche maintenue : un seul geste.
		if (e.repeat) {
			e.preventDefault();
			return;
		}
		const designe = open && !searching && highlighted >= 0 ? results[highlighted] : undefined;
		if (designe) {
			e.preventDefault();
			pick(designe);
			return;
		}
		if (draft === null) {
			if (!open || (!searching && results.length > 0)) return;
			e.preventDefault();
			if (!searching) open = false;
			return;
		}

		e.preventDefault();
		if (draft.trim() === '') {
			// Brouillon blanc (E5 de la 36-1) : jeté, le client retenu reparaît.
			reinitialiser();
			return;
		}
		if (!open && !searching && results.length === 0) {
			// Retour sur un brouillon gardé (D4) : sa recherche a été abandonnée au départ, on la
			// relance ; sans cela, la liste dirait « Aucun contact » sans avoir cherché.
			ouvrir();
			return;
		}
		open = true;
		saisieAnnulee = false;
		if (!searching && results.length > 0) highlighted = 0;
	}

	/**
	 * Ouvre la liste sans rien désigner (#1165), et la charge si elle est vide : avec le
	 * brouillon gardé (D4), dont la réponse désigne le premier comme une frappe, `''` sinon.
	 */
	function ouvrir() {
		open = true;
		highlighted = -1;
		if (results.length > 0 || searching) return;
		saisieAnnulee = false;
		runSearch((draft ?? '').trim());
	}

	function onKeydown(e: KeyboardEvent) {
		if (e.key === 'ArrowDown') {
			onArrow(e, 'down');
		} else if (e.key === 'ArrowUp') {
			onArrow(e, 'up');
		} else if (e.key === 'Enter') {
			onEnter(e);
		} else if (e.key === 'Escape') {
			if (!open) return;
			e.preventDefault();
			// Ferme sans abandonner la recherche (P8-1, P8-2) : sa réponse
			// s'applique, liste fermée, sans rien désigner.
			open = false;
			highlighted = -1;
			fleches = [];
			saisieAnnulee = true;
			// Retour de focus sur l'input pour que l'utilisateur puisse continuer à taper
			// sans avoir à cliquer — pattern ARIA combobox standard.
			inputEl?.focus();
		}
	}

	/**
	 * `blur` immédiat (D1) : le brouillon est jeté, le champ réaffiche le client
	 * retenu. Un clic dans la liste ne fait pas perdre le focus (`preventDefault`
	 * au `mousedown`) : le délai d'origine n'a plus d'objet.
	 * D4 (`keepDraftOnBlur`) : un brouillon non blanc reste affiché ; la recherche
	 * est abandonnée et la liste fermée, le parent bloque l'envoi.
	 */
	function onBlur() {
		if (keepDraftOnBlur && unresolved) {
			abandonSearch();
			open = false;
			highlighted = -1;
			return;
		}
		reinitialiser();
	}

	onMount(() => {
		return () => {
			if (debounceHandle) clearTimeout(debounceHandle);
		};
	});
</script>

<div class="relative">
	<Input
		bind:ref={inputEl}
		{id}
		type="text"
		value={query}
		oninput={onInput}
		onclick={() => {
			if (!open) ouvrir();
		}}
		onblur={onBlur}
		onkeydown={onKeydown}
		placeholder={placeholder ??
			i18nMsg('invoice-contact-picker-placeholder', 'Rechercher un contact…')}
		aria-expanded={open}
		aria-controls={listboxId}
		aria-activedescendant={open && !searching && highlighted >= 0 && results[highlighted]
			? optionId(results[highlighted].id)
			: undefined}
		role="combobox"
		aria-describedby={descriptions}
		aria-invalid={ariaInvalid}
		aria-required={ariaRequired}
		autocomplete="off"
	/>
	<!-- Toujours présente, vide sinon : un lecteur d'écran n'annonce qu'un changement de contenu. -->
	<span class="sr-only" role="status" data-testid="contact-picker-status">{etat}</span>
	{#if open}
		<!-- `preventDefault` au `mousedown` (V2-7) : le champ garde le focus, même
		     au clic sur la barre de défilement de la liste. -->
		<div
			class="absolute z-20 mt-1 w-full rounded-md border border-border bg-surface shadow"
			role="presentation"
			onmousedown={(e) => e.preventDefault()}
		>
			<ul
				id={listboxId}
				role="listbox"
				class="max-h-64 overflow-auto"
			>
				{#if etat}
					<li class="px-3 py-2 text-sm text-text-muted">{etat}</li>
				{:else}
					{#each results as c, i (c.id)}
						<li
							id={optionId(c.id)}
							role="option"
							aria-selected={i === highlighted}
							class={[
								'group cursor-pointer px-3 py-2 text-sm',
								i === highlighted ? CLASSE_DESIGNEE : CLASSE_SURVOL
							]}
							onmousedown={(e) => {
								e.preventDefault();
								// Seul le bouton principal choisit (revue P1, E3).
								if (e.button !== 0) return;
								pick(c);
							}}
						>
							<div class="font-medium">{c.name}</div>
							{#if c.ideNumber}
								<!-- Lisible dans les deux états (V2-6, P3-5) ; aucune variante
								     de survol sur l'option désignée (P4-1). -->
								<div
									class={i === highlighted
										? 'text-xs text-primary-foreground'
										: 'text-xs text-text-muted group-hover:text-text'}
								>
									{c.ideNumber}
								</div>
							{/if}
						</li>
					{/each}
				{/if}
			</ul>
			{#if !searching}
				<TruncatedListNotice id={truncatedMsgId} shown={results.length} total={resultsTotal} />
			{/if}
		</div>
	{/if}
</div>
