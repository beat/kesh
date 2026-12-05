// Story 88-2 (AC-7) — ce que la fiche dit d'un gel : la cause la plus stricte
// du geste « montants », ce qui reste permis, les autres gels en une ligne, et
// la règle qui évite de dire deux fois la même cause avec le motif de
// `modificationBlockedBy`. Le mock i18n rend le repli, variables remplacées.

import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_: string, k: string) => String(args[k] ?? ''))
			: fallback
}));

import {
	editPermissionNotice,
	freezeCauseLabel,
	modificationReasonRepeatsNotice
} from './edit-permission-messages';
import type { EditPermission, FreezeCause } from './journal-entries.types';

const PERMIS = { verdict: 'allowed', cause: null } as const;

const COMPLET: FreezeCause = {
	code: 'ACCOUNT_FROZEN_FULL',
	label: '3000',
	details: { accountId: 9, accountNumber: '3000', through: '2026-03-31' }
};
const MONTANTS: FreezeCause = {
	code: 'ACCOUNT_FROZEN_AMOUNTS',
	label: '1000',
	details: { accountId: 8, accountNumber: '1000', through: '2026-06-30' }
};
const VERROU: FreezeCause = {
	code: 'PERIOD_LOCKED',
	label: '2026-03-31',
	details: { through: '2026-03-31' }
};
const CLOS: FreezeCause = {
	code: 'FISCAL_YEAR_CLOSED',
	label: 'Exercice 2025',
	details: { fiscalYearName: 'Exercice 2025' }
};
const POSTERIEUR: FreezeCause = {
	code: 'LATER_FISCAL_YEAR_CLOSED',
	label: 'Exercice 2027',
	details: { fiscalYearName: 'Exercice 2027' }
};

function permission(amounts: FreezeCause | null, freezes: FreezeCause[]): EditPermission {
	return {
		amounts: amounts ? { verdict: 'refused', cause: amounts } : PERMIS,
		vatAttributes: PERMIS,
		otherAttributes: PERMIS,
		freezes
	};
}

describe('freezeCauseLabel — une phrase par cause', () => {
	it.each([
		[COMPLET, 'Le compte 3000 est gelé complètement jusqu’au 31.03.2026'],
		[MONTANTS, 'Les montants du compte 1000 sont gelés jusqu’au 30.06.2026'],
		[VERROU, 'La période est verrouillée jusqu’au 31.03.2026'],
		[CLOS, 'L’exercice Exercice 2025 est clôturé'],
		[POSTERIEUR, 'L’exercice postérieur Exercice 2027 est clôturé']
	] as const)('%o', (cause, attendu) => {
		expect(freezeCauseLabel(cause)).toContain(attendu);
	});

	it('une cause inconnue (bundle périmé) rend une chaîne vide', () => {
		expect(freezeCauseLabel({ code: 'AUTRE' as FreezeCause['code'], label: null, details: null })).toBe(
			''
		);
	});
});

describe('editPermissionNotice — la cause, ce qui reste permis, les autres gels', () => {
	it('aucun gel sur les montants : rien à dire', () => {
		expect(editPermissionNotice(permission(null, []))).toBeNull();
	});

	it('gel des montants : le journal, le libellé et les comptes analytiques restent modifiables', () => {
		const n = editPermissionNotice(permission(MONTANTS, [MONTANTS]))!;
		expect(n.cause).toContain('Les montants du compte 1000 sont gelés jusqu’au 30.06.2026');
		expect(n.remaining).toContain('le journal, le libellé et les comptes analytiques restent modifiables');
		expect(n.others).toBeNull();
	});

	it.each([COMPLET, VERROU, CLOS, POSTERIEUR])(
		'gel complet, gel d’exercice ou verrou : l’écriture est en lecture seule (%o)',
		(cause) => {
			const n = editPermissionNotice(permission(cause, [cause]))!;
			expect(n.remaining).toContain('L’écriture est en lecture seule');
			expect(n.remaining).not.toContain('tout');
		}
	);

	it('deux gels : la cause la plus stricte, puis « Aussi : » l’autre', () => {
		const n = editPermissionNotice(permission(COMPLET, [COMPLET, VERROU]))!;
		expect(n.cause).toContain('compte 3000');
		expect(n.others).toBe('Aussi : La période est verrouillée jusqu’au 31.03.2026.');
	});
});

describe('modificationReasonRepeatsNotice — la même cause ne se dit pas deux fois', () => {
	it.each([
		['ACCOUNT_FROZEN_FULL', COMPLET, true],
		['PERIOD_LOCKED', VERROU, true],
		['FISCAL_YEAR_CLOSED', CLOS, true],
		['LATER_FISCAL_YEAR_CLOSED', POSTERIEUR, true],
		['OWNED_BY_INVOICE', MONTANTS, false],
		['PERIOD_LOCKED', COMPLET, false]
	] as const)('%s face à %o → %s', (motif, cause, attendu) => {
		expect(modificationReasonRepeatsNotice(motif, permission(cause, [cause]))).toBe(attendu);
	});

	it('montants permis : le motif reste seul', () => {
		expect(modificationReasonRepeatsNotice('OWNED_BY_INVOICE', permission(null, []))).toBe(false);
	});

	it('editPermission absent (serveur plus ancien) : le motif reste seul', () => {
		expect(modificationReasonRepeatsNotice('PERIOD_LOCKED', undefined)).toBe(false);
	});
});
