import { Routes } from '@angular/router';
import { permissionGuard } from '../../core/auth/auth-guards';

export default [
  {
    path: '',
    loadComponent: () =>
      import('./inventory-layout/inventory-layout').then((m) => m.InventoryLayout),
    children: [
      { path: '', pathMatch: 'full', redirectTo: 'items' },
      {
        path: 'items',
        loadComponent: () => import('./item-list/item-list').then((m) => m.ItemList),
      },
      {
        path: 'items/new',
        canActivate: [permissionGuard('inventory.update')],
        loadComponent: () => import('./item-form/item-form').then((m) => m.ItemForm),
      },
      {
        path: 'items/:id',
        loadComponent: () => import('./item-form/item-form').then((m) => m.ItemForm),
      },
      {
        path: 'receipts',
        loadComponent: () => import('./receipt-list/receipt-list').then((m) => m.ReceiptList),
      },
      {
        path: 'receipts/new',
        canActivate: [permissionGuard('inventory.update')],
        loadComponent: () => import('./receipt-form/receipt-form').then((m) => m.ReceiptForm),
      },
      {
        path: 'receipts/:id',
        loadComponent: () => import('./receipt-detail/receipt-detail').then((m) => m.ReceiptDetail),
      },
      {
        path: 'suppliers',
        loadComponent: () => import('./supplier-list/supplier-list').then((m) => m.SupplierList),
      },
    ],
  },
] satisfies Routes;
