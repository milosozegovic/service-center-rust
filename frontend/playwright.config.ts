import { defineConfig, devices } from '@playwright/test';
import { OWNER_STATE } from './e2e/support';

const ci = !!process.env['CI'];
// in the e2e container, Chrome resolves *.localhost to the container itself; this sends it to the web container
const hostRules = process.env['E2E_HOST_RULES'];

/** Browser tests of the main flows (PHP log 020), against a running app: `make e2e` locally. */
export default defineConfig({
  testDir: './e2e',
  // one at a time: the tests share the owner's session and the server's login limit
  workers: 1,
  retries: ci ? 1 : 0,
  forbidOnly: ci,
  reporter: ci ? [['list'], ['html', { open: 'never' }]] : 'list',
  use: {
    baseURL: process.env['E2E_BASE_URL'] ?? 'https://service-center-rust.localhost',
    ignoreHTTPSErrors: true,
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    launchOptions: hostRules ? { args: [`--host-resolver-rules=${hostRules}`] } : {},
  },
  projects: [
    { name: 'setup', testMatch: /\.setup\.ts$/ },
    {
      name: 'chromium',
      dependencies: ['setup'],
      use: { ...devices['Desktop Chrome'], storageState: OWNER_STATE },
    },
  ],
});
