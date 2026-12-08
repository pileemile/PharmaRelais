import { TestBed } from '@angular/core/testing';
import { create } from 'qrcode';
import { QrCode, cheminQr } from './qr-code';

describe('QR code de l’ordonnance (écran 2)', () => {
  it('dessine exactement les modules noirs du QR code, avec une marge de 4', () => {
    const { modules } = create('K7QM3XWP9TDA', { errorCorrectionLevel: 'M' });
    let noirs = 0;
    for (let l = 0; l < modules.size; l++)
      for (let c = 0; c < modules.size; c++) if (modules.get(l, c)) noirs++;

    const { cote, chemin } = cheminQr('K7QM3XWP9TDA');
    expect(cote).toBe(modules.size + 8);
    expect(chemin.match(/M/g)?.length).toBe(noirs);
    // Coin du motif de repérage en haut à gauche : premier module noir, décalé de la marge.
    expect(chemin.startsWith('M4 4h1v1h-1z')).toBe(true);
  });

  it('deux codes donnent deux QR codes différents', () => {
    expect(cheminQr('K7QM3XWP9TDA').chemin).not.toBe(cheminQr('R3NV8WQ2KMTB').chemin);
  });

  it('se rend en SVG, sans image externe', () => {
    const fixture = TestBed.createComponent(QrCode);
    fixture.componentRef.setInput('texte', 'K7QM3XWP9TDA');
    fixture.componentRef.setInput('libelle', 'QR code de l’ordonnance');
    fixture.detectChanges();
    const el: HTMLElement = fixture.nativeElement;
    const svg = el.querySelector('svg');
    expect(svg?.getAttribute('aria-label')).toBe('QR code de l’ordonnance');
    expect(svg?.getAttribute('viewBox')).toBe(
      `0 0 ${cheminQr('K7QM3XWP9TDA').cote} ${cheminQr('K7QM3XWP9TDA').cote}`,
    );
    expect(el.querySelector('path')?.getAttribute('d')).toBe(cheminQr('K7QM3XWP9TDA').chemin);
    expect(el.querySelector('img')).toBeNull();
  });
});
