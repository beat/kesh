import { describe, expect, it } from 'vitest';
import { equityRoleOnAsset, otherClass } from './plan-warnings';
import independant from '../../../../../crates/kesh-core/assets/charts/independant.json';
import pme from '../../../../../crates/kesh-core/assets/charts/pme.json';
import association from '../../../../../crates/kesh-core/assets/charts/association.json';

describe('otherClass (#1434)', () => {
	it.each([
		['6500', '65', false],
		['6500', '1', true],
		[' 6500 ', '6', false],
		['', '6', false],
		['A100', '6', false],
	])('%s sous %s : %s', (n, parent, attendu) => {
		expect(otherClass(n, parent)).toBe(attendu);
	});

	it('les trois plans livrés ne déclenchent aucun avis', () => {
		for (const plan of [pme, association, independant] as { number: string; parentNumber: string | null }[][]) {
			expect(plan.filter((c) => c.parentNumber !== null && otherClass(c.number, c.parentNumber))).toEqual([]);
		}
	});
});

describe('equityRoleOnAsset (#276)', () => {
	it.each(['EquityCapital', 'EquityOther', 'RetainedEarnings', 'CurrentYearResult'] as const)('%s : actif seulement', (role) => {
		expect(equityRoleOnAsset('Asset', role)).toBe(true);
		expect(equityRoleOnAsset('Liability', role)).toBe(false);
	});
	it('un autre rôle, ou aucun : rien', () => {
		expect(equityRoleOnAsset('Asset', 'Receivable')).toBe(false);
		expect(equityRoleOnAsset('Asset', null)).toBe(false);
	});
});
