import { Component, inject, input, signal } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Skeleton } from 'primeng/skeleton';
import { AssetTypeResource } from '../../../../core/api/api';
import { injectLabel, LabelPipe } from '../../../../shared/label-pipe';
import { RowActions } from '../../row-actions/row-actions';
import { SettingsService } from '../../settings-service';
import { SettingsList } from '../../settings-list';
import { AssetTypeDialog } from './asset-type-dialog/asset-type-dialog';

/** The tool types, in the order the type dropdown shows them. */
@Component({
  selector: 'app-asset-type-list',
  imports: [TranslocoDirective, ButtonDirective, Skeleton, LabelPipe, RowActions, AssetTypeDialog],
  templateUrl: './asset-type-list.html',
})
export class AssetTypeList {
  private readonly settings = inject(SettingsService);

  readonly list = input.required<SettingsList<AssetTypeResource>>();

  protected readonly label = injectLabel();

  /** The type in the dialog: null adds one, undefined closes it. */
  protected readonly editing = signal<AssetTypeResource | null | undefined>(undefined);

  protected setArchived(type: AssetTypeResource, archived: boolean): void {
    this.list().setArchived(
      this.settings.saveAssetType(type.id, { name: type.name, archived }),
      archived ? 'settings.assetTypes.archived' : 'settings.assetTypes.restored',
    );
  }
}
