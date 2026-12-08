import { inject } from '@angular/core';
import { Routes } from '@angular/router';
import { permissionGuard } from '../../core/auth/auth-guards';
import { AuthService } from '../../core/auth/auth-service';

export default [
  {
    path: '',
    loadComponent: () => import('./settings-layout/settings-layout').then((m) => m.SettingsLayout),
    children: [
      {
        path: '',
        pathMatch: 'full',
        // the first section the user may open
        redirectTo: () => (inject(AuthService).can('settings.manage') ? 'business' : 'users'),
      },
      {
        path: 'business',
        canActivate: [permissionGuard('settings.manage')],
        loadComponent: () =>
          import('./business-settings/business-settings').then((m) => m.BusinessSettings),
      },
      {
        path: 'locations',
        canActivate: [permissionGuard('settings.manage')],
        loadComponent: () =>
          import('./location-settings/location-settings').then((m) => m.LocationSettings),
      },
      {
        path: 'work-orders',
        canActivate: [permissionGuard('settings.manage')],
        loadComponent: () =>
          import('./work-order-settings/work-order-settings').then((m) => m.WorkOrderSettings),
      },
      {
        path: 'asset-types',
        canActivate: [permissionGuard('settings.manage')],
        loadComponent: () =>
          import('./asset-type-settings/asset-type-settings').then((m) => m.AssetTypeSettings),
      },
      {
        path: 'users',
        canActivate: [permissionGuard('users.manage')],
        loadComponent: () => import('./user-settings/user-settings').then((m) => m.UserSettings),
      },
    ],
  },
] satisfies Routes;
