import { inject, Pipe, PipeTransform } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { cyrillicToLatin } from '../core/i18n/cyrillic-to-latin';

/** The pipe's conversion, for code; call it in an injection context. */
export function injectLabel(): (value: string | null | undefined) => string {
  // the language is fixed for the page's lifetime; switching it reloads
  const latin = inject(TranslocoService).getActiveLang() === 'sr-Latn';

  return (value) => (value && latin ? cyrillicToLatin(value) : (value ?? ''));
}

/**
 * A label the business configured (asset types, custom fields), in the UI's script: one stored in Cyrillic is shown
 * in Latin when the UI is sr-Latn (PHP log 008). Not for data such as client names, which are shown as typed.
 */
@Pipe({ name: 'label' })
export class LabelPipe implements PipeTransform {
  private readonly label = injectLabel();

  transform(value: string | null | undefined): string {
    return this.label(value);
  }
}
