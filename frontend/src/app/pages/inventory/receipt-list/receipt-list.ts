import { CurrencyPipe, DatePipe } from '@angular/common';
import { Component, computed, effect, inject, input, linkedSignal, OnInit } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { ActivatedRoute, Params, Router, RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { IconField } from 'primeng/iconfield';
import { InputIcon } from 'primeng/inputicon';
import { InputText } from 'primeng/inputtext';
import { TableLazyLoadEvent, TableModule } from 'primeng/table';
import { debounceTime, distinctUntilChanged } from 'rxjs';
import { AuthService } from '../../../core/auth/auth-service';
import { LocationService } from '../../../core/locations/location-service';
import { InventoryService, ReceiptsPage } from '../inventory-service';

const ROWS = 25;

/** Goods received, newest first. */
@Component({
  selector: 'app-receipt-list',
  imports: [
    CurrencyPipe,
    DatePipe,
    ReactiveFormsModule,
    RouterLink,
    TranslocoDirective,
    ButtonDirective,
    IconField,
    InputIcon,
    InputText,
    TableModule,
  ],
  templateUrl: './receipt-list.html',
})
export class ReceiptList implements OnInit {
  private readonly router = inject(Router);
  private readonly route = inject(ActivatedRoute);
  private readonly service = inject(InventoryService);
  private readonly locations = inject(LocationService).list();
  protected readonly auth = inject(AuthService);

  // query parameters, so Back and reload come back to the same view
  readonly search = input<string>();
  readonly page = input<number, string | undefined>(1, {
    transform: (value) => Math.max(1, Math.floor(Number(value)) || 1),
  });

  protected readonly rows = ROWS;
  protected readonly searchControl = new FormControl('', { nonNullable: true });

  protected readonly receipts = this.service.receipts(() => ({
    search: this.search(),
    page: this.page(),
    per_page: ROWS,
  }));

  /** The last page stays while the next one loads, so the table doesn't flash empty. */
  protected readonly result = linkedSignal<ReceiptsPage | undefined, ReceiptsPage | undefined>({
    source: () => (this.receipts.hasValue() ? this.receipts.value() : undefined),
    computation: (value, previous) => value ?? previous?.value,
  });

  protected readonly perLocation = computed(
    () => (this.locations.hasValue() ? this.locations.value().data.length : 0) > 1,
  );

  constructor() {
    effect(() =>
      this.service.receiptListParams.set({
        search: this.search(),
        page: this.page() > 1 ? this.page() : undefined,
      }),
    );

    this.searchControl.valueChanges
      .pipe(debounceTime(300), distinctUntilChanged(), takeUntilDestroyed())
      .subscribe((search) => this.navigate({ search: search.trim() || null, page: null }));
  }

  ngOnInit(): void {
    this.searchControl.setValue(this.search() ?? '', { emitEvent: false });
  }

  protected load(event: TableLazyLoadEvent): void {
    const page = Math.floor((event.first ?? 0) / ROWS) + 1;

    this.navigate({ page: page > 1 ? page : null });
  }

  protected open(id: number): void {
    void this.router.navigate([id], { relativeTo: this.route });
  }

  private navigate(queryParams: Params): void {
    void this.router.navigate([], {
      relativeTo: this.route,
      queryParams,
      queryParamsHandling: 'merge',
      replaceUrl: true,
    });
  }
}
