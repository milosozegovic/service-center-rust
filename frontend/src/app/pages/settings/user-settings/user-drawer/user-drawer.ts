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
import {
  AbstractControl,
  NonNullableFormBuilder,
  ReactiveFormsModule,
  ValidationErrors,
  Validators,
} from '@angular/forms';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Button } from 'primeng/button';
import { Checkbox } from 'primeng/checkbox';
import { Drawer } from 'primeng/drawer';
import { InputText } from 'primeng/inputtext';
import { Message } from 'primeng/message';
import { Password } from 'primeng/password';
import { RadioButton } from 'primeng/radiobutton';
import { Role, UserAccountResource } from '../../../../core/api/api';
import { AuthService } from '../../../../core/auth/auth-service';
import { applyValidationErrors } from '../../../../core/http/validation-errors';
import { FieldError } from '../../../../shared/field-error/field-error';
import { SettingsService } from '../../settings-service';

const ROLES: Role[] = ['owner', 'manager', 'front_desk', 'technician', 'accountant'];

/**
 * Adds a user (`user` set to null) or edits one: name, username and/or email, role, a new password, and whether they
 * can sign in. Your own password and active state aren't changed here (PHP log 017).
 */
@Component({
  selector: 'app-user-drawer',
  imports: [
    ReactiveFormsModule,
    TranslocoDirective,
    Button,
    Checkbox,
    Drawer,
    InputText,
    Message,
    Password,
    RadioButton,
    FieldError,
  ],
  templateUrl: './user-drawer.html',
})
export class UserDrawer {
  private readonly settings = inject(SettingsService);
  private readonly messages = inject(MessageService);
  private readonly transloco = inject(TranslocoService);
  private readonly me = inject(AuthService).user;

  readonly user = model<UserAccountResource | null | undefined>(undefined);
  readonly saved = output<UserAccountResource>();

  protected readonly visible = computed(() => this.user() !== undefined);
  protected readonly isSelf = computed(() => {
    const user = this.user();

    return !!user && user.id === this.me()?.id;
  });
  protected readonly saving = signal(false);
  protected readonly roles = ROLES;

  protected readonly form = inject(NonNullableFormBuilder).group(
    {
      name: ['', [Validators.required, Validators.maxLength(255)]],
      username: ['', [Validators.maxLength(50), Validators.pattern(/^[A-Za-z0-9_-]*$/)]],
      email: ['', [Validators.email, Validators.maxLength(255)]],
      role: ['technician' as Role, Validators.required],
      password: ['', Validators.minLength(8)],
      active: [true],
    },
    { validators: usernameOrEmail },
  );

  private readonly formState = toSignal(this.form.events);

  constructor() {
    // filled as soon as it opens, not after the opening animation, so nothing typed meanwhile is lost
    effect(() => {
      if (this.user() !== undefined) {
        untracked(() => this.fill());
      }
    });
  }

  private fill(): void {
    const user = this.user();
    const password = this.form.controls.password;

    this.saving.set(false);
    this.form.reset({
      name: user?.name ?? '',
      username: user?.username ?? '',
      email: user?.email ?? '',
      role: user?.role ?? 'technician',
      password: '',
      active: user?.active ?? true,
    });

    // a new user needs a password; for an existing one it's optional and replaces theirs
    password.setValidators(
      user ? [Validators.minLength(8)] : [Validators.required, Validators.minLength(8)],
    );
    password.updateValueAndValidity();

    if (this.isSelf()) {
      this.form.controls.active.disable();
    } else {
      this.form.controls.active.enable();
    }
  }

  protected close(): void {
    this.user.set(undefined);
  }

  protected invalid(field: string): boolean {
    this.formState();
    const control = this.form.get(field);

    return !!control && control.touched && control.invalid;
  }

  protected loginMissing(): boolean {
    this.formState();

    return (
      this.form.hasError('login') &&
      (this.form.controls.username.touched || this.form.controls.email.touched)
    );
  }

  protected save(): void {
    if (this.form.invalid) {
      this.form.markAllAsTouched();
      return;
    }

    const user = this.user();
    const { active, ...value } = this.form.getRawValue();

    this.saving.set(true);

    this.settings
      .saveUser(user?.id, {
        ...value,
        username: value.username || null,
        email: value.email || null,
        ...(user ? { active } : {}),
      })
      .subscribe({
        next: (saved) => {
          this.saved.emit(saved);
          this.messages.add({
            severity: 'success',
            summary: this.transloco.translate('settings.users.saved'),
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

/** A user signs in with a username or an email, so at least one is needed. */
function usernameOrEmail(group: AbstractControl): ValidationErrors | null {
  return group.get('username')?.value || group.get('email')?.value ? null : { login: true };
}
