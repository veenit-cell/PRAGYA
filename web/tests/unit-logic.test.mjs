import assert from 'node:assert/strict';
import test from 'node:test';

import { ApiClientError, logoutStaff } from '../src/lib/api/client.ts';
import { formatOwnerLabel, scopePreviewLeadsForRole } from '../src/lib/preview/synthetic.ts';
import { canDispatchChannel, consentForChannel } from '../src/lib/utils/channels.ts';
import {
	maskEmailPreview,
	maskPhonePreview,
	validateIntakeFields
} from '../src/lib/utils/intake.ts';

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
	assert.equal(consentForChannel('walk_in', {}), 'granted');
	assert.equal(consentForChannel('sms', {}), 'unknown');
	assert.equal(consentForChannel('sms', { sms: 'pending' }), 'pending');
	assert.equal(canDispatchChannel('sms', true, true, {}).ok, true);
	assert.equal(canDispatchChannel('sms', true, true, { sms: 'pending' }).ok, true);
	assert.equal(canDispatchChannel('walk_in', false, false, {}).ok, true);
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

test('scopePreviewLeadsForRole isolates counsellor, team_lead, and manager views', () => {
	const counsellorLeads = scopePreviewLeadsForRole('counsellor');
	const teamLeadLeads = scopePreviewLeadsForRole('team_lead');
	const managerLeads = scopePreviewLeadsForRole('manager');

	assert.equal(counsellorLeads.length, 3);
	assert.equal(teamLeadLeads.length, 4);
	assert.equal(managerLeads.length, 5);
	assert.equal(formatOwnerLabel('00000000-0000-0000-2026-000200000004'), 'Kavya Menon');
	assert.equal(formatOwnerLabel(null), 'Unassigned');
});
