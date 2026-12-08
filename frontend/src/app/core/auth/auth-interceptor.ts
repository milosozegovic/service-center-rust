import {
  HttpErrorResponse,
  HttpInterceptorFn,
  HttpRequest,
  HttpResponse,
  HttpXsrfTokenExtractor,
} from '@angular/common/http';
import { inject } from '@angular/core';
import { Router } from '@angular/router';
import { catchError, filter, switchMap, take, throwError } from 'rxjs';
import { AuthService } from './auth-service';

/**
 * 401 means the session ended: back to the login page.
 *
 * 419 (CSRF token mismatch) is what a change gets when it's the first request after the session expired, even though
 * the remember-me cookie still signs the user in. So a fresh CSRF cookie is fetched and the request sent once more; a
 * second 419 ends the session too.
 */
export const authInterceptor: HttpInterceptorFn = (request, next) => {
  const auth = inject(AuthService);
  const router = inject(Router);
  const xsrf = inject(HttpXsrfTokenExtractor);

  const retry = () =>
    next(new HttpRequest('GET', '/api/csrf-cookie')).pipe(
      filter((event) => event instanceof HttpResponse),
      take(1),
      switchMap(() =>
        next(request.clone({ setHeaders: { 'X-XSRF-TOKEN': xsrf.getToken() ?? '' } })),
      ),
    );

  return next(request).pipe(
    catchError((error: unknown) =>
      error instanceof HttpErrorResponse && error.status === 419
        ? retry()
        : throwError(() => error),
    ),
    catchError((error: unknown) => {
      const sessionEnded =
        error instanceof HttpErrorResponse && (error.status === 401 || error.status === 419);

      if (sessionEnded && auth.isLoggedIn()) {
        auth.forget();
        void router.navigateByUrl('/login');
      }

      return throwError(() => error);
    }),
  );
};
