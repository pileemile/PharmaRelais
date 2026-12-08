import { Component, computed, inject, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { ComptoirApi } from '../../api/comptoir-api';
import { ErreurApi } from '../../api/probleme';
import { Decompte } from '../../etat/decompte';
import { Session } from '../../etat/session';

/**
 * Connexion au poste du comptoir. Le back vérifie le mot de passe et pose le cookie SESSION
 * (HttpOnly : le JavaScript ne peut pas le lire). Le mot de passe n'est gardé nulle part.
 */
@Component({
  selector: 'app-connexion',
  imports: [RouterLink],
  templateUrl: './connexion.html',
  styleUrl: './connexion.css',
})
export class ConnexionPage {
  private readonly api = inject(ComptoirApi);
  private readonly session = inject(Session);
  private readonly router = inject(Router);

  protected readonly identifiant = signal('');
  protected readonly motDePasse = signal('');
  protected readonly enCours = signal(false);
  protected readonly erreur = signal<string | null>(null);
  protected readonly decompte = new Decompte();

  protected readonly boutonActif = computed(
    () => this.identifiant().trim() !== '' && this.motDePasse() !== '' && !this.enCours() && !this.decompte.actif(),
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
      const moi = await this.api.connexion(this.identifiant().trim(), this.motDePasse());
      this.motDePasse.set('');
      this.session.connecte(moi);
      await this.router.navigate(['/comptoir']);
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
