import {
  Component,
  computed,
  effect,
  inject,
  model,
  output,
  signal,
  untracked,
} from '@angular/core';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Dialog } from 'primeng/dialog';
import { InputText } from 'primeng/inputtext';
import { LocationResource } from '../../../../core/api/api';
import { applyValidationErrors } from '../../../../core/http/validation-errors';
import { LocationService } from '../../../../core/locations/location-service';
import { FieldError } from '../../../../shared/field-error/field-error';

/** Adds a location (`location` set to null) or edits one; open while `location` isn't undefined. */
@Component({
  selector: 'app-location-dialog',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Dialog, InputText, FieldError],
  templateUrl: './location-dialog.html',
})
export class LocationDialog {
  private readonly locations = inject(LocationService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly location = model<LocationResource | null | undefined>(undefined);
  readonly saved = output<LocationResource>();

  protected readonly visible = computed(() => this.location() !== undefined);
  protected readonly saving = signal(false);
  protected readonly form = inject(NonNullableFormBuilder).group({
    name: ['', [Validators.required, Validators.maxLength(100)]],
    address: ['', Validators.maxLength(255)],
    phone: ['', Validators.maxLength(50)],
  });

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.location() !== undefined) {
        untracked(() => this.fill());
      }
    });
  }

  private fill(): void {
    const location = this.location();

    this.saving.set(false);
    this.form.reset({
      name: location?.name ?? '',
      address: location?.address ?? '',
      phone: location?.phone ?? '',
    });
  }

  protected close(): void {
    this.location.set(undefined);
  }

  protected invalid(field: 'name' | 'address' | 'phone'): boolean {
    const control = this.form.controls[field];

    return control.touched && control.invalid;
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const location = this.location();
    const value = this.form.getRawValue();
    const request = location
      ? this.locations.update(location.id, { ...value, archived: location.archived })
      : this.locations.create(value);

    this.saving.set(true);

    request.subscribe({
      next: (saved) => {
        this.saved.emit(saved);
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('settings.locations.saved'),
        });
        this.close();
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }
}
