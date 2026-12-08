import { NavigationError } from '@angular/router';
import { describe, expect, it, vi } from 'vitest';
import { isStaleFileError, reloadOnStaleFiles } from './stale-files';

function navigationError(error: unknown, url = '/work-orders/5'): NavigationError {
  return new NavigationError(1, url, error);
}

function memoryStorage(): Pick<Storage, 'getItem' | 'setItem'> {
  const items = new Map<string, string>();

  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => void items.set(key, value),
  };
}

describe('isStaleFileError', () => {
  it.each([
    'Failed to fetch dynamically imported module: https://servis.example.com/chunk-AB12CD34.js',
    'error loading dynamically imported module: https://servis.example.com/chunk-AB12CD34.js',
    'Importing a module script failed.',
  ])('recognizes "%s"', (message) => {
    expect(isStaleFileError(new TypeError(message))).toBe(true);
  });

  it('leaves other errors alone', () => {
    expect(isStaleFileError(new Error('Cannot read properties of undefined'))).toBe(false);
    expect(isStaleFileError(null)).toBe(false);
  });
});

describe('reloadOnStaleFiles', () => {
  const stale = new TypeError('Failed to fetch dynamically imported module: /chunk-AB12CD34.js');

  it('loads the address the user was going to', () => {
    const location = { assign: vi.fn() };

    expect(reloadOnStaleFiles(navigationError(stale), memoryStorage(), location, 50_000)).toBe(
      true,
    );
    expect(location.assign).toHaveBeenCalledWith('/work-orders/5');
  });

  it("doesn't reload again within 10 seconds, so a missing file can't loop", () => {
    const storage = memoryStorage();
    const location = { assign: vi.fn() };

    reloadOnStaleFiles(navigationError(stale), storage, location, 50_000);

    expect(reloadOnStaleFiles(navigationError(stale), storage, location, 55_000)).toBe(false);
    expect(reloadOnStaleFiles(navigationError(stale), storage, location, 61_000)).toBe(true);
    expect(location.assign).toHaveBeenCalledTimes(2);
  });

  it('ignores other navigation errors', () => {
    const location = { assign: vi.fn() };

    expect(
      reloadOnStaleFiles(navigationError(new Error('guard failed')), memoryStorage(), location),
    ).toBe(false);
    expect(location.assign).not.toHaveBeenCalled();
  });

  it("doesn't reload when there's no storage for the guard", () => {
    const location = { assign: vi.fn() };
    const blocked = {
      getItem: () => {
        throw new DOMException('denied');
      },
      setItem: () => undefined,
    };

    expect(reloadOnStaleFiles(navigationError(stale), blocked, location)).toBe(false);
    expect(location.assign).not.toHaveBeenCalled();
  });
});
