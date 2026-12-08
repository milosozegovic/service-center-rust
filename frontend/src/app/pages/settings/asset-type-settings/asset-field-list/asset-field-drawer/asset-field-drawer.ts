import {
  Component,
  computed,
  effect,
  inject,
  input,
  model,
  output,
  signal,
  untracked,
} from '@angular/core';
import { takeUntilDestroyed, toSignal } from '@angular/core/rxjs-interop';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { Drawer } from 'primeng/drawer';
import { InputText } from 'primeng/inputtext';
import { Select } from 'primeng/select';
import { Textarea } from 'primeng/textarea';
import { startWith } from 'rxjs';
import {
  AssetTypeResource,
  CustomFieldResource,
  CustomFieldType,
} from '../../../../../core/api/api';
import { applyValidationErrors } from '../../../../../core/http/validation-errors';
import { FieldError } from '../../../../../shared/field-error/field-error';
import { injectLabel } from '../../../../../shared/label-pipe';
import { SettingsService } from '../../../settings-service';

const TYPES: CustomFieldType[] = ['text', 'number', 'date', 'select', 'checkbox'];

/** The types whose values are worth searching by; a date or a checkbox isn't. */
const SEARCHABLE: CustomFieldType[] = ['text', 'number', 'select'];

/**
 * Adds a custom field (`field` set to null) or edits one. The type is chosen once: values already entered might not
 * fit another (PHP log 017). A select's choices are typed one per line.
 */
@Component({
  selector: 'app-asset-field-drawer',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    Checkbox,
    Drawer,
    InputText,
    Select,
    Textarea,
    FieldError,
  ],
  templateUrl: './asset-field-drawer.html',
})
export class AssetFieldDrawer {
  private readonly settings = inject(SettingsService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);
  private readonly label = injectLabel();

  readonly field = model<CustomFieldResource | null | undefined>(undefined);
  /** Every tool type, archived ones included. */
  readonly types = input.required<AssetTypeResource[]>();
  readonly saved = output<CustomFieldResource>();

  protected readonly visible = computed(() => this.field() !== undefined);
  protected readonly saving = signal(false);

  protected readonly typeOptions = TYPES.map((type) => ({
    value: type,
    label: this.transloco.translate(`settings.fields.types.${type}`),
  }));

  /** Active types, plus the field's own if it was archived since. */
  protected readonly appliesToOptions = computed(() => [
    { value: null, label: this.transloco.translate('settings.fields.allTypes') },
    ...this.types()
      .filter((type) => !type.archived || type.id === this.field()?.asset_type_id)
      .map((type) => ({ value: type.id as number | null, label: this.label(type.name) })),
  ]);

  protected readonly form = inject(NonNullableFormBuilder).group({
    label: ['', [Validators.required, Validators.maxLength(100)]],
    type: ['text' as CustomFieldType, Validators.required],
    options: [''],
    asset_type_id: [null as number | null],
    required: [false],
    searchable: [false],
  });

  private readonly type = toSignal(
    this.form.controls.type.valueChanges.pipe(startWith(this.form.controls.type.value)),
    { initialValue: this.form.controls.type.value },
  );

  protected readonly isSelect = computed(() => this.type() === 'select');
  protected readonly canSearch = computed(() => SEARCHABLE.includes(this.type()));

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.field() !== undefined) {
        untracked(() => this.fill());
      }
    });

    // a select needs its choices; the other types have none
    this.form.controls.type.valueChanges.pipe(takeUntilDestroyed()).subscribe((type) => {
      const options = this.form.controls.options;

      options.setValidators(type === 'select' ? [Validators.required] : []);
      options.updateValueAndValidity();
    });
  }

  private fill(): void {
    const field = this.field();

    this.saving.set(false);
    this.form.reset({
      label: field?.label ?? '',
      type: field?.type ?? 'text',
      options: (field?.options ?? []).join('\n'),
      asset_type_id: field?.asset_type_id ?? null,
      required: field?.required ?? false,
      searchable: field?.searchable ?? false,
    });

    if (field) {
      this.form.controls.type.disable();
    } else {
      this.form.controls.type.enable();
    }
  }

  protected close(): void {
    this.field.set(undefined);
  }

  protected invalid(name: 'label' | 'options'): boolean {
    const control = this.form.controls[name];

    return control.touched && control.invalid;
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const field = this.field();
    const value = this.form.getRawValue();
    const options = value.options
      .split('\n')
      .map((option) => option.trim())
      .filter(Boolean);

    this.saving.set(true);

    this.settings
      .saveAssetField(field?.id, {
        ...value,
        options: value.type === 'select' ? options : [],
        searchable: this.canSearch() && value.searchable,
        archived: field?.archived ?? false,
      })
      .subscribe({
        next: (saved) => {
          this.saved.emit(saved);
          this.messages.add({
            severity: 'success',
            summary: this.transloco.translate('settings.fields.saved'),
          });
          this.close();
        },
        error: (error: unknown) => {
          this.saving.set(false);
          applyValidationErrors(this.form, error, this.optionErrors(error));
        },
      });
  }

  /** Laravel reports a bad choice as options.N; they're all one textarea here. */
  private optionErrors(error: unknown) {
    const fields = (error as { error?: { errors?: Record<string, unknown> } })?.error?.errors ?? {};

    return Object.fromEntries(
      Object.keys(fields)
        .filter((key) => key.startsWith('options.'))
        .map((key) => [key, this.form.controls.options]),
    );
  }
}
