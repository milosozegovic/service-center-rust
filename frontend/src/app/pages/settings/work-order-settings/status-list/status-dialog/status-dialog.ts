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
import { toSignal } from '@angular/core/rxjs-interop';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Dialog } from 'primeng/dialog';
import { InputText } from 'primeng/inputtext';
import { RadioButton } from 'primeng/radiobutton';
import { Select } from 'primeng/select';
import { startWith } from 'rxjs';
import { StatusColor, WorkOrderStatusResource, WorkStage } from '../../../../../core/api/api';
import { applyValidationErrors } from '../../../../../core/http/validation-errors';
import { FieldError } from '../../../../../shared/field-error/field-error';
import { StatusTag } from '../../../../../shared/status-tag/status-tag';
import { SettingsService } from '../../../settings-service';

const STAGES: WorkStage[] = [
  'received',
  'in_progress',
  'waiting_for_parts',
  'waiting_for_client',
  'done',
  'picked_up',
  'cancelled',
];

const COLORS: StatusColor[] = [
  'sky',
  'violet',
  'amber',
  'orange',
  'emerald',
  'teal',
  'red',
  'slate',
];

/** Adds a status (`status` set to null) or edits one: its name, stage and color, with a preview of its tag. */
@Component({
  selector: 'app-status-dialog',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    Dialog,
    InputText,
    RadioButton,
    Select,
    FieldError,
    StatusTag,
  ],
  templateUrl: './status-dialog.html',
})
export class StatusDialog {
  private readonly settings = inject(SettingsService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly status = model<WorkOrderStatusResource | null | undefined>(undefined);
  readonly saved = output<WorkOrderStatusResource>();

  protected readonly visible = computed(() => this.status() !== undefined);
  protected readonly saving = signal(false);
  protected readonly colors = COLORS;
  protected readonly stageOptions = STAGES.map((stage) => ({
    value: stage,
    name: this.transloco.translate(`settings.statuses.stages.${stage}.name`),
    hint: this.transloco.translate(`settings.statuses.stages.${stage}.hint`),
  }));

  protected readonly form = inject(NonNullableFormBuilder).group({
    name: ['', [Validators.required, Validators.maxLength(100)]],
    stage: ['in_progress' as WorkStage, Validators.required],
    color: ['sky' as StatusColor, Validators.required],
  });

  private readonly value = toSignal(
    this.form.valueChanges.pipe(startWith(this.form.getRawValue())),
    { initialValue: this.form.getRawValue() },
  );

  protected readonly preview = computed(() => {
    const { name, color } = { ...this.form.getRawValue(), ...this.value() };

    return {
      name: name?.trim() || this.transloco.translate('settings.statuses.namePlaceholder'),
      color: color ?? 'sky',
    };
  });

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.status() !== undefined) {
        untracked(() => this.fill());
      }
    });
  }

  private fill(): void {
    const status = this.status();

    this.saving.set(false);
    this.form.reset({
      name: status?.name ?? '',
      stage: status?.stage ?? 'in_progress',
      color: status?.color ?? 'sky',
    });
  }

  protected close(): void {
    this.status.set(undefined);
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const status = this.status();

    this.saving.set(true);

    this.settings
      .saveStatus(status?.id, { ...this.form.getRawValue(), archived: status?.archived ?? false })
      .subscribe({
        next: (saved) => {
          this.saved.emit(saved);
          this.messages.add({
            severity: 'success',
            summary: this.transloco.translate('settings.statuses.saved'),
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
