import { provideHttpClient, withFetch, withInterceptors } from '@angular/common/http';
import { ApplicationConfig, provideBrowserGlobalErrorListeners } from '@angular/core';
import { provideRouter } from '@angular/router';
import { preferDevInterceptor } from './api/prefer-dev-interceptor';
import { sessionInterceptor } from './api/session-interceptor';
import { routes } from './app.routes';

// ngDevMode vaut false au build de production : l'intercepteur Prefer (Prism) disparaît du bundle.
const intercepteurs =
  typeof ngDevMode === 'undefined' || ngDevMode
    ? [preferDevInterceptor, sessionInterceptor]
    : [sessionInterceptor];

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideRouter(routes),
    provideHttpClient(withFetch(), withInterceptors(intercepteurs)),
  ],
};
