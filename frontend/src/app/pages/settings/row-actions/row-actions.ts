import { Component, input, output } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { Tooltip } from 'primeng/tooltip';

/** A settings list row's buttons: move up and down, edit and archive, or restore once archived. */
@Component({
  selector: 'app-row-actions',
  imports: [TranslocoDirective, ButtonDirective, Tooltip],
  templateUrl: './row-actions.html',
})
export class RowActions {
  /** What the row is called, for the buttons' accessible names. */
  readonly name = input.required<string>();
  readonly archived = input(false);
  readonly first = input(false);
  readonly last = input(false);
  readonly busy = input(false);

  readonly move = output<-1 | 1>();
  readonly edit = output();
  readonly archive = output();
  readonly restore = output();
}
