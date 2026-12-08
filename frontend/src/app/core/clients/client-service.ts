import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Injectable, signal } from '@angular/core';
import { Params } from '@angular/router';
import { map, Observable } from 'rxjs';
import { ApiBody, ApiQuery, ApiResponse, ClientResource, queryParams } from '../api/api';

export type ClientsPage = ApiResponse<'clients.index'>;
export type ClientsQuery = ApiQuery<'clients.index'>;
export type ClientInput = ApiBody<'clients.store'>;

/** `list` and `get` return resources, so they're called from a component's field initializers. */
@Injectable({ providedIn: 'root' })
export class ClientService {
  private readonly http = inject(HttpClient);

  /** The list's search, page and sort, so leaving a client goes back to the same view. */
  readonly listParams = signal<Params>({});

  list(query: () => ClientsQuery) {
    return httpResource<ClientsPage>(() => ({ url: '/api/clients', params: queryParams(query()) }));
  }

  get(id: () => number | undefined) {
    return httpResource<ApiResponse<'clients.show'>>(() => {
      const clientId = id();

      return clientId === undefined ? undefined : `/api/clients/${clientId}`;
    });
  }

  create(client: ClientInput): Observable<ClientResource> {
    return this.http
      .post<ApiResponse<'clients.store'>>('/api/clients', client)
      .pipe(map(({ data }) => data));
  }

  update(id: number, client: ClientInput): Observable<ClientResource> {
    return this.http
      .put<ApiResponse<'clients.update'>>(`/api/clients/${id}`, client)
      .pipe(map(({ data }) => data));
  }

  archive(id: number): Observable<void> {
    return this.http.delete<void>(`/api/clients/${id}`);
  }
}
