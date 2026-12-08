import { CurrencyPipe, DatePipe, DecimalPipe } from '@angular/common';
import { Component, computed, inject, input, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { ItemResource } from '../../../../core/api/api';
import { AuthService } from '../../../../core/auth/auth-service';
import { LocationService } from '../../../../core/locations/location-service';
import { LabelPipe } from '../../../../shared/label-pipe';
import { AdjustmentDialog } from './adjustment-dialog/adjustment-dialog';

/** The item's stock per location, its last purchase price, and the way to receive or correct stock. */
@Component({
  selector: 'app-stock-card',
  imports: [
    CurrencyPipe,
    DatePipe,
    DecimalPipe,
    RouterLink,
    TranslocoDirective,
    ButtonDirective,
    LabelPipe,
    AdjustmentDialog,
  ],
  templateUrl: './stock-card.html',
})
export class StockCard {
  protected readonly auth = inject(AuthService);
  private readonly locations = inject(LocationService).list();

  readonly item = input.required<ItemResource>();
  readonly adjusted = output();

  protected readonly adjusting = signal(false);

  /** Locations are named once there's more than one (PHP log 017). */
  protected readonly perLocation = computed(
    () => (this.locations.hasValue() ? this.locations.value().data.length : 0) > 1,
  );
  protected readonly levels = computed(() => this.item().stock_levels ?? []);
  protected readonly total = computed(() => this.sum('quantity'));
  protected readonly reserved = computed(() => this.sum('reserved'));
  protected readonly available = computed(() => this.sum('available'));
  /** Work orders that reserve the item, with the location once there's more than one. */
  protected readonly reservedBy = computed(() => {
    const names = new Map(this.levels().map((level) => [level.location_id, level.location]));

    return (this.item().reserved_by ?? []).map((reservation) => ({
      ...reservation,
      location: this.perLocation() ? names.get(reservation.location_id) : undefined,
    }));
  });

  private sum(field: 'quantity' | 'reserved' | 'available'): number {
    return this.levels().reduce((sum, level) => sum + Number(level[field]), 0);
  }
}
