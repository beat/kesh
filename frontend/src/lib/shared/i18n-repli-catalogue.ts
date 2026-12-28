/**
 * **Le repli d'une clé égal à sa valeur du catalogue, par préfixe d'écran** —
 * Story 32-10b (refs #723 ; #758), extrait de la garde de la 32-8c
 * (`features/mcp-sends/mcp-sends-i18n.test.ts`) pour être employé aussi par
 * celle de l'écran des prompts (`features/mcp-prompts/mcp-prompts-i18n.test.ts`).
 * Fiche 32-10b, AC-15 (b) : la 32-7, qui étend G13 par préfixe
 * (`PREFIXES_REPLI_EGAL_AU_CATALOGUE`, C-32-7-21), n'a pas fusionné.
 *
 * Ce que tient une garde qui l'emploie, pour un préfixe :
 * - pour chaque clé du préfixe relevée dans les sources de l'écran (lecteur commun
 *   `findCallSites` / `readFallback`), l'ensemble de ses replis littéraux est
 *   **exactement** `[valeur fr-CH]` ;
 * - l'ensemble des clés relevées est **égal**, dans les deux sens, à celui des clés
 *   du catalogue qui commencent par le préfixe — l'appartenance se juge par
 *   `startsWith`, jamais par une sous-chaîne.
 *
 * Hors de ces préfixes, `ecartsDesReplis` compare tous les replis littéraux (#758).
 *
 * ⚠️ Module de **test** : il lit le disque (`node:fs`) et n'est importé par aucun
 * code de l'application. Il vit ici, et non dans `scripts/`, parce que vitest est
 * borné à `src/` (même raison que `i18n-literal-reader.js`).
 */
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { findCallSites, readFallback, masquerCommentaires } from './i18n-literal-reader.js';
import { dansLePerimetreDeFichier } from './i18n-harvest.js';

/** Une source lue : son chemin et son texte. */
export interface SourceLue {
	chemin: string;
	texte: string;
}

/** Tous les fichiers d'un dossier, récursivement. */
export function fichiersDe(dossier: string): string[] {
	const sortie: string[] = [];
	for (const e of readdirSync(dossier, { withFileTypes: true })) {
		const chemin = join(dossier, e.name);
		if (e.isDirectory()) sortie.push(...fichiersDe(chemin));
		else sortie.push(chemin);
	}
	return sortie;
}

/**
 * Les valeurs d'un texte de catalogue `.ftl`, **lignes de continuation comprises**. Règle
 * commune aux trois analyseurs de catalogue — celui-ci, `catalogue_fr`
 * (`crates/kesh-api/tests/textes_coherents.rs`) et `valeurs_brutes` (`kesh-i18n`) : tête
 * `^([a-zA-Z][\w-]*) = ?(.*)$` ; une ligne qui commence par un blanc prolonge la valeur,
 * jointe par une espace sauf à une valeur encore vide (forme bloc) ; toute autre ligne —
 * tête, commentaire, ligne vide, `}` de sélecteur en colonne 0 — la clôt sans s'y ajouter.
 * Fonction pure.
 */
export function valeursDuCatalogue(texte: string): Map<string, string> {
	const valeurs = new Map<string, string>();
	let ouverte: string | null = null;
	for (const ligne of texte.split('\n')) {
		const m = /^([a-zA-Z][\w-]*) = ?(.*)$/.exec(ligne);
		if (m) {
			ouverte = m[1];
			valeurs.set(ouverte, m[2]);
		} else if (ouverte !== null && /^[ \t]/.test(ligne) && ligne.trim() !== '') {
			const deja = valeurs.get(ouverte)!;
			valeurs.set(ouverte, deja + (deja === '' ? '' : ' ') + ligne.trim());
		} else {
			ouverte = null;
		}
	}
	return valeurs;
}

/** Le catalogue d'une locale, lu sous `racineFtl`. */
export function catalogueDe(racineFtl: string, locale: string): Map<string, string> {
	return valeursDuCatalogue(readFileSync(join(racineFtl, locale, 'messages.ftl'), 'utf-8'));
}

/** Relève, pour chaque clé littérale, l'ensemble de ses replis littéraux. Fonction pure. */
export function releveDesReplis(sources: SourceLue[]): Map<string, Set<string>> {
	const parCle = new Map<string, Set<string>>();
	for (const { texte } of sources) {
		const source = masquerCommentaires(texte);
		for (const site of findCallSites(source)) {
			if (site.arg?.kind !== 'literal') continue;
			const repli = readFallback(source, site.afterFirstArg);
			if (!parCle.has(site.arg.value)) parCle.set(site.arg.value, new Set());
			parCle.get(site.arg.value)!.add(repli?.kind === 'literal' ? repli.value : REPLI_NON_LITTERAL);
		}
	}
	return parCle;
}

/**
 * Fonction pure : les écarts entre un relevé et un catalogue, pour un préfixe.
 * Rend la liste nommée des clés fautives (vide si tout est juste).
 */
export function ecartsAuCatalogue(
	parCle: Map<string, Set<string>>,
	valeurs: Map<string, string>,
	prefixe: string,
): string[] {
	const ecarts: string[] = [];
	const releves = [...parCle.keys()].filter((c) => c.startsWith(prefixe));
	const auCatalogue = [...valeurs.keys()].filter((c) => c.startsWith(prefixe));
	for (const cle of releves) {
		const attendu = valeurs.get(cle);
		const replis = [...parCle.get(cle)!];
		if (attendu === undefined) ecarts.push(`${cle} : absente du catalogue`);
		else if (replis.length !== 1 || replis[0] !== attendu)
			ecarts.push(`${cle} : repli ${JSON.stringify(replis)} ≠ ${JSON.stringify(attendu)}`);
	}
	for (const cle of auCatalogue) {
		if (!parCle.has(cle)) ecarts.push(`${cle} : au catalogue, demandée par aucun site littéral`);
	}
	return ecarts.sort();
}

/** Le repli d'un site qui n'est pas un littéral (gabarit JS, constante). */
export const REPLI_NON_LITTERAL = '<repli non littéral>';

/**
 * Un texte sous sa forme comparable : les accolades échappées de Fluent (`{"{"}`) rendues,
 * et les blancs d'une variable (`{$nom}`, `{ $nom }`) ramenés à une seule écriture.
 */
export function formeComparable(texte: string): string {
	return texte
		.replaceAll('{"{"}', '{')
		.replaceAll('{"}"}', '}')
		.replace(/\{\s*(\$[\w-]+)\s*\}/g, '{ $1 }');
}

/**
 * Fonction pure : **toutes** les clés relevées, sans préfixe, dont le repli n'est pas la
 * valeur du catalogue (#758). `exemptees` est un ensemble **clos** : une clé exemptée qui ne
 * porte plus d'écart est signalée aussi, comme celle dont aucun repli littéral n'est celui du
 * catalogue. Rend la liste nommée des fautes.
 */
export function ecartsDesReplis(
	parCle: Map<string, Set<string>>,
	valeurs: Map<string, string>,
	exemptees: readonly string[],
): string[] {
	const fautes: string[] = [];
	const enEcart = new Set<string>();
	for (const [cle, replis] of parCle) {
		const valeur = valeurs.get(cle);
		if (valeur !== undefined && [...replis].every((r) => formeComparable(r) === formeComparable(valeur)))
			continue;
		enEcart.add(cle);
		if (exemptees.includes(cle)) {
			// Une exemption laisse un repli s'écarter, non tous : l'un reste celui du catalogue.
			if (
				!replis.has(REPLI_NON_LITTERAL) &&
				![...replis].some((r) => valeur !== undefined && formeComparable(r) === formeComparable(valeur))
			)
				fautes.push(`${cle} : exemptée, mais aucun repli n’est ${JSON.stringify(valeur)}`);
			continue;
		}
		fautes.push(
			valeur === undefined
				? `${cle} : absente du catalogue`
				: `${cle} : repli ${JSON.stringify([...replis])} ≠ ${JSON.stringify(valeur)}`,
		);
	}
	for (const cle of exemptees) {
		if (!enEcart.has(cle)) fautes.push(`${cle} : exemptée sans écart`);
	}
	return fautes.sort();
}

/** Les sources d'un écran, dans le périmètre de la moisson (tests exclus). */
export function sourcesDesDossiers(dossiers: string[]): SourceLue[] {
	return dossiers
		.flatMap(fichiersDe)
		.filter((f) => dansLePerimetreDeFichier(f.split('/').pop()!))
		.map((chemin) => ({ chemin, texte: readFileSync(chemin, 'utf-8') }));
}
