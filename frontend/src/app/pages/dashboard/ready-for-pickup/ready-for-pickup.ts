import { DatePipe } from '@angular/common';
import { Component, computed, inject, input } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { Card } from 'primeng/card';
import { TableModule } from 'primeng/table';
import { Tag } from 'primeng/tag';
import { WorkOrderResource } from '../../../core/api/api';
import { LabelPipe } from '../../../shared/label-pipe';
import { daysSince } from '../days-since';

/** Done work orders the client hasn't picked up, longest waiting first: those are the clients to call. */
@Component({
  selector: 'app-ready-for-pickup',
  imports: [DatePipe, RouterLink, TranslocoDirective, Card, TableModule, Tag, LabelPipe],
  templateUrl: './ready-for-pickup.html',
})
export class ReadyForPickup {
  private readonly router = inject(Router);

  readonly orders = input.required<WorkOrderResource[]>();
  readonly loading = input(false);

  protected readonly rows = computed(() =>
    this.orders().map((order) => {
      const days = daysSince(order.status_changed_at);

      return { ...order, days, severity: severity(days) };
    }),
  );

  protected open(id: number): void {
    void this.router.navigate(['/work-orders', id]);
  }
}

function severity(days: number): 'danger' | 'warn' | 'secondary' {
  return days >= 30 ? 'danger' : days >= 14 ? 'warn' : 'secondary';
}
