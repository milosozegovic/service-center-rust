import { DatePipe } from '@angular/common';
import { Component, computed, effect, inject, input, linkedSignal, OnInit } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormsModule, ReactiveFormsModule } from '@angular/forms';
import { ActivatedRoute, Params, Router, RouterLink } from '@angular/router';
import { translateSignal, TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { IconField } from 'primeng/iconfield';
import { InputIcon } from 'primeng/inputicon';
import { InputText } from 'primeng/inputtext';
import { Select } from 'primeng/select';
import { TableLazyLoadEvent, TableModule } from 'primeng/table';
import { debounceTime, distinctUntilChanged } from 'rxjs';
import { AuthService } from '../../../core/auth/auth-service';
import { LocationService } from '../../../core/locations/location-service';
import { injectLabel, LabelPipe } from '../../../shared/label-pipe';
import { StatusTag } from '../../../shared/status-tag/status-tag';
import { WorkOrderService, WorkOrdersPage, WorkOrdersQuery } from '../work-order-service';

type Sort = NonNullable<WorkOrdersQuery['sort']>;

const SORTS: readonly Sort[] = ['created_at', '-created_at', 'number', '-number'];
const DEFAULT_SORT: Sort = '-created_at';
const DEFAULT_FILTER = 'open';
const ROWS = 25;

@Component({
  selector: 'app-work-order-list',
  imports: [
    DatePipe,
    FormsModule,
    ReactiveFormsModule,
    RouterLink,
    TranslocoDirective,
    ButtonDirective,
    IconField,
    InputIcon,
    InputText,
    Select,
    TableModule,
    LabelPipe,
    StatusTag,
  ],
  templateUrl: './work-order-list.html',
})
export class WorkOrderList implements OnInit {
  private readonly router = inject(Router);
  private readonly route = inject(ActivatedRoute);
  private readonly service = inject(WorkOrderService);
  private readonly label = injectLabel();
  protected readonly auth = inject(AuthService);

  // query parameters, so Back and reload come back to the same view
  readonly search = input<string>();
  /** "open" (the default), "all", or a status id. */
  readonly filter = input<string, string | undefined>(DEFAULT_FILTER, {
    transform: (value) => value || DEFAULT_FILTER,
  });
  readonly page = input<number, string | undefined>(1, {
    transform: (value) => Math.max(1, Math.floor(Number(value)) || 1),
  });
  readonly sort = input<Sort, string | undefined>(DEFAULT_SORT, {
    transform: (value) => SORTS.find((sort) => sort === value) ?? DEFAULT_SORT,
  });

  protected readonly rows = ROWS;
  protected readonly searchControl = new FormControl('', { nonNullable: true });

  protected readonly statuses = this.service.statuses();
  private readonly locations = inject(LocationService).list();

  /** Location names by id; the column shows once there's more than one location (PHP log 017). */
  protected readonly locationNames = computed(
    () =>
      new Map(
        (this.locations.hasValue() ? this.locations.value().data : []).map((location) => [
          location.id,
          location.name,
        ]),
      ),
  );
  protected readonly showLocation = computed(() => this.locationNames().size > 1);
  private readonly openLabel = translateSignal('workOrders.filters.open');
  private readonly allLabel = translateSignal('workOrders.filters.all');
  protected readonly filterOptions = computed(() => [
    { label: this.openLabel(), value: 'open' },
    { label: this.allLabel(), value: 'all' },
    ...(this.statuses.hasValue() ? this.statuses.value().data : []).map((status) => ({
      label: this.label(status.name),
      value: String(status.id),
    })),
  ]);

  protected readonly orders = this.service.list(() => {
    const filter = this.filter();

    return {
      search: this.search(),
      open: filter === 'open' ? true : undefined,
      status_id: filter !== 'open' && filter !== 'all' ? Number(filter) : undefined,
      page: this.page(),
      sort: this.sort(),
      per_page: ROWS,
    };
  });

  /** The last page stays while the next one loads, so the table doesn't flash empty. */
  protected readonly result = linkedSignal<WorkOrdersPage | undefined, WorkOrdersPage | undefined>({
    source: () => (this.orders.hasValue() ? this.orders.value() : undefined),
    computation: (value, previous) => value ?? previous?.value,
  });

  constructor() {
    effect(() =>
      this.service.listParams.set({
        search: this.search(),
        filter: this.filter() === DEFAULT_FILTER ? undefined : this.filter(),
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

  protected filtered(filter: string): void {
    this.navigate({ filter: filter === DEFAULT_FILTER ? null : filter, page: null });
  }

  protected load(event: TableLazyLoadEvent): void {
    const page = Math.floor((event.first ?? 0) / ROWS) + 1;
    const field = typeof event.sortField === 'string' ? event.sortField : 'created_at';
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
