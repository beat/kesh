/**
 * Story 40-7d (AC-5) — l'écran Stripe, de l'écran au serveur.
 *
 * Société `with-company` (exercice ouvert au 01.01.2020) passée en multi-devises
 * par l'API (comptes de change désignés), comptes du plan CHF, EUR et USD des
 * soldes Stripe, compte de frais en CHF, compte bancaire de versement CHF (une
 * banque ordinaire), cours mensuels de janvier à avril 2020 copiés dans les
 * cours de la société (`POST /exchange-rates/fetch`, source factice du mode test).
 *
 * 1. Avant tout compte Stripe, la page le dit. Le compte Stripe CHF se crée **par
 *    l'écran** (case « Compte Stripe », compte de frais, compte de versement) ;
 *    EUR (versé sur un compte Wise EUR, #1536) et USD (sans compte de frais ni de
 *    versement) par l'API, même libellé.
 * 2. Écritures de vente par l'API (patron du script des boutiques, identifiant
 *    `ch_…` au libellé) : trois justes (CHF, CHF, EUR, USD), une sans charge.
 * 3. Le rapport sans `source_id` est refusé avec sa marche à suivre ; la fixture
 *    fictive de 40-7a (lue par chemin, ni copie ni seconde fixture) s'importe
 *    **par l'écran** : nombres exacts par devise et versements lus.
 * 4. Revue : rattachements aux ventes, frais, versements CHF et EUR ; écarts « Charge sans
 *    vente » et « Vente sans charge » ; lignes « à examiner ». « Tout cocher »,
 *    « Accepter la sélection » par l'écran : aucun refus.
 * 5. L'écart « Versement sans réception » paraît pour chaque versement. La
 *    réception CHF, saisie par un relevé à la main sur la banque, est rattachée à
 *    l'écriture du versement par `POST …/link-entry` ; la réception EUR arrive par
 *    un relevé Wise importé à l'écran, et sa proposition s'accepte à l'écran.
 *    Aucun des deux rattachements ne passe d'écriture (nombre d'écritures relu),
 *    et les écarts disparaissent.
 *
 * L'activation du multi-devises est irréversible : la spec reseede `with-company`
 * en fin de parcours. Captures d'écran (thème clair) dans `KESH_CAPTURES_DIR`.
 */

import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';

test.describe.configure({ mode: 'serial' });

const CAPTURES = process.env.KESH_CAPTURES_DIR;
const FIXTURES = join(process.cwd(), '../crates/kesh-import/tests/fixtures');
const FIXTURE = join(FIXTURES, 'stripe-itemized-payout-fictif.csv');
const FIXTURE_SANS_SOURCE = join(FIXTURES, 'stripe-itemized-payout-sans-source-fictif.csv');
const STRIPE = 'Stripe boutique';
const WISE = 'Wise essai';

async function capture(page: Page, name: string): Promise<void> {
	if (CAPTURES) await page.screenshot({ path: join(CAPTURES, `${name}.png`), fullPage: true });
}

async function captureOf(page: Page, testId: string, name: string): Promise<void> {
	if (CAPTURES) await page.getByTestId(testId).screenshot({ path: join(CAPTURES, `${name}.png`) });
}

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function api<T>(ctx: APIRequestContext, method: 'get' | 'post' | 'put', path: string, data?: unknown): Promise<T> {
	const res = await ctx[method](path, data === undefined ? undefined : { data });
	expect(res.ok(), `${method.toUpperCase()} ${path} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as T;
}

/** Le nombre d'écritures de la société. */
async function nombreEcritures(ctx: APIRequestContext): Promise<number> {
	return (await api<{ total: number }>(ctx, 'get', '/api/v1/journal-entries?limit=1')).total;
}

/** Le relevé Wise EUR de la réception du versement, à l'en-tête de la fixture de l'import. */
function releveWiseEur(): Buffer {
	const entete = readFileSync(join(FIXTURES, 'wise-releve-eur-fictif.csv'), 'utf8').split('\n')[0];
	return Buffer.from(
		`${entete}\nBALANCE-90000050,11-02-2020,11-02-2020 08:00:00.000,270.30,EUR,Argent reçu de Stripe,,270.30,,,,Stripe Fictif SA,,,,,,,,,,CREDIT,DEPOSIT\n`,
		'utf8',
	);
}

interface Ids {
	chf: number;
	eur: number;
	usd: number;
	fee: number;
	revenue: number;
	bankLedger: number;
	bank: number;
	wise: number;
}
let ids: Ids;

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterAll(async () => {
	await seedTestState('with-company');
});

test.beforeEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test('1 — préparation ; compte Stripe CHF par l’écran, avec son compte de versement', async ({ page }) => {
	await login(page);
	await page.goto('/reconciliation/stripe');
	await expect(page.getByTestId('stripe-no-account')).toBeVisible();
	await expect(page.getByTestId('stripe-no-account-link')).toHaveAttribute('href', '/bank-accounts');
	await capture(page, '00-aucun-compte-stripe');
	const ctx = await authedApiContext(page);
	try {
		const create = async (number: string, name: string, accountType: string, extra: object = {}) =>
			(await api<{ id: number }>(ctx, 'post', '/api/v1/accounts', { number, name, accountType, ...extra })).id;
		const transit = await create('1090', 'Compte de conversion', 'Asset');
		const gain = await create('6840', 'Gains de change', 'Revenue');
		const loss = await create('6940', 'Pertes de change', 'Expense');
		const company = await api<{ company: { version: number } }>(ctx, 'get', '/api/v1/companies/current');
		await api(ctx, 'put', '/api/v1/companies/current/currency-settings', {
			multiCurrencyEnabled: true,
			fxGainAccountId: gain,
			fxLossAccountId: loss,
			fxTransitAccountId: transit,
			version: company.company.version,
		});
		const chf = await create('1061', 'Stripe CHF', 'Asset');
		const eur = await create('1062', 'Stripe EUR', 'Asset', { currency: 'EUR' });
		const usd = await create('1063', 'Stripe USD', 'Asset', { currency: 'USD' });
		const fee = await create('6946', 'Frais Stripe', 'Expense');
		const bankLedger = await create('1029', 'Banque des versements', 'Asset');
		const bank = (
			await api<{ id: number }>(ctx, 'post', '/api/v1/bank-accounts', {
				bankName: 'Banque des versements',
				iban: 'CH9300762011623852957',
				journalAccountId: bankLedger,
			})
		).id;
		const accounts = await api<Array<{ id: number; accountType: string; postable: boolean; active: boolean; currency?: string | null }>>(
			ctx,
			'get',
			'/api/v1/accounts',
		);
		const revenue = accounts.find((a) => a.accountType === 'Revenue' && a.postable && a.active && !a.currency && a.id !== gain)!.id;
		const wiseLedger = await create('1072', 'Wise EUR', 'Asset', { currency: 'EUR' });
		const wise = (
			await api<{ id: number }>(ctx, 'post', '/api/v1/bank-accounts', {
				bankName: 'Wise EUR',
				journalAccountId: wiseLedger,
				wise: { account: WISE, feeAccountId: null },
			})
		).id;
		ids = { chf, eur, usd, fee, revenue, bankLedger, bank, wise };
		for (let month = 1; month <= 4; month++) {
			await api(ctx, 'post', '/api/v1/exchange-rates/fetch', { year: 2020, month });
		}
	} finally {
		await disposeContextSafe(ctx);
	}

	// Le compte Stripe CHF, par l'écran.
	await page.goto('/bank-accounts');
	await page.getByTestId('create-bank-account-button').click();
	await page.getByTestId('form-bank-name').fill('Stripe');
	await page.getByTestId('form-is-stripe').check();
	await expect(page.getByTestId('form-is-paypal')).not.toBeChecked();
	await page.getByTestId('form-stripe-account').fill(STRIPE);
	await page.getByTestId('form-journal-account').selectOption(String(ids.chf));
	await page.getByTestId('form-fee-account').selectOption(String(ids.fee));
	await page.getByTestId('form-payout-account').selectOption(String(ids.bank));
	await expect(page.getByTestId('form-qr-iban')).toHaveCount(0);
	await capture(page, '01-formulaire-compte-stripe');
	await page.getByTestId('form-submit').click();
	await expect(page.getByTestId('create-bank-account-form')).toHaveCount(0);
	await expect(page.locator('[data-testid^="bank-account-stripe-"]').filter({ hasText: `${STRIPE} · CHF` })).toHaveCount(1);

	// EUR (versé sur Wise EUR) et USD (sans compte de frais ni de versement) par l'API, même libellé.
	const ctx2 = await authedApiContext(page);
	try {
		await api(ctx2, 'post', '/api/v1/bank-accounts', {
			bankName: 'Stripe EUR',
			journalAccountId: ids.eur,
			stripe: { account: STRIPE, feeAccountId: ids.fee, payoutBankAccountId: ids.wise },
		});
		await api(ctx2, 'post', '/api/v1/bank-accounts', {
			bankName: 'Stripe USD',
			journalAccountId: ids.usd,
			stripe: { account: STRIPE, feeAccountId: null, payoutBankAccountId: null },
		});
	} finally {
		await disposeContextSafe(ctx2);
	}
	await page.reload();
	await expect(page.locator('[data-testid^="bank-account-stripe-"]').filter({ hasText: `${STRIPE} · USD` })).toHaveCount(1);
	await capture(page, '02-liste-comptes-stripe');
});

test('2 — ventes des boutiques ; rapport sans source_id refusé ; import par l’écran', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const sale = (entryDate: string, description: string, ledger: number, amount: string, currency?: string, rate?: string) => {
			const chf = rate ? (Number(amount) * Number(rate)).toFixed(2) : amount;
			return api(ctx, 'post', '/api/v1/journal-entries', {
				entryDate,
				journal: 'Ventes',
				description,
				lines: [
					{
						accountId: ledger,
						debit: chf,
						credit: '0',
						...(currency ? { foreign: { amount, rate, rateSource: 'manual' } } : {}),
					},
					{ accountId: ids.revenue, debit: '0', credit: chf },
				],
			});
		};
		await sale('2020-01-29', 'Commande A ch_TEST0001', ids.chf, '100.00');
		await sale('2020-01-30', 'Commande B ch_TEST0002', ids.chf, '50.00');
		await sale('2020-02-05', 'Commande C ch_TEST0003', ids.eur, '200.00', 'EUR', '0.95');
		await sale('2020-02-12', 'Commande E ch_TEST0004', ids.usd, '40.00', 'USD', '0.90');
		// Une vente qu'aucune charge du rapport ne porte.
		await sale('2020-02-14', 'Commande Z ch_TEST0050', ids.chf, '30.00');
	} finally {
		await disposeContextSafe(ctx);
	}

	await page.goto('/reconciliation/stripe');
	await expect(page.getByTestId('stripe-account')).toHaveValue(STRIPE);
	await expect(page.getByTestId('stripe-hint')).toContainText('importez-les avant le rapport Stripe');
	const fy = page.getByTestId('stripe-fiscal-year');
	await fy.selectOption({ label: (await fy.locator('option').first().textContent())!.trim() });
	// Le rapport sans source_id : refusé, la marche à suivre dans Stripe, rien d'importé.
	await page.getByTestId('stripe-file-input').setInputFiles(FIXTURE_SANS_SOURCE);
	await expect(page.getByTestId('stripe-import-error')).toContainText('ajoutez la colonne source_id');
	await captureOf(page, 'stripe-import-error', '03-rapport-sans-source-id');
	await page.getByTestId('stripe-file-input').setInputFiles(FIXTURE);
	await expect(page.getByTestId('stripe-import-report')).toBeVisible();
	await expect(page.getByTestId('stripe-import-error')).toHaveCount(0);
	await expect(page.getByTestId('stripe-import-report-CHF')).toHaveText('CHF : 8 transaction(s) insérée(s), 0 doublon(s)');
	await expect(page.getByTestId('stripe-import-report-EUR')).toHaveText('EUR : 7 transaction(s) insérée(s), 0 doublon(s)');
	await expect(page.getByTestId('stripe-import-report-USD')).toHaveText('USD : 5 transaction(s) insérée(s), 0 doublon(s)');
	await expect(page.getByTestId('stripe-import-report-payout-po_TEST0001')).toContainText('4 ligne(s), net 125.15 CHF');
	await expect(page.getByTestId('stripe-import-report-payout-po_TEST0002')).toContainText('3 ligne(s), net 270.30 EUR');
	await capture(page, '04-compte-rendu-import');
});

test('3 — revue : propositions, écarts, à examiner ; tout accepter', async ({ page }) => {
	await login(page);
	await page.goto('/reconciliation/stripe');
	const proposals = page.getByTestId('stripe-proposals-table');
	await expect(proposals).toBeVisible();
	await expect(proposals).toContainText('Rattachement à la vente n°');
	await expect(proposals).toContainText('Frais');
	await expect(proposals).toContainText('Versement vers Banque des versements');
	await expect(proposals).toContainText('Versement vers Wise EUR');
	await expect(proposals.locator('tbody tr').filter({ hasText: 'Versement vers' })).toHaveCount(2);
	await capture(page, '05-propositions');
	const gaps = page.getByTestId('stripe-gaps-table');
	await expect(gaps).toContainText('Charge sans vente');
	await expect(gaps).toContainText('Vente sans charge');
	await expect(gaps).toContainText('ch_TEST0050');
	await captureOf(page, 'stripe-gaps', '06-ecarts');
	const toReview = page.getByTestId('stripe-to-review-table');
	await expect(toReview).toContainText('Remboursement');
	await expect(toReview).toContainText('compte de versement');
	await expect(toReview).toContainText('compte de frais');
	await captureOf(page, 'stripe-to-review', '07-a-examiner');
	await expect(page.locator('body')).not.toContainText(/automatiquement/i);

	await page.getByTestId('stripe-select-all').click();
	await page.getByTestId('stripe-accept').click();
	await expect(page.getByTestId('stripe-accept-report')).toContainText('0 refusée(s)');
	await expect(page.getByTestId('stripe-accept-failed')).toHaveCount(0);
	await expect(page.getByTestId('stripe-proposals-empty')).toBeVisible();
	await capture(page, '08-compte-rendu-acceptation');
});

test('4 — versements sans réception : rattachés à leur réception, les écarts disparaissent', async ({ page }) => {
	await login(page);
	await page.goto('/reconciliation/stripe');
	const gaps = page.getByTestId('stripe-gap-payout_without_receipt');
	await expect(gaps).toHaveCount(2);
	await expect(gaps.first()).toContainText('Versement sans réception');
	// Le versement EUR mène à l'import du relevé Wise, le versement CHF à la réconciliation.
	const versWise = page.getByTestId('stripe-gap-receipt-import');
	const gapEur = gaps.filter({ has: versWise });
	const gapChf = gaps.filter({ hasNot: versWise });
	await expect(gapEur).toHaveCount(1);
	await expect(gapEur.getByTestId('stripe-gap-receipt-import')).toHaveAttribute('href', '/reconciliation/wise');
	await expect(gapChf.getByTestId('stripe-gap-receipt-links').locator('a').last()).toHaveAttribute('href', '/reconciliation');
	await captureOf(page, 'stripe-gaps', '09-versement-sans-reception');

	const ctx = await authedApiContext(page);
	let year: number;
	let versementEur: number;
	let ecritures: number;
	try {
		ecritures = await nombreEcritures(ctx);
		const years = await api<Array<{ id: number; startDate: string; endDate: string }>>(ctx, 'get', '/api/v1/fiscal-years');
		year = years.find((y) => y.startDate <= '2020-02-03' && '2020-02-03' <= y.endDate)!.id;
		const review = await api<{ gaps: Array<{ code: string; details?: { payoutId?: string; journalEntryId?: number } }> }>(
			ctx,
			'get',
			`/api/v1/stripe/review?account=${encodeURIComponent(STRIPE)}&fiscalYearId=${year}`,
		);
		const versement = (payoutId: string) =>
			review.gaps.find((g) => g.code === 'payout_without_receipt' && g.details?.payoutId === payoutId)!.details!.journalEntryId!;
		const entryId = versement('po_TEST0001');
		versementEur = versement('po_TEST0002');
		// La réception du versement CHF, saisie à la main sur la banque des versements.
		const imported = await api<{ id: number }>(ctx, 'post', '/api/v1/bank-imports/manual', {
			bankAccountId: ids.bank,
			periodFrom: '2020-02-04',
			periodTo: '2020-02-04',
			statementNumber: null,
			openingBalance: '0.00',
			closingBalance: '125.15',
			lines: [
				{
					bookingDate: '2020-02-04',
					valueDate: '2020-02-04',
					details: 'Versement Stripe po_TEST0001',
					counterpartyName: 'Stripe',
					reference: null,
					amount: '125.15',
					direction: 'credit',
				},
			],
			confirmDuplicateFile: false,
			confirmDuplicateLines: false,
			confirmOpeningBalanceGap: false,
		});
		const detail = await api<{ transactions: Array<{ id: number }> }>(ctx, 'get', `/api/v1/bank-imports/${imported.id}`);
		await api(ctx, 'post', `/api/v1/reconciliation/transactions/${detail.transactions[0].id}/link-entry`, {
			journalEntryId: entryId,
		});
		expect(await nombreEcritures(ctx), 'le rattachement ne passe aucune écriture').toBe(ecritures);
	} finally {
		await disposeContextSafe(ctx);
	}
	await page.reload();
	await expect(gaps).toHaveCount(1);
	await expect(gapEur).toHaveCount(1);

	// La réception EUR : le relevé Wise importé à l'écran, sa proposition acceptée à l'écran.
	await page.goto('/reconciliation/wise');
	await expect(page.getByTestId('wise-account')).toHaveValue(WISE);
	await page.getByTestId('wise-fiscal-year').selectOption(String(year));
	await page.getByTestId('wise-file-input').setInputFiles({ name: 'wise-eur.csv', mimeType: 'text/csv', buffer: releveWiseEur() });
	await expect(page.getByTestId('wise-import-report-file-EUR')).toContainText('EUR : 1 transaction(s) insérée(s), 0 doublon(s)');
	const ctx2 = await authedApiContext(page);
	try {
		const wise = await api<{ proposals: Array<{ type: string; journalEntryId?: number; transaction: { id: number } }> }>(
			ctx2,
			'get',
			`/api/v1/wise/review?account=${encodeURIComponent(WISE)}&fiscalYearId=${year}`,
		);
		expect(wise.proposals).toHaveLength(1);
		expect(wise.proposals[0]).toMatchObject({ type: 'link_entry', journalEntryId: versementEur });
		const reception = wise.proposals[0].transaction.id;
		await page.getByTestId(`wise-check-${reception}`).check();
		await capture(page, '10-reception-wise-eur');
		await page.getByTestId('wise-accept').click();
		await expect(page.getByTestId('wise-accept-report')).toHaveText('1 proposition(s) acceptée(s), 0 refusée(s).');
		expect(await nombreEcritures(ctx2), 'le rattachement ne passe aucune écriture').toBe(ecritures);
	} finally {
		await disposeContextSafe(ctx2);
	}
	await page.goto('/reconciliation/stripe');
	await expect(page.getByTestId('stripe-gaps')).toBeVisible();
	await expect(gaps).toHaveCount(0);
	await capture(page, '11-apres-receptions');
});
