import { DatePipe } from '@angular/common';
import { Component, effect, inject, input, linkedSignal, OnInit } from '@angular/core';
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
import { LabelPipe } from '../../../shared/label-pipe';
import { AssetService, AssetsPage, AssetsQuery } from '../../../core/assets/asset-service';

type Sort = NonNullable<AssetsQuery['sort']>;

const SORTS: readonly Sort[] = ['created_at', '-created_at', 'client', '-client', 'type', '-type'];
const DEFAULT_SORT: Sort = '-created_at';
const ROWS = 25;

@Component({
  selector: 'app-asset-list',
  imports: [
    DatePipe,
    ReactiveFormsModule,
    RouterLink,
    TranslocoDirective,
    ButtonDirective,
    IconField,
    InputIcon,
    InputText,
    TableModule,
    LabelPipe,
  ],
  templateUrl: './asset-list.html',
})
export class AssetList implements OnInit {
  private readonly router = inject(Router);
  private readonly route = inject(ActivatedRoute);
  private readonly service = inject(AssetService);
  protected readonly auth = inject(AuthService);

  // query parameters, so Back and reload come back to the same view
  readonly search = input<string>();
  readonly page = input<number, string | undefined>(1, {
    transform: (value) => Math.max(1, Math.floor(Number(value)) || 1),
  });
  readonly sort = input<Sort, string | undefined>(DEFAULT_SORT, {
    transform: (value) => SORTS.find((sort) => sort === value) ?? DEFAULT_SORT,
  });

  protected readonly rows = ROWS;
  protected readonly searchControl = new FormControl('', { nonNullable: true });

  protected readonly assets = this.service.list(() => ({
    search: this.search(),
    page: this.page(),
    sort: this.sort(),
    per_page: ROWS,
  }));

  /** The last page stays while the next one loads, so the table doesn't flash empty. */
  protected readonly result = linkedSignal<AssetsPage | undefined, AssetsPage | undefined>({
    source: () => (this.assets.hasValue() ? this.assets.value() : undefined),
    computation: (value, previous) => value ?? previous?.value,
  });

  constructor() {
    effect(() =>
      this.service.listParams.set({
        search: this.search(),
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
