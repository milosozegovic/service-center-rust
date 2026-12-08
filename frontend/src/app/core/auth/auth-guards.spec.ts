import { TestBed } from '@angular/core/testing';
import {
  ActivatedRouteSnapshot,
  CanActivateFn,
  provideRouter,
  Router,
  RouterStateSnapshot,
  UrlTree,
} from '@angular/router';
import { describe, expect, it } from 'vitest';
import { Permission } from '../api/api';
import { APP_CONFIG, AppConfig } from '../config/app-config';
import { authGuard, guestGuard, permissionGuard } from './auth-guards';
import { User } from './user';

function run(guard: CanActivateFn, user: Partial<User> | null, url = '/work-orders/7') {
  TestBed.resetTestingModule();
  TestBed.configureTestingModule({
    providers: [provideRouter([]), { provide: APP_CONFIG, useValue: { user } as AppConfig }],
  });

  const result = TestBed.runInInjectionContext(() =>
    guard({} as ActivatedRouteSnapshot, { url } as RouterStateSnapshot),
  );

  return result instanceof UrlTree ? TestBed.inject(Router).serializeUrl(result) : result;
}

const technician = {
  id: 2,
  permissions: ['work_orders.view', 'work_orders.update'] as Permission[],
};

describe('authGuard', () => {
  it('sends a signed-out visitor to the login page, keeping where they were going', () => {
    expect(run(authGuard, null)).toBe('/login?returnUrl=%2Fwork-orders%2F7');
  });

  it('lets a signed-in user through', () => {
    expect(run(authGuard, technician)).toBe(true);
  });
});

describe('guestGuard', () => {
  it('sends a signed-in user away from the login page', () => {
    expect(run(guestGuard, technician)).toBe('/');
    expect(run(guestGuard, null)).toBe(true);
  });
});

describe('permissionGuard', () => {
  it('lets in users with any of the permissions', () => {
    expect(run(permissionGuard('work_orders.create', 'work_orders.update'), technician)).toBe(true);
    expect(run(permissionGuard('work_orders.create'), technician)).toBe('/');
  });
});
