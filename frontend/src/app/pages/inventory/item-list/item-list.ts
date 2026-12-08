import { CurrencyPipe, DecimalPipe } from '@angular/common';
import { Component, computed, effect, inject, input, linkedSignal, OnInit } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormsModule, ReactiveFormsModule } from '@angular/forms';
import { ActivatedRoute, Params, Router, RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { IconField } from 'primeng/iconfield';
import { InputIcon } from 'primeng/inputicon';
import { InputText } from 'primeng/inputtext';
import { Select } from 'primeng/select';
import { TableLazyLoadEvent, TableModule } from 'primeng/table';
import { debounceTime, distinctUntilChanged } from 'rxjs';
import { AuthService } from '../../../core/auth/auth-service';
import { BusinessService } from '../../../core/business/business-service';
import { LocationService } from '../../../core/locations/location-service';
import { injectLabel, LabelPipe } from '../../../shared/label-pipe';
import { InventoryService, ItemsPage, ItemsQuery } from '../inventory-service';

type Sort = NonNullable<ItemsQuery['sort']>;

const SORTS: readonly Sort[] = [
  'name',
  '-name',
  'manufacturer',
  '-manufacturer',
  'part_number',
  '-part_number',
  'stock',
  '-stock',
  'created_at',
  '-created_at',
];
const DEFAULT_SORT: Sort = 'name';
const ROWS = 25;

@Component({
  selector: 'app-item-list',
  imports: [
    CurrencyPipe,
    DecimalPipe,
    FormsModule,
    ReactiveFormsModule,
    RouterLink,
    TranslocoDirective,
    ButtonDirective,
    Checkbox,
    IconField,
    InputIcon,
    InputText,
    Select,
    TableModule,
    LabelPipe,
  ],
  templateUrl: './item-list.html',
})
export class ItemList implements OnInit {
  private readonly router = inject(Router);
  private readonly route = inject(ActivatedRoute);
  private readonly service = inject(InventoryService);
  private readonly label = injectLabel();
  protected readonly auth = inject(AuthService);
  protected readonly vat = inject(BusinessService).vat;

  // query parameters, so Back and reload come back to the same view
  readonly search = input<string>();
  readonly category = input<number | undefined, string | undefined>(undefined, { transform: toId });
  readonly location = input<number | undefined, string | undefined>(undefined, { transform: toId });
  /** "1": only items in stock. */
  readonly stock = input<boolean, string | undefined>(false, {
    transform: (value) => value === '1',
  });
  readonly page = input<number, string | undefined>(1, {
    transform: (value) => Math.max(1, Math.floor(Number(value)) || 1),
  });
  readonly sort = input<Sort, string | undefined>(DEFAULT_SORT, {
    transform: (value) => SORTS.find((sort) => sort === value) ?? DEFAULT_SORT,
  });

  protected readonly rows = ROWS;
  protected readonly searchControl = new FormControl('', { nonNullable: true });

  private readonly categories = this.service.categories();
  private readonly locations = inject(LocationService).list();

  protected readonly categoryOptions = computed(() =>
    (this.categories.hasValue() ? this.categories.value().data : []).map((category) => ({
      label: this.label(category.name),
      value: category.id,
    })),
  );
  /** Stock per location is a choice once there's more than one location (PHP log 017). */
  protected readonly locationOptions = computed(() =>
    (this.locations.hasValue() ? this.locations.value().data : []).map((location) => ({
      label: location.name,
      value: location.id,
    })),
  );

  protected readonly items = this.service.items(() => ({
    search: this.search(),
    category_id: this.category(),
    location_id: this.location(),
    in_stock: this.stock() || undefined,
    page: this.page(),
    sort: this.sort(),
    per_page: ROWS,
  }));

  /** The last page stays while the next one loads, so the table doesn't flash empty. */
  protected readonly result = linkedSignal<ItemsPage | undefined, ItemsPage | undefined>({
    source: () => (this.items.hasValue() ? this.items.value() : undefined),
    computation: (value, previous) => value ?? previous?.value,
  });

  protected readonly filtered = computed(
    () => !!this.search() || this.category() !== undefined || this.stock(),
  );

  constructor() {
    effect(() =>
      this.service.itemListParams.set({
        search: this.search(),
        category: this.category(),
        location: this.location(),
        stock: this.stock() ? '1' : undefined,
        page: this.page() > 1 ? this.page() : undefined,
        sort: this.sort() === DEFAULT_SORT ? undefined : this.sort(),
      }),
    );

    this.searchControl.valueChanges
      .pipe(debounceTime(300), distinctUntilChanged(), takeUntilDestroyed())
      .subscribe((search) => this.navigate({ search: search.trim() || null, page: null }));
  }

  ngOnInit(): void {
    this.searchControl.setValue(this.search() ?? '', { emitEvent: false });
  }

  protected filter(name: 'category' | 'location', id: number | null): void {
    this.navigate({ [name]: id, page: null });
  }

  protected onlyInStock(checked: boolean): void {
    this.navigate({ stock: checked ? '1' : null, page: null });
  }

  protected load(event: TableLazyLoadEvent): void {
    const page = Math.floor((event.first ?? 0) / ROWS) + 1;
    const field = typeof event.sortField === 'string' ? event.sortField : DEFAULT_SORT;
    const sort = SORTS.find((sort) => sort === (event.sortOrder === -1 ? `-${field}` : field));

    this.navigate({ page: page > 1 ? page : null, sort: sort === DEFAULT_SORT ? null : sort });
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

function toId(value: string | undefined): number | undefined {
  return value ? Number(value) : undefined;
}
