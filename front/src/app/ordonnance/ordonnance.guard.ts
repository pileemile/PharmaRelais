import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';
import { OrdonnanceCourante } from '../etat/ordonnance-courante';

/** Écran 4 sans ordonnance en mémoire (rechargement, lien copié) : retour à l'écran 3 (F16). */
export const ordonnanceGuard: CanActivateFn = () =>
  inject(OrdonnanceCourante).presente() ? true : inject(Router).createUrlTree(['/comptoir']);
