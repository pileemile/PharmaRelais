import { HttpInterceptorFn } from '@angular/common/http';
import { isDevMode } from '@angular/core';

/**
 * DÉVELOPPEMENT UNIQUEMENT : ajoute l'en-tête Prefer, compris seulement par Prism,
 * pour forcer un exemple ou un code d'erreur depuis la console du navigateur, sans toucher au code.
 *
 *   window.prefer = { moi: 'example=preparateur' }
 *   window.prefer = { recherche: 'code=410, example=annulee' }
 *   window.prefer = { recherche: 'example=renouvelable', delivrance: 'example=renouvelable' }
 *   window.prefer = { delivrance: 'code=409, example=tropTot' }
 *   window.prefer = { validation: 'code=410, example=annulee' }
 *   delete window.prefer
 *
 * En production (ng build), il n'est pas branché (voir app.config.ts) et isDevMode() vaut false.
 */
type CleRoute = 'moi' | 'recherche' | 'delivrance' | 'validation';

const ROUTES: [RegExp, CleRoute][] = [
  [/\/api\/comptoir\/moi$/, 'moi'],
  [/\/api\/comptoir\/recherche$/, 'recherche'],
  [/\/api\/comptoir\/ordonnances\/[^/]+\/delivrance$/, 'delivrance'],
  [/\/api\/comptoir\/ordonnances\/[^/]+\/demande-validation$/, 'validation'],
];

export const preferDevInterceptor: HttpInterceptorFn = (req, next) => {
  if (!isDevMode()) return next(req);

  const prefer = (globalThis as { prefer?: Partial<Record<CleRoute, string>> }).prefer;
  const cle = ROUTES.find(([motif]) => motif.test(req.url))?.[1];
  const valeur = cle ? prefer?.[cle] : undefined;

  return valeur ? next(req.clone({ setHeaders: { Prefer: valeur } })) : next(req);
};
