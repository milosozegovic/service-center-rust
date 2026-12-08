import { DecimalPipe } from '@angular/common';
import {
  Component,
  computed,
  effect,
  inject,
  input,
  LOCALE_ID,
  model,
  output,
  signal,
  untracked,
} from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import {
  AbstractControl,
  FormControl,
  FormGroup,
  ReactiveFormsModule,
  ValidationErrors,
  Validators,
} from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { AutoComplete, AutoCompleteCompleteEvent } from 'primeng/autocomplete';
import { Button } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { Dialog } from 'primeng/dialog';
import { InputNumber } from 'primeng/inputnumber';
import { InputText } from 'primeng/inputtext';
import { Message } from 'primeng/message';
import { Textarea } from 'primeng/textarea';
import { ItemResource, LineKind, WorkOrderResource } from '../../../../../core/api/api';
import { applyValidationErrors } from '../../../../../core/http/validation-errors';
import { FieldError } from '../../../../../shared/field-error/field-error';
import { injectLabel, LabelPipe } from '../../../../../shared/label-pipe';
import { PriceFields } from '../../../../../shared/price-fields/price-fields';
import { LineInput, WorkOrderLine, WorkOrderService } from '../../../work-order-service';

/** What the dialog is open for: a new part or labor, or an existing line. */
export interface LineEditing {
  kind: LineKind;
  line?: WorkOrderLine;
}

/** The line's item field holds the typed text until an item is chosen from the suggestions. */
function chosenItem(control: AbstractControl): ValidationErrors | null {
  const value = control.value as ItemResource | string | null;

  if (typeof value === 'object' && value !== null) {
    return null;
  }

  return value ? { item: true } : { required: true };
}

/** Adds or edits a part or labor on a work order (PHP log 019); open while `editing` is set. */
@Component({
  selector: 'app-line-dialog',
  imports: [
    DecimalPipe,
    ReactiveFormsModule,
    TranslocoDirective,
    AutoComplete,
    Button,
    Checkbox,
    Dialog,
    InputNumber,
    InputText,
    Message,
    Textarea,
    FieldError,
    LabelPipe,
    PriceFields,
  ],
  templateUrl: './line-dialog.html',
})
export class LineDialog {
  private readonly orders = inject(WorkOrderService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);
  private readonly label = injectLabel();
  protected readonly locale = inject(LOCALE_ID);

  readonly editing = model<LineEditing | undefined>(undefined);
  readonly orderId = input.required<number>();
  /** Where the work order is: stock and reservations are shown for it. */
  readonly locationId = input.required<number>();
  readonly saved = output<WorkOrderResource>();

  protected readonly visible = computed(() => this.editing() !== undefined);
  protected readonly kind = computed(() => this.editing()?.kind ?? 'part');
  protected readonly line = computed(() => this.editing()?.line);
  protected readonly saving = signal(false);
  protected readonly suggestions = signal<ItemResource[]>([]);

  protected readonly form = new FormGroup({
    item: new FormControl<ItemResource | string | null>(null, chosenItem),
    description: new FormControl('', { nonNullable: true, validators: Validators.maxLength(500) }),
    quantity: new FormControl<number | null>(1, [
      Validators.required,
      Validators.min(0.001),
      Validators.max(1000000),
    ]),
    price_net: new FormControl<number | null>(null, [
      Validators.required,
      Validators.min(0),
      Validators.max(99999999.99),
    ]),
    price_gross: new FormControl<number | null>(null, [
      Validators.required,
      Validators.min(0),
      Validators.max(99999999.99),
    ]),
    price_includes_vat: new FormControl(true, { nonNullable: true }),
    ordered: new FormControl(false, { nonNullable: true }),
    expected_on: new FormControl('', { nonNullable: true }),
  });

  private readonly value = toSignal(this.form.valueChanges, { initialValue: this.form.value });
  protected readonly item = computed(() => {
    const item = this.value().item;

    return typeof item === 'object' && item !== null ? item : undefined;
  });
  protected readonly unit = computed(() =>
    this.label(this.item()?.unit ?? this.line()?.item?.unit ?? ''),
  );
  /** A new part's stock at the work order's location, less what other work orders reserve. */
  protected readonly available = computed(() => {
    const item = this.item();

    return item?.stock === undefined ? undefined : Number(item.stock) - Number(item.reserved ?? 0);
  });
  protected readonly short = computed(() => {
    const available = this.available();
    const quantity = this.value().quantity ?? 0;

    return available !== undefined && quantity > available;
  });
  /** An existing line keeps the rate it was added with. */
  protected readonly vatRate = computed(() => {
    const rate = this.line()?.vat_rate;

    return rate === undefined ? undefined : Number(rate);
  });

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      const editing = this.editing();

      if (editing) {
        untracked(() => this.fill(editing));
      }
    });
  }

  protected search(event: AutoCompleteCompleteEvent): void {
    this.orders
      .searchItems(event.query, this.locationId())
      .subscribe((items) => this.suggestions.set(items));
  }

  /** A chosen part starts at the item's selling price, typed as the item's was. */
  protected chosen(item: ItemResource): void {
    if (item.price_net === null || item.price_gross === null) {
      return;
    }

    this.form.patchValue({
      price_net: Number(item.price_net),
      price_gross: Number(item.price_gross),
      price_includes_vat: item.price_includes_vat ?? true,
    });
  }

  protected close(): void {
    this.editing.set(undefined);
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const value = this.form.getRawValue();
    const line = this.line();
    const input: LineInput = {
      kind: this.kind(),
      item_id: !line && this.kind() === 'part' ? (value.item as ItemResource).id : null,
      description: value.description || null,
      quantity: value.quantity as number,
      price: (value.price_includes_vat ? value.price_gross : value.price_net) as number,
      price_includes_vat: value.price_includes_vat,
      ordered: this.kind() === 'part' && value.ordered,
      expected_on: value.ordered && value.expected_on ? value.expected_on : null,
    };

    this.saving.set(true);

    this.orders.saveLine(this.orderId(), line?.id, input).subscribe({
      next: (order) => {
        this.saved.emit(order);
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('workOrders.lines.saved'),
        });
        this.close();
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error, {
          item_id: this.form.controls.item,
          price: value.price_includes_vat
            ? this.form.controls.price_gross
            : this.form.controls.price_net,
        });
      },
    });
  }

  private fill({ kind, line }: LineEditing): void {
    const { item, description } = this.form.controls;

    this.saving.set(false);
    this.suggestions.set([]);
    this.form.reset({
      item: null,
      description: line?.description ?? '',
      quantity: line ? Number(line.quantity) : 1,
      price_net: line ? Number(line.unit_price_net) : null,
      price_gross: line ? Number(line.unit_price_gross) : null,
      price_includes_vat: line?.price_includes_vat ?? true,
      ordered: !!line?.ordered_at,
      expected_on: line?.expected_on ?? '',
    });

    // a part's item is chosen once; labor needs a description
    if (kind === 'part' && !line) {
      item.enable();
    } else {
      item.disable();
    }

    description.setValidators([
      Validators.maxLength(500),
      ...(kind === 'labor' ? [Validators.required] : []),
    ]);
    description.updateValueAndValidity();
  }
}
