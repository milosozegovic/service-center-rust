import { Component, effect, inject, LOCALE_ID, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { InputNumber } from 'primeng/inputnumber';
import { InputText } from 'primeng/inputtext';
import { Skeleton } from 'primeng/skeleton';
import { startWith } from 'rxjs';
import { BusinessService } from '../../../core/business/business-service';
import { applyValidationErrors, digits } from '../../../core/http/validation-errors';
import { FieldError } from '../../../shared/field-error/field-error';
import { SettingsService } from '../settings-service';

/** The business's name, the details its documents will carry, and its VAT setting (PHP log 017). */
@Component({
  selector: 'app-business-settings',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    Checkbox,
    InputNumber,
    InputText,
    Skeleton,
    FieldError,
  ],
  templateUrl: './business-settings.html',
})
export class BusinessSettings {
  private readonly settings = inject(SettingsService);
  private readonly business = inject(BusinessService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  protected readonly locale = inject(LOCALE_ID);
  protected readonly profile = this.settings.business();
  protected readonly saving = signal(false);

  protected readonly form = inject(NonNullableFormBuilder).group({
    name: ['', [Validators.required, Validators.maxLength(100)]],
    legal_name: ['', Validators.maxLength(255)],
    address: ['', Validators.maxLength(255)],
    postal_code: ['', Validators.maxLength(20)],
    city: ['', Validators.maxLength(100)],
    phone: ['', Validators.maxLength(50)],
    email: ['', [Validators.email, Validators.maxLength(255)]],
    // JIB and PDV number, as on the client form (PHP log 014)
    tax_number: ['', digits(13)],
    vat_number: ['', digits(12)],
    vat_payer: [false],
    vat_rate: [17 as number | null, [Validators.required, Validators.min(0), Validators.max(100)]],
  });

  protected readonly vatPayer = toSignal(
    this.form.controls.vat_payer.valueChanges.pipe(startWith(this.form.controls.vat_payer.value)),
  );

  private readonly formState = toSignal(this.form.events);

  constructor() {
    effect(() => {
      const profile = this.profile.hasValue() ? this.profile.value()?.data : undefined;

      if (profile) {
        this.form.reset({
          name: profile.name,
          legal_name: profile.legal_name ?? '',
          address: profile.address ?? '',
          postal_code: profile.postal_code ?? '',
          city: profile.city ?? '',
          phone: profile.phone ?? '',
          email: profile.email ?? '',
          tax_number: profile.tax_number ?? '',
          vat_number: profile.vat_number ?? '',
          vat_payer: profile.vat_payer,
          vat_rate: profile.vat_rate,
        });
      }
    });
  }

  protected invalid(field: string): boolean {
    this.formState();
    const control = this.form.get(field);

    return !!control && control.touched && control.invalid;
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const value = this.form.getRawValue();

    this.saving.set(true);

    this.settings.saveBusiness({ ...value, vat_rate: value.vat_rate ?? 0 }).subscribe({
      next: (profile) => {
        this.saving.set(false);
        this.form.markAsPristine();
        this.business.update(profile);
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('settings.business.saved'),
        });
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }
}
