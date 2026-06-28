import { test, expect } from '@playwright/test';

test('splash screen shows initializing state', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByText('Initializing Workspace')).toBeVisible();
});

test('splash screen reveals login after initialization', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Sign In' })).toBeVisible({ timeout: 7000 });
});

test('login route shows login on splash background', async ({ page }) => {
  await page.goto('/login');
  await expect(page.getByRole('button', { name: 'Sign In' })).toBeVisible();
  await expect(page.locator('img[src="/logo.png"]')).toBeVisible();
});
