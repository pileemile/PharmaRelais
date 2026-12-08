import { Injectable, computed, signal } from '@angular/core';
import { OrdonnanceComptoir } from '../api/comptoir.models';

/**
 * L'ordonnance trouvée et son code, gardés en mémoire seulement (F16).
 * Ni dans l'adresse, ni dans localStorage/sessionStorage : un rechargement vide tout et renvoie à l'écran 3.
 * Le code est gardé car la délivrance doit le redonner dans le corps (F5).
 */
@Injectable({ providedIn: 'root' })
export class OrdonnanceCourante {
  private readonly _ordonnance = signal<OrdonnanceComptoir | null>(null);
  private readonly _code = signal<string | null>(null);

  readonly ordonnance = this._ordonnance.asReadonly();
  readonly code = this._code.asReadonly();
  readonly presente = computed(() => this._ordonnance() !== null && this._code() !== null);

  garder(ordonnance: OrdonnanceComptoir, code: string): void {
    this._ordonnance.set(ordonnance);
    this._code.set(code);
  }

  vider(): void {
    this._ordonnance.set(null);
    this._code.set(null);
  }
}
