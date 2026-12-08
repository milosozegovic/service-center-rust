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
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Dialog } from 'primeng/dialog';
import { InputNumber } from 'primeng/inputnumber';
import { RadioButton } from 'primeng/radiobutton';
import { Select } from 'primeng/select';
import { Textarea } from 'primeng/textarea';
import { AdjustmentReason, ItemResource } from '../../../../../core/api/api';
import { applyValidationErrors } from '../../../../../core/http/validation-errors';
import { LocationService } from '../../../../../core/locations/location-service';
import { FieldError } from '../../../../../shared/field-error/field-error';
import { LabelPipe } from '../../../../../shared/label-pipe';
import { InventoryService } from '../../../inventory-service';

const REASONS: readonly AdjustmentReason[] = ['count', 'damage', 'loss', 'other'];

/**
 * Corrects the item's stock at a location (PHP log 018). What the quantity means depends on the reason: the quantity
 * counted, the quantity that left stock, or a change up or down.
 */
@Component({
  selector: 'app-adjustment-dialog',
  imports: [
    DecimalPipe,
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    Dialog,
    InputNumber,
    RadioButton,
    Select,
    Textarea,
    FieldError,
    LabelPipe,
  ],
  templateUrl: './adjustment-dialog.html',
})
export class AdjustmentDialog {
  private readonly inventory = inject(InventoryService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);
  private readonly locations = inject(LocationService).list();
  protected readonly locale = inject(LOCALE_ID);

  readonly visible = model(false);
  readonly item = input.required<ItemResource>();
  readonly saved = output();

  protected readonly reasons = REASONS;
  protected readonly saving = signal(false);
  protected readonly form = new FormGroup({
    location_id: new FormControl<number | null>(null, Validators.required),
    reason: new FormControl<AdjustmentReason>('count', { nonNullable: true }),
    quantity: new FormControl<number | null>(null, Validators.required),
    note: new FormControl('', { nonNullable: true, validators: Validators.maxLength(1000) }),
  });

  private readonly value = toSignal(this.form.valueChanges, { initialValue: this.form.value });
  protected readonly reason = computed(() => this.value().reason ?? 'count');

  /** Active locations, plus archived ones where the item still has stock. */
  protected readonly locationOptions = computed(() => {
    const levels = this.item().stock_levels ?? [];

    return (this.locations.hasValue() ? this.locations.value().data : [])
      .filter(
        (location) =>
          !location.archived || levels.some((level) => level.location_id === location.id),
      )
      .map((location) => ({ label: location.name, value: location.id }));
  });
  protected readonly perLocation = computed(() => this.locationOptions().length > 1);

  protected readonly current = computed(() => {
    const level = (this.item().stock_levels ?? []).find(
      (level) => level.location_id === this.value().location_id,
    );

    return level ? Number(level.quantity) : 0;
  });

  /** The change a count makes, shown before saving. */
  protected readonly countChange = computed(() => {
    const quantity = this.value().quantity;

    return this.reason() === 'count' && quantity !== null && quantity !== undefined
      ? Math.round((quantity - this.current()) * 1000) / 1000
      : null;
  });

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.visible()) {
        untracked(() => this.fill());
      }
    });

    // the locations may arrive after the dialog opened; with one location there's no field to choose it in
    effect(() => {
      const first = this.locationOptions()[0];
      const control = this.form.controls.location_id;

      if (this.visible() && first && untracked(() => control.value) === null) {
        untracked(() => control.setValue(first.value));
      }
    });

    effect(() => {
      const reason = this.reason();
      const { quantity, note } = this.form.controls;

      untracked(() => {
        quantity.setValidators([
          Validators.required,
          ...(reason === 'other' ? [] : [Validators.min(reason === 'count' ? 0 : 0.001)]),
        ]);
        note.setValidators([
          Validators.maxLength(1000),
          ...(reason === 'other' ? [Validators.required] : []),
        ]);
        quantity.updateValueAndValidity({ emitEvent: false });
        note.updateValueAndValidity({ emitEvent: false });
      });
    });
  }

  private fill(): void {
    const first = this.locationOptions()[0];

    this.saving.set(false);
    this.form.reset({
      location_id: first?.value ?? null,
      reason: 'count',
      quantity: null,
      note: '',
    });
  }

  protected close(): void {
    this.visible.set(false);
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const { location_id, reason, quantity, note } = this.form.getRawValue();

    this.saving.set(true);

    this.inventory
      .adjust(this.item().id, {
        location_id: location_id as number,
        reason,
        quantity: quantity as number,
        note: note || null,
      })
      .subscribe({
        next: () => {
          this.messages.add({
            severity: 'success',
            summary: this.transloco.translate('inventory.adjustment.saved'),
          });
          this.saved.emit();
          this.close();
        },
        error: (error: unknown) => {
          this.saving.set(false);
          applyValidationErrors(this.form, error);
        },
      });
  }
}
