import { InjectionToken } from '@angular/core';
import { Language } from '../api/api';
import { User } from '../auth/user';

export interface AppConfig {
  app: {
    name: string;
    env: string;
    /** The release package's, or "dev" (PHP log 022). */
    version: string;
  };
  business: {
    /** Null until the owner names the business in the settings (PHP log 017). */
    name: string | null;
    /** In the VAT system; outside it, prices carry 0% (PHP log 006). */
    vat_payer: boolean;
    vat_rate: number;
  };
  locale: string;
  /** What the header's language switcher offers (APP_LANGUAGES, PHP log 006). */
  languages: Language[];
  user: User | null;
  primeuiLicense: string | null;
}

export const APP_CONFIG = new InjectionToken<AppConfig>('APP_CONFIG');

/** Reads the config block Laravel's SPA shell injects into index.html. */
export function readAppConfig(): AppConfig {
  const element = document.getElementById('app-config');

  if (!element?.textContent) {
    throw new Error(
      'No #app-config block: open the app through Laravel, not the dev server directly.',
    );
  }

  return JSON.parse(element.textContent) as AppConfig;
}
