import { afficher, estComplet, nettoyer } from './code-saisie';

describe('saisie du code (F13)', () => {
  it.each([
    ['k7qm3xwp9tda', 'K7QM 3XWP 9TDA', 'K7QM3XWP9TDA'],
    ['K7QM-3XWP 9TDA', 'K7QM 3XWP 9TDA', 'K7QM3XWP9TDA'],
    // Le 1 est hors alphabet : un code « à la maquette » ne passe pas, le bouton reste grisé.
    ['4821', '482', '482'],
  ])('« %s » s’affiche « %s » et s’envoie « %s »', (saisie, affiche, envoye) => {
    const code = nettoyer(saisie);
    expect(code).toBe(envoye);
    expect(afficher(code)).toBe(affiche);
  });

  it('retire les caractères ambigus 0, O, 1 et I', () => {
    expect(nettoyer('0O1IAB')).toBe('AB');
    expect(nettoyer('o0i1l')).toBe('L');
  });

  it('coupe à 12 caractères', () => {
    expect(nettoyer('K7QM3XWP9TDAZZZZ')).toBe('K7QM3XWP9TDA');
  });

  it('n’accepte le code que s’il est complet', () => {
    expect(estComplet(nettoyer('4821'))).toBe(false);
    expect(estComplet(nettoyer('k7qm 3xwp 9tda'))).toBe(true);
  });

  it('affiche une chaîne vide pour un code vide', () => {
    expect(afficher('')).toBe('');
  });
});
