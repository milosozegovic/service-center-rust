import { Component, computed, effect, inject, input, signal } from '@angular/core';
import { ReactiveFormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { ConfirmationService, MessageService } from 'primeng/api';
import { Button, ButtonDirective } from 'primeng/button';
import { Message } from 'primeng/message';
import { Skeleton } from 'primeng/skeleton';
import { AuthService } from '../../../core/auth/auth-service';
import { ClientService } from '../../../core/clients/client-service';
import { applyValidationErrors } from '../../../core/http/validation-errors';
import {
  ClientFields,
  clientFormValue,
  createClientForm,
} from '../../../shared/client-fields/client-fields';
import { ClientAssets } from './client-assets/client-assets';

/** Adding a client (/clients/new) and viewing or editing one (/clients/:id). */
@Component({
  selector: 'app-client-form',
  imports: [
    ReactiveFormsModule,
    RouterLink,
    TranslocoDirective,
    Button,
    ButtonDirective,
    Message,
    Skeleton,
    ClientFields,
    ClientAssets,
  ],
  templateUrl: './client-form.html',
})
export class ClientForm {
  private readonly clients = inject(ClientService);
  private readonly router = inject(Router);
  private readonly messages = inject(MessageService);
  private readonly confirmation = inject(ConfirmationService);
  private readonly transloco = inject(TranslocoService);
  protected readonly auth = inject(AuthService);

  /** Route parameter; not set on /clients/new. */
  readonly id = input<number | undefined, string | undefined>(undefined, {
    transform: (value) => (value === undefined ? undefined : Number(value)),
  });

  protected readonly client = this.clients.get(() => this.id());
  protected readonly loaded = computed(() =>
    this.client.hasValue() ? this.client.value()?.data : undefined,
  );
  protected readonly isNew = computed(() => this.id() === undefined);
  protected readonly canSave = computed(() =>
    this.auth.can(this.isNew() ? 'clients.create' : 'clients.update'),
  );
  protected readonly canArchive = computed(() => !this.isNew() && this.auth.can('clients.delete'));
  protected readonly saving = signal(false);
  protected readonly listParams = this.clients.listParams;

  protected readonly form = createClientForm();

  constructor() {
    effect(() => {
      const client = this.loaded();

      if (client) {
        this.form.reset(clientFormValue(client));
      }
    });

    effect(() => {
      if (this.canSave()) {
        this.form.enable();
      } else {
        this.form.disable();
      }
    });

    // the error interceptor has already said what went wrong (e.g. the client doesn't exist)
    effect(() => {
      if (this.client.error()) {
        void this.router.navigate(['/clients'], { queryParams: this.listParams() });
      }
    });
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const id = this.id();
    const value = this.form.getRawValue();
    const request = id === undefined ? this.clients.create(value) : this.clients.update(id, value);

    this.saving.set(true);

    request.subscribe({
      next: () => this.done('clients.form.saved'),
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error);
      },
    });
  }

  protected archive(): void {
    const id = this.id();
    const t = (key: string, params?: object) => this.transloco.translate(key, params);

    if (id === undefined) {
      return;
    }

    this.confirmation.confirm({
      header: t('clients.form.archiveTitle'),
      message: t('clients.form.archiveConfirm', { name: this.loaded()?.name }),
      icon: 'pi pi-exclamation-triangle',
      acceptLabel: t('clients.form.archive'),
      rejectLabel: t('common.cancel'),
      acceptButtonProps: { severity: 'danger' },
      rejectButtonProps: { severity: 'secondary', text: true },
      accept: () => this.clients.archive(id).subscribe(() => this.done('clients.form.archived')),
    });
  }

  private done(message: string): void {
    this.messages.add({ severity: 'success', summary: this.transloco.translate(message) });
    void this.router.navigate(['/clients'], { queryParams: this.listParams() });
  }
}
