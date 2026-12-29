<!--
  Story 24-3 (#372) — Dialogue « Enregistrer un règlement ».

  ⛔ REMPLACE `MarkPaidDialog` (Story 5.4), qui ne demandait qu'une date parce
  que le marquage n'écrivait rien. Un règlement PRODUIT son écriture : il lui
  faut donc une contrepartie et un montant.

  ⚠️ Le mode de règlement est indifférent au traitement comptable — espèces,
  poste, compensation, virement : seule change la contrepartie. Le dialogue les
  présente donc sur le même plan, sans hiérarchie.

  Émet `onConfirm({ settlementType, bankAccountId, accountId, amount, settledOn })` ;
  le parent gère l'appel API et ses erreurs.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import Big from 'big.js';
	import { Button } from '$lib/components/ui/button';
	import { FormField } from '$lib/components/ui/form-field';
	import { Input } from '$lib/components/ui/input';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { Notice } from '$lib/components/ui/notice';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		withoutForeignCurrency,
		type AccountResponse,
	} from '$lib/features/accounts/accounts.types';
	import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
	import { bankAccountOptionLabel } from '$lib/features/bank-accounts/format';
	import { withoutCreditCards } from '$lib/features/bank-accounts/credit-card';
	import { withoutProviders } from '$lib/features/bank-accounts/provider';
	import { dueToCentime, earliestSettlementDate, formatExactAmount } from './invoice-helpers';
	import { readJournalAmount } from '$lib/features/journal-entries/balance';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { feeAccountLabel } from '$lib/features/dunning/fee-income-account';
	import FeeAccountMissingNotice from '$lib/features/dunning/FeeAccountMissingNotice.svelte';
	import {
		accountIdsWithRole,
		bankAccountsNotLinkedTo,
		withoutAccountIds,
	} from '$lib/features/accounts/account-options';

	export type SettlementPayload = {
		settlementType: 'bank_transfer' | 'internal_account';
		bankAccountId?: number;
		accountId?: number;
		amount: string;
		settledOn: string;
	};

	type Props = {
		open: boolean;
		onOpenChange: (v: boolean) => void;
		/** Date facture (YYYY-MM-DD) — `settledOn` peut être la veille au plus tôt (`earliestSettlementDate`). */
		invoiceDate: string;
		/** Résiduel, qui pré-remplit le montant. `null` = non calculé. */
		amountDue: string | null;
		/**
		 * Story 67-1b (#401, AC 1) — les frais de rappel non encaissés, tels que le
		 * détail de la facture les rend (`unpaidReminderFees`) ; absent ou `null` vaut
		 * `0.00`. Ils élargissent la borne du montant : `reste dû au centime + frais`.
		 */
		unpaidReminderFees?: string | null;
		/**
		 * Story 67-1b (D32) — le compte de produit des frais désigné aux réglages des
		 * rappels : `null` = aucun ; `undefined` = réglages non lus (aucun avis, le
		 * serveur tranche).
		 */
		feeIncomeAccountId?: number | null;
		/** Story 67-1b (D32) — l'avertissement offre le lien des réglages à l'Administrateur. */
		isAdmin?: boolean;
		accounts: AccountResponse[];
		/**
		 * #2203 — la liste où se lit le seul libellé du compte des frais : la liste
		 * COMPLÈTE de la page, archivés compris, pour qu'un compte des frais archivé
		 * s'affiche « numéro nom (archivé) ». Le compte qu'elle ne porte pas (liste absente,
		 * vide avant son chargement ou après un échec) se cherche dans `accounts`. Elle ne
		 * sert à aucun filtre : les comptes proposés se calculent sur `accounts`.
		 */
		labelAccounts?: AccountResponse[];
		bankAccounts: BankAccountSummary[];
		/**
		 * Story 120-3 (#2138) — une des deux listes n'a pas pu être lue : la fenêtre le dit et
		 * propose de la relire (`onRetryLists`). L'avis ne bloque rien : une contrepartie
		 * manquante l'est déjà par `clientError`.
		 */
		listsError?: boolean;
		onRetryLists?: () => void;
		submitting?: boolean;
		errorMsg?: string;
		onConfirm: (payload: SettlementPayload) => void;
	};

	let {
		open,
		onOpenChange,
		invoiceDate,
		amountDue,
		unpaidReminderFees = null,
		feeIncomeAccountId = undefined,
		isAdmin = false,
		accounts,
		labelAccounts = undefined,
		bankAccounts,
		listsError = false,
		onRetryLists = undefined,
		submitting = false,
		errorMsg = '',
		onConfirm,
	}: Props = $props();

	/**
	 * Story 67-1b (AC 1) — les frais non encaissés, au centime, lus sur la valeur du
	 * serveur (jamais recalculés) ; absents, `null` ou illisibles : zéro.
	 */
	let unpaidFees = $derived.by(() => {
		if (unpaidReminderFees === null || unpaidReminderFees === undefined) return new Big(0);
		try {
			const f = new Big(unpaidReminderFees);
			return f.gt(0) ? f : new Big(0);
		} catch {
			return new Big(0);
		}
	});

	/** Nombre de décimales significatives d'un montant saisi ; `Infinity` si illisible. */
	function centimesDigits(raw: string): number {
		try {
			const canon = new Big(raw.trim()).toFixed();
			const dot = canon.indexOf('.');
			return dot < 0 ? 0 : canon.length - dot - 1;
		} catch {
			return Number.POSITIVE_INFINITY;
		}
	}

	let settlementType = $state<'bank_transfer' | 'internal_account'>('bank_transfer');
	let bankAccountId = $state<number | null>(null);
	/** Le compte bancaire vient-il de l'utilisateur, et non de la présélection ? */
	let bankChosen = $state(false);
	let accountId = $state<number | null>(null);
	let amount = $state('');
	// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
	let settledOn = $state(todayLocal());

	// Réinitialisation à l'ouverture — sans quoi le dialogue rouvrirait sur la
	// saisie précédente, ce qui est particulièrement trompeur pour un montant.
	// ⛔ À l'ouverture SEULE (Story 118-7, revue P2, M1) : `amountDue` se lit sans être
	// suivi. La fiche relit la facture pendant que la fenêtre est ouverte ; suivi, il
	// remplaçait le montant, la date, le mode et le compte saisis, et l'écriture partait
	// fausse. La borne du montant (`clientError`), elle, suit le reste dû relu.
	$effect(() => {
		if (!open) return;
		untrack(() => {
			settledOn = todayLocal();
			// Story 25-4-b1 : le reste dû arrive à l'échelle du calcul SQL
			// (« 68.1000 ») ; le champ montre des centimes.
			amount = amountDue !== null ? dueToCentime(amountDue).toFixed(2) : '';
			settlementType = 'bank_transfer';
			// La présélection du compte bancaire vit dans l'effet suivant (Story
			// 15-6b) : elle dépend de `accounts`, que cet effet ne doit pas lire —
			// une liste arrivée après l'ouverture effacerait la saisie en cours.
			bankAccountId = null;
			bankChosen = false;
			accountId = null;
		});
	});

	// Story 15-6b (#474, AC8) — le compte débiteurs n'est jamais une contrepartie :
	// `D 1100 / C 1100` s'équilibre, le reste dû baisserait sans que rien ne bouge
	// au grand livre. Les ids se calculent sur la liste REÇUE, avant le filtre
	// `active && postable` (un compte bancaire lié à un 1100 devenu non imputable
	// doit être écarté aussi). La garde serveur reste l'autorité.
	let receivableIds = $derived(accountIdsWithRole(accounts, 'Receivable'));
	// Story 34-11a2 (#972, C-e341-32) — une carte de crédit n'est jamais proposée
	// au règlement d'une facture client (refus serveur
	// `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`). Écartée AVANT le filtre du compte
	// débiteurs : le message ci-dessous, qui accuse ce dernier, ne compte pas les
	// cartes.
	// Story 38-11d (AC-1) — ni un compte de prestataire (PayPal) : une facture client ne
	// se règle pas sur un solde PayPal par cet écran (son encaissement se rattache par la
	// page PayPal).
	let nonCardBankAccounts = $derived(withoutProviders(withoutCreditCards(bankAccounts)));
	let eligibleBankAccounts = $derived(bankAccountsNotLinkedTo(nonCardBankAccounts, receivableIds));
	// Liste vide PARCE QUE le filtre a écarté un compte : le dire. Une société
	// sans aucun compte bancaire n'a rien d'écarté, et le message, qui accuse le
	// compte débiteurs, y serait faux.
	let noEligibleBankAccount = $derived(
		eligibleBankAccounts.length === 0 && nonCardBankAccounts.length > eligibleBankAccounts.length,
	);

	// Présélection du compte bancaire, DANS la liste filtrée : le primaire, sinon
	// le premier. Elle ne remplace la valeur courante que si celle-ci est absente
	// de la liste (`null` compris) — un choix de l'utilisateur survit à l'arrivée
	// tardive de `accounts`, et ni la date, ni le montant, ni le mode ne bougent.
	// Un compte CHOISI qui quitte la liste n'est pas remplacé (Story 118-7, revue P2) :
	// la fenêtre en redemande un, au lieu d'écrire sur un autre sans le dire.
	$effect(() => {
		if (!open) return;
		const current = bankAccountId;
		if (current !== null && eligibleBankAccounts.some((b) => b.id === current)) return;
		if (bankChosen) {
			bankAccountId = null;
			return;
		}
		bankAccountId =
			eligibleBankAccounts.find((b) => b.isPrimary)?.id ?? eligibleBankAccounts[0]?.id ?? null;
	});

	// ⚠️ Seuls les comptes ACTIFS **et IMPUTABLES** : le backend refuse l'un et
	// l'autre, et proposer ce qu'il refusera est une erreur qu'on fait commettre.
	//
	// ⛔ `postable` ajouté en passe 3 de revue de code de la Story 24-5 (#375),
	// finding P3-1 — CRITICAL. Sans lui, ce menu offrait les comptes de clôture
	// 9000/9100/9200 que la story venait de fermer, ainsi que le 2979 *Résultat
	// de l'exercice* et les comptes de regroupement : « Enregistrer un
	// règlement » → « Compte interne » → 9000 rouvrait, d'un geste ordinaire, le
	// défaut même que la story ferme. Le patron est celui de l'écran de règlement
	// fournisseur (`supplier-invoices/[id]/+page.svelte:66`), qui filtrait déjà
	// les deux.
	//
	// Story 15-6b : ni le compte débiteurs (rôle `Receivable`) — cf. plus haut.
	// Story 37-3b (AC-4) : ni compte en devise, filtré ici, à l'entrée du dialogue.
	let selectableAccounts = $derived(
		withoutAccountIds(
			withoutForeignCurrency(accounts).filter((a) => a.active && a.postable),
			receivableIds,
		),
	);

	/** Story 36-18a (#1174, D8) — la lecture du montant saisi, rogné. */
	let reading = $derived(readJournalAmount(amount.trim()));
	/**
	 * Story 36-18a (D8, V1-6) — le montant est-il ambigu ou illisible ? Le champ garde alors
	 * `aria-invalid` même quand le message affiché est celui d'une date fautive, qui passe avant.
	 */
	let amountInvalid = $derived(reading.kind === 'ambiguous' || reading.kind === 'unreadable');

	type Champ = 'date' | 'amount' | 'bank' | 'account';
	/** Le premier refus de la saisie, et le champ sous lequel il s'affiche (#2277, charte FO4). */
	let clientError = $derived.by((): { field: Champ; text: string } | null => {
		if (!settledOn) {
			return {
				field: 'date',
				text: i18nMsg('invoice-error-settled-on-required', 'Date de règlement obligatoire'),
			};
		}
		// Pas de borne haute : `settledOn` est une date de valeur, qui peut être
		// future (ordre programmé, décalage week-end ou jour férié).
		if (invoiceDate && settledOn < earliestSettlementDate(invoiceDate)) {
			return {
				field: 'date',
				text: i18nMsg(
					'invoice-error-settled-on-before-invoice-date',
					'La date de règlement ne peut pas précéder la date de facture de plus d’un jour.',
				),
			};
		}
		// Story 36-18a (#1174, D8) — le montant se lit comme celui d'une écriture, sur la
		// saisie rognée (C-36-18-4) : « 1.250 » est ambigu (dix francs, ou dix mille ?),
		// « 1'250 » et « 1,25 » sont lus ; « 1e-3 » et cinq décimales sont illisibles.
		const r = reading;
		if (r.kind === 'ambiguous' || r.kind === 'unreadable') {
			return {
				field: 'amount',
				text: amountEntryMessage(r.kind, 2),
			};
		}
		if (r.kind !== 'clear' || r.value.lte(0)) {
			return {
				field: 'amount',
				text: i18nMsg('invoice-error-amount-positive', 'Le montant doit être supérieur à zéro'),
			};
		}
		// Story 25-4-c3-b (#476) : un règlement se fait au centime. Les décimales
		// se comptent sur la forme CANONIQUE de big.js — jamais sur la saisie :
		// « 10.0100 » en a quatre écrites pour une valeur au centime (Story 36-18a,
		// V1-1 : appliqué à la charge de la lecture).
		if (centimesDigits(r.payload) > 2) {
			return {
				field: 'amount',
				text: i18nMsg(
					'invoice-error-amount-scale',
					'Le montant ne peut avoir plus de deux décimales',
				),
			};
		}
		// Comparé au reste dû AU CENTIME, celui que le champ pré-remplit : le
		// comparer au brut (10.0050) refusait le 10.01 proposé. Avec deux
		// décimales au plus, « saisie > reste arrondi » est exactement la règle à
		// double borne du serveur (`classify_payment`). Story 36-18a (V2-2) : sur la
		// valeur lue (`new Big("1'250")` lèverait). Story 67-1b (AC 1, D9) : la borne
		// gagne les frais de rappel non encaissés ; l'excédent au-delà du reste dû va
		// au produit des frais.
		if (amountDue !== null && r.value.gt(dueToCentime(amountDue).plus(unpaidFees))) {
			return {
				field: 'amount',
				text: i18nMsg(
					'invoice-error-amount-over-due',
					'Le montant dépasse ce qui reste dû sur cette facture',
				),
			};
		}
		if (settlementType === 'bank_transfer' && bankAccountId === null) {
			return {
				field: 'bank',
				text: i18nMsg('invoice-error-bank-account-required', 'Choisissez un compte bancaire'),
			};
		}
		if (settlementType === 'internal_account' && accountId === null) {
			return {
				field: 'account',
				text: i18nMsg('invoice-error-account-required', 'Choisissez un compte'),
			};
		}
		return null;
	});

	/** Le refus à afficher sous ce champ ; un seul champ en porte un à la fois. */
	function errorOf(field: Champ): string | undefined {
		return clientError?.field === field ? clientError.text : undefined;
	}

	/** À la sortie du champ, un montant clair s'écrit à deux décimales (charte FO7) ; tout autre reste tel que saisi. */
	function completeAmount() {
		if (reading.kind === 'clear' && centimesDigits(reading.payload) <= 2) amount = reading.value.toFixed(2);
	}

	/**
	 * Story 67-1b (AC 1) — la part du montant saisi portée au produit des frais de
	 * rappel : `montant − reste dû au centime`, seulement quand le montant lu dépasse
	 * le reste dû (et reste dans la borne). `null` sinon : rien n'est dit des frais.
	 */
	let feePart = $derived.by(() => {
		if (amountDue === null || reading.kind !== 'clear') return null;
		const due = dueToCentime(amountDue);
		if (!reading.value.gt(due) || reading.value.gt(due.plus(unpaidFees))) return null;
		return reading.value.minus(due);
	});

	/** Story 67-1b (D32) — l'avis du compte non désigné, avant le clic. */
	let showFeeAccountWarning = $derived(feePart !== null && feeIncomeAccountId === null);

	function handleConfirm() {
		if (clientError) return;
		onConfirm({
			settlementType,
			bankAccountId: settlementType === 'bank_transfer' ? (bankAccountId ?? undefined) : undefined,
			accountId: settlementType === 'internal_account' ? (accountId ?? undefined) : undefined,
			// Story 36-18a (D8) : la charge de la lecture (« 1'250 » → `1250`) ; `clientError`
			// vide garantit une lecture claire.
			amount: reading.kind === 'clear' ? reading.payload : amount.trim(),
			settledOn,
		});
	}
</script>

<Dialog.Root {open} {onOpenChange}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('invoice-settle-dialog-title', 'Enregistrer un règlement')}
			</Dialog.Title>
		</Dialog.Header>
		{#if listsError}
			<Notice tone="erreur" data-testid="settle-lists-error">
				{i18nMsg(
					'invoice-settle-lists-load-error',
					'Les comptes n’ont pas pu être lus : le choix proposé est incomplet.',
				)}
				{#snippet action()}
					<Button
						variant="outline"
						size="sm"
						onclick={() => onRetryLists?.()}
						data-testid="settle-lists-retry"
					>
						{i18nMsg('invoice-list-retry', 'Réessayer')}
					</Button>
				{/snippet}
			</Notice>
		{/if}
		{#if errorMsg && !clientError}
			<Notice tone="erreur" data-testid="settle-error">{errorMsg}</Notice>
		{/if}
		<p class="text-sm">
			{i18nMsg(
				'invoice-settle-dialog-body',
				'Le règlement produit son écriture comptable, quel que soit le mode.',
			)}
		</p>
		{#if unpaidFees.gt(0)}
			<!-- Story 67-1b (AC 8 b) : les frais non encaissés, à côté du reste dû. -->
			<p class="text-sm" data-testid="settle-unpaid-fees">
				{i18nMsg(
					'invoices-settle-unpaid-fees',
					'Reste dû : { $amountDue } ; frais de rappel non encaissés : { $fees }. Un montant au-delà du reste dû, jusqu’à ces frais, va au produit des frais de rappel.',
					{
						amountDue:
							amountDue !== null ? formatExactAmount(dueToCentime(amountDue).toFixed(2)) : '—',
						fees: formatExactAmount(unpaidFees.toFixed(2)),
					},
				)}
			</p>
		{/if}

		<FormField id="settle-type" label={i18nMsg('invoice-settle-type-label', 'Mode de règlement')}>
			{#snippet children(control)}
				<NativeSelect bind:value={settlementType} {...control} data-testid="settle-type">
					<option value="bank_transfer">
						{i18nMsg('invoice-settle-type-bank', 'Virement bancaire')}
					</option>
					<option value="internal_account">
						{i18nMsg('invoice-settle-type-internal', 'Espèces ou autre compte')}
					</option>
				</NativeSelect>
			{/snippet}
		</FormField>

		{#if settlementType === 'bank_transfer'}
			<FormField
				id="settle-bank"
				label={i18nMsg('invoice-settle-bank-label', 'Compte bancaire')}
				error={errorOf('bank')}
			>
				{#snippet children(control)}
					<NativeSelect
						bind:value={bankAccountId}
						onchange={() => (bankChosen = true)}
						{...control}
						data-testid="settle-bank"
					>
						{#each eligibleBankAccounts as b (b.id)}
							<option value={b.id}>{bankAccountOptionLabel(b)}</option>
						{/each}
					</NativeSelect>
					{#if noEligibleBankAccount}
						<p class="text-xs text-error" data-testid="settle-no-eligible-bank">
							{i18nMsg(
								'invoices-settle-no-eligible-bank-account',
								'Aucun compte bancaire utilisable : ceux qui pourraient servir sont reliés au compte débiteurs de cette facture. Reliez un compte bancaire à son propre compte de banque, ou réglez par un compte interne.',
							)}
						</p>
					{/if}
				{/snippet}
			</FormField>
		{:else}
			<FormField
				id="settle-account"
				label={i18nMsg('invoice-settle-account-label', 'Compte')}
				error={errorOf('account')}
			>
				{#snippet children(control)}
					<NativeSelect bind:value={accountId} {...control} data-testid="settle-account">
						<option value={null}>
							{i18nMsg('invoice-settle-account-placeholder', '— Choisir un compte')}
						</option>
						{#each selectableAccounts as a (a.id)}
							<option value={a.id}>{a.number} — {a.name}</option>
						{/each}
					</NativeSelect>
				{/snippet}
			</FormField>
		{/if}

		<div class="grid grid-cols-2 gap-2">
			<FormField
				id="settle-amount"
				label={i18nMsg('invoice-settle-amount-label', 'Montant')}
				error={errorOf('amount')}
			>
				{#snippet children(control)}
					<Input
						type="text"
						inputmode="decimal"
						class="text-right"
						bind:value={amount}
						onblur={completeAmount}
						{...control}
						aria-invalid={amountInvalid ? 'true' : control['aria-invalid']}
					/>
				{/snippet}
			</FormField>
			<FormField
				id="settle-date"
				label={i18nMsg('invoice-settle-date-label', 'Date de règlement')}
				error={errorOf('date')}
			>
				{#snippet children(control)}
					<Input type="date" bind:value={settledOn} min={earliestSettlementDate(invoiceDate)} {...control} />
				{/snippet}
			</FormField>
		</div>

		{#if feePart !== null}
			<!-- Story 67-1b (AC 1) : la part portée au produit des frais et le compte qui la reçoit. -->
			<p class="text-sm" data-testid="settle-fee-part">
				{#if typeof feeIncomeAccountId === 'number'}
					{i18nMsg(
						'invoices-settle-fee-part-account',
						'Dont { $fee } de frais de rappel, portés au compte { $account }.',
						{
							fee: formatExactAmount(feePart.toFixed(2)),
							account: feeAccountLabel(
								labelAccounts?.some((a) => a.id === feeIncomeAccountId)
									? labelAccounts
									: accounts,
								feeIncomeAccountId,
							),
						},
					)}
				{:else}
					{i18nMsg('invoices-settle-fee-part', 'Dont { $fee } de frais de rappel.', {
						fee: formatExactAmount(feePart.toFixed(2)),
					})}
				{/if}
			</p>
			{#if showFeeAccountWarning}
				<FeeAccountMissingNotice {isAdmin} testid="settle-fee-account-missing" />
			{/if}
		{/if}

		<Dialog.Footer>
			<Button variant="outline" onclick={() => onOpenChange(false)} disabled={submitting}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button onclick={handleConfirm} disabled={submitting || !!clientError} data-testid="settle-confirm">
				{submitting
					? i18nMsg('common-saving', 'Enregistrement…')
					: i18nMsg('invoice-settle-confirm', 'Enregistrer le règlement')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
