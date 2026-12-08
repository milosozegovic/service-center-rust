import { HttpErrorResponse } from '@angular/common/http';
import { Component, inject, input, signal } from '@angular/core';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { Router } from '@angular/router';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { Button } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { InputText } from 'primeng/inputtext';
import { Message } from 'primeng/message';
import { Password } from 'primeng/password';
import { AuthService } from '../../core/auth/auth-service';
import { APP_CONFIG } from '../../core/config/app-config';
import { FieldError } from '../../shared/field-error/field-error';

type LoginError = 'failed' | 'throttled' | 'unavailable';

@Component({
  selector: 'app-login',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    FieldError,
    Button,
    Checkbox,
    InputText,
    Message,
    Password,
  ],
  templateUrl: './login.html',
})
export class Login {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);
  protected readonly config = inject(APP_CONFIG);

  /** Set by authGuard: where to go after signing in. */
  readonly returnUrl = input<string>();

  protected readonly form = inject(NonNullableFormBuilder).group({
    login: ['', Validators.required],
    password: ['', Validators.required],
    // computers in a shop aren't shared (PHP log 011)
    remember: [true],
  });
  protected readonly submitting = signal(false);
  protected readonly error = signal<LoginError | null>(null);

  protected missing(field: 'login' | 'password'): boolean {
    const control = this.form.controls[field];

    return control.touched && control.hasError('required');
  }

  protected submit(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    this.submitting.set(true);
    this.error.set(null);

    this.auth.login(this.form.getRawValue()).subscribe({
      next: () => this.enter(),
      error: (error: unknown) => {
        this.submitting.set(false);
        this.error.set(loginError(error));
      },
    });
  }

  /** A user who chose another language than the login page's gets a fresh page in it. */
  private enter(): void {
    const url = this.safeReturnUrl();

    if (this.auth.user()?.language !== this.transloco.getActiveLang()) {
      window.location.assign(url);
      return;
    }

    void this.router.navigateByUrl(url);
  }

  private safeReturnUrl(): string {
    const url = this.returnUrl();

    return url?.startsWith('/') && !url.startsWith('//') ? url : '/';
  }
}

function loginError(error: unknown): LoginError {
  if (error instanceof HttpErrorResponse && error.status === 422) {
    return 'failed';
  }

  if (error instanceof HttpErrorResponse && error.status === 429) {
    return 'throttled';
  }

  return 'unavailable';
}
