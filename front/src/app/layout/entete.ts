import { Component, computed, inject } from '@angular/core';
import { Router } from '@angular/router';
import { ComptoirApi } from '../api/comptoir-api';
import { OrdonnanceCourante } from '../etat/ordonnance-courante';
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
        <div class="utilisateur">
          <span>{{ m.nom }} · {{ libelleRole() }}</span>
          <button type="button" class="secondaire petit" (click)="seDeconnecter()">Se déconnecter</button>
        </div>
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
    .marque,
    .utilisateur {
      display: flex;
      gap: 1rem;
      align-items: center;
    }
    .pharmacie,
    .utilisateur span {
      color: var(--texte-doux);
    }
    .petit {
      padding: 0.3rem 0.75rem;
      font-size: 0.85rem;
    }
  `,
})
export class Entete {
  private readonly api = inject(ComptoirApi);
  private readonly session = inject(Session);
  private readonly courante = inject(OrdonnanceCourante);
  private readonly router = inject(Router);

  protected readonly moi = this.session.moi;
  protected readonly libelleRole = computed(() =>
    this.moi()?.role === 'PHARMACIEN' ? 'pharmacien' : 'préparateur',
  );

  /** Poste partagé : on ferme la session côté back, et on oublie tout côté front. */
  protected async seDeconnecter(): Promise<void> {
    try {
      await this.api.deconnexion();
    } finally {
      this.courante.vider();
      this.session.oublier();
      await this.router.navigate(['/connexion']);
    }
  }
}
