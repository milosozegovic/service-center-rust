import { DatePipe } from '@angular/common';
import { httpResource } from '@angular/common/http';
import { Component, computed, inject } from '@angular/core';
import { TranslocoDirective } from '@jsverse/transloco';
import { ApiResponse } from '../../core/api/api';
import { AuthService } from '../../core/auth/auth-service';
import { ReadyForPickup } from './ready-for-pickup/ready-for-pickup';
import { StatCard } from './stat-card/stat-card';
import { WaitingForParts } from './waiting-for-parts/waiting-for-parts';

@Component({
  selector: 'app-dashboard',
  imports: [DatePipe, TranslocoDirective, ReadyForPickup, StatCard, WaitingForParts],
  templateUrl: './dashboard.html',
})
export class Dashboard {
  protected readonly user = inject(AuthService).user;
  protected readonly today = new Date();

  protected readonly summary = httpResource<ApiResponse<'work-orders.summary'>>(
    () => '/api/work-orders/summary',
  );

  protected readonly data = computed(() =>
    this.summary.hasValue() ? this.summary.value()?.data : undefined,
  );

  protected readonly counts = computed(() => {
    const stages = this.data()?.stages ?? {};

    return {
      received: stages['received'] ?? 0,
      inProgress: stages['in_progress'] ?? 0,
      waiting: (stages['waiting_for_parts'] ?? 0) + (stages['waiting_for_client'] ?? 0),
      done: stages['done'] ?? 0,
    };
  });
}
