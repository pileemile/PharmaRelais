import { OrdonnancePatient } from '../api/patient.models';
import { dateFr, dateHeureFr } from '../ordonnance/dates';

/**
 * Le QR code d'une ordonnance se détruit quand son code ne sert plus : délivrée (dernière
 * délivrance), annulée par le médecin ou expirée (trois mois). C'est le back qui décide :
 * il n'envoie plus le code. Le front se contente de ne plus rien dessiner.
 */

/** Pourquoi le QR code n'est plus là ; `null` tant qu'il sert. */
export function raisonDestruction(o: OrdonnancePatient): string | null {
  if (o.code) return null;
  switch (o.statut) {
    case 'DELIVREE':
      return o.delivreeLe
        ? `Ordonnance délivrée le ${dateHeureFr(o.delivreeLe)}. Ce code ne sert plus.`
        : 'Ordonnance délivrée. Ce code ne sert plus.';
    case 'ANNULEE':
      return 'Votre médecin a annulé cette ordonnance. Contactez-le si besoin.';
    case 'EXPIREE':
      return `Ordonnance valable jusqu'au ${dateFr(o.valableJusquAu)} : elle n'est plus acceptée en pharmacie.`;
    default:
      return 'Ce code ne sert plus.';
  }
}

/** Identifiants des ordonnances dont le QR code était affiché et vient de disparaître. */
export function codesDetruits(
  avant: readonly OrdonnancePatient[],
  apres: readonly OrdonnancePatient[],
): string[] {
  const avecCode = new Set(avant.filter((o) => o.code).map((o) => o.id));
  return apres.filter((o) => !o.code && avecCode.has(o.id)).map((o) => o.id);
}

/** Au moins un QR code encore valable : il faut surveiller sa destruction. */
export function unCodeEstActif(liste: readonly OrdonnancePatient[]): boolean {
  return liste.some((o) => !!o.code);
}

/**
 * Délivrances partielles (ordonnance à renouveler) arrivées depuis la lecture précédente :
 * le QR code reste, mais la patiente doit voir que la pharmacie a délivré.
 */
export function delivrancesNouvelles(
  avant: readonly OrdonnancePatient[],
  apres: readonly OrdonnancePatient[],
): string[] {
  const effectuees = new Map(avant.map((o) => [o.id, o.renouvellement.effectuees]));
  return apres
    .filter((o) => o.code && o.renouvellement.effectuees > (effectuees.get(o.id) ?? Infinity))
    .map((o) => o.id);
}

/** Texte du badge : « 2 sur 3 délivrées » pour une ordonnance à renouveler déjà entamée. */
export function libelleBadge(o: OrdonnancePatient, parDefaut: string): string {
  const r = o.renouvellement;
  return o.statut === 'A_RENOUVELER' && r.effectuees > 0
    ? `${r.effectuees} sur ${r.total} délivrées`
    : parDefaut;
}
