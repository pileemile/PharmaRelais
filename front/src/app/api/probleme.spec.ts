import { HttpErrorResponse, HttpHeaders } from '@angular/common/http';
import { lireRetryAfter, versErreurApi } from './probleme';

describe('erreurs problem+json (F9, F15)', () => {
  it('reprend le title et le type du back', () => {
    const err = versErreurApi(
      new HttpErrorResponse({
        status: 410,
        error: {
          type: '/erreurs/annulee',
          title: 'Le prescripteur a annulé cette ordonnance.',
          detail: 'Ne délivrez pas. Orientez le patient vers son médecin.',
          status: 410,
        },
      }),
    );
    expect(err.status).toBe(410);
    expect(err.probleme.type).toBe('/erreurs/annulee');
    expect(err.probleme.title).toBe('Le prescripteur a annulé cette ordonnance.');
    expect(err.probleme.detail).toBe('Ne délivrez pas. Orientez le patient vers son médecin.');
    expect(err.retryAfter).toBeNull();
  });

  it('lit Retry-After sur un 429', () => {
    const err = versErreurApi(
      new HttpErrorResponse({
        status: 429,
        headers: new HttpHeaders({ 'Retry-After': '60' }),
        error: {
          type: '/erreurs/trop-d-essais',
          title: 'Trop de codes incorrects. Réessayez dans une minute.',
          status: 429,
        },
      }),
    );
    expect(err.retryAfter).toBe(60);
  });

  it('accepte un corps problem+json reçu en texte', () => {
    const err = versErreurApi(
      new HttpErrorResponse({
        status: 404,
        error: '{"type":"/erreurs/introuvable","title":"Aucune ordonnance ne correspond à ce code.","status":404}',
      }),
    );
    expect(err.probleme.title).toBe('Aucune ordonnance ne correspond à ce code.');
  });

  it('se replie sur un message générique sans réponse du serveur', () => {
    const err = versErreurApi(new HttpErrorResponse({ status: 0, error: new ProgressEvent('error') }));
    expect(err.probleme.title).toBe('Le serveur PharmaRelais ne répond pas.');
  });

  it('ignore un Retry-After invalide', () => {
    expect(lireRetryAfter('abc')).toBeNull();
    expect(lireRetryAfter(null)).toBeNull();
    expect(lireRetryAfter('0')).toBeNull();
  });
});
