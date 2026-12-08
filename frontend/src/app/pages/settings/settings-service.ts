import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { map, Observable } from 'rxjs';
import {
  ApiBody,
  ApiResponse,
  AssetTypeResource,
  BusinessProfileResource,
  CustomFieldResource,
  DiagnosticFeeResource,
  IntakeSlipSettingsResource,
  UserAccountResource,
  WorkOrderNumberingResource,
  WorkOrderStatusResource,
} from '../../core/api/api';

export type StatusInput = ApiBody<'work-order-statuses.store'>;
export type AssetTypeInput = ApiBody<'asset-types.store'>;
export type AssetFieldInput = ApiBody<'asset-fields.store'>;
export type UserInput = ApiBody<'users.store'>;

/**
 * The settings screens' API (PHP log 017). Methods named after a list return a resource, so they're called from a
 * component's field initializers; the others save and return what the API sent back.
 */
@Injectable({ providedIn: 'root' })
export class SettingsService {
  private readonly http = inject(HttpClient);

  business() {
    return httpResource<ApiResponse<'settings.business.show'>>(() => '/api/settings/business');
  }

  saveBusiness(profile: ApiBody<'settings.business.update'>): Observable<BusinessProfileResource> {
    return this.send('PUT', '/api/settings/business', profile);
  }

  numbering() {
    return httpResource<ApiResponse<'settings.work-order-numbering.show'>>(
      () => '/api/settings/work-order-numbering',
    );
  }

  saveNumbering(
    numbering: ApiBody<'settings.work-order-numbering.update'>,
  ): Observable<WorkOrderNumberingResource> {
    return this.send('PUT', '/api/settings/work-order-numbering', numbering);
  }

  diagnosticFee() {
    return httpResource<ApiResponse<'settings.diagnostic-fee.show'>>(
      () => '/api/settings/diagnostic-fee',
    );
  }

  saveDiagnosticFee(
    fee: ApiBody<'settings.diagnostic-fee.update'>,
  ): Observable<DiagnosticFeeResource> {
    return this.send('PUT', '/api/settings/diagnostic-fee', fee);
  }

  intakeSlip() {
    return httpResource<ApiResponse<'settings.intake-slip.show'>>(
      () => '/api/settings/intake-slip',
    );
  }

  saveIntakeSlip(
    settings: ApiBody<'settings.intake-slip.update'>,
  ): Observable<IntakeSlipSettingsResource> {
    return this.send('PUT', '/api/settings/intake-slip', settings);
  }

  statuses() {
    return httpResource<ApiResponse<'work-order-statuses.index'>>(() => '/api/work-order-statuses');
  }

  saveStatus(id: number | undefined, status: StatusInput): Observable<WorkOrderStatusResource> {
    return id === undefined
      ? this.send('POST', '/api/work-order-statuses', status)
      : this.send('PUT', `/api/work-order-statuses/${id}`, status);
  }

  orderStatuses(ids: number[]): Observable<WorkOrderStatusResource[]> {
    return this.send('PUT', '/api/work-order-statuses/order', { ids });
  }

  assetTypes() {
    return httpResource<ApiResponse<'asset-types.index'>>(() => '/api/asset-types');
  }

  saveAssetType(id: number | undefined, type: AssetTypeInput): Observable<AssetTypeResource> {
    return id === undefined
      ? this.send('POST', '/api/asset-types', type)
      : this.send('PUT', `/api/asset-types/${id}`, type);
  }

  orderAssetTypes(ids: number[]): Observable<AssetTypeResource[]> {
    return this.send('PUT', '/api/asset-types/order', { ids });
  }

  /** Archived ones included. */
  assetFields() {
    return httpResource<ApiResponse<'asset-fields.index'>>(() => ({
      url: '/api/asset-fields',
      params: { archived: 1 },
    }));
  }

  saveAssetField(id: number | undefined, field: AssetFieldInput): Observable<CustomFieldResource> {
    return id === undefined
      ? this.send('POST', '/api/asset-fields', field)
      : this.send('PUT', `/api/asset-fields/${id}`, field);
  }

  orderAssetFields(ids: number[]): Observable<CustomFieldResource[]> {
    return this.send('PUT', '/api/asset-fields/order', { ids });
  }

  users() {
    return httpResource<ApiResponse<'users.index'>>(() => '/api/users');
  }

  saveUser(id: number | undefined, user: UserInput): Observable<UserAccountResource> {
    return id === undefined
      ? this.send('POST', '/api/users', user)
      : this.send('PUT', `/api/users/${id}`, user);
  }

  private send<T>(method: 'POST' | 'PUT', url: string, body: object): Observable<T> {
    return this.http.request<{ data: T }>(method, url, { body }).pipe(map(({ data }) => data));
  }
}
