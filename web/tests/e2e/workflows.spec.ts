import path from 'node:path';
import { expect, test } from '@playwright/test';

const SCREENSHOT_DIR = path.resolve(import.meta.dirname, '..', '..', '..', 'docs', 'ui', 'screenshots');

test.describe('PRAGYA CRM UI Acceptance Workflows', () => {
	test('Counsellor preview workflow: offline fallback, search, keyboard transition, follow-up, walk-in, and no overflow', async ({
		page
	}, testInfo) => {
		const pageErrors: string[] = [];
		page.on('pageerror', (err) => pageErrors.push(err.message));

		await page.goto('/');
		// Live mode with offline API shows structured fallback without crashing
		await expect(page.getByRole('heading', { level: 1, name: 'Counsellor Workspace' })).toBeVisible();
		await expect(page.getByText(/HTTP 503:/)).toBeVisible();

		await page.getByRole('button', { name: 'UI Preview: Off' }).click();
		await expect(page.getByText('Client-Only Synthetic Preview Active:')).toBeVisible();

		// Masked contacts only in both queue list and detail card; no Web Storage leaks
		const queueRegion = page.getByRole('region', { name: 'Scoped Leads' });
		const contactCardRegion = page.getByRole('region', { name: 'Masked Contact Card' });
		await expect(queueRegion.getByText('+91-******210')).toBeVisible();
		await expect(contactCardRegion.getByText('+91-******210')).toBeVisible();
		await expect(contactCardRegion.getByText('a***@example.invalid')).toBeVisible();
		const storageKeys = await page.evaluate(() => ({
			local: Object.keys(localStorage),
			session: Object.keys(sessionStorage)
		}));
		expect(storageKeys.local.length).toBe(0);
		expect(storageKeys.session.length).toBe(0);

		// Search filter
		await page.getByLabel('Search loaded leads').fill('Ananya');
		await expect(page.getByRole('button', { name: /Ananya Sharma/ })).toBeVisible();
		await page.getByLabel('Search loaded leads').fill('');

		// Keyboard quick transition
		await page.getByRole('button', { name: 'Move to Qualified' }).click();
		await expect(page.getByText("Preview stage updated to 'qualified'.")).toBeVisible();

		// Follow-up task creation
		await page.getByLabel('New follow-up task').fill('Verify synthetic brochure follow-up');
		await page.getByRole('button', { name: 'Add Follow-Up' }).click();
		await expect(page.getByText('Verify synthetic brochure follow-up')).toBeVisible();

		// Walk-in channel logging
		await page.getByRole('radio', { name: /Walk-in Desk/i }).click();
		await page
			.getByLabel(/Walk-in Desk Notes/i)
			.fill('Campus desk inquiry regarding scholarship eligibility');
		await page.getByRole('button', { name: 'Log Walk-in Visit' }).click();
		await expect(
			page.getByText('[Counselled on campus] Campus desk inquiry regarding scholarship eligibility')
		).toBeVisible();

		// Responsive check: no horizontal overflow
		const overflow = await page.evaluate(
			() => document.documentElement.scrollWidth > window.innerWidth
		);
		expect(overflow).toBe(false);

		if (testInfo.project.name === 'desktop-chromium') {
			await page.screenshot({
				path: path.join(SCREENSHOT_DIR, 'counsellor-desktop.png'),
				fullPage: true
			});
		}

		expect(pageErrors).toEqual([]);
	});

	test('Intake clears raw contact fields immediately and displays masked confirmation', async ({
		page
	}, testInfo) => {
		await page.goto('/intake');
		await page.getByRole('button', { name: 'UI Preview: Off' }).click();

		await page.getByLabel('Applicant Name').fill('Riya Synthetic');
		await page.getByLabel('Synthetic Phone').fill('+91-00000-00188');
		await page.getByLabel('Synthetic Email').fill('riya.syn@example.edu');
		await page.getByRole('button', { name: 'Capture & Auto-Assign Lead' }).click();

		await expect(page.getByText('******0188')).toBeVisible();
		await expect(page.getByText('r***@example.edu')).toBeVisible();
		await expect(page.getByLabel('Synthetic Phone')).toHaveValue('');
		await expect(page.getByLabel('Synthetic Email')).toHaveValue('');

		if (testInfo.project.name === 'desktop-chromium') {
			await page.screenshot({
				path: path.join(SCREENSHOT_DIR, 'intake-desktop.png'),
				fullPage: true
			});
		}
	});

	test('Team Lead queue & assignment, Manager risk review, and Access/Metrics workflows', async ({
		page
	}, testInfo) => {
		await page.goto('/team-lead');
		await page.getByRole('button', { name: 'UI Preview: Off' }).click();
		await expect(page.getByRole('heading', { name: 'Team Queue Summary' })).toBeVisible();
		await page.getByRole('button', { name: 'Assign Lead' }).click();

		if (testInfo.project.name === 'desktop-chromium') {
			await page.screenshot({
				path: path.join(SCREENSHOT_DIR, 'team-lead-desktop.png'),
				fullPage: true
			});
		}

		await page.getByRole('link', { name: 'Manager' }).click();
		await expect(page.getByRole('button', { name: 'UI Preview: On' })).toBeVisible();
		await expect(page.getByText('Client-Only Synthetic Preview Active:')).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Calculated Preview Intelligence' })).toBeVisible();
		await expect(page.getByText('80.0%')).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Aggregate Admissions Funnel' })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Enrolled Device Approvals' })).toBeVisible();
		await expect(page.getByRole('heading', { name: /Security Incidents Preview/ })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Advisory Session Risk Review' })).toBeVisible();
		await page.getByRole('button', { name: 'Acknowledge', exact: true }).click();
		await expect(page.getByText("Preview alert marked 'acknowledged'.")).toBeVisible();

		const overflow = await page.evaluate(
			() => document.documentElement.scrollWidth > window.innerWidth
		);
		expect(overflow).toBe(false);

		if (testInfo.project.name === 'desktop-chromium') {
			await page.screenshot({
				path: path.join(SCREENSHOT_DIR, 'manager-desktop.png'),
				fullPage: true
			});
		}

		await page.getByRole('link', { name: 'Access & Health' }).click();
		await expect(page.getByRole('heading', { name: 'Staff Sign-In & Device Gate' })).toBeVisible();
		await expect(
			page.getByRole('heading', { name: 'API Health & UI Usability Metrics' })
		).toBeVisible();
		await expect(
			page.getByRole('heading', { name: 'Simulated Sessions & Device Compliance' })
		).toBeVisible();

		if (testInfo.project.name === 'desktop-chromium') {
			await page.screenshot({
				path: path.join(SCREENSHOT_DIR, 'access-desktop.png'),
				fullPage: true
			});
		}

		// Full reload resets memory-only preview mode and writes zero PRAGYA/contact/preview keys to Web Storage
		await page.reload();
		await expect(page.getByRole('button', { name: 'UI Preview: Off' })).toBeVisible();
		await expect(page.getByText('Client-Only Synthetic Preview Active:')).toHaveCount(0);
		const storageAfterReload = await page.evaluate(() => ({
			localKeys: Object.keys(localStorage),
			sessionEntries: Object.entries(sessionStorage)
		}));
		expect(storageAfterReload.localKeys).toEqual([]);
		for (const [k, v] of storageAfterReload.sessionEntries) {
			expect(k.startsWith('sveltekit:')).toBe(true);
			expect(v).not.toMatch(/pragya|preview|0101|example\.|aarav|deshmukh/i);
		}
	});
});
