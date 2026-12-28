import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';

import {
	ApiClientError,
	clearDuplicateReview,
	completeLeadTask,
	createLeadTask,
	dispatchChannelAction,
	fetchLeadTimeline,
	fetchLeads,
	loginStaff,
	logoutStaff,
	submitIntake,
	updateRiskDisposition
} from '../src/lib/api/client.ts';
import { computePreviewDashboardMetrics } from '../src/lib/preview/metrics.ts';
import {
	DEMO_MASTER_BASELINE_METRICS,
	DEMO_REFERENCE_DATE,
	SYNTHETIC_DEVICES,
	SYNTHETIC_INCIDENTS,
	SYNTHETIC_LEADS,
	SYNTHETIC_STAFF,
	SYNTHETIC_TASKS_BY_LEAD,
	SYNTHETIC_TIMELINE_SEED,
	TEAM_NORTH_ID,
	formatOwnerLabel,
	scopePreviewLeadsForRole
} from '../src/lib/preview/synthetic.ts';
import { canDispatchChannel, consentForChannel } from '../src/lib/utils/channels.ts';
import {
	maskEmailPreview,
	maskPhonePreview,
	validateIntakeFields
} from '../src/lib/utils/intake.ts';
import { resolveAuditLedgerDisplay } from '../src/lib/utils/auditState.ts';
import { validateApiProxyPath } from '../src/lib/utils/proxy.ts';
import { eligibleTeamCounsellors } from '../src/lib/utils/teamScope.ts';
import { resolveClientIp } from '../src/lib/utils/clientIp.ts';
import { POST as proxyPost } from '../src/routes/api/[...path]/+server.ts';
import { getRiskStatusBadge } from '../src/lib/utils/riskStatus.ts';
import { getPreviewProtectionHeaders } from './live/protection.ts';

test('Vercel protection bypass headers are preview-only and opt-in', () => {
	assert.deepEqual(getPreviewProtectionHeaders('https://pragya-web-seven.vercel.app', 'secret'), {});
	assert.deepEqual(getPreviewProtectionHeaders('https://pragya-api-git-pr-1.vercel.app', 'secret'), {});
	assert.deepEqual(getPreviewProtectionHeaders('https://pragya-web-git-pr-1.vercel.app', 'secret'), {});
	assert.deepEqual(getPreviewProtectionHeaders('https://pragya-web-git-evil.vercel.app', 'secret'), {});
	assert.deepEqual(getPreviewProtectionHeaders('http://127.0.0.1:4175', 'secret'), {});
	assert.deepEqual(
		getPreviewProtectionHeaders(
			'https://pragya-web-git-pr-1-veenitramteke-3246s-projects.vercel.app',
			'synthetic-test-secret'
		),
		{
			'x-vercel-protection-bypass': 'synthetic-test-secret',
			'x-vercel-set-bypass-cookie': 'true'
		}
	);
});

test('risk status badge distinguishes live API success from pending and synthetic preview', () => {
	assert.deepEqual(
		getRiskStatusBadge({ apiConnected: true, evaluation: null, previewMode: false }),
		{ label: 'Live Risk API: advisory; synthetic reference', tone: 'accent' }
	);
	assert.deepEqual(
		getRiskStatusBadge({ apiConnected: false, evaluation: null, previewMode: false }),
		{ label: 'Model Status: Pending Backend', tone: 'neutral' }
	);
	assert.deepEqual(
		getRiskStatusBadge({ apiConnected: false, evaluation: null, previewMode: true }),
		{ label: 'Model Status: Preview Fixture', tone: 'neutral' }
	);
	assert.deepEqual(
		getRiskStatusBadge({
			apiConnected: true,
			evaluation: {
				model_version: 'synthetic-session-iforest-1.0.0',
				threshold: null,
				precision: null,
				recall: null,
				false_positive_rate: null,
				is_synthetic_evaluation: true,
				rules_fallback: true
			},
			previewMode: false
		}),
		{ label: 'Rules-Only Fallback', tone: 'warn' }
	);
});

test('API proxy preserves bodyless 204, 205, and 304 upstream responses', async () => {
	const path = 'leads/aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa/tasks/bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb/complete';
	for (const status of [204, 205, 304]) {
		const response = await proxyPost({
			params: { path },
			url: new URL(`https://pragya.test/api/${path}`),
			request: new Request(`https://pragya.test/api/${path}`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: '{}'
			}),
			fetch: async () => new Response(null, { status }),
			getClientAddress: () => '127.0.0.1'
		});
		assert.equal(response.status, status);
		assert.equal(await response.text(), '');
	}
});

test('client IP resolution trusts Vercel address headers and falls back safely', () => {
	const socketAddress = () => '127.0.0.1';
	assert.equal(
		resolveClientIp(
			true,
			new Headers({ 'x-vercel-forwarded-for': '198.51.100.24', 'x-real-ip': '198.51.100.25' }),
			socketAddress
		),
		'198.51.100.24'
	);
	assert.equal(
		resolveClientIp(true, new Headers({ 'x-real-ip': '198.51.100.25' }), socketAddress),
		'198.51.100.25'
	);
	assert.equal(
		resolveClientIp(
			true,
			new Headers({
				'x-vercel-forwarded-for': '198.51.100.24, 10.0.0.2',
				'x-real-ip': '198.51.100.25'
			}),
			socketAddress
		),
		'198.51.100.25'
	);
	assert.equal(
		resolveClientIp(
			false,
			new Headers({ 'x-vercel-forwarded-for': '203.0.113.99', 'x-real-ip': '203.0.113.98' }),
			socketAddress
		),
		'127.0.0.1'
	);
});

test('timeline client maps current backend entries to the published UI interaction shape', async () => {
	const originalFetch = globalThis.fetch;
	const leadId = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
	const backendEntry = {
		id: 'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb',
		channel: 'whatsapp', direction: 'outbound', status: 'queued',
		simulated: true, summary: 'Synthetic follow-up queued', created_at: '2026-12-28T12:00:00Z'
	};
	globalThis.fetch = async () => new Response(JSON.stringify({ items: [backendEntry] }), { status: 200 });
	try {
		const timeline = await fetchLeadTimeline(leadId);
		assert.deepEqual(timeline.items[0], {
			id: backendEntry.id, lead_id: leadId, channel: 'whatsapp', direction: 'outbound',
			status: 'queued', is_simulated: true, redacted_summary: backendEntry.summary,
			provider_ref: null, created_at: backendEntry.created_at
		});
		globalThis.fetch = async () => new Response(JSON.stringify(backendEntry), { status: 202 });
		const action = await dispatchChannelAction(leadId, {
			channel: 'whatsapp', summary: 'Synthetic follow-up queued', idempotency_key: 'unit-test-key'
		});
		assert.deepEqual(action, timeline.items[0]);
	} finally {
		globalThis.fetch = originalFetch;
	}
});

test('maskPhonePreview and maskEmailPreview obscure raw identifiers', () => {
	assert.equal(maskPhonePreview('+91-00000-00188'), '******0188');
	assert.equal(maskEmailPreview('Riya.Syn@example.edu'), 'r***@example.edu');
	assert.equal(maskEmailPreview('invalid'), '***');
});

test('validateIntakeFields enforces name, programme, contact presence, and bounds', () => {
	assert.ok(validateIntakeFields('', 'B.Tech', '+91-00000-00188', '') !== null);
	assert.ok(validateIntakeFields('Riya', 'B.Tech', '', '') !== null);
	assert.ok(validateIntakeFields('Riya', 'B.Tech', '12345', '') !== null);
	assert.ok(validateIntakeFields('Riya', 'B.Tech', '', 'bad-email') !== null);
	assert.equal(validateIntakeFields('Riya', 'B.Tech', '+91-00000-00188', 'r@example.edu'), null);
});

test('canDispatchChannel enforces contact availability and withdrawn consent', () => {
	assert.equal(canDispatchChannel('whatsapp', false, true, { whatsapp: 'granted' }).ok, false);
	assert.equal(canDispatchChannel('email', true, false, { email: 'granted' }).ok, false);
	assert.equal(canDispatchChannel('whatsapp', true, true, { whatsapp: 'withdrawn' }).ok, false);
	assert.equal(canDispatchChannel('whatsapp', true, true, { whatsapp: 'granted' }).ok, true);
	assert.equal(consentForChannel('walk_in', {}), 'unknown');
	assert.equal(consentForChannel('sms', {}), 'unknown');
	assert.equal(consentForChannel('sms', { sms: 'pending' }), 'pending');
	assert.equal(canDispatchChannel('sms', true, true, {}).ok, false);
	assert.equal(canDispatchChannel('sms', true, true, { sms: 'pending' }).ok, false);
	assert.equal(canDispatchChannel('walk_in', false, false, {}).ok, false);
});

test('logoutStaff propagates server errors instead of reporting silent sign-out', async () => {
	const originalFetch = globalThis.fetch;
	globalThis.fetch = async () =>
		new Response(JSON.stringify({ error: 'logout_failed', message: 'Session store unavailable' }), {
			status: 503,
			headers: { 'content-type': 'application/json' }
		});
	try {
		await assert.rejects(
			() => logoutStaff(),
			(err) => err instanceof ApiClientError && err.status === 503 && err.code === 'logout_failed'
		);
	} finally {
		globalThis.fetch = originalFetch;
	}

	globalThis.fetch = async () => new Response(null, { status: 204 });
	try {
		await logoutStaff();
	} finally {
		globalThis.fetch = originalFetch;
	}
});

test('client API operations match OpenAPI P0-009-2026-12-27-1 paths, clamping, and error handling', async () => {
	const originalFetch = globalThis.fetch;
	const calls = [];
	globalThis.fetch = async (url, init) => {
		const rawUrl = String(url);
		const method = init?.method ?? 'GET';
		const body = init?.body ? String(init.body) : '';
		calls.push({ url: rawUrl, method, body });

		if (rawUrl.startsWith('/api/leads?')) {
			return new Response(JSON.stringify({ items: [], limit: 50, offset: 0, total_in_scope: 0 }), {
				status: 200,
				headers: { 'content-type': 'application/json' }
			});
		}
		if (rawUrl === '/api/leads/lead-1/tasks' && method === 'POST') {
			return new Response(
				JSON.stringify({
					id: 'task-1',
					title: 'Verify brochure',
					status: 'open',
					due_at: '2026-12-30T10:00:00Z'
				}),
				{ status: 201, headers: { 'content-type': 'application/json' } }
			);
		}
		if (rawUrl === '/api/leads/lead-1/tasks/task-1/complete' && method === 'POST') {
			return new Response(null, { status: 204 });
		}
		if (rawUrl === '/api/leads/lead-1/duplicate-review' && method === 'POST') {
			return new Response(null, { status: 204 });
		}
		if (rawUrl === '/api/manager/risk/risk-1' && method === 'PATCH') {
			return new Response(
				JSON.stringify({
					id: 'risk-1',
					session_id: 'sess-1',
					score: -0.18,
					model_version: 'v1',
					explanation: {},
					disposition: 'acknowledged',
					created_at: '2026-12-27T10:00:00Z'
				}),
				{ status: 200, headers: { 'content-type': 'application/json' } }
			);
		}
		if (rawUrl === '/api/auth/login') {
			return new Response('Invalid credentials plain text', {
				status: 401,
				headers: { 'content-type': 'text/plain' }
			});
		}
		return new Response(JSON.stringify({ error: 'unexpected' }), { status: 500 });
	};

	try {
		await fetchLeads({ limit: 999, offset: -5, stage: 'new' });
		assert.equal(calls[0].url, '/api/leads?limit=50&offset=0&stage=new');

		const createdTask = await createLeadTask('lead-1', {
			title: 'Verify brochure',
			due_at: '2026-12-30T10:00:00Z'
		});
		assert.equal(createdTask.id, 'task-1');

		await completeLeadTask('lead-1', 'task-1');
		await clearDuplicateReview('lead-1');

		const updatedRisk = await updateRiskDisposition('risk-1', 'acknowledged');
		assert.equal(updatedRisk.disposition, 'acknowledged');

		await assert.rejects(
			() => loginStaff('counsellor@example.edu', 'wrong'),
			(err) =>
				err instanceof ApiClientError &&
				err.status === 401 &&
				err.message.includes('Invalid credentials plain text')
		);

		assert.equal(typeof submitIntake, 'function');
	} finally {
		globalThis.fetch = originalFetch;
	}
});

test('validateApiProxyPath allows OpenAPI routes and blocks traversal or unknown routes', () => {
	assert.deepEqual(validateApiProxyPath('health'), { ok: true, normalizedPath: 'health' });
	for (const route of ['auth/me', 'counsellors', 'manager/analytics']) {
		assert.deepEqual(validateApiProxyPath(route), { ok: true, normalizedPath: route });
	}
	assert.deepEqual(validateApiProxyPath('/leads/abc-123/tasks/def-456/complete/'), {
		ok: true,
		normalizedPath: 'leads/abc-123/tasks/def-456/complete'
	});
	assert.deepEqual(validateApiProxyPath('manager/risk/risk-1'), {
		ok: true,
		normalizedPath: 'manager/risk/risk-1'
	});

	for (const bad of [
		'',
		'../secret',
		'leads/..%2F..%2Fetc%2Fpasswd',
		'leads\\123',
		'http://127.0.0.1:8080/leads',
		'leads@evil.test'
	]) {
		const res = validateApiProxyPath(bad);
		assert.equal(res.ok, false, `Expected invalid path for ${bad}`);
		assert.equal(res.status, 400);
	}

	const unknown = validateApiProxyPath('admin/export');
	assert.equal(unknown.ok, false);
	assert.equal(unknown.status, 404);
});

test('scopePreviewLeadsForRole isolates counsellor, team_lead, and manager views from demo_master.json', () => {
	const counsellorLeads = scopePreviewLeadsForRole('counsellor');
	const teamLeadLeads = scopePreviewLeadsForRole('team_lead');
	const managerLeads = scopePreviewLeadsForRole('manager');

	assert.equal(counsellorLeads.length, 11);
	assert.equal(teamLeadLeads.length, 27);
	assert.equal(managerLeads.length, 50);
	assert.equal(formatOwnerLabel('u1'), 'Aarav Mehta');
	assert.equal(formatOwnerLabel(null), 'Unassigned');
});

test('computePreviewDashboardMetrics matches demo_master.json formulas and baseline counts', () => {
	const computed = computePreviewDashboardMetrics({
		referenceDate: DEMO_REFERENCE_DATE,
		leads: SYNTHETIC_LEADS,
		tasksByLead: SYNTHETIC_TASKS_BY_LEAD,
		communications: SYNTHETIC_TIMELINE_SEED,
		devices: SYNTHETIC_DEVICES,
		incidents: SYNTHETIC_INCIDENTS,
		staff: SYNTHETIC_STAFF
	});

	assert.equal(computed.total_leads, DEMO_MASTER_BASELINE_METRICS.total_leads);
	assert.equal(computed.new_leads_today, DEMO_MASTER_BASELINE_METRICS.new_leads_today);
	assert.equal(computed.contacted_leads, DEMO_MASTER_BASELINE_METRICS.contacted_leads);
	assert.equal(computed.pending_follow_ups, DEMO_MASTER_BASELINE_METRICS.pending_follow_ups);
	assert.equal(computed.overdue_follow_ups, DEMO_MASTER_BASELINE_METRICS.overdue_follow_ups);
	assert.equal(computed.converted, DEMO_MASTER_BASELINE_METRICS.converted);
	assert.equal(computed.conversion_rate, DEMO_MASTER_BASELINE_METRICS.conversion_rate);
	assert.equal(computed.device_compliance, DEMO_MASTER_BASELINE_METRICS.device_compliance);
	assert.equal(computed.security_alerts_open, DEMO_MASTER_BASELINE_METRICS.security_alerts_open);
	assert.equal(computed.avg_response_time_hours, DEMO_MASTER_BASELINE_METRICS.avg_response_time_hours);
});

test('P1-008 resolveAuditLedgerDisplay separates access denial, transport/5xx failure, and true empty state', () => {
	assert.deepEqual(
		resolveAuditLedgerDisplay({ loading: true, auditError: 'HTTP 500: boom', eventCount: 0 }),
		{ kind: 'loading', message: 'Loading record-level audit ledger...' }
	);

	for (const deniedMsg of ['HTTP 401: Unauthorized', 'HTTP 403: Forbidden']) {
		assert.deepEqual(
			resolveAuditLedgerDisplay({ loading: false, auditError: deniedMsg, eventCount: 0 }),
			{ kind: 'denied', title: 'Audit Access Restricted', message: deniedMsg }
		);
	}

	for (const failureMsg of [
		'HTTP 500: Internal server error',
		'HTTP 503: Audit backend unavailable',
		'Audit ledger endpoint pending Phase 3 backend implementation.',
		'Unable to load audit events.'
	]) {
		const res = resolveAuditLedgerDisplay({
			loading: false,
			auditError: failureMsg,
			eventCount: 0
		});
		assert.equal(res.kind, 'error', `Expected retryable error state for ${failureMsg}`);
		assert.equal(res.title, 'Audit Ledger Unavailable');
		assert.equal(res.message, failureMsg);
	}

	assert.deepEqual(
		resolveAuditLedgerDisplay({ loading: false, auditError: null, eventCount: 0 }),
		{ kind: 'empty', message: 'No audit events returned.' }
	);
	assert.deepEqual(
		resolveAuditLedgerDisplay({ loading: false, auditError: null, eventCount: 2 }),
		{ kind: 'ready' }
	);

	const managerPath = path.resolve(
		import.meta.dirname,
		'../src/lib/components/ManagerView.svelte'
	);
	const managerSource = fs.readFileSync(managerPath, 'utf8');
	assert.ok(managerSource.includes('resolveAuditLedgerDisplay'));
	assert.equal(managerSource.includes("isAccessDenial(auditError) ? 'denied' : 'empty'"), false);
});

test('P2-001-UI / P2-002-UI IntakeForm preserves MaskedLead non-disclosure and TeamLeadView prevents cross-team counsellor fallback', () => {
	const intakePath = path.resolve(
		import.meta.dirname,
		'../src/lib/components/IntakeForm.svelte'
	);
	const intakeSource = fs.readFileSync(intakePath, 'utf8');
	assert.equal(intakeSource.includes('duplicate_review_pending'), false);

	const northCounsellors = eligibleTeamCounsellors(SYNTHETIC_STAFF, TEAM_NORTH_ID);
	assert.ok(northCounsellors.length >= 1);
	assert.equal(
		northCounsellors.every((c) => c.role === 'counsellor' && c.team_id === TEAM_NORTH_ID),
		true
	);

	// Unknown or null team must return empty list rather than falling back to cross-team staff
	assert.deepEqual(eligibleTeamCounsellors(SYNTHETIC_STAFF, '20260001-0000-0000-0000-000000000999'), []);
	assert.deepEqual(eligibleTeamCounsellors(SYNTHETIC_STAFF, null), []);

	const teamLeadPath = path.resolve(
		import.meta.dirname,
		'../src/lib/components/TeamLeadView.svelte'
	);
	const teamLeadSource = fs.readFileSync(teamLeadPath, 'utf8');
	assert.ok(teamLeadSource.includes('eligibleTeamCounsellors'));
	assert.ok(teamLeadSource.includes('No eligible counsellors are available for this lead\'s team.'));
});
