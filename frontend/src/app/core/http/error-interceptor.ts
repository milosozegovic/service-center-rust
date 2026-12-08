import { HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { catchError, throwError } from 'rxjs';

/**
 * A toast for failures no page handles itself. 401/419 belong to authInterceptor, and 422 and 429 to the form that
 * sent the request. The toast shows inside the layout only, so the login page keeps its own messages.
 */
export const errorInterceptor: HttpInterceptorFn = (request, next) => {
  const messages = inject(MessageService);
  const transloco = inject(TranslocoService);

  return next(request).pipe(
    catchError((error: unknown) => {
      const kind = error instanceof HttpErrorResponse ? errorKind(error.status) : null;

      if (kind) {
        messages.add({
          severity: 'error',
          summary: transloco.translate('common.httpErrors.title'),
          detail: transloco.translate(`common.httpErrors.${kind}`),
        });
      }

      return throwError(() => error);
    }),
  );
};

function errorKind(status: number): string | null {
  if (status === 0) {
    return 'offline';
  }

  if (status === 403) {
    return 'forbidden';
  }

  if (status === 404) {
    return 'notFound';
  }

  // php artisan down, while an update runs (PHP log 022)
  if (status === 503) {
    return 'maintenance';
  }

  return status >= 500 ? 'server' : null;
}
