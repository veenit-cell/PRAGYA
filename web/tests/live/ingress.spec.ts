import { expect, test } from '@playwright/test';

// Live ingress & DB smoke spec for P0-007-UI / P0-017-UI (executed against Caddy/API/PostgreSQL stack).
test.describe('PRAGYA Live Ingress Smoke (P0-007-UI)', () => {
	test('GET /intake renders UI, POST /intake creates masked synthetic lead, and unauthenticated /api/leads denies access', async ({
		page,
		request
	}) => {
		const pageErrors: string[] = [];
		page.on('pageerror', (err) => pageErrors.push(err.message));

		// Unauthenticated staff API remains denied by default
		const unauthRes = await request.get('/api/leads?limit=5');
		expect([401, 403]).toContain(unauthRes.status());

		// Public GET /intake through Caddy serves the HTML intake UI (not 405 from API)
		await page.goto('/intake');
		await expect(page.getByRole('heading', { level: 1, name: 'Public Lead Intake' })).toBeVisible();
		await expect(page.getByRole('button', { name: 'UI Preview: Off' })).toBeVisible();

		await page.getByLabel('Applicant Name').fill('Live Smoke Synthetic');
		await page.getByLabel('Synthetic Phone').fill('+91-00000-00777');
		await page.getByLabel('Synthetic Email').fill('live.smoke@example.edu');
		await page.getByRole('button', { name: 'Capture & Auto-Assign Lead' }).click();

		// Server returns masked identifiers only and wipes raw input controls
		await expect(page.getByText(/\*{6}0777/)).toBeVisible();
		await expect(page.getByText(/l\*\*\*@example\.edu/i)).toBeVisible();
		await expect(page.getByLabel('Synthetic Phone')).toHaveValue('');
		await expect(page.getByLabel('Synthetic Email')).toHaveValue('');

		const htmlAfterSubmit = await page.content();
		expect(htmlAfterSubmit.includes('+91-00000-00777')).toBe(false);
		expect(htmlAfterSubmit.includes('live.smoke@example.edu')).toBe(false);

		expect(pageErrors).toEqual([]);
	});
});
