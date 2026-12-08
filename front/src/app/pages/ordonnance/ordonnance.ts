import { Component, computed, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { ComptoirApi } from '../../api/comptoir-api';
import { OrdonnanceComptoir, Probleme, TYPE_ANNULEE } from '../../api/comptoir.models';
import { ErreurApi } from '../../api/probleme';
import { Decompte } from '../../etat/decompte';
import { OrdonnanceCourante } from '../../etat/ordonnance-courante';
import { Session } from '../../etat/session';
import { aujourdhuiIso, dateFr } from '../../ordonnance/dates';
import { etatRenouvellement, messageDelivrance } from '../../ordonnance/renouvellement';

type Badge = { texte: string; ton: 'neutre' | 'succes' | 'alerte' | 'danger' };

/**
 * Écran 4 : l'ordonnance retrouvée (F17, F18, F19, F22, F23).
 * N'affiche que ce que contient la réponse de la recherche : ni téléphone, ni motif, ni identifiant.
 * Cacher un bouton n'est qu'un confort : chaque refus du back (403, 409, 410…) est affiché.
 */
@Component({
  selector: 'app-ordonnance',
  templateUrl: './ordonnance.html',
  styleUrl: './ordonnance.css',
})
export class OrdonnancePage {
  private readonly api = inject(ComptoirApi);
  private readonly router = inject(Router);
  private readonly courante = inject(OrdonnanceCourante);
  private readonly session = inject(Session);

  protected readonly dateFr = dateFr;

  /** Le guard garantit qu'une ordonnance est en mémoire. */
  protected readonly ord = computed(() => this.courante.ordonnance() as OrdonnanceComptoir);
  protected readonly moi = this.session.moi;
  protected readonly renouv = computed(() =>
    etatRenouvellement(this.ord().renouvellement, aujourdhuiIso()),
  );

  protected readonly enCours = signal(false);
  /** Une fois la délivrance faite ou refusée pour de bon, le bouton disparaît. */
  protected readonly termine = signal(false);
  protected readonly succes = signal<string | null>(null);
  protected readonly probleme = signal<Probleme | null>(null);
  protected readonly badgeFinal = signal<Badge | null>(null);
  protected readonly decompte = new Decompte();

  protected readonly badge = computed<Badge>(
    () =>
      this.badgeFinal() ??
      (this.renouv().peutDelivrer
        ? { texte: this.renouv().renouvelable ? 'À renouveler' : 'À délivrer', ton: 'neutre' }
        : { texte: 'En attente', ton: 'alerte' }),
  );

  protected readonly boutonVisible = computed(
    () => this.moi() !== null && !this.termine() && this.renouv().peutDelivrer,
  );

  constructor() {
    // F18 : on relit /moi à l'arrivée sur l'écran 4 (la personne au poste a pu changer).
    void this.session.charger();
  }

  protected async agir(): Promise<void> {
    const moi = this.moi();
    const code = this.courante.code();
    if (!moi || !code || this.enCours() || this.decompte.actif()) return;

    this.enCours.set(true);
    this.probleme.set(null);
    this.succes.set(null);
    try {
      if (moi.role === 'PHARMACIEN') {
        const res = await this.api.delivrer(this.ord().id, code);
        this.succes.set(messageDelivrance(res));
        this.badgeFinal.set({
          texte: res.statut === 'A_RENOUVELER' ? `Délivrance ${res.numero} enregistrée` : 'Délivrée',
          ton: 'succes',
        });
      } else {
        await this.api.demanderValidation(this.ord().id, code);
        this.succes.set('Demande envoyée au pharmacien.');
        this.badgeFinal.set({ texte: 'Validation demandée', ton: 'succes' });
      }
      this.termine.set(true);
    } catch (err) {
      if (!(err instanceof ErreurApi)) throw err;
      this.traiterRefus(err);
    } finally {
      this.enCours.set(false);
    }
  }

  private traiterRefus(err: ErreurApi): void {
    const p = err.probleme;
    switch (err.status) {
      case 401:
        return; // l'intercepteur renvoie à la connexion
      case 403:
        // Le rôle a pu changer sur le poste : on relit /moi pour proposer le bon bouton.
        this.probleme.set(p);
        void this.session.charger();
        return;
      case 409:
        this.probleme.set(p);
        this.badgeFinal.set({
          texte: p.type === '/erreurs/trop-tot' ? 'Trop tôt' : 'Déjà délivrée',
          ton: 'alerte',
        });
        this.termine.set(true);
        return;
      case 410:
        // F23 : on lit le type, jamais le texte.
        this.probleme.set(p);
        this.badgeFinal.set({ texte: p.type === TYPE_ANNULEE ? 'Annulée' : 'Bloquée', ton: 'danger' });
        this.termine.set(true);
        return;
      case 429:
        this.probleme.set(p);
        this.decompte.demarrer(err.retryAfter ?? 60);
        return;
      default:
        this.probleme.set(p);
    }
  }

  protected retour(): void {
    this.courante.vider();
    void this.router.navigate(['/comptoir']);
  }
}
