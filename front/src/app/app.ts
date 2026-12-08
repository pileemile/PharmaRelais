import { DOCUMENT } from '@angular/common';
import { Component, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { Session } from './etat/session';
import { Entete } from './layout/entete';

@Component({
  imports: [RouterOutlet, Entete],
  selector: 'app-root',
  template: `
    <app-entete />
    <main class="page">
      <router-outlet />
    </main>
  `,
})
export class App {
  constructor() {
    // L'espace patient (écran 2) n'a pas de session du comptoir : ne pas lire /moi,
    // dont le 401 renverrait à la connexion du comptoir.
    if (!inject(DOCUMENT).location.pathname.startsWith('/patient')) {
      void inject(Session).charger();
    }
  }
}
