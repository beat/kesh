/**
 * #1774 — `page` de `$app/state`, réactif : l'adresse peut changer sans que la page se remonte.
 * ⚠️ Module de test.
 */
export const pageState = $state<{ url: URL }>({ url: new URL('http://localhost/accounts') });
