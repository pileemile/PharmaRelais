import { Component } from '@angular/core';
import { RouterLink } from '@angular/router';

/**
 * Accueil de la démonstration : choisir son espace.
 * En vrai, ce sont deux sites distincts (pharmarelais.test et medislot.test).
 */
@Component({
  selector: 'app-accueil',
  imports: [RouterLink],
  template: `
    <h1>Où allez-vous ?</h1>
    <div class="choix">
      <a class="carte" routerLink="/comptoir">
        <span class="marque">PharmaRelais</span>
        <strong>Comptoir de la pharmacie</strong>
        <span class="doux">Pharmacien ou préparateur : retrouver et délivrer une ordonnance.</span>
      </a>
      <a class="carte" routerLink="/patient">
        <span class="marque">MediSlot</span>
        <strong>Espace patient</strong>
        <span class="doux">Patiente ou patient : vos ordonnances et leur QR code.</span>
      </a>
    </div>
  `,
  styles: `
    .choix {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
      gap: 1rem;
    }
    a.carte {
      display: flex;
      flex-direction: column;
      gap: 0.4rem;
      color: inherit;
      text-decoration: none;
    }
    a.carte:hover {
      border-color: var(--principal);
    }
    a.carte:focus-visible {
      outline: 3px solid #4c9aff;
      outline-offset: 2px;
    }
    .marque {
      font-size: 0.75rem;
      font-weight: 600;
      text-transform: uppercase;
      letter-spacing: 0.05em;
      color: var(--texte-doux);
    }
    strong {
      font-size: 1.1rem;
    }
    .doux {
      color: var(--texte-doux);
      font-size: 0.9rem;
    }
  `,
})
export class AccueilPage {}
