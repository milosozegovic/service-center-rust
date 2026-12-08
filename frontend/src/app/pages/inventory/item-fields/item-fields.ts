import { Component, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { toObservable, toSignal } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { AutoComplete, AutoCompleteCompleteEvent } from 'primeng/autocomplete';
import { InputText } from 'primeng/inputtext';
import { Message } from 'primeng/message';
import { Textarea } from 'primeng/textarea';
import {
  catchError,
  debounceTime,
  distinctUntilChanged,
  map,
  of,
  startWith,
  switchMap,
} from 'rxjs';
import { ItemResource } from '../../../core/api/api';
import { cyrillicToLatin } from '../../../core/i18n/cyrillic-to-latin';
import { FieldError } from '../../../shared/field-error/field-error';
import { injectLabel } from '../../../shared/label-pipe';
import { InventoryService, ItemInput } from '../inventory-service';
import { PriceFields } from '../../../shared/price-fields/price-fields';

/** An item's controls, validated as Laravel's ItemRequest does. */
export function createItemForm() {
  const text = (max: number, required = false) =>
    new FormControl('', {
      nonNullable: true,
      validators: [Validators.maxLength(max), ...(required ? [Validators.required] : [])],
    });
  const amount = () =>
    new FormControl<number | null>(null, [Validators.min(0), Validators.max(99999999.99)]);

  return new FormGroup({
    name: text(255, true),
    unit: text(20, true),
    category: text(100),
    manufacturer: text(100),
    part_number: text(100, true),
    sku: text(50),
    barcode: text(50),
    compatible_models: text(500),
    price_net: amount(),
    price_gross: amount(),
    price_includes_vat: new FormControl(true, { nonNullable: true }),
    notes: text(5000),
  });
}

export type ItemFormGroup = ReturnType<typeof createItemForm>;

/** Units and categories are shown in the UI's script, like other configured labels. */
export function itemFormValue(item: ItemResource, label: (value: string | null) => string) {
  return {
    name: item.name,
    unit: label(item.unit),
    category: label(item.category),
    manufacturer: item.manufacturer ?? '',
    part_number: item.part_number,
    sku: item.sku ?? '',
    barcode: item.barcode ?? '',
    compatible_models: item.compatible_models ?? '',
    price_net: item.price_net === null ? null : Number(item.price_net),
    price_gross: item.price_gross === null ? null : Number(item.price_gross),
    price_includes_vat: item.price_includes_vat ?? true,
    notes: item.notes ?? '',
  };
}

export function itemInput(form: ItemFormGroup): ItemInput {
  const { price_net, price_gross, price_includes_vat, category, ...value } = form.getRawValue();

  return {
    ...value,
    category: category || null,
    price: price_includes_vat ? price_gross : price_net,
    price_includes_vat,
  };
}

/** Where the server's `price` error shows: under the amount that was typed. */
export function itemErrorControls(form: ItemFormGroup) {
  const { price_net, price_gross, price_includes_vat } = form.controls;

  return { price: price_includes_vat.value ? price_gross : price_net };
}

/** An item's fields, for the item's page and the new-item drawer. */
@Component({
  selector: 'app-item-fields',
  imports: [
    ReactiveFormsModule,
    RouterLink,
    TranslocoDirective,
    AutoComplete,
    InputText,
    Message,
    Textarea,
    FieldError,
    PriceFields,
  ],
  templateUrl: './item-fields.html',
})
export class ItemFields {
  private readonly inventory = inject(InventoryService);
  private readonly label = injectLabel();

  readonly form = input.required<ItemFormGroup>();
  /** Keeps element ids unique when the fields share a page with another form, e.g. in a drawer. */
  readonly idPrefix = input('');
  /** The item being edited, left out of the duplicate part number warning. */
  readonly itemId = input<number>();

  private readonly units = this.inventory.units();
  private readonly categories = this.inventory.categories();
  private readonly unitNames = computed(() =>
    (this.units.hasValue() ? this.units.value().data : []).map((unit) => this.label(unit.name)),
  );
  private readonly categoryNames = computed(() =>
    (this.categories.hasValue() ? this.categories.value().data : []).map((category) =>
      this.label(category.name),
    ),
  );

  protected readonly unitSuggestions = signal<string[]>([]);
  protected readonly categorySuggestions = signal<string[]>([]);

  /** Other items with the same part number: a warning, not an error (PHP log 010). */
  protected readonly duplicates = toSignal(
    toObservable(this.form).pipe(
      switchMap((form) =>
        form.controls.part_number.valueChanges.pipe(startWith(form.controls.part_number.value)),
      ),
      debounceTime(400),
      map((partNumber) => partNumber.trim()),
      distinctUntilChanged(),
      switchMap((partNumber) =>
        partNumber
          ? this.inventory.withPartNumber(partNumber).pipe(catchError(() => of([])))
          : of([]),
      ),
      map((items) => items.filter((item) => item.id !== this.itemId())),
    ),
    { initialValue: [] },
  );

  private readonly unitValue = toSignal(
    toObservable(this.form).pipe(
      switchMap((form) =>
        form.controls.unit.valueChanges.pipe(startWith(form.controls.unit.value)),
      ),
    ),
    { initialValue: '' },
  );

  constructor() {
    // a new item starts with the first unit, usually "ком"
    effect(() => {
      const first = this.unitNames()[0];
      const unit = this.form().controls.unit;

      if (first && !this.unitValue() && unit.pristine) {
        untracked(() => unit.setValue(first));
      }
    });
  }

  protected suggestUnits(event: AutoCompleteCompleteEvent): void {
    this.unitSuggestions.set(matching(this.unitNames(), event.query));
  }

  protected suggestCategories(event: AutoCompleteCompleteEvent): void {
    this.categorySuggestions.set(matching(this.categoryNames(), event.query));
  }

  protected invalid(field: keyof ItemFormGroup['controls']): boolean {
    const control = this.form().controls[field];

    return control.touched && control.invalid;
  }
}

/** Names containing what was typed, in either script, as the server matches them ("па" finds "par"). */
function matching(names: string[], query: string): string[] {
  const typed = comparable(query.trim());

  return typed ? names.filter((name) => comparable(name).includes(typed)) : [...names];
}

function comparable(text: string): string {
  return cyrillicToLatin(text).toLocaleLowerCase();
}
