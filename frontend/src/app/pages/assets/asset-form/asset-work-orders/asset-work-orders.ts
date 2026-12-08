import { DatePipe } from '@angular/common';
import { httpResource } from '@angular/common/http';
import { Component, inject, input } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { TableModule } from 'primeng/table';
import { ApiResponse } from '../../../../core/api/api';
import { AuthService } from '../../../../core/auth/auth-service';
import { StatusTag } from '../../../../shared/status-tag/status-tag';

/** The tool's work orders: its service history (PHP log 007), newest first. */
@Component({
  selector: 'app-asset-work-orders',
  imports: [DatePipe, RouterLink, TranslocoDirective, ButtonDirective, TableModule, StatusTag],
  templateUrl: './asset-work-orders.html',
})
export class AssetWorkOrders {
  private readonly router = inject(Router);
  protected readonly auth = inject(AuthService);

  readonly assetId = input.required<number>();
  readonly clientId = input.required<number>();

  // loaded here rather than through the work-order area's service, so the two areas stay independent
  protected readonly orders = httpResource<ApiResponse<'work-orders.index'>>(() => ({
    url: '/api/work-orders',
    params: { asset_id: this.assetId(), per_page: 100 },
  }));

  protected open(id: number): void {
    void this.router.navigate(['/work-orders', id]);
  }
}
