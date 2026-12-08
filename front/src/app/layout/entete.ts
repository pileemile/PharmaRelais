import { Component, computed, inject } from '@angular/core';
import { Session } from '../etat/session';

@Component({
  selector: 'app-entete',
  template: `
    <header class="entete">
      <div class="marque">
        <strong>PharmaRelais</strong>
        @if (moi(); as m) {
          <span class="pharmacie">{{ m.pharmacie }}</span>
        }
      </div>
      @if (moi(); as m) {
        <span class="utilisateur">{{ m.nom }} · {{ libelleRole() }}</span>
      }
    </header>
  `,
  styles: `
    .entete {
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 0.75rem 1.5rem;
      background: var(--fond-entete);
      border-bottom: 1px solid var(--bordure);
      font-size: 0.9rem;
    }
    .marque {
      display: flex;
      gap: 1rem;
      align-items: baseline;
    }
    .pharmacie,
    .utilisateur {
      color: var(--texte-doux);
    }
  `,
})
export class Entete {
  protected readonly moi = inject(Session).moi;
  protected readonly libelleRole = computed(() =>
    this.moi()?.role === 'PHARMACIEN' ? 'pharmacien' : 'préparateur',
  );
}
