import { Component, effect, inject, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { Skeleton } from 'primeng/skeleton';
import { startWith } from 'rxjs';
import { applyValidationErrors } from '../../../../core/http/validation-errors';
import { PriceFields } from '../../../../shared/price-fields/price-fields';
import { SettingsService } from '../../settings-service';

/** Whether new work orders get a diagnostic fee, and how much (PHP log 009, PHP log 019). */
@Component({
  selector: 'app-diagnostic-fee-card',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Checkbox, Skeleton, PriceFields],
  templateUrl: './diagnostic-fee-card.html',
})
export class DiagnosticFeeCard {
  private readonly settings = inject(SettingsService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  protected readonly fee = this.settings.diagnosticFee();
  protected readonly saving = signal(false);

  protected readonly form = new FormGroup({
    enabled: new FormControl(false, { nonNullable: true }),
    price_net: new FormControl<number | null>(null, [
      Validators.min(0),
      Validators.max(99999999.99),
    ]),
    price_gross: new FormControl<number | null>(null, [
      Validators.min(0),
      Validators.max(99999999.99),
    ]),
    price_includes_vat: new FormControl(true, { nonNullable: true }),
  });

  protected readonly enabled = toSignal(
    this.form.controls.enabled.valueChanges.pipe(startWith(this.form.controls.enabled.value)),
    { initialValue: false },
  );

  constructor() {
    effect(() => {
      const saved = this.fee.hasValue() ? this.fee.value()?.data : undefined;

      if (saved) {
        this.form.reset({
          enabled: saved.enabled,
          price_net: saved.price_net === null ? null : Number(saved.price_net),
          price_gross: saved.price_gross === null ? null : Number(saved.price_gross),
          price_includes_vat: saved.price_includes_vat,
        });
      }
    });
  }

  protected save(): void {
    const { enabled, price_net, price_gross, price_includes_vat } = this.form.getRawValue();
    const price = price_includes_vat ? price_gross : price_net;
    const priceControl = price_includes_vat
      ? this.form.controls.price_gross
      : this.form.controls.price_net;

    if (enabled && price === null) {
      priceControl.setErrors({ required: true });
      priceControl.markAsTouched();
    }

    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    this.saving.set(true);

    this.settings.saveDiagnosticFee({ enabled, price, price_includes_vat }).subscribe({
      next: (saved) => {
        this.saving.set(false);
        this.fee.set({ data: saved });
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('settings.diagnosticFee.saved'),
        });
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error, { price: priceControl });
      },
    });
  }
}
