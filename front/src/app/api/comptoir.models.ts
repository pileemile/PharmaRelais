/**
 * Types recopiés du contrat pharmarelais-comptoir.openapi.json.
 * Rien de plus que ce que le back renvoie : une donnée absente ici ne peut pas s'afficher.
 */

export type Role = 'PHARMACIEN' | 'PREPARATEUR';

export interface Moi {
  nom: string;
  role: Role;
  pharmacie: string;
}

export interface Ligne {
  medicament: string;
  posologie: string;
  duree: string;
}

export interface Renouvellement {
  total: number;
  effectuees: number;
  /** Date (AAAA-MM-JJ) avant laquelle le renouvellement suivant est refusé. */
  prochaineDes: string;
}

export interface OrdonnanceComptoir {
  id: string;
  patient: { nom: string; prenom: string; dateNaissance: string };
  prescripteur: { nom: string; specialite: string; rpps: string };
  emiseLe: string;
  valableJusquAu: string;
  lignes: Ligne[];
  renouvellement: Renouvellement;
}

export interface ResultatDelivrance {
  id: string;
  statut: 'DELIVREE' | 'A_RENOUVELER';
  numero: number;
  restantes: number;
  delivreeLe: string;
  prochaineDes?: string;
}

/** Erreur au format problem+json (RFC 9457). */
export interface Probleme {
  type: string;
  title: string;
  status: number;
  detail?: string;
}

export const TYPE_ANNULEE = '/erreurs/annulee';
