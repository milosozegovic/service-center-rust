import { provideHttpClient, withFetch, withInterceptors } from '@angular/common/http';
import { ApplicationConfig, provideBrowserGlobalErrorListeners } from '@angular/core';
import {
  provideRouter,
  withComponentInputBinding,
  withNavigationErrorHandler,
} from '@angular/router';
import Aura from '@primeuix/themes/aura';
import { ConfirmationService, MessageService } from 'primeng/api';
import { providePrimeNG } from 'primeng/config';
import { routes } from './app.routes';
import { authInterceptor } from './core/auth/auth-interceptor';
import { APP_CONFIG, AppConfig } from './core/config/app-config';
import { errorInterceptor } from './core/http/error-interceptor';
import { provideI18n } from './core/i18n/provide-i18n';
import { reloadOnStaleFiles } from './core/updates/stale-files';

export function appConfig(config: AppConfig): ApplicationConfig {
  return {
    providers: [
      { provide: APP_CONFIG, useValue: config },
      provideBrowserGlobalErrorListeners(),
      provideRouter(
        routes,
        withComponentInputBinding(),
        withNavigationErrorHandler((error) => void reloadOnStaleFiles(error)),
      ),
      provideHttpClient(withFetch(), withInterceptors([authInterceptor, errorInterceptor])),
      providePrimeNG({
        // PRIMEUI_LICENSE in Laravel's .env (PHP log 002); without a valid key, PrimeNG shows a license banner
        license: config.primeuiLicense ?? undefined,
        theme: {
          preset: Aura,
          options: {
            // dark mode only when .app-dark is on <html>; Tailwind's dark: variant uses the same class
            darkModeSelector: '.app-dark',
            // the order styles.css declares, so Tailwind utilities can override component styles
            cssLayer: { name: 'primeng', order: 'theme, base, primeng' },
          },
        },
      }),
      provideI18n(),
      // the layout shows their toasts and confirmation dialogs
      MessageService,
      ConfirmationService,
    ],
  };
}
