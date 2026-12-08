import { NavigationError } from '@angular/router';

// how browsers word a failed import() of a script that's no longer on the server
const STALE_FILE_ERRORS = [
  'Failed to fetch dynamically imported module', // Chrome, Edge
  'error loading dynamically imported module', // Firefox
  'Importing a module script failed', // Safari
];

const RELOADED_AT = 'app.staleFilesReloadedAt';
const GUARD_MS = 10_000;

export function isStaleFileError(error: unknown): boolean {
  const message = error instanceof Error ? error.message : String(error);

  return STALE_FILE_ERRORS.some((text) => message.includes(text));
}

/**
 * After an update, an open tab still asks for the old version's files, which are gone (PHP log 022). Loading the
 * address again gets the new version. Not again within 10 seconds, so a file that's really missing can't loop.
 */
export function reloadOnStaleFiles(
  event: NavigationError,
  storage: Pick<Storage, 'getItem' | 'setItem'> = sessionStorage,
  location: Pick<Location, 'assign'> = window.location,
  now = Date.now(),
): boolean {
  if (!isStaleFileError(event.error)) {
    return false;
  }

  try {
    if (now - Number(storage.getItem(RELOADED_AT) ?? 0) < GUARD_MS) {
      return false;
    }

    storage.setItem(RELOADED_AT, String(now));
  } catch {
    // without storage there's no guard against a loop
    return false;
  }

  location.assign(event.url);

  return true;
}
