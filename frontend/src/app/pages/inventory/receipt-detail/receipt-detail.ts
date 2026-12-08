import { CurrencyPipe, DatePipe, DecimalPipe, Location } from '@angular/common';
import { Component, computed, effect, inject, input } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Skeleton } from 'primeng/skeleton';
import { TableModule } from 'primeng/table';
import { BusinessService } from '../../../core/business/business-service';
import { LocationService } from '../../../core/locations/location-service';
import { LabelPipe } from '../../../shared/label-pipe';
import { InventoryService } from '../inventory-service';

/** A saved receipt, read-only: a mistake is put right with a correction on the item (PHP log 018). */
@Component({
  selector: 'app-receipt-detail',
  imports: [
    CurrencyPipe,
    DatePipe,
    DecimalPipe,
    RouterLink,
    TranslocoDirective,
    ButtonDirective,
    Skeleton,
    TableModule,
    LabelPipe,
  ],
  templateUrl: './receipt-detail.html',
})
export class ReceiptDetail {
  private readonly inventory = inject(InventoryService);
  private readonly router = inject(Router);
  private readonly location = inject(Location);
  private readonly locations = inject(LocationService).list();
  protected readonly vat = inject(BusinessService).vat;

  private readonly hasPrevious = !!this.router.currentNavigation()?.previousNavigation;

  readonly id = input.required<number, string>({ transform: Number });

  protected readonly receipt = this.inventory.receipt(this.id);
  protected readonly loaded = computed(() =>
    this.receipt.hasValue() ? this.receipt.value().data : undefined,
  );
  protected readonly perLocation = computed(
    () => (this.locations.hasValue() ? this.locations.value().data.length : 0) > 1,
  );

  constructor() {
    // the error interceptor has already said what went wrong
    effect(() => {
      if (this.receipt.error()) {
        void this.router.navigate(['/inventory/receipts']);
      }
    });
  }

  protected leave(): void {
    if (this.hasPrevious) {
      this.location.back();
    } else {
      void this.router.navigate(['/inventory/receipts'], {
        queryParams: this.inventory.receiptListParams(),
      });
    }
  }
}
