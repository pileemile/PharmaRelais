import { Component, inject, isDevMode, signal } from '@angular/core';
import { Router } from '@angular/router';
import { Session } from '../../etat/session';

/**
 * Cible des 401. La vraie connexion (carte CPS, identifiants de l'officine) est hors du TP :
 * le back pose le cookie SESSION, HttpOnly ; le front ne le lit ni ne l'écrit.
 */
@Component({
  selector: 'app-connexion',
  template: `
    <section class="carte">
      <h1>Reconnectez-vous</h1>
      <p>Votre session a expiré ou ce poste n'est pas connecté.</p>
      @if (dev) {
        <p class="aide">
          Développement : dans la console du navigateur, tapez
          <code>document.cookie = "SESSION=essai"</code> puis « Réessayer ».
        </p>
      }
      @if (erreur(); as message) {
        <p class="erreur" role="alert">{{ message }}</p>
      }
      <button type="button" class="principal" (click)="reessayer()">Réessayer</button>
    </section>
  `,
  styles: `
    .aide {
      color: var(--texte-doux);
      font-size: 0.9rem;
    }
    .erreur {
      color: var(--erreur);
      font-weight: 600;
    }
  `,
})
export class ConnexionPage {
  private readonly session = inject(Session);
  private readonly router = inject(Router);

  protected readonly dev = isDevMode();
  protected readonly erreur = signal<string | null>(null);

  protected async reessayer(): Promise<void> {
    const moi = await this.session.charger();
    if (moi) {
      await this.router.navigate(['/comptoir']);
    } else {
      this.erreur.set(this.session.erreur());
    }
  }
}
