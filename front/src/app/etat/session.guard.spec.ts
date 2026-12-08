import { TestBed } from '@angular/core/testing';
import { ActivatedRouteSnapshot, Router, RouterStateSnapshot, UrlTree } from '@angular/router';
import { Moi } from '../api/comptoir.models';
import { Session } from './session';
import { comptoirGuard } from './session.guard';

const NADIA: Moi = { nom: 'Nadia Benali', role: 'PHARMACIEN', pharmacie: 'Pharmacie Bellevue' };

describe('comptoirGuard', () => {
  let charger: ReturnType<typeof vi.fn>;
  let moi: Moi | null;
  const versConnexion = {} as UrlTree;

  beforeEach(() => {
    moi = null;
    charger = vi.fn();
    TestBed.configureTestingModule({
      providers: [
        { provide: Session, useValue: { moi: () => moi, charger } },
        { provide: Router, useValue: { createUrlTree: vi.fn().mockReturnValue(versConnexion) } },
      ],
    });
  });

  const garder = () =>
    TestBed.runInInjectionContext(() =>
      comptoirGuard({} as ActivatedRouteSnapshot, {} as RouterStateSnapshot),
    );

  it('laisse passer une session déjà connue sans relire /moi', async () => {
    moi = NADIA;
    expect(await garder()).toBe(true);
    expect(charger).not.toHaveBeenCalled();
  });

  it('relit /moi au premier accès au comptoir', async () => {
    charger.mockResolvedValue(NADIA);
    expect(await garder()).toBe(true);
  });

  it('sans session : vers la connexion du comptoir', async () => {
    charger.mockResolvedValue(null);
    expect(await garder()).toBe(versConnexion);
    expect(TestBed.inject(Router).createUrlTree).toHaveBeenCalledWith(['/connexion']);
  });
});
