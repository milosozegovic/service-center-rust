import { Component } from '@angular/core';
import { DiagnosticFeeCard } from './diagnostic-fee-card/diagnostic-fee-card';
import { IntakeSlipCard } from './intake-slip-card/intake-slip-card';
import { NumberingCard } from './numbering-card/numbering-card';
import { StatusList } from './status-list/status-list';

/** How work orders are numbered, the diagnostic fee, the intake slip, and the business's statuses (PHP log 017, PHP log 019, PHP log 021). */
@Component({
  selector: 'app-work-order-settings',
  imports: [DiagnosticFeeCard, IntakeSlipCard, NumberingCard, StatusList],
  templateUrl: './work-order-settings.html',
})
export class WorkOrderSettings {}
