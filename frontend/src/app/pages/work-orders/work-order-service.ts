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
  WorkOrderResource,
} from '../../core/api/api';

export type WorkOrdersPage = ApiResponse<'work-orders.index'>;
export type WorkOrdersQuery = ApiQuery<'work-orders.index'>;
export type WorkOrderInput = ApiBody<'work-orders.store'>;
export type LineInput = ApiBody<'work-orders.lines.store'>;
export type WorkOrderLine = NonNullable<WorkOrderResource['lines']>[number];

/** `list`, `get`, `statuses` and `assignees` return resources, so they're called from field initializers. */
@Injectable({ providedIn: 'root' })
export class WorkOrderService {
  private readonly http = inject(HttpClient);

  /** The list's search, filter, page and sort, so leaving a work order can go back to the same view. */
  readonly listParams = signal<Params>({});

  list(query: () => WorkOrdersQuery) {
    return httpResource<WorkOrdersPage>(() => ({
      url: '/api/work-orders',
      params: queryParams(query()),
    }));
  }

  get(id: () => number | undefined) {
    return httpResource<ApiResponse<'work-orders.show'>>(() => {
      const orderId = id();

      return orderId === undefined ? undefined : `/api/work-orders/${orderId}`;
    });
  }

  statuses() {
    return httpResource<ApiResponse<'work-order-statuses.index'>>(() => '/api/work-order-statuses');
  }

  assignees() {
    return httpResource<ApiResponse<'work-orders.assignees'>>(() => '/api/work-orders/assignees');
  }

  create(order: WorkOrderInput): Observable<WorkOrderResource> {
    return this.http
      .post<ApiResponse<'work-orders.store'>>('/api/work-orders', order)
      .pipe(map(({ data }) => data));
  }

  update(id: number, order: WorkOrderInput): Observable<WorkOrderResource> {
    return this.http
      .put<ApiResponse<'work-orders.update'>>(`/api/work-orders/${id}`, order)
      .pipe(map(({ data }) => data));
  }

  /** Items for a part line, with the stock and what's reserved at the work order's location. */
  searchItems(search: string, locationId: number): Observable<ItemResource[]> {
    return this.http
      .get<ApiResponse<'items.index'>>('/api/items', {
        params: { search, location_id: locationId, per_page: 10 },
      })
      .pipe(map(({ data }) => data));
  }

  /** Lines and the fee answer with the whole work order, whose totals change with them (PHP log 019). */
  saveLine(
    orderId: number,
    lineId: number | undefined,
    line: LineInput,
  ): Observable<WorkOrderResource> {
    const request =
      lineId === undefined
        ? this.http.post<ApiResponse<'work-orders.lines.store'>>(
            `/api/work-orders/${orderId}/lines`,
            line,
          )
        : this.http.put<ApiResponse<'work-orders.lines.update'>>(
            `/api/work-orders/${orderId}/lines/${lineId}`,
            line,
          );

    return request.pipe(map(({ data }) => data));
  }

  removeLine(orderId: number, lineId: number): Observable<WorkOrderResource> {
    return this.http
      .delete<ApiResponse<'work-orders.lines.destroy'>>(
        `/api/work-orders/${orderId}/lines/${lineId}`,
      )
      .pipe(map(({ data }) => data));
  }

  /** true or false, or null for automatic. */
  setDiagnosticFee(orderId: number, applies: boolean | null): Observable<WorkOrderResource> {
    return this.http
      .put<ApiResponse<'work-orders.diagnostic-fee'>>(
        `/api/work-orders/${orderId}/diagnostic-fee`,
        {
          applies,
        },
      )
      .pipe(map(({ data }) => data));
  }

  changeStatus(id: number, statusId: number): Observable<WorkOrderResource> {
    return this.http
      .post<ApiResponse<'work-orders.status'>>(`/api/work-orders/${id}/status`, {
        status_id: statusId,
      })
      .pipe(map(({ data }) => data));
  }
}
