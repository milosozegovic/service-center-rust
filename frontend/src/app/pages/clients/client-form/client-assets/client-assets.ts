import { httpResource } from '@angular/common/http';
import { Component, inject, input } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoDirective } from '@jsverse/transloco';
import { ButtonDirective } from 'primeng/button';
import { TableModule } from 'primeng/table';
import { ApiResponse } from '../../../../core/api/api';
import { AuthService } from '../../../../core/auth/auth-service';
import { LabelPipe } from '../../../../shared/label-pipe';

/** The client's assets, on the client's page. */
@Component({
  selector: 'app-client-assets',
  imports: [RouterLink, TranslocoDirective, ButtonDirective, TableModule, LabelPipe],
  templateUrl: './client-assets.html',
})
export class ClientAssets {
  private readonly router = inject(Router);
  protected readonly auth = inject(AuthService);

  readonly clientId = input.required<number>();

  // loaded here rather than through the assets area's service, so the two areas stay independent
  protected readonly assets = httpResource<ApiResponse<'assets.index'>>(() => ({
    url: '/api/assets',
    params: { client_id: this.clientId(), per_page: 100 },
  }));

  protected open(id: number): void {
    void this.router.navigate(['/assets', id]);
  }
}
