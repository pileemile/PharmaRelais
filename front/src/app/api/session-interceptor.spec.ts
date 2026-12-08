import { provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { ComptoirApi } from './comptoir-api';
import { ErreurApi } from './probleme';
import { sessionInterceptor } from './session-interceptor';

describe('intercepteur de session', () => {
  let http: HttpTestingController;
  let api: ComptoirApi;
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
    api = TestBed.inject(ComptoirApi);
  });

  afterEach(() => http.verify());

  const probleme401 = (type: string, title: string) => ({ type, title, status: 401 });

  it('renvoie à la connexion quand la session a expiré', async () => {
    const appel = api.moi();
    http
      .expectOne('/api/comptoir/moi')
      .flush(probleme401('/erreurs/session', 'Reconnectez-vous'), { status: 401, statusText: 'Unauthorized' });
    await expect(appel).rejects.toBeInstanceOf(ErreurApi);
    expect(navigate).toHaveBeenCalledWith(['/connexion']);
  });

  it('reste sur place pour un mot de passe incorrect, et transmet le title', async () => {
    const appel = api.connexion('nbenali', 'mauvais');
    const req = http.expectOne('/api/comptoir/connexion');
    expect(req.request.body).toEqual({ identifiant: 'nbenali', motDePasse: 'mauvais' });
    req.flush(probleme401('/erreurs/identifiants', 'Identifiant ou mot de passe incorrect.'), {
      status: 401,
      statusText: 'Unauthorized',
    });
    const err = (await appel.catch((e: unknown) => e)) as ErreurApi;
    expect(err.probleme.title).toBe('Identifiant ou mot de passe incorrect.');
    expect(navigate).not.toHaveBeenCalled();
  });
});
