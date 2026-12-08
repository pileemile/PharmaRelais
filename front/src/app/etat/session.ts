import { Injectable, inject, signal } from '@angular/core';
import { ComptoirApi } from '../api/comptoir-api';
import { Moi } from '../api/comptoir.models';
import { ErreurApi } from '../api/probleme';

/** Qui est connecté au poste (GET /api/comptoir/moi). Sert à l'en-tête et au choix du bouton de l'écran 4. */
@Injectable({ providedIn: 'root' })
export class Session {
  private readonly api = inject(ComptoirApi);

  readonly moi = signal<Moi | null>(null);
  readonly erreur = signal<string | null>(null);

  /** Relit /moi : plusieurs personnes se relaient sur le même poste, on ne garde pas un rôle périmé. */
  async charger(): Promise<Moi | null> {
    try {
      const moi = await this.api.moi();
      this.moi.set(moi);
      this.erreur.set(null);
      return moi;
    } catch (err) {
      this.moi.set(null);
      this.erreur.set(err instanceof ErreurApi ? err.probleme.title : 'Erreur inattendue.');
      return null;
    }
  }

  connecte(moi: Moi): void {
    this.moi.set(moi);
    this.erreur.set(null);
  }

  oublier(): void {
    this.moi.set(null);
  }
}
