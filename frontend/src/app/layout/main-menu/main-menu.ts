import { Component, computed, inject, output } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { Permission } from '../../core/api/api';
import { AuthService } from '../../core/auth/auth-service';

interface MenuEntry {
  /** Key under `layout.menu` */
  label: string;
  icon: string;
  /** Not set while the area doesn't exist yet: the entry is shown disabled. */
  route?: string;
  /** Hidden from users without any of them */
  permissions?: Permission[];
}

@Component({
  selector: 'app-main-menu',
  imports: [RouterLink, RouterLinkActive, TranslocoDirective],
  templateUrl: './main-menu.html',
})
export class MainMenu {
  private readonly auth = inject(AuthService);

  /** A link was followed, so the layout can close the drawer on small screens. */
  readonly navigate = output();

  private readonly entries: MenuEntry[] = [
    { label: 'dashboard', icon: 'pi pi-home', route: '/dashboard' },
    {
      label: 'workOrders',
      icon: 'pi pi-wrench',
      route: '/work-orders',
      permissions: ['work_orders.view'],
    },
    { label: 'clients', icon: 'pi pi-users', route: '/clients', permissions: ['clients.view'] },
    { label: 'assets', icon: 'pi pi-hammer', route: '/assets', permissions: ['assets.view'] },
    {
      label: 'inventory',
      icon: 'pi pi-box',
      route: '/inventory',
      permissions: ['inventory.view'],
    },
    { label: 'invoices', icon: 'pi pi-file' },
    {
      label: 'settings',
      icon: 'pi pi-cog',
      route: '/settings',
      permissions: ['settings.manage', 'users.manage'],
    },
  ];

  protected readonly visibleEntries = computed(() =>
    this.entries.filter(
      (entry) =>
        !entry.permissions || entry.permissions.some((permission) => this.auth.can(permission)),
    ),
  );
}
