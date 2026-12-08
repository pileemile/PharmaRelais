import { Component, ElementRef, computed, inject, signal, viewChild } from '@angular/core';
import { Router } from '@angular/router';
import { ComptoirApi } from '../../api/comptoir-api';
import { ErreurApi } from '../../api/probleme';
import { LONGUEUR_CODE, afficher, estComplet, nettoyer } from '../../code/code-saisie';
import { Decompte } from '../../etat/decompte';
import { OrdonnanceCourante } from '../../etat/ordonnance-courante';

/**
 * Écran 3 : retrouver une ordonnance par son code (F13, F14, F15).
 * Pas de liste « En attente » : sans le code présenté par la patiente, l'officine ne voit rien.
 */
@Component({
  selector: 'app-comptoir',
  templateUrl: './comptoir.html',
  styleUrl: './comptoir.css',
})
export class ComptoirPage {
  private readonly api = inject(ComptoirApi);
  private readonly router = inject(Router);
  private readonly courante = inject(OrdonnanceCourante);

  private readonly champ = viewChild.required<ElementRef<HTMLInputElement>>('champ');

  protected readonly longueur = LONGUEUR_CODE;
  protected readonly code = signal('');
  protected readonly codeAffiche = computed(() => afficher(this.code()));
  protected readonly enCours = signal(false);
  protected readonly erreur = signal<string | null>(null);
  protected readonly attenteScan = signal(false);
  protected readonly decompte = new Decompte();

  protected readonly boutonActif = computed(
    () => estComplet(this.code()) && !this.enCours() && !this.decompte.actif(),
  );

  constructor() {
    // Revenir à l'écran 3, c'est en avoir fini avec l'ordonnance précédente.
    this.courante.vider();
  }

  protected saisir(evenement: Event): void {
    const champ = evenement.target as HTMLInputElement;
    const code = nettoyer(champ.value);
    this.code.set(code);
    // On réécrit le champ pour afficher la version nettoyée, groupée par quatre.
    champ.value = afficher(code);
    this.erreur.set(null);
  }

  /** La douchette se comporte comme un clavier : elle « tape » le code puis Entrée dans le champ. */
  protected scanner(): void {
    this.attenteScan.set(true);
    this.code.set('');
    const champ = this.champ().nativeElement;
    champ.value = '';
    champ.focus();
  }

  protected async rechercher(evenement?: Event): Promise<void> {
    evenement?.preventDefault();
    this.attenteScan.set(false);
    if (!this.boutonActif()) return;

    const code = this.code();
    this.enCours.set(true);
    this.erreur.set(null);
    try {
      const ordonnance = await this.api.rechercher(code);
      this.courante.garder(ordonnance, code);
      await this.router.navigate(['/comptoir/ordonnance']);
    } catch (err) {
      if (!(err instanceof ErreurApi)) throw err;
      if (err.status === 401) return; // l'intercepteur renvoie à la connexion
      this.erreur.set(err.probleme.title);
      if (err.status === 429) this.decompte.demarrer(err.retryAfter ?? 60);
    } finally {
      this.enCours.set(false);
    }
  }
}
