import { Component, input } from '@angular/core';
import { toObservable, toSignal } from '@angular/core/rxjs-interop';
import { AbstractControl } from '@angular/forms';
import { TranslocoDirective } from '@jsverse/transloco';
import { Message } from 'primeng/message';
import { map, startWith, switchMap } from 'rxjs';

interface ShownError {
  /** Key under `common.errors`, or null when `text` is the server's message */
  key: string | null;
  params?: Record<string, unknown>;
  text?: string;
}

/** The first error of a touched control, under its field. */
@Component({
  selector: 'app-field-error',
  imports: [TranslocoDirective, Message],
  templateUrl: './field-error.html',
})
export class FieldError {
  readonly control = input.required<AbstractControl>();

  // controls aren't signals; their events are what tells this OnPush component to update
  protected readonly error = toSignal(
    toObservable(this.control).pipe(
      switchMap((control) =>
        control.events.pipe(
          startWith(null),
          map(() => shownError(control)),
        ),
      ),
    ),
  );
}

function shownError(control: AbstractControl): ShownError | null {
  const errors = control.errors;

  if (!control.touched || !errors) {
    return null;
  }

  if (errors['server']) {
    return { key: null, text: errors['server'] as string };
  }

  const [key, params] = Object.entries(errors)[0];

  return { key, params: typeof params === 'object' ? (params as Record<string, unknown>) : {} };
}
