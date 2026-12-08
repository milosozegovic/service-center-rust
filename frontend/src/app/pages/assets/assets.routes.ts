import { Routes } from '@angular/router';
import { permissionGuard } from '../../core/auth/auth-guards';

export default [
  {
    path: '',
    loadComponent: () => import('./asset-list/asset-list').then((m) => m.AssetList),
  },
  {
    path: 'new',
    canActivate: [permissionGuard('assets.create')],
    loadComponent: () => import('./asset-form/asset-form').then((m) => m.AssetForm),
  },
  {
    path: ':id',
    loadComponent: () => import('./asset-form/asset-form').then((m) => m.AssetForm),
  },
] satisfies Routes;
