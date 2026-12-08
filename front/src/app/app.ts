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
    void inject(Session).charger();
  }
}
