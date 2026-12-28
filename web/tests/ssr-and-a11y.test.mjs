import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHmac } from 'node:crypto';
import http from 'node:http';
import path from 'node:path';
import test from 'node:test';

const WEB_ROOT = path.resolve(import.meta.dirname, '..');
const PORT = 4179;
const BASE_URL = `http://127.0.0.1:${PORT}`;

async function waitForServer(url, timeoutMs = 8000) {
	const deadline = Date.now() + timeoutMs;
	while (Date.now() < deadline) {
		try {
			const res = await fetch(url);
			if (res.status > 0) return;
		} catch {
			await new Promise((r) => setTimeout(r, 150));
		}
	}
	throw new Error(`Timed out waiting for ${url}`);
}

test('canonical SSR routes render accessible landmarks and proxy returns structured JSON offline', async (t) => {
	const child = spawn(process.execPath, ['build/index.js'], {
		cwd: WEB_ROOT,
		env: {
			...process.env,
			HOST: '127.0.0.1',
			PORT: String(PORT),
			ORIGIN: BASE_URL,
			API_INTERNAL_URL: 'http://127.0.0.1:18080'
		},
		stdio: 'ignore'
	});

	t.after(() => {
		if (!child.killed) child.kill();
	});

	await waitForServer(`${BASE_URL}/`);

	const routes = [
		...['/', '/dashboard', '/leads', '/pipeline', '/tasks', '/communications', '/team', '/analytics', '/risk', '/audit', '/settings', '/manager', '/team-lead', '/access'].map((path) => ({ path, heading: 'Checking staff access' })),
		{ path: '/intake', heading: 'Public Lead Intake' },
		{ path: '/login', heading: 'One workspace for every admissions conversation.' }
	];

	for (const route of routes) {
		const res = await fetch(`${BASE_URL}${route.path}`);
		assert.equal(res.status, 200, `${route.path} should return HTTP 200`);
		const html = await res.text();

		assert.ok(html.includes('href="#main-workspace"'), `${route.path} missing skip link`);
		assert.ok(html.includes('<main id="main-workspace"'), `${route.path} missing main landmark`);
		if (route.path !== '/login') {
			assert.ok(html.includes('aria-label="Workspace navigation"'), `${route.path} missing nav landmark`);
		}
		assert.ok(html.includes(route.heading), `${route.path} missing expected heading`);

		// Ensure no raw synthetic contact identifiers leak in SSR HTML
		assert.equal(html.includes('+91-00000-00101'), false);
		assert.equal(html.includes('aarav.deshmukh@example.edu'), false);
	}

	const healthRes = await fetch(`${BASE_URL}/api/health`);
	assert.equal(healthRes.status, 503);
	const healthJson = await healthRes.json();
	assert.equal(healthJson.status, 'unreachable');

	const leadsRes = await fetch(`${BASE_URL}/api/leads?limit=20`);
	assert.equal(leadsRes.status, 503);
	const leadsJson = await leadsRes.json();
	assert.equal(leadsJson.error, 'api_unavailable');

	// Verify Svelte proxy traversal/route-allowlist enforcement (AD-04)
	const traversalRes = await fetch(`${BASE_URL}/api/leads/..%2F..%2Fetc%2Fpasswd`);
	assert.equal(traversalRes.status, 400);
	const traversalJson = await traversalRes.json();
	assert.equal(traversalJson.error, 'invalid_api_path');

	const unknownRes = await fetch(`${BASE_URL}/api/admin/export`);
	assert.equal(unknownRes.status, 404);
	const unknownJson = await unknownRes.json();
	assert.equal(unknownJson.error, 'unknown_api_route');
});

test('Svelte proxy strips spoofed identity/network headers while forwarding cookie and x-csrf-token', async (t) => {
	let capturedHeaders = null;
	const upstream = http.createServer((req, res) => {
		capturedHeaders = req.headers;
		res.writeHead(200, { 'content-type': 'application/json' });
		res.end(JSON.stringify({ items: [], limit: 20, offset: 0, total_in_scope: 0 }));
	});
	await new Promise((resolve) => upstream.listen(0, '127.0.0.1', resolve));
	const upstreamAddr = upstream.address();
	const upstreamPort = typeof upstreamAddr === 'object' && upstreamAddr ? upstreamAddr.port : 0;

	const proxyPort = 4180;
	const proxyBase = `http://127.0.0.1:${proxyPort}`;
	const child = spawn(process.execPath, ['build/index.js'], {
		cwd: WEB_ROOT,
		env: {
			...process.env,
			HOST: '127.0.0.1',
			PORT: String(proxyPort),
			ORIGIN: proxyBase,
			API_INTERNAL_URL: `http://127.0.0.1:${upstreamPort}`,
			API_CLIENT_IP_SIGNING_KEY: 'synthetic-test-only-signing-key'
		},
		stdio: 'ignore'
	});

	t.after(() => {
		if (!child.killed) child.kill();
		upstream.close();
	});

	await waitForServer(`${proxyBase}/`);

	const res = await fetch(`${proxyBase}/api/leads?limit=20`, {
		headers: {
			cookie: 'pragya_session=tok-123',
			'x-csrf-token': 'csrf-xyz',
			'x-forwarded-for': '10.99.99.99',
			'x-pragya-role': 'manager',
			'x-client-cert': 'spoofed-cert',
			authorization: 'Bearer spoofed'
		}
	});
	assert.equal(res.status, 200);
	assert.ok(capturedHeaders);
	assert.equal(capturedHeaders.cookie, 'pragya_session=tok-123');
	assert.equal(capturedHeaders['x-csrf-token'], 'csrf-xyz');
	assert.equal(capturedHeaders['x-forwarded-for'], undefined);
	assert.equal(capturedHeaders['x-pragya-client-ip'], '127.0.0.1');
	assert.equal(
		capturedHeaders['x-pragya-client-ip-signature'],
		createHmac('sha256', 'synthetic-test-only-signing-key').update('127.0.0.1').digest('hex')
	);
	assert.equal(capturedHeaders['x-pragya-role'], undefined);
	assert.equal(capturedHeaders['x-client-cert'], undefined);
	assert.equal(capturedHeaders.authorization, undefined);
});
