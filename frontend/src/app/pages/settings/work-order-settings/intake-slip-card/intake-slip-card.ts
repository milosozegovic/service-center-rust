import { Component, effect, inject, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Skeleton } from 'primeng/skeleton';
import { Textarea } from 'primeng/textarea';
import { applyValidationErrors } from '../../../../core/http/validation-errors';
import { FieldError } from '../../../../shared/field-error/field-error';
import { SettingsService } from '../../settings-service';

/** The terms printed on the intake slip (PHP log 021). */
@Component({
  selector: 'app-intake-slip-card',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Skeleton, Textarea, FieldError],
  templateUrl: './intake-slip-card.html',
})
export class IntakeSlipCard {
  private readonly settings = inject(SettingsService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  protected readonly slip = this.settings.intakeSlip();
  protected readonly saving = signal(false);

  protected readonly form = new FormGroup({
    terms: new FormControl('', { nonNullable: true, validators: Validators.maxLength(2000) }),
  });

  private readonly formState = toSignal(this.form.events);

  constructor() {
    effect(() => {
      const saved = this.slip.hasValue() ? this.slip.value()?.data : undefined;

      if (saved) {
        this.form.reset({ terms: saved.terms });
      }
    });
  }

  protected invalid(): boolean {
    this.formState();
    const control = this.form.controls.terms;

    return control.touched && control.invalid;
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    this.saving.set(true);

    this.settings.saveIntakeSlip(this.form.getRawValue()).subscribe({
      next: (saved) => {
        this.saving.set(false);
        this.slip.set({ data: saved });
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('settings.intakeSlip.saved'),
        });
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }
}
