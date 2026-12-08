const DAY = 86_400_000;

/** Whole days since an ISO date-time, e.g. how long a work order has been in its stage. */
export function daysSince(dateTime: string): number {
  return Math.floor((Date.now() - new Date(dateTime).getTime()) / DAY);
}
