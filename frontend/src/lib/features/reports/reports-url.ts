/**
 * Story 55-1a (D1, D5) — l'état des Rapports dans l'URL : deux fonctions pures, la lecture
 * (`parseReportUrl`) et l'écriture (`buildReportSearch`), et ce qui en dépend (la période d'un
 * onglet classique déduite de l'URL, l'exercice qui contient une date). Aucun état, aucun `goto` : la
 * page appelle ces fonctions, et seulement elle.
 *
 * **Ordre canonique** : `tab`, `project` et `mode` (rapports par compte analytique, #1729), `fy`, `accountId`, `from`, `to`, `includeZero`, puis, sur les onglets
 * groupés (Story 55-1b), la présentation `view`, `level`, `subtotals`, `open`, `closed`, et, en dernier,
 * l'écriture surlignée `entryId` du grand livre d'un compte (Story 56-1, D2) ; forme de
 * `URLSearchParams.toString()` (la virgule des listes s'écrit `%2C`, la lecture accepte aussi la virgule brute). Pour le grand livre, il rend exactement la sortie historique de
 * `ledgerHref` (`tab`, `accountId`, `from`, `to`), et `build(parse(u)) === u` pour toute URL canonique.
 */

import { estDateStockable } from '$lib/shared/utils/date-filtre';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { parsePositiveSafeInt } from '$lib/shared/navigation/positive-int';
import { GROUPED_REPORTS, groupingFromParams, type GroupedReport } from './reports-grouping';
import type { GroupingParams, ProjectReportMode, ProjectReportType } from './reports.types';

/**
 * Les huit onglets de la page des Rapports, dans l'ordre de l'écran (Story 83-6 : l'onglet TVA est retiré, le
 * décompte vit sur `/vat`). La seule liste : la page en tire ses onglets (#1734).
 */
export const REPORT_TABS = [
	'balance-sheet',
	'income-statement',
	'trial-balance',
	'journals',
	'project-expenses',
	'project-return',
	'aged-receivables',
	'general-ledger',
] as const;

/** L'identifiant d'un onglet. */
export type TabId = (typeof REPORT_TABS)[number];

/** Les onglets « classiques » : une période dans un seul exercice (`fiscalYearId` exigé par l'API). */
export type ClassicTab = GroupedReport | 'journals';

const CLASSIC: readonly TabId[] = [...GROUPED_REPORTS, 'journals'];

/**
 * Story 55-1b (D4) — la présentation d'un rapport groupé dans l'URL : les paramètres de regroupement
 * envoyés à l'API (hiérarchie montrée), ou `'flat'` (hiérarchie masquée, aucun paramètre envoyé).
 */
export type Presentation = GroupingParams | 'flat';

/** Les paramètres de présentation, dans leur ordre canonique. */
export const PRESENTATION_PARAMS = ['view', 'level', 'subtotals', 'open', 'closed'] as const;

/** Vrai pour un onglet qui a une présentation groupée (Epic 46, {@link GROUPED_REPORTS}). */
export function isGroupedReport(tab: TabId): tab is GroupedReport {
	return (GROUPED_REPORTS as readonly TabId[]).includes(tab);
}

/** Vrai pour un identifiant d'onglet connu. */
export function isTabId(value: string | null | undefined): value is TabId {
	return value != null && (REPORT_TABS as readonly string[]).includes(value);
}

/** Vrai pour un onglet classique. */
export function isClassicTab(tab: TabId): tab is ClassicTab {
	return CLASSIC.includes(tab);
}

/** Vrai pour un rapport par compte analytique. */
export function isProjectReport(tab: TabId): tab is ProjectReportType {
	return tab === 'project-expenses' || tab === 'project-return';
}

/** Ce que les règles lisent d'un exercice. */
export type ExerciceBornes = Pick<FiscalYearResponse, 'id' | 'name' | 'startDate' | 'endDate'>;

/** L'exercice qui contient une date (`startDate ≤ date ≤ endDate`), ou `null`. */
export function exerciceDe(
	date: string,
	fiscalYears: readonly ExerciceBornes[],
): ExerciceBornes | null {
	return fiscalYears.find((fy) => fy.startDate <= date && date <= fy.endDate) ?? null;
}

/** Les paramètres d'une URL des Rapports, chacun jugé seul : invalide ou étranger à l'onglet → absent. */
export interface ReportUrlParams {
	/** L'onglet, `null` s'il manque ou est inconnu. */
	tab: TabId | null;
	/** #1729 — le compte analytique d'un rapport par compte analytique ; `null` sinon. */
	project: number | null;
	/** #1729 — son mode ; `null` s'il manque, s'il est inconnu, ou sans `project`. */
	mode: ProjectReportMode | null;
	/** L'exercice (onglets classiques, rapports par compte analytique en mode *Exercice*), un identifiant connu ; `null` sinon. */
	fy: number | null;
	/** Les dates (mêmes onglets, et grand livre), `estDateStockable` ; `null` sinon. */
	from: string | null;
	to: string | null;
	/** Le compte du grand livre ; `null` sinon. */
	accountId: number | null;
	/** « Comptes sans mouvement » du grand livre (`includeZero=1`). */
	includeZero: boolean;
	/**
	 * Story 55-1b — la présentation (onglets groupés) : `null` si l'adresse n'en porte aucun champ
	 * valide ({@link groupingFromParams}, `anyValid` faux) ; `'flat'` pour `view=flat`, les autres champs
	 * étant alors ignorés ; sinon la vue de l'adresse, les champs absents à leur valeur par défaut.
	 */
	presentation: Presentation | null;
	/**
	 * Story 56-1 (D2, AC-1) — l'écriture surlignée du grand livre : valide seulement sur l'onglet
	 * `general-ledger`, avec `accountId` et les deux dates ; `null` sinon. Elle n'entre pas dans la clé de
	 * requête (C-56-1-1) : le surlignage n'est pas un autre rapport.
	 */
	entryId: number | null;
}

/** Un entier strictement positif sûr, ou `null` (l'analyseur partagé, Story 56-1). */
const entier = parsePositiveSafeInt;

/**
 * Lit une URL des Rapports (D5) : chaque paramètre est jugé seul, une valeur invalide ou qui ne sert
 * pas l'onglet est traitée comme absente. `fy` n'est valide que s'il désigne un exercice connu.
 */
export function parseReportUrl(
	search: URLSearchParams,
	fiscalYearIds: readonly number[],
): ReportUrlParams {
	const raw = search.get('tab');
	const tab = isTabId(raw) ? raw : null;
	const project = tab !== null && isProjectReport(tab) ? entier(search.get('project')) : null;
	const mode = project !== null ? modeOf(search.get('mode')) : null;
	const ledger = tab === 'general-ledger';
	const unExercice = tab !== null && (isClassicTab(tab) || mode === 'fiscal_year');
	const datee = unExercice || ledger;
	const fy = unExercice ? entier(search.get('fy')) : null;
	const rawFrom = search.get('from');
	const rawTo = search.get('to');
	const from = datee && estDateStockable(rawFrom) ? rawFrom : null;
	const to = datee && estDateStockable(rawTo) ? rawTo : null;
	const accountId = ledger ? entier(search.get('accountId')) : null;
	return {
		tab,
		project,
		mode,
		fy: fy !== null && fiscalYearIds.includes(fy) ? fy : null,
		from,
		to,
		accountId,
		includeZero: ledger && search.get('includeZero') === '1',
		presentation: tab !== null && isGroupedReport(tab) ? presentationOf(search) : null,
		// Story 56-1 (AC-1) — `get` rend la première valeur d'un paramètre répété.
		entryId: accountId !== null && from !== null && to !== null ? entier(search.get('entryId')) : null,
	};
}

/** Le mode d'un rapport par compte analytique, ou `null`. */
function modeOf(value: string | null): ProjectReportMode | null {
	return value === 'fiscal_year' || value === 'cumulative' ? value : null;
}

/** La présentation d'une adresse (règles de `reports-grouping.ts`, aucune copie ici). */
function presentationOf(search: URLSearchParams): Presentation | null {
	const { view, anyValid } = groupingFromParams(search);
	if (!anyValid) return null;
	if (!view.shown) return 'flat';
	return {
		detailLevel: view.detailLevel,
		subtotalPosition: view.subtotalPosition,
		open: view.open,
		closed: view.closed,
	};
}

/** Une liste d'identifiants écrite : croissante, sans doublon. */
function idList(ids: readonly number[]): string {
	return [...new Set(ids)].sort((a, b) => a - b).join(',');
}

/**
 * Écrit l'état d'un onglet en recherche canonique, sans le `?` : seuls les paramètres de l'onglet,
 * dans l'ordre canonique ; `includeZero` faux et les valeurs absentes ne s'écrivent pas.
 */
export function buildReportSearch(p: Partial<ReportUrlParams> & { tab: TabId }): string {
	const qs = new URLSearchParams({ tab: p.tab });
	const project = isProjectReport(p.tab) && p.project != null;
	if (project) qs.set('project', String(p.project));
	if (project && p.mode != null) qs.set('mode', p.mode);
	const classic = isClassicTab(p.tab) || (project && p.mode === 'fiscal_year');
	const ledger = p.tab === 'general-ledger';
	if (classic && p.fy != null) qs.set('fy', String(p.fy));
	if (ledger && p.accountId != null) qs.set('accountId', String(p.accountId));
	if ((classic || ledger) && p.from) qs.set('from', p.from);
	if ((classic || ledger) && p.to) qs.set('to', p.to);
	if (ledger && p.includeZero) qs.set('includeZero', '1');
	if (isGroupedReport(p.tab) && p.presentation != null) {
		if (p.presentation === 'flat') {
			qs.set('view', 'flat');
		} else {
			qs.set('view', 'grouped');
			qs.set('level', String(p.presentation.detailLevel));
			qs.set('subtotals', p.presentation.subtotalPosition);
			if (p.presentation.open.length > 0) qs.set('open', idList(p.presentation.open));
			if (p.presentation.closed.length > 0) qs.set('closed', idList(p.presentation.closed));
		}
	}
	// Story 56-1 (AC-1) — en dernier, et seulement pour le grand livre d'un compte sur une période complète.
	if (ledger && p.accountId != null && p.from && p.to && p.entryId != null) {
		qs.set('entryId', String(p.entryId));
	}
	return qs.toString();
}

/**
 * Story 55-1b — la recherche sans sa présentation : deux clés qui désignent **le même rapport** (onglet,
 * exercice, période, compte) ont la même partie « rapport », quelle que soit leur présentation.
 */
export function reportPart(search: string): string {
	const qs = new URLSearchParams(search);
	for (const name of PRESENTATION_PARAMS) qs.delete(name);
	qs.delete('entryId');
	return qs.toString();
}

/**
 * Story 56-1 (AC-2) — la clé de REQUÊTE d'une recherche : la recherche sans `entryId`. Deux adresses qui ne
 * diffèrent que par l'écriture surlignée désignent le même rapport.
 */
export function requestPart(search: string): string {
	const qs = new URLSearchParams(search);
	qs.delete('entryId');
	return qs.toString();
}

/** L'adresse d'une vue des Rapports : `/reports?<recherche canonique>`. */
export function reportHref(p: Partial<ReportUrlParams> & { tab: TabId }): string {
	return `/reports?${buildReportSearch(p)}`;
}

/** La période d'un onglet classique lue dans l'URL, et l'exercice qu'elle désigne. */
export interface ClassicPeriod {
	from: string;
	to: string;
	/** L'exercice qui contient les deux dates, `null` si elles tombent dans deux exercices ou hors exercice. */
	fy: number | null;
}

/**
 * La période d'un onglet classique, ou d'un rapport par compte analytique, d'après l'URL (AC-15) : les dates décident ; une date absente prend
 * la borne de `fy` ; sans date ni `fy` valide, `null` (aucun champ n'est modifié). Un `fy` qui contredit
 * les dates est remplacé par l'exercice des dates.
 */
export function resolveClassicPeriod(
	p: ReportUrlParams,
	fiscalYears: readonly ExerciceBornes[],
): ClassicPeriod | null {
	const fyBornes = p.fy === null ? null : (fiscalYears.find((f) => f.id === p.fy) ?? null);
	const from = p.from ?? fyBornes?.startDate ?? null;
	const to = p.to ?? fyBornes?.endDate ?? null;
	if (from === null || to === null) return null;
	const debut = exerciceDe(from, fiscalYears);
	const fin = exerciceDe(to, fiscalYears);
	const fy = debut && fin && debut.id === fin.id && from <= to ? debut.id : null;
	return { from, to, fy };
}
