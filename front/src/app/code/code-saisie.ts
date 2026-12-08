/**
 * Saisie du code d'ordonnance (F13).
 * 12 caractères tirés de A-Z et 2-9 sans 0, O, 1 ni I (caractères ambigus à l'oral et à l'écran).
 */
export const LONGUEUR_CODE = 12;

const HORS_ALPHABET = /[^A-HJ-NP-Z2-9]/g;

/** Met en majuscules, retire tout caractère hors alphabet, coupe à 12. C'est ce qu'on envoie. */
export function nettoyer(saisie: string): string {
  return saisie.toUpperCase().replace(HORS_ALPHABET, '').slice(0, LONGUEUR_CODE);
}

/** Affiche par groupes de quatre : "K7QM3XWP9TDA" -> "K7QM 3XWP 9TDA". */
export function afficher(code: string): string {
  return code.match(/.{1,4}/g)?.join(' ') ?? '';
}

export function estComplet(code: string): boolean {
  return code.length === LONGUEUR_CODE;
}
