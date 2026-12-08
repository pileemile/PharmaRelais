import { Renouvellement, ResultatDelivrance } from '../api/comptoir.models';
import { dateFr, dateHeureFr } from './dates';

export interface EtatRenouvellement {
  /** Ordonnance à renouveler (total > 1) : on affiche le bloc d'avancement. */
  renouvelable: boolean;
  /** Rang de la délivrance à venir (1 = première). */
  rang: number;
  total: number;
  /** Ex. « Délivrance 2 sur 3 · Possible depuis le 04/12/2026 ». */
  libelle: string | null;
  /** Bandeau orange quand la délivrance n'est pas encore possible. */
  bandeau: string | null;
  peutDelivrer: boolean;
  /** Suffixe du bouton : « Délivrer (2/3) ». */
  suffixeBouton: string;
}

/**
 * Ce que l'écran 4 affiche pour le renouvellement (F22).
 * Ce contrôle évite un clic inutile ; c'est le 409 trop-tot du back qui protège vraiment.
 * @param aujourdhui date du jour au format AAAA-MM-JJ
 */
export function etatRenouvellement(r: Renouvellement, aujourdhui: string): EtatRenouvellement {
  const rang = r.effectuees + 1;
  const renouvelable = r.total > 1;
  const base = { renouvelable, rang: Math.min(rang, r.total), total: r.total };

  if (r.effectuees >= r.total) {
    return {
      ...base,
      libelle: renouvelable ? `${r.total} délivrances sur ${r.total} effectuées` : null,
      bandeau: 'Toutes les délivrances de cette ordonnance ont été faites.',
      peutDelivrer: false,
      suffixeBouton: '',
    };
  }

  if (!renouvelable) {
    return { ...base, libelle: null, bandeau: null, peutDelivrer: true, suffixeBouton: '' };
  }

  const suffixeBouton = ` (${rang}/${r.total})`;

  // La première délivrance ne dépend pas de la date : seuls les renouvellements attendent.
  if (r.effectuees === 0) {
    return { ...base, libelle: `Délivrance 1 sur ${r.total}`, bandeau: null, peutDelivrer: true, suffixeBouton };
  }

  if (aujourdhui >= r.prochaineDes) {
    return {
      ...base,
      libelle: `Délivrance ${rang} sur ${r.total} · Possible depuis le ${dateFr(r.prochaineDes)}`,
      bandeau: null,
      peutDelivrer: true,
      suffixeBouton,
    };
  }

  return {
    ...base,
    libelle: `Délivrance ${rang} sur ${r.total}`,
    bandeau: `Pas avant le ${dateFr(r.prochaineDes)}.`,
    peutDelivrer: false,
    suffixeBouton,
  };
}

/** Bandeau après une délivrance réussie (200). */
export function messageDelivrance(res: ResultatDelivrance): string {
  const quand = dateHeureFr(res.delivreeLe);
  if (res.statut === 'A_RENOUVELER' || res.restantes > 0) {
    const suite = res.prochaineDes ? `, la prochaine à partir du ${dateFr(res.prochaineDes)}` : '';
    return `Délivrance ${res.numero} enregistrée le ${quand}. Reste ${res.restantes} délivrance(s)${suite}.`;
  }
  return `Délivrée le ${quand}.`;
}
