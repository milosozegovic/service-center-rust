import { computed, inject, Injectable, signal } from '@angular/core';
import { APP_CONFIG } from '../config/app-config';

export interface Vat {
  payer: boolean;
  /** The rate prices carry: the business's in the VAT system, 0 outside it. */
  rate: number;
}

/**
 * The business's name for the header: the one set in the settings, or the app's name until then (PHP log 017). And its
 * VAT setting, for prices (PHP log 018).
 */
@Injectable({ providedIn: 'root' })
export class BusinessService {
  private readonly config = inject(APP_CONFIG);
  private readonly businessName = signal(this.config.business.name);
  private readonly vatSetting = signal(toVat(this.config.business));

  readonly name = computed(() => this.businessName() || this.config.app.name);
  readonly vat = this.vatSetting.asReadonly();

  /** After the settings saved the business's profile. */
  update(profile: { name: string; vat_payer: boolean; vat_rate: number }): void {
    this.businessName.set(profile.name);
    this.vatSetting.set(toVat(profile));
  }
}

function toVat({ vat_payer, vat_rate }: { vat_payer: boolean; vat_rate: number }): Vat {
  return { payer: vat_payer, rate: vat_payer ? vat_rate : 0 };
}
