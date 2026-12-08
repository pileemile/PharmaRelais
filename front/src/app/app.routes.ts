import { Routes } from '@angular/router';
import { ordonnanceGuard } from './ordonnance/ordonnance.guard';

/**
 * Aucune adresse ne porte d'identifiant ni de code (F16) :
 * /comptoir/ordonnance affiche l'ordonnance gardée en mémoire, sinon retour à /comptoir.
 * Les anciennes adresses du type /ordonnances/3187 tombent sur le joker.
 */
export const routes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'comptoir' },
  {
    path: 'comptoir',
    title: 'Comptoir · PharmaRelais',
    loadComponent: () => import('./pages/comptoir/comptoir').then((m) => m.ComptoirPage),
  },
  {
    path: 'comptoir/ordonnance',
    title: 'Ordonnance · PharmaRelais',
    canActivate: [ordonnanceGuard],
    loadComponent: () => import('./pages/ordonnance/ordonnance').then((m) => m.OrdonnancePage),
  },
  {
    path: 'connexion',
    title: 'Connexion · PharmaRelais',
    loadComponent: () => import('./pages/connexion/connexion').then((m) => m.ConnexionPage),
  },
  // Écran 2 · espace patient MediSlot (simulé) : sans identifiant d'ordonnance dans l'adresse.
  {
    path: 'patient',
    pathMatch: 'full',
    title: 'Mes ordonnances · MediSlot',
    loadComponent: () => import('./pages/patient/patient').then((m) => m.PatientPage),
  },
  {
    path: 'patient/connexion',
    title: 'Connexion · MediSlot',
    loadComponent: () =>
      import('./pages/patient-connexion/patient-connexion').then((m) => m.PatientConnexionPage),
  },
  { path: '**', redirectTo: 'comptoir' },
];
