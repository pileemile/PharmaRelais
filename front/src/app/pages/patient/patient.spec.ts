import { provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { sessionInterceptor } from '../../api/session-interceptor';
import { OrdonnancePatient } from '../../api/patient.models';
import { PatientPage } from './patient';

const CAMILLE: OrdonnancePatient = {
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
};

const DELIVREE: OrdonnancePatient = {
  ...CAMILLE,
  statut: 'DELIVREE',
  code: undefined,
  delivreeLe: '2026-12-09T10:42:00+01:00',
  renouvellement: { total: 1, effectuees: 1, prochaineDes: '2027-01-08' },
};

describe('écran 2 : la patiente et le QR code de son ordonnance', () => {
  let http: HttpTestingController;
  let navigate: ReturnType<typeof vi.fn>;

  beforeEach(() => {
    navigate = vi.fn().mockResolvedValue(true);
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(withInterceptors([sessionInterceptor])),
        provideHttpClientTesting(),
        { provide: Router, useValue: { navigate } },
      ],
    });
    http = TestBed.inject(HttpTestingController);
  });

  afterEach(() => http.verify());

  async function ouvrir(reponse: OrdonnancePatient[]) {
    const fixture = TestBed.createComponent(PatientPage);
    http.expectOne('/api/patient/ordonnances').flush(reponse);
    await fixture.whenStable();
    fixture.detectChanges();
    return fixture;
  }

  it('affiche le QR code et le code groupé par quatre', async () => {
    const fixture = await ouvrir([CAMILLE]);
    const el: HTMLElement = fixture.nativeElement;
    expect(el.querySelector('app-qr-code svg')).not.toBeNull();
    expect(el.querySelector('.valeur')?.textContent?.trim()).toBe('K7QM 3XWP 9TDA');
    expect(el.textContent).toContain("Valable jusqu'au 08/03/2027");
    fixture.destroy();
  });

  it('détruit le QR code quand le comptoir a délivré', async () => {
    const fixture = await ouvrir([CAMILLE]);
    const page = fixture.componentInstance;

    const relecture = page.charger();
    http.expectOne('/api/patient/ordonnances').flush([DELIVREE]);
    await relecture;
    fixture.detectChanges();

    const el: HTMLElement = fixture.nativeElement;
    expect(el.querySelector('app-qr-code')).toBeNull();
    expect(el.textContent).not.toContain('K7QM');
    expect(el.querySelector('.detruit')?.textContent).toContain("Ce QR code vient d'être détruit");
    expect(el.querySelector('.detruit')?.textContent).toContain('délivrée le 09/12/2026 à 10 h 42');
    expect(el.querySelector('.badge')?.textContent).toBe('Délivrée');
    fixture.destroy();
  });

  it('renouvelable : la délivrance partielle se voit, le QR code reste', async () => {
    const hugo: OrdonnancePatient = {
      ...CAMILLE,
      id: '0b7e4d21-8c3a-4f6e-a1d5-7e9c2b4f6a18',
      statut: 'A_RENOUVELER',
      code: 'R3NV8WQ2KMTB',
      renouvellement: { total: 3, effectuees: 1, prochaineDes: '2026-12-04' },
      delivreeLe: '2026-11-04T09:00:00+01:00',
    };
    const fixture = await ouvrir([hugo]);
    const el: HTMLElement = fixture.nativeElement;
    expect(el.querySelector('.badge')?.textContent).toBe('1 sur 3 délivrées');
    expect(el.querySelector('.bandeau.succes')).toBeNull();

    const relecture = fixture.componentInstance.charger();
    http.expectOne('/api/patient/ordonnances').flush([
      {
        ...hugo,
        renouvellement: { total: 3, effectuees: 2, prochaineDes: '2027-01-04' },
        delivreeLe: '2026-12-08T13:31:43Z',
      },
    ]);
    await relecture;
    fixture.detectChanges();

    expect(el.querySelector('app-qr-code svg')).not.toBeNull();
    expect(el.querySelector('.badge')?.textContent).toBe('2 sur 3 délivrées');
    expect(el.querySelector('.bandeau.succes')?.textContent).toContain(
      'Délivrance 2 sur 3 enregistrée',
    );
    expect(el.textContent).toContain('Dernière délivrance le 08/12/2026 à 14 h 31');
    expect(el.textContent).toContain('Suivante à partir du 04/01/2027');
    fixture.destroy();
  });

  it('ordonnance déjà délivrée à l’ouverture : pas de QR code', async () => {
    const fixture = await ouvrir([DELIVREE]);
    const el: HTMLElement = fixture.nativeElement;
    expect(el.querySelector('app-qr-code')).toBeNull();
    expect(el.querySelector('.detruit')?.textContent).toContain('QR code détruit');
    fixture.destroy();
  });

  it('sans session patiente : retour à la connexion patiente, pas à celle du comptoir', async () => {
    const fixture = TestBed.createComponent(PatientPage);
    http
      .expectOne('/api/patient/ordonnances')
      .flush(
        { type: '/erreurs/session', title: 'Reconnectez-vous', status: 401 },
        { status: 401, statusText: 'Unauthorized' },
      );
    await fixture.whenStable();
    expect(navigate).toHaveBeenCalledWith(['/patient/connexion']);
    expect(navigate).not.toHaveBeenCalledWith(['/connexion']);
    fixture.destroy();
  });
});
