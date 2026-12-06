/**
 * Story 82-3c (AC-1 bis, C-82-3c-9) — le contrat entre la **coque** de l'écran
 * (`VatRecodingScreen.svelte`) et ses **onglets** : la coque tient la période, les codes par
 * date, la méthode de l'année, le dialogue d'accusé et le compte rendu ; un onglet tient ses
 * filtres propres, sa page et sa sélection, et confie l'envoi à la coque (`appliquer`).
 * 82-4b ajoute son onglet par la table `ONGLETS` de la coque, sans retoucher ce contrat.
 */

import type { Component } from 'svelte';
import type { VatMethod } from '$lib/features/vat-codes/vat-codes.types';
import type { CodesParDate } from './vat-recoding-codes.svelte';
import type { InfoEcriture } from './vat-recoding-envoi';
import type { CorpsApplication, ReponseApplication } from './vat-recoding.types';

/** La période partagée par les onglets (dates `AAAA-MM-JJ`). */
export interface Periode {
	from: string;
	to: string;
}

/** Les libellés du compte rendu, paramètres de `VatRecodingReport` (82-4b : « appariées »). */
export interface LibellesRapport {
	/** « N écritures recodées ». */
	reussies: (n: number) => string;
	/** « M refusées ». */
	refusees: (n: number) => string;
	/** « la contre-passation n° … n'a pas été recodée ». */
	paireUnCote: (numero: string) => string;
	/** La ligne d'un refus ou d'un avertissement : « Écriture n° … : motif ». */
	ligne: (numero: string, motif: string) => string;
	/** Le bouton du rejeu de l'accusé : « Confirmer et réessayer ». */
	rejeu: () => string;
}

/** L'accusé que l'aperçu annonce avant l'envoi. */
export interface AccuseAnnonce {
	/** Écritures concernées. */
	nombre: number;
	/** Borne du verrou la plus tardive (`AAAA-MM-JJ`), ou `null`. */
	borne: string | null;
	/** Plage des dates des écritures concernées. */
	du: string;
	au: string;
}

/** Ce qu'un onglet confie à la coque pour appliquer sa sélection. */
export interface DemandeApplication {
	/** Les lots, sans accusé (la coque le pose après la confirmation). */
	lots: CorpsApplication[];
	/** L'accusé annoncé par l'aperçu, ou `null` si aucune écriture ne l'exige. */
	accuse: AccuseAnnonce | null;
	/** L'appel d'un lot. */
	envoyer: (corps: CorpsApplication) => Promise<ReponseApplication>;
	/** Ce que l'onglet sait d'une écriture envoyée. */
	info: (entryId: number) => InfoEcriture | null;
	libelles: LibellesRapport;
	/** Relit la page affichée après le compte rendu. */
	relire: () => void | Promise<void>;
}

/** Ce que la coque offre à ses onglets. */
export interface ContexteRecodage {
	/** La période partagée (objet réactif tenu par la coque). */
	periode: Periode;
	/** Les chargeurs de codes par date d'écriture. */
	codes: CodesParDate;
	/** La méthode de l'année civile de `date` ; `null` sans année réglée ou en échec de lecture. */
	methodeALaDate: (date: string) => VatMethod | null;
	/** Vrai dès que la lecture des réglages a abouti ou échoué. */
	readonly reglagesLus: boolean;
	/** Vrai pendant tout un envoi (aucun double envoi). */
	readonly envoiEnCours: boolean;
	/** Envoie la sélection d'un onglet : accusé, lots, compte rendu, relecture. */
	appliquer: (onglet: string, demande: DemandeApplication) => Promise<void>;
}

/** Les propriétés d'un composant d'onglet. */
export interface ProprietesOnglet {
	ctx: ContexteRecodage;
	/** Change quand la coque vide les résultats de l'onglet (application dans un autre). */
	remise: number;
}

/** Un onglet de l'écran. */
export interface Onglet {
	/** Valeur de `?vue=`. */
	id: string;
	libelle: () => string;
	composant: Component<ProprietesOnglet>;
}
