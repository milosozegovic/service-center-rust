import { Component, inject, signal } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Skeleton } from 'primeng/skeleton';
import { Tag } from 'primeng/tag';
import { LocationResource } from '../../../core/api/api';
import { LocationService } from '../../../core/locations/location-service';
import { RowActions } from '../row-actions/row-actions';
import { settingsList } from '../settings-list';
import { LocationDialog } from './location-dialog/location-dialog';

/** The business's locations: the first active one is the default at intake (PHP log 017). */
@Component({
  selector: 'app-location-settings',
  imports: [TranslocoDirective, ButtonDirective, Skeleton, Tag, RowActions, LocationDialog],
  templateUrl: './location-settings.html',
})
export class LocationSettings {
  private readonly locations = inject(LocationService);

  protected readonly list = settingsList(this.locations.list(), (ids) => this.locations.order(ids));

  /** The location in the dialog: null adds one, undefined closes it. */
  protected readonly editing = signal<LocationResource | null | undefined>(undefined);

  protected setArchived(location: LocationResource, archived: boolean): void {
    this.list.setArchived(
      this.locations.update(location.id, { ...location, archived }),
      archived ? 'settings.locations.archived' : 'settings.locations.restored',
    );
  }
}
