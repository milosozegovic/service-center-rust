import { Routes } from '@angular/router';
import { permissionGuard } from '../../core/auth/auth-guards';

export default [
  {
    path: '',
    loadComponent: () => import('./client-list/client-list').then((m) => m.ClientList),
  },
  {
    path: 'new',
    canActivate: [permissionGuard('clients.create')],
    loadComponent: () => import('./client-form/client-form').then((m) => m.ClientForm),
  },
  {
    path: ':id',
    loadComponent: () => import('./client-form/client-form').then((m) => m.ClientForm),
  },
] satisfies Routes;
