import { DatePipe, Location } from '@angular/common';
import { httpResource } from '@angular/common/http';
import { Component, computed, effect, inject, input, signal } from '@angular/core';
import { takeUntilDestroyed, toSignal } from '@angular/core/rxjs-interop';
import { FormArray, FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button, ButtonDirective } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { InputText } from 'primeng/inputtext';
import { Message } from 'primeng/message';
import { Select } from 'primeng/select';
import { Skeleton } from 'primeng/skeleton';
import { Textarea } from 'primeng/textarea';
import { ApiResponse, WorkOrderResource } from '../../../core/api/api';
import { AuthService } from '../../../core/auth/auth-service';
import { applyValidationErrors } from '../../../core/http/validation-errors';
import { LocationService } from '../../../core/locations/location-service';
import {
  chosenClient,
  ClientOption,
  ClientPicker,
} from '../../../shared/client-picker/client-picker';
import { FieldError } from '../../../shared/field-error/field-error';
import { injectLabel, LabelPipe } from '../../../shared/label-pipe';
import { StatusTag } from '../../../shared/status-tag/status-tag';
import { WorkOrderService } from '../work-order-service';
import { AssetPicker } from './asset-picker/asset-picker';
import { OrderLines } from './order-lines/order-lines';

type AccessoryGroup = FormGroup<{
  description: FormControl<string>;
  serial_number: FormControl<string>;
}>;

/** Intake (/work-orders/new, optionally ?client=&asset=) and the work order's own page (/work-orders/:id). */
@Component({
  selector: 'app-work-order-form',
  imports: [
    DatePipe,
    ReactiveFormsModule,
    RouterLink,
    TranslocoDirective,
    Button,
    ButtonDirective,
    Checkbox,
    InputText,
    Message,
    Select,
    Skeleton,
    Textarea,
    AssetPicker,
    ClientPicker,
    FieldError,
    LabelPipe,
    OrderLines,
    StatusTag,
  ],
  templateUrl: './work-order-form.html',
})
export class WorkOrderForm {
  private readonly orders = inject(WorkOrderService);
  private readonly router = inject(Router);
  private readonly location = inject(Location);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);
  private readonly label = injectLabel();
  protected readonly auth = inject(AuthService);

  /** Whether the app showed a page before this one, which leaving should return to (false on a direct load). */
  private readonly hasPrevious = !!this.router.currentNavigation()?.previousNavigation;

  /** Route parameter; not set on /work-orders/new. */
  readonly id = input<number | undefined, string | undefined>(undefined, { transform: toId });
  /** ?client= and ?asset=: the client and tool, when intake starts from a tool's page. */
  readonly client = input<number | undefined, string | undefined>(undefined, { transform: toId });
  readonly asset = input<number | undefined, string | undefined>(undefined, { transform: toId });

  protected readonly order = this.orders.get(() => this.id());
  protected readonly statuses = this.orders.statuses();
  protected readonly assignees = this.orders.assignees();
  private readonly locations = inject(LocationService).list();
  private readonly presetClient = httpResource<ApiResponse<'clients.show'>>(() => {
    const clientId = this.client();

    return this.id() === undefined && clientId !== undefined
      ? `/api/clients/${clientId}`
      : undefined;
  });

  protected readonly loaded = computed(() =>
    this.order.hasValue() ? this.order.value()?.data : undefined,
  );
  protected readonly isNew = computed(() => this.id() === undefined);
  protected readonly canSave = computed(() =>
    this.auth.can(this.isNew() ? 'work_orders.create' : 'work_orders.update'),
  );
  protected readonly saving = signal(false);
  protected readonly changingStatus = signal(false);

  protected readonly form = new FormGroup({
    // named after the API field, so its validation errors land here; holds the chosen client
    client_id: new FormControl<ClientOption | string | null>(null, chosenClient),
    asset_id: new FormControl<number | null>(null, Validators.required),
    location_id: new FormControl<number | null>(null),
    fault_description: new FormControl('', {
      nonNullable: true,
      validators: [Validators.required, Validators.maxLength(2000)],
    }),
    visible_damage: new FormControl('', {
      nonNullable: true,
      validators: Validators.maxLength(2000),
    }),
    notes: new FormControl('', { nonNullable: true, validators: Validators.maxLength(5000) }),
    under_warranty: new FormControl(false, { nonNullable: true }),
    assigned_to: new FormControl<number | null>(null),
    client_approved: new FormControl(false, { nonNullable: true }),
    accessories: new FormArray<AccessoryGroup>([]),
  });

  /** Saves on change, separately from the form (PHP log 016). */
  protected readonly statusControl = new FormControl<number | null>(null);

  private readonly clientValue = toSignal(this.form.controls.client_id.valueChanges, {
    initialValue: null,
  });
  protected readonly chosen = computed(() => {
    const client = this.clientValue();

    return typeof client === 'object' && client !== null ? client : undefined;
  });

  private readonly formState = toSignal(this.form.events);

  /** Active statuses, plus the work order's own if it was archived since (PHP log 017). */
  protected readonly statusOptions = computed(() =>
    (this.statuses.hasValue() ? this.statuses.value().data : [])
      .filter((status) => !status.archived || status.id === this.loaded()?.status?.id)
      .map((status) => ({ ...status, label: this.label(status.name) })),
  );

  /** Who can be assigned, plus the work order's technician if they were deactivated since. */
  protected readonly assigneeOptions = computed(() => {
    const assignees = this.assignees.hasValue() ? this.assignees.value().data : [];
    const order = this.loaded();

    return order?.assigned_to && !assignees.some((user) => user.id === order.assigned_to)
      ? [...assignees, { id: order.assigned_to, name: order.assignee ?? '' }]
      : assignees;
  });

  private readonly allLocations = computed(() =>
    this.locations.hasValue() ? this.locations.value().data : [],
  );

  /** Active locations, plus the work order's own if it was archived since. */
  protected readonly locationOptions = computed(() =>
    this.allLocations().filter(
      (location) => !location.archived || location.id === this.loaded()?.location_id,
    ),
  );

  /** With one location there's nothing to choose (PHP log 016); intake only offers active ones. */
  protected readonly showLocation = computed(() =>
    this.isNew()
      ? this.allLocations().filter((location) => !location.archived).length > 1
      : this.allLocations().length > 1,
  );

  constructor() {
    // fill the form once per work order: later updates (a status change, a save) mustn't wipe unsaved edits
    let filledFor: number | undefined;

    effect(() => {
      const order = this.loaded();

      if (order && order.id !== filledFor) {
        filledFor = order.id;
        this.fill(order);
      }

      this.statusControl.setValue(order?.status?.id ?? null, { emitEvent: false });
    });

    // intake starts at the first active location, the default the settings describe
    effect(() => {
      const first = this.allLocations().find((location) => !location.archived);
      const control = this.form.controls.location_id;

      if (this.isNew() && first && control.value === null) {
        control.setValue(first.id);
      }
    });

    effect(() => {
      const client = this.presetClient.hasValue() ? this.presetClient.value()?.data : undefined;

      if (client && !this.form.controls.client_id.value) {
        this.form.controls.client_id.setValue({ id: client.id, name: client.name });
        this.form.controls.asset_id.setValue(this.asset() ?? null);
      }
    });

    // another client's tools don't belong to the new one
    let clientId: number | undefined;

    this.form.controls.client_id.valueChanges.pipe(takeUntilDestroyed()).subscribe((client) => {
      const id = typeof client === 'object' && client !== null ? client.id : undefined;

      if (id !== clientId) {
        clientId = id;
        this.form.controls.asset_id.setValue(null);
      }
    });

    effect(() => {
      if (this.canSave()) {
        this.form.enable();
      } else {
        this.form.disable();
      }

      if (!this.isNew() && this.auth.can('work_orders.update')) {
        this.statusControl.enable({ emitEvent: false });
      } else {
        this.statusControl.disable({ emitEvent: false });
      }
    });

    this.statusControl.valueChanges
      .pipe(takeUntilDestroyed())
      .subscribe((statusId) => this.changeStatus(statusId));

    // the error interceptor has already said what went wrong (e.g. the work order doesn't exist)
    effect(() => {
      if (this.order.error()) {
        void this.router.navigate(['/work-orders']);
      }
    });
  }

  protected invalid(field: string): boolean {
    this.formState();
    const control = this.form.get(field);

    return !!control && control.touched && control.invalid;
  }

  protected addAccessory(): void {
    this.form.controls.accessories.push(accessoryGroup());
  }

  protected removeAccessory(index: number): void {
    this.form.controls.accessories.removeAt(index);
    this.form.markAsDirty();
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const { client_id, asset_id, accessories, ...value } = this.form.getRawValue();
    const order = {
      ...value,
      client_id: (client_id as ClientOption).id,
      asset_id: asset_id as number,
      accessories: accessories.map(({ description, serial_number }) => ({
        description,
        serial_number: serial_number || null,
      })),
    };
    const id = this.id();

    this.saving.set(true);

    if (id === undefined) {
      this.orders.create(order).subscribe({
        next: (created) => {
          this.toast('workOrders.form.created', { number: created.number });
          void this.router.navigate(['/work-orders', created.id], { replaceUrl: true });
        },
        error: (error: unknown) => this.failed(error),
      });
    } else {
      this.orders.update(id, order).subscribe({
        next: (updated) => {
          this.order.set({ data: updated });
          this.form.markAsPristine();
          this.saving.set(false);
          this.toast('workOrders.form.saved');
        },
        error: (error: unknown) => this.failed(error),
      });
    }
  }

  /** After a line or the diagnostic fee changed: the new totals, without touching unsaved edits in the form. */
  protected updated(order: WorkOrderResource): void {
    this.order.set({ data: order });
  }

  /** Back to where the work order was opened from, or the list. */
  protected leave(): void {
    if (this.hasPrevious) {
      this.location.back();
    } else {
      void this.router.navigate(['/work-orders'], { queryParams: this.orders.listParams() });
    }
  }

  private changeStatus(statusId: number | null): void {
    const order = this.loaded();

    if (!order || statusId === null || statusId === order.status?.id) {
      return;
    }

    this.changingStatus.set(true);

    this.orders.changeStatus(order.id, statusId).subscribe({
      next: (updated) => {
        this.order.set({ data: updated });
        this.changingStatus.set(false);
        this.toast('workOrders.form.statusChanged', {
          status: this.label(updated.status?.name),
        });
      },
      error: () => {
        this.changingStatus.set(false);
        this.statusControl.setValue(order.status?.id ?? null, { emitEvent: false });
      },
    });
  }

  private fill(order: WorkOrderResource): void {
    const accessories = order.accessories ?? [];

    this.form.controls.accessories.clear();
    accessories.forEach(() => this.form.controls.accessories.push(accessoryGroup()));

    this.form.reset({
      client_id: order.client ? { id: order.client.id, name: order.client.name } : null,
      asset_id: order.asset_id,
      location_id: order.location_id,
      fault_description: order.fault_description,
      visible_damage: order.visible_damage ?? '',
      notes: order.notes ?? '',
      under_warranty: order.under_warranty,
      assigned_to: order.assigned_to,
      client_approved: order.client_approved_at !== null,
      accessories: accessories.map((accessory) => ({
        description: accessory.description,
        serial_number: accessory.serial_number ?? '',
      })),
    });
  }

  private failed(error: unknown): void {
    this.saving.set(false);
    applyValidationErrors(this.form, error);
  }

  private toast(key: string, params?: object): void {
    this.messages.add({ severity: 'success', summary: this.transloco.translate(key, params) });
  }
}

function toId(value: string | undefined): number | undefined {
  return value === undefined ? undefined : Number(value);
}

function accessoryGroup(): AccessoryGroup {
  return new FormGroup({
    description: new FormControl('', {
      nonNullable: true,
      validators: [Validators.required, Validators.maxLength(255)],
    }),
    serial_number: new FormControl('', {
      nonNullable: true,
      validators: Validators.maxLength(100),
    }),
  });
}
