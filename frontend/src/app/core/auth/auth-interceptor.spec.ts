import {
  HttpClient,
  HttpXsrfTokenExtractor,
  provideHttpClient,
  withInterceptors,
} from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_CONFIG, AppConfig } from '../config/app-config';
import { authInterceptor } from './auth-interceptor';
import { AuthService } from './auth-service';
import { User } from './user';

describe('authInterceptor', () => {
  let http: HttpClient;
  let backend: HttpTestingController;
  let auth: AuthService;
  let navigate: ReturnType<typeof vi.spyOn>;
  // what the XSRF-TOKEN cookie holds; a GET of /api/csrf-cookie sets a fresh one
  let token: string;

  beforeEach(() => {
    token = 'stale';
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(withInterceptors([authInterceptor])),
        provideHttpClientTesting(),
        provideRouter([]),
        { provide: HttpXsrfTokenExtractor, useValue: { getToken: () => token } },
        {
          provide: APP_CONFIG,
          useValue: { user: { id: 1, name: 'Admin' } as User } as AppConfig,
        },
      ],
    });

    http = TestBed.inject(HttpClient);
    backend = TestBed.inject(HttpTestingController);
    auth = TestBed.inject(AuthService);
    navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
  });

  it('sends a signed-out user to the login page on a 401', () => {
    const failed = vi.fn();
    http.get('/api/user').subscribe({ error: failed });

    backend.expectOne('/api/user').flush(null, { status: 401, statusText: 'Unauthorized' });

    expect(failed).toHaveBeenCalled();
    expect(auth.isLoggedIn()).toBe(false);
    expect(navigate).toHaveBeenCalledWith('/login');
  });

  it('retries a change once with a fresh CSRF token after a 419', () => {
    const saved = vi.fn();
    http.put('/api/items/1', { name: 'Ротор' }).subscribe(saved);

    backend
      .expectOne('/api/items/1')
      .flush(null, { status: 419, statusText: 'CSRF token mismatch' });

    const refresh = backend.expectOne('/api/csrf-cookie');
    expect(refresh.request.method).toBe('GET');
    token = 'fresh';
    refresh.flush(null, { status: 204, statusText: 'No Content' });

    const retry = backend.expectOne('/api/items/1');
    expect(retry.request.headers.get('X-XSRF-TOKEN')).toBe('fresh');
    expect(retry.request.body).toEqual({ name: 'Ротор' });
    retry.flush({ data: { id: 1 } });

    expect(saved).toHaveBeenCalledWith({ data: { id: 1 } });
    expect(auth.isLoggedIn()).toBe(true);
    expect(navigate).not.toHaveBeenCalled();
    backend.verify();
  });

  it('gives up after a second 419', () => {
    const failed = vi.fn();
    http.post('/api/clients', {}).subscribe({ error: failed });

    backend
      .expectOne('/api/clients')
      .flush(null, { status: 419, statusText: 'CSRF token mismatch' });
    backend
      .expectOne('/api/csrf-cookie')
      .flush(null, { status: 204, statusText: 'No Content' });
    backend
      .expectOne('/api/clients')
      .flush(null, { status: 419, statusText: 'CSRF token mismatch' });

    expect(failed).toHaveBeenCalled();
    expect(auth.isLoggedIn()).toBe(false);
    expect(navigate).toHaveBeenCalledWith('/login');
    backend.verify();
  });

  it('passes other errors through', () => {
    const failed = vi.fn();
    http.get('/api/items').subscribe({ error: failed });

    backend.expectOne('/api/items').flush(null, { status: 500, statusText: 'Server Error' });

    expect(failed).toHaveBeenCalled();
    expect(auth.isLoggedIn()).toBe(true);
    expect(navigate).not.toHaveBeenCalled();
  });
});
