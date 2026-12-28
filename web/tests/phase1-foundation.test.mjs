import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';

import * as client from '../src/lib/api/client.ts';
import { validateApiProxyPath } from '../src/lib/utils/proxy.ts';

const WEB_ROOT = path.resolve(import.meta.dirname, '..');
const REPO_ROOT = path.resolve(WEB_ROOT, '..');
const COMPONENTS_DIR = path.join(WEB_ROOT, 'src', 'lib', 'components');

test('Phase 1 reusable UI foundation components exist cleanly', () => {
	const requiredComponents = [
		'ConfirmModal.svelte',
		'DataTable.svelte',
		'StatusState.svelte',
		'MaskedContactCard.svelte',
		'LeadListPanel.svelte',
		'PipelineBoard.svelte',
		'TimelineComposer.svelte',
		'RiskReviewPanel.svelte',
		'IntakeForm.svelte',
		'AccessPanel.svelte'
	];
	for (const file of requiredComponents) {
		assert.equal(
			fs.existsSync(path.join(COMPONENTS_DIR, file)),
			true,
			`Missing reusable UI foundation component ${file}`
		);
	}

	const statusText = fs.readFileSync(path.join(COMPONENTS_DIR, 'StatusState.svelte'), 'utf8');
	for (const kind of ['loading', 'empty', 'error', 'denied']) {
		assert.ok(statusText.includes(kind), `StatusState missing '${kind}' branch`);
	}
	assert.ok(statusText.includes('onRetry'), 'StatusState must expose retry callback');
});

test('Phase 1 client API and proxy allowlist cover all OpenAPI routes and P0-009-2026-12-27-1', () => {
	const expectedExports = [
		'fetchHealth',
		'fetchReadiness',
		'loginStaff',
		'logoutStaff',
		'submitIntake',
		'fetchLeads',
		'fetchLeadDetail',
		'updateLeadStage',
		'assignLeadOwner',
		'createLeadTask',
		'completeLeadTask',
		'clearDuplicateReview',
		'fetchLeadTimeline',
		'dispatchChannelAction',
		'fetchManagerAudit',
		'fetchManagerRisk',
		'updateRiskDisposition'
	];
	for (const fn of expectedExports) {
		assert.equal(typeof client[fn], 'function', `Missing client export ${fn}`);
	}

	const openapi = JSON.parse(
		fs.readFileSync(path.join(REPO_ROOT, 'contracts', 'openapi.json'), 'utf8')
	);
	for (const rawPath of Object.keys(openapi.paths)) {
		const concrete = rawPath
			.replace(/^\/+/, '')
			.replace('{id}', '00000000-0000-4000-8000-000000000001')
			.replace('{task_id}', '00000000-0000-4000-8000-000000000002')
			.replace('{channel}', 'whatsapp');
		const check = validateApiProxyPath(concrete);
		assert.equal(check.ok, true, `Proxy rejected OpenAPI contract path ${rawPath}`);
	}

	const contractPaths = [
		'health',
		'ready',
		'intake',
		'auth/login',
		'auth/logout',
		'leads',
		'leads/00000000-0000-4000-8000-000000000001',
		'leads/00000000-0000-4000-8000-000000000001/stage',
		'leads/00000000-0000-4000-8000-000000000001/assign',
		'leads/00000000-0000-4000-8000-000000000001/duplicate-review',
		'leads/00000000-0000-4000-8000-000000000001/tasks',
		'leads/00000000-0000-4000-8000-000000000001/tasks/00000000-0000-4000-8000-000000000002/complete',
		'leads/00000000-0000-4000-8000-000000000001/timeline',
		'leads/00000000-0000-4000-8000-000000000001/actions',
		'callbacks/whatsapp',
		'manager/audit',
		'manager/risk',
		'manager/risk/00000000-0000-4000-8000-000000000003'
	];

	for (const p of contractPaths) {
		const check = validateApiProxyPath(p);
		assert.equal(check.ok, true, `Proxy rejected valid contract path ${p}`);
	}
});
