import { Component, computed, effect, inject, input, untracked } from '@angular/core';
import { toObservable, toSignal } from '@angular/core/rxjs-interop';
import {
  FormControl,
  FormGroup,
  FormRecord,
  ReactiveFormsModule,
  Validators,
} from '@angular/forms';
import { TranslocoDirective } from '@jsverse/transloco';
import { InputText } from 'primeng/inputtext';
import { Select } from 'primeng/select';
import { Textarea } from 'primeng/textarea';
import { startWith, switchMap } from 'rxjs';
import { AssetResource, CustomFieldResource } from '../../core/api/api';
import { AssetService } from '../../core/assets/asset-service';
import { CustomFields } from '../custom-fields/custom-fields';
import { FieldError } from '../field-error/field-error';
import { injectLabel } from '../label-pipe';

export type CustomValue = string | number | boolean | null;

/**
 * A tool's controls, validated as Laravel's AssetRequest does; the owner is chosen separately. Built without the
 * form builder, which would type the custom-field record as a group (that can't remove a control by name).
 */
export function createAssetForm() {
  return new FormGroup({
    asset_type_id: new FormControl<number | null>(null, Validators.required),
    brand: new FormControl('', { nonNullable: true, validators: Validators.maxLength(100) }),
    model: new FormControl('', { nonNullable: true, validators: Validators.maxLength(100) }),
    identifier: new FormControl('', { nonNullable: true, validators: Validators.maxLength(100) }),
    notes: new FormControl('', { nonNullable: true, validators: Validators.maxLength(5000) }),
    custom_fields: new FormRecord<FormControl<CustomValue>>({}),
  });
}

export type AssetFormGroup = ReturnType<typeof createAssetForm>;

export function assetFormValue(asset: AssetResource) {
  return {
    asset_type_id: asset.asset_type_id,
    brand: asset.brand ?? '',
    model: asset.model ?? '',
    identifier: asset.identifier ?? '',
    notes: asset.notes ?? '',
    custom_fields: asset.custom_fields,
  };
}

/** A tool's fields, including the custom fields of the chosen type, for the tool page and the new-tool drawer. */
@Component({
  selector: 'app-asset-fields',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    InputText,
    Select,
    Textarea,
    CustomFields,
    FieldError,
  ],
  templateUrl: './asset-fields.html',
})
export class AssetFields {
  private readonly assets = inject(AssetService);
  private readonly label = injectLabel();

  readonly form = input.required<AssetFormGroup>();
  /** Keeps element ids unique when the fields share a page with another form, e.g. in a drawer. */
  readonly idPrefix = input('');
  /** The saved custom-field values, for controls created after the form was filled (the fields load separately). */
  readonly saved = input<Record<string, CustomValue>>({});
  /** Custom-field controls created later start disabled, like the rest of a read-only form. */
  readonly readOnly = input(false);

  protected readonly types = this.assets.types();
  protected readonly fields = this.assets.fields();

  private readonly typeId = toSignal(
    toObservable(this.form).pipe(
      switchMap((form) =>
        form.controls.asset_type_id.valueChanges.pipe(startWith(form.controls.asset_type_id.value)),
      ),
    ),
    { initialValue: null },
  );

  /** Active types, plus the chosen one if it was archived since (PHP log 017). */
  protected readonly typeOptions = computed(() =>
    (this.types.hasValue() ? this.types.value().data : [])
      .filter((type) => !type.archived || type.id === this.typeId())
      .map((type) => ({ label: this.label(type.name), value: type.id })),
  );

  /**
   * The custom fields of the chosen type: those without a type apply to every type. A select keeps a saved choice
   * that was removed from its options since (PHP log 017).
   */
  protected readonly activeFields = computed(() => {
    const typeId = this.typeId();
    const saved = this.saved();
    const fields = this.fields.hasValue() ? this.fields.value().data : [];

    return fields
      .filter((field) => field.asset_type_id === null || field.asset_type_id === typeId)
      .map((field) => {
        const choice = saved[field.key];

        return field.type === 'select' &&
          typeof choice === 'string' &&
          !field.options?.includes(choice)
          ? { ...field, options: [...(field.options ?? []), choice] }
          : field;
      });
  });

  constructor() {
    effect(() => this.syncCustomFields(this.form().controls.custom_fields, this.activeFields()));
  }

  protected invalid(field: string): boolean {
    const control = this.form().get(field);

    return !!control && control.touched && control.invalid;
  }

  /**
   * One control per field of the chosen type. Controls of fields both types share keep what was typed; new ones
   * start from the saved value.
   */
  private syncCustomFields(
    group: FormRecord<FormControl<CustomValue>>,
    fields: CustomFieldResource[],
  ): void {
    const saved = untracked(this.saved);
    const disabled = untracked(this.readOnly);
    const keys = new Set(fields.map((field) => field.key));

    for (const key of Object.keys(group.controls)) {
      if (!keys.has(key)) {
        group.removeControl(key);
      }
    }

    for (const field of fields) {
      if (!group.contains(field.key)) {
        const value = saved[field.key] ?? (field.type === 'checkbox' ? false : null);

        group.addControl(
          field.key,
          new FormControl<CustomValue>({ value, disabled }, [
            ...(field.required ? [Validators.required] : []),
            ...(field.type === 'text' ? [Validators.maxLength(255)] : []),
          ]),
        );
      }
    }
  }
}
