import { HttpResourceRef } from '@angular/common/http';
import { computed, inject, linkedSignal, signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { MessageService } from 'primeng/api';
import { Observable } from 'rxjs';
import { firstValidationMessage } from '../../core/http/validation-errors';

interface Item {
  id: number;
  archived: boolean;
}

/**
 * The state of a settings list (PHP log 017): the items as loaded and saved since, the active ones in order and the
 * archived ones below. Moving reorders at once and saves; a failed save reloads the list. Call it in an injection
 * context, e.g. a field initializer.
 */
export function settingsList<T extends Item>(
  resource: HttpResourceRef<{ data: T[] } | undefined>,
  saveOrder: (ids: number[]) => Observable<T[]>,
) {
  const messages = inject(MessageService);
  const transloco = inject(TranslocoService);

  const items = linkedSignal(() => (resource.hasValue() ? (resource.value()?.data ?? []) : []));
  const busy = signal(false);

  const put = (item: T): void =>
    items.update((list) =>
      list.some((other) => other.id === item.id)
        ? list.map((other) => (other.id === item.id ? item : other))
        : [...list, item],
    );

  return {
    items: items.asReadonly(),
    loading: computed(() => !resource.hasValue() && !resource.error()),
    active: computed(() => items().filter((item) => !item.archived)),
    archived: computed(() => items().filter((item) => item.archived)),
    busy: busy.asReadonly(),

    /** Moves an active item up (-1) or down (+1). */
    move(index: number, delta: -1 | 1): void {
      const ids = movedIds(items(), index, delta);
      const byId = new Map(items().map((item) => [item.id, item]));

      items.set(ids.map((id) => byId.get(id)).filter((item) => item !== undefined));
      saveOrder(ids).subscribe({
        next: (saved) => items.set(saved),
        error: () => resource.reload(),
      });
    },

    /** A new or saved item, e.g. from a dialog. */
    put,

    /** Archives or restores through `save`. A refusal, such as archiving the last location, shows as a toast. */
    setArchived(save: Observable<T>, done: string): void {
      busy.set(true);

      save.subscribe({
        next: (saved) => {
          busy.set(false);
          put(saved);
          messages.add({ severity: 'success', summary: transloco.translate(done) });
        },
        error: (error: unknown) => {
          busy.set(false);
          const message = firstValidationMessage(error);

          if (message) {
            messages.add({
              severity: 'error',
              summary: transloco.translate('common.httpErrors.title'),
              detail: message,
            });
          }
        },
      });
    },
  };
}

/**
 * Every id in the new order after moving an active item up (-1) or down (+1). Archived items keep their places after
 * the active ones.
 */
function movedIds(items: Item[], index: number, delta: -1 | 1): number[] {
  const active = items.filter((item) => !item.archived).map((item) => item.id);
  const archived = items.filter((item) => item.archived).map((item) => item.id);

  [active[index], active[index + delta]] = [active[index + delta], active[index]];

  return [...active, ...archived];
}

export type SettingsList<T extends Item> = ReturnType<typeof settingsList<T>>;
