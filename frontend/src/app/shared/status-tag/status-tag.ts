import { Component, computed, input } from '@angular/core';
import { StatusColor, WorkOrderStatusResource } from '../../core/api/api';
import { LabelPipe } from '../label-pipe';

const COLORS: Record<StatusColor, string> = {
  sky: 'bg-sky-100 text-sky-800 dark:bg-sky-400/15 dark:text-sky-300',
  violet: 'bg-violet-100 text-violet-800 dark:bg-violet-400/15 dark:text-violet-300',
  amber: 'bg-amber-100 text-amber-800 dark:bg-amber-400/15 dark:text-amber-300',
  orange: 'bg-orange-100 text-orange-800 dark:bg-orange-400/15 dark:text-orange-300',
  emerald: 'bg-emerald-100 text-emerald-800 dark:bg-emerald-400/15 dark:text-emerald-300',
  teal: 'bg-teal-100 text-teal-800 dark:bg-teal-400/15 dark:text-teal-300',
  red: 'bg-red-100 text-red-800 dark:bg-red-400/15 dark:text-red-300',
  slate: 'bg-slate-100 text-slate-700 dark:bg-slate-400/15 dark:text-slate-300',
};

/** A work-order status in its color (PHP log 016). */
@Component({
  selector: 'app-status-tag',
  imports: [LabelPipe],
  templateUrl: './status-tag.html',
})
export class StatusTag {
  readonly status = input.required<Pick<WorkOrderStatusResource, 'name' | 'color'>>();

  protected readonly classes = computed(() => COLORS[this.status().color]);
}
