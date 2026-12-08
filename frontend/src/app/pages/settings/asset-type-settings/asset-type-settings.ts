import { Component, inject } from '@angular/core';
import { SettingsService } from '../settings-service';
import { settingsList } from '../settings-list';
import { AssetFieldList } from './asset-field-list/asset-field-list';
import { AssetTypeList } from './asset-type-list/asset-type-list';

/** The tool types and the custom fields of tools (PHP log 008, PHP log 017). The fields need the types, so both lists live here. */
@Component({
  selector: 'app-asset-type-settings',
  imports: [AssetFieldList, AssetTypeList],
  templateUrl: './asset-type-settings.html',
})
export class AssetTypeSettings {
  private readonly settings = inject(SettingsService);

  protected readonly types = settingsList(this.settings.assetTypes(), (ids) =>
    this.settings.orderAssetTypes(ids),
  );
}
