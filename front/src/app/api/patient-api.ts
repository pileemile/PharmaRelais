import { HttpClient } from '@angular/common/http';
import { Injectable, inject } from '@angular/core';
import { Observable, firstValueFrom } from 'rxjs';
import { MoiPatiente, OrdonnancePatient } from './patient.models';
import { versErreurApi } from './probleme';

/**
 * Espace patient MediSlot (écran 2). Cookie SESSION_PATIENT (HttpOnly, Path=/api/patient),
 * distinct du cookie SESSION du comptoir. Aucun identifiant d'ordonnance dans les adresses.
 */
@Injectable({ providedIn: 'root' })
export class PatientApi {
  private readonly http = inject(HttpClient);

  connexion(identifiant: string, motDePasse: string): Promise<MoiPatiente> {
    return appeler(
      this.http.post<MoiPatiente>('/api/patient/connexion', { identifiant, motDePasse }),
    );
  }

  deconnexion(): Promise<void> {
    return appeler(this.http.post<void>('/api/patient/deconnexion', null));
  }

  ordonnances(): Promise<OrdonnancePatient[]> {
    return appeler(this.http.get<OrdonnancePatient[]>('/api/patient/ordonnances'));
  }
}

async function appeler<T>(requete: Observable<T>): Promise<T> {
  try {
    return await firstValueFrom(requete);
  } catch (err) {
    throw versErreurApi(err);
  }
}
