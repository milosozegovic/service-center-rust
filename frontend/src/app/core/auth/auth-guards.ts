import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';
import { Permission } from '../api/api';
import { AuthService } from './auth-service';

/** Everything except the login page needs a signed-in user; the original URL is kept for after login. */
export const authGuard: CanActivateFn = (_route, state) =>
  inject(AuthService).isLoggedIn() ||
  inject(Router).createUrlTree(['/login'], { queryParams: { returnUrl: state.url } });

export const guestGuard: CanActivateFn = () =>
  !inject(AuthService).isLoggedIn() || inject(Router).createUrlTree(['/']);

/** Lets in users with any of the permissions. */
export const permissionGuard =
  (...permissions: Permission[]): CanActivateFn =>
  () => {
    const auth = inject(AuthService);

    return (
      permissions.some((permission) => auth.can(permission)) || inject(Router).createUrlTree(['/'])
    );
  };
