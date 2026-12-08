import { Routes } from '@angular/router';
import { permissionGuard } from '../../core/auth/auth-guards';

export default [
  {
    path: '',
    loadComponent: () => import('./work-order-list/work-order-list').then((m) => m.WorkOrderList),
  },
  {
    path: 'new',
    canActivate: [permissionGuard('work_orders.create')],
    loadComponent: () => import('./work-order-form/work-order-form').then((m) => m.WorkOrderForm),
  },
  {
    path: ':id',
    loadComponent: () => import('./work-order-form/work-order-form').then((m) => m.WorkOrderForm),
  },
] satisfies Routes;
