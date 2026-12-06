# Epic 83 — Le décompte tiré du grand livre, et son XML (ébauche : seules les stories du XML partent tôt)

*Ébauche du 2026-12-03.* Numéro **attribué par le mainteneur le 2026-12-04** : Epic 83 (ex-TVA-3). Les clés
provisoires `tva3-N` des fiches et des commits valent `83-N` ; les noms de branches restent (`epic/tva-3-xml`,
`story/tva3-…`), comme les renvois « fiche tva3-5a » des commentaires de la crate `kesh-vat`. Branche
`epic/tva-3-xml`, partie de `main` à `fb291efc2` (v0.23.0).

**Source** : la conception finale de la TVA opposable (document de conception hors dépôt, § 3, § 5 et § 12, section
*TVA-3*). La fiche de story recopie ce qu'elle en retient : elle fait foi pour le développement.

## Pourquoi une ébauche

L'epic TVA-3 complet (formulaire effectif, écran et PDF, concordance, corrections de l'impôt préalable, XML, solde)
dépend du modèle de TVA-1 (codes, réglages par année, lignes codées), construit en parallèle sur `epic/tva-1-codes`.
**Seule la partie indépendante de ce modèle part tôt** : la crate pure `kesh-vat`, qui écrit le décompte AFC au format
eCH-0217 2.0.0 depuis une structure typée de chiffres. Elle n'a ni base, ni I/O, ni dépendance interne.

Le kickoff complet de l'epic (stories 3.1 à 3.4, 3.5b, 3.6, plafond de la story de solde, fichiers communs) se fera
quand TVA-1 sera terminé ; il reprendra cette branche.

## Stories

| Story | Contenu | Migration | Dépend de | État |
|---|---|---|---|---|
| 83-5a — crate `kesh-vat` | modèle aux noms des éléments eCH-0217, montants en centimes entiers ; `effectiveReportingMethod` et `simpleTaxRateMethod` ; types 1, 2, 3 ; contrôles TVA-0003, -0005, -0006, -0007, chiffre de contrôle de l'UID ; une seule ligne 383 ; arrondi facultatif de 500/510 ; avertissement du faux écart 500/510 ; test XSD et sonde négative | non | — | en cours |
| 83-5b — route `…/xml` | la route qui remplit la structure de `kesh-vat` depuis le formulaire calculé | non | 83-1, 83-5a | backlog |
| 83-1 à 83-4, 83-6 | voir la conception, § 12 | non | TVA-1 | backlog |
