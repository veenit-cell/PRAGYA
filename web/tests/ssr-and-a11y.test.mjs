import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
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

test('all 5 SSR routes render accessible landmarks and proxy returns structured JSON offline', async (t) => {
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
		{ path: '/', heading: 'Counsellor Workspace' },
		{ path: '/team-lead', heading: 'Team Lead Workspace' },
		{ path: '/manager', heading: 'Manager Workspace' },
		{ path: '/intake', heading: 'Public Lead Intake' },
		{ path: '/access', heading: 'Access, Health &amp; Usability Metrics' }
	];

	for (const route of routes) {
		const res = await fetch(`${BASE_URL}${route.path}`);
		assert.equal(res.status, 200, `${route.path} should return HTTP 200`);
		const html = await res.text();

		assert.ok(html.includes('href="#main-workspace"'), `${route.path} missing skip link`);
		assert.ok(html.includes('<main id="main-workspace"'), `${route.path} missing main landmark`);
		assert.ok(
			html.includes('aria-label="Workspace navigation"'),
			`${route.path} missing nav landmark`
		);
		assert.ok(html.includes('aria-current="page"'), `${route.path} missing active nav indicator`);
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
});
