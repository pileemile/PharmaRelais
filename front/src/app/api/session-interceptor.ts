import { HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { inject } from '@angular/core';
import { Router } from '@angular/router';
import { catchError, throwError } from 'rxjs';
import { OrdonnanceCourante } from '../etat/ordonnance-courante';
import { Session } from '../etat/session';

/** Sur 401 (session absente ou expirée) : on oublie tout et on part à l'écran de connexion (F15). */
export const sessionInterceptor: HttpInterceptorFn = (req, next) => {
  const router = inject(Router);
  const ordonnance = inject(OrdonnanceCourante);
  const session = inject(Session);

  return next(req).pipe(
    catchError((err: unknown) => {
      if (err instanceof HttpErrorResponse && err.status === 401) {
        ordonnance.vider();
        session.oublier();
        void router.navigate(['/connexion']);
      }
      return throwError(() => err);
    }),
  );
};
