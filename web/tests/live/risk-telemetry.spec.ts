import { expect, request as playwrightRequest, test } from '@playwright/test';

// This opt-in test writes only audit views against explicitly configured synthetic
// accounts and a synthetic lead. It never sends channel messages or alters CRM data.
const env = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env ?? {};
const enabled = env.PRAGYA_LIVE_MUTATIONS === 'true';
const origin = env.PRAGYA_TEST_WEB_ORIGIN ?? '';
const leadId = env.PRAGYA_TEST_LEAD_ID ?? '';
const primary = {
	tenant: env.PRAGYA_TEST_TENANT ?? '',
	email: env.PRAGYA_TEST_EMAIL ?? '',
	password: env.PRAGYA_TEST_PASSWORD ?? '',
	deviceToken: env.PRAGYA_TEST_DEVICE_TOKEN ?? ''
};
const secondTenant = {
	tenant: env.PRAGYA_CROSS_TENANT ?? '',
	email: env.PRAGYA_CROSS_TENANT_EMAIL ?? '',
	password: env.PRAGYA_CROSS_TENANT_PASSWORD ?? '',
	deviceToken: env.PRAGYA_CROSS_TENANT_DEVICE_TOKEN ?? ''
};
const configured = Boolean(
	origin && /^[0-9a-f-]{36}$/i.test(leadId) &&
	primary.tenant && primary.email && primary.password && primary.deviceToken &&
	secondTenant.tenant && secondTenant.email && secondTenant.password && secondTenant.deviceToken
);

function sessionFromCookies(setCookies: string[], expectedTenant: string) {
	const cookieHeader = setCookies.map((cookie) => cookie.split(';')[0]).join('; ');
	const token = cookieHeader.match(/(?:^|; )pragya_session=([^;]+)/)?.[1];
	const csrf = cookieHeader.match(/(?:^|; )pragya_csrf=([^;]+)/)?.[1];
	expect(token, 'login must set the signed session cookie').toBeTruthy();
	expect(csrf, 'login must set the CSRF cookie').toBeTruthy();
	const tokenParts = decodeURIComponent(token!).split('.');
	expect(tokenParts).toHaveLength(3);
	expect(tokenParts[0]).toBe(expectedTenant);
	expect(tokenParts[1]).toMatch(/^[0-9a-f-]{36}$/i);
	return {
		cookieHeader,
		sessionId: tokenParts[1],
		csrf: decodeURIComponent(csrf!)
	};
}

async function login(api: Awaited<ReturnType<typeof playwrightRequest.newContext>>, credentials: typeof primary) {
	const response = await api.post('/api/auth/login', {
		data: {
			tenant_slug: credentials.tenant,
			email: credentials.email,
			password: credentials.password,
			device_token: credentials.deviceToken
		}
	});
	expect(response.status(), await response.text()).toBe(200);
	const body = await response.json();
	expect(body.authenticated).toBe(true);
	expect(body.role).toBe('manager');
	const setCookies = response.headersArray()
		.filter((header) => header.name.toLowerCase() === 'set-cookie')
		.map((header) => header.value);
	const auth = sessionFromCookies(setCookies, body.tenant_id);
	return {
		auth,
		tenantId: body.tenant_id as string,
		headers: { Cookie: auth.cookieHeader, 'x-csrf-token': auth.csrf }
	};
}

function wait(ms: number) {
	return new Promise((resolve) => setTimeout(resolve, ms));
}

test('authenticated synthetic telemetry publishes one audited risk event per closed window', async () => {
	test.skip(!enabled || !configured, 'Requires opt-in plus two synthetic manager accounts, test origin, and a synthetic lead.');
	// Waiting for the next UTC quarter-hour and then its close can take nearly
	// 30 minutes. Leave room for request and browser scheduling overhead.
	test.setTimeout(35 * 60 * 1000);
	const primaryApi = await playwrightRequest.newContext({ baseURL: origin });
	const otherApi = await playwrightRequest.newContext({ baseURL: origin });
	let primaryHeaders: Record<string, string> | undefined;
	let otherHeaders: Record<string, string> | undefined;
	try {
		const primaryLogin = await login(primaryApi, primary);
		primaryHeaders = primaryLogin.headers;
		const otherLogin = await login(otherApi, secondTenant);
		otherHeaders = otherLogin.headers;
		expect(otherLogin.tenantId).not.toBe(primaryLogin.tenantId);
		expect(otherLogin.auth.sessionId).not.toBe(primaryLogin.auth.sessionId);

		// Start at the next UTC quarter-hour boundary, record 80 authenticated views
		// in that one bucket, then allow the bucket to close before materialization.
		const bucketMs = 15 * 60 * 1000;
		const windowStart = Math.ceil((Date.now() + 1000) / bucketMs) * bucketMs;
		await wait(Math.max(0, windowStart - Date.now()));
		for (let index = 0; index < 80; index += 1) {
			const view = await primaryApi.get(`/api/leads/${leadId}`, { headers: primaryHeaders });
			expect(view.status(), `authenticated synthetic lead view ${index + 1}`).toBe(200);
		}
		const windowEnd = windowStart + bucketMs;
		expect(Date.now(), 'all test views must land in one quarter-hour bucket').toBeLessThan(windowEnd);
		await wait(Math.max(0, windowEnd + 1500 - Date.now()));

		const firstRead = await primaryApi.get('/api/manager/risk?limit=50', { headers: primaryHeaders });
		expect(firstRead.status(), await firstRead.text()).toBe(200);
		const firstItems = (await firstRead.json()).items;
		const produced = firstItems.filter((item: { session_id: string }) => item.session_id === primaryLogin.auth.sessionId);
		expect(produced.length, '80 authenticated views must yield a flagged event after the bucket closes').toBeGreaterThan(0);
		for (const event of produced) {
			expect(event.model_version).toBe('synthetic-session-iforest-1.0.0');
			expect(Number.isInteger(event.score) && event.score >= 1 && event.score <= 5).toBe(true);
			expect(event.explanation.advisory_only).toBe(true);
			expect(event.explanation.selection).toBe('rules_only');
			expect(event.explanation.source).toBe('staff_session_window');
			expect(event.explanation.rules).toContain('high_record_view_count');
		}

		const auditRead = await primaryApi.get('/api/manager/audit?limit=50', { headers: primaryHeaders });
		expect(auditRead.status(), await auditRead.text()).toBe(200);
		const auditItems = (await auditRead.json()).items;
		for (const event of produced) {
			expect(auditItems.some((audit: { resource_id: string; action: string }) =>
				audit.resource_id === event.id && audit.action === 'advisory_risk_event_created'
			), `risk event ${event.id} must have an atomic audit append`).toBe(true);
		}

		const secondRead = await primaryApi.get('/api/manager/risk?limit=50', { headers: primaryHeaders });
		expect(secondRead.status(), await secondRead.text()).toBe(200);
		const secondItems = (await secondRead.json()).items
			.filter((item: { session_id: string }) => item.session_id === primaryLogin.auth.sessionId)
			.map((item: { id: string }) => item.id).sort();
		expect(secondItems).toEqual(produced.map((event: { id: string }) => event.id).sort());
		const auditAfterReplay = await primaryApi.get('/api/manager/audit?limit=50', { headers: primaryHeaders });
		expect(auditAfterReplay.status(), await auditAfterReplay.text()).toBe(200);
		const replayAuditItems = (await auditAfterReplay.json()).items;
		for (const event of produced) {
			const linked = replayAuditItems.filter((audit: { resource_id: string; action: string }) =>
				audit.resource_id === event.id && audit.action === 'advisory_risk_event_created'
			);
			expect(linked).toHaveLength(1);
		}

		const otherTenantRead = await otherApi.get('/api/manager/risk?limit=50', { headers: otherHeaders });
		expect(otherTenantRead.status(), await otherTenantRead.text()).toBe(200);
		const otherItems = (await otherTenantRead.json()).items;
		const otherIds = otherItems.map((event: { id: string }) => event.id);
		for (const event of produced) expect(otherIds).not.toContain(event.id);
		expect(otherItems.some((event: { session_id: string }) =>
			event.session_id === primaryLogin.auth.sessionId
		)).toBe(false);
	} finally {
		if (primaryHeaders) await primaryApi.post('/api/auth/logout', { headers: primaryHeaders, data: {} });
		if (otherHeaders) await otherApi.post('/api/auth/logout', { headers: otherHeaders, data: {} });
		await primaryApi.dispose();
		await otherApi.dispose();
	}
});
