import { DatePipe, Location } from '@angular/common';
import { httpResource } from '@angular/common/http';
import { Component, computed, effect, inject, input, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { FormControl, ReactiveFormsModule } from '@angular/forms';
import { Router } from '@angular/router';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { ConfirmationService, MessageService } from 'primeng/api';
import { Button, ButtonDirective } from 'primeng/button';
import { Message } from 'primeng/message';
import { Skeleton } from 'primeng/skeleton';
import { ApiResponse } from '../../../core/api/api';
import { AuthService } from '../../../core/auth/auth-service';
import { applyValidationErrors } from '../../../core/http/validation-errors';
import { AssetService } from '../../../core/assets/asset-service';
import { AssetWorkOrders } from './asset-work-orders/asset-work-orders';
import {
  AssetFields,
  assetFormValue,
  createAssetForm,
} from '../../../shared/asset-fields/asset-fields';
import {
  chosenClient,
  ClientOption,
  ClientPicker,
} from '../../../shared/client-picker/client-picker';
import { FieldError } from '../../../shared/field-error/field-error';
import { injectLabel, LabelPipe } from '../../../shared/label-pipe';

/** Adding an asset (/assets/new, optionally ?client=ID) and viewing or editing one (/assets/:id). */
@Component({
  selector: 'app-asset-form',
  imports: [
    DatePipe,
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    ButtonDirective,
    Message,
    Skeleton,
    AssetFields,
    AssetWorkOrders,
    ClientPicker,
    FieldError,
    LabelPipe,
  ],
  templateUrl: './asset-form.html',
})
export class AssetForm {
  private readonly assets = inject(AssetService);
  private readonly router = inject(Router);
  private readonly location = inject(Location);
  private readonly messages = inject(MessageService);
  private readonly confirmation = inject(ConfirmationService);
  private readonly transloco = inject(TranslocoService);
  private readonly label = injectLabel();
  protected readonly auth = inject(AuthService);

  /** Whether the app showed a page before this one, which leaving should return to (false on a direct load). */
  private readonly hasPrevious = !!this.router.currentNavigation()?.previousNavigation;

  /** Route parameter; not set on /assets/new. */
  readonly id = input<number | undefined, string | undefined>(undefined, { transform: toId });
  /** ?client=: the owner, when the asset is added from a client's page. */
  readonly client = input<number | undefined, string | undefined>(undefined, { transform: toId });

  protected readonly asset = this.assets.get(() => this.id());
  private readonly presetClient = httpResource<ApiResponse<'clients.show'>>(() => {
    const clientId = this.client();

    return this.id() === undefined && clientId !== undefined
      ? `/api/clients/${clientId}`
      : undefined;
  });

  protected readonly loaded = computed(() =>
    this.asset.hasValue() ? this.asset.value()?.data : undefined,
  );
  protected readonly isNew = computed(() => this.id() === undefined);
  protected readonly canSave = computed(() =>
    this.auth.can(this.isNew() ? 'assets.create' : 'assets.update'),
  );
  protected readonly canArchive = computed(() => !this.isNew() && this.auth.can('assets.delete'));
  protected readonly saving = signal(false);

  /** The owner, chosen separately from the tool's fields; sent as client_id. */
  protected readonly owner = new FormControl<ClientOption | string | null>(null, chosenClient);
  protected readonly form = createAssetForm();

  private readonly ownerState = toSignal(this.owner.events);
  protected readonly ownerInvalid = computed(() => {
    this.ownerState();

    return this.owner.touched && this.owner.invalid;
  });

  protected readonly title = computed(() => {
    const asset = this.loaded();

    return asset
      ? [asset.brand, asset.model].filter(Boolean).join(' ') || this.label(asset.type?.name)
      : '';
  });

  constructor() {
    effect(() => {
      const asset = this.loaded();

      if (asset) {
        this.form.reset(assetFormValue(asset));
        this.owner.reset(asset.client ?? null);
      }
    });

    effect(() => {
      const client = this.presetClient.hasValue() ? this.presetClient.value()?.data : undefined;

      if (client && !this.owner.value) {
        this.owner.setValue({ id: client.id, name: client.name });
      }
    });

    effect(() => {
      if (this.canSave()) {
        this.form.enable();
        this.owner.enable();
      } else {
        this.form.disable();
        this.owner.disable();
      }
    });

    // the error interceptor has already said what went wrong (e.g. the asset doesn't exist)
    effect(() => {
      if (this.asset.error()) {
        void this.router.navigate(['/assets']);
      }
    });
  }

  protected save(): void {
    if (this.form.invalid || this.owner.invalid) {
      this.form.markAllAsTouched();
      this.owner.markAsTouched();
      return;
    }

    const id = this.id();
    const { asset_type_id, ...value } = this.form.getRawValue();
    const asset = {
      ...value,
      client_id: (this.owner.value as ClientOption).id,
      asset_type_id: asset_type_id as number,
    };
    const request = id === undefined ? this.assets.create(asset) : this.assets.update(id, asset);

    this.saving.set(true);

    request.subscribe({
      next: () => this.done('assets.form.saved'),
      error: (error: unknown) => {
        this.saving.set(false);
        applyValidationErrors(this.form, error, { client_id: this.owner });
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
      header: t('assets.form.archiveTitle'),
      message: t('assets.form.archiveConfirm', { name: this.title() }),
      icon: 'pi pi-exclamation-triangle',
      acceptLabel: t('assets.form.archive'),
      rejectLabel: t('common.cancel'),
      acceptButtonProps: { severity: 'danger' },
      rejectButtonProps: { severity: 'secondary', text: true },
      accept: () => this.assets.archive(id).subscribe(() => this.done('assets.form.archived')),
    });
  }

  /** Back to where the asset was opened from: the client's page or the list. */
  protected leave(): void {
    if (this.hasPrevious) {
      this.location.back();
    } else {
      void this.router.navigate(['/assets'], { queryParams: this.assets.listParams() });
    }
  }

  private done(message: string): void {
    this.messages.add({ severity: 'success', summary: this.transloco.translate(message) });
    this.leave();
  }
}

function toId(value: string | undefined): number | undefined {
  return value === undefined ? undefined : Number(value);
}
