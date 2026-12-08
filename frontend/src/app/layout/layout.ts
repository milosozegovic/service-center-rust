import { Component, signal } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { ConfirmDialog } from 'primeng/confirmdialog';
import { Toast } from 'primeng/toast';
import { Header } from './header/header';
import { MainMenu } from './main-menu/main-menu';

/** The signed-in shell: header on top, main menu on the left, the current page next to it. */
@Component({
  selector: 'app-layout',
  imports: [RouterOutlet, ConfirmDialog, Toast, Header, MainMenu],
  templateUrl: './layout.html',
  host: { '(document:keydown.escape)': 'menuOpen.set(false)' },
})
export class Layout {
  /** Below the lg breakpoint the menu is a drawer; from lg up it's always shown. */
  protected readonly menuOpen = signal(false);
}
