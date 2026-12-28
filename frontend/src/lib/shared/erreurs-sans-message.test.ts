/**
 * Garde contre les **échecs muets** — #644 (classe D de `erreurs-en-texte.test.ts`).
 *
 * Un `catch` qui n'affiche que les `ApiError` (`if (isApiError(err)) msg = err.message;`, sans suite)
 * laisse l'utilisateur sans rien devant toute autre erreur : un clic sans effet, une page vide.
 * `errorMessageOf` traite les deux cas ; cette garde interdit le retour du motif.
 *
 * **Règle** — la liaison d'erreur est nommée, et TOUTES les instructions du `catch` sont soit une
 * sortie anticipée (`if (…) return;`), soit une chaîne `if (isApiError(x)…) … else if (…)` sans `else`
 * final, dont aucune condition ne reçoit déjà ce qui n'est pas une `ApiError` ({@link HORS_API}).
 * Un seul autre geste (relecture, avis, repli) écarte le site : la garde ne juge pas s'il suffit.
 * Un `catch {}` sans liaison n'est pas vu : il dit déjà qu'il ignore l'erreur.
 */
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import ts from 'typescript';
import { describe, expect, it } from 'vitest';

function fichiers(dossier: string): string[] {
	return readdirSync(dossier, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dossier, e.name);
		if (e.isDirectory()) return fichiers(chemin);
		return /\.(ts|svelte)$/.test(e.name) && !/\.test\./.test(e.name) ? [chemin] : [];
	});
}

/** Le script d'un composant, le reste blanchi : les numéros de ligne sont gardés. */
function script(chemin: string, source: string): string {
	if (!chemin.endsWith('.svelte')) return source;
	const blanchi = (s: string) => s.replace(/[^\n]/g, ' ');
	let sortie = '';
	let fin = 0;
	for (const m of source.matchAll(/(<script[^>]*>)([\s\S]*?)<\/script>/g)) {
		const debut = m.index + m[1].length;
		sortie += blanchi(source.slice(fin, debut)) + m[2];
		fin = debut + m[2].length;
	}
	return sortie + blanchi(source.slice(fin));
}

/** Les règles d'issue inconnue vraies pour tout ce qui n'est pas une `ApiError` (`unknown-outcome.ts`). */
const HORS_API = ['isSettlementOutcomeUnknown', 'isUnknownOutcomeOrUnreadable'];

function sortieAnticipee(s: ts.Statement): boolean {
	if (!ts.isIfStatement(s) || s.elseStatement) return false;
	const t = s.thenStatement;
	const seule = ts.isBlock(t) ? (t.statements.length === 1 ? t.statements[0] : null) : t;
	return seule !== null && ts.isReturnStatement(seule);
}

/** Une chaîne `if / else if` dont une condition nomme `isApiError(x)`, sans `else` final. */
function chaineSansSuite(s: ts.Statement, nom: string): boolean {
	let nommee = false;
	let courant: ts.Statement | undefined = s;
	while (courant && ts.isIfStatement(courant)) {
		const condition = courant.expression.getText();
		if (HORS_API.some((regle) => condition === `${regle}(${nom})`)) return false;
		if (condition.includes(`isApiError(${nom})`)) nommee = true;
		courant = courant.elseStatement;
	}
	return ts.isIfStatement(s) && nommee && courant === undefined;
}

/** Les lignes des `catch` muets, et le nombre de `catch` lus. */
function lire(chemin: string, source: string): { muets: number[]; lus: number } {
	const sf = ts.createSourceFile(chemin, script(chemin, source), ts.ScriptTarget.Latest, true);
	const muets: number[] = [];
	let lus = 0;
	const visiter = (n: ts.Node): void => {
		let nom: string | null = null;
		let corps: ts.Node | null = null;
		if (ts.isCatchClause(n) && n.variableDeclaration) {
			nom = n.variableDeclaration.name.getText();
			corps = n.block;
		} else if (
			ts.isCallExpression(n) &&
			ts.isPropertyAccessExpression(n.expression) &&
			n.expression.name.text === 'catch'
		) {
			const rappel = n.arguments[0];
			if (rappel && ts.isArrowFunction(rappel) && rappel.parameters.length === 1) {
				nom = rappel.parameters[0].name.getText();
				corps = rappel.body;
			}
		}
		if (nom !== null && corps !== null) {
			lus += 1;
			if (ts.isBlock(corps)) {
				const reste = corps.statements.filter((s) => !sortieAnticipee(s));
				if (reste.length > 0 && reste.every((s) => chaineSansSuite(s, nom as string)))
					muets.push(sf.getLineAndCharacterOfPosition(n.getStart()).line + 1);
			}
		}
		ts.forEachChild(n, visiter);
	};
	visiter(sf);
	return { muets, lus };
}

describe('aucun échec muet : un `catch` ne traite pas les seules ApiError (#644)', () => {
	it.each([
		['une ligne', 'try { f(); } catch (err) { if (isApiError(err)) m = err.message; }', 1],
		['après une sortie anticipée', 'try { f(); } catch (e) { if (seq !== s) return; if (isApiError(e)) { m = e.message; } }', 1],
		['chaîne sans `else`', "try { f(); } catch (e) { if (isApiError(e) && e.code === 'X') a(); else if (isApiError(e)) b(); }", 1],
		['rappel `.catch`', 'p.catch((e) => { if (isApiError(e)) m = e.message; });', 1],
		['issue inconnue étroite', 'try { f(); } catch (e) { if (isUnknownOutcome(e)) a(); else if (isApiError(e)) b(); }', 1],
		['issue inconnue large', 'try { f(); } catch (e) { if (isSettlementOutcomeUnknown(e)) a(); else if (isApiError(e)) b(); }', 0],
		['avec `else`', 'try { f(); } catch (e) { if (isApiError(e)) m = e.message; else m = repli; }', 0],
		['un geste de plus', 'try { f(); } catch (e) { if (isApiError(e)) g(); m = errorMessageOf(e); }', 0],
	])('sonde — %s', (_nom, source, attendu) => {
		expect(lire('sonde.ts', source).muets).toHaveLength(attendu);
		expect(lire('S.svelte', `<p>x</p>\n<script lang="ts">${source}</script>`).muets).toHaveLength(attendu);
	});

	it('les sources : aucun site', () => {
		let lus = 0;
		const sites: string[] = [];
		for (const f of fichiers('src')) {
			const r = lire(f, readFileSync(f, 'utf-8'));
			lus += r.lus;
			sites.push(...r.muets.map((l) => `${f}:${l}`));
		}
		// Plancher : un lecteur qui ne verrait plus les composants rendrait une liste vide.
		expect(lus).toBeGreaterThan(300);
		expect(sites, 'passer par `errorMessageOf` (`$lib/shared/utils/error-message`)').toEqual([]);
	});
});
