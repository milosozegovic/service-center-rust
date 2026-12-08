import { Component, effect, inject, input, model, output, signal, untracked } from '@angular/core';
import { ReactiveFormsModule } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Drawer } from 'primeng/drawer';
import { ItemResource } from '../../../../core/api/api';
import { applyValidationErrors } from '../../../../core/http/validation-errors';
import { InventoryService } from '../../inventory-service';
import {
  createItemForm,
  itemErrorControls,
  ItemFields,
  itemInput,
} from '../../item-fields/item-fields';

/**
 * Adds an item without leaving the receipt. Emits the new item; attached to <body>, so its form is never nested
 * inside the receipt's form.
 */
@Component({
  selector: 'app-item-drawer',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Drawer, ItemFields],
  templateUrl: './item-drawer.html',
})
export class ItemDrawer {
  private readonly inventory = inject(InventoryService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly visible = model(false);
  /** The new item's name, e.g. what was typed in the line's item field. */
  readonly name = input('');
  readonly created = output<ItemResource>();

  protected readonly form = createItemForm();
  protected readonly saving = signal(false);

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.visible()) {
        untracked(() => {
          this.form.reset({ name: this.name() });
          this.saving.set(false);
        });
      }
    });
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    this.saving.set(true);

    this.inventory.saveItem(undefined, itemInput(this.form)).subscribe({
      next: (item) => {
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('inventory.item.saved'),
        });
        this.created.emit(item);
        this.visible.set(false);
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error, itemErrorControls(this.form));
      },
    });
  }
}
