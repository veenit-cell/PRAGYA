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
