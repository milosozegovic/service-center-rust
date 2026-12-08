import { test as setup } from '@playwright/test';
import { OWNER, OWNER_STATE, signIn } from './support';

setup('sign in as the owner', async ({ page }) => {
  await signIn(page, OWNER.login, OWNER.password);
  await page.context().storageState({ path: OWNER_STATE });
});
