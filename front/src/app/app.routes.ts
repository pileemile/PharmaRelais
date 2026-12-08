import { Routes } from '@angular/router';
import { comptoirGuard } from './etat/session.guard';
import { ordonnanceGuard } from './ordonnance/ordonnance.guard';

/**
 * Aucune adresse ne porte d'identifiant ni de code (F16) :
 * /comptoir/ordonnance affiche l'ordonnance gardée en mémoire, sinon retour à /comptoir.
 * Les anciennes adresses du type /ordonnances/3187 tombent sur le joker (retour à l'accueil).
 * L'accueil propose le comptoir ou l'espace patient ; chacun a sa propre connexion.
 */
export const routes: Routes = [
  {
    path: '',
    pathMatch: 'full',
    title: 'Accueil · PharmaRelais × MediSlot',
    loadComponent: () => import('./pages/accueil/accueil').then((m) => m.AccueilPage),
  },
  {
    path: 'comptoir',
    title: 'Comptoir · PharmaRelais',
    canActivate: [comptoirGuard],
    loadComponent: () => import('./pages/comptoir/comptoir').then((m) => m.ComptoirPage),
  },
  {
    path: 'comptoir/ordonnance',
    title: 'Ordonnance · PharmaRelais',
    canActivate: [comptoirGuard, ordonnanceGuard],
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
  { path: '**', redirectTo: '' },
];
