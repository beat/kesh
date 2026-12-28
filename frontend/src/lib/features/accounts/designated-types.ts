/**
 * Les types que les paramètres de facturation attendent des comptes qu'ils désignent (#1047), les
 * mêmes que le serveur (`CLAIM_SETTING_ACCOUNT_TYPES`, `VAT_SETTING_ACCOUNT_TYPES` et la route des
 * paramètres). Les codes sont ceux de `ACCOUNT_DESIGNATED_IN_SETTINGS`.
 */
import type { InvoiceSettingsResponse } from '$lib/features/invoices/invoices.types';
import type { AccountType } from './accounts.types';

const RESULT: AccountType[] = ['Expense', 'Revenue'];

const EXPECTED: [string, (s: InvoiceSettingsResponse) => number | null, AccountType[]][] = [
	['receivable', (s) => s.defaultReceivableAccountId, ['Asset']],
	['revenue', (s) => s.defaultRevenueAccountId, ['Revenue']],
	['vatPayable', (s) => s.defaultVatPayableAccountId, ['Liability']],
	['vatRecoverable', (s) => s.defaultVatRecoverableAccountId, ['Asset']],
	['vatDecompte', (s) => s.defaultVatDecompteAccountId, ['Liability']],
	['payable', (s) => s.defaultPayableAccountId, ['Liability']],
	['rounding', (s) => s.defaultRoundingAccountId, RESULT],
	['discount', (s) => s.defaultDiscountAccountId, RESULT],
	['bankFees', (s) => s.defaultBankFeesAccountId, RESULT],
	['badDebt', (s) => s.defaultBadDebtAccountId, RESULT],
];

/** Les réglages qui désignent le compte et n'admettraient plus le type `next`. */
export function settingsRefusingType(
	settings: InvoiceSettingsResponse,
	accountId: number,
	next: AccountType,
): string[] {
	return EXPECTED.filter(
		([, designated, types]) => designated(settings) === accountId && !types.includes(next),
	).map(([code]) => code);
}
