import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { map, Observable } from 'rxjs';
import { ApiBody, ApiResponse, LocationResource } from '../api/api';

export type LocationInput = ApiBody<'locations.store'>;

/** The business's locations, archived ones included (PHP log 017). `list` returns a resource. */
@Injectable({ providedIn: 'root' })
export class LocationService {
  private readonly http = inject(HttpClient);

  list() {
    return httpResource<ApiResponse<'locations.index'>>(() => '/api/locations');
  }

  create(location: LocationInput): Observable<LocationResource> {
    return this.http
      .post<ApiResponse<'locations.store'>>('/api/locations', location)
      .pipe(map(({ data }) => data));
  }

  update(id: number, location: ApiBody<'locations.update'>): Observable<LocationResource> {
    return this.http
      .put<ApiResponse<'locations.update'>>(`/api/locations/${id}`, location)
      .pipe(map(({ data }) => data));
  }

  order(ids: number[]): Observable<LocationResource[]> {
    return this.http
      .put<ApiResponse<'locations.order'>>('/api/locations/order', { ids })
      .pipe(map(({ data }) => data));
  }
}
