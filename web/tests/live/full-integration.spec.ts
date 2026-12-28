import { expect, request as playwrightRequest, test } from '@playwright/test';

// Opt-in only. Uses an existing synthetic account and explicitly supplied synthetic lead.
// No intake, stage, task, action, or risk mutation is attempted unless the opt-in flag is true.
// AI producer coverage additionally needs PRAGYA_TEST_RISK_SESSION_ID for a synthetic
// active session with a closed flagged telemetry window. Cross-tenant assertions run
// when PRAGYA_CROSS_TENANT_WEB_ORIGIN and the four PRAGYA_CROSS_TENANT_* credentials exist.
const env = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env ?? {};
const enabled = env.PRAGYA_LIVE_MUTATIONS === 'true';
const tenant = env.PRAGYA_TEST_TENANT ?? '';
const email = env.PRAGYA_TEST_EMAIL ?? '';
const password = env.PRAGYA_TEST_PASSWORD ?? '';
const deviceToken = env.PRAGYA_TEST_DEVICE_TOKEN ?? '';
const leadId = env.PRAGYA_TEST_LEAD_ID ?? '';
const teamId = env.PRAGYA_TEST_TEAM_ID ?? '';
const riskSessionId = env.PRAGYA_TEST_RISK_SESSION_ID ?? '';
const crossTenantOrigin = env.PRAGYA_CROSS_TENANT_WEB_ORIGIN ?? '';
const crossTenant = {
	tenant: env.PRAGYA_CROSS_TENANT ?? '',
	email: env.PRAGYA_CROSS_TENANT_EMAIL ?? '',
	password: env.PRAGYA_CROSS_TENANT_PASSWORD ?? '',
	deviceToken: env.PRAGYA_CROSS_TENANT_DEVICE_TOKEN ?? ''
};
const testLead = Boolean(leadId && /^[0-9a-f-]{36}$/i.test(leadId));
const testRiskSession = Boolean(riskSessionId && /^[0-9a-f-]{36}$/i.test(riskSessionId));

test.describe('PRAGYA live API integration', () => {
	test.skip(!enabled, 'Set PRAGYA_LIVE_MUTATIONS=true only for an isolated synthetic tenant.');
	test.skip(!tenant || !email || !password || !deviceToken, 'Synthetic staff credentials are required.');

	test('auth, masked CRM, analytics, task persistence, timeline action, and risk API', async ({ page, request }) => {
		const login = await request.post('/api/auth/login', {
			data: { tenant_slug: tenant, email, password, device_token: deviceToken }
		});
		expect(login.status(), await login.text()).toBe(200);
		const session = await login.json();
		expect(session.authenticated).toBe(true);
		expect(['counsellor', 'team_lead', 'manager']).toContain(session.role);
		expect(session.user_id).toMatch(/^[0-9a-f-]{36}$/i);
		const cookies = login.headersArray()
			.filter((header) => header.name.toLowerCase() === 'set-cookie')
			.map((header) => header.value);
		expect(cookies.join('; ')).toContain('pragya_session=');
		expect(cookies.join('; ')).toContain('pragya_csrf=');
		const cookieHeader = cookies.map((cookie) => cookie.split(';')[0]).join('; ');
		const csrf = cookieHeader.match(/(?:^|; )pragya_csrf=([^;]+)/)?.[1];
		expect(csrf).toBeTruthy();
		const authHeaders = { Cookie: cookieHeader, 'x-csrf-token': decodeURIComponent(csrf!) };

		const me = await request.get('/api/auth/me', { headers: authHeaders });
		expect(me.status(), await me.text()).toBe(200);
		expect((await me.json()).user_id).toBe(session.user_id);
		const protectedWithoutCookie = await request.get('/api/leads?limit=5', { headers: { Cookie: '' } });
		expect([401, 403]).toContain(protectedWithoutCookie.status());

		const roles = await request.get('/api/counsellors', { headers: authHeaders });
		if (session.role === 'team_lead' || session.role === 'manager') {
			expect(roles.status(), await roles.text()).toBe(200);
			const directory = await roles.json();
			expect(Array.isArray(directory.items)).toBe(true);
			for (const item of directory.items) {
				expect(item).toHaveProperty('id');
				expect(item).toHaveProperty('display_name');
				expect(item).not.toHaveProperty('email');
				expect(item).not.toHaveProperty('phone');
			}
		} else {
			expect([401, 403]).toContain(roles.status());
		}

		if (session.role === 'manager') {
			const analytics = await request.get('/api/manager/analytics', { headers: authHeaders });
			expect(analytics.status(), await analytics.text()).toBe(200);
			const totals = await analytics.json();
			expect(totals.total_leads).toBeGreaterThanOrEqual(0);
			expect(totals.stage_counts).toHaveLength(7);
			const audit = await request.get('/api/manager/audit?limit=5', { headers: authHeaders });
			expect(audit.status(), await audit.text()).toBe(200);
			expect(Array.isArray((await audit.json()).items)).toBe(true);
			// This manager read is the coordinated backend's trusted tenant-scoped
			// producer entry point. It consumes only persisted server telemetry.
			const risk = await request.get('/api/manager/risk?limit=50', { headers: authHeaders });
			expect(risk.status(), await risk.text()).toBe(200);
			const riskItems = (await risk.json()).items;
			expect(Array.isArray(riskItems)).toBe(true);
			for (const item of riskItems) {
				expect(item).toHaveProperty('session_id');
				expect(item).toHaveProperty('model_version');
				expect(item).toHaveProperty('explanation');
				expect(item).toHaveProperty('disposition');
			}

			if (testRiskSession) {
				const produced = riskItems.filter((item: { session_id: string }) => item.session_id === riskSessionId);
				expect(produced.length, 'closed synthetic telemetry window must produce a tenant risk event').toBeGreaterThan(0);
				for (const item of produced) {
					expect(Number.isInteger(item.score) && item.score >= 1 && item.score <= 5).toBe(true);
					expect(item.explanation.advisory_only).toBe(true);
					expect(item.explanation.selection).toBe('rules_only');
					expect(item.explanation.source).toBe('staff_session_window');
				}

				const auditAfterPublish = await request.get('/api/manager/audit?limit=50', { headers: authHeaders });
				expect(auditAfterPublish.status(), await auditAfterPublish.text()).toBe(200);
				const auditItems = (await auditAfterPublish.json()).items;
				for (const event of produced) {
					expect(auditItems.some((entry: { resource_id: string; action: string }) =>
						entry.resource_id === event.id && entry.action === 'advisory_risk_event_created'
					), `risk event ${event.id} must have its atomic audit append`).toBe(true);
				}

				const repeated = await request.get('/api/manager/risk?limit=50', { headers: authHeaders });
				expect(repeated.status(), await repeated.text()).toBe(200);
				const repeatedIds = (await repeated.json()).items
					.filter((item: { session_id: string }) => item.session_id === riskSessionId)
					.map((item: { id: string }) => item.id).sort();
				expect(repeatedIds).toEqual(produced.map((item: { id: string }) => item.id).sort());

				if (crossTenantOrigin && crossTenant.tenant && crossTenant.email && crossTenant.password && crossTenant.deviceToken) {
					const otherTenantApi = await playwrightRequest.newContext({ baseURL: crossTenantOrigin });
					try {
						const otherLogin = await otherTenantApi.post('/api/auth/login', {
							data: {
								tenant_slug: crossTenant.tenant,
								email: crossTenant.email,
								password: crossTenant.password,
								device_token: crossTenant.deviceToken
							}
						});
						expect(otherLogin.status(), await otherLogin.text()).toBe(200);
						const otherCookies = otherLogin.headers()['set-cookie'];
						expect(otherCookies).toContain('pragya_session=');
						const otherCookieHeader = otherCookies.split(/, (?=[^;,]+=)/).map((c) => c.split(';')[0]).join('; ');
						const otherCsrf = otherCookieHeader.match(/(?:^|; )pragya_csrf=([^;]+)/)?.[1];
						const otherRisk = await otherTenantApi.get('/api/manager/risk?limit=50', {
							headers: { Cookie: otherCookieHeader, 'x-csrf-token': decodeURIComponent(otherCsrf ?? '') }
						});
						expect(otherRisk.status(), await otherRisk.text()).toBe(200);
						expect((await otherRisk.json()).items.some((item: { id: string }) =>
							produced.some((source: { id: string }) => source.id === item.id)
						)).toBe(false);
					} finally {
						await otherTenantApi.dispose();
					}
				}
			}
			const eventId = env.PRAGYA_TEST_RISK_EVENT_ID;
			if (eventId && /^[0-9a-f-]{36}$/i.test(eventId)) {
				const event = riskItems.find((item: { id: string }) => item.id === eventId);
				expect(event, 'configured risk event must exist in this tenant').toBeTruthy();
				const disposition = await request.patch(`/api/manager/risk/${eventId}`, {
					headers: authHeaders,
					data: { disposition: 'acknowledged' }
				});
				expect(disposition.status(), await disposition.text()).toBe(200);
				expect((await disposition.json()).disposition).toBe('acknowledged');
			}
		}

		if (testLead) {
			const detail = await request.get(`/api/leads/${leadId}`, { headers: authHeaders });
			expect(detail.status(), await detail.text()).toBe(200);
			const detailJson = await detail.json();
			const serialized = JSON.stringify(detailJson);
			expect(serialized).not.toMatch(/"(?:phone|email)"\s*:\s*"(?!\*|null)/i);

			const timeline = await request.get(`/api/leads/${leadId}/timeline?limit=10`, { headers: authHeaders });
			expect(timeline.status(), await timeline.text()).toBe(200);
			const timelineJson = await timeline.json();
			expect(Array.isArray(timelineJson.items)).toBe(true);
			expect(timelineJson.limit).toBe(10);
			for (const item of timelineJson.items) {
				expect(item).toHaveProperty('created_at');
				expect(item).toHaveProperty('summary');
				expect(item).toHaveProperty('simulated');
			}

			const task = await request.post(`/api/leads/${leadId}/tasks`, {
				headers: authHeaders,
				data: { title: `Synthetic integration ${Date.now()}`, due_at: new Date(Date.now() + 86_400_000).toISOString() }
			});
			if (task.status() === 201) {
				const createdTask = await task.json();
				for (let attempt = 0; attempt < 3; attempt += 1) {
					const done = await request.post(`/api/leads/${leadId}/tasks/${createdTask.id}/complete`, { headers: authHeaders, data: {} });
					if (done.status() === 204) break;
					if (attempt === 2) expect(done.status(), await done.text()).toBe(204);
				}
			} else {
				expect([403, 422]).toContain(task.status()); // role/scope/ownership restriction is fail-closed
			}

			// Channel actions are deliberately opt-in and use only a synthetic summary.
			const consent = env.PRAGYA_TEST_CHANNEL_CONSENT === 'granted';
			if (consent) {
				const idem = `live-synthetic-${Date.now()}-${Math.random().toString(16).slice(2)}`;
				const action = await request.post(`/api/leads/${leadId}/actions`, {
					headers: authHeaders,
					data: { channel: 'walk_in', summary: 'Synthetic integration test, no external delivery', idempotency_key: idem }
				});
				expect(action.status(), await action.text()).toBe(202);
				const event = await action.json();
				expect(event.simulated).toBe(true);
				expect(event.status).toBe('simulated_sent');
				const replay = await request.post(`/api/leads/${leadId}/actions`, {
					headers: authHeaders,
					data: { channel: 'walk_in', summary: 'Synthetic integration test, no external delivery', idempotency_key: idem }
				});
				expect(replay.status()).toBe(202);
				expect((await replay.json()).id).toBe(event.id);
			}
		}

		const logout = await request.post('/api/auth/logout', { headers: authHeaders, data: {} });
		expect(logout.status(), await logout.text()).toBe(204);
		const afterLogout = await request.get('/api/auth/me', { headers: authHeaders });
		expect([401, 403]).toContain(afterLogout.status());

		// Browser ingress uses the same real API and verifies no JS errors on Access page.
		const errors: string[] = [];
		page.on('pageerror', (error) => errors.push(error.message));
		await page.goto('/access');
		await expect(page.getByRole('heading', { name: /Staff Sign-In/ })).toBeVisible();
		expect(errors).toEqual([]);
	});
});
