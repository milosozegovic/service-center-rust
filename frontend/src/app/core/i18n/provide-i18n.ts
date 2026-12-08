import { registerLocaleData } from '@angular/common';
import localeSrCyrlBA from '@angular/common/locales/sr-Cyrl-BA';
import localeSrLatnBA from '@angular/common/locales/sr-Latn-BA';
import {
  DEFAULT_CURRENCY_CODE,
  EnvironmentProviders,
  inject,
  isDevMode,
  LOCALE_ID,
  makeEnvironmentProviders,
  provideAppInitializer,
} from '@angular/core';
import { provideTransloco, TranslocoService } from '@jsverse/transloco';
import { firstValueFrom } from 'rxjs';
import { APP_CONFIG } from '../config/app-config';
import { TranslationLoader } from './translation-loader';

export const LANGUAGES = ['sr-Cyrl', 'sr-Latn', 'en'] as const;
export type Language = (typeof LANGUAGES)[number];

const SOURCE_LANGUAGE: Language = 'sr-Cyrl';

// CLDR locales for dates, numbers and money (1.234,56 KM); Bosnia and Herzegovina is the only market so far
const LOCALE_IDS: Record<Language, string> = {
  'sr-Cyrl': 'sr-Cyrl-BA',
  'sr-Latn': 'sr-Latn-BA',
  en: 'en',
};

function configuredLanguage(): Language {
  const locale = inject(APP_CONFIG).locale;

  return LANGUAGES.find((language) => language === locale) ?? SOURCE_LANGUAGE;
}

/**
 * Transloco plus Angular's locale, both for the language in the app config. LOCALE_ID is fixed at
 * bootstrap, so switching languages means reloading the page.
 */
export function provideI18n(): EnvironmentProviders {
  registerLocaleData(localeSrCyrlBA);
  registerLocaleData(localeSrLatnBA);

  return makeEnvironmentProviders([
    provideTransloco({
      config: {
        availableLangs: [...LANGUAGES],
        defaultLang: SOURCE_LANGUAGE,
        fallbackLang: SOURCE_LANGUAGE,
        missingHandler: { useFallbackTranslation: true },
        reRenderOnLangChange: true,
        prodMode: !isDevMode(),
      },
      loader: TranslationLoader,
    }),
    { provide: LOCALE_ID, useFactory: () => LOCALE_IDS[configuredLanguage()] },
    { provide: DEFAULT_CURRENCY_CODE, useValue: 'BAM' },
    provideAppInitializer(() => {
      const transloco = inject(TranslocoService);
      const language = configuredLanguage();

      transloco.setActiveLang(language);
      document.documentElement.lang = language;

      // first render waits for the translations, so keys never flash on screen
      return firstValueFrom(transloco.load(language));
    }),
  ]);
}
