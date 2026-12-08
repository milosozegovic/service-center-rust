import { getCurrencySymbol } from '@angular/common';
import {
  Component,
  computed,
  DEFAULT_CURRENCY_CODE,
  inject,
  input,
  LOCALE_ID,
} from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { TranslocoDirective } from '@jsverse/transloco';
import { InputNumber } from 'primeng/inputnumber';
import { BusinessService } from '../../core/business/business-service';
import { FieldError } from '../field-error/field-error';

export interface PriceControls {
  price_net: FormControl<number | null>;
  price_gross: FormControl<number | null>;
  /** Which of the two was typed: that one is saved, and the server derives the other (PHP log 006). */
  price_includes_vat: FormControl<boolean>;
}

/**
 * A price's two linked fields, without and with VAT: typing in one fills in the other. At 0% (outside the VAT system)
 * it's one field, the price the client pays.
 */
@Component({
  selector: 'app-price-fields',
  imports: [ReactiveFormsModule, TranslocoDirective, InputNumber, FieldError],
  templateUrl: './price-fields.html',
})
export class PriceFields {
  protected readonly vat = inject(BusinessService).vat;
  protected readonly locale = inject(LOCALE_ID);
  protected readonly currency = getCurrencySymbol(
    inject(DEFAULT_CURRENCY_CODE),
    'wide',
    this.locale,
  );

  readonly controls = input.required<PriceControls>();
  readonly idPrefix = input('');
  /** The label above the fields. */
  readonly label = input.required<string>();
  /** A rate of its own, e.g. a work order line's, instead of the business's current one. */
  readonly vatRate = input<number>();

  protected readonly rate = computed(() => this.vatRate() ?? this.vat().rate);

  protected typedNet(net: number | null): void {
    const { price_gross, price_includes_vat } = this.controls();

    price_includes_vat.setValue(false);
    price_gross.setValue(net === null ? null : withVat(net, this.rate()));
  }

  protected typedGross(gross: number | null): void {
    const { price_net, price_includes_vat } = this.controls();

    price_includes_vat.setValue(true);
    price_net.setValue(gross === null ? null : withoutVat(gross, this.rate()));
  }

  protected invalid(control: FormControl): boolean {
    return control.touched && control.invalid;
  }
}

/**
 * The amount with VAT, rounded half up to the fening as the server rounds it (App\Support\Money). Whole fenings in
 * BigInt, so no float rounding gets in the way; this is only the preview, the server's result is what's saved.
 */
export function withVat(net: number, rate: number): number {
  const cents = toCents(net) * (10000n + toCents(rate));

  return Number((cents + 5000n) / 10000n) / 100;
}

export function withoutVat(gross: number, rate: number): number {
  const divisor = 10000n + toCents(rate);

  return Number((2n * toCents(gross) * 10000n + divisor) / (2n * divisor)) / 100;
}

function toCents(value: number): bigint {
  return BigInt(Math.round(value * 100));
}
