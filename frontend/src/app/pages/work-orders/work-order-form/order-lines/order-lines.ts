import { CurrencyPipe, DatePipe, DecimalPipe } from '@angular/common';
import { Component, computed, inject, input, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { TranslocoDirective, TranslocoService } from '@jsverse/transloco';
import { ConfirmationService, MessageService } from 'primeng/api';
import { ButtonDirective } from 'primeng/button';
import { Select } from 'primeng/select';
import { TableModule } from 'primeng/table';
import { Tag } from 'primeng/tag';
import { LineKind, WorkOrderResource } from '../../../../core/api/api';
import { AuthService } from '../../../../core/auth/auth-service';
import { BusinessService } from '../../../../core/business/business-service';
import { firstValidationMessage } from '../../../../core/http/validation-errors';
import { LabelPipe } from '../../../../shared/label-pipe';
import { WorkOrderLine, WorkOrderService } from '../../work-order-service';
import { LineDialog, LineEditing } from './line-dialog/line-dialog';

type FeeChoice = 'auto' | 'on' | 'off';

/** The work order's parts and labor, the diagnostic fee and the totals (PHP log 019). */
@Component({
  selector: 'app-order-lines',
  imports: [
    CurrencyPipe,
    DatePipe,
    DecimalPipe,
    FormsModule,
    RouterLink,
    TranslocoDirective,
    ButtonDirective,
    Select,
    TableModule,
    Tag,
    LabelPipe,
    LineDialog,
  ],
  templateUrl: './order-lines.html',
})
export class OrderLines {
  private readonly orders = inject(WorkOrderService);
  private readonly messages = inject(MessageService);
  private readonly confirmation = inject(ConfirmationService);
  private readonly transloco = inject(TranslocoService);
  protected readonly auth = inject(AuthService);
  protected readonly vat = inject(BusinessService).vat;

  readonly order = input.required<WorkOrderResource>();
  readonly canEdit = input(false);
  /** The work order as saved after a change, with its new totals. */
  readonly changed = output<WorkOrderResource>();

  protected readonly editing = signal<LineEditing | undefined>(undefined);
  protected readonly busy = signal(false);
  protected readonly today = new Date().toISOString().slice(0, 10);

  protected readonly lines = computed(() => this.order().lines ?? []);
  protected readonly fee = computed(() => this.order().diagnostic_fee ?? null);
  protected readonly feeChoice = computed<FeeChoice>(() => {
    const choice = this.fee()?.choice;

    return choice === true ? 'on' : choice === false ? 'off' : 'auto';
  });
  protected readonly feeOptions = computed(() =>
    (['auto', 'on', 'off'] as const).map((value) => ({
      value,
      label: this.transloco.translate(`workOrders.lines.fee.${value}`),
    })),
  );

  protected add(kind: LineKind): void {
    this.editing.set({ kind });
  }

  protected edit(line: WorkOrderLine): void {
    this.editing.set({ kind: line.kind, line });
  }

  protected remove(line: WorkOrderLine): void {
    const t = (key: string, params?: object) => this.transloco.translate(key, params);

    this.confirmation.confirm({
      header: t('workOrders.lines.removeTitle'),
      message: t('workOrders.lines.removeConfirm', { name: line.item?.name ?? line.description }),
      icon: 'pi pi-exclamation-triangle',
      acceptLabel: t('workOrders.lines.remove'),
      rejectLabel: t('common.cancel'),
      acceptButtonProps: { severity: 'danger' },
      rejectButtonProps: { severity: 'secondary', text: true },
      accept: () =>
        this.send(this.orders.removeLine(this.order().id, line.id), 'workOrders.lines.removed'),
    });
  }

  protected setFee(choice: FeeChoice): void {
    const applies = choice === 'auto' ? null : choice === 'on';

    this.send(this.orders.setDiagnosticFee(this.order().id, applies), 'workOrders.lines.fee.saved');
  }

  protected chargeFee(): void {
    this.setFee('on');
  }

  /** "Ordered" with an expected date in the past and not arrived yet. */
  protected overdue(line: WorkOrderLine): boolean {
    return !line.arrived_at && !!line.expected_on && line.expected_on < this.today;
  }

  private send(request: ReturnType<WorkOrderService['removeLine']>, done: string): void {
    this.busy.set(true);

    request.subscribe({
      next: (order) => {
        this.busy.set(false);
        this.changed.emit(order);
        this.messages.add({ severity: 'success', summary: this.transloco.translate(done) });
      },
      error: (error: unknown) => {
        this.busy.set(false);
        const message = firstValidationMessage(error);

        if (message) {
          this.messages.add({
            severity: 'error',
            summary: this.transloco.translate('common.httpErrors.title'),
            detail: message,
          });
        }
      },
    });
  }
}
