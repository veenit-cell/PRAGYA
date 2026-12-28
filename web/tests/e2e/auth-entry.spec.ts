import path from 'node:path';
import { expect, test } from '@playwright/test';

const screenshotDir = path.resolve(import.meta.dirname, '..', '..', '..', 'docs', 'ui', 'screenshots');

test('fresh visitor sees sign-in on the landing page and a clear access denial', async ({ page }, testInfo) => {
	await page.route('**/api/auth/me', (route) => route.fulfill({
		status: 401,
		contentType: 'application/json',
		body: JSON.stringify({ error: 'unauthorized', message: 'Authentication required' })
	}));
	await page.route('**/api/auth/login', (route) => route.fulfill({
		status: 403,
		contentType: 'application/json',
		body: JSON.stringify({ error: 'device_denied', message: 'Device not enrolled' })
	}));
	await page.goto('/');
	await page.waitForURL('**/login');
	await expect(page.getByRole('heading', { name: 'One workspace for every admissions conversation.' })).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Sign in to your workspace' })).toBeVisible();
	await expect(page.getByText('Ask your organization administrator', { exact: false })).toBeVisible();
	await page.screenshot({ path: path.join(screenshotDir, `login-${testInfo.project.name}.png`), fullPage: true });
	await page.locator('#tenant-slug').fill('synthetic-tenant');
	await page.locator('#staff-email').fill('staff@example.invalid');
	await page.locator('#device-token').fill('invalid-device-token');
	await page.locator('#staff-password').fill('invalid-password');
	await page.getByRole('button', { name: 'Sign In' }).click();
	await expect(page.getByRole('alert').filter({ hasText: 'Access denied. Use your enrolled device token' })).toBeVisible();
	await expect(page.locator('#staff-password')).toHaveValue('');
	await expect(page.locator('#device-token')).toHaveValue('');
});

test('protected manager route redirects to sign-in before rendering manager data', async ({ page }) => {
	await page.route('**/api/auth/me', (route) => route.fulfill({
		status: 401,
		contentType: 'application/json',
		body: JSON.stringify({ error: 'unauthorized', message: 'Authentication required' })
	}));
	await page.goto('/manager');
	await page.waitForURL('**/login');
	await expect(page.getByRole('heading', { name: 'Sign in to your workspace' })).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Aggregate Admissions Funnel' })).toHaveCount(0);
});
