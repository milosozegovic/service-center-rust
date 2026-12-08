import { Component } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';

/** The inventory's tabs above the open page. */
@Component({
  selector: 'app-inventory-layout',
  imports: [RouterLink, RouterLinkActive, RouterOutlet, TranslocoDirective],
  templateUrl: './inventory-layout.html',
})
export class InventoryLayout {
  protected readonly tabs = [
    { label: 'items', icon: 'pi pi-box', route: 'items' },
    { label: 'receipts', icon: 'pi pi-download', route: 'receipts' },
    { label: 'suppliers', icon: 'pi pi-truck', route: 'suppliers' },
  ];

  /** On narrow screens the tabs scroll sideways, so the open one is brought into view. */
  protected reveal(link: HTMLElement): void {
    link.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
}
