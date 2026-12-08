import { CurrencyPipe, getCurrencySymbol, Location } from '@angular/common';
import {
  Component,
  computed,
  DEFAULT_CURRENCY_CODE,
  effect,
  inject,
  input,
  linkedSignal,
  LOCALE_ID,
  signal,
} from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import {
  AbstractControl,
  FormArray,
  FormControl,
  FormGroup,
  ReactiveFormsModule,
  ValidationErrors,
  Validators,
} from '@angular/forms';
import { Router } from '@angular/router';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { AutoComplete, AutoCompleteCompleteEvent } from 'primeng/autocomplete';
import { Button, ButtonDirective } from 'primeng/button';
import { InputNumber } from 'primeng/inputnumber';
import { InputText } from 'primeng/inputtext';
import { Message } from 'primeng/message';
import { Select } from 'primeng/select';
import { Textarea } from 'primeng/textarea';
import { ItemResource, SupplierResource } from '../../../core/api/api';
import { BusinessService } from '../../../core/business/business-service';
import { applyValidationErrors } from '../../../core/http/validation-errors';
import { LocationService } from '../../../core/locations/location-service';
import { FieldError } from '../../../shared/field-error/field-error';
import { injectLabel } from '../../../shared/label-pipe';
import { InventoryService } from '../inventory-service';
import { SupplierDialog } from '../supplier-dialog/supplier-dialog';
import { ItemDrawer } from './item-drawer/item-drawer';

type ItemOption = Pick<ItemResource, 'id' | 'name' | 'unit' | 'manufacturer' | 'part_number'> &
  Pick<Partial<ItemResource>, 'sku' | 'stock'>;

/** The line's item field holds the typed text until an item is chosen from the suggestions. */
function chosenItem(control: AbstractControl): ValidationErrors | null {
  const value = control.value as ItemOption | string | null;

  if (typeof value === 'object' && value !== null) {
    return null;
  }

  return value ? { item: true } : { required: true };
}

function createLine(item: ItemOption | null = null) {
  return new FormGroup({
    item: new FormControl<ItemOption | string | null>(item, chosenItem),
    quantity: new FormControl<number | null>(null, [
      Validators.required,
      Validators.min(0.001),
      Validators.max(1000000),
    ]),
    unit_cost: new FormControl<number | null>(null, [
      Validators.min(0),
      Validators.max(99999999.99),
    ]),
  });
}

type Line = ReturnType<typeof createLine>;

/**
 * The line's total, rounded half up to the fening as the server rounds it: quantity in thousandths and price in
 * fenings, multiplied in BigInt.
 */
export function lineTotal(
  quantity: number | null | undefined,
  cost: number | null | undefined,
): number | null {
  if (quantity === null || quantity === undefined || cost === null || cost === undefined) {
    return null;
  }

  const product = BigInt(Math.round(quantity * 1000)) * BigInt(Math.round(cost * 100));

  return Number((product + 500n) / 1000n) / 100;
}

/** Receiving goods (/inventory/receipts/new, optionally ?item=ID): each line goes into stock at the location. */
@Component({
  selector: 'app-receipt-form',
  imports: [
    CurrencyPipe,
    ReactiveFormsModule,
    TranslocoDirective,
    AutoComplete,
    Button,
    ButtonDirective,
    InputNumber,
    InputText,
    Message,
    Select,
    Textarea,
    FieldError,
    ItemDrawer,
    SupplierDialog,
  ],
  templateUrl: './receipt-form.html',
})
export class ReceiptForm {
  private readonly inventory = inject(InventoryService);
  private readonly router = inject(Router);
  private readonly location = inject(Location);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);
  private readonly label = injectLabel();
  protected readonly locale = inject(LOCALE_ID);
  protected readonly currency = getCurrencySymbol(
    inject(DEFAULT_CURRENCY_CODE),
    'wide',
    this.locale,
  );
  protected readonly vat = inject(BusinessService).vat;

  private readonly hasPrevious = !!this.router.currentNavigation()?.previousNavigation;

  /** ?item=: the first line's item, e.g. from the item's page. */
  readonly item = input<number | undefined, string | undefined>(undefined, {
    transform: (value) => (value ? Number(value) : undefined),
  });

  private readonly presetItem = this.inventory.item(() => this.item());
  private readonly locations = inject(LocationService).list();
  private readonly suppliers = this.inventory.suppliers();

  protected readonly form = new FormGroup({
    location_id: new FormControl<number | null>(null),
    supplier_id: new FormControl<number | null>(null),
    document_number: new FormControl('', {
      nonNullable: true,
      validators: Validators.maxLength(50),
    }),
    notes: new FormControl('', { nonNullable: true, validators: Validators.maxLength(2000) }),
    lines: new FormArray<Line>([createLine()]),
  });
  protected readonly lines = this.form.controls.lines;

  protected readonly saving = signal(false);
  protected readonly noLines = signal(false);
  protected readonly suggestions = signal<ItemOption[]>([]);

  /** The line whose "new item" drawer is open, and what was typed in it. */
  protected readonly drawerLine = signal<number | null>(null);
  protected readonly drawerOpen = computed(() => this.drawerLine() !== null);
  protected readonly typedName = signal('');
  /** The supplier dialog: null while adding one, undefined while it's closed. */
  protected readonly newSupplier = signal<SupplierResource | null | undefined>(undefined);

  protected readonly activeLocations = computed(() =>
    (this.locations.hasValue() ? this.locations.value().data : []).filter(
      (location) => !location.archived,
    ),
  );
  protected readonly locationOptions = computed(() =>
    this.activeLocations().map((location) => ({ label: location.name, value: location.id })),
  );

  /** Active suppliers, plus one added from here. */
  private readonly supplierList = linkedSignal(() =>
    this.suppliers.hasValue() ? this.suppliers.value().data : [],
  );
  protected readonly supplierOptions = computed(() =>
    this.supplierList()
      .filter((supplier) => !supplier.archived)
      .map((supplier) => ({ label: supplier.name, value: supplier.id })),
  );

  private readonly linesValue = toSignal(this.lines.valueChanges, {
    initialValue: this.lines.value,
  });
  protected readonly lineTotals = computed(() =>
    this.linesValue().map((line) => lineTotal(line.quantity, line.unit_cost)),
  );
  protected readonly total = computed(
    () =>
      this.lineTotals().reduce<number>((sum, total) => sum + Math.round((total ?? 0) * 100), 0) /
      100,
  );

  constructor() {
    // receipts go to the first active location unless another is chosen
    effect(() => {
      const first = this.activeLocations()[0];
      const control = this.form.controls.location_id;

      if (first && control.value === null) {
        control.setValue(first.id);
      }
    });

    effect(() => {
      const item = this.presetItem.hasValue() ? this.presetItem.value()?.data : undefined;
      const first = this.lines.at(0)?.controls.item;

      if (item && first && !first.value) {
        first.setValue(item);
      }
    });
  }

  protected search(event: AutoCompleteCompleteEvent): void {
    this.inventory.searchItems(event.query).subscribe((items) => this.suggestions.set(items));
  }

  protected unitOf(line: Line): string {
    const item = line.controls.item.value;

    return typeof item === 'object' && item !== null ? this.label(item.unit) : '';
  }

  protected addLine(): void {
    this.lines.push(createLine());
    this.noLines.set(false);
  }

  protected removeLine(index: number): void {
    this.lines.removeAt(index);

    if (!this.lines.length) {
      this.lines.push(createLine());
    }
  }

  protected newItem(index: number): void {
    const value = this.lines.at(index).controls.item.value;

    this.typedName.set(typeof value === 'string' ? value : '');
    this.drawerLine.set(index);
  }

  protected drawerVisible(visible: boolean): void {
    if (!visible) {
      this.drawerLine.set(null);
    }
  }

  protected itemCreated(item: ItemResource): void {
    const index = this.drawerLine();

    if (index !== null) {
      this.lines.at(index)?.controls.item.setValue(item);
      this.lines.at(index)?.controls.item.markAsDirty();
    }
  }

  protected supplierCreated(supplier: SupplierResource): void {
    this.supplierList.update((list) => [...list, supplier]);
    this.form.controls.supplier_id.setValue(supplier.id);
  }

  protected invalid(control: AbstractControl): boolean {
    return control.touched && control.invalid;
  }

  protected save(): void {
    this.dropBlankLines();

    if (!this.lines.length) {
      this.lines.push(createLine());
      this.noLines.set(true);
      return;
    }

    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const { location_id, supplier_id, document_number, notes } = this.form.getRawValue();

    this.saving.set(true);

    this.inventory
      .createReceipt({
        location_id,
        supplier_id,
        document_number: document_number || null,
        notes: notes || null,
        lines: this.lines.getRawValue().map((line) => ({
          item_id: (line.item as ItemOption).id,
          quantity: line.quantity as number,
          unit_cost: line.unit_cost,
        })),
      })
      .subscribe({
        next: (receipt) => {
          this.messages.add({
            severity: 'success',
            summary: this.transloco.translate('inventory.receipt.saved'),
          });
          void this.router.navigate(['/inventory/receipts', receipt.id], { replaceUrl: true });
        },
        error: (error: unknown) => {
          this.saving.set(false);
          applyValidationErrors(this.form, error);
        },
      });
  }

  protected leave(): void {
    if (this.hasPrevious) {
      this.location.back();
    } else {
      void this.router.navigate(['/inventory/receipts']);
    }
  }

  /** Lines left completely empty, e.g. the last one, aren't errors: they're left out. */
  private dropBlankLines(): void {
    for (let index = this.lines.length - 1; index >= 0; index--) {
      const { item, quantity, unit_cost } = this.lines.at(index).getRawValue();

      if (!item && quantity === null && unit_cost === null) {
        this.lines.removeAt(index);
      }
    }
  }
}
