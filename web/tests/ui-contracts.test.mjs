import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';

const WEB_SRC = path.resolve(import.meta.dirname, '..', 'src');

function collectFiles(dir) {
	const out = [];
	for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
		const full = path.join(dir, entry.name);
		if (entry.isDirectory()) out.push(...collectFiles(full));
		else out.push(full);
	}
	return out;
}

test('synthetic preview fixtures contain only masked phone and email values', () => {
	const syntheticPath = path.join(WEB_SRC, 'lib', 'preview', 'synthetic.ts');
	const text = fs.readFileSync(syntheticPath, 'utf8');

	const phones = [...text.matchAll(/masked_phone:\s*'([^']+)'/g)].map((m) => m[1]);
	const emails = [...text.matchAll(/masked_email:\s*'([^']+)'/g)].map((m) => m[1]);

	assert.ok(phones.length > 0);
	assert.ok(emails.length > 0);
	for (const p of phones) {
		assert.ok(p.includes('******'), `Expected masked phone, got ${p}`);
	}
	for (const e of emails) {
		assert.ok(e.includes('***@example.'), `Expected masked synthetic email, got ${e}`);
	}
});

test('all seven communication channels and seven pipeline stages are defined', () => {
	const typesText = fs.readFileSync(path.join(WEB_SRC, 'lib', 'types.ts'), 'utf8');
	for (const ch of ['call', 'whatsapp', 'sms', 'email', 'web_chat', 'video', 'walk_in']) {
		assert.ok(typesText.includes(`id: '${ch}'`), `Missing channel ${ch}`);
	}
	for (const stage of [
		'new',
		'contacted',
		'qualified',
		'counselling_scheduled',
		'application_started',
		'enrolled',
		'closed_lost'
	]) {
		assert.ok(typesText.includes(`id: '${stage}'`), `Missing stage ${stage}`);
	}
});

test('browser source never writes to localStorage or sessionStorage', () => {
	for (const file of collectFiles(WEB_SRC)) {
		const text = fs.readFileSync(file, 'utf8');
		// Allow explanatory comments mentioning storage, forbid actual Web Storage API calls
		const lines = text
			.split('\n')
			.filter((l) => !l.trim().startsWith('*') && !l.trim().startsWith('//'));
		const codeOnly = lines.join('\n');
		assert.equal(
			/\b(localStorage|sessionStorage)\s*\./.test(codeOnly),
			false,
			`Unexpected Web Storage API usage in ${file}`
		);
	}
});

test('design system includes reduced-motion rule and core state/table components exist', () => {
	const cssText = fs.readFileSync(path.join(WEB_SRC, 'app.css'), 'utf8');
	assert.ok(cssText.includes('prefers-reduced-motion: reduce'));
	assert.ok(fs.existsSync(path.join(WEB_SRC, 'lib', 'components', 'StatusState.svelte')));
	assert.ok(fs.existsSync(path.join(WEB_SRC, 'lib', 'components', 'DataTable.svelte')));
});

test('OpenAPI 0.1.0 enums and masked fixture match frontend contract', () => {
	const repoRoot = path.resolve(WEB_SRC, '..', '..');
	const openapi = JSON.parse(
		fs.readFileSync(path.join(repoRoot, 'contracts', 'openapi.json'), 'utf8')
	);
	const fixture = JSON.parse(
		fs.readFileSync(path.join(repoRoot, 'contracts', 'fixtures', 'masked-lead-list.json'), 'utf8')
	);
	const typesText = fs.readFileSync(path.join(WEB_SRC, 'lib', 'types.ts'), 'utf8');

	for (const ch of openapi.components.schemas.Channel.enum) {
		assert.ok(typesText.includes(`id: '${ch}'`), `OpenAPI channel missing in UI types: ${ch}`);
	}
	for (const st of openapi.components.schemas.LeadStage.enum) {
		assert.ok(typesText.includes(`id: '${st}'`), `OpenAPI stage missing in UI types: ${st}`);
	}
	assert.equal(fixture.limit, 20);
	assert.equal(fixture.items.length, fixture.total_in_scope);
	assert.ok(fixture.items[0].masked_phone.includes('******'));
	assert.ok(fixture.items[0].masked_email.includes('***@example.'));
});

test('Phase 2 UI includes search, follow-up task form, and keyboard stage quick transitions', () => {
	const listText = fs.readFileSync(
		path.join(WEB_SRC, 'lib', 'components', 'LeadListPanel.svelte'),
		'utf8'
	);
	const pipelineText = fs.readFileSync(
		path.join(WEB_SRC, 'lib', 'components', 'PipelineBoard.svelte'),
		'utf8'
	);
	const counsellorText = fs.readFileSync(
		path.join(WEB_SRC, 'lib', 'components', 'CounsellorView.svelte'),
		'utf8'
	);

	assert.ok(listText.includes('id="lead-search"'));
	assert.ok(pipelineText.includes('Keyboard quick stage transitions'));
	assert.ok(counsellorText.includes('id="followup-title"'));
});

test('Phase 3 UI implements session denial/expiry states, CSRF header support, and device status table', () => {
	const clientText = fs.readFileSync(path.join(WEB_SRC, 'lib', 'api', 'client.ts'), 'utf8');
	const layoutText = fs.readFileSync(path.join(WEB_SRC, 'routes', '+layout.svelte'), 'utf8');
	const managerText = fs.readFileSync(
		path.join(WEB_SRC, 'lib', 'components', 'ManagerView.svelte'),
		'utf8'
	);

	assert.ok(clientText.includes('x-csrf-token'));
	assert.ok(clientText.includes("credentials: 'same-origin'"));
	assert.ok(clientText.includes('createLeadTask'));
	assert.ok(clientText.includes('completeLeadTask'));
	assert.ok(clientText.includes('clearDuplicateReview'));
	assert.ok(layoutText.includes('Staff session expired:'));
	assert.ok(managerText.includes('Enrolled office device status'));

	const webRoot = path.resolve(WEB_SRC, '..');
	const dockerfileText = fs.readFileSync(path.join(webRoot, 'Dockerfile'), 'utf8');
	const proxyText = fs.readFileSync(path.join(WEB_SRC, 'routes', 'api', '[...path]', '+server.ts'), 'utf8');
	assert.ok(dockerfileText.includes('npm ci'));
	assert.ok(proxyText.includes('validateApiProxyPath'));
});

test('Phase 4 UI provides 7-channel selector, consent availability, filters, retry, and walk-in controls', () => {
	const composerText = fs.readFileSync(
		path.join(WEB_SRC, 'lib', 'components', 'TimelineComposer.svelte'),
		'utf8'
	);

	assert.ok(composerText.includes('role="radiogroup"'));
	assert.ok(composerText.includes('id="timeline-channel-filter"'));
	assert.ok(composerText.includes('id="timeline-direction-filter"'));
	assert.ok(composerText.includes('id="timeline-sort"'));
	assert.ok(composerText.includes('id="walkin-outcome"'));
	assert.ok(composerText.includes('Retry Failed Dispatch (Idempotent)'));
	assert.ok(composerText.includes('Simulated (No External Delivery)'));
});

test('Phase 5 UI implements explainable AI risk queue, disposition controls, and non-fabricated eval card', () => {
	const riskText = fs.readFileSync(
		path.join(WEB_SRC, 'lib', 'components', 'RiskReviewPanel.svelte'),
		'utf8'
	);

	assert.ok(riskText.includes('Advisory Session Risk Review'));
	assert.ok(riskText.includes('Observed Session Context'));
	assert.ok(riskText.includes('Rules-Only Fallback'));
	assert.ok(riskText.includes('Held-Out Evaluation Summary'));
	assert.ok(riskText.includes('Synthetic Evaluation Only'));
	assert.ok(riskText.includes('Escalate for Review'));
});

test('frontend source and UI docs contain no NOVA or IIMB references', () => {
	const repoRoot = path.resolve(WEB_SRC, '..', '..');
	const docsDir = path.join(repoRoot, 'docs');
	const filesToCheck = [...collectFiles(WEB_SRC), ...collectFiles(docsDir)];

	for (const file of filesToCheck) {
		const text = fs.readFileSync(file, 'utf8');
		assert.equal(
			/\b(nova|iimb)\b/i.test(text),
			false,
			`Unexpected NOVA/IIMB reference found in ${file}`
		);
	}
});
