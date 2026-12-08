import { Location } from '@angular/common';
import { Component, computed, effect, inject, input, signal } from '@angular/core';
import { ReactiveFormsModule } from '@angular/forms';
import { Router } from '@angular/router';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { ConfirmationService, MessageService } from 'primeng/api';
import { Button, ButtonDirective } from 'primeng/button';
import { Message } from 'primeng/message';
import { Skeleton } from 'primeng/skeleton';
import { AuthService } from '../../../core/auth/auth-service';
import {
  applyValidationErrors,
  firstValidationMessage,
} from '../../../core/http/validation-errors';
import { injectLabel } from '../../../shared/label-pipe';
import { InventoryService } from '../inventory-service';
import {
  createItemForm,
  itemErrorControls,
  itemFormValue,
  ItemFields,
  itemInput,
} from '../item-fields/item-fields';
import { ItemMovements } from './item-movements/item-movements';
import { StockCard } from './stock-card/stock-card';

/** Adding an item (/inventory/items/new) and viewing or editing one, with its stock (/inventory/items/:id). */
@Component({
  selector: 'app-item-form',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    ButtonDirective,
    Message,
    Skeleton,
    ItemFields,
    ItemMovements,
    StockCard,
  ],
  templateUrl: './item-form.html',
})
export class ItemForm {
  private readonly inventory = inject(InventoryService);
  private readonly router = inject(Router);
  private readonly location = inject(Location);
  private readonly messages = inject(MessageService);
  private readonly confirmation = inject(ConfirmationService);
  private readonly transloco = inject(TranslocoService);
  private readonly label = injectLabel();
  protected readonly auth = inject(AuthService);

  /** Whether the app showed a page before this one, which leaving should return to (false on a direct load). */
  private readonly hasPrevious = !!this.router.currentNavigation()?.previousNavigation;

  /** Route parameter; not set on /inventory/items/new. */
  readonly id = input<number | undefined, string | undefined>(undefined, {
    transform: (value) => (value === undefined ? undefined : Number(value)),
  });

  protected readonly item = this.inventory.item(() => this.id());
  protected readonly loaded = computed(() =>
    this.item.hasValue() ? this.item.value()?.data : undefined,
  );
  protected readonly isNew = computed(() => this.id() === undefined);
  protected readonly canSave = computed(() => this.auth.can('inventory.update'));
  protected readonly saving = signal(false);
  /** Bumped after a correction, so the stock card's movements load again. */
  protected readonly stockVersion = signal(0);

  protected readonly form = createItemForm();

  constructor() {
    effect(() => {
      const item = this.loaded();

      if (item) {
        this.form.reset(itemFormValue(item, this.label));
      }
    });

    effect(() => {
      if (this.canSave()) {
        this.form.enable();
      } else {
        this.form.disable();
      }
    });

    // the error interceptor has already said what went wrong (e.g. the item doesn't exist)
    effect(() => {
      if (this.item.error()) {
        void this.router.navigate(['/inventory/items']);
      }
    });
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const id = this.id();

    this.saving.set(true);

    this.inventory.saveItem(id, itemInput(this.form)).subscribe({
      next: (item) => {
        this.saving.set(false);
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('inventory.item.saved'),
        });

        if (id === undefined) {
          // the new item's page, where its stock is
          void this.router.navigate(['/inventory/items', item.id], { replaceUrl: true });
        } else {
          this.item.reload();
        }
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error, itemErrorControls(this.form));
      },
    });
  }

  /** After a correction: the stock and the movements load again. */
  protected adjusted(): void {
    this.item.reload();
    this.stockVersion.update((version) => version + 1);
  }

  protected archive(): void {
    const item = this.loaded();
    const t = (key: string, params?: object) => this.transloco.translate(key, params);

    if (!item) {
      return;
    }

    this.confirmation.confirm({
      header: t('inventory.item.archiveTitle'),
      message: t('inventory.item.archiveConfirm', { name: item.name }),
      icon: 'pi pi-exclamation-triangle',
      acceptLabel: t('inventory.item.archive'),
      rejectLabel: t('common.cancel'),
      acceptButtonProps: { severity: 'danger' },
      rejectButtonProps: { severity: 'secondary', text: true },
      accept: () =>
        this.inventory.archiveItem(item.id).subscribe({
          next: () => {
            this.messages.add({ severity: 'success', summary: t('inventory.item.archived') });
            this.leave();
          },
          // e.g. it still has stock
          error: (error: unknown) => {
            const message = firstValidationMessage(error);

            if (message) {
              this.messages.add({
                severity: 'error',
                summary: t('common.httpErrors.title'),
                detail: message,
              });
            }
          },
        }),
    });
  }

  /** Back to where the item was opened from, or the list. */
  protected leave(): void {
    if (this.hasPrevious) {
      this.location.back();
    } else {
      void this.router.navigate(['/inventory/items'], {
        queryParams: this.inventory.itemListParams(),
      });
    }
  }
}
