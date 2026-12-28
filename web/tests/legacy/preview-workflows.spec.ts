import path from 'node:path';
import { mkdirSync } from 'node:fs';
import { expect, test } from '@playwright/test';

const SCREENSHOT_DIR = path.resolve(import.meta.dirname, '..', '..', '..', 'docs', 'ui', 'screenshots');
mkdirSync(SCREENSHOT_DIR, { recursive: true });

test.describe('PRAGYA CRM UI Acceptance Workflows', () => {
	test('Counsellor preview workflow: offline fallback, search, keyboard transition, follow-up, walk-in, and no overflow', async ({
		page
	}, testInfo) => {
		const pageErrors: string[] = [];
		page.on('pageerror', (err) => pageErrors.push(err.message));

		await page.goto('/');
		// A fresh visitor sees the real sign-in path before staff data is requested.
		await page.waitForURL('**/login');
		await expect(page.getByRole('heading', { level: 1, name: 'One workspace for every admissions conversation.' })).toBeVisible();
		await page.goto('/access');
		await page.getByRole('button', { name: 'UI Preview: Off' }).click();
		await page.getByRole('link', { name: 'Dashboard' }).click();
		await expect(page.getByText('Client-Only Synthetic Preview Active:')).toBeVisible();

		// Masked contacts only in both queue list and detail card; no Web Storage leaks
		const queueRegion = page.getByRole('region', { name: 'Scoped Leads' });
		const contactCardRegion = page.getByRole('region', { name: 'Masked Contact Card' });
		await expect(queueRegion.getByText('+91-******210')).toBeVisible();
		await expect(contactCardRegion.getByText('+91-******210')).toBeVisible();
		await expect(contactCardRegion.getByText('a***@example.invalid')).toBeVisible();
		const storageKeys = await page.evaluate(() => ({
			local: Object.keys(localStorage),
			session: Object.entries(sessionStorage)
		}));
		expect(storageKeys.local.length).toBe(0);
		for (const [key, value] of storageKeys.session) {
			expect(key.startsWith('sveltekit:')).toBe(true);
			expect(value).not.toMatch(/pragya|preview|example\.|aarav|deshmukh/i);
		}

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
		await page.getByLabel('New follow-up task').fill('Past task should be rejected');
		await page.getByLabel('Due date').fill('2020-01-01');
		await page.getByRole('button', { name: 'Add Follow-Up' }).click();
		await expect(page.getByText('Choose a future follow-up date.')).toBeVisible();
		await expect(page.getByText('Past task should be rejected')).toHaveCount(0);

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
		await page.goto('/access');
		await page.getByRole('button', { name: 'UI Preview: Off' }).click();
		await page.locator('a[href="/intake"]:visible').first().click();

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
		await page.goto('/access');
		await page.getByRole('button', { name: 'UI Preview: Off' }).click();
		await page.locator('a[href="/team-lead"]:visible').first().click();
		await expect(page.getByRole('heading', { name: 'Team Queue Summary' })).toBeVisible();
		await page.getByRole('button', { name: 'Assign Lead' }).click();

		if (testInfo.project.name === 'desktop-chromium') {
			await page.screenshot({
				path: path.join(SCREENSHOT_DIR, 'team-lead-desktop.png'),
				fullPage: true
			});
		}

		await page.getByRole('link', { name: 'Manager' }).click();
		await expect(page.getByText('Client-Only Synthetic Preview Active:')).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Calculated Preview Intelligence' })).toBeVisible();
		await expect(page.getByText('80.0%')).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Aggregate Admissions Funnel' })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Enrolled Device Approvals' })).toBeVisible();
		await expect(page.getByRole('heading', { name: /Security Incidents Preview/ })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Advisory Session Risk Review' })).toBeVisible();
		await expect(page.getByText(/Offline measured result from seed 20261228/)).toBeVisible();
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

		await page.locator('a[href="/access"]:visible').first().click();
		await expect(page.getByRole('heading', { name: 'Sign in to your workspace' })).toBeVisible();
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
			expect(v).not.toMatch(/pragya|preview|example\.|aarav|deshmukh/i);
		}
	});

	test('Live UI API wiring & ConfirmModal flows (route-stubbed OpenAPI 0.2.0)', async ({ page }) => {
		const calls: string[] = [];
		const stubLead = {
			id: '00000000-0000-4000-8000-000000000001',
			tenant_id: '00000000-0000-4000-8000-000000000002',
			team_id: '00000000-0000-4000-8000-000000000003',
			owner_id: '00000000-0000-4000-8000-000000000004',
			display_name: 'Stub Masked Lead',
			programme: 'B.Tech CSE',
			source: 'web_form',
			stage: 'contacted',
			masked_phone: '+91-******0999',
			masked_email: 's***@example.invalid',
			created_at: '2026-12-27T10:00:00Z',
			updated_at: '2026-12-27T10:00:00Z'
		};

		await page.route('**/api/**', async (route) => {
			const url = new URL(route.request().url());
			const method = route.request().method();
			calls.push(`${method} ${url.pathname}`);

			if (url.pathname === '/api/health' || url.pathname === '/api/ready') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ status: 'ok', service: 'pragya-api', database: 'ok' })
				});
			}
			if (url.pathname === '/api/auth/login' && method === 'POST') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ role: 'manager', staff_id: stubLead.owner_id })
				});
			}
			if (url.pathname === '/api/auth/logout' && method === 'POST') {
				return route.fulfill({ status: 204, body: '' });
			}
			if (url.pathname === '/api/leads' && method === 'GET') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ items: [stubLead], limit: 20, offset: 0, total_in_scope: 1 })
				});
			}
			if (url.pathname === `/api/leads/${stubLead.id}` && method === 'GET') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({
						lead: stubLead,
						open_tasks: [],
						duplicate_review_pending: true
					})
				});
			}
			if (url.pathname === `/api/leads/${stubLead.id}/timeline`) {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
				body: JSON.stringify({
					items: [{
						id: '00000000-0000-4000-8000-000000000098', channel: 'whatsapp',
						direction: 'outbound', status: 'simulated_sent', simulated: true,
						summary: 'Earlier synthetic message', created_at: '2026-12-27T10:00:00Z'
					}]
				})
				});
			}
		if (url.pathname === `/api/leads/${stubLead.id}/actions` && method === 'POST') {
			return route.fulfill({
				status: 202, contentType: 'application/json',
				body: JSON.stringify({
					id: '00000000-0000-4000-8000-000000000097', channel: 'whatsapp',
					direction: 'outbound', status: 'simulated_sent', simulated: true,
					summary: 'Synthetic outreach note', created_at: '2026-12-28T10:00:00Z'
				})
			});
		}
			if (url.pathname === `/api/leads/${stubLead.id}/tasks` && method === 'POST') {
				return route.fulfill({
					status: 201,
					contentType: 'application/json',
					body: JSON.stringify({
						id: '00000000-0000-4000-8000-000000000099',
						title: 'Live API follow-up',
						status: 'open',
						due_at: '2026-12-30T10:00:00Z'
					})
				});
			}
			if (
				url.pathname ===
					`/api/leads/${stubLead.id}/tasks/00000000-0000-4000-8000-000000000099/complete` &&
				method === 'POST'
			) {
				return route.fulfill({ status: 204, body: '' });
			}
			if (url.pathname === `/api/leads/${stubLead.id}/duplicate-review` && method === 'POST') {
				return route.fulfill({ status: 204, body: '' });
			}
			if (url.pathname === `/api/leads/${stubLead.id}/stage` && method === 'PATCH') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ ...stubLead, stage: 'closed_lost' })
				});
			}
			return route.fulfill({ status: 404, body: '{}' });
		});

		// 1. Live Sign-In & Sign-Out ConfirmModal
		await page.goto('/access');
		await page.getByLabel('Tenant').fill('demo');
		await page.getByLabel('Staff Email').fill('manager.stub@example.invalid');
		await page.getByLabel('Enrolled Device Token').fill('a'.repeat(64));
		await page.getByLabel('Password').fill('synthetic-stub-only');
		await page.getByRole('button', { name: 'Sign In' }).click();
		await expect(page.getByText('Staff session established via secure cookie.')).toBeVisible();
		await expect(page.getByText('Session Active (manager)')).toBeVisible();

		// 2. Navigate to Dashboard while live session is active: Clear Duplicate, create/complete task, Closed Lost modal
		await page.getByRole('link', { name: 'Dashboard' }).click();
		await expect(page.getByText('Possible Duplicate')).toBeVisible();
		await page.getByRole('button', { name: 'Clear Duplicate' }).click();
		await expect(page.getByText('Possible Duplicate')).toHaveCount(0);

		await page.getByLabel('New follow-up task').fill('Live API follow-up');
		await page.getByRole('button', { name: 'Add Follow-Up' }).click();
		await expect(page.getByText('Live API follow-up')).toBeVisible();
		await page.getByRole('button', { name: 'Mark Done' }).click();
		await expect(
			page.getByRole('region', { name: /Follow-Up Tasks/ }).getByText('Follow-up task completed.')
		).toBeVisible();
		await expect(page.getByText('Earlier synthetic message')).toBeVisible();
		await page.getByLabel(/Redacted message \/ interaction summary/i).fill('Synthetic outreach note');
		await page.getByRole('button', { name: 'Send via WhatsApp' }).click();
		await expect(page.getByText('Recorded simulated whatsapp event (simulated_sent); no external delivery.')).toBeVisible();
		await expect(page.getByText('Synthetic outreach note')).toBeVisible();

		await page.getByRole('button', { name: 'Move to Closed Lost' }).click();
		const dialog = page.getByRole('alertdialog');
		await expect(dialog).toBeVisible();
		await dialog.getByRole('button', { name: 'Confirm Closed Lost' }).click();
		await expect(page.getByText("Stage updated to 'closed_lost'.")).toBeVisible();

		// 3. Return to Access & test Sign Out confirmation modal
		await page.locator('a[href="/access"]:visible').first().click();
		await page.getByRole('button', { name: 'Sign Out' }).click();
		const signoutDialog = page.getByRole('alertdialog');
		await expect(signoutDialog).toBeVisible();
		await signoutDialog.getByRole('button', { name: 'Sign Out' }).click();
		await expect(page.getByText('Signed out cleanly on server.')).toBeVisible();

		expect(calls).toContain('POST /api/auth/login');
		expect(calls).toContain('POST /api/auth/logout');
		expect(calls).toContain(`POST /api/leads/${stubLead.id}/duplicate-review`);
		expect(calls).toContain(`POST /api/leads/${stubLead.id}/tasks`);
		expect(calls).toContain(`POST /api/leads/${stubLead.id}/actions`);
		expect(calls).toContain(`PATCH /api/leads/${stubLead.id}/stage`);
	});

	test('P1-008 Manager audit ledger distinguishes 403 denied, 5xx/network failure, empty 200, and populated 200', async ({
		page
	}) => {
		let auditCallCount = 0;

		await page.route('**/api/**', async (route) => {
			const url = new URL(route.request().url());
			if (url.pathname === '/api/auth/me') {
				return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ authenticated: true, role: 'manager' }) });
			}
			if (url.pathname === '/api/leads') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ items: [], limit: 50, offset: 0, total_in_scope: 0 })
				});
			}
			if (url.pathname === '/api/manager/risk') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ items: [] })
				});
			}
			if (url.pathname === '/api/manager/audit') {
				auditCallCount += 1;
				if (auditCallCount === 1) {
					return route.fulfill({
						status: 403,
						contentType: 'application/json',
						body: JSON.stringify({ error: 'forbidden', message: 'Manager role required' })
					});
				}
				if (auditCallCount === 2) {
					return route.fulfill({
						status: 503,
						contentType: 'application/json',
						body: JSON.stringify({ error: 'audit_unavailable', message: 'Audit service down' })
					});
				}
				if (auditCallCount === 3) {
					return route.abort('failed');
				}
				if (auditCallCount === 4) {
					return route.fulfill({
						status: 200,
						contentType: 'application/json',
						body: JSON.stringify({ items: [] })
					});
				}
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({
						items: [
							{
								id: '00000000-0000-4000-8000-000000000777',
								actor_id: '00000000-0000-4000-8000-000000000004',
								resource_type: 'lead',
								resource_id: '00000000-0000-4000-8000-000000000001',
								action: 'synthetic_audit_view',
								outcome: 'allow',
								timestamp: '2026-12-27T10:00:00Z',
								event_hash: '0123456789abcdef0123456789abcdef'
							}
						]
					})
				});
			}
			return route.fulfill({ status: 404, body: '{}' });
		});

		await page.goto('/manager');
		const auditSection = page.getByRole('region', { name: /Record-Level Audit Ledger/i });

		// 1. 403 Denied renders denied state (not empty) with Retry
		await expect(auditSection.getByText('Audit Access Restricted')).toBeVisible();
		await expect(auditSection.getByText('No audit events returned.')).toHaveCount(0);
		await auditSection.getByRole('button', { name: 'Retry' }).click();

		// 2. 503 Server failure renders error alert (not empty) with Retry
		const serverAlert = auditSection.getByRole('alert');
		await expect(serverAlert).toBeVisible();
		await expect(serverAlert).toContainText('Audit Ledger Unavailable');
		await expect(serverAlert).toHaveClass(/status-err/);
		await expect(auditSection.getByText('No audit events returned.')).toHaveCount(0);
		await auditSection.getByRole('button', { name: 'Retry' }).click();

		// 3. Network failure renders error alert (not empty) with Retry
		const netAlert = auditSection.getByRole('alert');
		await expect(netAlert).toBeVisible();
		await expect(netAlert).toContainText('Audit Ledger Unavailable');
		await expect(netAlert).toHaveClass(/status-err/);
		await auditSection.getByRole('button', { name: 'Retry' }).click();

		// 4. Successful 200 empty response renders true empty state without alert
		await expect(auditSection.getByText('No audit events returned.')).toBeVisible();
		await expect(auditSection.getByRole('alert')).toHaveCount(0);

		// 5. Refresh after empty loads populated ledger row
		await page.getByRole('button', { name: 'Refresh Manager View' }).click();
		await expect(auditSection.getByText('synthetic_audit_view')).toBeVisible();
	});

	test('Phase 2 UI admissions contract (route-stubbed): public intake non-disclosure and South-team counsellor scoping', async ({
		page
	}) => {
		const southTeamId = '20260001-0000-0000-0000-000000000002';
		const southCounsellorId = '20260002-0000-0000-0000-000000000006';
		const stubLead = {
			id: '00000000-0000-4000-8000-000000000111',
			tenant_id: '20260000-0000-0000-0000-000000000001',
			team_id: southTeamId,
			owner_id: southCounsellorId,
			display_name: 'South Lead Stub',
			programme: 'B.Des Product Design',
			source: 'web_form',
			stage: 'new',
			masked_phone: '+91-******0199',
			masked_email: 's***@example.edu',
			created_at: '2026-12-27T12:00:00Z',
			updated_at: '2026-12-27T12:00:00Z'
		};

		await page.route('**/api/**', async (route) => {
			const url = new URL(route.request().url());
			const method = route.request().method();
			if (url.pathname === '/api/auth/me') {
				return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ authenticated: true, role: 'team_lead' }) });
			}
			if (url.pathname === '/api/intake' && method === 'POST') {
				return route.fulfill({
					status: 201,
					contentType: 'application/json',
					body: JSON.stringify(stubLead)
				});
			}
			if (url.pathname === '/api/leads' && method === 'GET') {
				return route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({ items: [stubLead], limit: 20, offset: 0, total_in_scope: 1 })
				});
			}
			if (url.pathname === `/api/leads/${stubLead.id}/assign` && method === 'POST') {
				return route.fulfill({
					status: 403,
					contentType: 'application/json',
					body: JSON.stringify({ error: 'forbidden', message: 'Cross-team assignment denied' })
				});
			}
			return route.fulfill({ status: 404, body: '{}' });
		});

		await page.goto('/intake');
		await page.getByLabel('Applicant Name').fill('South Lead Stub');
		await page.getByLabel('Synthetic Phone').fill('+91-00000-00199');
		await page.getByLabel('Synthetic Email').fill('south.stub@example.edu');
		await page.getByRole('button', { name: 'Capture & Auto-Assign Lead' }).click();

		await expect(page.getByText('Allocation Confirmed')).toBeVisible();
		await expect(page.getByText(/Possible Duplicate/i)).toHaveCount(0);

		await page.goto('/team-lead');
		const ownerInput = page.getByLabel('Counsellor');
		await expect(ownerInput).toHaveValue(southCounsellorId);
		await ownerInput.fill('not-a-uuid');
		await page.getByRole('button', { name: 'Assign Lead' }).click();
		await expect(page.getByText('Enter a valid counsellor UUID.')).toBeVisible();
		await ownerInput.fill(southCounsellorId);
		await page.getByRole('button', { name: 'Assign Lead' }).click();
		await expect(page.getByText(/HTTP 403: Cross-team assignment denied/)).toBeVisible();
	});

	test('Manager funnel marks a capped live lead page as partial', async ({ page }) => {
		await page.route('**/api/**', async (route) => {
			const path = new URL(route.request().url()).pathname;
			if (path === '/api/auth/me') {
				return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ authenticated: true, role: 'manager' }) });
			}
			const body = path === '/api/leads'
				? { items: [{
					id: '00000000-0000-4000-8000-000000000001',
					tenant_id: '00000000-0000-4000-8000-000000000002',
					team_id: null, owner_id: null, display_name: 'Masked Synthetic Lead',
					programme: 'B.Tech', source: 'web_form', stage: 'new',
					masked_phone: null, masked_email: null,
					created_at: '2026-12-28T00:00:00Z', updated_at: '2026-12-28T00:00:00Z'
				}], limit: 50, offset: 0, total_in_scope: 67 }
				: { items: [] };
			await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
		});
		await page.goto('/manager');
		await expect(page.getByRole('heading', { name: 'Loaded Leads Funnel' })).toBeVisible();
		await expect(page.getByText('Showing stage counts for 1 loaded lead out of 67 in scope.')).toBeVisible();
	});

	test('Current session, scoped counsellor directory, and complete manager aggregate use API responses', async ({ page }) => {
		let failLeadList = false;
		const lead = {
			id: '00000000-0000-4000-8000-000000000111',
			tenant_id: '00000000-0000-4000-8000-000000000002',
			team_id: '00000000-0000-4000-8000-000000000003',
			owner_id: '00000000-0000-4000-8000-000000000004',
			display_name: 'Synthetic Masked Lead', programme: 'B.Tech', source: 'web_form',
			stage: 'new', masked_phone: '+91-******0111', masked_email: null,
			created_at: '2026-12-28T00:00:00Z', updated_at: '2026-12-28T00:00:00Z'
		};
		await page.route('**/api/**', async (route) => {
			const path = new URL(route.request().url()).pathname;
			if (path === '/api/leads' && failLeadList) {
				return route.fulfill({ status: 503, contentType: 'application/json',
					body: JSON.stringify({ error: 'database_unavailable', message: 'Lead list unavailable' }) });
			}
			const body = path === '/api/auth/me'
				? { authenticated: true, user_id: lead.owner_id, tenant_id: lead.tenant_id,
					team_id: lead.team_id, role: 'manager', expires_at: '2026-12-29T00:00:00Z' }
				: path === '/api/leads'
					? { items: [lead], limit: 50, offset: 0, total_in_scope: 67 }
					: path === '/api/counsellors'
						? { items: [{ id: lead.owner_id, display_name: 'Active Team Counsellor', team_id: lead.team_id }] }
						: path === '/api/manager/analytics'
							? { total_leads: 67, stage_counts: [
								{ stage: 'new', count: 20 }, { stage: 'contacted', count: 17 },
								{ stage: 'qualified', count: 10 }, { stage: 'counselling_scheduled', count: 8 },
								{ stage: 'application_started', count: 6 }, { stage: 'enrolled', count: 4 },
								{ stage: 'closed_lost', count: 2 }
							] }
							: { items: [] };
			await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });
		});
		await page.goto('/team-lead');
		await expect(page.getByText('Session Active (manager)')).toBeVisible();
		await expect(page.getByLabel('Counsellor')).toHaveValue(lead.owner_id);
		await expect(page.getByRole('option', { name: 'Active Team Counsellor' })).toBeAttached();
		await page.goto('/manager');
		await expect(page.getByRole('heading', { name: 'Aggregate Admissions Funnel' })).toBeVisible();
		await expect(page.getByText('Server aggregate across 67 tenant leads.')).toBeVisible();
		await expect(page.getByRole('progressbar', { name: 'New: 20 of 67 tenant leads' })).toBeVisible();
		failLeadList = true;
		await page.getByRole('button', { name: 'Refresh Manager View' }).click();
		await expect(page.getByText('The lead list is unavailable; funnel totals below are from the manager analytics API.')).toBeVisible();
		await expect(page.getByRole('progressbar', { name: 'New: 20 of 67 tenant leads' })).toBeVisible();
	});
});
