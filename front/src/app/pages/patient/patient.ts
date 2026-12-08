import { Component, DestroyRef, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { PatientApi } from '../../api/patient-api';
import { OrdonnancePatient, StatutPatient } from '../../api/patient.models';
import { ErreurApi } from '../../api/probleme';
import { afficher } from '../../code/code-saisie';
import { dateFr, dateHeureFr } from '../../ordonnance/dates';
import {
  codesDetruits,
  delivrancesNouvelles,
  libelleBadge,
  raisonDestruction,
  unCodeEstActif,
} from '../../patient/destruction';
import { QrCode } from '../../qr/qr-code';

/** Relecture tant qu'un QR code est affiché : il disparaît peu après la délivrance au comptoir. */
export const INTERVALLE_RELECTURE_MS = 10_000;

const BADGES: Record<StatutPatient, { texte: string; ton: string }> = {
  A_DELIVRER: { texte: 'À délivrer', ton: 'neutre' },
  A_RENOUVELER: { texte: 'À renouveler', ton: 'neutre' },
  DELIVREE: { texte: 'Délivrée', ton: 'succes' },
  EXPIREE: { texte: 'Expirée', ton: 'alerte' },
  ANNULEE: { texte: 'Annulée', ton: 'danger' },
};

/**
 * Écran 2 · MediSlot, la patiente et son code. Un QR code par ordonnance, qui contient le code.
 * Corrige la maquette : pas d'identifiant dans l'adresse (/patient), code de 12 caractères,
 * connexion obligatoire, QR code dessiné dans le navigateur.
 * Le QR code se détruit dès que le back ne renvoie plus le code (délivrée, annulée, expirée).
 */
@Component({
  selector: 'app-patient',
  imports: [QrCode],
  templateUrl: './patient.html',
  styleUrl: './patient.css',
})
export class PatientPage {
  private readonly api = inject(PatientApi);
  private readonly router = inject(Router);

  protected readonly dateFr = dateFr;
  protected readonly dateHeureFr = dateHeureFr;
  protected readonly libelleBadge = libelleBadge;
  protected readonly afficher = afficher;
  protected readonly raisonDestruction = raisonDestruction;
  protected readonly badges = BADGES;

  protected readonly ordonnances = signal<OrdonnancePatient[] | null>(null);
  protected readonly erreur = signal<string | null>(null);
  /** QR codes détruits pendant que la page était ouverte. */
  protected readonly justeDetruits = signal<ReadonlySet<string>>(new Set());
  /** Délivrances partielles arrivées pendant que la page était ouverte (le QR code reste). */
  protected readonly justeDelivrees = signal<ReadonlySet<string>>(new Set());

  private minuterie: ReturnType<typeof setInterval> | null = null;

  constructor() {
    inject(DestroyRef).onDestroy(() => this.arreter());
    void this.charger();
  }

  async charger(): Promise<void> {
    try {
      const liste = await this.api.ordonnances();
      const avant = this.ordonnances();
      const detruits = avant ? codesDetruits(avant, liste) : [];
      if (detruits.length > 0) this.justeDetruits.update((s) => new Set([...s, ...detruits]));
      const delivrees = avant ? delivrancesNouvelles(avant, liste) : [];
      if (delivrees.length > 0) this.justeDelivrees.update((s) => new Set([...s, ...delivrees]));
      this.ordonnances.set(liste);
      this.erreur.set(null);
      if (unCodeEstActif(liste)) this.surveiller();
      else this.arreter();
    } catch (err) {
      if (!(err instanceof ErreurApi)) throw err;
      if (err.status === 401) {
        // Session absente ou expirée : on oublie tout, codes compris.
        this.arreter();
        this.ordonnances.set(null);
        await this.router.navigate(['/patient/connexion']);
        return;
      }
      this.erreur.set(err.probleme.title);
    }
  }

  protected async seDeconnecter(): Promise<void> {
    this.arreter();
    this.ordonnances.set(null);
    try {
      await this.api.deconnexion();
    } finally {
      await this.router.navigate(['/patient/connexion']);
    }
  }

  private surveiller(): void {
    if (this.minuterie === null) {
      this.minuterie = setInterval(() => void this.charger(), INTERVALLE_RELECTURE_MS);
    }
  }

  private arreter(): void {
    if (this.minuterie !== null) clearInterval(this.minuterie);
    this.minuterie = null;
  }
}
