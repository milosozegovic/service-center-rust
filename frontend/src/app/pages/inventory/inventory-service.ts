import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Injectable, signal } from '@angular/core';
import { Params } from '@angular/router';
import { map, Observable } from 'rxjs';
import {
  ApiBody,
  ApiQuery,
  ApiResponse,
  ItemResource,
  queryParams,
  ReceiptResource,
  StockMovementResource,
  SupplierResource,
} from '../../core/api/api';

export type ItemsPage = ApiResponse<'items.index'>;
export type ItemsQuery = ApiQuery<'items.index'>;
export type ItemInput = ApiBody<'items.store'>;
export type MovementsPage = ApiResponse<'items.movements'>;
export type AdjustmentInput = ApiBody<'items.adjustments'>;
export type ReceiptsPage = ApiResponse<'receipts.index'>;
export type ReceiptsQuery = ApiQuery<'receipts.index'>;
export type ReceiptInput = ApiBody<'receipts.store'>;
export type SupplierInput = ApiBody<'suppliers.store'>;

/**
 * The inventory API (PHP log 018). Methods named after what they list or get return resources, so they're called from
 * a component's field initializers; the others save, or search once, and return what the API sent back.
 */
@Injectable({ providedIn: 'root' })
export class InventoryService {
  private readonly http = inject(HttpClient);

  /** The lists' search, filters, page and sort, so leaving an item or receipt can go back to the same view. */
  readonly itemListParams = signal<Params>({});
  readonly receiptListParams = signal<Params>({});

  items(query: () => ItemsQuery) {
    return httpResource<ItemsPage>(() => ({ url: '/api/items', params: queryParams(query()) }));
  }

  item(id: () => number | undefined) {
    return httpResource<ApiResponse<'items.show'>>(() => {
      const itemId = id();

      return itemId === undefined ? undefined : `/api/items/${itemId}`;
    });
  }

  /** `version` is read with the request, so changing it loads the movements again. */
  movements(id: () => number, page: () => number, version: () => number) {
    return httpResource<MovementsPage>(() => {
      version();

      return { url: `/api/items/${id()}/movements`, params: { page: page(), per_page: 10 } };
    });
  }

  units() {
    return httpResource<ApiResponse<'units.index'>>(() => '/api/units');
  }

  categories() {
    return httpResource<ApiResponse<'item-categories.index'>>(() => '/api/item-categories');
  }

  suppliers() {
    return httpResource<ApiResponse<'suppliers.index'>>(() => '/api/suppliers');
  }

  receipts(query: () => ReceiptsQuery) {
    return httpResource<ReceiptsPage>(() => ({
      url: '/api/receipts',
      params: queryParams(query()),
    }));
  }

  receipt(id: () => number) {
    return httpResource<ApiResponse<'receipts.show'>>(() => `/api/receipts/${id()}`);
  }

  /** For pickers: the first items that match, e.g. while typing a name, part number or barcode. */
  searchItems(search: string): Observable<ItemResource[]> {
    return this.http
      .get<ItemsPage>('/api/items', { params: { search, per_page: 10 } })
      .pipe(map(({ data }) => data));
  }

  /** Items with the same part number, ignoring case, spaces, dots and dashes. */
  withPartNumber(partNumber: string): Observable<ItemResource[]> {
    return this.http
      .get<ItemsPage>('/api/items', { params: { part_number: partNumber, per_page: 10 } })
      .pipe(map(({ data }) => data));
  }

  saveItem(id: number | undefined, item: ItemInput): Observable<ItemResource> {
    const request =
      id === undefined
        ? this.http.post<ApiResponse<'items.store'>>('/api/items', item)
        : this.http.put<ApiResponse<'items.update'>>(`/api/items/${id}`, item);

    return request.pipe(map(({ data }) => data));
  }

  archiveItem(id: number): Observable<void> {
    return this.http.delete<void>(`/api/items/${id}`);
  }

  adjust(id: number, adjustment: AdjustmentInput): Observable<StockMovementResource> {
    return this.http
      .post<ApiResponse<'items.adjustments'>>(`/api/items/${id}/adjustments`, adjustment)
      .pipe(map(({ data }) => data));
  }

  createReceipt(receipt: ReceiptInput): Observable<ReceiptResource> {
    return this.http
      .post<ApiResponse<'receipts.store'>>('/api/receipts', receipt)
      .pipe(map(({ data }) => data));
  }

  saveSupplier(
    id: number | undefined,
    supplier: SupplierInput | ApiBody<'suppliers.update'>,
  ): Observable<SupplierResource> {
    const request =
      id === undefined
        ? this.http.post<ApiResponse<'suppliers.store'>>('/api/suppliers', supplier)
        : this.http.put<ApiResponse<'suppliers.update'>>(`/api/suppliers/${id}`, supplier);

    return request.pipe(map(({ data }) => data));
  }
}
