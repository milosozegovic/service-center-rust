import { Component, computed, effect, inject, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { InputNumber } from 'primeng/inputnumber';
import { InputText } from 'primeng/inputtext';
import { RadioButton } from 'primeng/radiobutton';
import { Skeleton } from 'primeng/skeleton';
import { map } from 'rxjs';
import { applyValidationErrors } from '../../../../core/http/validation-errors';
import { FieldError } from '../../../../shared/field-error/field-error';
import { SettingsService } from '../../settings-service';

/** The prefix, a plain counter or a yearly number, and the next number (PHP log 009, PHP log 017). */
@Component({
  selector: 'app-numbering-card',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    InputNumber,
    InputText,
    RadioButton,
    Skeleton,
    FieldError,
  ],
  templateUrl: './numbering-card.html',
})
export class NumberingCard {
  private readonly settings = inject(SettingsService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  protected readonly numbering = this.settings.numbering();
  protected readonly saving = signal(false);
  protected readonly year = new Date().getFullYear();

  protected readonly form = inject(NonNullableFormBuilder).group({
    prefix: ['', [Validators.maxLength(10), Validators.pattern(/^[\p{L}\p{N}\-/._]*$/u)]],
    yearly: [false],
    next: [1 as number | null, [Validators.required, Validators.min(1), Validators.max(9999999)]],
  });

  private readonly formState = toSignal(this.form.events.pipe(map(() => this.form.getRawValue())), {
    initialValue: this.form.getRawValue(),
  });

  /** What was saved, with numbers already taken skipped, until the form is changed; then what the form says. */
  protected readonly preview = computed(() => {
    const value = this.formState();
    const saved = this.numbering.hasValue() ? this.numbering.value()?.data : undefined;

    if (saved && this.form.pristine) {
      return saved.preview;
    }

    const next = value.next ?? 1;

    return value.yearly
      ? `${value.prefix}${this.year}-${String(next).padStart(4, '0')}`
      : `${value.prefix}${next}`;
  });

  constructor() {
    effect(() => {
      const saved = this.numbering.hasValue() ? this.numbering.value()?.data : undefined;

      if (saved) {
        this.form.reset({ prefix: saved.prefix, yearly: saved.yearly, next: saved.next });
      }
    });
  }

  protected invalid(field: 'prefix' | 'next'): boolean {
    this.formState();
    const control = this.form.controls[field];

    return control.touched && control.invalid;
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const value = this.form.getRawValue();

    this.saving.set(true);

    this.settings.saveNumbering({ ...value, next: value.next ?? 1 }).subscribe({
      next: (saved) => {
        this.saving.set(false);
        this.numbering.set({ data: saved });
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('settings.numbering.saved'),
          detail: this.transloco.translate('settings.numbering.nextIs', { number: saved.preview }),
        });
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }
}
