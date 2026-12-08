import { DestroyRef, computed, inject, signal } from '@angular/core';

/**
 * Décompte en secondes pour un 429 (Retry-After) : le bouton reste grisé, 60, 59, 58…
 * À créer dans un contexte d'injection (champ de composant) : l'intervalle est arrêté à la destruction.
 */
export class Decompte {
  private minuterie: ReturnType<typeof setInterval> | null = null;
  readonly secondes = signal(0);
  readonly actif = computed(() => this.secondes() > 0);

  constructor() {
    inject(DestroyRef).onDestroy(() => this.arreter());
  }

  demarrer(secondes: number): void {
    this.arreter();
    this.secondes.set(secondes);
    this.minuterie = setInterval(() => {
      const reste = this.secondes() - 1;
      this.secondes.set(Math.max(reste, 0));
      if (reste <= 0) this.arreter();
    }, 1000);
  }

  arreter(): void {
    if (this.minuterie !== null) clearInterval(this.minuterie);
    this.minuterie = null;
  }
}
