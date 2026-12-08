import { Component, inject, linkedSignal, signal } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { TableModule } from 'primeng/table';
import { Tag } from 'primeng/tag';
import { UserAccountResource } from '../../../core/api/api';
import { AuthService } from '../../../core/auth/auth-service';
import { SettingsService } from '../settings-service';
import { UserDrawer } from './user-drawer/user-drawer';

/** The people who sign in, their roles, and who's deactivated (PHP log 017). */
@Component({
  selector: 'app-user-settings',
  imports: [TranslocoDirective, ButtonDirective, TableModule, Tag, UserDrawer],
  templateUrl: './user-settings.html',
})
export class UserSettings {
  private readonly settings = inject(SettingsService);
  protected readonly me = inject(AuthService).user;

  protected readonly users = this.settings.users();
  protected readonly rows = linkedSignal(() =>
    this.users.hasValue() ? this.users.value().data : [],
  );

  /** The user in the drawer: null adds one, undefined closes it. */
  protected readonly editing = signal<UserAccountResource | null | undefined>(undefined);

  protected saved(user: UserAccountResource): void {
    this.rows.update((rows) =>
      rows.some((row) => row.id === user.id)
        ? rows.map((row) => (row.id === user.id ? user : row))
        : [...rows, user],
    );
  }
}
