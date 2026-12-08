import { HttpClient } from '@angular/common/http';
import { computed, inject, Injectable, signal } from '@angular/core';
import { map, Observable, switchMap, tap } from 'rxjs';
import { Language, Permission } from '../api/api';
import { APP_CONFIG } from '../config/app-config';
import { User } from './user';

export interface Credentials {
  login: string;
  password: string;
  remember: boolean;
}

/** The signed-in user. It starts from the page's config, so no request is needed at startup. */
@Injectable({ providedIn: 'root' })
export class AuthService {
  private readonly http = inject(HttpClient);
  private readonly currentUser = signal<User | null>(inject(APP_CONFIG).user);

  readonly user = this.currentUser.asReadonly();
  readonly isLoggedIn = computed(() => this.currentUser() !== null);
  private readonly permissions = computed(() => new Set(this.currentUser()?.permissions));

  /** Only for what to offer in the UI; the API checks permissions itself. */
  can(permission: Permission): boolean {
    return this.permissions().has(permission);
  }

  login(credentials: Credentials): Observable<void> {
    return this.http.post('/api/login', credentials).pipe(
      switchMap(() => this.http.get<{ data: User }>('/api/user')),
      tap(({ data }) => this.currentUser.set(data)),
      map(() => undefined),
    );
  }

  /** The page has to be reloaded afterwards: Angular's locale is fixed at startup. */
  setLanguage(language: Language): Observable<void> {
    return this.http.put<{ data: User }>('/api/user/language', { language }).pipe(
      tap(({ data }) => this.currentUser.set(data)),
      map(() => undefined),
    );
  }

  logout(): Observable<void> {
    return this.http.post<void>('/api/logout', {}).pipe(tap(() => this.forget()));
  }

  /** For when the server has already ended the session. */
  forget(): void {
    this.currentUser.set(null);
  }
}
