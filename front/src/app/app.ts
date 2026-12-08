import { Component } from '@angular/core';
import { RouterOutlet } from '@angular/router';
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
/** La session du comptoir est lue par `comptoirGuard`, seulement sur les écrans du comptoir. */
export class App {}
