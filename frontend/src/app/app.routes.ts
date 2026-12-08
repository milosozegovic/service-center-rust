import { Routes } from '@angular/router';
import { authGuard, guestGuard, permissionGuard } from './core/auth/auth-guards';

export const routes: Routes = [
  {
    path: 'login',
    canActivate: [guestGuard],
    loadComponent: () => import('./pages/login/login').then((m) => m.Login),
  },
  {
    path: '',
    canActivate: [authGuard],
    canActivateChild: [authGuard],
    loadComponent: () => import('./layout/layout').then((m) => m.Layout),
    children: [
      { path: '', pathMatch: 'full', redirectTo: 'dashboard' },
      {
        path: 'dashboard',
        loadComponent: () => import('./pages/dashboard/dashboard').then((m) => m.Dashboard),
      },
      {
        path: 'clients',
        canActivate: [permissionGuard('clients.view')],
        loadChildren: () => import('./pages/clients/clients.routes'),
      },
      {
        path: 'assets',
        canActivate: [permissionGuard('assets.view')],
        loadChildren: () => import('./pages/assets/assets.routes'),
      },
      {
        path: 'work-orders',
        canActivate: [permissionGuard('work_orders.view')],
        loadChildren: () => import('./pages/work-orders/work-orders.routes'),
      },
      {
        path: 'inventory',
        canActivate: [permissionGuard('inventory.view')],
        loadChildren: () => import('./pages/inventory/inventory.routes'),
      },
      {
        path: 'settings',
        canActivate: [permissionGuard('settings.manage', 'users.manage')],
        loadChildren: () => import('./pages/settings/settings.routes'),
      },
    ],
  },
  { path: '**', redirectTo: '' },
];
