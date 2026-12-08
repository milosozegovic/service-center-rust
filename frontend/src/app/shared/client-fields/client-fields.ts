import { Component, inject, input } from '@angular/core';
import { takeUntilDestroyed, toObservable, toSignal } from '@angular/core/rxjs-interop';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective } from '@jsverse/transloco';
import { InputText } from 'primeng/inputtext';
import { RadioButton } from 'primeng/radiobutton';
import { Textarea } from 'primeng/textarea';
import { filter, map, startWith, switchMap } from 'rxjs';
import { ClientResource, ClientType } from '../../core/api/api';
import { digits } from '../../core/http/validation-errors';
import { FieldError } from '../field-error/field-error';

/** The client's controls, validated as Laravel's ClientRequest does. Call it in an injection context. */
export function createClientForm() {
  return inject(NonNullableFormBuilder).group({
    type: ['person' as ClientType],
    name: ['', [Validators.required, Validators.maxLength(255)]],
    phone: ['', Validators.maxLength(50)],
    email: ['', [Validators.email, Validators.maxLength(255)]],
    address: ['', Validators.maxLength(255)],
    postal_code: ['', Validators.maxLength(20)],
    city: ['', Validators.maxLength(100)],
    // JIB and PDV number (PHP log 014)
    tax_number: ['', digits(13)],
    vat_number: ['', digits(12)],
    notes: ['', Validators.maxLength(5000)],
  });
}

export type ClientFormGroup = ReturnType<typeof createClientForm>;

export function clientFormValue(client: ClientResource) {
  return {
    type: client.type,
    name: client.name,
    phone: client.phone ?? '',
    email: client.email ?? '',
    address: client.address ?? '',
    postal_code: client.postal_code ?? '',
    city: client.city ?? '',
    tax_number: client.tax_number ?? '',
    vat_number: client.vat_number ?? '',
    notes: client.notes ?? '',
  };
}

/** A client's fields, for the client page and the new-client drawer. */
@Component({
  selector: 'app-client-fields',
  imports: [ReactiveFormsModule, TranslocoDirective, InputText, RadioButton, Textarea, FieldError],
  templateUrl: './client-fields.html',
})
export class ClientFields {
  readonly form = input.required<ClientFormGroup>();
  /** Keeps element ids unique when the fields share a page with another form, e.g. in a drawer. */
  readonly idPrefix = input('');

  protected readonly clientTypes: ClientType[] = ['person', 'company'];

  private readonly type$ = toObservable(this.form).pipe(
    switchMap((form) =>
      form.controls.type.valueChanges.pipe(
        startWith(form.controls.type.value),
        map((type) => ({ form, type })),
      ),
    ),
  );

  protected readonly isCompany = toSignal(this.type$.pipe(map(({ type }) => type === 'company')), {
    initialValue: false,
  });

  constructor() {
    // only companies have them, and hidden fields mustn't block saving
    this.type$
      .pipe(
        filter(({ type }) => type === 'person'),
        takeUntilDestroyed(),
      )
      .subscribe(({ form }) => form.patchValue({ tax_number: '', vat_number: '' }));
  }

  protected invalid(field: string): boolean {
    const control = this.form().get(field);

    return !!control && control.touched && control.invalid;
  }
}
