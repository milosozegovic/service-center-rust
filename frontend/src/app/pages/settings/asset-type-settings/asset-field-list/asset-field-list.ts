import { NgTemplateOutlet } from '@angular/common';
import { Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Skeleton } from 'primeng/skeleton';
import { AssetTypeResource, CustomFieldResource } from '../../../../core/api/api';
import { injectLabel, LabelPipe } from '../../../../shared/label-pipe';
import { RowActions } from '../../row-actions/row-actions';
import { SettingsService } from '../../settings-service';
import { settingsList } from '../../settings-list';
import { AssetFieldDrawer } from './asset-field-drawer/asset-field-drawer';

/** The tools' custom fields, in the order the tool form shows them (PHP log 008). */
@Component({
  selector: 'app-asset-field-list',
  imports: [
    NgTemplateOutlet,
    TranslocoDirective,
    ButtonDirective,
    Skeleton,
    LabelPipe,
    RowActions,
    AssetFieldDrawer,
  ],
  templateUrl: './asset-field-list.html',
})
export class AssetFieldList {
  private readonly settings = inject(SettingsService);

  /** Every tool type, archived ones included, for the "applies to" column and the drawer. */
  readonly types = input.required<AssetTypeResource[]>();

  protected readonly label = injectLabel();
  protected readonly list = settingsList(this.settings.assetFields(), (ids) =>
    this.settings.orderAssetFields(ids),
  );
  protected readonly typeNames = computed(
    () => new Map(this.types().map((type) => [type.id, type.name])),
  );

  /** The field in the drawer: null adds one, undefined closes it. */
  protected readonly editing = signal<CustomFieldResource | null | undefined>(undefined);

  protected setArchived(field: CustomFieldResource, archived: boolean): void {
    this.list.setArchived(
      this.settings.saveAssetField(field.id, { ...field, options: field.options ?? [], archived }),
      archived ? 'settings.fields.archived' : 'settings.fields.restored',
    );
  }
}
