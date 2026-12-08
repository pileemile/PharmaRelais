import { HttpErrorResponse } from '@angular/common/http';
import { Probleme } from './comptoir.models';

/** Erreur levée par le service d'API : le problème reçu, et le délai Retry-After éventuel. */
export class ErreurApi extends Error {
  constructor(
    readonly probleme: Probleme,
    readonly retryAfter: number | null = null,
  ) {
    super(probleme.title);
  }

  get status(): number {
    return this.probleme.status;
  }
}

function estProbleme(corps: unknown): corps is Probleme {
  return (
    typeof corps === 'object' &&
    corps !== null &&
    typeof (corps as Probleme).title === 'string' &&
    typeof (corps as Probleme).type === 'string'
  );
}

/**
 * Transforme une réponse HTTP en erreur en ErreurApi.
 * Le front n'invente pas ses messages : il reprend le title du problem+json.
 * Le seul texte local est le repli quand aucune réponse exploitable n'est arrivée (réseau coupé, back arrêté).
 */
export function versErreurApi(err: unknown): ErreurApi {
  if (!(err instanceof HttpErrorResponse)) {
    return new ErreurApi({ type: 'about:blank', title: 'Erreur inattendue.', status: 0 });
  }
  const corps = typeof err.error === 'string' ? essayerJson(err.error) : err.error;
  const probleme: Probleme = estProbleme(corps)
    ? { ...corps, status: corps.status ?? err.status }
    : {
        type: 'about:blank',
        title:
          err.status === 0
            ? 'Le serveur PharmaRelais ne répond pas.'
            : `Erreur ${err.status} sans détail du serveur.`,
        status: err.status,
      };
  return new ErreurApi(probleme, lireRetryAfter(err.headers.get('Retry-After')));
}

export function lireRetryAfter(valeur: string | null): number | null {
  if (valeur === null) return null;
  const secondes = Number(valeur);
  return Number.isFinite(secondes) && secondes > 0 ? Math.ceil(secondes) : null;
}

function essayerJson(texte: string): unknown {
  try {
    return JSON.parse(texte);
  } catch {
    return null;
  }
}
