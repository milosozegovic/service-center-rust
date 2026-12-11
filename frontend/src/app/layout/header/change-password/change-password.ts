import { HttpClient } from '@angular/common/http';
import { Component, effect, inject, model, signal, untracked } from '@angular/core';
import {
  AbstractControl,
  NonNullableFormBuilder,
  ReactiveFormsModule,
  ValidationErrors,
  Validators,
} from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Dialog } from 'primeng/dialog';
import { Password } from 'primeng/password';
import { applyValidationErrors } from '../../../core/http/validation-errors';
import { FieldError } from '../../../shared/field-error/field-error';

/** Changing your own password (`src/http/handlers/core/user_passwords.rs`); your other sessions end (PHP log 017). */
@Component({
  selector: 'app-change-password',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Dialog, Password, FieldError],
  templateUrl: './change-password.html',
})
export class ChangePassword {
  private readonly http = inject(HttpClient);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly visible = model(false);

  protected readonly saving = signal(false);
  protected readonly form = inject(NonNullableFormBuilder).group(
    {
      current_password: ['', Validators.required],
      password: ['', [Validators.required, Validators.minLength(8)]],
      password_confirmation: ['', Validators.required],
    },
    { validators: matching },
  );

  constructor() {
    // emptied as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.visible()) {
        untracked(() => {
          this.form.reset();
          this.saving.set(false);
        });
      }
    });
  }

  protected invalid(field: string): boolean {
    const control = this.form.get(field);

    return !!control && control.touched && control.invalid;
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    this.saving.set(true);

    this.http.put('/api/user/password', this.form.getRawValue()).subscribe({
      next: () => {
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('layout.password.saved'),
        });
        this.visible.set(false);
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }
}

/** The confirmation's error sits on its own control, where FieldError shows it. */
function matching(group: AbstractControl): ValidationErrors | null {
  const confirmation = group.get('password_confirmation');
  const mismatch = !!confirmation?.value && confirmation.value !== group.get('password')?.value;

  if (mismatch) {
    confirmation?.setErrors({ ...confirmation.errors, mismatch: true });
  } else if (confirmation?.hasError('mismatch')) {
    const { mismatch: _, ...rest } = confirmation.errors ?? {};
    confirmation.setErrors(Object.keys(rest).length ? rest : null);
  }

  return null;
}
