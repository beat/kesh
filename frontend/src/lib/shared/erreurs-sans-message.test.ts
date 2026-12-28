/**
 * Garde contre les **échecs muets** — #644 (classe D de `erreurs-en-texte.test.ts`).
 *
 * Un `catch` qui n'affiche que les `ApiError` (`if (isApiError(err)) msg = err.message;`, sans suite)
 * laisse l'utilisateur sans rien devant toute autre erreur : un clic sans effet, une page vide.
 * `errorMessageOf` traite les deux cas ; cette garde interdit le retour du motif.
 *
 * **Règle** — la liaison d'erreur est nommée, et chaque instruction du `catch` est :
 * - une sortie anticipée (`if (…) return;`) ou une trace `console.…`, qui ne comptent pas ;
 * - une chaîne `if (isApiError(x)…) … else if (…)` sans `else` final, dont aucune condition ne reçoit
 *   déjà ce qui n'est pas une `ApiError` ({@link HORS_API}) ;
 * - `if (!isApiError(x)) return;`, qui se tait à elle seule ;
 * - ou l'appel d'une fonction **du même fichier** à qui l'erreur est passée, elle-même muette.
 *
 * Un seul autre geste (relecture, avis, repli) écarte le site : la garde ne juge pas s'il suffit.
 *
 * **Angles morts** — ce que la garde ne voit pas :
 * - un `catch {}` sans liaison : il dit déjà qu'il ignore l'erreur ;
 * - une fonction importée d'un autre fichier, ou passée par son nom (`.catch(traiter)`) ;
 * - une chaîne muette suivie ou précédée d'un geste sans rapport (`enCours = false;`) ;
 * - un `console.…` seul, ou suivi d'un `return` (`if (!isApiError(e)) { console.warn(e); return; }`) ;
 * - un ternaire dont le repli est vide (`m = isApiError(e) ? e.message : ''`) ;
 * - une chaîne dont le `else` final ne dit rien, ou un message posé là où l'écran ne l'affiche pas.
 *
 * **Faux positif possible** — deux fonctions du même nom dans un fichier : la dernière est lue.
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

/** `if (!isApiError(x)) return;` : toute autre erreur repart sans un mot. */
function sortieMuette(s: ts.Statement, nom: string): boolean {
	return sortieAnticipee(s) && (s as ts.IfStatement).expression.getText() === `!isApiError(${nom})`;
}

type Fonction = ts.FunctionDeclaration | ts.ArrowFunction | ts.FunctionExpression;

/** Les fonctions nommées du fichier, par leur nom. */
function fonctionsDe(sf: ts.SourceFile): Map<string, Fonction> {
	const trouvees = new Map<string, Fonction>();
	const visiter = (n: ts.Node): void => {
		if (ts.isFunctionDeclaration(n) && n.name) trouvees.set(n.name.text, n);
		if (
			ts.isVariableDeclaration(n) &&
			ts.isIdentifier(n.name) &&
			n.initializer &&
			(ts.isArrowFunction(n.initializer) || ts.isFunctionExpression(n.initializer))
		)
			trouvees.set(n.name.text, n.initializer);
		ts.forEachChild(n, visiter);
	};
	visiter(sf);
	return trouvees;
}

/** Un bloc qui reçoit l'erreur `nom` et ne dit rien de celles qui ne sont pas des `ApiError`. */
function blocMuet(
	bloc: ts.Block,
	nom: string,
	fonctions: Map<string, Fonction>,
	vues: ReadonlySet<string> = new Set(),
): boolean {
	let muet = false;
	for (const s of bloc.statements) {
		if (sortieMuette(s, nom)) return true;
		if (sortieAnticipee(s) || s.getText().startsWith('console.')) continue;
		if (!chaineSansSuite(s, nom) && !(ts.isExpressionStatement(s) && appelMuet(s.expression, nom, fonctions, vues)))
			return false;
		muet = true;
	}
	return muet;
}

/** `f(…, x, …)`, `await` ou `void` compris, où `f` est du même fichier et se tait pour `x`. */
function appelMuet(
	e: ts.Node,
	nom: string,
	fonctions: Map<string, Fonction>,
	vues: ReadonlySet<string>,
): boolean {
	if (ts.isAwaitExpression(e) || ts.isVoidExpression(e)) e = e.expression;
	if (!ts.isCallExpression(e) || !ts.isIdentifier(e.expression)) return false;
	const appelee = e.expression.text;
	const fonction = fonctions.get(appelee);
	const parametre = fonction?.parameters[e.arguments.findIndex((a) => a.getText() === nom)];
	if (!fonction?.body || !ts.isBlock(fonction.body) || !parametre || vues.has(appelee)) return false;
	return blocMuet(fonction.body, parametre.name.getText(), fonctions, new Set([...vues, appelee]));
}

/** Les lignes des `catch` muets, et le nombre de `catch` lus. */
function lire(chemin: string, source: string): { muets: number[]; lus: number } {
	const sf = ts.createSourceFile(chemin, script(chemin, source), ts.ScriptTarget.Latest, true);
	const fonctions = fonctionsDe(sf);
	const muets: number[] = [];
	let lus = 0;
	const visiter = (n: ts.Node): void => {
		let nom: string | null = null;
		let corps: ts.Node | null = null;
		if (ts.isCatchClause(n) && n.variableDeclaration) {
			nom = n.variableDeclaration.name.getText();
			corps = n.block;
		} else if (ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression)) {
			// `.catch(ko)` et `.then(ok, ko)`.
			const rang = { catch: 0, then: 1 }[n.expression.name.text];
			const rappel = rang === undefined ? undefined : n.arguments[rang];
			if (
				rappel &&
				(ts.isArrowFunction(rappel) || ts.isFunctionExpression(rappel)) &&
				rappel.parameters.length === 1
			) {
				nom = rappel.parameters[0].name.getText();
				corps = rappel.body;
			}
		}
		if (nom !== null && corps !== null) {
			lus += 1;
			const muet = ts.isBlock(corps)
				? blocMuet(corps, nom, fonctions)
				: appelMuet(corps, nom, fonctions, new Set());
			if (muet)
				muets.push(sf.getLineAndCharacterOfPosition(n.getStart()).line + 1);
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
		['fonction appelée, muette', 'async function dire(x) { if (isApiError(x)) m = x.message; } try { f(); } catch (e) { await dire(e); }', 1],
		['fonction appelée, avec suite', 'const dire = (x) => { if (isApiError(x)) g(); m = errorMessageOf(x); }; try { f(); } catch (e) { dire(e); }', 0],
		['rappel sans accolades, vers une fonction muette', 'const dire = (x) => { if (isApiError(x)) m = x.message; }; p.catch((e) => dire(e));', 1],
		['rappel sans accolades, avec suite', 'const dire = (x) => { m = errorMessageOf(x); }; p.catch((e) => void dire(e));', 0],
		['fonction qui s’appelle elle-même', 'function dire(x) { dire(x); } try { f(); } catch (e) { dire(e); }', 0],
		['sortie de tout le reste', 'try { f(); } catch (e) { if (!isApiError(e)) return; m = e.message; }', 1],
		['sortie du reste, après son traitement', 'try { f(); } catch (e) { m = repli; if (!isApiError(e)) return; m = e.message; }', 0],
		['second argument de `.then`', 'p.then(ok, (e) => { if (isApiError(e)) m = e.message; });', 1],
		['rappel `function`', 'p.catch(function (e) { if (isApiError(e)) m = e.message; });', 1],
		['trace en console', 'try { f(); } catch (e) { console.error(e); if (isApiError(e)) m = e.message; }', 1],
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
	}, 60_000); // lit toutes les sources : plus de 5 s sur une station chargée
});
