import { describe, expect, it } from 'vitest';
import { lineTotal } from './receipt-form';

describe("a receipt line's total", () => {
  it('multiplies and rounds half up to the fening, as the server does', () => {
    expect(lineTotal(10, 4.35)).toBe(43.5);
    // 2,5 × 0,33 = 0,825
    expect(lineTotal(2.5, 0.33)).toBe(0.83);
    expect(lineTotal(0.001, 0.01)).toBe(0);
    expect(lineTotal(3, 0.1)).toBe(0.3);
  });

  it('has none until both are filled in', () => {
    expect(lineTotal(null, 4.35)).toBeNull();
    expect(lineTotal(2, undefined)).toBeNull();
  });
});
