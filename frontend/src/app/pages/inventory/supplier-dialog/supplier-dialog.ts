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
import { Textarea } from 'primeng/textarea';
import { SupplierResource } from '../../../core/api/api';
import { applyValidationErrors } from '../../../core/http/validation-errors';
import { FieldError } from '../../../shared/field-error/field-error';
import { InventoryService, SupplierInput } from '../inventory-service';

/**
 * Adds a supplier (`supplier` set to null) or edits, archives or restores one; open while `supplier` isn't undefined.
 * `name` fills in a new supplier's name, e.g. what was typed in a picker.
 */
@Component({
  selector: 'app-supplier-dialog',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    Dialog,
    InputText,
    Textarea,
    FieldError,
  ],
  templateUrl: './supplier-dialog.html',
})
export class SupplierDialog {
  private readonly inventory = inject(InventoryService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly supplier = model<SupplierResource | null | undefined>(undefined);
  readonly saved = output<SupplierResource>();

  protected readonly visible = computed(() => this.supplier() !== undefined);
  protected readonly saving = signal(false);
  protected readonly form = inject(NonNullableFormBuilder).group({
    name: ['', [Validators.required, Validators.maxLength(255)]],
    phone: ['', Validators.maxLength(50)],
    email: ['', [Validators.email, Validators.maxLength(255)]],
    notes: ['', Validators.maxLength(2000)],
  });

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.supplier() !== undefined) {
        untracked(() => this.fill());
      }
    });
  }

  private fill(): void {
    const supplier = this.supplier();

    this.saving.set(false);
    this.form.reset({
      name: supplier?.name ?? '',
      phone: supplier?.phone ?? '',
      email: supplier?.email ?? '',
      notes: supplier?.notes ?? '',
    });
  }

  protected close(): void {
    this.supplier.set(undefined);
  }

  protected invalid(field: 'name' | 'phone' | 'email' | 'notes'): boolean {
    const control = this.form.controls[field];

    return control.touched && control.invalid;
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const supplier = this.supplier();
    const value = this.form.getRawValue();

    this.send(
      supplier ? { ...value, archived: supplier.archived } : value,
      'inventory.supplier.saved',
    );
  }

  protected setArchived(archived: boolean): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    this.send(
      { ...this.form.getRawValue(), archived },
      archived ? 'inventory.supplier.archived' : 'inventory.supplier.restored',
    );
  }

  private send(value: SupplierInput & { archived?: boolean }, done: string): void {
    this.saving.set(true);

    this.inventory.saveSupplier(this.supplier()?.id, value).subscribe({
      next: (saved) => {
        this.saved.emit(saved);
        this.messages.add({ severity: 'success', summary: this.transloco.translate(done) });
        this.close();
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }
}
