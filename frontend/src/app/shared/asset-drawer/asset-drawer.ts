import { Component, inject, input, model, output, signal } from '@angular/core';
import { ReactiveFormsModule } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Drawer } from 'primeng/drawer';
import { AssetResource } from '../../core/api/api';
import { AssetService } from '../../core/assets/asset-service';
import { applyValidationErrors } from '../../core/http/validation-errors';
import { AssetFields, createAssetForm } from '../asset-fields/asset-fields';

/**
 * Adds a tool for a client without leaving the page, e.g. at intake. Emits the new tool; attached to <body>, so its
 * form is never nested inside the caller's form.
 */
@Component({
  selector: 'app-asset-drawer',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Drawer, AssetFields],
  templateUrl: './asset-drawer.html',
})
export class AssetDrawer {
  private readonly assets = inject(AssetService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly visible = model(false);
  /** The owner of the new tool. */
  readonly clientId = input.required<number>();
  readonly clientName = input('');
  readonly created = output<AssetResource>();

  protected readonly form = createAssetForm();
  protected readonly saving = signal(false);

  protected opened(): void {
    this.form.reset();
    this.saving.set(false);
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const { asset_type_id, ...value } = this.form.getRawValue();

    this.saving.set(true);

    this.assets
      .create({ ...value, asset_type_id: asset_type_id as number, client_id: this.clientId() })
      .subscribe({
        next: (asset) => {
          this.messages.add({
            severity: 'success',
            summary: this.transloco.translate('assets.form.saved'),
          });
          this.created.emit(asset);
          this.visible.set(false);
        },
        error: (error: unknown) => {
          this.saving.set(false);
          applyValidationErrors(this.form, error);
        },
      });
  }
}
