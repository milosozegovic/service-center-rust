import { Component, computed, inject, input, output, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { translateSignal, TranslocoDirective } from '@jsverse/transloco';
import { MenuItem } from 'primeng/api';
import { Avatar } from 'primeng/avatar';
import { ButtonDirective } from 'primeng/button';
import { Menu } from 'primeng/menu';
import { Tag } from 'primeng/tag';
import { AuthService } from '../../core/auth/auth-service';
import { BusinessService } from '../../core/business/business-service';
import { APP_CONFIG } from '../../core/config/app-config';
import { ChangePassword } from './change-password/change-password';
import { LanguageSwitcher } from './language-switcher/language-switcher';

@Component({
  selector: 'app-header',
  imports: [
    RouterLink,
    TranslocoDirective,
    Avatar,
    ButtonDirective,
    Menu,
    Tag,
    ChangePassword,
    LanguageSwitcher,
  ],
  templateUrl: './header.html',
})
export class Header {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  protected readonly config = inject(APP_CONFIG);
  protected readonly businessName = inject(BusinessService).name;
  protected readonly user = this.auth.user;
  protected readonly changingPassword = signal(false);

  readonly menuOpen = input(false);
  readonly menuToggle = output();

  protected readonly initials = computed(() => initials(this.user()?.name ?? ''));

  private readonly passwordLabel = translateSignal('layout.header.changePassword');
  private readonly logoutLabel = translateSignal('layout.header.logout');
  protected readonly userActions = computed<MenuItem[]>(() => [
    {
      label: this.passwordLabel(),
      icon: 'pi pi-key',
      command: () => this.changingPassword.set(true),
    },
    { separator: true },
    { label: this.logoutLabel(), icon: 'pi pi-sign-out', command: () => this.logout() },
  ]);

  private logout(): void {
    this.auth.logout().subscribe(() => void this.router.navigateByUrl('/login'));
  }
}

function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((word) => word[0].toUpperCase())
    .join('');
}
