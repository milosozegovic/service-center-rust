import { Component, inject, input, model, output, signal } from '@angular/core';
import { ReactiveFormsModule } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Drawer } from 'primeng/drawer';
import { ClientResource } from '../../core/api/api';
import { ClientService } from '../../core/clients/client-service';
import { applyValidationErrors } from '../../core/http/validation-errors';
import { ClientFields, createClientForm } from '../client-fields/client-fields';

/**
 * Adds a client without leaving the page, e.g. while picking a tool's owner. Emits the new client; the drawer is
 * attached to <body>, so its form is never nested inside the caller's form.
 */
@Component({
  selector: 'app-client-drawer',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Drawer, ClientFields],
  templateUrl: './client-drawer.html',
})
export class ClientDrawer {
  private readonly clients = inject(ClientService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly visible = model(false);
  /** Fills in the name when the drawer opens, e.g. with what was typed into a search. */
  readonly name = input('');
  readonly created = output<ClientResource>();

  protected readonly form = createClientForm();
  protected readonly saving = signal(false);

  protected opened(): void {
    this.form.reset({ name: this.name().trim() });
    this.saving.set(false);
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    this.saving.set(true);

    this.clients.create(this.form.getRawValue()).subscribe({
      next: (client) => {
        this.messages.add({
          severity: 'success',
          summary: this.transloco.translate('clients.form.saved'),
        });
        this.created.emit(client);
        this.visible.set(false);
      },
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }
}
