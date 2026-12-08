import { Component, computed, inject, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { PatientApi } from '../../api/patient-api';
import { ErreurApi } from '../../api/probleme';
import { Decompte } from '../../etat/decompte';

/**
 * Connexion à l'espace patient MediSlot (écran 2). Le back pose le cookie SESSION_PATIENT (HttpOnly).
 * Le mot de passe n'est gardé nulle part.
 */
@Component({
  selector: 'app-patient-connexion',
  imports: [RouterLink],
  templateUrl: './patient-connexion.html',
  styleUrl: '../connexion/connexion.css',
})
export class PatientConnexionPage {
  private readonly api = inject(PatientApi);
  private readonly router = inject(Router);

  protected readonly identifiant = signal('');
  protected readonly motDePasse = signal('');
  protected readonly enCours = signal(false);
  protected readonly erreur = signal<string | null>(null);
  protected readonly decompte = new Decompte();

  protected readonly boutonActif = computed(
    () =>
      this.identifiant().trim() !== '' &&
      this.motDePasse() !== '' &&
      !this.enCours() &&
      !this.decompte.actif(),
  );

  protected saisir(champ: 'identifiant' | 'motDePasse', evenement: Event): void {
    this[champ].set((evenement.target as HTMLInputElement).value);
    this.erreur.set(null);
  }

  protected async seConnecter(evenement: Event): Promise<void> {
    evenement.preventDefault();
    if (!this.boutonActif()) return;
    this.enCours.set(true);
    this.erreur.set(null);
    try {
      await this.api.connexion(this.identifiant().trim(), this.motDePasse());
      this.motDePasse.set('');
      await this.router.navigate(['/patient']);
    } catch (err) {
      if (!(err instanceof ErreurApi)) throw err;
      this.erreur.set(err.probleme.title);
      this.motDePasse.set('');
      if (err.status === 429) this.decompte.demarrer(err.retryAfter ?? 60);
    } finally {
      this.enCours.set(false);
    }
  }
}
