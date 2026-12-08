import { Component, computed, inject, input, LOCALE_ID } from '@angular/core';
import { FormGroup, ReactiveFormsModule } from '@angular/forms';
import { TranslocoDirective } from '@jsverse/transloco';
import { Checkbox } from 'primeng/checkbox';
import { InputNumber } from 'primeng/inputnumber';
import { InputText } from 'primeng/inputtext';
import { Select } from 'primeng/select';
import { CustomFieldResource } from '../../core/api/api';
import { FieldError } from '../field-error/field-error';
import { injectLabel, LabelPipe } from '../label-pipe';

/** The business's own fields (PHP log 008), one control each in `group`, keyed by the field's key. */
@Component({
  selector: 'app-custom-fields',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Checkbox,
    InputNumber,
    InputText,
    Select,
    FieldError,
    LabelPipe,
  ],
  templateUrl: './custom-fields.html',
})
export class CustomFields {
  private readonly label = injectLabel();

  readonly fields = input.required<CustomFieldResource[]>();
  readonly group = input.required<FormGroup>();
  /** Keeps element ids unique when the fields share a page with another form, e.g. in a drawer. */
  readonly idPrefix = input('');

  protected readonly locale = inject(LOCALE_ID);

  /** A select stores the option as configured, and shows it in the UI's script. */
  protected readonly options = computed(
    () =>
      new Map(
        this.fields().map((field) => [
          field.key,
          (field.options ?? []).map((option) => ({ label: this.label(option), value: option })),
        ]),
      ),
  );

  protected invalid(key: string): boolean {
    const control = this.group().get(key);

    return !!control && control.touched && control.invalid;
  }
}
