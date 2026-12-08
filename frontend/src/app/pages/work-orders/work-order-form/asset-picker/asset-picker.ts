import { httpResource } from '@angular/common/http';
import { Component, computed, inject, input, signal } from '@angular/core';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Select } from 'primeng/select';
import { ApiResponse, AssetResource } from '../../../../core/api/api';
import { AuthService } from '../../../../core/auth/auth-service';
import { AssetDrawer } from '../../../../shared/asset-drawer/asset-drawer';
import { injectLabel } from '../../../../shared/label-pipe';

/** One of the client's tools, or a new one added in a drawer. */
@Component({
  selector: 'app-asset-picker',
  imports: [ReactiveFormsModule, TranslocoDirective, ButtonDirective, Select, AssetDrawer],
  templateUrl: './asset-picker.html',
})
export class AssetPicker {
  private readonly label = injectLabel();
  protected readonly auth = inject(AuthService);

  readonly control = input.required<FormControl<number | null>>();
  /** The chosen client; without one there's nothing to pick from. */
  readonly clientId = input<number>();
  readonly clientName = input('');
  readonly inputId = input.required<string>();
  readonly invalid = input(false);
  /** Offers adding a new tool; off when the form is read-only. */
  readonly allowCreate = input(false);

  protected readonly drawerOpen = signal(false);

  protected readonly assets = httpResource<ApiResponse<'assets.index'>>(() => {
    const clientId = this.clientId();

    return clientId === undefined
      ? undefined
      : { url: '/api/assets', params: { client_id: clientId, per_page: 100 } };
  });

  protected readonly options = computed(() =>
    (this.assets.hasValue() ? (this.assets.value()?.data ?? []) : []).map((asset) => ({
      value: asset.id,
      label: [asset.brand, asset.model].filter(Boolean).join(' ') || this.label(asset.type?.name),
      detail: [this.label(asset.type?.name), asset.identifier].filter(Boolean).join(' · '),
    })),
  );

  protected added(asset: AssetResource): void {
    this.assets.reload();
    this.control().setValue(asset.id);
    this.control().markAsDirty();
  }
}
