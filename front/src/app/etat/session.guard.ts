import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';
import { Session } from './session';

/**
 * Écrans du comptoir : il faut une session du comptoir. On relit /moi si besoin ;
 * sans session, direction la connexion du comptoir.
 * Ainsi l'accueil et l'espace patient ne lisent jamais /api/comptoir/moi.
 */
export const comptoirGuard: CanActivateFn = async () => {
  const session = inject(Session);
  const router = inject(Router);
  const moi = session.moi() ?? (await session.charger());
  return moi ? true : router.createUrlTree(['/connexion']);
};
