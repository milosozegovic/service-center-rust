import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Injectable, signal } from '@angular/core';
import { Params } from '@angular/router';
import { map, Observable } from 'rxjs';
import { ApiBody, ApiQuery, ApiResponse, AssetResource, queryParams } from '../api/api';

export type AssetsPage = ApiResponse<'assets.index'>;
export type AssetsQuery = ApiQuery<'assets.index'>;
export type AssetInput = ApiBody<'assets.store'>;

/** `list`, `get`, `types` and `fields` return resources, so they're called from a component's field initializers. */
@Injectable({ providedIn: 'root' })
export class AssetService {
  private readonly http = inject(HttpClient);

  /** The list's search, page and sort, so leaving an asset can go back to the same view. */
  readonly listParams = signal<Params>({});

  list(query: () => AssetsQuery) {
    return httpResource<AssetsPage>(() => ({ url: '/api/assets', params: queryParams(query()) }));
  }

  get(id: () => number | undefined) {
    return httpResource<ApiResponse<'assets.show'>>(() => {
      const assetId = id();

      return assetId === undefined ? undefined : `/api/assets/${assetId}`;
    });
  }

  types() {
    return httpResource<ApiResponse<'asset-types.index'>>(() => '/api/asset-types');
  }

  fields() {
    return httpResource<ApiResponse<'asset-fields.index'>>(() => '/api/asset-fields');
  }

  create(asset: AssetInput): Observable<AssetResource> {
    return this.http
      .post<ApiResponse<'assets.store'>>('/api/assets', asset)
      .pipe(map(({ data }) => data));
  }

  update(id: number, asset: AssetInput): Observable<AssetResource> {
    return this.http
      .put<ApiResponse<'assets.update'>>(`/api/assets/${id}`, asset)
      .pipe(map(({ data }) => data));
  }

  archive(id: number): Observable<void> {
    return this.http.delete<void>(`/api/assets/${id}`);
  }
}
