import { Ligne, Renouvellement } from './comptoir.models';

/**
 * Espace patient MediSlot (écran 2), simulé par le back de démonstration.
 * Ni téléphone, ni motif : seulement ce qu'il faut à la patiente pour présenter son ordonnance.
 */

export type StatutPatient = 'A_DELIVRER' | 'A_RENOUVELER' | 'DELIVREE' | 'EXPIREE' | 'ANNULEE';

export interface MoiPatiente {
  nom: string;
}

export interface OrdonnancePatient {
  id: string;
  prescripteur: { nom: string; specialite: string; rpps: string };
  emiseLe: string;
  valableJusquAu: string;
  lignes: Ligne[];
  renouvellement: Renouvellement;
  statut: StatutPatient;
  /** Ce que contient le QR code. Absent quand le code ne sert plus : le QR code est détruit. */
  code?: string;
  /** Date et heure de la dernière délivrance. */
  delivreeLe?: string;
}
