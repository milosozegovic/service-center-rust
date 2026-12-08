import { Component, computed, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { Permission } from '../../../core/api/api';
import { AuthService } from '../../../core/auth/auth-service';

interface Section {
  /** Key under `settings.sections` */
  label: string;
  icon: string;
  route: string;
  permission: Permission;
}

/** The settings sections the user may open, beside (or, on narrow screens, above) the open one. */
@Component({
  selector: 'app-settings-layout',
  imports: [RouterLink, RouterLinkActive, RouterOutlet, TranslocoDirective],
  templateUrl: './settings-layout.html',
})
export class SettingsLayout {
  private readonly auth = inject(AuthService);

  private readonly sections: Section[] = [
    { label: 'business', icon: 'pi pi-building', route: 'business', permission: 'settings.manage' },
    {
      label: 'locations',
      icon: 'pi pi-map-marker',
      route: 'locations',
      permission: 'settings.manage',
    },
    {
      label: 'workOrders',
      icon: 'pi pi-wrench',
      route: 'work-orders',
      permission: 'settings.manage',
    },
    {
      label: 'assetTypes',
      icon: 'pi pi-hammer',
      route: 'asset-types',
      permission: 'settings.manage',
    },
    { label: 'users', icon: 'pi pi-users', route: 'users', permission: 'users.manage' },
  ];

  protected readonly visibleSections = computed(() =>
    this.sections.filter((section) => this.auth.can(section.permission)),
  );

  /** On narrow screens the sections scroll sideways, so the open one is brought into view. */
  protected reveal(link: HTMLElement): void {
    link.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
}
