import { HttpClient } from '@angular/common/http';
import { Component, inject, input, signal } from '@angular/core';
import {
  AbstractControl,
  FormControl,
  ReactiveFormsModule,
  ValidationErrors,
} from '@angular/forms';
import { TranslocoDirective } from '@jsverse/transloco';
import { AutoComplete, AutoCompleteCompleteEvent } from 'primeng/autocomplete';
import { ButtonDirective } from 'primeng/button';
import { ApiResponse, ClientResource } from '../../core/api/api';
import { AuthService } from '../../core/auth/auth-service';
import { ClientDrawer } from '../client-drawer/client-drawer';

export type ClientOption = Pick<ClientResource, 'id' | 'name'> &
  Partial<Pick<ClientResource, 'phone' | 'city'>>;

/**
 * For the picker's control, which holds the typed text until a client is chosen from the suggestions: empty is
 * "required", text that isn't a chosen client is "client".
 */
export function chosenClient(control: AbstractControl): ValidationErrors | null {
  const value = control.value as ClientOption | string | null;

  if (typeof value === 'object' && value !== null) {
    return null;
  }

  return value ? { client: true } : { required: true };
}

/** Finds a client by typing, as the client list's search does, or adds a new one in a drawer. */
@Component({
  selector: 'app-client-picker',
  imports: [ReactiveFormsModule, TranslocoDirective, AutoComplete, ButtonDirective, ClientDrawer],
  templateUrl: './client-picker.html',
})
export class ClientPicker {
  private readonly http = inject(HttpClient);
  protected readonly auth = inject(AuthService);

  /** Holds the typed text until a client is chosen. */
  readonly control = input.required<FormControl<ClientOption | string | null>>();
  readonly inputId = input.required<string>();
  readonly invalid = input(false);
  /** Offers adding a new client; off when the form is read-only. */
  readonly allowCreate = input(false);

  protected readonly suggestions = signal<ClientOption[]>([]);
  protected readonly drawerOpen = signal(false);
  /** What was typed when the drawer was opened, as the new client's name. */
  protected readonly typedName = signal('');

  protected search(event: AutoCompleteCompleteEvent): void {
    this.http
      .get<ApiResponse<'clients.index'>>('/api/clients', {
        params: { search: event.query, per_page: 10 },
      })
      .subscribe(({ data }) =>
        this.suggestions.set(data.map(({ id, name, phone, city }) => ({ id, name, phone, city }))),
      );
  }

  protected addClient(): void {
    const value = this.control().value;

    this.typedName.set(typeof value === 'string' ? value : '');
    this.drawerOpen.set(true);
  }

  protected select({ id, name, phone, city }: ClientResource): void {
    this.control().setValue({ id, name, phone, city });
    this.control().markAsDirty();
  }
}
