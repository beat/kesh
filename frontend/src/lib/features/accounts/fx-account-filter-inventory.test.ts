/**
 * Story 37-3b (AC-4, NFR-37-3b-3) — garde d'inventaire des sélecteurs de comptes.
 *
 * Tout fichier `.svelte` ou `.ts` de `src/` (hors tests) qui **importe**
 * `fetchAccounts`, `AccountAutocomplete` ou `linkableLedgerAccounts`, ou qui
 * **déclare une prop** de type `AccountResponse[]` (`readonly` admis), porte :
 *
 * - une **marque** de filtre des comptes en devise : `withoutForeignCurrency`,
 *   `isForeignCurrencyAccount`, `excludeForeignCurrency`, les filtres centraux
 *   `linkableLedgerAccounts` et `counterpartyAccounts`, ou un
 *   `<AccountAutocomplete` (qui filtre par défaut) ;
 * - ou une **exemption justifiée** : un commentaire `fx-filtre-comptes : exempté —`
 *   suivi de sa raison.
 *
 * L'exemption vaut pour **une** liste, non pour le fichier (#2012) : le commentaire
 * est collé à la déclaration qu'il exempte, sans ligne vide. Une déclaration est un
 * état, une variable ou une prop de type `AccountResponse[]`, ou une variable qui
 * reçoit `fetchAccounts(…)` ; dans un fichier qui n'en a pas, l'appel de
 * `fetchAccounts`. Une seconde liste ajoutée à un fichier
 * exempté demande donc sa marque ou sa propre exemption, et une exemption qui ne
 * touche aucune déclaration est une faute.
 *
 * Un fichier qui **désactive** le filtre (`excludeForeignCurrency={false}` ou
 * `={!…}`) doit porter l'exemption. Le test lit le source : il ne se fie pas à la
 * liste du Change Log.
 *
 * Limites : la marque se cherche dans le code du fichier entier (commentaires ôtés) ;
 * elle ne dit pas laquelle de ses listes elle filtre. Les déclarations se lisent ligne
 * par ligne : une liste reçue autrement sans type écrit (`Promise.all`, `.then`) ne
 * compte pas à côté d'une liste typée.
 */
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

const ROOT = join(process.cwd(), 'src');

const IMPORT_RE = /import\s[^;]*\b(fetchAccounts|AccountAutocomplete|linkableLedgerAccounts)\b[^;]*from\s/;
const PROP_RE = /^\s*\w+\??\s*:\s*(readonly\s+)?AccountResponse\[\]\s*;/m;
/** La même prop écrite sur une ligne : `let { a }: { a: AccountResponse[] } = $props()`. */
const INLINE_PROP_RE = /\{[^}]*\b\w+\??\s*:\s*(readonly\s+)?AccountResponse\[\][^}]*\}\s*=\s*\$props\(/;
const MARKS = [
	'withoutForeignCurrency',
	'isForeignCurrencyAccount',
	'excludeForeignCurrency',
	'linkableLedgerAccounts',
	'counterpartyAccounts',
	'<AccountAutocomplete',
];
const DISABLED_RE = /excludeForeignCurrency=\{\s*(false|!)/;
const EXEMPT_RE = /fx-filtre-comptes : exempté — \S/;
/** Une liste de comptes : état, variable (hors `$derived`, qui part d'une autre liste), prop ou lecture. */
const LIST_RES = [
	/^\s*let\s+\w+\s*=\s*\$state(\.raw)?<\s*(readonly\s+)?AccountResponse\[\]/,
	/^\s*(let|const)\s+\w+\s*:\s*(readonly\s+)?AccountResponse\[\][^=]*=(?!\s*\$derived)/,
	/^\s*\w+\??\s*:\s*(readonly\s+)?AccountResponse\[\](\s*\|\s*(null|undefined))?\s*;/,
	INLINE_PROP_RE,
	/^\s*(const|let)\s+\w+\s*=\s*(await\s+)?fetchAccounts\(/,
];
const FETCH_CALL_RE = /\bfetchAccounts\(/;

/** Fichier de test (exclu de la garde). */
export function isTestFile(path: string): boolean {
	return /\.test\.(ts|svelte)$|\.spec\.ts$|test-helper|\.test-fixtures\.ts$/.test(path);
}

/**
 * Le fichier relève-t-il de la garde ? Un `.svelte` ou un `.ts` qui importe l'un des
 * trois symboles ; un `.svelte` qui déclare une prop `AccountResponse[]`. Un `.ts` qui
 * ne fait que **prendre** une liste de comptes (paramètre, champ d'un type d'entrée)
 * ne déclare pas de prop : hors garde, sauf import.
 */
export function isCandidate(path: string, source: string): boolean {
	if (isTestFile(path)) return false;
	if (!/\.(svelte|ts)$/.test(path)) return false;
	return IMPORT_RE.test(source) || (path.endsWith('.svelte') && (PROP_RE.test(source) || INLINE_PROP_RE.test(source)));
}

type Verdict = 'unmarked' | 'disabled-without-exemption' | 'orphan-exemption' | null;

/** Pour chaque ligne : est-elle entièrement un commentaire (`//`, bloc ou HTML) ? */
function commentLines(lines: readonly string[]): boolean[] {
	let end: string | null = null;
	return lines.map((line) => {
		const text = line.trim();
		if (end === null) {
			if (text.startsWith('//')) return true;
			end = text.startsWith('/*') ? '*/' : text.startsWith('<!--') ? '-->' : null;
			if (end === null) return false;
		}
		if (text.includes(end)) end = null;
		return true;
	});
}

/** Le verdict de la garde pour un fichier candidat : `null` s'il est en règle. */
export function verdict(source: string): Verdict {
	const lines = source.split('\n');
	const comment = commentLines(lines);
	const matching = (res: RegExp[]) =>
		lines.flatMap((line, i) => (!comment[i] && res.some((re) => re.test(line)) ? [i] : []));
	const lists = matching(LIST_RES);
	const declarations = lists.length > 0 ? lists : matching([FETCH_CALL_RE]);

	const used = new Set<number>();
	const bare = declarations.filter((declaration) => {
		let exempt = false;
		for (let i = declaration - 1; i >= 0 && comment[i]; i--) {
			if (EXEMPT_RE.test(lines[i])) {
				used.add(i);
				exempt = true;
			}
		}
		return !exempt;
	});
	if (lines.some((line, i) => EXEMPT_RE.test(line) && !used.has(i))) return 'orphan-exemption';

	const code = lines.filter((_, i) => !comment[i]).join('\n');
	if (DISABLED_RE.test(code) && used.size === 0) return 'disabled-without-exemption';
	if (declarations.length > 0 && bare.length === 0) return null;
	return MARKS.some((m) => code.includes(m)) ? null : 'unmarked';
}

function walk(dir: string, out: string[]): string[] {
	for (const name of readdirSync(dir)) {
		const p = join(dir, name);
		if (statSync(p).isDirectory()) walk(p, out);
		else out.push(p);
	}
	return out;
}

describe('garde des sélecteurs de comptes en devise (AC-4)', () => {
	const files = walk(ROOT, []);
	const candidates = files
		.map((p) => ({ path: relative(process.cwd(), p), source: readFileSync(p, 'utf8') }))
		.filter((f) => isCandidate(f.path, f.source));

	it('trouve les sélecteurs connus (la garde ne tourne pas à vide)', () => {
		const paths = candidates.map((c) => c.path);
		for (const attendu of [
			'src/lib/components/invoices/InvoiceForm.svelte',
			'src/lib/features/invoices/SettleInvoiceDialog.svelte',
			'src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte',
			'src/lib/features/reconciliation/rules/RuleFormModal.svelte',
			'src/lib/features/settings/CurrencySettingsSection.svelte',
			'src/routes/(app)/settings/opening-balances/+page.svelte',
			'src/routes/onboarding/+page.svelte',
			'src/lib/features/journal-entries/JournalEntryForm.svelte',
		]) {
			expect(paths).toContain(attendu);
		}
		expect(candidates.length).toBeGreaterThanOrEqual(30);
	});

	it('chaque sélecteur filtre les comptes en devise, ou porte une exemption justifiée', () => {
		const fautifs = candidates
			.map((c) => ({ path: c.path, v: verdict(c.source) }))
			.filter((c) => c.v !== null);
		expect(fautifs).toEqual([]);
	});

	it("règles de détection : prop `readonly`, fichiers de test, aides `.ts` sans import", () => {
		expect(isCandidate('src/x/A.svelte', 'let { accounts }: Props;\n\taccounts: readonly AccountResponse[];')).toBe(
			true,
		);
		// La prop écrite sur une ligne fait relever le fichier de la garde (#2012).
		const surUneLigne = '\tlet { accounts }: { accounts: AccountResponse[] } = $props();\n<select></select>';
		expect(isCandidate('src/x/B.svelte', surUneLigne)).toBe(true);
		expect(verdict(surUneLigne)).toBe('unmarked');
		expect(isCandidate('src/x/Host.test.svelte', "import AccountAutocomplete from './A.svelte';")).toBe(false);
		expect(isCandidate('src/x/a.test.ts', "import { fetchAccounts } from './api';")).toBe(false);
		// Une aide `.ts` qui PREND un `AccountResponse[]` en paramètre ne déclare pas de prop.
		expect(isCandidate('src/x/helper.ts', 'export function f(accounts: AccountResponse[]): void {}')).toBe(false);
		// … ni en champ d'un type d'entrée (`conversion.ts`, `ConversionContext`).
		expect(isCandidate('src/x/ctx.ts', 'interface C {\n\taccounts: AccountResponse[];\n}')).toBe(false);
		for (const aide of [
			'src/lib/features/accounts/account-label.ts',
			'src/lib/features/accounts/account-options.ts',
			'src/lib/features/accounts/account-validity.ts',
			'src/lib/features/accounts/accounts.api.ts',
			'src/lib/features/opening-balances/opening-balances-totals.ts',
			'src/lib/features/bank-accounts/format.ts',
			'src/lib/features/reconciliation/reconciliation-counterparties.ts',
		]) {
			const source = readFileSync(join(process.cwd(), aide), 'utf8');
			expect(isCandidate(aide, source), aide).toBe(false);
		}
	});

	it('verdicts : marque, exemption, désactivation sans exemption', () => {
		expect(verdict('<AccountAutocomplete {accounts} />')).toBeNull();
		expect(verdict('const x = withoutForeignCurrency(accounts);')).toBeNull();
		expect(verdict('fetchAccounts()')).toBe('unmarked');
		expect(verdict('<AccountAutocomplete excludeForeignCurrency={false} />')).toBe(
			'disabled-without-exemption',
		);
		expect(
			verdict(
				'// fx-filtre-comptes : exempté — saisie en devise\naccounts: AccountResponse[];\n<AccountAutocomplete excludeForeignCurrency={false} />',
			),
		).toBeNull();
		// Une marque citée en commentaire ne filtre rien.
		expect(verdict('// voir withoutForeignCurrency\nfetchAccounts()')).toBe('unmarked');
	});

	it('#2012 : l’exemption ne couvre que la liste qui la suit', () => {
		const exemptee =
			"// fx-filtre-comptes : exempté — libellés,\n// comptes en devise compris.\nlet accounts = $state<AccountResponse[]>([]);\n";
		expect(verdict(exemptee)).toBeNull();
		for (const seconde of [
			'let choix = $state<AccountResponse[]>([]);',
			'let choix = $state<AccountResponse[] | null>(null);',
			'let choix: AccountResponse[] = [];',
			'choix?: readonly AccountResponse[];',
			'let { choix }: { choix: AccountResponse[] } = $props();',
			'const choix = await fetchAccounts();',
		]) {
			expect(verdict(exemptee + seconde), seconde).toBe('unmarked');
			expect(verdict(exemptee + seconde + '\nconst c = withoutForeignCurrency(choix);'), seconde).toBeNull();
		}
		// Une liste dérivée part d'une liste déjà jugée.
		expect(verdict(exemptee + 'let tries: AccountResponse[] = $derived(sort(accounts));')).toBeNull();
	});

	it('#2012 : une exemption sans déclaration collée est une faute', () => {
		const exemption = '// fx-filtre-comptes : exempté — libellés.\n';
		expect(verdict(exemption + '\nlet accounts = $state<AccountResponse[]>([]);')).toBe('orphan-exemption');
		expect(verdict(exemption + 'let id = 0;\nlet accounts: AccountResponse[] = [];')).toBe('orphan-exemption');
		// Sans liste déclarée, elle se colle à l'appel.
		expect(verdict(exemption + 'const accounts = await fetchAccounts(true);')).toBeNull();
	});
});
