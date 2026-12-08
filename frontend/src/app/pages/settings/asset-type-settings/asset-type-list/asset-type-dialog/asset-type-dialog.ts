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
import { AssetTypeResource } from '../../../../../core/api/api';
import { applyValidationErrors } from '../../../../../core/http/validation-errors';
import { FieldError } from '../../../../../shared/field-error/field-error';
import { SettingsService } from '../../../settings-service';

/** Adds a tool type (`type` set to null) or renames one. */
@Component({
  selector: 'app-asset-type-dialog',
  imports: [ReactiveFormsModule, TranslocoDirective, Button, Dialog, InputText, FieldError],
  templateUrl: './asset-type-dialog.html',
})
export class AssetTypeDialog {
  private readonly settings = inject(SettingsService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);

  readonly type = model<AssetTypeResource | null | undefined>(undefined);
  readonly saved = output<AssetTypeResource>();

  protected readonly visible = computed(() => this.type() !== undefined);
  protected readonly saving = signal(false);
  protected readonly form = inject(NonNullableFormBuilder).group({
    name: ['', [Validators.required, Validators.maxLength(100)]],
  });

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.type() !== undefined) {
        untracked(() => this.fill());
      }
    });
  }

  private fill(): void {
    this.saving.set(false);
    this.form.reset({ name: this.type()?.name ?? '' });
  }

  protected close(): void {
    this.type.set(undefined);
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const type = this.type();

    this.saving.set(true);

    this.settings
      .saveAssetType(type?.id, { ...this.form.getRawValue(), archived: type?.archived ?? false })
      .subscribe({
        next: (saved) => {
          this.saved.emit(saved);
          this.messages.add({
            severity: 'success',
            summary: this.transloco.translate('settings.assetTypes.saved'),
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
