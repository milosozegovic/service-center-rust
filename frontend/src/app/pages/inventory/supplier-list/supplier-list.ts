import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { TableModule } from 'primeng/table';
import { Tag } from 'primeng/tag';
import { SupplierResource } from '../../../core/api/api';
import { AuthService } from '../../../core/auth/auth-service';
import { InventoryService } from '../inventory-service';
import { SupplierDialog } from '../supplier-dialog/supplier-dialog';

/** The suppliers by name, archived ones last; clicking one opens it in a dialog. */
@Component({
  selector: 'app-supplier-list',
  imports: [TranslocoDirective, ButtonDirective, TableModule, Tag, SupplierDialog],
  templateUrl: './supplier-list.html',
})
export class SupplierList {
  protected readonly auth = inject(AuthService);
  protected readonly suppliers = inject(InventoryService).suppliers();

  private readonly items = linkedSignal(() =>
    this.suppliers.hasValue() ? this.suppliers.value().data : [],
  );
  protected readonly rows = computed(() => [
    ...this.items().filter((supplier) => !supplier.archived),
    ...this.items().filter((supplier) => supplier.archived),
  ]);

  /** The supplier in the dialog: null for a new one, undefined while it's closed. */
  protected readonly editing = signal<SupplierResource | null | undefined>(undefined);

  protected open(supplier: SupplierResource): void {
    if (this.auth.can('inventory.update')) {
      this.editing.set(supplier);
    }
  }

  protected saved(supplier: SupplierResource): void {
    this.items.update((list) =>
      list.some((other) => other.id === supplier.id)
        ? list.map((other) => (other.id === supplier.id ? supplier : other))
        : [...list, supplier].sort((a, b) => a.name.localeCompare(b.name)),
    );
  }
}
