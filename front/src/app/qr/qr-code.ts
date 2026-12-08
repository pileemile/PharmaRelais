import { Component, computed, input } from '@angular/core';
import { create } from 'qrcode';

/** Marge blanche autour du QR code, en modules : la norme en demande 4 pour que la douchette le lise. */
const MARGE = 4;

/**
 * Chemin SVG des modules noirs du QR code qui contient `texte`.
 * Calculé dans le navigateur : le code ne part vers aucun service de génération d'images.
 */
export function cheminQr(texte: string): { cote: number; chemin: string } {
  const { modules } = create(texte, { errorCorrectionLevel: 'M' });
  const morceaux: string[] = [];
  for (let ligne = 0; ligne < modules.size; ligne++) {
    for (let colonne = 0; colonne < modules.size; colonne++) {
      if (modules.get(ligne, colonne))
        morceaux.push(`M${colonne + MARGE} ${ligne + MARGE}h1v1h-1z`);
    }
  }
  return { cote: modules.size + 2 * MARGE, chemin: morceaux.join('') };
}

/**
 * QR code dessiné en SVG par le template Angular : ni innerHTML, ni image externe (CSP inchangée).
 */
@Component({
  selector: 'app-qr-code',
  template: `
    <svg
      [attr.viewBox]="'0 0 ' + qr().cote + ' ' + qr().cote"
      role="img"
      [attr.aria-label]="libelle()"
      shape-rendering="crispEdges"
    >
      <rect [attr.width]="qr().cote" [attr.height]="qr().cote" fill="#fff" />
      <path [attr.d]="qr().chemin" fill="#000" />
    </svg>
  `,
  styles: `
    :host {
      display: block;
    }
    svg {
      display: block;
      width: 100%;
      height: auto;
    }
  `,
})
export class QrCode {
  readonly texte = input.required<string>();
  readonly libelle = input('QR code');

  protected readonly qr = computed(() => cheminQr(this.texte()));
}
