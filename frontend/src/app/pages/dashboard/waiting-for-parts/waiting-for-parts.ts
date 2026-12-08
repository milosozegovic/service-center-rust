import { DatePipe, DecimalPipe } from '@angular/common';
import { Component, computed, inject, input } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { Card } from 'primeng/card';
import { TableModule } from 'primeng/table';
import { Tag } from 'primeng/tag';
import { WorkOrderResource } from '../../../core/api/api';
import { LabelPipe } from '../../../shared/label-pipe';
import { daysSince } from '../days-since';

/**
 * Work orders waiting for parts: in that stage, or with parts marked ordered. Those whose parts arrived come first,
 * then overdue ones, then the longest waiting (PHP log 019).
 */
@Component({
  selector: 'app-waiting-for-parts',
  imports: [
    DatePipe,
    DecimalPipe,
    RouterLink,
    TranslocoDirective,
    Card,
    TableModule,
    Tag,
    LabelPipe,
  ],
  templateUrl: './waiting-for-parts.html',
})
export class WaitingForParts {
  private readonly router = inject(Router);
  private readonly today = new Date().toISOString().slice(0, 10);

  readonly orders = input.required<WorkOrderResource[]>();
  readonly loading = input(false);

  protected readonly rows = computed(() =>
    this.orders().map((order) => {
      const parts = (order.ordered_parts ?? []).map((part) => ({
        ...part,
        overdue: !part.arrived_at && !!part.expected_on && part.expected_on < this.today,
      }));
      const since = parts[0]?.ordered_at ?? order.status_changed_at;

      return { ...order, parts, days: daysSince(since) };
    }),
  );

  protected open(id: number): void {
    void this.router.navigate(['/work-orders', id]);
  }
}
