import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { Translation, TranslocoLoader } from '@jsverse/transloco';
import { map, Observable } from 'rxjs';
import { APP_CONFIG } from '../config/app-config';
import { cyrillicToLatin } from './cyrillic-to-latin';

@Injectable({ providedIn: 'root' })
export class TranslationLoader implements TranslocoLoader {
  private readonly http = inject(HttpClient);
  // a new version's texts, not the ones the browser kept (PHP log 022)
  private readonly version = encodeURIComponent(inject(APP_CONFIG).app.version);

  getTranslation(lang: string): Observable<Translation> {
    // Translations are written in Cyrillic only; Latin is derived from them.
    if (lang === 'sr-Latn') {
      return this.http.get<Translation>(`/i18n/sr-Cyrl.json?v=${this.version}`).pipe(map(toLatin));
    }

    return this.http.get<Translation>(`/i18n/${lang}.json?v=${this.version}`);
  }
}

function toLatin(translation: Translation): Translation {
  return Object.fromEntries(
    Object.entries(translation).map(([key, value]) => [
      key,
      typeof value === 'string' ? cyrillicToLatin(value) : toLatin(value),
    ]),
  );
}
