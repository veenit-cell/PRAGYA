import { expect, test } from '@playwright/test';

// Phase 2 live admissions browser spec (P2-A, P2-B, P2-D..P2-G, P2-I, P2-J).
// Executed against the live Caddy/API/PostgreSQL stack once Phase 2 backend endpoints are integrated.
test.describe('PRAGYA Phase 2 Live Admissions Integration', () => {
	test('Public intake submits synthetic lead through Caddy, wipes raw inputs, and returns masked receipt', async ({
		page,
		request
	}) => {
		const pageErrors: string[] = [];
		page.on('pageerror', (err) => pageErrors.push(err.message));

		// Unauthenticated staff API remains fail-closed pending Phase 3
		const unauthLeads = await request.get('/api/leads?limit=5');
		expect([401, 403]).toContain(unauthLeads.status());

		const uniqueTag = Date.now().toString().slice(-4);
		const syntheticPhone = `+91-00000-0${uniqueTag}`;
		const syntheticEmail = `p2.live.${uniqueTag}@example.edu`;

		await page.goto('/intake');
		await expect(page.getByRole('button', { name: 'UI Preview: Off' })).toBeVisible();

		await page.getByLabel('Applicant Name').fill(`Phase2 Live ${uniqueTag}`);
		await page.getByLabel('Synthetic Phone').fill(syntheticPhone);
		await page.getByLabel('Synthetic Email').fill(syntheticEmail);
		await page.getByRole('button', { name: 'Capture & Auto-Assign Lead' }).click();

		await expect(page.getByText('Allocation Confirmed')).toBeVisible();
		await expect(page.getByText(new RegExp(`\\*{6}${uniqueTag}`))).toBeVisible();
		await expect(page.getByText(new RegExp(`p\\*\\*\\*@example\\.edu`, 'i'))).toBeVisible();

		// Raw inputs cleared immediately and absent from HTML
		await expect(page.getByLabel('Synthetic Phone')).toHaveValue('');
		await expect(page.getByLabel('Synthetic Email')).toHaveValue('');
		const html = await page.content();
		expect(html.includes(syntheticPhone)).toBe(false);
		expect(html.includes(syntheticEmail)).toBe(false);

		// Duplicate submission with same synthetic contact triggers masked duplicate-review notice
		await page.getByLabel('Applicant Name').fill(`Phase2 Dup ${uniqueTag}`);
		await page.getByLabel('Synthetic Phone').fill(syntheticPhone);
		await page.getByLabel('Synthetic Email').fill(syntheticEmail);
		await page.getByRole('button', { name: 'Capture & Auto-Assign Lead' }).click();

		await expect(page.getByText('Allocation Confirmed')).toBeVisible();
		await expect(
			page.getByText('Possible Duplicate Flagged for Manager Review (both records preserved).')
		).toBeVisible();
		const dupHtml = await page.content();
		expect(dupHtml.includes(syntheticPhone)).toBe(false);
		expect(dupHtml.includes(syntheticEmail)).toBe(false);

		expect(pageErrors).toEqual([]);
	});
});
