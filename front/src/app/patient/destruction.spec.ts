import { OrdonnancePatient } from '../api/patient.models';
import { codesDetruits, raisonDestruction, unCodeEstActif } from './destruction';

function ordonnancePatient(modif: Partial<OrdonnancePatient> = {}): OrdonnancePatient {
  return {
    id: '6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40',
    prescripteur: { nom: 'Dr Julien Roche', specialite: 'cardiologue', rpps: '10000000000' },
    emiseLe: '2026-12-08',
    valableJusquAu: '2027-03-08',
    lignes: [
      { medicament: 'Bisoprolol 2,5 mg', posologie: '1 comprimé le matin', duree: '30 jours' },
    ],
    renouvellement: { total: 1, effectuees: 0, prochaineDes: '2026-12-08' },
    statut: 'A_DELIVRER',
    code: 'K7QM3XWP9TDA',
    ...modif,
  };
}

describe('destruction du QR code (écran 2)', () => {
  it('pas de raison tant que le code sert', () => {
    expect(raisonDestruction(ordonnancePatient())).toBeNull();
  });

  it('donne la raison : délivrée, annulée, expirée', () => {
    const delivree = ordonnancePatient({
      statut: 'DELIVREE',
      code: undefined,
      delivreeLe: '2026-12-09T10:42:00+01:00',
    });
    expect(raisonDestruction(delivree)).toBe(
      'Ordonnance délivrée le 09/12/2026 à 10 h 42. Ce code ne sert plus.',
    );
    expect(raisonDestruction(ordonnancePatient({ statut: 'ANNULEE', code: undefined }))).toContain(
      'annulé',
    );
    expect(raisonDestruction(ordonnancePatient({ statut: 'EXPIREE', code: undefined }))).toContain(
      '08/03/2027',
    );
  });

  it('repère les QR codes qui viennent de disparaître', () => {
    const avant = [
      ordonnancePatient(),
      ordonnancePatient({ id: 'b', statut: 'ANNULEE', code: undefined }),
    ];
    const apres = [ordonnancePatient({ statut: 'DELIVREE', code: undefined }), avant[1]];
    expect(codesDetruits(avant, apres)).toEqual(['6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40']);
    expect(codesDetruits(avant, avant)).toEqual([]);
  });

  it('surveille tant qu’un QR code est affiché', () => {
    expect(unCodeEstActif([ordonnancePatient()])).toBe(true);
    expect(unCodeEstActif([ordonnancePatient({ code: undefined, statut: 'DELIVREE' })])).toBe(
      false,
    );
  });
});
