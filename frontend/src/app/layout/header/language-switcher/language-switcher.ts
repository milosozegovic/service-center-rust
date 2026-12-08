import { Component, inject, signal } from '@angular/core';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MenuItem } from 'primeng/api';
import { ButtonDirective } from 'primeng/button';
import { Menu } from 'primeng/menu';
import { Language } from '../../../core/api/api';
import { AuthService } from '../../../core/auth/auth-service';
import { APP_CONFIG } from '../../../core/config/app-config';

/** Each in its own script, so it can be found whatever the page is in. */
const NAMES: Record<Language, string> = {
  'sr-Cyrl': 'Ћирилица',
  'sr-Latn': 'Latinica',
  en: 'English',
};

/** The signed-in user's language; choosing one saves it and reloads the page in it (PHP log 006). */
@Component({
  selector: 'app-language-switcher',
  imports: [TranslocoDirective, ButtonDirective, Menu],
  templateUrl: './language-switcher.html',
})
export class LanguageSwitcher {
  private readonly auth = inject(AuthService);
  protected readonly current = inject(TranslocoService).getActiveLang() as Language;
  protected readonly name = NAMES[this.current];
  protected readonly saving = signal(false);

  protected readonly languages: MenuItem[] = inject(APP_CONFIG).languages.map((language) => ({
    label: NAMES[language],
    // a fixed-width blank icon keeps the names lined up with the current one's check mark
    icon: language === this.current ? 'pi pi-fw pi-check' : 'pi pi-fw',
    command: () => this.choose(language),
  }));

  private choose(language: Language): void {
    if (language === this.current) {
      return;
    }

    this.saving.set(true);
    this.auth.setLanguage(language).subscribe({
      next: () => window.location.reload(),
      error: () => this.saving.set(false),
    });
  }
}
