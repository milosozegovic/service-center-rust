import { CurrencyPipe, DatePipe, DecimalPipe } from '@angular/common';
import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { TableLazyLoadEvent, TableModule } from 'primeng/table';
import { LocationService } from '../../../../core/locations/location-service';
import { LabelPipe } from '../../../../shared/label-pipe';
import { InventoryService, MovementsPage } from '../../inventory-service';

const ROWS = 10;

/** The item's stock card: every movement, newest first, with the stock after it. */
@Component({
  selector: 'app-item-movements',
  imports: [
    CurrencyPipe,
    DatePipe,
    DecimalPipe,
    RouterLink,
    TranslocoDirective,
    TableModule,
    LabelPipe,
  ],
  templateUrl: './item-movements.html',
})
export class ItemMovements {
  private readonly inventory = inject(InventoryService);
  private readonly locations = inject(LocationService).list();

  readonly itemId = input.required<number>();
  readonly unit = input.required<string>();
  /** Changed after a correction, so the movements load again. */
  readonly version = input(0);

  protected readonly rows = ROWS;
  protected readonly page = signal(1);
  protected readonly movements = this.inventory.movements(this.itemId, this.page, this.version);

  /** The last page stays while the next one loads, so the table doesn't flash empty. */
  protected readonly result = linkedSignal<MovementsPage | undefined, MovementsPage | undefined>({
    source: () => (this.movements.hasValue() ? this.movements.value() : undefined),
    computation: (value, previous) => value ?? previous?.value,
  });

  protected readonly perLocation = computed(
    () => (this.locations.hasValue() ? this.locations.value().data.length : 0) > 1,
  );

  protected load(event: TableLazyLoadEvent): void {
    this.page.set(Math.floor((event.first ?? 0) / ROWS) + 1);
  }
}
