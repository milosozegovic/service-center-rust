import { HttpErrorResponse } from '@angular/common/http';
import { FormControl, FormGroup } from '@angular/forms';
import { describe, expect, it } from 'vitest';
import { applyValidationErrors, digits, firstValidationMessage } from './validation-errors';

const invalid = (errors: Record<string, string[]>) =>
  new HttpErrorResponse({ status: 422, error: { message: 'Invalid', errors } });

describe('applyValidationErrors', () => {
  it('puts the first message of each field on its control, touched', () => {
    const form = new FormGroup({ name: new FormControl(''), phone: new FormControl('') });

    const applied = applyValidationErrors(
      form,
      invalid({ name: ['Поље назив је обавезно.', 'друга порука'] }),
    );

    expect(applied).toBe(true);
    expect(form.controls.name.errors).toEqual({ server: 'Поље назив је обавезно.' });
    expect(form.controls.name.touched).toBe(true);
    expect(form.controls.phone.errors).toBeNull();
  });

  it('uses controls kept outside the form for the fields given', () => {
    const owner = new FormControl(null);

    applyValidationErrors(new FormGroup({}), invalid({ client_id: ['Изаберите клијента.'] }), {
      client_id: owner,
    });

    expect(owner.errors).toEqual({ server: 'Изаберите клијента.' });
  });

  it('leaves other errors to the caller', () => {
    expect(applyValidationErrors(new FormGroup({}), new HttpErrorResponse({ status: 500 }))).toBe(
      false,
    );
    expect(applyValidationErrors(new FormGroup({}), new Error('network'))).toBe(false);
  });
});

describe('digits', () => {
  it('accepts exactly that many digits, or nothing', () => {
    const jib = new FormControl('', digits(13));

    for (const [value, valid] of [
      ['', true],
      ['4400000000001', true],
      ['440000000000', false],
      ['44000000000012', false],
      ['440000000000a', false],
    ] as const) {
      jib.setValue(value);
      expect(jib.valid, value).toBe(valid);
    }
  });
});

describe('firstValidationMessage', () => {
  it('gives the first message for an action without a form', () => {
    expect(
      firstValidationMessage(invalid({ item: ['Артикал још има стање.'], other: ['x'] })),
    ).toBe('Артикал још има стање.');
    expect(firstValidationMessage(new HttpErrorResponse({ status: 403 }))).toBeNull();
  });
});
