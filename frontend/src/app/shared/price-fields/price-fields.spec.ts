import { describe, expect, it } from 'vitest';
import { withoutVat, withVat } from './price-fields';

// the same numbers as the server's tests (tests/Unit/MoneyTest.php), so the preview never disagrees with what's saved
describe("the price fields' VAT math", () => {
  it.each([
    [10, 17, 11.7],
    [10, 0, 10],
    [10, 17.5, 11.75],
    [30, 17, 35.1],
    [0.01, 17, 0.01],
    [0.5, 17, 0.59],
    [1.5, 17, 1.76],
  ])('%s without VAT at %s%% is %s with it', (net, rate, gross) => {
    expect(withVat(net, rate)).toBe(gross);
  });

  it.each([
    [1, 17, 0.85],
    [6.5, 17, 5.56],
    [25, 17, 21.37],
    [20, 17, 17.09],
    [11.7, 17, 10],
    [5, 0, 5],
  ])('%s with VAT at %s%% is %s without it', (gross, rate, net) => {
    expect(withoutVat(gross, rate)).toBe(net);
  });

  it("isn't thrown by floats that print badly", () => {
    // 0.1 + 0.2 is 0.30000000000000004
    expect(withVat(0.1 + 0.2, 0)).toBe(0.3);
    expect(withVat(0.1 + 0.2, 17)).toBe(0.35);
  });
});
