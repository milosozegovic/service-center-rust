import { Component, inject, signal } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Skeleton } from 'primeng/skeleton';
import { WorkOrderStatusResource } from '../../../../core/api/api';
import { injectLabel } from '../../../../shared/label-pipe';
import { StatusTag } from '../../../../shared/status-tag/status-tag';
import { RowActions } from '../../row-actions/row-actions';
import { SettingsService } from '../../settings-service';
import { settingsList } from '../../settings-list';
import { StatusDialog } from './status-dialog/status-dialog';

/** The business's statuses, each mapped to a stage (PHP log 008), in the order the status selector shows them. */
@Component({
  selector: 'app-status-list',
  imports: [TranslocoDirective, ButtonDirective, Skeleton, StatusTag, RowActions, StatusDialog],
  templateUrl: './status-list.html',
})
export class StatusList {
  private readonly settings = inject(SettingsService);

  protected readonly label = injectLabel();
  protected readonly list = settingsList(this.settings.statuses(), (ids) =>
    this.settings.orderStatuses(ids),
  );

  /** The status in the dialog: null adds one, undefined closes it. */
  protected readonly editing = signal<WorkOrderStatusResource | null | undefined>(undefined);

  protected setArchived(status: WorkOrderStatusResource, archived: boolean): void {
    this.list.setArchived(
      this.settings.saveStatus(status.id, { ...status, archived }),
      archived ? 'settings.statuses.archived' : 'settings.statuses.restored',
    );
  }
}
