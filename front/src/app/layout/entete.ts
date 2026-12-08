import { Component, computed, inject } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { NavigationEnd, Router, RouterLink } from '@angular/router';
import { filter, map } from 'rxjs';
import { ComptoirApi } from '../api/comptoir-api';
import { OrdonnanceCourante } from '../etat/ordonnance-courante';
import { Session } from '../etat/session';

@Component({
  selector: 'app-entete',
  imports: [RouterLink],
  template: `
    <header class="entete">
      <div class="marque">
        @if (espacePatient()) {
          <a class="accueil" routerLink="/"><strong>MediSlot</strong></a>
          <span class="pharmacie">Espace patient</span>
        } @else {
          <a class="accueil" routerLink="/"><strong>PharmaRelais</strong></a>
          @if (moi(); as m) {
            <span class="pharmacie">{{ m.pharmacie }}</span>
          }
        }
      </div>
      @if (!espacePatient() && moi(); as m) {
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
    .accueil {
      color: inherit;
      text-decoration: none;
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
  /** Écran 2 (MediSlot) : pas la marque ni l'utilisateur du comptoir. */
  protected readonly espacePatient = toSignal(
    this.router.events.pipe(
      filter((e): e is NavigationEnd => e instanceof NavigationEnd),
      map((e) => e.urlAfterRedirects.startsWith('/patient')),
    ),
    { initialValue: false },
  );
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
