/**
 * Lignes d'écriture codées TVA — fonctions pures (Stories 81-5a, 81-5b).
 *
 * Posé par 81-5b avec le seul prédicat dont l'écran des comptes a besoin
 * (`isVatAccountRole`, C-5-26) ; 81-5a y ajoute les fonctions du formulaire.
 */

/**
 * Les six rôles de compte de TVA — miroir de `AccountRole::is_vat_account`
 * (`kesh-db`) : TVA due, impôt préalable, leurs variantes différées et, Story 81-1c, la
 * TVA étrangère due et récupérable. Classement par le rôle, jamais par le numéro.
 */
const VAT_ACCOUNT_ROLES: ReadonlySet<string> = new Set([
	'VatRecoverable',
	'VatPayable',
	'VatPayableDeferred',
	'VatRecoverableDeferred',
	'ForeignVatPayable',
	'ForeignVatRecoverable',
]);

/**
 * `true` pour un rôle de compte de TVA : un tel compte ne porte jamais de code TVA par
 * défaut (conception § 1.2). Paramètre élargi à `string | null` : « Aucun » (`null`, ou la
 * sentinelle `''` d'un sélecteur) et une chaîne inconnue rendent `false`.
 */
export function isVatAccountRole(role: string | null): boolean {
	return role !== null && VAT_ACCOUNT_ROLES.has(role);
}
