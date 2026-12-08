import { aujourdhuiIso, dateFr, dateHeureFr } from './dates';
import { etatRenouvellement, messageDelivrance } from './renouvellement';

const LE_09_12 = '2026-12-09';

describe('renouvellement à l’écran 4 (F22)', () => {
  it('ordonnance simple : rien de plus, bouton « Délivrer »', () => {
    const e = etatRenouvellement({ total: 1, effectuees: 0, prochaineDes: '2026-12-08' }, LE_09_12);
    expect(e.renouvelable).toBe(false);
    expect(e.libelle).toBeNull();
    expect(e.bandeau).toBeNull();
    expect(e.peutDelivrer).toBe(true);
    expect(e.suffixeBouton).toBe('');
  });

  it('2 sur 3, date passée : délivrable', () => {
    const e = etatRenouvellement({ total: 3, effectuees: 1, prochaineDes: '2026-12-04' }, LE_09_12);
    expect(e.libelle).toBe('Délivrance 2 sur 3 · Possible depuis le 04/12/2026');
    expect(e.peutDelivrer).toBe(true);
    expect(e.suffixeBouton).toBe(' (2/3)');
  });

  it('3 sur 3, date future : bandeau, pas de bouton', () => {
    const e = etatRenouvellement({ total: 3, effectuees: 2, prochaineDes: '2027-01-04' }, LE_09_12);
    expect(e.bandeau).toBe('Pas avant le 04/01/2027.');
    expect(e.peutDelivrer).toBe(false);
  });

  it('le jour même de prochaineDes, c’est possible', () => {
    const e = etatRenouvellement({ total: 3, effectuees: 1, prochaineDes: LE_09_12 }, LE_09_12);
    expect(e.peutDelivrer).toBe(true);
  });

  it('la première délivrance ne dépend pas de la date', () => {
    const e = etatRenouvellement({ total: 3, effectuees: 0, prochaineDes: '2027-01-04' }, LE_09_12);
    expect(e.peutDelivrer).toBe(true);
    expect(e.libelle).toBe('Délivrance 1 sur 3');
  });

  it('tout est délivré : pas de bouton', () => {
    const e = etatRenouvellement({ total: 3, effectuees: 3, prochaineDes: '2027-02-04' }, LE_09_12);
    expect(e.peutDelivrer).toBe(false);
  });
});

describe('message après délivrance (F19, F22)', () => {
  it('ordonnance simple', () => {
    expect(
      messageDelivrance({
        id: '6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40',
        statut: 'DELIVREE',
        numero: 1,
        restantes: 0,
        delivreeLe: '2026-12-09T10:42:00+01:00',
      }),
    ).toBe('Délivrée le 09/12/2026 à 10 h 42.');
  });

  it('renouvellement', () => {
    expect(
      messageDelivrance({
        id: '0b7e4d21-8c3a-4f6e-a1d5-7e9c2b4f6a18',
        statut: 'A_RENOUVELER',
        numero: 2,
        restantes: 1,
        delivreeLe: '2026-12-09T10:42:00+01:00',
        prochaineDes: '2027-01-04',
      }),
    ).toBe(
      'Délivrance 2 enregistrée le 09/12/2026 à 10 h 42. Reste 1 délivrance(s), la prochaine à partir du 04/01/2027.',
    );
  });
});

describe('dates', () => {
  it('formate en français', () => {
    expect(dateFr('1991-03-14')).toBe('14/03/1991');
    expect(dateHeureFr('2026-12-09T09:42:00Z')).toBe('09/12/2026 à 10 h 42');
  });

  it('donne la date du jour à Paris', () => {
    expect(aujourdhuiIso(new Date('2026-12-08T23:30:00Z'))).toBe('2026-12-09');
  });
});
