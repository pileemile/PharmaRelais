import { HttpClient } from '@angular/common/http';
import { Injectable, inject } from '@angular/core';
import { Observable, firstValueFrom } from 'rxjs';
import { Moi, OrdonnanceComptoir, ResultatDelivrance } from './comptoir.models';
import { versErreurApi } from './probleme';

/**
 * Seul point d'accès au back PharmaRelais.
 * Adresses relatives (/api/...) : le proxy du serveur de développement les relaie, le cookie SESSION part tout seul.
 * Aucune route de liste, aucune clé MediSlot ici.
 */
@Injectable({ providedIn: 'root' })
export class ComptoirApi {
  private readonly http = inject(HttpClient);

  /** Pose le cookie SESSION (HttpOnly) : le front ne le voit ni ne le stocke. */
  connexion(identifiant: string, motDePasse: string): Promise<Moi> {
    return appeler(this.http.post<Moi>('/api/comptoir/connexion', { identifiant, motDePasse }));
  }

  deconnexion(): Promise<void> {
    return appeler(this.http.post<void>('/api/comptoir/deconnexion', null));
  }

  moi(): Promise<Moi> {
    return appeler(this.http.get<Moi>('/api/comptoir/moi'));
  }

  rechercher(code: string): Promise<OrdonnanceComptoir> {
    return appeler(this.http.post<OrdonnanceComptoir>('/api/comptoir/recherche', { code }));
  }

  delivrer(id: string, code: string): Promise<ResultatDelivrance> {
    return appeler(
      this.http.post<ResultatDelivrance>(
        `/api/comptoir/ordonnances/${encodeURIComponent(id)}/delivrance`,
        { code },
      ),
    );
  }

  demanderValidation(id: string, code: string): Promise<void> {
    return appeler(
      this.http.post<void>(
        `/api/comptoir/ordonnances/${encodeURIComponent(id)}/demande-validation`,
        { code },
      ),
    );
  }
}

async function appeler<T>(requete: Observable<T>): Promise<T> {
  try {
    return await firstValueFrom(requete);
  } catch (err) {
    throw versErreurApi(err);
  }
}
