import { test, expect } from '@playwright/test';

test('splash page loads', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'RELIQ' })).toBeVisible();
});

test('login page is navigable', async ({ page }) => {
  await page.goto('/login');
  await expect(page.getByRole('button', { name: 'Sign In' })).toBeVisible();
});
