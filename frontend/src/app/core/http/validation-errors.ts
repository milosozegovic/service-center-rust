import { HttpErrorResponse } from '@angular/common/http';
import { AbstractControl, FormGroup, ValidationErrors, ValidatorFn } from '@angular/forms';
import { ValidationError } from '../api/api';

/**
 * Puts the messages of Laravel's 422 response on the form's controls, where FieldError shows them. `others` maps
 * fields whose control lives outside the form, e.g. `{ client_id: ownerControl }`. Returns false when the error isn't
 * a validation error.
 */
export function applyValidationErrors(
  form: FormGroup,
  error: unknown,
  others: Record<string, AbstractControl> = {},
): boolean {
  if (!(error instanceof HttpErrorResponse) || error.status !== 422) {
    return false;
  }

  const { errors } = error.error as ValidationError;

  for (const [field, fieldMessages] of Object.entries(errors)) {
    const control = others[field] ?? form.get(field);

    control?.setErrors({ ...control.errors, server: fieldMessages[0] });
    control?.markAsTouched();
  }

  return true;
}

/** Exactly `count` digits, or empty. */
export function digits(count: number): ValidatorFn {
  return (control: AbstractControl): ValidationErrors | null => {
    const value = control.value as string | null;

    return !value || new RegExp(`^\\d{${count}}$`).test(value) ? null : { digits: { count } };
  };
}

/** The first message of Laravel's 422 response, for an action without a form, e.g. archiving from a list. */
export function firstValidationMessage(error: unknown): string | null {
  if (!(error instanceof HttpErrorResponse) || error.status !== 422) {
    return null;
  }

  const { errors } = error.error as ValidationError;

  return Object.values(errors)[0]?.[0] ?? null;
}
